// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Glass dictation pill. It does not take keyboard focus, so the field
//! the user was typing in stays the paste target.
//!
//! The body is the solid glass colour. Acrylic blur needs a WinUI island;
//! this window uses the design's opaque fallback.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontIndirectW, DeleteDC, DeleteObject, DrawTextW,
    GetDC, GetDeviceCaps, ANTIALIASED_QUALITY, ReleaseDC, SelectObject, SetBkMode, SetTextColor, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, LOGFONTW, LOGPIXELSX, TRANSPARENT,
    DT_CENTER, DT_END_ELLIPSIS, DT_SINGLELINE, DT_VCENTER,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetClientRect, LoadCursorW, RegisterClassW, ShowWindow,
    SystemParametersInfoW, UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW, IDC_ARROW,     SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA, SW_HIDE, SW_SHOWNOACTIVATE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ULW_ALPHA, WM_LBUTTONUP, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::pill::{copy_box, pill_width, render, voice_level, PillPhase, CONTENT_LEFT, PAD, PILL_HEIGHT, RIBBON_COMPACT};

const DWELL_OK: Duration = Duration::from_millis(1400);
const DWELL_NOTHING: Duration = Duration::from_millis(2400);
const FADE: Duration = Duration::from_millis(150);

struct View {
    phase: PillPhase,
    text: String,
    level: f32,
    target_level: f32,
    started: Instant,
    deadline: Option<Instant>,
    last_tick: Instant,
    visible: bool,
}

static VIEW: std::sync::LazyLock<Mutex<View>> = std::sync::LazyLock::new(|| {
    let now = Instant::now();
    Mutex::new(View {
        phase: PillPhase::HeardNothing,
        text: String::new(),
        level: 0.0,
        target_level: 0.0,
        started: now,
        deadline: None,
        last_tick: now,
        visible: false,
    })
});
static COPY_CLICKED: AtomicBool = AtomicBool::new(false);
static HOLDING: AtomicBool = AtomicBool::new(false);

pub fn holding_for_copy() -> bool {
    HOLDING.load(Ordering::SeqCst)
}

pub struct PillWindow {
    hwnd: HWND,
    scale: f32,
    reduced_motion: bool,
}

