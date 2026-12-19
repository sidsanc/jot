# AndroidButton

The Android floating button starts a take with one tap and ends it with the next. It is a 56 dp smoked-glass disc that carries the J.O.T mark. The accessibility service draws it only while an editable field has focus.

- **Rest:** a painted disc (`glass-solid` at 96%, lit from the top), a light edge, a small shadow, and the mark in `on-glass`. After 3 s untouched it drops to `idle-button` opacity.
- **Listening:** the strokes of the mark travel outwards and become the edge of the disc in 360 ms. The edge is then the waveform: the glass itself swings out and in by up to 6.5 dp with the voice, with four neon strands on that outline. The middle is empty. Silence is a nearly round, slowly breathing edge. Tap again to stop.
- **Working:** the wave settles to a true circle in 220 ms, then one line of light runs round that circle, once every `dur-trace`, with a fading tail.
- **Typed or copied:** the whole disc glows in the four neons for `dwell-glow`, then fades over `dur-glow-fade`. Cleanup skipped is the same glow in `warn-glass` for `dwell-ok`. The mark returns as the glow fades. There is no tick.
- **When words are needed** (held text, heard nothing, microphone off, no speech model, provider not reached) a 52 dp pill opens beside it, toward the middle of the screen: `dur-grow`, transform origin at the button, from scale 0.9, never 0. The whole pill is one target.
- **Glass on Android:** no blur on the button or its pills, so it costs the same on every phone.
- **Drag** moves the button. On release it snaps to the nearest vertical edge with a spring that keeps the fling's velocity (damping 0.85, StiffnessMediumLow). It stays 12 dp from the edge and above the keyboard. The position is remembered per orientation.
- It never takes focus, so the keyboard stays up. It is important for accessibility, labelled "J.O.T dictation, tap to talk", or "Stop dictation" while it listens, with custom actions to move it for people who can't drag.
- **The mark is a microphone** made from the letters (O head, J cradle, T stand). A first-time user still reads it as "talk here".

Every state in light and dark: `design/wireframes/android-app/` in the repo, files 00 and 50 to 65. `bubble-demo.html` there shows it moving, and that folder's README has the formulas. The preview on this card runs the same code.
