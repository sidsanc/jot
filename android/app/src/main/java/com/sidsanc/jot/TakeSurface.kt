package com.sidsanc.jot

/**
 * The same pill phases as the Windows shell.
 * SpeechRecognizer is the Speech adapter: it only supplies partial and final text.
 */
enum class TakeSurface {
    Idle,
    Listening,
    Inserted,
    Holding,
    HeardNothing,
}
