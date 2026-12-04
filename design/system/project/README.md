# J.O.T

J.O.T is push-to-talk dictation. You hold a key (Windows) or the floating button (Android), speak, and let go. The words land in the field you were writing in. Speech runs on the device. Cleanup is off until you choose it. History is written only after text is delivered.

This system covers the first two shells, **Windows (WinUI 3)** and **Android (Jetpack Compose, Material 3)**. macOS and iOS come later and inherit the same states and rules in SwiftUI.

**The idea: speech becomes tape.** A take is a strip of tape. The pill is the tape's mouth, where your words feed out as you talk. The Library is the tape you kept, one strip per take, with a fold between days. Everything else follows from that: white strips on a cool grey bed, violet machine ink for words being taken down, one red dot that only ever means the microphone is live.

Every token and every wireframe here is built from one source: `design/tokens_src.py` in the jot repository (`python design/build.py`, `python design/wireframes/build.py`).

## Principles

1. **The surface answers on press.** The pill is on screen at key-down, before any audio arrives, with no entrance animation. The tape starts feeding immediately, so the user knows they are heard before any text exists.
2. **Small and out of the way.** The pill is a receipt, not a banner: 40 px tall, 176 to 420 px wide, bottom-centre. It never takes focus, never follows the caret, never covers the insertion point.
3. **Privacy is shown, not claimed.** Wherever data could leave the device, the screen says what leaves and where, at the moment of choice. "Sends the transcript text to the provider you choose. Never audio."
4. **Never lose words.** If text can't be typed, it waits on the pill with Copy. Nothing is stored that wasn't delivered. A cancelled or empty take leaves no trace.
5. **Native on each platform.** Same states, same tokens, drawn in each OS's own idiom: Fluent controls and Segoe UI Variable on Windows; Material 3 components and Roboto on Android.

## Voice

Plain, short, literal. Say what happened and what to do. No exclamation marks, no hype, no apologies.

| Say | Don't say |
| --- | --- |
| Heard nothing | Oops! We didn't catch that |
| Microphone is off for J.O.T | Permission error (code 3) |
| Couldn't type here. Copy | Insertion failed |
| Cleanup skipped, timed out | Something went wrong with AI |
| Sends text, never audio | Your data is safe with us |
| Delete all history? This removes 1,284 takes from this PC. It can't be undone. | Are you sure? |

**Words we use:** *take* (one hold-and-release), *pill* (the dictation surface), *Library* (the separate window/app), *cleanup* (the optional second step), *insert* or *type* (delivering text), *meeting* (an explicit long recording). Not "AI", "magic", "transcription engine". The product name is always **J.O.T** on screen; `jot` in code.

Dates and ranges use words or hyphens, never dashes as punctuation: "Today, 14:00 to 14:42".

## Colour

Two themes, same roles. Light is the default on a bright office screen; dark follows the system. Every text pair below passes WCAG AA (4.5:1) in both themes; `python design/build.py --check` proves it.

| Role | Use |
| --- | --- |
| `bed` | The ground: window and phone background |
| `tape` | Strips laid on the bed: the pill, history rows, cards, dialogs |
| `tape-sunk` | Recessed tape: sidebar, inputs |
| `ink`, `ink-muted` | Text. Muted for timestamps, app names, helper copy |
| `ink-faint` | Non-text only (idle icons, empty ticks). 3:1, never body text |
| `rule`, `fold` | Hairlines. Rule between rows; fold between days and sections |
| `violet` | Machine ink: live words, the primary action, links, focus, progress |
| `violet-wash` | Selected row, active nav item. Text on it stays `ink` |
| `live` | **The microphone is capturing.** Nothing else is ever this red |
| `ok`, `warn`, `danger` | Stamps and messages. Always paired with words |

