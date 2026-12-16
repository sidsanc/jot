# Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
"""Draw every screen of the J.O.T Windows app window, one SVG per screen, light and dark.

    python design/wireframes/windows_app.py

Each file is the window itself at 1:1 (1120 x 720), with no captions, so it can be placed in
Figma or measured directly. What each screen does is in windows-app/README.md.
An SVG cannot show a live desktop, so the glass is drawn as the painted fallback. The app uses
Windows Acrylic where it can; see 00-material and the README. Sample content is synthetic.
"""
import sys
from pathlib import Path
from xml.sax.saxutils import escape

sys.path.insert(0, str(Path(__file__).parent))
import build as B  # noqa: E402
from tokens_src import DARK, LIGHT  # noqa: E402

OUT = Path(__file__).parent / "windows-app"
W, H = 1120, 720
SIDE = (12, 44, 212, H - 56)
PANE = (236, 44, W - 248, H - 56)
X, R = PANE[0] + 36, PANE[0] + PANE[2] - 36

B.ICONS.update({
    "down": '<path d="M6 9l6 6 6-6"/>',
    "key": '<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7 10h.01M11 10h.01M15 10h.01M8 14h8"/>',
    "close": '<path d="M6 6l12 12M18 6L6 18"/>',
    "warn": '<path d="M12 4l9 16H3zM12 10v4M12 17h.01"/>',
    "edit": '<path d="M4 20l1-4L16 5l3 3L8 19z"/>',
})


def tw(s, size, weight=400):
    """Estimated width of a string in Google Sans."""
    em = sum(0.24 if c in "il.,:;|!'’ " else 0.33 if c in "jftr()-“”" else 0.86 if c in "mwMW%" else
             0.64 if c.isupper() else 0.535 for c in s)
    return em * size * (1.05 if weight >= 600 else 1)


