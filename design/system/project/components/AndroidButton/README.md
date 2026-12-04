# AndroidButton

The Android floating button starts a take on touch. It is a 56 dp smoked-glass disc that carries the J.O.T mark. The accessibility service draws it only while an editable field has focus.

- **Rest:** `glass` disc, `glass-edge` hairline, `shadow-glass`, and the mark in `on-glass`. After 3 s untouched it drops to `idle-button` opacity.
- **Live (press and hold):** the mark fills with the neon gradient, and an ember ring and rose glow (`shadow-live`) appear. The 52 dp glass pill grows out to the left: `dur-grow`, transform origin at the button, from scale 0.9, never 0.
- **Glass on Android:** use `RenderEffect` blur on 12+ where the overlay allows it. Otherwise, and under battery saver or reduced transparency, use `glass-solid`.
- **Drag** moves the button. On release it snaps to the nearest vertical edge with a spring that keeps the fling's velocity (damping 0.85, StiffnessMediumLow). The position is remembered per orientation.
- It never takes focus, so the keyboard stays up. It is important for accessibility, labelled "J.O.T dictation, hold to talk", with a custom action for TalkBack users who can't long-press.
- **The mark is a microphone** made from the letters (O head, J cradle, T stand). A first-time user still reads it as "talk here".
