# J.O.T product spec

First shipping shells: Windows and Android, on one shared engine. macOS is next. iOS is last.

## Person using it

On Windows they hold a hotkey, speak, and release. A small pill shows listening immediately and the waveform moves with the voice. The text is inserted into the focused field.

On Android they tap a floating button over the app they are writing in. An accessibility disclosure is shown before that service can be turned on. The service types the dictated text into the focused field. It checks the one character before the cursor, to decide whether a space is needed. It does not store or send that character, and it reads nothing else in the field, on the screen, or in the conversation.

On macOS, later, the same hotkey and a floating pill.

On iOS, last, they stay in the app they are writing in. They tap the microphone on the J.O.T keyboard, speak, and the text appears in that field. A waveform sits in the keyboard strip. A Picture in Picture session is parked off-screen during setup so the microphone can stay available. The user does not drag that window. If the keyboard cannot record, the keyboard offers one labeled detour: record in the J.O.T app, then return. Inside the J.O.T app, meetings use a floating pill. The Dynamic Island only shows that the microphone is on.

## One take

1. The shell starts a session. The listening surface appears before any text exists.
2. The shell streams 16 kHz mono audio. Partials update the surface. A second start cancels the take in progress.
3. On stop, the engine asks for the final transcript and drops the audio, unless a meeting is in progress. Speech runs on the device unless the user has chosen a cloud provider with their own key, their own server, or the phone's speech service. Only then may the audio leave the device. The engine never changes that choice by itself.
4. Spoken punctuation is applied. If the whole utterance matches a snippet, that expansion is the result and style and cleanup are skipped. Otherwise the per-app style is recorded. Cleanup is the second step. It receives the transcript text, never the audio. The user chooses where it runs: a local model, a cloud preset with their own key, a self-hosted OpenAI-compatible endpoint, or an enterprise account. Until that choice is made, or if cleanup fails or times out, the resolved transcript is what gets inserted.
5. The shell inserts the result. History records the take only after the insert succeeds. If the field changed, is secure, or cannot be verified, the text stays on the surface with Copy. History waits for that copy.
6. Cancel drops the take. Nothing is inserted and nothing is stored.

## Meetings

The user starts a meeting from an explicit control and sees a recording state the whole time. Pause is allowed. Stop produces the transcript first, then the notes. If notes fail, the audio and the transcript stay, and the user can retry the notes without recording again.

## Library

On each device, in an app-private folder:

- dictionary
- snippets
- per-app style
- history
- meetings, with audio kept apart from notes

The user can delete any of these.

## Errors

- Microphone denied: the surface says so and links to the system setting. Nothing is recorded.
- Empty transcript: nothing is inserted and nothing is stored.
- Speech model missing, when speech runs on the device: a take cannot start. The first launch shows download progress.
- Speech provider refuses the key, or cannot be reached: the surface says which. The take does not move to another provider or model.
- Insert failed: text stays available to copy.
- Android service off: the button opens the disclosure again.
- Cleanup failed, timed out, or not available for the chosen mode: the resolved transcript is inserted, and the surface says cleanup was skipped.
- A new take cancels the one still in progress. The cancelled take is not stored.

## First build

The engine is tested without a window. Then a Windows shell and an Android shell are tested against a fixture text field. macOS and iOS are not part of that test round.

## Out of the first build

Accounts, cloud sync, analytics, a shared widget toolkit, and an iOS overlay drawn on top of other apps.
