package com.simohypers.limusic.ui.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.graphics.vector.rememberVectorPainter
import com.simohypers.limusic.ui.icon.LimusicIcons
import com.simohypers.limusic.ui.icon.Movie
import com.simohypers.limusic.ui.theme.LocalForceDarkText
import com.simohypers.limusic.ui.theme.LocalIsDarkTheme
import limusic.composeapp.generated.resources.Res
import limusic.composeapp.generated.resources.app_icon
import org.jetbrains.compose.resources.painterResource

/** Missing artwork uses the desktop mark, or its video glyph for a video thumbnail. */
@Composable
fun rememberHolderPainter(isVideo: Boolean = false): Painter {
    val dark = LocalForceDarkText.current || LocalIsDarkTheme.current
    val symbol = if (isVideo) rememberVectorPainter(LimusicIcons.Movie) else painterResource(Res.drawable.app_icon)
    return remember(dark, symbol, isVideo) {
        val colors = if (dark) {
            listOf(Color(0xFF383345), Color(0xFF1E1B28), Color(0xFF15151B))
        } else {
            listOf(Color(0xFFFAF9FF), Color(0xFFEAE7F4), Color(0xFFDFDFE8))
        }
        val background = Brush.linearGradient(colors)
        val tint = when {
            !dark -> ColorFilter.tint(Color(0xFF59536F))
            isVideo -> ColorFilter.tint(Color.White)
            else -> null
        }
        object : Painter() {
            override val intrinsicSize = if (isVideo) Size(640f, 360f) else Size(512f, 512f)

            override fun DrawScope.onDraw() {
                drawRect(background)
                val edge = size.minDimension * if (isVideo) 0.34f else 0.50f
                translate((size.width - edge) / 2, (size.height - edge) / 2) {
                    with(symbol) {
                        draw(Size(edge, edge), alpha = if (dark) 0.72f else 0.48f, colorFilter = tint)
                    }
                }
            }
        }
    }
}
