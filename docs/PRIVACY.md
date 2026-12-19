# J.O.T privacy

J.O.T is a dictation tool on the device you are using. There is no account.

- Your audio stays on the device unless you choose a speech option that runs somewhere else: a cloud provider with your own key, your own server, or the phone's speech service. J.O.T never switches to one of these by itself.
- If you choose a cloud provider or your own server, the audio of each take goes straight to the address you saved. What happens to it there is up to that provider. The phone's speech service may also send audio to the company that makes it.
- A normal take's audio is held in memory and discarded when the take ends. It is not written to a recording.
- Meeting audio is kept on the device only after you start a meeting. You can delete it. Failed notes do not delete the audio or the transcript.
- A speech model on the device is downloaded once. After that, transcription works without the network. Cloud speech needs the network, and so does a server you reach over it.
- Cleanup is the second step. Until you choose a model, the resolved transcript is inserted and nothing is sent. A local cleanup model stays on the device. A cloud preset, a self-hosted endpoint, enterprise, or bring-your-own-key sends the transcript text to the address you saved, with a key you supplied. Cleanup never sends the audio. The key is stored in the operating system's secret store.
- History, the dictionary, snippets, and styles stay in the app's private folder. History is written only after the text is inserted or you copy it. You can delete them.
- Android's accessibility service is off until you accept a disclosure. It types the dictated text into the focused field. To get the spacing right, it checks the one character before your cursor. That character is not saved or sent anywhere, and it is never checked in a password field. J.O.T reads nothing else in the field or on the screen.
- The Windows hotkey watches the dictation key only.
- v1 has no analytics, no crash reporter, and no leaderboard.

Keys are stored in the operating system's secret store, not in the library folder.
