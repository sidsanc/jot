// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.tanh

/**
 * How the button moves. Lengths are dp, times ms, angles radians clockwise from
 * the right. The numbers are explained in design/wireframes/android-app/README.md.
 * It knows nothing about Android, so it can be tested on the JVM.
 */
internal class Bubble {
    enum class Phase { Rest, Listen, Settle, Work, Glow }

    var phase = Phase.Rest
        private set

    /** Loudness from the microphone, 0 to 1. */
    var heard = 0f
    var pressed = false
    var idle = false

    /** Animations are removed in the phone's settings. */
    var still = false

    /** 0 is the mark, 1 is the edge. */
    var morph = 0f
        private set
    var neon = 0f
        private set
    var trace = 0f
        private set
    var glow = 0f
        private set
    var lap = 0f
        private set
    var press = 1f
        private set
    var dim = 1f
        private set

    private var level = 0f
    private var wave = 0f
    private var time = 0f
    private var since = 0f
    private val recent = FloatArray(SLOTS)
    private var slotTime = 0f
    private val phases = WAVE_PHASE.copyOf()
    private val braids = BRAID_PHASE.copyOf()

    fun go(next: Phase) {
        if (next == phase) return
        if (next == Phase.Listen) heard = 0f
        if (next == Phase.Work && trace == 0f) lap = 0f
        phase = next
        since = 0f
    }

    /** Nothing will change until the next call from outside, so drawing can stop. */
    val settled: Boolean
        get() = press == (if (pressed) PRESSED else 1f) && dim == restDim() && wave == 0f && neon == 0f && when (phase) {
            Phase.Rest -> morph == 0f && trace == 0f && glow == 0f
            Phase.Glow -> morph == 1f && trace == 0f && glow == 1f
            Phase.Work -> still && morph == 1f && trace == 1f && glow == 0f
            else -> false
        }

    fun update(elapsed: Float) {
        val dt = elapsed.coerceIn(0f, 40f)
        time += dt
        since += dt
        if (phase == Phase.Settle && since >= SETTLE) go(Phase.Work)
        val live = phase == Phase.Listen
        morph = ramp(morph, if (phase == Phase.Rest) 0f else 1f, dt, MORPH)
        wave = ramp(wave, if (live) 1f else 0f, dt, if (live) 80f else SETTLE)
        neon = ramp(neon, if (live || phase == Phase.Settle) 1f else 0f, dt, if (live) 140f else 180f)
        trace = ramp(trace, if (phase == Phase.Work) 1f else 0f, dt, if (still) 1f else 180f)
        glow = ramp(glow, if (phase == Phase.Glow) 1f else 0f, dt, if (still) 1f else if (phase == Phase.Glow) 140f else FADE)
        press = ramp(press, if (pressed) PRESSED else 1f, dt, 4600f)
        dim = ramp(dim, restDim(), dt, 600f)
        if (phase == Phase.Work) lap = (lap + dt / LAP) % 1f

        val now = if (live) heard else 0f
        level += (now - level) * (1f - exp(-dt / if (now > level) ATTACK else RELEASE))
        slotTime += dt
        while (slotTime >= SLOT) {
            slotTime -= SLOT
            recent.copyInto(recent, 1, 0, SLOTS - 1)
            recent[0] = level
        }
        for (i in phases.indices) phases[i] = (phases[i] + WAVE_SPEED[i] * dt * (.5f + 1.5f * level)) % TAU
        for (i in braids.indices) braids[i] = (braids[i] + BRAID_SPEED[i] * dt) % TAU
    }

    /** Radius of the glass at an angle. Strand 0 is the edge itself; the others braid round it. */
    fun radius(angle: Float, strand: Int = 0): Float {
        if (wave == 0f) return RADIUS
        var d: Float
        if (still) {
            d = .9f * sin(3 * angle) + .6f * sin(5 * angle + 1.7f)
            if (strand > 0) d += sin(BRAID[strand - 1] * angle + BRAID_PHASE[strand - 1])
        } else {
            val v = arrived(angle)
            var c = 0f
            for (i in WAVE.indices) c += WAVE_SHARE[i] * sin(WAVE[i] * angle + phases[i])
            d = SWING * tanh(1.4f * v * c) + (1 - v) * (.5f * sin(time % BREATH / BREATH * TAU) + .6f * c)
            if (strand > 0) d += (.25f + 1.35f * v) * sin(BRAID[strand - 1] * angle + braids[strand - 1])
        }
        return RADIUS + wave * d
    }

