# Android app: screens and behaviour

Eighty files, 77 screens and three reference sheets, each in `light/` and `dark/`, drawn at 1:1 in dp (411 x 891). That is a Samsung SM-S938U at its current display size: 1440 x 3120 px at density 560. Built by `python design/wireframes/android_app.py` from `design/tokens_src.py`. [bubble-demo.html](bubble-demo.html) shows the button moving: open it in a browser and tap. These replace sheets 02, 03 and 06. They are wireframes. What has been built from them is listed at the end.

Text is Google Sans. Install the two files in `shells/windows-ui/fonts` before opening these in Figma, or it substitutes another font. Icons are stand-ins for Material Symbols Rounded. The messaging app, its picture and the keyboard are synthetic.

## Structure

- **Edge to edge.** The Ember field runs under the status bar and the gesture bar. Content sits on one glass pane, 8 dp from the screen edges.
- **Navigation bar:** History, Dictionary, Snippets, Meetings, Settings. 72 dp, glass, with the raised lens from Windows on the active one. Styles, Speech, Cleanup and Privacy open from Settings and keep the bar.
- **Main action** is a 56 dp button at the bottom right of the pane, in thumb reach: Add word, New snippet, New meeting, Add app.
- **Adding, choosing and confirming** use bottom sheets. With the keyboard up, the sheet sits on top of it.
- **Back:** system back closes the keyboard, then a sheet, then an open take, then returns to Settings or History, then leaves. The arrow on a sub-page does the same. In setup it goes one step back.
- **The pane scrolls; the navigation bar doesn't.** The bar hides while the keyboard is up.
- **Landscape and tablets** aren't drawn. Above 600 dp wide, the bar becomes a navigation rail on the left and the pane is at most 640 dp wide.

## Screens

| File | Opens when | Behaviour |
| --- | --- | --- |
| 00-bubble-states, 00-bubble-morph, 00-material | Reference | Every state of the button, the mark turning into the voice, and the glass values |
| 01-setup-welcome | First launch | No permission is asked for yet |
| 02-setup-microphone | Set up J.O.T | Continue opens Android's own question. The microphone isn't open on this page; the button shown is a drawing |
| 03-setup-microphone-off | The answer was no | Opens J.O.T's page in Android settings. Checks again when the app returns |
| 04-setup-model | Microphone allowed | Parakeet is picked when the phone can run it. The button names the size of the picked model |
| 04f-setup-model-less-memory | The same page on a phone with less memory, or whose language Parakeet doesn't know | Whisper Small is picked. On a phone with less memory the two large models can't be |
| 04b-setup-model-downloading | Download | Continue is off until the file is checked. Outside J.O.T, a notification shows the progress and can cancel it |
| 04c-setup-model-stopped | The connection dropped | Resume carries on from the bytes already here |
| 04d-setup-model-mismatch | SHA-256 differs | The file is deleted and never loaded. The received value shown is an example |
| 04e-setup-model-ready | The check passed | Replaces 04b by itself |
| 05-setup-speech-cloud | Use a cloud provider instead | Says what is sent before it asks for a key. Check key moves on only if the key works |
| 06-setup-typing-disclosure | Before the accessibility service, always | Accept and continue is required. Not now goes to History, with Typing is off |
| 07-setup-typing-off | Accepted | Opens Android's accessibility settings. The greyed-out note shows only on Android 13 and later, for a copy that wasn't installed from a store |
| 08-setup-typing-on | The service is on | Replaces 07 by itself |
| 09-setup-try-it | Continue | The field has focus and the real button is live. Takes made here are not written to history |
| 10-history | Default page | Tap a take to open it in place. One is open at a time |
| 11-history-take-open | A take was tapped | Copy, or Delete |
| 12-history-empty, 13-history-no-match | No takes, no results | |
| 14-history-typing-off | The service is off | Turn on typing opens 06. It replaces the word count |
| 15-history-microphone-off | Permission removed | Opens J.O.T's page in Android settings |
| 16-history-model-missing | Speech is on this phone and no model is | Choose a model opens Settings, Speech |
| 17-history-cloud-speech | Cloud speech is on | The chip takes the place of Ready, stays while cloud speech is on, and opens Settings, Speech |
| 20 to 22, dictionary | Dictionary | The menu on a row has Edit and Delete |
| 23 to 25, snippets | Snippets | Save is off while the phrase is empty or already used |
| 30-meetings, 34-meetings-empty | Meetings | Starts only from New meeting |
| 30b-meetings-synced | Sync is on | Each row says where the meeting came from |
| 31b-meeting-notes-in-drive | The notes were saved to Drive | Open in Drive opens the document. Edits made there don't come back |
| 36-meeting-new | New meeting | Asks where the sound comes from. See Meetings and calls |
| 37-meeting-add-recording | A file was picked, or shared to J.O.T | Drive is off here unless it is on in Settings |
| 31-meeting-notes, 33-meeting-notes-failed | A meeting was tapped | If notes fail, the recording and the transcript stay |
| 32-meeting-recording | Record the room | A notification with Pause and Stop stays while it records |
| 35-meeting-over-app | Another app is open while recording | Needs the accessibility service. Without it, only the notification shows |
| 40-settings | Settings | Live transcription is off by default |
| 40b-settings-cloud-speech | Cloud speech is on | Live transcription can't be turned on, and the last line says where recordings go |
| 40c-settings-drive | Sync is on | The last line says there is a copy in Google Drive |
| 41-settings-speech | Settings, Speech | Get, use or delete a model. The one in use can't be deleted |
| 41b to 41e, speech | Cloud, key refused, own server, phone's speech service | The choice before stays in use until the new one passes its check |
| 41f-settings-speech-provider | The provider field was tapped | OpenAI and Groq to begin with |
| 42 to 44, cleanup | Settings, Cleanup | Cleanup turns on only after the key works. The line at the foot of Settings changes: see Where your voice goes |
| 45-settings-styles, 46-settings-style-pick | Settings, Styles | The notice shows only while cleanup is off |
| 47-settings-privacy, 47b-settings-privacy-cloud-speech, 48-settings-delete-history | Settings, Privacy | Every bulk delete asks first and names what goes |
| 49 to 49d, Google Drive | Settings, Google Drive | Not connected, connected, the recovery code (shown once when sync is first turned on, and from its row), and a full Drive |
| 50 to 62, the button | Dictating in another app | See below |
| 63 to 65, live transcription | The setting is on | See below |

