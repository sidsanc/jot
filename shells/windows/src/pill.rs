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

/// What sits behind the painted glass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glass {
    /// The system blurs the desktop behind the capsule; the paint is a tint over it.
    Acrylic,
    /// No blur available (reduced transparency, high contrast, old Windows):
    /// the opaque `glass-solid` fallback.
    Solid,
}

/// The capsule's height. Glass is always a capsule: radius is half of this.
pub const PILL_HEIGHT: i32 = 28;

/// The capsule's width. One size for every state, so the pill never jumps.
pub const PILL_WIDTH: i32 = 96;

/// Inset of the ribbon and glyphs from the capsule's ends, in logical pixels.
pub const PAD: f32 = 12.0;
/// Clear margin around the capsule for its drop shadow, in logical pixels.
/// The window is this much larger than the glass on every side.
pub const HALO: f32 = 14.0;

/// The moment drawn when animations are off: every glyph has finished easing
/// in and the processing light is fully up.
pub const STILL_MS: u32 = 550;

pub fn pill_width(_phase: PillPhase) -> i32 {
    PILL_WIDTH
}

/// The shadow margin in device pixels.
pub fn halo(scale: f32) -> i32 {
    (HALO * scale).round() as i32
}

/// The window's size in device pixels for a phase: the capsule plus its halo.
pub fn frame_size(phase: PillPhase, scale: f32) -> (i32, i32) {
    let m = halo(scale);
    let w = (pill_width(phase) as f32 * scale).round().max(1.0) as i32;
    let h = (PILL_HEIGHT as f32 * scale).round().max(1.0) as i32;
    (w + 2 * m, h + 2 * m)
}

/// The glass capsule inside a frame, in device pixels: (left, top, width, height).
pub fn capsule_rect(width: i32, height: i32, scale: f32) -> (f32, f32, f32, f32) {
    let m = halo(scale) as f32;
    let w = (width as f32 - 2.0 * m).max(1.0);
    let h = (height as f32 - 2.0 * m).max(1.0);
    (m, m, w, h)
}

/// Microphone peak mapped to the ribbon's 0 to 1 level.
/// Current packet peak, opened up so ordinary speech moves the wave.
/// A running maximum must not be passed in: the ribbon has to fall when you go quiet.
pub fn voice_level(peak: i16) -> f32 {
    let linear = (peak.unsigned_abs() as f32 / 6_000.0).clamp(0.0, 1.0);
    linear.sqrt()
}

use std::cell::RefCell;

use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path,
    PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode, Stroke,
    Transform,
};

// Design tokens (design/tokens_src.py), as RGB.
const GLASS: [u8; 3] = [0x14, 0x10, 0x16];
const GLASS_SOLID: [u8; 3] = [0x2A, 0x25, 0x30];
const ON_GLASS: [u8; 3] = [0xF6, 0xF1, 0xEE];
const ON_GLASS_MUTED: [u8; 3] = [0xC9, 0xBF, 0xC3];
/// Warning on glass.
const WARN: [u8; 3] = [0xFF, 0xC8, 0x5A];
const EMBER: [u8; 3] = [0xFF, 0x4F, 0x1F];
const WHITE: [u8; 3] = [0xFF, 0xFF, 0xFF];
/// `shadow-glass`: warm, never pure black.
const SHADOW: [u8; 3] = [0x12, 0x0A, 0x0E];
const NEON: [[u8; 3]; 4] = [
    [0xFF, 0x4F, 0x1F],
    [0xFF, 0xB2, 0x1E],
    [0xFF, 0x2D, 0x7A],
    [0xA6, 0x6B, 0xFF],
];

/// Paint one frame into a top-down BGRA buffer with straight alpha.
///
/// `width` and `height` are the whole window (see [`frame_size`]): the glass
/// capsule sits inside it with a [`HALO`] margin that carries the shadow.
/// Everything is anti-aliased vector paths; glows are blurred on the CPU.
#[allow(clippy::too_many_arguments)]
pub fn render_glass(
    phase: PillPhase,
    level: f32,
    time_ms: u32,
    width: i32,
    height: i32,
    scale: f32,
    fade: f32,
    glass: Glass,
) -> Vec<u8> {
    let width = width.max(1);
    let height = height.max(1);
    let fade = fade.clamp(0.0, 1.0);
    let Some(mut pix) = glass_layer(width, height, scale, glass) else {
        return vec![0u8; (width * height) as usize * 4];
    };
    let cap = capsule_rect(width, height, scale);
    let level = level.clamp(0.0, 1.0);
    let (left, span) = ribbon_span(cap, scale);
    match phase {
        PillPhase::Listening { .. } => {
            paint_light(&mut pix, cap, scale, left, span, level);
            paint_ribbon(&mut pix, cap, scale, left, span, level, time_ms);
        }
        PillPhase::Transcribing => paint_processing(&mut pix, cap, scale, left, span, time_ms),
        PillPhase::Inserted { skipped } => {
            paint_done(&mut pix, cap, scale, skipped.then_some(WARN), time_ms)
        }
        PillPhase::Copied => paint_done(&mut pix, cap, scale, None, time_ms),
        PillPhase::Holding => paint_copy(&mut pix, cap, scale, time_ms),
        PillPhase::HeardNothing => paint_flat(&mut pix, cap, scale, time_ms),
    }
    if fade < 1.0 {
        for byte in pix.data_mut() {
            *byte = (*byte as f32 * fade).round() as u8;
        }
    }
    to_straight_bgra(&pix)
}

