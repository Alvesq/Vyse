package com.simohypers.limusic.ui.icon

import androidx.compose.ui.graphics.vector.ImageVector
import com.simohypers.limusic.domain.mediaservice.handler.ControlState

val LimusicIcons.DynamicShuffle: ImageVector get() = VyseIcons.DynamicShuffleIcon

val LimusicIcons.Suggested: ImageVector get() = VyseIcons.SuggestedIcon

val ControlState.shuffleIcon: ImageVector get() = if (isDynamicShuffle) LimusicIcons.DynamicShuffle else LimusicIcons.Shuffle
