// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Glass dictation pill. It does not take keyboard focus, so the field
//! the user was typing in stays the paste target.
//!
//! The pill is two windows. Underneath, a popup shows the compositor's
//! host backdrop brush (the blurred desktop that system acrylic is made
//! of), clipped to an exact capsule. On top, a
//! per-pixel-alpha layered window carries everything we paint: the tint,
//! rim, shadow, ribbon and glyphs. A layered window cannot blur what is
//! behind it on its own, which is why the blur lives in its own window.
//! When blur is unavailable (transparency effects off, high contrast, the
//! call is refused) only the top window shows, painted as `glass-solid`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows::core::{s, w, Interface, PCWSTR};
use windows::Foundation::Numerics::Vector2;
use windows::System::DispatcherQueueController;
use windows::Win32::Foundation::{
    BOOL, COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_HOSTBACKDROPBRUSH,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetDeviceCaps, ReleaseDC,
    SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS,
    LOGPIXELSX,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::{
    CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_NONE, DQTAT_COM_STA,
    DQTYPE_THREAD_CURRENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetClientRect, GetWindowLongPtrW, LoadCursorW, RegisterClassW,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, SystemParametersInfoW, UpdateLayeredWindow,
    CS_HREDRAW, CS_VREDRAW, GWL_EXSTYLE, IDC_ARROW, MA_NOACTIVATE, SPI_GETCLIENTAREAANIMATION,
    SPI_GETHIGHCONTRAST, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, ULW_ALPHA, WM_LBUTTONUP, WM_MOUSEACTIVATE, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionRoundedRectangleGeometry, Compositor, SpriteVisual};

use crate::pill::{
    capsule_rect, copy_box, frame_size, halo, render_glass, voice_level, Glass, PillPhase, STILL_MS,
};

/// The finishing glow, including its fade.
const DWELL_OK: Duration = Duration::from_millis(850);
/// A skipped cleanup glows amber, and stays long enough to notice.
const DWELL_SKIPPED: Duration = Duration::from_millis(1400);
const DWELL_NOTHING: Duration = Duration::from_millis(2400);
const FADE: Duration = Duration::from_millis(150);
/// The finishing glow dies away more slowly than a plain exit.
const GLOW_FADE: Duration = Duration::from_millis(380);
/// The capsule sits this far above the taskbar, in logical pixels.
const LIFT: f32 = 24.0;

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
/// The display scale, for hit-testing the held pill in the window procedure.
static SCALE_BITS: AtomicU32 = AtomicU32::new(0x3F80_0000);

pub fn holding_for_copy() -> bool {
    HOLDING.load(Ordering::SeqCst)
}

pub struct PillWindow {
    hwnd: HWND,
    /// The blur window under the glass, when the compositor accepted it.
    backdrop: Option<HWND>,
    scale: f32,
    reduced_motion: bool,
}

impl PillWindow {
    pub fn open() -> Result<Self, String> {
        unsafe {
            let instance = GetModuleHandleW(None).map_err(|err| err.to_string())?;
            let cursor = LoadCursorW(None, IDC_ARROW).map_err(|err| err.to_string())?;
            let screen = GetDC(None);
            let dpi = GetDeviceCaps(screen, LOGPIXELSX).max(96);
            let _ = ReleaseDC(None, screen);
            let scale = dpi as f32 / 96.0;
            SCALE_BITS.store(scale.to_bits(), Ordering::SeqCst);

            let backdrop = open_blur("JotPillGlass", instance.into(), cursor);

            let class_name = wide("JotPill");
            let class = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                hInstance: instance.into(),
                hCursor: cursor,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err("pill window class was not registered".to_string());
            }
            // Owned by the blur window, so it always stays above it.
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT,
                PCWSTR(class_name.as_ptr()),
                PCWSTR(wide("J.O.T").as_ptr()),
                WS_POPUP,
                0,
                0,
                168,
                32,
                backdrop.unwrap_or_default(),
                None,
                instance,
                None,
            )
            .map_err(|err| err.to_string())?;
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
                backdrop,
                scale,
                reduced_motion: animations == 0,
            })
        }
    }

    pub fn show_listening(&self) {
        set_view(
            PillPhase::Listening {
                words: false,
                long: false,
            },
            "",
            0.0,
            None,
        );
        self.present();
        self.reveal();
    }

    pub fn set_level(&self, peak: i16) {
        if let Ok(mut view) = VIEW.lock() {
            if matches!(view.phase, PillPhase::Listening { .. }) {
                view.target_level = voice_level(peak);
            }
        }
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
            PillPhase::Inserted {
                skipped: cleanup_skipped,
            },
            &label,
            0.0,
            Some(
                Instant::now()
                    + if cleanup_skipped {
                        DWELL_SKIPPED
                    } else {
                        DWELL_OK
                    },
            ),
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
            if let Some(backdrop) = self.backdrop {
                let _ = ShowWindow(backdrop, SW_HIDE);
            }
        }
    }

    /// How long until the pill leaves by itself.
    pub fn leaves_in(&self) -> Duration {
        let deadline = VIEW.lock().ok().and_then(|view| view.deadline);
        deadline.map_or(Duration::ZERO, |at| {
            at.saturating_duration_since(Instant::now())
        })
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
                !matches!(view.phase, PillPhase::Holding | PillPhase::HeardNothing)
                    // Each state's glyph eases in over its first moments.
                    || view.started.elapsed() <= Duration::from_millis(320)
                    || view.deadline.is_some_and(|deadline| {
                        deadline.saturating_duration_since(Instant::now()) <= fade_of(view.phase)
                    })
            })
            .unwrap_or(false);
        if moving {
            self.present();
        }
    }

    fn reveal(&self) {
        unsafe {
            if let Some(backdrop) = self.backdrop {
                if blur_allowed() {
                    let _ = ShowWindow(backdrop, SW_SHOWNOACTIVATE);
                } else {
                    let _ = ShowWindow(backdrop, SW_HIDE);
                }
            }
            // Only a held pill takes clicks (the whole capsule copies). Every other
            // state lets clicks fall through to whatever is underneath.
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let clear = ex & !(WS_EX_TRANSPARENT.0 as isize);
            let wanted = if HOLDING.load(Ordering::SeqCst) {
                clear
            } else {
                clear | WS_EX_TRANSPARENT.0 as isize
            };
            if wanted != ex {
                SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, wanted);
            }
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    fn present(&self) {
        let Some(frame) = snapshot(self.reduced_motion) else {
            return;
        };
        let (width, height) = frame_size(frame.phase, self.scale);
        let (x, y) = unsafe { place(width, height, self.scale) };
        // The blur is on while the pill is fully up; it steps aside for the
        // fade, which the painted tint carries on its own.
        let blurred = self.backdrop.is_some() && blur_allowed();
        let glass = if blurred {
            Glass::Acrylic
        } else {
            Glass::Solid
        };
        let pixels = draw_frame(
            frame.phase,
            frame.level,
            frame.time_ms,
            width,
            height,
            self.scale,
            frame.fade,
            glass,
            &frame.text,
            &frame.clock,
        );
        unsafe {
            if let Some(backdrop) = self.backdrop {
                if blurred && frame.fade >= 1.0 {
                    let (cx, cy, cw, ch) = capsule_rect(width, height, self.scale);
                    let rect = (
                        x + cx.round() as i32,
                        y + cy.round() as i32,
                        cw.round() as i32,
                        ch.round() as i32,
                    );
                    fit_blur(backdrop, rect, ch / 2.0, self.scale);
                } else {
                    let _ = ShowWindow(backdrop, SW_HIDE);
                }
            }
            if let Err(err) = blit(self.hwnd, &pixels, x, y, width, height) {
                eprintln!("pill: {err}");
            }
        }
    }
}

