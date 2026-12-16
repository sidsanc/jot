# Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
"""Draw every screen of J.O.T on Android, one SVG per screen, light and dark.

    python design/wireframes/android_app.py

Each file is a full phone screen at 1:1 in dp (411 x 891), with no captions, so it can be placed
in Figma or measured directly. What each screen does is in android-app/README.md.
An SVG cannot blur what is behind it, so every glass surface is drawn in its no-blur form, which
is the main form: many phones give apps no window blur. Sample content is synthetic.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import build as B  # noqa: E402
import windows_app as WA  # noqa: E402
from tokens_src import DARK, LIGHT  # noqa: E402
from windows_app import tw  # noqa: E402

OUT = Path(__file__).parent / "android-app"
W, H = 411, 891
PANE = (8, 40, W - 16, 739)          # content pane above the navigation bar
FULL = (8, 40, W - 16, 823)          # content pane on screens without it
NAV = (8, 787, W - 16, 72)
X, R = 28, W - 28
KB = 607                             # top of the keyboard
BTN, EDGE = 56, 12                   # the floating button, and its gap to the screen edge
BX, BY = W - EDGE - BTN / 2, 438     # its default centre

B.ICONS.update({
    "keyboard": B.ICONS["key"],
    "cursor": '<path d="M9 4h6M9 20h6M12 4v16"/>',
    "wave": '<path d="M4 10v4M8 6v12M12 9v6M16 5v14M20 10v4"/>',
    "moon": '<path d="M19 14a8 8 0 0 1-10-10 8 8 0 1 0 10 10z"/>',
    "words": '<path d="M4 6h16M4 11h16M4 16h9"/>',
    "drag": '<path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>',
    "devices": '<path d="M3 5h13v9H3zM2 18h11M17 9h4v10h-4z"/>',
    "cloud": '<path d="M7 18h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 11.1 3.5 3.5 0 0 0 7 18z"/>',
    "phone": '<path d="M6 4h4l1.5 4.5L9 10a11 11 0 0 0 5 5l1.5-2.5L20 14v4a2 2 0 0 1-2 2A14 14 0 0 1 4 6a2 2 0 0 1 2-2z"/>',
    "shift": '<path d="M12 5l-7 8h4v6h6v-6h4z"/>',
    "backspace": '<path d="M9 6h11v12H9l-6-6zM12 10l4 4M16 10l-4 4"/>',
})

# The voice on the rim. The same numbers are in android-app/bubble-demo.html, which moves, and in the README.
SWING = 6.5
WAVE = ((2, .24, .0009, 0), (3, .34, -.0014, 1.7), (5, .28, .0023, 4.1), (7, .14, -.0031, 2.6))   # harmonic, share, speed, phase
BRAID = ((4, .0012, .4), (6, -.0017, 2.2), (3, .0010, 5.0))
SWEEP = (1, 0, 2, 3)                                        # the order of the neon colours across a strand
HALO = ((9, .05), (7, .07), (5, .09), (3.4, .14))           # glow: width and strength
SYLLABLES = (.9, 1, .75, .5, .62, .95, 1, .8, .55, .7, .9)  # level from the top of the rim to the foot, newest first

DESTINATIONS = (("clock", "History"), ("book", "Dictionary"), ("snippet", "Snippets"), ("people", "Meetings"), ("gear", "Settings"))


class Phone(WA.Screen):
    def __init__(self):
        super().__init__()
        self.w, self.h = W, H

    # ---- material ----------------------------------------------------------
    def field(self):
        """The Ember field at phone proportions: the bed at the top, deepening toward the lower left."""
        dark = self.c is DARK
        f1, f2, bed = self.c["field-1"], self.c["field-2"], self.c["bed"]
        a, b = self.uid("fa"), self.uid("fb")
        self.defs.append(f'<linearGradient id="{a}" x1="0.6" y1="0" x2="0.4" y2="1"><stop offset="0.12" stop-color="{f1}" stop-opacity="0"/>'
                         f'<stop offset="1" stop-color="{f1}" stop-opacity="0.9"/></linearGradient>'
                         f'<radialGradient id="{b}" cx="0.1" cy="0.96" r="0.7"><stop offset="0" stop-color="{f2}" stop-opacity="0.95"/>'
                         f'<stop offset="1" stop-color="{f2}" stop-opacity="0"/></radialGradient>')
        out = [f'<rect width="{W}" height="{H}" fill="{bed}"/><rect width="{W}" height="{H}" fill="url(#{a})"/>']
        for i in range(5):
            y = 230 + i * 140
            out.append(f'<path d="M0 {y} C90 {y - 64} 170 {y + 44} 250 {y - 8} S370 {y - 56} {W} {y - 12} V{y + 22} '
                       f'C350 {y - 28} 310 {y - 2} 250 {y + 24} S90 {y - 34} 0 {y + 34}Z" fill="{f2}" '
                       f'fill-opacity="{(0.10 if dark else 0.14) + i * 0.04:.3f}"/>')
        out.append(f'<rect width="{W}" height="{H}" fill="url(#{b})"/>')
        return "".join(out)

    def shade(self, x, y, w, h, r):
        """A small warm shadow under anything that floats. It fits in an 8 dp margin, so the window stays small."""
        for d in range(6, -1, -1):
            self.rect(x - d, y - d + 2, w + 2 * d, h + 2 * d, "#140A0E", r + d, extra='fill-opacity="0.04"')

    def smoke(self, x, y, w, h, r=None):
        """Smoked glass with no blur: glass-solid, lit from the top left, with a light edge."""
        r = r or h / 2
        s, e = self.uid("sm"), self.uid("se")
        self.defs.append(f'<linearGradient id="{s}" x1="0.2" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.10"/>'
                         f'<stop offset="0.45" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="0.45" stop-color="#000000" stop-opacity="0"/>'
                         f'<stop offset="1" stop-color="#000000" stop-opacity="0.34"/></linearGradient>'
                         f'<linearGradient id="{e}" x1="0" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.46"/>'
                         f'<stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0.10"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0.22"/></linearGradient>')
        self.shade(x, y, w, h, r)
        self.rect(x, y, w, h, self.c["glass-solid"], r, extra='fill-opacity="0.96"')
        self.rect(x, y, w, h, f"url(#{s})", r)
        self.rect(x + 0.5, y + 0.5, w - 1, h - 1, "none", r - 0.5, f"url(#{e})", 1)

    # ---- text --------------------------------------------------------------
    def para(self, x, y, s, width, size=14, fill=None, lh=None, weight=400):
        """Wrap on the estimated Google Sans width; returns the y after the last line."""
        lh = lh or {16: 23, 14: 20, 13: 18, 12: 16}.get(size, round(size * 1.4))
        line = ""
        for word in s.split() + [None]:
            longer = f"{line} {word}".strip() if word else None
            if word is None or tw(longer, size, weight) > width:
                self.text(x, y, line, size, weight, fill or self.c["ink-muted"])
                y, line = y + lh, word or ""
            else:
                line = longer
        return y

    def title(self, s, sub=None, y=88, back=False):
        x = X
        if back:
            self.icon("back", X - 4, y - 20, 24)
            x = X + 36
        self.text(x, y, s, 24, 600, ls="-0.01em")
        return self.para(X, y + 28, sub, R - X, 14) if sub else y + 28

    def day(self, y, label):
        self.text(X, y, label, 13, 600, self.c["ink-muted"])
        self.line(X + tw(label, 13, 600) + 12, y - 4, R, y - 4, self.c["fold"])

    # ---- controls ----------------------------------------------------------
    def act(self, x, y, label, kind="primary", icon=None, w=None, h=40, right=False):
        """A Material 3 button, fully rounded. The touch target is 48 dp high even at 40. Returns its width."""
        w = w or round(tw(label, 14, 600) + 40 + (24 if icon else 0))
        x = x - w if right else x
        fill, fg, st = {"primary": (self.c["accent"], self.c["on-accent"], None),
                        "plain": (self.c["surface"], self.c["ink"], self.c["fold"]),
                        "danger": (self.c["surface"], self.c["danger"], self.c["danger"]),
                        "text": ("none", self.c["accent-ink"], None),
                        "off": (self.c["surface-sunk"], self.c["ink-muted"], self.c["rule"])}[kind]
        self.rect(x, y, w, h, fill, h / 2, st)
        tx = x + w / 2
        if icon:
            self.icon(icon, tx - tw(label, 14, 600) / 2 - 14, y + h / 2 - 9, 18, fg)
            tx += 12
        self.text(tx, y + h / 2 + 5, label, 14, 600, fg, "middle")
        return w

    def fab(self, label, icon="plus"):
        w = round(tw(label, 14, 600) + 64)
        x, y = R - w + 4, PANE[1] + PANE[3] - 16 - 56
        self.rect(x, y + 4, w, 56, "#5A1E0A" if self.c is not DARK else "#000000", 16, extra='fill-opacity="0.18"')
        self.rect(x, y, w, 56, self.c["accent"], 16)
        self.icon(icon, x + 16, y + 17, 22, self.c["on-accent"])
        self.text(x + 46, y + 33, label, 14, 600, self.c["on-accent"])

    def box(self, x, y, w, value="", hint="", icon=None, focus=False, error=False, h=52, r=12):
        """A text field. Solid, 52 dp high. Focus is a 2 dp ember edge."""
        col = self.c["danger"] if error else self.c["accent"] if focus else self.c["fold"]
        self.rect(x, y, w, h, self.c["surface"], r, col, 2 if focus or error else 1)
        tx, ty = x + 16, (y + h / 2 + 5.5 if h < 60 else y + 32)
        if icon:
            self.icon(icon, x + 15, y + h / 2 - 10, 20, self.c["ink-muted"])
            tx += 30
        lines = (value or hint).split("\n")
        for i, line in enumerate(lines):
            self.text(tx, ty + i * 23, line, 16, 400, self.c["ink"] if value else self.c["ink-muted"])
        if focus:
            wide = len(value) * 6 if value.startswith("•") else tw(lines[-1], 16) + len(lines[-1]) / 5
            cx, cy = tx + (wide + 1 if value else -3), ty + (len(lines) - 1) * 23
            self.line(cx, cy - 16, cx, cy + 5, self.c["accent-ink"], 2)

    def switch(self, x, y, on):
        """Material 3 switch, 52 x 32. x is the right edge."""
        self.rect(x - 52, y, 52, 32, self.c["accent"] if on else self.c["surface-sunk"], 16, None if on else self.c["ink-faint"], 2)
        self.circle(x - 16 if on else x - 36, y + 16, 11 if on else 8, self.c["on-accent"] if on else self.c["ink-faint"])
        if on is None:                                       # can't be turned on
            self.rect(x - 53, y - 1, 54, 34, self.c["surface"], 17, extra='fill-opacity="0.55"')

    def chip(self, right, y, label, tone):
        w = round(tw(label, 13, 600) + 38)
        self.rect(right - w, y, w, 32, self.c["surface"], 16, self.c["rule"])
        self.circle(right - w + 16, y + 16, 4, self.c[tone])
        self.text(right - w + 26, y + 20.5, label, 13, 600)

    def fact(self, y, icon, head, sub=None):
        self.icon(icon, X, y - 1, 24, self.c["accent-ink"])
        end = self.para(X + 42, y + (16 if not sub else 10), head, R - X - 42, 16, self.c["ink"], 22, 600 if sub else 400)
        return (self.para(X + 42, end, sub, R - X - 42, 14) if sub else end) + 14

    def row(self, y, icon, name, sub, h=68, end="chevron"):
        """A settings row. `end` is a chevron or a switch state."""
        self.icon(icon, X, y + h / 2 - 11, 22, self.c["ink"])
        self.text(X + 40, y + h / 2 - 4, name, 16, 600)
        self.text(X + 40, y + h / 2 + 16, sub, 13, 400, self.c["ink-muted"])
        if end == "chevron":
            self.icon("chevron", R - 18, y + h / 2 - 9, 18, self.c["ink-muted"])
        else:
            self.switch(R, y + h / 2 - 16, end)
        self.line(X + 40, y + h, R, y + h, self.c["rule"])
        return y + h

    def banner(self, y, icon, head, sub, action, tone="danger", h=128):
        self.rect(X - 12, y, R - X + 24, h, self.c["danger-wash"] if tone == "danger" else self.c["surface-sunk"], 16)
        self.icon(icon, X + 4, y + 15, 22, self.c[tone])
        self.text(X + 40, y + 32, head, 16, 600)
        self.para(X + 40, y + 53, sub, R - X - 48, 13)
        self.act(X + 40, y + h - 54, action)
        return y + h

    def scrim(self):
        self.add("<!--scrim-->")
        self.rect(0, 0, W, H, "#000000", extra='fill-opacity="0.46"')

    def sheet(self, h, title, bottom=H):
        """A bottom sheet: solid, with a drag handle. Returns the y of the first line under the title."""
        y = bottom - h
        self.add(f'<path d="M0 {bottom}V{y + 28}a28 28 0 0 1 28-28H{W - 28}a28 28 0 0 1 28 28V{bottom}Z" fill="{self.c["surface"]}"/>')
        self.rect(W / 2 - 16, y + 12, 32, 4, self.c["ink-faint"], 2)
        self.text(X, y + 52, title, 20, 600)
        return y + 80

    # ---- frames ------------------------------------------------------------
    def status(self, ink=None):
        ink = ink or self.c["ink"]
        self.text(28, 26, "9:41", 14, 600, ink)
        x = W - 28
        self.rect(x - 23, 15.5, 20, 11, "none", 3, ink, 1.4)
        self.rect(x - 21, 17.5, 12, 7, ink, 1.4)
        self.rect(x - 1.8, 19, 1.8, 4, ink, 0.9)
        self.add(f'<path d="M{x - 48} 18.5a12 12 0 0 1 16 0L{x - 40} 27Z" fill="{ink}"/>')

    def gesture(self, color=None):
        self.rect(W / 2 - 54, H - 14, 108, 4, color or self.c["ink"], 2)

    def chrome(self, pane=PANE):
        self.add(self.field())
        self.status()
        self.glass(*pane, 28, "window-pane", 8)
        self.gesture()

    def library(self, active):
        """Five destinations on a glass bar. The raised lens slides to the active one in 240 ms."""
        self.chrome()
        x, y, w, h = NAV
        self.glass(x, y, w, h, 28, "window-glass", 6)
        step = (w - 12) / 5
        for i, (ic, label) in enumerate(DESTINATIONS):
            cx = x + 6 + step * (i + 0.5)
            on = label == active
            if on:
                self.glass(cx - 30, y + 8, 60, 34, 17, bevel=5, tint=0.5)
            self.icon(ic, cx - 11, y + 14, 22, self.c["accent-ink"] if on else self.c["ink"])
            self.text(cx, y + 59, label, 12, 600 if on else 400, self.c["ink"], "middle")

    def setup(self, step, head, sub=None):
        """One of four setup steps. Back is the arrow or the system gesture. Returns the y under the text."""
        self.chrome(FULL)
        self.icon("back", X - 4, 60, 24)
        self.text(R, 77, f"{step} of 4", 13, 600, self.c["ink-muted"], "end")
        seg = (R - X - 18) / 4
        for i in range(4):
            self.rect(X + i * (seg + 6), 96, seg, 4, self.c["accent-ink"] if i < step else self.c["rule"], 2)
        return self.title(head, sub, 144)

    def foot(self, primary, secondary=None, kind="primary"):
        y = FULL[1] + FULL[3] - (124 if secondary else 72)
        self.act(X, y, primary, kind, w=R - X, h=52)
        if secondary:
            self.act(X, y + 58, secondary, "text", w=R - X, h=48)

    # ---- dictation ---------------------------------------------------------
    def disc(self, state="rest", cx=BX, cy=BY):
        """The floating button, 56 dp. While it listens, its edge is the waveform and the middle is empty."""
        x, y = cx - BTN / 2, cy - BTN / 2
        if state in ("listen", "quiet"):
            return rim(self, cx, cy, 0.85 if state == "listen" else 0.04)
        if state == "idle":
            self.add('<g opacity="0.72">')
        self.smoke(x, y, BTN, BTN)
        if state == "working":
            B.edge_light(self, x, y, BTN, BTN, B.trace)
        elif state in ("ok", "skipped"):
            B.wash(self, x, y, BTN, BTN, state == "ok")
        else:
            if state == "nothing":
                self.circle(cx, cy, BTN / 2, "none", self.c["on-glass-muted"], 1.5)
            B.mark(self, cx - 13, cy - 13, 26, self.c[{"nothing": "on-glass-muted", "mic-off": "danger-glass"}.get(state, "on-glass")])
        if state == "idle":
            self.add("</g>")

    def words_pill(self, kind, left=False, cy=BY):
        """The pill beside the button. It opens only when J.O.T needs words, and all of it is one target."""
        w = {"held": 300, "nothing": 136, "offline": 224}.get(kind, 208)
        x = EDGE + BTN + 8 if left else W - EDGE - BTN - 8 - w
        on, mut = self.c["on-glass"], self.c["on-glass-muted"]
        self.smoke(x, cy - 26, w, 52)
        if kind == "nothing":
            self.text(x + w / 2, cy + 5, "Heard nothing", 14, 400, on, "middle")
            return
        head, sub = {"held": ("Couldn't type here", "the Android numbers are…"),
                     "mic-off": ("Microphone is off", "Tap to open settings"),
                     "no-model": ("No speech model yet", "Tap to download one"),
                     "offline": ("Couldn't reach OpenAI", "Tap to send it again")}[kind]
        self.text(x + 22, cy - 6, head, 12, 400, mut if kind == "held" else self.c["danger-glass"])
        self.text(x + 22, cy + 13, sub, 14, 400, on)
        if kind == "held":
            self.rect(x + w - 8 - 84, cy - 18, 84, 36, self.c["accent"], 18)
            self.icon("copy", x + w - 80, cy - 8, 16, self.c["on-accent"])
            self.text(x + w - 57, cy + 5, "Copy", 14, 600, self.c["on-accent"])
        else:
            self.icon("chevron", x + w - 34, cy - 9, 18, mut)

    def live(self, status, lines, tail="", dot=False, x=12, y=44):
        """Live transcription. The same pane as on Windows, as wide as the phone allows, drawn without blur."""
        h = 40 + len(lines) * 27 + 46
        self.shade(x, y, W - 2 * x, h, 30)
        self.rect(x - 0.5, y - 0.5, W - 2 * x + 1, h + 1, "none", 30.5, self.c["fold"], 1, 'stroke-opacity="0.7"')
        return B.live_pane(self, x, y, self.c, status, lines, dot, tail, W - 2 * x, 46, (1, 1, 0.97, 0.88))

    def svg(self, name, desc):
        base = B.Sheet.svg(self, name, desc)
        body = base.replace("</defs>", "".join(self.defs) + f'<clipPath id="screen"><rect width="{W}" height="{H}"/></clipPath></defs>'
                            '<g clip-path="url(#screen)">', 1)
        return body.replace("</svg>", "</g></svg>").replace("design/wireframes/build.py", "design/wireframes/android_app.py")


def radius(a, level, t, strand=0):
    """Radius of the glass at angle `a`, `t` ms into a take. Strand 0 is the edge itself; the others braid round it."""
    d = abs((a + math.pi / 2) % (2 * math.pi))
    at = min(d, 2 * math.pi - d) / math.pi * (len(SYLLABLES) - 1)
    i = min(len(SYLLABLES) - 2, int(at))
    v = level * (SYLLABLES[i] + (SYLLABLES[i + 1] - SYLLABLES[i]) * (at - i))
    c = sum(share * math.sin(n * a + ph + sp * t * (.5 + 1.5 * level)) for n, share, sp, ph in WAVE)
    out = SWING * math.tanh(1.4 * v * c) + (1 - v) * (.5 * math.sin(t * 2 * math.pi / 3400) + .6 * c)
    if strand:
        m, sp, ph = BRAID[strand - 1]
        out += (.25 + 1.35 * v) * math.sin(m * a + ph + sp * t)
    return BTN / 2 + out


def closed(points):
    """A smooth closed path through the mid-points, the way the phone draws it."""
    mids = [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) for a, b in zip(points, points[1:] + points[:1])]
    return f"M{mids[-1][0]:.2f} {mids[-1][1]:.2f}" + "".join(f"Q{p[0]:.2f} {p[1]:.2f} {m[0]:.2f} {m[1]:.2f}" for p, m in zip(points, mids)) + "Z"


def rim(s, cx, cy, level, t=1500, neon=1.0):
    """The button while it listens: smoked glass whose outline is the voice, with four neon strands on that outline."""
    paths = [closed([(cx + radius(a, level, t, i) * math.cos(a), cy + radius(a, level, t, i) * math.sin(a))
                     for a in (k / 120 * 2 * math.pi for k in range(120))]) for i in range(4)]
    s.shade(cx - BTN / 2, cy - BTN / 2, BTN, BTN, BTN / 2)
    g = s.uid("rm")
    s.defs.append(f'<linearGradient id="{g}" x1="0.2" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.10"/>'
                  f'<stop offset="0.45" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="0.45" stop-color="#000000" stop-opacity="0"/>'
                  f'<stop offset="1" stop-color="#000000" stop-opacity="0.34"/></linearGradient>')
    for i in range(4):
        a = math.radians(45 + 90 * i)
        dx, dy = BTN / 2 * math.cos(a), BTN / 2 * math.sin(a)
        stops = "".join(f'<stop offset="{j / 3:.3f}" stop-color="{s.c[f"neon-{n + 1}"]}"/>' for j, n in enumerate(SWEEP))
        s.defs.append(f'<linearGradient id="{g}{i}" gradientUnits="userSpaceOnUse" x1="{cx - dx:.2f}" y1="{cy - dy:.2f}" x2="{cx + dx:.2f}" y2="{cy + dy:.2f}">{stops}</linearGradient>')
    s.add(f'<path d="{paths[0]}" fill="{s.c["glass-solid"]}" fill-opacity="0.96"/><path d="{paths[0]}" fill="url(#{g})"/>')
    for w, o in HALO:
        s.add(f'<path d="{paths[0]}" fill="none" stroke="url(#{g}0)" stroke-width="{w}" stroke-opacity="{o * neon:.3f}"/>')
    for i in (3, 2, 1, 0):
        s.add(f'<path d="{paths[i]}" fill="none" stroke="url(#{g}{i})" stroke-width="1.7" stroke-opacity="{neon:.2f}"/>')


def polar(x, y, r_, deg):
    return x + r_ * math.cos(math.radians(deg)), y + r_ * math.sin(math.radians(deg))


# Each stroke of the mark on its 32 grid: the arc of the rim it becomes, its neon colour, its delay, its shape for u from 0 to 1.
STROKES = ((-60, 80, 1, 0, lambda u: (26, 3.6 + 9.4 * u / .264) if u < .264 else polar(16.6, 13, 9.4, (u - .264) / .736 * 160)),  # J
           (130, 300, 4, 30, lambda u: polar(15.4, 11, 5.6, 130 + 360 * u)),      # O
           (80, 130, 3, 60, lambda u: (22.2 - 11.2 * u, 28.4)),                   # T, the foot
           (105, 105, 3, 60, lambda u: (16.6, 22.4 + 6 * u)))                     # T, the stem


def unfolding(s, cx, cy, ms, level):
    """The mark `ms` after the tap, on its way to the rim."""
    rim(s, cx, cy, level * min(1, ms / 80), 900 + ms, min(1, ms / 140))
    for lo, hi, colour, wait, at in STROKES:
        raw = min(1, max(0, (ms - wait) / 300))
        e, pts = 1 - (1 - raw) ** 3, []
        for k in range(41):
            x, y = ((v - 16) * 26 / 32 for v in at(k / 40))
            a = math.radians(lo + (hi - lo) * k / 40)
            out = radius(a, level, 900 + ms)
            pts.append((cx + x + (out * math.cos(a) - x) * e, cy + y + (out * math.sin(a) - y) * e))
        ink, neon = ([int(c[i:i + 2], 16) for i in (1, 3, 5)] for c in (s.c["on-glass"], s.c[f"neon-{colour}"]))
        mix = "#" + "".join(f"{round(p + (q - p) * min(1, e * 1.2)):02X}" for p, q in zip(ink, neon))
        s.add(f'<path d="M{"L".join(f"{x:.2f} {y:.2f}" for x, y in pts)}" fill="none" stroke="{mix}" stroke-width="{2.925 * (1 - e) + 1.7 * e:.2f}" '
              f'stroke-opacity="{1 - min(1, max(0, (raw - .8) / .2)):.2f}" stroke-linecap="round" stroke-linejoin="round"/>')


# ==== another app, behind the button ==========================================
def app_colours(s):
    """A neutral messaging app, cool on purpose so it can't be mistaken for J.O.T."""
    return (("#11151B", "#1B212A", "#262E39", "#24436B", "#E8ECF2", "#98A2B0", "#7FB0F5") if s.c is DARK else
            ("#F3F5F9", "#FFFFFF", "#E3E8F0", "#CFE1FB", "#171B22", "#59616E", "#2B62B8"))


