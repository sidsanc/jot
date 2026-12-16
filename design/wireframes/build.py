# Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
"""Draw the J.O.T wireframe sheets as SVG from the design tokens.

    python design/wireframes/build.py

Mid-fidelity, light theme, at 1:1 pixel scale (1 px = 1 WinUI epx = 1 Android dp).
Sample content is synthetic.
"""
import math
import sys
from pathlib import Path
from xml.sax.saxutils import escape

sys.path.insert(0, str(Path(__file__).parents[1]))
from tokens_src import DARK, LIGHT as C  # noqa: E402

OUT = Path(__file__).parent
FONT = "'Google Sans',Roboto,'Segoe UI',Arial,sans-serif"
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
            self.rect(x, y, w, h, C["accent"], 4)
            fg = C["on-accent"]
        elif kind == "danger":
            self.rect(x, y, w, h, C["surface"], 4, C["danger"])
            fg = C["danger"]
        elif kind == "text":
            fg = C["accent-ink"]
        else:
            self.rect(x, y, w, h, C["surface"], 4, C["fold"])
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
            self.rect(x, y, w, h, C["accent"], h / 2)
            fg = C["on-accent"]
        elif kind == "tonal":
            self.rect(x, y, w, h, C["accent-wash"], h / 2)
            fg = C["ink"]
        elif kind == "outlined":
            self.rect(x, y, w, h, "none", h / 2, C["fold"])
            fg = C["accent-ink"]
        else:
            fg = C["accent-ink"]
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
                f'<linearGradient id="neon" x1="0" y1="1" x2="1" y2="0">' + ''.join(f'<stop offset="{i/3:.3f}" stop-color="{C["neon-" + str(i + 1)]}"/>' for i in range(4)) + '</linearGradient>'
                f'<linearGradient id="fade" x1="0" x2="1"><stop offset="0" stop-color="{C["surface"]}"/>'
                f'<stop offset="1" stop-color="{C["surface"]}" stop-opacity="0"/></linearGradient></defs>')
        return head + "".join(self.parts) + "</svg>\n"


# ---- the pill ------------------------------------------------------------------
PILL_W = {"listen-empty": 200, "listen": 400, "listen-long": 440, "transcribing": 200, "cleaning": 210,
          "inserted": 420, "skipped": 420, "held": 440, "copied": 240, "nothing": 220, "mic-off": 410,
          "model": 380, "rec": 340, "paused": 300, "notes": 230, "notes-ok": 300, "notes-failed": 420}
GLASS = "#141016"  # drawn at 92%: the 80% tint plus the blur a static drawing can't show
MARK = ('<circle cx="15.4" cy="11" r="5.6"/><path d="M26 3.6V13a9.4 9.4 0 0 1-18.23 3.21"/>'
        '<path d="M16.6 22.4V28.4M11 28.4h11.2"/>')


def mark(s, x, y, size, color=None, live=False):
    """The J.O.T mark (a mic drawn from J, O and T) on a 32 grid."""
    stroke = "url(#neon)" if live else (color or C["ink"])
    s.add(f'<g transform="translate({x} {y}) scale({size / 32})" fill="none" stroke="{stroke}" stroke-width="3.6" '
          f'stroke-linecap="round" stroke-linejoin="round">{MARK}</g>')


def ribbon(s, x, y, w, h, level=0.8):
    """A still frame of the voice ribbon: four neon strands, enveloped at both ends."""
    for i in range(4):
        amp = h * 0.46 * level * (0.65 + 0.35 * math.sin(i * 2.1 + 1))
        fq, ph = (0.9 if w < 120 else 1.3) + i * 0.4, i * 1.9
        n = max(24, int(w / 3))
        top = []
        for k in range(n + 1):
            u = k / n
            top.append((x + w * u, y + h / 2 + amp * math.sin(math.pi * u) ** 2.4 * math.sin(u * fq * 2 * math.pi + ph)))
        d = "M" + " L".join(f"{px:.1f} {py:.1f}" for px, py in top)
        lens = d + " L" + " L".join(f"{px:.1f} {2 * (y + h / 2) - py:.1f}" for px, py in reversed(top)) + " Z"
        c = C[f"neon-{i + 1}"]
        s.add(f'<path d="{lens}" fill="{c}" fill-opacity="0.18"/>')
        s.add(f'<path d="{d}" fill="none" stroke="{c}" stroke-width="1.6" stroke-linecap="round"/>')


