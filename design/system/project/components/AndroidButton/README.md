# AndroidButton

The Android floating button starts a take on touch: a 56 dp tape disc drawn by the accessibility service only while an editable field has focus.

- Press and hold to talk. The pill grows out to the left from the button (`dur-grow`, transform origin at the button, from scale 0.9, never 0).
- Live: `live-wash` fill, 2 dp `live` ring, the red mouth dot top right. Rest: `tape` with `shadow-pill`. Idle after 3 s: `idle-button` opacity.
- Drag moves it. Release snaps to the nearest vertical edge with a spring that keeps the fling's velocity (damping 0.85, StiffnessMediumLow). Remember the position per orientation.
- It never takes focus, so the keyboard stays up. It is important for accessibility, labelled "J.O.T dictation, hold to talk", with a custom action for TalkBack users who can't long-press.
- **Glyph slot:** the disc carries the J.O.T mark once it exists; until then, Material Symbols Rounded `mic` (24 dp, weight 400) holds the slot. The mark that replaces it must work as one ink inside a 24 dp box on a 56 dp disc, in `ink` at rest and `live` while held. It must still read as "talk here" to someone who has never seen it: TalkBack's label carries the meaning, but a sighted first-time user only has the shape. Keep the red mouth dot as a separate element, not part of the mark.
