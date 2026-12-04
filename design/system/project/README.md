# J.O.T

J.O.T is push-to-talk dictation. You hold a key (Windows) or the floating button (Android), speak, and let go. The words land in the field you were writing in. Speech runs on the device. Cleanup is off until you choose it. History is written only after text is delivered.

This system covers the first two shells, **Windows (WinUI 3)** and **Android (Jetpack Compose, Material 3)**. macOS and iOS come later and inherit the same states and rules in SwiftUI.

**The idea: you speak, the glass lights up.** Everything that floats over other apps is smoked glass: the pill, the Android button, the meeting pill. While the mic is live, your voice shows as a neon ribbon inside the glass and the mark lights up. When you stop, the ribbon settles and your words are typed. Everything that is J.O.T's own (the Library, settings, onboarding) is calm and grounded: porcelain by day, basalt at night, one ember accent.

Every token, the mark and every wireframe are built from one source: `design/tokens_src.py` in the jot repository (`python design/build.py`, `python design/brand/build.py`, `python design/wireframes/build.py`).

## Principles

1. **The surface answers on press.** The glass pill is on screen at key-down, before any audio arrives, with no entrance animation, and the ribbon is already moving. The user knows they are heard before any text exists.
2. **Small and out of the way.** The pill is a receipt, not a banner: 44 px tall, 200 to 440 px wide, bottom-centre. It never takes focus, never follows the caret, never covers the insertion point.
3. **Privacy is shown, not claimed.** Wherever data could leave the device, the screen says what leaves and where, at the moment of choice. "Sends the transcript text to the provider you choose. Never audio."
4. **Never lose words.** If text can't be typed, it waits on the pill with Copy. Nothing is stored that wasn't delivered. A cancelled or empty take leaves no trace.
5. **Neon is for the voice.** Glow and colour belong to the moment of speaking. Everything you read or tap stays calm and high-contrast.
6. **Native on each platform.** Same states, same tokens, drawn in each OS's own idiom: Acrylic, Mica, Fluent controls and Segoe UI Variable on Windows; Material 3, platform blur and Roboto on Android.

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

**Words we use:** *take* (one hold-and-release), *pill* (the dictation surface), *Library* (the separate window or app), *cleanup* (the optional second step), *insert* or *type* (delivering text), *meeting* (an explicit long recording). Not "AI", "magic", "transcription engine". The product name is always **J.O.T** on screen; `jot` in code.

Dates and ranges use words or hyphens, never dashes as punctuation: "Today, 14:00 to 14:42".

## The mark

The J.O.T mark is a microphone drawn from its own letters: the **O** is the head, the **J** is the cradle that holds it, the **T** is the stand. It is the name and the action in one shape, which is why it can replace the mic icon on the Android button.

- One round stroke, 3.6 units on a 32 grid. The wordmark is drawn with the same stroke, not set in a font, so the two never disagree.
- **At rest it is one ink:** `ink` on light grounds, `on-glass` on glass and dark grounds.
- **While the mic is live it fills with the neon gradient** (`neon-1` to `neon-4`, bottom-left to top-right). That is the only time the mark is coloured.
- Minimum size 16 px. Clear space around it: half its height. Never outline it, rotate it, add effects to it, or put it on a busy photo without glass behind it.
- The app icon is the live mark on a basalt tile.

Files: `jot-mark.svg`, `jot-mark-light.svg`, `jot-mark-live.svg`, `jot-wordmark.svg`, `jot-lockup.svg`, `jot-lockup-light.svg`, `jot-app-icon.svg` in the asset group **Logo** (and `design/brand/` in the repo).

## Colour

**Ember.** Two themes, same roles. Light is porcelain and basalt with an ember accent; dark is the same idea at night. Every text pair below passes WCAG AA (4.5:1) in both themes, including text on glass over a white backdrop, its worst case. `python design/build.py --check` proves it.

