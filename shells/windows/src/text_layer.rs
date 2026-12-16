// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Text for a layered window. DirectWrite draws Google Sans, unhinted and
//! placed between pixels, on black; the result is read back as coverage.
//! Each kind of ink has its own colour channel, so one bitmap holds them all.

use windows::core::{w, Interface, Result, PCWSTR};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_POINT_2F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, ID2D1SolidColorBrush,
    D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_SOFTWARE, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteFactory5, IDWriteFontCollection, IDWriteTextFormat,
    IDWriteTextLayout, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_PIXEL_GEOMETRY_FLAT,
    DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, DWRITE_TEXT_METRICS, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HBITMAP, HDC,
};

const REGULAR: &[u8] = include_bytes!("../fonts/GoogleSans-Regular.ttf");
const SEMIBOLD: &[u8] = include_bytes!("../fonts/GoogleSans-SemiBold.ttf");
const BODY_SIZE: f32 = 18.0;
const HEAD_SIZE: f32 = 13.0;

#[derive(Clone, Copy)]
pub enum Ink {
    /// Words that have settled.
    Steady,
    /// Words that may still change.
    Rest,
    Head,
}

pub struct TextLayer {
    dc: HDC,
    bitmap: HBITMAP,
    bits: *const u8,
    width: usize,
    height: usize,
    scale: f32,
    target: ID2D1DCRenderTarget,
    /// Red, green and blue, in the order of [`Ink`].
    brushes: [ID2D1SolidColorBrush; 3],
    write: IDWriteFactory5,
    body: IDWriteTextFormat,
    head: IDWriteTextFormat,
}

/// Google Sans, from the copies inside this program.
unsafe fn google_sans(write: &IDWriteFactory5) -> Result<IDWriteFontCollection> {
    let loader = write.CreateInMemoryFontFileLoader()?;
    write.RegisterFontFileLoader(&loader)?;
    let builder = write.CreateFontSetBuilder()?;
    for font in [REGULAR, SEMIBOLD] {
        let file = loader.CreateInMemoryFontFileReference(
            write,
            font.as_ptr() as *const _,
            font.len() as u32,
            None,
        )?;
        builder.AddFontFile(&file)?;
    }
    write
        .CreateFontCollectionFromFontSet(&builder.CreateFontSet()?)?
        .cast()
}

