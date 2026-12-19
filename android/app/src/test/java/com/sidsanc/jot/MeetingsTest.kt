package com.sidsanc.jot

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

class MeetingsTest {
    private val meetings = SampleMeetings()

    @Test
    fun `deleting the audio keeps the transcript and the notes`() {
        val before = meetings.all[0]
        meetings.deleteAudio(before.id)
        assertEquals(before.copy(audioBytes = null), meetings.all[0])
    }

    @Test
    fun `a retry writes notes for that meeting only`() {
        val failed = meetings.all.single { it.notes == null }
        val others = meetings.all - failed
        meetings.retryNotes(failed.id)
        assertNotNull(meetings.all.single { it.id == failed.id }.notes)
        assertEquals(others, meetings.all.filter { it.id != failed.id })
        assertNull(failed.notes)
    }

    @Test
    fun `headings lose their marks`() {
        assertEquals(listOf(NoteLine("To do", true), NoteLine("Call Sam", false)), noteLines("## To do\n\nCall Sam\n"))
    }

    @Test
    fun `an hour gets its own place`() {
        assertEquals(listOf("00:00", "42:18", "1:00:00", "1:04:40"), listOf(0, 2538, 3600, 3880).map(::length))
    }
}
