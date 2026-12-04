# MeetingPill

The meeting pill is visible for the whole of a meeting the user started, and only then.

- **Recording:** a glass capsule with the live (neon) mark, a small 56 px ribbon, "Meeting", a mono clock, Pause, and Stop (ember, `on-accent` text).
- **Paused:** the mark rests in `on-glass-muted`, the ribbon goes, and the mic is closed. Resume and Stop remain.
- **Stop** turns it into "Writing notes" with an ember baseline. Then it leaves, and the meeting opens in the Library.
- A notes failure shows as a `danger-wash` banner in the Library, not on the pill. It says the audio and transcript are kept, and offers Retry notes.
- Start comes only from the explicit Start meeting control. Dictation never becomes a meeting.
