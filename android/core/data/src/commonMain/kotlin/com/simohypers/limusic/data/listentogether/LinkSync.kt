package com.simohypers.limusic.data.listentogether

import com.simohypers.limusic.data.db.datasource.LocalDataSource
import com.simohypers.limusic.domain.data.entities.ListenRow
import com.simohypers.limusic.domain.data.entities.LocalPlaylistEntity
import com.simohypers.limusic.domain.manager.DataStoreManager
import com.simohypers.limusic.listentogether.DeviceLinkSession
import com.simohypers.limusic.listentogether.LinkConnection
import com.simohypers.limusic.listentogether.LinkEvent
import com.simohypers.limusic.logger.Logger
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.FlowPreview
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.flow.debounce
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.time.Clock
import kotlin.time.ExperimentalTime

/**
 * What linked devices share besides playback: listening history both ways, recent searches, and the
 * look for devices that match it. It rides the link's `remote` messages addressed to one device
 * (`sync_*` actions); the server passes them on unread and keeps nothing, so two devices share while
 * both are connected.
 *
 * A device that sees another come online sends it `sync_hello` (with `reply`), and the other answers
 * with its own; each hello says what its sender shares with the recipient and the newest play it
 * already has from it. History and searches move only when both devices said yes to each other,
 * the look only when both have Match switched on. Each device sends only its own plays.
 */