def pill(s, x, y, kind, words="", h=44, w=None):
    """Draw one pill state at (x, y): smoked glass, the mark, the ribbon. Returns its width."""
    w = w or PILL_W[kind]
    r = h / 2
    s.add('<g filter="url(#lift)">')
    s.rect(x, y, w, h, GLASS, r, "#FFFFFF", 1, 'fill-opacity="0.92" stroke-opacity="0.14"')
    s.add("</g>")
    cy = y + h / 2
    tx = x + 46
    tb = cy + 5
    bl = y + h - 8
    on, mut = C["on-glass"], C["on-glass-muted"]
    live = kind in ("listen-empty", "listen", "listen-long", "rec")
    tone = {"nothing": mut, "paused": mut, "mic-off": C["danger-glass"], "notes-failed": C["danger-glass"],
            "model": C["warn-glass"]}.get(kind, on)
    mark(s, x + 12, cy - 11, 22, tone, live)

    def progress(frac, label):
        s.text(tx, tb - 2, label, 14, 400, mut)
        s.rect(tx, bl - 1, x + w - 18 - tx, 2, "#FFFFFF", 1, None, 1, 'fill-opacity="0.16"')
        s.rect(tx, bl - 1, (x + w - 18 - tx) * frac, 2, C["accent"], 1)

    def clipped(x0, x1, text, anchor="start", fill=None):
        tx0 = (x1 - x0) if anchor == "end" else 0
        s.add(f'<svg x="{x0}" y="{y}" width="{x1 - x0}" height="{h}" overflow="hidden">'
              f'<text x="{tx0}" y="{tb - y}" text-anchor="{anchor}" font-family="{FONT}" font-size="14" fill="{fill or on}">{escape(text)}</text></svg>')

    def action(label, filled=False):
        aw = len(label) * 7.4 + 26
        ax = x + w - 7 - aw
        if filled:
            s.rect(ax, y + 7, aw, h - 14, C["accent"], (h - 14) / 2)
        else:
            s.rect(ax, y + 7, aw, h - 14, "none", (h - 14) / 2, "#FFFFFF", 1, 'stroke-opacity="0.24"')
        s.text(ax + aw / 2, tb - 1, label, 13, 600, C["on-accent"] if filled else on, "middle")
        return ax

    if kind == "listen-empty":
        ribbon(s, tx, cy - 16, x + w - 16 - tx, 32)
    elif kind in ("listen", "listen-long"):
        ribbon(s, tx, cy - 16, 88, 32)
        end = x + w - (64 if kind == "listen-long" else 18)
        clipped(tx + 100, end, words, "end")
        s.rect(tx + 98, y + 6, 32, h - 12, GLASS, 0, None, 1, 'fill-opacity="0.0"')
        if kind == "listen-long":
            s.text(x + w - 18, tb, "0:42", 13, 400, mut, "end", mono=True)
    elif kind == "transcribing":
        progress(0.45, "Transcribing")
    elif kind == "cleaning":
        progress(0.84, "Cleaning up")
    elif kind == "notes":
        progress(0.6, "Writing notes")
    elif kind in ("inserted", "skipped", "copied"):
        stamp = "COPIED" if kind == "copied" else "INSERTED"
        s.text(tx, cy + 4, stamp, 11, 700, C["ok-glass"], ls="0.06em")
        sx = tx + len(stamp) * 8.6 + 8
        if kind == "skipped":
            s.text(sx, tb, "Cleanup skipped, timed out", 13, 400, C["warn-glass"])
        elif kind == "inserted":
            clipped(sx, x + w - 18, words)
        else:
            s.text(sx, tb, "Ready to paste", 14, 400, mut)
    elif kind == "held":
        s.text(tx, cy + 4, "HELD", 11, 700, mut, ls="0.06em")
        ax = action("Copy", True)
        clipped(tx + 44, ax - 10, words)
    elif kind == "nothing":
        s.text(tx, tb, "Heard nothing", 14, 400, mut)
    elif kind == "mic-off":
        s.text(tx, tb, "Microphone is off for J.O.T", 14, 400, on)
        action("Open settings")
    elif kind == "model":
        s.text(tx, tb, "No speech model yet", 14, 400, on)
        action("Download")
    elif kind in ("rec", "paused"):
        lx = tx
        if kind == "rec":
            ribbon(s, tx, cy - 13, 52, 26, 0.6)
            lx = tx + 62
        s.text(lx, tb, "Meeting" if kind == "rec" else "Paused", 14, 400, on if kind == "rec" else mut)
        s.text(lx + (66 if kind == "rec" else 58), tb, "12:04", 13, 400, on if kind == "rec" else mut, mono=True)
        bx = action("Stop", True)
        pw = len("Pause") * 7.4 + 26
        s.rect(bx - 6 - pw, y + 7, pw, h - 14, "none", (h - 14) / 2, "#FFFFFF", 1, 'stroke-opacity="0.24"')
        s.text(bx - 6 - pw / 2, tb - 1, "Pause" if kind == "rec" else "Resume", 13, 600, on, "middle")
    elif kind == "notes-ok":
        s.text(tx, tb, "Notes ready", 14, 400, on)
        action("Open")
    elif kind == "notes-failed":
        s.text(tx, tb, "Notes failed. Audio and transcript kept", 14, 400, on)
        action("Retry")
    return w


def edge_light(s, x, y, w, h, light):
    """Light round a capsule's edge, as shells/windows/src/pill.rs draws it. `light(u)` gives a colour
    and a strength for u from 0 to 1, clockwise from the top left shoulder."""
    r = h / 2
    straight = w - h
    total = 2 * straight + 2 * math.pi * r

    def at(u):
        d = u % 1 * total
        if d < straight:
            return x + r + d, y
        d -= straight
        if d < math.pi * r:
            return x + w - r + r * math.sin(d / r), y + r - r * math.cos(d / r)
        d -= math.pi * r
        if d < straight:
            return x + w - r - d, y + h
        d -= straight
        return x + r - r * math.sin(d / r), y + r + r * math.cos(d / r)

    n = 72
    for width, k in ((7, 0.10), (4, 0.22), (1.6, 1)):
        for i in range(n):
            colour, strength = light((i + 0.5) / n)
            if strength > 0.02:
                (x0, y0), (xm, ym), (x1, y1) = (at((i + j) / n) for j in (0, 0.5, 1.04))
                s.add(f'<path d="M{x0:.2f} {y0:.2f}L{xm:.2f} {ym:.2f}L{x1:.2f} {y1:.2f}" fill="none" stroke="{colour}" '
                      f'stroke-width="{width}" stroke-opacity="{strength * k:.2f}"/>')


def neon_loop(u):
    """The four neons as one loop: ember, rose, lilac, amber."""
    at = u % 1 * 4
    i, t = int(at), at % 1
    t = t * t * (3 - 2 * t)
    a, b = (C[f"neon-{(1, 3, 4, 2)[j % 4]}"] for j in (i, i + 1))
    return "#" + "".join(f"{round(int(a[k:k + 2], 16) * (1 - t) + int(b[k:k + 2], 16) * t):02X}" for k in (1, 3, 5))


