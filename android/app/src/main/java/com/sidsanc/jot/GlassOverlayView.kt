// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.ComposeShader
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PorterDuff
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.graphics.SweepGradient
import android.os.Bundle
import android.os.SystemClock
import android.provider.Settings
import android.text.TextPaint
import android.text.TextUtils
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin

/**
 * The floating button and the pill that grows out of it. While it listens, the
 * edge of the button is the waveform. [Bubble] holds the motion; this draws it.
 * The window does not take focus, so the keyboard stays up.
 */
@SuppressLint("ViewConstructor")
class GlassOverlayView(context: Context) : View(context) {

    interface Listener {
        fun onButton()
        fun onPill()
        fun onDiscard()
        fun onDrag(dx: Float, dy: Float)
        fun onDragEnd(speedX: Float, speedY: Float)
        fun onNudge(direction: Int)
    }

    var listener: Listener? = null

    /** The button is on the right edge, so the pill opens to its left. */
    var anchorEnd = true
        set(value) {
            field = value
            layOutPill()
            invalidate()
        }

    /** What went wrong, for [TakeSurface.Failed]. */
    internal var trouble = Trouble.Other

    private var phase = TakeSurface.Idle
    private var words = ""

    private val density = resources.displayMetrics.density
    private val fontScale = resources.configuration.fontScale
    private val bubble = Bubble()
    private var lastFrame = 0L
    private var grow = 0f

    // Everything below is in dp: the canvas is scaled once per frame.
    private val paths = Array(4) { Path() }
    private val markPath = Path()
    private val ring = FloatArray(POINTS * 2)
    private val point = FloatArray(2)
    private val pill = RectF()
    private val box = RectF()

