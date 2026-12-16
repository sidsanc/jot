// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! Connects the Slint window to an [`AppBackend`]: fills the `Bridge` properties, answers its
//! callbacks, follows the Windows settings and keeps the baked glass in step with the window.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::winit_030::{winit, WinitWindowAccessor};
use slint::{CloseRequestResponse, ComponentHandle, Image, Model, ModelRc, SharedString, Timer, TimerMode, VecModel, Weak};

use crate::backend::*;
use crate::glass::{self, Look};
use crate::platform::{self, System};
use crate::ribbon;
use crate::sample::{SampleBackend, Scenario};
use crate::*;

/// What `jot-ui` was asked to do on the command line.
#[derive(Clone, Default)]
pub struct Options {
    /// A wireframe name such as `10-history` or `42-settings-cleanup-off`.
    pub screen: Option<String>,
    /// Force a theme whatever Windows and the Appearance setting say.
    pub dark: Option<bool>,
    pub size: Option<(u32, u32)>,
    pub high_contrast: bool,
    pub no_transparency: bool,
    pub no_animation: bool,
    pub no_tray: bool,
}

/// Where a wireframe screen is, and what state the sample data must be in to show it.
struct Target {
    scenario: Scenario,
    step: i32,
    page: i32,
    tab: i32,
    query: &'static str,
    dialog: Option<&'static str>,
}

fn target(name: &str) -> Option<Target> {
    let mut t = Target { scenario: Scenario::default(), step: -1, page: 0, tab: 0, query: "", dialog: None };
    let s = &mut t.scenario;
    let n = name.split('-').next().unwrap_or("");
    let setup = |s: &mut Scenario| {
        s.first_run = true;
        s.model_installed = false;
    };
    match n {
        "01" => {
            setup(s);
            t.step = 0;
        }
        "02" | "03" => {
            setup(s);
            s.mic_blocked = n == "03";
            t.step = 1;
        }
        "04" => {
            setup(s);
            t.step = 2;
        }
        "05" => {
            setup(s);
            s.downloading_from = Some(0.61);
            s.mb_per_sec = 2.6;
            t.step = 2;
        }
        "06" => {
            setup(s);
            s.downloading_from = Some(0.6);
            s.drop_at = Some(0.62);
            t.step = 2;
        }
        "07" => {
            setup(s);
            s.downloading_from = Some(0.99);
            s.mismatch = true;
            t.step = 2;
        }
        "08" => {
            s.first_run = true;
            t.step = 3;
        }
        "10" => {}
        "11" => s.empty_history = true,
        "12" => {
            t.query = "invoice";
        }
        "13" => s.mic_blocked = true,
        "14" => s.model_installed = false,
        "20" | "21" => {
            t.page = 1;
            s.empty_dictionary = n == "21";
        }
        "22" | "23" => {
            t.page = 2;
            if n == "23" {
                t.dialog = Some("snippet");
            }
        }
        "24" => t.page = 3,
        "30" | "32" | "33" | "31" => {
            t.page = 4;
            s.notes_failed = n == "32";
            s.no_meetings = n == "33";
            if n == "31" {
                s.recording_from = Some(724);
            }
        }
        "40" | "41" => {
            t.page = 5;
            if n == "41" {
                t.dialog = Some("hotkey");
            }
        }
        "42" | "43" | "44" => {
            t.page = 5;
            t.tab = 1;
            s.cleanup_on = n == "43";
            s.cleanup_refused = n == "44";
        }
        "45" => {
            t.page = 5;
            t.tab = 2;
        }
        "46" | "47" => {
            t.page = 5;
            t.tab = 3;
            if n == "47" {
                t.dialog = Some("delete-history");
            }
        }
        _ => return None,
    }
    Some(t)
}

#[derive(Clone, Copy, PartialEq)]
enum Timers {
    Off,
    On,
}

struct St {
    sys: System,
    page: i32,
    step: i32,
    tab: i32,
    query: String,
    sel_take: i32,
    take_ids: Vec<Id>,
    meeting_ids: Vec<Id>,
    sel_meeting: i32,
    meeting_tab: i32,
    setup_model: usize,
    skipped_model: bool,
    cleanup_choice: i32,
    hk_label: String,
    baked: Option<(u32, u32, u32, bool, i32)>,
    sprites: Option<(u32, bool, i32)>,
    t0: std::time::Instant,
    ribbon: Timers,
    poll: Timers,
}

struct Ui {
    win: Weak<MainWindow>,
    backend: RefCell<Box<dyn AppBackend>>,
    st: RefCell<St>,
    opts: Options,
    ribbon_timer: Timer,
    poll_timer: Timer,
    one_shot: Timer,
}

