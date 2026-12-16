package com.sidsanc.jot

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.LocalDate

class TakesTest {
    private val takes = SampleTakes(LocalDate.of(2026, 12, 16))

    @Test
    fun `search looks at words and app names in any case`() {
        assertEquals(listOf(1L), takes.all.matching(" PRIYA ").map { it.id })
        assertEquals(listOf(2L), takes.all.matching("slack").map { it.id })
        assertTrue(takes.all.matching("invoice").isEmpty())
        assertEquals(5, takes.all.matching("  ").size)
    }

    @Test
    fun `a deleted take is gone and the rest keep their order`() {
        takes.delete(2)
        assertEquals(listOf(1L, 3L, 4L, 5L), takes.all.map { it.id })
    }

    @Test
    fun `words are counted by the spaces between them`() {
        assertEquals(5, countWords(" on my  way,\ntwo minutes "))
        assertEquals(0, countWords("  "))
    }
}
