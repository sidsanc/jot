# Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
"""The J.O.T mark and wordmark, drawn from one stroke, written as SVG.

    python design/brand/build.py

The mark is a microphone made of the three letters: the O is the head, the J is
the cradle around it, the T is the stand. The wordmark is drawn with the same
3.6-unit round stroke, so the two never disagree and nothing depends on a font.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent))
import tokens_src as T  # noqa: E402

HERE = Path(__file__).parent
STROKE = 3.6
ATTR = f'fill="none" stroke="{{c}}" stroke-width="{STROKE}" stroke-linecap="round" stroke-linejoin="round"'

# 32 x 32 grid
MARK = [
    '<circle cx="15.4" cy="11" r="5.6" {a}/>',                         # O: the head
    '<path d="M26 3.6V13a9.4 9.4 0 0 1-18.23 3.21" {a}/>',              # J: the cradle
    '<path d="M16.6 22.4V28.4M11 28.4h11.2" {a}/>',                     # T: stand and base
]
# 74 x 32 grid, same stroke, cap height 6.8 to 27
WORD = [
    '<path d="M12.5 6.8V21.5a5.2 5.2 0 0 1-10.09 1.78" {a}/>',          # J
    '<circle cx="18.2" cy="25.2" r="2.3" fill="{c}"/>',                 # .
    '<circle cx="32" cy="16.9" r="8.3" {a}/>',                          # O
    '<circle cx="45.8" cy="25.2" r="2.3" fill="{c}"/>',                 # .
    '<path d="M51.5 6.8H70.5M61 6.8V27" {a}/>',                         # T
]
NEON = [T.LIGHT[f"neon-{i}"] for i in range(1, 5)]


def grad(gid):
    stops = "".join(f'<stop offset="{i / 3:.3f}" stop-color="{c}"/>' for i, c in enumerate(NEON))
    return f'<defs><linearGradient id="{gid}" x1="0" y1="1" x2="1" y2="0">{stops}</linearGradient></defs>'


def parts(shapes, colour):
    a = ATTR.format(c=colour)
    return "".join(s.format(a=a, c=colour) for s in shapes)


def svg(w, h, body, title):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w * 4}" height="{h * 4}" '
            f'role="img" aria-label="{title}"><title>{title}</title>{body}</svg>\n')


def files():
    ink, light = T.LIGHT["ink"], T.LIGHT["on-glass"]
    basalt = T.DARK["bed"]
    out = {
        "jot-mark.svg": svg(32, 32, parts(MARK, ink), "J.O.T"),
        "jot-mark-light.svg": svg(32, 32, parts(MARK, light), "J.O.T"),
        "jot-mark-live.svg": svg(32, 32, grad("n") + parts(MARK, "url(#n)"), "J.O.T, listening"),
        "jot-wordmark.svg": svg(74, 32, parts(WORD, ink), "J.O.T"),
        "jot-lockup.svg": svg(118, 32, parts(MARK, ink) + f'<g transform="translate(40 0)">{parts(WORD, ink)}</g>', "J.O.T"),
        "jot-lockup-light.svg": svg(118, 32, parts(MARK, light) + f'<g transform="translate(40 0)">{parts(WORD, light)}</g>', "J.O.T"),
        # app icon: basalt tile, live mark; 32 grid with the mark at 70%
        "jot-app-icon.svg": svg(32, 32, grad("n") + f'<rect width="32" height="32" rx="7.2" fill="{basalt}"/>'
                                 f'<g transform="translate(4.8 4.8) scale(0.7)">{parts(MARK, "url(#n)")}</g>', "J.O.T"),
    }
    return out


if __name__ == "__main__":
    for name, text in files().items():
        (HERE / name).write_text(text, encoding="utf-8", newline="\n")
        print("wrote design/brand/" + name)
