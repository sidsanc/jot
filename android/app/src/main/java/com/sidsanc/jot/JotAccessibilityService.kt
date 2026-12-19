package com.sidsanc.jot

import android.Manifest
import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.InputMethod
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.PixelFormat
import android.graphics.Point
import android.graphics.Rect
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.view.Choreographer
import android.view.Gravity
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import android.view.inputmethod.EditorInfo
import android.widget.Toast
import androidx.annotation.RequiresApi
import androidx.core.content.ContextCompat
import java.util.Locale

/**
 * SpeechRecognizer is the phone Speech adapter. Pill phases match the Windows
 * shell. Of the field, only the one character before the cursor is looked at, to
 * get the spacing right. It is never stored or sent.
 */
class JotAccessibilityService : AccessibilityService(), GlassOverlayView.Listener {
    private val handler = Handler(Looper.getMainLooper())
    private val windowManager by lazy { getSystemService(WINDOW_SERVICE) as WindowManager }
    private var overlay: GlassOverlayView? = null
    private var params: WindowManager.LayoutParams? = null
    private var surface = TakeSurface.Idle
    private var recognizer: SpeechRecognizer? = null
    private var latestText = ""
    private var take = Dictation(0)
    private var trouble = Trouble.Other
    private var sessionBegan = 0L
    private var retries = 0

    // Where the button lives: its side, and the height of its middle on the screen.
    private var anchorEnd = true
    private var anchorY = -1
    private var dragging = false
    private var springs: Pair<Spring, Spring>? = null
    private var lastFrame = 0L

    private val settle = Runnable {
        show(TakeSurface.Idle)
        syncPillToField()
    }

    /** A field can go away just after the event that announced the change, with no event of its own. */
    private val lookAgain = Runnable { syncPillToField() }

    override fun onServiceConnected() {
        super.onServiceConnected()
        if (!disclosed()) {
            disableSelf()
            return
        }
        restoreAnchor()
        syncPillToField()
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        syncPillToField()
        handler.removeCallbacks(lookAgain)
        handler.postDelayed(lookAgain, 400)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        // The view keeps sizes for one density and font scale, so start it again.
        hideButton()
        restoreAnchor()
        syncPillToField()
    }

    override fun onInterrupt() {
        stopListening()
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        recognizer?.destroy()
        recognizer = null
        hideButton()
        super.onDestroy()
    }

    // ---- the button --------------------------------------------------------

    override fun onButton() {
        if (surface == TakeSurface.Listening) stopListening() else startListening()
    }

