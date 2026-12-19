# J.O.T architecture

Four native interfaces, one engine. The screens stay native so each shell feels at home on its platform. The engine is shared so a take behaves the same way everywhere.

## Engine

The engine is a Rust library, `jot-engine`, with a small C ABI added when the first shell needs it. Shells do not reach past the session.

| Unit | Job |
|---|---|
| Session | Starts, cancels, and finishes a take. Phases are idle, listening, transcribing, resolving, and delivering. |
| Speech | Turns 16 kHz mono audio into partial and final text. A model-backed take cannot start until a model path and digest are present. Windows loads ggml-small in-process after the SHA-256 matches. ggml-base and ggml-tiny stay selectable. Quiet gaps are shortened before the model runs, and a short product-word prompt biases names such as iOS, WinUI, and Picture in Picture. Cleanup fixes punctuation only and does not replace words. It does not spawn a whisper program. Planned: a cloud provider with the user's own key, or the user's own server, as further Speech adapters. They send audio only after that choice is saved. The Android recognizer is one Speech adapter. It reports partials and one final string. It does not own a second take. |
| Resolver | Applies spoken punctuation, then a snippet match, then records the per-app style. |
| Library | Dictionary, snippets, styles, history, and meetings in one private folder per device. |
| Meetings | Keeps audio only after an explicit start. Notes can be retried without a new recording. |
| Cleanup | The second step of every take. The user chooses local, a cloud preset, self-hosted, enterprise, or bring-your-own-key. Receives text, never audio. Cleanup never sends audio, wherever speech runs. A cloud, self-hosted, or enterprise choice sends the transcript text only after that choice is saved. |

A shell captures audio, paints the listening surface, inserts text, and opens the library window.

## Shells

| Shell | When | Capture | Insert | Surface |
|---|---|---|---|---|
| Windows | First | Global hotkey. WASAPI shared mode, resampled to 16 kHz mono, dropped when the take ends | Focused field | WinUI pill and a library window |
| Android | First | Accessibility button. SpeechRecognizer is the Speech adapter and prefers an on-device model. | Accessibility text entry into the focused field. Only the one character before the cursor is checked, for spacing. | Compose disclosure, then the same pill phases as Windows: listening, holding, heard nothing, idle. |
| macOS | After the first two | Hotkey. The take is `shells/macos`, the same session as Windows. The menu bar and the on-screen pill attach on a Mac | Focused field | Menu-bar app and a floating pill |
| iOS | Last | Keyboard microphone | The keyboard's text field | Pill in the keyboard and in our app. Listening state in the Dynamic Island |

Windows uses Slint with its CPU renderer for the app window and Win32 for the pill. Android uses Jetpack Compose. Both use Google Sans. Apple shells use SwiftUI and San Francisco, with AppKit only where a menu-bar panel or a hotkey requires it.

The listening surface responds on press. The waveform follows the latest microphone level. Motion starts from the current on-screen value so a second press interrupts it. The dictation surface stays small. Settings, history, and meetings live in a separate window.

## Data flow

```
shell start
    -> Session (listening surface is already visible)
    -> audio frames
    -> Speech partials
    -> shell stop
    -> Speech final text
    -> drop audio, unless a meeting is recording
    -> Resolver
    -> Cleanup, or the resolved transcript when cleanup is skipped
    -> shell inserts, or holds the text for Copy
    -> Library records history only after insert or Copy
```

A second start cancels the take still in progress. A result that is already waiting for Copy stays available.

On Android, `SpeechRecognizer` is the Speech adapter. It prefers an on-device model but does not guarantee one, so audio may reach the phone's speech service. J.O.T's own on-device models are planned as the default, with the phone's service kept as a choice. It feeds partials plus one final string into the same pill phases the Windows shell uses. The accessibility service only inserts that final string. It does not start its own take.

## Build order

1. Engine, with tests and no window.
2. Windows shell against a fixture text field.
3. Android shell against a fixture text field, disclosure first.
4. On-device speech model wired into Speech.
5. macOS shell.
6. iOS keyboard, parked Picture in Picture, and the in-app meeting pill.
