// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.text.format.DateFormat
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalLocale
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import com.sidsanc.jot.R
import com.sidsanc.jot.Take
import com.sidsanc.jot.TakeSurface
import com.sidsanc.jot.Takes
import com.sidsanc.jot.countWords
import com.sidsanc.jot.matching
import java.text.NumberFormat
import java.time.LocalDate
import java.time.format.DateTimeFormatter

@Composable
internal fun History(takes: Takes, sample: Boolean, access: Access, turnOnTyping: () -> Unit, openAppSettings: () -> Unit) {
    val c = LocalColours.current
    val search = rememberTextFieldState()
    val query = search.text.toString()
    var open by rememberSaveable { mutableLongStateOf(0L) }
    BackHandler(query.isNotEmpty()) { search.clearText() }
    BackHandler(open != 0L) { open = 0L }

    LaunchedEffect(query) { if (query.isNotEmpty()) open = 0L }

    val searching = query.isNotBlank()
    val found = takes.all.matching(query)
    val today = LocalDate.now()
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(20.dp)) {
        item("head") {
            Row(Modifier.fillMaxWidth().heightIn(min = 40.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                Words(stringResource(R.string.history), Type.title, Modifier.semantics { heading() })
                if (sample) Chip(stringResource(R.string.sample_data), c.warn)
            }
        }
        if (takes.all.isNotEmpty()) item("search") { SearchBox(search, Modifier.padding(top = 10.dp)) }
        if (!searching) {
            if (!access.microphone) item("microphone") {
                Banner(
                    Glyph.Mic, stringResource(R.string.mic_off_title), stringResource(R.string.banner_mic_more), stringResource(R.string.open_settings),
                    danger = true, onClick = openAppSettings, modifier = Modifier.padding(top = 16.dp).out(),
                )
            } else if (!access.typing) item("typing") {
                Banner(
                    Glyph.Cursor, stringResource(R.string.typing_is_off), stringResource(R.string.banner_typing_more), stringResource(R.string.turn_on_title),
                    danger = false, onClick = turnOnTyping, modifier = Modifier.padding(top = 16.dp).out(),
                )
            } else if (takes.all.isNotEmpty()) item("count") {
                Count(takes.all.filter { it.at.toLocalDate() == today })
            }
        }
        if (takes.all.isEmpty()) item("none") { NoTakesYet() }
        if (searching && found.isEmpty()) item("no match") {
            Column(Modifier.padding(top = 40.dp)) {
                Words(stringResource(R.string.no_match, query.trim()), Type.heading)
                Act(stringResource(R.string.clear_search), { search.clearText() }, Modifier.offset(x = (-20).dp), Kind.Text)
            }
        }
        for ((day, list) in found.groupBy { it.at.toLocalDate() }) {
            item("day $day") { Day(day, today) }
            items(list, { it.id }) { take ->
                TakeRow(
                    take, take.id == open, Modifier.animateItem(),
                    toggle = { open = if (open == take.id) 0L else take.id },
                    delete = { open = 0L; takes.delete(take.id) },
                )
            }
        }
    }
}

@Composable
private fun SearchBox(search: TextFieldState, modifier: Modifier) {
    val c = LocalColours.current
    val touch = remember { MutableInteractionSource() }
    val focused by touch.collectIsFocusedAsState()
    val focus = LocalFocusManager.current
    val label = stringResource(R.string.search)
    BasicTextField(
        search,
        modifier.fillMaxWidth().semantics { contentDescription = label },
        textStyle = Type.body.copy(color = c.ink),
        lineLimits = TextFieldLineLimits.SingleLine,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        onKeyboardAction = { focus.clearFocus() },
        interactionSource = touch,
        cursorBrush = SolidColor(c.accentInk),
        decorator = { inner -> SearchShape(search, focused, label) { inner() } },
    )
}

@Composable
private fun SearchShape(search: TextFieldState, focused: Boolean, label: String, inner: @Composable () -> Unit) {
    val c = LocalColours.current
    val empty = search.text.isEmpty()
    Row(
        Modifier.heightIn(min = 48.dp).background(c.surface, CircleShape)
            .border(if (focused) 2.dp else 1.dp, if (focused) c.accent else c.fold, CircleShape).padding(start = 15.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Glyph.Search, 20.dp, c.muted)
        Box(Modifier.weight(1f)) {
            if (empty) Words(label, Type.body, colour = c.muted)
            inner()
        }
        if (!empty) IconAct(Glyph.Close, stringResource(R.string.clear_search), { search.clearText() }, colour = c.muted, size = 20.dp)
    }
}

