# Design

How J.O.T looks and moves on Windows and Android. macOS and iOS inherit the same states and rules later.

The full brand book is [design/system/project/README.md](../design/system/project/README.md): principles, voice, colour, type, motion, every pill state, the Android button, the Library, meetings, model download, and accessibility. This page is the map.

## The idea

You speak, the glass lights up. Everything that floats over other apps (the pill, the Android button, the meeting pill) is smoked glass. While the mic is live, your voice shows as a neon ribbon inside it. Everything that is J.O.T's own (Library, settings, onboarding) is calm: porcelain by day, basalt at night, one ember accent (#FF4F1F, text on it is ink, never white).

## Where things live

| Path | What |
| --- | --- |
| `design/tokens_src.py` | The one source for every token. Change values here only. |
| `design/build.py` | Writes both token files and fails if any text pair drops below WCAG AA in either theme. `--check` only checks. |
| `design/tokens.json` | DTCG / Tokens Studio format, sets `core`, `light`, `dark`, themes Light and Dark. Import it into Penpot (Tokens panel, Import). |
| `design/system/project/` | The design system page: README, list-format `tokens.json`, live component previews, cover. |
| `design/brand/build.py` | Draws the mark, wordmark, lockups and app icon (`design/brand/*.svg`) from one stroke spec. |
| `design/wireframes/build.py` | Generates the nine wireframe sheets from the same tokens. |
| `design/wireframes/windows_app.py` | Generates `windows-app/`: every screen of the Windows app window, light and dark. Behaviour is in [its README](../design/wireframes/windows-app/README.md). Sheets 04, 05 and 08 are superseded by it. |
| `design/wireframes/android_app.py` | Generates `android-app/`: every Android screen and every state of the floating button, light and dark. Behaviour is in [its README](../design/wireframes/android-app/README.md). Sheets 02, 03 and 06 are superseded by it. |
| `design/wireframes/*.svg` | Windows pill, live transcription, Android button, Android onboarding, Library (Windows and Android), meetings, model download. |

```
python design/build.py
python design/brand/build.py
python design/wireframes/build.py
python design/wireframes/windows_app.py
python design/wireframes/android_app.py
```

## Rules that matter most

- The pill appears on F8 with no animation. It leaves with a 150 ms fade, or 380 ms after a glow.
- The Windows pill is one 96 x 28 capsule in every state and carries no words: the ribbon, a light tracing its edge, a glow over the whole pill, a copy icon or a flat line. There is no check mark.
- The Android button is one 56 dp disc in every state. Tap to start, tap again to stop. It uses the same light as the Windows pill: its edge becomes the waveform while you speak, then a line traces the same edge, then the whole disc glows, amber when cleanup was skipped. The middle is empty while it listens: no stop square. [bubble-demo.html](../design/wireframes/android-app/bubble-demo.html) shows it moving. A pill with words opens beside it only when the user has to read or do something.
- Neon (ember, amber, rose, lilac) appears only in the voice ribbon and the live mark while the mic is capturing, and in the light on the Windows pill and the Android button until the words land. Never on text, buttons or backgrounds.
- One UI accent: ember. Errors use `danger`, always with words.
- Glass over other apps is a dark tint at 80% with a 28 px blur on Windows (Acrylic), and `glass-solid` where blur isn't available or transparency is reduced. On Android the button and its pills are painted, with no blur. Only live transcription blurs, and only on phones that give apps window blur.
- The Windows app window is built in Slint with its CPU renderer, to keep memory low. Its sidebar and content pane are tinted Windows Acrylic (32% at the top, 84% behind text), or painted glass over the Ember field where Acrylic is missing; dialogs, menus and inputs are solid.
- Google Sans everywhere, bundled, in weights 400 and 600. Data numerals use Cascadia Mono on Windows and Roboto Mono on Android. Android uses Material 3 and Material Symbols.
- Live transcription is optional and off by default. Its window follows the light or dark theme: words at the top on dense glass, clear glass below them.
- The mark is a microphone made of the letters: O head, J cradle, T stand. It sits on the Android button and the meeting pill, not on the Windows pill; one ink at rest, the neon gradient while a meeting records. On the Android button it opens into the voice. Minimum 16 px.
- Every screen that can send data says what leaves and where, at the moment of choice.

## Status

The Windows pill is drawn in `shells/windows/src/pill.rs`. Its screen-reader announcements and its microphone-off and model-missing states are not built yet. The live transcription window is in `shells/windows/src/live_window.rs`. The Windows app window is built in `shells/windows-ui` on sample data; it is not joined to the engine or the pill yet, and has no switch for live transcription. On Android the floating button works (`GlassOverlayView.kt`) but in an earlier look; the Android README lists what changes. The app's own screens are wireframes only. They show J.O.T's own speech models, where the app uses the phone's recogniser today, and offer cloud speech, which `docs/SPEC.md` and `docs/PRIVACY.md` don't allow yet. No Compose theme is implemented yet; the brand book has its mapping table.
