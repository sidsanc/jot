# J.O.T privacy

J.O.T is a dictation tool on the device you are using. There is no account.

- A normal take's audio stays in memory and is discarded when the take ends. It is not uploaded and it is not written to a recording.
- Meeting audio is kept on the device only after you start a meeting. You can delete it. Failed notes do not delete the audio or the transcript.
- The first speech model is downloaded once. After that, transcription works without the network.
- Rewrite is off. Turning it on sends the transcript text, and the style context needed to rewrite it, to the provider you chose, with a key you supplied. It does not send the audio.
- History, the dictionary, snippets, and styles stay in the app's private folder. History is written only after the text is inserted or you copy it. You can delete them.
- Android's accessibility service is off until you accept a disclosure. It types the dictated text into the focused field. It does not read that field or the screen.
- The Windows hotkey watches the dictation key only.
- v1 has no analytics, no crash reporter, and no leaderboard.

Keys are stored in the operating system's secret store, not in the library folder.
