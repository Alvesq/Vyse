package com.simohypers.limusic.ui.screen.player.content

import kotlin.test.Test
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class LyricsGestureTest {
    @Test
    fun onlyIntentionalUpwardGesturesOpenLyrics() {
        assertTrue(isLyricsSwipe(3f, -48f, 48f))
        assertFalse(isLyricsSwipe(2f, -47f, 48f))
        assertFalse(isLyricsSwipe(60f, -54f, 48f))
        assertFalse(isLyricsSwipe(-130f, -55f, 48f))
        assertFalse(isLyricsSwipe(0f, 98f, 48f))
    }
}
