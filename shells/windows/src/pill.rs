// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// What the listening pill is showing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Surface {
    Idle,
    Listening { partial: String },
    Holding { take_id: u64, text: String },
    HeardNothing,
}

/// Which glass pill is on screen. Widths are the design sizes, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillPhase {
    Listening { words: bool, long: bool },
    Transcribing,
    Inserted { skipped: bool },
    Holding,
    Copied,
    HeardNothing,
}

pub const PILL_HEIGHT: i32 = 44;

/// Logical layout shared with the window that draws the words.
pub const PAD: f32 = 14.0;
pub const MARK: f32 = 22.0;
pub const GAP: f32 = 12.0;
/// Where the ribbon and the words start, after the mark.
pub const CONTENT_LEFT: f32 = PAD + MARK + GAP;
/// The ribbon's width once partial words arrive.
pub const RIBBON_COMPACT: f32 = 88.0;

pub fn pill_width(phase: PillPhase) -> i32 {
    match phase {
        PillPhase::Listening { words: false, .. } => 200,
        PillPhase::Listening { long: false, .. } => 400,
        PillPhase::Listening { long: true, .. } => 440,
        PillPhase::Transcribing => 200,
        PillPhase::Inserted { skipped: false } => 360,
        PillPhase::Inserted { skipped: true } => 420,
        PillPhase::Holding => 440,
        PillPhase::Copied => 240,
        PillPhase::HeardNothing => 220,
    }
}

/// Microphone peak mapped to the ribbon's 0 to 1 level.
pub fn voice_level(peak: i16) -> f32 {
    (peak.unsigned_abs() as f32 / 14_000.0).clamp(0.0, 1.0)
}

use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path,
    PathBuilder, Pixmap, PixmapPaint, Point, SpreadMode, Stroke, Transform,
};

// Design tokens (design/tokens_src.py), as RGB.
const GLASS_SOLID: [u8; 3] = [0x2A, 0x25, 0x30];
const ON_GLASS: [u8; 3] = [0xF6, 0xF1, 0xEE];
const ON_GLASS_MUTED: [u8; 3] = [0xC9, 0xBF, 0xC3];
const EMBER: [u8; 3] = [0xFF, 0x4F, 0x1F];
const NEON: [[u8; 3]; 4] = [
    [0xFF, 0x4F, 0x1F],
    [0xFF, 0xB2, 0x1E],
    [0xFF, 0x2D, 0x7A],
    [0xA6, 0x6B, 0xFF],
];

/// Paint one frame into a top-down BGRA buffer with straight alpha.
///
/// Everything is drawn as anti-aliased vector paths. The body is the
/// opaque glass fallback (`glass-solid`): a WinUI acrylic blur is not
/// available from this window.
pub fn render(
    phase: PillPhase,
    level: f32,
    time_ms: u32,
    width: i32,
    height: i32,
    scale: f32,
    fade: f32,
) -> Vec<u8> {
    let width = width.max(1);
    let height = height.max(1);
    let fade = fade.clamp(0.0, 1.0);
    let Some(mut pix) = Pixmap::new(width as u32, height as u32) else {
        return vec![0u8; (width * height) as usize * 4];
    };
    paint_glass(&mut pix, scale, fade);
    if matches!(phase, PillPhase::Listening { .. }) {
        paint_ribbon(&mut pix, scale, phase, level, time_ms, fade);
    }
    if matches!(phase, PillPhase::Transcribing) {
        paint_baseline(&mut pix, scale, 0.45, fade);
    }
    if matches!(phase, PillPhase::Holding) {
        paint_copy(&mut pix, scale, fade);
    }
    paint_mark(&mut pix, scale, phase, fade);
    to_straight_bgra(&pix)
}

