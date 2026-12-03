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

The tests use a fixture field and do not open a microphone. Hold F8 in the running shell and release it. While F8 is down, the default microphone is captured as 16 kHz mono and those samples are pushed into the session. Releasing F8 drops them. The focused field still receives a stand-in sentence until an on-device model is connected. A field that cannot be verified keeps the text for copy. The terminal prints how many samples were captured and the peak level. It does not print the samples.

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

Not wired yet. Until it is, the engine accepts text from a test double. A production take must refuse to start when the model file is missing or its digest does not match.

## macOS and iOS

No build and no device test in this round. iOS does not get a window drawn over other apps.