    /** Each strand has all four colours, a quarter turn on from the last, so none can hide the others. */
    private val strands = Array(4) { i ->
        val a = Math.toRadians(45.0 + 90 * i)
        val x = (Bubble.RADIUS * cos(a)).toFloat()
        val y = (Bubble.RADIUS * sin(a)).toFloat()
        LinearGradient(-x, -y, x, y, intArrayOf(AMBER, EMBER, ROSE, LILAC), null, Shader.TileMode.CLAMP)
    }
    private val comet = comet()
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val line = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val picture = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val shadow = RadialGradient(
        0f, 2f, 37f,
        intArrayOf(0x4D140A0E, 0x4D140A0E, 0x2B140A0E, 0x14140A0E, 0x06140A0E, 0x00140A0E),
        floatArrayOf(0f, .65f, .74f, .83f, .91f, 1f),
        Shader.TileMode.CLAMP,
    )
    private val discShine = shine(-Bubble.RADIUS, Bubble.RADIUS)
    private val discEdge = edge(-Bubble.RADIUS, -Bubble.RADIUS, 0f, Bubble.RADIUS)
    private var pillShine: Shader? = null
    private var pillEdge: Shader? = null
    private val glowPicture by lazy(LazyThreadSafetyMode.NONE) { glowPicture() }
    private val small = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        typeface = resources.getFont(R.font.google_sans_regular)
        textSize = 12f * fontScale
    }
    private val body = TextPaint(small).apply { textSize = 14f * fontScale }
    private val strong = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        typeface = resources.getFont(R.font.google_sans_semibold)
        textSize = 14f * fontScale
        color = ON_ACCENT
        textAlign = Paint.Align.CENTER
    }

    private val dim = Runnable {
        bubble.idle = true
        wake()
    }

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_YES
        accessibilityLiveRegion = ACCESSIBILITY_LIVE_REGION_POLITE
        contentDescription = describe()
        isClickable = true
        postDelayed(dim, IDLE_AFTER)
    }

    /** Loudness, 0 to 1. The next frame picks it up. */
    fun hear(loudness: Float) {
        bubble.heard = loudness.coerceIn(0f, 1f)
    }

    fun show(next: TakeSurface, text: String) {
        val changed = next != phase
        phase = next
        words = text
        if (!changed) {
            if (pillWidth() > 0) invalidate()
            return
        }
        bubble.still = Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
        bubble.go(
            when (next) {
                TakeSurface.Listening -> Bubble.Phase.Listen
                TakeSurface.Working -> if (bubble.phase == Bubble.Phase.Listen) Bubble.Phase.Settle else Bubble.Phase.Work
                TakeSurface.Inserted, TakeSurface.Copied -> Bubble.Phase.Glow
                else -> Bubble.Phase.Rest
            },
        )
        grow = if (bubble.still) 1f else 0f
        stayBright()
        contentDescription = describe()
        layOutPill()
        requestLayout()
        wake()
    }

    fun desiredWidth(): Int = px(if (pillWidth() == 0f) BOX else BOX + GAP + pillWidth())

    fun desiredHeight(): Int = px(max(BOX, pillHeight() + 2 * ROOM))

    /** Distance from the near side of the window to the middle of the button. */
    fun buttonInset(): Int = px(BOX / 2)

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        setMeasuredDimension(desiredWidth(), desiredHeight())
    }

    override fun onDetachedFromWindow() {
        removeCallbacks(dim)
        super.onDetachedFromWindow()
    }

    private fun layOutPill() {
        val wide = pillWidth()
        if (wide == 0f) {
            pill.setEmpty()
            return
        }
        val left = if (anchorEnd) ROOM else BOX - ROOM + GAP
        val middle = desiredHeight() / density / 2
        pill.set(left, middle - pillHeight() / 2, left + wide, middle + pillHeight() / 2)
        pillShine = shine(pill.top, pill.bottom)
        pillEdge = edge(pill.left, pill.top, pill.centerX(), pill.bottom)
    }

    private fun wake() {
        lastFrame = 0L
        invalidate()
    }

    private fun stayBright() {
        bubble.idle = false
        removeCallbacks(dim)
        if (phase == TakeSurface.Idle) postDelayed(dim, IDLE_AFTER)
    }

    // ---- drawing -----------------------------------------------------------

    override fun onDraw(canvas: Canvas) {
        val now = SystemClock.uptimeMillis()
        val dt = if (lastFrame == 0L) 16f else (now - lastFrame).toFloat()
        lastFrame = now
        bubble.update(dt)
        grow = min(1f, grow + dt / 220f)

        canvas.scale(density, density)
        canvas.save()
        canvas.translate(if (anchorEnd) width / density - BOX / 2 else BOX / 2, height / density / 2)
        val faded = bubble.dim < 1f
        if (faded) canvas.saveLayerAlpha(-BOX / 2, -BOX / 2, BOX / 2, BOX / 2, (bubble.dim * 255).toInt())
        drawButton(canvas)
        if (faded) canvas.restore()
        canvas.restore()
        if (!pill.isEmpty) drawPill(canvas)

        if (!bubble.settled || (!pill.isEmpty && grow < 1f)) postInvalidateOnAnimation()
    }

    private fun drawButton(canvas: Canvas) {
        fill.color = OPAQUE
        fill.shader = shadow
        canvas.drawCircle(0f, 2f, 37f, fill)
        canvas.scale(bubble.press, bubble.press)

        trace(0)
        fill.shader = null
        fill.color = GLASS
        canvas.drawPath(paths[0], fill)
        fill.color = OPAQUE
        fill.shader = discShine
        canvas.drawPath(paths[0], fill)
        if (bubble.neon < 1f) {
            val nothing = phase == TakeSurface.HeardNothing
            line.shader = if (nothing) null else discEdge
            line.color = if (nothing) MUTED else OPAQUE
            stroke(canvas, paths[0], if (nothing) 1.5f else 1f, 1f - bubble.neon)
        }
        if (bubble.glow > 0f) {
            picture.alpha = (bubble.glow * 255).toInt()
            box.set(-BOX / 2, -BOX / 2, BOX / 2, BOX / 2)
            canvas.drawBitmap(glowPicture, null, box, picture)
        }
        if (bubble.neon > 0f) {
            line.color = OPAQUE
            line.shader = strands[0]
            for (i in HALO_WIDTH.indices) stroke(canvas, paths[0], HALO_WIDTH[i], HALO_ALPHA[i] * bubble.neon)
            for (i in 3 downTo 0) {
                if (i > 0) trace(i)
                line.shader = strands[i]
                stroke(canvas, paths[i], STRAND, bubble.neon)
            }
        }
        if (bubble.trace > 0f) drawLight(canvas)
        if (bubble.morph < 1f) drawMark(canvas)
    }

    private fun drawLight(canvas: Canvas) {
        if (bubble.still) {
            line.shader = null
            line.color = INK
            circle(canvas, STRAND, .7f * bubble.trace)
            return
        }
        canvas.save()
        canvas.rotate(bubble.lap * 360f - 90f)
        line.color = OPAQUE
        line.shader = comet
        for (i in HALO_WIDTH.indices) circle(canvas, HALO_WIDTH[i], HALO_ALPHA[i] * bubble.trace)
        circle(canvas, STRAND, bubble.trace)
        canvas.restore()
    }

    /** One strand as a smooth closed path through the mid-points of its radii. */
    private fun trace(strand: Int) {
        for (i in 0 until POINTS) {
            val a = i * Bubble.TAU / POINTS
            val r = bubble.radius(a, strand)
            ring[2 * i] = r * cos(a)
            ring[2 * i + 1] = r * sin(a)
        }
        val path = paths[strand]
        path.rewind()
        val n = 2 * POINTS
        path.moveTo((ring[n - 2] + ring[0]) / 2, (ring[n - 1] + ring[1]) / 2)
        for (i in 0 until n step 2) {
            val j = (i + 2) % n
            path.quadTo(ring[i], ring[i + 1], (ring[i] + ring[j]) / 2, (ring[i + 1] + ring[j + 1]) / 2)
        }
        path.close()
    }

    private fun drawMark(canvas: Canvas) {
        val ink = when (phase) {
            TakeSurface.HeardNothing -> MUTED
            TakeSurface.MicrophoneOff -> DANGER
            else -> INK
        }
        line.shader = null
        for (j in 0..3) {
            val gone = bubble.travelled(j)
            val e = 1f - (1f - gone).pow(3)
            markPath.rewind()
            for (i in 0..40) {
                bubble.stroke(j, i / 40f, gone, point)
                if (i == 0) markPath.moveTo(point[0], point[1]) else markPath.lineTo(point[0], point[1])
            }
            line.color = mix(ink, ARRIVES[j], (e * 1.2f).coerceAtMost(1f))
            val seen = if (bubble.still) 1f - bubble.morph else 1f - ((gone - .8f) / .2f).coerceIn(0f, 1f)
            stroke(canvas, markPath, 3.6f * Bubble.MARK_SCALE * (1 - e) + STRAND * e, seen)
        }
    }

    private fun stroke(canvas: Canvas, path: Path, width: Float, alpha: Float) {
        line.strokeWidth = width
        line.alpha = (alpha * 255).toInt()
        canvas.drawPath(path, line)
    }

    private fun circle(canvas: Canvas, width: Float, alpha: Float) {
        line.strokeWidth = width
        line.alpha = (alpha * 255).toInt()
        canvas.drawCircle(0f, 0f, Bubble.RADIUS, line)
    }

    private fun drawPill(canvas: Canvas) {
        val e = 1f - (1f - grow).pow(3)
        val scale = .9f + .1f * e
        val layers = canvas.saveCount
        if (grow < 1f) canvas.saveLayerAlpha(null, (e * 255).toInt()) else canvas.save()
        canvas.scale(scale, scale, if (anchorEnd) pill.right else pill.left, pill.centerY())
        val r = pill.height() / 2
        fill.shader = null
        fill.color = SHADE
        for (d in 6 downTo 0) canvas.drawRoundRect(pill.left - d, pill.top - d + 2, pill.right + d, pill.bottom + d + 2, r + d, r + d, fill)
        fill.color = GLASS
        canvas.drawRoundRect(pill, r, r, fill)
        fill.color = OPAQUE
        fill.shader = pillShine
        canvas.drawRoundRect(pill, r, r, fill)
        fill.shader = null
        line.color = OPAQUE
        line.shader = pillEdge
        line.strokeWidth = 1f
        canvas.drawRoundRect(pill.left + .5f, pill.top + .5f, pill.right - .5f, pill.bottom - .5f, r, r, line)
        drawWords(canvas)
        canvas.restoreToCount(layers)
    }

    private fun drawWords(canvas: Canvas) {
        val middle = pill.centerY()
        body.color = INK
        if (phase == TakeSurface.HeardNothing) {
            val s = context.getString(R.string.state_nothing)
            canvas.drawText(s, pill.centerX() - body.measureText(s) / 2, middle + 5 * fontScale, body)
            return
        }
        val held = phase == TakeSurface.Holding
        val failed = phase == TakeSurface.Failed
        val left = pill.left + 22
        val copy = context.getString(R.string.copy)
        val copyWidth = strong.measureText(copy) + 48
        small.color = if (held) MUTED else DANGER
        canvas.drawText(context.getString(if (held) R.string.held_title else if (failed) trouble.title else R.string.microphone_title), left, middle - 6 * fontScale, small)
        val sub = if (held) words.replace('\n', ' ') else context.getString(if (failed) trouble.action else R.string.microphone_action)
        val room = pill.right - left - if (held) copyWidth + 18 else 18f
        val shown = TextUtils.ellipsize(sub, body, room, TextUtils.TruncateAt.END)
        canvas.drawText(shown, 0, shown.length, left, middle + 13 * fontScale, body)
        if (held) {
            box.set(pill.right - 8 - copyWidth, pill.top + 8, pill.right - 8, pill.bottom - 8)
            fill.color = EMBER
            canvas.drawRoundRect(box, box.height() / 2, box.height() / 2, fill)
            canvas.drawText(copy, box.centerX(), middle + 5 * fontScale, strong)
        }
    }

    private fun pillWidth(): Float = when (phase) {
        TakeSurface.Holding -> 300f
        TakeSurface.HeardNothing -> 136f * min(fontScale, 1.5f)
        TakeSurface.MicrophoneOff -> 208f * min(fontScale, 1.4f)
        TakeSurface.Failed -> 236f * min(fontScale, 1.2f)
        else -> 0f
    }

    private fun pillHeight(): Float = max(52f, 44f * fontScale)

    private fun shine(top: Float, bottom: Float) = LinearGradient(
        0f, top, (bottom - top) * .3f, bottom,
        intArrayOf(0x1AFFFFFF, 0x00FFFFFF, 0x00000000, 0x57000000), floatArrayOf(0f, .45f, .451f, 1f), Shader.TileMode.CLAMP,
    )

    private fun edge(x0: Float, y0: Float, x1: Float, y1: Float) =
        LinearGradient(x0, y0, x1, y1, intArrayOf(0x75FFFFFF, 0x1AFFFFFF, 0x38FFFFFF), null, Shader.TileMode.CLAMP)

    /** One light with a tail that covers 60% of the circle. The head is at the end of the sweep. */
    private fun comet(): Shader {
        val loop = intArrayOf(AMBER, EMBER, ROSE, LILAC)
        val colors = IntArray(14)
        val stops = FloatArray(14)
        colors[0] = LILAC and 0xFFFFFF
        for (i in 0..12) {
            val back = 1 - i / 12f
            val at = min(back * 1.3f, 1f) * 3
            val n = min(2, at.toInt())
            val alpha = ((1 - back).pow(.8f) * 255).toInt()
            colors[i + 1] = (mix(loop[n], loop[n + 1], at - n) and 0xFFFFFF) or (alpha shl 24)
            stops[i + 1] = .4f + .6f * i / 12
        }
        return SweepGradient(0f, 0f, colors, stops)
    }

    /** The glow when the words have landed. Drawn once; after that only its opacity changes. */
    private fun glowPicture(): Bitmap {
        val size = px(BOX)
        val bitmap = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        canvas.scale(size / BOX, size / BOX)
        canvas.translate(BOX / 2, BOX / 2)
        val r = Bubble.RADIUS
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        fun layer(left: Int, right: Int, top: Int, foot: Int) {
            paint.shader = ComposeShader(
                LinearGradient(-r, 0f, r, 0f, intArrayOf(left, left, right, right), floatArrayOf(0f, .1f, .9f, 1f), Shader.TileMode.CLAMP),
                LinearGradient(0f, -r, 0f, r, top shl 24, foot shl 24, Shader.TileMode.CLAMP),
                PorterDuff.Mode.DST_IN,
            )
            canvas.drawCircle(0f, 0f, r, paint)
        }
        layer(EMBER, ROSE, 191, 38)
        layer(AMBER, LILAC, 13, 191)
        canvas.rotate(-90f)
        paint.shader = SweepGradient(0f, 0f, intArrayOf(EMBER, ROSE, LILAC, AMBER, EMBER), null)
        paint.style = Paint.Style.STROKE
        for (i in 0..HALO_WIDTH.size) {
            val last = i == HALO_WIDTH.size
            paint.strokeWidth = if (last) STRAND else HALO_WIDTH[i]
            paint.alpha = if (last) 255 else (HALO_ALPHA[i] * 255).toInt()
            canvas.drawCircle(0f, 0f, r, paint)
        }
        return bitmap
    }

    private fun mix(from: Int, to: Int, t: Float): Int {
        fun channel(shift: Int): Int {
            val a = (from shr shift) and 0xff
            return (a + (((to shr shift) and 0xff) - a) * t).toInt() shl shift
        }
        return OPAQUE or channel(16) or channel(8) or channel(0)
    }

    private fun px(dp: Float): Int = (dp * density + .5f).toInt()

    // ---- touch -------------------------------------------------------------

    private var originX = 0f
    private var originY = 0f
    private var lastX = 0f
    private var lastY = 0f
    private var onPill = false
    private var dragging = false
    private var tracker: VelocityTracker? = null

    @SuppressLint("ClickableViewAccessibility") // TalkBack clicks come through performAccessibilityAction
    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                originX = event.rawX
                originY = event.rawY
                lastX = originX
                lastY = originY
                dragging = false
                onPill = inPill(event)
                bubble.pressed = !onPill
                tracker?.recycle()
                tracker = VelocityTracker.obtain()
                stayBright()
                wake()
            }
            MotionEvent.ACTION_MOVE -> {
                val dx = event.rawX - originX
                val dy = event.rawY - originY
                if (!dragging && dx * dx + dy * dy > SLOP * SLOP * density * density) {
                    dragging = true
                    bubble.pressed = false
                    wake()
                }
                track(event)
                if (dragging && !onPill) listener?.onDrag(event.rawX - lastX, event.rawY - lastY)
                lastX = event.rawX
                lastY = event.rawY
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                val lifted = event.actionMasked == MotionEvent.ACTION_UP
                bubble.pressed = false
                wake()
                stayBright()
                tracker?.computeCurrentVelocity(1000)
                val speedX = tracker?.xVelocity ?: 0f
                val speedY = tracker?.yVelocity ?: 0f
                tracker?.recycle()
                tracker = null
                when {
                    dragging && !onPill -> listener?.onDragEnd(speedX, speedY)
                    !lifted -> Unit
                    onPill && abs(event.rawX - originX) > SWIPE * density -> listener?.onDiscard()
                    onPill && inPill(event) -> listener?.onPill()
                    !onPill -> listener?.onButton()
                }
                dragging = false
            }
        }
        return true
    }

    /** Speed on the screen. The window moves with the finger, so positions inside it would read as still. */
    private fun track(event: MotionEvent) {
        val moved = MotionEvent.obtain(event)
        moved.setLocation(event.rawX, event.rawY)
        tracker?.addMovement(moved)
        moved.recycle()
    }

    private fun inPill(event: MotionEvent) = !pill.isEmpty && pill.contains(event.x / density, event.y / density)

    // ---- accessibility -----------------------------------------------------

    private fun describe(): String = when (phase) {
        TakeSurface.Idle -> context.getString(R.string.dictate_action)
        TakeSurface.Listening -> context.getString(R.string.stop_action)
        TakeSurface.Working -> context.getString(R.string.state_working)
        TakeSurface.Inserted -> context.getString(R.string.state_inserted)
        TakeSurface.Holding -> context.getString(R.string.state_held, words)
        TakeSurface.Copied -> context.getString(R.string.state_copied)
        TakeSurface.HeardNothing -> context.getString(R.string.state_nothing)
        TakeSurface.MicrophoneOff -> context.getString(R.string.state_microphone_off)
        TakeSurface.Failed -> context.getString(trouble.title) + ". " + context.getString(trouble.action)
    }

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        fun offer(id: Int, label: Int) = info.addAction(AccessibilityAction(id, context.getString(label)))
        if (phase == TakeSurface.Holding) {
            offer(R.id.pill, R.string.copy)
            offer(R.id.discard, R.string.discard)
        }
        if (phase == TakeSurface.MicrophoneOff) offer(R.id.pill, R.string.open_settings)
        if (phase == TakeSurface.Failed && trouble == Trouble.Language) offer(R.id.pill, R.string.open_settings)
        if (phase == TakeSurface.Failed && trouble == Trouble.Missing) offer(R.id.pill, R.string.download)
        offer(R.id.move_left, R.string.move_left)
        offer(R.id.move_right, R.string.move_right)
        offer(R.id.move_up, R.string.move_up)
        offer(R.id.move_down, R.string.move_down)
    }

    override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean {
        when (action) {
            AccessibilityNodeInfo.ACTION_CLICK -> listener?.onButton()
            R.id.pill -> listener?.onPill()
            R.id.discard -> listener?.onDiscard()
            R.id.move_left, R.id.move_right, R.id.move_up, R.id.move_down -> listener?.onNudge(action)
            else -> return super.performAccessibilityAction(action, arguments)
        }
        return true
    }

    private companion object {
        /** Round the button, for peaks and glow. */
        const val ROOM = 12f
        const val BOX = 2 * (Bubble.RADIUS + ROOM)
        const val GAP = 8f
        const val POINTS = 120
        const val STRAND = 1.7f
        const val SLOP = 12f
        const val SWIPE = 56f
        const val IDLE_AFTER = 3_000L
        val HALO_WIDTH = floatArrayOf(9f, 7f, 5f, 3.4f)
        val HALO_ALPHA = floatArrayOf(.05f, .07f, .09f, .14f)

        const val OPAQUE = 0xFF000000.toInt()
        const val SHADE = 0x0A140A0E
        const val GLASS = 0xF52A2530.toInt()
        const val INK = 0xFFF6F1EE.toInt()
        const val MUTED = 0xFFC9BFC3.toInt()
        const val DANGER = 0xFFFFA096.toInt()
        const val ON_ACCENT = 0xFF17141A.toInt()
        const val EMBER = 0xFFFF4F1F.toInt()
        const val AMBER = 0xFFFFB21E.toInt()
        const val ROSE = 0xFFFF2D7A.toInt()
        const val LILAC = 0xFFA66BFF.toInt()
        val ARRIVES = intArrayOf(EMBER, LILAC, ROSE, ROSE)
    }
}
