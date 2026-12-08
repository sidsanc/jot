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
| `design/wireframes/build.py` | Generates the eight wireframe sheets from the same tokens. |
| `design/wireframes/*.svg` | Windows pill, Android button, Android onboarding, Library (Windows and Android), meetings, model download. |

```
python design/build.py
python design/brand/build.py
python design/wireframes/build.py
```

## Rules that matter most

- The pill appears on key-down with no animation. It leaves with a 150 ms fade. 
- The Windows pill is one 96 x 28 capsule in every state and carries no words: the ribbon, a travelling light, a check, a copy icon or a flat line.
- Neon (ember, amber, rose, lilac) appears only in the voice ribbon and the live mark while the mic is capturing, and in the light that travels along the line while the Windows pill transcribes. Never on text, buttons or backgrounds.
- One UI accent: ember. Errors use `danger`, always with words.
- Glass is a dark tint at 80% with a 28 px blur (Acrylic on Windows, RenderEffect on Android 12+), and `glass-solid` where blur isn't available or transparency is reduced.
- Native per platform: Segoe UI Variable, WinUI controls and Segoe Fluent Icons on Windows; Roboto, Material 3 and Material Symbols on Android. Other glyphs drawn in the wireframes and previews are stand-ins.
- The mark is a microphone made of the letters: O head, J cradle, T stand. It sits on the Android button and the meeting pill, not on the Windows pill; one ink at rest, the neon gradient while live. Minimum 16 px.
- Every screen that can send data says what leaves and where, at the moment of choice.

## Status

The Windows pill is drawn in `shells/windows/src/pill.rs`. Its screen-reader announcements and its microphone-off and model-missing states are not built yet. No WinUI or Compose theme is implemented yet. The brand book has the mapping tables (`JotTheme` colour scheme roles, WinUI `ThemeDictionaries`) for that follow-up.
