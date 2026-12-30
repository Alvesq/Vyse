package com.simohypers.limusic.ui.screen.player.content

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.changedToUpIgnoreConsumed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import kotlin.math.abs

internal fun isLyricsSwipe(dx: Float, dy: Float, threshold: Float): Boolean =
    dy <= -threshold && -dy > abs(dx) * 1.25f

// Lock direction once, before the bottom sheet can claim an upward motion.
// The pager, seek bars and sheet keep sideways and downward gestures.
internal fun Modifier.swipeToLyrics(enabled: Boolean = true, open: () -> Unit): Modifier =
    if (!enabled) this else pointerInput(Unit) {
        val threshold = 48.dp.toPx()
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
            var claimed = false
            while (true) {
                val change = awaitPointerEvent(PointerEventPass.Initial).changes.singleOrNull() ?: break
                if (change.id != down.id || change.isConsumed) break
                val delta = change.position - down.position
                val dy = delta.y
                if (change.changedToUpIgnoreConsumed()) {
                    if (claimed && isLyricsSwipe(delta.x, dy, threshold)) open()
                    break
                }
                if (!claimed && delta.getDistance() > viewConfiguration.touchSlop) {
                    if (!isLyricsSwipe(delta.x, dy, viewConfiguration.touchSlop)) break
                    claimed = true
                }
                if (claimed) change.consume()
            }
        }
    }

internal val LocalLyricsLock = androidx.compose.runtime.staticCompositionLocalOf<androidx.compose.runtime.MutableState<Boolean>?> { null }

@androidx.compose.runtime.Composable
internal fun LockSheetForLyrics(active: Boolean) {
    val lock = LocalLyricsLock.current
    androidx.compose.runtime.DisposableEffect(lock, active) {
        if (active) lock?.value = true
        onDispose { if (active) lock?.value = false }
    }
}
