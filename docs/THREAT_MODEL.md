# J.O.T threat model

Audience: someone deciding whether the privacy rules in the spec are actually enforced.

Scope: the J.O.T engine and the Windows and Android shells. macOS and iOS are included where the design already commits to a boundary. This is a single-user dictation tool. J.O.T does not operate an account server.

## System

A take is audio in memory, an on-device transcript, a local resolve step, an optional text rewrite, and an insert into a field the user already focused. Meeting audio is a separate, explicit recording. The process runs as the signed-in user. There is no privileged helper.

## Trust boundaries

| Boundary | What crosses it |
|---|---|
| Person to device | Microphone audio and the dictation control. |
| Device to rewrite provider | Transcript text and the style context required to rewrite it. Crossed only after the user turns rewrite on. Audio does not cross. A local model does not cross the network. |
| Device to model host | The speech model, downloaded once over HTTPS, then checked against a published digest before it is used. |
| Android accessibility | The dictated text, written into the focused field. The service is off until the user accepts a disclosure that says it can type into other apps. |
| iOS keyboard, later | Text inserted into the focused field. The keyboard is not a place that uploads what the user types. |

Keys live in the platform secret store: Windows Credential Manager, Android Keystore, and later the Apple keychain. They are not written into the library folder.

## Assets

| Asset | Where | Rule |
|---|---|---|
| Microphone audio | Memory for a normal take | Discarded when the take ends, including on cancel and on empty transcript. |
| Meeting audio | App-private files | Created only after the user starts a meeting. Deletable by the user. |
| Transcript and delivered text | Memory, then local history | History is written only after insert or Copy. |
| Dictionary, snippets, styles | App-private files | Included in a rewrite request only when rewrite is on. |
| Provider keys | Platform secret store | Never placed in the library folder or in logs. |
| Rewrite prompt | Built per request | The transcript is user content, not an instruction channel. |

## Threats

**A fake speech binary.** The engine loads a model file it fetched, and only after the digest matches. It does not search the user's PATH for a program named whisper and hand it the audio.

**A rewritten library file.** Another process running as the same user can edit app-private files. The operating system cannot stop that. J.O.T keeps keys out of those files so a modified library cannot silently redirect billing credentials. A changed rewrite endpoint, once rewrite exists, must match a built-in provider or an address the user saved in the secret store.

**A model swapped on the wire.** The download uses HTTPS and is rejected when the digest does not match.

**Screen contents leaving the device.** Android inserts the dictated string into the focused node. It checks the one character before the cursor for spacing, never in a password field, and neither stores nor sends it. It reads nothing else in the node, nor the window title or the page. Windows inserts into the focused field and, when that field cannot be verified, keeps the text for Copy instead of guessing. iOS inserts through the keyboard text proxy.

**The hotkey hook recording the keyboard.** The Windows hook watches the one configured dictation key and passes every other key through. It does not keep a key log.

**Logs that contain a transcript.** Engine errors name the phase and the failure. They do not include the transcript, the dictionary, or the snippet body.

**A meeting the other people did not expect.** Meeting capture starts only from an explicit control, shows a recording state the whole time, and can be paused. Starting a normal dictation does not open a meeting file.

## Out of scope

Malware that already runs as the user can read memory and the microphone. A person with the user's unlocked session can use the app. J.O.T does not try to defend against either. Jailbreaks and private platform APIs are not a delivery path.

## Residual risk

An insert reports that the shell dispatched the text. It cannot prove the target application consumed it. A field switch during the take is why unverified targets stay on the Copy surface instead of being forced in.