| Role | Use |
| --- | --- |
| `bed` | The ground: window and phone background |
| `surface`, `surface-sunk` | Solid panes: list strips, cards, dialogs; recessed sidebar and inputs |
| `ink`, `ink-muted` | Text. Muted for timestamps, app names, helper copy |
| `ink-faint` | Non-text only (idle icons, unchecked controls). 3:1, never body text |
| `rule`, `fold` | Hairlines. Rule between rows; fold between days and sections |
| `accent` | Ember, as a fill: the primary button, selection bar, focus ring. **Text on it is `ink`, never white** |
| `accent-ink` | Ember as text: links, inline actions, progress, selected labels |
| `accent-wash` | Selected row, active nav item. Text on it stays `ink` |
| `glass`, `glass-solid`, `glass-edge` | Smoked glass for everything floating over other apps; its opaque fallback; its 1px light edge |
| `on-glass`, `on-glass-muted` | Text and the resting mark on glass |
| `neon-1` to `neon-4` | Ember, amber, rose, lilac. **Only** the voice ribbon and the live mark. Never text, never a button, never a background |
| `ok`, `warn`, `danger` (+ `-glass` variants) | Stamps and messages, always with words. The `-glass` variants are lifted to read on glass |

Rules:
- **One accent in the UI.** Ember is the only accent outside the ribbon. No gradients on buttons, cards or backgrounds.
- **Neon only while you speak.** The ribbon and the live mark are the one place the full spectrum appears, and they only appear while the mic is capturing. A screenshot of the Library contains no neon at all.
- **The glow means live.** The only glow in the system is `shadow-live` on the Android button while the mic is capturing.
- **Errors are not ember.** `danger` is deeper and redder; it always comes with words, and on the pill the mark turns `danger-glass` too.

## Glass

The pill, the Android button and the meeting pill float over apps J.O.T doesn't control, so they are made of the same smoked glass:

- **Tint** `glass`: rgba(20, 16, 22, 0.80), the same in light and dark themes. Dark glass is what lets the neon glow and white text hold over any backdrop.
- **Blur** 28 px with 180% saturation (`glass-blur`). **Edge** `glass-edge`: a 1 px inner hairline and a top highlight. **Shadow** `shadow-glass`, a warm drop shadow.
- **Windows:** an Acrylic brush (`DesktopAcrylicController` / `AcrylicBrush`) with `TintColor` #141016, `TintOpacity` 0.80, `LuminosityOpacity` 0.85. The Library window uses Mica on its title bar and sidebar.
- **Android 12+:** `RenderEffect.createBlurEffect` on the overlay's backdrop where the window allows it, else the solid fallback. Android 11 and earlier, battery saver and "Reduce transparency": `glass-solid` (#2A2530), no blur.
- Glass is never used inside the Library. Panes there are solid `surface`.

## Type

Native faces only: **Segoe UI Variable** on Windows, **Roboto** (system) on Android, SF on Apple platforms later. Numerals that are data (times, durations, sizes, counts) use the platform monospace (Cascadia Mono, Roboto Mono), tabular. Monospace is never used for anything else. The wordmark is drawn, not typed.

| Style | Size / line | Weight | WinUI | Material 3 | Use |
| --- | --- | --- | --- | --- | --- |
| `readout` | 40 / 44 | 600 | Display, set 40/44 | displaySmall | One per screen: words today, download %, meeting clock |
| `title` | 24 / 30 | 600 | Title | headlineSmall | Screen and window titles |
| `subtitle` | 18 / 24 | 600 | Subtitle | titleLarge (18) | Section headings, dialog titles |
| `body` | 15 / 22 | 400 | Body (15) | bodyLarge 16sp | Body and list text |
| `label` | 13 / 18 | 600 | Body semibold | labelLarge | Buttons, nav, chips |
| `caption` | 12 / 16 | 400 | Caption | bodySmall | Helper and privacy notes. Minimum size |
| `pill` | 14 / 20 | 400 | Body | bodyMedium | Words on the glass pill, in `on-glass` |
| `stamp` | 11 / 14 | 700, +0.06em, caps | Caption bold | labelSmall | INSERTED, COPIED, HELD |
| `numeric` | 13 / 18 | 400 mono | Cascadia Mono | Roboto Mono | Data numerals |