def keyboard(s):
    bg, key, alt, fg = ("#1A1E24", "#343B45", "#272D36", "#E8ECF2") if s.c is DARK else ("#DDE1E8", "#FFFFFF", "#C6CCD6", "#171B22")
    s.rect(0, KB, W, H - KB, bg)

    def key_at(x, y, w, label=None, icon=None, fill=key):
        s.rect(round(x, 1), y, w, 45, fill, 7)
        if label:
            s.text(round(x + w / 2, 1), y + 29, label, 14 if len(label) > 1 else 19, 400, fg, "middle")
        if icon:
            s.icon(icon, round(x + w / 2 - 10, 1), y + 12.5, 20, fg)

    for r, letters in enumerate(("qwertyuiop", "asdfghjkl", "zxcvbnm")):
        x0 = (W - len(letters) * 39.6 + 5.6) / 2
        for i, ch in enumerate(letters):
            key_at(x0 + i * 39.6, KB + 14 + r * 55, 34, ch)
    key_at(6, KB + 124, 49, icon="shift", fill=alt)
    key_at(W - 55, KB + 124, 49, icon="backspace", fill=alt)
    key_at(6, KB + 179, 56, "123", fill=alt)
    key_at(67.6, KB + 179, 34, ",")
    key_at(107.2, KB + 179, 197)
    key_at(309.8, KB + 179, 34, ".")
    key_at(W - 62, KB + 179, 56, icon="chevron", fill=alt)
    s.gesture(fg)


