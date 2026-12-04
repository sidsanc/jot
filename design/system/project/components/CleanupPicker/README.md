# CleanupPicker

The cleanup picker is where text can start leaving the device, so each option says exactly what it sends.

- Off is the default and stays first. Options: Off; On this PC; Cloud, with your key; Self-hosted; Enterprise.
- Every description names the payload in bold ("the transcript text") and repeats "Never audio".
- A key field appears only for the cloud option; keys go to the OS secret store (Windows Credential Manager, Android Keystore).
- If cleanup fails or doesn't answer within 30 s, the text is typed as heard and the pill says cleanup was skipped.
