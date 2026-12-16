package com.sidsanc.jot

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    private var disclosed by mutableStateOf(false)
    private val requestMic = registerForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        disclosed = prefs().getBoolean(KEY_DISCLOSED, false)
        if (disclosed) requestMicIfNeeded()
        setContent {
            MaterialTheme {
                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(24.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    Text("J.O.T", style = MaterialTheme.typography.headlineLarge)
                    if (!disclosed) {
                        Text(
                            "J.O.T can type dictated text into the app you are using. " +
                                "It checks the one character before your cursor, to get the spacing right. " +
                                "It reads nothing else in the field or on the screen.",
                        )
                        Button(onClick = { accept() }) {
                            Text("Accept and continue")
                        }
                    } else {
                        Text(
                            "Allow the microphone, then turn on the J.O.T accessibility service. " +
                                "The button appears when you tap a text field, like the keyboard, " +
                                "and goes away when you leave that field. Tap it to start, tap it again to stop. Drag it to move it.",
                        )
                        Button(onClick = { openAccessibilitySettings() }) {
                            Text("Open accessibility settings")
                        }
                    }
                }
            }
        }
    }

    private fun accept() {
        prefs().edit().putBoolean(KEY_DISCLOSED, true).apply()
        disclosed = true
        requestMicIfNeeded()
    }

    private fun requestMicIfNeeded() {
        val granted = ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
        if (granted != PackageManager.PERMISSION_GRANTED) {
            requestMic.launch(Manifest.permission.RECORD_AUDIO)
        }
    }

    private fun openAccessibilitySettings() {
        startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
    }

    private fun prefs() = getSharedPreferences(PREFS, MODE_PRIVATE)

    companion object {
        const val PREFS = "jot"
        const val KEY_DISCLOSED = "disclosed"
    }
}
