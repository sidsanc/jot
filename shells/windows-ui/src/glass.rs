// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! The window's glass, baked once into pictures.
//!
//! The Ember field is the window background. Each pane is layered translucency over it: a thin
//! tint at the rim, the full tint on the flat, a light line along the edge (brighter at the top
//! left) and a soft shadow underneath. Nothing here refracts, and nothing is drawn while the
//! window is idle: `bake` runs on a size, scale, theme or sidebar-width change.
//! The numbers match `design/wireframes/windows_app.py` (`field` and `glass`).
//!
//! On Windows 11 the same layers are baked see-through (`bake_acrylic`) and Windows draws the
//! blurred desktop underneath. The opaque version is the fallback.

use slint::{Rgb8Pixel, Rgba8Pixel, SharedPixelBuffer};

/// Design size the field's curves are drawn in; other windows stretch it.
const DW: f32 = 1120.0;
const DH: f32 = 720.0;

type V3 = [f32; 3];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub dark: bool,
    /// Logical width of the sidebar pane (212, or 56 when it shows icons only).
    pub sidebar_w: f32,
}

/// The tint of one pane: `window-glass` or `window-pane` from the tokens.
struct Pane {
    rect: [f32; 4],
    radius: f32,
    bevel: f32,
    tint: V3,
    alpha: f32,
    /// The rim shows more of the field: its tint is this fraction of the flat tint.
    rim: f32,
}

pub struct Baked {
    /// Field with both panes on it. Opaque.
    pub backdrop: SharedPixelBuffer<Rgb8Pixel>,
    /// The bare field, for the lens.
    pub field: SharedPixelBuffer<Rgb8Pixel>,
}

fn hex(s: &str) -> V3 {
    let v = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap() as f32 / 255.0;
    [v(1), v(3), v(5)]
}

fn mix(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

struct Colours {
    bed: V3,
    f1: V3,
    f2: V3,
    band: f32,
}

impl Colours {
    fn new(dark: bool) -> Self {
        // Same values as tokens_src.py `bed`, `field-1`, `field-2`.
        if dark {
            Colours { bed: hex("#121014"), f1: hex("#5C2114"), f2: hex("#9E3317"), band: 0.10 }
        } else {
            Colours { bed: hex("#F6F3F1"), f1: hex("#FFCCB5"), f2: hex("#FF996E"), band: 0.16 }
        }
    }
}

/// y of a cubic Bezier as a function of x, sampled at every design pixel column.
fn curve(points: &[[(f32, f32); 4]]) -> Vec<f32> {
    let mut out = vec![f32::NAN; DW as usize + 1];
    for seg in points {
        for k in 0..=600 {
            let t = k as f32 / 600.0;
            let u = 1.0 - t;
            let b = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let x: f32 = (0..4).map(|i| b[i] * seg[i].0).sum();
            let y: f32 = (0..4).map(|i| b[i] * seg[i].1).sum();
            let ix = x.round() as usize;
            if ix < out.len() {
                out[ix] = y;
            }
        }
    }
    // Fill the odd gap the sampling leaves.
    for i in 1..out.len() {
        if out[i].is_nan() {
            out[i] = out[i - 1];
        }
    }
    out
}

/// The five wavy strata of the field: (top edge, bottom edge) per design column.
fn bands() -> Vec<(Vec<f32>, Vec<f32>)> {
    (0..5)
        .map(|i| {
            let y = 250.0 + i as f32 * 104.0;
            let top = curve(&[
                [(0.0, y), (200.0, y - 78.0), (380.0, y + 52.0), (620.0, y - 8.0)],
                [(620.0, y - 8.0), (860.0, y - 68.0), (980.0, y - 66.0), (DW, y - 12.0)],
            ]);
            let bot = curve(&[
                [(DW, y + 20.0), (960.0, y - 34.0), (840.0, y - 4.0), (620.0, y + 22.0)],
                [(620.0, y + 22.0), (400.0, y + 48.0), (200.0, y - 46.0), (0.0, y + 34.0)],
            ]);
            (top, bot)
        })
        .collect()
}

fn field_rows(buf: &mut [Rgb8Pixel], w: usize, h: usize, first_row: usize, dark: bool, bands: &[(Vec<f32>, Vec<f32>)]) {
    let c = Colours::new(dark);
    let sy = DH / h as f32;
    for (j, row) in buf.chunks_mut(w).enumerate() {
        let py = first_row + j;
        let v = (py as f32 + 0.5) / h as f32;
        for (i, px) in row.iter_mut().enumerate() {
            let u = (i as f32 + 0.5) / w as f32;
            // Linear wash of field-1, running from the top right to the bottom left.
            let t = ((u - 0.6) * -0.2 + v) / 1.04;
            let a = 0.9 * clamp01((t - 0.25) / 0.75);
            let mut col = mix(c.bed, c.f1, a);
            let dx = ((u * DW) as usize).min(DW as usize);
            let dy = v * DH;
            for (n, (top, bot)) in bands.iter().enumerate() {
                let cov = clamp01((dy - top[dx]) / sy + 0.5) * clamp01((bot[dx] - dy) / sy + 0.5);
                if cov > 0.0 {
                    col = mix(col, c.f2, cov * (c.band + n as f32 * 0.045));
                }
            }
            // Radial glow of field-2 at the lower left.
            let r = (((u - 0.12) / 0.62).powi(2) + ((v - 0.94) / 0.62).powi(2)).sqrt();
            col = mix(col, c.f2, 0.95 * clamp01(1.0 - r));
            *px = Rgb8Pixel::new((col[0] * 255.0 + 0.5) as u8, (col[1] * 255.0 + 0.5) as u8, (col[2] * 255.0 + 0.5) as u8);
        }
    }
}

fn field_image(w: usize, h: usize, dark: bool) -> SharedPixelBuffer<Rgb8Pixel> {
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w as u32, h as u32);
    let bands = bands();
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 6);
    let per = h.div_ceil(threads);
    std::thread::scope(|s| {
        for (k, chunk) in buf.make_mut_slice().chunks_mut(per * w).enumerate() {
            let bands = &bands;
            s.spawn(move || field_rows(chunk, w, h, k * per, dark, bands));
        }
    });
    buf
}