fn s(v: impl Into<String>) -> SharedString {
    SharedString::from(v.into())
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn thousands(n: u32) -> String {
    let t = n.to_string();
    let mut out = String::new();
    for (i, c) in t.chars().enumerate() {
        if i > 0 && (t.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn eta_text(secs: Option<u32>) -> String {
    match secs {
        None => String::new(),
        Some(x) if x <= 5 => "A few seconds left".into(),
        Some(x) if x < 45 => format!("About {x} seconds left"),
        Some(x) => {
            let m = (x as f32 / 60.0).round().max(1.0) as u32;
            format!("About {m} minute{} left", if m == 1 { "" } else { "s" })
        }
    }
}

impl Ui {
    fn win(&self) -> MainWindow {
        self.win.upgrade().expect("the window outlives its callbacks")
    }

    // ---- theme and glass -----------------------------------------------------------------

    fn read_system(&self) {
        let mut sys = platform::read();
        sys.high_contrast |= self.opts.high_contrast;
        sys.transparency &= !self.opts.no_transparency;
        sys.animations &= !self.opts.no_animation;
        self.st.borrow_mut().sys = sys;
    }

    fn dark(&self) -> bool {
        let sys = self.st.borrow().sys;
        self.opts.dark.unwrap_or_else(|| match self.backend.borrow().settings().appearance {
            Appearance::Windows => sys.dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        })
    }

    fn apply_theme(&self) {
        let win = self.win();
        let sys = self.st.borrow().sys;
        let rgb = |c: u32| slint::Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8);
        let p = win.global::<Palette>();
        p.set_dark(self.dark());
        p.set_hc(sys.high_contrast);
        p.set_hc_bg(rgb(sys.hc.background));
        p.set_hc_text(rgb(sys.hc.text));
        p.set_hc_link(rgb(sys.hc.link));
        p.set_hc_sel(rgb(sys.hc.selected));
        p.set_hc_sel_text(rgb(sys.hc.selected_text));
        win.global::<Motion>().set_on(sys.animations);
        win.global::<Type>().set_mono(platform::mono_family().into());
        let solid = !sys.transparency || sys.battery_saver || sys.high_contrast || !self.backend.borrow().settings().acrylic_blur;
        win.global::<Glass>().set_solid(solid);
        let dark = self.dark();
        let acrylic = win.window().with_winit_window(|w| {
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            match w.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => platform::set_acrylic(h.hwnd.get(), !solid, dark),
                _ => false,
            }
        });
        win.global::<Glass>().set_acrylic(acrylic.unwrap_or(false));
        self.st.borrow_mut().baked = None;
        self.st.borrow_mut().sprites = None;
        self.rebake();
    }

    /// Redraw the glass if the size, scale, theme or sidebar width changed. Never otherwise.
    fn rebake(&self) {
        let win = self.win();
        let g = win.global::<Glass>();
        if g.get_solid() {
            return;
        }
        let scale = win.window().scale_factor();
        let mut size = win.window().size();
        if win.global::<Bridge>().get_maximised() {
            // See the inset in app.slint.
            let margin = (16.0 * scale).round() as u32;
            size = slint::PhysicalSize::new(size.width.saturating_sub(margin), size.height.saturating_sub(margin));
        }
        if size.width == 0 || size.height == 0 {
            return;
        }
        let compact = win.global::<Bridge>().get_compact();
        let dark = self.dark();
        let key = (size.width, size.height, scale.to_bits(), dark, compact as i32);
        if self.st.borrow().baked != Some(key) {
            let sidebar_w = if compact { 56.0 } else { 212.0 };
            let look = Look { dark, sidebar_w };
            if g.get_acrylic() {
                g.set_backdrop(Image::from_rgba8_premultiplied(glass::bake_acrylic(size.width, size.height, scale, look)));
                g.set_field(Image::default());
            } else {
                let b = glass::bake(size.width, size.height, scale, look);
                g.set_backdrop(Image::from_rgb8(b.backdrop));
                g.set_field(Image::from_rgb8(b.field));
            }
            self.st.borrow_mut().baked = Some(key);
        }
        let sk = (scale.to_bits(), dark, compact as i32);
        if self.st.borrow().sprites != Some(sk) {
            let sp = glass::lens_sprites(scale, dark, if compact { 40.0 } else { 192.0 });
            g.set_lens_shadow(Image::from_rgba8(sp.shadow));
            g.set_lens_edge(Image::from_rgba8(sp.edge));
            self.st.borrow_mut().sprites = Some(sk);
        }
    }

    fn resized(&self, w: f32) {
        let win = self.win();
        let b = win.global::<Bridge>();
        b.set_compact(w < 960.0);
        b.set_maximised(win.window().is_maximized());
        self.rebake();
    }

    // ---- what the backend says -------------------------------------------------------------

    fn refresh_status(&self) {
        let win = self.win();
        let b = win.global::<Bridge>();
        let be = self.backend.borrow();
        let st = be.status();
        let key = be.settings().hotkey;
        let (head, sub, tone) = match &st.dictation {
            Dictation::Ready => ("Ready".to_string(), format!("Tap {key} to dictate"), 0),
            Dictation::MicrophoneOff => ("Microphone is off".to_string(), "Dictation can't start".to_string(), 1),
            Dictation::NoModel => ("No speech model".to_string(), "Dictation can't start".to_string(), 2),
            Dictation::Meeting(t) => ("Meeting recording".to_string(), format!("{t} so far"), 1),
        };
        b.set_status_head(s(head));
        b.set_status_sub(s(sub));
        b.set_status_tone(tone);
        b.set_sends_to(s(st.sends_to.unwrap_or_default()));
        b.set_dictation_problem(match &st.dictation {
            Dictation::MicrophoneOff => 1,
            Dictation::NoModel => 2,
            _ => 0,
        });
        b.set_mic_access(if be.microphone_access() == MicAccess::Blocked { 1 } else { 0 });
    }

    fn refresh_history(&self) {
        let b = self.win();
        let bridge = b.global::<Bridge>();
        let be = self.backend.borrow();
        let q = self.st.borrow().query.clone();
        let takes = be.history(&q);
        let stats = be.history_stats();
        let mut rows = Vec::new();
        let mut ids = Vec::new();
        let mut day: Option<&str> = None;
        for t in &takes {
            if day != Some(t.day.as_str()) {
                rows.push(TakeRow { kind: 0, gap: !rows.is_empty(), label: s(t.day.clone()), index: -1, ..Default::default() });
                day = Some(&t.day);
            }
            rows.push(TakeRow {
                kind: 1,
                gap: false,
                label: SharedString::new(),
                index: ids.len() as i32,
                time: s(t.time.clone()),
                app: s(t.app.clone()),
                dur: s(format!("0:{:02}", t.seconds)),
                stamp: s(if t.how == How::Typed { "Typed" } else { "Copied" }),
                text: s(t.text.clone()),
            });
            ids.push(t.id);
        }
        let mut st = self.st.borrow_mut();
        st.sel_take = if ids.is_empty() { -1 } else { st.sel_take.clamp(0, ids.len() as i32 - 1) };
        st.take_ids = ids;
        bridge.set_selected_take(st.sel_take);
        bridge.set_take_count(st.take_ids.len() as i32);
        bridge.set_takes(model(rows));
        bridge.set_query(s(q));
        bridge.set_words_today(s(thousands(stats.words_today)));
        bridge.set_takes_today(s(stats.takes_today.to_string()));
    }

    fn refresh_dictionary(&self) {
        let w = self.win();
        let words = self.backend.borrow().words();
        w.global::<Bridge>().set_words(model(words.into_iter().map(s).collect()));
    }

    fn refresh_snippets(&self) {
        let w = self.win();
        let v = self.backend.borrow().snippets();
        w.global::<Bridge>().set_snippets(model(v.into_iter().map(|x| SnipRow { phrase: s(x.phrase), text: s(x.text) }).collect()));
    }

    fn refresh_styles(&self) {
        let w = self.win();
        let be = self.backend.borrow();
        let names = be.style_names();
        let rows = be
            .styles()
            .into_iter()
            .map(|x| {
                let i = names.iter().position(|n| n.0 == x.style).unwrap_or(0);
                StyleRow { app: s(x.app), style: i as i32, note: s(names[i].1.clone()) }
            })
            .collect();
        let b = w.global::<Bridge>();
        b.set_styles(model(rows));
        b.set_style_names(model(names.iter().map(|n| s(n.0.clone())).collect()));
        b.set_cleanup_off(be.cleanup().mode == CleanupMode::Off);
    }

    fn refresh_meetings(&self) {
        let w = self.win();
        let b = w.global::<Bridge>();
        let be = self.backend.borrow();
        let items = be.meetings();
        let rec = be.recording();
        let mut st = self.st.borrow_mut();
        st.sel_meeting = if items.is_empty() { -1 } else { st.sel_meeting.clamp(0, items.len() as i32 - 1) };
        st.meeting_ids = items.iter().map(|m| m.id).collect();
        b.set_meetings(model(items.iter().map(|m| MeetRow { title: s(m.title.clone()), when: s(m.when.clone()), duration: s(m.duration.clone()) }).collect()));
        b.set_selected_meeting(st.sel_meeting);
        b.set_meeting_tab(st.meeting_tab);
        b.set_recording(rec.is_some());
        if let Some(r) = &rec {
            b.set_rec_elapsed(s(r.elapsed.clone()));
            b.set_rec_mic(s(r.microphone.clone()));
            b.set_rec_started(s(r.started.clone()));
            b.set_rec_paused(r.paused);
        }
        let detail = (st.sel_meeting >= 0 && !(rec.is_some() && st.sel_meeting == 0))
            .then(|| be.meeting(st.meeting_ids[st.sel_meeting as usize]))
            .flatten();
        match detail {
            Some(d) => {
                b.set_meeting_title(s(d.item.title));
                b.set_meeting_range(s(d.range));
                match d.notes {
                    Notes::Ready(sections) => {
                        b.set_notes_failed(false);
                        b.set_notes(model(sections.into_iter().map(|(h, l)| NoteRow { heading: s(h), lines: model(l.into_iter().map(s).collect()) }).collect()));
                    }
                    Notes::Failed => {
                        b.set_notes_failed(true);
                        b.set_notes(model(vec![]));
                    }
                }
                b.set_transcript(model(d.transcript.into_iter().map(|(a, t)| LineRow { at: s(a), text: s(t) }).collect()));
                b.set_audio_size(s(d.audio.unwrap_or_default()));
            }
            None => {
                b.set_meeting_title(SharedString::new());
                b.set_notes(model(vec![]));
                b.set_transcript(model(vec![]));
                b.set_audio_size(SharedString::new());
            }
        }
    }

    fn refresh_settings(&self) {
        let w = self.win();
        let b = w.global::<Bridge>();
        let be = self.backend.borrow();
        let set = be.settings();
        let mics = be.microphones();
        b.set_hotkey_keys(model(set.hotkey.split(" + ").map(s).collect()));
        b.set_hotkey(s(set.hotkey));
        b.set_microphone(mics.iter().position(|m| *m == set.microphone).unwrap_or(0) as i32);
        b.set_microphones(model(mics.into_iter().map(s).collect()));
        b.set_start_with_windows(set.start_with_windows);
        b.set_appearance(match set.appearance {
            Appearance::Windows => 0,
            Appearance::Light => 1,
            Appearance::Dark => 2,
        });
        b.set_acrylic_blur(set.acrylic_blur);
        b.set_version(s(be.version()));
        let c = be.cleanup();
        let providers = be.providers();
        let mut st = self.st.borrow_mut();
        if c.mode != CleanupMode::Off {
            st.cleanup_choice = if c.mode == CleanupMode::Cloud { 1 } else { 2 };
        } else if c.refused && st.cleanup_choice == 0 {
            st.cleanup_choice = 1;
        }
        b.set_cleanup_choice(st.cleanup_choice);
        b.set_cleanup_on(c.mode != CleanupMode::Off);
        b.set_provider(providers.iter().position(|p| *p == c.provider).unwrap_or(0) as i32);
        b.set_providers(model(providers.into_iter().map(s).collect()));
        b.set_cleanup_key_saved(c.key_saved);
        b.set_cleanup_refused(c.refused);
        b.set_server(s(c.server));
        let p = be.privacy();
        b.set_privacy_history(s(format!("{} takes on this PC.", thousands(p.takes))));
        b.set_privacy_history_count(s(thousands(p.takes)));
        b.set_privacy_audio(s(format!("{} recording{}, {} MB.", p.recordings, if p.recordings == 1 { "" } else { "s" }, p.recordings_mb)));
        b.set_privacy_audio_count(s(p.recordings.to_string()));
    }

    fn model_rows(&self, settings: bool) -> Vec<ModelRow> {
        let models = self.backend.borrow().models();
        let pick = self.st.borrow().setup_model;
        models
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let right = if settings {
                    match &m.state {
                        ModelState::InUse => "In use".to_string(),
                        ModelState::Installed => "Use".to_string(),
                        ModelState::NotInstalled => format!("Get {} MB", m.size_mb),
                        ModelState::Getting(p) => format!("{p}%"),
                    }
                } else {
                    format!("{} MB", m.size_mb)
                };
                ModelRow {
                    name: s(m.name.clone()),
                    blurb: s(m.blurb.clone()),
                    right: s(right),
                    picked: if settings { m.state == ModelState::InUse } else { i == pick },
                    action: settings && !matches!(m.state, ModelState::InUse | ModelState::Getting(_)),
                }
            })
            .collect()
    }

    fn refresh_models(&self) {
        let w = self.win();
        let b = w.global::<Bridge>();
        b.set_models(model(self.model_rows(true)));
        b.set_setup_models(model(self.model_rows(false)));
        let pick = self.st.borrow().setup_model;
        let models = self.backend.borrow().models();
        if let Some(m) = models.get(pick) {
            b.set_download_label(s(format!("Download {} MB", m.size_mb)));
        }
        b.set_setup_model(pick as i32);
    }

    fn refresh_download(&self) {
        let w = self.win();
        let b = w.global::<Bridge>();
        let be = self.backend.borrow();
        let name = |id: &str| be.models().into_iter().find(|m| m.id == id).map(|m| m.name).unwrap_or_default();
        let (state, model, pct, frac, sizes, eta, exp, rec) = match be.download() {
            Download::Idle => (0, String::new(), String::new(), 0.0, String::new(), String::new(), String::new(), String::new()),
            Download::Downloading { model, received_mb, total_mb, eta_secs } => {
                let f = received_mb as f32 / total_mb.max(1) as f32;
                (1, name(&model), format!("{}%", (f * 100.0).round() as u32), f, format!("{received_mb} of {total_mb} MB"), eta_text(eta_secs), String::new(), String::new())
            }
            Download::Checking { model } => (2, name(&model), "100%".into(), 1.0, String::new(), String::new(), String::new(), String::new()),
            Download::Stopped { model, received_mb, total_mb } => {
                let f = received_mb as f32 / total_mb.max(1) as f32;
                (3, name(&model), format!("{}%", (f * 100.0).round() as u32), f, format!("{received_mb} of {total_mb} MB"), String::new(), String::new(), String::new())
            }
            Download::Mismatch { model, expected, received } => (4, name(&model), String::new(), 0.0, String::new(), String::new(), expected, received),
            Download::Done { model } => (5, name(&model), "100%".into(), 1.0, String::new(), String::new(), String::new(), String::new()),
        };
        b.set_dl_state(state);
        b.set_dl_model(s(model));
        b.set_dl_percent(s(pct));
        b.set_dl_fraction(frac);
        b.set_dl_sizes(s(sizes));
        b.set_dl_eta(s(eta));
        b.set_dl_expected(s(exp));
        b.set_dl_received(s(rec));
    }

    fn refresh_all(&self) {
        self.refresh_status();
        self.refresh_history();
        self.refresh_dictionary();
        self.refresh_snippets();
        self.refresh_styles();
        self.refresh_meetings();
        self.refresh_settings();
        self.refresh_models();
        self.refresh_download();
        let w = self.win();
        let st = self.st.borrow();
        let b = w.global::<Bridge>();
        b.set_page(st.page);
        b.set_setup_step(st.step);
        b.set_settings_tab(st.tab);
    }

    // ---- timers: only while something is moving -----------------------------------------------

    fn update_timers(self: &Rc<Self>) {
        let (page, step) = {
            let st = self.st.borrow();
            (st.page, st.step)
        };
        let empty_history = self.win().global::<Bridge>().get_take_count() == 0 && self.st.borrow().query.is_empty();
        let want_ribbon = step == 1 || step == 3 || (step < 0 && page == 0 && empty_history);
        let want_poll = {
            let be = self.backend.borrow();
            matches!(be.download(), Download::Downloading { .. } | Download::Checking { .. }) || be.recording().is_some_and(|r| !r.paused)
        };
        if want_ribbon && self.st.borrow().ribbon == Timers::Off {
            self.st.borrow_mut().ribbon = Timers::On;
            let me = Rc::downgrade(self);
            self.ribbon_timer.start(TimerMode::Repeated, Duration::from_millis(33), move || {
                if let Some(ui) = me.upgrade() {
                    ui.tick_ribbon();
                }
            });
        } else if !want_ribbon && self.st.borrow().ribbon == Timers::On {
            self.st.borrow_mut().ribbon = Timers::Off;
            self.ribbon_timer.stop();
        }
        if want_poll && self.st.borrow().poll == Timers::Off {
            self.st.borrow_mut().poll = Timers::On;
            let me = Rc::downgrade(self);
            self.poll_timer.start(TimerMode::Repeated, Duration::from_millis(250), move || {
                if let Some(ui) = me.upgrade() {
                    ui.tick_poll();
                }
            });
        } else if !want_poll && self.st.borrow().poll == Timers::On {
            self.st.borrow_mut().poll = Timers::Off;
            self.poll_timer.stop();
        }
    }

    fn tick_ribbon(&self) {
        let t = self.st.borrow().t0.elapsed().as_secs_f32();
        let level = self.backend.borrow().mic_level();
        let r = ribbon::strands(72.0, 20.0, level, t);
        let w = self.win();
        let g = w.global::<Ribbon>();
        g.set_line1(s(r.lines[0].clone()));
        g.set_line2(s(r.lines[1].clone()));
        g.set_line3(s(r.lines[2].clone()));
        g.set_line4(s(r.lines[3].clone()));
        g.set_fill1(s(r.fills[0].clone()));
        g.set_fill2(s(r.fills[1].clone()));
        g.set_fill3(s(r.fills[2].clone()));
        g.set_fill4(s(r.fills[3].clone()));
    }

    fn tick_poll(self: &Rc<Self>) {
        let done = matches!(self.backend.borrow().download(), Download::Done { .. });
        self.refresh_download();
        self.refresh_models();
        self.refresh_status();
        self.refresh_meetings();
        if done {
            self.backend.borrow_mut().dismiss_download();
            self.refresh_models();
            self.refresh_status();
            self.refresh_download();
            if self.st.borrow().step == 2 {
                self.go_setup(3);
            }
        }
        self.update_timers();
    }

    // ---- navigation ---------------------------------------------------------------------------

    fn go(self: &Rc<Self>, page: i32) {
        {
            let mut st = self.st.borrow_mut();
            st.page = page.clamp(0, 5);
            st.step = -1;
        }
        self.leave_mic_test();
        self.after_nav();
    }

    fn after_nav(self: &Rc<Self>) {
        self.refresh_all();
        self.update_timers();
        self.tick_ribbon();
    }

    fn leave_mic_test(&self) {
        self.backend.borrow_mut().stop_mic_test();
    }

    fn go_setup(self: &Rc<Self>, step: i32) {
        let cur = self.st.borrow().step;
        let mut step = step;
        let has_model = self.backend.borrow().models().iter().any(|m| matches!(m.state, ModelState::InUse | ModelState::Installed));
        if step == 2 && has_model && cur < 2 {
            self.st.borrow_mut().skipped_model = true;
            step = 3;
        } else if step == 2 && cur == 3 && self.st.borrow().skipped_model {
            step = 1;
        }
        if step == 1 {
            self.backend.borrow_mut().start_mic_test();
        } else {
            self.leave_mic_test();
        }
        {
            let mut st = self.st.borrow_mut();
            st.step = step;
            if step == 3 {
                st.skipped_model |= has_model && cur < 2;
            }
        }
        self.win().global::<Bridge>().set_try_text(SharedString::new());
        self.after_nav();
    }

    // ---- window ---------------------------------------------------------------------------------

    fn drag(&self) {
        let win = self.win();
        win.window().with_winit_window(|w| {
            let _ = w.drag_window();
        });
    }

    fn resize(&self, dir: i32) {
        use winit::window::ResizeDirection as D;
        let d = [D::North, D::South, D::West, D::East, D::NorthWest, D::NorthEast, D::SouthWest, D::SouthEast][dir.clamp(0, 7) as usize];
        self.win().window().with_winit_window(|w| {
            let _ = w.drag_resize_window(d);
        });
    }

    fn toggle_maximise(&self) {
        let win = self.win();
        let w = win.window();
        w.set_maximized(!w.is_maximized());
    }

    // ---- actions --------------------------------------------------------------------------------

    fn search(self: &Rc<Self>, q: String) {
        {
            let mut st = self.st.borrow_mut();
            st.query = q;
            st.sel_take = 0;
        }
        self.refresh_history();
        self.update_timers();
    }

    fn take_id(&self, index: i32) -> Option<Id> {
        self.st.borrow().take_ids.get(index as usize).copied()
    }

    fn copy_take(&self, index: i32) {
        let text = self.take_id(index).and_then(|id| self.backend.borrow().history("").into_iter().find(|t| t.id == id)).map(|t| t.text);
        if let Some(t) = text {
            platform::set_clipboard(&t);
        }
    }

    fn open_mic_settings(self: &Rc<Self>) {
        self.backend.borrow_mut().open_microphone_settings();
        // A real Windows page is a different window: check again once the user is back. The
        // focus event does that; this covers a backend that doesn't change on its own.
        let me = Rc::downgrade(self);
        self.one_shot.start(TimerMode::SingleShot, Duration::from_millis(1500), move || {
            if let Some(ui) = me.upgrade() {
                ui.on_focus();
            }
        });
    }

    fn on_focus(self: &Rc<Self>) {
        self.read_system();
        self.apply_theme();
        self.refresh_status();
        self.refresh_download();
        self.update_timers();
    }

    fn hk_press(&self, text: &str, ctrl: bool, alt: bool, shift: bool) {
        let c = text.chars().next().unwrap_or('\0');
        let key = match c {
            ' ' => Some("Space".to_string()),
            '\u{f704}'..='\u{f71b}' => Some(format!("F{}", c as u32 - 0xf704 + 1)),
            '\u{1}'..='\u{1a}' if ctrl => Some(((c as u8 + 64) as char).to_string()),
            c if c.is_alphanumeric() => Some(c.to_uppercase().to_string()),
            _ => None,
        };
        let w = self.win();
        let b = w.global::<Bridge>();
        let Some(key) = key else { return };
        let is_f = key.len() > 1 && key.starts_with('F') && key[1..].chars().all(|c| c.is_ascii_digit());
        let mut parts = Vec::new();
        for (on, n) in [(ctrl, "Ctrl"), (alt, "Alt"), (shift, "Shift")] {
            if on {
                parts.push(n.to_string());
            }
        }
        parts.push(key);
        let valid = is_f || parts.len() > 1;
        let label = parts.join(" + ");
        let taken = valid && self.backend.borrow().check_hotkey(&label) == HotkeyCheck::Taken;
        b.set_hk_label(s(&label));
        self.st.borrow_mut().hk_label = label;
        b.set_hk_keys(model(parts.into_iter().map(s).collect()));
        b.set_hk_valid(valid);
        b.set_hk_taken(taken);
    }

    fn snippet_check(&self, old: i32, phrase: &str) {
        let editing = self.snippet_name(old);
        let err = match self.backend.borrow().check_snippet(phrase, editing.as_deref()) {
            Ok(()) => "",
            Err(SnippetError::Empty) => "empty",
            Err(SnippetError::Taken) => "taken",
        };
        self.win().global::<Bridge>().set_snippet_error(s(err));
    }

    fn snippet_name(&self, i: i32) -> Option<String> {
        (i >= 0).then(|| self.backend.borrow().snippets().get(i as usize).map(|x| x.phrase.clone())).flatten()
    }

    fn style_app(&self, i: i32) -> Option<String> {
        self.backend.borrow().styles().get(i as usize).map(|x| x.app.clone())
    }
}

