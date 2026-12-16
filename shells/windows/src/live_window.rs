// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! The live transcription window. It floats above the pill, never takes the
//! keyboard, and can be dragged anywhere; it remembers where it was left.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetDC, GetDeviceCaps, GetMonitorInfoW, GetSysColor, MonitorFromPoint, ReleaseDC, COLOR_WINDOW,
    COLOR_WINDOWTEXT, LOGPIXELSX, MONITORINFO, MONITOR_DEFAULTTONEAREST, SYS_COLOR_INDEX,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetCursorPos, LoadCursorW, RegisterClassW, ShowWindow,
    SystemParametersInfoW, IDC_ARROW, MA_NOACTIVATE, SPI_GETCLIENTAREAANIMATION, SW_HIDE,
    SW_SHOWNOACTIVATE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_CAPTURECHANGED, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::live::{Live, LiveWords};
use crate::live_pane::{
    height_for, over, paint, wrap, Line, Look, BODY_BOTTOM, BODY_TOP, HEAD_TOP, LINE, MARGIN,
    MAX_LINES, PAD, RADIUS, WIDTH,
};
use crate::pill_window::{
    blit_premultiplied, blur_allowed, fit_blur, high_contrast, open_blur, personalize, wide,
};
use crate::settings;
use crate::text_layer::{Ink, TextLayer};

/// What is happening to the words on show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Listening,
    Transcribing,
    CleaningUp,
    Typed,
    ReadyToCopy,
    Copied,
}

impl Stage {
    fn label(self) -> &'static str {
        match self {
            Stage::Listening => "Listening",
            Stage::Transcribing => "Transcribing",
            Stage::CleaningUp => "Cleaning up",
            Stage::Typed => "Typed",
            Stage::ReadyToCopy => "Ready to copy",
            Stage::Copied => "Copied",
        }
    }
}

const EMPTY: &str = "Your words appear here as you speak.";
/// Seconds to fade in or out.
const FADE: f32 = 0.16;
/// The default place is this far above the taskbar: over the pill, with a gap.
const ABOVE: f32 = 24.0 + 28.0 + 14.0;

/// Where the window sits: the middle of its bottom edge, in screen pixels.
static ANCHOR: Mutex<Option<(i32, i32)>> = Mutex::new(None);
/// While dragging: the anchor's offset from the pointer.
static GRIP: Mutex<Option<(i32, i32)>> = Mutex::new(None);

pub struct LiveWindow {
    hwnd: HWND,
    blur: Option<HWND>,
    scale: f32,
    /// Animations are off in Windows.
    still: bool,
    live: Arc<Live>,
    ink: TextLayer,
    look: Look,
    stage: Stage,
    words: LiveWords,
    lines: Vec<Line>,
    visible: bool,
    leave_at: Option<Instant>,
    fade: f32,
    height: f32,
    scroll: f32,
    ticked: Instant,
    pane: Option<((usize, usize, Look), Vec<[f32; 4]>)>,
    drawn: Option<Drawn>,
}

/// Everything a frame depends on; an equal one is not painted again.
type Drawn = (Stage, LiveWords, [u32; 3], (i32, i32));

