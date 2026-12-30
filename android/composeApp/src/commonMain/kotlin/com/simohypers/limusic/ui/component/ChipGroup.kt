package com.simohypers.limusic.ui.component

import androidx.compose.foundation.layout.size
import androidx.compose.animation.core.animateRectAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.unit.toSize
import androidx.compose.material3.ElevatedFilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private val LocalLens = androidx.compose.runtime.compositionLocalOf<androidx.compose.runtime.MutableState<androidx.compose.ui.geometry.Rect?>?> { null }

// Coordinates belong to the scrollable row, so the lens travels with it in either layout direction.
@Composable
internal fun CorridorRow(
    modifier: Modifier = Modifier,
    horizontalArrangement: Arrangement.Horizontal = Arrangement.Start,
    verticalAlignment: Alignment.Vertical = Alignment.CenterVertically,
    content: @Composable RowScope.() -> Unit,
) {
    val lens = remember { mutableStateOf<Rect?>(null) }
    val target = lens.value
    val tint = MaterialTheme.colorScheme.primary
    val frame = if (target != null) animateRectAsState(target, tween(420), label = "categoryLens") else null
    CompositionLocalProvider(LocalLens provides lens) {
        Row(modifier.drawBehind {
            val r = frame?.value ?: return@drawBehind
            val corners = CornerRadius(r.height * 0.34f)
            drawRoundRect(tint.copy(alpha = 0.20f), r.topLeft, r.size, corners)
            drawRoundRect(
                Brush.verticalGradient(listOf(Color.White.copy(alpha = 0.64f), tint.copy(alpha = 0.28f), tint.copy(alpha = 0.66f)),
                    startY = r.top, endY = r.bottom),
                r.topLeft, r.size, corners, style = Stroke(1.dp.toPx()),
            )
        }, horizontalArrangement, verticalAlignment, content)
    }
}

@Composable
fun Chip(
    isAnimated: Boolean = false,
    isSelected: Boolean = false,
    text: String,
    // Shown in both states, so unlike a check mark it never changes the chip's width on a tap.
    icon: ImageVector? = null,
    onClick: () -> Unit,
) {
    val lens = LocalLens.current
    var bounds by remember { mutableStateOf<Rect?>(null) }
    if (lens != null && isSelected) {
        val measured = bounds
        SideEffect { if (measured != null) lens.value = measured }
        DisposableEffect(lens) { onDispose { if (lens.value == bounds) lens.value = null } }
    }
    Box(if (lens == null) Modifier else Modifier.onGloballyPositioned {
        bounds = Rect(it.positionInParent(), it.size.toSize())
    }) {
    InfiniteBorderAnimationView(
        isAnimated = isAnimated && isSelected,
        brush = Brush.sweepGradient(listOf(Color.Gray, Color.White)),
        backgroundColor = Color.Transparent,
        contentPadding = 0.dp,
        borderWidth = 1.dp,
        shape = RoundedCornerShape(11.dp),
        oneCircleDurationMillis = 2500,
    ) {
        CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
            ElevatedFilterChip(
                shape = RoundedCornerShape(11.dp),
                // No shadow. An unselected chip has no fill, and a drop shadow under a see-through
                // shape shows THROUGH it as a dark ring instead of sitting behind it. Naming
                // `elevation` alone is enough: pressed, focused and hovered all default to it.
                elevation = FilterChipDefaults.elevatedFilterChipElevation(elevation = 0.dp),
                colors =
                    FilterChipDefaults.elevatedFilterChipColors(
                        containerColor = Color.Transparent,
                        selectedContainerColor = if (lens == null) MaterialTheme.colorScheme.primary else Color.Transparent,
                        labelColor = MaterialTheme.colorScheme.onSurfaceVariant,
                        // `primary` is a pale #B2C5FF on the dark theme, so the label has to be its
                        // matching `on` token — a hand-picked white would read on one theme and
                        // vanish on the other.
                        selectedLabelColor = if (lens == null) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
                        iconColor = MaterialTheme.colorScheme.onSurfaceVariant,
                        selectedLeadingIconColor = if (lens == null) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
                    ),
                onClick = { onClick.invoke() },
                label = {
                    Text(text, maxLines = 1)
                },
                leadingIcon = icon?.let { { Icon(it, contentDescription = null, modifier = Modifier.size(18.dp)) } },
                border =
                    FilterChipDefaults.filterChipBorder(
                        enabled = true,
                        selected = isSelected,
                        selectedBorderColor = Color.Transparent,
                        // outlineVariant, per M3's Aug 2024 chip update: a softer stroke than outline.
                        borderColor = MaterialTheme.colorScheme.outlineVariant,
                    ),
                selected = isSelected,
            )
        }
    }
    }
}
