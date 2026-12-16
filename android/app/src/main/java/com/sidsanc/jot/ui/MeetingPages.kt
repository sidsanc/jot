// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import android.text.format.DateFormat
import android.text.format.Formatter
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLocale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import com.sidsanc.jot.Meeting
import com.sidsanc.jot.Meetings
import com.sidsanc.jot.R
import com.sidsanc.jot.length
import com.sidsanc.jot.noteLines
import java.time.LocalDate
import java.time.format.DateTimeFormatter

/** [open] is the id of the meeting being read, or 0 for the list. */
@Composable
internal fun MeetingsPage(meetings: Meetings, sample: Boolean, open: Long, go: (Long) -> Unit) {
    val meeting = meetings.all.find { it.id == open }
    if (meeting != null) OneMeeting(meeting, meetings, sample) { go(0L) } else MeetingList(meetings, sample, go)
}

@Composable
private fun MeetingList(meetings: Meetings, sample: Boolean, go: (Long) -> Unit) {
    val c = LocalColours.current
    var adding by remember { mutableStateOf(false) }
    val clock = rememberClock()
    BookPage(
        stringResource(R.string.meetings), stringResource(R.string.meetings_body), sample, stringResource(R.string.new_meeting), { adding = true },
        meetings.all, { it.id.toString() }, stringResource(R.string.no_meetings), stringResource(R.string.no_meetings_more),
    ) { meeting ->
        Row(
            Modifier.weight(1f).clickable(remember { MutableInteractionSource() }, null, role = Role.Button) { go(meeting.id) }.padding(vertical = 12.dp),
            Arrangement.spacedBy(10.dp), Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Words(meeting.name, Type.strong)
                if (meeting.notes == null) Words(stringResource(R.string.notes_failed), Type.small, colour = c.danger)
                Words(stringResource(R.string.day_and_time, dayName(meeting.at.toLocalDate()), meeting.at.format(clock)), Type.small, colour = c.muted)
            }
            Words(length(meeting.seconds), Type.numbers, colour = c.muted)
            Icon(Glyph.Chevron, 18.dp, c.muted)
        }
    }
    if (adding) NewMeeting { adding = false }
}

/** Where a meeting's sound can come from. None of it is built, so none of it can be tapped. */
@Composable
private fun NewMeeting(close: () -> Unit) = Sheet(stringResource(R.string.new_meeting), close) {
    Column(Modifier.padding(vertical = 6.dp), Arrangement.spacedBy(18.dp)) {
        Fact(Glyph.Mic, stringResource(R.string.from_room), stringResource(R.string.from_room_more))
        Fact(Glyph.Download, stringResource(R.string.from_file), stringResource(R.string.from_file_more))
        Fact(Glyph.People, stringResource(R.string.from_computer), stringResource(R.string.from_computer_more))
        Fact(Glyph.Phone, stringResource(R.string.from_phone), stringResource(R.string.from_phone_more))
    }
    Act(stringResource(R.string.close), close, Modifier.fillMaxWidth(), Kind.Plain, height = 52.dp)
}

private enum class Asking { Rename, DeleteAudio, DeleteMeeting }

