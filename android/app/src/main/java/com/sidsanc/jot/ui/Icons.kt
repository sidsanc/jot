// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Line icons on a 24 grid, the ones in the wireframes. A few paths weigh less than an icon library. */
internal enum class Glyph(val path: String, val grid: Float = 24f, val weight: Float = 1.75f) {
    Mic("M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zM5 11a7 7 0 0 0 14 0M12 18v3"),
    Lock("M7 10h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2zM8 10V7a4 4 0 0 1 8 0v3"),
    Person("M12 5a3.5 3.5 0 1 1 0 7a3.5 3.5 0 1 1 0-7zM5 20a7 7 0 0 1 14 0"),
    Cursor("M9 4h6M9 20h6M12 4v16"),
    Keyboard("M5 6h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2zM7 10h.01M11 10h.01M15 10h.01M8 14h8"),
    Edit("M4 20l1-4L16 5l3 3L8 19z"),
    Lines("M4 6h16M4 11h16M4 16h9"),
    Send("M4 12l16-8-6 16-2.5-6.5z"),
    Drag("M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"),
    Back("M19 12H5M11 6l-6 6 6 6"),
    Close("M6 6l12 12M18 6L6 18"),
    Search("M11 5a6 6 0 1 1 0 12a6 6 0 1 1 0-12zM20 20l-4.5-4.5"),
    Copy("M10 8h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-8a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2zM16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"),
    Trash("M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"),
    More("M12 4.5h.01M12 12h.01M12 19.5h.01", weight = 3f),
    Plus("M12 5v14M5 12h14"),
    Chevron("M9 6l6 6-6 6"),
    Wave("M4 10v4M8 6v12M12 9v6M16 5v14M20 10v4"),
    Style("M5 6h14M12 6v13M9 19h6"),
    Moon("M19 14a8 8 0 0 1-10-10 8 8 0 1 0 10 10z"),
    Download("M12 4v11M7 11l5 5 5-5M5 20h14"),
    Phone("M6 4h3l2 5-2.5 1.5a11 11 0 0 0 5 5L15 13l5 2v3a2 2 0 0 1-2 2A14 14 0 0 1 4 6a2 2 0 0 1 2-2z"),
    Warning("M12 4l9 16H3zM12 10v4M12 17h.01"),
    Cloud("M7 18h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 11.1 3.5 3.5 0 0 0 7 18z"),
    Clock("M12 3a9 9 0 1 1 0 18a9 9 0 1 1 0-18zM12 7v5l3 2"),
    Book("M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11"),
    Snippet("M8 6l-5 6 5 6M16 6l5 6-5 6"),
    People("M9 6a3 3 0 1 1 0 6a3 3 0 1 1 0-6zM3 19a6 6 0 0 1 12 0M16 6a3 3 0 0 1 0 6M17 15a5 5 0 0 1 4 4"),
    Gear(
        "M12 9a3 3 0 1 1 0 6a3 3 0 1 1 0-6zM12 5a7 7 0 1 1 0 14a7 7 0 1 1 0-14zM12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5" +
            "M5.3 5.3l1.8 1.8M16.9 16.9l1.8 1.8M5.3 18.7l1.8-1.8M16.9 7.1l1.8-1.8",
    ),

    /** The J.O.T mark: a microphone made of J, O and T. */
    Mark(
        "M15.4 5.4a5.6 5.6 0 1 1 0 11.2a5.6 5.6 0 1 1 0-11.2zM26 3.6V13a9.4 9.4 0 0 1-18.23 3.21M16.6 22.4V28.4M11 28.4h11.2",
        grid = 32f, weight = 3.6f,
    ),
}

/** Decoration only: the words beside it, or the control around it, say what it means. */
@Composable
internal fun Icon(glyph: Glyph, size: Dp = 24.dp, colour: Color = LocalColours.current.ink, modifier: Modifier = Modifier) {
    Spacer(
        modifier.size(size).drawWithCache {
            val path = PathParser().parsePathString(glyph.path).toPath()
            val by = this.size.width / glyph.grid
            // Interface icons keep their line weight when drawn small. The mark scales as one shape.
            val weight = if (glyph == Glyph.Mark) glyph.weight else glyph.weight * maxOf(1f, 24.dp.toPx() / this.size.width)
            val line = Stroke(weight, cap = StrokeCap.Round, join = StrokeJoin.Round)
            onDrawBehind { scale(by, pivot = androidx.compose.ui.geometry.Offset.Zero) { drawPath(path, colour, style = line) } }
        },
    )
}