    /** The level that has reached this angle. Sound enters at the top and runs down both sides. */
    private fun arrived(angle: Float): Float {
        var d = abs((angle + TAU / 4) % TAU)
        if (d > PI.toFloat()) d = TAU - d
        val x = (d / PI.toFloat() * ROUND - slotTime) / SLOT
        if (x < 0) return recent[0] + (level - recent[0]) * -x
        val i = min(SLOTS - 2, x.toInt())
        return recent[i] + (recent[i + 1] - recent[i]) * (x - i)
    }

    /** How far stroke [j] of the mark has travelled, before easing. */
    fun travelled(j: Int): Float =
        if (still) 0f else ((morph * MORPH - min(j, 2) * STAGGER) / (MORPH - 2 * STAGGER)).coerceIn(0f, 1f)

    /** Point [u] of stroke [j], on its way from the mark to the edge. Writes x and y to [out]. */
    fun stroke(j: Int, u: Float, travelled: Float, out: FloatArray) {
        val e = 1f - (1f - travelled).pow(3)
        val gx: Float
        val gy: Float
        when (j) {
            0 -> if (u < .264f) {                       // J, the cradle
                gx = 26f
                gy = 3.6f + 9.4f * u / .264f
            } else {
                val a = (u - .264f) / .736f * 160f * DEGREE
                gx = 16.6f + 9.4f * cos(a)
                gy = 13f + 9.4f * sin(a)
            }
            1 -> {                                      // O, the head
                val a = (130f + 360f * u) * DEGREE
                gx = 15.4f + 5.6f * cos(a)
                gy = 11f + 5.6f * sin(a)
            }
            2 -> {                                      // T, the foot
                gx = 22.2f - 11.2f * u
                gy = 28.4f
            }
            else -> {                                   // T, the stem
                gx = 16.6f
                gy = 22.4f + 6f * u
            }
        }
        val x = (gx - 16f) * MARK_SCALE
        val y = (gy - 16f) * MARK_SCALE
        val a = (FROM[j] + (TO[j] - FROM[j]) * u) * DEGREE
        val r = radius(a)
        out[0] = x + (r * cos(a) - x) * e
        out[1] = y + (r * sin(a) - y) * e
    }

    private fun restDim() = if (phase == Phase.Rest && idle) IDLE_DIM else 1f

    private fun ramp(value: Float, to: Float, dt: Float, ms: Float): Float =
        if (value < to) min(to, value + dt / ms) else max(to, value - dt / ms)

    companion object {
        const val RADIUS = 28f
        const val MARK_SCALE = 26f / 32f
        const val TAU = (PI * 2).toFloat()
        const val IDLE_DIM = .72f
        private const val DEGREE = (PI / 180).toFloat()
        private const val SWING = 6.5f
        private const val PRESSED = .97f
        private const val ATTACK = 45f
        private const val RELEASE = 160f
        private const val ROUND = 360f
        private const val SLOTS = 24
        private const val SLOT = 18f
        private const val MORPH = 360f
        private const val STAGGER = 30f
        private const val SETTLE = 220f
        private const val LAP = 1500f
        private const val FADE = 380f
        private const val BREATH = 3400f
        private val WAVE = intArrayOf(2, 3, 5, 7)
        private val WAVE_SHARE = floatArrayOf(.24f, .34f, .28f, .14f)
        private val WAVE_SPEED = floatArrayOf(.0009f, -.0014f, .0023f, -.0031f)
        private val WAVE_PHASE = floatArrayOf(0f, 1.7f, 4.1f, 2.6f)
        private val BRAID = intArrayOf(4, 6, 3)
        private val BRAID_SPEED = floatArrayOf(.0012f, -.0017f, .0010f)
        private val BRAID_PHASE = floatArrayOf(.4f, 2.2f, 5f)
        private val FROM = floatArrayOf(-60f, 130f, 80f, 105f)
        private val TO = floatArrayOf(80f, 300f, 130f, 105f)
    }
}

/** A spring in pixels: damping ratio 0.85, stiffness 400. It keeps the speed of the finger. */
internal class Spring(var value: Float, private var speed: Float, val target: Float) {
    val done get() = abs(value - target) < .5f && abs(speed) < 20f

    fun step(ms: Float) {
        var left = ms.coerceIn(0f, 40f) / 1000f
        while (left > 0f) {
            val dt = min(left, .004f)
            speed += (-STIFFNESS * (value - target) - DAMPING * speed) * dt
            value += speed * dt
            left -= dt
        }
        if (done) {
            value = target
            speed = 0f
        }
    }

    private companion object {
        const val STIFFNESS = 400f
        const val DAMPING = 2 * .85f * 20f
    }
}
