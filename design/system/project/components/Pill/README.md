# Pill

The pill is the dictation surface. It is a 44 px smoked-glass capsule that appears on key-down, shows your voice as a neon ribbon, and leaves once the words are delivered.

- **Anatomy:** the J.O.T mark (22 px), the ribbon (fills the pill, or 88 px once words arrive), the words, an optional clock or stamp, an optional action, and a 2 px baseline that becomes progress.
- **Glass:** `glass` tint with 28 px blur and 180% saturation, a `glass-edge` hairline and `shadow-glass`. On Windows this is Acrylic. Under reduced transparency, or when blur isn't available, use `glass-solid`.
- **Appear with no animation** (`dur-appear`). The ribbon is already moving in the first frame. State changes morph width and content over `dur-morph` with `ease-out`, starting from the current value. Leave with opacity over `dur-exit`.
- **The ribbon** has four additive neon strands that follow the mic level, smoothed over `dur-level`. Silence still leaves a calm, low ribbon. On release it flattens over `dur-collapse`. Reduced motion draws one still frame. It is hidden from assistive tech.
- **The mark tells the state:** neon gradient while the mic is live, `on-glass` while working, `on-glass-muted` for heard nothing, `danger-glass` for an error, `warn-glass` for a warning. The words always say it too.
- **Words are `on-glass`.** Head-truncate into a fade on the left. Never wrap, never grow taller.
- **Never take focus.** On a held pill, Ctrl+C copies while it shows and Esc dismisses it. Announce every state through a live region, assertive for errors.
- The consumer provides the take state, the partial text and the mic level (0 to 1).
