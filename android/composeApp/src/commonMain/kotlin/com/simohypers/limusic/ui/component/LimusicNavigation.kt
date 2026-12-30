package com.simohypers.limusic.ui.component

import com.simohypers.limusic.ui.screen.player.content.vyseGlass
import com.styropyr0.prismal.PrismalBackdrop
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarDefaults
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.navigation.NavController
import androidx.navigation.NavDestination
import androidx.navigation.NavDestination.Companion.hasRoute
import com.simohypers.limusic.extension.greyScale
import com.simohypers.limusic.ui.navigation.destination.home.SettingsDestination
import com.simohypers.limusic.ui.theme.typo
import kotlin.reflect.KClass
import limusic.composeapp.generated.resources.Res
import limusic.composeapp.generated.resources.mono
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.stringResource

/** Position of [destination] in [tabs], or -1 when it is not one of them. */
fun limusicTabIndex(
    destination: NavDestination,
    tabs: List<BottomNavScreen>,
): Int = tabs.indexOfFirst { destination.hasRoute(it.destination::class) }

/**
 * Opens a tab the way tapping it does. A tab opened with a plain navigate (an app link) sits on
 * Home's stack, and the next Home tap then saves and restores it straight back.
 */
fun NavController.navigateToTab(destination: Any) =
    navigate(destination) {
        popUpTo(graph.startDestinationId) { saveState = true }
        launchSingleTop = true
        restoreState = true
    }

/**
 * The bottom tabs, the user's [tabs] in their order. The tab you are in is the last tab on the back
 * stack, so it stays lit on the album or artist pages opened from it. Tapping it there goes back to
 * the tab's root; tapping it on the root calls [onReselect] (scroll to top or refresh). [compact] is
 * the "Compact navigation bar" setting: icons only, centred in a 56dp bar. Off, the bar keeps
 * Material's own 80dp and labels.
 */
@Composable
fun LimusicNavigationBar(
    backdrop: PrismalBackdrop? = null,
    navController: NavController,
    tabs: List<BottomNavScreen>,
    modifier: Modifier = Modifier,
    compact: Boolean = false,
    onReselect: (KClass<*>) -> Unit = {},
) {
    val (currentTab, onTabClick) = rememberTabClicks(navController, tabs, onReselect)
    val position = animateFloatAsState(currentTab.coerceAtLeast(0).toFloat(),
        androidx.compose.animation.core.tween(460), label = "tabLens")
    val trail = animateFloatAsState(currentTab.coerceAtLeast(0).toFloat(),
        androidx.compose.animation.core.tween(530), label = "tabTrailingEdge")
    val accent = MaterialTheme.colorScheme.primary
    val inset = NavigationBarDefaults.windowInsets.asPaddingValues().calculateBottomPadding()
    Column(modifier.vyseGlass(26.dp, MaterialTheme.colorScheme.surface.copy(alpha = 0.78f), backdrop)) {
        NavigationBar(
            // NavigationBar pads itself by the system inset, so its height has to include it.
            modifier =
                (if (compact) Modifier.height(CompactBarHeight + inset) else Modifier).drawBehind {
                    if (currentTab !in tabs.indices) return@drawBehind
                    val cell = size.width / tabs.size
                    val center = (position.value + 0.5f) * cell
                    val x = if (layoutDirection == LayoutDirection.Rtl) size.width - center else center
                    val w = (cell * 0.78f + kotlin.math.abs(position.value - trail.value) * cell * 0.34f).coerceAtMost(cell * 1.24f)
                    val h = (size.height - inset.toPx() - 10.dp.toPx()).coerceAtLeast(0f)
                    drawRoundRect(accent.copy(alpha = 0.16f), Offset(x - w / 2f, 5.dp.toPx()), Size(w, h), CornerRadius(h * 0.31f))
                    drawRoundRect(
                        brush = androidx.compose.ui.graphics.Brush.verticalGradient(
                            listOf(androidx.compose.ui.graphics.Color.White.copy(alpha = 0.48f),
                                androidx.compose.ui.graphics.Color.White.copy(alpha = 0.04f),
                                accent.copy(alpha = 0.28f)), startY = 5.dp.toPx(), endY = h),
                        topLeft = Offset(x - w / 2f, 5.dp.toPx()), size = Size(w, h),
                        cornerRadius = CornerRadius(h * 0.31f),
                        style = androidx.compose.ui.graphics.drawscope.Stroke(1.dp.toPx()),
                    )
                },
            containerColor = androidx.compose.ui.graphics.Color.Transparent,
            tonalElevation = 0.dp,
        ) {
            tabs.forEachIndexed { index, tab ->
                val selected = index == currentTab
                val emphasis = animateFloatAsState(if (selected) 1f else 0f,
                    spring(dampingRatio = 0.54f, stiffness = 340f), label = "tabIcon")
                NavigationBarItem(
                    selected = selected,
                    onClick = { onTabClick(index) },
                    // Without its label the icon names the tab, for screen readers.
                    icon = {
                        Icon(tab.icon, contentDescription = if (compact) stringResource(tab.title) else null,
                            modifier = Modifier.graphicsLayer {
                                // The travelling lens also lifts the intermediate icons.
                                val proximity = (1f - kotlin.math.abs(position.value - index)).coerceIn(0f, 1f)
                                scaleX = 1f + proximity * 0.15f + emphasis.value * 0.025f
                                scaleY = scaleX
                                translationY = -3.dp.toPx() * proximity
                            })
                    },
                    label =
                        if (compact) {
                            null
                        } else {
                            { Text(stringResource(tab.title), style = typo().bodySmall, maxLines = 1, overflow = TextOverflow.Ellipsis) }
                        },
                    colors =
                        NavigationBarItemDefaults.colors(
                            selectedIconColor = MaterialTheme.colorScheme.primary,
                            selectedTextColor = MaterialTheme.colorScheme.onSurface,
                            indicatorColor = androidx.compose.ui.graphics.Color.Transparent,
                            unselectedIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
                            unselectedTextColor = MaterialTheme.colorScheme.onSurfaceVariant,
                        ),
                )
            }
        }
    }
}

