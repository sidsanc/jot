// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.selection.LocalTextSelectionColors
import androidx.compose.foundation.text.selection.TextSelectionColors
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import com.sidsanc.jot.R

/** The Ember colours. The values and what each is for are in design/tokens_src.py. */
@Immutable
internal data class Colours(
    val dark: Boolean,
    val bed: Color,
    val surface: Color,
    val sunk: Color,
    val ink: Color,
    val muted: Color,
    val faint: Color,
    val rule: Color,
    val fold: Color,
    val accent: Color,
    val accentInk: Color,
    val accentWash: Color,
    val onAccent: Color,
    val field1: Color,
    val field2: Color,
    val windowGlass: Color,
    val windowPane: Color,
    val lens: Color,
    val ok: Color,
    val warn: Color,
    val danger: Color,
    val dangerWash: Color,
)

private val Light = Colours(
    dark = false,
    bed = Color(0xFFF6F3F1), surface = Color(0xFFFFFFFF), sunk = Color(0xFFEFEAE7),
    ink = Color(0xFF17141A), muted = Color(0xFF5D5660), faint = Color(0xFF8E8690),
    rule = Color(0xFFE4DDD9), fold = Color(0xFFCFC6C1),
    accent = Color(0xFFFF4F1F), accentInk = Color(0xFFB8330C), accentWash = Color(0xFFFFE7DE), onAccent = Color(0xFF17141A),
    field1 = Color(0xFFFFCCB5), field2 = Color(0xFFFF996E),
    windowGlass = Color(1f, 1f, 1f, .70f), windowPane = Color(1f, 1f, 1f, .90f), lens = Color(1f, 1f, 1f, .50f),
    ok = Color(0xFF1D6E43), warn = Color(0xFF8A5800), danger = Color(0xFFB42318), dangerWash = Color(0xFFFCEDEB),
)

private val Dark = Colours(
    dark = true,
    bed = Color(0xFF121014), surface = Color(0xFF1C181E), sunk = Color(0xFF17131A),
    ink = Color(0xFFF3EEEA), muted = Color(0xFFADA4AB), faint = Color(0xFF6E6670),
    rule = Color(0xFF2B252D), fold = Color(0xFF3B343D),
    accent = Color(0xFFFF6A3D), accentInk = Color(0xFFFF8A66), accentWash = Color(0xFF3A1E17), onAccent = Color(0xFF17141A),
    field1 = Color(0xFF5C2114), field2 = Color(0xFF9E3317),
    windowGlass = Color(0xFF18131A).copy(alpha = .70f), windowPane = Color(0xFF18131A).copy(alpha = .90f),
    lens = Color(0xFF18131A).copy(alpha = .50f),
    ok = Color(0xFF5CCB8F), warn = Color(0xFFE9B44C), danger = Color(0xFFFF7A6E), dangerWash = Color(0xFF3A1A18),
)

internal val LocalColours = staticCompositionLocalOf { Light }

internal val GoogleSans = FontFamily(
    Font(R.font.google_sans_regular, FontWeight.Normal),
    Font(R.font.google_sans_semibold, FontWeight.SemiBold),
)

private fun type(size: Int, line: Int, strong: Boolean = false, tight: Float = 0f) = TextStyle(
    fontFamily = GoogleSans,
    fontSize = size.sp,
    lineHeight = line.sp,
    fontWeight = if (strong) FontWeight.SemiBold else FontWeight.Normal,
    letterSpacing = tight.em,
)

internal object Type {
    val display = type(40, 44, strong = true, tight = -.02f)
    val count = type(30, 36, strong = true, tight = -.02f)
    val title = type(24, 30, strong = true, tight = -.01f)
    val heading = type(20, 26, strong = true)
    val body = type(16, 23)
    val strong = type(16, 22, strong = true)
    val small = type(14, 20)
    val label = type(14, 20, strong = true)
    val note = type(13, 18)
    val tag = type(13, 18, strong = true)
    val nav = type(12, 16)
    val numbers = TextStyle(fontFamily = FontFamily.Monospace, fontSize = 13.sp, lineHeight = 18.sp)
}

/** Text in a token colour. */
@Composable
internal fun Words(
    text: String,
    style: TextStyle,
    modifier: Modifier = Modifier,
    colour: Color = LocalColours.current.ink,
    maxLines: Int = Int.MAX_VALUE,
) {
    BasicText(text, modifier, style.copy(color = colour), overflow = TextOverflow.Ellipsis, maxLines = maxLines)
}

@Composable
internal fun JotTheme(dark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val colours = if (dark) Dark else Light
    CompositionLocalProvider(
        LocalColours provides colours,
        LocalTextSelectionColors provides TextSelectionColors(colours.accentInk, colours.accent.copy(alpha = .3f)),
        content = content,
    )
}
