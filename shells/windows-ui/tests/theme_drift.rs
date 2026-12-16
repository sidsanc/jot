// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! `ui/theme.slint` is generated from `design/tokens_src.py` by `tools/gen_assets.py`. This fails
//! when someone edits one without the other, and names the token that drifted.

use std::collections::BTreeMap;

// Python rounds halves to even, and gen_assets.py is Python.
fn hex(v: &str) -> String {
    if let Some(rest) = v.strip_prefix("rgba(") {
        let p: Vec<f64> = rest.trim_end_matches(')').split(',').map(|x| x.trim().parse().unwrap()).collect();
        return format!("#{:02X}{:02X}{:02X}{:02X}", p[0] as u32, p[1] as u32, p[2] as u32, (p[3] * 255.0).round_ties_even() as u32);
    }
    v.to_uppercase()
}

/// `("name", "light", "dark",` at the start of a line inside COLORS.
fn tokens() -> BTreeMap<String, (String, String)> {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../design/tokens_src.py")).unwrap();
    let colors = &src[src.find("COLORS = [").unwrap()..];
    let colors = &colors[..colors.find("\n]\n").unwrap()];
    let mut out = BTreeMap::new();
    for line in colors.lines() {
        let Some(rest) = line.trim_start().strip_prefix("(\"") else { continue };
        let parts: Vec<&str> = rest.split('"').collect();
        // name", light", dark", ... : the odd entries are the quoted strings
        if parts.len() >= 6 {
            out.insert(parts[0].to_string(), (hex(parts[2]), hex(parts[4])));
        }
    }
    out
}

fn palette() -> BTreeMap<String, (String, String)> {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/theme.slint")).unwrap();
    let mut out = BTreeMap::new();
    for line in src.lines() {
        let Some(rest) = line.trim().strip_prefix("out property <color> ") else { continue };
        let (name, expr) = rest.split_once(':').unwrap();
        let e = &expr[expr.find("dark ? ").unwrap() + 7..];
        let (dark, light) = e.trim_end_matches(';').split_once(" : ").unwrap();
        out.insert(name.to_string(), (light.trim().to_string(), dark.trim().to_string()));
    }
    out
}

#[test]
fn theme_slint_matches_tokens_src() {
    let want = tokens();
    let have = palette();
    assert!(want.len() > 30, "found only {} tokens in tokens_src.py", want.len());
    for (name, colours) in &want {
        assert_eq!(have.get(name), Some(colours), "token `{name}` differs between tokens_src.py and theme.slint; run tools/gen_assets.py");
    }
    for name in have.keys() {
        assert!(want.contains_key(name), "theme.slint has `{name}`, which tokens_src.py does not");
    }
}