impl PillWindow {
    pub fn open() -> Result<Self, String> {
        unsafe {
            let instance = GetModuleHandleW(None).map_err(|err| err.to_string())?;
            let class_name = wide("JotPill");
            let class = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                hInstance: instance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).map_err(|err| err.to_string())?,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err("pill window class was not registered".to_string());
            }
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                PCWSTR(class_name.as_ptr()),
                PCWSTR(wide("J.O.T").as_ptr()),
                WS_POPUP,
                0,
                0,
                200,
                PILL_HEIGHT,
                None,
                None,
                instance,
                None,
            )
            .map_err(|err| err.to_string())?;
            let screen = GetDC(None);
            let dpi = GetDeviceCaps(screen, LOGPIXELSX).max(96);
            let _ = ReleaseDC(None, screen);
            let mut animations: i32 = 1;
            let _ = SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(&mut animations as *mut i32 as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            );
            let _ = ShowWindow(hwnd, SW_HIDE);
            Ok(Self {
                hwnd,
                scale: dpi as f32 / 96.0,
                reduced_motion: animations == 0,
            })
        }
    }

    pub fn show_listening(&self) {
        set_view(PillPhase::Listening { words: false, long: false }, "", 0.0, None);
        self.present();
        self.reveal();
    }

    pub fn set_voice(&self, peak: i16, partial: &str) {
        if let Ok(mut view) = VIEW.lock() {
            if !matches!(view.phase, PillPhase::Listening { .. }) {
                return;
            }
            view.target_level = voice_level(peak);
            view.text = partial.to_string();
            let long = view.started.elapsed() >= Duration::from_secs(20);
            view.phase = PillPhase::Listening {
                words: !partial.trim().is_empty(),
                long,
            };
        }
        self.present();
    }

    pub fn show_transcribing(&self) {
        set_view(PillPhase::Transcribing, "Transcribing", 0.0, None);
        self.present();
        self.reveal();
    }

    pub fn show_inserted(&self, text: &str, cleanup_skipped: bool) {
        let label = if cleanup_skipped {
            "Cleanup skipped, timed out".to_string()
        } else {
            text.to_string()
        };
        set_view(
            PillPhase::Inserted { skipped: cleanup_skipped },
            &label,
            0.0,
            Some(Instant::now() + DWELL_OK),
        );
        self.present();
        self.reveal();
    }

    pub fn show_holding(&self, text: &str) {
        set_view(PillPhase::Holding, text, 0.0, None);
        self.present();
        self.reveal();
    }

    pub fn show_copied(&self) {
        set_view(PillPhase::Copied, "", 0.0, Some(Instant::now() + DWELL_OK));
        self.present();
        self.reveal();
    }

    pub fn show_heard_nothing(&self) {
        set_view(
            PillPhase::HeardNothing,
            "Heard nothing",
            0.0,
            Some(Instant::now() + DWELL_NOTHING),
        );
        self.present();
        self.reveal();
    }

    pub fn hide(&self) {
        HOLDING.store(false, Ordering::SeqCst);
        if let Ok(mut view) = VIEW.lock() {
            view.visible = false;
            view.deadline = None;
        }
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn copy_clicked(&self) -> bool {
        COPY_CLICKED.swap(false, Ordering::SeqCst)
    }

    /// Advance the ribbon, the level, and the fade. Hides the pill when its dwell ends.
    pub fn tick(&self) {
        let hide = {
            let Ok(mut view) = VIEW.lock() else {
                return;
            };
            if !view.visible {
                return;
            }
            let now = Instant::now();
            let dt = now.saturating_duration_since(view.last_tick).as_secs_f32();
            view.last_tick = now;
            let follow = 1.0 - (-dt / 0.09).exp();
            view.level += (view.target_level - view.level) * follow;
            if let PillPhase::Listening { words, .. } = view.phase {
                let long = view.started.elapsed() >= Duration::from_secs(20);
                view.phase = PillPhase::Listening { words, long };
            }
            match view.deadline {
                Some(deadline) if now >= deadline => true,
                _ => false,
            }
        };
        if hide {
            self.hide();
            return;
        }
        let moving = VIEW
            .lock()
            .map(|view| {
                matches!(view.phase, PillPhase::Listening { .. })
                    || view.deadline.is_some_and(|deadline| {
                        deadline.saturating_duration_since(Instant::now()) <= FADE
                    })
            })
            .unwrap_or(false);
        if moving {
            self.present();
        }
    }

    fn reveal(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    fn present(&self) {
        let Some(frame) = snapshot(self.reduced_motion) else {
            return;
        };
        let logical_w = pill_width(frame.phase);
        let width = (logical_w as f32 * self.scale).round().max(1.0) as i32;
        let height = (PILL_HEIGHT as f32 * self.scale).round().max(1.0) as i32;
        let mut pixels = render(
            frame.phase,
            frame.level,
            frame.time_ms,
            width,
            height,
            self.scale,
            frame.fade,
        );
        unsafe {
            paint_labels(
                &mut pixels,
                width,
                height,
                self.scale,
                frame.phase,
                &frame.text,
                &frame.clock,
            );
            if let Err(err) = blit(self.hwnd, &pixels, width, height) {
                eprintln!("pill: {err}");
            }
        }
    }
}

struct Snapshot {
    phase: PillPhase,
    text: String,
    level: f32,
    time_ms: u32,
    fade: f32,
    clock: String,
}

fn snapshot(reduced_motion: bool) -> Option<Snapshot> {
    let view = VIEW.lock().ok()?;
    if !view.visible {
        return None;
    }
    let fade = match view.deadline {
        Some(deadline) => {
            let left = deadline.saturating_duration_since(Instant::now());
            if left >= FADE {
                1.0
            } else {
                left.as_secs_f32() / FADE.as_secs_f32()
            }
        }
        None => 1.0,
    };
    let time_ms = if reduced_motion {
        0
    } else {
        view.started.elapsed().as_millis() as u32
    };
    let clock = if matches!(view.phase, PillPhase::Listening { long: true, .. }) {
        let secs = view.started.elapsed().as_secs();
        format!("{}:{:02}", secs / 60, secs % 60)
    } else {
        String::new()
    };
    Some(Snapshot {
        phase: view.phase,
        text: view.text.clone(),
        level: view.level,
        time_ms,
        fade,
        clock,
    })
}

fn set_view(phase: PillPhase, text: &str, level: f32, deadline: Option<Instant>) {
    HOLDING.store(matches!(phase, PillPhase::Holding), Ordering::SeqCst);
    if let Ok(mut view) = VIEW.lock() {
        let now = Instant::now();
        view.phase = phase;
        view.text = text.to_string();
        view.level = level;
        view.target_level = level;
        view.started = now;
        view.deadline = deadline;
        view.last_tick = now;
        view.visible = true;
    }
    COPY_CLICKED.store(false, Ordering::SeqCst);
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn paint_labels(
    pixels: &mut [u8],
    width: i32,
    height: i32,
    scale: f32,
    phase: PillPhase,
    text: &str,
    clock: &str,
) {
    let screen = GetDC(None);
    let memory = CreateCompatibleDC(screen);
    let _ = ReleaseDC(None, screen);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: 0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let bitmap = match CreateDIBSection(memory, &info, DIB_RGB_COLORS, &mut bits, None, 0) {
        Ok(bitmap) => bitmap,
        Err(_) => {
            let _ = DeleteDC(memory);
            return;
        }
    };
    if bits.is_null() {
        let _ = DeleteObject(bitmap);
        let _ = DeleteDC(memory);
        return;
    }
    std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u8, pixels.len());
    let previous = SelectObject(memory, bitmap);
    let _ = SetBkMode(memory, TRANSPARENT);

    let mut face = [0u16; 32];
    for (index, unit) in "Segoe UI".encode_utf16().take(31).enumerate() {
        face[index] = unit;
    }
    let body = CreateFontIndirectW(&LOGFONTW {
        lfHeight: (-14.0 * scale) as i32,
        lfQuality: ANTIALIASED_QUALITY,
        lfFaceName: face,
        ..Default::default()
    });
    let stamp = CreateFontIndirectW(&LOGFONTW {
        lfHeight: (-11.0 * scale) as i32,
        lfWeight: 700,
        lfQuality: ANTIALIASED_QUALITY,
        lfFaceName: face,
        ..Default::default()
    });

    let text_left = match phase {
        PillPhase::Listening { words: true, .. } => ((CONTENT_LEFT + RIBBON_COMPACT + 10.0) * scale) as i32,
        _ => (CONTENT_LEFT * scale) as i32,
    };
    let (copy_x, _, copy_w, _) = copy_box(width, height, scale);
    let copy_left = copy_x as i32;
    let right = match phase {
        PillPhase::Holding => copy_left - (8.0 * scale) as i32,
        PillPhase::Listening { long: true, .. } => width - (64.0 * scale) as i32,
        _ => width - (PAD * scale) as i32,
    };

    match phase {
        PillPhase::Inserted { skipped } => {
            let words = if skipped { 0x005AC8FF } else { 0x00EEF1F6 };
            draw_stamp(memory, stamp, "INSERTED", text_left, height, 0x00A8E07B);
            draw_body(memory, body, text, text_left + (78.0 * scale) as i32, right, height, words);
        }
        PillPhase::Holding => {
            draw_stamp(memory, stamp, "HELD", text_left, height, 0x00C3BFC9);
            draw_body(memory, body, text, text_left + (48.0 * scale) as i32, right, height, 0x00EEF1F6);
            draw_body(memory, body, "Copy", copy_left, (copy_x + copy_w) as i32, height, 0x001A1417);
        }
        PillPhase::Copied => {
            draw_stamp(memory, stamp, "COPIED", text_left, height, 0x00A8E07B);
        }
        PillPhase::Listening { .. } => {
            draw_body(memory, body, text, text_left, right, height, 0x00EEF1F6);
            if !clock.is_empty() {
                draw_body(
                    memory,
                    body,
                    clock,
                    width - (62.0 * scale) as i32,
                    width - (14.0 * scale) as i32,
                    height,
                    0x00C3BFC9,
                );
            }
        }
        PillPhase::Transcribing | PillPhase::HeardNothing => {
            draw_body(memory, body, text, text_left, right, height, 0x00C3BFC9);
        }
    }

    SelectObject(memory, previous);
    std::ptr::copy_nonoverlapping(bits as *const u8, pixels.as_mut_ptr(), pixels.len());
    restore_text_alpha(pixels);
    let _ = DeleteObject(body);
    let _ = DeleteObject(stamp);
    let _ = DeleteObject(bitmap);
    let _ = DeleteDC(memory);
}

unsafe fn draw_stamp(hdc: windows::Win32::Graphics::Gdi::HDC, font: windows::Win32::Graphics::Gdi::HFONT, label: &str, left: i32, height: i32, color: u32) {
    let previous = SelectObject(hdc, font);
    let _ = SetTextColor(hdc, COLORREF(color));
    let mut units = wide(label);
    units.pop();
    let mut rect = RECT { left, top: 0, right: left + 90, bottom: height };
    let _ = DrawTextW(hdc, &mut units, &mut rect, DT_SINGLELINE | DT_VCENTER);
    SelectObject(hdc, previous);
}

unsafe fn draw_body(hdc: windows::Win32::Graphics::Gdi::HDC, font: windows::Win32::Graphics::Gdi::HFONT, label: &str, left: i32, right: i32, height: i32, color: u32) {
    if label.is_empty() || right <= left {
        return;
    }
    let previous = SelectObject(hdc, font);
    let _ = SetTextColor(hdc, COLORREF(color));
    let mut units = wide(label);
    units.pop();
    let mut rect = RECT { left, top: 0, right, bottom: height };
    let flags = if label == "Copy" {
        DT_SINGLELINE | DT_VCENTER | DT_CENTER
    } else {
        DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS
    };
    let _ = DrawTextW(hdc, &mut units, &mut rect, flags);
    SelectObject(hdc, previous);
}

fn restore_text_alpha(pixels: &mut [u8]) {
    for pixel in pixels.chunks_mut(4) {
        if pixel[3] == 0 && (pixel[0] | pixel[1] | pixel[2]) != 0 {
            pixel[3] = 240;
        }
    }
}

fn premultiply(pixels: &mut [u8]) {
    for pixel in pixels.chunks_mut(4) {
        let alpha = pixel[3] as u16;
        for channel in 0..3 {
            pixel[channel] = ((pixel[channel] as u16 * alpha) / 255) as u8;
        }
    }
}

unsafe fn blit(hwnd: HWND, pixels: &[u8], width: i32, height: i32) -> Result<(), String> {
    let screen = GetDC(None);
    let memory = CreateCompatibleDC(screen);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: 0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let bitmap = CreateDIBSection(memory, &info, DIB_RGB_COLORS, &mut bits, None, 0)
        .map_err(|err| err.to_string())?;
    if !bits.is_null() {
        let mut straight = pixels.to_vec();
        premultiply(&mut straight);
        std::ptr::copy_nonoverlapping(straight.as_ptr(), bits as *mut u8, straight.len());
    }
    let previous = SelectObject(memory, bitmap);
    let (x, y) = place(width, height);
    let destination = POINT { x, y };
    let size = SIZE { cx: width, cy: height };
    let origin = POINT { x: 0, y: 0 };
    let blend = windows::Win32::Graphics::Gdi::BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let result = UpdateLayeredWindow(
        hwnd,
        screen,
        Some(&destination),
        Some(&size),
        memory,
        Some(&origin),
        COLORREF(0),
        Some(&blend),
        ULW_ALPHA,
    );
    SelectObject(memory, previous);
    let _ = DeleteObject(bitmap);
    let _ = DeleteDC(memory);
    let _ = ReleaseDC(None, screen);
    result.map_err(|err| err.to_string())
}

unsafe fn place(width: i32, height: i32) -> (i32, i32) {
    let mut work = RECT::default();
    let _ = SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        Some(&mut work as *mut RECT as *mut _),
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
    );
    let x = work.left + (work.right - work.left - width) / 2;
    let y = work.bottom - height - 24;
    (x, y)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONUP => {
            let x = (lparam.0 & 0xffff) as i16 as i32;
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            if HOLDING.load(Ordering::SeqCst) && x > rect.right - 100 {
                COPY_CLICKED.store(true, Ordering::SeqCst);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
