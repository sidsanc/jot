package com.sidsanc.jot

import android.speech.SpeechRecognizer
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DictationTest {
    @Test
    fun `words on both sides of a pause are joined with one space`() {
        val take = Dictation(0)
        take.settle("the meeting", 1_000)
        take.settle(null, 3_000)
        take.guessed("moved to", 4_000)
        assertEquals("the meeting moved to", take.words)
        take.settle("moved to three", 5_000)
        assertEquals("the meeting moved to three", take.words)
    }

    @Test
    fun `phrases handed over in one session are all kept`() {
        val take = Dictation(0)
        take.guessed("hey hi", 500)
        take.settle("hey hi", 900)
        take.guessed("how are", 7_000)
        take.settle("how are you doing", 8_000)
        take.settle(null, 9_000)
        assertEquals("hey hi how are you doing", take.words)
    }

    @Test
    fun `a session that fails keeps its last guess`() {
        val take = Dictation(0)
        take.guessed("on my way", 500)
        take.settle(null, 900)
        assertEquals("on my way", take.words)
    }

    @Test
    fun `it goes on through pauses until a tap or thirty seconds without words`() {
        val take = Dictation(0)
        take.settle("one", 10_000)
        take.settle(null, 35_000)
        assertTrue(take.goesOn(39_999))
        assertFalse(take.goesOn(40_000))
        take.settle("two", 41_000)
        assertTrue(take.goesOn(42_000))
        take.stopped = true
        assertFalse(take.goesOn(42_000))
    }

    @Test
    fun `only silence counts as heard nothing`() {
        assertNull(Trouble.of(SpeechRecognizer.ERROR_NO_MATCH, false, canDownload = true))
        assertNull(Trouble.of(SpeechRecognizer.ERROR_SPEECH_TIMEOUT, false, canDownload = true))
        assertNull(Trouble.of(SpeechRecognizer.ERROR_CLIENT, true, canDownload = true))
        assertEquals(Trouble.Other, Trouble.of(SpeechRecognizer.ERROR_CLIENT, false, canDownload = true))
        assertEquals(Trouble.Missing, Trouble.of(SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE, false, canDownload = true))
        assertEquals(Trouble.Language, Trouble.of(SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE, false, canDownload = false))
        assertEquals(Trouble.Language, Trouble.of(SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED, false, canDownload = true))
        assertEquals(Trouble.Connection, Trouble.of(SpeechRecognizer.ERROR_NETWORK, true, canDownload = true))
    }
}
