// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import com.sidsanc.jot.R

/** Adding, choosing and confirming happen on a solid sheet. With the keyboard up, it sits on top of it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun Sheet(title: String, close: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    val c = LocalColours.current
    ModalBottomSheet(
        onDismissRequest = close,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp),
        containerColor = c.surface,
        contentColor = c.ink,
        scrimColor = Color.Black.copy(alpha = .46f),
        dragHandle = { Box(Modifier.padding(top = 12.dp, bottom = 12.dp).size(32.dp, 4.dp).background(c.faint, CircleShape)) },
    ) {
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(start = 28.dp, end = 28.dp, bottom = 20.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Words(title, Type.heading, Modifier.semantics { heading() })
            content()
        }
    }
}

/** Cancel and the action, at the right. */
@Composable
internal fun SheetEnd(action: String, enabled: Boolean, close: () -> Unit, save: () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(top = 4.dp), Arrangement.spacedBy(4.dp, Alignment.End)) {
        Act(stringResource(R.string.cancel), close, kind = Kind.Text, height = 44.dp)
        Act(action, { save(); close() }, height = 44.dp, enabled = enabled)
    }
}

/** Asks before something is deleted for good. */
@Composable
internal fun ConfirmSheet(title: String, body: String, action: String, close: () -> Unit, delete: () -> Unit) {
    Sheet(title, close) {
        Words(body, Type.small)
        Act(action, { delete(); close() }, Modifier.fillMaxWidth().padding(top = 8.dp), Kind.Danger, height = 52.dp)
        Act(stringResource(R.string.cancel), close, Modifier.fillMaxWidth(), Kind.Text, height = 48.dp)
    }
}

/** A solid text field. [wrong] says what is the matter and turns its edge red. */
@Composable
internal fun Field(
    state: TextFieldState,
    label: String,
    modifier: Modifier = Modifier,
    wrong: String? = null,
    lines: TextFieldLineLimits = TextFieldLineLimits.SingleLine,
    capitals: KeyboardCapitalization = KeyboardCapitalization.None,
    takeFocus: Boolean = false,
) {
    val c = LocalColours.current
    val touch = remember { MutableInteractionSource() }
    val focused by touch.collectIsFocusedAsState()
    val focus = remember { FocusRequester() }
    if (takeFocus) LaunchedEffect(Unit) { focus.requestFocus() }
    val edge = if (wrong != null) c.danger else if (focused) c.accent else c.fold
    Column(modifier, Arrangement.spacedBy(6.dp)) {
        BasicTextField(
            state,
            Modifier.fillMaxWidth().focusRequester(focus).semantics {
                contentDescription = label
                if (wrong != null) error(wrong)
            },
            textStyle = Type.body.copy(color = c.ink),
            keyboardOptions = KeyboardOptions(capitalization = capitals, autoCorrectEnabled = capitals != KeyboardCapitalization.None),
            lineLimits = lines,
            interactionSource = touch,
            cursorBrush = SolidColor(c.accentInk),
            decorator = { inner ->
                Box(
                    Modifier.heightIn(min = 52.dp).background(c.surface, RoundedCornerShape(12.dp))
                        .border(if (focused || wrong != null) 2.dp else 1.dp, edge, RoundedCornerShape(12.dp)).padding(horizontal = 16.dp, vertical = 14.dp),
                ) { inner() }
            },
        )
        if (wrong != null) Words(wrong, Type.note, colour = c.danger)
    }
}

/** Three dots, with Edit and Delete. */
@Composable
internal fun RowMenu(name: String, edit: () -> Unit, delete: () -> Unit, editLabel: String = stringResource(R.string.edit)) {
    val c = LocalColours.current
    var open by remember { mutableStateOf(false) }
    Box {
        IconAct(Glyph.More, stringResource(R.string.more_for, name), { open = true }, colour = c.muted, size = 20.dp)
        DropdownMenu(open, { open = false }, shape = RoundedCornerShape(12.dp), containerColor = c.surface) {
            DropdownMenuItem({ Words(editLabel, Type.body) }, { open = false; edit() })
            DropdownMenuItem({ Words(stringResource(R.string.delete), Type.body, colour = c.danger) }, { open = false; delete() })
        }
    }
}

/** A page's main action, at the bottom right where a thumb reaches. */
@Composable
internal fun MainAction(label: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val c = LocalColours.current
    val shape = RoundedCornerShape(16.dp)
    Row(
        modifier.heightIn(min = 56.dp).shadow(4.dp, shape).background(c.accent, shape)
            .clickable(remember { MutableInteractionSource() }, null, role = Role.Button, onClick = onClick).padding(start = 16.dp, end = 18.dp),
        Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
    ) {
        Icon(Glyph.Plus, 22.dp, c.onAccent)
        Words(label, Type.label, colour = c.onAccent)
    }
}