def photo(s, x, y, w, h):
    """A colourful picture, so the glass can be judged over something other than a plain ground."""
    g = s.uid("ph")
    s.defs.append(f'<linearGradient id="{g}" x1="0" y1="0" x2="0.4" y2="1"><stop offset="0" stop-color="#8FC7CF"/><stop offset="0.6" stop-color="#E9C6A8"/>'
                  f'<stop offset="1" stop-color="#D08A52"/></linearGradient><clipPath id="{g}c"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="18"/></clipPath>')
    b = y + h
    s.add(f'<g clip-path="url(#{g}c)"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="url(#{g})"/>'
          f'<circle cx="{x + w * 0.28}" cy="{y + 42}" r="15" fill="#FFF3DC"/>'
          f'<path d="M{x} {b - 28}l{w * 0.24} -34 {w * 0.2} 28 {w * 0.24} -46 {w * 0.32} 50V{b}H{x}Z" fill="#3F6C74"/>'
          f'<path d="M{x} {b - 12}l{w * 0.32} -22 {w * 0.28} 18 {w * 0.4} -26V{b}H{x}Z" fill="#234650"/></g>')


def chat(s, typed="", kb=True):
    bg, bar, them, me, ink, mut, tint = app_colours(s)
    s.rect(0, 0, W, H, bg)
    s.rect(0, 0, W, 96, bar)
    s.status(ink)
    s.icon("back", 16, 54, 24, ink)
    s.circle(70, 66, 18, me)
    s.text(70, 71.5, "P", 15, 600, ink, "middle")
    s.text(100, 72, "Priya", 18, 600, ink)
    y, end = 120, KB - 64 if kb else H - 92
    for mine, m in ((False, "Are the numbers ready for the review?"), (True, "Nearly. One chart left."),
                    (False, "Great. Can you send them here?"), (True, None), (False, "That's the old one, I think.")):
        if m is None:
            photo(s, W - 16 - 216, y, 216, 124)
            y += 134
            continue
        w = round(tw(m, 15) + 34)
        s.rect(W - 16 - w if mine else 16, y, w, 44, me if mine else them, 18)
        s.text(W - w + 1 if mine else 33, y + 27.5, m, 15, 400, ink)
        y += 54
    s.rect(0, end - 8, W, H - end + 8, bar)
    s.rect(12, end, W - 84, 48, bg, 24, tint if kb else them, 2 if kb else 1)
    s.text(30, end + 29.5, typed or "Message", 16, 400, ink if typed else mut)
    if kb:
        cx = 30 + (tw(typed, 16) + 1 + len(typed) / 5 if typed else -3)
        s.line(cx, end + 14, cx, end + 34, tint, 2)
    s.circle(W - 36, end + 24, 22, tint)
    s.icon("send", W - 46, end + 14, 20, bar)
    if kb:
        keyboard(s)
    else:
        s.gesture(ink)


SAID = "The Android numbers are in."


def over(state, typed="", pill=None, left=False):
    """One dictation state over the messaging app."""
    def draw(s):
        chat(s, typed)
        if pill:
            s.words_pill(pill, left)
        s.disc(state, EDGE + BTN / 2 if left else BX)
    return draw


def dragging(s):
    chat(s)
    s.add('<g transform="translate(236 330) scale(1.06) translate(-236 -330)">')
    s.disc("rest", 236, 330)
    s.add("</g>")


