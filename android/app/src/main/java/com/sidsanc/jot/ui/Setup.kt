// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.layout
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.sidsanc.jot.R
import com.sidsanc.jot.TakeSurface

/** Where someone is in setup. The speech model gets a step of its own once J.O.T has models. */
internal enum class Step(val number: Int) {
    Welcome(0), Microphone(1), Disclosure(2), Typing(2), TryIt(3);

    fun before(): Step? = entries.getOrNull(ordinal - 1)
}

private const val STEPS = 3

/** What the phone allows right now. */
internal data class Access(val microphone: Boolean, val typing: Boolean)

/** What setup asks the activity to do. */
internal interface SetupActions {
    fun go(step: Step)
    fun askForMicrophone()
    fun openAppSettings()
    fun acceptDisclosure()
    fun openAccessibilitySettings()
    fun done()
}

@Composable
internal fun Setup(step: Step, access: Access, microphoneRefused: Boolean, sideloaded: Boolean, on: SetupActions) {
    val back = { step.before()?.let(on::go) ?: Unit }
    when (step) {
        Step.Welcome -> Welcome { on.go(Step.Microphone) }

        Step.Microphone -> {
            val off = microphoneRefused && !access.microphone
            Page(step, stringResource(R.string.mic_title), stringResource(R.string.mic_body), back, foot = {
                // Still active after a no: the question may only have been dismissed, and Android decides if it asks again.
                Big(stringResource(R.string.continue_)) { if (access.microphone) on.go(Step.Disclosure) else on.askForMicrophone() }
            }) {
                if (off) {
                    Banner(
                        Glyph.Mic, stringResource(R.string.mic_off_title), stringResource(R.string.mic_off_body), stringResource(R.string.open_settings),
                        danger = true, onClick = on::openAppSettings, modifier = Modifier.out(),
                    )
                    Quiet(stringResource(R.string.mic_off_updates))
                } else {
                    Stage(TakeSurface.Listening)
                    Quiet(stringResource(R.string.mic_button))
                }
            }
        }

        Step.Disclosure -> Page(step, stringResource(R.string.typing_title), stringResource(R.string.typing_body), back, foot = {
            Big(stringResource(R.string.accept), onClick = on::acceptDisclosure)
            NotNow(on::done)
        }) {
            Group(stringResource(R.string.does))
            Fact(Glyph.Cursor, stringResource(R.string.does_type))
            Fact(Glyph.Keyboard, stringResource(R.string.does_field))
            Fact(Glyph.Edit, stringResource(R.string.does_space))
            Group(stringResource(R.string.does_not))
            Fact(Glyph.Lines, stringResource(R.string.does_not_read))
            Fact(Glyph.Send, stringResource(R.string.does_not_send))
            Box(Modifier.out().fillMaxWidth().background(LocalColours.current.sunk, RoundedCornerShape(16.dp)).padding(16.dp)) {
                Words(stringResource(R.string.typing_warning), Type.small)
            }
        }

        Step.Typing -> if (access.typing) {
            Page(step, stringResource(R.string.typing_is_on), stringResource(R.string.typing_is_on_body), back, foot = {
                Big(stringResource(R.string.continue_)) { on.go(Step.TryIt) }
            }) {
                Stage(TakeSurface.Idle)
                Spacer(Modifier.height(4.dp))
                Fact(Glyph.Mic, stringResource(R.string.tap_twice), stringResource(R.string.tap_twice_more))
                Fact(Glyph.Drag, stringResource(R.string.drag_it), stringResource(R.string.drag_it_more))
            }
        } else {
            Page(step, stringResource(R.string.turn_on_title), stringResource(R.string.turn_on_body), back, foot = {
                Big(stringResource(R.string.open_accessibility), onClick = on::openAccessibilitySettings)
                NotNow(on::done)
            }) { TurnOnTyping(sideloaded) }
        }

        Step.TryIt -> TryIt(back, on::done)
    }
}

@Composable
private fun Welcome(start: () -> Unit) {
    Pane {
        Column(Modifier.fillMaxSize().padding(20.dp)) {
            Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
                Icon(Glyph.Mark, 40.dp, modifier = Modifier.padding(top = 24.dp))
                Words(
                    stringResource(R.string.welcome_title), Type.display,
                    Modifier.padding(top = 32.dp, bottom = 20.dp).widthIn(max = 280.dp).semantics { heading() },
                )
                Words(stringResource(R.string.welcome_body), Type.body)
                Column(Modifier.padding(top = 36.dp, bottom = 16.dp), verticalArrangement = Arrangement.spacedBy(28.dp)) {
                    Fact(Glyph.Mic, stringResource(R.string.welcome_speech), stringResource(R.string.welcome_speech_more))
                    Fact(Glyph.Lock, stringResource(R.string.welcome_audio), stringResource(R.string.welcome_audio_more))
                    Fact(Glyph.Person, stringResource(R.string.welcome_account), stringResource(R.string.welcome_account_more))
                }
            }
            Big(stringResource(R.string.set_up), onClick = start)
        }
    }
}

