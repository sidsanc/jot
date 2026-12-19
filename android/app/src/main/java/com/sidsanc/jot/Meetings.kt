// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

import androidx.compose.runtime.mutableStateListOf
import java.time.LocalDate
import java.time.LocalDateTime

/** Something said, [at] seconds into the meeting. */
internal data class Said(val at: Int, val words: String)

/**
 * One recorded meeting. [notes] is null when they couldn't be written; a line in it that starts with "## " is a heading.
 * [audioBytes] is null once the recording is deleted.
 */
internal data class Meeting(
    val id: Long,
    val name: String,
    val at: LocalDateTime,
    val seconds: Int,
    val transcript: List<Said>,
    val notes: String?,
    val audioBytes: Long?,
)

/** Where the Meetings page gets its meetings. Like [Takes], the engine will stand behind this. */
internal interface Meetings {
    /** Newest first. Compose watches it. */
    val all: List<Meeting>
    fun rename(id: Long, name: String)
    fun retryNotes(id: Long)
    fun deleteAudio(id: Long)
    fun delete(id: Long)
    fun clear()
}

internal object NoMeetings : Meetings {
    override val all = emptyList<Meeting>()
    override fun rename(id: Long, name: String) = Unit
    override fun retryNotes(id: Long) = Unit
    override fun deleteAudio(id: Long) = Unit
    override fun delete(id: Long) = Unit
    override fun clear() = Unit
}

/** Made-up meetings for building the screens. Nobody recorded them, and there is no audio. */
internal class SampleMeetings(today: LocalDate = LocalDate.now()) : Meetings {
    override val all = mutableStateListOf(
        Meeting(
            1, "Design review", today.minusDays(1).atTime(14, 0), 42 * 60 + 18,
            listOf(
                Said(0, "Let's start with the button. It moved closer to the edge last week."),
                Said(42, "Does it ever cover the keyboard?"),
                Said(65, "No. It stays above the keys, even after you drag it."),
                Said(91, "And it only shows while a field is selected?"),
                Said(108, "Yes, like a keyboard."),
            ),
            "## Decisions\nThe button stays on the edge where you leave it.\nIt never covers the keyboard.\n" +
                "## To do\nTry the button in a full-screen chat.\nCheck the glow over a light chat.",
            38_000_000,
        ),
        Meeting(
            2, "Weekly sync", today.minusDays(3).atTime(10, 0), 31 * 60 + 5,
            listOf(
                Said(0, "Morning. Two things today, the build and the release date."),
                Said(19, "The build is green since yesterday."),
                Said(34, "Good. Then we keep Friday."),
            ),
            null, 28_000_000,
        ),
        Meeting(
            3, "Planning", today.minusDays(9).atTime(16, 30), 64 * 60 + 40,
            listOf(Said(0, "What has to be in the first version?"), Said(3_725, "Then that's the list.")),
            "## Decisions\nDictation first, meetings after it.", null,
        ),
    )

    override fun rename(id: Long, name: String) = change(id) { it.copy(name = name.trim()) }
    override fun retryNotes(id: Long) = change(id) { it.copy(notes = "## Decisions\nThe release stays on Friday.") }
    override fun deleteAudio(id: Long) = change(id) { it.copy(audioBytes = null) }
    override fun clear() = all.clear()

    override fun delete(id: Long) {
        all.removeAll { it.id == id }
    }

    private fun change(id: Long, to: (Meeting) -> Meeting) {
        val at = all.indexOfFirst { it.id == id }
        if (at >= 0) all[at] = to(all[at])
    }
}

/** A line of notes, and whether it is a heading. */
internal data class NoteLine(val text: String, val heading: Boolean)

internal fun noteLines(notes: String) = notes.lines().filter { it.isNotBlank() }.map { NoteLine(it.removePrefix("## ").trim(), it.startsWith("## ")) }

/** 42:18, or 1:04:40 from an hour up. */
internal fun length(seconds: Int): String {
    val rest = "%02d:%02d".format(seconds / 60 % 60, seconds % 60)
    return if (seconds >= 3600) "${seconds / 3600}:$rest" else rest
}
