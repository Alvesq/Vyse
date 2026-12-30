package com.simohypers.limusic.ui.component

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.simohypers.limusic.domain.manager.DataStoreManager
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

private const val presetKey = "vyse_sound_presets_v1"
private data class Mix(val name: String, val speed: Int, val pitch: Int)
private fun ratio(value: Int) = "${value / 100}.${(value % 100).toString().padStart(2, '0')}×"

@Composable
fun PlaybackSpeedPitchBottomSheet(
    store: DataStoreManager,
    onDismiss: () -> Unit,
    playbackSpeed: Float,
    pitch: Float,
    onSet: (Float, Float) -> Unit,
) {
    val raw by remember(store) { store.getString(presetKey) }.collectAsState(null)
    val presets = remember(raw) {
        raw.orEmpty().lines().mapNotNull {
            val fields = it.split('|', limit = 3)
            val s = fields.first().toIntOrNull() ?: return@mapNotNull null
            val p = fields.getOrNull(1)?.toIntOrNull() ?: return@mapNotNull null
            if (fields.size == 3 && s in 20..200 && p in 50..200) Mix(fields[2], s, p) else null
        }
    }
    val scope = rememberCoroutineScope()
    fun save(list: List<Mix>) {
        scope.launch { store.putString(presetKey, list.joinToString("\n") { "${it.speed}|${it.pitch}|${it.name}" }) }
    }
    var name by rememberSaveable { mutableStateOf("") }
    var speed by rememberSaveable { mutableIntStateOf((playbackSpeed * 100).roundToInt()) }
    var tone by rememberSaveable { mutableIntStateOf((pitch * 100).roundToInt()) }
    fun applyMix(s: Int, p: Int) {
        speed = s
        tone = p
        onSet(s / 100f, p / 100f)
    }
    SettingSheet(title = "Velocidade e tom", onDismiss = onDismiss) {
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).animateContentSize(),
            verticalArrangement = Arrangement.spacedBy(10.dp)) {
            RatioCard("Velocidade", speed, 20) { applyMix(it, tone) }
            RatioCard("Tom", tone, 50) { applyMix(speed, it) }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Meus presets", Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
                TextButton(onClick = { applyMix(100, 100) }) { Text("Restaurar 1×") }
            }
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(name, { name = it.filterNot { c -> c.isISOControl() }.take(32) },
                    Modifier.weight(1f), singleLine = true, label = { Text("Nome do preset") },
                    shape = RoundedCornerShape(16.dp))
                val exists = presets.any { it.name == name.trim() }
                Button(enabled = name.isNotBlank(), onClick = {
                    save(listOf(Mix(name.trim(), speed, tone)) + presets.filterNot { it.name == name.trim() })
                    name = ""
                }) { Text(if (exists) "Atualizar" else "Salvar") }
            }
            presets.forEach { mix ->
                Row(verticalAlignment = Alignment.CenterVertically) {
                    FilledTonalButton(onClick = { applyMix(mix.speed, mix.pitch) }, modifier = Modifier.weight(1f),
                        shape = RoundedCornerShape(16.dp)) {
                        Column(Modifier.fillMaxWidth()) {
                            Text(mix.name)
                            Text("${ratio(mix.speed)}  ·  Tom ${ratio(mix.pitch)}", style = MaterialTheme.typography.bodySmall)
                        }
                    }
                    TextButton(onClick = { save(presets - mix) }) { Text("Excluir") }
                }
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
private fun RatioCard(title: String, value: Int, min: Int, change: (Int) -> Unit) {
    var preview by remember { mutableStateOf<Int?>(null) }
    Surface(shape = RoundedCornerShape(22.dp), color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = .55f)) {
        Column(Modifier.padding(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(title, Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
                Text(ratio(preview ?: value), color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleLarge)
            }
            Slider((preview ?: value).toFloat(), { preview = (it / 2).roundToInt() * 2 },
                onValueChangeFinished = { preview?.let(change); preview = null },
                valueRange = min.toFloat()..200f, steps = (200 - min) / 2 - 1)
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                listOf(-20, -2, 2, 20).forEach { delta ->
                    FilledTonalButton(modifier = Modifier.weight(1f), contentPadding = PaddingValues(0.dp),
                        shape = RoundedCornerShape(12.dp), enabled = if (delta > 0) value < 200 else value > min,
                        onClick = { change((value + delta).coerceIn(min, 200)) }) {
                        Text((if (delta > 0) "+" else "−") + ratio(kotlin.math.abs(delta)).dropLast(1))
                    }
                }
            }
        }
    }
}