/**
 * The lit tab in [tabs] (-1 for none) and what tapping the tab at an index does. The tab you are in
 * is the last tab on the back stack, so it stays lit on the album or artist pages opened from it.
 * Tapping it there goes back to the tab's root; tapping it on the root calls [onReselect].
 */
@Composable
private fun rememberTabClicks(
    navController: NavController,
    tabs: List<BottomNavScreen>,
    onReselect: (KClass<*>) -> Unit,
): Pair<Int, (Int) -> Unit> {
    val backStack by navController.currentBackStack.collectAsState()
    val tabEntry = backStack.indexOfLast { limusicTabIndex(it.destination, tabs) >= 0 }
    val stackTab = backStack.getOrNull(tabEntry)?.destination?.let { limusicTabIndex(it, tabs) } ?: -1
    // Settings and the pages opened from it belong to no tab, so none is lit there.
    val inSettings = backStack.indexOfLast { it.destination.hasRoute(SettingsDestination::class) } > tabEntry
    val currentTab = if (inSettings) -1 else stackTab
    val onTabRoot = backStack.lastOrNull()?.destination?.let { limusicTabIndex(it, tabs) } == currentTab
    return currentTab to { index ->
        val tab = tabs[index]
        if (index == currentTab && onTabRoot) {
            onReselect(tab.destination::class)
        } else if (index == stackTab) {
            // Restoring this tab's saved stack would bring the same page back, so pop to its root.
            navController.popBackStack(tab.destination, inclusive = false)
        } else {
            navController.navigateToTab(tab.destination)
        }
    }
}

/**
 * The bottom tabs stood on their side, for wide windows (a phone in landscape): the same [tabs] in
 * the same order, lit and tapped the same way as [LimusicNavigationBar].
 */
@Composable
fun LimusicNavigationRail(
    navController: NavController,
    tabs: List<BottomNavScreen>,
    onReselect: (KClass<*>) -> Unit = {},
) {
    val (currentTab, onTabClick) = rememberTabClicks(navController, tabs, onReselect)
    NavigationRail {
        Spacer(Modifier.height(16.dp))
        Box(
            Modifier
                .padding(horizontal = 16.dp)
                .size(48.dp)
                .clip(CircleShape)
                .background(MaterialTheme.colorScheme.surfaceContainerHighest),
            contentAlignment = Alignment.Center,
        ) {
            Image(
                painter = painterResource(Res.drawable.mono),
                contentDescription = null,
                modifier = Modifier.height(32.dp).clip(CircleShape),
            )
        }
        Spacer(Modifier.weight(1f))
        tabs.forEachIndexed { index, tab ->
            val selected = index == currentTab
            NavigationRailItem(
                selected = selected,
                onClick = { onTabClick(index) },
                icon = { Icon(tab.icon, contentDescription = null) },
                label = {
                    Text(
                        stringResource(tab.title),
                        style = if (selected) typo().bodySmall else typo().bodySmall.greyScale(),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                },
            )
        }
        Spacer(Modifier.height(32.dp))
    }
}

// Each item holds itself at M3's 80dp unless the bar caps it. With no label, 56dp centres the
// icon and its 32dp indicator with 12dp either side.
private val CompactBarHeight = 56.dp

/**
 * The top bar Home and Library share: the title on the left, the tab's own [actions] on the right. Draws below the status bar and nothing behind itself, so the screen decides the ground.
 */
@Composable
fun LimusicTabTopBar(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    actions: @Composable RowScope.() -> Unit = {},
) {
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .statusBarsPadding()
                .height(64.dp)
                .padding(start = 16.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                text = title,
                style = typo().titleLarge,
                color = MaterialTheme.colorScheme.onBackground,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (subtitle != null) {
                Text(text = subtitle, style = typo().bodySmall, maxLines = 1)
            }
        }
        actions()
    }
}