## Space, shape, elevation

- **4-point grid:** 4, 8, 12, 16, 24, 32, 48, 64. More space above a heading (32) than below it (12).
- **Radii follow the platform:** WinUI controls 4, overlays 8; Material small 8, medium 12, large 16, extra-large 28. Cards and history strips 12. **Glass is always a capsule:** radius = half its height (22 on Windows, 26 on Android) or a full circle for the button.
- **Elevation is glass's job.** Inside the Library everything is flat: solid panes on the bed with hairlines. Only glass and dialogs cast shadows, tinted warm, never pure black.

## Motion

Motion explains state. The rules, in order:

1. **The pill appears with no animation** (`dur-appear` 0 ms). It is opened from the keyboard dozens of times a day; any entrance would feel like lag. The ribbon is already moving in the first frame.
2. **It leaves fast:** opacity only, 150 ms, `ease-exit`. Exits are always faster than anything that enters.
3. **State changes morph, they don't swap.** Width, content and the ribbon's width transition over 200 ms with `ease-out` (`cubic-bezier(0.23, 1, 0.32, 1)`), retargeting from the current value.
4. **The ribbon is the one constant motion.** It follows the voice; see below.
5. **On release the ribbon flattens** to a line in 300 ms (`dur-collapse`) before Transcribing takes its place, so the end of listening is visible.
6. **Press feedback:** the Android button and pill buttons scale to 0.97 on press (140 ms). The Android pill grows out of the button from scale 0.9, origin at the button (220 ms), never from 0.
7. **Gestures use springs.** Dragging the Android button and releasing it snaps it to the nearest edge with a spring that keeps the fling's velocity (damping ratio 0.85, medium-low stiffness).
8. **Reduced motion** (Windows "Animation effects" off, Android "Remove animations"): the ribbon is drawn once as a still frame at a fixed level and does not move; width changes are instant; the Android pill fades instead of growing. Colour changes stay, because they carry meaning.

### The ribbon

Four strands, one per neon colour, drawn additively (`lighter` / `BlendMode.Plus`) on the glass. For strand *i* (0 to 3), at horizontal position *u* (0 to 1) and time *t* in ms:

```
amp_i  = H × 0.48 × (0.18 + level × 0.82) × (0.6 + 0.4 × sin(t × 0.0011 × (i + 1) + 2i))
y_i(u) = H/2 + amp_i × sin(πu)^2.4 × sin(2πu × (1.3 + 0.4i) + t × 2π/2600 × [1, 1.35, 1.7, 2][i] + 1.9i)
```

- `level` is the mic RMS mapped to 0 to 1 and smoothed with a ~90 ms time constant (`dur-level`). Silence leaves a calm, low ribbon, never a dead flat line, so a quiet speaker still sees they are heard.
- `sin(πu)^2.4` pins both ends to the centre line, so the ribbon reads as one shape that swells in the middle.
- Each strand is stroked at 1.8 px with a 10 px glow in its own colour, and filled to its mirror at 20% opacity.
- With no words the ribbon fills the pill (200 px wide). When partial words arrive it compresses to 88 px (`ribbon-compact`) on the left and the words take the rest.
- Implement with Win2D (`CanvasControl` with `CanvasComposite.Add`) on Windows and a Compose `Canvas` with `BlendMode.Plus` on Android, redrawn per frame only while listening.

Platform mapping:

