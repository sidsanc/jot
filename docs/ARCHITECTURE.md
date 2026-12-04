# J.O.T architecture

Four native interfaces, one engine. The screens stay native so each shell feels at home on its platform. The engine is shared so a take behaves the same way everywhere.

## Engine

The engine is a Rust library, `jot-engine`, with a small C ABI added when the first shell needs it. Shells do not reach past the session.

| Unit | Job |
|---|---|
| Session | Starts, cancels, and finishes a take. Phases are idle, listening, transcribing, resolving, and delivering. |
| Speech | Turns 16 kHz mono audio into partial and final text. A model-backed take cannot start until a model path and digest are present. Windows loads ggml-tiny in-process after the SHA-256 matches, and does not spawn a whisper program. The Android recognizer is one Speech adapter. It reports partials and one final string. It does not own a second take. |
| Resolver | Applies spoken punctuation, then a snippet match, then records the per-app style. |
| Library | Dictionary, snippets, styles, history, and meetings in one private folder per device. |
| Meetings | Keeps audio only after an explicit start. Notes can be retried without a new recording. |
| Rewrite | Off until the user enables it and supplies a key. Receives text, never audio. |

A shell captures audio, paints the listening surface, inserts text, and opens the library window.

## Shells

| Shell | When | Capture | Insert | Surface |
|---|---|---|---|---|
| Windows | First | Global hotkey. WASAPI shared mode, resampled to 16 kHz mono, dropped when the take ends | Focused field | WinUI pill and a library window |
| Android | First | Accessibility button. SpeechRecognizer is the Speech adapter and prefers an on-device model. | Accessibility text entry into the focused field. The field is not read. | Compose disclosure, then the same pill phases as Windows: listening, holding, heard nothing, idle. |
| macOS | After the first two | Hotkey | Focused field | SwiftUI menu-bar app and a floating pill |
| iOS | Last | Keyboard microphone | The keyboard's text field | Pill in the keyboard and in our app. Listening state in the Dynamic Island |

Windows uses WinUI 3 and Segoe UI Variable. Android uses Jetpack Compose and the system typeface. Apple shells use SwiftUI and San Francisco, with AppKit only where a menu-bar panel or a hotkey requires it.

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
    -> optional Rewrite
    -> shell inserts, or holds the text for Copy
    -> Library records history only after insert or Copy
```

A second start cancels the take still in progress. A result that is already waiting for Copy stays available.

On Android, `SpeechRecognizer` is the Speech adapter. It prefers an on-device model and feeds partials plus one final string into the same pill phases the Windows shell uses. The accessibility service only inserts that final string. It does not start its own take.

## Build order

1. Engine, with tests and no window.
2. Windows shell against a fixture text field.
3. Android shell against a fixture text field, disclosure first.
4. On-device speech model wired into Speech.
5. macOS shell.
6. iOS keyboard, parked Picture in Picture, and the in-app meeting pill.