fn wire(ui: &Rc<Ui>, win: &MainWindow) {
    let b = win.global::<Bridge>();
    macro_rules! on {
        ($setter:ident, |$ui:ident $(, $a:ident)*| $body:expr) => {{
            let $ui = ui.clone();
            b.$setter(move |$($a),*| $body);
        }};
    }
    on!(on_go, |ui, p| ui.go(p));
    on!(on_go_setup, |ui, p| ui.go_setup(p));
    on!(on_go_settings_tab, |ui, t| {
        ui.st.borrow_mut().tab = t;
        ui.win().global::<Bridge>().set_settings_tab(t);
        ui.refresh_models();
        ui.refresh_settings();
    });
    on!(on_drag_window, |ui| ui.drag());
    on!(on_resize_window, |ui, d| ui.resize(d));
    on!(on_minimise, |ui| ui.win().window().set_minimized(true));
    on!(on_toggle_maximise, |ui| ui.toggle_maximise());
    on!(on_close_window, |ui| {
        let _ = ui.win().hide();
    });
    on!(on_resized, |ui, w, _h| ui.resized(w));

    // History
    on!(on_search, |ui, q| ui.search(q.to_string()));
    on!(on_select_take, |ui, i| {
        ui.st.borrow_mut().sel_take = i;
        ui.win().global::<Bridge>().set_selected_take(i);
    });
    on!(on_copy_take, |ui, i| ui.copy_take(i));
    on!(on_delete_take, |ui, i| {
        if let Some(id) = ui.take_id(i) {
            ui.backend.borrow_mut().delete_take(id);
            ui.st.borrow_mut().sel_take = i;
            ui.refresh_history();
            ui.refresh_settings();
            ui.update_timers();
        }
    });
    on!(on_banner_action, |ui| {
        if ui.win().global::<Bridge>().get_dictation_problem() == 1 {
            ui.open_mic_settings();
        } else {
            ui.st.borrow_mut().page = 5;
            ui.st.borrow_mut().tab = 2;
            ui.after_nav();
        }
    });

    // Dictionary
    on!(on_add_word, |ui, w| {
        ui.backend.borrow_mut().add_word(&w);
        ui.refresh_dictionary();
    });
    on!(on_rename_word, |ui, i, n| {
        let old = ui.backend.borrow().words().get(i as usize).cloned();
        if let Some(o) = old {
            ui.backend.borrow_mut().rename_word(&o, &n);
        }
        ui.refresh_dictionary();
    });
    on!(on_delete_word, |ui, i| {
        let old = ui.backend.borrow().words().get(i as usize).cloned();
        if let Some(o) = old {
            ui.backend.borrow_mut().delete_word(&o);
        }
        ui.refresh_dictionary();
    });

    // Snippets
    on!(on_check_snippet, |ui, i, p| ui.snippet_check(i, &p));
    on!(on_save_snippet, |ui, i, p, t| {
        let editing = ui.snippet_name(i);
        let _ = ui.backend.borrow_mut().save_snippet(editing.as_deref(), &p, &t);
        ui.refresh_snippets();
    });
    on!(on_delete_snippet, |ui, i| {
        if let Some(p) = ui.snippet_name(i) {
            ui.backend.borrow_mut().delete_snippet(&p);
        }
        ui.refresh_snippets();
    });

    // Styles
    on!(on_set_style, |ui, i, n| {
        let names = ui.backend.borrow().style_names();
        if let (Some(app), Some(name)) = (ui.style_app(i), names.get(n as usize)) {
            ui.backend.borrow_mut().set_style(&app, &name.0);
        }
        ui.refresh_styles();
    });
    on!(on_add_style_app, |ui, a| {
        ui.backend.borrow_mut().add_style_app(&a);
        ui.refresh_styles();
    });

    // Meetings
    on!(on_select_meeting, |ui, i| {
        ui.st.borrow_mut().sel_meeting = i;
        ui.refresh_meetings();
    });
    on!(on_set_meeting_tab, |ui, t| {
        ui.st.borrow_mut().meeting_tab = t;
        ui.win().global::<Bridge>().set_meeting_tab(t);
    });
    on!(on_start_meeting, |ui| {
        ui.backend.borrow_mut().start_meeting();
        ui.st.borrow_mut().sel_meeting = 0;
        ui.refresh_meetings();
        ui.refresh_status();
        ui.update_timers();
    });
    on!(on_stop_meeting, |ui| {
        ui.backend.borrow_mut().stop_meeting();
        ui.st.borrow_mut().sel_meeting = 0;
        ui.refresh_meetings();
        ui.refresh_status();
        ui.refresh_settings();
        ui.update_timers();
    });
    on!(on_pause_meeting, |ui| {
        let paused = ui.backend.borrow().recording().is_some_and(|r| r.paused);
        ui.backend.borrow_mut().pause_meeting(!paused);
        ui.refresh_meetings();
        ui.update_timers();
    });
    on!(on_retry_notes, |ui| {
        let id = ui.st.borrow().meeting_ids.get(ui.st.borrow().sel_meeting as usize).copied();
        if let Some(id) = id {
            ui.backend.borrow_mut().retry_notes(id);
        }
        ui.refresh_meetings();
    });
    on!(on_copy_notes, |ui| {
        let w = ui.win();
        let notes = w.global::<Bridge>().get_notes();
        let mut text = String::new();
        for n in notes.iter() {
            text.push_str(&format!("{}\n", n.heading));
            for l in n.lines.iter() {
                text.push_str(&format!("{l}\n"));
            }
            text.push('\n');
        }
        platform::set_clipboard(text.trim_end());
    });
    on!(on_delete_audio, |ui| {
        let id = ui.st.borrow().meeting_ids.get(ui.st.borrow().sel_meeting as usize).copied();
        if let Some(id) = id {
            ui.backend.borrow_mut().delete_meeting_audio(id);
        }
        ui.refresh_meetings();
        ui.refresh_settings();
    });

    // Settings
    on!(on_set_microphone, |ui, i| {
        let mics = ui.backend.borrow().microphones();
        if let Some(m) = mics.get(i as usize) {
            ui.backend.borrow_mut().set_microphone(m);
        }
        ui.refresh_settings();
    });
    on!(on_set_start_with_windows, |ui, on| ui.backend.borrow_mut().set_start_with_windows(on));
    on!(on_set_appearance, |ui, i| {
        ui.backend.borrow_mut().set_appearance([Appearance::Windows, Appearance::Light, Appearance::Dark][i.clamp(0, 2) as usize]);
        ui.apply_theme();
    });
    on!(on_set_acrylic_blur, |ui, on| {
        ui.backend.borrow_mut().set_acrylic_blur(on);
        ui.apply_theme();
    });
    on!(on_hk_begin, |ui| {
        let w = ui.win();
        let b = w.global::<Bridge>();
        b.set_hk_keys(model(vec![]));
        b.set_hk_valid(false);
        b.set_hk_taken(false);
        b.set_hk_label(s(""));
        ui.st.borrow_mut().hk_label.clear();
    });
    on!(on_hk_press, |ui, t, c, a, sh| ui.hk_press(&t, c, a, sh));
    on!(on_hk_save, |ui| {
        let label = ui.st.borrow().hk_label.clone();
        if !label.is_empty() {
            ui.backend.borrow_mut().set_hotkey(&label);
        }
        ui.refresh_settings();
        ui.refresh_status();
    });
    on!(on_set_cleanup_mode, |ui, i| {
        ui.st.borrow_mut().cleanup_choice = i;
        if i == 0 {
            ui.backend.borrow_mut().turn_cleanup_off();
        }
        ui.refresh_settings();
        ui.refresh_status();
    });
    on!(on_check_cleanup, |ui, mode, provider, text| {
        let providers = ui.backend.borrow().providers();
        let p = providers.get(provider as usize).cloned().unwrap_or_default();
        let m = if mode == 2 { CleanupMode::OwnServer } else { CleanupMode::Cloud };
        let _ = ui.backend.borrow_mut().check_cleanup(m, &p, &text);
        ui.refresh_settings();
        ui.refresh_status();
        ui.refresh_styles();
    });
    on!(on_remove_cleanup_key, |ui| {
        ui.backend.borrow_mut().remove_cleanup_key();
        ui.refresh_settings();
        ui.refresh_status();
        ui.refresh_styles();
    });
    on!(on_pick_model, |ui, i| {
        let models = ui.backend.borrow().models();
        if let Some(m) = models.get(i as usize) {
            match m.state {
                ModelState::NotInstalled => ui.backend.borrow_mut().start_download(&m.id),
                ModelState::Installed => ui.backend.borrow_mut().use_model(&m.id),
                _ => {}
            }
        }
        ui.refresh_models();
        ui.refresh_status();
        ui.update_timers();
    });
    on!(on_wipe, |ui, k| {
        let what = [Wipe::History, Wipe::MeetingAudio, Wipe::Everything][k.clamp(0, 2) as usize];
        ui.backend.borrow_mut().wipe(what);
        ui.refresh_all();
        ui.update_timers();
    });
    on!(on_open_data_folder, |ui| ui.backend.borrow_mut().open_data_folder());

    // Setup
    on!(on_pick_setup_model, |ui, i| {
        ui.st.borrow_mut().setup_model = i as usize;
        ui.refresh_models();
    });
    on!(on_setup_microphone, |ui, i| {
        let mics = ui.backend.borrow().microphones();
        if let Some(m) = mics.get(i as usize) {
            ui.backend.borrow_mut().set_microphone(m);
        }
        ui.refresh_settings();
    });
    on!(on_start_download, |ui| {
        let models = ui.backend.borrow().models();
        let pick = ui.st.borrow().setup_model;
        if let Some(m) = models.get(pick) {
            ui.backend.borrow_mut().start_download(&m.id);
        }
        ui.refresh_download();
        ui.refresh_models();
        ui.update_timers();
    });
    on!(on_cancel_download, |ui| {
        ui.backend.borrow_mut().cancel_download();
        ui.refresh_download();
        ui.refresh_models();
        ui.update_timers();
    });
    on!(on_resume_download, |ui| {
        ui.backend.borrow_mut().resume_download();
        ui.refresh_download();
        ui.update_timers();
    });
    on!(on_finish_setup, |ui| {
        ui.backend.borrow_mut().finish_setup();
        ui.go(0);
    });
    on!(on_open_mic_settings, |ui| ui.open_mic_settings());
    on!(on_try_take, |ui| {
        if let Some(t) = ui.backend.borrow_mut().try_it_take() {
            let w = ui.win();
            let b = w.global::<Bridge>();
            let cur = b.get_try_text();
            b.set_try_text(s(if cur.is_empty() { t } else { format!("{cur} {t}") }));
        }
    });
    on!(on_copy_text, |_ui, t| {
        platform::set_clipboard(&t);
    });
}

