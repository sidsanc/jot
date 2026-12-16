// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import com.sidsanc.jot.Books
import com.sidsanc.jot.R
import com.sidsanc.jot.Snippet
import com.sidsanc.jot.hasPhrase
import com.sidsanc.jot.hasWord

/** A page's title, what it is for, and a mark on made-up content. */
@Composable
internal fun PageHead(title: String, sub: String? = null, sample: Boolean = false, back: (() -> Unit)? = null, end: @Composable () -> Unit = {}) {
    val c = LocalColours.current
    Column {
        Row(Modifier.fillMaxWidth().heightIn(min = 40.dp), verticalAlignment = Alignment.CenterVertically) {
            if (back != null) IconAct(Glyph.Back, stringResource(R.string.back), back, Modifier.offset(x = (-14).dp))
            Words(title, Type.title, Modifier.weight(1f).semantics { heading() })
            if (sample) Chip(stringResource(R.string.sample_data), c.warn)
            end()
        }
        if (sub != null) Words(sub, Type.small, Modifier.padding(top = 2.dp, bottom = 10.dp), c.muted)
    }
}

/** What is open on a page: nothing, a new entry, or an old one being changed. */
private sealed interface Open<out T> {
    data object New : Open<Nothing>
    data class Old<T>(val entry: T) : Open<T>
}

@Composable
internal fun Dictionary(books: Books, sample: Boolean) {
    var open by remember { mutableStateOf<Open<String>?>(null) }
    BookPage(
        stringResource(R.string.dictionary), stringResource(R.string.dictionary_body), sample, stringResource(R.string.add_word), { open = Open.New },
        books.words, { it }, stringResource(R.string.no_words), stringResource(R.string.no_words_more),
    ) { word ->
        Words(word, Type.body, Modifier.weight(1f).padding(vertical = 12.dp))
        RowMenu(word, { open = Open.Old(word) }, { books.deleteWord(word) })
    }
    open?.let { now ->
        val old = (now as? Open.Old)?.entry
        val word = rememberTextFieldState(old.orEmpty())
        val text = word.text.toString()
        val taken = books.hasWord(text, except = old)
        Sheet(stringResource(if (old == null) R.string.add_word else R.string.edit_word), { open = null }) {
            Field(word, stringResource(R.string.dictionary), wrong = if (taken) stringResource(R.string.have_word) else null, takeFocus = true)
            SheetEnd(stringResource(if (old == null) R.string.add else R.string.save), text.isNotBlank() && !taken, { open = null }) { books.saveWord(text, old) }
        }
    }
}

@Composable
internal fun Snippets(books: Books, sample: Boolean) {
    val c = LocalColours.current
    var open by remember { mutableStateOf<Open<Snippet>?>(null) }
    BookPage(
        stringResource(R.string.snippets), stringResource(R.string.snippets_body), sample, stringResource(R.string.new_snippet), { open = Open.New },
        books.snippets, { it.phrase }, stringResource(R.string.no_snippets), stringResource(R.string.no_snippets_more),
    ) { snippet ->
        Column(Modifier.weight(1f).padding(vertical = 12.dp).semantics(mergeDescendants = true) {}) {
            Words("“${snippet.phrase}”", Type.strong)
            Words(snippet.text.replace("\n", " / "), Type.small, colour = c.muted, maxLines = 1)
        }
        RowMenu(snippet.phrase, { open = Open.Old(snippet) }, { books.deleteSnippet(snippet) })
    }
    open?.let { now ->
        val old = (now as? Open.Old)?.entry
        val phrase = rememberTextFieldState(old?.phrase.orEmpty())
        val text = rememberTextFieldState(old?.text.orEmpty())
        val said = phrase.text.toString()
        val taken = books.hasPhrase(said, except = old)
        Sheet(stringResource(if (old == null) R.string.new_snippet else R.string.edit_snippet), { open = null }) {
            Words(stringResource(R.string.snippet_when), Type.small, colour = c.muted)
            Words(stringResource(R.string.you_say), Type.label)
            Field(phrase, stringResource(R.string.you_say), wrong = if (taken) stringResource(R.string.have_phrase, said.trim()) else null, takeFocus = true)
            Words(stringResource(R.string.jot_types), Type.label)
            Field(text, stringResource(R.string.jot_types), lines = TextFieldLineLimits.MultiLine(2, 5), capitals = KeyboardCapitalization.Sentences)
            SheetEnd(stringResource(R.string.save), said.isNotBlank() && text.text.isNotBlank() && !taken, { open = null }) {
                books.saveSnippet(Snippet(said, text.text.toString()), old)
            }
        }
    }
}

/** A list with one main action, and a few words for when it is empty. */
@Composable
internal fun <T> BookPage(
    title: String,
    sub: String,
    sample: Boolean,
    action: String,
    add: () -> Unit,
    entries: List<T>,
    key: (T) -> String,
    none: String,
    noneMore: String,
    row: @Composable RowScope.(T) -> Unit,
) {
    val c = LocalColours.current
    Box(Modifier.fillMaxSize()) {
        // The last row can scroll clear of the main action.
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = 20.dp, top = 20.dp, end = 20.dp, bottom = 96.dp)) {
            item("head") { PageHead(title, sub, sample) }
            items(entries, { "entry ${key(it)}" }) { entry ->
                Column(Modifier.animateItem()) {
                    Row(Modifier.fillMaxWidth().heightIn(min = 56.dp), verticalAlignment = Alignment.CenterVertically) { row(entry) }
                    Spacer(Modifier.fillMaxWidth().height(1.dp).background(c.rule))
                }
            }
            if (entries.isEmpty()) item("none") {
                Column(Modifier.padding(top = 180.dp, end = 24.dp), Arrangement.spacedBy(6.dp)) {
                    Words(none, Type.heading)
                    Words(noneMore, Type.small, colour = c.muted)
                }
            }
        }
        MainAction(action, add, Modifier.align(Alignment.BottomEnd).padding(16.dp))
    }
}