fn color(rgb: [u8; 3], alpha: f32) -> Color {
    Color::from_rgba8(
        rgb[0],
        rgb[1],
        rgb[2],
        (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn solid(rgb: [u8; 3], alpha: f32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color(rgb, alpha));
    paint.anti_alias = true;
    paint
}

fn shaded(shader: Option<Shader<'static>>) -> Option<Paint<'static>> {
    let mut paint = Paint::default();
    paint.shader = shader?;
    paint.anti_alias = true;
    Some(paint)
}

fn linear(from: (f32, f32), to: (f32, f32), stops: Vec<GradientStop>) -> Option<Paint<'static>> {
    shaded(LinearGradient::new(
        Point::from_xy(from.0, from.1),
        Point::from_xy(to.0, to.1),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    ))
}

/// An elliptical radial gradient centred at `c` with radii `r`.
fn ellipse(c: (f32, f32), r: (f32, f32), stops: Vec<GradientStop>) -> Option<Paint<'static>> {
    shaded(RadialGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, 0.0),
        1.0,
        stops,
        SpreadMode::Pad,
        Transform::from_row(r.0.max(0.01), 0.0, 0.0, r.1.max(0.01), c.0, c.1),
    ))
}

fn stop(at: f32, rgb: [u8; 3], alpha: f32) -> GradientStop {
    GradientStop::new(at, color(rgb, alpha))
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

fn capsule_mask(width: u32, height: u32, cap: (f32, f32, f32, f32)) -> Option<Mask> {
    let mut mask = Mask::new(width, height)?;
    mask.fill_path(
        &capsule(cap.0, cap.1, cap.2, cap.3)?,
        FillRule::Winding,
        true,
        Transform::identity(),
    );
    Some(mask)
}

thread_local! {
    /// The glass does not change while the pill is up, only the light inside
    /// it. It is drawn once per size and copied every frame.
    static GLASS_CACHE: RefCell<Option<((i32, i32, u32, Glass), Pixmap)>> = const { RefCell::new(None) };
}

fn glass_layer(width: i32, height: i32, scale: f32, glass: Glass) -> Option<Pixmap> {
    let key = (width, height, scale.to_bits(), glass);
    GLASS_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((k, pix)) = cache.as_ref() {
            if *k == key {
                return Some(pix.clone());
            }
        }
        let mut pix = Pixmap::new(width as u32, height as u32)?;
        paint_glass(&mut pix, scale, glass);
        *cache = Some((key, pix.clone()));
        Some(pix)
    })
}

/// The glass itself: shadow, tinted body, inner shade, sheen and rim.
fn paint_glass(pix: &mut Pixmap, scale: f32, glass: Glass) {
    let (fw, fh) = (pix.width(), pix.height());
    let cap = capsule_rect(fw as i32, fh as i32, scale);
    let (x, y, w, h) = cap;
    let s = scale.max(0.5);
    let id = Transform::identity();
    let Some(body) = capsule(x, y, w, h) else {
        return;
    };
    let Some(inside) = capsule_mask(fw, fh, cap) else {
        return;
    };

    // 1. shadow-glass: a soft warm drop and a tight contact shadow, both cut
    //    away under the glass so they never darken the tint.
    if let Some(mut shadow) = Pixmap::new(fw, fh) {
        for (dy, sigma, alpha) in [(3.0, 3.5, 0.30), (1.0, 1.0, 0.24)] {
            let mut layer = Pixmap::new(fw, fh).unwrap_or_else(|| shadow.clone());
            layer.fill_path(
                &body,
                &solid(SHADOW, alpha),
                FillRule::Winding,
                Transform::from_translate(0.0, dy * s),
                None,
            );
            box_blur(&mut layer, gauss_radius(sigma * s));
            shadow.draw_pixmap(0, 0, layer.as_ref(), &PixmapPaint::default(), id, None);
        }
        let mut cut = Paint::default();
        cut.set_color(Color::BLACK);
        cut.anti_alias = true;
        cut.blend_mode = BlendMode::DestinationOut;
        shadow.fill_path(&body, &cut, FillRule::Winding, id, None);
        pix.draw_pixmap(0, 0, shadow.as_ref(), &PixmapPaint::default(), id, None);
    }

    // 2. Body: smoked glass, a touch lighter where the light falls on it.
    let stops = match glass {
        // Over the system blur. Dense enough that muted text holds AA on a
        // white desktop (glass is 0.80 in the tokens; this averages to it).
        Glass::Acrylic => vec![stop(0.0, [0x22, 0x1C, 0x26], 0.58), stop(1.0, GLASS, 0.74)],
        Glass::Solid => vec![
            stop(0.0, [0x30, 0x2A, 0x36], 0.98),
            stop(1.0, [0x25, 0x20, 0x2A], 0.98),
        ],
    };
    let fallback = if glass == Glass::Solid {
        solid(GLASS_SOLID, 0.98)
    } else {
        solid(GLASS, 0.80)
    };
    let tint = linear((0.0, y), (0.0, y + h), stops).unwrap_or(fallback);
    pix.fill_path(&body, &tint, FillRule::Winding, id, None);

    // 3. Inner shade: the lower inside edge falls into shadow, so the glass
    //    reads as a thick lens rather than a flat sticker.
    if let (Some(mut shade), Some(ring)) = (Pixmap::new(fw, fh), capsule(x, y + 3.0 * s, w, h)) {
        let stroke = Stroke {
            width: 8.0 * s,
            ..Stroke::default()
        };
        shade.stroke_path(&ring, &solid([0, 0, 0], 0.30), &stroke, id, None);
        box_blur(&mut shade, gauss_radius(3.0 * s));
        pix.draw_pixmap(
            0,
            0,
            shade.as_ref(),
            &PixmapPaint::default(),
            id,
            Some(&inside),
        );
    }

    // 4. Sheen: a faint reflection across the top, inset from the rim.
    if let (Some(band), Some(paint)) = (
        capsule(x + 3.0 * s, y + 1.5 * s, w - 6.0 * s, h * 0.55),
        linear(
            (0.0, y),
            (0.0, y + h * 0.55),
            vec![stop(0.0, WHITE, 0.10), stop(1.0, WHITE, 0.0)],
        ),
    ) {
        pix.fill_path(&band, &paint, FillRule::Winding, id, Some(&inside));
    }

    // 5. Rim. A hairline all round that is brightest on top (specular) with
    //    a softer band of reflected light along the bottom, then a glint
    //    where the light meets the top left shoulder.
    let half = 0.5 * s;
    if let Some(edge) = capsule(x + half, y + half, w - 2.0 * half, h - 2.0 * half) {
        let stroke = Stroke {
            width: s,
            ..Stroke::default()
        };
        if let Some(paint) = linear(
            (0.0, y),
            (0.0, y + h),
            vec![
                stop(0.0, WHITE, 0.42),
                stop(0.22, WHITE, 0.14),
                stop(0.55, WHITE, 0.06),
                stop(1.0, WHITE, 0.18),
            ],
        ) {
            pix.stroke_path(&edge, &paint, &stroke, id, None);
        }
        if let Some(paint) = ellipse(
            (x + w * 0.28, y),
            (w * 0.32, w * 0.32),
            vec![stop(0.0, WHITE, 0.55), stop(1.0, WHITE, 0.0)],
        ) {
            pix.stroke_path(&edge, &paint, &stroke, id, None);
        }
    }

    // 6. A dark hairline just outside, so the capsule holds its edge on white.
    if let Some(outer) = capsule(x - half, y - half, w + 2.0 * half, h + 2.0 * half) {
        let stroke = Stroke {
            width: s,
            ..Stroke::default()
        };
        pix.stroke_path(&outer, &solid([10, 6, 12], 0.28), &stroke, id, None);
    }
}

