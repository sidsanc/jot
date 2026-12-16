// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

import androidx.compose.runtime.mutableStateListOf
import java.time.LocalDate
import java.time.LocalDateTime

/** One dictation, as History shows it. */
internal data class Take(val id: Long, val at: LocalDateTime, val app: String, val words: String, val seconds: Int, val copied: Boolean = false)

/** Where History gets its takes. The engine will stand behind this; until then there are only samples. */
internal interface Takes {
    /** Newest first. Compose watches it. */
    val all: List<Take>
    fun delete(id: Long)
    fun clear()
}

/** Made-up takes for building the screens. Nobody dictated them. */
internal class SampleTakes(today: LocalDate = LocalDate.now()) : Takes {
    override val all = mutableStateListOf(
        Take(1, today.atTime(9, 41), "Gmail", "Hi Priya, the Android build is ready for review on Friday. Notes are in the deck.", 12),
        Take(2, today.atTime(9, 37), "Slack", "on my way, two minutes", 3),
        Take(3, today.atTime(9, 20), "Keep", "check the empty transcript before typing", 5),
        Take(4, today.atTime(9, 2), "Chrome", "best mechanical keyboard for rsi", 4, copied = true),
        Take(5, today.minusDays(1).atTime(17, 12), "Teams", "Sounds good, see you at ten.", 4),
    )

    override fun delete(id: Long) {
        all.removeAll { it.id == id }
    }

    override fun clear() = all.clear()
}

internal object NoTakes : Takes {
    override val all = emptyList<Take>()
    override fun delete(id: Long) = Unit
    override fun clear() = Unit
}

/** Takes whose words or app contain [query], whatever the case. */
internal fun List<Take>.matching(query: String): List<Take> {
    val q = query.trim()
    return if (q.isEmpty()) this else filter { it.words.contains(q, ignoreCase = true) || it.app.contains(q, ignoreCase = true) }
}

internal fun countWords(text: String) = text.split(Regex("\\s+")).count { it.isNotEmpty() }
