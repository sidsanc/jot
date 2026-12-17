// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

package com.sidsanc.jot

/**
 * Writes counted numbers as digits: "one two three" becomes "1 2 3". The speech service
 * already does this most of the time, but not always for a longer count. Two or more numbers
 * in a row, apart only by spaces or commas, are a count. A number on its own stays as it
 * was said, so "one of them is late" is left alone. English only.
 */
internal fun counted(text: String): String {
    val numbers = numbersIn(text)
    val out = StringBuilder()
    var copied = 0
    var i = 0
    while (i < numbers.size) {
        var end = i
        while (end + 1 < numbers.size && text.substring(numbers[end].range.last + 1, numbers[end + 1].range.first).matches(gap)) end++
        if (end > i) {
            for (n in i..end) {
                out.append(text, copied, numbers[n].range.first).append(numbers[n].value)
                copied = numbers[n].range.last + 1
            }
        }
        i = end + 1
    }
    return out.append(text, copied, text.length).toString()
}

private class Number(val range: IntRange, val value: Int, val said: Boolean)

/** The numbers in [text], words and plain digits alike. "twenty one" is one number. */
private fun numbersIn(text: String): List<Number> {
    val found = mutableListOf<Number>()
    for (word in token.findAll(text)) {
        val value = word.value.toIntOrNull()?.takeIf { word.value.length <= 4 } ?: units[word.value.lowercase()] ?: tens[word.value.lowercase()]
        if (value == null) continue
        val last = found.lastOrNull()
        val said = word.value[0].isLetter()
        val joins = last != null && last.said && last.value in tens.values && said && value in 1..9 &&
            text.substring(last.range.last + 1, word.range.first).matches(tensGap)
        if (joins) found[found.lastIndex] = Number(last!!.range.first..word.range.last, last.value + value, said = true)
        else found += Number(word.range, value, said)
    }
    return found
}

private val token = Regex("""(?<![\w:.$,])(\p{L}+|\d+)(?![\w:%]|[.,]\d)""")
private val gap = Regex("""\s*,?\s+""")
private val tensGap = Regex("""[ -]""")

private val units = listOf(
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
).withIndex().associate { it.value to it.index }

private val tens = listOf("twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety")
    .withIndex().associate { it.value to (it.index + 2) * 10 }