class Screen(B.Sheet):
    def __init__(self):
        self.w, self.h, self.parts, self.defs, self.n = W, H, [], [], 0

    @property
    def c(self):
        return B.C

    def uid(self, p):
        self.n += 1
        return f"{p}{self.n}"

    # ---- material ----------------------------------------------------------
    def field(self):
        """The Ember field: bed, deepening in warm strata toward the lower left."""
        dark = self.c is DARK
        f1, f2, bed = self.c["field-1"], self.c["field-2"], self.c["bed"]
        a, b = self.uid("fa"), self.uid("fb")
        self.defs.append(f'<linearGradient id="{a}" x1="0.6" y1="0" x2="0.4" y2="1"><stop offset="0.25" stop-color="{f1}" stop-opacity="0"/>'
                         f'<stop offset="1" stop-color="{f1}" stop-opacity="0.9"/></linearGradient>'
                         f'<radialGradient id="{b}" cx="0.12" cy="0.94" r="0.62"><stop offset="0" stop-color="{f2}" stop-opacity="0.95"/>'
                         f'<stop offset="1" stop-color="{f2}" stop-opacity="0"/></radialGradient>')
        out = [f'<rect width="{W}" height="{H}" fill="{bed}"/><rect width="{W}" height="{H}" fill="url(#{a})"/>']
        for i in range(5):
            y = 250 + i * 104
            out.append(f'<path d="M0 {y} C200 {y - 78} 380 {y + 52} 620 {y - 8} S980 {y - 66} {W} {y - 12} V{y + 20} '
                       f'C960 {y - 34} 840 {y - 4} 620 {y + 22} S200 {y - 46} 0 {y + 34}Z" fill="{f2}" '
                       f'fill-opacity="{(0.10 if dark else 0.16) + i * 0.045:.3f}"/>')
        out.append(f'<rect width="{W}" height="{H}" fill="url(#{b})"/>')
        return "".join(out)

    def glass(self, x, y, w, h, r, role="window-glass", bevel=14, tint=None):
        """A pane: the field showing through a tint, a thinner tint at the rim, and an edge light."""
        dark = self.c is DARK
        rgba = self.c[role][5:-1].split(",")
        col, al = f"rgb({','.join(v.strip() for v in rgba[:3])})", tint if tint is not None else float(rgba[3])
        o, i, e = self.uid("go"), self.uid("gi"), self.uid("ge")
        self.defs.append(f'<clipPath id="{o}"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/></clipPath>'
                         f'<clipPath id="{i}"><rect x="{x + bevel}" y="{y + bevel}" width="{w - 2 * bevel}" height="{h - 2 * bevel}" rx="{max(r - bevel, 12)}"/></clipPath>'
                         f'<linearGradient id="{e}" x1="0" y1="0" x2="0.7" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="{0.42 if dark else 1}"/>'
                         f'<stop offset="0.45" stop-color="#FFFFFF" stop-opacity="{0.08 if dark else 0.45}"/>'
                         f'<stop offset="1" stop-color="#FFFFFF" stop-opacity="{0.22 if dark else 0.85}"/></linearGradient>')
        self.rect(x - 1, y + 3, w + 2, h + 2, "#5A1E0A" if not dark else "#000000", r + 1, extra=f'fill-opacity="{0.10 if not dark else 0.34}"')
        self.add(f'<g clip-path="url(#{o})">{self.field()}'
                 f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{col}" fill-opacity="{al * (0.94 if role == "window-pane" else 0.72):.2f}"/></g>')
        self.add(f'<g clip-path="url(#{i})">{self.field()}<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{col}" fill-opacity="{al}"/></g>')
        self.rect(x + 0.75, y + 0.75, w - 1.5, h - 1.5, "none", r - 0.75, f"url(#{e})", 1.5)

    # ---- controls ----------------------------------------------------------
    def btn(self, x, y, label, kind="plain", icon=None, right=False, h=36):
        """Returns the width. With right=True, x is the right edge."""
        w = round(tw(label, 13, 600) + 32 + (22 if icon else 0))
        x = x - w if right else x
        fill, fg, st = {"primary": (self.c["accent"], self.c["on-accent"], None),
                        "plain": (self.c["surface"], self.c["ink"], self.c["fold"]),
                        "danger": (self.c["surface"], self.c["danger"], self.c["danger"]),
                        "off": (self.c["surface-sunk"], self.c["ink-muted"], self.c["rule"])}[kind]
        self.rect(x, y, w, h, fill, 8, st)
        if icon:
            self.icon(icon, x + 14, y + h / 2 - 8, 16, fg)
        self.text(x + w / 2 + (11 if icon else 0), y + h / 2 + 4.5, label, 13, 600, fg, "middle")
        return w

    def link(self, x, y, label, anchor="start", color=None):
        self.text(x, y, label, 13, 600, color or self.c["accent-ink"], anchor)

    def input(self, x, y, w, value="", hint="", icon=None, focus=False, error=False, h=36):
        self.rect(x, y, w, h, self.c["surface"], 8, self.c["danger"] if error else self.c["fold"])
        if focus:
            self.rect(x - 3, y - 3, w + 6, h + 6, "none", 11, self.c["accent"], 2)
        tx = x + 12
        if icon:
            self.icon(icon, x + 11, y + h / 2 - 8, 16, self.c["ink-muted"])
            tx += 24
        self.text(tx, y + h / 2 + 5, value or hint, 14, 400, self.c["ink"] if value else self.c["ink-muted"])
        if focus:
            cx = tx + (tw(value, 14) + 1 if value else 0)
            self.line(cx, y + 10, cx, y + h - 10, self.c["ink"], 1.25)

    def select(self, x, y, w, value):
        self.input(x, y, w, value)
        self.icon("down", x + w - 28, y + 10, 16, self.c["ink-muted"])

    def toggle(self, x, y, on):
        """x is the right edge."""
        self.rect(x - 40, y, 40, 22, self.c["accent"] if on else self.c["surface"], 11, None if on else self.c["ink-faint"], 1.5)
        self.circle(x - 11 if on else x - 29, y + 11, 7, self.c["on-accent"] if on else self.c["ink-faint"])

    def radio(self, x, y, on, off=False):
        col = self.c["accent-ink"] if on else self.c["ink-faint"]
        self.circle(x, y, 8, self.c["surface"] if not off else self.c["surface-sunk"], col, 1.5)
        if on:
            self.circle(x, y, 4, col)

    def key(self, x, y, label):
        w = round(tw(label, 13, 600) + 22)
        self.rect(x, y, w, 28, self.c["surface"], 6, self.c["fold"])
        self.line(x + 5, y + 27, x + w - 5, y + 27, self.c["ink-faint"], 1)
        self.text(x + w / 2, y + 19, label, 13, 600, self.c["ink"], "middle")
        return w

    def title(self, s, sub=None, y=96):
        self.text(X, y, s, 24, 600, ls="-0.01em")
        if sub:
            self.para(X, y + 26, sub, 560, 14)

    def day(self, y, label):
        self.text(X, y, label, 13, 600, self.c["ink-muted"])
        self.line(X + tw(label, 13, 600) + 14, y - 4, R, y - 4, self.c["fold"])

    def setting(self, y, name, sub, h=68):
        """One settings row with a hairline below. Returns the control baseline y."""
        self.text(X, y + 28, name, 15, 600)
        self.text(X, y + 49, sub, 13, 400, self.c["ink-muted"])
        self.line(X, y + h, R, y + h, self.c["rule"])
        return y + 16

    def banner(self, y, icon, text, sub, action, tone="danger"):
        self.rect(X, y, R - X, 64, self.c["danger-wash"] if tone == "danger" else self.c["surface-sunk"], 12)
        self.icon(icon, X + 18, y + 22, 20, self.c[tone])
        self.text(X + 52, y + 28, text, 14, 600)
        self.text(X + 52, y + 47, sub, 13, 400, self.c["ink-muted"])
        self.btn(R - 14, y + 14, action, "primary", right=True)

    def scrim(self):
        self.rect(0, 0, W, H, "#17141A", 8, extra='fill-opacity="0.38"')

    def dialog(self, w, h, title, body):
        """Dialogs are solid: a decision is no place for refraction."""
        x, y = (W - w) / 2, (H - h) / 2 - 10
        self.rect(x, y + 8, w, h, "#000000", 18, extra='fill-opacity="0.22"')
        self.rect(x, y, w, h, self.c["surface"], 16, self.c["rule"])
        self.text(x + 24, y + 42, title, 18, 600)
        end = self.para(x + 24, y + 70, body, w - 60, 14)
        return x + 24, end, x + w - 24, y + h - 24

    # ---- frames --------------------------------------------------------------
    def chrome(self):
        self.add(self.field())
        B.mark(self, 18, 13, 20, self.c["ink"])
        self.text(46, 28, "J.O.T", 13, 600)
        for i, p in enumerate(("M0 5h10", "M0.5 0.5h9v9h-9z", "M0 0l10 10M10 0L0 10")):
            self.add(f'<path transform="translate({W - 120 + i * 44} 17)" d="{p}" fill="none" stroke="{self.c["ink"]}" stroke-width="1.1"/>')
        self.glass(*SIDE, 22)
        self.glass(*PANE, 22, "window-pane", 10)

    def lens(self, y):
        """The raised lens on the active item. It slides between items in 240 ms."""
        self.glass(22, y, 192, 40, 20, bevel=7, tint=0.34)

    def library(self, active, status="ready", sends=None):
        self.chrome()
        for i, (ic, label) in enumerate(B.NAV):
            y = 58 + i * 44
            on = label == active
            if on:
                self.lens(y)
            self.icon(ic, 38, y + 10, 20, self.c["accent-ink"] if on else self.c["ink"])
            self.text(70, y + 25, label, 14, 600 if on else 400)
        head, sub, tone = {"ready": ("Ready", "Tap F8 to dictate", "ok"),
                           "mic": ("Microphone is off", "Dictation can't start", "danger"),
                           "model": ("No speech model", "Dictation can't start", "warn"),
                           "meeting": ("Meeting recording", "12:04 so far", "danger")}[status]
        self.line(32, 606, 204, 606, self.c["fold"])
        note = f"Text goes to {sends}" if sends else "Stored on this PC only"
        self.circle(38, 632, 4, self.c[tone])
        self.text(52, 637, head, 14, 600)
        self.text(52, 657, sub, 13, 400, self.c["ink-muted"])
        self.icon("send" if sends else "lock", 31, 673, 14, self.c["ink-muted"])
        self.text(52, 685, note, 12, 400, self.c["ink-muted"])

    def setup(self, step):
        self.chrome()
        self.text(34, 84, "Set up", 18, 600)
        for i, label in enumerate(("Microphone", "Speech model", "Try it")):
            y = 106 + i * 44
            if i + 1 == step:
                self.lens(y)
            if i + 1 < step:
                self.icon("check", 37, y + 10, 20, self.c["ok"], 2.2)
            else:
                self.text(47, y + 25, str(i + 1), 14, 600, self.c["accent-ink"] if i + 1 == step else self.c["ink-muted"], "middle")
            self.text(70, y + 25, label, 14, 600 if i + 1 == step else 400)
        self.icon("lock", 31, 673, 14, self.c["ink-muted"])
        self.text(52, 685, "Stored on this PC only", 12, 400, self.c["ink-muted"])

    def foot(self, primary, secondary=None, kind="primary"):
        w = self.btn(R, 644, primary, kind, right=True)
        if secondary:
            self.btn(R - w - 10, 644, secondary, right=True)

    def desk(self, x, y, w, h, kind, caption):
        """The real pill, shown at 1:1 on a patch of another app."""
        self.rect(x, y, w, h, self.c["surface-sunk"], 12, self.c["rule"])
        B.compact(self, x + w / 2 - 48, y + h / 2 - 14, kind)
        self.text(x, y + h + 22, caption, 13, 400, self.c["ink-muted"])

    def svg(self, name, desc):
        base = super().svg(name, desc)
        cid = "win"
        body = base.replace("</defs>", "".join(self.defs) + f'<clipPath id="{cid}"><rect width="{W}" height="{H}" rx="8"/></clipPath></defs><g clip-path="url(#{cid})">', 1)
        return body.replace("</svg>", "</g></svg>").replace("design/wireframes/build.py", "design/wireframes/windows_app.py")


# ==== setup ===================================================================
def welcome(s):
    s.setup(0)
    s.text(X, 150, "J.O.T types what you say", 40, 600, ls="-0.02em")
    s.para(X, 186, "Put the cursor in any text field, tap F8, speak, and tap F8 again. Your words are typed there.", 560, 15, s.c["ink"])
    for i, (ic, a, b) in enumerate((("mic", "Speech runs on this PC", "Audio from a take is dropped when the take ends."),
                                    ("lock", "Your history stays here", "It is saved in your Windows account's app folder and nowhere else."),
                                    ("style", "Cleanup is off", "Nothing is sent anywhere unless you turn it on in Settings."))):
        y = 290 + i * 76
        s.icon(ic, X, y - 2, 22, s.c["accent-ink"])
        s.text(X + 42, y + 8, a, 15, 600)
        s.text(X + 42, y + 30, b, 14, 400, s.c["ink-muted"])
    s.text(X, 667, "Takes one download of up to 488 MB.", 13, 400, s.c["ink-muted"])
    s.foot("Set up J.O.T")


def mic(s):
    s.setup(1)
    s.title("Choose a microphone", "It is open only while you dictate, between one tap of F8 and the next.")
    s.text(X, 178, "Microphone", 13, 600)
    s.select(X, 190, 420, "Headset (USB Audio)")
    s.text(X, 270, "Say something", 13, 600)
    s.desk(X, 282, 420, 120, "listen", "The line moves with your voice. This is the pill you'll see while you talk.")
    s.foot("Continue", "Back")


def mic_off(s):
    s.setup(1)
    s.title("Choose a microphone", "It is open only while you dictate, between one tap of F8 and the next.")
    s.banner(160, "mic", "Microphone is off for J.O.T", "Turn on “Let desktop apps access your microphone” in Windows.", "Open settings")
    s.text(X, 262, "This page updates by itself when the microphone is on.", 14, 400, s.c["ink-muted"])
    s.foot("Continue", "Back", "off")


MODELS = (("Small", "Recommended. Most accurate.", "488 MB"), ("Base", "Faster on older PCs.", "148 MB"),
          ("Tiny", "Fastest, least accurate.", "78 MB"))


def model_rows(s, y, pick, right=None):
    for i, (n, d, size) in enumerate(MODELS):
        yy = y + i * 68
        if i == pick:
            s.rect(X, yy, R - X, 60, s.c["accent-wash"], 12)
        s.radio(X + 24, yy + 30, i == pick)
        s.text(X + 48, yy + 26, n, 15, 600)
        s.text(X + 48, yy + 46, d, 13, 400, s.c["ink-muted"])
        s.text(R - 20, yy + 35, (right or {}).get(i, size), 13, 400, s.c["ink"], "end", mono=True)


def model(s):
    s.setup(2)
    s.title("Download a speech model", "Speech is recognised on this PC. You need one model before you can dictate.")
    model_rows(s, 160, 0)
    s.text(X, 392, "J.O.T checks the file's SHA-256 before it loads it. You can change the model later.", 13, 400, s.c["ink-muted"])
    s.foot("Download 488 MB", "Back")


def progress(s, frac, tone):
    s.rect(X, 250, R - X, 4, s.c["rule"], 2)
    s.rect(X, 250, (R - X) * frac, 4, s.c[tone], 2)


def downloading(s):
    s.setup(2)
    s.title("Downloading Small")
    s.text(X, 214, "62%", 40, 600, ls="-0.02em")
    s.text(R, 214, "302 of 488 MB", 13, 400, s.c["ink-muted"], "end", mono=True)
    progress(s, 0.62, "accent-ink")
    s.text(X, 284, "About 1 minute left", 14, 400, s.c["ink-muted"])
    s.text(X, 306, "You can close this window. The download carries on in the tray.", 14, 400, s.c["ink-muted"])
    s.foot("Continue", "Cancel download", "off")


def stopped(s):
    s.setup(2)
    s.title("Download stopped")
    s.text(X, 214, "62%", 40, 600, ls="-0.02em")
    s.text(R, 214, "302 of 488 MB", 13, 400, s.c["ink-muted"], "end", mono=True)
    progress(s, 0.62, "warn")
    s.text(X, 284, "The connection dropped. What's downloaded is kept, and Resume carries on from there.", 14)
    s.foot("Resume", "Choose another model")


def mismatch(s):
    s.setup(2)
    s.title("The file didn't match")
    s.para(X, 124, "Its SHA-256 differs from the published value, so J.O.T deleted it and won't load it. The download may have been corrupted or changed on the way.", 620, 14, s.c["ink"])
    s.text(X, 206, "Expected", 13, 600, s.c["ink-muted"])
    s.text(X + 90, 206, "1be3a9b2 … ffea987b", 13, mono=True)
    s.text(X, 232, "Received", 13, 600, s.c["ink-muted"])
    s.text(X + 90, 232, "7c40e1d8 … 03b9a6f2", 13, 400, s.c["danger"], mono=True)
    s.foot("Download again", "Choose another model")


def try_it(s):
    s.setup(3)
    s.title("Try it", "Click in the box, tap F8, say a sentence, and tap F8 again.")
    s.rect(X, 160, R - X, 150, s.c["surface"], 12, s.c["fold"])
    s.rect(X - 3, 157, R - X + 6, 156, "none", 15, s.c["accent"], 2)
    s.text(X + 18, 192, "The meeting moved to three.", 15)
    cx = X + 18 + tw("The meeting moved to three.", 15) + 6
    s.line(cx, 178, cx, 197, s.c["ink"], 1.25)
    s.text(X, 336, "Nothing in this box is saved.", 13, 400, s.c["ink-muted"])
    for i, (k, lab) in enumerate((("listen", "Listening"), ("transcribing", "Working"), ("ok", "Typed"), ("held", "Click to copy"))):
        xx = X + i * 186
        B.compact(s, xx, 392, k)
        s.text(xx, 444, lab, 13, 600)
    s.para(X, 490, "If J.O.T can't type into a field, the pill keeps your words. Click it to copy them.", 620, 14)
    s.para(X, 536, "Closing this window doesn't quit J.O.T. It stays in the tray, ready for F8.", 620, 14)
    s.foot("Open J.O.T", "Back")


# ==== history =================================================================
def take(s, y, t, app, text, secs, stamp, sel=False):
    h = 108 if sel else 64
    if sel:
        s.rect(X - 16, y, R - X + 32, h, s.c["accent-wash"], 12)
    s.text(X, y + 27, t, 13, 400, s.c["ink-muted"], mono=True)
    s.text(X + 64, y + 27, app, 13, 600)
    s.text(X + 64 + tw(app, 13, 600) + 14, y + 27, f"0:{secs:02d}", 13, 400, s.c["ink-muted"], mono=True)
    s.text(R, y + 27, stamp, 13, 600, s.c["ok"], "end")
    s.text(X + 64, y + 49, text, 15)
    if sel:
        w = s.btn(X + 64, y + 62, "Copy", "primary", "copy")
        s.btn(X + 74 + w, y + 62, "Delete", icon="trash")
    else:
        s.line(X, y + h, R, y + h, s.c["rule"])
    return y + h + (8 if sel else 0)


def history(s, status="ready", banner=None, search=None):
    s.library("History", status)
    s.title("History")
    s.input(R - 280, 70, 280, search or "", "Search", "search", focus=bool(search))
    y = 128
    if banner:
        s.banner(y, *banner)
        y += 84
    else:
        s.text(X, y + 30, "1,284", 30, 600, ls="-0.02em")
        s.text(X + 88, y + 30, "words today in 38 takes", 14, 400, s.c["ink-muted"])
        y += 56
    s.day(y + 18, "Today")
    y += 30
    for i, (t, app, text, secs, stamp) in enumerate(B.HISTORY[:4 if not banner else 4]):
        y = take(s, y, t, app, text, secs, {"INSERTED": "Typed", "COPIED": "Copied"}[stamp], i == 0 and not banner)
    s.day(y + 32, "Yesterday")
    take(s, y + 42, "17:12", "Teams", "Sounds good, let's keep the hotkey on F8 for now.", 4, "Typed")


def history_empty(s):
    s.library("History")
    s.title("History")
    B.compact(s, X, 250, "listen")
    s.text(X, 326, "No takes yet", 18, 600)
    s.para(X, 352, "Put the cursor in any text field and tap F8. A take appears here after it is typed or copied.", 420, 14)


def history_nomatch(s):
    s.library("History")
    s.title("History")
    s.input(R - 280, 70, 280, "invoice", icon="search", focus=True)
    s.icon("close", R - 28, 80, 16, s.c["ink-muted"])
    s.text(X, 250, "No takes contain “invoice”", 18, 600)
    s.link(X, 280, "Clear search")


def delete_all(s):
    s.library("Settings")
    settings_tabs(s, "Privacy")
    privacy_rows(s)
    s.scrim()
    x, y, r, b = s.dialog(440, 204, "Delete all history?", "This removes 1,284 takes from this PC. It can't be undone. Your dictionary, snippets and meetings stay.")
    w = s.btn(r, b - 36, "Delete 1,284 takes", "danger", right=True)
    s.btn(r - w - 10, b - 36, "Cancel", right=True)


# ==== dictionary, snippets, styles ============================================
def dictionary(s):
    s.library("Dictionary")
    s.title("Dictionary", "Names and words J.O.T should spell your way.")
    w = s.btn(R, 148, "Add", "primary", right=True)
    s.input(X, 148, R - X - w - 10, "", "Add a word or name", focus=True)
    for i, wd in enumerate(("gRPC", "J.O.T", "Kubernetes", "Priya Raghavan", "Sancheti", "WinUI")):
        y = 204 + i * 52
        if i == 3:
            s.rect(X - 16, y + 2, R - X + 32, 48, s.c["accent-wash"], 12)
            s.icon("edit", R - 54, y + 17, 18, s.c["ink"])
            s.icon("trash", R - 20, y + 17, 18, s.c["ink"])
        s.text(X, y + 32, wd, 15, 600 if i == 3 else 400)
        if i not in (2, 3):
            s.line(X, y + 51, R, y + 51, s.c["rule"])


def dictionary_empty(s):
    s.library("Dictionary")
    s.title("Dictionary", "Names and words J.O.T should spell your way.")
    w = s.btn(R, 148, "Add", "primary", right=True)
    s.input(X, 148, R - X - w - 10, "", "Add a word or name", focus=True)
    s.text(X, 262, "No words yet", 18, 600)
    s.para(X, 288, "Start with the names you say most: people, products, places.", 420, 14)


SNIPS = (("my address", "221 Example Street, Springfield"), ("sign off", "Thanks, Sam"),
         ("standup", "Yesterday: / Today: / Blockers:"), ("meeting link", "https://meet.example.com/sam"))


def snippets(s):
    s.library("Snippets")
    s.title("Snippets", "Say only the phrase, and J.O.T types the full text.")
    s.btn(R, 70, "New snippet", "primary", "plus", right=True)
    s.text(X, 172, "You say", 13, 600, s.c["ink-muted"])
    s.text(X + 240, 172, "J.O.T types", 13, 600, s.c["ink-muted"])
    s.line(X, 184, R, 184, s.c["fold"])
    for i, (k, v) in enumerate(SNIPS):
        y = 186 + i * 56
        s.text(X, y + 34, f"“{k}”", 15, 600)
        s.text(X + 240, y + 34, v, 15)
        s.icon("more", R - 20, y + 19, 18, s.c["ink-muted"])
        s.line(X, y + 55, R, y + 55, s.c["rule"])


def snippet_edit(s):
    snippets(s)
    s.scrim()
    x, y, r, b = s.dialog(520, 372, "New snippet", "It is used only when the phrase is all you say in a take.")
    s.text(x, y + 14, "You say", 13, 600)
    s.input(x, y + 24, r - x, "sign off", error=True)
    s.text(x, y + 80, "You already have a snippet for “sign off”.", 13, 400, s.c["danger"])
    s.text(x, y + 112, "J.O.T types", 13, 600)
    s.rect(x, y + 122, r - x, 76, s.c["surface"], 8, s.c["fold"])
    s.text(x + 12, y + 146, "Best regards,", 14)
    s.text(x + 12, y + 168, "Sam", 14)
    w = s.btn(r, b - 36, "Save", "off", right=True)
    s.btn(r - w - 10, b - 36, "Cancel", right=True)


def styles(s):
    s.library("Styles")
    s.title("Styles", "How cleanup shapes text in each app.")
    s.btn(R, 70, "Add app", "plain", "plus", right=True)
    s.rect(X, 146, R - X, 48, s.c["surface-sunk"], 12)
    s.text(X + 18, 175, "Cleanup is off, so styles aren't applied yet.", 14)
    s.link(R - 18, 175, "Set up cleanup", "end")
    for i, (app, st, d) in enumerate((("Slack", "Casual", "Lowercase start, no full stop at the end"),
                                      ("Outlook", "Formal", "Full sentences, capitalised"),
                                      ("Visual Studio Code", "Exact", "Your words only, no punctuation added"),
                                      ("All other apps", "As spoken", "Punctuation only"))):
        y = 206 + i * 72
        s.text(X, y + 30, app, 15, 600)
        s.text(X, y + 51, d, 13, 400, s.c["ink-muted"])
        s.select(R - 180, y + 18, 180, st)
        s.line(X, y + 71, R, y + 71, s.c["rule"])


# ==== meetings ================================================================
LIST_R = PANE[0] + 284
LINES = (("00:00", "Let's start with the pill. It moved to the bottom centre last week."),
         ("00:42", "Does it ever cover the cursor? That was the complaint before."),
         ("01:05", "No. It sits above the taskbar and stays there."),
         ("01:31", "And the Android button only shows while a field is focused?"),
         ("01:48", "Yes, like a keyboard. It goes away when you leave the field."))


def meeting_frame(s, status="ready", sel=0):
    s.library("Meetings", status)
    px = PANE[0]
    s.text(px + 28, 96, "Meetings", 24, 600, ls="-0.01em")
    if status != "meeting":
        s.btn(px + 28, 116, "Start meeting", "primary", "mic")
    s.line(LIST_R, 64, LIST_R, 688, s.c["rule"])
    items = [("Design review", "Today, 14:00", "42:18"), ("Weekly sync", "Monday, 10:00", "31:05"), ("Planning", "Friday, 16:30", "24:40")]
    if status == "meeting":
        items.insert(0, ("Recording now", "Started 15:00", "12:04"))
    for i, (t, d, dur) in enumerate(items):
        y = (172 if status != "meeting" else 120) + i * 68
        if i == sel:
            s.rect(px + 14, y, LIST_R - px - 28, 60, s.c["accent-wash"], 12)
        s.text(px + 28, y + 26, t, 14, 600)
        s.text(px + 28, y + 46, d, 13, 400, s.c["ink-muted"])
        s.text(LIST_R - 28, y + 26, dur, 13, 400, s.c["ink-muted"], "end", mono=True)
    return LIST_R + 32


def meeting_tabs(s, mx, y, active):
    for i, t in enumerate(("Notes", "Transcript")):
        xx = mx + i * 68
        s.text(xx, y, t, 14, 600 if t == active else 400, s.c["ink"] if t == active else s.c["ink-muted"])
        if t == active:
            s.rect(xx, y + 9, tw(t, 14, 600), 3, s.c["accent-ink"], 1.5)
    s.line(mx, y + 12, R, y + 12, s.c["rule"])


def transcript(s, mx, y, n=5):
    for i, (t, line) in enumerate(LINES[:n]):
        s.text(mx, y + i * 46, t, 13, 400, s.c["ink-muted"], mono=True)
        s.text(mx + 58, y + i * 46, line, 14)


def meeting_head(s, mx):
    s.text(mx, 96, "Design review", 24, 600, ls="-0.01em")
    s.text(mx, 122, "Today, 14:00 to 14:42", 13, 400, s.c["ink-muted"])


def meeting_foot(s, mx):
    s.line(mx, 646, R, 646, s.c["rule"])
    s.text(mx, 675, "Audio on this PC, 38 MB", 13, 400, s.c["ink-muted"])
    s.link(R, 675, "Delete audio", "end", s.c["danger"])


def meeting_notes(s):
    mx = meeting_frame(s)
    meeting_head(s, mx)
    s.btn(R, 72, "Copy notes", "plain", "copy", right=True)
    meeting_tabs(s, mx, 164, "Notes")
    s.text(mx, 214, "Decisions", 15, 600)
    s.text(mx, 242, "The pill stays at the bottom centre, above the taskbar.", 14)
    s.text(mx, 268, "It never covers the cursor.", 14)
    s.text(mx, 316, "To do", 15, 600)
    s.text(mx, 344, "Check the pill on a second monitor.", 14)
    s.text(mx, 370, "Test the Android button in a chat app.", 14)
    meeting_foot(s, mx)


def meeting_failed(s):
    mx = meeting_frame(s)
    meeting_head(s, mx)
    s.rect(mx, 142, R - mx, 92, s.c["danger-wash"], 12)
    s.icon("warn", mx + 16, 158, 20, s.c["danger"])
    s.text(mx + 48, 173, "Notes couldn't be written", 14, 600)
    s.text(mx + 48, 194, "The recording and the transcript are kept.", 13, 400, s.c["ink-muted"])
    s.link(mx + 48, 218, "Retry notes")
    meeting_tabs(s, mx, 270, "Transcript")
    transcript(s, mx, 316)
    meeting_foot(s, mx)


def meeting_live(s):
    mx = meeting_frame(s, "meeting")
    s.text(mx, 96, "Recording now", 24, 600, ls="-0.01em")
    s.text(mx, 160, "12:04", 40, 600, ls="-0.02em")
    s.text(mx + 116, 160, "Headset (USB Audio)", 14, 400, s.c["ink-muted"])
    w = s.btn(mx, 184, "Stop meeting", "primary", "stop")
    s.btn(mx + w + 10, 184, "Pause", "plain", "pause")
    s.line(mx, 250, R, 250, s.c["rule"])
    s.text(mx, 288, "Audio is kept on this PC for this meeting.", 14)
    s.para(mx, 312, "When you stop, J.O.T writes the transcript first and then the notes. F8 dictation is paused until then.", 440, 14)


def meeting_empty(s):
    s.library("Meetings")
    s.title("Meetings")
    s.text(X, 236, "No meetings yet", 18, 600)
    s.para(X, 262, "Start one and J.O.T keeps the audio on this PC, then writes a transcript and notes. Only meetings you start are recorded. Tell the people in the room.", 480, 14)
    s.btn(X, 342, "Start meeting", "primary", "mic")


# ==== settings ================================================================
def settings_tabs(s, active):
    s.title("Settings")
    xx = X
    for t in ("Dictation", "Cleanup", "Speech model", "Privacy"):
        on = t == active
        w = tw(t, 14, 600)
        s.text(xx, 140, t, 14, 600 if on else 400, s.c["ink"] if on else s.c["ink-muted"])
        if on:
            s.rect(xx, 149, w, 3, s.c["accent-ink"], 1.5)
        xx += w + 28
    s.line(X, 152, R, 152, s.c["rule"])


def dictation_rows(s):
    y = s.setting(160, "Dictation key", "Tap once to start, again to stop. Esc cancels.")
    w = tw("Change", 13, 600)
    s.link(R, y + 24, "Change", "end")
    s.key(R - w - 58, y + 5, "F8")
    y = s.setting(229, "Microphone", "Open only during a take or a meeting.")
    s.select(R - 260, y, 260, "Headset (USB Audio)")
    y = s.setting(298, "Start with Windows", "J.O.T waits in the tray.")
    s.toggle(R, y + 7, True)
    y = s.setting(367, "Appearance", "Follows Windows unless you choose.")
    s.select(R - 260, y, 260, "Use Windows setting")
    y = s.setting(436, "Acrylic blur", "Blurs what's behind the window. Needs Windows transparency effects.")
    s.toggle(R, y + 7, True)


def settings(s):
    s.library("Settings")
    settings_tabs(s, "Dictation")
    dictation_rows(s)
    s.text(X, 675, "J.O.T 0.1.0", 13, 400, s.c["ink-muted"])
    s.link(R, 675, "Licences", "end")


def hotkey(s):
    s.library("Settings")
    settings_tabs(s, "Dictation")
    dictation_rows(s)
    s.scrim()
    x, y, r, b = s.dialog(440, 300, "Press the new key", "Use a function key, or hold Ctrl, Alt or Shift with another key.")
    s.rect(x, y + 4, r - x, 64, s.c["surface-sunk"], 12, s.c["fold"])
    w1 = s.key(x + 130, y + 22, "Ctrl")
    s.key(x + 138 + w1, y + 22, "Space")
    s.text(x, y + 92, "Another app already uses Ctrl + Space.", 13, 400, s.c["danger"])
    w = s.btn(r, b - 36, "Use this key", "off", right=True)
    s.btn(r - w - 10, b - 36, "Cancel", right=True)


MODES = (("Off", "Your words are typed as heard. Nothing is sent."),
         ("Cloud, with your key", "Sends the transcript text to the provider you choose. Never audio."),
         ("Your own server", "Sends the transcript text to the address you enter. Never audio."),
         ("On this PC", "Not available yet."), ("Enterprise", "Not available yet."))


def cleanup_rows(s, pick, y=212, extra=0):
    s.text(X, 188, "Cleanup adds punctuation after a take. It doesn't change your words.", 14, 400, s.c["ink-muted"])
    for i, (k, d) in enumerate(MODES):
        off = i > 2
        if i == pick:
            s.rect(X - 16, y, R - X + 32, 60 + extra, s.c["accent-wash"], 12)
        s.radio(X + 8, y + 30, i == pick, off)
        s.text(X + 34, y + 26, k, 15, 600 if i == pick else 400, s.c["ink-muted"] if off else None)
        s.text(X + 34, y + 47, d, 13, 400, s.c["ink-muted"])
        y += 64 + (extra if i == pick else 0)


def cleanup(s):
    s.library("Settings")
    settings_tabs(s, "Cleanup")
    cleanup_rows(s, 0)


def cleanup_form(s, error):
    s.library("Settings", sends=None if error else "OpenAI")
    settings_tabs(s, "Cleanup")
    cleanup_rows(s, 1, extra=168)
    x, y = X + 34, 358
    s.text(x, y, "Provider", 13, 600)
    s.select(x, y + 10, 200, "OpenAI")
    s.text(x + 220, y, "API key", 13, 600)
    s.input(x + 220, y + 10, R - x - 220, "••••••••••••••••••••" if not error else "sk-example-123", error=error)
    if error:
        s.text(x + 220, y + 66, "OpenAI refused this key. Cleanup stays off until a key works.", 13, 400, s.c["danger"])
    else:
        s.text(x + 220, y + 66, "Kept in Windows Credential Manager.", 13, 400, s.c["ink-muted"])
    w = s.btn(x, y + 88, "Check and turn on" if error else "Remove key", "primary" if error else "plain")
    if not error:
        s.text(x + w + 14, y + 111, "Key works. Cleanup is on.", 13, 600, s.c["ok"])


def speech(s):
    s.library("Settings")
    settings_tabs(s, "Speech model")
    s.text(X, 188, "Speech is recognised on this PC with the model you choose.", 14, 400, s.c["ink-muted"])
    model_rows(s, 212, 0, {0: "In use", 1: "Get 148 MB", 2: "Get 78 MB"})
    s.text(X, 448, "Changing the model downloads it once. The one in use stays until the new one is checked.", 13, 400, s.c["ink-muted"])


def privacy_rows(s):
    rows = (("Audio", "A take's audio is dropped when the take ends. Meeting audio is kept until you delete it.", None),
            ("Network", "Used only to download a model and, if you turn it on, for cleanup text.", None),
            ("History", "1,284 takes on this PC.", "Delete all history"),
            ("Meeting audio", "3 recordings, 92 MB.", "Delete meeting audio"),
            ("Everything", "History, dictionary, snippets, styles, meetings and your cleanup key.", "Delete everything"))
    for i, (a, b, act) in enumerate(rows):
        y = s.setting(160 + i * 72, a, b, 71)
        if act:
            s.btn(R, y + 2, act, "danger", right=True)


def privacy(s):
    s.library("Settings")
    settings_tabs(s, "Privacy")
    privacy_rows(s)
    s.link(X, 560, "Open the data folder")


# ==== tray and material ========================================================
def tray(s):
    s.rect(0, 0, W, H, s.c["surface-sunk"])
    s.rect(0, H - 48, W, 48, s.c["surface"])
    s.line(0, H - 48, W, H - 48, s.c["rule"])
    B.mark(s, 836, H - 34, 20, s.c["ink"])
    s.text(W - 18, H - 27, "09:41", 12, 400, s.c["ink"], "end")
    s.text(W - 18, H - 11, "15/12/2026", 12, 400, s.c["ink"], "end")
    x, y, w = 720, H - 296, 252
    s.rect(x, y + 4, w, 228, "#000000", 10, extra='fill-opacity="0.14"')
    s.rect(x, y, w, 228, s.c["surface"], 8, s.c["fold"])
    s.circle(x + 20, y + 25, 4, s.c["ok"])
    s.text(x + 34, y + 30, "Ready. Tap F8 to dictate", 13, 600)
    s.line(x + 1, y + 48, x + w - 1, y + 48, s.c["rule"])
    for i, t in enumerate(("Open J.O.T", "Start meeting", "Settings")):
        s.text(x + 34, y + 76 + i * 36, t, 14)
    s.rect(x + 4, y + 53, w - 8, 34, s.c["accent-wash"], 4)
    s.text(x + 34, y + 76, "Open J.O.T", 14)
    s.line(x + 1, y + 170, x + w - 1, y + 170, s.c["rule"])
    s.text(x + 34, y + 205, "Quit J.O.T", 14)
    B.compact(s, W / 2 - 48, H - 48 - 24 - 28, "listen")


def material(s):
    """Anatomy of the painted glass, and the values for it and for Acrylic."""
    s.add(s.field())
    s.glass(48, 56, 470, 608, 40, bevel=34, tint=0.42)
    for i, (n, d) in enumerate((("Rim", "A band where the tint is thinner, so more of the field shows. 14 px on the sidebar."),
                               ("Flat", "The full tint over the field. Text sits only here."),
                               ("Highlight", "A light line along the top left edge, weaker at the lower right."),
                               ("Field", "The Ember background, drawn once per size and theme, then reused."),
                               ("Shade", "A soft warm shadow, 3 px down, under each pane. Nothing glows."))):
        y = 136 + i * 100
        s.text(98, y, n, 18, 600)
        s.para(98, y + 26, d, 340, 14, s.c["ink"])
    s.glass(548, 56, 524, 608, 22, "window-pane", 12)
    rows = (("Acrylic: both panes", "Tint 32% at the top, easing to 84% by 72 px down"),
            ("Acrylic: between the panes", "Ember glow, 30% at the top to 55% at the bottom"),
            ("No Acrylic: painted glass, as drawn here", "Sidebar tint 70%, pane tint 90%, over the field"),
            ("Dialogs, menus and inputs", "No glass. Solid surface"),
            ("Transparency off, or battery saver", "No glass. Sidebar is surface-sunk, pane is surface"),
            ("High contrast", "No field, no glass. Windows system colours"), ("When it draws", "On resize, theme change and while the lens slides. Never while idle"))
    s.text(584, 110, "Values", 24, 600)
    for i, (a, b) in enumerate(rows):
        y = 150 + i * 64
        s.text(584, y, a, 15, 600)
        s.text(584, y + 22, b, 13, 400, s.c["ink-muted"])
        s.line(584, y + 42, 1036, y + 42, s.c["rule"])


BANNER_MIC = ("mic", "Microphone is off for J.O.T", "Dictation can't start until Windows allows it.", "Open settings")
BANNER_MODEL = ("download", "No speech model on this PC", "Dictation can't start until one is downloaded.", "Choose a model", "warn")

SCREENS = [
    ("00-material", material, "Window glass: layers and values"),
    ("01-setup-welcome", welcome, "Setup: what J.O.T does"),
    ("02-setup-microphone", mic, "Setup: choose and test a microphone"),
    ("03-setup-microphone-off", mic_off, "Setup: Windows blocks the microphone"),
    ("04-setup-model", model, "Setup: choose a speech model"),
    ("05-setup-model-downloading", downloading, "Setup: model downloading"),
    ("06-setup-model-stopped", stopped, "Setup: download stopped"),
    ("07-setup-model-mismatch", mismatch, "Setup: the model failed its SHA-256 check"),
    ("08-setup-try-it", try_it, "Setup: practice take"),
    ("10-history", history, "History, newest take selected"),
    ("11-history-empty", history_empty, "History with no takes"),
    ("12-history-no-match", history_nomatch, "History search with no result"),
    ("13-history-microphone-off", lambda s: history(s, "mic", BANNER_MIC), "History while the microphone is blocked"),
    ("14-history-model-missing", lambda s: history(s, "model", BANNER_MODEL), "History while no model is installed"),
    ("20-dictionary", dictionary, "Dictionary, one row hovered"),
    ("21-dictionary-empty", dictionary_empty, "Dictionary with no words"),
    ("22-snippets", snippets, "Snippets"),
    ("23-snippet-new", snippet_edit, "New snippet with a duplicate phrase"),
    ("24-styles", styles, "Styles per app"),
    ("30-meeting-notes", meeting_notes, "Meeting notes"),
    ("31-meeting-recording", meeting_live, "Meeting while recording"),
    ("32-meeting-notes-failed", meeting_failed, "Meeting whose notes failed"),
    ("33-meetings-empty", meeting_empty, "Meetings, none yet"),
    ("40-settings-dictation", settings, "Settings: dictation"),
    ("41-settings-key", hotkey, "Settings: change the dictation key, with a conflict"),
    ("42-settings-cleanup-off", cleanup, "Settings: cleanup off"),
    ("43-settings-cleanup-cloud", lambda s: cleanup_form(s, False), "Settings: cloud cleanup on"),
    ("44-settings-cleanup-key-refused", lambda s: cleanup_form(s, True), "Settings: provider refused the key"),
    ("45-settings-speech-model", speech, "Settings: speech model"),
    ("46-settings-privacy", privacy, "Settings: privacy and deletion"),
    ("47-settings-delete-history", delete_all, "Delete all history, confirmation"),
    ("50-tray", tray, "Tray menu and the pill on the desktop"),
]


def main():
    for theme, pal in (("light", LIGHT), ("dark", DARK)):
        B.C = pal
        folder = OUT / theme
        folder.mkdir(parents=True, exist_ok=True)
        for name, fn, desc in SCREENS:
            s = Screen()
            fn(s)
            (folder / f"{name}.svg").write_text(s.svg(escape(desc), f"{desc}. {theme} theme."), encoding="utf-8", newline="\n")
    B.C = LIGHT
    print(f"wrote {len(SCREENS)} screens in light and dark to design/wireframes/windows-app/")


if __name__ == "__main__":
    main()
