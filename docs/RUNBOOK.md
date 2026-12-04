# J.O.T runbook

The first thing that runs is the engine. The Windows and Android shells come after `cargo test` is green. GitHub Actions runs those tests and assembles the Android debug app on every pull request.

## Engine

Install Rust from https://rustup.rs if `cargo` is not on the path. Then, from this repository:

```
cargo test --manifest-path engine/Cargo.toml
```

That test process does not open a window, a microphone, or a network connection. It checks the take lifecycle: cancel, empty audio, snippet short-circuit, history written only after delivery, meeting audio kept only after an explicit start, and notes failing without deleting the recording.

## Windows shell

From this repository:

```
cargo test -p jot-windows
cargo run -p jot-windows
```

The tests use a fixture field and do not open a microphone or a window. Hold F8 in the running shell and release it. A small pill appears as soon as F8 goes down, before any text, and its bars follow the microphone level. The pill does not take focus. While F8 is down, the default microphone is captured as 16 kHz mono and those samples are pushed into the session. Releasing F8 transcribes them on device, drops the audio, and hides the pill when the field receives the text. A field that cannot be verified keeps the text on the pill until Copy. The terminal prints how many samples were captured and the peak level. It does not print the samples.

```
cargo test -p jot-windows -- --ignored
```

That ignored test opens the default microphone for a quarter of a second.

## Android shell

```
cargo test -p jot-android
```

The floating button must refuse to type before the disclosure is accepted. After that, it types a scripted transcript into a fixture field. Turning the service off cancels an open take and shows the disclosure again.

The installable app is `android/`. With the Pixel connected:

```
cd android
gradlew.bat :app:assembleDebug
adb install -r app\build\outputs\apk\debug\app-debug.apk
```

Accept the disclosure, allow the microphone, and turn on the J.O.T accessibility service. The floating button appears when a text field is focused and disappears when that field is left. Hold the button, speak, and release. The transcript is typed into the focused field. Recognition prefers an on-device model when the phone has one installed.

## Speech model

Windows loads `ggml-small.bin` in-process. Set `JOT_SPEECH_MODEL=base` or `JOT_SPEECH_MODEL=tiny` to use a smaller model. Building that shell compiles whisper.cpp, so CMake and a C++ compiler have to be on PATH. The first launch downloads the selected model over HTTPS into `%LOCALAPPDATA%\jot\models\` and keeps the file only when its SHA-256 matches.

- `ggml-small.bin`: `1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b`
- `ggml-base.bin`: `60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe`
- `ggml-tiny.bin`: `be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21`

A mismatch deletes the file and the hotkey does not start a take. Later launches do not use the network for speech. The shell does not run a separate whisper program.

## Cleanup

Cleanup is the second step. With no choice saved, the terminal prints the raw transcript and no text is sent anywhere. A choice is `%LOCALAPPDATA%\jot\cleanup.json`, or the variables `JOT_CLEANUP_MODE`, `JOT_CLEANUP_URL`, `JOT_CLEANUP_MODEL`, `JOT_CLEANUP_PRESET`, and `JOT_CLEANUP_KEY`.

`byok`, `cloud`, and `self-hosted` call an OpenAI-compatible chat endpoint with the transcript only. Cleanup may add punctuation. It is instructed not to change words or invent a list. The call waits up to 30 seconds. If it does not answer, the raw transcript is inserted and the terminal says `cleanup skipped`. Cloud presets are `openai`, `groq`, and `openrouter`. The key is stored in Windows Credential Manager under `jot/cleanup`. `local` and `enterprise` are saved as choices and the take says `cleanup skipped` until those models are wired. Audio is still discarded.

## macOS shell

```
cargo test -p jot-macos
```

The tests use a fixture field. They do not open a menu bar, a hotkey, or a window. Hold the hotkey and the pill is listening before any audio. Release inserts into a ready field. An unverified field keeps the text on the pill until Copy. The menu bar and the on-screen pill are attached on a Mac.

## iOS

No build and no device test in this round. iOS does not get a window drawn over other apps.
