package com.simohypers.limusic.account

import com.simohypers.limusic.domain.data.model.browse.album.Track
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow

internal data class Profile(val name: String = "", val likes: Map<String, Track> = emptyMap(), val chat: List<Pair<String,String>> = emptyList())
internal interface ProfileStore {
    suspend fun restore()
    suspend fun authenticate(name: String, password: String, register: Boolean)
    suspend fun logout()
    suspend fun like(track: Track)
    suspend fun send(text: String)
}
internal expect fun localStore(): ProfileStore
internal object VyseAccounts {
    val store by lazy { localStore() }
    private val active = MutableStateFlow(Profile())
    val profile = active.asStateFlow()
    fun publish(value: Profile) { active.value = value }
}
