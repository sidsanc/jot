# Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
"""Draw the J.O.T wireframe sheets as SVG from the design tokens.

    python design/wireframes/build.py

Mid-fidelity, light theme, at 1:1 pixel scale (1 px = 1 WinUI epx = 1 Android dp).
Sample content is synthetic.
"""
import sys
from pathlib import Path
from xml.sax.saxutils import escape

sys.path.insert(0, str(Path(__file__).parents[1]))
from tokens_src import LIGHT as C  # noqa: E402

OUT = Path(__file__).parent
FONT = "'Segoe UI Variable Text','Segoe UI',Roboto,Arial,sans-serif"
MONO = "'Cascadia Mono','Roboto Mono',Consolas,monospace"

ICONS = {
    "mic": '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/>',
    "check": '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
    "copy": '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"/>',
    "pause": '<path d="M9 5v14M15 5v14"/>',
    "stop": '<rect x="6" y="6" width="12" height="12" rx="2"/>',
    "clock": '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    "book": '<path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11"/>',
    "snippet": '<path d="M8 6l-5 6 5 6M16 6l5 6-5 6"/>',
    "style": '<path d="M5 6h14M12 6v13M9 19h6"/>',
    "people": '<circle cx="9" cy="9" r="3"/><path d="M3 19a6 6 0 0 1 12 0M16 6a3 3 0 0 1 0 6M17 15a5 5 0 0 1 4 4"/>',
    "gear": '<circle cx="12" cy="12" r="3"/><circle cx="12" cy="12" r="7"/><path d="M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5.3 5.3l1.8 1.8M16.9 16.9l1.8 1.8M5.3 18.7l1.8-1.8M16.9 7.1l1.8-1.8"/>',
    "search": '<circle cx="11" cy="11" r="6"/><path d="M20 20l-4.5-4.5"/>',
    "download": '<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>',
    "trash": '<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>',
    "lock": '<rect x="5" y="10" width="14" height="10" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>',
    "chevron": '<path d="M9 6l6 6-6 6"/>',
    "back": '<path d="M19 12H5M11 6l-6 6 6 6"/>',
    "plus": '<path d="M12 5v14M5 12h14"/>',
    "retry": '<path d="M4 12a8 8 0 1 0 2.5-5.8M4 4v4h4"/>',
    "more": '<circle cx="12" cy="5" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="12" cy="19" r="1"/>',
    "send": '<path d="M4 12l16-8-6 16-2.5-6.5z"/>',
}


class Sheet:
    def __init__(self, w, h, title, sub):
        self.w, self.h, self.parts = w, h, []
        self.rect(0, 0, w, h, C["bed"])
        self.text(64, 72, title, 30, 600, C["ink"])
        self.text(64, 102, sub, 15, 400, C["ink-muted"])

    # primitives ---------------------------------------------------------------
    def add(self, s):
        self.parts.append(s)

    def rect(self, x, y, w, h, fill, rx=0, stroke=None, sw=1, extra=""):
        st = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
        self.add(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}"{st} {extra}/>')

    def line(self, x1, y1, x2, y2, color, sw=1, dash=None):
        d = f' stroke-dasharray="{dash}"' if dash else ""
        self.add(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" stroke-width="{sw}"{d} stroke-linecap="round"/>')

    def circle(self, cx, cy, r, fill, stroke=None, sw=1.5):
        st = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
        self.add(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{fill}"{st}/>')

    def text(self, x, y, s, size=14, weight=400, fill=None, anchor="start", mono=False, ls=None, italic=False):
        fam = MONO if mono else FONT
        l = f' letter-spacing="{ls}"' if ls else ""
        it = ' font-style="italic"' if italic else ""
        self.add(f'<text x="{x}" y="{y}" font-family="{fam}" font-size="{size}" font-weight="{weight}" '
                 f'fill="{fill or C["ink"]}" text-anchor="{anchor}"{l}{it}>{escape(s)}</text>')

    def para(self, x, y, s, width, size=14, fill=None, lh=None, weight=400):
        """Wrap on an estimated 0.52em per character; returns the y after the last line."""
        lh = lh or round(size * 1.45)
        per = max(8, int(width / (size * 0.52)))
        line, ys = "", y
        for word in s.split():
            if len(line) + len(word) + 1 > per and line:
                self.text(x, ys, line, size, weight, fill or C["ink-muted"])
                ys += lh
                line = word
            else:
                line = f"{line} {word}".strip()
        if line:
            self.text(x, ys, line, size, weight, fill or C["ink-muted"])
            ys += lh
        return ys

    def icon(self, name, x, y, size=20, color=None, sw=1.75):
        s = size / 24
        self.add(f'<g transform="translate({x} {y}) scale({s})" fill="none" stroke="{color or C["ink"]}" '
                 f'stroke-width="{sw / s if s < 1 else sw}" stroke-linecap="round" stroke-linejoin="round">{ICONS[name]}</g>')

    def button(self, x, y, label, kind="filled", w=None, h=32, icon=None):
        w = w or int(len(label) * 7.6 + (44 if icon else 28))
        if kind == "filled":
            self.rect(x, y, w, h, C["violet"], 4)
            fg = C["on-violet"]
        elif kind == "danger":
            self.rect(x, y, w, h, C["tape"], 4, C["danger"])
            fg = C["danger"]
        elif kind == "text":
            fg = C["violet"]
        else:
            self.rect(x, y, w, h, C["tape"], 4, C["fold"])
            fg = C["ink"]
        tx = x + w / 2
        if icon:
            self.icon(icon, x + 12, y + h / 2 - 8, 16, fg)
            tx += 10
        self.text(tx, y + h / 2 + 5, label, 13, 600, fg, "middle")
        return w

    def mbutton(self, x, y, label, kind="filled", w=None, h=40):
        """Material 3 button: full-pill radius, 40dp tall."""
        w = w or int(len(label) * 8 + 48)
        if kind == "filled":
            self.rect(x, y, w, h, C["violet"], h / 2)
            fg = C["on-violet"]
        elif kind == "tonal":
            self.rect(x, y, w, h, C["violet-wash"], h / 2)
            fg = C["ink"]
        elif kind == "outlined":
            self.rect(x, y, w, h, "none", h / 2, C["fold"])
            fg = C["violet"]
        else:
            fg = C["violet"]
        self.text(x + w / 2, y + h / 2 + 5, label, 14, 600, fg, "middle")
        return w

    def note(self, x, y, label, body, width=300):
        self.text(x, y, label, 13, 600, C["ink"])
        return self.para(x, y + 20, body, width, 13)

    def svg(self, name, desc):
        head = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w}" height="{self.h}" '
                f'viewBox="0 0 {self.w} {self.h}" role="img" aria-labelledby="t d">'
                f'<title id="t">{escape(name)}</title><desc id="d">{escape(desc)}</desc>'
                '<!-- Generated by design/wireframes/build.py from design/tokens_src.py. Sample content is synthetic. -->'
                f'<defs><filter id="lift" x="-20%" y="-40%" width="140%" height="200%">'
                f'<feDropShadow dx="0" dy="6" stdDeviation="9" flood-color="#141628" flood-opacity="0.16"/>'
                f'<feDropShadow dx="0" dy="1" stdDeviation="1" flood-color="#141628" flood-opacity="0.12"/></filter>'
                f'<linearGradient id="fade" x1="0" x2="1"><stop offset="0" stop-color="{C["tape"]}"/>'
                f'<stop offset="1" stop-color="{C["tape"]}" stop-opacity="0"/></linearGradient></defs>')
        return head + "".join(self.parts) + "</svg>\n"


