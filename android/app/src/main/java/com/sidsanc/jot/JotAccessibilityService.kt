package com.sidsanc.jot

import android.Manifest
import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.PixelFormat
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.Button
import android.widget.Toast
import androidx.core.content.ContextCompat

/**
 * SpeechRecognizer is the phone Speech adapter. Pill phases match the Windows
 * shell: Listening, Holding, HeardNothing, Idle. The field text is never read.
 */
class JotAccessibilityService : AccessibilityService() {
    private var windowManager: WindowManager? = null
    private var button: Button? = null
    private var surface = TakeSurface.Idle
    private var recognizer: SpeechRecognizer? = null
    private var latestText: String = ""

    override fun onServiceConnected() {
        super.onServiceConnected()
        if (!disclosed()) {
            disableSelf()
            return
        }
        syncPillToField()
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        syncPillToField()
    }

    override fun onInterrupt() {
        stopListening()
    }

    override fun onDestroy() {
        stopListening()
        recognizer?.destroy()
        recognizer = null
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
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            setOnTouchListener { _, event ->
                when (event.action) {
                    MotionEvent.ACTION_DOWN -> {
                        startListening()
                        true
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        stopListening()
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
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.END or Gravity.CENTER_VERTICAL
            x = 24
        }
        manager.addView(view, params)
        button = view
    }

    private fun focusedEditable(): AccessibilityNodeInfo? {
        val root = rootInActiveWindow ?: return null
        val focused = root.findFocus(AccessibilityNodeInfo.FOCUS_INPUT) ?: return null
        return focused.takeIf { it.isEditable }
    }

    /** Show the pill only while a text field is focused, the way a keyboard does. */
    private fun syncPillToField() {
        if (!disclosed()) return
        val editing = focusedEditable() != null
        if (editing) {
            if (button == null) showButton()
            return
        }
        if (surface == TakeSurface.Listening) return
        hideButton()
        if (surface != TakeSurface.Idle) show(TakeSurface.Idle, "")
    }

    private fun hideButton() {
        val view = button ?: return
        windowManager?.removeView(view)
        button = null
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
        override fun onRmsChanged(rmsdB: Float) = Unit
        override fun onBufferReceived(buffer: ByteArray?) = Unit
        override fun onEndOfSpeech() = Unit
        override fun onEvent(eventType: Int, params: Bundle?) = Unit

        override fun onPartialResults(partialResults: Bundle?) {
            val text = firstResult(partialResults) ?: return
            latestText = text
            show(TakeSurface.Listening, text)
        }

        override fun onResults(results: Bundle?) {
            deliver(firstResult(results) ?: latestText)
        }

        override fun onError(error: Int) {
            if (latestText.isNotBlank()) {
                deliver(latestText)
            } else if (error != SpeechRecognizer.ERROR_CLIENT) {
                show(TakeSurface.HeardNothing, "")
                toast("Heard nothing")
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
        button?.text = when (next) {
            TakeSurface.Listening -> if (partial.isBlank()) "…" else partial
            TakeSurface.Holding -> partial
            TakeSurface.HeardNothing -> "Heard nothing"
            TakeSurface.Idle -> "J.O.T"
        }
    }

    private fun deliver(text: String) {
        if (text.isBlank()) {
            show(TakeSurface.HeardNothing, "")
            toast("Heard nothing")
            syncPillToField()
            return
        }
        if (!insert(text)) {
            show(TakeSurface.Holding, text)
            syncPillToField()
            return
        }
        show(TakeSurface.Idle, "")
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
}