def copied(s):
    chat(s)
    # Android 13 and later show their own preview of what was copied.
    _, bar, them, _, ink, mut, _ = app_colours(s)
    s.shade(12, KB - 136, 248, 56, 16)
    s.rect(12, KB - 136, 248, 56, bar, 16, them)
    s.icon("copy", 30, KB - 118, 20, mut)
    s.text(62, KB - 103, "the Android numbers are…", 14, 400, ink)
    s.disc("ok")


LIVE_LINES = ["the Android numbers are in and the", "last chart is the one from this", "morning so use that and not the"]


def live(state, *pane, **kw):
    def draw(s):
        chat(s)
        s.live(*pane, **kw)
        s.disc(state)
    return draw


def meeting_pill(s):
    """The meeting pill over another app: the same smoked glass, a ribbon, a clock, Pause and Stop."""
    chat(s, kb=False)
    x, y, w = 12, 722, W - 24
    s.smoke(x, y, w, 60)
    B.mark(s, x + 18, y + 18, 24, live=True)
    B.ribbon(s, x + 52, y + 15, 60, 30, 0.7)
    s.text(x + 124, y + 27, "Meeting", 14, 600, s.c["on-glass"])
    s.text(x + 124, y + 45, "12:04", 13, 400, s.c["on-glass-muted"], mono=True)
    s.add(f'<circle cx="{x + w - 130}" cy="{y + 30}" r="22" fill="#FFFFFF" fill-opacity="0.10"/>')
    s.icon("pause", x + w - 140, y + 20, 20, s.c["on-glass"])
    s.rect(x + w - 8 - 92, y + 8, 92, 44, s.c["accent"], 22)
    s.icon("stop", x + w - 84, y + 21, 18, s.c["on-accent"])
    s.text(x + w - 58, y + 35, "Stop", 14, 600, s.c["on-accent"])


# ==== setup ===================================================================
def welcome(s):
    s.chrome(FULL)
    B.mark(s, X, 84, 40, s.c["ink"])
    s.text(X, 192, "J.O.T types", 40, 600, ls="-0.02em")
    s.text(X, 236, "what you say", 40, 600, ls="-0.02em")
    y = s.para(X, 278, "Tap a text field in any app, tap the button, speak, and tap it again. Your words are typed there.", R - X, 16, s.c["ink"]) + 28
    for ic, a, b in (("mic", "Speech runs on this phone", "The recording of a take is dropped when the take ends."),
                     ("lock", "Your history stays here", "It is saved in J.O.T's private folder on this phone."),
                     ("style", "Cleanup is off", "It sends no text anywhere unless you turn it on.")):
        y = s.fact(y, ic, a, b) + 10
    s.para(X, 748, "Takes one download, 465 MB on this phone, unless you choose a cloud provider.", R - X, 13)
    s.foot("Set up J.O.T")


def stage(s, y, state):
    """The real button at 1:1 on a plain ground."""
    s.rect(X, y, R - X, 148, s.c["surface-sunk"], 20, s.c["rule"])
    s.disc(state, W / 2, y + 74)


MIC = ("Allow the microphone", "Your phone asks next. J.O.T listens only between one tap of the button and the next.")


def mic(s):
    y = s.setup(1, *MIC) + 10
    stage(s, y, "listen")
    s.para(X, y + 176, "This is the button while it listens. Its edge moves with your voice.", R - X, 14)
    s.foot("Continue")


def mic_off(s):
    y = s.setup(1, *MIC) + 10
    y = s.banner(y, "mic", "Microphone is off for J.O.T", "Open settings, tap Permissions, then Microphone.", "Open settings")
    s.para(X, y + 32, "This page updates by itself when the microphone is on.", R - X, 14)
    s.foot("Continue", kind="off")


MODELS = (("Parakeet", "Recommended. 25 European languages", "465 MB"), ("Orukeet", "Often more accurate. Same languages", "462 MB"),
          ("Whisper Small", "99 languages, including Hindi", "181 MB"), ("Whisper Base", "Least memory, least accurate", "56 MB"))
TOO_BIG = "Needs more memory than this phone has"
ELSEWHERE = "Choose another model"


def model_rows(s, y, small=False):
    """One row a model. On a phone with little memory the two large ones can't be picked."""
    for i, (n, d, size) in enumerate(MODELS):
        off = small and i < 2
        pick_row(s, y, i == (2 if small else 0), n, TOO_BIG if off else "Recommended. Includes Hindi" if small and i == 2 else d, off=off)
        if not off:
            s.text(R, y + 38, size, 13, 400, s.c["ink"], "end", mono=True)
        y += 68
    return y


def model(s, small=False):
    y = s.setup(2, "Download a speech model", "Speech is recognised on this phone. You need one model before you can dictate.") + 4
    y = model_rows(s, y, small)
    s.para(X, y + 30, "J.O.T checks the file's SHA-256 before it loads it. You can change the model later.", R - X, 13)
    s.foot("Download 181 MB" if small else "Download 465 MB", "Use a cloud provider instead")


def progress(s, y, tone):
    s.text(X, y + 40, "62%", 40, 600, ls="-0.02em")
    s.text(R, y + 40, "288 of 465 MB", 13, 400, s.c["ink-muted"], "end", mono=True)
    s.rect(X, y + 62, R - X, 4, s.c["rule"], 2)
    s.rect(X, y + 62, (R - X) * 0.62, 4, s.c[tone], 2)
    return y + 100


def downloading(s):
    y = progress(s, s.setup(2, "Downloading Parakeet") + 10, "accent-ink")
    s.para(X, y, "You can leave J.O.T. The download carries on in a notification.", R - X, 14)
    s.foot("Continue", "Cancel download", "off")


def stopped(s):
    y = progress(s, s.setup(2, "Download stopped") + 10, "warn")
    s.para(X, y, "The connection dropped. What's downloaded is kept, and Resume carries on from there.", R - X, 14)
    s.foot("Resume", ELSEWHERE)


def mismatch(s):
    y = s.setup(2, "The file didn't match", "Its SHA-256 differs from the published value, so J.O.T deleted it and won't load it. The download may have been corrupted or changed on the way.") + 22
    for i, (a, b, tone) in enumerate((("Expected", "3f9a71c2 … 8d04be17", "ink"), ("Received", "7c40e1d8 … 03b9a6f2", "danger"))):
        s.text(X, y + i * 28, a, 13, 600, s.c["ink-muted"])
        s.text(X + 90, y + i * 28, b, 13, 400, s.c[tone], mono=True)
    s.foot("Download again", ELSEWHERE)


def model_ready(s):
    y = s.setup(2, "Parakeet is ready", "Its SHA-256 matched. Speech now runs on this phone, with or without a connection.") + 10
    s.rect(X, y, R - X, 72, s.c["surface-sunk"], 16)
    s.icon("check", X + 18, y + 25, 22, s.c["ok"])
    s.text(X + 54, y + 32, "Parakeet", 16, 600)
    s.text(X + 54, y + 53, "On this phone, 465 MB", 13, 400, s.c["ink-muted"])
    s.foot("Continue")


def speech_cloud(s):
    y = s.setup(2, "Use a cloud provider", "You need an account and a key with the provider.") + 4
    s.rect(X - 12, y, R - X + 24, 80, s.c["surface-sunk"], 16)
    s.icon("send", X + 4, y + 18, 22, s.c["warn"])
    s.text(X + 40, y + 35, "Your voice leaves this phone", 16, 600)
    s.para(X + 40, y + 57, "Sends the recording of each take to OpenAI.", R - X - 44, 14, s.c["ink"])
    y += 106
    key_form(s, y, focus=True)
    s.para(X, y + 180, "Nothing is sent until the key works. The key is protected by Android Keystore.", R - X, 13)
    s.foot("Check key", "Use a model on this phone")


def disclosure(s):
    y = s.setup(3, "How J.O.T types for you", "J.O.T uses Android's accessibility service to type. Read this before you turn it on.")
    for head, facts in (("What it does", (("cursor", "Types your words into the field you're using."),
                                          ("keyboard", "Checks whether a text field is selected, so the button shows only then."),
                                          ("edit", "Checks the one character before your cursor, to get spaces right."))),
                        ("What it doesn't do", (("words", "Read anything else in that field, on your screen or in your messages."),
                                                ("send", "Keep or send anything from your screen.")))):
        s.text(X, y + 18, head, 14, 600, s.c["ink-muted"])
        y += 36
        for ic, t in facts:
            y = s.fact(y, ic, t)
    y += 14
    s.rect(X - 12, y, R - X + 24, 96, s.c["surface-sunk"], 16)
    s.para(X + 4, y + 30, "Android will say J.O.T can view and control your screen. The permission allows that. J.O.T uses it only for the three things above.", R - X - 8, 14, s.c["ink"])
    s.foot("Accept and continue", "Not now")


def typing_off(s):
    y = s.setup(3, "Turn on typing", "Three taps in Android's settings. This page updates when you come back.") + 14
    for i, (a, b) in enumerate((("Tap Installed apps", "Some phones say Downloaded apps."), ("Tap J.O.T", "It's in the list of services."),
                                ("Turn it on, then tap Allow", "Leave its shortcut off. You don't need it."))):
        s.circle(X + 18, y + 22, 18, s.c["accent-wash"])
        s.text(X + 18, y + 27.5, str(i + 1), 16, 600, s.c["accent-ink"], "middle")
        s.text(X + 52, y + 18, a, 16, 600)
        s.text(X + 52, y + 39, b, 14, 400, s.c["ink-muted"])
        y += 72
    y += 14
    s.rect(X, y, R - X, 56, s.c["surface-sunk"], 16)
    s.circle(X + 26, y + 28, 5, "none", s.c["ink-faint"], 2)
    s.text(X + 52, y + 33.5, "Typing is off", 16, 600)
    s.para(X, y + 88, "Is the switch greyed out? Open J.O.T's app info, tap the menu, and choose Allow restricted settings.", R - X, 14)
    s.foot("Open accessibility settings", "Not now")