# ---- the pill ------------------------------------------------------------------
PILL_W = {"listen-empty": 176, "listen": 340, "listen-long": 384, "transcribing": 176, "cleaning": 196,
          "inserted": 420, "skipped": 420, "held": 420, "copied": 228, "nothing": 212, "mic-off": 392,
          "model": 380, "rec": 300, "paused": 300, "notes": 220, "notes-ok": 300, "notes-failed": 392}


def pill(s, x, y, kind, words="", h=40, w=None):
    """Draw one pill state at (x, y). Returns its width."""
    w = w or PILL_W[kind]
    r = h / 2
    s.add(f'<g filter="url(#lift)">')
    s.rect(x, y, w, h, C["live-wash"] if kind in ("rec",) else C["tape"], r, C["rule"])
    s.add("</g>")
    cy = y + h / 2
    mx = x + 22
    tx = x + 44
    tb = cy + 5  # text baseline
    bl = y + h - 8  # pill baseline (progress)
    live = kind in ("listen-empty", "listen", "listen-long", "rec")
    if live:
        s.circle(mx, cy, 5, C["live"])
    elif kind in ("nothing",):
        s.circle(mx, cy, 4.5, "none", C["ink-faint"])
    elif kind in ("mic-off", "notes-failed"):
        s.circle(mx, cy, 5, C["danger"])
    elif kind == "model":
        s.circle(mx, cy, 5, C["warn"])
    elif kind == "paused":
        s.circle(mx, cy, 4.5, "none", C["live"])
    else:
        s.circle(mx, cy, 5, C["ink"])

    def progress(frac, label):
        s.text(tx, tb - 2, label, 14, 400, C["ink-muted"])
        s.line(tx, bl, x + w - 22, bl, C["rule"], 2)
        s.line(tx, bl, tx + (x + w - 22 - tx) * frac, bl, C["violet"], 2)

    if kind == "listen-empty":
        s.rect(x + 34, cy - 7, 2, 14, C["violet"], 1)
        s.line(tx, cy, x + w - 18, cy, C["violet"], 2, "6 7")
        s.rect(tx - 2, y + 6, 40, h - 12, "url(#fade)")
    elif kind in ("listen", "listen-long"):
        s.rect(x + 34, cy - 10, 2, 20, C["violet"], 1)
        end = x + w - (64 if kind == "listen-long" else 18)
        s.add(f'<svg x="{tx}" y="{y}" width="{end - tx}" height="{h}" overflow="hidden">'
              f'<text x="{end - tx}" y="{tb - y}" text-anchor="end" font-family="{FONT}" font-size="14" fill="{C["violet"]}">{escape(words)}</text></svg>')
        s.rect(tx - 2, y + 6, 48, h - 12, "url(#fade)")
        if kind == "listen-long":
            s.text(x + w - 18, tb, "0:42", 13, 400, C["ink-muted"], "end", mono=True)
    elif kind == "transcribing":
        progress(0.45, "Transcribing")
    elif kind == "cleaning":
        progress(0.84, "Cleaning up")
    elif kind == "notes":
        progress(0.6, "Writing notes")
    elif kind in ("inserted", "skipped", "copied"):
        stamp = "COPIED" if kind == "copied" else "INSERTED"
        s.icon("check", tx - 2, cy - 8, 16, C["ok"], 2.2)
        s.text(tx + 18, cy + 4, stamp, 11, 700, C["ok"], ls="0.06em")
        sx = tx + 18 + len(stamp) * 8.6 + 10
        if kind == "skipped":
            s.text(sx, tb, "Cleanup skipped, timed out", 13, 400, C["warn"])
        elif kind == "inserted":
            s.add(f'<svg x="{sx}" y="{y}" width="{x + w - 18 - sx}" height="{h}" overflow="hidden">'
                  f'<text x="0" y="{tb - y}" font-family="{FONT}" font-size="14" fill="{C["ink"]}">{escape(words)}</text></svg>')
    elif kind == "held":
        s.text(tx, cy + 4, "HELD", 11, 700, C["ink-muted"], ls="0.06em")
        s.add(f'<svg x="{tx + 44}" y="{y}" width="{w - 44 - 44 - 92}" height="{h}" overflow="hidden">'
              f'<text x="0" y="{tb - y}" font-family="{FONT}" font-size="14" fill="{C["ink"]}">{escape(words)}</text></svg>')
        s.rect(x + w - 92, y + 6, 80, h - 12, C["violet"], (h - 12) / 2)
        s.icon("copy", x + w - 82, cy - 7, 14, C["on-violet"])
        s.text(x + w - 44, tb - 1, "Copy", 13, 600, C["on-violet"], "middle")
    elif kind == "nothing":
        s.text(tx, tb, "Heard nothing", 14, 400, C["ink-muted"])
    elif kind == "mic-off":
        s.text(tx, tb, "Microphone is off for J.O.T", 14, 400, C["ink"])
        s.text(x + w - 18, tb, "Open settings", 13, 600, C["violet"], "end")
    elif kind == "model":
        s.text(tx, tb, "Speech model not downloaded", 14, 400, C["ink"])
        s.text(x + w - 18, tb, "Download", 13, 600, C["violet"], "end")
    elif kind in ("rec", "paused"):
        s.text(tx, tb, "Meeting" if kind == "rec" else "Paused", 14, 600 if kind == "rec" else 400,
               C["live"] if kind == "rec" else C["ink-muted"])
        s.text(tx + 92, tb, "12:04", 14, 400, C["ink"], mono=True)
        for i, ic in enumerate(("pause" if kind == "rec" else "mic", "stop")):
            bx = x + w - 84 + i * 40
            s.circle(bx + 16, cy, 15, C["tape"], C["rule"], 1)
            s.icon(ic, bx + 8, cy - 8, 16, C["ink"])
    elif kind == "notes-ok":
        s.icon("check", tx - 2, cy - 8, 16, C["ok"], 2.2)
        s.text(tx + 18, tb, "Notes ready", 14, 400, C["ink"])
        s.text(x + w - 18, tb, "Open", 13, 600, C["violet"], "end")
    elif kind == "notes-failed":
        s.text(tx, tb, "Notes failed. Audio and transcript kept", 14, 400, C["ink"])
        s.text(x + w - 18, tb, "Retry", 13, 600, C["violet"], "end")
    return w


# ---- frames ------------------------------------------------------------------
def phone(s, x, y, title, caption, w=300, h=640):
    s.text(x, y - 64, title, 15, 600, C["ink"])
    s.para(x, y - 44, caption, w, 12.5)
    s.rect(x, y, w, h, "#2B2E36", 34)
    sx, sy, sw, sh = x + 8, y + 8, w - 16, h - 16
    s.rect(sx, sy, sw, sh, C["bed"], 27)
    s.text(sx + 22, sy + 24, "9:41", 12, 600, C["ink"])
    s.rect(sx + sw / 2 - 10, sy + 12, 20, 20, "#2B2E36", 10)
    s.add(f'<clipPath id="ph{x}{y}"><rect x="{sx}" y="{sy}" width="{sw}" height="{sh}" rx="27"/></clipPath>')
    return sx, sy + 36, sw, sh - 36, f"ph{x}{y}"