/// Where the ribbon runs: (left, width) in device pixels.
fn ribbon_span(cap: (f32, f32, f32, f32), scale: f32) -> (f32, f32) {
    let left = cap.0 + PAD * scale;
    (left, (cap.2 - 2.0 * PAD * scale).max(0.0))
}

/// Ease out: fast start, soft landing. `t` from 0 to 1.
fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// A path through `points` as one stroke with a soft additive glow under it.
fn glow_stroke(pix: &mut Pixmap, path: &Path, rgb: [u8; 3], alpha: f32, width: f32, glow: f32) {
    let id = Transform::identity();
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    if glow > 0.0 {
        if let Some(mut layer) = Pixmap::new(pix.width(), pix.height()) {
            layer.stroke_path(path, &solid(rgb, alpha), &stroke, id, None);
            box_blur(&mut layer, gauss_radius(glow));
            let paint = PixmapPaint {
                opacity: 0.7,
                blend_mode: BlendMode::Plus,
                ..PixmapPaint::default()
            };
            pix.draw_pixmap(0, 0, layer.as_ref(), &paint, id, None);
        }
    }
    pix.stroke_path(path, &solid(rgb, alpha), &stroke, id, None);
}

/// Distance from the capsule's edge (negative inside) and the position along
/// the edge (0 to 1, clockwise from the top left shoulder) nearest to a point.
fn edge_at(cap: (f32, f32, f32, f32), px: f32, py: f32) -> (f32, f32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let (x, y, w, h) = cap;
    let r = h / 2.0;
    let straight = (w - h).max(0.0);
    let total = 2.0 * straight + 2.0 * PI * r;
    let (dx, dy) = (px - (x + r), py - (y + r));
    let along = dx.clamp(0.0, straight);
    let (ex, ey) = (dx - along, dy);
    let distance = (ex * ex + ey * ey).sqrt() - r;
    let run = if dx > straight {
        straight + r * (ey.atan2(ex) + FRAC_PI_2)
    } else if dx < 0.0 {
        let angle = ey.atan2(ex);
        let turn = if angle > 0.0 {
            angle - FRAC_PI_2
        } else {
            angle + 1.5 * PI
        };
        2.0 * straight + PI * r + r * turn
    } else if dy < 0.0 {
        along
    } else {
        straight + PI * r + (straight - along)
    };
    (distance, (run / total).rem_euclid(1.0))
}

/// The four neons as one loop, so the colour has no seam round the pill.
fn neon_loop(u: f32) -> [f32; 3] {
    const ORDER: [usize; 4] = [0, 2, 3, 1];
    let at = u.rem_euclid(1.0) * 4.0;
    let i = at as usize % 4;
    let t = at.fract();
    let t = t * t * (3.0 - 2.0 * t);
    let (a, b) = (NEON[ORDER[i]], NEON[ORDER[(i + 1) % 4]]);
    std::array::from_fn(|c| a[c] as f32 + (b[c] as f32 - a[c] as f32) * t)
}

/// The light at one place along the edge. Strengths run from 0 to 1.
#[derive(Clone, Copy)]
struct EdgeLight {
    rgb: [f32; 3],
    line: f32,
    bloom: f32,
    /// How far the line itself burns towards white.
    heat: f32,
}

