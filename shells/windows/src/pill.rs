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

pub const PILL_HEIGHT: i32 = 40;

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

const GLASS: [u8; 3] = [0x30, 0x25, 0x2A];
const EMBER: [u8; 3] = [0x1F, 0x4F, 0xFF];
const NEON: [[u8; 3]; 4] = [
    [0x1F, 0x4F, 0xFF],
    [0x1E, 0xB2, 0xFF],
    [0x7A, 0x2D, 0xFF],
    [0xFF, 0x6B, 0xA6],
];

/// Paint one frame into a top-down BGRA buffer.
///
/// The body is the opaque glass fallback (`glass-solid` over the 80% tint).
/// A WinUI acrylic blur is not available from this window.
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
    let mut buf = vec![0u8; (width * height) as usize * 4];
    let fade = fade.clamp(0.0, 1.0);
    paint_glass(&mut buf, width, height, fade);
    if matches!(phase, PillPhase::Listening { .. }) {
        paint_ribbon(&mut buf, width, height, scale, phase, level, time_ms, fade);
    }
    if matches!(phase, PillPhase::Transcribing) {
        paint_baseline(&mut buf, width, height, scale, 0.45, fade);
    }
    if matches!(phase, PillPhase::Holding) {
        paint_copy(&mut buf, width, height, scale, fade);
    }
    paint_mark(&mut buf, width, height, scale, phase, fade);
    buf
}

fn paint_glass(buf: &mut [u8], width: i32, height: i32, fade: f32) {
    for y in 0..height {
        for x in 0..width {
            let cover = capsule_cover(x, y, width, height);
            if cover <= 0.0 {
                continue;
            }
            let alpha = (204.0 * cover * fade).round() as u8;
            put(buf, width, x, y, GLASS, alpha);
            if y < (2.0 * (height as f32 / PILL_HEIGHT as f32)).ceil() as i32 {
                blend(buf, width, x, y, [255, 255, 255], (36.0 * cover * fade) as u8);
            }
        }
    }
}

fn capsule_cover(x: i32, y: i32, width: i32, height: i32) -> f32 {
    let radius = height as f32 / 2.0;
    let px = x as f32 + 0.5;
    let py = y as f32 + 0.5;
    let cx = px.clamp(radius, width as f32 - radius);
    let distance = ((px - cx).powi(2) + (py - radius).powi(2)).sqrt();
    (radius - distance).clamp(0.0, 1.0)
}

fn paint_ribbon(
    buf: &mut [u8],
    width: i32,
    height: i32,
    scale: f32,
    phase: PillPhase,
    level: f32,
    time_ms: u32,
    fade: f32,
) {
    let words = matches!(phase, PillPhase::Listening { words: true, .. });
    let left = (14.0 + 16.0 + 10.0) * scale;
    let ribbon_w = if words {
        88.0 * scale
    } else {
        width as f32 - left - 14.0 * scale
    };
    if ribbon_w < 4.0 {
        return;
    }
    let band = height as f32 * 0.55;
    let top = (height as f32 - band) / 2.0;
    let level = level.clamp(0.0, 1.0);
    let t = time_ms as f32;
    for x in left as i32..(left + ribbon_w) as i32 {
        let u = ((x as f32 - left) / ribbon_w).clamp(0.0, 1.0);
        for strand in 0..4 {
            let y = top + ribbon_offset(strand, u, t, level, band);
            let mirror = top + band - (y - top);
            let color = NEON[strand];
            fill_column(buf, width, height, x, y, mirror, color, (28.0 * fade) as u8);
            plot(buf, width, height, x as f32, y, 1.1 * scale, color, (220.0 * fade) as u8);
        }
    }
}

fn ribbon_offset(strand: usize, u: f32, t_ms: f32, level: f32, band: f32) -> f32 {
    let i = strand as f32;
    let speeds = [1.0_f32, 1.35, 1.7, 2.0];
    let amp = band
        * 0.48
        * (0.18 + level * 0.82)
        * (0.6 + 0.4 * (t_ms * 0.0011 * (i + 1.0) + 2.0 * i).sin());
    let wave = (std::f32::consts::PI * u).sin().powf(2.4)
        * (2.0 * std::f32::consts::PI * u * (1.3 + 0.4 * i)
            + t_ms * 2.0 * std::f32::consts::PI / 2600.0 * speeds[strand]
            + 1.9 * i)
            .sin();
    band / 2.0 + amp * wave
}