def trace(u):
    """One line of light with a tail that fades behind it, for `edge_light`."""
    along = min((0.4 - u) % 1 / 0.6, 1)
    return neon_loop(0.75 + 0.75 * min(along * 1.3, 1)), (1 - along) ** 0.8


def wash(s, x, y, w, h, ok):
    """A capsule glowing: all four neons when the words landed, amber when cleanup was skipped."""
    # The light fills the glass: the edge colours washing inwards.
    four = [C[f"neon-{i}"] for i in (1, 3, 2, 4)] if ok else [C["warn-glass"]] * 4
    s.n_wash = getattr(s, "n_wash", 0) + 1
    ids = [f"wash{s.n_wash}{i}" for i in "ab"]
    for gid, (left, right), (y0, y1) in zip(ids, (four[:2], four[2:]), ((0.75, 0.15), (0.05, 0.75))):
        s.add(f'<defs><linearGradient id="{gid}" x1="0" x2="1"><stop offset="0.1" stop-color="{left}"/><stop offset="0.9" stop-color="{right}"/></linearGradient>'
              f'<linearGradient id="{gid}m" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="{y0}"/>'
              f'<stop offset="1" stop-color="#FFFFFF" stop-opacity="{y1}"/></linearGradient>'
              f'<mask id="{gid}k" maskUnits="userSpaceOnUse" x="{x}" y="{y}" width="{w}" height="{h}"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="url(#{gid}m)"/></mask></defs>')
        s.rect(x, y, w, h, f"url(#{gid})", h / 2, extra=f'mask="url(#{gid}k)"')
    edge_light(s, x, y, w, h, lambda u: (neon_loop(u) if ok else C["warn-glass"], 1))


def compact(s, x, y, kind):
    """The Windows dictation pill: 96 x 28, no words. The ribbon, a light on its edge, or one glyph."""
    w, h = 96, 28
    s.add('<g filter="url(#lift)">')
    s.rect(x, y, w, h, GLASS, h / 2, "#FFFFFF", 1, 'fill-opacity="0.92" stroke-opacity="0.14"')
    s.add("</g>")
    cx, cy = x + w / 2, y + h / 2

    def stroke(d, color, width, opacity=1):
        s.add(f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{width}" stroke-opacity="{opacity}" '
              'stroke-linecap="round" stroke-linejoin="round"/>')

    if kind == "listen":
        ribbon(s, x + 12, cy - 10, 72, 20)
    elif kind == "transcribing":
        edge_light(s, x, y, w, h, trace)
    elif kind in ("ok", "skipped"):
        wash(s, x, y, w, h, kind == "ok")
    elif kind == "held":
        stroke(f"M{cx - 2.7} {cy - 4.4}v-0.1a2 2 0 0 1 2-2h5a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2", C["on-glass"], 1.5, 0.55)
        s.rect(cx - 6.2, cy - 2.8, 9, 9, "none", 2, C["on-glass"], 1.5)
    elif kind == "nothing":
        stroke(f"M{cx - 20} {cy}h40", C["on-glass-muted"], 1.75, 0.45)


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
    s.rect(sx, sy, sw, 52, C["surface"])
    s.icon("back", sx + 14, sy + 16, 20)
    s.circle(sx + 58, sy + 26, 14, "#C9CFDB")
    s.text(sx + 80, sy + 31, "Priya", 15, 600)
    msgs = [("left", "Can you send the deck before the review?"), ("right", "Yes, give me ten minutes."),
            ("left", "Thanks!")]
    yy = sy + 80
    for side, m in msgs:
        bw = min(sw - 80, len(m) * 7.2 + 24)
        bx = sx + 14 if side == "left" else sx + sw - 14 - bw
        s.rect(bx, yy, bw, 40, C["surface"] if side == "left" else C["accent-wash"], 14)
        s.text(bx + 12, yy + 25, m, 12.5)
        yy += 54
    fy = sy + 292
    s.rect(sx + 10, fy, sw - 64, 44, C["surface"], 22, C["accent-ink"] if focused else C["rule"], 2 if focused else 1)
    if typed:
        s.text(sx + 26, fy + 27, typed, 13.5)
    else:
        s.text(sx + 26, fy + 27, "Message", 13.5, 400, C["ink-muted"])
    if focused:
        cx = sx + 26 + len(typed) * 6.9 + (1 if typed else 0)
        s.line(cx, fy + 13, cx, fy + 31, C["accent-ink"], 1.5)
    s.circle(sx + sw - 28, fy + 22, 20, C["accent"])
    s.icon("send", sx + sw - 37, fy + 13, 18, C["on-accent"])
    keyboard(s, sx, fy + 58, sw)
    return fy


def fab(s, cx, cy, state="rest"):
    """The Android floating button: a 56dp smoked-glass disc with the mark, edge-snapped."""
    if state == "live":
        s.circle(cx, cy, 34, C["neon-3"], None)
        s.parts[-1] = s.parts[-1].replace("/>", ' fill-opacity="0.18"/>')
    s.add('<g filter="url(#lift)">')
    s.rect(cx - 28, cy - 28, 56, 56, GLASS, 28, "#FFFFFF", 1, 'fill-opacity="0.92" stroke-opacity="0.14"')
    s.add("</g>")
    if state == "live":
        s.circle(cx, cy, 29, "none", C["accent"], 2)
    mark(s, cx - 13, cy - 13, 26, C["on-glass"], state == "live")


