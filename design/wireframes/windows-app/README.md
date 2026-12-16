# Windows app window: screens and behaviour

Thirty-two screens, each in `light/` and `dark/`, drawn at 1:1 (1120 x 720). Built by `python design/wireframes/windows_app.py` from `design/tokens_src.py`. These replace sheets 04, 05 and 08. The F8 pill and the live transcription window stay outside this window; see sheets 01 and 09.

Text is Google Sans. Install the two files in `shells/windows-ui/fonts` before opening these in Figma, or it substitutes another font.

## Structure

- **Window:** 1120 x 720 by default, 880 x 600 at the smallest. No system title bar; the top 44 px drags the window. Minimise, maximise and close keep their Windows behaviour, including Snap.
- **Sidebar:** 212 px of glass with History, Dictionary, Snippets, Styles, Meetings and Settings. Below 960 px wide it shrinks to icons with tooltips.
- **Status, bottom of the sidebar:** whether dictation can start right now, and where text goes. It reads "Stored on this PC only" until cloud cleanup is on, then names the provider.
- **Content pane:** glass, dark or light enough behind text to read over any desktop. It scrolls; the sidebar doesn't.
- **Close** hides the window. J.O.T stays in the tray. Quit is in the tray menu.

## Screens

| File | Opens when | Behaviour |
| --- | --- | --- |
| 00-material | Reference | Glass layers and values |
| 01-setup-welcome | First launch | Nothing is downloaded and no microphone is opened yet |
| 02-setup-microphone | Set up J.O.T | The microphone is open while this page is showing, for the level test. Audio is not kept |
| 03-setup-microphone-off | Windows blocks access | Opens the Windows microphone privacy page. Checks again when the window regains focus |
| 04-setup-model | After the microphone | Skipped if a checked model is already there |
| 05-setup-model-downloading | Download | When the bytes are in, the heading becomes "Checking the file" |
| 06-setup-model-stopped | Connection lost | Resume continues from the bytes already kept |
| 07-setup-model-mismatch | SHA-256 differs | The file is already deleted |
| 08-setup-try-it | Model ready | Takes made here are not written to history |
| 10-history | Default page | Click or arrow keys select a take. Enter copies, Delete deletes. Selected rows open in place |
| 11-history-empty, 12-history-no-match | No takes, no results | |
| 13-history-microphone-off, 14-history-model-missing | Dictation can't start | The banner replaces the word count |
| 20-dictionary, 21-dictionary-empty | Dictionary | Enter adds. Edit and Delete show on hover and keyboard focus |
| 22-snippets, 23-snippet-new | Snippets | Save is off while the phrase is empty or already used |
| 24-styles | Styles | The notice shows only while cleanup is off |
| 30 to 33, meetings | Meetings | Starts only from Start meeting. If notes fail, the recording and transcript stay |
| 40-settings-dictation, 41-settings-key | Settings | F8 is the default key. A key another app holds can't be saved |
| 42 to 44, cleanup | Settings, Cleanup | Cleanup turns on only after the key works. A refused key leaves it off |
| 45-settings-speech-model | Settings, Speech model | The current model stays in use until the new one passes its check |
| 46-settings-privacy, 47-settings-delete-history | Settings, Privacy | Every delete asks first and names what goes |
| 50-tray | Tray icon | A native Windows menu. Double-click opens the window |

## Glass

On Windows 11 22H2 and later, Windows blurs the desktop behind the window (Acrylic) and J.O.T tints it:

- **Panes:** the tint is 32% opaque at the top and eases to 84% by 72 px down, so colour shows at the top and text has a steady ground. A light line runs along the edge.
- **Between the panes:** a thin Ember glow, 30% opaque at the top and 55% at the bottom.

Earlier versions get painted glass: the Ember field with a tint over it. These SVGs show the painted glass, because an SVG can't show a live desktop. `00-material` has the values for both. Neither uses refraction or a shader.

Text sits only on a pane's flat area. Dialogs, menus and inputs are solid. The neon colours still appear only in the pill.

The glass is off, with solid panes, when Windows transparency effects are off, in battery saver, or when Acrylic blur is off in Settings. High contrast uses the Windows system colours. With animation effects off, the lens jumps instead of sliding.

## Renderer

Slint's CPU renderer (`renderer-software`), chosen on 15 December 2026 to keep memory low. No wgpu, OpenGL or Skia.

In a nearly empty Slint 1.19.1 test window at 1120 x 720 and 100% scaling, with no speech model loaded, the CPU renderer used 28 MB (working set). wgpu used 106 MB on DirectX 12 and 180 MB on Vulkan. Measure the real window the same way, and treat a jump as a bug.

## What the engine doesn't provide yet

- The library lives in memory only; nothing is saved to disk.
- A history entry has no time, app, duration or word count, and can't be deleted on its own.
- Dictionary words, snippets and styles can't be listed, edited or removed as these screens need.
- Meeting has no title, time or duration, and there is no list.
- The Windows shell has no meeting recording, microphone choice, key choice or download progress.

Until those exist, build the screens against sample data behind one interface.

## Licence

Google Sans is used under the SIL Open Font License 1.1 and credited on the Licences page.

Slint is used under GPL-3.0, which can be combined with J.O.T's AGPL-3.0-or-later code. Keep its notice on the Licences page.