impl TextLayer {
    /// `size` is in device pixels.
    pub fn new(size: (usize, usize), scale: f32) -> Result<Self> {
        let (width, height) = size;
        unsafe {
            let write: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let fonts = google_sans(&write)
                .map_err(|err| eprintln!("Google Sans: {err}; using Segoe UI"))
                .ok();
            let family: PCWSTR = if fonts.is_some() {
                w!("Google Sans")
            } else {
                w!("Segoe UI")
            };
            let format = |size: f32, weight: i32| -> Result<IDWriteTextFormat> {
                let format = write.CreateTextFormat(
                    family,
                    fonts.as_ref(),
                    DWRITE_FONT_WEIGHT(weight),
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size * scale,
                    w!("en-GB"),
                )?;
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                Ok(format)
            };
            let (body, head) = (format(BODY_SIZE, 400)?, format(HEAD_SIZE, 600)?);

            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            // Software: a small bitmap, and no graphics memory.
            let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            })?;
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            // Plain coverage: no gamma or contrast, which would differ by channel.
            let plain = write
                .cast::<IDWriteFactory>()?
                .CreateCustomRenderingParams(
                    1.0,
                    0.0,
                    0.0,
                    DWRITE_PIXEL_GEOMETRY_FLAT,
                    DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
                )?;
            target.SetTextRenderingParams(&plain);
            let brush = |r: f32, g: f32, b: f32| {
                target.CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a: 1.0 }, None)
            };
            let brushes = [
                brush(1.0, 0.0, 0.0)?,
                brush(0.0, 1.0, 0.0)?,
                brush(0.0, 0.0, 1.0)?,
            ];

            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    biHeight: -(height as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            SelectObject(dc, bitmap);
            target.BindDC(
                dc,
                &RECT {
                    left: 0,
                    top: 0,
                    right: width as i32,
                    bottom: height as i32,
                },
            )?;
            Ok(Self {
                dc,
                bitmap,
                bits: bits as *const u8,
                width,
                height,
                scale,
                target,
                brushes,
                write,
                body,
                head,
            })
        }
    }

    /// Start again with an empty layer. Follow with [`Self::finish`] before reading.
    pub fn begin(&self) {
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            }));
        }
    }

    pub fn finish(&self) {
        unsafe {
            if let Err(err) = self.target.EndDraw(None, None) {
                eprintln!("text: {err}");
            }
            let _ = GdiFlush();
        }
    }

    fn layout(&self, text: &str, format: &IDWriteTextFormat) -> Option<IDWriteTextLayout> {
        let text: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            self.write
                .CreateTextLayout(&text, format, 1.0e5, 1.0e3)
                .ok()
        }
    }

    /// The width of body text, in logical pixels.
    pub fn width(&self, text: &str) -> f32 {
        let mut size = DWRITE_TEXT_METRICS::default();
        if let Some(layout) = self.layout(text, &self.body) {
            let _ = unsafe { layout.GetMetrics(&mut size) };
        }
        size.widthIncludingTrailingWhitespace / self.scale
    }

    /// Draw one line with its top left at a place, in logical pixels.
    pub fn write(&self, text: &str, x: f32, y: f32, ink: Ink) {
        if text.is_empty() {
            return;
        }
        let format = if matches!(ink, Ink::Head) {
            &self.head
        } else {
            &self.body
        };
        let Some(layout) = self.layout(text, format) else {
            return;
        };
        let at = D2D_POINT_2F {
            x: x * self.scale,
            y: (y * self.scale).round(),
        };
        unsafe {
            self.target.DrawTextLayout(
                at,
                &layout,
                &self.brushes[ink as usize],
                D2D1_DRAW_TEXT_OPTIONS_NONE,
            )
        };
    }

    /// Coverage of each ink at a pixel: settled words, changing words, header.
    pub fn at(&self, x: usize, y: usize) -> [f32; 3] {
        if x >= self.width || y >= self.height {
            return [0.0; 3];
        }
        // SAFETY: inside the bitmap, which lives as long as `self`. Bytes are BGRA.
        let px = unsafe { std::slice::from_raw_parts(self.bits.add((y * self.width + x) * 4), 3) };
        [
            px[2] as f32 / 255.0,
            px[1] as f32 / 255.0,
            px[0] as f32 / 255.0,
        ]
    }
}

impl Drop for TextLayer {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bitmap);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_sans_loads_and_draws_smoothly() {
        unsafe {
            let write: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).unwrap();
            let fonts = google_sans(&write).unwrap();
            let family = fonts.GetFontFamily(0).unwrap();
            assert_eq!(fonts.GetFontFamilyCount(), 1);
            for weight in [400, 600] {
                let font = family
                    .GetFirstMatchingFont(
                        DWRITE_FONT_WEIGHT(weight),
                        DWRITE_FONT_STRETCH_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                    )
                    .unwrap();
                // The real weight, not a smeared copy of another one.
                assert_eq!((font.GetWeight().0, font.GetSimulations().0), (weight, 0));
            }
        }
        let layer = TextLayer::new((300, 60), 1.0).unwrap();
        assert!(layer.width("wide words") > layer.width("wide"));
        assert!(layer.width("a ") > layer.width("a"));
        layer.begin();
        layer.write("Hello", 10.0, 10.0, Ink::Steady);
        layer.write("there", 100.0, 10.0, Ink::Rest);
        layer.finish();
        let ink = |channel: usize, columns: std::ops::Range<usize>| {
            columns
                .flat_map(|x| (0..60).map(move |y| (x, y)))
                .filter(|&(x, y)| layer.at(x, y)[channel] > 0.2)
                .count()
        };
        assert!(ink(0, 10..70) > 80 && ink(1, 100..160) > 80);
        assert_eq!(
            (ink(1, 10..70), ink(0, 100..160), ink(2, 0..300)),
            (0, 0, 0)
        );
        layer.begin();
        layer.finish();
        assert_eq!(ink(0, 0..300), 0);
    }
}