def typing_on(s):
    y = s.setup(3, "Typing is on", "The button appears when you tap a text field, and goes away when you leave it.") + 10
    stage(s, y, "rest")
    y += 180
    for ic, a, b in (("mic", "Tap to start, tap again to stop", "Your words are typed when you stop."),
                     ("drag", "Drag it anywhere", "It moves to the nearest edge and stays there.")):
        y = s.fact(y, ic, a, b) + 10
    s.foot("Continue")


def try_it(s):
    y = s.setup(4, "Try it", "Tap the button, say a sentence, and tap it again.")
    s.box(X, y, R - X, "The meeting moved to three.", focus=True, h=80)
    s.text(X, y + 104, "Nothing in this box is saved.", 13, 400, s.c["ink-muted"])
    for i, (k, lab) in enumerate((("listen", "Listening"), ("working", "Working"), ("ok", "Typed"))):
        s.disc(k, X + 28 + i * 96, y + 152)
        s.text(X + 28 + i * 96, y + 203, lab, 13, 600, None, "middle")
    s.para(X, y + 240, "If J.O.T can't type into a field, it keeps your words so you can copy them.", 280, 14)
    s.act(X, y + 288, "Open J.O.T", w=280, h=52)
    s.disc("rest", BX, BY)
    keyboard(s)


# ==== history =================================================================
TAKES = (("09:41", "Gmail", "Hi Priya, the Android build is ready for review on Friday. Notes are in the deck.", 12, "Typed"),
         ("09:37", "Slack", "on my way, two minutes", 3, "Typed"),
         ("09:20", "Keep", "check the empty transcript before typing", 5, "Typed"),
         ("09:02", "Chrome", "best mechanical keyboard for rsi", 4, "Copied"))


def take(s, y, t, app, text, secs, stamp, sel=False):
    if sel:
        s.rect(X - 12, y + 2, R - X + 24, 142, s.c["accent-wash"], 16)
    s.text(X, y + 26, t, 13, 400, s.c["ink-muted"], mono=True)
    s.text(X + 52, y + 26, app, 13, 600)
    s.text(X + 52 + tw(app, 13, 600) + 12, y + 26, f"0:{secs:02d}", 13, 400, s.c["ink-muted"], mono=True)
    s.text(R, y + 26, stamp, 13, 600, s.c["ok"], "end")
    end = s.para(X, y + 50, text, R - X, 16, s.c["ink"])
    if sel:
        w = s.act(X, end - 8, "Copy", icon="copy")
        s.act(X + w + 8, end - 8, "Delete", "plain", "trash")
        return end + 48
    s.line(X, end - 2, R, end - 2, s.c["rule"])
    return end - 2


def history_head(s, search=None, chip=("Ready", "ok")):
    s.library("History")
    s.title("History")
    if chip:
        s.chip(R, 64, *chip)
    s.box(X, 110, R - X, search or "", "Search", "search", focus=bool(search), h=48, r=24)


def history(s, opened=None, banner=None, chip=("Ready", "ok")):
    history_head(s, chip=None if banner else chip)
    if banner:
        y = s.banner(174, *banner) + 34
    else:
        s.text(X, 202, "1,284", 30, 600, ls="-0.02em")
        s.text(X + 88, 202, "words today in 38 takes", 14, 400, s.c["ink-muted"])
        y = 240
    s.day(y, "Today")
    y += 6
    for i, t in enumerate(TAKES[:3 if opened is not None else 4]):
        y = take(s, y, *t, i == opened)
    if not banner:
        s.day(y + 32, "Yesterday")
        y = take(s, y + 38, "17:12", "Teams", "Sounds good, see you at ten.", 4, "Typed")


def history_empty(s):
    s.library("History")
    s.title("History")
    s.chip(R, 64, "Ready", "ok")
    s.disc("rest", X + 28, 316)
    s.text(X, 388, "No takes yet", 20, 600)
    s.para(X, 416, "Tap a text field in any app, then tap the button. A take appears here after it is typed or copied.", 320, 14)


def history_nomatch(s):
    history_head(s, "invoice", False)
    s.icon("close", R - 36, 124, 20, s.c["ink-muted"])
    s.text(X, 220, "No takes contain “invoice”", 20, 600)
    s.act(X - 20, 236, "Clear search", "text")
    keyboard(s)


BANNER_TYPING = ("cursor", "Typing is off", "The button can't show until J.O.T's accessibility service is on.", "Turn on typing", "warn", 144)
BANNER_MIC = ("mic", "Microphone is off for J.O.T", "Dictation can't start until Android allows it.", "Open settings")


BANNER_MODEL = ("download", "No speech model on this phone", "Dictation can't start until one is downloaded.", "Choose a model", "warn")


# ==== dictionary, snippets, styles ============================================
def empty(s, head, body, y=330):
    s.text(X, y, head, 20, 600)
    s.para(X, y + 28, body, 330, 14)


def dictionary(s, words=("gRPC", "J.O.T", "Kubernetes", "Priya Raghavan", "Roboto", "WinUI")):
    s.library("Dictionary")
    y = s.title("Dictionary", "Names and words J.O.T should spell your way.") - 4
    for wd in words:
        s.text(X, y + 34, wd, 16)
        s.icon("more", R - 20, y + 18, 20, s.c["ink-muted"])
        s.line(X, y + 56, R, y + 56, s.c["rule"])
        y += 56
    if not words:
        empty(s, "No words yet", "Start with the names you say most: people, products, places.")
    s.fab("Add word")


def dictionary_add(s):
    dictionary(s)
    s.scrim()
    y = s.sheet(206, "Add word", KB)
    s.box(X, y - 8, R - X, "Raghavan", focus=True)
    w = s.act(R, y + 62, "Add", right=True, h=44)
    s.act(R - w - 4, y + 62, "Cancel", "text", right=True, h=44)
    keyboard(s)


SNIPS = (("my address", "221 Example Street, Springfield"), ("sign off", "Thanks, Sam"),
         ("standup", "Yesterday: / Today: / Blockers:"), ("meeting link", "https://meet.example.com/sam"))


def snippets(s, rows=SNIPS):
    s.library("Snippets")
    y = s.title("Snippets", "Say only the phrase, and J.O.T types the full text.") - 4
    for k, v in rows:
        s.text(X, y + 30, f"“{k}”", 16, 600)
        s.text(X, y + 53, v, 14, 400, s.c["ink-muted"])
        s.icon("more", R - 20, y + 26, 20, s.c["ink-muted"])
        s.line(X, y + 72, R, y + 72, s.c["rule"])
        y += 72
    if not rows:
        empty(s, "No snippets yet", "Good first ones: your address, a sign-off, a link you send often.")
    s.fab("New snippet")


def snippet_new(s):
    snippets(s)
    s.scrim()
    y = s.sheet(390, "New snippet", KB)
    y = s.para(X, y - 4, "It is used only when the phrase is all you say in a take.", R - X, 14)
    s.text(X, y + 12, "You say", 14, 600)
    s.box(X, y + 22, R - X, "sign off", focus=True, error=True)
    s.text(X, y + 93, "You already have a snippet for “sign off”.", 13, 400, s.c["danger"])
    s.text(X, y + 126, "J.O.T types", 14, 600)
    s.box(X, y + 136, R - X, "Best regards,\nSam", h=72)
    w = s.act(R, y + 220, "Save", "off", right=True, h=44)
    s.act(R - w - 4, y + 220, "Cancel", "text", right=True, h=44)
    keyboard(s)


STYLES = (("Slack", "Casual", "Lowercase start, no full stop at the end"), ("Gmail", "Formal", "Full sentences, capitalised"),
          ("GitHub", "Exact", "Your words only, no punctuation added"), ("All other apps", "As spoken", "Punctuation only"))


def styles(s):
    s.library("Settings")
    y = s.title("Styles", "How cleanup shapes text in each app.", back=True) - 4
    s.rect(X - 12, y, R - X + 24, 88, s.c["surface-sunk"], 16)
    s.para(X + 4, y + 30, "Cleanup is off, so styles aren't applied yet.", R - X, 14, s.c["ink"])
    s.act(X - 16, y + 40, "Set up cleanup", "text")
    y += 92
    for app, st, d in STYLES:
        s.text(X, y + 31, app, 16, 600)
        s.text(X, y + 53, d, 13, 400, s.c["ink-muted"])
        s.text(R - 26, y + 31, st, 14, 600, s.c["accent-ink"], "end")
        s.icon("chevron", R - 18, y + 17, 18, s.c["ink-muted"])
        s.line(X, y + 72, R, y + 72, s.c["rule"])
        y += 72
    s.fab("Add app")


def pick_row(s, y, on, name, sub, tone="ink-muted", off=False):
    """A radio row, 66 dp high. The chosen one has an ember wash."""
    if on:
        s.rect(X - 12, y + 1, R - X + 24, 64, s.c["accent-wash"], 16)
        tone = "ink" if tone == "ok" else tone
    s.radio(X + 12, y + 33, on, off)
    s.text(X + 42, y + 29, name, 16, 600 if on else 400)
    s.text(X + 42, y + 50, sub, 13, 400, s.c[tone])


def style_pick(s):
    styles(s)
    s.scrim()
    y = s.sheet(376, "Style for Slack") - 12
    for i, (st, d) in enumerate((("As spoken", "Punctuation only"), ("Casual", "Lowercase start, no full stop at the end"),
                                 ("Formal", "Full sentences, capitalised"), ("Exact", "Your words only, no punctuation added"))):
        pick_row(s, y + i * 68, i == 1, st, d)
    s.gesture()


# ==== meetings ================================================================
MEETINGS = (("Design review", "Today, 14:00", "42:18"), ("Weekly sync", "Monday, 10:00", "31:05"), ("Planning", "Friday, 16:30", "24:40"))


SYNCED = (("Call with Priya", "Today, 16:20. Call recording", "08:12"), ("Design review", "Today, 14:00. Google Meet, on your PC", "42:18"),
          ("Weekly sync", "Monday, 10:00. Zoom, on your PC", "31:05"), ("Planning", "Friday, 16:30. In the room", "24:40"))


