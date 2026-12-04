# ModelDownload

The first-launch window on Windows: choose a speech model, download it, verify its SHA-256, then try a take.

- Choose: Small (488 MB, recommended), Base (148 MB), Tiny (78 MB). Sizes in mono.
- Downloading: one `readout` percent, a 4 px violet bar, bytes as numerals. It resumes after a drop; closing the window doesn't stop it.
- Verify: says what is being compared and why. Failure states are named: "Download stopped" (Resume) and "The file didn't match" (deleted; Download again).
- No take can start until a verified model is in place; the pill says "No speech model yet" with Download.
