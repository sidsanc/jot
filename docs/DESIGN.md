# Design

How J.O.T looks and moves on Windows and Android. macOS and iOS inherit the same states and rules later.

The full brand book is [design/system/project/README.md](../design/system/project/README.md): principles, voice, colour, type, motion, every pill state, the Android button, the Library, meetings, model download, and accessibility. This page is the map.

## The idea

Speech becomes tape. A take is a strip of tape, the pill is the tape's mouth, and the Library is the tape you kept. Concretely: white strips on a cool grey bed (graphite at night), violet for words being taken down, and one red dot that only ever means the microphone is live.

## Where things live

| Path | What |
| --- | --- |
| `design/tokens_src.py` | The one source for every token. Change values here only. |
| `design/build.py` | Writes both token files and fails if any text pair drops below WCAG AA in either theme. `--check` only checks. |
| `design/tokens.json` | DTCG / Tokens Studio format, sets `core`, `light`, `dark`, themes Light and Dark. Import it into Penpot (Tokens panel, Import). |
| `design/system/project/` | The design system page: README, list-format `tokens.json`, live component previews, cover. |
| `design/wireframes/build.py` | Generates the eight wireframe sheets from the same tokens. |
| `design/wireframes/*.svg` | Windows pill, Android button, Android onboarding, Library (Windows and Android), meetings, model download. |

```
python design/build.py
python design/wireframes/build.py
```

## Rules that matter most

- The pill appears on key-down with no animation. It leaves with a 150 ms fade. State changes morph in 200 ms and retarget from the current value.
- `live` red means the mic is capturing and nothing else. Errors use `danger`, plus words, plus a different dot shape.
- One accent: violet. No gradients or glows.
- Native per platform: Segoe UI Variable, WinUI controls and Segoe Fluent Icons on Windows; Roboto, Material 3 and Material Symbols on Android. Icons drawn in the wireframes and previews are stand-ins.
- There is no logo yet. When one exists, it also replaces the mic glyph on the Android floating button (one ink, legible at 24 dp).
- Every screen that can send data says what leaves and where, at the moment of choice.

## Status

These are design files, not shell code. No WinUI or Compose theme is implemented yet. The brand book has the mapping tables (`JotTheme` colour scheme roles, WinUI `ThemeDictionaries`) for that follow-up.