def meetings(s, rows=MEETINGS):
    s.library("Meetings")
    y = s.title("Meetings", "Audio is kept only for meetings you add.") - 4
    for t, d, dur in rows:
        s.text(X, y + 30, t, 16, 600)
        s.text(X, y + 53, d, 14, 400, s.c["ink-muted"])
        s.text(R - 26, y + 41, dur, 13, 400, s.c["ink-muted"], "end", mono=True)
        s.icon("chevron", R - 18, y + 27, 18, s.c["ink-muted"])
        s.line(X, y + 72, R, y + 72, s.c["rule"])
        y += 72
    if not rows:
        empty(s, "No meetings yet", "Record one and J.O.T keeps the audio on this phone, then writes a transcript and notes. Tell the people in the room.")
    s.fab("New meeting")


def meeting_recording(s):
    s.library("Meetings")
    s.title("Recording now")
    s.text(X, 174, "12:04", 56, 600, ls="-0.02em")
    s.text(X, 204, "Started 15:00", 14, 400, s.c["ink-muted"])
    s.line(X, 232, R, 232, s.c["rule"])
    y = s.para(X, 268, "Audio is kept on this phone for this meeting.", R - X, 16, s.c["ink"]) + 6
    y = s.para(X, y, "When you stop, J.O.T writes the transcript first and then the notes. The button can't start a take until then.", R - X, 14)
    s.para(X, y + 10, "You can leave J.O.T. A notification stays until you stop the meeting.", R - X, 14)
    s.act(X, 696, "Pause", "plain", "pause", w=124, h=60)
    s.act(X + 134, 696, "Stop meeting", "primary", "stop", w=R - X - 134, h=60)


def source(s, y, icon, name, sub, off=False):
    """One way to add a meeting. Returns the y of the next."""
    tone = s.c["ink-muted" if off else "ink"]
    s.icon(icon, X, y + 14, 24, s.c["ink-muted" if off else "accent-ink"])
    s.text(X + 42, y + 24, name, 16, 400 if off else 600, tone)
    end = s.para(X + 42, y + 46, sub, R - X - 78, 14)
    if not off:
        s.icon("chevron", R - 18, y + 20, 18, s.c["ink-muted"])
    s.line(X + 42, end, R, end, s.c["rule"])
    return end + 6


def meeting_new(s):
    meetings(s)
    s.scrim()
    y = s.sheet(484, "New meeting") - 8
    y = source(s, y, "mic", "Record the room", "Uses this phone's microphone. Tell the people in the room.")
    y = source(s, y, "download", "Add a recording", "A call recording or any audio file. You can also share one to J.O.T from another app.")
    y = source(s, y, "people", "A call on your computer", "J.O.T on Windows records it. With sync on, its notes appear here.")
    source(s, y, "phone", "A call on this phone", "Android keeps call audio from other apps. Record it with your phone app, then add the file.", off=True)
    s.gesture()


def meeting_import(s):
    meetings(s)
    s.scrim()
    y = s.sheet(474, "Add this recording?") - 8
    s.rect(X, y, R - X, 72, s.c["surface-sunk"], 16)
    s.icon("wave", X + 16, y + 25, 22, s.c["accent-ink"])
    s.text(X + 52, y + 31, "Call with Priya.m4a", 16, 600)
    s.text(X + 52, y + 53, "8:12, 7.9 MB", 13, 400, s.c["ink-muted"])
    s.text(X, y + 104, "Name", 13, 600)
    s.box(X, y + 112, R - X, "Call with Priya", h=48)
    s.text(X, y + 196, "Save notes to Google Drive", 16, 600)
    s.text(X, y + 217, "Google can read them there", 13, 400, s.c["ink-muted"])
    s.switch(R, y + 186, False)
    s.para(X, y + 254, "The recording is turned into text on this phone.", R - X, 14)
    s.act(X, y + 278, "Add and write notes", w=R - X, h=52)
    s.act(X, y + 336, "Cancel", "text", w=R - X, h=44)
    s.gesture()


def meeting_head(s):
    s.library("Meetings")
    s.title("Design review", back=True)
    s.icon("more", R - 20, 69, 22)
    s.text(X + 36, 110, "Today, 14:00 to 14:42", 14, 400, s.c["ink-muted"])
    s.line(X, 724, R, 724, s.c["rule"])
    s.text(X, 756, "Audio on this phone, 38 MB", 14, 400, s.c["ink-muted"])
    s.text(R, 756, "Delete audio", 14, 600, s.c["danger"], "end")


def tabs(s, y, active):
    half = (R - X) / 2
    for i, t in enumerate(("Notes", "Transcript")):
        on, cx = t == active, X + half * (i + 0.5)
        s.text(cx, y, t, 14, 600 if on else 400, s.c["ink"] if on else s.c["ink-muted"], "middle")
        if on:
            s.rect(cx - tw(t, 14, 600) / 2, y + 14, tw(t, 14, 600), 3, s.c["accent-ink"], 1.5)
    s.line(X, y + 17, R, y + 17, s.c["rule"])
    return y + 52


def meeting_notes(s, drive=False):
    meeting_head(s)
    y = tabs(s, 154, "Notes")
    for head, lines in (("Decisions", ("The button stays on the edge where you leave it.", "It never covers the keyboard.")),
                        ("To do", ("Try the button in a full-screen chat.", "Check the glow over a light chat."))):
        s.text(X, y, head, 16, 600)
        y += 28
        for ln in lines:
            y = s.para(X, y, ln, R - X, 16, s.c["ink"]) + 6
        y += 20
    w = s.act(X, y - 14, "Copy notes", "plain", "copy")
    if drive:
        s.act(X + w + 8, y - 14, "Open in Drive", "plain", "cloud")
        s.para(X, y + 56, "Saved to J.O.T meetings in your Google Drive. Changes you make there don't come back here.", R - X, 14)
    else:
        s.act(X + w + 8, y - 14, "Save to Drive", "plain", "cloud")


LINES = (("00:00", "Let's start with the button. It moved closer to the edge last week."), ("00:42", "Does it ever cover the keyboard?"),
         ("01:05", "No. It stays above the keys, even after you drag it."), ("01:31", "And it only shows while a field is selected?"),
         ("01:48", "Yes, like a keyboard."))


def meeting_failed(s):
    meeting_head(s)
    y = s.banner(130, "warn", "Notes couldn't be written", "The recording and the transcript are kept.", "Retry notes")
    y = tabs(s, y + 36, "Transcript")
    for t, ln in LINES:
        s.text(X, y, t, 13, 400, s.c["ink-muted"], mono=True)
        y = s.para(X + 54, y, ln, R - X - 54, 16, s.c["ink"]) + 10


# ==== settings ================================================================
def settings(s, cloud=False, drive=False):
    s.library("Settings")
    y = s.title("Settings") - 14
    for ic, n, d, end in (("cursor", "Typing", "On", "chevron"), ("wave", "Speech", "Cloud, OpenAI" if cloud else "On this phone, Parakeet", "chevron"),
                          ("edit", "Cleanup", "Off", "chevron"), ("style", "Styles", "How cleanup shapes text in each app", "chevron"),
                          ("words", "Live transcription", "Needs speech on this phone" if cloud else "Shows your words while you speak", None if cloud else False),
                          ("moon", "Appearance", "Same as phone", "chevron"), ("cloud", "Google Drive", "Sync on, 2 devices" if drive else "Off", "chevron"), ("lock", "Privacy", "What is kept, and how to delete it", "chevron")):
        y = s.row(y, ic, n, d, end=end)
    s.icon("send" if cloud else "lock", X + 3, y + 27, 16, s.c["warn" if cloud else "ink-muted"])
    s.text(X + 40, y + 40, "Recordings go to OpenAI" if cloud else "On this phone, with a copy in your Google Drive" if drive else "Stored on this phone only", 13, 600 if cloud else 400, s.c["ink" if cloud else "ink-muted"])
    s.text(X + 40, 756, "J.O.T 0.1.0", 13, 400, s.c["ink-muted"])
    s.text(R, 756, "Licences", 14, 600, s.c["accent-ink"], "end")


SPEECH = (("On this phone", "Your voice isn't sent anywhere."),
          ("Cloud, with your key", "Sends the recording of each take to the provider you choose."),
          ("Your own server", "Sends the recording of each take to the address you enter."),
          ("Phone's speech service", "Run by the phone's maker or Google. It may send your voice to them."))


def choices(s, y, options, pick, form, size, off=9):
    """Where something runs, as a radio list. The chosen one opens `form`, which is `size` high."""
    for i, (k, d) in enumerate(options):
        h = 82 if tw(d, 13) > R - X - 42 else 64
        extra = size if i == pick and form else 0
        if i == pick:
            s.rect(X - 12, y, R - X + 24, h + extra, s.c["accent-wash"], 16)
        s.radio(X + 12, y + 31, i == pick, i >= off)
        s.text(X + 42, y + 29, k, 16, 600 if i == pick else 400, s.c["ink-muted"] if i >= off else None)
        s.para(X + 42, y + 49, d, R - X - 42, 13)
        if extra:
            form(s, y + h)
        y += h + extra
    return y


def key_form(s, y, error=False, focus=False):
    s.text(X, y + 12, "Provider", 13, 600)
    s.box(X, y + 20, R - X, "OpenAI", h=48)
    s.icon("down", R - 34, y + 35, 18, s.c["ink-muted"])
    s.text(X, y + 92, "API key", 13, 600)
    s.box(X, y + 100, R - X, "sk-example-123" if error else "••••••••••••••••", focus=focus, error=error, h=48)


def key_state(error, refused, works):
    def form(s, y):
        key_form(s, y, error)
        if error:
            s.para(X, y + 168, refused, R - X, 13, s.c["danger"])
            s.act(X, y + 194, "Check and turn on")
        else:
            s.text(X, y + 168, "Protected by Android Keystore.", 13, 400, s.c["ink-muted"])
            w = s.act(X, y + 184, "Remove key", "plain")
            s.text(X + w + 14, y + 209, works, 13, 600, s.c["ok"])
    return form