impl LiveWindow {
    pub fn open(live: Arc<Live>) -> Result<Self, String> {
        unsafe {
            let instance = GetModuleHandleW(None).map_err(|err| err.to_string())?;
            let cursor = LoadCursorW(None, IDC_ARROW).map_err(|err| err.to_string())?;
            let blur = open_blur("JotLiveGlass", instance.into(), cursor);
            let class_name = wide("JotLive");
            let class = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: instance.into(),
                hCursor: cursor,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err("live window class was not registered".to_string());
            }
            // Owned by the blur window, so it always stays above it.
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                PCWSTR(class_name.as_ptr()),
                w!("J.O.T live transcription"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                blur.unwrap_or_default(),
                None,
                instance,
                None,
            )
            .map_err(|err| err.to_string())?;
            let mut animations = BOOL(1);
            let _ = SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(&mut animations as *mut BOOL as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            );
            if let Ok(mut place) = ANCHOR.lock() {
                *place = settings::live_place();
            }
            let scale = display_scale();
            Ok(Self {
                hwnd,
                blur,
                scale,
                still: !animations.as_bool(),
                live,
                ink: TextLayer::new(
                    (
                        ((WIDTH + 2.0 * MARGIN) * scale).round() as usize,
                        ((height_for(MAX_LINES) + 2.0 * MARGIN) * scale).ceil() as usize + 1,
                    ),
                    scale,
                )
                .map_err(|err| format!("text: {err}"))?,
                look: Look {
                    dark: true,
                    blurred: false,
                    contrast: None,
                },
                stage: Stage::Listening,
                words: LiveWords::default(),
                lines: Vec::new(),
                visible: false,
                leave_at: None,
                fade: 0.0,
                height: height_for(1),
                scroll: 0.0,
                ticked: Instant::now(),
                pane: None,
                drawn: None,
            })
        }
    }

    /// A take has started.
    pub fn show(&mut self) {
        self.look = current_look(self.blur.is_some());
        self.stage = Stage::Listening;
        self.words = LiveWords::default();
        self.lines.clear();
        self.visible = true;
        self.leave_at = None;
        self.height = height_for(1);
        self.scroll = 0.0;
        self.ticked = Instant::now();
        self.tick();
    }

    pub fn stage(&mut self, stage: Stage) {
        self.stage = stage;
    }

    /// Say how the take ended, then go when the pill does.
    pub fn leave(&mut self, stage: Stage, after: Duration) {
        self.stage = stage;
        self.leave_at = Some(Instant::now() + after);
    }

    pub fn hide(&mut self) {
        self.leave_at = Some(Instant::now());
    }

    /// The take's transcript is ready, and only cleanup can still change it.
    pub fn transcript_ready(&self) -> bool {
        self.words.complete
    }

    pub fn tick(&mut self) {
        if !self.visible {
            return;
        }
        let now = Instant::now();
        let dt = now.saturating_duration_since(self.ticked).as_secs_f32();
        self.ticked = now;
        let leaving = self.leave_at.is_some_and(|at| now >= at);
        let step = if self.still { 1.0 } else { dt / FADE };
        self.fade = (self.fade + if leaving { -step } else { step }).clamp(0.0, 1.0);
        if leaving && self.fade <= 0.0 {
            self.close();
            return;
        }
        // While it goes, the last words stay; the take itself may be cleared.
        if !leaving {
            let words = self.live.words();
            if words != self.words {
                let ink = &self.ink;
                self.lines = wrap(&words.steady, &words.rest, WIDTH - 2.0 * PAD, |text| {
                    ink.width(text)
                });
                self.words = words;
            }
        }
        let count = self.lines.len().max(1);
        let follow = if self.still {
            1.0
        } else {
            1.0 - (-dt / 0.07).exp()
        };
        let ease = |from: f32, to: f32| {
            if (to - from).abs() < 0.3 {
                to
            } else {
                from + (to - from) * follow
            }
        };
        self.height = ease(self.height, height_for(count));
        self.scroll = ease(self.scroll, count.saturating_sub(MAX_LINES) as f32 * LINE);
        self.present();
    }

    fn close(&mut self) {
        self.visible = false;
        self.drawn = None;
        // Nothing said stays in memory here once it is off the screen.
        self.words = LiveWords::default();
        self.lines = Vec::new();
        self.ink.begin();
        self.ink.finish();
        self.pane = None;
        if let Ok(mut grip) = GRIP.lock() {
            *grip = None;
        }
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            if let Some(blur) = self.blur {
                let _ = ShowWindow(blur, SW_HIDE);
            }
        }
    }

    fn present(&mut self) {
        let s = self.scale;
        let (cx, bottom) = unsafe { anchor(s) };
        let key = (
            self.stage,
            self.words.clone(),
            [self.fade, self.height, self.scroll].map(f32::to_bits),
            (cx, bottom),
        );
        if self.drawn.as_ref() == Some(&key) {
            return;
        }
        let w = ((WIDTH + 2.0 * MARGIN) * s).round() as usize;
        let h = ((self.height + 2.0 * MARGIN) * s).round() as usize;
        let m = (MARGIN * s).round() as i32;
        let (x, y) = (cx - w as i32 / 2, bottom + m - h as i32);
        if self.pane.as_ref().map(|(k, _)| *k) != Some((w, h, self.look)) {
            self.pane = Some(((w, h, self.look), paint(w, h, s, self.look)));
        }
        let Some((_, pane)) = self.pane.as_ref() else {
            return;
        };
        let frame = self.frame(pane, w, h);
        unsafe {
            if let Some(blur) = self.blur {
                if self.look.blurred && self.fade >= 1.0 {
                    fit_blur(
                        blur,
                        (x + m, y + m, w as i32 - 2 * m, h as i32 - 2 * m),
                        RADIUS * s,
                        s,
                    );
                } else {
                    let _ = ShowWindow(blur, SW_HIDE);
                }
            }
            if let Err(err) = blit_premultiplied(self.hwnd, &frame, x, y, w as i32, h as i32) {
                eprintln!("live window: {err}");
            }
            if self.drawn.is_none() {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        self.drawn = Some(key);
    }

    /// The pane with its words, as premultiplied BGRA.
    fn frame(&self, pane: &[[f32; 4]], w: usize, h: usize) -> Vec<u8> {
        let s = self.scale;
        let (left, top) = (MARGIN + PAD, MARGIN + BODY_TOP);
        let body_end = MARGIN + self.height - BODY_BOTTOM + 4.0;
        self.ink.begin();
        self.ink.write(
            self.stage.label(),
            left + 14.0,
            MARGIN + HEAD_TOP,
            Ink::Head,
        );
        if self.lines.is_empty() && self.stage == Stage::Listening {
            self.ink.write(EMPTY, left, top, Ink::Rest);
        }
        for (n, line) in self.lines.iter().enumerate() {
            let y = top + n as f32 * LINE - self.scroll;
            if y > top - LINE && y < body_end {
                self.ink.write(&line.steady, left, y, Ink::Steady);
                self.ink.write(
                    &line.rest,
                    left + self.ink.width(&line.steady),
                    y,
                    Ink::Rest,
                );
            }
        }
        self.ink.finish();
        let (ink, muted) = (self.look.ink(), self.look.muted());
        let dot = if self.stage == Stage::Listening {
            self.look.accent()
        } else {
            muted
        };
        let (dx, dy) = (left + 3.5, MARGIN + HEAD_TOP + 8.5);
        let mut out = vec![0u8; w * h * 4];
        for (i, px) in out.chunks_exact_mut(4).enumerate() {
            let (col, row) = (i % w, i / w);
            let mut c = pane[i];
            let [steady, rest, head] = self.ink.at(col, row);
            if steady + rest + head > 0.0 {
                // Lines leaving at the top fade as they go under the header.
                let y = (row as f32 + 0.5) / s;
                let shown = if self.scroll > 0.0 {
                    ((y - top + 4.0) / 10.0).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                c = over(c, ink, steady * shown);
                c = over(c, muted, rest * shown);
                c = over(c, ink, head);
            }
            let (x, y) = ((col as f32 + 0.5) / s - dx, (row as f32 + 0.5) / s - dy);
            if x.abs() < 5.0 && y.abs() < 5.0 {
                c = over(
                    c,
                    dot,
                    ((3.5 - (x * x + y * y).sqrt()) * s + 0.5).clamp(0.0, 1.0),
                );
            }
            let v = c.map(|v| (v.clamp(0.0, 1.0) * self.fade * 255.0 + 0.5) as u8);
            px.copy_from_slice(&[v[2].min(v[3]), v[1].min(v[3]), v[0].min(v[3]), v[3]]);
        }
        out
    }
}

fn display_scale() -> f32 {
    unsafe {
        let screen = GetDC(None);
        let dpi = GetDeviceCaps(screen, LOGPIXELSX).max(96);
        let _ = ReleaseDC(None, screen);
        dpi as f32 / 96.0
    }
}

fn current_look(can_blur: bool) -> Look {
    let system = |index: SYS_COLOR_INDEX| {
        let c = unsafe { GetSysColor(index) };
        [c & 255, c >> 8 & 255, c >> 16 & 255].map(|v| v as f32 / 255.0)
    };
    Look {
        dark: personalize(w!("AppsUseLightTheme")) == Some(0),
        blurred: can_blur && blur_allowed(),
        contrast: high_contrast().then(|| (system(COLOR_WINDOW), system(COLOR_WINDOWTEXT))),
    }
}

/// The middle of the window's bottom edge, kept on a screen.
unsafe fn anchor(scale: f32) -> (i32, i32) {
    let saved = ANCHOR.lock().ok().and_then(|place| *place);
    let near = saved.map_or(POINT::default(), |(x, y)| POINT { x, y });
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let _ = GetMonitorInfoW(MonitorFromPoint(near, MONITOR_DEFAULTTONEAREST), &mut info);
    let work = info.rcWork;
    let px = |v: f32| (v * scale).round() as i32;
    let (x, y) = saved.unwrap_or((
        work.left + (work.right - work.left) / 2,
        work.bottom - px(ABOVE),
    ));
    let half = px(WIDTH / 2.0 + 8.0);
    let tallest = px(height_for(MAX_LINES) + 8.0);
    (
        x.min(work.right - half).max(work.left + half),
        y.min(work.bottom - px(8.0)).max(work.top + tallest),
    )
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let pointer = || {
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        (at.x, at.y)
    };
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => {
            let ((px, py), (ax, ay)) = (pointer(), anchor(display_scale()));
            if let Ok(mut grip) = GRIP.lock() {
                *grip = Some((ax - px, ay - py));
            }
            SetCapture(hwnd);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let grip = GRIP.lock().ok().and_then(|grip| *grip);
            if let (Some((dx, dy)), Ok(mut place)) = (grip, ANCHOR.lock()) {
                let (px, py) = pointer();
                *place = Some((px + dx, py + dy));
            }
            LRESULT(0)
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            let held = GRIP.lock().ok().and_then(|mut grip| grip.take());
            if held.is_some() {
                let moved = ANCHOR.lock().ok().and_then(|place| *place);
                if moved.is_some() {
                    settings::save_live_place(anchor(display_scale()));
                }
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PeekMessageW, MSG, PM_REMOVE};

    /// Plays a scripted take in the real window, for a visual check:
    /// `cargo test -p jot-windows live_demo -- --ignored`
    #[test]
    #[ignore = "opens a window for about ten seconds"]
    fn live_demo() {
        unsafe {
            use windows::Win32::UI::HiDpi::{
                SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            };
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        const SCRIPT: &str = "so I was thinking we could move the review to Friday because the Windows build \
            needs one more day um and the notes are already in the deck so nobody has to wait for me to send \
            them again and if the installer is ready by then we can show that too otherwise we keep it simple";
        let words: Vec<&str> = SCRIPT.split_whitespace().collect();
        let live = Arc::new(Live::default());
        let mut window = LiveWindow::open(live.clone()).expect("window");
        window.show();
        if let Ok(theme) = std::env::var("JOT_DEMO_THEME") {
            window.look.dark = theme != "light";
        }
        let from = Instant::now();
        let mut slowest = Duration::ZERO;
        while from.elapsed() < Duration::from_secs(10) {
            let t = from.elapsed().as_secs_f32();
            if t < 7.0 {
                let heard = (((t - 1.0) * 10.0).max(0.0) as usize).min(words.len());
                let steady = heard.saturating_sub(4);
                live.show_words(&words[..steady].join(" "), &words[steady..heard].join(" "));
            } else if t < 8.5 {
                live.complete(SCRIPT);
                window.stage(Stage::CleaningUp);
            } else if window.leave_at.is_none() {
                window.leave(Stage::Typed, Duration::from_millis(700));
            }
            let tick = Instant::now();
            window.tick();
            slowest = slowest.max(tick.elapsed());
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        println!("slowest frame {slowest:?}");
        assert!(!window.visible);
    }
}