/// Signed distance to a rounded rectangle (negative inside).
fn sdf(x: f32, y: f32, r: [f32; 4], rad: f32) -> f32 {
    let (hx, hy) = (r[2] / 2.0, r[3] / 2.0);
    let dx = (x - r[0] - hx).abs() - hx + rad;
    let dy = (y - r[1] - hy).abs() - hy + rad;
    (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - rad
}

/// Alpha of the light line at a point of a pane's edge: strongest at the top left.
fn edge_alpha(dark: bool, rect: [f32; 4], x: f32, y: f32) -> f32 {
    let (u, v) = (clamp01((x - rect[0]) / rect[2]), clamp01((y - rect[1]) / rect[3]));
    let t = (u * 0.7 + v) / 1.49;
    let (a0, a1, a2) = if dark { (0.42, 0.08, 0.22) } else { (1.0, 0.45, 0.85) };
    if t < 0.45 {
        a0 + (a1 - a0) * t / 0.45
    } else {
        a1 + (a2 - a1) * (t - 0.45) / 0.55
    }
}

/// How far a point is inside the 1.5 px edge line, anti-aliased on the pixel grid.
fn edge_cover(d: f32, scale: f32) -> f32 {
    clamp01((0.75 - (d + 0.75).abs()) * scale + 0.5)
}

fn shadow_colour(dark: bool) -> (V3, f32) {
    if dark {
        ([0.0, 0.0, 0.0], 0.34)
    } else {
        (hex("#5A1E0A"), 0.10)
    }
}

/// Soft version of the pane's drop shadow: the pane's outline moved 3 px down, blurred.
fn shadow_cover(x: f32, y: f32, rect: [f32; 4], radius: f32) -> f32 {
    let d = sdf(x, y, [rect[0] - 1.0, rect[1] + 3.0, rect[2] + 2.0, rect[3] + 2.0], radius + 1.0);
    1.0 / (1.0 + (d / 3.0).exp())
}

fn paint(buf: &mut [Rgb8Pixel], field: &[Rgb8Pixel], w: usize, h: usize, scale: f32, dark: bool, p: &Pane) {
    let (sc, sa) = shadow_colour(dark);
    let margin = 24.0;
    let x0 = (((p.rect[0] - margin) * scale).max(0.0)) as usize;
    let x1 = ((((p.rect[0] + p.rect[2] + margin) * scale).ceil()) as usize).min(w);
    let y0 = (((p.rect[1] - margin) * scale).max(0.0)) as usize;
    let y1 = ((((p.rect[1] + p.rect[3] + margin) * scale).ceil()) as usize).min(h);
    let inner = [p.rect[0] + p.bevel, p.rect[1] + p.bevel, p.rect[2] - 2.0 * p.bevel, p.rect[3] - 2.0 * p.bevel];
    let inner_r = (p.radius - p.bevel).max(12.0);
    let read = |q: Rgb8Pixel| [q.r as f32 / 255.0, q.g as f32 / 255.0, q.b as f32 / 255.0];
    for py in y0..y1 {
        let y = (py as f32 + 0.5) / scale;
        for px in x0..x1 {
            let x = (px as f32 + 0.5) / scale;
            let d = sdf(x, y, p.rect, p.radius);
            let under = read(buf[py * w + px]);
            let col = if d > 0.5 / scale {
                if d > margin {
                    continue;
                }
                mix(under, sc, sa * shadow_cover(x, y, p.rect, p.radius))
            } else {
                let cover = clamp01(0.5 - d * scale);
                let in_flat = clamp01(0.5 - sdf(x, y, inner, inner_r) * scale);
                let a = p.alpha * (p.rim + (1.0 - p.rim) * in_flat);
                let mut c = mix(read(field[py * w + px]), p.tint, a);
                c = mix(c, [1.0; 3], edge_alpha(dark, p.rect, x, y) * edge_cover(d, scale));
                mix(under, c, cover)
            };
            buf[py * w + px] = Rgb8Pixel::new((col[0] * 255.0 + 0.5) as u8, (col[1] * 255.0 + 0.5) as u8, (col[2] * 255.0 + 0.5) as u8);
        }
    }
}

/// Bake the field and both panes for a window of `w` x `h` physical pixels.
pub fn bake(w: u32, h: u32, scale: f32, look: Look) -> Baked {
    let (wi, hi) = (w as usize, h as usize);
    let field = field_image(wi, hi, look.dark);
    let mut backdrop = field.clone();
    let (lw, lh) = (w as f32 / scale, h as f32 / scale);
    let tint = if look.dark { hex("#18131A") } else { [1.0; 3] };
    let (a_side, a_pane) = (0.70, 0.90);
    let side = Pane { rect: [12.0, 44.0, look.sidebar_w, lh - 56.0], radius: 22.0, bevel: 14.0, tint, alpha: a_side, rim: 0.72 };
    let px = 12.0 + look.sidebar_w + 12.0;
    let pane = Pane { rect: [px, 44.0, lw - px - 12.0, lh - 56.0], radius: 22.0, bevel: 10.0, tint, alpha: a_pane, rim: 0.94 };
    let src = field.as_slice();
    for p in [&side, &pane] {
        paint(backdrop.make_mut_slice(), src, wi, hi, scale, look.dark, p);
    }
    Baked { backdrop, field }
}

/// Opacity of a pane `y` px below its top: nearly clear at the top, dense where people read.
fn pane_alpha(y: f32) -> f32 {
    let t = clamp01(y / PANE_FADE);
    PANE_TOP + (PANE_BODY - PANE_TOP) * t * t * (3.0 - 2.0 * t)
}
const PANE_TOP: f32 = 0.32;
const PANE_BODY: f32 = 0.84;
const PANE_FADE: f32 = 72.0;

/// The see-through backdrop for Windows Acrylic: a warm glow between the panes, then each pane as
/// a vertical fade, its edge light and its shadow. Premultiplied.
pub fn bake_acrylic(w: u32, h: u32, scale: f32, look: Look) -> SharedPixelBuffer<Rgba8Pixel> {
    let (wi, hi) = (w as usize, h as usize);
    let field = field_image(wi, hi, look.dark);
    let field = field.as_slice();
    let (lw, lh) = (w as f32 / scale, h as f32 / scale);
    let tint = if look.dark { hex("#18131A") } else { [1.0; 3] };
    let left = 24.0 + look.sidebar_w;
    let panes = [[12.0, 44.0, look.sidebar_w, lh - 56.0], [left, 44.0, lw - left - 12.0, lh - 56.0]];
    let (sc, sa) = shadow_colour(look.dark);
    // `c` at opacity `a` over a premultiplied colour.
    let over = |u: [f32; 4], c: V3, a: f32| {
        let k = 1.0 - a;
        [c[0] * a + u[0] * k, c[1] * a + u[1] * k, c[2] * a + u[2] * k, a + u[3] * k]
    };
    let row = |py: usize, out: &mut [Rgba8Pixel]| {
        let y = (py as f32 + 0.5) / scale;
        let ground = 0.30 + 0.25 * y / lh;
        for (px, o) in out.iter_mut().enumerate() {
            let x = (px as f32 + 0.5) / scale;
            let f = field[py * wi + px];
            let warm = [f.r as f32 / 255.0, f.g as f32 / 255.0, f.b as f32 / 255.0];
            let mut c = over([0.0; 4], warm, ground);
            for (rect, d) in panes.iter().map(|r| (*r, sdf(x, y, *r, 22.0))) {
                let cover = clamp01(0.5 - d * scale);
                if cover < 1.0 && d < 24.0 {
                    c = over(c, sc, sa * shadow_cover(x, y, rect, 22.0));
                }
                if cover > 0.0 {
                    // The pane replaces the ground, so its opacity is exactly `pane_alpha`.
                    let p = over([0.0; 4], mix(tint, warm, 0.22), pane_alpha(y - rect[1]));
                    let p = over(p, [1.0; 3], edge_alpha(look.dark, rect, x, y) * edge_cover(d, scale));
                    c = std::array::from_fn(|i| c[i] + (p[i] - c[i]) * cover);
                }
            }
            let [r, g, b, a] = c.map(|v| (clamp01(v) * 255.0 + 0.5) as u8);
            *o = Rgba8Pixel::new(r.min(a), g.min(a), b.min(a), a);
        }
    };
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 6);
    let per = hi.div_ceil(threads);
    std::thread::scope(|s| {
        for (k, chunk) in buf.make_mut_slice().chunks_mut(per * wi).enumerate() {
            let row = &row;
            s.spawn(move || {
                for (j, out) in chunk.chunks_mut(wi).enumerate() {
                    row(k * per + j, out);
                }
            });
        }
    });
    buf
}

