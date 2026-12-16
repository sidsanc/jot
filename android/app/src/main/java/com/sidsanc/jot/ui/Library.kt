// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import com.sidsanc.jot.Books
import com.sidsanc.jot.R
import com.sidsanc.jot.Takes

internal enum class Destination(val label: Int, val glyph: Glyph) {
    History(R.string.history, Glyph.Clock),
    Dictionary(R.string.dictionary, Glyph.Book),
    Snippets(R.string.snippets, Glyph.Snippet),
    Meetings(R.string.meetings, Glyph.People),
    Settings(R.string.settings, Glyph.Gear),
}

/** The app after setup: a page on glass, and five destinations under it. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun Library(
    takes: Takes,
    books: Books,
    sample: Boolean,
    access: Access,
    settings: SettingsActions,
    turnOnTyping: () -> Unit,
    openAppSettings: () -> Unit,
) {
    var at by rememberSaveable { mutableStateOf(Destination.History) }
    var page by rememberSaveable { mutableStateOf(SettingsPage.Main) }
    BackHandler(at != Destination.History) { at = Destination.History }
    BackHandler(at == Destination.Settings && page != SettingsPage.Main) { page = SettingsPage.Main }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Pane(Modifier.weight(1f)) {
            when (at) {
                Destination.History -> History(takes, sample, access, turnOnTyping, openAppSettings)
                Destination.Dictionary -> Dictionary(books, sample)
                Destination.Snippets -> Snippets(books, sample)
                Destination.Settings -> Settings(page, { page = it }, access, takes, books, settings)
                Destination.Meetings -> Column(Modifier.padding(20.dp)) {
                    Words(stringResource(at.label), Type.title, Modifier.padding(vertical = 5.dp).semantics { heading() })
                    Words(stringResource(R.string.not_built), Type.small, colour = LocalColours.current.muted)
                }
            }
        }
        if (!WindowInsets.isImeVisible) NavigationBar(at) {
            at = it
            page = SettingsPage.Main
        }
    }
}

@Composable
private fun NavigationBar(at: Destination, go: (Destination) -> Unit) {
    val c = LocalColours.current
    val scale = LocalDensity.current.fontScale
    BoxWithConstraints(Modifier.fillMaxWidth().height(72.dp).glass(c.windowGlass, 28.dp, 6.dp)) {
        val step = (maxWidth - 12.dp) / Destination.entries.size
        val lens by animateDpAsState(6.dp + step * at.ordinal + (step - 60.dp) / 2, tween(240), label = "lens")
        Spacer(Modifier.offset { IntOffset(lens.roundToPx(), 8.dp.roundToPx()) }.size(60.dp, 34.dp).glass(c.lens, 17.dp, 5.dp))
        Row(Modifier.padding(horizontal = 6.dp).selectableGroup()) {
            for (d in Destination.entries) {
                val on = d == at
                val label = stringResource(d.label)
                Column(
                    Modifier.weight(1f).fillMaxHeight()
                        .selectable(on, remember { MutableInteractionSource() }, null, role = Role.Tab) { go(d) }
                        .semantics { contentDescription = label }
                        .padding(top = 14.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Icon(d.glyph, 22.dp, if (on) c.accentInk else c.ink)
                    // Big text doesn't fit five times, so then only the active one is named.
                    if (scale <= 1.3f || on) {
                        val size = Type.nav.fontSize * (minOf(scale, 1.3f) / scale)
                        Words(
                            label, Type.nav.copy(fontSize = size, fontWeight = if (on) FontWeight.SemiBold else FontWeight.Normal),
                            Modifier.padding(top = 9.dp), maxLines = 1,
                        )
                    }
                }
            }
        }
    }
}
