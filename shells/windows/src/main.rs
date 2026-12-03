// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Hold F8, release, and the dictated text is pasted into the focused field.
//! Speech is a stand-in sentence until an on-device model is connected.

use jot_engine::FixedSpeech;
use jot_windows::{Field, FieldState, Surface, WindowsShell};

const HOTKEY: u16 = 0x77; // VK_F8
const STAND_IN: &str = "Hello from J.O.T.";

fn main() {
    println!("J.O.T  —  hold F8, speak, release.");
    println!("The focused field receives the text. Ctrl+C quits.");
    println!("Speech model is not connected yet. This build pastes a stand-in sentence.");
    let shell = WindowsShell::new(FixedSpeech::new(STAND_IN));
    if let Err(err) = run(shell) {
        eprintln!("J.O.T stopped: {err}");
        std::process::exit(1);
    }
}

struct FocusedField;

impl Field for FocusedField {
    fn insert(&mut self, text: &str) -> FieldState {
        match paste_into_focus(text) {
            Ok(()) => FieldState::Ready,
            Err(err) => {
                eprintln!("Could not insert: {err}");
                FieldState::Unverified
            }
        }
    }
}

fn run(mut shell: WindowsShell<FixedSpeech>) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut slot = TX.lock().map_err(|_| "hotkey channel locked")?;
    *slot = Some(tx);
    drop(slot);

    unsafe {
        let hook = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW(
            windows::Win32::UI::WindowsAndMessaging::WH_KEYBOARD_LL,
            Some(hook_proc),
            None,
            0,
        )
        .map_err(|err| format!("keyboard hook failed: {err}"))?;

        let mut field = FocusedField;
        loop {
            pump_messages();
            match rx.try_recv() {
                Ok(HotkeyEvent::Down) => match shell.hotkey_down() {
                    Ok(()) => println!("listening"),
                    Err(err) => eprintln!("could not start: {err:?}"),
                },
                Ok(HotkeyEvent::Up) => {
                    let _ = shell.push_audio(&[1]);
                    match shell.hotkey_up(&mut field) {
                        Ok(()) => match shell.surface() {
                            Surface::Idle => println!("inserted"),
                            Surface::Holding { text, .. } => {
                                println!("held for copy: {text}");
                            }
                            other => println!("{other:?}"),
                        },
                        Err(err) => eprintln!("take ended: {err:?}"),
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            }
        }
        let _ = windows::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
    }
    Ok(())
}

#[derive(Debug)]
enum HotkeyEvent {
    Down,
    Up,
}

static TX: std::sync::Mutex<Option<std::sync::mpsc::Sender<HotkeyEvent>>> =
    std::sync::Mutex::new(None);
static KEY_DOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

unsafe extern "system" fn hook_proc(code: i32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, KBDLLHOOKSTRUCT, HC_ACTION};

    if code == HC_ACTION as i32 {
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        if info.vkCode == HOTKEY as u32 {
            let up = (info.flags.0 & 0x80) != 0;
            let event = if up {
                KEY_DOWN.store(false, std::sync::atomic::Ordering::SeqCst);
                Some(HotkeyEvent::Up)
            } else if !KEY_DOWN.swap(true, std::sync::atomic::Ordering::SeqCst) {
                Some(HotkeyEvent::Down)
            } else {
                None
            };
            if let Some(event) = event {
                if let Ok(slot) = TX.lock() {
                    if let Some(tx) = slot.as_ref() {
                        let _ = tx.send(event);
                    }
                }
            }
            return windows::Win32::Foundation::LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

fn pump_messages() {
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
    };
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn paste_into_focus(text: &str) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new().map_err(|err| err.to_string())?;
    let previous = clipboard.get_text().ok();
    clipboard
        .set_text(text)
        .map_err(|err| err.to_string())?;
    send_ctrl_v()?;
    std::thread::sleep(std::time::Duration::from_millis(250));
    if let Some(previous) = previous {
        let _ = clipboard.set_text(previous);
    }
    Ok(())
}

fn send_ctrl_v() -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL,
    };

    let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [
        key(VK_CONTROL, false),
        key(VIRTUAL_KEY(b'V' as u16), false),
        key(VIRTUAL_KEY(b'V' as u16), true),
        key(VK_CONTROL, true),
    ];
    let sent = unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32)
    };
    if sent != inputs.len() as u32 {
        return Err("Ctrl+V was not dispatched".to_string());
    }
    Ok(())
}