fn paint_baseline(buf: &mut [u8], width: i32, height: i32, scale: f32, portion: f32, fade: f32) {
    let left = ((14.0 + 16.0 + 10.0) * scale) as i32;
    let right = width - (14.0 * scale) as i32;
    let y = height - (6.0 * scale) as i32;
    let fill_to = left + ((right - left) as f32 * portion) as i32;
    let thick = (2.0 * scale).ceil() as i32;
    for yy in y..y + thick {
        for x in left..right {
            let color = if x < fill_to { EMBER } else { [0x3A, 0x34, 0x3D] };
            blend(buf, width, x, yy, color, (180.0 * fade) as u8);
        }
    }
}

fn paint_copy(buf: &mut [u8], width: i32, height: i32, scale: f32, fade: f32) {
    let bw = 72.0 * scale;
    let bh = 28.0 * scale;
    let left = width as f32 - 14.0 * scale - bw;
    let top = (height as f32 - bh) / 2.0;
    let radius = bh / 2.0;
    for y in top as i32..(top + bh) as i32 {
        for x in left as i32..(left + bw) as i32 {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let cx = px.clamp(left + radius, left + bw - radius);
            let cy = top + radius;
            let distance = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            if distance <= radius {
                blend(buf, width, x, y, EMBER, (255.0 * fade) as u8);
            }
        }
    }
}

fn paint_mark(buf: &mut [u8], width: i32, height: i32, scale: f32, phase: PillPhase, fade: f32) {
    let ox = 14.0 * scale;
    let oy = (height as f32 - 16.0 * scale) / 2.0;
    let live = matches!(phase, PillPhase::Listening { .. });
    let rest = if matches!(phase, PillPhase::HeardNothing) {
        [0xC3, 0xBF, 0xC9]
    } else {
        [0xEE, 0xF1, 0xF6]
    };
    let color_at = |svg_y: f32| -> [u8; 3] {
        if !live {
            return rest;
        }
        let u = (svg_y / 32.0).clamp(0.0, 1.0);
        let slot = u * 3.0;
        let index = slot.floor() as usize;
        let next = (index + 1).min(3);
        let t = slot - index as f32;
        let a = NEON[index];
        let b = NEON[next];
        [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        ]
    };
    let stroke = 1.8 * scale.max(0.5);
    let to = |x: f32, y: f32| (ox + x * 0.5 * scale, oy + y * 0.5 * scale);
    stroke_circle(buf, width, height, to(15.4, 11.0), 5.6 * 0.5 * scale, stroke, &color_at, fade);
    stroke_line(buf, width, height, to(26.0, 3.6), to(26.0, 13.0), stroke, &color_at, fade);
    stroke_arc(buf, width, height, to(16.6, 13.0), 9.4 * 0.5 * scale, stroke, &color_at, fade);
    stroke_line(buf, width, height, to(16.6, 22.4), to(16.6, 28.4), stroke, &color_at, fade);
    stroke_line(buf, width, height, to(11.0, 28.4), to(22.2, 28.4), stroke, &color_at, fade);
}

fn stroke_circle(
    buf: &mut [u8],
    width: i32,
    height: i32,
    center: (f32, f32),
    radius: f32,
    stroke: f32,
    color_at: &dyn Fn(f32) -> [u8; 3],
    fade: f32,
) {
    let steps = (radius * 8.0).ceil() as i32;
    for step in 0..steps.max(12) {
        let angle = step as f32 / steps.max(12) as f32 * std::f32::consts::TAU;
        let x = center.0 + radius * angle.cos();
        let y = center.1 + radius * angle.sin();
        let svg_y = (y - (center.1 - radius)) / (radius * 2.0) * 22.0;
        plot(buf, width, height, x, y, stroke / 2.0, color_at(svg_y), (230.0 * fade) as u8);
    }
}

fn stroke_arc(
    buf: &mut [u8],
    width: i32,
    height: i32,
    center: (f32, f32),
    radius: f32,
    stroke: f32,
    color_at: &dyn Fn(f32) -> [u8; 3],
    fade: f32,
) {
    let steps = 18;
    for step in 0..=steps {
        let angle = step as f32 / steps as f32 * 2.6;
        let x = center.0 + radius * angle.cos();
        let y = center.1 + radius * angle.sin();
        plot(buf, width, height, x, y, stroke / 2.0, color_at(16.0), (230.0 * fade) as u8);
    }
}

