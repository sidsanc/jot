# Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
"""The one source for J.O.T design tokens.

`python design/build.py` turns this into:
  design/tokens.json                    DTCG / Tokens Studio format (Penpot imports it)
  design/system/project/tokens.json     the list format the design-system page reads
and checks every text pair against WCAG AA in both themes.
"""

# ---- colour: (name, light, dark, usage) -------------------------------------
# Ember: porcelain and basalt, one ember accent, neon only in the voice ribbon and the live mark.
COLORS = [
    ("bed", "#F6F3F1", "#121014",
     "The ground: window and phone background. Porcelain by day, basalt at night. Airy, slightly warm, never cream."),
    ("surface", "#FFFFFF", "#1C181E",
     "Solid surfaces laid on the bed: list strips, cards, dialogs, Library panes."),
    ("surface-sunk", "#EFEAE7", "#17131A",
     "Recessed: the Library sidebar (under Mica on Windows), inputs, the unselected half of a segmented control."),
    ("ink", "#17141A", "#F3EEEA",
     "Primary text and icons on bed and surfaces. A cool basalt, so the warm accent has something to push against."),
    ("ink-muted", "#5D5660", "#ADA4AB",
     "Secondary text: timestamps, app names, helper copy."),
    ("ink-faint", "#8E8690", "#6E6670",
     "Non-text only: idle icons, empty ticks, unchecked controls (3:1 on surface). Never body text."),
    ("rule", "#E4DDD9", "#2B252D",
     "Hairline between rows. Always 1 device pixel."),
    ("fold", "#CFC6C1", "#3B343D",
     "The stronger divider between days in history and between Library sections."),
    ("accent", "#FF4F1F", "#FF6A3D",
     "Ember. Fills only: the primary button, the selection bar, the focus ring, the mark's resting dot. Text on it is ink."),
    ("accent-press", "#FF6A3D", "#FF8A66",
     "Hovered or pressed accent fill: lighter, so dark text gains contrast."),
    ("accent-ink", "#B8330C", "#FF8A66",
     "Ember as text: links, inline actions, progress, selected labels. Darker than accent so it reads at body size."),
    ("accent-wash", "#FFE7DE", "#3A1E17",
     "Selected row, active nav item. Text on it stays ink."),
    ("on-accent", "#17141A", "#17141A",
     "Text and icons on an accent fill. Ember takes dark text, never white."),
    ("glass", "rgba(20, 16, 22, 0.80)", "rgba(20, 16, 22, 0.80)",
     "Smoked glass for everything that floats over other apps: the pill, the Android button, the meeting pill. Always dark, in both themes, so neon glows and white text holds over any backdrop. Windows: Acrylic with this tint. Android: painted with glass-solid, no blur."),
    ("glass-solid", "#2A2530", "#2A2530",
     "Opaque glass: the Android button and its pills at 96%, and the fallback on Windows when transparency is reduced."),
    ("glass-edge", "rgba(255, 255, 255, 0.14)", "rgba(255, 255, 255, 0.14)",
     "1px inner edge and top highlight on glass, the light catching it."),
    ("on-glass", "#F6F1EE", "#F6F1EE",
     "Text and the resting mark on glass."),
    ("on-glass-muted", "#C9BFC3", "#C9BFC3",
     "Secondary text on glass: elapsed time, Transcribing."),
    ("neon-1", "#FF4F1F", "#FF4F1F",
     "Ribbon strand 1, ember. Neon appears only on glass: the voice ribbon and the live mark. Never text, never a button."),
    ("neon-2", "#FFB21E", "#FFB21E",
     "Ribbon strand 2, amber."),
    ("neon-3", "#FF2D7A", "#FF2D7A",
     "Ribbon strand 3, rose."),
    ("neon-4", "#A66BFF", "#A66BFF",
     "Ribbon strand 4, lilac. The live mark's gradient runs neon-1 to neon-4."),
    ("field-1", "#FFCCB5", "#5C2114",
     "Ember field, pale stratum. The field is the ground of the Windows app window, behind its glass. It starts at bed and deepens to field-2 at the lower left."),
    ("field-2", "#FF996E", "#9E3317",
     "Ember field, deepest point. Text never sits on the field itself, only on a glass pane above it."),
    ("window-glass", "rgba(255, 255, 255, 0.70)", "rgba(24, 19, 26, 0.70)",
     "Tint of the app window's painted glass (the sidebar), used where Windows Acrylic isn't available. Thin enough for the field to show through."),
    ("window-pane", "rgba(255, 255, 255, 0.90)", "rgba(24, 19, 26, 0.90)",
     "Tint of the content pane: the same glass, almost opaque, because this is where people read."),
    ("ok", "#1D6E43", "#5CCB8F",
     "INSERTED and COPIED in the Library. Always with words."),
    ("ok-glass", "#7BE0A8", "#7BE0A8",
     "A good result, in words, on a wide glass pill. Not used on the dictation pill or the Android button."),
    ("warn", "#8A5800", "#E9B44C",
     "Cleanup skipped, model warnings. Always with words."),
    ("warn-glass", "#FFC85A", "#FFC85A",
     "The glow of the Windows pill and the Android button when cleanup was skipped; warnings on wider glass pills."),
    ("danger", "#B42318", "#FF7A6E",
     "Errors and destructive actions (delete history, delete audio). Deeper and redder than ember so the two never blur."),
    ("danger-glass", "#FFA096", "#FFA096",
     "Errors on the glass pill: Microphone is off."),
    ("danger-wash", "#FCEDEB", "#3A1A18",
     "Behind an error banner."),
]