Rules:
- **One accent.** Violet is the only accent. No gradients, glows or tints of it beyond `violet-wash`.
- **Live red is reserved.** Errors use `danger`, a different red at a different lightness, plus words. A colour-blind user reads state from the dot's shape (filled, hollow) and the words, never hue alone.
- **Dark is the same idea at night**, not an inversion: the tape is a graphite strip, violet lifts to `#AE9BFF`.

## Type

Native faces only: **Segoe UI Variable** on Windows, **Roboto** (system) on Android, SF on Apple platforms later. Numerals that are data (times, durations, sizes, counts) use the platform monospace (Cascadia Mono, Roboto Mono), tabular and right-aligned. Monospace is never used for anything else.

| Style | Size / line | Weight | WinUI | Material 3 | Use |
| --- | --- | --- | --- | --- | --- |
| `readout` | 40 / 44 | 600 | Display, set 40/44 | displaySmall | One per screen: words today, download %, meeting clock |
| `title` | 24 / 30 | 600 | Title | headlineSmall | Screen and window titles |
| `subtitle` | 18 / 24 | 600 | Subtitle | titleLarge (18) | Section headings, dialog titles |
| `body` | 15 / 22 | 400 | Body (15) | bodyLarge 16sp | Body and list text |
| `label` | 13 / 18 | 600 | Body semibold | labelLarge | Buttons, nav, chips |
| `caption` | 12 / 16 | 400 | Caption | bodySmall | Helper and privacy notes. Minimum size |
| `pill` | 14 / 20 | 400 | Body | bodyMedium | Words in the pill |
| `stamp` | 11 / 14 | 700, +0.06em, caps | Caption bold | labelSmall | INSERTED, COPIED, HELD. Never a heading label |
| `numeric` | 13 / 18 | 400 mono | Cascadia Mono | Roboto Mono | Data numerals |

Hierarchy comes from scale, not boxes: one large readout per screen against small labels. On Android all sizes are `sp` and follow the system font scale.

## Space, shape, elevation

- **4-point grid:** 4, 8, 12, 16, 24, 32, 48, 64. More space above a heading (32) than below it (12).
- **Radii follow the platform:** WinUI controls 4, overlays 8; Material small 8, medium 12, large 16, extra-large 28. History strips and cards are 12. **The pill is a capsule:** radius = half its height (20 on Windows, 24 on Android).
- **Elevation is rare.** Only things that float over another app (the pill, the Android button) and dialogs get a shadow (`shadow-pill`, `shadow-dialog`), tinted to the ink hue, never pure black. Everything inside the Library is flat tape on bed with hairlines.

## Motion

Motion explains state. It is never decoration. The rules, in order:

1. **The pill appears with no animation** (`dur-appear` 0 ms). It is opened from the keyboard dozens of times a day; any entrance would feel like lag.
2. **It leaves fast:** opacity only, 150 ms, `ease-exit`. Exits are always faster than anything that enters.
3. **State changes morph, they don't swap.** Width, content and the baseline transition over 200 ms with `ease-out` (`cubic-bezier(0.23, 1, 0.32, 1)`). They are transitions, not keyframes, so a new press retargets from the current value. Nothing restarts from zero.
4. **The tape feed is the one constant motion.** Linear. One cycle is 1.4 s at normal level and speeds up to 0.7 s as the voice gets louder. It is the proof the mic is hearing you.
5. **Press feedback:** the Android button and pill buttons scale to 0.97 on press (140 ms). The Android pill grows out of the button with its transform origin at the button (220 ms).
6. **Gestures use springs.** Dragging the Android button and releasing it snaps it to the nearest edge with a spring that keeps the fling's velocity (damping ratio 0.85, medium-low stiffness).
7. **Reduced motion** (Windows "Animation effects" off, Android "Remove animations"): the feed stops and becomes a static dashed line, width changes are instant, the Android pill fades instead of growing. Colour and opacity changes stay, because they carry meaning.

Platform mapping:

