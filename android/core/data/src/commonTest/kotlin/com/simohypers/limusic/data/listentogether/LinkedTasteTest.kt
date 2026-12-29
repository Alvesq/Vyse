package com.simohypers.limusic.data.listentogether

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import kotlin.test.assertNotEquals

class LinkedTasteTest {
    @Test
    fun channelMatchesDesktopAndNeverUsesALoginSecret() {
        assertEquals("2291333d6d3d2ef937f936ed565c56cbe4626660feeea2b1a5389c0b71d7710e", linkChannel(" @Listener ", null))
        assertEquals("", linkChannel("ga-cookiekey", null))
        assertEquals("", linkChannel("not-a-handle@example.org", null))
        assertNotEquals(linkChannel("", "12"), linkChannel("", "21"))
    }

    @Test
    fun removalsSurviveReconnectionAndOldReplies() {
        val like = LinkedTaste(listOf(Preference("abcdefghijk", 1, 10, "Artist")))
        val removal = LinkedTaste(listOf(Preference("abcdefghijk", 0, 11)))
        assertEquals(removal, like.merge(removal))
        assertEquals(removal, removal.merge(like))
        assertEquals(like, like.merge(like))
    }

    @Test
    fun desktopPacketIsBoundedAndPersonalizesExistingSuggestions() {
        val taste = LinkedTaste.parse(
            """{"kind":"sync_taste","ratings":[{"id":"abcdefghijk","value":1,"at_ms":23,"artist":"Band"},
               {"id":"LOCAL:/x","value":1,"at_ms":40}],"picks":[{"id":"12345678901","artist":"Group"}]}""",
        )
        assertEquals(1, taste.ratings.size)
        val score = taste.scorer()
        assertTrue(score("abcdefghijk", "Band") > score("other", "band"))
        assertTrue(score("other", "band") > score("other", "unknown"))
        assertTrue(score("12345678901", "Group") > score("other", "unknown"))
        assertEquals(24, LinkedTaste(picks = (1..100).map { Pick(it.toString().padStart(11, '0')) }).bounded().picks.size)
    }
}
