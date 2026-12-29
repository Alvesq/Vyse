package com.simohypers.limusic.data.listentogether

import com.simohypers.limusic.domain.manager.DataStoreManager
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import okio.ByteString.Companion.encodeUtf8

// Android's account switcher stores the YouTube @handle in GoogleAccountEntity.email.
// A device-local cookie key, display name or an email is never a channel identifier.
fun linkChannel(handle: String, pageId: String?): String {
    val name = handle.trim().lowercase().takeIf { it.startsWith("@") && it.length > 1 }
        ?: pageId?.takeIf { it.isNotBlank() }?.let { "page:$it" }
        ?: return ""
    return "vyse-link-v1|$name".encodeUtf8().sha256().hex()
}

@Serializable
data class Preference(val id: String, val value: Int, val at_ms: Long, val artist: String = "")

@Serializable
data class Pick(val id: String, val artist: String = "")

@Serializable
data class LinkedTaste(
    val ratings: List<Preference> = emptyList(),
    val picks: List<Pick> = emptyList(),
) {
    fun bounded(): LinkedTaste = LinkedTaste(
        ratings.filter { validId.matches(it.id) && it.value in -1..1 && it.at_ms >= 0 && it.artist.length <= 128 }
            .sortedWith(compareByDescending<Preference> { it.at_ms }.thenBy { it.value })
            .distinctBy { it.id }.take(200),
        picks.filter { validId.matches(it.id) && it.artist.length <= 128 }.distinctBy { it.id }.take(24),
    )

    // A neutral rating is a deletion. Keep it so reconnecting cannot resurrect a like.
    fun merge(other: LinkedTaste) = LinkedTaste(ratings + other.ratings, picks + other.picks).bounded()

    /** Only rerank tracks already offered by YouTube. Never inject untrusted links or blocked music. */
    fun scorer(): (String?, String?) -> Int {
        val votes = ratings.associate { it.id to it.value }
        val suggested = picks.map { it.id }.toSet()
        val by = mutableMapOf<String, Int>()
        fun add(name: String, weight: Int) {
            val key = name.trim().lowercase()
            if (key.isNotEmpty()) by[key] = (by[key] ?: 0) + weight
        }
        ratings.forEach { add(it.artist, 3 * it.value) }
        picks.forEach { add(it.artist, 1) }
        return { id, artist ->
            (votes[id] ?: 0) * 30 + (if (id in suggested) 8 else 0) +
                (by[artist?.trim()?.lowercase()] ?: 0).coerceIn(-12, 12)
        }
    }

    companion object {
        const val CHANNEL = "vyse_link_channel"
        private val validId = Regex("[A-Za-z0-9_-]{11}")
        private val mutex = Mutex()
        internal val codec = Json { ignoreUnknownKeys = true; encodeDefaults = true }
        internal fun key(channel: String) = "vyse_taste_$channel"
        internal fun incoming(channel: String) = "vyse_incoming_$channel"

        suspend fun withHistory(store: DataStoreManager, channel: String, taste: LinkedTaste): LinkedTaste {
            if (channel.isEmpty() || channel != LinkedTaste.channel(store)) return LinkedTaste()
            val local = org.koin.mp.KoinPlatform.getKoin().get<com.simohypers.limusic.data.db.datasource.LocalDataSource>()
            val heard = local.channelHistory(channel).map { Pick(it.videoId, it.artistName?.firstOrNull().orEmpty()) }
            return taste.copy(picks = taste.picks + heard)
        }

        internal fun parse(raw: String?): LinkedTaste =
            raw?.let { runCatching { codec.decodeFromString<LinkedTaste>(it).bounded() }.getOrNull() } ?: LinkedTaste()

        suspend fun channel(store: DataStoreManager): String = store.getString(CHANNEL).first().orEmpty()

        suspend fun publish(
            store: DataStoreManager,
            channel: String,
            votes: List<Preference> = emptyList(),
            picks: List<Pick>? = null,
        ): LinkedTaste = mutex.withLock {
            if (channel.isEmpty() || channel != LinkedTaste.channel(store)) return@withLock LinkedTaste()
            val current = parse(store.getString(key(channel)).first())
            val next = LinkedTaste(votes + current.ratings, picks ?: current.picks).bounded()
            if (next != current) store.putString(key(channel), codec.encodeToString(next))
            val remote = parse(store.getString(incoming(channel)).first())
            next.copy(picks = emptyList()).merge(remote)
        }
    }
}
