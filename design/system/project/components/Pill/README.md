# Pill

The Windows dictation surface. It is a 96 x 28 px smoked-glass capsule that appears on key-down, shows your voice as a neon ribbon, and leaves once the words are delivered. It carries no words.

- **One size in every state.** The ribbon or one centred glyph, inset 12 px. No mark, no text, no buttons.
- **Glass:** Acrylic blur under a dark tint, a light rim and a small warm shadow. Under reduced transparency or high contrast, or when blur isn't available, use `glass-solid`.
- **Appear with no animation** (`dur-appear`). Glyphs ease in over 240 ms. Leave with opacity over `dur-exit`.
- **States:** ribbon (listening), line with a travelling light (transcribing), check in `ok-glass` (inserted, copied), check in `warn-glass` (inserted, cleanup skipped), copy icon (held), flat dim line (heard nothing).
- **Reduced motion** draws one still frame with the glyph fully shown.
- **Never take focus.** Only a held pill takes clicks: click anywhere on it or press Ctrl+C to copy, Esc to dismiss.
- **Announce every state** through a live region. Required, not built in the app yet.
