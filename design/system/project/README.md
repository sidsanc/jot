# J.O.T

J.O.T is push-to-talk dictation. You tap a key (Windows) or the floating button (Android), speak, and tap it again. The words land in the field you were writing in. Speech runs on the device by default. Cleanup is off until you choose it. History is written only after text is delivered.

This system covers the first two shells, **Windows (WinUI 3)** and **Android (Jetpack Compose, Material 3)**. macOS and iOS come later and inherit the same states and rules in SwiftUI.

**The idea: you speak, the glass lights up.** Everything that floats over other apps is smoked glass: the pill, the Android button, the meeting pill. While the mic is live, your voice shows as a neon ribbon inside the glass and the mark lights up. When you stop, the ribbon settles and your words are typed. Everything that is J.O.T's own (the Library, settings, onboarding) is calm and grounded: porcelain by day, basalt at night, one ember accent.

Every token, the mark and every wireframe are built from one source: `design/tokens_src.py` in the jot repository (`python design/build.py`, `python design/brand/build.py`, `python design/wireframes/build.py`).

## Principles

1. **The surface answers on press.** The glass pill is on screen as soon as the key goes down, before any audio arrives, with no entrance animation, and the ribbon is already moving. The user knows they are heard before any text exists.
2. **Small and out of the way.** The pill is a receipt, not a banner: on Windows 96 x 28 px in every state, bottom-centre. It never takes focus, never follows the caret, never covers the insertion point.
3. **Privacy is shown, not claimed.** Wherever data could leave the device, the screen says what leaves and where, at the moment of choice. "Sends the transcript text to the provider you choose. Never audio."
4. **Never lose words.** If text can't be typed, it waits on the pill with Copy. Nothing is stored that wasn't delivered. A cancelled or empty take leaves no trace.
5. **Neon is for the voice.** Glow and colour belong to the moment of speaking. Everything you read or tap stays calm and high-contrast.
6. **Native on each platform.** Same states, same tokens, drawn in each OS's own idiom: Acrylic and Windows window behaviour on Windows; Material 3 on Android. The typeface, Google Sans, is the same on both.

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

**Words we use:** *take* (from one tap to the next), *pill* (the dictation surface), *Library* (the separate window or app), *cleanup* (the optional second step), *insert* or *type* (delivering text), *meeting* (an explicit long recording). Not "AI", "magic", "transcription engine". The product name is always **J.O.T** on screen; `jot` in code.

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
- **Neon only for a take.** The ribbon and the live mark are the one place the full spectrum appears, and they only appear while the mic is capturing. One exception: on the Windows pill and the Android button the same light traces the edge while it transcribes, then fills the glass once when the words land. A screenshot of the Library contains no neon at all.
- **Glow belongs to a take.** It is the light on the edge of the Windows pill and the Android button, from the end of listening until the words land. Nothing else glows.
- **Errors are not ember.** `danger` is deeper and redder; it always comes with words, and on the pill the mark turns `danger-glass` too.

## Glass

The pill, the Android button and the meeting pill float over apps J.O.T doesn't control, so they are made of the same smoked glass:

- **Tint** `glass`: rgba(20, 16, 22, 0.80), the same in light and dark themes. Dark glass is what lets the neon glow and white text hold over any backdrop.
- **Blur** on Windows: 28 px with 180% saturation (`glass-blur`). **Edge** `glass-edge`: a 1 px inner hairline and a top highlight. **Shadow** `shadow-glass`, a warm drop shadow.
- **Windows:** an Acrylic brush (`DesktopAcrylicController` / `AcrylicBrush`) with `TintColor` #141016, `TintOpacity` 0.80, `LuminosityOpacity` 0.85. The Library window uses its own glass, below.
- **Android:** the button and its pills are painted, with no blur on any version: `glass-solid` at 96%, lit from the top, with the light edge. Only the live transcription panel blurs what is behind it, and only where `isCrossWindowBlurEnabled` is true. Some phones never offer it to apps, so the solid form is the main one. `RenderEffect` can't blur another app, only a view's own content.
- **The Windows app window** uses a second glass that follows the theme. On Windows 11 22H2 and later it is Acrylic: the blurred desktop, under a tint that eases from 32% at the top of a pane to 84% behind text, with a light edge and a faint Ember glow between the panes. Elsewhere it is painted: `window-glass` and `window-pane` over the Ember field (`bed` to `field-1` to `field-2`). Smoked glass is never used there. The Android app uses the same painted glass, with no live blur; its sheets, inputs and cards are solid `surface`.

