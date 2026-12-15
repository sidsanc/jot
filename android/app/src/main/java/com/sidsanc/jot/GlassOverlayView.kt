// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

import android.content.Context
import android.graphics.Canvas
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Shader
import android.os.SystemClock
import android.text.TextUtils
import android.util.AttributeSet
import android.view.MotionEvent
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/**
 * The floating disc and the pill that grows out of it. The window does not
 * take focus, so the keyboard stays up.
 */
class GlassOverlayView @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
) : View(context, attrs) {

    interface Listener {
        fun onHoldStart()
        fun onHoldEnd()
        fun onDrag(dx: Float, dy: Float)
        fun onDragEnd()
        fun onCopy()
    }

    var listener: Listener? = null
    var anchorEnd: Boolean = true
    var phase: TakeSurface = TakeSurface.Idle
        private set
    var partial: String = ""
        private set
    var level: Float = 0.15f

    private val disc = dp(56f)
    private val rim = dp(4f)
    private val pillHeight = dp(52f)
    private val gap = dp(8f)
    private val glass = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xCC141016.toInt() }
    private val edge = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1f)
        color = 0x24FFFFFF
    }
    private val markPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
        color = 0xFFF6F1EE.toInt()
    }
    private val wordPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = 0xFFF6F1EE.toInt()
        textSize = dp(14f)
    }
    private val stampPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = 0xFF7BE0A8.toInt()
        textSize = dp(11f)
        isFakeBoldText = true
        letterSpacing = 0.06f
    }
    private val copyFill = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xFFFF4F1F.toInt() }
    private val copyText = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = 0xFF17141A.toInt()
        textSize = dp(13f)
        isFakeBoldText = true
        textAlign = Paint.Align.CENTER
    }
    private val ribbon = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeWidth = dp(1.8f)
    }
    private val glow = Paint(Paint.ANTI_ALIAS_FLAG)
    private val copyBounds = RectF()
    private var originX = 0f
    private var originY = 0f
    private var lastX = 0f
    private var lastY = 0f
    private var dragging = false
    private val dim = Runnable {
        if (phase == TakeSurface.Idle) alpha = 0.72f
    }
    private var ribbonStart = 0L
    private var morph = 0f

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_YES
        contentDescription = context.getString(R.string.dictate_action)
        isClickable = true
    }

    fun show(next: TakeSurface, text: String) {
        phase = next
        partial = text
        if (next == TakeSurface.Listening && ribbonStart == 0L) {
            ribbonStart = SystemClock.uptimeMillis()
        }
        if (next != TakeSurface.Listening) ribbonStart = 0L
        alpha = 1f
        removeCallbacks(dim)
        if (next == TakeSurface.Idle) postDelayed(dim, 3_000)
        contentDescription = when (next) {
            TakeSurface.Listening -> context.getString(R.string.state_listening)
            TakeSurface.Inserted -> context.getString(R.string.state_inserted)
            TakeSurface.Holding -> context.getString(R.string.state_held)
            TakeSurface.HeardNothing -> context.getString(R.string.state_nothing)
            TakeSurface.Idle -> context.getString(R.string.dictate_action)
        }
        requestLayout()
        invalidate()
        if (next == TakeSurface.Listening) postInvalidateOnAnimation()
    }

    fun buttonSize(): Int = disc.toInt()

    fun desiredWidth(): Int {
        val pill = pillWidth()
        val body = if (pill == 0f) disc else disc + gap + pill
        return (body + rim * 2f).toInt()
    }

    fun desiredHeight(): Int = (disc + rim * 2f).toInt()

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        setMeasuredDimension(desiredWidth(), desiredHeight())
    }

    override fun onDraw(canvas: Canvas) {
        val button = buttonRect()
        val live = phase == TakeSurface.Listening
        val target = if (live) 1f else 0f
        morph += (target - morph) * 0.22f
        val elapsed = if (ribbonStart == 0L) 0f else (SystemClock.uptimeMillis() - ribbonStart).toFloat()
        canvas.drawOval(button, glass)
        edge.color = 0x24FFFFFF.toInt()
        edge.strokeWidth = dp(1f)
        edge.alpha = ((1f - morph) * 0x24).toInt().coerceIn(0, 255)
        canvas.drawOval(button, edge)
        edge.alpha = 255
        drawLivingMark(canvas, button, morph, live, elapsed)
        if (kotlin.math.abs(morph - target) > 0.02f || live) postInvalidateOnAnimation()
        copyBounds.setEmpty()
        val pill = pillRect() ?: return
        canvas.drawRoundRect(pill, pill.height() / 2f, pill.height() / 2f, glass)
        canvas.drawRoundRect(pill, pill.height() / 2f, pill.height() / 2f, edge)
        when (phase) {
            TakeSurface.Listening -> Unit
            TakeSurface.Inserted -> drawStampAndWords(canvas, pill, context.getString(R.string.stamp_inserted), partial, 0xFFF6F1EE.toInt())
            TakeSurface.Holding -> drawHolding(canvas, pill)
            TakeSurface.HeardNothing -> drawWords(canvas, pill, context.getString(R.string.state_nothing), 0xFFC9BFC3.toInt())
            TakeSurface.Idle -> Unit
        }
    }

    private var armed = false

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                alpha = 1f
                removeCallbacks(dim)
                if (phase == TakeSurface.Holding && copyBounds.contains(event.x, event.y)) {
                    listener?.onCopy()
                    armed = false
                    return true
                }
                originX = event.rawX
                originY = event.rawY
                lastX = originX
                lastY = originY
                dragging = false
                armed = buttonRect().contains(event.x, event.y)
                return true
            }
            MotionEvent.ACTION_MOVE -> {
                val travelledX = event.rawX - originX
                val travelledY = event.rawY - originY
                val slop = dp(12f)
                if (!dragging && travelledX * travelledX + travelledY * travelledY > slop * slop) {
                    dragging = true
                    armed = false
                    listener?.onDrag(event.rawX - lastX, event.rawY - lastY)
                } else if (dragging) {
                    listener?.onDrag(event.rawX - lastX, event.rawY - lastY)
                }
                lastX = event.rawX
                lastY = event.rawY
                return true
            }
            MotionEvent.ACTION_UP -> {
                if (dragging) {
                    listener?.onDragEnd()
                } else if (armed) {
                    if (phase == TakeSurface.Listening) listener?.onHoldEnd() else listener?.onHoldStart()
                }
                dragging = false
                armed = false
                return true
            }
            MotionEvent.ACTION_CANCEL -> {
                if (dragging) listener?.onDragEnd()
                dragging = false
                armed = false
                return true
            }
        }
        return super.onTouchEvent(event)
    }

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.addAction(
            AccessibilityNodeInfo.AccessibilityAction(
                AccessibilityNodeInfo.ACTION_CLICK,
                context.getString(R.string.dictate_action),
            ),
        )
    }

    override fun performAccessibilityAction(action: Int, arguments: android.os.Bundle?): Boolean {
        if (action == AccessibilityNodeInfo.ACTION_CLICK) {
            if (phase == TakeSurface.Listening) listener?.onHoldEnd() else listener?.onHoldStart()
            return true
        }
        return super.performAccessibilityAction(action, arguments)
    }

    private fun drawLivingMark(canvas: Canvas, button: RectF, morph: Float, live: Boolean, elapsed: Float) {
        val t = morph.coerceIn(0f, 1f)
        val steps = 48
        val neon = intArrayOf(0xFFFF4F1F.toInt(), 0xFFFF2D7A.toInt(), 0xFFA66BFF.toInt())
        val ink = if (phase == TakeSurface.HeardNothing) 0xFFC9BFC3.toInt() else 0xFFF6F1EE.toInt()
        val freqs = floatArrayOf(6f, 8f, 5f)
        for (strand in 0..2) {
            val path = android.graphics.Path()
            for (step in 0..steps) {
                val u = step / steps.toFloat()
                val logo = logoPoint(button, strand, u)
                val wave = wavePoint(button, strand, u, elapsed, freqs[strand])
                val x = logo.first + (wave.first - logo.first) * t
                val y = logo.second + (wave.second - logo.second) * t
                if (step == 0) path.moveTo(x, y) else path.lineTo(x, y)
            }
            if (t > 0.82f) path.close()
            ribbon.color = mix(ink, neon[strand], t)
            ribbon.strokeWidth = dp(2.2f) * (1f - t) + dp(1.7f) * t
            canvas.drawPath(path, ribbon)
        }
    }

    private fun logoPoint(button: RectF, strand: Int, u: Float): Pair<Float, Float> {
        val point = when (strand) {
            0 -> {
                val angle = (u * PI * 2.0).toFloat()
                15.4f + 5.6f * cos(angle) to 11f + 5.6f * sin(angle)
            }
            1 -> {
                if (u < 0.4f) {
                    val v = u / 0.4f
                    26f to 3.6f + (13f - 3.6f) * v
                } else {
                    cubic( (u - 0.4f) / 0.6f, 26f to 13f, 26f to 20f, 20f to 22f, 12f to 18f)
                }
            }
            else -> {
                if (u < 0.5f) {
                    val v = u / 0.5f
                    16.6f to 22.4f + (28.4f - 22.4f) * v
                } else {
                    val v = (u - 0.5f) / 0.5f
                    11f + (22.2f - 11f) * v to 28.4f
                }
            }
        }
        val scale = dp(24f) / 32f
        val ox = button.centerX() - 16f * scale
        val oy = button.centerY() - 16f * scale
        return ox + point.first * scale to oy + point.second * scale
    }

    private fun wavePoint(button: RectF, strand: Int, u: Float, elapsed: Float, lobes: Float): Pair<Float, Float> {
        val angle = (u * PI * 2.0).toFloat()
        val base = button.width() / 2f - dp(2.4f)
        val amp = dp(2.6f) * (0.28f + level.coerceIn(0f, 1f) * 0.72f)
        val phase = strand * 2.1f
        val radius = base + amp * sin(lobes * angle + elapsed * 0.004 * lobes + phase).toFloat()
        return button.centerX() + cos(angle) * radius to button.centerY() + sin(angle) * radius
    }

    private fun cubic(u: Float, a: Pair<Float, Float>, b: Pair<Float, Float>, c: Pair<Float, Float>, d: Pair<Float, Float>): Pair<Float, Float> {
        val m = 1f - u
        val x = m * m * m * a.first + 3f * m * m * u * b.first + 3f * m * u * u * c.first + u * u * u * d.first
        val y = m * m * m * a.second + 3f * m * m * u * b.second + 3f * m * u * u * c.second + u * u * u * d.second
        return x to y
    }

    private fun mix(from: Int, to: Int, t: Float): Int {
        fun channel(shift: Int): Int {
            val a = (from shr shift) and 0xff
            val b = (to shr shift) and 0xff
            return (a + ((b - a) * t)).toInt().coerceIn(0, 255)
        }
        return (0xFF shl 24) or (channel(16) shl 16) or (channel(8) shl 8) or channel(0)
    }

    private fun drawListening(canvas: Canvas, pill: RectF) {
        val ribbonLeft = if (anchorEnd) pill.left + dp(46f) else pill.left + dp(16f)
        val ribbonRight = if (partial.isBlank()) {
            if (anchorEnd) pill.right - dp(16f) else pill.right - dp(46f)
        } else {
            ribbonLeft + dp(88f)
        }
        val elapsed = if (ribbonStart == 0L) 0f else (SystemClock.uptimeMillis() - ribbonStart).toFloat()
        val colors = intArrayOf(0xFFFF4F1F.toInt(), 0xFFFFB21E.toInt(), 0xFFFF2D7A.toInt(), 0xFFA66BFF.toInt())
        val speeds = floatArrayOf(1f, 1.35f, 1.7f, 2f)
        for (strand in 0..3) {
            ribbon.color = colors[strand]
            val path = android.graphics.Path()
            val width = (ribbonRight - ribbonLeft).coerceAtLeast(1f)
            var step = 0
            while (step <= 24) {
                val u = step / 24f
                val amp = pill.height() * 0.22f * (0.18f + level.coerceIn(0f, 1f) * 0.82f)
                val y = pill.centerY() + amp * sin(PI * u).toFloat().let { base ->
                    var shaped = 1f
                    var n = 0
                    while (n < 2) {
                        shaped *= base
                        n += 1
                    }
                    shaped * sin(
                        2.0 * PI * u * (1.3 + 0.4 * strand) +
                            elapsed * 2.0 * PI / 2600.0 * speeds[strand] + 1.9 * strand,
                    ).toFloat()
                }
                val x = ribbonLeft + width * u
                if (step == 0) path.moveTo(x, y) else path.lineTo(x, y)
                step += 1
            }
            canvas.drawPath(path, ribbon)
        }
        if (partial.isNotBlank()) {
            val textLeft = ribbonLeft + dp(96f)
            drawWords(canvas, pill, partial, 0xFFF6F1EE.toInt(), textLeft, pill.right - dp(14f))
        }
    }

    private fun drawHolding(canvas: Canvas, pill: RectF) {
        drawStampAndWords(canvas, pill, context.getString(R.string.stamp_held), partial, 0xFFF6F1EE.toInt())
        val chip = dp(28f)
        val chipWidth = dp(64f)
        val right = pill.right - dp(12f)
        copyBounds.set(right - chipWidth, pill.centerY() - chip / 2f, right, pill.centerY() + chip / 2f)
        canvas.drawRoundRect(copyBounds, chip / 2f, chip / 2f, copyFill)
        canvas.drawText(
            context.getString(R.string.copy),
            copyBounds.centerX(),
            copyBounds.centerY() - (copyText.ascent() + copyText.descent()) / 2f,
            copyText,
        )
    }

    private fun drawStampAndWords(canvas: Canvas, pill: RectF, stamp: String, words: String, wordColor: Int) {
        val left = if (anchorEnd) pill.left + dp(46f) else pill.left + dp(16f)
        stampPaint.color = if (phase == TakeSurface.Holding) 0xFFC9BFC3.toInt() else 0xFF7BE0A8.toInt()
        val baseline = pill.centerY() - (stampPaint.ascent() + stampPaint.descent()) / 2f
        canvas.drawText(stamp, left, baseline, stampPaint)
        drawWords(canvas, pill, words, wordColor, left + stampPaint.measureText(stamp) + dp(8f), pill.right - dp(78f))
    }

    private fun drawWords(canvas: Canvas, pill: RectF, text: String, color: Int, left: Float = pill.left + dp(46f), right: Float = pill.right - dp(14f)) {
        if (text.isBlank() || right <= left) return
        wordPaint.color = color
        val shown = TextUtils.ellipsize(text, android.text.TextPaint(wordPaint), right - left, TextUtils.TruncateAt.START)
        val baseline = pill.centerY() - (wordPaint.ascent() + wordPaint.descent()) / 2f
        canvas.drawText(shown, 0, shown.length, left, baseline, wordPaint)
    }

    private fun drawMark(canvas: Canvas, cx: Float, cy: Float, size: Float, live: Boolean) {
        canvas.save()
        canvas.translate(cx, cy)
        val scale = size / 32f
        canvas.scale(scale, scale)
        canvas.translate(-16f, -16f)
        markPaint.strokeWidth = 3.6f
        markPaint.shader = if (live) {
            LinearGradient(8f, 28f, 26f, 4f, intArrayOf(0xFFFF4F1F.toInt(), 0xFFFFB21E.toInt(), 0xFFFF2D7A.toInt(), 0xFFA66BFF.toInt()), null, Shader.TileMode.CLAMP)
        } else {
            null
        }
        if (!live) {
            markPaint.color = if (phase == TakeSurface.HeardNothing) 0xFFC9BFC3.toInt() else 0xFFF6F1EE.toInt()
        }
        canvas.drawCircle(15.4f, 11f, 5.6f, markPaint)
        canvas.drawLine(26f, 3.6f, 26f, 13f, markPaint)
        val hook = android.graphics.Path()
        hook.moveTo(26f, 13f)
        hook.cubicTo(26f, 20f, 20f, 22f, 12f, 18f)
        canvas.drawPath(hook, markPaint)
        canvas.drawLine(16.6f, 22.4f, 16.6f, 28.4f, markPaint)
        canvas.drawLine(11f, 28.4f, 22.2f, 28.4f, markPaint)
        canvas.restore()
    }

    private fun buttonRect(): RectF {
        val top = rim
        val left = if (anchorEnd) width - rim - disc else rim
        return RectF(left, top, left + disc, top + disc)
    }

    private fun pillRect(): RectF? {
        val pill = pillWidth()
        if (pill == 0f) return null
        val top = (height - pillHeight) / 2f
        return if (anchorEnd) {
            val right = width - rim - disc - gap
            RectF(right - pill, top, right, top + pillHeight)
        } else {
            val left = rim + disc + gap
            RectF(left, top, left + pill, top + pillHeight)
        }
    }

    private fun pillWidth(): Float {
        return when (phase) {
            TakeSurface.Idle -> 0f
            TakeSurface.Listening -> 0f
            TakeSurface.Inserted -> 0f
            TakeSurface.Holding -> dp(300f)
            TakeSurface.HeardNothing -> 0f
        }
    }

    private fun dp(value: Float): Float = value * resources.displayMetrics.density
}
