# Buttons

Buttons follow the platform: WinUI 3 buttons at radius 4 on Windows, Material 3 full-pill buttons on Android.

- One violet (primary) action per view. Secondary is tape with a rule outline; subtle and text buttons use violet text.
- Destructive actions use `danger` and only appear inside a confirmation that names what goes ("This removes 1,284 takes from this PC").
- Press: scale 0.97 over `dur-press`. Focus: 2 px violet ring, 2 px offset. Disabled: `disabled` opacity.
- Labels are verbs, sentence case, no full stops: Download, Copy, Open settings, Retry notes.
