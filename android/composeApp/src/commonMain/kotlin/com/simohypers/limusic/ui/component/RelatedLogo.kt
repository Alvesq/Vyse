package com.simohypers.limusic.ui.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.produceState
import androidx.compose.runtime.collectAsState
import com.simohypers.limusic.domain.manager.DataStoreManager
import com.simohypers.limusic.domain.repository.LyricsCanvasRepository
import com.simohypers.limusic.domain.utils.Resource
import org.koin.compose.koinInject

private val logos = androidx.compose.runtime.mutableStateMapOf<String, String?>()

@Composable
internal fun relatedLogo(name: String): String? {
    val enabled = koinInject<DataStoreManager>().amAnimatedArtwork.collectAsState(initial = "").value
    if (enabled != DataStoreManager.TRUE) return logos[name]
    val repository = koinInject<LyricsCanvasRepository>()
    return produceState(logos[name], name) {
        if (name !in logos) {
            try {
                repository.getArtistEditorial(name).collect { result ->
                    if (result is Resource.Success) {
                        value = result.data?.logo?.logoUrl
                        if (logos.size >= 100) logos.remove(logos.keys.first())
                        logos[name] = value
                    }
                }
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (_: Exception) {
                // Keep the readable name when the editorial service is unavailable.
            }
        } else value = logos[name]
    }.value
}