## Where your voice goes

Speech runs on this phone, with J.O.T's own models, unless the user chooses something else.

| Choice | What leaves the phone | Live transcription |
| --- | --- | --- |
| **On this phone** (default) | Nothing | Yes |
| Cloud, with your key | The recording of each take, to the provider | No |
| Your own server | The recording of each take, to that address | No |
| Phone's speech service | Perhaps the recording. The phone's maker or Google runs it. J.O.T can ask it to stay offline but can't be sure | No |

**Models:**

| Model | Download | Languages | Licence |
| --- | --- | --- | --- |
| Parakeet TDT 0.6B v3 | 465 MB | 25 European, no Hindi | CC BY 4.0: credit it |
| Orukeet, a tuned Parakeet v3 | 462 MB | The same 25 | CC BY-SA 4.0: credit it; changed versions keep the licence |
| Whisper Small, compressed (q5) | 181 MB | 99 | MIT |
| Whisper Base, compressed (q5) | 56 MB | 99 | MIT |

- **Recommending Parakeet is provisional.** Nothing has been measured on a phone yet. Other people's builds use about 1 to 1.5 GB of memory while it works. Measure the time from the second tap to the words, peak memory and heat, then choose, and set the memory limit for 04f from that.
- Recommend Whisper Small instead when Parakeet doesn't know the phone's language.
- Load a model when a take starts and let it go after a short idle time.
- Parakeet needs a newer engine. The whisper.cpp 1.8.3 inside `whisper-rs-sys` 0.15.0 can't run it; current whisper.cpp can. Download sizes depend on the engine's file format, so check them again then. The SHA-256 values in 04d are examples.

**What the app must say.** "Stored on this phone only" and "isn't sent anywhere" may show only while they are true:

| Speech | Cleanup | Line in Settings | Chip in History |
| --- | --- | --- | --- |
| On this phone | Off | Stored on this phone only | Ready |
| On this phone | OpenAI | Text goes to OpenAI | Ready |
| OpenAI | Off | Recordings go to OpenAI | Audio goes to OpenAI |
| OpenAI | OpenAI | Recordings and text go to OpenAI | Audio goes to OpenAI |
| Own server | Off | Recordings go to speech.example.com | Audio goes to your server |
| Phone's service | Off | The phone's speech service hears your takes | Uses the phone's service |

The Speech and Network parts of the Privacy page change the same way (47 and 47b).

**If the provider can't be reached** (62c), the recording stays in memory and a pill offers to send it again. It is dropped when the pill is swiped away, when another take starts, or after 60 s. J.O.T doesn't switch to the model on the phone by itself.

**Meetings** always use a model on this phone, whatever is chosen here, because a meeting holds other people's voices. Someone who set up with a cloud provider needs to download a model before their first meeting; that prompt isn't drawn.

## Meetings and calls

| Where the sound is | What J.O.T does |
| --- | --- |
| People in the room | Records with this phone's microphone |
| A call on a computer, in any app: Meet, Zoom, Teams | J.O.T on Windows would record it there, the microphone and the computer's sound together. The notes reach the phone through sync. Not built |
| A call that was already recorded | The file is added or shared to J.O.T, then turned into text on this phone |
| A call on this phone | Not offered. Android keeps call audio from ordinary apps, and Google Play forbids using an accessibility service to record calls. J.O.T needs that service for typing, so it must not try |

Some phone apps can record calls themselves, depending on the phone and the country. The law on telling the other person also depends on the place.

## Google Drive

Optional and off. It uses the user's own Drive. J.O.T has no account and no server. The two parts are separate, because they can't make the same promise:

| Part | Where | Who can read it |
| --- | --- | --- |
| **Sync:** history, dictionary, snippets, styles, and meeting transcripts and notes | Drive's hidden app folder (`drive.appdata`) | Only the user's devices. Encrypted before upload |
| **Meeting notes**, as Google Docs | A normal folder, J.O.T meetings (`drive.file`) | The user, anyone they share with, and Google |
| **Meeting audio**, off even when notes are on | The same folder | The same |

- Dictation recordings and API keys never go to Drive.
- Never say "Google can't read it" about notes or audio. They are ordinary files so that they can be opened and shared.
- A new device joins by scanning a code on one that is already in. The recovery code is for when every device is lost. Without either, the synced data can't be opened.
- Removing the app from Drive deletes the hidden folder, so Drive is a copy, never the only place.
- Deleting a take, or all history, deletes it from Drive and the other devices too. While sync is on, 48 must say so.
- Disconnect asks whether to delete the synced copy. That sheet isn't drawn.

**Still to change in the docs when this is built:** `docs/SPEC.md` lists cloud sync as outside v1, and `docs/PRIVACY.md` doesn't mention Drive.

### Sentences changed for cloud speech

Cloud speech and a speech server contradicted what the project promised. The wording was approved and changed on 16 December 2026. This branch must not merge before the app offers these choices.

| File | Sentence before | Why |
| --- | --- | --- |
| `docs/PRIVACY.md` | "A normal take's audio stays in memory and is discarded when the take ends. It is not uploaded and it is not written to a recording." | "It is not uploaded" would be true only for speech on the device |
| `docs/PRIVACY.md` | "The first speech model is downloaded once. After that, transcription works without the network." | Not with cloud speech or a server, and then there may be no model |
| `docs/PRIVACY.md` | "It does not send the audio." (about cleanup) | Still true of cleanup, but the page must say that cloud speech does |
| `docs/SPEC.md`, One take, step 3 | "On stop, the engine asks for the final transcript and drops the audio, unless a meeting is in progress." | It must say where the audio may go first, and that it waits in memory if the provider can't be reached |
| `docs/SPEC.md`, Errors | "Speech model missing: a take cannot start. The first launch shows download progress." | Only when speech is on the device. A refused key and an unreachable provider need lines of their own |
| `docs/ARCHITECTURE.md`, shell table, the Speech row and the paragraph on Android | "SpeechRecognizer is the Speech adapter and prefers an on-device model." | J.O.T's own models take its place. This changes even without cloud speech |

