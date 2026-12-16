# Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
"""Build J.O.T design tokens from tokens_src.py and check contrast.

    python design/build.py          write both token files, print the contrast table
    python design/build.py --check  only check contrast (exit 1 on a failure)
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import tokens_src as T  # noqa: E402

HERE = Path(__file__).parent


def _lin(c):
    c = c / 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def luminance(hex_):
    h = hex_.lstrip("#")
    r, g, b = (int(h[i:i + 2], 16) for i in (0, 2, 4))
    return 0.2126 * _lin(r) + 0.7152 * _lin(g) + 0.0722 * _lin(b)


def contrast(a, b):
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def glass_over(bg_hex, rgba=T.GLASS_RGBA):
    """A glass tint composited over a solid backdrop, as hex."""
    if isinstance(rgba, str):
        rgba = [float(v) for v in rgba[rgba.index("(") + 1:-1].split(",")]
    r, g, b, a = rgba
    h = bg_hex.lstrip("#")
    under = [int(h[i:i + 2], 16) for i in (0, 2, 4)]
    return "#" + "".join(f"{round(c * a + u * (1 - a)):02X}" for c, u in zip((r, g, b), under))


def check():
    failures = []
    rows = []
    for theme, base in (("light", T.LIGHT), ("dark", T.DARK)):
        pal = dict(base, **{"glass@white": glass_over("#FFFFFF")})
        for name in ("window-glass", "window-pane"):
            pal[f"{name}@field-2"] = glass_over(base["field-2"], base[name])
        for pairs, floor in ((T.TEXT_PAIRS, 4.5), (T.UI_PAIRS, 3.0)):
            for fg, bg in pairs:
                r = contrast(pal[fg], pal[bg])
                ok = r >= floor
                rows.append((theme, fg, bg, r, floor, ok))
                if not ok:
                    failures.append((theme, fg, bg, r, floor))
    return rows, failures


def dtcg():
    """DTCG / Tokens Studio sets: core, light, dark, with $themes for Penpot."""
    px = lambda v: f"{v}px"  # noqa: E731
    core = {
        "font": {
            "family": {k: {"$type": "fontFamilies", "$value": v} for k, v in T.FAMILIES.items()},
        },
        "type": {},
        "space": {n.split("-")[1]: {"$type": "spacing", "$value": px(v), "$description": u} for n, v, u in T.SPACING},
        "radius": {n.split("-", 1)[1]: {"$type": "borderRadius", "$value": px(v), "$description": u} for n, v, u in T.RADIUS},
        "size": {n: {"$type": "sizing", "$value": v, "$description": u} for n, v, u in T.SIZE},
        "duration": {n.split("-", 1)[1]: {"$type": "duration", "$value": v, "$description": u} for n, v, u in T.DURATION},
        "easing": {n.split("-", 1)[1]: {"$type": "cubicBezier", "$value": v, "$description": u} for n, v, u in T.EASING},
        "opacity": {n: {"$type": "opacity", "$value": v, "$description": u} for n, v, u in T.OPACITY},
    }
    for grp, fam, name, size, line, weight, track, usage, win, md in T.TYPE:
        core["type"][name] = {
            "fontFamily": {"$type": "fontFamilies", "$value": "{font.family.%s}" % fam},
            "fontSize": {"$type": "fontSizes", "$value": px(size)},
            "lineHeight": {"$type": "lineHeights", "$value": px(line)},
            "fontWeight": {"$type": "fontWeights", "$value": str(weight)},
            "letterSpacing": {"$type": "letterSpacing", "$value": track},
            "$description": f"{usage} WinUI: {win}. Material 3: {md}.",
        }

    def colour_set(pal):
        return {"color": {n: {"$type": "color", "$value": pal[n], "$description": u} for n, _l, _d, u in T.COLORS}}

    out = {
        "core": core,
        "light": colour_set(T.LIGHT),
        "dark": colour_set(T.DARK),
        "$themes": [
            {"id": "light", "name": "Light", "group": "Mode", "selectedTokenSets": {"core": "source", "light": "enabled"}},
            {"id": "dark", "name": "Dark", "group": "Mode", "selectedTokenSets": {"core": "source", "dark": "enabled"}},
        ],
        "$metadata": {"tokenSetOrder": ["core", "light", "dark"]},
    }
    return out


def page_tokens():
    """The list format the design-system page reads."""
    styles = {}
    for grp, fam, name, size, line, weight, track, usage, win, md in T.TYPE:
        styles.setdefault(grp, {"name": grp, "family": fam, "styles": []})
        st = {"name": name, "fontSize": f"{size}px", "lineHeight": f"{line}px", "fontWeight": weight,
              "usage": f"{usage} WinUI: {win}. Material 3: {md}."}
        if track != "0":
            st["letterSpacing"] = track
        if fam != styles[grp]["family"]:
            st["family"] = fam
        styles[grp]["styles"].append(st)
    samples = {"readout": "1,284 words today", "title": "History", "subtitle": "Cleanup",
               "body": "Speech stays on this PC. Cleanup is off until you choose it.",
               "body-strong": "Inserted into Outlook", "label": "Copy", "caption": "Sends text only, never audio.",
               "pill": "send the deck to Priya by Friday", "stamp": "INSERTED", "numeric": "09:41  0:12  488 MB"}
    for g in styles.values():
        for s in g["styles"]:
            s["sample"] = samples[s["name"]]
    lst = lambda rows, fmt: [{"name": n, "value": fmt(v), "usage": u} for n, v, u in rows]  # noqa: E731
    return {
        "name": "J.O.T",
        "version": 1,
        "meta": {"source": "design/tokens_src.py in the jot repo, built by design/build.py"},
        "color": {
            "themes": [{"id": "light", "name": "Light"}, {"id": "dark", "name": "Dark"}],
            "tokens": [{"name": n, "value": {"light": l, "dark": d}, "usage": u} for n, l, d, u in T.COLORS],
        },
        "type": {"fonts": [], "families": T.FAMILIES, "groups": list(styles.values())},
        "spacing": {"tokens": lst(T.SPACING, lambda v: f"{v}px")},
        "radius": {"tokens": lst(T.RADIUS, lambda v: f"{v}px")},
        "shadow": {"tokens": [{"name": n, "value": {"light": l, "dark": d}, "usage": u} for n, l, d, u in T.SHADOW]},
        "size": {"note": "Pill and touch geometry.", "tokens": lst(T.SIZE, str)},
        "duration": {"note": "Durations and dwell times. Springs and the ribbon formula are in the README.", "tokens": lst(T.DURATION, str)},
        "easing": {"note": "Cubic-bezier curves for non-spring motion.", "tokens": lst(T.EASING, str)},
        "opacity": {"tokens": lst(T.OPACITY, str)},
    }


def main():
    rows, failures = check()
    for theme, fg, bg, r, floor, ok in rows:
        print(f"{'ok  ' if ok else 'FAIL'} {theme:5} {fg:>13} on {bg:<13} {r:5.2f}:1 (needs {floor})")
    if failures:
        print(f"\n{len(failures)} pair(s) below AA")
        sys.exit(1)
    if "--check" in sys.argv:
        return
    (HERE / "tokens.json").write_text(json.dumps(dtcg(), indent=2) + "\n", encoding="utf-8")
    proj = HERE / "system" / "project"
    proj.mkdir(parents=True, exist_ok=True)
    (proj / "tokens.json").write_text(json.dumps(page_tokens(), indent=2) + "\n", encoding="utf-8")
    print("\nwrote design/tokens.json and design/system/project/tokens.json")


if __name__ == "__main__":
    main()
