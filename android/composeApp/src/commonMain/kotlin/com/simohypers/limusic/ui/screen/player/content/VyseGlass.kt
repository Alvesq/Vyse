package com.simohypers.limusic.ui.screen.player.content

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.remember
import com.simohypers.limusic.domain.manager.DataStoreManager
import org.koin.compose.koinInject
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import com.styropyr0.prismal.PrismalBackdrop
import com.styropyr0.prismal.drawPrismalGlass
import com.styropyr0.prismal.prismalGlassEffects
import com.styropyr0.prismal.shapes.PrismalRoundedRectangle
import androidx.compose.foundation.background
import androidx.compose.foundation.shape.RoundedCornerShape

internal val LocalPlayerBackdrop = staticCompositionLocalOf<PrismalBackdrop?> { null }

@Composable
internal fun Modifier.vyseGlass(
    radius: Dp,
    tint: Color,
    source: PrismalBackdrop? = LocalPlayerBackdrop.current,
): Modifier {
    val store = koinInject<DataStoreManager>()
    val mode = remember(store) { store.getString("vyse_glass") }.collectAsState(initial = null).value
    if (source == null || mode == "off") return clip(RoundedCornerShape(radius)).background(tint.copy(alpha = 0.95f))
    var contact by remember { mutableStateOf(Offset.Zero) }
    var touching by remember { mutableStateOf(false) }
    val intensity = animateFloatAsState(
        if (touching) 1f else 0f,
        spring(dampingRatio = 0.82f, stiffness = if (touching) 600f else 160f),
        label = "glassContact",
    )
    val surface = tint.copy(alpha = tint.alpha * if (mode == "clear") 0.45f else 0.76f)
    val rim = remember {
        Brush.linearGradient(listOf(Color.White.copy(alpha = 0.43f), Color.Transparent,
            Color.White.copy(alpha = 0.07f), Color.White.copy(alpha = 0.32f)))
    }
    val sheen = remember {
        Brush.verticalGradient(listOf(Color.White.copy(alpha = 0.085f), Color.Transparent,
            Color.Black.copy(alpha = 0.045f)))
    }
    val outline = PrismalRoundedRectangle(radius)
    return graphicsLayer {
        val pressure = intensity.value.coerceIn(0f, 1f)
        scaleX = 1f + pressure * 0.015f
        scaleY = 1f + pressure * 0.032f
    }.pointerInput(Unit) {
        // Observe the initial pass. Navigation, seek and vertical swipes own the gesture.
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
            contact = down.position
            touching = true
            try {
                while (true) {
                    val change = awaitPointerEvent(PointerEventPass.Initial).changes.firstOrNull { it.id == down.id } ?: break
                    if (!change.pressed) break
                    contact = change.position
                }
            } finally {
                touching = false
            }
        }
    }.border(androidx.compose.ui.unit.Dp(0.8f), rim, outline).drawPrismalGlass(
        backdrop = source,
        shape = { outline },
        effects = prismalGlassEffects(LocalDensity.current),
        onDrawSurface = {
            drawRect(surface)
            drawRect(sheen)
            if (intensity.value > 0.001f && size.minDimension > 0f) {
                drawRect(Brush.radialGradient(
                    listOf(Color.White.copy(alpha = 0.18f * intensity.value.coerceIn(0f, 1f)), Color.Transparent),
                    center = contact,
                    radius = size.minDimension * (0.95f + 0.7f * intensity.value.coerceIn(0f, 1f)),
                ))
            }
        },
    ).clip(outline)
}