| Token | WinUI 3 (Composition) | Compose |
| --- | --- | --- |
| `dur-morph` + `ease-out` | `ScalarKeyFrameAnimation`, 200 ms, `CubicBezierEasingFunction(0.23, 1, 0.32, 1)`, started from the current value | `tween(200, easing = CubicBezierEasing(0.23f, 1f, 0.32f, 1f))` via `animate*AsState` |
| `dur-exit` + `ease-exit` | Opacity animation, 150 ms | `fadeOut(tween(150, easing = CubicBezierEasing(0.4f, 0f, 1f, 1f)))` |
| `dur-press` | `Scale` 0.97, 140 ms | `graphicsLayer { scaleX/Y }` driven by `collectIsPressedAsState()` |
| Edge snap | `Vector3NaturalMotionAnimation` (spring) | `spring(dampingRatio = 0.85f, stiffness = Spring.StiffnessMediumLow)` |
| Reduced motion | `UISettings.AnimationsEnabled == false` | `Settings.Global.ANIMATOR_DURATION_SCALE == 0` |

## The pill

The dictation surface. Same anatomy on every platform.

```
 ( [mark]  ≈≈≈ ribbon ≈≈≈   ...newest words      0:24  [Copy] )
     │                                              │      │
     │                                              │      └ action (Copy, Open settings, Download)
     │                                              └ elapsed time after 20 s (numeric)
     └ the mark: neon = mic live · on-glass = working · muted = heard nothing · danger-glass = error · warn-glass = warning
 baseline under Transcribing and Cleaning up: fills ember as progress
```

| State | Trigger | Width | Shows | Leaves |
| --- | --- | --- | --- | --- |
| Listening | Key down / button pressed | 200 | Live mark, ribbon filling the pill | On release |
| Listening, words | Partials arrive | up to 440 | Ribbon compressed to 88; newest words enter right, head-truncated into a fade | On release |
| Long take | After 20 s | 440 | Adds elapsed time (numeric) | On release |
| Transcribing | Release | 200 | Ribbon flattens, mark rests, "Transcribing", baseline to 45% | Next state |
| Cleaning up | Cleanup is on | 210 | "Cleaning up", baseline to 84% | Next state |
| Inserted | Text typed | ≤ 420 | INSERTED stamp + tail of the text | After 1.4 s |
| Inserted, cleanup skipped | Cleanup failed or timed out | 420 | INSERTED + "Cleanup skipped, timed out" in `warn-glass` | After 1.4 s |
| Held for Copy | Field changed, secure or unverifiable | 440 | HELD + text + ember Copy | Stays until Copy, Esc, or a new take |
| Copied | Copy pressed | 240 | COPIED stamp. History is written now | After 1.4 s |
| Heard nothing | Empty transcript | 220 | Muted mark, "Heard nothing". Not an error | After 2.4 s |
| Microphone off | Permission denied | 410 | Danger mark + "Open settings" | 6 s, longer while hovered or focused |
| Model missing | No verified model | 380 | Warn mark + "Download" | 6 s |

A second press during a take cancels it; the new Listening pill replaces the old one in place, and the cancelled take is not stored. Held text stays until Copy, Esc or a new take; held text that was never copied is not stored either, so the pill says "Copy" plainly and waits.

**Placement.** Windows: bottom-centre of the monitor with the focused window, 24 px above the taskbar. Android: grows out of the floating button, to its left.

**Screen readers.** Each state change is announced politely (errors assertively): "Listening", "Transcribing", "Inserted", "Couldn't type here. Text is ready to copy", "Heard nothing", "Microphone is off for J.O.T". The ribbon is decorative and hidden from assistive tech. WinUI: `AutomationProperties.LiveSetting`. Android: an accessibility live region on the overlay. The Android button must be important for accessibility, labelled "J.O.T dictation, hold to talk" (the current prototype hides it from TalkBack; that changes with this system).

## The Android floating button

A 56 dp smoked-glass disc carrying the mark, drawn by the accessibility service only while an editable field has input focus, like a keyboard. Right edge, vertically centred by default; drag to move, it snaps to the nearest edge and remembers. After 3 s untouched it drops to 72% opacity. Press and hold: the mark fills with the neon, an ember ring and a rose glow (`shadow-live`) say the mic is live, and the 52 dp glass pill grows out to the left. It never takes focus, so the keyboard stays up. When the service is off there is no button; J.O.T's own home screen says "Typing is off" and reopens the disclosure.

## The Library

