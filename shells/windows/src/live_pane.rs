// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! The glass and layout of the live transcription window. The app window's
//! material, turned over: the words sit at the top on a dense tint, which melts
//! into clear glass below them, down to a bright lower edge.

pub type Rgb = [f32; 3];

pub const WIDTH: f32 = 480.0;
/// Clear margin for the shadow.
pub const MARGIN: f32 = 20.0;
pub const RADIUS: f32 = 30.0;
pub const PAD: f32 = 26.0;
pub const HEAD_TOP: f32 = 16.0;
pub const BODY_TOP: f32 = 40.0;
/// The clear glass under the words.
pub const BODY_BOTTOM: f32 = 66.0;
pub const LINE: f32 = 27.0;
pub const MAX_LINES: usize = 4;

const TINT_TOP: f32 = 0.95;
/// Just under the last line.
const TINT_WORDS: f32 = 0.86;
const TINT_CLEAR: f32 = 0.10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub dark: bool,
    /// The desktop is blurred behind the window.
    pub blurred: bool,
    /// High contrast: the system's window and text colours.
    pub contrast: Option<(Rgb, Rgb)>,
}

const fn rgb(hex: u32) -> Rgb {
    [
        (hex >> 16 & 255) as f32 / 255.0,
        (hex >> 8 & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    ]
}

impl Look {
    fn pick(&self, light: u32, dark: u32) -> Rgb {
        self.contrast
            .map_or(rgb(if self.dark { dark } else { light }), |(_, text)| text)
    }

    pub fn ink(&self) -> Rgb {
        self.pick(0x17141A, 0xF3EEEA)
    }

    pub fn muted(&self) -> Rgb {
        self.pick(0x5D5660, 0xADA4AB)
    }

    pub fn accent(&self) -> Rgb {
        self.pick(0xFF4F1F, 0xFF6A3D)
    }

    /// The pane's own colour and opacity, `y` px below its top.
    fn body(&self, y: f32, height: f32) -> (Rgb, f32) {
        if let Some((window, _)) = self.contrast {
            return (window, 1.0);
        }
        if !self.blurred {
            return (
                if self.dark {
                    rgb(0x1C181E)
                } else {
                    rgb(0xFFFFFF)
                },
                1.0,
            );
        }
        let (tint, bed, field) = if self.dark {
            (rgb(0x18131A), rgb(0x121014), rgb(0x5C2114))
        } else {
            (rgb(0xFFFFFF), rgb(0xF6F3F1), rgb(0xFFCCB5))
        };
        // 0 behind the words, 1 at the lower edge.
        let t = ((y - height + BODY_BOTTOM) / (BODY_BOTTOM - 6.0)).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let colour = mix(mix(tint, bed, 0.22), field, 0.7 * t);
        let words =
            TINT_TOP + (TINT_WORDS - TINT_TOP) * (y / (height - BODY_BOTTOM)).clamp(0.0, 1.0);
        (colour, words + (TINT_CLEAR - words) * t)
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t)
}

/// `c` at opacity `a` over a premultiplied colour.
pub fn over(under: [f32; 4], c: Rgb, a: f32) -> [f32; 4] {
    let k = 1.0 - a;
    [
        c[0] * a + under[0] * k,
        c[1] * a + under[1] * k,
        c[2] * a + under[2] * k,
        a + under[3] * k,
    ]
}

/// The pane's height for a number of text lines.
pub fn height_for(lines: usize) -> f32 {
    BODY_TOP + lines.clamp(1, MAX_LINES) as f32 * LINE + BODY_BOTTOM
}

/// Distance from the edge of a rounded rectangle, negative inside.
fn distance(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let dx = (x - w / 2.0).abs() - w / 2.0 + r;
    let dy = (y - h / 2.0).abs() - h / 2.0 + r;
    (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - r
}

/// Paint the empty pane, premultiplied RGBA, for a frame that is the pane plus
/// [`MARGIN`] on every side.
pub fn paint(width: usize, height: usize, scale: f32, look: Look) -> Vec<[f32; 4]> {
    let (w, h) = (
        width as f32 / scale - 2.0 * MARGIN,
        height as f32 / scale - 2.0 * MARGIN,
    );
    let (shade, shade_alpha) = if look.dark {
        ([0.0; 3], 0.34)
    } else {
        (rgb(0x5A1E0A), 0.14)
    };
    // The edge light: quiet beside the words, bright where the glass is clear.
    let (quiet, bright) = if look.dark { (0.14, 0.80) } else { (0.55, 1.0) };
    let mut out = Vec::with_capacity(width * height);
    for py in 0..height {
        let y = (py as f32 + 0.5) / scale - MARGIN;
        let (tint, opacity) = look.body(y, h);
        for px in 0..width {
            let x = (px as f32 + 0.5) / scale - MARGIN;
            let d = distance(x, y, w, h, RADIUS);
            let cover = (0.5 - d * scale).clamp(0.0, 1.0);
            let mut c = [0.0; 4];
            if cover < 1.0 {
                let s = distance(x + 1.0, y - 3.0, w + 2.0, h + 2.0, RADIUS + 1.0);
                // Gone before the window's edge.
                let room = (1.0 - d / (MARGIN - 1.0)).clamp(0.0, 1.0);
                c = over(c, shade, shade_alpha * room / (1.0 + (s / 3.5).exp()));
            }
            if cover > 0.0 {
                let mut p = over([0.0; 4], tint, opacity);
                let line = ((0.75 - (d + 0.75).abs()) * scale + 0.5).clamp(0.0, 1.0);
                p = match look.contrast {
                    Some((_, text)) => over(p, text, line),
                    None => {
                        let t = ((y - h + BODY_BOTTOM + RADIUS) / (BODY_BOTTOM + RADIUS))
                            .clamp(0.0, 1.0);
                        // Strongest at the lower corners, where a lens gathers light.
                        let side = (2.0 * x / w - 1.0).abs().powi(2);
                        let light = quiet + (bright - quiet) * t * t * (0.6 + 0.4 * side);
                        // A soft band of the same light just inside the lower edge.
                        let inner = 0.30 * t * t * (d / 5.0).exp();
                        over(over(p, [1.0; 3], inner), [1.0; 3], light * line)
                    }
                };
                c = std::array::from_fn(|i| c[i] + (p[i] - c[i]) * cover);
            }
            out.push(c);
        }
    }
    out
}

/// One line of the transcript: the part that has settled, then the part that may change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    pub steady: String,
    pub rest: String,
}

/// Break the words into lines no wider than `width`, as `measure` sees them.
pub fn wrap(steady: &str, rest: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut line = Line::default();
    let mut whole = String::new();
    let words = steady
        .split_whitespace()
        .map(|w| (w, true))
        .chain(rest.split_whitespace().map(|w| (w, false)));
    for (word, settled) in words {
        let pieces = if measure(word) > width {
            chop(word, width, &measure)
        } else {
            vec![word.to_string()]
        };
        for piece in pieces {
            if !whole.is_empty() && measure(&format!("{whole} {piece}")) > width {
                lines.push(std::mem::take(&mut line));
                whole.clear();
            }
            let part = if whole.is_empty() {
                piece
            } else {
                format!(" {piece}")
            };
            whole.push_str(&part);
            if settled {
                line.steady.push_str(&part);
            } else {
                line.rest.push_str(&part);
            }
        }
    }
    if !whole.is_empty() {
        lines.push(line);
    }
    lines
}

/// Languages without spaces, and very long words, break anywhere.
fn chop(word: &str, width: f32, measure: &impl Fn(&str) -> f32) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut piece = String::new();
    for c in word.chars() {
        piece.push(c);
        if measure(&piece) > width && piece.chars().count() > 1 {
            piece.pop();
            pieces.push(std::mem::replace(&mut piece, c.to_string()));
        }
    }
    pieces.push(piece);
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Look = Look {
        dark: true,
        blurred: true,
        contrast: None,
    };
    const LIGHT: Look = Look {
        dark: false,
        blurred: true,
        contrast: None,
    };

    fn luminance(c: Rgb) -> f32 {
        let l = c.map(|v| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
    }

    fn contrast(a: Rgb, b: Rgb) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn words_can_be_read_over_the_worst_desktop() {
        for (look, desktop) in [(DARK, [1.0; 3]), (LIGHT, [0.0; 3])] {
            for lines in 1..=MAX_LINES {
                let h = height_for(lines);
                let ground = |y: f32| {
                    let (tint, a) = look.body(y, h);
                    mix(desktop, tint, a)
                };
                let head = contrast(look.ink(), ground(HEAD_TOP + 5.0));
                assert!(head >= 4.5, "header {head}, dark {}", look.dark);
                for y in [BODY_TOP, h - BODY_BOTTOM] {
                    let body = contrast(look.muted(), ground(y));
                    assert!(body >= 4.5, "words {body} at {y}, dark {}", look.dark);
                }
            }
        }
    }

    #[test]
    fn the_pane_is_dense_behind_the_words_and_clear_below_them() {
        let (w, h) = (
            (WIDTH + 2.0 * MARGIN) as usize,
            (height_for(2) + 2.0 * MARGIN) as usize,
        );
        let pane = paint(w, h, 1.0, DARK);
        let at = |x: usize, y: usize| pane[y * w + x][3];
        for x in 0..w {
            assert!(at(x, 0) < 0.01 && at(x, h - 1) < 0.01);
        }
        for y in 0..h {
            assert!(at(0, y) < 0.01 && at(w - 1, y) < 0.01);
        }
        let bottom = h - MARGIN as usize;
        assert!(at(w / 2, MARGIN as usize + 45) > 0.85 && at(w / 2, bottom - 16) < 0.35);
        assert!(pane
            .iter()
            .all(|c| c[..3].iter().all(|v| *v <= c[3] + 0.001)));
    }

    fn letters(text: &str) -> f32 {
        text.chars().count() as f32
    }

    #[test]
    fn lines_wrap_and_keep_settled_words_apart() {
        let lines = wrap("one two three", "four five", 13.0, letters);
        assert_eq!(
            lines[0],
            Line {
                steady: "one two three".into(),
                rest: String::new()
            }
        );
        assert_eq!(
            lines[1],
            Line {
                steady: String::new(),
                rest: "four five".into()
            }
        );
        assert_eq!(
            wrap("one", "two", 13.0, letters),
            [Line {
                steady: "one".into(),
                rest: " two".into()
            }]
        );
        assert!(wrap("", " ", 13.0, letters).is_empty());
    }

    #[test]
    fn text_without_spaces_still_wraps() {
        let lines = wrap("", "あいうえおかきくけこ", 4.0, letters);
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|line| line.rest.chars().count() <= 4));
    }
}