/// Run the window on `backend` until it is closed (or, with the tray, until Quit).
pub fn run_with(backend: Box<dyn AppBackend>, opts: Options, tgt: Option<&str>) -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new().backend_name("winit".into()).renderer_name("software".into()).select()?;
    let win = MainWindow::new()?;
    let first_run = backend.needs_setup();
    let ui = Rc::new(Ui {
        win: win.as_weak(),
        backend: RefCell::new(backend),
        st: RefCell::new(St {
            sys: System::default(),
            page: 0,
            step: if first_run { 0 } else { -1 },
            tab: 0,
            query: String::new(),
            sel_take: 0,
            take_ids: vec![],
            meeting_ids: vec![],
            sel_meeting: 0,
            meeting_tab: 0,
            setup_model: 0,
            skipped_model: false,
            cleanup_choice: 0,
            hk_label: String::new(),
            baked: None,
            sprites: None,
            t0: std::time::Instant::now(),
            ribbon: Timers::Off,
            poll: Timers::Off,
        }),
        opts: opts.clone(),
        ribbon_timer: Timer::default(),
        poll_timer: Timer::default(),
        one_shot: Timer::default(),
    });
    wire(&ui, &win);

    let size = opts.size.unwrap_or((1120, 720));
    win.window().set_size(slint::LogicalSize::new(size.0 as f32, size.1 as f32));
    win.global::<Bridge>().set_compact((size.0 as f32) < 960.0);

    ui.read_system();
    ui.apply_theme();
    if let Some(t) = tgt.and_then(target) {
        let mut st = ui.st.borrow_mut();
        st.page = t.page;
        st.tab = t.tab;
        st.step = if t.step >= 0 { t.step } else { -1 };
        st.query = t.query.to_string();
        st.cleanup_choice = if t.tab == 1 && (t.scenario.cleanup_on || t.scenario.cleanup_refused) { 1 } else { 0 };
    }
    ui.refresh_all();
    if ui.st.borrow().step == 1 {
        ui.backend.borrow_mut().start_mic_test();
    }
    if ui.st.borrow().step == 3 {
        win.global::<Bridge>().set_try_text("The meeting moved to three.".into());
    }
    ui.update_timers();
    ui.tick_ribbon();

    // The Windows settings, read again only when one of them changes.
    {
        let weak = win.as_weak();
        platform::watch(move || {
            let weak = weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(w) = weak.upgrade() {
                    w.global::<Bridge>().invoke_system_changed();
                }
            });
        });
    }
    {
        let ui2 = ui.clone();
        win.global::<Bridge>().on_system_changed(move || ui2.on_focus());
    }

    // Window events: regain focus, scale changes.
    {
        let ui2 = ui.clone();
        win.window().on_winit_window_event(move |_w, e| {
            use winit::event::WindowEvent as E;
            match e {
                E::Focused(true) | E::ScaleFactorChanged { .. } | E::ThemeChanged(_) => {
                    let ui3 = ui2.clone();
                    slint::Timer::single_shot(Duration::ZERO, move || ui3.on_focus());
                }
                _ => {}
            }
            slint::winit_030::EventResult::Propagate
        });
    }
    win.window().on_close_requested(|| CloseRequestResponse::HideWindow);

    if let Some(d) = tgt.and_then(target).and_then(|t| t.dialog) {
        let ui2 = ui.clone();
        let weak = win.as_weak();
        slint::Timer::single_shot(Duration::from_millis(50), move || {
            if let Some(w) = weak.upgrade() {
                match d {
                    "snippet" => w.invoke_open_snippet(-1, "sign off".into(), "Best regards,\nSam".into()),
                    "hotkey" => {
                        w.invoke_open_hotkey();
                        // The dialog clears its keys when it is built, so press after that.
                        let ui3 = ui2.clone();
                        slint::Timer::single_shot(Duration::from_millis(150), move || ui3.hk_press(" ", true, false, false));
                    }
                    _ => w.invoke_open_confirm(0),
                }
            }
        });
    }

    let _tray = if opts.no_tray { None } else { make_tray(&win, &ui) };
    win.show()?;
    // Acrylic needs the real window, which exists only now.
    ui.apply_theme();
    ui.resized(win.window().size().width as f32 / win.window().scale_factor());
    ui.rebake();
    slint::run_event_loop()?;
    drop(ui);
    Ok(())
}

