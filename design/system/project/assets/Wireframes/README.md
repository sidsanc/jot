# Wireframes

Sheets 02, 03 and 06 are superseded by `design/wireframes/android-app/` in the jot repo, and 04, 05 and 08 by `design/wireframes/windows-app/`.

Eight sheets, light theme, 1:1 (1 px = 1 epx on Windows = 1 dp on Android), with synthetic content. They are generated from `design/wireframes/build.py` in the jot repo, using the same token source as this system, so a token change regenerates them.

| Sheet | Shows |
| --- | --- |
| 01-dictation-windows | The Windows pill in every state, on a real-size desktop strip |
| 02-dictation-android | The floating button at rest, idle and live; the touch pill growing out of it |
| 03-android-onboarding | Disclosure, microphone permission, accessibility service, first practice take |
| 04-library-windows-history | Library window: History with the readout, day folds and an expanded strip |
| 05-library-windows-sections | Dictionary, Snippets, Styles and Settings (cleanup, model, hotkey, delete all) |
| 06-library-android | The Library as a Material 3 app with a navigation bar |
| 07-meetings | Starting a meeting, the meeting pill, notes, notes failed, kept audio |
| 08-model-download | First launch: choose, downloading, verify, ready, and both failures |

Icons drawn in the Android sheets are stand-ins; ship Material Symbols Rounded. Text is set in Google Sans: install the two files in `shells/windows-ui/fonts` to see it, or the sheets fall back to Roboto or Segoe UI.
