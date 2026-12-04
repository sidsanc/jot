# TapeRow

A history strip is one take in the Library: time, app, text, how long it was spoken, and how it was delivered.

- Strips sit in a `surface` list with `rule` hairlines; days are separated by a `fold` hairline with the day name. No cards inside cards.
- The duration bar's length is the take's real speaking time (full at 10 s). Times and durations are mono, tabular.
- Stamps: INSERTED or COPIED in `ok`. A take that was never delivered is never listed.
- Selecting a strip expands it in place (`dur-settle`, a grid-row transition) with Copy and Delete. One open at a time.
- The screen opens on one readout (words today). Empty state: "Nothing yet. Takes appear here after they are typed or copied."
