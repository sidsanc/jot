package com.sidsanc.jot

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BooksTest {
    private val books = sampleBooks()

    @Test
    fun `words stay in order when one is added or edited`() {
        books.saveWord(" Linear ")
        books.saveWord("Grpc", old = "gRPC")
        assertEquals(listOf("Grpc", "J.O.T", "Kubernetes", "Linear", "Priya Raghavan", "Roboto", "WinUI"), books.words.toList())
    }

    @Test
    fun `the same word twice is caught, a new spelling is not`() {
        assertTrue(books.hasWord("gRPC "))
        assertFalse(books.hasWord("GRPC"))
        assertFalse(books.hasWord("gRPC", except = "gRPC"))
    }

    @Test
    fun `a phrase can belong to one snippet`() {
        val signOff = books.snippets[1]
        assertTrue(books.hasPhrase("Sign Off"))
        assertFalse(books.hasPhrase("Sign Off", except = signOff))
        books.saveSnippet(Snippet("sign off", "Best,\nSam"), old = signOff)
        assertEquals("Best,\nSam", books.snippets[1].text)
        assertEquals(4, books.snippets.size)
    }
}
