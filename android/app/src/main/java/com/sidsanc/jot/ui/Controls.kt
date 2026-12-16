// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

internal enum class Kind { Primary, Plain, Danger, Text }

/** A rounded button. It can be drawn 40 dp high, but always takes touches over 48. */
@Composable
internal fun Act(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    kind: Kind = Kind.Primary,
    glyph: Glyph? = null,
    height: Dp = 40.dp,
    enabled: Boolean = true,
) {
    val c = LocalColours.current
    val touch = remember { MutableInteractionSource() }
    val pressed by touch.collectIsPressedAsState()
    val scale by animateFloatAsState(if (pressed) .97f else 1f, tween(140), label = "press")
    val (fill, ink, edge) = when {
        !enabled -> Triple(c.sunk, c.muted, c.rule)
        kind == Kind.Primary -> Triple(c.accent, c.onAccent, null)
        kind == Kind.Plain -> Triple(c.surface, c.ink, c.fold)
        kind == Kind.Danger -> Triple(c.surface, c.danger, c.danger)
        else -> Triple(Color.Transparent, c.accentInk, null)
    }
    Box(
        modifier
            .heightIn(min = 48.dp)
            .clickable(touch, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
            .graphicsLayer { scaleX = scale; scaleY = scale },
        contentAlignment = Alignment.Center,
        propagateMinConstraints = false,
    ) {
        Row(
            (if (height > 48.dp) Modifier.fillMaxWidth() else Modifier)
                .heightIn(min = height)
                .background(fill, CircleShape)
                .then(if (edge != null) Modifier.border(1.dp, edge, CircleShape) else Modifier)
                .padding(horizontal = 20.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (glyph != null) Icon(glyph, 18.dp, ink)
            Words(label, Type.label.copy(textAlign = TextAlign.Center), colour = ink)
        }
    }
}

/** A bare icon with a 48 dp target. */
@Composable
internal fun IconAct(glyph: Glyph, label: String, onClick: () -> Unit, modifier: Modifier = Modifier, colour: Color = LocalColours.current.ink, size: Dp = 24.dp) {
    Box(
        modifier
            .size(48.dp)
            .clickable(remember { MutableInteractionSource() }, indication = null, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) { Icon(glyph, size, colour) }
}

/** One plain statement with an icon beside it. */
@Composable
internal fun Fact(glyph: Glyph, head: String, sub: String? = null, modifier: Modifier = Modifier) {
    val c = LocalColours.current
    Row(modifier.fillMaxWidth().semantics(mergeDescendants = true) {}, horizontalArrangement = Arrangement.spacedBy(18.dp)) {
        Icon(glyph, 24.dp, c.accentInk)
        Column {
            Words(head, if (sub == null) Type.body else Type.strong)
            if (sub != null) Words(sub, Type.small, colour = c.muted)
        }
    }
}

/** Something is off, and one button puts it right. */
@Composable
internal fun Banner(glyph: Glyph, head: String, sub: String, action: String, danger: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val c = LocalColours.current
    Row(
        modifier.fillMaxWidth().background(if (danger) c.dangerWash else c.sunk, RoundedCornerShape(16.dp)).padding(16.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Icon(glyph, 22.dp, if (danger) c.danger else c.warn)
        Column {
            Words(head, Type.strong)
            Words(sub, Type.note, colour = c.muted)
            Act(action, onClick, Modifier.padding(top = 6.dp))
        }
    }
}

@Composable
internal fun Chip(label: String, dot: Color, modifier: Modifier = Modifier) {
    val c = LocalColours.current
    Row(
        modifier.heightIn(min = 32.dp).background(c.surface, CircleShape).border(1.dp, c.rule, CircleShape).padding(horizontal = 12.dp, vertical = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(8.dp).background(dot, CircleShape))
        Words(label, Type.tag)
    }
}
