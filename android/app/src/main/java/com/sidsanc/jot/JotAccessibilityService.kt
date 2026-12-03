package com.sidsanc.jot

import android.accessibilityservice.AccessibilityService
import android.graphics.PixelFormat
import android.os.Bundle
import android.view.Gravity
import android.view.MotionEvent
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.Button
import android.widget.Toast

/**
 * Types a stand-in sentence into the focused editable field. It does not
 * read the field's current text.
 */
class JotAccessibilityService : AccessibilityService() {
    private var windowManager: WindowManager? = null
    private var button: Button? = null
    private var listening = false

    override fun onServiceConnected() {
        super.onServiceConnected()
        if (!disclosed()) {
            disableSelf()
            return
        }
        showButton()
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) = Unit

    override fun onInterrupt() = Unit

    override fun onDestroy() {
        hideButton()
        super.onDestroy()
    }

    private fun disclosed(): Boolean {
        return getSharedPreferences(MainActivity.PREFS, MODE_PRIVATE)
            .getBoolean(MainActivity.KEY_DISCLOSED, false)
    }

    private fun showButton() {
        if (button != null) return
        val manager = getSystemService(WINDOW_SERVICE) as WindowManager
        windowManager = manager
        val view = Button(this).apply {
            text = "J.O.T"
            setOnTouchListener { _, event ->
                when (event.action) {
                    MotionEvent.ACTION_DOWN -> {
                        listening = true
                        text = "…"
                        true
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        if (listening) {
                            listening = false
                            text = "J.O.T"
                            insertStandIn()
                        }
                        true
                    }
                    else -> false
                }
            }
        }
        val params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.END or Gravity.CENTER_VERTICAL
            x = 24
        }
        manager.addView(view, params)
        button = view
    }

    private fun hideButton() {
        val view = button ?: return
        windowManager?.removeView(view)
        button = null
    }

    private fun insertStandIn() {
        val root = rootInActiveWindow
        val focused = root?.findFocus(AccessibilityNodeInfo.FOCUS_INPUT)
        val editable = focused?.takeIf { it.isEditable }
        if (editable == null) {
            Toast.makeText(this, "No text field", Toast.LENGTH_SHORT).show()
            return
        }
        val args = Bundle()
        args.putCharSequence(
            AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE,
            STAND_IN,
        )
        val wrote = editable.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args)
        if (!wrote) {
            Toast.makeText(this, "Could not type", Toast.LENGTH_SHORT).show()
        }
    }

    companion object {
        private const val STAND_IN = "Hello from J.O.T."
    }
}
