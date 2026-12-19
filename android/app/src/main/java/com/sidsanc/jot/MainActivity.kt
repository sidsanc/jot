package com.sidsanc.jot

import android.Manifest
import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import com.sidsanc.jot.ui.Access
import com.sidsanc.jot.ui.Appearance
import com.sidsanc.jot.ui.FieldGround
import com.sidsanc.jot.ui.JotTheme
import com.sidsanc.jot.ui.Library
import com.sidsanc.jot.ui.SettingsActions
import com.sidsanc.jot.ui.Setup
import com.sidsanc.jot.ui.SetupActions
import com.sidsanc.jot.ui.Step

class MainActivity : ComponentActivity() {
    /** The setup page on show, or null once the app is open. */
    private var step by mutableStateOf<Step?>(null)
    private var access by mutableStateOf(Access(microphone = false, typing = false))
    private var appearance by mutableStateOf(Appearance.Phone)
    private var refused by mutableStateOf(false)
    private val requestMic = registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        refused = !granted
        access = readAccess()
        if (granted && step == Step.Microphone) step = Step.Disclosure
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        access = readAccess()
        refused = savedInstanceState?.getBoolean(REFUSED) ?: false
        step = when {
            savedInstanceState != null -> savedInstanceState.getString(STEP)?.let(Step::valueOf)
            // Someone who turned typing on before these pages existed has nothing left to set up.
            prefs().getBoolean(KEY_SET_UP, false) || access.typing -> null
            else -> Step.Welcome
        }
        val sample = applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0
        val takes = if (sample) samples else NoTakes
        val meetings = if (sample) sampleMeetings else NoMeetings
        val books = if (sample) sampleBooks else ownBooks
        val version = packageManager.getPackageInfo(packageName, 0).versionName.orEmpty()
        appearance = prefs().getString(KEY_APPEARANCE, null)?.let { saved -> Appearance.entries.find { it.name == saved } } ?: Appearance.Phone
        val sideloaded = sideloaded()
        setContent {
            val dark = when (appearance) {
                Appearance.Phone -> isSystemInDarkTheme()
                Appearance.Light -> false
                Appearance.Dark -> true
            }
            // The clock and icons in the status bar follow J.O.T's theme, which may not be the phone's.
            LaunchedEffect(dark) {
                val bars = SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT) { dark }
                enableEdgeToEdge(bars, bars)
            }
            JotTheme(dark) {
                FieldGround {
                    Box(
                        Modifier.align(Alignment.TopCenter).fillMaxHeight().widthIn(max = 656.dp)
                            .windowInsetsPadding(WindowInsets.safeDrawing).padding(start = 8.dp, end = 8.dp, bottom = 8.dp),
                    ) {
                        val now = step
                        BackHandler(now?.before() != null) { step = now?.before() }
                        if (now == null) {
                            Library(
                                takes, books, meetings, sample, access,
                                SettingsActions(
                                    version, appearance, ::chooseAppearance,
                                    openTyping = { if (access.typing) actions.openAccessibilitySettings() else step = Step.Disclosure },
                                    openSpeech = ::openVoiceSettings,
                                ),
                                turnOnTyping = { step = Step.Disclosure }, openAppSettings = ::openAppSettings,
                            )
                        } else {
                            Setup(now, access, refused, sideloaded, actions)
                        }
                    }
                }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        // Both can change in Android's settings while J.O.T is away.
        access = readAccess()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(STEP, step?.name)
        outState.putBoolean(REFUSED, refused)
    }

    private val actions = object : SetupActions {
        override fun go(step: Step) {
            this@MainActivity.step = step
        }

        override fun askForMicrophone() = requestMic.launch(Manifest.permission.RECORD_AUDIO)

        override fun openAppSettings() = this@MainActivity.openAppSettings()

        override fun acceptDisclosure() {
            prefs().edit().putBoolean(KEY_DISCLOSED, true).apply()
            access = readAccess()
            step = Step.Typing
        }

        override fun openAccessibilitySettings() = startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))

        override fun done() {
            prefs().edit().putBoolean(KEY_SET_UP, true).apply()
            step = null
        }
    }

    private fun chooseAppearance(choice: Appearance) {
        appearance = choice
        prefs().edit().putString(KEY_APPEARANCE, choice.name).apply()
    }

    private fun openAppSettings() {
        startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
    }

    private fun readAccess() = Access(
        microphone = ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED,
        typing = prefs().getBoolean(KEY_DISCLOSED, false) && getSystemService(AccessibilityManager::class.java)
            .getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)
            .any { it.resolveInfo.serviceInfo.packageName == packageName },
    )

    /** Android 13 and later can grey out the accessibility switch for an app that didn't come from a store. */
    private fun sideloaded(): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return false
        return packageManager.getInstallSourceInfo(packageName).packageSource != PackageInstaller.PACKAGE_SOURCE_STORE
    }

    private fun prefs() = getSharedPreferences(PREFS, MODE_PRIVATE)

    companion object {
        const val PREFS = "jot"
        const val KEY_DISCLOSED = "disclosed"
        private const val KEY_SET_UP = "set_up"
        private const val KEY_APPEARANCE = "appearance"
        private const val STEP = "step"
        private const val REFUSED = "refused"

        /** Kept through a rotation, gone with the process. */
        private val samples by lazy { SampleTakes() }
        private val sampleBooks by lazy { sampleBooks() }
        private val sampleMeetings by lazy { SampleMeetings() }
        private val ownBooks by lazy { MemoryBooks() }
    }
}
