# J.O.T

J.O.T is a push-to-talk dictation product. You hold a control, speak, and the text lands in the field you were writing in. Speech runs on the device. Rewrite is off until you turn it on. History is stored on that device, and only after the text is actually delivered.

The on-screen name is **J.O.T**. Code, packages, and folders use `jot`.

## What this repository is

The code here is written for J.O.T. The product follows the same kind of layout as other push-to-talk dictation apps: a listening pill, a library window, on-device speech, and an optional rewrite. Those screens and the pipeline are implemented in this code.

These are the product rules:

- Audio from a normal take stays in memory and is discarded when the take ends.
- Meeting audio is kept only after the user starts a meeting.
- A cloud rewrite receives text, never audio, and only after the user turns rewrite on and supplies a key.
- History is written only after a successful insert or an explicit copy.
- A cancelled or empty take is not inserted and not stored.

## Layout

| Path | Purpose |
|---|---|
| `docs/SPEC.md` | Product contract for the first two shells |
| `docs/ARCHITECTURE.md` | Engine, shells, and data flow |
| `docs/THREAT_MODEL.md` | What J.O.T defends against |
| `docs/PRIVACY.md` | What stays on the device |
| `docs/RUNBOOK.md` | How to build and test the engine |
| `docs/DESIGN.md` | Design system: tokens, the pill, the Android button, wireframes |
| `design/` | Token source, Penpot tokens, wireframe sheets |
| `engine/` | Shared session engine. Windows and Android shells call it |

Windows and Android are the first shells. macOS follows them. iOS is last: a keyboard the user dictates from, with an off-screen session so recording does not bounce into this app.

## License

Copyright (C) 2026 Siddhant Sancheti (https://github.com/sidsanc).

J.O.T's own code is licensed under the GNU AGPL-3.0, or any later version. The full text is `LICENSE`. The copyright notice is `NOTICE`. A library or model we add later keeps the license that came with it.
