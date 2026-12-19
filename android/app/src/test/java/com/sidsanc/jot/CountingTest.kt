package com.sidsanc.jot

import org.junit.Assert.assertEquals
import org.junit.Test

class CountingTest {
    @Test
    fun `a count is written in digits`() {
        assertEquals("1 2 3 4 5 6 7 8 9 10", counted("one two three four five six seven eight nine ten"))
        assertEquals("1 2 3 4 5 6 7 8 9 10.", counted("One two three four five six seven eight nine ten."))
        assertEquals("Count 10, 9, 8, 7.", counted("Count ten, nine, eight, seven."))
        assertEquals("1, 2 3 4 5", counted("1, 2 three four five"))
        assertEquals("19 20 21 22", counted("nineteen twenty twenty-one twenty two"))
    }

    @Test
    fun `a number on its own stays as it was said`() {
        for (text in listOf("One of them is late.", "I have two.", "Number three.", "Two or three days.", "twenty one", "no one knows"))
            assertEquals(text, counted(text))
    }

    @Test
    fun `digits the service wrote are left alone`() {
        for (text in listOf("Call me at 555-1234.", "It costs $350", "Meet at 4:30.", "Testing 1-2-3.", "It was 1,000 people", "3.5 one"))
            assertEquals(text, counted(text))
    }
}