def my_models(s, y):
    for i, (n, _, size) in enumerate(MODELS):
        yy = y + i * 54
        s.line(X + 42, yy, R, yy, s.c["rule"])
        s.text(X + 42, yy + 32, n, 16, 600 if i == 0 else 400)
        s.text(X + 152, yy + 32, size, 13, 400, s.c["ink-muted"], mono=True)
        if i == 0:
            s.text(R, yy + 32, "In use", 13, 600, s.c["ok"], "end")
        elif i != 3:
            s.act(R, yy + 7, "Get", "plain", right=True)
        else:
            s.icon("trash", R - 20, yy + 17, 20, s.c["danger"])
            s.act(R - 36, yy + 7, "Use", "plain", right=True)


def server_form(s, y):
    s.text(X, y + 12, "Address", 13, 600)
    s.box(X, y + 20, R - X, "https://speech.example.com/v1", h=48)
    s.text(X, y + 92, "API key, if it needs one", 13, 600)
    s.box(X, y + 100, R - X, "", "Optional", h=48)
    s.act(X, y + 162, "Check and turn on")


def service_note(s, y):
    s.para(X + 42, y + 14, "J.O.T asks it to work on the phone, but can't be sure it does.", R - X - 42, 13, s.c["ink"])


def settings_speech(pick=0, error=False):
    form, size = ((my_models, 220), (key_state(error, "OpenAI refused this key. J.O.T still uses Parakeet on this phone.", "Key works. Speech is on."), 242 if error else 236),
                  (server_form, 214), (service_note, 46))[pick]

    def draw(s):
        s.library("Settings")
        y = s.title("Speech", "Where your voice is turned into text.", back=True) - 6
        y = choices(s, y, SPEECH, pick, form, size)
        s.para(X, y + 30, ("Changing the model downloads it once. The one in use stays until the new one is checked.",
                           "Live transcription needs speech on this phone.", "J.O.T uses Parakeet on this phone until the address works.",
                           "Live transcription needs a model from J.O.T.")[pick], R - X, 13)
    return draw


def provider_pick(s):
    settings_speech(1)(s)
    s.scrim()
    y = s.sheet(296, "Speech provider") - 12
    for i, (n, d) in enumerate((("OpenAI", "Needs an OpenAI key"), ("Groq", "Needs a Groq key"))):
        pick_row(s, y + i * 68, i == 0, n, d)
    s.para(X, y + 166, "Each provider has its own key and its own rules about what it keeps.", R - X, 13)
    s.gesture()


def toggle(s, y, name, sub, on, end=None):
    s.text(X, y + 30, name, 16, 600)
    y2 = s.para(X, y + 52, sub, R - X - 76, 14)
    s.switch(R, y + 16, on)
    s.line(X, y2 + 2, R, y2 + 2, s.c["rule"])
    return y2 + 2


def drive_off(s):
    s.library("Settings")
    y = s.title("Google Drive", "Optional. J.O.T has no account and no server of its own. This uses yours.", back=True) + 8
    for ic, a, b in (("lock", "Sync your devices", "History, dictionary, snippets and styles, encrypted before they leave this phone. Google can't read them."),
                     ("people", "Save meeting notes", "As ordinary documents you can open and share. Google can read these."),
                     ("wave", "Your takes stay out of it", "Dictation recordings are never saved to Drive.")):
        y = s.fact(y, ic, a, b) + 10
    s.para(X, y + 14, "J.O.T sees only the files it creates in your Drive. Both parts are off until you turn them on.", R - X, 14, s.c["ink"])
    s.act(X, 700, "Connect Google Drive", w=R - X, h=52)


def drive_on(s, full=False):
    s.library("Settings")
    y = s.title("Google Drive", back=True) - 8
    if full:
        y = s.banner(y, "warn", "Your Google Drive is full", "Sync is paused. Nothing on this phone is lost.", "Try again") + 4
    else:
        s.rect(X - 12, y, R - X + 24, 64, s.c["surface-sunk"], 16)
        s.icon("check", X + 4, y + 21, 22, s.c["ok"])
        s.text(X + 40, y + 28, "sam@example.com", 16, 600)
        s.text(X + 40, y + 49, "Last synced 09:41", 13, 400, s.c["ink-muted"])
        y += 70
    y = toggle(s, y, "Sync your devices", "Encrypted. Google can't read it.", True)
    y = toggle(s, y, "Save meeting notes", "Documents in the folder J.O.T meetings. Google can read them.", True)
    y = toggle(s, y, "Also save meeting audio", "Uses your Drive storage. Google can play it.", False)
    if not full:
        for ic, n, d in (("devices", "Devices", "This phone, Windows PC"), ("key", "Recovery code", "Needed if you lose every device")):
            y = s.row(y, ic, n, d)
    s.act(X, 708, "Disconnect", "danger", w=R - X, h=48)


def drive_code(s):
    drive_on(s)
    s.scrim()
    y = s.sheet(428, "Save your recovery code")
    y = s.para(X, y, "Your other devices can join by scanning a code on this phone. If you lose them all, only this recovery code opens your synced data.", R - X, 14, s.c["ink"]) + 6
    s.rect(X, y, R - X, 92, s.c["surface-sunk"], 16)
    for i, t in enumerate(("K7QM  4TXD  9HRB", "W2FN  6PJC  V8LE")):
        s.text(W / 2, y + 39 + i * 30, t, 18, 600, None, "middle", mono=True)
    s.para(X, y + 120, "J.O.T and Google can't recover it for you.", R - X, 14)
    s.act(X, y + 142, "Copy code", "plain", "copy", w=R - X, h=48)
    s.act(X, y + 200, "I've saved it", w=R - X, h=52)
    s.gesture()


MODES = (("Off", "Your words are typed as heard. No text is sent."),
         ("Cloud, with your key", "Sends the transcript text to the provider you choose. Never audio."),
         ("Your own server", "Sends the transcript text to the address you enter. Never audio."),
         ("On this phone", "Not available yet."), ("Enterprise", "Not available yet."))


def cleanup(s, pick=0, error=False):
    s.library("Settings")
    y = s.title("Cleanup", "Cleanup adds punctuation after a take. It doesn't change your words.", back=True) - 6
    choices(s, y, MODES, pick, key_state(error, "OpenAI refused this key. Cleanup stays off until a key works.", "Key works. Cleanup is on.") if pick == 1 else None,
            242 if error else 236, off=3)


def privacy(s, cloud=False):
    s.library("Settings")
    y = s.title("Privacy", back=True) - 12
    for a, b in (("Audio", "A take's recording is dropped when the take ends. Meeting audio is kept until you delete it."),
                 ("Speech", "The recording of each take goes to OpenAI, with your key. J.O.T can't control what OpenAI keeps." if cloud else
                  "Runs on this phone. Your voice isn't sent anywhere."),
                 ("Screen", "J.O.T checks the one character before your cursor, for spacing. It reads nothing else."),
                 ("Network", "Used to send recordings to OpenAI, to download a model and, if you turn it on, for cleanup text." if cloud else
                  "Used only to download a model and, if you turn them on, for cleanup text and Google Drive.")):
        s.text(X, y + 25, a, 16, 600)
        y = s.para(X, y + 47, b, R - X, 14) - 4
        s.line(X, y, R, y, s.c["rule"])
    for a, b in (("Delete all history", "1,284 takes"), ("Delete meeting audio", "3 recordings, 92 MB"),
                 ("Delete everything", "Also your dictionary, snippets, styles and keys")):
        s.text(X, y + 29, a, 16, 600, s.c["danger"])
        s.text(X, y + 50, b, 13, 400, s.c["ink-muted"])
        s.icon("trash", R - 22, y + 22, 20, s.c["danger"])
        if a != "Delete everything":
            s.line(X, y + 64, R, y + 64, s.c["rule"])
        y += 64


def delete_all(s):
    privacy(s)
    s.scrim()
    y = s.sheet(276, "Delete all history?")
    s.para(X, y, "This removes 1,284 takes from this phone. It can't be undone. Your dictionary, snippets and meetings stay.", R - X, 14, s.c["ink"])
    s.act(X, y + 58, "Delete 1,284 takes", "danger", w=R - X, h=52)
    s.act(X, y + 116, "Cancel", "text", w=R - X, h=48)
    s.gesture()


# ==== reference ===============================================================
def bubble_states(s):
    """The button in every state at 1:1, over plain white, plain black and a picture."""
    s.rect(0, 0, W, H, s.c["bed"])
    s.text(X, 52, "The button, 1:1", 24, 600, ls="-0.01em")
    for fill, x in (("#FFFFFF", 176), ("#000000", 248)):
        s.rect(x, 76, 72, 788, fill, stroke=s.c["rule"])
    photo(s, 320, 76, 72, 788)
    for i, (k, n, d) in enumerate((("rest", "Resting", "A field is selected"), ("idle", "Idle", "After 3 s, 72%"),
                                   ("quiet", "Listening, silence", "Nearly round, slow"),
                                   ("listen", "Listening, a voice", "Tap again to stop"), ("working", "Working", "1.5 s a lap"),
                                   ("ok", "Typed or copied", "Glows 0.85 s"), ("skipped", "Cleanup skipped", "Glows 1.4 s"),
                                   ("nothing", "Heard nothing", "With a pill, 2.4 s"), ("mic-off", "Microphone off", "With a pill, 6 s"))):
        y = 122 + i * 87
        s.text(X, y - 2, n, 16, 600)
        s.text(X, y + 18, d, 13, 400, s.c["ink-muted"])
        for x in (212, 284, 356):
            s.disc(k, x, y)


