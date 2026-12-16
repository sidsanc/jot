package com.sidsanc.jot

/**
 * Puts a space between what is already there and the dictated words, if one is
 * needed. [before] is the one character before the cursor, empty at the start of
 * the field, or null when the app won't say. Then the space goes at the end
 * instead, so that at least two takes in a row stay apart.
 */
internal fun spaced(before: CharSequence?, text: String): String {
    if (before == null) return "$text "
    val last = before.lastOrNull() ?: return text
    val joins = last.isWhitespace() || last in "([{<\u201C\u2018/@#" || Character.isIdeographic(last.code)
    val closes = text.firstOrNull()?.let { it in ".,;:!?)]}\u201D" } ?: true
    return if (joins || closes) text else " $text"
}