## Type

**Google Sans** on Windows and Android, weights 400 and 600, bundled with the app (SIL Open Font License; the two files and the licence are in `shells/windows-ui/fonts`). Credit it on the Licences page, and never use the name as J.O.T branding. Scripts it lacks fall back to the system face. SF on Apple platforms later. Numerals that are data (times, durations, sizes, counts) use the platform monospace (Cascadia Mono, Roboto Mono), tabular, except in a `readout`. Monospace is never used for anything else. The wordmark is drawn, not typed.

| Style | Size / line | Weight | WinUI | Material 3 | Use |
| --- | --- | --- | --- | --- | --- |
| `readout` | 40 / 44 | 600 | Display, set 40/44 | displaySmall | One per screen: words today, download %, meeting clock |
| `title` | 24 / 30 | 600 | Title | headlineSmall | Screen and window titles |
| `subtitle` | 18 / 24 | 600 | Subtitle | titleLarge (18) | Section headings, dialog titles |
| `body` | 15 / 22 | 400 | Body (15) | bodyLarge 16sp | Body and list text |
| `label` | 13 / 18 | 600 | Body semibold | labelLarge | Buttons, nav, chips |
| `caption` | 12 / 16 | 400 | Caption | bodySmall | Helper and privacy notes. Minimum size |
| `pill` | 14 / 20 | 400 | Body | bodyMedium | Words on the glass pill, in `on-glass` |
| `stamp` | 11 / 14 | 700, +0.06em, caps | Caption bold | labelSmall | Not used on the pill or the Android button. History says Typed and Copied in `label` |
| `numeric` | 13 / 18 | 400 mono | Cascadia Mono | Roboto Mono | Data numerals |

## Space, shape, elevation

- **4-point grid:** 4, 8, 12, 16, 24, 32, 48, 64. More space above a heading (32) than below it (12).
- **Radii follow the platform:** WinUI controls 4, overlays 8; Material small 8, medium 12, large 16, extra-large 28. Cards and history strips 12. **Glass is always a capsule:** radius = half its height (22 on Windows, 26 on Android) or a full circle for the button.
- **Elevation is glass's job.** Inside the Library everything on a pane is flat, with hairlines. Only glass, dialogs and the main action button cast shadows, tinted warm, never pure black.

## Motion

Motion explains state. The rules, in order:

1. **The pill appears with no animation** (`dur-appear` 0 ms). It is opened from the keyboard dozens of times a day; any entrance would feel like lag. The ribbon is already moving in the first frame.
2. **It leaves fast:** opacity only, 150 ms, `ease-exit`. After a take that worked, the glow takes 380 ms to die down (`dur-glow-fade`). Exits are always faster than anything that enters.
3. **State changes morph, they don't swap.** The Windows pill never changes size; its glyphs ease in over 240 ms. On the wider pills, width, content and the ribbon's width transition over 200 ms with `ease-out` (`cubic-bezier(0.23, 1, 0.32, 1)`), retargeting from the current value.
4. **The ribbon is the one constant motion.** It follows the voice; see below.
5. **When the take ends the ribbon gives way**, so the end of listening is visible. On Windows it dissolves over 320 ms and its light moves to the pill's edge. On Android the wave on the button's edge settles to a true circle over 220 ms, then the light runs round that circle. The mark returns after the glow.
6. **Press feedback:** the Android button and pill buttons scale to 0.97 on press (140 ms). When the Android button needs words, a pill grows out of it from scale 0.9, origin at the button (220 ms), never from 0.
7. **Gestures use springs.** Dragging the Android button and releasing it snaps it to the nearest edge with a spring that keeps the fling's velocity (damping ratio 0.85, medium-low stiffness).
8. **Reduced motion** (Windows "Animation effects" off, Android "Remove animations"): the ribbon is drawn once as a still frame at a fixed level and does not move; glyphs appear fully drawn; width changes are instant; the Android pill fades instead of growing. Colour changes stay, because they carry meaning.

