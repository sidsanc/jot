// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! What the window asks Windows: the light or dark setting, transparency effects, animation
//! effects, high contrast and battery saver, plus the clipboard. Everything is read when it
//! changes (a registry notification) and never polled.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Colours {
    pub background: u32,
    pub text: u32,
    pub link: u32,
    pub selected: u32,
    pub selected_text: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct System {
    /// Apps use the dark theme.
    pub dark: bool,
    /// The taskbar and tray use the dark theme (picks the tray icon's ink).
    pub taskbar_dark: bool,
    pub transparency: bool,
    pub animations: bool,
    pub high_contrast: bool,
    pub battery_saver: bool,
    pub hc: Colours,
}

impl Default for System {
    fn default() -> Self {
        System {
            dark: false,
            taskbar_dark: true,
            transparency: true,
            animations: true,
            high_contrast: false,
            battery_saver: false,
            hc: Colours { background: 0x000000, text: 0xFFFFFF, link: 0x00FFFF, selected: 0xFFFF00, selected_text: 0x000000 },
        }
    }
}

/// A font family for numerals: Cascadia Mono when it is installed, Consolas (always there) if not.
pub fn mono_family() -> &'static str {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let found = ["C:\\Windows\\Fonts", &format!("{local}\\Microsoft\\Windows\\Fonts")]
        .iter()
        .any(|d| ["CascadiaMono.ttf", "CascadiaMonoNF.ttf"].iter().any(|f| std::path::Path::new(d).join(f).exists()));
    if found {
        "Cascadia Mono"
    } else {
        "Consolas"
    }
}

#[cfg(windows)]
mod imp {
    use super::{Colours, System};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::Graphics::Dwm::{
        DwmEnableBlurBehindWindow, DwmSetWindowAttribute, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DWMWINDOWATTRIBUTE, DWM_BB_BLURREGION, DWM_BB_ENABLE,
        DWM_BLURBEHIND,
    };
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, GetSysColor, SYS_COLOR_INDEX};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::Win32::System::Registry::*;
    use windows::Win32::System::Threading::{CreateEventW, WaitForMultipleObjects, INFINITE};
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };

    const PERSONALIZE: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");

    fn dword(subkey: PCWSTR, value: PCWSTR) -> Option<u32> {
        let (mut data, mut len) = (0u32, 4u32);
        let err = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, subkey, value, RRF_RT_REG_DWORD, None, Some(&mut data as *mut u32 as *mut _), Some(&mut len))
        };
        (err.0 == 0).then_some(data)
    }

    fn rgb(c: u32) -> u32 {
        // COLORREF is 0x00BBGGRR.
        ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF)
    }

    pub fn read() -> System {
        let mut s = System {
            dark: dword(PERSONALIZE, w!("AppsUseLightTheme")) == Some(0),
            taskbar_dark: dword(PERSONALIZE, w!("SystemUsesLightTheme")) != Some(1),
            transparency: dword(PERSONALIZE, w!("EnableTransparency")) != Some(0),
            ..System::default()
        };
        unsafe {
            let mut on = 1i32;
            if SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut i32 as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok() {
                s.animations = on != 0;
            }
            let mut hc = HIGHCONTRASTW { cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
            if SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, Some(&mut hc as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok() {
                s.high_contrast = hc.dwFlags.0 & HCF_HIGHCONTRASTON.0 != 0;
            }
            let c = |i: i32| rgb(GetSysColor(SYS_COLOR_INDEX(i)));
            // COLOR_WINDOW, COLOR_WINDOWTEXT, COLOR_HOTLIGHT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT
            s.hc = Colours { background: c(5), text: c(8), link: c(26), selected: c(13), selected_text: c(14) };
            let mut p = SYSTEM_POWER_STATUS::default();
            if GetSystemPowerStatus(&mut p).is_ok() {
                s.battery_saver = p.SystemStatusFlag == 1;
            }
        }
        s
    }

    /// Calls `changed` from a background thread whenever the settings above may have changed.
    pub fn watch(changed: impl Fn() + Send + 'static) {
        std::thread::spawn(move || unsafe {
            let subs = [PERSONALIZE, w!("Control Panel\\Accessibility\\HighContrast"), w!("Control Panel\\Desktop")];
            let mut keys = Vec::new();
            let mut events = Vec::new();
            for sub in subs {
                let mut k = HKEY::default();
                if RegOpenKeyExW(HKEY_CURRENT_USER, sub, 0, KEY_NOTIFY, &mut k).0 != 0 {
                    continue;
                }
                if let Ok(e) = CreateEventW(None, false, false, PCWSTR::null()) {
                    keys.push(k);
                    events.push(e);
                }
            }
            loop {
                for (k, e) in keys.iter().zip(&events) {
                    let _ = RegNotifyChangeKeyValue(*k, false, REG_NOTIFY_CHANGE_LAST_SET, *e, true);
                }
                if events.is_empty() || WaitForMultipleObjects(&events, false, INFINITE).0 >= 0x80 {
                    return;
                }
                changed();
            }
        });
    }

    /// Ask Windows to draw Acrylic (the blurred desktop) behind the window, or stop. The window
    /// then shows it wherever its own pixels are transparent. False when this Windows can't
    /// (before Windows 11 22H2).
    pub fn set_acrylic(hwnd: isize, on: bool, dark: bool) -> bool {
        let hwnd = HWND(hwnd as *mut _);
        let set = |attr: DWMWINDOWATTRIBUTE, v: i32| unsafe { DwmSetWindowAttribute(hwnd, attr, &v as *const i32 as *const _, 4) };
        let _ = set(DWMWA_USE_IMMERSIVE_DARK_MODE, dark as i32);
        let _ = set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0);
        let kind = if on { DWMSBT_TRANSIENTWINDOW } else { DWMSBT_NONE };
        if set(DWMWA_SYSTEMBACKDROP_TYPE, kind.0).is_err() || !on {
            return false;
        }
        // An empty blur region makes Windows respect the window's alpha. Extending the frame would
        // too, but then Windows paints its own caption buttons behind ours.
        unsafe {
            let region = CreateRectRgn(0, 0, -1, -1);
            let blur = DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: true.into(), hRgnBlur: region, ..Default::default() };
            let ok = DwmEnableBlurBehindWindow(hwnd, &blur).is_ok();
            let _ = DeleteObject(region);
            ok
        }
    }

    pub fn set_clipboard(text: &str) -> bool {
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            if OpenClipboard(HWND::default()).is_err() {
                return false;
            }
            let ok = (|| {
                EmptyClipboard().ok()?;
                let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2).ok()?;
                let p = GlobalLock(mem) as *mut u16;
                if p.is_null() {
                    return None;
                }
                std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
                let _ = GlobalUnlock(mem);
                // CF_UNICODETEXT. The clipboard owns the memory once this succeeds.
                SetClipboardData(13, HANDLE(mem.0)).ok()
            })()
            .is_some();
            let _ = CloseClipboard();
            ok
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::System;
    pub fn read() -> System {
        System::default()
    }
    pub fn watch(_changed: impl Fn() + Send + 'static) {}
    pub fn set_acrylic(_hwnd: isize, _on: bool, _dark: bool) -> bool {
        false
    }
    pub fn set_clipboard(_text: &str) -> bool {
        false
    }
}

pub use imp::{read, set_acrylic, set_clipboard, watch};
