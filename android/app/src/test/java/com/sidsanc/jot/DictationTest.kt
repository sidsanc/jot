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
        assertNull(Trouble.of(SpeechRecognizer.ERROR_NO_MATCH, false))
        assertNull(Trouble.of(SpeechRecognizer.ERROR_SPEECH_TIMEOUT, false))
        assertNull(Trouble.of(SpeechRecognizer.ERROR_CLIENT, true))
        assertEquals(Trouble.Other, Trouble.of(SpeechRecognizer.ERROR_CLIENT, false))
        assertEquals(Trouble.Language, Trouble.of(SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE, false))
        assertEquals(Trouble.Connection, Trouble.of(SpeechRecognizer.ERROR_NETWORK, true))
    }
}
