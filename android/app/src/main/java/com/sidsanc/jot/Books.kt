// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

import androidx.compose.runtime.mutableStateListOf

/** Say [phrase] alone, and [text] is typed. */
internal data class Snippet(val phrase: String, val text: String)

/** The user's own words and snippets. Like [Takes], the engine will stand behind this. */
internal interface Books {
    val words: List<String>
    val snippets: List<Snippet>

    /** Adds [word], in place of [old] if it is an edit. */
    fun saveWord(word: String, old: String? = null)
    fun deleteWord(word: String)
    fun saveSnippet(snippet: Snippet, old: Snippet? = null)
    fun deleteSnippet(snippet: Snippet)
    fun clear()
}

/** Kept in memory only, and not used by dictation yet. */
internal class MemoryBooks(words: List<String> = emptyList(), snippets: List<Snippet> = emptyList()) : Books {
    override val words = mutableStateListOf<String>().apply { addAll(words) }
    override val snippets = mutableStateListOf<Snippet>().apply { addAll(snippets) }

    override fun saveWord(word: String, old: String?) {
        words.remove(old)
        words.add(word.trim())
        words.sortWith(String.CASE_INSENSITIVE_ORDER)
    }

    override fun deleteWord(word: String) {
        words.remove(word)
    }

    override fun saveSnippet(snippet: Snippet, old: Snippet?) {
        val at = snippets.indexOf(old)
        val clean = Snippet(snippet.phrase.trim(), snippet.text.trim())
        if (at >= 0) snippets[at] = clean else snippets.add(0, clean)
    }

    override fun deleteSnippet(snippet: Snippet) {
        snippets.remove(snippet)
    }

    override fun clear() {
        words.clear()
        snippets.clear()
    }
}

/** Whether another entry already has [word]. Case counts here: the dictionary is about spelling. */
internal fun Books.hasWord(word: String, except: String? = null) = words.any { it != except && it == word.trim() }

/** Whether another snippet already has [phrase]. Nobody speaks in capitals, so case doesn't count. */
internal fun Books.hasPhrase(phrase: String, except: Snippet? = null) =
    snippets.any { it != except && it.phrase.equals(phrase.trim(), ignoreCase = true) }

internal fun sampleBooks() = MemoryBooks(
    listOf("gRPC", "J.O.T", "Kubernetes", "Priya Raghavan", "Roboto", "WinUI"),
    listOf(
        Snippet("my address", "221 Example Street, Springfield"),
        Snippet("sign off", "Thanks, Sam"),
        Snippet("standup", "Yesterday:\nToday:\nBlockers:"),
        Snippet("meeting link", "https://meet.example.com/sam"),
    ),
)
