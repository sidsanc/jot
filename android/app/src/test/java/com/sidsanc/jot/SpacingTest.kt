package com.sidsanc.jot

import org.junit.Assert.assertEquals
import org.junit.Test

class SpacingTest {
    @Test
    fun `a word or a full stop gets a space after it`() {
        assertEquals(" Hi how are you", spaced("i", "Hi how are you"))
        assertEquals(" Can you check?", spaced(".", "Can you check?"))
    }

    @Test
    fun `nothing is added where none is needed`() {
        for (before in listOf("", " ", "\n", "(", "@")) assertEquals("Hi", spaced(before, "Hi"))
        assertEquals(", and then", spaced("i", ", and then"))
    }

    @Test
    fun `an app that won't say gets the space at the end`() {
        assertEquals("Hi ", spaced(null, "Hi"))
    }
}