fn stroke_line(
    buf: &mut [u8],
    width: i32,
    height: i32,
    from: (f32, f32),
    to: (f32, f32),
    stroke: f32,
    color_at: &dyn Fn(f32) -> [u8; 3],
    fade: f32,
) {
    let steps = ((to.0 - from.0).hypot(to.1 - from.1) * 2.0).ceil() as i32;
    for step in 0..=steps.max(1) {
        let t = step as f32 / steps.max(1) as f32;
        let x = from.0 + (to.0 - from.0) * t;
        let y = from.1 + (to.1 - from.1) * t;
        let svg_y = ((y / (stroke.max(1.0))) * 0.4).clamp(0.0, 32.0);
        plot(buf, width, height, x, y, stroke / 2.0, color_at(svg_y), (230.0 * fade) as u8);
    }
}

fn fill_column(buf: &mut [u8], width: i32, height: i32, x: i32, y0: f32, y1: f32, color: [u8; 3], alpha: u8) {
    let (top, bottom) = if y0 < y1 { (y0, y1) } else { (y1, y0) };
    let mut y = top.ceil() as i32;
    let end = bottom.floor() as i32;
    while y <= end {
        add(buf, width, height, x, y, color, alpha);
        y += 1;
    }
}

fn plot(buf: &mut [u8], width: i32, _height: i32, x: f32, y: f32, radius: f32, color: [u8; 3], alpha: u8) {
    let reach = radius.ceil() as i32 + 1;
    let cx = x.round() as i32;
    let cy = y.round() as i32;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let distance = ((dx * dx + dy * dy) as f32).sqrt();
            if distance <= radius {
                blend(buf, width, cx + dx, cy + dy, color, alpha);
            }
        }
    }
}

fn put(buf: &mut [u8], width: i32, x: i32, y: i32, color: [u8; 3], alpha: u8) {
    if let Some(pixel) = pixel(buf, width, x, y) {
        pixel.copy_from_slice(&[color[0], color[1], color[2], alpha]);
    }
}

fn blend(buf: &mut [u8], width: i32, x: i32, y: i32, color: [u8; 3], alpha: u8) {
    let Some(pixel) = pixel(buf, width, x, y) else {
        return;
    };
    if alpha == 0 {
        return;
    }
    let src = alpha as f32 / 255.0;
    let dst = pixel[3] as f32 / 255.0;
    let out = src + dst * (1.0 - src);
    if out <= 0.0 {
        return;
    }
    for channel in 0..3 {
        let mixed = color[channel] as f32 * src + pixel[channel] as f32 * dst * (1.0 - src);
        pixel[channel] = (mixed / out).round().clamp(0.0, 255.0) as u8;
    }
    pixel[3] = (out * 255.0).round().clamp(0.0, 255.0) as u8;
}

fn add(buf: &mut [u8], width: i32, height: i32, x: i32, y: i32, color: [u8; 3], alpha: u8) {
    let _ = height;
    let Some(pixel) = pixel(buf, width, x, y) else {
        return;
    };
    if pixel[3] == 0 {
        return;
    }
    let src = alpha as f32 / 255.0;
    for channel in 0..3 {
        let mixed = pixel[channel] as f32 + color[channel] as f32 * src;
        pixel[channel] = mixed.round().clamp(0.0, 255.0) as u8;
    }
}

fn pixel(buf: &mut [u8], width: i32, x: i32, y: i32) -> Option<&mut [u8]> {
    if x < 0 || y < 0 || x >= width {
        return None;
    }
    let start = ((y as usize * width as usize) + x as usize) * 4;
    buf.get_mut(start..start + 4)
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
        assert_eq!(PILL_HEIGHT, 40);
    }

    #[test]
    fn the_capsule_is_clear_at_the_corner_and_glass_in_the_middle() {
        let buf = render(PillPhase::Transcribing, 0.0, 0, 200, 40, 1.0, 1.0);
        assert_eq!(buf[3], 0);
        let mid = ((20 * 200) + 100) * 4;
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
            40,
            1.0,
            1.0,
        );
        let plain = render(PillPhase::Transcribing, 0.0, 0, 200, 40, 1.0, 1.0);
        let hotter = quiet
            .chunks(4)
            .zip(plain.chunks(4))
            .filter(|(live, rest)| live[2] > rest[2].saturating_add(24))
            .count();
        assert!(hotter > 10, "ribbon pixels {hotter}");
    }
}
