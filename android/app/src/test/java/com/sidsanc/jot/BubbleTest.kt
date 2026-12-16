package com.sidsanc.jot

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BubbleTest {
    private fun Bubble.run(ms: Int) = repeat(ms / 8) { update(8f) }
    private fun Bubble.radii(strand: Int = 0) = (0 until 360).map { radius(it * Bubble.TAU / 360, strand) }

    @Test
    fun `a loud voice moves the edge and stays inside the window`() {
        val bubble = Bubble().apply { go(Bubble.Phase.Listen) }
        var widest = 0f
        var swing = 0f
        repeat(8_000) {
            bubble.heard = if (it / 18 % 3 == 0) .1f else 1f
            bubble.update(8f)
            if (it % 10 == 0) {
                val edge = bubble.radii()
                swing = maxOf(swing, edge.max() - edge.min())
                widest = maxOf(widest, edge.max() + 4.5f, (1..3).maxOf { s -> bubble.radii(s).max() } + .85f)
            }
        }
        assertTrue("swing $swing", swing > 8f)
        assertTrue("reach $widest", widest < 40f)
    }

    @Test
    fun `silence is nearly round`() {
        val bubble = Bubble().apply { go(Bubble.Phase.Listen) }
        bubble.run(2_000)
        assertTrue(bubble.radii().let { it.max() - it.min() } < 1.5f)
    }

    @Test
    fun `the edge has no seam`() {
        val bubble = Bubble().apply { go(Bubble.Phase.Listen); heard = 1f }
        bubble.run(900)
        for (strand in 0..3) assertEquals(bubble.radius(0f, strand), bubble.radius(Bubble.TAU - 1e-4f, strand), .01f)
    }

    @Test
    fun `stopping leaves a true circle and then the light runs`() {
        val bubble = Bubble().apply { go(Bubble.Phase.Listen); heard = 1f }
        bubble.run(800)
        bubble.go(Bubble.Phase.Settle)
        bubble.run(480)
        assertEquals(Bubble.Phase.Work, bubble.phase)
        assertTrue(bubble.radii().all { it == Bubble.RADIUS })
        assertFalse(bubble.settled)
    }

    @Test
    fun `it stops drawing at rest`() {
        val bubble = Bubble()
        bubble.run(16)
        assertTrue(bubble.settled)
        bubble.go(Bubble.Phase.Listen)
        bubble.run(500)
        bubble.go(Bubble.Phase.Glow)
        bubble.run(500)
        assertTrue(bubble.settled)
        bubble.go(Bubble.Phase.Rest)
        assertFalse(bubble.settled)
        bubble.run(500)
        assertTrue(bubble.settled)
        bubble.idle = true
        bubble.run(500)
        assertTrue(bubble.settled)
        assertEquals(Bubble.IDLE_DIM, bubble.dim, 0f)
    }

    @Test
    fun `the spring lands on its edge`() {
        val spring = Spring(400f, 3_000f, 1_160f)
        repeat(120) { spring.step(8f) }
        assertTrue(spring.done)
        assertEquals(1_160f, spring.value, 0f)
    }
}