@Composable
private fun OneMeeting(meeting: Meeting, meetings: Meetings, sample: Boolean, back: () -> Unit) {
    val c = LocalColours.current
    val context = LocalContext.current
    val clock = rememberClock()
    var transcript by rememberSaveable(meeting.id) { mutableStateOf(meeting.notes == null) }
    var asking by remember { mutableStateOf<Asking?>(null) }
    BackHandler(onBack = back)
    Column {
        LazyColumn(Modifier.weight(1f).fillMaxWidth(), contentPadding = PaddingValues(20.dp)) {
            item("head") {
                PageHead(meeting.name, back = back) {
                    RowMenu(meeting.name, { asking = Asking.Rename }, { asking = Asking.DeleteMeeting }, stringResource(R.string.rename))
                }
                Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
                    val end = meeting.at.plusSeconds(meeting.seconds.toLong())
                    Words(
                        stringResource(R.string.day_and_times, dayName(meeting.at.toLocalDate()), meeting.at.format(clock), end.format(clock)),
                        Type.small, Modifier.weight(1f), c.muted,
                    )
                    if (sample) Chip(stringResource(R.string.sample_data), c.warn)
                }
            }
            if (meeting.notes == null) item("failed") {
                Banner(
                    Glyph.Warning, stringResource(R.string.notes_failed),
                    stringResource(if (meeting.audioBytes != null) R.string.notes_failed_more else R.string.notes_failed_no_audio), stringResource(R.string.retry_notes),
                    danger = true, onClick = { meetings.retryNotes(meeting.id); transcript = false }, modifier = Modifier.padding(top = 14.dp).out(),
                )
            }
            item("tabs") {
                Row(Modifier.padding(top = 6.dp, bottom = 10.dp).selectableGroup()) {
                    Tab(stringResource(R.string.notes), !transcript) { transcript = false }
                    Tab(stringResource(R.string.transcript), transcript) { transcript = true }
                }
            }
            if (transcript) {
                items(meeting.transcript) { said ->
                    Row(Modifier.padding(vertical = 5.dp).semantics(mergeDescendants = true) {}, Arrangement.spacedBy(14.dp)) {
                        Words(length(said.at), Type.numbers, Modifier.alignByBaseline(), c.muted)
                        Words(said.words, Type.body, Modifier.weight(1f).alignByBaseline())
                    }
                }
                item("copy transcript") {
                    Act(
                        stringResource(R.string.copy_transcript), { copy(context, meeting.transcript.joinToString("\n") { "${length(it.at)}  ${it.words}" }) },
                        Modifier.padding(top = 12.dp), Kind.Plain, Glyph.Copy,
                    )
                }
            } else if (meeting.notes == null) {
                item("no notes") { Words(stringResource(R.string.no_notes), Type.small, Modifier.padding(vertical = 5.dp), c.muted) }
            } else {
                val lines = noteLines(meeting.notes)
                items(lines) { line ->
                    if (line.heading) Words(line.text, Type.strong, Modifier.padding(top = 12.dp, bottom = 2.dp).semantics { heading() })
                    else Words(line.text, Type.body, Modifier.padding(vertical = 3.dp))
                }
                item("copy notes") {
                    Act(
                        stringResource(R.string.copy_notes), { copy(context, lines.joinToString("\n") { it.text }) },
                        Modifier.padding(top = 16.dp), Kind.Plain, Glyph.Copy,
                    )
                }
            }
        }
        Spacer(Modifier.padding(horizontal = 20.dp).fillMaxWidth().height(1.dp).background(c.rule))
        Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(start = 20.dp), verticalAlignment = Alignment.CenterVertically) {
            val audio = meeting.audioBytes
            Words(
                if (audio != null) stringResource(R.string.audio_kept, Formatter.formatShortFileSize(context, audio)) else stringResource(R.string.audio_gone),
                Type.small, Modifier.weight(1f).padding(vertical = 10.dp), c.muted,
            )
            if (audio != null) Box(
                Modifier.heightIn(min = 48.dp)
                    .clickable(remember { MutableInteractionSource() }, null, role = Role.Button) { asking = Asking.DeleteAudio }.padding(horizontal = 20.dp),
                Alignment.Center,
            ) { Words(stringResource(R.string.delete_audio), Type.label, colour = c.danger) }
        }
    }
    val close = { asking = null }
    when (asking) {
        Asking.Rename -> {
            val name = rememberTextFieldState(meeting.name)
            Sheet(stringResource(R.string.rename_meeting), close) {
                Field(name, stringResource(R.string.name), capitals = KeyboardCapitalization.Sentences, takeFocus = true)
                SheetEnd(stringResource(R.string.save), name.text.isNotBlank(), close) { meetings.rename(meeting.id, name.text.toString()) }
            }
        }
        Asking.DeleteAudio -> ConfirmSheet(
            stringResource(R.string.delete_audio_ask), stringResource(R.string.delete_audio_body), stringResource(R.string.delete_audio), close,
        ) { meetings.deleteAudio(meeting.id) }
        Asking.DeleteMeeting -> ConfirmSheet(
            stringResource(R.string.delete_meeting_ask), stringResource(R.string.delete_meeting_body, meeting.name), stringResource(R.string.delete_meeting), close,
        ) { meetings.delete(meeting.id) }
        null -> Unit
    }
}

@Composable
private fun RowScope.Tab(label: String, on: Boolean, pick: () -> Unit) {
    val c = LocalColours.current
    Column(
        Modifier.weight(1f).selectable(on, remember { MutableInteractionSource() }, null, role = Role.Tab, onClick = pick),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(Modifier.heightIn(min = 45.dp), Alignment.Center) { Words(label, if (on) Type.label else Type.small, colour = if (on) c.ink else c.muted) }
        Spacer(Modifier.fillMaxWidth(.4f).height(2.dp).background(if (on) c.accentInk else Color.Transparent))
        Spacer(Modifier.fillMaxWidth().height(1.dp).background(c.rule))
    }
}

/** Today, Yesterday, a weekday in the past week, and then a date. */
@Composable
private fun dayName(day: LocalDate): String {
    val today = LocalDate.now()
    val parts = if (day > today.minusDays(7)) "EEEE" else "dMMMM"
    return when (day) {
        today -> stringResource(R.string.today)
        today.minusDays(1) -> stringResource(R.string.yesterday)
        else -> day.format(DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(LocalLocale.current.platformLocale, parts)))
    }
}