/// One whole frame as straight-alpha BGRA. `width` and
/// `height` come from [`frame_size`].
#[allow(clippy::too_many_arguments)]
pub fn draw_frame(
    phase: PillPhase,
    level: f32,
    time_ms: u32,
    width: i32,
    height: i32,
    scale: f32,
    fade: f32,
    glass: Glass,
    text: &str,
    clock: &str,
) -> Vec<u8> {
    // The pill carries no words: state is told by motion and one glyph.
    let _ = (text, clock);
    render_glass(phase, level, time_ms, width, height, scale, fade, glass)
}

struct Snapshot {
    phase: PillPhase,
    text: String,
    level: f32,
    time_ms: u32,
    fade: f32,
    clock: String,
}

fn fade_of(phase: PillPhase) -> Duration {
    match phase {
        PillPhase::Inserted { .. } | PillPhase::Copied => GLOW_FADE,
        _ => FADE,
    }
}

fn snapshot(reduced_motion: bool) -> Option<Snapshot> {
    let view = VIEW.lock().ok()?;
    if !view.visible {
        return None;
    }
    let fade = match view.deadline {
        Some(deadline) => {
            let left = deadline.saturating_duration_since(Instant::now());
            let fade = fade_of(view.phase);
            if left >= fade {
                1.0
            } else {
                left.as_secs_f32() / fade.as_secs_f32()
            }
        }
        None => 1.0,
    };
    let time_ms = if reduced_motion {
        STILL_MS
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
        // Reduced motion: one still frame at a fixed level.
        level: if reduced_motion { 0.5 } else { view.level },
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

pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

// ---- The blur window -------------------------------------------------------

#[repr(C)]
struct HighContrast {
    size: u32,
    flags: u32,
    scheme: *mut u16,
}

#[repr(C)]
struct OsVersion {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    service_pack: [u16; 128],
}

/// Windows' build number, from ntdll (GetVersionEx lies without a manifest).
pub(crate) unsafe fn windows_build() -> u32 {
    let Ok(ntdll) = GetModuleHandleW(w!("ntdll.dll")) else {
        return 0;
    };
    let Some(proc) = GetProcAddress(ntdll, s!("RtlGetVersion")) else {
        return 0;
    };
    let rtl_get_version: unsafe extern "system" fn(*mut OsVersion) -> i32 =
        std::mem::transmute(proc);
    let mut info = OsVersion {
        size: std::mem::size_of::<OsVersion>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        service_pack: [0; 128],
    };
    if rtl_get_version(&mut info) == 0 {
        info.build
    } else {
        0
    }
}

/// Blur only when the user wants transparency and is not in high contrast.
/// Read on every reveal, so flipping the setting applies to the next take.
pub(crate) fn blur_allowed() -> bool {
    // A missing value means the default, which is on.
    !high_contrast() && personalize(w!("EnableTransparency")) != Some(0)
}

pub(crate) fn high_contrast() -> bool {
    unsafe {
        let mut contrast = HighContrast {
            size: std::mem::size_of::<HighContrast>() as u32,
            flags: 0,
            scheme: std::ptr::null_mut(),
        };
        let ok = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.size,
            Some(&mut contrast as *mut HighContrast as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        const HCF_HIGHCONTRASTON: u32 = 1;
        ok.is_ok() && contrast.flags & HCF_HIGHCONTRASTON != 0
    }
}

/// A number from the user's Windows colour settings.
pub(crate) fn personalize(name: PCWSTR) -> Option<u32> {
    unsafe {
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let read = RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            name,
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        );
        read.is_ok().then_some(value)
    }
}

/// The composition objects behind the blur window. They live on the UI
/// thread for as long as the window does.
struct Backdrop {
    hwnd: HWND,
    _target: DesktopWindowTarget,
    visual: SpriteVisual,
    shape: CompositionRoundedRectangleGeometry,
    /// Where it sits now, so it is only moved on a change.
    rect: Option<(i32, i32, i32, i32)>,
}

thread_local! {
    static BACKDROPS: std::cell::RefCell<Vec<Backdrop>> = const { std::cell::RefCell::new(Vec::new()) };
    /// One per thread, shared by every blur window.
    static QUEUE: std::cell::RefCell<Option<DispatcherQueueController>> = const { std::cell::RefCell::new(None) };
}

/// Create the popup that blurs the desktop under the glass. The blur is the
/// compositor's host backdrop brush, clipped to an exact anti-aliased
/// shape, so nothing square shows past the glass. Returns None when the
/// compositor is unavailable, and the caller falls back to solid glass.
pub(crate) unsafe fn open_blur(
    class: &str,
    instance: windows::Win32::Foundation::HINSTANCE,
    cursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR,
) -> Option<HWND> {
    // The host backdrop brush arrived in Windows 10 1903 (build 18362).
    if windows_build() < 18362 {
        return None;
    }
    let class_name = wide(class);
    let class = WNDCLASSW {
        lpfnWndProc: Some(backdrop_proc),
        hInstance: instance,
        hCursor: cursor,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        ..Default::default()
    };
    if RegisterClassW(&class) == 0 {
        return None;
    }
    // No redirection bitmap: the window shows only its composition visuals,
    // so everything outside the clip is clear.
    let hwnd = CreateWindowExW(
        WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | WS_EX_TRANSPARENT
            | WS_EX_NOREDIRECTIONBITMAP,
        PCWSTR(class_name.as_ptr()),
        PCWSTR(wide("J.O.T glass").as_ptr()),
        WS_POPUP,
        0,
        0,
        168,
        32,
        None,
        None,
        instance,
        None,
    )
    .ok()?;
    let destroy = |why: &str| {
        eprintln!("no blur ({why}); using solid glass");
        let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
        None
    };
    let on: BOOL = true.into();
    if DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_HOSTBACKDROPBRUSH,
        &on as *const BOOL as *const _,
        std::mem::size_of::<BOOL>() as u32,
    )
    .is_err()
    {
        return destroy("host backdrop refused");
    }
    let corner = DWMWCP_DONOTROUND;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corner as *const _ as *const _,
        std::mem::size_of_val(&corner) as u32,
    );
    let no_border: u32 = 0xFFFF_FFFE;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_BORDER_COLOR,
        &no_border as *const u32 as *const _,
        std::mem::size_of::<u32>() as u32,
    );

    let built = (|| -> windows::core::Result<Backdrop> {
        let mut options = DispatcherQueueOptions {
            dwSize: std::mem::size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        };
        if QUEUE.with(|queue| queue.borrow().is_none()) {
            let queue = match CreateDispatcherQueueController(options) {
                Ok(queue) => queue,
                // The thread already has COM in another apartment; use it as is.
                Err(_) => {
                    options.apartmentType = DQTAT_COM_NONE;
                    CreateDispatcherQueueController(options)?
                }
            };
            QUEUE.with(|cell| *cell.borrow_mut() = Some(queue));
        }
        let compositor = Compositor::new()?;
        let interop: ICompositorDesktopInterop = compositor.cast()?;
        let target = interop.CreateDesktopWindowTarget(hwnd, false)?;
        let visual = compositor.CreateSpriteVisual()?;
        visual.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
        let shape = compositor.CreateRoundedRectangleGeometry()?;
        visual.SetClip(&compositor.CreateGeometricClipWithGeometry(&shape)?)?;
        target.SetRoot(&visual)?;
        Ok(Backdrop {
            hwnd,
            _target: target,
            visual,
            shape,
            rect: None,
        })
    })();
    match built {
        Ok(backdrop) => BACKDROPS.with(|all| all.borrow_mut().push(backdrop)),
        Err(err) => return destroy(&err.message()),
    }
    let _ = ShowWindow(hwnd, SW_HIDE);
    Some(hwnd)
}