def keyboard(s, sx, sy, sw, kh=200):
    s.rect(sx, sy, sw, kh, "#D7DAE2")
    for row in range(4):
        n = (10, 9, 9, 5)[row]
        kw = (sw - 12 - (n - 1) * 5) / n if row < 3 else None
        yy = sy + 12 + row * 44
        if row < 3:
            off = 6 + (0 if row == 0 else (sw - 12 - n * kw - (n - 1) * 5) / 2)
            for i in range(n):
                s.rect(sx + off + i * (kw + 5), yy, kw, 36, "#FFFFFF", 5)
        else:
            s.rect(sx + 6, yy, 46, 36, "#B9BDC8", 5)
            s.rect(sx + 58, yy, sw - 128, 36, "#FFFFFF", 5)
            s.rect(sx + sw - 64, yy, 58, 36, "#B9BDC8", 5)


def chat(s, sx, sy, sw, typed="", focused=True):
    """A synthetic messaging app with an input field above the keyboard."""
    s.rect(sx, sy, sw, 52, C["tape"])
    s.icon("back", sx + 14, sy + 16, 20)
    s.circle(sx + 58, sy + 26, 14, "#C9CFDB")
    s.text(sx + 80, sy + 31, "Priya", 15, 600)
    msgs = [("left", "Can you send the deck before the review?"), ("right", "Yes, give me ten minutes."),
            ("left", "Thanks!")]
    yy = sy + 80
    for side, m in msgs:
        bw = min(sw - 80, len(m) * 7.2 + 24)
        bx = sx + 14 if side == "left" else sx + sw - 14 - bw
        s.rect(bx, yy, bw, 40, C["tape"] if side == "left" else C["violet-wash"], 14)
        s.text(bx + 12, yy + 25, m, 12.5)
        yy += 54
    fy = sy + 292
    s.rect(sx + 10, fy, sw - 64, 44, C["tape"], 22, C["violet"] if focused else C["rule"], 2 if focused else 1)
    if typed:
        s.text(sx + 26, fy + 27, typed, 13.5)
    else:
        s.text(sx + 26, fy + 27, "Message", 13.5, 400, C["ink-muted"])
    if focused:
        cx = sx + 26 + len(typed) * 6.9 + (1 if typed else 0)
        s.line(cx, fy + 13, cx, fy + 31, C["violet"], 1.5)
    s.circle(sx + sw - 28, fy + 22, 20, C["violet"])
    s.icon("send", sx + sw - 37, fy + 13, 18, C["on-violet"])
    keyboard(s, sx, fy + 58, sw)
    return fy


def fab(s, cx, cy, state="rest"):
    """The Android floating button: 56dp disc, edge-snapped."""
    s.add('<g filter="url(#lift)">')
    if state == "live":
        s.circle(cx, cy, 28, C["live-wash"], C["live"], 2)
    else:
        s.circle(cx, cy, 28, C["tape"], C["rule"], 1)
    s.add("</g>")
    if state == "live":
        s.icon("mic", cx - 11, cy - 11, 22, C["live"])
        s.circle(cx + 15, cy - 15, 5, C["live"], C["tape"], 2)
    else:
        s.icon("mic", cx - 11, cy - 11, 22, C["ink"])


def window(s, x, y, w, h, title="J.O.T"):
    s.add('<g filter="url(#lift)">')
    s.rect(x, y, w, h, C["tape"], 8, C["rule"])
    s.add("</g>")
    s.text(x + 16, y + 21, title, 12, 400, C["ink-muted"])
    for i, g in enumerate(("−", "□", "×")):
        s.text(x + w - 112 + i * 40, y + 21, g, 13, 400, C["ink-muted"], "middle")
    return x, y + 32, w, h - 32


NAV = [("clock", "History"), ("book", "Dictionary"), ("snippet", "Snippets"), ("style", "Styles"),
       ("people", "Meetings"), ("gear", "Settings")]


def sidebar(s, x, y, h, active, w=216):
    s.rect(x, y, w, h, C["tape-sunk"])
    s.line(x + w, y, x + w, y + h, C["rule"])
    s.text(x + 24, y + 40, "J.O.T", 18, 700, C["ink"], ls="0.02em")
    for i, (ic, label) in enumerate(NAV):
        iy = y + 72 + i * 44
        if label == active:
            s.rect(x + 10, iy, w - 20, 36, C["violet-wash"], 4)
            s.rect(x + 10, iy + 10, 3, 16, C["violet"], 1.5)
        s.icon(ic, x + 26, iy + 8, 20, C["violet"] if label == active else C["ink"])
        s.text(x + 58, iy + 23, label, 14, 600 if label == active else 400)
    s.icon("lock", x + 24, y + h - 42, 16, C["ink-muted"])
    s.text(x + 46, y + h - 29, "Stored on this PC only", 12, 400, C["ink-muted"])
    return x + w


def fold(s, x, y, w, label):
    s.text(x, y, label, 13, 600, C["ink-muted"])
    s.line(x + len(label) * 7.4 + 12, y - 4, x + w, y - 4, C["fold"])