@OptIn(ExperimentalTime::class, FlowPreview::class, kotlinx.coroutines.ExperimentalCoroutinesApi::class)
internal class LinkSync(
    private val session: DeviceLinkSession,
    private val dataStore: DataStoreManager,
    private val local: LocalDataSource,
    private val scope: CoroutineScope,
) {
    @Serializable
    private data class Peer(
        /** Null until the user answered "share with this device?". */
        val share: Boolean? = null,
        /** The newest play (unix secs) received from this device. */
        @SerialName("plays_since") val playsSince: Long = 0,
    )

    /** What an online device said in its last hello. */
    private data class Heard(
        val channel: String?,
        val mobile: Boolean?,
        val history: Boolean,
        val searches: Boolean,
        val theme: Boolean,
    )

    private val channelFlow = dataStore.getString(LinkedTaste.CHANNEL).map { it.orEmpty() }.distinctUntilChanged()

    private val peers: StateFlow<Map<String, Peer>> =
        channelFlow
            .flatMapLatest { dataStore.getString(peerKey(it)) }
            .map(::parsePeers)
            .stateIn(scope, SharingStarted.Eagerly, emptyMap())
    private val peersLock = Mutex()

    /** Answered devices: true shares history and searches with them. */
    val shares: StateFlow<Map<String, Boolean>> =
        peers
            .map { all -> all.mapNotNull { (id, p) -> p.share?.let { id to it } }.toMap() }
            .stateIn(scope, SharingStarted.Eagerly, emptyMap())

    private val _prompt = MutableStateFlow<String?>(null)

    /** A device that speaks sync and hasn't been answered yet, by id. */
    val prompt: StateFlow<String?> = _prompt.asStateFlow()

    val matchTheme: StateFlow<Boolean> =
        dataStore.getString(KEY_MATCH_THEME).map { it == TRUE }.stateIn(scope, SharingStarted.Eagerly, false)

    private val heard = MutableStateFlow<Map<String, Heard>>(emptyMap())

    /** Each device's own answer, from its last hello: true when it shares with this phone. */
    val theirShares: StateFlow<Map<String, Boolean>> =
        heard.map { all -> all.mapValues { it.value.history } }.stateIn(scope, SharingStarted.Eagerly, emptyMap())

    data class ChannelStatus(val available: Boolean, val mobile: Boolean?, val mismatch: Boolean)

    val deviceStatus = combine(channelFlow, heard, session.state) { channel, reports, state ->
        state.users.associate { user ->
            val peer = reports[user.userId]
            val different = !peer?.channel.isNullOrEmpty() && peer?.channel != channel
            user.userId to ChannelStatus(channel.isNotEmpty(), peer?.mobile, different)
        }
    }

    /** Per device, the newest own play sent to it; the next push starts there. */
    private val sentUpTo = MutableStateFlow<Map<String, Long>>(emptyMap())

    /** The look this class wrote last, so its own write isn't taken for a change by the user. */
    private var appliedTheme: String? = null

    fun start() {
        scope.launch {
            session.events.collect { e ->
                when (e) {
                    is LinkEvent.PeerOnline -> hello(e.id, reply = true)
                    is LinkEvent.Sync -> runCatching { onSync(e.from, e.action) }.onFailure { Logger.e(TAG, "sync from ${e.from}: ${it.message}") }
                    // Back in the room: the others say hello again and say what they share.
                    LinkEvent.Joined, LinkEvent.Kicked -> {
                        heard.value = emptyMap()
                        sentUpTo.value = emptyMap()
                    }
                    else -> Unit
                }
            }
        }
        scope.launch {
            channelFlow.collectLatest { channel ->
                sentUpTo.value = emptyMap()
                heard.value = emptyMap()
                _prompt.value = null
                online().forEach { hello(it, reply = true) }
                if (channel.isNotEmpty()) {
                    dataStore.getString(LinkedTaste.key(channel)).distinctUntilChanged().drop(1).debounce(400).collect {
                        forEachSharing({ it.history }) { sendTaste(it, channel) }
                    }
                }
            }
        }
        scope.launch {
            channelFlow.collectLatest { channel ->
                if (channel.isNotEmpty()) dataStore.getString("imports_$channel").distinctUntilChanged().drop(1).collect {
                    forEachSharing({ it.history }) { sendImports(it, channel) }
                }
            }
        }
        // A new play of ours was counted: the one before it is final now, so both go out.
        scope.launch { local.ownListenCount().distinctUntilChanged().drop(1).collect { pushPlays() } }
        scope.launch {
            channelFlow.collectLatest { channel ->
                if (channel.isNotEmpty()) {
                    dataStore.getString(searchKeyFor(channel)).distinctUntilChanged().drop(1).debounce(500).collect {
                        forEachSharing({ it.searches }) { sendSearches(it, channel) }
                    }
                }
            }
        }
        scope.launch {
            dataStore.getString(KEY_APPEARANCE).distinctUntilChanged().drop(1).collect { raw ->
                if (raw == appliedTheme) {
                    // Only that one write: the user picking the same look again later is a change.
                    appliedTheme = null
                    return@collect
                }
                dataStore.putString(KEY_THEME_AT, nowMs().toString())
                // To every device that follows this one's look, whatever this one's own switch says.
                forEachOnline({ it.theme }) { sendTheme(it) }
            }
        }
        scope.launch {
            // The stored value, not the StateFlow: its placeholder false would read as a switch.
            dataStore.getString(KEY_MATCH_THEME).map { it == TRUE }.distinctUntilChanged().drop(1).collect { on ->
                // Switched on: the other device's look wins, even one never changed there (stamp 0).
                if (on) dataStore.putString(KEY_THEME_AT, "-1")
                online().forEach { hello(it, reply = on) }
            }
        }
    }

    /** The answer to "share with this device?", from the prompt or its switch on Devices. */
    fun setSharing(
        deviceId: String,
        on: Boolean,
    ) {
        if (_prompt.value == deviceId) _prompt.value = null
        scope.launch {
            val owner = LinkedTaste.channel(dataStore)
            if (owner.isEmpty()) return@launch
            update(deviceId, owner) { it.copy(share = on) }
            // Another device may have said hello while this one was being asked about.
            if (_prompt.value == null) {
                val all = peersNow()
                _prompt.value = heard.value.keys.firstOrNull { it in online() && all[it]?.share == null }
            }
            if (deviceId in online()) hello(deviceId, reply = on)
        }
    }

    fun setMatchTheme(on: Boolean) {
        scope.launch { dataStore.putString(KEY_MATCH_THEME, if (on) TRUE else FALSE) }
    }

    private suspend fun hello(
        to: String,
        reply: Boolean,
    ) {
        val channel = LinkedTaste.channel(dataStore)
        val p = peersNow(channel)[to]
        session.sync(
            to,
            buildJsonObject {
                put("kind", "sync_hello")
                put("v", 2)
                put("deviceType", "mobile")
                if (p?.share == true && channel.isNotEmpty()) put("channel", channel)
                put("reply", reply)
                put("history", p?.share == true)
                put("searches", p?.share == true)
                put("theme", matchNow())
                put("plays_since", p?.playsSince ?: 0L)
            },
        )
    }

    private suspend fun onSync(
        from: String,
        a: JsonObject,
    ) {
        if (from !in online()) return
        val channel = LinkedTaste.channel(dataStore)
        val known = peersNow(channel)[from]
        val sharing = known?.share == true && channel.isNotEmpty() && a.str("channel") == channel
        val mutual = sharing && heard.value[from]?.let { it.channel == channel && it.history } == true
        when (a.str("kind")) {
            "sync_hello" -> {
                val mobile = when (a.str("deviceType")) {
                    "mobile", "phone", "android", "ios" -> true
                    "desktop", "pc", "windows", "linux", "macos" -> false
                    else -> null
                }
                val h = Heard(
                    a.str("channel"), mobile,
                    a.bool("history") && a.str("channel") == channel,
                    a.bool("searches") && a.str("channel") == channel, a.bool("theme"),
                )
                heard.value += from to h
                if (channel.isNotEmpty() && known?.share == null && _prompt.value == null) _prompt.value = from
                if (a.bool("reply")) hello(from, reply = false)
                if (sharing && h.history) {
                    sendPlays(from, a.long("plays_since"), channel)
                    sendTaste(from, channel)
                    sendImports(from, channel)
                }
                if (sharing && h.searches) sendSearches(from, channel)
                if (h.theme) sendTheme(from)
            }
            "sync_pull" -> if (mutual) sendPlays(from, a.long("plays_since"), channel)
            "sync_plays" -> if (mutual) receivePlays(from, a, channel)
            "sync_import" -> if (mutual) receiveImport(channel, a)
            "sync_taste" -> if (mutual) {
                val taste = LinkedTaste.codec.decodeFromJsonElement(LinkedTaste.serializer(), a).bounded()
                dataStore.putString(LinkedTaste.incoming(channel), LinkedTaste.codec.encodeToString(taste))
            }
            "sync_searches" -> if (mutual && heard.value[from]?.searches == true) receiveSearches(a, channel)
            "sync_theme" -> if (matchNow()) receiveTheme(a)
        }
    }

    private suspend fun sendImports(to: String, channel: String) {
        eachImport(channel) { if (canSend(to, channel)) session.sync(to, it) }
    }

    private suspend fun eachImport(channel: String, emit: suspend (JsonObject) -> Unit) {
        val ids = dataStore.getString("imports_$channel").first().orEmpty().split(",").mapNotNull { it.toLongOrNull() }
        for (id in ids) {
            val list = local.getLocalPlaylist(id) ?: continue
            for (page in list.tracks.orEmpty().filter { it.matches(Regex("[a-zA-Z0-9_-]{11}")) }.chunked(60)) {
                if (LinkedTaste.channel(dataStore) != channel) return
                val songs = local.getSongByListVideoIdFull(page).associateBy { it.videoId }
                val tracks = page.mapNotNull { songs[it] }.map {
                    ListenRow(it.videoId, 1L, 0L, it.title, it.artistName, it.artistId, it.albumName, it.albumId,
                        it.durationSeconds, it.thumbnails, it.videoType).toWire()
                }
                emit(buildJsonObject {
                    put("kind", "sync_import")
                    put("channel", channel)
                    put("key", "mobile-$id")
                    put("title", list.title)
                    put("tracks", JsonArray(tracks))
                })
            }
        }
    }

    private suspend fun receiveImport(channel: String, a: JsonObject) {
        val key = a.str("key")?.takeIf { it.matches(Regex("pc-[0-9]{1,20}")) } ?: return
        val title = a.str("title")?.takeIf { it.isNotBlank() && it.length <= 512 } ?: return
        val songs = (a["tracks"] as? JsonArray).orEmpty().take(60).mapNotNull { it.toPlay()?.second }
            .filter { it.videoId.matches(Regex("[a-zA-Z0-9_-]{11}")) }.distinctBy { it.videoId }
        if (songs.isEmpty() || channel != LinkedTaste.channel(dataStore)) return
        val map = "imported_" + channel + "_" + key
        local.insertSongs(songs)
        val ids = songs.map { it.videoId }
        val existing = dataStore.getString(map).first()?.toLongOrNull()
        if (existing == null) {
            val id = local.insertLocalPlaylistWithTracks(LocalPlaylistEntity(title = title, tracks = ids), ids)
            if (id >= 0) dataStore.putString(map, id.toString())
        } else local.appendImportPage(existing, ids)
    }

    private suspend fun sendTaste(to: String, channel: String) {
        if (!canSend(to, channel)) return
        val taste = LinkedTaste.parse(dataStore.getString(LinkedTaste.key(channel)).first())
        val payload = LinkedTaste.codec.encodeToJsonElement(LinkedTaste.serializer(), taste) as JsonObject
        session.sync(to, JsonObject(payload + mapOf("kind" to JsonPrimitive("sync_taste"), "channel" to JsonPrimitive(channel))))
    }

    private suspend fun canSend(to: String, channel: String): Boolean =
        channel.isNotEmpty() && LinkedTaste.channel(dataStore) == channel && peersNow(channel)[to]?.share == true &&
            heard.value[to]?.let { it.history && it.channel == channel } == true

    // ---- Plays ----

    private suspend fun sendPlays(
        to: String,
        since: Long,
        channel: String,
    ) {
        val rows = local.getOwnListensSince(channel, since, PAGE)
        if (!canSend(to, channel)) return
        sentUpTo.update { it + (to to (rows.lastOrNull()?.playedAt ?: since)) }
        if (rows.isEmpty()) return
        session.sync(
            to,
            buildJsonObject {
                put("kind", "sync_plays")
                put("channel", channel)
                put("more", rows.size == PAGE)
                put("plays", JsonArray(rows.map { it.toWire() }))
            },
        )
    }

    private suspend fun pushPlays() {
        forEachSharing({ it.history }) { id -> sentUpTo.value[id]?.let { sendPlays(id, it, LinkedTaste.channel(dataStore)) } }
    }

    private suspend fun receivePlays(
        from: String,
        a: JsonObject,
        channel: String,
    ) {
        val plays = (a["plays"] as? JsonArray).orEmpty().take(PAGE).mapNotNull { it.toPlay() }
            .filter { it.first.playedAt <= nowMs() / 1000 + 86400 && it.first.secs >= 0 }
        if (plays.isEmpty()) return
        // IGNORE plus the usual repair: a song this phone knows keeps its row.
        local.insertSongs(plays.map { it.second })
        local.saveListens(from, plays.map { it.first.copy(channel = channel) })
        val newest = plays.maxOf { it.first.playedAt }
        val before = update(from, channel) { it.copy(playsSince = maxOf(it.playsSince, newest)) }
        // Only a page that moved the cursor asks for the next, so a repeat page (two hellos
        // crossing, a switch flipped twice) ends its chain instead of paging the history again.
        if (a.bool("more") && newest > before.playsSince) {
            session.sync(
                from,
                buildJsonObject {
                    put("kind", "sync_pull")
                    put("channel", channel)
                    put("plays_since", newest)
                },
            )
        }
    }

    // ---- Searches ----

    private suspend fun sendSearches(to: String, channel: String) {
        val state = parseSearches(dataStore.getString(searchKeyFor(channel)).first())
        if (!canSend(to, channel)) return
        val body = json.encodeToJsonElement(SearchState.serializer(), state) as JsonObject
        session.sync(to, JsonObject(mapOf("kind" to JsonPrimitive("sync_searches"), "channel" to JsonPrimitive(channel)) + body))
    }

    private suspend fun receiveSearches(a: JsonObject, channel: String) {
        val theirs = json.decodeFromJsonElement(SearchState.serializer(), a)
        mergeSearches(dataStore, channel, theirs)
    }

    // ---- Theme ----

    private suspend fun sendTheme(to: String) {
        val at = dataStore.getString(KEY_THEME_AT).first()?.toLongOrNull() ?: 0L
        session.sync(to, parseObject(dataStore.getString(KEY_APPEARANCE).first()).toThemeWire(at))
    }

    private suspend fun receiveTheme(a: JsonObject) {
        val at = a.long("at_ms")
        val mine = dataStore.getString(KEY_THEME_AT).first()?.toLongOrNull() ?: 0L
        if (at <= mine) return
        val raw = a.withTheme(parseObject(dataStore.getString(KEY_APPEARANCE).first())).toString()
        appliedTheme = raw
        dataStore.putString(KEY_APPEARANCE, raw)
        dataStore.putString(KEY_THEME_AT, at.toString())
    }

    // ---- Helpers ----

    private fun online(): List<String> {
        val s = session.state.value
        if (s.connection != LinkConnection.CONNECTED) return emptyList()
        return s.users.filter { it.isConnected && it.userId != s.selfId }.map { it.userId }
    }

    /** Online devices that said hello with [wants], and that this phone shares with. */
    private suspend fun forEachSharing(
        wants: (Heard) -> Boolean,
        send: suspend (String) -> Unit,
    ) {
        val all = peersNow()
        forEachOnline({ h -> wants(h) }) { id -> if (all[id]?.share == true) send(id) }
    }

    private suspend fun forEachOnline(
        wants: (Heard) -> Boolean,
        send: suspend (String) -> Unit,
    ) {
        online().forEach { id -> if (heard.value[id]?.let(wants) == true) send(id) }
    }

    /** Changes one device's entry and returns it as it was. */
    private suspend fun update(
        id: String,
        channel: String,
        change: (Peer) -> Peer,
    ): Peer =
        peersLock.withLock {
            val all = peersNow(channel).toMutableMap()
            val before = all[id] ?: Peer()
            all[id] = change(before)
            dataStore.putString(peerKey(channel), json.encodeToString(all))
            before
        }

    // Read from the store each time, never from [peers] or [matchTheme]: those follow it a moment
    // late, and a write built on them could undo the one just before it.
    private fun peerKey(channel: String) = "${KEY_PEERS}_$channel"

    private suspend fun peersNow(): Map<String, Peer> = peersNow(LinkedTaste.channel(dataStore))

    private suspend fun peersNow(channel: String): Map<String, Peer> = parsePeers(dataStore.getString(peerKey(channel)).first())

    private suspend fun matchNow(): Boolean = dataStore.getString(KEY_MATCH_THEME).first() == TRUE

    private fun parsePeers(raw: String?): Map<String, Peer> =
        raw?.let { runCatching { json.decodeFromString<Map<String, Peer>>(it) }.getOrNull() }.orEmpty()

    private fun nowMs() = Clock.System.now().toEpochMilliseconds()

    companion object {
        private val importLock = Mutex()
        internal suspend fun rememberImport(store: DataStoreManager, id: Long) {
            val channel = LinkedTaste.channel(store)
            if (channel.isEmpty() || id < 0) return
            importLock.withLock {
                val key = "imports_$channel"
                val ids = store.getString(key).first().orEmpty().split(",").mapNotNull { it.toLongOrNull() }
                store.putString(key, (ids + id).distinct().joinToString(","))
            }
        }

        private const val TAG = "LinkSync"
        private const val PAGE = 200
        private const val TRUE = "TRUE"
        private const val FALSE = "FALSE"
        private const val KEY_PEERS = "link_sync_peers"
        const val KEY_MATCH_THEME = "link_match_theme"
        private const val KEY_THEME_AT = "appearance_at"

        /** Appearance.KEY in the app module. */
        private const val KEY_APPEARANCE = "appearance"

        // The legacy Room table has no owner. Keep it local to signed-out use.
        private val searchesLock = Mutex()
        internal fun searchKeyFor(channel: String) = "vyse_search_sync_$channel"

        private val json =
            Json {
                ignoreUnknownKeys = true
                encodeDefaults = true
            }

        internal fun parseSearches(raw: String?): SearchState =
            raw?.let { runCatching { json.decodeFromString(SearchState.serializer(), it) }.getOrNull() } ?: SearchState()

        internal suspend fun mergeSearches(store: DataStoreManager, channel: String, changes: SearchState) {
            if (channel.isEmpty()) return
            searchesLock.withLock {
                val key = searchKeyFor(channel)
                val mine = parseSearches(store.getString(key).first())
                val merged = mine.merge(changes)
                if (merged != mine) store.putString(key, json.encodeToString(SearchState.serializer(), merged))
            }
        }
    }
}