/// Light round the edge of the glass: a bright line, a bloom that reaches into
/// the halo, and a softer wash inside. `light` gives the light at a position
/// along the edge, `wash` how much of it fills the middle.
fn paint_edge_glow(
    pix: &mut Pixmap,
    cap: (f32, f32, f32, f32),
    scale: f32,
    wash: f32,
    light: impl Fn(f32) -> EdgeLight,
) {
    let s = scale.max(0.5);
    let width = pix.width() as usize;
    // Sampled once per frame; the pixels only look it up.
    const STEPS: usize = 1024;
    let lights: Vec<EdgeLight> = (0..STEPS).map(|i| light(i as f32 / STEPS as f32)).collect();
    let look = |u: f32| lights[(u * STEPS as f32) as usize % STEPS];
    for (i, px) in pix.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        let (distance, u) = edge_at(cap, x, y);
        let d = distance / s;
        // Everything has gone before the window's edge.
        let room = (1.0 - d / (HALO - 1.0)).clamp(0.0, 1.0);
        if room <= 0.0 {
            continue;
        }
        let line = (-((d + 0.6) / 0.9).powi(2)).exp();
        let bloom = if d > 0.0 {
            0.55 * (-(d / 5.0).powi(2)).exp() * room
        } else {
            0.50 * (d / 3.5).exp()
        };
        let fill = if d < 0.0 {
            wash * (-d / 2.0).min(1.0)
        } else {
            0.0
        };
        let EdgeLight {
            mut rgb,
            line: line_on,
            bloom: bloom_on,
            heat,
        } = look(u);
        if d < 0.0 {
            // Inside, the light from the far edge mixes in with depth, so the
            // two halves meet without a seam.
            let (_, far) = edge_at(cap, x, 2.0 * cap.1 + cap.3 - y);
            let other = look(far).rgb;
            let mix = 0.5 * (-distance / (cap.3 / 2.0)).min(1.0);
            rgb = std::array::from_fn(|c| rgb[c] + (other[c] - rgb[c]) * mix);
        }
        let core = line * line_on;
        let a = (core + bloom * bloom_on + fill).clamp(0.0, 1.0);
        for c in 0..3 {
            px[c] = (px[c] as f32 + rgb[c] * a + (255.0 - rgb[c]) * core * heat).min(255.0) as u8;
        }
        px[3] = (px[3] as f32 + 255.0 * a).min(255.0) as u8;
        // Premultiplied colour may not exceed its alpha.
        for c in 0..3 {
            px[c] = px[c].min(px[3]);
        }
    }
}

/// One trip of the processing light round the pill.
const ORBIT_MS: f32 = 1500.0;
/// How much of the edge the line and its tail cover.
const TRACE: f32 = 0.60;

/// Transcribing: the ribbon dissolves and its light moves to the edge of the
/// glass, where a single line traces round and round until the text is ready.
/// Ahead of it the edge is dark, and so is the middle.
fn paint_processing(
    pix: &mut Pixmap,
    cap: (f32, f32, f32, f32),
    scale: f32,
    left: f32,
    span: f32,
    time_ms: u32,
) {
    let t = time_ms as f32;
    let enter = ease_out(t / 320.0);
    if enter < 1.0 {
        if let Some(mut ribbon) = Pixmap::new(pix.width(), pix.height()) {
            paint_ribbon(&mut ribbon, cap, scale, left, span, 0.0, time_ms);
            let paint = PixmapPaint {
                opacity: 1.0 - enter,
                blend_mode: BlendMode::Plus,
                ..PixmapPaint::default()
            };
            pix.draw_pixmap(0, 0, ribbon.as_ref(), &paint, Transform::identity(), None);
        }
    }
    let head = t / ORBIT_MS;
    paint_edge_glow(pix, cap, scale, 0.0, |u| {
        // 0 at the head of the line, growing back along its tail.
        let behind = (head - u).rem_euclid(1.0);
        let ahead = 1.0 - behind;
        // Just ahead counts as the head itself, so the colour has no step there.
        let along = if ahead < 0.1 {
            0.0
        } else {
            (behind / TRACE).min(1.0)
        };
        let tail = if ahead < 0.1 {
            0.0
        } else {
            (1.0 - along).powf(0.8)
        };
        // The line starts crisply; its bloom spills a little way ahead.
        let nose = (1.0 - ahead / 0.008).max(0.0);
        let spill = (-(ahead / 0.022).powi(2)).exp();
        EdgeLight {
            // Amber at the head, through ember and pink, to violet at the end.
            rgb: neon_loop(0.75 + 0.75 * (along * 1.3).min(1.0)),
            line: enter * tail.max(nose),
            bloom: enter * tail.max(spill),
            heat: (1.0 - along / 0.5).max(0.0) * 0.75,
        }
    });
}

/// Done: the whole pill lights up at once, then leaves. Neon when the text
/// landed, amber when the cleanup was skipped.
fn paint_done(
    pix: &mut Pixmap,
    cap: (f32, f32, f32, f32),
    scale: f32,
    tint: Option<[u8; 3]>,
    time_ms: u32,
) {
    let t = time_ms as f32;
    let rise = ease_out(t / 180.0);
    // A quick peak that settles; the window's fade takes it from there.
    let settle = ((t - 180.0) / 420.0).clamp(0.0, 1.0);
    let strength = (0.45 + 0.55 * rise) * (1.0 - 0.15 * settle);
    paint_edge_glow(
        pix,
        cap,
        scale,
        0.10 + 0.50 * rise * (1.0 - 0.25 * settle),
        |u| {
            let rgb = match tint {
                Some(rgb) => rgb.map(|c| c as f32),
                None => neon_loop(u - t / ORBIT_MS * 0.5),
            };
            EdgeLight {
                rgb,
                line: strength,
                bloom: strength,
                heat: 0.0,
            }
        },
    );
}