def window(s, x, y, w, h, title="J.O.T"):
    s.add('<g filter="url(#lift)">')
    s.rect(x, y, w, h, C["surface"], 8, C["rule"])
    s.add("</g>")
    s.text(x + 16, y + 21, title, 12, 400, C["ink-muted"])
    for i, g in enumerate(("−", "□", "×")):
        s.text(x + w - 112 + i * 40, y + 21, g, 13, 400, C["ink-muted"], "middle")
    return x, y + 32, w, h - 32


NAV = [("clock", "History"), ("book", "Dictionary"), ("snippet", "Snippets"), ("style", "Styles"),
       ("people", "Meetings"), ("gear", "Settings")]


def sidebar(s, x, y, h, active, w=216):
    s.rect(x, y, w, h, C["surface-sunk"])
    s.line(x + w, y, x + w, y + h, C["rule"])
    s.text(x + 24, y + 40, "J.O.T", 18, 700, C["ink"], ls="0.02em")
    for i, (ic, label) in enumerate(NAV):
        iy = y + 72 + i * 44
        if label == active:
            s.rect(x + 10, iy, w - 20, 36, C["accent-wash"], 4)
            s.rect(x + 10, iy + 10, 3, 16, C["accent-ink"], 1.5)
        s.icon(ic, x + 26, iy + 8, 20, C["accent-ink"] if label == active else C["ink"])
        s.text(x + 58, iy + 23, label, 14, 600 if label == active else 400)
    s.icon("lock", x + 24, y + h - 42, 16, C["ink-muted"])
    s.text(x + 46, y + h - 29, "Stored on this PC only", 12, 400, C["ink-muted"])
    return x + w


def fold(s, x, y, w, label):
    s.text(x, y, label, 13, 600, C["ink-muted"])
    s.line(x + len(label) * 7.4 + 12, y - 4, x + w, y - 4, C["fold"])


