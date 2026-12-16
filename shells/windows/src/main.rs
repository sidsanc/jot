// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Tap F8 to start, tap F8 again to stop. The dictated text is pasted into
//! the focused field. The microphone is open only during that take.

use jot_engine::{Rewrite, Speech};
use jot_windows::{
    ensure_model, holding_for_copy, live_transcription, peak, ConfiguredCleanup, Field, FieldState,
    LiveWindow, Microphone, PillWindow, Stage, Surface, WhisperSpeech, WindowsShell,
};

const HOTKEY: u16 = 0x77; // VK_F8

fn main() {
    // One scale for the pill. Without this, Windows stretches the window
    // a second time and the ribbon turns into a blur.
    unsafe {
        use windows::Win32::UI::HiDpi::{
            SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        };
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    println!("J.O.T  —  tap F8 to start, tap F8 again to stop.");
    println!("The focused field receives the text. Ctrl+C quits.");
    println!(
        "Tap F8 to start. Tap F8 again to stop. Audio is kept only for that take, then discarded."
    );
    // The speech library is built for these (see .cargo/config.toml).
    #[cfg(target_arch = "x86_64")]
    if !(is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("f16c"))
    {
        eprintln!("J.O.T needs a processor with AVX2. This PC's processor doesn't have it.");
        std::process::exit(1);
    }
    let model = match ensure_model() {
        Ok(path) => path,
        Err(err) => {
            eprintln!("speech model: {err}");
            eprintln!("A take cannot start until the model file matches its digest.");
            std::process::exit(1);
        }
    };
    println!("Loading the speech model.");
    let mut speech = match WhisperSpeech::open(&model) {
        Ok(speech) => speech,
        Err(err) => {
            eprintln!("speech model: {err}");
            eprintln!("A take cannot start until the model file matches its digest.");
            std::process::exit(1);
        }
    };
    let live = if live_transcription() {
        LiveWindow::open(speech.watch())
            .map_err(|err| eprintln!("live window: {err}"))
            .ok()
    } else {
        None
    };
    println!(
        "Live transcription is {}.",
        if live.is_some() { "on" } else { "off" }
    );
    println!("Ready.");
    let shell = WindowsShell::with_cleanup(speech, ConfiguredCleanup::load());
    if let Err(err) = run(shell, live) {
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

fn run<S: Speech + Send, R: Rewrite + Send>(
    mut shell: WindowsShell<S, R>,
    mut live: Option<LiveWindow>,
) -> Result<(), String> {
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
        let pill = match PillWindow::open() {
            Ok(pill) => Some(pill),
            Err(err) => {
                eprintln!("pill: {err}");
                None
            }
        };
        let mut mic: Option<Microphone> = None;
        let mut captured: usize = 0;
        let mut loudest: i16 = 0;
        loop {
            pump_messages();
            if let Some(pill) = pill.as_ref() {
                pill.tick();
                if pill.copy_clicked() {
                    deliver_copy(&mut shell, pill, live.as_mut());
                }
            }
            if let Some(live) = live.as_mut() {
                live.tick();
            }
            match rx.try_recv() {
                Ok(HotkeyEvent::Down) => {
                    let listening =
                        mic.is_some() || matches!(shell.surface(), Surface::Listening { .. });
                    if !listening {
                        mic = None;
                        match Microphone::open() {
                            Ok(device) => match shell.hotkey_down() {
                                Ok(()) => {
                                    mic = Some(device);
                                    captured = 0;
                                    loudest = 0;
                                    if let Some(pill) = pill.as_ref() {
                                        pill.show_listening();
                                    }
                                    if let Some(live) = live.as_mut() {
                                        live.show();
                                    }
                                    println!("listening");
                                }
                                Err(err) => eprintln!("could not start: {err:?}"),
                            },
                            Err(err) => eprintln!("microphone: {err}"),
                        }
                    } else {
                        let tail = if let Some(device) = mic.as_ref() {
                            match device.stop_and_drain() {
                                Ok(frames) => frames,
                                Err(err) => {
                                    eprintln!("microphone: {err}");
                                    Vec::new()
                                }
                            }
                        } else {
                            Vec::new()
                        };
                        mic = None;
                        if !tail.is_empty() {
                            note(&mut captured, &mut loudest, &tail);
                            if let Err(err) = shell.push_audio(&tail) {
                                eprintln!("could not keep samples: {err:?}");
                                shell.cancel();
                                if let Some(live) = live.as_mut() {
                                    live.hide();
                                }
                            }
                        }
                        if matches!(shell.surface(), Surface::Listening { .. }) {
                            if let Some(pill) = pill.as_ref() {
                                pill.show_transcribing();
                                pump_messages();
                            }
                            if let Some(live) = live.as_mut() {
                                live.stage(Stage::Transcribing);
                            }
                            match finish_take(&mut shell, &mut field, pill.as_ref(), live.as_mut())
                            {
                                Ok(text) => {
                                    if shell.cleanup_skipped() {
                                        eprintln!("cleanup skipped");
                                    }
                                    match shell.surface() {
                                        Surface::Idle => {
                                            if let Some(pill) = pill.as_ref() {
                                                pill.show_inserted(&text, shell.cleanup_skipped());
                                            }
                                            if let Some(live) = live.as_mut() {
                                                live.leave(Stage::Typed, linger(pill.as_ref()));
                                            }
                                            println!("transcript: {text}");
                                        }
                                        Surface::Holding { .. } => {
                                            if let Some(pill) = pill.as_ref() {
                                                pill.show_holding(&text);
                                            }
                                            if let Some(live) = live.as_mut() {
                                                live.stage(Stage::ReadyToCopy);
                                            }
                                            println!("held for copy: {text}");
                                        }
                                        other => println!("{other:?} transcript: {text}"),
                                    }
                                }
                                Err(err) => {
                                    if let Some(pill) = pill.as_ref() {
                                        if matches!(shell.surface(), Surface::HeardNothing) {
                                            pill.show_heard_nothing();
                                        } else {
                                            pill.hide();
                                        }
                                    }
                                    if let Some(live) = live.as_mut() {
                                        live.hide();
                                    }
                                    eprintln!("take ended: {err:?}");
                                }
                            }
                            if captured > 0 {
                                println!(
                                    "captured {captured} samples, peak {loudest}, audio discarded"
                                );
                            }
                        }
                    }
                }
                Ok(HotkeyEvent::Copy) => {
                    if let Some(pill) = pill.as_ref() {
                        deliver_copy(&mut shell, pill, live.as_mut());
                    }
                }
                Ok(HotkeyEvent::Escape) => {
                    shell.cancel();
                    mic = None;
                    if let Some(pill) = pill.as_ref() {
                        pill.hide();
                    }
                    if let Some(live) = live.as_mut() {
                        live.hide();
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    if let Some(device) = mic.as_ref() {
                        match device.drain() {
                            Ok(frames) if !frames.is_empty() => {
                                note(&mut captured, &mut loudest, &frames);
                                if let Some(pill) = pill.as_ref() {
                                    let partial = match shell.surface() {
                                        Surface::Listening { partial } => partial.clone(),
                                        _ => String::new(),
                                    };
                                    pill.set_voice(peak(&frames), &partial);
                                }
                                if let Err(err) = shell.push_audio(&frames) {
                                    eprintln!("could not keep samples: {err:?}");
                                    mic = None;
                                    shell.cancel();
                                    if let Some(live) = live.as_mut() {
                                        live.hide();
                                    }
                                }
                            }
                            Ok(_) => {
                                if let Some(pill) = pill.as_ref() {
                                    pill.set_level(0);
                                }
                            }
                            Err(err) => {
                                eprintln!("microphone: {err}");
                                mic = None;
                                shell.cancel();
                                if let Some(live) = live.as_mut() {
                                    live.hide();
                                }
                            }
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            }
        }
        let _ = windows::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
    }
    Ok(())
}

/// Transcribe, clean up and insert on a worker thread. This thread keeps the
/// pill moving and keeps answering the keyboard hook meanwhile: a hook that
/// stops answering holds up typing in every app.
fn finish_take<S: Speech + Send, R: Rewrite + Send>(
    shell: &mut WindowsShell<S, R>,
    field: &mut FocusedField,
    pill: Option<&PillWindow>,
    mut live: Option<&mut LiveWindow>,
) -> Result<String, jot_engine::SessionError> {
    let cleans = shell.session().rewrite_enabled();
    std::thread::scope(|scope| {
        let take = scope.spawn(move || shell.hotkey_up(field));
        while !take.is_finished() {
            pump_messages();
            if let Some(pill) = pill {
                pill.tick();
            }
            if let Some(live) = live.as_mut() {
                if cleans && live.transcript_ready() {
                    live.stage(Stage::CleaningUp);
                }
                live.tick();
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        take.join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// How long the live window stays once the text has been delivered: as long as
/// the pill, less the time the window needs to fade.
fn linger(pill: Option<&PillWindow>) -> std::time::Duration {
    let fade = std::time::Duration::from_millis(160);
    pill.map_or(std::time::Duration::from_millis(700), |pill| {
        pill.leaves_in().saturating_sub(fade)
    })
}

#[derive(Debug)]
enum HotkeyEvent {
    Down,
    Copy,
    Escape,
}

fn send_hotkey(event: HotkeyEvent) {
    if let Ok(slot) = TX.lock() {
        if let Some(tx) = slot.as_ref() {
            let _ = tx.send(event);
        }
    }
}

fn deliver_copy<S: Speech, R: Rewrite>(
    shell: &mut WindowsShell<S, R>,
    pill: &PillWindow,
    live: Option<&mut LiveWindow>,
) {
    if let Ok(text) = shell.copy() {
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            let _ = clipboard.set_text(text);
        }
        pill.show_copied();
        if let Some(live) = live {
            live.leave(Stage::Copied, linger(Some(pill)));
        }
        println!("copied");
    }
}

static TX: std::sync::Mutex<Option<std::sync::mpsc::Sender<HotkeyEvent>>> =
    std::sync::Mutex::new(None);
static KEY_DOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

unsafe extern "system" fn hook_proc(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL};
    use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT};

    if code == HC_ACTION as i32 {
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        if info.vkCode == HOTKEY as u32 {
            let up = (info.flags.0 & 0x80) != 0;
            if up {
                KEY_DOWN.store(false, std::sync::atomic::Ordering::SeqCst);
            } else if !KEY_DOWN.swap(true, std::sync::atomic::Ordering::SeqCst) {
                if let Ok(slot) = TX.lock() {
                    if let Some(tx) = slot.as_ref() {
                        let _ = tx.send(HotkeyEvent::Down);
                    }
                }
            }
            return windows::Win32::Foundation::LRESULT(1);
        }
        if holding_for_copy() {
            let up = (info.flags.0 & 0x80) != 0;
            if !up && info.vkCode == 0x1B {
                send_hotkey(HotkeyEvent::Escape);
                return windows::Win32::Foundation::LRESULT(1);
            }
            if !up && info.vkCode == u32::from(b'C') {
                let ctrl = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16) & 0x8000 != 0;
                if ctrl {
                    send_hotkey(HotkeyEvent::Copy);
                    return windows::Win32::Foundation::LRESULT(1);
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

fn note(captured: &mut usize, loudest: &mut i16, frames: &[i16]) {
    *captured += frames.len();
    *loudest = (*loudest).max(peak(frames));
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
    clipboard.set_text(text).map_err(|err| err.to_string())?;
    send_ctrl_v()?;
    std::thread::sleep(std::time::Duration::from_millis(250));
    if let Some(previous) = previous {
        let _ = clipboard.set_text(previous);
    }
    Ok(())
}

fn send_ctrl_v() -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
        VK_CONTROL,
    };

    let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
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
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent != inputs.len() as u32 {
        return Err("Ctrl+V was not dispatched".to_string());
    }
    Ok(())
}
