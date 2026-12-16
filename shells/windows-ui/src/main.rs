// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! `jot-ui`: the J.O.T window on sample data.
//!
//!     jot-ui [--screen 10-history] [--theme light|dark] [--size 1120x720]
//!            [--high-contrast] [--no-transparency] [--no-animation] [--no-tray]
//!
//! `--screen` takes a wireframe name from design/wireframes/windows-app/ and sets the sample
//! data up to show it.

use jot_windows_ui::Options;

fn main() {
    let mut o = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screen" => o.screen = args.next(),
            "--theme" => o.dark = args.next().map(|t| t == "dark"),
            "--size" => {
                o.size = args.next().and_then(|v| {
                    let (w, h) = v.split_once('x')?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                })
            }
            "--high-contrast" => o.high_contrast = true,
            "--no-transparency" => o.no_transparency = true,
            "--no-animation" => o.no_animation = true,
            "--no-tray" => o.no_tray = true,
            "--help" | "-h" => {
                println!("jot-ui [--screen NAME] [--theme light|dark] [--size WxH] [--high-contrast] [--no-transparency] [--no-animation] [--no-tray]");
                return;
            }
            other => {
                eprintln!("unknown option {other}");
                std::process::exit(2);
            }
        }
    }
    if let Err(e) = jot_windows_ui::run(o) {
        eprintln!("jot-ui: {e}");
        std::process::exit(1);
    }
}