# Glass is translucent: contrast is checked on its worst case, the tint over a white backdrop.
GLASS_RGBA = (20, 16, 22, 0.80)

# text pairs that must pass 4.5:1 (fg, bg) and non-text pairs that must pass 3:1
TEXT_PAIRS = [
    ("ink", "surface"), ("ink", "bed"), ("ink", "surface-sunk"), ("ink", "accent-wash"),
    ("ink-muted", "surface"), ("ink-muted", "bed"), ("ink-muted", "surface-sunk"),
    ("accent-ink", "surface"), ("accent-ink", "bed"), ("accent-ink", "surface-sunk"), ("accent-ink", "accent-wash"),
    ("on-accent", "accent"), ("on-accent", "accent-press"),
    ("ok", "surface"), ("warn", "surface"), ("danger", "surface"), ("danger", "danger-wash"), ("ink", "danger-wash"),
    ("on-glass", "glass@white"), ("on-glass-muted", "glass@white"), ("ok-glass", "glass@white"),
    ("warn-glass", "glass@white"), ("danger-glass", "glass@white"),
    ("on-glass", "glass-solid"), ("on-glass-muted", "glass-solid"),
    ("ink", "window-glass@field-2"), ("ink-muted", "window-glass@field-2"), ("accent-ink", "window-glass@field-2"),
    ("ok", "window-glass@field-2"), ("warn", "window-glass@field-2"), ("danger", "window-glass@field-2"),
    ("ink", "window-pane@field-2"), ("ink-muted", "window-pane@field-2"), ("accent-ink", "window-pane@field-2"),
    ("ok", "window-pane@field-2"), ("warn", "window-pane@field-2"), ("danger", "window-pane@field-2"),
]
UI_PAIRS = [
    ("ink-faint", "surface"), ("accent", "glass@white"), ("accent-ink", "rule"),
]

# ---- type ------------------------------------------------------------------
FAMILIES = {
    "sans": '"Google Sans", Roboto, "Segoe UI", system-ui, sans-serif',
    "display": '"Google Sans", Roboto, "Segoe UI", system-ui, sans-serif',
    "mono": '"Cascadia Mono", "Roboto Mono", ui-monospace, Consolas, monospace',
}