/** One setup page: where you are, a title, what scrolls, and the buttons that don't. */
@Composable
private fun Page(
    step: Step,
    title: String,
    sub: String,
    back: () -> Unit,
    foot: (@Composable ColumnScope.() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val c = LocalColours.current
    Pane {
        Column(Modifier.fillMaxSize().padding(horizontal = 20.dp)) {
            Row(Modifier.fillMaxWidth().padding(top = 8.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                IconAct(Glyph.Back, stringResource(R.string.back), back, Modifier.offset(x = (-14).dp))
                Words(stringResource(R.string.step_of, step.number, STEPS), Type.tag, colour = c.muted)
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                repeat(STEPS) { i -> Box(Modifier.weight(1f).height(4.dp).background(if (i < step.number) c.accentInk else c.rule, CircleShape)) }
            }
            Column(
                // The scroll clips at its edges, so it is given the pane's whole width and the padding goes inside.
                Modifier.weight(1f).out().verticalScroll(rememberScrollState()).padding(start = 12.dp, end = 12.dp, top = 24.dp, bottom = 20.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Words(title, Type.title, Modifier.semantics { heading() })
                    Words(sub, Type.small, colour = c.muted)
                }
                content()
            }
            if (foot != null) Column(Modifier.padding(bottom = 20.dp), content = foot)
        }
    }
}

@Composable
private fun TurnOnTyping(sideloaded: Boolean) {
    val c = LocalColours.current
    listOf(
        R.string.turn_on_1 to R.string.turn_on_1_more,
        R.string.turn_on_2 to R.string.turn_on_2_more,
        R.string.turn_on_3 to R.string.turn_on_3_more,
    ).forEachIndexed { i, (head, more) ->
        Row(
            Modifier.padding(vertical = 4.dp).semantics(mergeDescendants = true) {},
            horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.size(36.dp).background(c.accentWash, CircleShape), contentAlignment = Alignment.Center) {
                Words("${i + 1}", Type.strong, colour = c.accentInk)
            }
            Column {
                Words(stringResource(head), Type.strong)
                Words(stringResource(more), Type.small, colour = c.muted)
            }
        }
    }
    Row(
        Modifier.padding(top = 8.dp).fillMaxWidth().heightIn(min = 56.dp).background(c.sunk, RoundedCornerShape(16.dp)).padding(horizontal = 20.dp, vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(20.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(12.dp).border(2.dp, c.faint, CircleShape))
        Words(stringResource(R.string.typing_is_off), Type.strong)
    }
    if (sideloaded) Quiet(stringResource(R.string.restricted))
}

@Composable
private fun TryIt(back: () -> Unit, done: () -> Unit) {
    val c = LocalColours.current
    val text = rememberTextFieldState()
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    val label = stringResource(R.string.try_field)
    Page(Step.TryIt, stringResource(R.string.try_title), stringResource(R.string.try_body), back) {
        BasicTextField(
            text,
            Modifier.fillMaxWidth().focusRequester(focus).semantics { contentDescription = label },
            textStyle = Type.body.copy(color = c.ink),
            cursorBrush = SolidColor(c.accentInk),
            decorator = { inner ->
                Box(Modifier.heightIn(min = 80.dp).background(c.surface, RoundedCornerShape(12.dp)).border(2.dp, c.accent, RoundedCornerShape(12.dp)).padding(16.dp)) { inner() }
            },
        )
        Words(stringResource(R.string.try_saved), Type.note, colour = c.muted)
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            listOf(
                TakeSurface.Listening to R.string.try_listening,
                TakeSurface.Working to R.string.try_working,
                TakeSurface.Inserted to R.string.state_inserted,
            ).forEach { (state, name) ->
                Column(Modifier.offset(x = (-12).dp), horizontalAlignment = Alignment.CenterHorizontally) {
                    ButtonPicture(state)
                    Words(stringResource(name), Type.tag)
                }
            }
        }
        // Kept narrow, so the button at the edge of the screen doesn't cover it.
        Column(Modifier.widthIn(max = 280.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Words(stringResource(R.string.try_held), Type.small, colour = c.muted)
            Big(stringResource(R.string.open_jot), onClick = done)
        }
    }
}

@Composable
private fun Stage(state: TakeSurface) {
    val c = LocalColours.current
    val shape = RoundedCornerShape(20.dp)
    Box(Modifier.fillMaxWidth().height(148.dp).background(c.sunk, shape).border(1.dp, c.rule, shape), contentAlignment = Alignment.Center) {
        ButtonPicture(state)
    }
}

@Composable
private fun Big(label: String, onClick: () -> Unit) = Act(label, onClick, Modifier.fillMaxWidth(), height = 52.dp)

@Composable
private fun NotNow(onClick: () -> Unit) =
    Act(stringResource(R.string.not_now), onClick, Modifier.fillMaxWidth().padding(top = 6.dp), Kind.Text, height = 48.dp)

@Composable
private fun Group(label: String) = Words(label, Type.label, Modifier.padding(top = 4.dp).semantics { heading() }, LocalColours.current.muted)

@Composable
private fun Quiet(text: String) = Words(text, Type.small, colour = LocalColours.current.muted)

/** Filled boxes reach 12 dp past the text on each side, so the words inside them line up better with it. */
internal fun Modifier.out() = layout { measurable, limits ->
    val extra = 12.dp.roundToPx()
    val width = limits.maxWidth + 2 * extra
    val placed = measurable.measure(limits.copy(minWidth = width, maxWidth = width))
    layout(limits.maxWidth, placed.height) { placed.place(-extra, 0) }
}