/// Held for Copy: the copy glyph, with a faint ember glow so it reads as
/// something to press. The whole capsule is the button.
fn paint_copy(pix: &mut Pixmap, cap: (f32, f32, f32, f32), scale: f32, time_ms: u32) {
    let (x, y, w, h) = cap;
    let s = scale.max(0.5);
    let t = ease_out(time_ms as f32 / 240.0);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let id = Transform::identity();
    if let Some(paint) = ellipse(
        (cx, y + h),
        (w * 0.38, h * 0.7),
        vec![stop(0.0, EMBER, 0.30 * t), stop(1.0, EMBER, 0.0)],
    ) {
        if let (Some(rect), Some(inside)) = (
            Rect::from_xywh(x, y, w, h),
            capsule_mask(pix.width(), pix.height(), cap),
        ) {
            let mut paint = paint;
            paint.blend_mode = BlendMode::Plus;
            pix.fill_rect(rect, &paint, id, Some(&inside));
        }
    }
    // Two sheets: the front one whole, the one behind only where it shows.
    let k = 9.0 * s;
    let r = 2.0 * s;
    let d = 3.5 * s;
    let gap = 1.6 * s;
    let (fx, fy) = (cx - (k + d) / 2.0, cy - (k - d) / 2.0);
    let (bx, by) = (fx + d, fy - d);
    let stroke = Stroke {
        width: 1.5 * s,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let mut pb = PathBuilder::new();
    pb.move_to(bx, fy - gap);
    pb.line_to(bx, by + r);
    pb.quad_to(bx, by, bx + r, by);
    pb.line_to(bx + k - r, by);
    pb.quad_to(bx + k, by, bx + k, by + r);
    pb.line_to(bx + k, by + k - r);
    pb.quad_to(bx + k, by + k, bx + k - r, by + k);
    pb.line_to(fx + k + gap, by + k);
    if let Some(back) = pb.finish() {
        pix.stroke_path(&back, &solid(ON_GLASS, 0.55 * t), &stroke, id, None);
    }
    if let Some(front) = rounded(fx, fy, k, k, r) {
        pix.stroke_path(&front, &solid(ON_GLASS, t), &stroke, id, None);
    }
}

/// Heard nothing: the ribbon lies flat and dim, then the pill leaves.
fn paint_flat(pix: &mut Pixmap, cap: (f32, f32, f32, f32), scale: f32, time_ms: u32) {
    let (x, y, w, h) = cap;
    let s = scale.max(0.5);
    let t = ease_out(time_ms as f32 / 300.0);
    let half = (w / 2.0 - PAD * s) * (1.0 - 0.45 * t);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let mut pb = PathBuilder::new();
    pb.move_to(cx - half, cy);
    pb.line_to(cx + half, cy);
    let Some(path) = pb.finish() else { return };
    glow_stroke(pix, &path, ON_GLASS_MUTED, 0.45, 1.75 * s, 0.0);
}

/// A rounded rectangle.
fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

/// You speak, the glass lights up: neon light pooled inside the glass under
/// the ribbon, and the lower rim catching it. Both follow the voice.
fn paint_light(
    pix: &mut Pixmap,
    cap: (f32, f32, f32, f32),
    scale: f32,
    left: f32,
    ribbon_w: f32,
    level: f32,
) {
    let (x, y, w, h) = cap;
    let s = scale.max(0.5);
    let id = Transform::identity();
    let Some(inside) = capsule_mask(pix.width(), pix.height(), cap) else {
        return;
    };
    let k = 0.16 + 0.42 * level;
    let cy = y + h * 0.62;
    for (dx, rgb, weight) in [
        (-0.28, NEON[3], 0.6),
        (0.0, NEON[2], 0.7),
        (0.28, NEON[0], 0.6),
    ] {
        let cx = left + ribbon_w * (0.5 + dx);
        if let Some(mut paint) = ellipse(
            (cx, cy),
            (ribbon_w * 0.34, h * 0.5),
            vec![
                stop(0.0, rgb, k * weight),
                stop(0.55, rgb, k * weight * 0.35),
                stop(1.0, rgb, 0.0),
            ],
        ) {
            paint.blend_mode = BlendMode::Plus;
            pix.fill_rect(
                Rect::from_xywh(x, y, w, h).unwrap_or(Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap()),
                &paint,
                id,
                Some(&inside),
            );
        }
    }

    let half = 0.5 * s;
    let a = 0.10 + 0.40 * level;
    if let (Some(edge), Some(mut paint)) = (
        capsule(x + half, y + half, w - 2.0 * half, h - 2.0 * half),
        linear(
            (left - 0.1 * ribbon_w, 0.0),
            (left + 1.1 * ribbon_w, 0.0),
            vec![
                stop(0.0, NEON[3], 0.0),
                stop(0.3, NEON[2], a),
                stop(0.7, NEON[0], a),
                stop(1.0, NEON[1], 0.0),
            ],
        ),
    ) {
        paint.blend_mode = BlendMode::Plus;
        let Some(mut lower) = Mask::new(pix.width(), pix.height()) else {
            return;
        };
        if let Some(rect) = Rect::from_xywh(x - s, y + h * 0.55, w + 2.0 * s, h * 0.45 + s) {
            lower.fill_path(&PathBuilder::from_rect(rect), FillRule::Winding, true, id);
        }
        pix.stroke_path(
            &edge,
            &paint,
            &Stroke {
                width: s,
                ..Stroke::default()
            },
            id,
            Some(&lower),
        );
    }
}

/// The voice ribbon: four neon strands with their bodies filled to the mirror,
/// drawn additively, tapered at both ends, and bloomed.
#[allow(clippy::too_many_arguments)]
fn paint_ribbon(
    pix: &mut Pixmap,
    cap: (f32, f32, f32, f32),
    scale: f32,
    left: f32,
    ribbon_w: f32,
    level: f32,
    time_ms: u32,
) {
    if ribbon_w < 4.0 {
        return;
    }
    let (_, y, _, h) = cap;
    let s = scale.max(0.5);
    // The strands live on their own small layer, with room for the bloom.
    let margin = (8.0 * s).ceil();
    let lw = (ribbon_w + 2.0 * margin).ceil() as u32;
    let lh = (h + 2.0 * margin).ceil() as u32;
    let Some(mut layer) = Pixmap::new(lw, lh) else {
        return;
    };
    let ox = left - margin;
    let oy = y - margin;
    let band = h * 0.70;
    let top = margin + (h - band) / 2.0;
    let t = time_ms as f32;
    let samples = (ribbon_w / 1.5).ceil().max(16.0) as usize;
    let id = Transform::identity();

    for strand in [3usize, 2, 0, 1] {
        let points: Vec<(f32, f32)> = (0..=samples)
            .map(|n| {
                let u = n as f32 / samples as f32;
                (
                    margin + u * ribbon_w,
                    top + strand_y(strand, u, t, level, band),
                )
            })
            .collect();
        let rgb = NEON[strand];

        let mut area = PathBuilder::new();
        area.move_to(points[0].0, points[0].1);
        for &(px, py) in &points[1..] {
            area.line_to(px, py);
        }
        for &(px, py) in points.iter().rev() {
            area.line_to(px, top + band - (py - top));
        }
        area.close();
        if let Some(area) = area.finish() {
            let mut paint = solid(rgb, 0.10 + 0.06 * level);
            paint.blend_mode = BlendMode::Plus;
            layer.fill_path(&area, &paint, FillRule::Winding, id, None);
        }

        let mut line = PathBuilder::new();
        line.move_to(points[0].0, points[0].1);
        for &(px, py) in &points[1..] {
            line.line_to(px, py);
        }
        if let Some(line) = line.finish() {
            let stroke = Stroke {
                width: (1.35 + 0.35 * level) * s,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            let mut paint = solid(rgb, 0.74);
            paint.blend_mode = BlendMode::Plus;
            layer.stroke_path(&line, &paint, &stroke, id, None);
        }
    }

    // Taper: the strands dissolve into the glass at both ends.
    if let (Some(mut paint), Some(rect)) = (
        linear(
            (margin, 0.0),
            (margin + ribbon_w, 0.0),
            vec![
                stop(0.0, WHITE, 0.0),
                stop(0.16, WHITE, 1.0),
                stop(0.84, WHITE, 1.0),
                stop(1.0, WHITE, 0.0),
            ],
        ),
        Rect::from_xywh(0.0, 0.0, lw as f32, lh as f32),
    ) {
        paint.blend_mode = BlendMode::DestinationIn;
        layer.fill_rect(rect, &paint, id, None);
    }

    // Bloom under the strands, stronger as the voice gets louder.
    let mut glow = layer.clone();
    box_blur(&mut glow, gauss_radius(3.5 * s));
    let at = Transform::from_translate(ox, oy);
    let add = |opacity: f32| PixmapPaint {
        opacity,
        blend_mode: BlendMode::Plus,
        ..PixmapPaint::default()
    };
    pix.draw_pixmap(0, 0, glow.as_ref(), &add(0.55 + 0.45 * level), at, None);
    pix.draw_pixmap(0, 0, layer.as_ref(), &add(0.95), at, None);
}

/// Strand `i` of the ribbon at position `u` (0 to 1), from the design spec:
/// amplitude follows the voice, `sin(pi u)^2.4` pins both ends to the centre line.
fn strand_y(i: usize, u: f32, t: f32, level: f32, band: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let fi = i as f32;
    let amp = band
        * 0.48
        * (0.18 + level * 0.82)
        * (0.6 + 0.4 * (t * 0.0011 * (fi + 1.0) + 2.0 * fi).sin());
    let envelope = (PI * u).sin().max(0.0).powf(2.4);
    let speed = [1.0, 1.35, 1.7, 2.0][i % 4];
    let wave = (TAU * u * (1.3 + 0.4 * fi) + t * TAU / 2600.0 * speed + 1.9 * fi).sin();
    band / 2.0 + amp * envelope * wave
}

/// Where a click copies, in device pixels of the whole frame: the capsule.
pub fn copy_box(width: i32, height: i32, scale: f32) -> (f32, f32, f32, f32) {
    capsule_rect(width, height, scale)
}

/// Box radius whose three passes approximate a Gaussian of `sigma` pixels.
fn gauss_radius(sigma: f32) -> usize {
    // Three box passes of radius r have variance r (r + 1).
    let r = (-1.0 + (1.0 + 4.0 * sigma * sigma).sqrt()) / 2.0;
    r.round().max(0.0) as usize
}

/// Three-pass box blur over premultiplied RGBA: a close, cheap Gaussian.
fn box_blur(pix: &mut Pixmap, radius: usize) {
    if radius == 0 {
        return;
    }
    let (w, h) = (pix.width() as usize, pix.height() as usize);
    let data = pix.data_mut();
    let mut tmp = vec![0u8; data.len()];
    for _ in 0..3 {
        blur_pass(data, &mut tmp, w, h, radius, true);
        blur_pass(&tmp, data, w, h, radius, false);
    }
}

fn blur_pass(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize, horizontal: bool) {
    let (lines, len, line_step, step) = if horizontal {
        (h, w, w * 4, 4)
    } else {
        (w, h, 4, w * 4)
    };
    let div = (2 * r + 1) as u32;
    for line in 0..lines {
        let base = line * line_step;
        for c in 0..4 {
            let at = |i: usize| base + i * step + c;
            let mut sum: u32 = (0..=r.min(len - 1)).map(|k| src[at(k)] as u32).sum();
            for i in 0..len {
                dst[at(i)] = ((sum + div / 2) / div) as u8;
                if i + r + 1 < len {
                    sum += src[at(i + r + 1)] as u32;
                }
                if i >= r {
                    sum -= src[at(i - r)] as u32;
                }
            }
        }
    }
}

fn to_straight_bgra(pix: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pix.data().len());
    for px in pix.data().chunks_exact(4) {
        let a = px[3];
        let un = |c: u8| {
            if a == 0 {
                0
            } else {
                ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8
            }
        };
        out.extend_from_slice(&[un(px[2]), un(px[1]), un(px[0]), a]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTEN: PillPhase = PillPhase::Listening {
        words: false,
        long: false,
    };

    fn frame(phase: PillPhase, level: f32, time_ms: u32, glass: Glass) -> (Vec<u8>, i32, i32) {
        let (w, h) = frame_size(phase, 1.0);
        (
            render_glass(phase, level, time_ms, w, h, 1.0, 1.0, glass),
            w,
            h,
        )
    }

    #[test]
    fn silence_is_a_calm_level() {
        assert_eq!(voice_level(0), 0.0);
        assert!(voice_level(1_500) > voice_level(200));
    }

    #[test]
    fn a_loud_voice_fills_the_level() {
        assert_eq!(voice_level(6_000), 1.0);
        assert_eq!(voice_level(i16::MAX), 1.0);
    }

    #[test]
    fn the_still_frame_shows_every_glyph() {
        // With animations off only this frame is drawn, so it must not be
        // the blank start of an ease-in.
        for phase in [
            PillPhase::Inserted { skipped: false },
            PillPhase::Copied,
            PillPhase::Holding,
        ] {
            let (still, ..) = frame(phase, 0.5, STILL_MS, Glass::Solid);
            let brightest = still
                .chunks_exact(4)
                .filter(|px| px[3] > 200)
                .map(|px| px[1].max(px[2]))
                .max();
            assert!(brightest > Some(180), "{phase:?} is blank: {brightest:?}");
        }
    }

    #[test]
    fn one_small_pill_in_every_state() {
        for phase in [
            LISTEN,
            PillPhase::Listening {
                words: true,
                long: true,
            },
            PillPhase::Transcribing,
            PillPhase::Inserted { skipped: true },
            PillPhase::Holding,
            PillPhase::Copied,
            PillPhase::HeardNothing,
        ] {
            assert_eq!(pill_width(phase), 96);
        }
        assert_eq!(PILL_HEIGHT, 28);
        assert_eq!(
            frame_size(PillPhase::Transcribing, 2.0),
            (192 + 56, 56 + 56)
        );
    }

    #[test]
    fn the_capsule_is_clear_at_the_corner_and_glass_in_the_middle() {
        for glass in [Glass::Solid, Glass::Acrylic] {
            let (buf, w, h) = frame(PillPhase::Transcribing, 0.0, 0, glass);
            assert_eq!(buf[3], 0);
            // Off the centre line, where glyphs and the ribbon live.
            let mid = (((halo(1.0) + 6) * w) + w / 2) as usize * 4;
            let _ = h;
            assert!(buf[mid + 3] > 150, "middle alpha {}", buf[mid + 3]);
            assert!(buf[mid] < 90 && buf[mid + 2] < 90);
        }
    }

    #[test]
    fn the_shadow_fades_out_before_the_window_edge() {
        let (buf, w, h) = frame(PillPhase::Holding, 0.0, 0, Glass::Acrylic);
        let edge = |x: i32, y: i32| buf[((y * w + x) * 4 + 3) as usize];
        for x in 0..w {
            assert!(
                edge(x, 0) <= 2 && edge(x, h - 1) <= 2,
                "edge alpha at x {x}"
            );
        }
        for y in 0..h {
            assert!(
                edge(0, y) <= 2 && edge(w - 1, y) <= 2,
                "edge alpha at y {y}"
            );
        }
        // But there is a shadow under the glass.
        let below = edge(w / 2, h - halo(1.0) + 4);
        assert!(below > 12, "shadow alpha {below}");
    }

    #[test]
    fn the_glow_fades_out_before_the_window_edge() {
        for phase in [
            PillPhase::Transcribing,
            PillPhase::Inserted { skipped: false },
        ] {
            for time in (0..3000).step_by(150) {
                let (buf, w, h) = frame(phase, 0.0, time, Glass::Acrylic);
                let alpha = |x: i32, y: i32| buf[((y * w + x) * 4 + 3) as usize];
                let sides = (0..h).flat_map(|y| [alpha(0, y), alpha(w - 1, y)]);
                let worst = (0..w)
                    .flat_map(|x| [alpha(x, 0), alpha(x, h - 1)])
                    .chain(sides)
                    .max();
                assert!(worst <= Some(2), "{phase:?} at {time}: {worst:?}");
            }
        }
    }

    #[test]
    fn the_processing_light_travels_round_the_pill() {
        // The brightest point on the top edge and the one on the bottom edge
        // swap as the arc goes round.
        let lit = |time: u32, y: i32| -> u32 {
            let (buf, w, _) = frame(PillPhase::Transcribing, 0.0, time, Glass::Solid);
            (halo(1.0) + 14..halo(1.0) + 82)
                .map(|x| buf[((y * w + x) * 4 + 2) as usize] as u32)
                .sum()
        };
        let (top, bottom) = (halo(1.0), halo(1.0) + PILL_HEIGHT - 1);
        let quarter = ORBIT_MS as u32 / 4;
        assert!(lit(5 * quarter, top) > lit(5 * quarter, bottom));
        assert!(lit(7 * quarter, bottom) > lit(7 * quarter, top));
    }

    #[test]
    fn done_lights_the_whole_pill() {
        let middle = |phase, time| {
            let (buf, w, h) = frame(phase, 0.0, time, Glass::Solid);
            let at = ((h / 2 * w + w / 2) * 4) as usize;
            buf[at..at + 3].iter().map(|c| *c as u32).sum::<u32>()
        };
        let done = middle(PillPhase::Inserted { skipped: false }, 200);
        let working = middle(PillPhase::Transcribing, 1200);
        assert!(done > working + 100, "done {done} working {working}");
    }

    #[test]
    fn acrylic_lets_the_blur_through_and_solid_does_not() {
        let (acrylic, w, h) = frame(PillPhase::Transcribing, 0.0, 0, Glass::Acrylic);
        let (solid, ..) = frame(PillPhase::Transcribing, 0.0, 0, Glass::Solid);
        let _ = h;
        let mid = (((halo(1.0) + 6) * w) + w / 2) as usize * 4 + 3;
        assert!(
            acrylic[mid] < solid[mid],
            "acrylic {} solid {}",
            acrylic[mid],
            solid[mid]
        );
        assert!(solid[mid] >= 245);
    }

    #[test]
    fn silence_still_draws_a_ribbon() {
        let (quiet, ..) = frame(LISTEN, 0.0, 800, Glass::Solid);
        let (plain, ..) = frame(PillPhase::HeardNothing, 0.0, 0, Glass::Solid);
        let hotter = quiet
            .chunks(4)
            .zip(plain.chunks(4))
            .filter(|(live, rest)| live[2] > rest[2].saturating_add(24))
            .count();
        assert!(hotter > 10, "ribbon pixels {hotter}");
    }

    #[test]
    fn a_loud_voice_opens_the_wave() {
        let span = |level: f32| {
            let (buf, w, _) = frame(LISTEN, level, 900, Glass::Solid);
            let m = halo(1.0);
            let mut min_y = i32::MAX;
            let mut max_y = 0;
            for y in m..m + PILL_HEIGHT {
                for x in m + 24..m + 72 {
                    let pixel = ((y * w + x) * 4) as usize;
                    if buf[pixel + 2] > 150 {
                        min_y = min_y.min(y);
                        max_y = max_y.max(y);
                    }
                }
            }
            max_y - min_y
        };
        assert!(
            span(1.0) > span(0.0) + 6,
            "quiet {} loud {}",
            span(0.0),
            span(1.0)
        );
    }

    #[test]
    fn the_copy_button_sits_inside_the_glass() {
        let (w, h) = frame_size(PillPhase::Holding, 1.5);
        let (cx, cy, cw, ch) = capsule_rect(w, h, 1.5);
        let (bx, by, bw, bh) = copy_box(w, h, 1.5);
        assert!(bx >= cx && by >= cy && bx + bw <= cx + cw && by + bh <= cy + ch);
    }

    #[test]
    fn fading_out_clears_the_frame() {
        let (w, h) = frame_size(LISTEN, 1.0);
        let gone = render_glass(LISTEN, 0.8, 500, w, h, 1.0, 0.0, Glass::Acrylic);
        assert!(gone.chunks(4).all(|px| px[3] == 0));
    }

    /// `cargo test --release -p jot-windows cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn cost() {
        for (name, phase) in [
            ("listening", LISTEN),
            ("processing", PillPhase::Transcribing),
            ("done", PillPhase::Copied),
        ] {
            let (w, h) = frame_size(phase, 1.5);
            let from = std::time::Instant::now();
            for n in 0..200 {
                std::hint::black_box(render_glass(
                    phase,
                    0.5,
                    1000 + n * 10,
                    w,
                    h,
                    1.5,
                    1.0,
                    Glass::Acrylic,
                ));
            }
            println!(
                "{name}: {:.2} ms a frame",
                from.elapsed().as_secs_f32() * 5.0
            );
        }
    }

    /// Writes every pill frame to PNG for a visual check:
    /// `JOT_PILL_PREVIEW=<dir> cargo test -p jot-windows preview -- --ignored`
    #[test]
    #[ignore]
    fn preview() {
        let Ok(dir) = std::env::var("JOT_PILL_PREVIEW") else {
            return;
        };
        let done = PillPhase::Inserted { skipped: false };
        let frames = [
            ("listening", LISTEN, 0.55, 1800),
            ("listening-quiet", LISTEN, 0.0, 1800),
            ("transcribing-0", PillPhase::Transcribing, 0.0, 0),
            ("transcribing-1", PillPhase::Transcribing, 0.0, 120),
            ("transcribing-2", PillPhase::Transcribing, 0.0, 600),
            ("transcribing-3", PillPhase::Transcribing, 0.0, 1050),
            ("transcribing-4", PillPhase::Transcribing, 0.0, 1500),
            ("inserted-0", done, 0.0, 0),
            ("inserted-1", done, 0.0, 80),
            ("inserted-2", done, 0.0, 200),
            ("inserted-3", done, 0.0, 450),
            ("skipped", PillPhase::Inserted { skipped: true }, 0.0, 200),
            ("holding", PillPhase::Holding, 0.0, 1800),
            ("heard-nothing", PillPhase::HeardNothing, 0.0, 1800),
        ];
        for scale in [1.0_f32, 2.0] {
            for (name, phase, level, time) in frames {
                let (w, h) = frame_size(phase, scale);
                let bgra = render_glass(phase, level, time, w, h, scale, 1.0, Glass::Acrylic);
                let mut pix = tiny_skia::Pixmap::new(w as u32, h as u32).unwrap();
                for (dst, src) in pix.pixels_mut().iter_mut().zip(bgra.chunks_exact(4)) {
                    *dst =
                        tiny_skia::ColorU8::from_rgba(src[2], src[1], src[0], src[3]).premultiply();
                }
                pix.save_png(format!("{dir}/{name}@{scale}x.png")).unwrap();
            }
        }
    }
}