# (group, family, name, size, line, weight, tracking, usage, winui, material)
TYPE = [
    ("Readouts", "display", "readout", 40, 44, 600, "-0.02em",
     "One per screen: the take count, the download percent, the meeting clock. Hierarchy by scale, not boxes.",
     "Display 40/52 → set 40/44", "displaySmall 36/44"),
    ("Readouts", "display", "title", 24, 30, 600, "-0.01em",
     "Screen and window titles.", "Title 28/36 → 24/30", "headlineSmall 24/32"),
    ("Readouts", "sans", "subtitle", 18, 24, 600, "0",
     "Section headings inside a screen; dialog titles.", "Subtitle 20/28 → 18/24", "titleLarge 22/28 → 18/24"),
    ("Text", "sans", "body", 15, 22, 400, "0",
     "Body copy and list text. Android sets 16sp.", "Body 14/20 → 15/22", "bodyLarge 16/24"),
    ("Text", "sans", "body-strong", 15, 22, 600, "0",
     "The one emphasised phrase in a paragraph, list primary text.", "BodyStrong 14/20", "titleMedium 16/24"),
    ("Text", "sans", "label", 13, 18, 600, "0",
     "Buttons, nav items, chips.", "Body 14/20 semibold", "labelLarge 14/20"),
    ("Text", "sans", "caption", 12, 16, 400, "0",
     "Helper text, privacy notes under a control. Minimum size anywhere.", "Caption 12/16", "bodySmall 12/16"),
    ("Pill", "sans", "pill", 14, 20, 400, "0",
     "Words on the Android and meeting pills, in on-glass. The Windows pill has none.", "Body 14/20", "bodyMedium 14/20"),
    ("Pill", "sans", "stamp", 11, 14, 700, "0.06em",
     "Legacy stamps on the older sheets: INSERTED, COPIED, HELD. Not used on the pill or the Android button.", "Caption 11 bold caps", "labelSmall 11/16"),
    ("Numerals", "mono", "numeric", 13, 18, 400, "0",
     "Times, durations, counts, sizes in tables: tabular, aligned right.", "Cascadia Mono 13", "Roboto Mono 13sp"),
]

# ---- spacing, radius, sizes ----------------------------------------------------
SPACING = [
    ("space-1", 4, "Icon to label; tight pairs."),
    ("space-2", 8, "Inside chips and stamps; between a control and its caption."),
    ("space-3", 12, "Row padding (vertical) in history; gap between pill parts is 10."),
    ("space-4", 16, "Card and dialog padding; phone screen gutters."),
    ("space-5", 24, "Between groups in a screen; window content padding."),
    ("space-6", 32, "Above a section heading (below it is space-3)."),
    ("space-7", 48, "Between Library sections; onboarding top padding."),
    ("space-8", 64, "Outer margin of large empty states."),
]

RADIUS = [
    ("radius-xs", 4, "WinUI controls: buttons, text boxes (ControlCornerRadius)."),
    ("radius-sm", 8, "WinUI overlays and flyouts; M3 small (chips, snackbars)."),
    ("radius-md", 12, "Cards, history strips, M3 medium."),
    ("radius-lg", 16, "Dialogs, the Library window body on Android, M3 large."),
    ("radius-xl", 28, "M3 extra-large: bottom sheets, the onboarding card."),
    ("radius-pill", 22, "The wide pill: half its 44px height. The Windows dictation pill (28) uses 14, the touch pill (52) uses 26."),
]

SIZE = [
    ("pill-compact-width", "96px", "Windows dictation pill width, in every state."),
    ("pill-compact-height", "28px", "Windows dictation pill height."),
    ("pill-compact-pad", "12px", "Inset of the ribbon from each end of the Windows dictation pill."),
    ("pill-height", "44px", "Wide pill height: meetings, and errors that need words."),
    ("pill-height-touch", "52px", "Height of the pill beside the Android button: the whole pill is one target, clear of 48dp."),
    ("pill-min", "200px", "Narrowest wide pill."),
    ("pill-max", "440px", "Widest pill."),
    ("pill-pad", "14px", "Wide pill horizontal padding."),
    ("pill-gap", "12px", "Gap between mark, ribbon, words and action."),
    ("mark-size", "22px", "The mark at the left of a wide pill."),
    ("ribbon-height", "32px", "Height of the ribbon's drawing box inside the pill."),
    ("ribbon-compact", "88px", "Ribbon width once partial words arrive."),
    ("pill-offset", "24px", "Distance from the pill to the taskbar or keyboard."),
    ("android-button", "56px", "Floating button diameter (touch target 56dp)."),
    ("touch-min", "48px", "Minimum touch target on Android."),
    ("hairline", "1px", "Every rule and fold; the glass edge."),
    ("baseline", "2px", "The progress line under Transcribing and Cleaning up on wider pills."),
    ("live-width", "480px", "Live transcription window width."),
    ("live-radius", "30px", "Live transcription window corner radius."),
    ("glass-blur", "28px", "Backdrop blur radius for glass, with saturation 180%."),
]