### The ribbon

Four strands, one per neon colour, drawn additively (`lighter` / `BlendMode.Plus`) on the glass. For strand *i* (0 to 3), at horizontal position *u* (0 to 1) and time *t* in ms:

```
amp_i  = H × 0.48 × (0.18 + level × 0.82) × (0.6 + 0.4 × sin(t × 0.0011 × (i + 1) + 2i))
y_i(u) = H/2 + amp_i × sin(πu)^2.4 × sin(2πu × (1.3 + 0.4i) + t × 2π/2600 × [1, 1.35, 1.7, 2][i] + 1.9i)
```

- `level` is the mic RMS mapped to 0 to 1 and smoothed with a ~90 ms time constant (`dur-level`). Silence leaves a calm, low ribbon, never a dead flat line, so a quiet speaker still sees they are heard.
- `sin(πu)^2.4` pins both ends to the centre line, so the ribbon reads as one shape that swells in the middle.
- Each strand is stroked at 1.8 px with a 10 px glow in its own colour, and filled to its mirror at 20% opacity.
- On Windows the ribbon always fills the pill, inset 12 px at each end. On Android the edge of the button is the ribbon: the glass outline itself swings out and in with the voice, with the four strands running on it.
- Drawn with tiny-skia on Windows (`shells/windows/src/pill.rs`, with a thinner stroke and tighter glow for the small size) and a plain view's `Canvas` on Android (`GlassOverlayView.kt`), redrawn per frame only while listening, working or glowing.

Platform mapping:

| Token | WinUI 3 (Composition) | Compose |
| --- | --- | --- |
| `dur-morph` + `ease-out` | `ScalarKeyFrameAnimation`, 200 ms, `CubicBezierEasingFunction(0.23, 1, 0.32, 1)`, started from the current value | `tween(200, easing = CubicBezierEasing(0.23f, 1f, 0.32f, 1f))` via `animate*AsState` |
| `dur-exit` + `ease-exit` | Opacity animation, 150 ms | `fadeOut(tween(150, easing = CubicBezierEasing(0.4f, 0f, 1f, 1f)))` |
| `dur-press` | `Scale` 0.97, 140 ms | `graphicsLayer { scaleX/Y }` driven by `collectIsPressedAsState()` |
| Edge snap | `Vector3NaturalMotionAnimation` (spring) | `spring(dampingRatio = 0.85f, stiffness = Spring.StiffnessMediumLow)` |
| Reduced motion | `UISettings.AnimationsEnabled == false` | `Settings.Global.ANIMATOR_DURATION_SCALE == 0` |

## The pill

The dictation surface. On Windows it is one 96 x 28 capsule with no words, no mark and no buttons. The state is told by motion and one glyph in the centre, and the pill never changes size.

| State | Trigger | Shows | Leaves |
| --- | --- | --- | --- |
| Listening | F8 | The neon ribbon, following the voice | F8 again |
| Transcribing (and cleaning up) | F8 again | One line of neon light tracing the pill's edge, once every 1.5 s, with a tail that fades behind it. The middle is dark | Next state |
| Inserted | Text typed | The whole pill glows in the four neons. No check mark | Glows 0.85 s, then fades |
| Inserted, cleanup skipped | Cleanup failed or timed out | The same glow in `warn-glass` | Glows 1.4 s, then fades |
| Held for Copy | Field changed, secure or unverifiable | Copy icon over a faint ember glow. The whole capsule is the button | Stays until Copy, Esc, or a new take |
| Copied | Pill clicked, or Ctrl+C | The neon glow. History is written now | Glows 0.85 s, then fades |
| Heard nothing | Empty transcript | The line lies flat and dim. Not an error | After 2.4 s |