# ================================================================================
def sheet_dictation_windows():
    s = Sheet(1600, 1700, "Dictation on Windows: the pill",
              "Hold F8, speak, release. Every state the spec names, at 1:1. Synthetic text.")
    # context: a desktop at half scale
    X, Y = 64, 150
    s.rect(X, Y, 720, 405, "#D9DEE8", 10)
    s.add(f'<g transform="translate({X} {Y}) scale(0.5)">')
    s.rect(120, 60, 1200, 620, C["tape"], 8, C["rule"])
    s.text(150, 100, "Re: launch checklist", 26, 600)
    for i in range(6):
        s.rect(150, 140 + i * 40, 900 - (i % 3) * 140, 14, "#E3E6EE", 7)
    s.rect(150, 420, 1140, 200, C["tape"], 6, C["violet"], 2)
    s.text(172, 462, "Hi team, the Windows build is ready for", 26)
    s.line(650, 440, 650, 472, C["violet"], 2)
    s.rect(0, 770, 1440, 40, "#C9CED9")
    pill(s, 720 - 170, 770 - 24 - 40, "listen", "the Windows build is ready for review on Friday")
    s.add("</g>")
    s.line(X + 464, Y + 372, X + 464, Y + 385, C["violet"], 1)
    s.text(X + 470, Y + 377, "24 px above the taskbar", 11, 400, C["ink"])
    nx = 840
    s.note(nx, Y + 10, "Where it sits",
           "Bottom-centre of the monitor with the focused window, 24 px above the taskbar. It never follows the caret: "
           "that would mean reading other apps, and J.O.T promises not to. It never takes focus or covers the insertion point.", 640)
    s.note(nx, Y + 120, "When it appears",
           "On key-down, before any audio arrives: the tape starts feeding at once. A second press while a take is running cancels "
           "that take and starts a new one; the new pill replaces the old one in place.", 640)
    s.note(nx, Y + 230, "How it reads",
           "Red mouth dot = microphone live. Violet words = being taken down. Ink words = settled. The baseline under the words "
           "turns into progress. Narrator reads each state change from a polite live region.", 640)
    s.note(nx, Y + 340, "Width",
           "Only as wide as its content: 176 at rest states, up to 420. Width changes use the snap spring and start from the current width.", 640)

    rows = [
        ("Listening", "F8 down, no words yet", "listen-empty", "",
         "The tape feeds as soon as the key is down: dashes move right to left at a speed that follows the mic level. The violet tick by the dot is the level."),
        ("Listening, words", "Partials arriving", "listen", "send the deck to Priya by Friday",
         "Newest words enter on the right and push older ones left into the fade. Head-truncated, never wraps."),
        ("Long take", "After 20 s", "listen-long", "and the Windows numbers from the last two weeks",
         "Elapsed time appears at 20 s, in tabular numerals, so a long take shows it is still being heard."),
        ("Transcribing", "F8 up", "transcribing", "",
         "Dot turns ink: the mic is off. The baseline fills to 45% while the model finishes."),
        ("Cleaning up", "Only if cleanup is on", "cleaning", "",
         "Fills to 84%. Says where it runs on hover: 'On this PC' or the provider name."),
        ("Inserted", "Text typed into the field", "inserted", "…send the deck to Priya by Friday.",
         "Stamp plus the tail of what was typed, so a wrong word can be caught without looking away. Leaves after 1.4 s."),
        ("Inserted, cleanup skipped", "Cleanup failed or timed out", "skipped", "",
         "The resolved transcript was typed. The note says why cleanup didn't run."),
        ("Held for Copy", "Field changed, secure, or unverifiable", "held", "send the deck to Priya by Friday.",
         "Nothing was typed. The text waits here with Copy and stays until copied, dismissed (Esc) or replaced by a new take. History waits for the copy."),
        ("Copied", "Copy pressed", "copied", "", "Now it is written to history. Leaves after 1.4 s."),
        ("Heard nothing", "Empty transcript", "nothing", "",
         "Not an error. Hollow dot, no sound, nothing inserted or stored. Leaves after 2.4 s."),
        ("Microphone off", "Permission denied", "mic-off", "",
         "Nothing recorded. 'Open settings' opens Privacy & security > Microphone. Stays 6 s, or while hovered."),
        ("Model missing", "No verified speech model", "model", "",
         "A take can't start. 'Download' opens the first-launch download window."),
    ]
    y0 = 640
    s.text(64, y0 - 24, "State", 13, 600, C["ink-muted"])
    s.text(400, y0 - 24, "Pill (1:1)", 13, 600, C["ink-muted"])
    s.text(900, y0 - 24, "Behaviour", 13, 600, C["ink-muted"])
    for i, (name, trig, kind, words, body) in enumerate(rows):
        yy = y0 + i * 86
        s.line(64, yy - 8, 1536, yy - 8, C["rule"])
        s.text(64, yy + 22, name, 15, 600)
        s.text(64, yy + 42, trig, 13, 400, C["ink-muted"])
        pill(s, 400, yy + 8, kind, words)
        s.para(900, yy + 22, body, 620, 13)
    return s


