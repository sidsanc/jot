// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.net.Uri
import android.provider.Settings
import android.speech.RecognitionService
import android.speech.SpeechRecognizer
import org.xmlpull.v1.XmlPullParser

/**
 * What has been said in one take. The phone's speech service ends at every
 * pause, so a take can be several sessions, joined here. This can go once J.O.T
 * has its own speech models and holds the microphone itself. Times are ms.
 */
internal class Dictation(private var lastWords: Long) {
    private var said = ""
    private var guess = ""

    /** The second tap has come. */
    var stopped = false

    /** Everything so far, with the words of the open session as last guessed. */
    val words: String get() = join(said, guess)

    fun guessed(text: String, now: Long) {
        guess = text
        lastWords = now
    }

    /** A session has ended. Without a final [text] its last guess stands. */
    fun settle(text: String?, now: Long) {
        if (text != null) lastWords = now
        said = join(said, text ?: guess)
        guess = ""
    }

    /** Whether to listen again after a pause. A forgotten take must not keep the microphone open. */
    fun goesOn(now: Long) = !stopped && now - lastWords < PATIENCE

    private fun join(before: String, text: String) = if (text.isEmpty()) before else before + spaced(before.takeLast(1), text)

    companion object {
        const val PATIENCE = 30_000L
    }
}

/** Why the speech service gave nothing back, when silence isn't the reason. */
internal enum class Trouble(val title: Int, val action: Int) {
    Language(R.string.trouble_language, R.string.trouble_language_action),
    Connection(R.string.trouble_connection, R.string.trouble_connection_action),
    Other(R.string.trouble_other, R.string.trouble_other_action);

    companion object {
        /** Null for plain silence. */
        fun of(error: Int, stopped: Boolean): Trouble? = when (error) {
            SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> null
            // Stopping a session that has hardly begun is reported as a client error.
            SpeechRecognizer.ERROR_CLIENT -> if (stopped) null else Other
            SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED, SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE -> Language
            SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT -> Connection
            else -> Other
        }
    }
}

/**
 * Opens the settings of the phone's speech service, where its languages are. Google's services keep that page to
 * themselves, and then the app info has to do. Android's own "voice input" page is about the assistant, so it isn't used.
 */
internal fun Context.openVoiceSettings() {
    val service = speechService()
    val pages = listOfNotNull(
        service?.let(::settingsOf)?.let { Intent(Intent.ACTION_MAIN).setComponent(it) },
        service?.let { Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", it.packageName, null)) },
        Intent(Settings.ACTION_SETTINGS),
    )
    for (page in pages) {
        try {
            return startActivity(page.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        } catch (_: ActivityNotFoundException) {
            // Try the next one.
        } catch (_: SecurityException) {
            // The service keeps this page to itself.
        }
    }
}

/** The service behind SpeechRecognizer, if it is installed. Android has no public name for this setting. */
private fun Context.speechService(): ServiceInfo? = try {
    Settings.Secure.getString(contentResolver, "voice_recognition_service")?.let(ComponentName::unflattenFromString)
        ?.let { packageManager.getServiceInfo(it, PackageManager.GET_META_DATA) }
} catch (_: SecurityException) {
    null
} catch (_: PackageManager.NameNotFoundException) {
    null
}

/** The settings page [service] declares, if it declares one. */
private fun Context.settingsOf(service: ServiceInfo): ComponentName? =
    service.loadXmlMetaData(packageManager, RecognitionService.SERVICE_META_DATA)?.use { xml ->
        while (xml.next() != XmlPullParser.START_TAG) if (xml.eventType == XmlPullParser.END_DOCUMENT) return null
        xml.getAttributeValue("http://schemas.android.com/apk/res/android", "settingsActivity")?.let { ComponentName.createRelative(service.packageName, it) }
    }