| Token | WinUI 3 (Composition) | Compose |
| --- | --- | --- |
| `dur-morph` + `ease-out` | `ScalarKeyFrameAnimation`, 200 ms, `CubicBezierEasingFunction(0.23, 1, 0.32, 1)`, started from the current value | `tween(200, easing = CubicBezierEasing(0.23f, 1f, 0.32f, 1f))` via `animate*AsState` (retargets automatically) |
| `dur-exit` + `ease-exit` | Opacity animation, 150 ms | `fadeOut(tween(150, easing = CubicBezierEasing(0.4f, 0f, 1f, 1f)))` |
| `dur-press` | `Scale` 0.97, 140 ms | `graphicsModifier { scaleX/Y }` driven by `interactionSource.collectIsPressedAsState()` |
| Edge snap | `Vector3NaturalMotionAnimation` (spring) | `spring(dampingRatio = 0.85f, stiffness = Spring.StiffnessMediumLow)` |
| Reduced motion | `UISettings.AnimationsEnabled == false` | `Settings.Global.ANIMATOR_DURATION_SCALE == 0` |

## The pill

The dictation surface. Same anatomy on every platform.

```
 ( ●|  ··· words feed in from the right, older words fade left ···  )
   │ │                                                          │
   │ └ level tick (violet, height = mic level)                  └ action (Copy, Open settings, Download)
   └ mouth dot: filled red = mic live · ink = mic off · hollow = heard nothing · danger red = error
 baseline under the words: rule colour at rest, fills violet as progress
```

| State | Trigger | Width | Shows | Leaves |
| --- | --- | --- | --- | --- |
| Listening | Key down / button pressed | 176 | Red dot, level tick, dashed tape feeding | On release |
| Listening, words | Partials arrive | 340 | Newest words enter right in violet, head-truncated into a fade | On release |
| Long take | After 20 s | 384 | Adds elapsed time (numeric) | On release |
| Transcribing | Release | 176 | Ink dot, "Transcribing", baseline to 45% | Next state |
| Cleaning up | Cleanup is on | 196 | "Cleaning up", baseline to 84% | Next state |
| Inserted | Text typed | ≤ 420 | INSERTED stamp + tail of the text | After 1.4 s |
| Inserted, cleanup skipped | Cleanup failed or timed out | 420 | INSERTED + "Cleanup skipped, timed out" in `warn` | After 1.4 s |
| Held for Copy | Field changed, secure or unverifiable | 420 | HELD + text + violet Copy | Stays until Copy, Esc, or a new take |
| Copied | Copy pressed | 228 | COPIED stamp. History is written now | After 1.4 s |
| Heard nothing | Empty transcript | 212 | Hollow dot, "Heard nothing". Not an error | After 2.4 s |
| Microphone off | Permission denied | 392 | Danger dot + "Open settings" | 6 s, longer while hovered or focused |
| Model missing | No verified model | 380 | Warn dot + "Download" | 6 s |

A second press during a take cancels it; the new Listening pill replaces the old one in place, and the cancelled take is not stored. Held text stays until Copy, Esc or a new take; held text that was never copied is not stored either, so the pill says "Copy" plainly and waits.

**Placement.** Windows: bottom-centre of the monitor with the focused window, 24 px above the taskbar. Android: grows out of the floating button, to its left.

**Screen readers.** Each state change is announced politely (errors assertively): "Listening", "Transcribing", "Inserted", "Couldn't type here. Text is ready to copy", "Heard nothing", "Microphone is off for J.O.T". WinUI: `AutomationProperties.LiveSetting`. Android: an accessibility live region on the overlay. The Android button must be important for accessibility, labelled "J.O.T dictation, hold to talk" (the current prototype hides it from TalkBack; that changes with this system).

## The Android floating button

A 56 dp `tape` disc with a microphone icon, drawn by the accessibility service only while an editable field has input focus, like a keyboard. Right edge, vertically centred by default; drag to move, it snaps to the nearest edge and remembers. After 3 s untouched it drops to 72% opacity. Press and hold: the disc turns `live-wash` with a 2 dp `live` ring, a red dot appears on it, and the pill grows out to the left. It never takes focus, so the keyboard stays up. When the service is off there is no button; J.O.T's own home screen says "Typing is off" and reopens the disclosure.