## The button

A 56 dp disc, drawn by the accessibility service only while a text field has focus. **Tap to start, tap again to stop.** Dragging only moves it. It never takes focus, so the keyboard stays up, and its touch target is a steady circle of at least 56 dp, whatever the edge is doing. The state is told by light and shape.

| State | Shows | Leaves |
| --- | --- | --- |
| Resting | Smoked glass and the mark | |
| Idle | The same at 72% opacity | 3 s after the last touch; any touch brings it back at once |
| Listening | The mark has become the edge. The edge is the waveform, and the middle is empty dark glass | Second tap, or 30 s without a word |
| Working (transcribing, cleaning up) | The wave settles to a true circle, then one line of light runs round it, 1.5 s a lap, with a fading tail. The middle stays empty | Next state |
| Typed, copied | The whole disc glows in the four neons. No tick | Glows 0.85 s, then fades in 0.38 s while the mark returns |
| Typed, cleanup skipped | The same glow in amber | Glows 1.4 s, then fades in 0.38 s |
| Held for copy | The disc rests. A 300 x 52 dp pill opens beside it with the words and Copy | Copy, a new take, or swiping the pill away |
| Heard nothing | The mark is back, dim, inside a still grey edge. A small pill says so | 2.4 s |
| Microphone off | The mark turns `danger-glass`. The pill opens settings | 6 s |
| Speech failed | The disc rests. The pill says why: the language isn't on the phone, no connection, or it didn't work. Not drawn | 6 s |
| No speech model | The disc rests. The pill opens Settings, Speech | 6 s |
| Provider not reached | The disc rests. The pill sends the recording again | 60 s, a new take, or swiping the pill away |