/// The two pictures the sliding lens needs besides the field it is cut from: its shadow and its
/// light edge. Both are the same wherever the lens is, so they are baked once.
pub struct LensSprites {
    pub shadow: SharedPixelBuffer<Rgba8Pixel>,
    pub edge: SharedPixelBuffer<Rgba8Pixel>,
    /// Logical margin around the lens in `shadow`.
    pub margin: f32,
}

pub fn lens_sprites(scale: f32, dark: bool, width: f32) -> LensSprites {
    let (margin, height) = (12.0f32, 40.0f32);
    let radius = height / 2.0;
    let rect = [margin, margin, width, height];
    let (pw, ph) = (((width + 2.0 * margin) * scale).ceil() as u32, ((height + 2.0 * margin) * scale).ceil() as u32);
    let mut shadow = SharedPixelBuffer::<Rgba8Pixel>::new(pw, ph);
    let mut edge = SharedPixelBuffer::<Rgba8Pixel>::new(pw, ph);
    let (sc, sa) = shadow_colour(dark);
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    for py in 0..ph as usize {
        for px in 0..pw as usize {
            let (x, y) = ((px as f32 + 0.5) / scale, (py as f32 + 0.5) / scale);
            let d = sdf(x, y, rect, radius);
            let s = if d > 0.0 { sa * shadow_cover(x, y, rect, radius) } else { 0.0 };
            shadow.make_mut_slice()[py * pw as usize + px] = Rgba8Pixel::new(b(sc[0]), b(sc[1]), b(sc[2]), b(s));
            let e = edge_alpha(dark, rect, x, y) * edge_cover(d, scale);
            edge.make_mut_slice()[py * pw as usize + px] = Rgba8Pixel::new(255, 255, 255, b(e));
        }
    }
    LensSprites { shadow, edge, margin }
}

