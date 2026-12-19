// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.sidsanc.jot.Books
import com.sidsanc.jot.Meetings
import com.sidsanc.jot.R
import com.sidsanc.jot.Takes

internal enum class Appearance(val label: Int) { Phone(R.string.same_as_phone), Light(R.string.light), Dark(R.string.dark) }

internal enum class SettingsPage { Main, Privacy, Licences }

/** What the settings can change or open outside their own pages. */
internal class SettingsActions(
    val version: String,
    val appearance: Appearance,
    val setAppearance: (Appearance) -> Unit,
    val openTyping: () -> Unit,
    val openSpeech: () -> Unit,
)

@Composable
internal fun Settings(page: SettingsPage, go: (SettingsPage) -> Unit, access: Access, takes: Takes, books: Books, meetings: Meetings, on: SettingsActions) = when (page) {
    SettingsPage.Main -> Main(access, on, go)
    SettingsPage.Privacy -> Privacy(takes, books, meetings) { go(SettingsPage.Main) }
    SettingsPage.Licences -> Licences { go(SettingsPage.Main) }
}

@Composable
private fun Main(access: Access, on: SettingsActions, go: (SettingsPage) -> Unit) {
    val c = LocalColours.current
    var choosing by remember { mutableStateOf(false) }
    Scrolling {
        PageHead(stringResource(R.string.settings))
        Setting(Glyph.Cursor, stringResource(R.string.typing), stringResource(if (access.typing) R.string.on else R.string.off), on.openTyping)
        Setting(Glyph.Wave, stringResource(R.string.speech), stringResource(R.string.speech_now), on.openSpeech)
        Setting(Glyph.Moon, stringResource(R.string.appearance), stringResource(on.appearance.label)) { choosing = true }
        Setting(Glyph.Lock, stringResource(R.string.privacy), stringResource(R.string.privacy_more)) { go(SettingsPage.Privacy) }
        val later = stringResource(R.string.not_yet)
        Setting(Glyph.Edit, stringResource(R.string.cleanup), later)
        Setting(Glyph.Style, stringResource(R.string.styles), later)
        Setting(Glyph.Lines, stringResource(R.string.live), later)
        Setting(Glyph.Cloud, stringResource(R.string.drive), later)
        Row(Modifier.fillMaxWidth().padding(top = 12.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
            Words(stringResource(R.string.version, on.version), Type.note, Modifier.padding(start = 40.dp), c.muted)
            Act(stringResource(R.string.licences), { go(SettingsPage.Licences) }, Modifier.offset(x = 20.dp), Kind.Text)
        }
    }
    if (choosing) Sheet(stringResource(R.string.appearance), { choosing = false }) {
        Column(Modifier.selectableGroup()) {
            for (a in Appearance.entries) Choice(stringResource(a.label), a == on.appearance) { on.setAppearance(a); choosing = false }
        }
    }
}

/** One row. Without [open] it is something that can't be used yet. */
@Composable
private fun Setting(glyph: Glyph, name: String, state: String, open: (() -> Unit)? = null) {
    val c = LocalColours.current
    Column(
        Modifier.then(
            if (open != null) Modifier.clickable(remember { MutableInteractionSource() }, null, role = Role.Button, onClick = open)
            else Modifier.semantics(mergeDescendants = true) { disabled() },
        ),
    ) {
        Row(Modifier.fillMaxWidth().heightIn(min = 67.dp).padding(vertical = 10.dp), Arrangement.spacedBy(18.dp), Alignment.CenterVertically) {
            Icon(glyph, 22.dp, if (open != null) c.ink else c.faint)
            Column(Modifier.weight(1f)) {
                Words(name, Type.strong, colour = if (open != null) c.ink else c.muted)
                Words(state, Type.note, colour = c.muted)
            }
            if (open != null) Icon(Glyph.Chevron, 18.dp, c.muted)
        }
        Spacer(Modifier.padding(start = 40.dp).fillMaxWidth().height(1.dp).background(c.rule))
    }
}

@Composable
private fun Choice(label: String, on: Boolean, pick: () -> Unit) {
    val c = LocalColours.current
    Row(
        Modifier.out().fillMaxWidth().heightIn(min = 56.dp)
            .background(if (on) c.accentWash else Color.Transparent, RoundedCornerShape(16.dp))
            .selectable(on, remember { MutableInteractionSource() }, null, role = Role.RadioButton, onClick = pick).padding(horizontal = 14.dp),
        Arrangement.spacedBy(18.dp), Alignment.CenterVertically,
    ) {
        Box(Modifier.size(20.dp).border(2.dp, if (on) c.accentInk else c.faint, CircleShape), Alignment.Center) {
            if (on) Box(Modifier.size(10.dp).background(c.accentInk, CircleShape))
        }
        Words(label, if (on) Type.strong else Type.body)
    }
}

@Composable
private fun Privacy(takes: Takes, books: Books, meetings: Meetings, back: () -> Unit) {
    val c = LocalColours.current
    var asking by remember { mutableStateOf<Int?>(null) }
    val count = takes.all.size
    Scrolling {
        PageHead(stringResource(R.string.privacy), back = back)
        for ((head, body) in listOf(
            R.string.audio to R.string.audio_body,
            R.string.speech to R.string.speech_body,
            R.string.screen to R.string.screen_body,
            R.string.network to R.string.network_body,
        )) {
            Column(Modifier.padding(vertical = 10.dp).semantics(mergeDescendants = true) {}) {
                Words(stringResource(head), Type.strong)
                Words(stringResource(body), Type.small, colour = c.muted)
            }
            Spacer(Modifier.fillMaxWidth().height(1.dp).background(c.rule))
        }
        Delete(stringResource(R.string.delete_history), pluralStringResource(R.plurals.takes, count, count), count > 0) { asking = R.string.delete_history }
        Spacer(Modifier.fillMaxWidth().height(1.dp).background(c.rule))
        Delete(
            stringResource(R.string.delete_all), stringResource(R.string.delete_all_more),
            count > 0 || books.words.isNotEmpty() || books.snippets.isNotEmpty() || meetings.all.isNotEmpty(),
        ) { asking = R.string.delete_all }
    }
    val close = { asking = null }
    when (asking) {
        R.string.delete_history -> ConfirmSheet(
            stringResource(R.string.delete_history_ask), stringResource(R.string.delete_history_body), stringResource(R.string.delete_history), close,
        ) { takes.clear() }
        R.string.delete_all -> ConfirmSheet(
            stringResource(R.string.delete_all_ask), stringResource(R.string.delete_all_body), stringResource(R.string.delete_all), close,
        ) { takes.clear(); books.clear(); meetings.clear() }
    }
}

@Composable
private fun Delete(name: String, what: String, enabled: Boolean, ask: () -> Unit) {
    val c = LocalColours.current
    Row(
        Modifier.fillMaxWidth().heightIn(min = 64.dp)
            .clickable(remember { MutableInteractionSource() }, null, enabled, role = Role.Button, onClick = ask).padding(vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Words(name, Type.strong, colour = if (enabled) c.danger else c.muted)
            Words(what, Type.note, colour = c.muted)
        }
        Icon(Glyph.Trash, 20.dp, if (enabled) c.danger else c.faint)
    }
}

/** The licence file is wrapped for a wide screen. A line that starts in lower case carries on the one before. */
private val HardWrap = Regex("(?<=\\S)\n(?=[a-z])")

@Composable
private fun Licences(back: () -> Unit) {
    val c = LocalColours.current
    val resources = LocalResources.current
    val font = remember { resources.openRawResource(R.raw.ofl).bufferedReader().use { it.readText() }.replace("\r\n", "\n").replace(HardWrap, " ").trim() }
    Scrolling {
        PageHead(stringResource(R.string.licences), back = back)
        Column(Modifier.padding(top = 10.dp), Arrangement.spacedBy(16.dp)) {
            Words(stringResource(R.string.licence_jot), Type.small)
            Words(stringResource(R.string.licence_android), Type.small)
            Words(stringResource(R.string.licence_font), Type.small)
            Words(font, Type.note, colour = c.muted)
        }
    }
}

@Composable
private fun Scrolling(content: @Composable ColumnScope.() -> Unit) =
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp), content = content)