- **Pills** open only when words are needed. They grow out of the disc from scale 0.9 in 220 ms, toward the middle of the screen, so on the left edge they open to the right. The whole pill is one target; the ember shape on it only shows where to look.
- **Position:** 12 dp from the edge, halfway down the screen at first. On release it springs to the nearest side (damping 0.85, medium-low stiffness, keeping the fling's speed) and remembers side and height for each orientation. The whole disc stays above the keyboard; if the keyboard rises over it, it moves up and goes back when the keyboard closes.
- **A tap while it works** cancels that take and starts a new one. The cancelled take is not stored.
- **The window** is 80 dp square: 12 dp of room on each side for peaks and glow. In 64 s of simulated speech nothing reached further than 38.5 dp from the centre, and there are 40. A window takes every touch inside it, so either count that margin as part of the button or limit the region that takes touches. `AccessibilityService` has a call for that on newer Android versions; it hasn't been tried.
- **Copied:** Android 13 and later add their own preview of the copied text. Screen 60 shows one.

### What changed from the button that is built now

| Built now | Here | Why |
| --- | --- | --- |
| Three strands a little inside a disc that stays round; amber is missing | The outline of the disc is the waveform, and four strands run on it | The whole button moves with the voice, the way music visuals do |
| The mark gives way to the strands | The strokes of the mark travel out and become the edge | One thing turns into another, so it is clear what the tap did |
| After the second tap it still shows Listening until the text arrives | The line of light on the edge | The user can tell that the microphone has closed |
| Nothing visible happens when the words land | The neon glow, or amber when cleanup was skipped | Same answer as Windows. No green, no INSERTED stamp |
| Heard nothing dims the mark; microphone off is a system toast | A short pill beside the disc | The message appears where the user is looking |
| Copy is a 28 dp chip that fires when the finger goes down | The whole 52 dp pill, when the finger lifts | Easier to hit, and can be cancelled by sliding off |
| Glass is an 80% tint with no blur, so text behind shows through | `glass-solid` at 96%, with a lit top, a light edge and a small shadow | Looks like glass with nothing to blur, and words on it are always readable |
| 24 dp from the edge; jumps there on release; can sit on the keyboard | 12 dp; springs; stays above the keyboard | Covers less of the app and feels attached to the finger |

Kept as it is: the tap, the drag with its 12 dp threshold, the empty middle while listening, the 56 dp size, the dimming, and showing only while a field has focus.

### The edge: formulas for the Kotlin

The demo uses exactly these. The wireframes use the same wave with a fixed sample of speech. Lengths are dp, times ms, angles radians, clockwise from the right. `R` = 28.

**Level.** `level` runs from 0 to 1. Each frame: `level += (heard - level) * (1 - exp(-dt / T))`, with `T` = 45 going up and 160 coming down. Every 18 ms, push `level` into a list of 24. How microphone loudness maps to `heard` needs tuning on a phone.

**Sound travels round the edge.** It enters at the top and runs down both sides, reaching the foot 360 ms later, so the two halves always meet. `v(a)` is the level from `360 * (angle between a and the top) / π` ms ago, read from the list with linear interpolation.

**The edge.**

```
c(a)    = Σ share * sin(n * a + phase)
d(a)    = 6.5 * tanh(1.4 * v * c) + (1 - v) * (0.5 * sin(2π * t / 3400) + 0.6 * c)
edge(a) = R + k * d(a)
```

| n | share | phase at the start | speed, rad per ms |
| --- | --- | --- | --- |
| 2 | 0.24 | 0 | 0.0009 |
| 3 | 0.34 | 1.7 | -0.0014 |
| 5 | 0.28 | 4.1 | 0.0023 |
| 7 | 0.14 | 2.6 | -0.0031 |

Each frame: `phase += speed * dt * (0.5 + 1.5 * level)`. Every `n` is a whole number, so there is no seam. The first part of `d` is the voice, and `tanh` keeps it under 6.5 dp. The second is the slow breathing in silence.

**Four strands.** Strand 0 is the edge itself. The other three braid round it at `edge(a) + k * (0.25 + 1.35 * v) * sin(m * a + q)`, where `q += speed * dt` each frame:

| Strand | m | q at the start | speed, rad per ms |
| --- | --- | --- | --- |
| 1 | 4 | 0.4 | 0.0012 |
| 2 | 6 | 2.2 | -0.0017 |
| 3 | 3 | 5.0 | 0.0010 |

**Drawing one frame.**

1. 120 points a strand, joined by quadratic curves through their mid-points. Four `Path`s, reset and reused.
2. Fill strand 0 with the glass: `glass-solid` at 96%, then its light-to-dark gradient. The glass follows the voice; the shadow under it stays round.
3. Glow: stroke strand 0 four times, 9, 7, 5 and 3.4 dp wide, at 5%, 7%, 9% and 14%. No blur and no `BlurMaskFilter`.
4. Stroke strands 3, 2, 1, 0 at 1.7 dp. Each has one linear gradient across the disc, amber, ember, rose, lilac, at 45, 135, 225 and 315 degrees for strands 0 to 3, so no colour can hide the others. Make the four gradients once.

That is four paths, two fills and eight strokes, with normal blending.

**Mark to edge, 360 ms.** The wave is there from the first frame: `k` goes from 0 to 1 in 80 ms and the neon fades in over 140 ms. Meanwhile each stroke of the mark stretches onto its part of the edge. Point `u` of a stroke moves from its place in the mark to `edge(a)`, where `a` runs along this arc:

| Stroke | Arc, degrees | Colour on arrival | Starts after |
| --- | --- | --- | --- |
| J, the cradle | -60 to 80 | ember | 0 ms |
| O, the head | 130 to 300 | lilac | 30 ms |
| T, the foot | 80 to 130 | rose | 60 ms |
| T, the stem | 105, so it shrinks to a point | rose | 60 ms |

Each takes 300 ms, eased by `e = 1 - (1 - x)³`. Its width goes from 2.9 to 1.7 dp, and it fades out over the last fifth of its time, when it already lies on the edge. 41 points a stroke are enough.

**Edge to mark.** On the second tap `k` goes to 0 in 220 ms, which leaves a true circle of radius `R`. The light runs on that circle until the words land. The glow then shows for 850 ms (1,400 in amber), and while it fades over 380 ms the strokes run the same way back. Every value moves on from where it is, so a tap at any moment turns it round without a jump.

## Live transcription

Optional, and off by default. It works only with a model on this phone, because a provider or server may not return words while you speak. With any other choice the switch can't be turned on and says why. While you speak, the words appear in a panel 12 dp from the sides, under the status bar, or above the keyboard if the field is in the top half of the screen. It can be dragged, never takes focus, and holds up to four lines of 18 sp text.

It is the Windows panel: words at the top on a dense tint, a clear lower part and a bright lower edge. It follows the light or dark theme. The button stays dark. Words are `ink` once they have settled and `ink-muted` while they may still change. They are a guide: the finished text is what gets typed, and the live words are never stored.

## Glass, and what replaces blur

Nothing in J.O.T needs blur to look right. Only one surface uses it.

| Surface | Form | Blur |
| --- | --- | --- |
| Content pane, navigation bar, lens | Painted: a 90%, 70% or 50% tint over the Ember field. The field and glass are drawn once for each size and theme, kept as one picture, and reused | None |
| Button, its pills, the meeting pill | Painted: `glass-solid` at 96%, white 10% at the top, black 34% at the bottom, light edge | None |
| Live transcription, with blur | Tint 95% at the top, 86% under the last line, 10% at the foot | 28 dp, only where the phone supports it |
| Live transcription, main form | Solid behind the words, 88% at the foot. This is what screens 63 to 65 show | None |
| Sheets, text fields, cards, menus | Solid `surface` | None |

**The painted glass is the main form.** Blurring another app needs Android 12 or later and a phone whose maker has enabled it. Ask `WindowManager.isCrossWindowBlurEnabled` and listen for changes, because battery saver and a system setting can also stop it.

On the phone these frames were measured from, nobody has turned blur off: the setting that disables it isn't set, and battery saver is off. The system still reports `mBlurEnabled=false`, because this Samsung build doesn't enable Android's cross-window blur for apps. So J.O.T there always shows the painted form. `RenderEffect` can't replace it: it blurs a view's own content, not what is behind the window. Whether an accessibility overlay can use window blur on a phone that has it hasn't been tried.

## Keeping it light

Rules for the build, not measurements. Nothing has been measured yet.

- A speech model takes memory. When to load it and when to let it go needs measuring on a phone.
- The button redraws only while it listens, works or glows. At rest, idle and held, it draws nothing.
- Reuse the paths and paints. The current view makes new ones in every frame.
- Draw the shadow, the resting disc and the glow once, as pictures. While it listens, only the glass path and the strands are drawn again.
- One overlay window at a time for the button and its pill, and one more only while live transcription is on.
- Lists are lazy. No live blur inside the app, and no shader anywhere.
- The overlay stays a plain view. It must not load the app's Compose screens.

## Motion

- The button answers on the finger going down: scale 0.97, 140 ms. Listening starts on the same frame as the tap.
- Mark to edge: 360 ms, from wherever it is, so a quick second tap turns it round. Wave to circle: 220 ms.
- Lens between destinations, and a take opening: 240 ms. Sheets: the Material 3 default.
- **Remove animations** on: the mark cross-fades to a still, slightly uneven edge, the working light becomes a full ring in `on-glass` at 70%, the glow appears and goes without fading, the pill appears in place and the button jumps to its edge.

## Accessibility

| Element | TalkBack says |
| --- | --- |
| Button, resting | J.O.T dictation, tap to talk |
| Button, listening | Stop dictation |
| Working | Transcribing, then Cleaning up |
| Typed, copied | Typed. Copied |
| Cleanup skipped | Typed. Cleanup was skipped |
| Held | Couldn't type here. Text is ready to copy. The words, then Copy |
| Heard nothing | Heard nothing |
| Microphone off | Microphone is off for J.O.T. Open settings |
| No speech model | No speech model yet. Download one |
| Provider not reached | Couldn't reach OpenAI. Send it again |

- State changes are announced politely, errors at once. The moving edge is decorative. Nothing in the middle says stop, so the label has to. The glow has no words on screen, so these announcements are required.
- Custom actions for people who can't drag or swipe: Move to left edge, Move to right edge, Move up, Move down, and Discard on held text.
- Every target is at least 48 dp, including buttons drawn 40 dp high and icons drawn 20 dp.
- Text is in sp and wraps. At 200% font size, rows grow, the two buttons in a sheet stack, and the navigation labels stay at 12 sp up to 130% and then show only for the active item. The pill grows to two lines of words and 88 dp.
- The lowest measured text contrast on these screens is 5.00:1 in light and 5.17:1 in dark, including the pills and both live transcription forms over plain white and plain black.

## What the shell or engine doesn't provide yet

**Fix before these screens make promises:**

- **Speech isn't J.O.T's own yet.** The app uses the phone's recogniser and asks it to prefer offline, which doesn't guarantee it. "Your voice isn't sent anywhere" becomes true only when the models run inside J.O.T.

**Built:** the bubble's edge, mark, spring and place above the keyboard; its working, typed, held, copied, heard-nothing and microphone-off states; typing at the cursor. Android 12 and earlier paste instead, which hasn't been tested on a device.

Also built: setup, History, Dictionary, Snippets, Meetings, Settings, Privacy, Licences and the navigation bar, in `android/app/src/main/java/com/sidsanc/jot/ui`. They differ from the wireframes in these ways for now:

- **Setup has three steps, not four.** There is no speech model to choose yet, so 04 and 05 are left out, and 01 says that the phone's speech service listens.
- **History shows sample takes** in debug builds, marked Sample data where Ready will go. Other builds show it empty. Takes come through the `Takes` interface in `Takes.kt`, which is where the engine joins.
- **Continue stays active on 03.** The question may only have been dismissed, and Android decides whether to ask again.
- **A take spans pauses.** On Android 13 and later it asks for a segmented session, where the service hands over the words at each pause and goes on listening. If the service stops anyway, or on an older Android, J.O.T opens it again. A word can be lost at that join, and some phones play a sound. It goes when J.O.T's own models hold the microphone.
- **Dictionary and Snippets aren't used by dictation yet.** They start with samples in debug builds and empty in others, and are kept in memory only. They come through the `Books` interface in `Books.kt`, where the engine joins.
- **Settings lists Cleanup, Styles, Live transcription and Google Drive as Not built yet.** Speech opens the phone's own voice settings, and Privacy describes the phone's speech service, not J.O.T's models.
- **Appearance** covers the app's pages. The floating button looks the same in light and dark.
- **Meetings shows sample meetings** in debug builds and none in others, through the `Meetings` interface in `Meetings.kt`. The list, notes, transcript, Retry notes, renaming and deleting work on them. New meeting lists where the sound can come from, and each way says it isn't built. 32, 35 and 37 wait for a recorder, because a page that looks like it records must record. Save to Drive waits for Drive.
- **The engine's `Meeting` has less than the page shows.** It needs a name, a start time, a length and a time for each line of the transcript.
- **Privacy says that J.O.T doesn't save recordings.** That has to change when meetings can be recorded.
- **Speech in Settings** opens the page that the phone's speech service declares for itself. Google's two services don't let other apps open theirs, so there it is the service's app info. When a language isn't downloaded, the pill opens Google's own download dialog instead. That page isn't documented, so without it the pill opens the speech settings.

**Not built:**

- The cleanup-skipped state; pills for no model and an unreachable provider; live transcription.
- Running the speech models on Android; downloading them, with resume, a notification and the SHA-256 check; changing and deleting them.
- Speech from a cloud provider or a server. OpenAI and Groq first.
- The app runs its own take. It isn't connected to the Rust engine, so there is no history, dictionary, snippet, style, cleanup or meeting on Android.
- The model download, cloud speech and cleanup need the `INTERNET` permission, which the app doesn't ask for today. Keys need Android Keystore.
- Google Drive: signing in, encryption, sync, recovery, and writing notes as documents. Adding a recording to turn into a meeting.
- Meetings need their own recording, a foreground service for the microphone and a notification.
- Everything listed under "What the engine doesn't provide yet" in the [Windows README](../windows-app/README.md).

Until those exist, build the screens against sample data behind one interface.
