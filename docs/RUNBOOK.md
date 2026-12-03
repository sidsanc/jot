# J.O.T runbook

The first thing that runs is the engine. The Windows and Android shells come after `cargo test` is green.

## Engine

Install Rust from https://rustup.rs if `cargo` is not on the path. Then, from this repository:

```
cargo test --manifest-path engine/Cargo.toml
```

That test process does not open a window, a microphone, or a network connection. It checks the take lifecycle: cancel, empty audio, snippet short-circuit, history written only after delivery, meeting audio kept only after an explicit start, and notes failing without deleting the recording.

## Windows shell

Not built yet. When it is, the check is a fixture text field: hotkey down, a scripted transcript, release, text in the field. A field that changes during the take must leave the text on the pill for copy.

## Android shell

Not built yet. When it is, the service must refuse to enable before the disclosure is accepted. After that, the floating button must type a scripted transcript into a fixture field.

## Speech model

Not wired yet. Until it is, the engine accepts text from a test double. A production take must refuse to start when the model file is missing or its digest does not match.

## macOS and iOS

No build and no device test in this round. iOS does not get a window drawn over other apps.