fn make_tray(win: &MainWindow, ui: &Rc<Ui>) -> Option<Tray> {
    let tray = Tray::new().ok()?;
    let sys = ui.st.borrow().sys;
    let ink = if sys.taskbar_dark { [255, 255, 255] } else { [23, 20, 26] };
    tray.set_mark(Image::from_rgba8(glass::mark_icon(32, ink)));
    let weak = win.as_weak();
    let show = move |page: Option<i32>| {
        if let Some(w) = weak.upgrade() {
            let _ = w.show();
            w.window().set_minimized(false);
            if let Some(p) = page {
                w.global::<Bridge>().invoke_go(p);
            }
        }
    };
    {
        let show = show.clone();
        tray.on_open(move || show(None));
    }
    {
        let show = show.clone();
        let ui = ui.clone();
        tray.on_meeting(move || {
            show(Some(4));
            ui.backend.borrow_mut().start_meeting();
            ui.refresh_meetings();
            ui.refresh_status();
            ui.update_timers();
        });
    }
    tray.on_settings(move || show(Some(5)));
    tray.on_quit(|| {
        let _ = slint::quit_event_loop();
    });
    Some(tray)
}

/// The sample backend, set up for a wireframe screen when one is named.
pub fn run(opts: Options) -> Result<(), slint::PlatformError> {
    let screen = opts.screen.clone();
    let scenario = screen.as_deref().and_then(target).map(|t| t.scenario).unwrap_or_default();
    run_with(Box::new(SampleBackend::new(scenario)), opts, screen.as_deref())
}
