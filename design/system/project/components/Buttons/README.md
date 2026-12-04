# Buttons

Buttons follow the platform: WinUI 3 buttons at radius 4 on Windows, Material 3 full-pill buttons on Android.

- **One ember (primary) action per view.** Its text is `on-accent` (ink), never white. Secondary buttons are `surface` with a rule outline. Subtle and text buttons use `accent-ink` text.
- **On glass:** buttons are transparent with a `glass-edge` outline and `on-glass` text. The one primary action is ember.
- **Destructive actions** use `danger` and only appear inside a confirmation that names what goes ("This removes 1,284 takes from this PC").
- **Interaction:** press scales to 0.97 over `dur-press`. Focus is a 2 px ember ring with a 2 px offset. Disabled uses `disabled` opacity.
- **Labels** are verbs, sentence case, no full stops: Download, Copy, Open settings, Retry notes.
