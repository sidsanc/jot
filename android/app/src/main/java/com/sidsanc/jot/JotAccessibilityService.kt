package com.sidsanc.jot

import android.Manifest
import android.accessibilityservice.AccessibilityService
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.PixelFormat
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.view.Gravity
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.Toast
import androidx.core.content.ContextCompat

/**
 * SpeechRecognizer is the phone Speech adapter. Pill phases match the Windows
 * shell: Listening, Inserted, Holding, HeardNothing, Idle. The field text is
 * never read.
 */
class JotAccessibilityService : AccessibilityService(), GlassOverlayView.Listener {
    private var windowManager: WindowManager? = null
    private var overlay: GlassOverlayView? = null
    private var params: WindowManager.LayoutParams? = null
    private var surface = TakeSurface.Idle
    private var recognizer: SpeechRecognizer? = null
    private var latestText: String = ""
    private var anchorEnd = true
    private var anchorY = -1
    private var dragging = false
    private var suppressResult = false
    private val handler = Handler(Looper.getMainLooper())
    private val settle = Runnable {
        if (surface == TakeSurface.Inserted || surface == TakeSurface.HeardNothing) {
            show(TakeSurface.Idle, "")
            syncPillToField()
        }
    }

    override fun onServiceConnected() {
        super.onServiceConnected()
        if (!disclosed()) {
            disableSelf()
            return
        }
        val prefs = getSharedPreferences(MainActivity.PREFS, MODE_PRIVATE)
        anchorEnd = prefs.getBoolean(KEY_END, true)
        anchorY = prefs.getInt(KEY_Y, -1)
        syncPillToField()
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        syncPillToField()
    }

    override fun onInterrupt() {
        stopListening()
    }

    override fun onDestroy() {
        handler.removeCallbacks(settle)
        stopListening()
        recognizer?.destroy()
        recognizer = null
        hideButton()
        super.onDestroy()
    }

    override fun onHoldStart() {
        startListening()
    }

    override fun onHoldEnd() {
        if (dragging) {
            suppressResult = true
            recognizer?.cancel()
            if (surface == TakeSurface.Listening) show(TakeSurface.Idle, "")
            return
        }
        stopListening()
    }

    override fun onDrag(dx: Float, dy: Float) {
        val view = overlay ?: return
        val layout = params ?: return
        if (!dragging) {
            val location = IntArray(2)
            view.getLocationOnScreen(location)
            layout.gravity = Gravity.TOP or Gravity.START
            layout.x = location[0]
            layout.y = location[1]
            dragging = true
        }
        layout.x += dx.toInt()
        layout.y = (layout.y + dy.toInt()).coerceIn(0, (screenHeight() - view.height).coerceAtLeast(0))
        windowManager?.updateViewLayout(view, layout)
    }

    override fun onDragEnd() {
        val view = overlay ?: return
        val layout = params ?: return
        val location = IntArray(2)
        view.getLocationOnScreen(location)
        anchorEnd = location[0] + view.width / 2 > screenWidth() / 2
        anchorY = location[1].coerceIn(0, (screenHeight() - view.height).coerceAtLeast(0))
        view.anchorEnd = anchorEnd
        dragging = false
        getSharedPreferences(MainActivity.PREFS, MODE_PRIVATE)
            .edit()
            .putBoolean(KEY_END, anchorEnd)
            .putInt(KEY_Y, anchorY)
            .apply()
        place(layout)
        windowManager?.updateViewLayout(view, layout)
        view.invalidate()
    }

    override fun onCopy() {
        val text = latestText
        if (text.isBlank()) return
        val clipboard = getSystemService(CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText("J.O.T", text))
        show(TakeSurface.Idle, "")
        syncPillToField()
    }

    private fun disclosed(): Boolean {
        return getSharedPreferences(MainActivity.PREFS, MODE_PRIVATE)
            .getBoolean(MainActivity.KEY_DISCLOSED, false)
    }