fn color(rgb: [u8; 3], alpha: f32) -> Color {
    Color::from_rgba8(rgb[0], rgb[1], rgb[2], (alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn solid(rgb: [u8; 3], alpha: f32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color(rgb, alpha));
    paint.anti_alias = true;
    paint
}

fn capsule(x: f32, y: f32, w: f32, h: f32) -> Option<Path> {
    let r = (h / 2.0).min(w / 2.0);
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.cubic_to(x + w, y + r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + r + k, x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

fn paint_glass(pix: &mut Pixmap, scale: f32, fade: f32) {
    let (w, h) = (pix.width() as f32, pix.height() as f32);
    let Some(body) = capsule(0.0, 0.0, w, h) else { return };
    pix.fill_path(&body, &solid(GLASS_SOLID, 0.94 * fade), FillRule::Winding, Transform::identity(), None);

    // A soft sheen across the top half, like light on smoked glass.
    if let Some(shader) = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, h * 0.6),
        vec![
            GradientStop::new(0.0, color([255, 255, 255], 0.07 * fade)),
            GradientStop::new(1.0, color([255, 255, 255], 0.0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = shader;
        paint.anti_alias = true;
        pix.fill_path(&body, &paint, FillRule::Winding, Transform::identity(), None);
    }

    // The 1px glass edge.
    let inset = 0.5 * scale.max(1.0);
    if let Some(edge) = capsule(inset, inset, w - 2.0 * inset, h - 2.0 * inset) {
        let stroke = Stroke { width: scale.max(1.0), ..Stroke::default() };
        pix.stroke_path(&edge, &solid([255, 255, 255], 0.14 * fade), &stroke, Transform::identity(), None);
    }
}

fn paint_ribbon(pix: &mut Pixmap, scale: f32, phase: PillPhase, level: f32, time_ms: u32, fade: f32) {
    let (w, h) = (pix.width() as f32, pix.height() as f32);
    let words = matches!(phase, PillPhase::Listening { words: true, .. });
    let left = CONTENT_LEFT * scale;
    let ribbon_w = if words { RIBBON_COMPACT * scale } else { w - left - PAD * scale };
    if ribbon_w < 4.0 {
        return;
    }
    let band = h * 0.62;
    let top = (h - band) / 2.0;
    let level = level.clamp(0.0, 1.0);
    let t = time_ms as f32;
    let narrow = ribbon_w < 120.0 * scale;

    // The strands are drawn on their own layer and added onto the glass,
    // so where they cross they brighten instead of covering each other.
    let Some(mut layer) = Pixmap::new(pix.width(), pix.height()) else { return };
    let samples = (ribbon_w / 1.5).ceil().max(8.0) as usize;
    for strand in 0..4 {
        let points: Vec<(f32, f32)> = (0..=samples)
            .map(|n| {
                let u = n as f32 / samples as f32;
                (left + u * ribbon_w, top + ribbon_offset(strand, u, t, level, band, narrow))
            })
            .collect();
        let rgb = NEON[strand];

        // Soft fill from the strand to its mirror.
        let mut area = PathBuilder::new();
        area.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            area.line_to(x, y);
        }
        for &(x, y) in points.iter().rev() {
            area.line_to(x, top + band - (y - top));
        }
        area.close();
        if let Some(area) = area.finish() {
            let mut paint = tapered(rgb, 0.20 * fade, left, ribbon_w);
            paint.blend_mode = BlendMode::Plus;
            layer.fill_path(&area, &paint, FillRule::Winding, Transform::identity(), None);
        }

        // The strand: blur the 1.8 px stroke into a 10 px glow, then draw the stroke on top.
        let mut line = PathBuilder::new();
        line.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            line.line_to(x, y);
        }
        let Some(line) = line.finish() else { continue };
        let stroke = Stroke {
            width: 1.8 * scale,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        let Some(mut core) = Pixmap::new(pix.width(), pix.height()) else { continue };
        core.stroke_path(&line, &tapered(rgb, fade, left, ribbon_w), &stroke, Transform::identity(), None);
        let glow = blur(&core, 5.0 * scale);
        let mut glow_paint = PixmapPaint { opacity: 0.9, blend_mode: BlendMode::Plus, ..PixmapPaint::default() };
        layer.draw_pixmap(0, 0, glow.as_ref(), &glow_paint, Transform::identity(), None);
        glow_paint.opacity = 1.0;
        layer.draw_pixmap(0, 0, core.as_ref(), &glow_paint, Transform::identity(), None);
    }
    let paint = PixmapPaint { blend_mode: BlendMode::Plus, ..PixmapPaint::default() };
    pix.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), None);
}

/// A paint that fades to nothing at both ends of the ribbon, where the
/// strands meet, so they dissolve instead of stacking into a bright bar.
fn tapered(rgb: [u8; 3], alpha: f32, left: f32, width: f32) -> Paint<'static> {
    let stops = vec![
        GradientStop::new(0.0, color(rgb, 0.0)),
        GradientStop::new(0.22, color(rgb, alpha)),
        GradientStop::new(0.78, color(rgb, alpha)),
        GradientStop::new(1.0, color(rgb, 0.0)),
    ];
    match LinearGradient::new(
        Point::from_xy(left, 0.0),
        Point::from_xy(left + width, 0.0),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        Some(shader) => {
            let mut paint = Paint::default();
            paint.shader = shader;
            paint.anti_alias = true;
            paint
        }
        None => solid(rgb, alpha),
    }
}

/// Gaussian blur of a premultiplied pixmap. `sigma` is half the design's 10 px glow.
fn blur(src: &Pixmap, sigma: f32) -> Pixmap {
    let Some(mut out) = Pixmap::new(src.width(), src.height()) else {
        return src.clone();
    };
    let w = src.width() as usize;
    let h = src.height() as usize;
    if w == 0 || h == 0 || sigma < 0.5 {
        out.data_mut().copy_from_slice(src.data());
        return out;
    }
    let radius = (sigma * 3.0).ceil() as i32;
    let mut kernel = Vec::with_capacity((radius * 2 + 1) as usize);
    let mut weight = 0.0f32;
    for i in -radius..=radius {
        let sample = (-(i * i) as f32 / (2.0 * sigma * sigma)).exp();
        kernel.push(sample);
        weight += sample;
    }
    for sample in &mut kernel {
        *sample /= weight;
    }
    let src_px = src.data();
    let mut horizontal = vec![0.0f32; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for (index, &sample) in kernel.iter().enumerate() {
                let sx = (x as i32 + index as i32 - radius).clamp(0, w as i32 - 1) as usize;
                let pixel = (y * w + sx) * 4;
                for channel in 0..4 {
                    acc[channel] += src_px[pixel + channel] as f32 * sample;
                }
            }
            horizontal[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&acc);
        }
    }
    let dst = out.data_mut();
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for (index, &sample) in kernel.iter().enumerate() {
                let sy = (y as i32 + index as i32 - radius).clamp(0, h as i32 - 1) as usize;
                let pixel = (sy * w + x) * 4;
                for channel in 0..4 {
                    acc[channel] += horizontal[pixel + channel] * sample;
                }
            }
            let pixel = (y * w + x) * 4;
            for channel in 0..4 {
                dst[pixel + channel] = acc[channel].round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn ribbon_offset(strand: usize, u: f32, t_ms: f32, level: f32, band: f32, narrow: bool) -> f32 {
    let i = strand as f32;
    let speeds = [1.0_f32, 1.35, 1.7, 2.0];
    let freq = if narrow { 0.9 } else { 1.3 } + 0.4 * i;
    let amp = band
        * 0.48
        * (0.18 + level * 0.82)
        * (0.6 + 0.4 * (t_ms * 0.0011 * (i + 1.0) + 2.0 * i).sin());
    let wave = (std::f32::consts::PI * u).sin().max(0.0).powf(2.4)
        * (2.0 * std::f32::consts::PI * u * freq
            + t_ms * 2.0 * std::f32::consts::PI / 2600.0 * speeds[strand]
            + 1.9 * i)
            .sin();
    band / 2.0 + amp * wave
}

fn paint_baseline(pix: &mut Pixmap, scale: f32, portion: f32, fade: f32) {
    let (w, h) = (pix.width() as f32, pix.height() as f32);
    let left = CONTENT_LEFT * scale;
    let right = w - PAD * scale;
    let thick = 2.0 * scale;
    let y = h - 9.0 * scale;
    if let Some(track) = capsule(left, y, right - left, thick) {
        pix.fill_path(&track, &solid([255, 255, 255], 0.14 * fade), FillRule::Winding, Transform::identity(), None);
    }
    let filled = (right - left) * portion.clamp(0.0, 1.0);
    if filled > thick {
        if let Some(bar) = capsule(left, y, filled, thick) {
            pix.fill_path(&bar, &solid(EMBER, fade), FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// The Copy button's box, in device pixels: (left, top, width, height).
pub fn copy_box(width: i32, height: i32, scale: f32) -> (f32, f32, f32, f32) {
    let bw = 72.0 * scale;
    let bh = 30.0 * scale;
    (width as f32 - 7.0 * scale - bw, (height as f32 - bh) / 2.0, bw, bh)
}

fn paint_copy(pix: &mut Pixmap, scale: f32, fade: f32) {
    let (x, y, w, h) = copy_box(pix.width() as i32, pix.height() as i32, scale);
    if let Some(button) = capsule(x, y, w, h) {
        pix.fill_path(&button, &solid(EMBER, fade), FillRule::Winding, Transform::identity(), None);
    }
}

/// The J.O.T mark on its 32-unit grid: O head, J cradle, T stand.
fn mark_path() -> Option<Path> {
    let mut pb = PathBuilder::new();
    // O: circle (15.4, 11) r 5.6
    let (cx, cy, r) = (15.4_f32, 11.0_f32, 5.6_f32);
    let k = 0.552_284_8 * r;
    pb.move_to(cx + r, cy);
    pb.cubic_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r);
    pb.cubic_to(cx - k, cy + r, cx - r, cy + k, cx - r, cy);
    pb.cubic_to(cx - r, cy - k, cx - k, cy - r, cx, cy - r);
    pb.cubic_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy);
    pb.close();
    // J: M26 3.6 V13 a9.4 9.4 0 0 1 -18.23 3.21 (centre 16.6, 13; 0 to about 160 degrees)
    pb.move_to(26.0, 3.6);
    pb.line_to(26.0, 13.0);
    let end = (3.21_f32).atan2(-8.83);
    arc(&mut pb, (16.6, 13.0), 9.4, 0.0, end);
    // T: M16.6 22.4 V28.4 M11 28.4 h11.2
    pb.move_to(16.6, 22.4);
    pb.line_to(16.6, 28.4);
    pb.move_to(11.0, 28.4);
    pb.line_to(22.2, 28.4);
    pb.finish()
}

/// Append a circular arc as cubic segments of at most 90 degrees.
fn arc(pb: &mut PathBuilder, c: (f32, f32), r: f32, a0: f32, a1: f32) {
    let sweep = a1 - a0;
    let parts = (sweep.abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let step = sweep / parts as f32;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let mut a = a0;
    for _ in 0..parts {
        let b = a + step;
        let (sa, ca, sb, cb) = (a.sin(), a.cos(), b.sin(), b.cos());
        pb.cubic_to(
            c.0 + r * (ca - k * sa),
            c.1 + r * (sa + k * ca),
            c.0 + r * (cb + k * sb),
            c.1 + r * (sb - k * cb),
            c.0 + r * cb,
            c.1 + r * sb,
        );
        a = b;
    }
}

fn paint_mark(pix: &mut Pixmap, scale: f32, phase: PillPhase, fade: f32) {
    let Some(path) = mark_path() else { return };
    let size = MARK * scale;
    let unit = size / 32.0;
    let ox = PAD * scale;
    let oy = (pix.height() as f32 - size) / 2.0;
    let transform = Transform::from_row(unit, 0.0, 0.0, unit, ox, oy);
    let stroke = Stroke {
        width: 3.6,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let paint = match phase {
        PillPhase::Listening { .. } => {
            let stops = NEON
                .iter()
                .enumerate()
                .map(|(i, rgb)| GradientStop::new(i as f32 / 3.0, color(*rgb, fade)))
                .collect();
            match LinearGradient::new(
                Point::from_xy(0.0, 32.0),
                Point::from_xy(32.0, 0.0),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                Some(shader) => {
                    let mut paint = Paint::default();
                    paint.shader = shader;
                    paint.anti_alias = true;
                    paint
                }
                None => solid(EMBER, fade),
            }
        }
        PillPhase::HeardNothing => solid(ON_GLASS_MUTED, fade),
        _ => solid(ON_GLASS, fade),
    };
    pix.stroke_path(&path, &paint, &stroke, transform, None);
}

fn to_straight_bgra(pix: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pix.data().len());
    for px in pix.data().chunks_exact(4) {
        let a = px[3];
        let un = |c: u8| if a == 0 { 0 } else { ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8 };
        out.extend_from_slice(&[un(px[2]), un(px[1]), un(px[0]), a]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_a_calm_level() {
        assert_eq!(voice_level(0), 0.0);
        assert_eq!(voice_level(200), 200.0 / 14_000.0);
    }

    #[test]
    fn a_loud_voice_fills_the_level() {
        assert_eq!(voice_level(14_000), 1.0);
        assert_eq!(voice_level(i16::MAX), 1.0);
    }

    #[test]
    fn widths_follow_the_glass_pill() {
        assert_eq!(pill_width(PillPhase::Listening { words: false, long: false }), 200);
        assert_eq!(pill_width(PillPhase::Listening { words: true, long: false }), 400);
        assert_eq!(pill_width(PillPhase::Listening { words: true, long: true }), 440);
        assert_eq!(pill_width(PillPhase::Transcribing), 200);
        assert_eq!(pill_width(PillPhase::Inserted { skipped: true }), 420);
        assert_eq!(pill_width(PillPhase::Holding), 440);
        assert_eq!(pill_width(PillPhase::Copied), 240);
        assert_eq!(pill_width(PillPhase::HeardNothing), 220);
        assert_eq!(PILL_HEIGHT, 44);
    }

    #[test]
    fn the_capsule_is_clear_at_the_corner_and_glass_in_the_middle() {
        let buf = render(PillPhase::Transcribing, 0.0, 0, 200, 44, 1.0, 1.0);
        assert_eq!(buf[3], 0);
        let mid = ((22 * 200) + 100) * 4;
        assert!(buf[mid + 3] > 180, "middle alpha {}", buf[mid + 3]);
        assert!(buf[mid] < 90 && buf[mid + 2] < 90);
    }

    #[test]
    fn silence_still_draws_a_ribbon() {
        let quiet = render(
            PillPhase::Listening { words: false, long: false },
            0.0,
            800,
            200,
            44,
            1.0,
            1.0,
        );
        let plain = render(PillPhase::Transcribing, 0.0, 0, 200, 44, 1.0, 1.0);
        let hotter = quiet
            .chunks(4)
            .zip(plain.chunks(4))
            .filter(|(live, rest)| live[2] > rest[2].saturating_add(24))
            .count();
        assert!(hotter > 10, "ribbon pixels {hotter}");
    }

    /// Writes every pill frame to PNG for a visual check:
    /// `JOT_PILL_PREVIEW=<dir> cargo test -p jot-windows preview -- --ignored`
    #[test]
    #[ignore]
    fn preview() {
        let Ok(dir) = std::env::var("JOT_PILL_PREVIEW") else { return };
        let frames = [
            ("listening", PillPhase::Listening { words: false, long: false }, 0.55),
            ("listening-quiet", PillPhase::Listening { words: false, long: false }, 0.0),
            ("listening-words", PillPhase::Listening { words: true, long: false }, 0.7),
            ("transcribing", PillPhase::Transcribing, 0.0),
            ("holding", PillPhase::Holding, 0.0),
            ("heard-nothing", PillPhase::HeardNothing, 0.0),
        ];
        for scale in [1.0_f32, 2.0] {
            for (name, phase, level) in frames {
                let w = (pill_width(phase) as f32 * scale) as i32;
                let h = (PILL_HEIGHT as f32 * scale) as i32;
                let bgra = render(phase, level, 1800, w, h, scale, 1.0);
                let mut pix = tiny_skia::Pixmap::new(w as u32, h as u32).unwrap();
                for (dst, src) in pix.pixels_mut().iter_mut().zip(bgra.chunks_exact(4)) {
                    *dst = tiny_skia::ColorU8::from_rgba(src[2], src[1], src[0], src[3]).premultiply();
                }
                pix.save_png(format!("{dir}/{name}@{scale}x.png")).unwrap();
            }
        }
    }
}
