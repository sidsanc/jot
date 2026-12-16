// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot.ui

import android.annotation.SuppressLint
import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import com.sidsanc.jot.GlassOverlayView
import com.sidsanc.jot.TakeSurface
import kotlinx.coroutines.delay
import kotlin.math.sin

/** The glass pane every page sits on. */
@Composable
internal fun Pane(modifier: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    Box(modifier.fillMaxSize().glass(LocalColours.current.windowPane, 28.dp, 8.dp, rim = .94f).clip(RoundedCornerShape(28.dp)), content = content)
}

/** The real button, drawn by the same view as over other apps. Only a picture here: it takes no touches. */
@SuppressLint("ClickableViewAccessibility")
@Composable
internal fun ButtonPicture(state: TakeSurface, modifier: Modifier = Modifier) {
    var view by remember { mutableStateOf<GlassOverlayView?>(null) }
    AndroidView(
        factory = { context ->
            GlassOverlayView(context).apply {
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_NONE
                setOnTouchListener { _, _ -> true }
                view = this
            }
        },
        update = { it.show(state, "") },
        modifier = modifier.size(80.dp),
    )
    if (state == TakeSurface.Listening) {
        LaunchedEffect(view) {
            // A made-up voice: syllables inside phrases. The microphone isn't open.
            var t = 0f
            while (true) {
                val phrase = (.75f + .6f * sin(t * .9f)).coerceIn(0f, 1f)
                view?.hear(phrase * (.45f + .35f * sin(t * 9.4f) + .2f * sin(t * 5.3f + 1f)))
                delay(33)
                t += .033f
            }
        }
    }
}