## The Library

A separate window on Windows (sidebar: History, Dictionary, Snippets, Styles, Meetings, Settings) and a Material 3 app on Android (navigation bar with the same five destinations; Styles lives under Settings). It is flat tape on bed: no cards inside cards, hairlines between rows, a fold between days.

- **History** opens on a readout ("1,284 words today"), then one strip per take: time, app, text, a duration bar whose length is the take's real speaking time, and the delivery stamp. Selecting a strip expands it in place (240 ms) with Copy and Delete. Empty state: "Nothing yet. Takes appear here after they are typed or copied."
- **Settings** groups every choice with what it sends: cleanup (Off by default; On this PC; Cloud with your key; Self-hosted; Enterprise), the hotkey, the speech model, and destructive actions in `danger` with a confirmation dialog.
- The sidebar footer always says where data lives: "Stored on this PC only".

## Meetings

Started only from the explicit Start meeting control ("Audio is kept only for meetings you start."). The meeting pill is the same tape with a `live-wash` body and a clock, visible for the whole meeting, with Pause and Stop. Stop produces the transcript, then notes. If notes fail, a `danger-wash` banner says the audio and transcript are kept, with Retry notes. Kept audio is listed with its size and a Delete audio action.

## First launch: the speech model

Windows can't start a take until a model is downloaded and its SHA-256 matches. One window walks it: choose (Small 488 MB recommended, Base 148 MB, Tiny 78 MB), download (readout %, bytes as numerals, resumable), verify, and either Ready or a named failure: "Download stopped" (resumes) or "The file didn't match" (deleted, download again).

## Iconography

Ship the platform's icon set: **Segoe Fluent Icons** on Windows, **Material Symbols Rounded** (weight 400, 24 dp) on Android. One outline style, 1.75 px optical stroke at 20 to 24 px. The glyphs drawn in the wireframes and previews are stand-ins for those sets; don't ship them. There is no logo yet: the name is set in type, `J.O.T`, 700 weight. When a mark is made it also takes the Android floating button's glyph slot (one ink, legible at 24 dp, still reading as "talk here"); the mic icon holds that slot until then.

## Accessibility

WCAG 2.2 AA contrast in both themes (checked by the build). Touch targets of at least 48 dp; the Android button is 56 dp. Keyboard: every Library control is reachable with Tab, Copy on a held pill is Ctrl+C while the pill is shown, Esc dismisses it. Focus ring: 2 px `violet`, 2 px offset. Colour is never the only signal: dots change shape, states carry words. Push-to-talk works without fine pointer control.

## Using the tokens

- **Penpot:** import `design/tokens.json` from the repo (Tokens panel, Import). It is DTCG / Tokens Studio JSON with sets `core`, `light`, `dark` and themes Light and Dark.
- **Compose:** generate a `JotTheme` from the same file: colours into a `lightColorScheme` / `darkColorScheme` (`primary = violet`, `surface = tape`, `background = bed`, `outline = fold`, `outlineVariant = rule`, `error = danger`) plus a `JotColors` holder for `live`, `ok`, `warn`. Never use dynamic colour for `live`.
- **WinUI:** a `ResourceDictionary` with `ThemeDictionaries` Light and Dark (`JotBed`, `JotTape`, `JotViolet`, ...) and `CornerRadius` resources per the radius table.
- Change a value only in `design/tokens_src.py`, then rebuild. The contrast check fails the build if a pair drops below AA.

## Wireframes

Eight sheets in the asset group **Wireframes**, all light theme at 1:1 (1 px = 1 epx = 1 dp), synthetic content: Windows pill states, Android button, Android onboarding, Library (Windows History; Windows sections; Android), Meetings, and the first-launch model download.