/// Put the blur exactly under the glass: `rect` is left, top, width, height in
/// screen pixels. The clip is anti-aliased and sits half a pixel inside the
/// painted rim, which hides its edge.
pub(crate) unsafe fn fit_blur(hwnd: HWND, rect: (i32, i32, i32, i32), radius: f32, scale: f32) {
    BACKDROPS.with(|all| {
        let mut all = all.borrow_mut();
        let Some(glass) = all.iter_mut().find(|glass| glass.hwnd == hwnd) else {
            return;
        };
        if glass.rect == Some(rect) {
            return;
        }
        let (x, y, w, h) = (rect.0, rect.1, rect.2.max(1), rect.3.max(1));
        let _ = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
        let inset = 0.5 * scale.max(1.0);
        let (w, h, r) = (w as f32, h as f32, radius - inset);
        let _ = glass.visual.SetSize(Vector2 { X: w, Y: h });
        let _ = glass.shape.SetOffset(Vector2 { X: inset, Y: inset });
        let _ = glass.shape.SetSize(Vector2 {
            X: w - 2.0 * inset,
            Y: h - 2.0 * inset,
        });
        let _ = glass.shape.SetCornerRadius(Vector2 { X: r, Y: r });
        glass.rect = Some(rect);
    });
    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
}