Only a held pill takes clicks. In every other state clicks fall through to the app underneath.

**Not built yet on Windows:** Microphone off and Model missing. They ask the user to do something, so they need words and an action, on a wider 44 px pill.

**Android** tells the same states on the round button instead of a pill. A 52 dp pill opens beside it only when words are needed: held text, heard nothing, microphone off, no speech model, provider not reached. See below.

On Windows F8 starts a take and F8 again ends it; Esc cancels. A cancelled take is not stored. Held text stays until Copy, Esc or a new take; held text that was never copied is not stored either, so the pill shows the copy icon and waits.

**Placement.** Windows: bottom-centre of the monitor with the focused window, 24 px above the taskbar. Android: beside the floating button, toward the middle of the screen.

**Screen readers.** With no words on the Windows pill, announcements are the only way some people can tell the states apart. They are required and not built yet. Each state change is announced politely (errors assertively): "Listening", "Transcribing", "Inserted", "Couldn't type here. Text is ready to copy", "Heard nothing", "Microphone is off for J.O.T". The ribbon is decorative and hidden from assistive tech. WinUI: `AutomationProperties.LiveSetting`. Android: an accessibility live region on the overlay. The Android button is labelled "J.O.T dictation, tap to talk".

## Live transcription

This describes Windows. Android has the same panel, as wide as the phone less 12 dp a side, under the status bar; see the [Android screens](../../wireframes/android-app/README.md).

Optional, and off by default. While you speak, a floating window above the pill shows the words as they are heard, before cleanup.

- **Glass:** the app window's material turned over. The words sit at the top on a dense tint (95% easing to 86%), which melts into clear blurred glass (10%) and a bright lower edge. It follows the Windows light or dark theme; the pill stays dark. No blur, solid `surface`. High contrast uses the Windows system colours.
- **Size:** 480 px wide, radius 30, one to four lines of 18 px text on a 27 px line. Older lines scroll away.
- **Words** settle as they are confirmed: `ink` once two passes agree, `ink-muted` while they may still change.
- **Status** sits above the words: Listening (with an ember dot), Transcribing, Cleaning up, Typed, Ready to copy, Copied.
- **It never takes focus.** Drag it anywhere; it remembers where it was left.
- **These words are a guide.** When the take ends it is transcribed again from the start, and that result is what gets cleaned up and typed. The live words are never stored.

Sheet: `09-live-transcription`.

## The Android floating button

A 56 dp smoked-glass disc carrying the mark, drawn by the accessibility service only while an editable field has input focus, like a keyboard. Right edge, vertically centred by default; drag to move, it snaps to the nearest edge and remembers. It stays above the keyboard. After 3 s untouched it drops to 72% opacity. Tap to start: the strokes of the mark travel outwards and become the edge, and the edge is the waveform. The middle is empty. Tap again to stop: the wave settles to a circle, one line of light traces it while it works, then the whole disc glows as the words land, amber if cleanup was skipped. There is no tick. It never takes focus, so the keyboard stays up. Every state, size and timing is in the [Android screens README](../../wireframes/android-app/README.md). When the service is off there is no button; J.O.T's own home screen says "Typing is off" and reopens the disclosure.

## The Library

A separate window on Windows (sidebar: History, Dictionary, Snippets, Styles, Meetings, Settings; Acrylic panes) and a Material 3 app on Android (navigation bar with the same five destinations; Styles lives under Settings). Inside, it is calm: painted glass panes over the Ember field, hairlines between rows, a fold between days, ember only for the selection and the one primary action.