DURATION = [
    ("dur-appear", "0ms", "The pill on key-down: no entrance animation. A keyboard action used dozens of times a day must feel instant."),
    ("dur-press", "140ms", "Press feedback: Android button and pill buttons scale to 0.97."),
    ("dur-exit", "150ms", "The pill leaving: opacity only, faster than anything that enters."),
    ("dur-morph", "200ms", "Pill width and content changes between states. A CSS transition (interruptible), never keyframes."),
    ("dur-grow", "220ms", "Android pill growing out of the button, origin at the button."),
    ("dur-settle", "240ms", "Library selection and row expansion."),
    ("dur-level", "90ms", "How fast the ribbon follows the mic level (smoothing time constant). Faster jitters, slower lags the voice."),
    ("dur-ribbon", "2600ms", "One phase cycle of the ribbon's slowest strand; the others run 1.35x, 1.7x and 2x faster so it never visibly loops."),
    ("dur-collapse", "300ms", "Older sheets: the ribbon flattening to a line when the take ends."),
    ("dur-trace", "1500ms", "Windows pill and Android button: one trip of the light round the edge while transcribing and cleaning up."),
    ("dwell-ok", "1400ms", "How long the amber cleanup-skipped glow stays."),
    ("dwell-glow", "850ms", "How long the Windows pill and the Android button glow once the words are typed or copied."),
    ("dur-glow-fade", "380ms", "The glow on the Windows pill or the Android button fading away. Slower than dur-exit, so the light dies down."),
    ("dwell-nothing", "2400ms", "How long Heard nothing stays."),
    ("dwell-error", "6000ms", "How long an error with an action stays; it stays while hovered or focused."),
]

EASING = [
    ("ease-out", "cubic-bezier(0.23, 1, 0.32, 1)", "Default for state changes and arrivals: starts fast, so the pill answers at once."),
    ("ease-in-out", "cubic-bezier(0.77, 0, 0.175, 1)", "Something moving across the screen: the Android button snapping to an edge."),
    ("ease-exit", "cubic-bezier(0.4, 0, 1, 1)", "Leaving only (opacity), always paired with dur-exit. Never for anything entering."),
    ("ease-linear", "linear", "Constant motion: the tape feed and progress fill."),
]

OPACITY = [
    ("idle-button", "0.72", "Android floating button 3 s after the last touch while a field stays focused."),
    ("disabled", "0.38", "Disabled controls (M3)."),
]

SHADOW = [
    ("shadow-glass",
     "0 18px 40px rgba(18, 10, 14, 0.30), inset 0 1px 0 rgba(255, 255, 255, 0.18), inset 0 0 0 1px rgba(255, 255, 255, 0.10)",
     "0 18px 40px rgba(0, 0, 0, 0.55), inset 0 1px 0 rgba(255, 255, 255, 0.16), inset 0 0 0 1px rgba(255, 255, 255, 0.10)",
     "Glass: a warm drop shadow, a top highlight and a hairline edge. The pill, the Android button, the meeting pill."),
    ("shadow-live",
     "0 0 0 2px #FF4F1F, 0 0 24px rgba(255, 45, 122, 0.55)",
     "0 0 0 2px #FF6A3D, 0 0 24px rgba(255, 45, 122, 0.6)",
     "The earlier press-and-hold Android button while the mic was live. Not used in the current design."),
    ("shadow-dialog",
     "0 16px 40px rgba(23, 20, 26, 0.16), 0 2px 6px rgba(23, 20, 26, 0.08)",
     "0 16px 40px rgba(0, 0, 0, 0.6), 0 2px 6px rgba(0, 0, 0, 0.4)",
     "Dialogs and flyouts."),
]

LIGHT = {n: l for n, l, d, u in COLORS}
DARK = {n: d for n, l, d, u in COLORS}