unsafe extern "system" fn backdrop_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn premultiply(pixels: &mut [u8]) {
    for pixel in pixels.chunks_mut(4) {
        let alpha = pixel[3] as u16;
        for channel in 0..3 {
            pixel[channel] = ((pixel[channel] as u16 * alpha + 127) / 255) as u8;
        }
    }
}

unsafe fn blit(
    hwnd: HWND,
    pixels: &[u8],
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<(), String> {
    let mut pixels = pixels.to_vec();
    premultiply(&mut pixels);
    blit_premultiplied(hwnd, &pixels, x, y, width, height)
}

/// Show a frame of premultiplied BGRA, and move the window to it.
pub(crate) unsafe fn blit_premultiplied(
    hwnd: HWND,
    pixels: &[u8],
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<(), String> {
    debug_assert_eq!(pixels.len(), (width * height * 4) as usize);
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
    let bitmap = match CreateDIBSection(memory, &info, DIB_RGB_COLORS, &mut bits, None, 0) {
        Ok(bitmap) => bitmap,
        Err(err) => {
            let _ = DeleteDC(memory);
            let _ = ReleaseDC(None, screen);
            return Err(err.to_string());
        }
    };
    if !bits.is_null() {
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u8, pixels.len());
    }
    let previous = SelectObject(memory, bitmap);
    let destination = POINT { x, y };
    let size = SIZE {
        cx: width,
        cy: height,
    };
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

/// The frame's top left: centred, with the capsule (not the shadow margin)
/// sitting [`LIFT`] above the work area's bottom.
unsafe fn place(width: i32, height: i32, scale: f32) -> (i32, i32) {
    let mut work = RECT::default();
    let _ = SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        Some(&mut work as *mut RECT as *mut _),
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
    );
    let x = work.left + (work.right - work.left - width) / 2;
    let y = work.bottom - height + halo(scale) - (LIFT * scale).round() as i32;
    (x, y)
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONUP => {
            let x = (lparam.0 & 0xffff) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as f32;
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let scale = f32::from_bits(SCALE_BITS.load(Ordering::SeqCst));
            let (bx, by, bw, bh) = copy_box(rect.right, rect.bottom, scale);
            let slop = 4.0 * scale;
            let inside =
                x >= bx - slop && x <= bx + bw + slop && y >= by - slop && y <= by + bh + slop;
            if HOLDING.load(Ordering::SeqCst) && inside {
                COPY_CLICKED.store(true, Ordering::SeqCst);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