/// The J.O.T mark as a small picture, for the tray icon (strokes at 4x supersampling).
pub fn mark_icon(size: u32, rgb: [u8; 3]) -> SharedPixelBuffer<Rgba8Pixel> {
    // Segments of the mark on its 32 grid, with the 3.6 stroke width; the arcs are flattened.
    let mut segs: Vec<[f32; 4]> = Vec::new();
    let ring = |cx: f32, cy: f32, r: f32, a0: f32, a1: f32, segs: &mut Vec<[f32; 4]>| {
        let n = 24;
        for i in 0..n {
            let (t0, t1) = (a0 + (a1 - a0) * i as f32 / n as f32, a0 + (a1 - a0) * (i + 1) as f32 / n as f32);
            segs.push([cx + r * t0.cos(), cy + r * t0.sin(), cx + r * t1.cos(), cy + r * t1.sin()]);
        }
    };
    ring(15.4, 11.0, 5.6, 0.0, std::f32::consts::TAU, &mut segs);
    segs.push([26.0, 3.6, 26.0, 13.0]);
    // The J's bowl: from (26, 13) round to (7.77, 16.21), centre (16.6, 13), radius 9.4.
    ring(16.6, 13.0, 9.4, 0.0, std::f32::consts::PI * 0.905, &mut segs);
    segs.push([16.6, 22.4, 16.6, 28.4]);
    segs.push([11.0, 28.4, 22.2, 28.4]);
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
    let k = 32.0 / size as f32;
    for py in 0..size as usize {
        for px in 0..size as usize {
            let mut hit = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let (x, y) = ((px as f32 + (sx as f32 + 0.5) / 4.0) * k, (py as f32 + (sy as f32 + 0.5) / 4.0) * k);
                    let near = segs.iter().any(|s| {
                        let (vx, vy) = (s[2] - s[0], s[3] - s[1]);
                        let t = (((x - s[0]) * vx + (y - s[1]) * vy) / (vx * vx + vy * vy).max(1e-6)).clamp(0.0, 1.0);
                        ((x - s[0] - t * vx).powi(2) + (y - s[1] - t * vy).powi(2)).sqrt() <= 1.8
                    });
                    hit += near as u32;
                }
            }
            buf.make_mut_slice()[py * size as usize + px] = Rgba8Pixel::new(rgb[0], rgb[1], rgb[2], (hit * 255 / 16) as u8);
        }
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(b: &SharedPixelBuffer<Rgb8Pixel>, x: usize, y: usize) -> [u8; 3] {
        let p = b.as_slice()[y * b.width() as usize + x];
        [p.r, p.g, p.b]
    }

    #[test]
    fn bake_makes_opaque_images_of_the_requested_size() {
        let b = bake(560, 360, 0.5, Look { dark: false, sidebar_w: 212.0 });
        assert_eq!((b.backdrop.width(), b.backdrop.height()), (560, 360));
        assert_eq!((b.field.width(), b.field.height()), (560, 360));
    }

    #[test]
    fn field_goes_from_bed_at_the_top_to_ember_at_the_lower_left() {
        let f = field_image(280, 180, false);
        let top = at(&f, 200, 2);
        let low = at(&f, 20, 170);
        assert!(top[0] > 235 && top[1] > 230, "top is near the porcelain bed: {top:?}");
        assert!(low[0] > 240 && low[1] < 190 && low[2] < 150, "lower left is ember: {low:?}");
    }

    #[test]
    fn dark_field_stays_dark() {
        let f = field_image(280, 180, true);
        assert!(at(&f, 200, 2).iter().all(|c| *c < 40));
    }

    #[test]
    fn panes_lighten_the_light_field_and_leave_the_gap_alone() {
        let b = bake(1120, 720, 1.0, Look { dark: false, sidebar_w: 212.0 });
        let (f, d) = (at(&b.field, 600, 600), at(&b.backdrop, 600, 600));
        assert!(d[2] > f[2], "content pane tints toward white: {f:?} -> {d:?}");
        let (gf, gd) = (at(&b.field, 230, 300), at(&b.backdrop, 230, 300));
        assert!((0..3).all(|i| gd[i] <= gf[i]), "the gap between the panes only gets shade: {gf:?} -> {gd:?}");
    }

    #[test]
    fn acrylic_is_clear_at_the_top_and_dense_behind_text() {
        for dark in [false, true] {
            let b = bake_acrylic(1120, 720, 1.0, Look { dark, sidebar_w: 212.0 });
            let alpha = |x: usize, y: usize| b.as_slice()[y * 1120 + x].a as f32 / 255.0;
            assert!((0.28..0.37).contains(&alpha(600, 50)), "top: {}", alpha(600, 50));
            assert!((0.82..0.86).contains(&alpha(600, 400)), "body: {}", alpha(600, 400));
            assert!(b.as_slice().iter().all(|p| p.r <= p.a && p.g <= p.a && p.b <= p.a), "premultiplied");
        }
    }

    #[test]
    fn lens_sprites_have_the_expected_size() {
        let s = lens_sprites(2.0, false, 192.0);
        assert_eq!(s.shadow.width(), ((192.0 + 24.0) * 2.0) as u32);
        assert_eq!(s.edge.height(), ((40.0 + 24.0) * 2.0) as u32);
    }

    #[test]
    fn tray_icon_has_ink_in_the_middle() {
        let m = mark_icon(32, [0, 0, 0]);
        assert!(m.as_slice().iter().any(|p| p.a == 255));
        assert_eq!(m.as_slice()[0].a, 0, "corner is empty");
    }
}