    override fun onPill() {
        if (surface == TakeSurface.Holding) {
            copy()
            return
        }
        if (surface == TakeSurface.MicrophoneOff) {
            startActivity(
                Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null))
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            )
        }
        if (surface == TakeSurface.Failed && trouble == Trouble.Language) openVoiceSettings()
        if (surface == TakeSurface.Failed && trouble == Trouble.Missing) languageDownload()?.let(::startActivity)
        settle.run()
    }

    override fun onDiscard() {
        latestText = ""
        settle.run()
    }

    override fun onDrag(dx: Float, dy: Float) {
        val layout = params ?: return
        dragging = true
        springs = null
        layout.x += dx.toInt()
        layout.y += dy.toInt()
        update()
    }

    override fun onDragEnd(speedX: Float, speedY: Float) {
        val view = overlay ?: return
        val layout = params ?: return
        dragging = false
        val inset = view.buttonInset()
        val x = layout.x + if (anchorEnd) layout.width - inset else inset
        // A fling decides the side before the finger gets there.
        anchorEnd = x + speedX * .12f > screen().x / 2
        anchorY = layout.y + layout.height / 2
        saveAnchor()
        view.anchorEnd = anchorEnd
        val to = target(view)
        springs = Spring(layout.x.toFloat(), speedX, to.x.toFloat()) to Spring(layout.y.toFloat(), speedY, to.y.toFloat())
        lastFrame = 0L
        Choreographer.getInstance().removeFrameCallback(frame)
        Choreographer.getInstance().postFrameCallback(frame)
    }

    override fun onNudge(direction: Int) {
        val step = (96 * resources.displayMetrics.density).toInt()
        val middle = params?.let { it.y + it.height / 2 } ?: return
        when (direction) {
            R.id.move_left -> anchorEnd = false
            R.id.move_right -> anchorEnd = true
            R.id.move_up -> anchorY = (middle - step).coerceAtLeast(0)
            R.id.move_down -> anchorY = (middle + step).coerceAtMost(screen().y)
        }
        saveAnchor()
        overlay?.anchorEnd = anchorEnd
        place()
    }

    private val frame = object : Choreographer.FrameCallback {
        override fun doFrame(nanos: Long) {
            val (x, y) = springs ?: return
            val layout = params ?: return
            val dt = if (lastFrame == 0L) 16f else (nanos - lastFrame) / 1_000_000f
            lastFrame = nanos
            x.step(dt)
            y.step(dt)
            layout.x = x.value.toInt()
            layout.y = y.value.toInt()
            update()
            if (x.done && y.done) springs = null else Choreographer.getInstance().postFrameCallback(this)
        }
    }

    private fun showButton() {
        if (overlay != null) return
        val view = GlassOverlayView(this)
        view.listener = this
        view.anchorEnd = anchorEnd
        view.trouble = trouble
        if (surface != TakeSurface.Idle) view.show(surface, latestText)
        val layout = WindowManager.LayoutParams(
            view.desiredWidth(),
            view.desiredHeight(),
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT,
        )
        @Suppress("RtlHardcoded") // x is a distance from the left of the screen
        layout.gravity = Gravity.TOP or Gravity.LEFT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) layout.fitInsetsTypes = 0
        layout.title = getString(R.string.app_name)
        val at = target(view)
        layout.x = at.x
        layout.y = at.y
        windowManager.addView(view, layout)
        overlay = view
        params = layout
    }

    private fun hideButton() {
        val view = overlay ?: return
        windowManager.removeView(view)
        overlay = null
        params = null
        springs = null
        dragging = false
    }

    /** Where the window goes. The whole button stays on the screen and above the keyboard. */
    private fun target(view: GlassOverlayView): Point {
        val screen = screen()
        val reach = view.buttonInset()
        val floor = keyboardTop() ?: (screen.y - reach / 2)
        val middle = (if (anchorY >= 0) anchorY else screen.y / 2).coerceIn(reach, (floor - reach).coerceAtLeast(reach))
        return Point(if (anchorEnd) screen.x - view.desiredWidth() else 0, middle - view.desiredHeight() / 2)
    }

    private fun keyboardTop(): Int? {
        val keyboard = windows.firstOrNull { it.type == AccessibilityWindowInfo.TYPE_INPUT_METHOD } ?: return null
        val bounds = Rect()
        keyboard.getBoundsInScreen(bounds)
        return bounds.top.takeIf { !bounds.isEmpty && it > screen().y / 4 }
    }

    /** Puts the window where it belongs, unless it is there already or on its way. */
    private fun place() {
        val view = overlay ?: return
        val layout = params ?: return
        if (dragging) return
        val at = target(view)
        val width = view.desiredWidth()
        val height = view.desiredHeight()
        val sameSize = layout.width == width && layout.height == height
        val moving = springs
        if (sameSize && moving != null && moving.first.target.toInt() == at.x && moving.second.target.toInt() == at.y) return
        springs = null
        if (sameSize && layout.x == at.x && layout.y == at.y) return
        layout.x = at.x
        layout.y = at.y
        layout.width = width
        layout.height = height
        update()
    }

    private fun update() {
        windowManager.updateViewLayout(overlay ?: return, params ?: return)
    }

    private fun screen(): Point {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val bounds = windowManager.maximumWindowMetrics.bounds
            return Point(bounds.width(), bounds.height())
        }
        @Suppress("DEPRECATION")
        return Point().also { windowManager.defaultDisplay.getRealSize(it) }
    }

    private fun anchorKey(name: String): String {
        val wide = resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
        return "button_${name}_${if (wide) "landscape" else "portrait"}"
    }

    private fun restoreAnchor() {
        val prefs = getSharedPreferences(MainActivity.PREFS, MODE_PRIVATE)
        anchorEnd = prefs.getBoolean(anchorKey("end"), true)
        anchorY = prefs.getInt(anchorKey("middle"), -1)
    }

    private fun saveAnchor() {
        getSharedPreferences(MainActivity.PREFS, MODE_PRIVATE)
            .edit()
            .putBoolean(anchorKey("end"), anchorEnd)
            .putInt(anchorKey("middle"), anchorY)
            .apply()
    }

    private fun focusedEditable(): AccessibilityNodeInfo? {
        val root = rootInActiveWindow ?: return null
        val focused = root.findFocus(AccessibilityNodeInfo.FOCUS_INPUT) ?: return null
        return focused.takeIf { it.isEditable }
    }

    /** Show the button only while a text field is focused, the way a keyboard does. */
    private fun syncPillToField() {
        if (!disclosed()) return
        if (surface == TakeSurface.Idle && focusedEditable() == null) {
            hideButton()
            return
        }
        showButton()
        place()
    }

    private fun disclosed(): Boolean {
        return getSharedPreferences(MainActivity.PREFS, MODE_PRIVATE)
            .getBoolean(MainActivity.KEY_DISCLOSED, false)
    }

    private fun show(next: TakeSurface) {
        surface = next
        handler.removeCallbacks(settle)
        val dwell = when (next) {
            TakeSurface.Inserted, TakeSurface.Copied -> 850L
            TakeSurface.HeardNothing -> 2_400L
            TakeSurface.MicrophoneOff, TakeSurface.Failed -> 6_000L
            else -> 0L
        }
        if (dwell > 0) handler.postDelayed(settle, dwell)
        overlay?.trouble = trouble
        overlay?.show(next, latestText)
        place()
    }

    // ---- the take ----------------------------------------------------------

    private fun startListening() {
        // A tap while the last take is still working cancels it. Its late results find it isn't current.
        endSession()
        latestText = ""
        val granted = ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
        if (granted != PackageManager.PERMISSION_GRANTED) {
            show(TakeSurface.MicrophoneOff)
            return
        }
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            show(TakeSurface.Idle)
            Toast.makeText(this, R.string.no_recogniser, Toast.LENGTH_SHORT).show()
            return
        }
        take = Dictation(SystemClock.elapsedRealtime())
        retries = 0
        show(TakeSurface.Listening)
        listen()
    }

    /** Opens one session with the phone's speech service. A take may need several. */
    private fun listen() {
        endSession()
        sessionBegan = SystemClock.elapsedRealtime()
        val speech = SpeechRecognizer.createSpeechRecognizer(this)
        recognizer = speech
        speech.setRecognitionListener(Session(speech))
        speech.startListening(recognizeIntent())
    }

    private fun stopListening() {
        if (surface != TakeSurface.Listening) return
        take.stopped = true
        val speech = recognizer
        if (speech == null) {
            // Between two sessions there is nothing to wait for.
            finish()
            return
        }
        show(TakeSurface.Working)
        speech.stopListening()
        handler.postDelayed(giveUp, ANSWER_WITHIN)
    }

    private val listenAgain = Runnable { listen() }

    /** The service never answered. What it had guessed so far is better than nothing. */
    private val giveUp = Runnable { finish() }

    private fun endSession() {
        handler.removeCallbacks(listenAgain)
        handler.removeCallbacks(giveUp)
        recognizer?.destroy()
        recognizer = null
    }

    /** A pause ended the session but not the take. */
    private fun goOn() {
        endSession()
        overlay?.hear(0f)
        // One that ended at once would otherwise start and end in a tight loop.
        val quick = SystemClock.elapsedRealtime() - sessionBegan < 500
        if (quick) handler.postDelayed(listenAgain, 400) else listen()
    }

    private fun recognizeIntent(): Intent {
        return Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
            putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
            putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, packageName)
            // A request to sit through pauses, and to hand over the words at each one. Without the second part the words
            // before a pause are lost. Some services ignore this and older Androids don't have it, so goOn() is there as well.
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                putExtra(RecognizerIntent.EXTRA_SEGMENTED_SESSION, RecognizerIntent.EXTRA_SPEECH_INPUT_COMPLETE_SILENCE_LENGTH_MILLIS)
                putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_COMPLETE_SILENCE_LENGTH_MILLIS, PAUSE)
                putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_POSSIBLY_COMPLETE_SILENCE_LENGTH_MILLIS, PAUSE)
                // Punctuation and capitals, where the service can.
                putExtra(RecognizerIntent.EXTRA_ENABLE_FORMATTING, RecognizerIntent.FORMATTING_OPTIMIZE_QUALITY)
            }
        }
    }

    private inner class Session(private val owner: SpeechRecognizer) : RecognitionListener {
        private val current get() = recognizer === owner

        override fun onReadyForSpeech(params: Bundle?) = Unit
        override fun onBeginningOfSpeech() = Unit
        override fun onBufferReceived(buffer: ByteArray?) = Unit
        override fun onEvent(eventType: Int, params: Bundle?) = Unit

        override fun onRmsChanged(rmsdB: Float) {
            if (current) overlay?.hear((rmsdB + 2f) / 12f)
        }

        /** The service closes the microphone by itself after a pause. The results come next, and then it listens again. */
        override fun onEndOfSpeech() {
            if (current) overlay?.hear(0f)
        }

        override fun onPartialResults(partialResults: Bundle?) {
            if (current) take.guessed(firstResult(partialResults) ?: return, SystemClock.elapsedRealtime())
        }

        /** A pause, with the session still open. Silence sends empty ones. */
        override fun onSegmentResults(segmentResults: Bundle) {
            if (current) take.settle(firstResult(segmentResults) ?: return, SystemClock.elapsedRealtime())
        }

        override fun onEndOfSegmentedSession() = onResults(null)

        override fun onResults(results: Bundle?) {
            if (!current) return
            val now = SystemClock.elapsedRealtime()
            take.settle(firstResult(results), now)
            retries = 0
            if (take.goesOn(now)) goOn() else finish()
        }

        override fun onError(error: Int) {
            if (!current) return
            val now = SystemClock.elapsedRealtime()
            take.settle(null, now)
            if (error == SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS && take.words.isEmpty()) {
                endSession()
                show(TakeSurface.MicrophoneOff)
                return
            }
            val problem = Trouble.of(error, take.stopped, canDownload = languageDownload() != null)
            // The service can be busy for a moment when one session follows another.
            val passing = problem == Trouble.Other && retries++ < 2
            if ((problem == null || passing) && take.goesOn(now)) goOn() else finish(problem)
        }
    }

    private fun firstResult(bundle: Bundle?): String? {
        val list = bundle?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
        return list?.firstOrNull()?.trim()?.takeIf { it.isNotEmpty() }
    }

    /** Ends the take. Words that were heard are typed, even if the service failed after them. */
    private fun finish(problem: Trouble? = null) {
        endSession()
        val text = take.words.let { if (Locale.getDefault().language == "en") counted(it) else it }
        latestText = text
        trouble = problem ?: Trouble.Other
        show(
            when {
                text.isBlank() -> if (problem == null) TakeSurface.HeardNothing else TakeSurface.Failed
                insert(text) -> TakeSurface.Inserted
                else -> TakeSurface.Holding
            },
        )
    }

    @RequiresApi(Build.VERSION_CODES.TIRAMISU)
    override fun onCreateInputMethod(): InputMethod = Editor()

    /** Follows whether text is selected. It is told positions, not text. */
    @RequiresApi(Build.VERSION_CODES.TIRAMISU)
    private inner class Editor : InputMethod(this) {
        private var selected = false

        override fun onStartInput(attribute: EditorInfo, restarting: Boolean) {
            super.onStartInput(attribute, restarting)
            selected = attribute.initialSelStart != attribute.initialSelEnd
        }

        override fun onUpdateSelection(
            oldSelStart: Int, oldSelEnd: Int, newSelStart: Int, newSelEnd: Int, candidatesStart: Int, candidatesEnd: Int,
        ) {
            super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)
            selected = newSelStart != newSelEnd
        }

        fun type(text: String): Boolean {
            val editor = currentInputConnection?.takeIf { currentInputStarted } ?: return false
            // With a selection the answer would include the selected text, so don't ask. The words replace it.
            val before = if (selected) "" else editor.getSurroundingText(1, 0, 0)?.text
            editor.commitText(spaced(before, text), 1, null)
            return true
        }
    }

    /** Types at the cursor and leaves the rest of the field alone. Never into a password. */
    private fun insert(text: String): Boolean {
        val field = focusedEditable() ?: return false
        if (field.isPassword) return false
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            return (inputMethod as? Editor)?.type(text) ?: false
        }
        // Older versions can only paste. ACTION_SET_TEXT would replace everything in the field.
        clip(spaced(null, text))
        return field.performAction(AccessibilityNodeInfo.ACTION_PASTE)
    }

    private fun copy() {
        if (latestText.isBlank()) return
        clip(latestText)
        show(TakeSurface.Copied)
    }

    private fun clip(text: String) {
        val clipboard = getSystemService(CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText(getString(R.string.app_name), text))
    }

    private companion object {
        /** How long a pause may be, if the speech service takes the hint. */
        const val PAUSE = 10_000

        /** The longest wait for the last words after the second tap. */
        const val ANSWER_WITHIN = 10_000L
    }
}
