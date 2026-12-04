// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! A small topmost pill. It does not take keyboard focus, so the field
//! the user was typing in stays the paste target.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint,     CreateFontIndirectW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW,
    EndPaint, FillRect, InvalidateRect, RoundRect, SelectObject, SetBkMode, SetTextColor,
    DT_END_ELLIPSIS, DT_SINGLELINE, DT_VCENTER, LOGFONTW, PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetClientRect, GetSystemMetrics, LoadCursorW, RegisterClassW,
    SetLayeredWindowAttributes, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST,
    IDC_ARROW, LWA_ALPHA, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SW_HIDE, SW_SHOWNOACTIVATE, WM_ERASEBKGND, WM_LBUTTONUP, WM_PAINT, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::pill::level_bars;

const WIDTH: i32 = 340;
const HEIGHT: i32 = 64;

struct View {
    text: String,
    bars: u8,
    holding: bool,
}

static VIEW: Mutex<View> = Mutex::new(View {
    text: String::new(),
    bars: 0,
    holding: false,
});
static COPY_CLICKED: AtomicBool = AtomicBool::new(false);

pub struct PillWindow {
    hwnd: HWND,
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
            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                PCWSTR(class_name.as_ptr()),
                PCWSTR(wide("J.O.T").as_ptr()),
                WS_POPUP,
                (screen_w - WIDTH) / 2,
                screen_h - HEIGHT - 96,
                WIDTH,
                HEIGHT,
                None,
                None,
                instance,
                None,
            )
            .map_err(|err| err.to_string())?;
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 235, LWA_ALPHA);
            let _ = ShowWindow(hwnd, SW_HIDE);
            Ok(Self { hwnd })
        }
    }

    pub fn show_listening(&self) {
        set_view("Listening", 0, false);
        self.reveal();
    }

    pub fn set_level(&self, peak: i16) {
        if let Ok(mut view) = VIEW.lock() {
            if view.holding {
                return;
            }
            view.bars = level_bars(peak);
        }
        self.redraw();
    }

    pub fn show_holding(&self, text: &str) {
        set_view(text, 0, true);
        self.reveal();
    }

    pub fn show_heard_nothing(&self) {
        set_view("Heard nothing", 0, false);
        self.reveal();
    }

    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn copy_clicked(&self) -> bool {
        COPY_CLICKED.swap(false, Ordering::SeqCst)
    }

    fn reveal(&self) {
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            );
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
        self.redraw();
    }

    fn redraw(&self) {
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, true);
        }
    }
}

fn set_view(text: &str, bars: u8, holding: bool) {
    if let Ok(mut view) = VIEW.lock() {
        view.text = text.to_string();
        view.bars = bars;
        view.holding = holding;
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let x = (lparam.0 & 0xffff) as i16 as i32;
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let holding = VIEW.lock().map(|view| view.holding).unwrap_or(false);
            if holding && x > rect.right - 72 {
                COPY_CLICKED.store(true, Ordering::SeqCst);
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rect = RECT::default();
    let _ = GetClientRect(hwnd, &mut rect);
    let bg = CreateSolidBrush(COLORREF(0x00221c18));
    let border = CreatePen(PS_SOLID, 1, COLORREF(0x004a4038));
    let old_brush = SelectObject(hdc, bg);
    let old_pen = SelectObject(hdc, border);
    let _ = RoundRect(hdc, 1, 1, rect.right - 1, rect.bottom - 1, 32, 32);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    let _ = DeleteObject(bg);
    let _ = DeleteObject(border);

    let (text, bars, holding) = VIEW
        .lock()
        .map(|view| (view.text.clone(), view.bars, view.holding))
        .unwrap_or_else(|_| (String::new(), 0, false));
    paint_bars(hdc, bars);
    let _ = SetBkMode(hdc, TRANSPARENT);
    let _ = SetTextColor(hdc, COLORREF(0x00f4efe8));
    let mut face = [0u16; 32];
    for (index, unit) in "Segoe UI".encode_utf16().take(31).enumerate() {
        face[index] = unit;
    }
    let font = CreateFontIndirectW(&LOGFONTW {
        lfHeight: -18,
        lfFaceName: face,
        ..Default::default()
    });
    let old_font = SelectObject(hdc, font);
    let mut label = wide(&text);
    label.pop();
    let mut text_rect = RECT {
        left: 28,
        top: 0,
        right: if holding { rect.right - 76 } else { rect.right - 16 },
        bottom: rect.bottom,
    };
    if !label.is_empty() {
        let _ = DrawTextW(
            hdc,
            &mut label,
            &mut text_rect,
            DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
        );
    }
    if holding {
        let mut copy = wide("Copy");
        copy.pop();
        let mut copy_rect = RECT {
            left: rect.right - 72,
            top: 0,
            right: rect.right - 12,
            bottom: rect.bottom,
        };
        let _ = DrawTextW(hdc, &mut copy, &mut copy_rect, DT_SINGLELINE | DT_VCENTER);
    }
    SelectObject(hdc, old_font);
    let _ = DeleteObject(font);
    let _ = EndPaint(hwnd, &ps);
}

unsafe fn paint_bars(hdc: windows::Win32::Graphics::Gdi::HDC, bars: u8) {
    let brush = CreateSolidBrush(COLORREF(0x008c7a62));
    for index in 0..bars {
        let left = 12;
        let bottom = 46 - (index as i32) * 7;
        let bar = RECT {
            left,
            top: bottom - 5,
            right: left + 8,
            bottom,
        };
        let _ = FillRect(hdc, &bar, brush);
    }
    let _ = DeleteObject(brush);
}
