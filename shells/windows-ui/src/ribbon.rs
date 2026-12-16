// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! The pill's voice ribbon as path strings: four neon strands, enveloped at both ends.
//! Same maths as `ribbon()` in `design/wireframes/build.py`, with a phase so it can move.

use std::f32::consts::PI;
use std::fmt::Write;

pub struct Strands {
    /// Open curves, one per strand.
    pub lines: [String; 4],
    /// The same curves mirrored and closed, for the faint fill between them.
    pub fills: [String; 4],
}

/// `t` is seconds. The strands run 1x, 1.35x, 1.7x and 2x as fast, so it never visibly loops.
pub fn strands(w: f32, h: f32, level: f32, t: f32) -> Strands {
    let mut lines: [String; 4] = Default::default();
    let mut fills: [String; 4] = Default::default();
    for i in 0..4 {
        let amp = h * 0.46 * level * (0.65 + 0.35 * (i as f32 * 2.1 + 1.0).sin());
        let fq = (if w < 120.0 { 0.9 } else { 1.3 }) + i as f32 * 0.4;
        let speed = [1.0, 1.35, 1.7, 2.0][i] * 2.0 * PI / 2.6;
        let ph = i as f32 * 1.9 + t * speed;
        let n = ((w / 3.0) as usize).max(24);
        let pts: Vec<(f32, f32)> = (0..=n)
            .map(|k| {
                let u = k as f32 / n as f32;
                (w * u, h / 2.0 + amp * (PI * u).sin().abs().powf(2.4) * (u * fq * 2.0 * PI + ph).sin())
            })
            .collect();
        let mut d = String::new();
        for (k, (x, y)) in pts.iter().enumerate() {
            let _ = write!(d, "{}{:.1} {:.1} ", if k == 0 { "M" } else { "L" }, x, y);
        }
        let mut f = d.clone();
        for (x, y) in pts.iter().rev() {
            let _ = write!(f, "L{:.1} {:.1} ", x, h - y);
        }
        f.push('Z');
        lines[i] = d;
        fills[i] = f;
    }
    Strands { lines, fills }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strands_start_and_end_on_the_centre_line() {
        let s = strands(72.0, 20.0, 0.8, 0.0);
        for l in &s.lines {
            assert!(l.starts_with("M0.0 10.0 "), "{l}");
            assert!(l.trim_end().ends_with("10.0"), "{l}");
        }
        assert!(s.fills[0].ends_with('Z'));
    }

    #[test]
    fn strands_are_always_finite() {
        // A NaN in a path string makes Slint drop the whole path, so the ribbon would vanish.
        for level in [0.0, 0.3, 1.0] {
            for w in [64.0, 72.0, 140.0] {
                let s = strands(w, 20.0, level, 1.7);
                for p in s.lines.iter().chain(s.fills.iter()) {
                    assert!(!p.contains("NaN") && !p.contains("inf"), "{p}");
                }
            }
        }
    }

    #[test]
    fn strands_move_with_time() {
        assert_ne!(strands(72.0, 20.0, 0.8, 0.0).lines[0], strands(72.0, 20.0, 0.8, 0.4).lines[0]);
    }
}
