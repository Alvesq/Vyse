package com.simohypers.limusic.account

import android.content.Context
import android.database.sqlite.SQLiteDatabase
import com.simohypers.limusic.domain.data.model.browse.album.Track
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.json.Json
import kotlinx.serialization.encodeToString
import org.koin.mp.KoinPlatform.getKoin

internal actual fun localStore(): ProfileStore = AndroidProfiles(getKoin().get<Context>().applicationContext)

private class AndroidProfiles(private val context: Context) : ProfileStore {
    private val lock = Mutex()
    private val json = Json { ignoreUnknownKeys = true }
    private val db by lazy {
        SQLiteDatabase.openOrCreateDatabase(context.noBackupFilesDir.resolve("vyse-local.db"), null).apply {
            execSQL("CREATE TABLE IF NOT EXISTS profiles(name TEXT PRIMARY KEY COLLATE NOCASE,salt BLOB,proof BLOB)")
            execSQL("CREATE TABLE IF NOT EXISTS likes(owner TEXT,video TEXT,track TEXT,PRIMARY KEY(owner,video))")
            execSQL("CREATE TABLE IF NOT EXISTS chat(author TEXT,body TEXT)")
            execSQL("CREATE TABLE IF NOT EXISTS session(id INTEGER PRIMARY KEY,name TEXT)")
        }
    }
    private fun session(): String = db.rawQuery("SELECT name FROM session WHERE id=1",null).use {
        if (it.moveToFirst()) it.getString(0) else ""
    }
    private fun load(): Profile {
        val owner = session().ifEmpty { return Profile() }
        val likes = linkedMapOf<String, Track>()
        db.rawQuery("SELECT track FROM likes WHERE owner=? ORDER BY rowid DESC", arrayOf(owner)).use {
            while(it.moveToNext()) {
                val track = runCatching { json.decodeFromString<Track>(it.getString(0)) }.getOrNull() ?: continue
                likes[track.videoId] = track
            }
        }
        val chat = mutableListOf<Pair<String,String>>()
        db.rawQuery("SELECT author,body FROM chat ORDER BY rowid DESC LIMIT 100", null).use {
            while(it.moveToNext()) chat.add(it.getString(0) to it.getString(1))
        }
        return Profile(owner, likes, chat)
    }
    private suspend fun update(block: () -> Unit) = withContext(Dispatchers.IO) {
        lock.withLock {
            db.beginTransaction()
            val result = try {
                block()
                load().also { db.setTransactionSuccessful() }
            } finally { db.endTransaction() }
            VyseAccounts.publish(result)
        }
    }
    private fun proof(password: String, salt: ByteArray): ByteArray {
        val spec = PBEKeySpec(password.toCharArray(), salt, 600000, 256)
        return try { SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256").generateSecret(spec).encoded }
        finally { spec.clearPassword() }
    }
    override suspend fun restore() = update {}
    override suspend fun authenticate(name: String, password: String, register: Boolean) = update {
        val user = name.trim()
        require(user.matches(Regex("[A-Za-z0-9_-]{3,28}")) && password.length in 10..256)
        val found = db.rawQuery("SELECT name,salt,proof FROM profiles WHERE name=?", arrayOf(user)).use {
            if (it.moveToFirst()) Triple(it.getString(0),it.getBlob(1),it.getBlob(2)) else null
        }
        if (register) {
            require(found == null)
            val salt = ByteArray(16).also { SecureRandom().nextBytes(it) }
            db.execSQL("INSERT INTO profiles VALUES(?,?,?)", arrayOf(user,salt,proof(password,salt)))
        } else {
            require(found != null && MessageDigest.isEqual(found.third,proof(password,found.second)))
        }
        db.execSQL("INSERT OR REPLACE INTO session VALUES(1,?)", arrayOf(found?.first ?: user))
    }
    override suspend fun logout() = update { db.execSQL("DELETE FROM session") }
    override suspend fun like(track: Track) {
        val owner = VyseAccounts.profile.value.name
        update {
            require(owner.isNotEmpty() && owner == session() && track.videoId.isNotBlank())
            if (db.delete("likes","owner=? AND video=?",arrayOf(owner,track.videoId)) == 0) {
                db.execSQL("INSERT INTO likes VALUES(?,?,?)",arrayOf(owner,track.videoId,json.encodeToString(track.copy(feedbackTokens = null, setVideoId = null, counterpart = null))))
            }
        }
    }
    override suspend fun send(text: String) {
        val owner = VyseAccounts.profile.value.name
        update {
            require(owner.isNotEmpty() && owner == session() && text.trim().length in 1..500)
            db.execSQL("INSERT INTO chat VALUES(?,?)",arrayOf(owner,text.trim()))
        }
    }
}