def sheet_dictation_android():
    s = Sheet(1820, 940, "Dictation on Android: the floating button",
              "Shows only while a text field is focused, like a keyboard. Hold, speak, release. Synthetic chat.")
    xs = [64 + i * 344 for i in range(5)]
    # 1 rest
    sx, sy, sw, sh, cp = phone(s, xs[0], 230, "1. Field focused", "Button appears on the right edge, vertically centred. Drag to move it; it snaps to the nearest edge and remembers.")
    s.add(f'<g clip-path="url(#{cp})">'); chat(s, sx, sy, sw)
    fab(s, sx + sw - 36, sy + 200); s.add("</g>")
    # 2 live
    sx, sy, sw, sh, cp = phone(s, xs[1], 230, "2. Hold to talk", "Press = live. The pill grows out of the button to the left (container transform). Release to finish.")
    s.add(f'<g clip-path="url(#{cp})">'); chat(s, sx, sy, sw)
    pill(s, sx + 8, sy + 176, "listen", "the Windows numbers are in the deck", h=48, w=sw - 80)
    fab(s, sx + sw - 36, sy + 200, "live"); s.add("</g>")
    # 3 inserted
    sx, sy, sw, sh, cp = phone(s, xs[2], 230, "3. Inserted", "The service types the final text into the field without reading it first. Then the pill folds back.")
    s.add(f'<g clip-path="url(#{cp})">'); chat(s, sx, sy, sw, "The Windows numbers are in…")
    pill(s, sx + 8, sy + 176, "inserted", "", h=48, w=sw - 80)
    fab(s, sx + sw - 36, sy + 200); s.add("</g>")
    # 4 held
    sx, sy, sw, sh, cp = phone(s, xs[3], 230, "4. Couldn't type", "The field changed or refused the text. It waits with Copy. History waits for the copy.")
    s.add(f'<g clip-path="url(#{cp})">'); chat(s, sx, sy, sw)
    pill(s, sx + 8, sy + 176, "held", "The Windows numbers are…", h=48, w=sw - 80)
    fab(s, sx + sw - 36, sy + 200); s.add("</g>")
    # 5 service off: J.O.T app home
    sx, sy, sw, sh, cp = phone(s, xs[4], 230, "5. Typing is off", "If the service is off there is no button. J.O.T's own screen says so and reopens the disclosure.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 20, sy + 44, "J.O.T", 24, 700)
    s.rect(sx + 14, sy + 76, sw - 28, 180, C["tape"], 16, C["rule"])
    s.circle(sx + 38, sy + 106, 6, "none", C["ink-faint"])
    s.text(sx + 54, sy + 111, "Typing is off", 16, 600)
    s.para(sx + 32, sy + 140, "J.O.T can't type into other apps until its accessibility service is on.", sw - 64, 13.5)
    s.mbutton(sx + 32, sy + 196, "Turn on typing")
    s.rect(sx + 14, sy + 272, sw - 28, 64, C["tape"], 16, C["rule"])
    s.text(sx + 32, sy + 300, "Microphone", 14, 600); s.text(sx + sw - 32, sy + 300, "Allowed", 13, 400, C["ok"], "end")
    s.text(sx + 32, sy + 322, "Cleanup", 13, 400, C["ink-muted"]); s.text(sx + sw - 32, sy + 322, "Off", 13, 400, C["ink-muted"], "end")
    s.add("</g>")
    s.note(64, 900, "Touch and access",
           "56 dp button, 48 dp pill. TalkBack: the button is 'J.O.T dictation, hold to talk'; state changes are announced. Idle 3 s → 72% opacity. "
           "The overlay never takes focus, so the keyboard stays up.", 1600)
    return s


def sheet_onboarding():
    s = Sheet(1820, 940, "Android onboarding",
              "Disclosure first. Each screen asks for one thing and says why. Back always works.")
    xs = [64 + i * 344 for i in range(5)]
    # 1 disclosure
    sx, sy, sw, sh, cp = phone(s, xs[0], 230, "1. Disclosure", "Shown before the service can be turned on. Plain facts, no persuasion.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "J.O.T types what", 24, 600); s.text(sx + 22, sy + 82, "you say", 24, 600)
    facts = [("check", "Types into the field you are using."),
             ("lock", "Does not read that field, the screen, or your messages."),
             ("mic", "Listens only while you hold the button. Audio is dropped when you let go."),
             ("gear", "Asks Android for on-device speech first.")]
    yy = sy + 124
    for ic, t in facts:
        s.icon(ic, sx + 22, yy - 15, 20, C["violet"])
        yy = s.para(sx + 54, yy, t, sw - 80, 14, C["ink"]) + 12
    s.text(sx + 22, yy + 8, "Read the privacy notes", 13.5, 600, C["violet"])
    s.mbutton(sx + 22, sy + sh - 128, "Accept and continue", w=sw - 44)
    s.mbutton(sx + 22, sy + sh - 78, "Not now", "text", w=sw - 44)
    s.add("</g>")
    # 2 microphone
    sx, sy, sw, sh, cp = phone(s, xs[1], 230, "2. Microphone", "J.O.T's reason comes first; then Android's own dialog.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "Allow the microphone", 22, 600)
    s.para(sx + 22, sy + 84, "J.O.T hears you only while you hold the button. Nothing is recorded to storage.", sw - 44, 14)
    s.rect(sx, sy, sw, sh, "#000000", extra='opacity="0.32"')
    s.rect(sx + 20, sy + 170, sw - 40, 250, C["tape"], 28)
    s.icon("mic", sx + sw / 2 - 12, sy + 192, 24, C["violet"])
    s.para(sx + 44, sy + 248, "Allow J.O.T to record audio?", sw - 88, 17, C["ink"], 24)
    for i, t in enumerate(("While using the app", "Only this time", "Don't allow")):
        s.rect(sx + 36, sy + 296 + i * 40, sw - 72, 34, C["violet-wash"] if i == 0 else C["tape"], 17)
        s.text(sx + sw / 2, sy + 318 + i * 40, t, 13.5, 600, C["violet"], "middle")
    s.text(sx + sw / 2, sy + 446, "Android system dialog", 11, 400, C["tape"], "middle")
    s.add("</g>")
    # 3 accessibility
    sx, sy, sw, sh, cp = phone(s, xs[2], 230, "3. Turn on typing", "Steps match Android's own labels. The status updates when the user comes back.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "Turn on J.O.T typing", 22, 600)
    s.rect(sx + 22, sy + 74, 92, 28, C["tape"], 8, C["fold"])
    s.circle(sx + 38, sy + 88, 4.5, "none", C["ink-faint"])
    s.text(sx + 50, sy + 93, "Typing off", 12.5, 600, C["ink-muted"])
    steps = ["Open Accessibility settings", "Choose Installed apps, then J.O.T", "Turn on Use J.O.T"]
    for i, t in enumerate(steps):
        yy = sy + 140 + i * 64
        s.circle(sx + 36, yy, 14, C["violet-wash"])
        s.text(sx + 36, yy + 5, str(i + 1), 13, 700, C["violet"], "middle")
        s.para(sx + 62, yy + 5, t, sw - 90, 14, C["ink"])
    s.mbutton(sx + 22, sy + sh - 78, "Open accessibility settings", w=sw - 44)
    s.add("</g>")
    # 4 practice
    sx, sy, sw, sh, cp = phone(s, xs[3], 230, "4. Try it here", "A fixture field inside J.O.T. Nothing typed here is stored.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "Try it here", 22, 600)
    s.para(sx + 22, sy + 84, "Hold the button, say “testing one two three”, then let go.", sw - 44, 14)
    s.rect(sx + 22, sy + 150, sw - 44, 96, C["tape"], 12, C["violet"], 2)
    s.line(sx + 38, sy + 168, sx + 38, sy + 188, C["violet"], 1.5)
    fab(s, sx + sw - 36, sy + 210)
    keyboard(s, sx, sy + sh - 200, sw)
    s.add("</g>")
    # 5 done
    sx, sy, sw, sh, cp = phone(s, xs[4], 230, "5. Set", "A summary of what was granted. Cleanup stays off until chosen.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "You're set", 24, 600)
    rows = [("Microphone", "Allowed", C["ok"]), ("Typing", "On", C["ok"]), ("Cleanup", "Off", C["ink-muted"])]
    for i, (k, v, col) in enumerate(rows):
        yy = sy + 96 + i * 56
        s.rect(sx + 14, yy, sw - 28, 48, C["tape"], 12, C["rule"])
        s.text(sx + 32, yy + 30, k, 14, 600)
        s.text(sx + sw - 32, yy + 30, v, 14, 400, col, "end")
    s.para(sx + 22, sy + 290, "Cleanup can tidy punctuation and phrasing. Choose where it runs in Settings; until then the transcript is typed as heard.", sw - 44, 13)
    s.mbutton(sx + 22, sy + sh - 78, "Open Library", w=sw - 44)
    s.add("</g>")
    return s


HISTORY = [
    ("09:41", "Outlook", "Hi team, the Windows build is ready for review on Friday. Notes are in the deck.", 12, "INSERTED"),
    ("09:37", "Slack", "on my way, two minutes", 3, "INSERTED"),
    ("09:20", "Visual Studio Code", "todo handle the empty transcript before insert", 5, "INSERTED"),
    ("09:02", "Chrome", "best mechanical keyboard for rsi", 4, "COPIED"),
    ("08:55", "Word", "The pill sits bottom-centre, twenty-four pixels above the taskbar, and never takes focus.", 9, "INSERTED"),
]


def sheet_library_windows():
    s = Sheet(1480, 1000, "Library on Windows: History",
              "A separate window. History is a tape: one strip per take, a fold between days. Synthetic history.")
    cx, cy, cw, ch = window(s, 64, 140, 1280, 800)
    x0 = sidebar(s, cx, cy, ch, "History")
    X = x0 + 40
    R = cx + cw - 40
    s.text(X, cy + 56, "History", 24, 600)
    s.rect(R - 280, cy + 30, 280, 34, C["tape-sunk"], 4, C["rule"])
    s.icon("search", R - 268, cy + 38, 18, C["ink-muted"])
    s.text(R - 242, cy + 52, "Search history", 13.5, 400, C["ink-muted"])
    s.text(X, cy + 126, "1,284", 40, 600)
    s.text(X + 122, cy + 126, "words today", 15, 400, C["ink-muted"])
    s.text(X + 240, cy + 126, "38 takes · 9 min speaking", 13, 400, C["ink-muted"], mono=True)
    fold(s, X, cy + 176, R - X, "Today")
    yy = cy + 192
    for i, (t, app, text, secs, stamp) in enumerate(HISTORY):
        sel = i == 0
        hh = 104 if sel else 60
        s.rect(X, yy, R - X, hh, C["violet-wash"] if sel else C["tape"], 12, C["violet"] if sel else C["rule"])
        s.text(X + 18, yy + 26, t, 13, 400, C["ink-muted"], mono=True)
        s.text(X + 86, yy + 26, app, 13, 600, C["ink"])
        s.add(f'<svg x="{X + 86}" y="{yy + 32}" width="{R - X - 330}" height="24" overflow="hidden">'
              f'<text x="0" y="17" font-family="{FONT}" font-size="14.5" fill="{C["ink"]}">{escape(text)}</text></svg>')
        bar = secs * 8
        s.rect(R - 220, yy + 20, 96, 4, C["rule"], 2)
        s.rect(R - 220, yy + 20, bar, 4, C["ink-faint"] if not sel else C["violet"], 2)
        s.text(R - 112, yy + 26, f"0:{secs:02d}", 12.5, 400, C["ink-muted"], mono=True)
        s.text(R - 18, yy + 26, stamp, 11, 700, C["ok"], "end", ls="0.06em")
        if sel:
            s.button(X + 86, yy + 62, "Copy", "filled", icon="copy")
            s.button(X + 186, yy + 62, "Delete", "outline", icon="trash")
            s.text(X + 290, yy + 83, "Typed into Outlook. Cleanup: off.", 12.5, 400, C["ink-muted"])
        yy += hh + 8
    fold(s, X, yy + 30, R - X, "Yesterday")
    yy += 46
    s.rect(X, yy, R - X, 60, C["tape"], 12, C["rule"])
    s.text(X + 18, yy + 26, "17:12", 13, 400, C["ink-muted"], mono=True)
    s.text(X + 86, yy + 26, "Teams", 13, 600)
    s.text(X + 86, yy + 48, "Sounds good, let's keep the hotkey on F8 for now.", 14.5)
    s.para(X, cy + ch - 40, "History is written only after text is typed or copied. Cancelled and empty takes are never stored.", 700, 12.5)
    s.text(R, cy + ch - 40, "Delete all history", 13, 600, C["danger"], "end")
    return s


def section_window(s, x, y, w, h, active, title, caption):
    cx, cy, cw, ch = window(s, x, y, w, h)
    x0 = sidebar(s, cx, cy, ch, active, 176)
    X = x0 + 32
    s.text(X, cy + 50, title, 22, 600)
    s.para(X, cy + 76, caption, cx + cw - X - 32, 13)
    return X, cy + 112, cx + cw - 32, cy + ch


def sheet_library_sections():
    s = Sheet(1700, 1240, "Library on Windows: Dictionary, Snippets, Styles, Settings",
              "The same window, other sections. Synthetic entries.")
    W, H = 768, 520
    # Dictionary
    X, Y, R, B = section_window(s, 64, 150, W, H, "Dictionary", "Dictionary",
                                "Words J.O.T should spell your way. They bias recognition and fix spelling.")
    s.rect(X, Y, R - X - 84, 34, C["tape-sunk"], 4, C["rule"])
    s.text(X + 12, Y + 22, "Add a word or name", 13.5, 400, C["ink-muted"])
    s.button(R - 72, Y + 1, "Add", "filled", w=72)
    words = [("Priya Raghavan", "name"), ("WinUI", "product"), ("Kubernetes", ""), ("J.O.T", "said as 'jot'"),
             ("gRPC", ""), ("Sancheti", "name")]
    for i, (wd, n) in enumerate(words):
        yy = Y + 52 + i * 46
        s.line(X, yy + 40, R, yy + 40, C["rule"])
        s.text(X + 4, yy + 26, wd, 14.5, 600 if i == 0 else 400)
        if n:
            s.text(X + 220, yy + 26, n, 13, 400, C["ink-muted"])
        s.icon("trash", R - 22, yy + 12, 18, C["ink-muted"])
    # Snippets
    X, Y, R, B = section_window(s, 64 + W + 32, 150, W, H, "Snippets", "Snippets",
                                "When a whole take matches a phrase, J.O.T types the expansion instead. Style and cleanup are skipped.")
    s.text(X, Y + 14, "When you say", 12.5, 600, C["ink-muted"])
    s.text(X + 200, Y + 14, "J.O.T types", 12.5, 600, C["ink-muted"])
    snips = [("my address", "221 Example Street, Springfield"), ("sign off", "Thanks, Sam"),
             ("standup", "Yesterday: · Today: · Blockers:"), ("meeting link", "https://meet.example.com/sam")]
    for i, (k, v) in enumerate(snips):
        yy = Y + 28 + i * 58
        s.rect(X, yy, R - X, 50, C["tape"], 12, C["rule"])
        s.text(X + 16, yy + 30, f"“{k}”", 14.5, 600)
        s.text(X + 200, yy + 30, v, 14)
    s.button(X, Y + 268, "New snippet", "outline", icon="plus")
    # Styles
    X, Y, R, B = section_window(s, 64, 150 + H + 40, W, H, "Styles", "Styles",
                                "How text is shaped per app. Recorded on every take; applied only when cleanup is on.")
    apps = [("S", "Slack", "Casual: lowercase start, no full stop at the end", "212"),
            ("O", "Outlook", "Formal: full sentences, capitalised", "96"),
            ("V", "Visual Studio Code", "Exact: words only, no punctuation changes", "41"),
            ("·", "Everything else", "As spoken", "935")]
    for i, (ini, app, n, cnt) in enumerate(apps):
        yy = Y + 4 + i * 74
        s.rect(X, yy, R - X, 64, C["tape"], 12, C["rule"])
        s.rect(X + 14, yy + 14, 36, 36, C["tape-sunk"], 8, C["rule"])
        s.text(X + 32, yy + 38, ini, 15, 700, C["ink-muted"], "middle")
        s.text(X + 64, yy + 28, app, 14.5, 600)
        s.text(X + 64, yy + 48, n, 13, 400, C["ink-muted"])
        s.text(R - 16, yy + 28, cnt, 13, 400, C["ink"], "end", mono=True)
        s.text(R - 16, yy + 48, "takes", 12, 400, C["ink-muted"], "end")
    # Settings
    X, Y, R, B = section_window(s, 64 + W + 32, 150 + H + 40, W, H, "Settings", "Settings",
                                "Each choice says what leaves this PC, at the moment you make it.")
    s.text(X, Y + 12, "Cleanup", 16, 600)
    opts = [("Off", "Text is typed as heard. Nothing is sent.", True),
            ("On this PC", "A local model tidies the text. Nothing leaves this PC.", False),
            ("Cloud, with your key", "Sends the transcript text to the provider you choose. Never audio.", False),
            ("Self-hosted or enterprise", "Sends the transcript text to the address you save. Never audio.", False)]
    for i, (k, v, on) in enumerate(opts):
        yy = Y + 28 + i * 52
        s.circle(X + 10, yy + 14, 8, C["tape"], C["violet"] if on else C["ink-faint"], 1.5)
        if on:
            s.circle(X + 10, yy + 14, 4, C["violet"])
        s.text(X + 30, yy + 19, k, 14.5, 600 if on else 400)
        s.text(X + 30, yy + 39, v, 12.5, 400, C["ink-muted"])
    yy = Y + 250
    s.line(X, yy, R, yy, C["fold"])
    s.text(X, yy + 32, "Hold to talk", 14.5); s.rect(R - 140, yy + 12, 50, 28, C["tape-sunk"], 4, C["rule"])
    s.text(R - 115, yy + 31, "F8", 13, 600, C["ink"], "middle"); s.text(R, yy + 31, "Change", 13, 600, C["violet"], "end")
    s.text(X, yy + 72, "Speech model", 14.5)
    s.text(X + 140, yy + 72, "ggml-small · 488 MB · verified", 13, 400, C["ink-muted"], mono=True)
    s.text(R, yy + 72, "Change", 13, 600, C["violet"], "end")
    s.text(X, yy + 112, "Delete everything", 14.5, 600, C["danger"])
    s.text(X + 150, yy + 112, "History, dictionary, snippets, styles, meetings", 12.5, 400, C["ink-muted"])
    return s


def sheet_library_android():
    s = Sheet(1480, 940, "Library on Android",
              "Material 3: top app bar, navigation bar, one FAB where there is one primary action. Synthetic entries.")
    xs = [64 + i * 344 for i in range(4)]

    def navbar(sx, sy, sw, sh, active):
        y = sy + sh - 72
        s.rect(sx, y, sw, 72, C["tape-sunk"])
        items = [("clock", "History"), ("book", "Words"), ("snippet", "Snippets"), ("people", "Meetings"), ("gear", "Settings")]
        for i, (ic, lab) in enumerate(items):
            cx = sx + sw / 10 + i * sw / 5
            if lab == active:
                s.rect(cx - 26, y + 10, 52, 30, C["violet-wash"], 15)
            s.icon(ic, cx - 10, y + 15, 20, C["violet"] if lab == active else C["ink"])
            s.text(cx, y + 58, lab, 11, 600 if lab == active else 400, C["ink"], "middle")

    sx, sy, sw, sh, cp = phone(s, xs[0], 230, "History", "Folds between days. Tap a take to copy or delete it.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 18, sy + 40, "History", 22, 600); s.icon("search", sx + sw - 42, sy + 22, 22)
    s.text(sx + 18, sy + 84, "1,284", 28, 600); s.text(sx + 104, sy + 84, "words today", 13, 400, C["ink-muted"])
    fold(s, sx + 18, sy + 120, sw - 36, "Today")
    for i, (t, app, text, secs, stamp) in enumerate(HISTORY[:4]):
        yy = sy + 134 + i * 104
        s.rect(sx + 12, yy, sw - 24, 96, C["tape"], 12, C["rule"])
        s.text(sx + 26, yy + 24, app, 12.5, 600); s.text(sx + sw - 26, yy + 24, t, 12, 400, C["ink-muted"], "end", mono=True)
        s.para(sx + 26, yy + 46, text, sw - 52, 13.5, C["ink"], 19)
    navbar(sx, sy, sw, sh, "History"); s.add("</g>")

    sx, sy, sw, sh, cp = phone(s, xs[1], 230, "Dictionary", "One FAB: add a word. Swipe or the overflow deletes.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 18, sy + 40, "Dictionary", 22, 600)
    for i, (wd, n) in enumerate([("Priya Raghavan", "name"), ("WinUI", "product"), ("Kubernetes", ""), ("J.O.T", "said as 'jot'"), ("gRPC", "")]):
        yy = sy + 70 + i * 64
        s.text(sx + 18, yy + 26, wd, 15.5)
        if n:
            s.text(sx + 18, yy + 46, n, 12.5, 400, C["ink-muted"])
        s.icon("more", sx + sw - 38, yy + 16, 20, C["ink-muted"])
        s.line(sx + 18, yy + 60, sx + sw - 18, yy + 60, C["rule"])
    s.rect(sx + sw - 156, sy + sh - 150, 138, 56, C["violet-wash"], 16)
    s.icon("plus", sx + sw - 140, sy + sh - 132, 20, C["ink"]); s.text(sx + sw - 112, sy + sh - 116, "Add word", 14, 600)
    navbar(sx, sy, sw, sh, "Words"); s.add("</g>")

    sx, sy, sw, sh, cp = phone(s, xs[2], 230, "Settings › Cleanup", "Radio list; each option's supporting text says what leaves the phone.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.icon("back", sx + 16, sy + 22, 22); s.text(sx + 52, sy + 40, "Cleanup", 22, 600)
    opts = [("Off", "Typed as heard. Nothing is sent.", True), ("On this phone", "Nothing leaves the phone.", False),
            ("Cloud, with your key", "Sends text, never audio.", False), ("Self-hosted", "Sends text to your address.", False),
            ("Enterprise", "Sends text to your organisation.", False)]
    for i, (k, v, on) in enumerate(opts):
        yy = sy + 76 + i * 70
        s.circle(sx + 34, yy + 22, 10, C["bed"], C["violet"] if on else C["ink-muted"], 2)
        if on:
            s.circle(sx + 34, yy + 22, 5, C["violet"])
        s.text(sx + 62, yy + 22, k, 15.5)
        s.text(sx + 62, yy + 44, v, 13, 400, C["ink-muted"])
    navbar(sx, sy, sw, sh, "Settings"); s.add("</g>")

    sx, sy, sw, sh, cp = phone(s, xs[3], 230, "Delete all history", "M3 dialog: it interrupts because it can't be undone.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 18, sy + 40, "History", 22, 600)
    s.rect(sx, sy, sw, sh, "#000000", extra='opacity="0.32"')
    s.rect(sx + 18, sy + 170, sw - 36, 226, C["tape"], 28)
    s.icon("trash", sx + sw / 2 - 12, sy + 194, 24, C["danger"])
    s.text(sx + sw / 2, sy + 250, "Delete all history?", 20, 600, C["ink"], "middle")
    s.para(sx + 42, sy + 282, "This removes 1,284 takes from this phone. It can't be undone.", sw - 84, 13.5)
    s.text(sx + sw - 140, sy + 372, "Cancel", 14, 600, C["violet"], "end")
    s.text(sx + sw - 46, sy + 372, "Delete", 14, 600, C["danger"], "end")
    navbar(sx, sy, sw, sh, "History"); s.add("</g>")
    return s


def sheet_meetings():
    s = Sheet(1600, 1180, "Meetings",
              "Started only from an explicit control. The recording state is visible the whole time. Synthetic meeting.")
    states = [("Recording", "rec"), ("Paused", "paused"), ("Writing notes", "notes"), ("Notes ready", "notes-ok"),
              ("Notes failed", "notes-failed")]
    x = 64
    for i, (lab, k) in enumerate(states):
        col, row = i % 3, i // 3
        xx, yy = 64 + col * 500, 160 + row * 90
        s.text(xx, yy, lab, 13, 600, C["ink-muted"])
        pill(s, xx, yy + 14, k)
    s.para(64, 380, "The meeting pill uses the same tape but a red-washed body while audio is being kept, so it can't be mistaken for a dictation take. It stays on screen for the whole meeting. Pause stops capture (hollow red dot). Stop: transcript first, then notes. If notes fail, nothing is lost and Retry runs the notes again without recording again.", 1400, 13.5)

    cx, cy, cw, ch = window(s, 64, 460, 1472, 680)
    x0 = sidebar(s, cx, cy, ch, "Meetings")
    # list column
    s.rect(x0, cy, 300, ch, C["tape"])
    s.line(x0 + 300, cy, x0 + 300, cy + ch, C["rule"])
    s.text(x0 + 24, cy + 50, "Meetings", 22, 600)
    s.button(x0 + 24, cy + 70, "Start meeting", "filled", icon="mic", w=252)
    s.text(x0 + 24, cy + 128, "Audio is kept only for meetings you start.", 12, 400, C["ink-muted"])
    ms = [("Design review", "Today 14:00", "42:18", True), ("Weekly sync", "Mon 10:00", "31:05", False), ("1:1 with Priya", "Fri 16:30", "24:40", False)]
    for i, (t, d, dur, sel) in enumerate(ms):
        yy = cy + 150 + i * 70
        s.rect(x0 + 12, yy, 276, 62, C["violet-wash"] if sel else C["tape"], 12, C["violet"] if sel else C["rule"])
        s.text(x0 + 28, yy + 26, t, 14.5, 600)
        s.text(x0 + 28, yy + 47, d, 12.5, 400, C["ink-muted"])
        s.text(x0 + 272, yy + 26, dur, 12.5, 400, C["ink-muted"], "end", mono=True)
    # detail
    X, R = x0 + 340, cx + cw - 40
    s.text(X, cy + 56, "Design review", 24, 600)
    s.text(X, cy + 82, "Today, 14:00 to 14:42", 13, 400, C["ink-muted"])
    s.text(R, cy + 66, "42:18", 40, 600, C["ink"], "end")
    s.rect(X, cy + 104, R - X, 52, C["danger-wash"], 12)
    s.circle(X + 22, cy + 130, 5, C["danger"])
    s.text(X + 38, cy + 135, "Notes couldn't be written. The audio and the transcript are kept.", 14)
    s.button(R - 120, cy + 114, "Retry notes", "filled", icon="retry", w=108)
    s.rect(X, cy + 172, R - X, 40, C["tape-sunk"], 12)
    s.icon("lock", X + 14, cy + 184, 16, C["ink-muted"])
    s.text(X + 38, cy + 197, "Audio on this PC · 38 MB", 13, 400, C["ink"], mono=True)
    s.text(R - 16, cy + 197, "Delete audio", 13, 600, C["danger"], "end")
    s.text(X, cy + 250, "Notes", 14, 400, C["ink-muted"])
    s.text(X + 70, cy + 250, "Transcript", 14, 600, C["violet"])
    s.line(X + 70, cy + 260, X + 146, cy + 260, C["violet"], 2)
    s.line(X, cy + 261, R, cy + 261, C["rule"])
    lines = [("00:00", "Sam", "Let's start with the pill. It moved to the bottom centre last week."),
             ("00:42", "Priya", "Does it ever cover the caret? That was the complaint on the Mac build."),
             ("01:05", "Sam", "No. It sits above the taskbar and never follows the caret."),
             ("01:31", "Priya", "Good. And the Android button only shows while a field is focused?"),
             ("01:48", "Sam", "Yes, like a keyboard. It goes away when you leave the field.")]
    for i, (t, who, line) in enumerate(lines):
        yy = cy + 298 + i * 58
        s.text(X, yy, t, 12.5, 400, C["ink-muted"], mono=True)
        s.text(X + 64, yy, who, 13, 600)
        s.text(X + 64, yy + 22, line, 14.5)
    return s


def sheet_model():
    s = Sheet(1480, 1180, "First launch: the speech model",
              "Windows. A take can't start until a model is downloaded and its SHA-256 matches. Sizes are ggml model files.")
    cards = []
    W, H, G = 432, 440, 24

    def card(i, title, cap):
        col, row = i % 3, i // 3
        x, y = 64 + col * (W + G), 160 + row * (H + 80)
        s.text(x, y - 16, title, 14, 600, C["ink-muted"])
        cx, cy, cw, ch = window(s, x, y, W, H)
        return cx + 28, cy + 20, cx + cw - 28, cy + ch - 24

    X, Y, R, B = card(0, "1. Choose", "")
    s.text(X, Y + 30, "Download the speech model", 20, 600)
    y2 = s.para(X, Y + 58, "Speech runs on this PC after this one download. Audio never leaves it.", R - X, 13.5)
    for i, (n, size, note, on) in enumerate([("Small", "488 MB", "Recommended. Best accuracy.", True),
                                            ("Base", "148 MB", "Faster on older PCs.", False),
                                            ("Tiny", "78 MB", "Fastest, least accurate.", False)]):
        yy = y2 + 8 + i * 56
        s.rect(X, yy, R - X, 48, C["violet-wash"] if on else C["tape"], 8, C["violet"] if on else C["rule"])
        s.circle(X + 20, yy + 24, 7, C["tape"], C["violet"] if on else C["ink-faint"], 1.5)
        if on:
            s.circle(X + 20, yy + 24, 3.5, C["violet"])
        s.text(X + 38, yy + 21, n, 14, 600); s.text(X + 38, yy + 38, note, 12, 400, C["ink-muted"])
        s.text(R - 14, yy + 29, size, 12.5, 400, C["ink"], "end", mono=True)
    s.button(R - 110, B - 34, "Download", "filled", icon="download", w=110)

    X, Y, R, B = card(1, "2. Downloading", "")
    s.text(X, Y + 30, "Downloading Small", 20, 600)
    s.text(X, Y + 112, "62%", 40, 600)
    s.text(R, Y + 112, "302 of 488 MB", 13, 400, C["ink-muted"], "end", mono=True)
    s.line(X, Y + 134, R, Y + 134, C["rule"], 2); s.line(X, Y + 134, X + (R - X) * 0.62, Y + 134, C["violet"], 2)
    s.text(X, Y + 164, "About 1 minute left", 13, 400, C["ink-muted"])
    s.para(X, Y + 210, "You can close this window; the download keeps going and resumes if the connection drops.", R - X, 13)
    s.button(R - 84, B - 34, "Cancel", "outline", w=84)

    X, Y, R, B = card(2, "3. Verifying", "")
    s.text(X, Y + 30, "Checking the file", 20, 600)
    s.para(X, Y + 58, "Comparing its SHA-256 with the published value before J.O.T loads it.", R - X, 13.5)
    s.line(X, Y + 134, R, Y + 134, C["rule"], 2); s.line(X, Y + 134, X + (R - X) * 0.85, Y + 134, C["violet"], 2)
    s.text(X, Y + 170, "sha256 1be3a9b2…c0c2f4e1", 12.5, 400, C["ink-muted"], mono=True)

    X, Y, R, B = card(3, "4a. Download stopped", "")
    s.circle(X + 6, Y + 25, 5, C["warn"]); s.text(X + 20, Y + 30, "Download stopped", 20, 600)
    s.para(X, Y + 58, "The connection dropped at 302 MB. What's downloaded is kept; Retry continues from there.", R - X, 13.5)
    s.button(R - 96, B - 34, "Retry", "filled", icon="retry", w=96)

    X, Y, R, B = card(4, "4b. Checksum didn't match", "")
    s.circle(X + 6, Y + 25, 5, C["danger"]); s.text(X + 20, Y + 30, "The file didn't match", 20, 600)
    s.para(X, Y + 58, "Its SHA-256 differs from the published value, so J.O.T deleted it and won't load it. This can happen if the download was altered or corrupted.", R - X, 13.5)
    s.button(R - 150, B - 34, "Download again", "filled", icon="download", w=150)

    X, Y, R, B = card(5, "5. Ready", "")
    s.icon("check", X - 2, Y + 14, 22, C["ok"], 2.2); s.text(X + 26, Y + 30, "Ready", 20, 600)
    s.para(X, Y + 58, "Small is verified and loaded. Hold F8 in any text field and speak.", R - X, 13.5)
    pill(s, X, Y + 130, "listen-empty")
    s.text(X, Y + 196, "This is what you'll see while you talk.", 12.5, 400, C["ink-muted"])
    s.button(R - 120, B - 34, "Open Library", "outline", w=120)
    return s


SHEETS = [
    ("01-dictation-windows", sheet_dictation_windows, "Every state of the Windows dictation pill at 1:1, with placement on the desktop."),
    ("02-dictation-android", sheet_dictation_android, "The Android floating button: rest, hold-to-talk, inserted, held for copy, and typing off."),
    ("03-android-onboarding", sheet_onboarding, "Android onboarding: disclosure, microphone, accessibility service, practice field, summary."),
    ("04-library-windows-history", sheet_library_windows, "The Windows Library window on History."),
    ("05-library-windows-sections", sheet_library_sections, "Dictionary, Snippets, Styles and Settings in the Windows Library."),
    ("06-library-android", sheet_library_android, "The Android Library: History, Dictionary, Cleanup settings, delete-all dialog."),
    ("07-meetings", sheet_meetings, "Meeting pill states and the meeting detail with a notes failure and retry."),
    ("08-model-download", sheet_model, "First-launch speech model download: choose, download, verify, failures, ready."),
]


def main():
    for name, fn, desc in SHEETS:
        sh = fn()
        (OUT / f"{name}.svg").write_text(sh.svg(name, desc), encoding="utf-8")
        print("wrote", f"design/wireframes/{name}.svg")


if __name__ == "__main__":
    main()
