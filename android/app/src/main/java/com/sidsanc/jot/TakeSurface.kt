package com.sidsanc.jot

/**
 * The same pill phases as the Windows shell.
 * SpeechRecognizer is the Speech adapter: it only supplies partial and final text.
 */
enum class TakeSurface {
    Idle,
    Listening,

    /** The microphone has closed and the words aren't back yet. */
    Working,
    Inserted,
    Holding,
    Copied,
    HeardNothing,
    MicrophoneOff,

    /** The speech service failed, and nothing was heard before it did. */
    Failed,
}
