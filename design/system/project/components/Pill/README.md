# Pill

The Windows dictation surface. It is a 96 x 28 px smoked-glass capsule that appears when you press F8, shows your voice as a neon ribbon, and leaves once the words are delivered. It carries no words.

- **One size in every state.** The ribbon, a light on its edge, or one centred glyph. No mark, no text, no buttons.
- **Glass:** Acrylic blur under a dark tint, a light rim and a small warm shadow. Under reduced transparency or high contrast, or when blur isn't available, use `glass-solid`.
- **Appear with no animation** (`dur-appear`). The copy icon eases in over 240 ms. Leave with opacity over `dur-exit`, or `dur-glow-fade` after a glow.
- **States:** ribbon (listening), a line of light tracing the edge (transcribing, cleaning up), the whole pill glowing neon (inserted, copied), the same glow in `warn-glass` (inserted, cleanup skipped), copy icon (held), flat dim line (heard nothing). There is no check mark.
- **Reduced motion** draws one still frame of each state, fully shown.
- **Never take focus.** Only a held pill takes clicks: click anywhere on it or press Ctrl+C to copy, Esc to dismiss.
- **Announce every state** through a live region. Required, not built in the app yet.
