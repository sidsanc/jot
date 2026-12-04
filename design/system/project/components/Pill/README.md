# Pill

The pill is the dictation surface: a 40 px tape capsule that appears on key-down, shows the take, and leaves once the words are delivered.

- **Anatomy:** mouth dot (10 px), level tick (2 px violet, height follows the mic), tape window (words or the feed), optional clock or stamp, optional action, a 2 px baseline that becomes progress.
- **Appear with no animation** (`dur-appear`). State changes morph width and content over `dur-morph` with `ease-out`, retargeting from the current value. Leave with opacity over `dur-exit`.
- **The feed** is the only constant motion. Linear, 1400 ms per cycle at normal level, down to 700 ms when loud. Reduced motion freezes it into a static dashed line.
- **Live words are violet; settled text is ink.** Head-truncate into a 40 px fade on the left. Never wrap, never grow taller.
- **The dot tells the state by shape as well as colour:** filled red = mic live, ink = working, hollow = heard nothing, diamond = error, square = warning.
- **Never take focus.** Copy on a held pill is Ctrl+C while it shows; Esc dismisses it. Announce every state through a live region (assertive for errors).
- The consumer provides the take state, the partial text and the mic level (0 to 1).
