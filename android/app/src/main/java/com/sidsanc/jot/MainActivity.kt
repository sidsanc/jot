package com.sidsanc.jot

import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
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

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        disclosed = prefs().getBoolean(KEY_DISCLOSED, false)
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
                                "It does not read what is already on the screen.",
                        )
                        Button(onClick = { accept() }) {
                            Text("Accept and continue")
                        }
                    } else {
                        Text(
                            "Turn on the J.O.T accessibility service. " +
                                "A button will float over other apps. Hold it, then release, " +
                                "and a stand-in sentence is typed into the focused field.",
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