- **History** opens on a readout ("1,284 words today"), then one strip per take: time, app, text, a duration bar whose length is the take's real speaking time, and the delivery stamp. Selecting a strip expands it in place (240 ms) with Copy and Delete. Empty state: "Nothing yet. Takes appear here after they are typed or copied."
- **Settings** groups every choice with what it sends: cleanup (Off by default; On this PC; Cloud with your key; Self-hosted; Enterprise), the hotkey, the speech model, and destructive actions in `danger` with a confirmation dialog.
- The sidebar footer always says where data lives: "Stored on this PC only".

## Meetings

Started only from the explicit Start meeting control ("Audio is kept only for meetings you start."). The meeting pill is the same glass with a small ribbon, the word Meeting and a running clock, visible for the whole meeting, with Pause and Stop. Paused: the mark rests and the ribbon goes. Stop produces the transcript, then notes. If notes fail, a `danger-wash` banner in the Library says the audio and transcript are kept, with Retry notes. Kept audio is listed with its size and a Delete audio action.

## First launch: the speech model

A take can't start until a model is downloaded and its SHA-256 matches. One window or page walks it: choose (on Windows Small 488 MB, Base 148 MB or Tiny 78 MB, with Small recommended; on Android Parakeet 465 MB, Orukeet 462 MB, Whisper Small 181 MB or Whisper Base 56 MB, with Parakeet provisionally recommended), download (readout %, bytes as numerals, resumable), verify, and either Ready or a named failure: "Download stopped" (resumes) or "The file didn't match" (deleted, download again).

Android also offers speech from a cloud provider with the user's key, from their own server, or from the phone's speech service. All three can send the recording off the phone, so each says so where it is chosen. This is a proposal until `docs/SPEC.md` and `docs/PRIVACY.md` allow it; see the [Android screens](../../wireframes/android-app/README.md).

## Iconography

UI icons are one outline style at 20 to 24 px: drawn as paths on Windows (`shells/windows-ui/ui/icons.slint`), **Material Symbols Rounded** (weight 400, 24 dp) on Android. The J.O.T mark is not an icon in that set: it is used only where J.O.T itself is meant (the pill, the Android button, the app icon, the Library title bar). In the Android wireframes the other glyphs are stand-ins; don't ship them.

## Accessibility

WCAG 2.2 AA contrast in both themes and on glass over a white backdrop (checked by the build). Touch targets of at least 48 dp; the Android button is 56 dp, the Android pill 52 dp. Keyboard: every Library control is reachable with Tab, Copy on a held pill is Ctrl+C while the pill is shown, Esc dismisses it. Focus ring: 2 px `accent`, 2 px offset. Colour is never the only signal: states carry words, the mark changes colour, and the ribbon appears or goes. "Reduce transparency" swaps glass for `glass-solid`; reduced motion freezes the ribbon.

## Using the tokens

- **Penpot:** import `design/tokens.json` from the repo (Tokens panel, Import). It is DTCG / Tokens Studio JSON with sets `core`, `light`, `dark` and themes Light and Dark.
- **Compose:** generate a `JotTheme` from the same file: colours into a `lightColorScheme` / `darkColorScheme` (`primary = accent`, `onPrimary = on-accent`, `surface = surface`, `background = bed`, `outline = fold`, `outlineVariant = rule`, `error = danger`) plus a `JotColors` holder for `accent-ink`, the glass set, the four neons, `ok` and `warn`. Never use dynamic colour for the neons or the glass.
- **WinUI:** a `ResourceDictionary` with `ThemeDictionaries` Light and Dark (`JotBed`, `JotSurface`, `JotAccent`, ...), an `AcrylicBrush` resource `JotGlassBrush`, and `CornerRadius` resources per the radius table.
- Change a value only in `design/tokens_src.py`, then rebuild. The contrast check fails the build if a pair drops below AA.

## Wireframes

Current screens, light and dark, one SVG each, in the repo: `design/wireframes/windows-app/` and `design/wireframes/android-app/`, each with a README on behaviour.

The asset group **Wireframes** has the older light-theme sheets at 1:1. The Windows pill, live transcription and Meetings sheets still hold. Sheets 02, 03 and 06 (Android button, onboarding, Library) and 04, 05 and 08 (Windows) are superseded.