def bubble_morph(s):
    """The mark becoming the voice, at 2.2 times its size."""
    s.rect(0, 0, W, H, s.c["bed"])
    s.text(X, 52, "From mark to voice", 24, 600, ls="-0.01em")
    frames = (("Resting", "The mark", lambda: s.disc("rest", 0, 0)), ("60 ms", "The strokes leave", lambda: unfolding(s, 0, 0, 60, .5)),
              ("130 ms", "They stretch and turn", lambda: unfolding(s, 0, 0, 130, .5)), ("220 ms", "They join the edge", lambda: unfolding(s, 0, 0, 220, .5)),
              ("Silence", "Nearly round, breathing", lambda: s.disc("quiet", 0, 0)), ("A loud voice", "Out and in, up to 6.5 dp", lambda: rim(s, 0, 0, 1, 2100)))
    for i, (head, sub, draw) in enumerate(frames):
        x, y = 20 + (i % 2) * 190, 76 + (i // 2) * 264
        s.rect(x, y, 181, 250, s.c["surface"], 20, s.c["rule"])
        s.add(f'<g transform="translate({x + 90.5} {y + 98}) scale(2.2)">')
        draw()
        s.add("</g>")
        s.text(x + 90.5, y + 210, head, 16, 600, None, "middle")
        s.text(x + 90.5, y + 231, sub, 13, 400, s.c["ink-muted"], "middle")


def material(s):
    """The materials, and the numbers behind them."""
    s.chrome((8, 40, W - 16, 292))
    s.text(X, 84, "Pane", 20, 600)
    s.para(X, 110, "Painted glass: a 90% tint over the Ember field, drawn once and kept. Text sits only here.", R - X, 14, s.c["ink"])
    for i, (a, b) in enumerate((("Corner", "28"), ("Thin rim", "8"), ("Gap to the screen edge", "8"), ("Blur", "None"))):
        s.text(X, 186 + i * 36, a, 14, 400, s.c["ink-muted"])
        s.text(R, 186 + i * 36, b, 14, 600, None, "end")
        if i < 3:
            s.line(X, 198 + i * 36, R, 198 + i * 36, s.c["rule"])
    s.glass(8, 344, W - 16, 112, 28, "window-glass", 6)
    s.text(X, 386, "Navigation bar", 20, 600)
    s.para(X, 412, "Painted glass: a 70% tint. The lens is the same glass at 50%. Blur: none.", R - X, 14, s.c["ink"])
    photo(s, 8, 468, W - 16, 388)
    s.smoke(24, 486, W - 48, 116, 28)
    s.text(50, 528, "Smoked glass", 20, 600, s.c["on-glass"])
    s.text(50, 554, "The button and its pills. Solid at 96%,", 14, 400, s.c["on-glass"])
    s.text(50, 574, "lit from the top left. Blur: none.", 14, 400, s.c["on-glass"])
    s.live("Live transcription", ["Solid behind the words, 88% at the", "foot. With blur: 95% to 10%, only", "where the phone supports it."], x=24, y=622)


SCREENS = [
    ("00-bubble-states", bubble_states, "The floating button in every state, over white, black and a picture"),
    ("00-bubble-morph", bubble_morph, "The mark turning into the voice, in six key frames"),
    ("00-material", material, "Glass: the materials and their values"),
    ("01-setup-welcome", welcome, "Setup: what J.O.T does"),
    ("02-setup-microphone", mic, "Setup: before Android asks for the microphone"),
    ("03-setup-microphone-off", mic_off, "Setup: the microphone was refused"),
    ("04-setup-model", model, "Setup: choose a speech model"),
    ("04b-setup-model-downloading", downloading, "Setup: model downloading"),
    ("04c-setup-model-stopped", stopped, "Setup: download stopped"),
    ("04d-setup-model-mismatch", mismatch, "Setup: the model failed its SHA-256 check"),
    ("04e-setup-model-ready", model_ready, "Setup: the model is ready"),
    ("04f-setup-model-less-memory", lambda s: model(s, True), "Setup: choose a model on a phone with less memory"),
    ("05-setup-speech-cloud", speech_cloud, "Setup: speech from a cloud provider, with a key"),
    ("06-setup-typing-disclosure", disclosure, "Setup: what the accessibility service does and doesn't do"),
    ("07-setup-typing-off", typing_off, "Setup: turning the accessibility service on"),
    ("08-setup-typing-on", typing_on, "Setup: the accessibility service is on"),
    ("09-setup-try-it", try_it, "Setup: practice take"),
    ("10-history", history, "History"),
    ("11-history-take-open", lambda s: history(s, 0), "History with one take open"),
    ("12-history-empty", history_empty, "History with no takes"),
    ("13-history-no-match", history_nomatch, "History search with no result"),
    ("14-history-typing-off", lambda s: history(s, banner=BANNER_TYPING), "History while the accessibility service is off"),
    ("15-history-microphone-off", lambda s: history(s, banner=BANNER_MIC), "History while the microphone is blocked"),
    ("16-history-model-missing", lambda s: history(s, banner=BANNER_MODEL), "History while no speech model is installed"),
    ("17-history-cloud-speech", lambda s: history(s, chip=("Audio goes to OpenAI", "warn")), "History while speech runs at a cloud provider"),
    ("20-dictionary", dictionary, "Dictionary"),
    ("21-dictionary-empty", lambda s: dictionary(s, ()), "Dictionary with no words"),
    ("22-dictionary-add", dictionary_add, "Add a word"),
    ("23-snippets", snippets, "Snippets"),
    ("24-snippets-empty", lambda s: snippets(s, ()), "Snippets, none yet"),
    ("25-snippet-new", snippet_new, "New snippet with a duplicate phrase"),
    ("30-meetings", meetings, "Meetings"),
    ("30b-meetings-synced", lambda s: meetings(s, SYNCED), "Meetings from the room, calls and a PC"),
    ("31-meeting-notes", meeting_notes, "Meeting notes"),
    ("31b-meeting-notes-in-drive", lambda s: meeting_notes(s, True), "Meeting notes saved to Google Drive"),
    ("32-meeting-recording", meeting_recording, "Meeting while recording"),
    ("33-meeting-notes-failed", meeting_failed, "Meeting whose notes failed"),
    ("34-meetings-empty", lambda s: meetings(s, ()), "Meetings, none yet"),
    ("35-meeting-over-app", meeting_pill, "The meeting pill over another app"),
    ("36-meeting-new", meeting_new, "New meeting: where the sound comes from"),
    ("37-meeting-add-recording", meeting_import, "Add a call recording or audio file"),
    ("40-settings", settings, "Settings"),
    ("40b-settings-cloud-speech", lambda s: settings(s, True), "Settings while speech runs at a cloud provider"),
    ("40c-settings-drive", lambda s: settings(s, drive=True), "Settings while Google Drive sync is on"),
    ("41-settings-speech", settings_speech(), "Settings: speech on this phone, with its models"),
    ("41b-settings-speech-cloud", settings_speech(1), "Settings: cloud speech on"),
    ("41c-settings-speech-key-refused", settings_speech(1, True), "Settings: the speech provider refused the key"),
    ("41d-settings-speech-server", settings_speech(2), "Settings: speech on your own server"),
    ("41e-settings-speech-service", settings_speech(3), "Settings: the phone's own speech service"),
    ("41f-settings-speech-provider", provider_pick, "Settings: choose a speech provider"),
    ("42-settings-cleanup-off", cleanup, "Settings: cleanup off"),
    ("43-settings-cleanup-cloud", lambda s: cleanup(s, 1), "Settings: cloud cleanup on"),
    ("44-settings-cleanup-key-refused", lambda s: cleanup(s, 1, True), "Settings: provider refused the key"),
    ("45-settings-styles", styles, "Settings: styles per app"),
    ("46-settings-style-pick", style_pick, "Settings: choose a style for one app"),
    ("47-settings-privacy", privacy, "Settings: privacy and deletion"),
    ("47b-settings-privacy-cloud-speech", lambda s: privacy(s, True), "Settings: privacy while speech runs at a cloud provider"),
    ("48-settings-delete-history", delete_all, "Delete all history, confirmation"),
    ("49-settings-drive-off", drive_off, "Google Drive, not connected"),
    ("49b-settings-drive-on", drive_on, "Google Drive, connected"),
    ("49c-settings-drive-recovery", drive_code, "Google Drive: the recovery code"),
    ("49d-settings-drive-full", lambda s: drive_on(s, True), "Google Drive is full"),
    ("50-bubble-resting", over("rest"), "The button when a field is selected"),
    ("51-bubble-idle", over("idle"), "The button after 3 seconds untouched"),
    ("52-bubble-dragging", dragging, "The button while it is dragged"),
    ("53-bubble-left-edge", over("rest", left=True), "The button on the left edge"),
    ("54-bubble-listening", over("listen"), "Listening"),
    ("55-bubble-processing", over("working"), "Transcribing and cleaning up"),
    ("56-bubble-typed", over("ok", SAID), "The words were typed"),
    ("57-bubble-cleanup-skipped", over("skipped", SAID), "Typed without cleanup"),
    ("58-bubble-held", over("rest", pill="held"), "Held for copy"),
    ("59-bubble-held-left-edge", over("rest", pill="held", left=True), "Held for copy, on the left edge"),
    ("60-bubble-copied", copied, "Copied"),
    ("61-bubble-heard-nothing", over("nothing", pill="nothing"), "Heard nothing"),
    ("62-bubble-microphone-off", over("mic-off", pill="mic-off"), "Microphone is off"),
    ("62b-bubble-no-model", over("rest", pill="no-model"), "No speech model yet"),
    ("62c-bubble-provider-unreachable", over("rest", pill="offline"), "The speech provider couldn't be reached"),
    ("63-live-start", live("quiet", "Listening", [B.LIVE_EMPTY], dot=True), "Live transcription before the first word"),
    ("64-live-listening", live("listen", "Listening", LIVE_LINES, "old one", dot=True), "Live transcription while listening"),
    ("65-live-cleaning-up", live("working", "Cleaning up", [*LIVE_LINES[:2], "morning so use that"]), "Live transcription while cleaning up"),
]


def main():
    for theme, pal in (("light", LIGHT), ("dark", DARK)):
        B.C = pal
        folder = OUT / theme
        folder.mkdir(parents=True, exist_ok=True)
        for name, fn, desc in SCREENS:
            s = Phone()
            fn(s)
            (folder / f"{name}.svg").write_text(s.svg(desc, f"{desc}. {theme} theme."), encoding="utf-8", newline="\n")
    B.C = LIGHT
    print(f"wrote {len(SCREENS)} screens in light and dark to design/wireframes/android-app/")


if __name__ == "__main__":
    main()