A separate window on Windows (sidebar: History, Dictionary, Snippets, Styles, Meetings, Settings; Mica on the title bar and sidebar) and a Material 3 app on Android (navigation bar with the same five destinations; Styles lives under Settings). Inside, it is calm: solid `surface` panes on the `bed`, hairlines between rows, a fold between days, ember only for the selection and the one primary action.

- **History** opens on a readout ("1,284 words today"), then one strip per take: time, app, text, a duration bar whose length is the take's real speaking time, and the delivery stamp. Selecting a strip expands it in place (240 ms) with Copy and Delete. Empty state: "Nothing yet. Takes appear here after they are typed or copied."
- **Settings** groups every choice with what it sends: cleanup (Off by default; On this PC; Cloud with your key; Self-hosted; Enterprise), the hotkey, the speech model, and destructive actions in `danger` with a confirmation dialog.
- The sidebar footer always says where data lives: "Stored on this PC only".

## Meetings

Started only from the explicit Start meeting control ("Audio is kept only for meetings you start."). The meeting pill is the same glass with a small ribbon, the word Meeting and a running clock, visible for the whole meeting, with Pause and Stop. Paused: the mark rests and the ribbon goes. Stop produces the transcript, then notes. If notes fail, a `danger-wash` banner in the Library says the audio and transcript are kept, with Retry notes. Kept audio is listed with its size and a Delete audio action.

## First launch: the speech model

Windows can't start a take until a model is downloaded and its SHA-256 matches. One window walks it: choose (Small 488 MB recommended, Base 148 MB, Tiny 78 MB), download (readout %, bytes as numerals, resumable), verify, and either Ready or a named failure: "Download stopped" (resumes) or "The file didn't match" (deleted, download again).

## Iconography

UI icons come from the platform's set: **Segoe Fluent Icons** on Windows, **Material Symbols Rounded** (weight 400, 24 dp) on Android, one outline style at 20 to 24 px. The J.O.T mark is not an icon in that set: it is used only where J.O.T itself is meant (the pill, the Android button, the app icon, the Library title bar). The other glyphs drawn in the wireframes are stand-ins for the platform sets; don't ship them.

## Accessibility

WCAG 2.2 AA contrast in both themes and on glass over a white backdrop (checked by the build). Touch targets of at least 48 dp; the Android button is 56 dp, the Android pill 52 dp. Keyboard: every Library control is reachable with Tab, Copy on a held pill is Ctrl+C while the pill is shown, Esc dismisses it. Focus ring: 2 px `accent`, 2 px offset. Colour is never the only signal: states carry words, the mark changes colour, and the ribbon appears or goes. "Reduce transparency" swaps glass for `glass-solid`; reduced motion freezes the ribbon.

## Using the tokens

- **Penpot:** import `design/tokens.json` from the repo (Tokens panel, Import). It is DTCG / Tokens Studio JSON with sets `core`, `light`, `dark` and themes Light and Dark.
- **Compose:** generate a `JotTheme` from the same file: colours into a `lightColorScheme` / `darkColorScheme` (`primary = accent`, `onPrimary = on-accent`, `surface = surface`, `background = bed`, `outline = fold`, `outlineVariant = rule`, `error = danger`) plus a `JotColors` holder for `accent-ink`, the glass set, the four neons, `ok` and `warn`. Never use dynamic colour for the neons or the glass.
- **WinUI:** a `ResourceDictionary` with `ThemeDictionaries` Light and Dark (`JotBed`, `JotSurface`, `JotAccent`, ...), an `AcrylicBrush` resource `JotGlassBrush`, and `CornerRadius` resources per the radius table.
- Change a value only in `design/tokens_src.py`, then rebuild. The contrast check fails the build if a pair drops below AA.

## Wireframes

Eight sheets in the asset group **Wireframes**, all light theme at 1:1 (1 px = 1 epx = 1 dp), synthetic content: Windows pill states, Android button, Android onboarding, Library (Windows History; Windows sections; Android), Meetings, and the first-launch model download.