    private fun showButton() {
        if (overlay != null) return
        val manager = getSystemService(WINDOW_SERVICE) as WindowManager
        windowManager = manager
        val view = GlassOverlayView(this).apply {
            listener = this@JotAccessibilityService
            anchorEnd = this@JotAccessibilityService.anchorEnd
        }
        val layout = WindowManager.LayoutParams(
            view.desiredWidth(),
            view.desiredHeight(),
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL,
            PixelFormat.TRANSLUCENT,
        )
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            layout.setBlurBehindRadius((28 * resources.displayMetrics.density).toInt())
        }
        place(layout)
        manager.addView(view, layout)
        overlay = view
        params = layout
    }

    private fun place(layout: WindowManager.LayoutParams) {
        val margin = (24 * resources.displayMetrics.density).toInt()
        layout.gravity = Gravity.TOP or if (anchorEnd) Gravity.END else Gravity.START
        layout.x = margin
        layout.y = if (anchorY >= 0) anchorY else (screenHeight() - layout.height) / 2
    }

    private fun focusedEditable(): AccessibilityNodeInfo? {
        val root = rootInActiveWindow ?: return null
        val focused = root.findFocus(AccessibilityNodeInfo.FOCUS_INPUT) ?: return null
        return focused.takeIf { it.isEditable }
    }

    /** Show the button only while a text field is focused, the way a keyboard does. */
    private fun syncPillToField() {
        if (!disclosed()) return
        val editing = focusedEditable() != null
        if (editing || surface != TakeSurface.Idle) {
            if (overlay == null) showButton()
            return
        }
        hideButton()
    }

    private fun hideButton() {
        val view = overlay ?: return
        windowManager?.removeView(view)
        overlay = null
        params = null
    }

    private fun startListening() {
        if (surface == TakeSurface.Listening) return
        val granted = ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
        if (granted != PackageManager.PERMISSION_GRANTED) {
            toast("Allow the microphone in J.O.T")
            return
        }
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            toast("Speech recognition is unavailable")
            return
        }
        suppressResult = false
        latestText = ""
        show(TakeSurface.Listening, "")
        val speech = recognizer ?: SpeechRecognizer.createSpeechRecognizer(this).also {
            it.setRecognitionListener(listener)
            recognizer = it
        }
        speech.startListening(recognizeIntent())
    }

    private fun stopListening() {
        if (surface != TakeSurface.Listening) return
        recognizer?.stopListening()
    }

    private fun recognizeIntent(): Intent {
        return Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
            putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
            putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, packageName)
        }
    }

    private val listener = object : RecognitionListener {
        override fun onReadyForSpeech(params: Bundle?) = Unit
        override fun onBeginningOfSpeech() = Unit
        override fun onRmsChanged(rmsdB: Float) {
            overlay?.level = ((rmsdB + 2f) / 12f).coerceIn(0f, 1f)
            overlay?.invalidate()
        }
        override fun onBufferReceived(buffer: ByteArray?) = Unit
        override fun onEndOfSpeech() = Unit
        override fun onEvent(eventType: Int, params: Bundle?) = Unit

        override fun onPartialResults(partialResults: Bundle?) {
            if (suppressResult) return
            val text = firstResult(partialResults) ?: return
            latestText = text
            show(TakeSurface.Listening, text)
        }

        override fun onResults(results: Bundle?) {
            if (suppressResult) {
                suppressResult = false
                return
            }
            deliver(firstResult(results) ?: latestText)
        }

        override fun onError(error: Int) {
            if (suppressResult) {
                suppressResult = false
                show(TakeSurface.Idle, "")
                return
            }
            if (latestText.isNotBlank()) {
                deliver(latestText)
            } else if (error != SpeechRecognizer.ERROR_CLIENT) {
                show(TakeSurface.HeardNothing, "")
                syncPillToField()
            } else {
                show(TakeSurface.Idle, "")
                syncPillToField()
            }
        }
    }

    private fun firstResult(bundle: Bundle?): String? {
        val list = bundle?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
        return list?.firstOrNull()?.trim()?.takeIf { it.isNotEmpty() }
    }

    private fun show(next: TakeSurface, partial: String) {
        surface = next
        if (next == TakeSurface.Listening || next == TakeSurface.Holding) latestText = partial
        handler.removeCallbacks(settle)
        if (next == TakeSurface.Inserted) handler.postDelayed(settle, 1_400)
        if (next == TakeSurface.HeardNothing) handler.postDelayed(settle, 2_400)
        val view = overlay ?: return
        view.show(next, partial)
        val layout = params ?: return
        layout.width = view.desiredWidth()
        layout.height = view.desiredHeight()
        if (!dragging) place(layout)
        windowManager?.updateViewLayout(view, layout)
    }

    private fun deliver(text: String) {
        if (text.isBlank()) {
            show(TakeSurface.HeardNothing, "")
            syncPillToField()
            return
        }
        latestText = text
        if (!insert(text)) {
            show(TakeSurface.Holding, text)
            syncPillToField()
            return
        }
        show(TakeSurface.Inserted, text)
        syncPillToField()
    }

    private fun insert(text: String): Boolean {
        val root = rootInActiveWindow
        val focused = root?.findFocus(AccessibilityNodeInfo.FOCUS_INPUT)
        val editable = focused?.takeIf { it.isEditable }
        if (editable == null) {
            toast("No text field")
            return false
        }
        val args = Bundle()
        args.putCharSequence(
            AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE,
            text,
        )
        val wrote = editable.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args)
        if (!wrote) toast("Could not type")
        return wrote
    }

    private fun toast(message: String) {
        Toast.makeText(this, message, Toast.LENGTH_SHORT).show()
    }

    private fun screenWidth(): Int = resources.displayMetrics.widthPixels

    private fun screenHeight(): Int = resources.displayMetrics.heightPixels

    companion object {
        private const val KEY_END = "button_end"
        private const val KEY_Y = "button_y"
    }
}