@Composable
private fun Count(today: List<Take>) {
    val words = today.sumOf { countWords(it.words) }
    Row(Modifier.padding(top = 12.dp).semantics(mergeDescendants = true) {}, horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        Words(NumberFormat.getIntegerInstance().format(words), Type.count, Modifier.alignByBaseline())
        Words(
            pluralStringResource(R.plurals.words_today, words) + " " + pluralStringResource(R.plurals.in_takes, today.size, today.size),
            Type.small, Modifier.alignByBaseline(), LocalColours.current.muted,
        )
    }
}

@Composable
private fun NoTakesYet() {
    Column(Modifier.padding(top = 160.dp).widthIn(max = 320.dp)) {
        ButtonPicture(TakeSurface.Idle, Modifier.offset(x = (-12).dp))
        Words(stringResource(R.string.no_takes), Type.heading, Modifier.padding(top = 12.dp, bottom = 6.dp))
        Words(stringResource(R.string.no_takes_more), Type.small, colour = LocalColours.current.muted)
    }
}

@Composable
private fun Day(day: LocalDate, today: LocalDate) {
    val c = LocalColours.current
    val label = when (day) {
        today -> stringResource(R.string.today)
        today.minusDays(1) -> stringResource(R.string.yesterday)
        else -> day.format(DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(LocalLocale.current.platformLocale, "EEEEdMMMM")))
    }
    Row(Modifier.fillMaxWidth().padding(top = 22.dp, bottom = 4.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Words(label, Type.tag, Modifier.semantics { heading() }, c.muted)
        Spacer(Modifier.weight(1f).height(1.dp).background(c.fold))
    }
}

/** A tap opens a take in place. One is open at a time. */
@Composable
private fun TakeRow(take: Take, open: Boolean, modifier: Modifier, toggle: () -> Unit, delete: () -> Unit) {
    val c = LocalColours.current
    val context = LocalContext.current
    val clock = rememberClock()
    Column(
        modifier.out()
            .background(if (open) c.accentWash else Color.Transparent, RoundedCornerShape(16.dp))
            .clickable(
                remember { MutableInteractionSource() }, null,
                onClickLabel = stringResource(if (open) R.string.close_take else R.string.open_take), onClick = toggle,
            )
            .padding(horizontal = 12.dp),
    ) {
        Row(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 2.dp), Arrangement.spacedBy(12.dp)) {
            Row(Modifier.weight(1f), Arrangement.spacedBy(12.dp)) {
                Words(take.at.format(clock), Type.numbers, colour = c.muted)
                Words(take.app, Type.tag, Modifier.weight(1f, fill = false), maxLines = 1)
                Words("%d:%02d".format(take.seconds / 60, take.seconds % 60), Type.numbers, colour = c.muted)
            }
            Words(stringResource(if (take.copied) R.string.state_copied else R.string.state_inserted), Type.tag, colour = c.ok)
        }
        Words(take.words, Type.body, Modifier.padding(bottom = 12.dp))
        AnimatedVisibility(open, enter = expandVertically(tween(240)) + fadeIn(tween(240)), exit = shrinkVertically(tween(240)) + fadeOut(tween(120))) {
            Row(Modifier.padding(bottom = 10.dp), Arrangement.spacedBy(8.dp)) {
                Act(stringResource(R.string.copy), { copy(context, take.words) }, glyph = Glyph.Copy)
                Act(stringResource(R.string.delete), delete, kind = Kind.Plain, glyph = Glyph.Trash)
            }
        }
        Spacer(Modifier.fillMaxWidth().height(1.dp).background(if (open) Color.Transparent else c.rule))
    }
}

/** The time of day, the way the phone is set to show it. */
@Composable
internal fun rememberClock(): DateTimeFormatter {
    val context = LocalContext.current
    return remember(context) { DateTimeFormatter.ofPattern(if (DateFormat.is24HourFormat(context)) "HH:mm" else "h:mm a") }
}

internal fun copy(context: Context, text: String) {
    context.getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText(context.getString(R.string.app_name), text))
    // Android 13 and later show their own preview.
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) Toast.makeText(context, R.string.state_copied, Toast.LENGTH_SHORT).show()
}