# ================================================================================
def sheet_dictation_windows():
    s = Sheet(1600, 1300, "Dictation on Windows: the pill",
              "Tap F8, speak, tap F8 again. Every state the app draws, at 1:1.")
    # context: a desktop at half scale
    X, Y = 64, 150
    s.rect(X, Y, 720, 405, "#D9DEE8", 10)
    s.add(f'<g transform="translate({X} {Y}) scale(0.5)">')
    s.rect(120, 60, 1200, 620, C["surface"], 8, C["rule"])
    s.text(150, 100, "Re: launch checklist", 26, 600)
    for i in range(6):
        s.rect(150, 140 + i * 40, 900 - (i % 3) * 140, 14, "#E3E6EE", 7)
    s.rect(150, 420, 1140, 200, C["surface"], 6, C["accent-ink"], 2)
    s.text(172, 462, "Hi team, the Windows build is ready for", 26)
    s.line(650, 440, 650, 472, C["accent-ink"], 2)
    s.rect(0, 770, 1440, 40, "#C9CED9")
    compact(s, 720 - 48, 770 - 24 - 28, "listen")
    s.add("</g>")
    s.line(X + 464, Y + 372, X + 464, Y + 385, C["accent-ink"], 1)
    s.text(X + 470, Y + 377, "24 px above the taskbar", 11, 400, C["ink"])
    nx = 840
    s.note(nx, Y + 10, "Where it sits",
           "Bottom-centre of the monitor with the focused window, 24 px above the taskbar. It never follows the caret: "
           "that would mean reading other apps, and J.O.T promises not to. It never takes focus or covers the insertion point.", 640)
    s.note(nx, Y + 120, "When it appears",
           "On F8, before any audio arrives: the glass appears and the ribbon starts moving at once. F8 again ends the take. "
           "Esc cancels it, and nothing is stored.", 640)
    s.note(nx, Y + 230, "How it reads",
           "Ribbon moving = microphone live. A line of light tracing the edge = working. The whole pill glowing = typed. Copy icon = click to copy. "
           "There are no words on the pill, so Narrator must announce each state (not built yet).", 640)
    s.note(nx, Y + 340, "Size",
           "96 x 28 in every state. It never grows, so it never covers more of the app underneath.", 640)

    rows = [
        ("Listening", "F8", "listen", "The ribbon is moving as soon as the key is down. Its height follows the voice; silence settles it to a calm, low wave."),
        ("Transcribing", "F8 again, and while cleaning up", "transcribing", "The ribbon dissolves and its light moves to the edge: one line, tracing round the pill every 1.5 s, with a tail that fades behind it."),
        ("Inserted", "Text typed into the field", "ok", "The whole pill glows, then fades away. 0.85 s, plus a 0.38 s fade."),
        ("Inserted, cleanup skipped", "Cleanup failed or timed out", "skipped", "The same glow in amber, for 1.4 s. The resolved transcript was typed."),
        ("Held for Copy", "Field changed, secure, or unverifiable", "held",
         "Nothing was typed. Click anywhere on the pill or press Ctrl+C to copy. Stays until copied, dismissed (Esc) or replaced by a new take. History waits for the copy."),
        ("Copied", "Pill clicked, or Ctrl+C", "ok", "The same glow as Inserted. Now it is written to history."),
        ("Heard nothing", "Empty transcript", "nothing", "Not an error. The line lies flat and dim; nothing inserted or stored. Leaves after 2.4 s."),
    ]
    y0 = 640
    s.text(64, y0 - 24, "State", 13, 600, C["ink-muted"])
    s.text(400, y0 - 24, "Pill (1:1)", 13, 600, C["ink-muted"])
    s.text(900, y0 - 24, "Behaviour", 13, 600, C["ink-muted"])
    for i, (name, trig, kind, body) in enumerate(rows):
        yy = y0 + i * 86
        s.line(64, yy - 8, 1536, yy - 8, C["rule"])
        s.text(64, yy + 22, name, 15, 600)
        s.text(64, yy + 42, trig, 13, 400, C["ink-muted"])
        compact(s, 400, yy + 16, kind)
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
    pill(s, sx + 8, sy + 176, "listen", "the Windows numbers are in the deck", h=52, w=sw - 80)
    fab(s, sx + sw - 36, sy + 200, "live"); s.add("</g>")
    # 3 inserted
    sx, sy, sw, sh, cp = phone(s, xs[2], 230, "3. Inserted", "The service types the final text into the field and checks only the character before the cursor. Then the pill folds back.")
    s.add(f'<g clip-path="url(#{cp})">'); chat(s, sx, sy, sw, "The Windows numbers are in…")
    pill(s, sx + 8, sy + 176, "inserted", "", h=52, w=sw - 80)
    fab(s, sx + sw - 36, sy + 200); s.add("</g>")
    # 4 held
    sx, sy, sw, sh, cp = phone(s, xs[3], 230, "4. Couldn't type", "The field changed or refused the text. It waits with Copy. History waits for the copy.")
    s.add(f'<g clip-path="url(#{cp})">'); chat(s, sx, sy, sw)
    pill(s, sx + 8, sy + 176, "held", "The Windows numbers are…", h=52, w=sw - 80)
    fab(s, sx + sw - 36, sy + 200); s.add("</g>")
    # 5 service off: J.O.T app home
    sx, sy, sw, sh, cp = phone(s, xs[4], 230, "5. Typing is off", "If the service is off there is no button. J.O.T's own screen says so and reopens the disclosure.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 20, sy + 44, "J.O.T", 24, 700)
    s.rect(sx + 14, sy + 76, sw - 28, 180, C["surface"], 16, C["rule"])
    s.circle(sx + 38, sy + 106, 6, "none", C["ink-faint"])
    s.text(sx + 54, sy + 111, "Typing is off", 16, 600)
    s.para(sx + 32, sy + 140, "J.O.T can't type into other apps until its accessibility service is on.", sw - 64, 13.5)
    s.mbutton(sx + 32, sy + 196, "Turn on typing")
    s.rect(sx + 14, sy + 272, sw - 28, 64, C["surface"], 16, C["rule"])
    s.text(sx + 32, sy + 300, "Microphone", 14, 600); s.text(sx + sw - 32, sy + 300, "Allowed", 13, 400, C["ok"], "end")
    s.text(sx + 32, sy + 322, "Cleanup", 13, 400, C["ink-muted"]); s.text(sx + sw - 32, sy + 322, "Off", 13, 400, C["ink-muted"], "end")
    s.add("</g>")
    s.note(64, 900, "Touch and access",
           "56 dp glass button with the mark, 52 dp glass pill. Live: the mark lights with the neon and an ember ring circles the button. TalkBack: the button is 'J.O.T dictation, hold to talk'; state changes are announced. Idle 3 s → 72% opacity. "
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
             ("lock", "Reads only the character before your cursor, for spacing."),
             ("mic", "Listens only while you hold the button. Audio is dropped when you let go."),
             ("gear", "Asks Android for on-device speech first.")]
    yy = sy + 124
    for ic, t in facts:
        s.icon(ic, sx + 22, yy - 15, 20, C["accent-ink"])
        yy = s.para(sx + 54, yy, t, sw - 80, 14, C["ink"]) + 12
    s.text(sx + 22, yy + 8, "Read the privacy notes", 13.5, 600, C["accent-ink"])
    s.mbutton(sx + 22, sy + sh - 128, "Accept and continue", w=sw - 44)
    s.mbutton(sx + 22, sy + sh - 78, "Not now", "text", w=sw - 44)
    s.add("</g>")
    # 2 microphone
    sx, sy, sw, sh, cp = phone(s, xs[1], 230, "2. Microphone", "J.O.T's reason comes first; then Android's own dialog.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "Allow the microphone", 22, 600)
    s.para(sx + 22, sy + 84, "J.O.T hears you only while you hold the button. Nothing is recorded to storage.", sw - 44, 14)
    s.rect(sx, sy, sw, sh, "#000000", extra='opacity="0.32"')
    s.rect(sx + 20, sy + 170, sw - 40, 250, C["surface"], 28)
    s.icon("mic", sx + sw / 2 - 12, sy + 192, 24, C["accent-ink"])
    s.para(sx + 44, sy + 248, "Allow J.O.T to record audio?", sw - 88, 17, C["ink"], 24)
    for i, t in enumerate(("While using the app", "Only this time", "Don't allow")):
        s.rect(sx + 36, sy + 296 + i * 40, sw - 72, 34, C["accent-wash"] if i == 0 else C["surface"], 17)
        s.text(sx + sw / 2, sy + 318 + i * 40, t, 13.5, 600, C["accent-ink"], "middle")
    s.text(sx + sw / 2, sy + 446, "Android system dialog", 11, 400, C["surface"], "middle")
    s.add("</g>")
    # 3 accessibility
    sx, sy, sw, sh, cp = phone(s, xs[2], 230, "3. Turn on typing", "Steps match Android's own labels. The status updates when the user comes back.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "Turn on J.O.T typing", 22, 600)
    s.rect(sx + 22, sy + 74, 92, 28, C["surface"], 8, C["fold"])
    s.circle(sx + 38, sy + 88, 4.5, "none", C["ink-faint"])
    s.text(sx + 50, sy + 93, "Typing off", 12.5, 600, C["ink-muted"])
    steps = ["Open Accessibility settings", "Choose Installed apps, then J.O.T", "Turn on Use J.O.T"]
    for i, t in enumerate(steps):
        yy = sy + 140 + i * 64
        s.circle(sx + 36, yy, 14, C["accent-wash"])
        s.text(sx + 36, yy + 5, str(i + 1), 13, 700, C["accent-ink"], "middle")
        s.para(sx + 62, yy + 5, t, sw - 90, 14, C["ink"])
    s.mbutton(sx + 22, sy + sh - 78, "Open accessibility settings", w=sw - 44)
    s.add("</g>")
    # 4 practice
    sx, sy, sw, sh, cp = phone(s, xs[3], 230, "4. Try it here", "A fixture field inside J.O.T. Nothing typed here is stored.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 22, sy + 52, "Try it here", 22, 600)
    s.para(sx + 22, sy + 84, "Hold the button, say “testing one two three”, then let go.", sw - 44, 14)
    s.rect(sx + 22, sy + 150, sw - 44, 96, C["surface"], 12, C["accent-ink"], 2)
    s.line(sx + 38, sy + 168, sx + 38, sy + 188, C["accent-ink"], 1.5)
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
        s.rect(sx + 14, yy, sw - 28, 48, C["surface"], 12, C["rule"])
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
              "A separate window. History is one strip per take, a fold between days. Synthetic history.")
    cx, cy, cw, ch = window(s, 64, 140, 1280, 800)
    x0 = sidebar(s, cx, cy, ch, "History")
    X = x0 + 40
    R = cx + cw - 40
    s.text(X, cy + 56, "History", 24, 600)
    s.rect(R - 280, cy + 30, 280, 34, C["surface-sunk"], 4, C["rule"])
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
        s.rect(X, yy, R - X, hh, C["accent-wash"] if sel else C["surface"], 12, C["accent-ink"] if sel else C["rule"])
        s.text(X + 18, yy + 26, t, 13, 400, C["ink-muted"], mono=True)
        s.text(X + 86, yy + 26, app, 13, 600, C["ink"])
        s.add(f'<svg x="{X + 86}" y="{yy + 32}" width="{R - X - 330}" height="24" overflow="hidden">'
              f'<text x="0" y="17" font-family="{FONT}" font-size="14.5" fill="{C["ink"]}">{escape(text)}</text></svg>')
        bar = secs * 8
        s.rect(R - 220, yy + 20, 96, 4, C["rule"], 2)
        s.rect(R - 220, yy + 20, bar, 4, C["ink-faint"] if not sel else C["accent-ink"], 2)
        s.text(R - 112, yy + 26, f"0:{secs:02d}", 12.5, 400, C["ink-muted"], mono=True)
        s.text(R - 18, yy + 26, stamp, 11, 700, C["ok"], "end", ls="0.06em")
        if sel:
            s.button(X + 86, yy + 62, "Copy", "filled", icon="copy")
            s.button(X + 186, yy + 62, "Delete", "outline", icon="trash")
            s.text(X + 290, yy + 83, "Typed into Outlook. Cleanup: off.", 12.5, 400, C["ink-muted"])
        yy += hh + 8
    fold(s, X, yy + 30, R - X, "Yesterday")
    yy += 46
    s.rect(X, yy, R - X, 60, C["surface"], 12, C["rule"])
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
    s.rect(X, Y, R - X - 84, 34, C["surface-sunk"], 4, C["rule"])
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
        s.rect(X, yy, R - X, 50, C["surface"], 12, C["rule"])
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
        s.rect(X, yy, R - X, 64, C["surface"], 12, C["rule"])
        s.rect(X + 14, yy + 14, 36, 36, C["surface-sunk"], 8, C["rule"])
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
        s.circle(X + 10, yy + 14, 8, C["surface"], C["accent-ink"] if on else C["ink-faint"], 1.5)
        if on:
            s.circle(X + 10, yy + 14, 4, C["accent-ink"])
        s.text(X + 30, yy + 19, k, 14.5, 600 if on else 400)
        s.text(X + 30, yy + 39, v, 12.5, 400, C["ink-muted"])
    yy = Y + 250
    s.line(X, yy, R, yy, C["fold"])
    s.text(X, yy + 32, "Hold to talk", 14.5); s.rect(R - 140, yy + 12, 50, 28, C["surface-sunk"], 4, C["rule"])
    s.text(R - 115, yy + 31, "F8", 13, 600, C["ink"], "middle"); s.text(R, yy + 31, "Change", 13, 600, C["accent-ink"], "end")
    s.text(X, yy + 72, "Speech model", 14.5)
    s.text(X + 140, yy + 72, "ggml-small · 488 MB · verified", 13, 400, C["ink-muted"], mono=True)
    s.text(R, yy + 72, "Change", 13, 600, C["accent-ink"], "end")
    s.text(X, yy + 112, "Delete everything", 14.5, 600, C["danger"])
    s.text(X + 150, yy + 112, "History, dictionary, snippets, styles, meetings", 12.5, 400, C["ink-muted"])
    return s


def sheet_library_android():
    s = Sheet(1480, 940, "Library on Android",
              "Material 3: top app bar, navigation bar, one FAB where there is one primary action. Synthetic entries.")
    xs = [64 + i * 344 for i in range(4)]

    def navbar(sx, sy, sw, sh, active):
        y = sy + sh - 72
        s.rect(sx, y, sw, 72, C["surface-sunk"])
        items = [("clock", "History"), ("book", "Words"), ("snippet", "Snippets"), ("people", "Meetings"), ("gear", "Settings")]
        for i, (ic, lab) in enumerate(items):
            cx = sx + sw / 10 + i * sw / 5
            if lab == active:
                s.rect(cx - 26, y + 10, 52, 30, C["accent-wash"], 15)
            s.icon(ic, cx - 10, y + 15, 20, C["accent-ink"] if lab == active else C["ink"])
            s.text(cx, y + 58, lab, 11, 600 if lab == active else 400, C["ink"], "middle")

    sx, sy, sw, sh, cp = phone(s, xs[0], 230, "History", "Folds between days. Tap a take to copy or delete it.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 18, sy + 40, "History", 22, 600); s.icon("search", sx + sw - 42, sy + 22, 22)
    s.text(sx + 18, sy + 84, "1,284", 28, 600); s.text(sx + 104, sy + 84, "words today", 13, 400, C["ink-muted"])
    fold(s, sx + 18, sy + 120, sw - 36, "Today")
    for i, (t, app, text, secs, stamp) in enumerate(HISTORY[:4]):
        yy = sy + 134 + i * 104
        s.rect(sx + 12, yy, sw - 24, 96, C["surface"], 12, C["rule"])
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
    s.rect(sx + sw - 156, sy + sh - 150, 138, 56, C["accent-wash"], 16)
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
        s.circle(sx + 34, yy + 22, 10, C["bed"], C["accent-ink"] if on else C["ink-muted"], 2)
        if on:
            s.circle(sx + 34, yy + 22, 5, C["accent-ink"])
        s.text(sx + 62, yy + 22, k, 15.5)
        s.text(sx + 62, yy + 44, v, 13, 400, C["ink-muted"])
    navbar(sx, sy, sw, sh, "Settings"); s.add("</g>")

    sx, sy, sw, sh, cp = phone(s, xs[3], 230, "Delete all history", "M3 dialog: it interrupts because it can't be undone.")
    s.add(f'<g clip-path="url(#{cp})">')
    s.text(sx + 18, sy + 40, "History", 22, 600)
    s.rect(sx, sy, sw, sh, "#000000", extra='opacity="0.32"')
    s.rect(sx + 18, sy + 170, sw - 36, 226, C["surface"], 28)
    s.icon("trash", sx + sw / 2 - 12, sy + 194, 24, C["danger"])
    s.text(sx + sw / 2, sy + 250, "Delete all history?", 20, 600, C["ink"], "middle")
    s.para(sx + 42, sy + 282, "This removes 1,284 takes from this phone. It can't be undone.", sw - 84, 13.5)
    s.text(sx + sw - 140, sy + 372, "Cancel", 14, 600, C["accent-ink"], "end")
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
    s.para(64, 380, "The meeting pill is the same glass with a small ribbon, the word Meeting and a running clock, so it can't be mistaken for a dictation take. It stays on screen for the whole meeting. Pause closes the mic (muted mark, no ribbon). Stop: transcript first, then notes. If notes fail, nothing is lost and Retry runs the notes again without recording again.", 1400, 13.5)

    cx, cy, cw, ch = window(s, 64, 460, 1472, 680)
    x0 = sidebar(s, cx, cy, ch, "Meetings")
    # list column
    s.rect(x0, cy, 300, ch, C["surface"])
    s.line(x0 + 300, cy, x0 + 300, cy + ch, C["rule"])
    s.text(x0 + 24, cy + 50, "Meetings", 22, 600)
    s.button(x0 + 24, cy + 70, "Start meeting", "filled", icon="mic", w=252)
    s.text(x0 + 24, cy + 128, "Audio is kept only for meetings you start.", 12, 400, C["ink-muted"])
    ms = [("Design review", "Today 14:00", "42:18", True), ("Weekly sync", "Mon 10:00", "31:05", False), ("1:1 with Priya", "Fri 16:30", "24:40", False)]
    for i, (t, d, dur, sel) in enumerate(ms):
        yy = cy + 150 + i * 70
        s.rect(x0 + 12, yy, 276, 62, C["accent-wash"] if sel else C["surface"], 12, C["accent-ink"] if sel else C["rule"])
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
    s.rect(X, cy + 172, R - X, 40, C["surface-sunk"], 12)
    s.icon("lock", X + 14, cy + 184, 16, C["ink-muted"])
    s.text(X + 38, cy + 197, "Audio on this PC · 38 MB", 13, 400, C["ink"], mono=True)
    s.text(R - 16, cy + 197, "Delete audio", 13, 600, C["danger"], "end")
    s.text(X, cy + 250, "Notes", 14, 400, C["ink-muted"])
    s.text(X + 70, cy + 250, "Transcript", 14, 600, C["accent-ink"])
    s.line(X + 70, cy + 260, X + 146, cy + 260, C["accent-ink"], 2)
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
        s.rect(X, yy, R - X, 48, C["accent-wash"] if on else C["surface"], 8, C["accent-ink"] if on else C["rule"])
        s.circle(X + 20, yy + 24, 7, C["surface"], C["accent-ink"] if on else C["ink-faint"], 1.5)
        if on:
            s.circle(X + 20, yy + 24, 3.5, C["accent-ink"])
        s.text(X + 38, yy + 21, n, 14, 600); s.text(X + 38, yy + 38, note, 12, 400, C["ink-muted"])
        s.text(R - 14, yy + 29, size, 12.5, 400, C["ink"], "end", mono=True)
    s.button(R - 110, B - 34, "Download", "filled", icon="download", w=110)

    X, Y, R, B = card(1, "2. Downloading", "")
    s.text(X, Y + 30, "Downloading Small", 20, 600)
    s.text(X, Y + 112, "62%", 40, 600)
    s.text(R, Y + 112, "302 of 488 MB", 13, 400, C["ink-muted"], "end", mono=True)
    s.line(X, Y + 134, R, Y + 134, C["rule"], 2); s.line(X, Y + 134, X + (R - X) * 0.62, Y + 134, C["accent-ink"], 2)
    s.text(X, Y + 164, "About 1 minute left", 13, 400, C["ink-muted"])
    s.para(X, Y + 210, "You can close this window; the download keeps going and resumes if the connection drops.", R - X, 13)
    s.button(R - 84, B - 34, "Cancel", "outline", w=84)

    X, Y, R, B = card(2, "3. Verifying", "")
    s.text(X, Y + 30, "Checking the file", 20, 600)
    s.para(X, Y + 58, "Comparing its SHA-256 with the published value before J.O.T loads it.", R - X, 13.5)
    s.line(X, Y + 134, R, Y + 134, C["rule"], 2); s.line(X, Y + 134, X + (R - X) * 0.85, Y + 134, C["accent-ink"], 2)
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
    s.para(X, Y + 58, "Small is verified and loaded. Tap F8 in any text field and speak.", R - X, 13.5)
    pill(s, X, Y + 130, "listen-empty")
    s.text(X, Y + 196, "This is what you'll see while you talk.", 12.5, 400, C["ink-muted"])
    s.button(R - 120, B - 34, "Open Library", "outline", w=120)
    return s


def live_pane(s, x, y, pal, status, lines, dot=False, tail="", w=480, clear=66, stops=(0.95, 0.86, 0.48, 0.10)):
    """The live transcription window at 1:1. Values are from shells/windows/src/live_pane.rs.
    `stops` is the tint at the top, under the last line, and at the middle and end of the clear part."""
    s.n_live = getattr(s, "n_live", 0) + 1
    gid = f"live{s.n_live}"
    dark = pal is DARK
    h = 40 + len(lines) * 27 + clear
    top, low = ("#17121A", "#45201A") if dark else ("#FDFCFC", "#FFDACA")
    words = (h - clear) / h
    s.add(f'<defs><linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}" stop-opacity="{stops[0]:.2f}"/>'
          f'<stop offset="{words:.3f}" stop-color="{top}" stop-opacity="{stops[1]:.2f}"/>'
          f'<stop offset="{(1 + words) / 2:.3f}" stop-color="{low}" stop-opacity="{stops[2]:.2f}"/>'
          f'<stop offset="0.97" stop-color="{low}" stop-opacity="{stops[3]:.2f}"/></linearGradient>'
          f'<linearGradient id="{gid}e" x1="0" y1="0" x2="0" y2="1"><stop offset="0.4" stop-color="#FFFFFF" stop-opacity="0.12"/>'
          f'<stop offset="1" stop-color="#FFFFFF" stop-opacity="0.9"/></linearGradient></defs>')
    s.rect(x, y, w, h, f"url(#{gid})", 30, f"url(#{gid}e)", 1.2)
    if dot:
        s.circle(x + 29, y + 24, 3.5, pal["accent"])
    s.text(x + (40 if dot else 26), y + 28.5, status, 13, 600, pal["ink"])
    for i, line in enumerate(lines):
        last = i == len(lines) - 1 and tail
        extra = f'<tspan fill="{pal["ink-muted"]}"> {escape(tail)}</tspan>' if last else ""
        s.add(f'<text x="{x + 26}" y="{y + 60 + i * 27}" font-family="{FONT}" font-size="18" '
              f'fill="{pal["ink"] if lines[0] != LIVE_EMPTY else pal["ink-muted"]}">{escape(line)}{extra}</text>')
    return h


LIVE_EMPTY = "Your words appear here as you speak."


def sheet_live():
    s = Sheet(1600, 1230, "Live transcription, Windows",
              "Optional, off by default. The words as they are heard, before cleanup, at 1:1. The app blurs the desktop behind it; a drawing can't.")
    said = ["so I was thinking we could move the review to Friday", "because the Windows build needs one more day and", "the notes are already in the deck so nobody has"]
    for x, pal, name in ((64, C, "Light"), (680, DARK, "Dark")):
        s.text(x, 150, name, 15, 600, C["ink"])
        gid = f"desk{name}"
        s.add(f'<defs><linearGradient id="{gid}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8FC7CF"/>'
              f'<stop offset="0.5" stop-color="#E3B9A6"/><stop offset="1" stop-color="#C9763F"/></linearGradient></defs>')
        s.rect(x, 166, 560, 1000, f"url(#{gid})", 12)
        y = 206
        y += live_pane(s, x + 40, y, pal, "Listening", [LIVE_EMPTY], dot=True) + 40
        y += live_pane(s, x + 40, y, pal, "Listening", said + ["to wait for me to send"], dot=True, tail="them again") + 40
        y += live_pane(s, x + 40, y, pal, "Cleaning up", said) + 24
        compact(s, x + 280 - 48, y, "transcribing")
        y += 28 + 40
        y += live_pane(s, x + 40, y, pal, "Typed", ["So I was thinking we could move the review to Friday."]) + 24
        compact(s, x + 280 - 48, y, "ok")
    nx = 1280
    for i, (a, b) in enumerate((
            ("Where it sits", "Above the pill until you drag it. It remembers where you left it, and never takes focus."),
            ("Glass", "The app window's material turned over: dense behind the words, 95% to 86%, then melting to 10% above a bright lower edge."),
            ("Words", "Full ink once two passes agree. Muted while they may still change. 18 px on a 27 px line, up to four lines."),
            ("Status", "Listening, Transcribing, Cleaning up, Typed, Ready to copy, Copied. The ember dot shows only while the microphone is live."),
            ("What gets typed", "Not these words. The finished take is transcribed again from the start, cleaned up, then typed. The live words are never stored."),
            ("Without blur", "Solid surface. High contrast uses the Windows system colours."))):
        s.note(nx, 190 + i * 160, a, b, 264)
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
    ("09-live-transcription", sheet_live, "The Windows live transcription window, light and dark, in every stage."),
]


def main():
    for name, fn, desc in SHEETS:
        sh = fn()
        (OUT / f"{name}.svg").write_text(sh.svg(name, desc), encoding="utf-8")
        print("wrote", f"design/wireframes/{name}.svg")


if __name__ == "__main__":
    main()
