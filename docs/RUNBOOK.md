# J.O.T runbook

The first thing that runs is the engine. The Windows and Android shells come after `cargo test` is green.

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

The tests use a fixture field and do not open a microphone. Hold F8 in the running shell and release it. While F8 is down, the default microphone is captured as 16 kHz mono and those samples are pushed into the session. Releasing F8 transcribes them on device and then drops the audio. The focused field receives that transcript. A field that cannot be verified keeps the text for copy. The terminal prints how many samples were captured and the peak level. It does not print the samples or the transcript.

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

Windows loads `ggml-tiny.bin` in-process. Building that shell compiles whisper.cpp, so CMake and a C++ compiler have to be on PATH. The first launch downloads the model over HTTPS into `%LOCALAPPDATA%\jot\models\` and keeps the file only when its SHA-256 is `be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21`. A mismatch deletes the file and the hotkey does not start a take. Later launches do not use the network. The shell does not run a separate whisper program.

## macOS and iOS

No build and no device test in this round. iOS does not get a window drawn over other apps.
