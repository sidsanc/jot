// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.LinearGradient
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.Shader
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.toRect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.graphics.asAndroidPath
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.round

/**
 * The Ember field behind the app's glass. It is soft, so it is painted once at a
 * quarter of the screen's size and stretched: about 1 MB in place of 18.
 */
internal class Field(val picture: ImageBitmap, val size: IntSize)

internal val LocalField = staticCompositionLocalOf<Field?> { null }

/** Fills the window with the field and lets glass inside it show the same field. */
@Composable
internal fun FieldGround(content: @Composable BoxScope.() -> Unit) {
    val colours = LocalColours.current
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val size = IntSize(constraints.maxWidth, constraints.maxHeight)
        // The first size is the whole window: the keyboard moves the content inside, not this box.
        val field = remember(size, colours) { Field(paintField(size, colours), size) }
        CompositionLocalProvider(LocalField provides field) {
            Box(Modifier.fillMaxSize().drawBehind { drawField(field, IntOffset.Zero) }, content = content)
        }
    }
}

private fun DrawScope.drawField(field: Field, from: IntOffset) {
    drawImage(field.picture, dstOffset = -from, dstSize = field.size, filterQuality = FilterQuality.Low)
}

private fun paintField(size: IntSize, c: Colours): ImageBitmap {
    val bitmap = Bitmap.createBitmap((size.width / 4).coerceAtLeast(1), (size.height / 4).coerceAtLeast(1), Bitmap.Config.ARGB_8888)
    val canvas = Canvas(bitmap)
    canvas.drawColor(c.bed.toArgb())
    // Drawn on the wireframe's 411 x 891 grid, with the gradients on a unit square stretched over it.
    canvas.scale(bitmap.width / GRID_W, bitmap.height / GRID_H)
    val stretch = Matrix().apply { setScale(GRID_W, GRID_H) }
    val paint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.DITHER_FLAG)
    val f1 = c.field1
    val f2 = c.field2
    paint.shader = LinearGradient(
        .6f, 0f, .4f, 1f, intArrayOf(f1.copy(alpha = 0f).toArgb(), f1.copy(alpha = .9f).toArgb()), floatArrayOf(.12f, 1f), Shader.TileMode.CLAMP,
    ).apply { setLocalMatrix(stretch) }
    canvas.drawRect(0f, 0f, GRID_W, GRID_H, paint)
    paint.shader = null
    for (i in 0 until 5) {
        val y = 230 + i * 140
        val wave = "M0 $y C90 ${y - 64} 170 ${y + 44} 250 ${y - 8} S370 ${y - 56} 411 ${y - 12} V${y + 22} " +
            "C350 ${y - 28} 310 ${y - 2} 250 ${y + 24} S90 ${y - 34} 0 ${y + 34}Z"
        paint.color = f2.copy(alpha = (if (c.dark) .10f else .14f) + i * .04f).toArgb()
        canvas.drawPath(PathParser().parsePathString(wave).toPath().asAndroidPath(), paint)
    }
    paint.color = android.graphics.Color.BLACK
    paint.shader = RadialGradient(
        .1f, .96f, .7f, f2.copy(alpha = .95f).toArgb(), f2.copy(alpha = 0f).toArgb(), Shader.TileMode.CLAMP,
    ).apply { setLocalMatrix(stretch) }
    canvas.drawRect(0f, 0f, GRID_W, GRID_H, paint)
    return bitmap.asImageBitmap()
}

/**
 * Painted glass: the field through a tint, thinner at the rim, with a lit edge
 * and a low shadow. There is no blur to pay for.
 */
@Composable
internal fun Modifier.glass(tint: Color, radius: Dp, bevel: Dp, rim: Float = .72f): Modifier {
    val field = LocalField.current ?: return this
    val dark = LocalColours.current.dark
    var at by remember { mutableStateOf(IntOffset.Zero) }
    return onGloballyPositioned { at = it.positionInRoot().round() }.drawWithCache {
        val r = radius.toPx()
        val b = bevel.toPx()
        val outline = Path().apply { addRoundRect(RoundRect(size.toRect(), CornerRadius(r))) }
        val outer = tint.alpha * rim
        // Laid over the rim's tint, this brings the middle to the full tint.
        val inner = tint.copy(alpha = 1 - (1 - tint.alpha) / (1 - outer))
        val light = Brush.linearGradient(
            0f to Color.White.copy(alpha = if (dark) .42f else 1f),
            .45f to Color.White.copy(alpha = if (dark) .08f else .45f),
            1f to Color.White.copy(alpha = if (dark) .22f else .85f),
            start = Offset.Zero,
            end = Offset(size.width * .7f, size.height),
        )
        val shadow = if (dark) Color.Black.copy(alpha = .34f) else Color(0xFF5A1E0A).copy(alpha = .10f)
        onDrawBehind {
            drawRoundRect(shadow, Offset(-1.dp.toPx(), 3.dp.toPx()), Size(size.width + 2.dp.toPx(), size.height + 2.dp.toPx()), CornerRadius(r + 1.dp.toPx()))
            clipPath(outline) {
                drawField(field, at)
                drawRect(tint.copy(alpha = outer))
            }
            drawRoundRect(inner, Offset(b, b), Size(size.width - 2 * b, size.height - 2 * b), CornerRadius((r - b).coerceAtLeast(12.dp.toPx())))
            val w = 1.5.dp.toPx()
            drawRoundRect(light, Offset(w / 2, w / 2), Size(size.width - w, size.height - w), CornerRadius(r - w / 2), style = Stroke(w))
        }
    }
}

private const val GRID_W = 411f
private const val GRID_H = 891f
