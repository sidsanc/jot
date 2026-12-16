// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! An in-memory [`AppBackend`] with the wireframes' synthetic content.
//!
//! It makes no network calls, never opens the microphone, writes nothing to disk, registers
//! nothing with Windows and deletes no real file. Downloads, checks and meetings are simulated
//! with the clock. `Scenario` sets the state a screen needs, for tests and for `jot-ui --screen`.

use std::cell::RefCell;
use std::time::Instant;

use crate::backend::*;

#[derive(Clone, Debug)]
pub struct Scenario {
    pub first_run: bool,
    pub mic_blocked: bool,
    pub model_installed: bool,
    /// Lose the connection once the download reaches this fraction.
    pub drop_at: Option<f32>,
    /// Fail the SHA-256 check at the end of the download.
    pub mismatch: bool,
    /// Start with a download already this far along.
    pub downloading_from: Option<f32>,
    pub empty_history: bool,
    pub empty_dictionary: bool,
    pub no_meetings: bool,
    pub notes_failed: bool,
    /// Start with a meeting already recording, this many seconds in.
    pub recording_from: Option<u32>,
    pub cleanup_on: bool,
    pub cleanup_refused: bool,
    /// Download speed in megabytes a second.
    pub mb_per_sec: f32,
}

impl Default for Scenario {
    fn default() -> Self {
        Scenario {
            first_run: false,
            mic_blocked: false,
            model_installed: true,
            drop_at: None,
            mismatch: false,
            downloading_from: None,
            empty_history: false,
            empty_dictionary: false,
            no_meetings: false,
            notes_failed: false,
            recording_from: None,
            cleanup_on: false,
            cleanup_refused: false,
            mb_per_sec: 30.0,
        }
    }
}

struct Sim {
    model: String,
    total_mb: f32,
    base_mb: f32,
    started: Instant,
    phase: Phase,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Running,
    Checking(Instant),
    Stopped(f32),
    Mismatch,
    Done,
}

const CHECK_SECS: f32 = 0.7;

pub struct SampleBackend {
    sc: Scenario,
    history: Vec<Take>,
    stats: HistoryStats,
    words: Vec<String>,
    snippets: Vec<Snippet>,
    styles: Vec<AppStyle>,
    meetings: Vec<(MeetingDetail, u32)>,
    next_id: Id,
    recording: Option<(Instant, u32, bool, f32)>,
    settings: Settings,
    cleanup: Cleanup,
    mic_blocked: bool,
    setup_done: bool,
    installed: Vec<String>,
    in_use: Option<String>,
    sim: RefCell<Option<Sim>>,
    started: Instant,
}

fn take(id: Id, day: &str, time: &str, app: &str, text: &str, seconds: u32, how: How) -> Take {
    Take { id, day: day.into(), time: time.into(), app: app.into(), seconds, text: text.into(), how }
}

const LINES: [(&str, &str); 5] = [
    ("00:00", "Let's start with the pill. It moved to the bottom centre last week."),
    ("00:42", "Does it ever cover the cursor? That was the complaint before."),
    ("01:05", "No. It sits above the taskbar and stays there."),
    ("01:31", "And the Android button only shows while a field is focused?"),
    ("01:48", "Yes, like a keyboard. It goes away when you leave the field."),
];

fn transcript() -> Vec<(String, String)> {
    LINES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

fn notes() -> Notes {
    let v = |a: &str, l: &[&str]| (a.to_string(), l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    Notes::Ready(vec![
        v("Decisions", &["The pill stays at the bottom centre, above the taskbar.", "It never covers the cursor."]),
        v("To do", &["Check the pill on a second monitor.", "Test the Android button in a chat app."]),
    ])
}

fn meeting(id: Id, title: &str, when: &str, duration: &str, range: &str, audio: &str, failed: bool) -> MeetingDetail {
    MeetingDetail {
        item: MeetingItem { id, title: title.into(), when: when.into(), duration: duration.into() },
        range: range.into(),
        notes: if failed { Notes::Failed } else { notes() },
        transcript: transcript(),
        audio: Some(audio.into()),
    }
}

fn secs_text(s: u32) -> String {
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn words_in(t: &Take) -> u32 {
    t.text.split_whitespace().count() as u32
}

impl SampleBackend {
    pub fn new(sc: Scenario) -> Self {
        let history = if sc.empty_history {
            vec![]
        } else {
            vec![
                take(5, "Today", "09:41", "Outlook", "Hi team, the Windows build is ready for review on Friday. Notes are in the deck.", 12, How::Typed),
                take(4, "Today", "09:37", "Slack", "on my way, two minutes", 3, How::Typed),
                take(3, "Today", "09:20", "Visual Studio Code", "todo handle the empty transcript before insert", 5, How::Typed),
                take(2, "Today", "09:02", "Chrome", "best mechanical keyboard for rsi", 4, How::Copied),
                take(1, "Yesterday", "17:12", "Teams", "Sounds good, let's keep the hotkey on F8 for now.", 4, How::Typed),
            ]
        };
        let stats = if sc.empty_history {
            HistoryStats { words_today: 0, takes_today: 0, takes_total: 0 }
        } else {
            HistoryStats { words_today: 1284, takes_today: 38, takes_total: 1284 }
        };
        let words = if sc.empty_dictionary {
            vec![]
        } else {
            ["gRPC", "J.O.T", "Kubernetes", "Priya Raghavan", "Sancheti", "WinUI"].map(String::from).to_vec()
        };
        let sn = |a: &str, b: &str| Snippet { phrase: a.into(), text: b.into() };
        let st = |a: &str, b: &str| AppStyle { app: a.into(), style: b.into() };
        let meetings = if sc.no_meetings {
            vec![]
        } else {
            vec![
                (meeting(3, "Design review", "Today, 14:00", "42:18", "Today, 14:00 to 14:42", "38 MB", sc.notes_failed), 38),
                (meeting(2, "Weekly sync", "Monday, 10:00", "31:05", "Monday, 10:00 to 10:31", "31 MB", false), 31),
                (meeting(1, "Planning", "Friday, 16:30", "24:40", "Friday, 16:30 to 16:54", "23 MB", false), 23),
            ]
        };
        let mut b = SampleBackend {
            history,
            stats,
            words,
            snippets: vec![
                sn("my address", "221 Example Street, Springfield"),
                sn("sign off", "Thanks, Sam"),
                sn("standup", "Yesterday: / Today: / Blockers:"),
                sn("meeting link", "https://meet.example.com/sam"),
            ],
            styles: vec![
                st("Slack", "Casual"),
                st("Outlook", "Formal"),
                st("Visual Studio Code", "Exact"),
                st("All other apps", "As spoken"),
            ],
            meetings,
            next_id: 10,
            recording: sc.recording_from.map(|s| (Instant::now(), s, false, 0.0)),
            settings: Settings {
                hotkey: "F8".into(),
                microphone: "Headset (USB Audio)".into(),
                start_with_windows: true,
                appearance: Appearance::Windows,
                acrylic_blur: true,
            },
            cleanup: Cleanup {
                mode: if sc.cleanup_on { CleanupMode::Cloud } else { CleanupMode::Off },
                provider: "OpenAI".into(),
                key_saved: sc.cleanup_on,
                server: String::new(),
                refused: false,
            },
            mic_blocked: sc.mic_blocked,
            setup_done: !sc.first_run,
            installed: if sc.model_installed { vec!["small".into()] } else { vec![] },
            in_use: sc.model_installed.then(|| "small".to_string()),
            sim: RefCell::new(None),
            started: Instant::now(),
            sc,
        };
        if let Some(f) = b.sc.downloading_from {
            b.start_download("small");
            if let Some(s) = b.sim.borrow_mut().as_mut() {
                s.base_mb = s.total_mb * f;
            }
        }
        b
    }

    fn size_of(id: &str) -> u32 {
        match id {
            "small" => 488,
            "base" => 148,
            _ => 78,
        }
    }

    /// Move the simulated download along and return where it stands.
    fn step(&self) -> Download {
        let mut slot = self.sim.borrow_mut();
        let Some(s) = slot.as_mut() else { return Download::Idle };
        let model = s.model.clone();
        let received = |s: &Sim| (s.base_mb + s.started.elapsed().as_secs_f32() * self.sc.mb_per_sec).min(s.total_mb);
        if s.phase == Phase::Running {
            let r = received(s);
            if let Some(at) = self.sc.drop_at {
                if r >= s.total_mb * at && s.base_mb < s.total_mb * at {
                    s.phase = Phase::Stopped(s.total_mb * at);
                }
            }
            if r >= s.total_mb && s.phase == Phase::Running {
                s.phase = Phase::Checking(Instant::now());
            }
        }
        if let Phase::Checking(t) = s.phase {
            if t.elapsed().as_secs_f32() >= CHECK_SECS {
                s.phase = if self.sc.mismatch { Phase::Mismatch } else { Phase::Done };
            }
        }
        match s.phase {
            Phase::Running => {
                let r = received(s);
                Download::Downloading {
                    model,
                    received_mb: r as u32,
                    total_mb: s.total_mb as u32,
                    eta_secs: Some(((s.total_mb - r) / self.sc.mb_per_sec).ceil() as u32),
                }
            }
            Phase::Checking(_) => Download::Checking { model },
            Phase::Stopped(at) => Download::Stopped { model, received_mb: at as u32, total_mb: s.total_mb as u32 },
            Phase::Mismatch => Download::Mismatch { model, expected: "1be3a9b2 … ffea987b".into(), received: "7c40e1d8 … 03b9a6f2".into() },
            Phase::Done => Download::Done { model },
        }
    }

    fn settle(&mut self) {
        if let Download::Done { model } = self.step() {
            if !self.installed.contains(&model) {
                self.installed.push(model.clone());
            }
            // The model in use changes only once the new one has passed its check.
            if self.in_use.is_none() || self.setup_done {
                self.in_use = Some(model);
            }
        }
    }
}

impl AppBackend for SampleBackend {
    fn status(&self) -> Status {
        let dictation = if let Some(r) = self.recording() {
            Dictation::Meeting(r.elapsed)
        } else if self.microphone_access() == MicAccess::Blocked {
            Dictation::MicrophoneOff
        } else if self.in_use.is_none() {
            Dictation::NoModel
        } else {
            Dictation::Ready
        };
        let sends_to = (self.cleanup.mode != CleanupMode::Off).then(|| match self.cleanup.mode {
            CleanupMode::OwnServer => "your server".to_string(),
            _ => self.cleanup.provider.clone(),
        });
        Status { dictation, sends_to }
    }
    fn microphone_access(&self) -> MicAccess {
        if self.mic_blocked {
            MicAccess::Blocked
        } else {
            MicAccess::Allowed
        }
    }
    fn open_microphone_settings(&mut self) {
        // Pretend the user switched the setting on and came back.
        self.mic_blocked = false;
    }
    fn version(&self) -> String {
        "0.1.0".into()
    }

    fn needs_setup(&self) -> bool {
        !self.setup_done
    }
    fn finish_setup(&mut self) {
        self.setup_done = true;
    }
    fn microphones(&self) -> Vec<String> {
        ["Headset (USB Audio)", "Microphone Array (Realtek Audio)", "Webcam Microphone"].map(String::from).to_vec()
    }
    fn set_microphone(&mut self, name: &str) {
        self.settings.microphone = name.into();
    }
    fn start_mic_test(&mut self) {}
    fn stop_mic_test(&mut self) {}
    fn mic_level(&self) -> f32 {
        let t = self.started.elapsed().as_secs_f32();
        (0.55 + 0.35 * (t * 7.0).sin() * (t * 2.3).sin()).clamp(0.0, 1.0)
    }
    fn try_it_take(&mut self) -> Option<String> {
        Some("The meeting moved to three.".into())
    }

    fn models(&self) -> Vec<Model> {
        let dl = self.step();
        [("small", "Small", "Recommended. Most accurate."), ("base", "Base", "Faster on older PCs."), ("tiny", "Tiny", "Fastest, least accurate.")]
            .iter()
            .map(|(id, name, blurb)| {
                let state = match &dl {
                    Download::Downloading { model, received_mb, total_mb, .. } if model == id => {
                        ModelState::Getting((received_mb * 100 / total_mb.max(&1)) as u8)
                    }
                    Download::Checking { model } if model == id => ModelState::Getting(100),
                    _ if self.in_use.as_deref() == Some(id) => ModelState::InUse,
                    _ if self.installed.iter().any(|m| m == id) => ModelState::Installed,
                    _ => ModelState::NotInstalled,
                };
                Model { id: id.to_string(), name: name.to_string(), blurb: blurb.to_string(), size_mb: Self::size_of(id), state }
            })
            .collect()
    }
    fn start_download(&mut self, model: &str) {
        let total = Self::size_of(model) as f32;
        *self.sim.borrow_mut() = Some(Sim { model: model.into(), total_mb: total, base_mb: 0.0, started: Instant::now(), phase: Phase::Running });
    }
    fn cancel_download(&mut self) {
        *self.sim.borrow_mut() = None;
    }
    fn resume_download(&mut self) {
        if let Some(s) = self.sim.borrow_mut().as_mut() {
            if let Phase::Stopped(at) = s.phase {
                s.base_mb = at;
                s.started = Instant::now();
                s.phase = Phase::Running;
            }
        }
        // A scenario's connection loss happens once.
        self.sc.drop_at = None;
    }
    fn download(&self) -> Download {
        self.step()
    }
    fn use_model(&mut self, model: &str) {
        if self.installed.iter().any(|m| m == model) {
            self.in_use = Some(model.into());
        }
    }
    fn dismiss_download(&mut self) {
        self.settle();
        *self.sim.borrow_mut() = None;
    }

    fn history(&self, query: &str) -> Vec<Take> {
        let q = query.trim().to_lowercase();
        self.history.iter().filter(|t| q.is_empty() || t.text.to_lowercase().contains(&q)).cloned().collect()
    }
    fn history_stats(&self) -> HistoryStats {
        self.stats.clone()
    }
    fn delete_take(&mut self, id: Id) {
        if let Some(i) = self.history.iter().position(|t| t.id == id) {
            let t = self.history.remove(i);
            self.stats.takes_total = self.stats.takes_total.saturating_sub(1);
            if t.day == "Today" {
                self.stats.takes_today = self.stats.takes_today.saturating_sub(1);
                self.stats.words_today = self.stats.words_today.saturating_sub(words_in(&t));
            }
        }
    }

    fn words(&self) -> Vec<String> {
        self.words.clone()
    }
    fn add_word(&mut self, word: &str) {
        let w = word.trim();
        if !w.is_empty() && !self.words.iter().any(|x| x.eq_ignore_ascii_case(w)) {
            self.words.push(w.into());
            self.words.sort_by_key(|x| x.to_lowercase());
        }
    }
    fn rename_word(&mut self, old: &str, new: &str) {
        let n = new.trim();
        if let (Some(i), false) = (self.words.iter().position(|x| x == old), n.is_empty()) {
            self.words[i] = n.into();
            self.words.sort_by_key(|x| x.to_lowercase());
        }
    }
    fn delete_word(&mut self, word: &str) {
        self.words.retain(|w| w != word);
    }

    fn snippets(&self) -> Vec<Snippet> {
        self.snippets.clone()
    }
    fn check_snippet(&self, phrase: &str, editing: Option<&str>) -> Result<(), SnippetError> {
        let p = phrase.trim().to_lowercase();
        if p.is_empty() {
            Err(SnippetError::Empty)
        } else if self.snippets.iter().any(|s| s.phrase.to_lowercase() == p && Some(s.phrase.as_str()) != editing) {
            Err(SnippetError::Taken)
        } else {
            Ok(())
        }
    }
    fn save_snippet(&mut self, editing: Option<&str>, phrase: &str, text: &str) -> Result<(), SnippetError> {
        self.check_snippet(phrase, editing)?;
        let s = Snippet { phrase: phrase.trim().into(), text: text.into() };
        match editing.and_then(|e| self.snippets.iter().position(|x| x.phrase == e)) {
            Some(i) => self.snippets[i] = s,
            None => self.snippets.push(s),
        }
        Ok(())
    }
    fn delete_snippet(&mut self, phrase: &str) {
        self.snippets.retain(|s| s.phrase != phrase);
    }

    fn styles(&self) -> Vec<AppStyle> {
        self.styles.clone()
    }
    fn style_names(&self) -> Vec<(String, String)> {
        [
            ("As spoken", "Punctuation only"),
            ("Casual", "Lowercase start, no full stop at the end"),
            ("Formal", "Full sentences, capitalised"),
            ("Exact", "Your words only, no punctuation added"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
    }
    fn set_style(&mut self, app: &str, style: &str) {
        if let Some(s) = self.styles.iter_mut().find(|s| s.app == app) {
            s.style = style.into();
        }
    }
    fn add_style_app(&mut self, app: &str) {
        let a = app.trim();
        if !a.is_empty() && !self.styles.iter().any(|s| s.app.eq_ignore_ascii_case(a)) {
            let at = self.styles.len().saturating_sub(1);
            self.styles.insert(at, AppStyle { app: a.into(), style: "As spoken".into() });
        }
    }

    fn meetings(&self) -> Vec<MeetingItem> {
        let mut v = Vec::new();
        if let Some(r) = self.recording() {
            v.push(MeetingItem { id: 0, title: "Recording now".into(), when: format!("Started {}", r.started), duration: r.elapsed });
        }
        v.extend(self.meetings.iter().map(|(m, _)| m.item.clone()));
        v
    }
    fn meeting(&self, id: Id) -> Option<MeetingDetail> {
        self.meetings.iter().find(|(m, _)| m.item.id == id).map(|(m, _)| m.clone())
    }
    fn recording(&self) -> Option<Recording> {
        self.recording.map(|(t, offset, paused, held)| {
            let secs = if paused { held } else { t.elapsed().as_secs_f32() + offset as f32 } as u32;
            Recording { started: "15:00".into(), elapsed: secs_text(secs), microphone: self.settings.microphone.clone(), paused }
        })
    }
    fn start_meeting(&mut self) {
        self.recording = Some((Instant::now(), self.sc.recording_from.take().unwrap_or(0), false, 0.0));
    }
    fn stop_meeting(&mut self) {
        if let Some((t, off, paused, held)) = self.recording.take() {
            let secs = if paused { held } else { t.elapsed().as_secs_f32() + off as f32 } as u32;
            self.next_id += 1;
            let mut m = meeting(self.next_id, "Meeting", "Today, 15:00", &secs_text(secs), "Today, 15:00", "1 MB", false);
            m.item.duration = secs_text(secs);
            self.meetings.insert(0, (m, 1));
        }
    }
    fn pause_meeting(&mut self, paused: bool) {
        if let Some((t, off, p, held)) = self.recording.as_mut() {
            if paused && !*p {
                *held = t.elapsed().as_secs_f32() + *off as f32;
            } else if !paused && *p {
                *t = Instant::now();
                *off = *held as u32;
            }
            *p = paused;
        }
    }
    fn retry_notes(&mut self, id: Id) {
        if let Some((m, _)) = self.meetings.iter_mut().find(|(m, _)| m.item.id == id) {
            m.notes = notes();
        }
    }
    fn delete_meeting_audio(&mut self, id: Id) {
        if let Some((m, mb)) = self.meetings.iter_mut().find(|(m, _)| m.item.id == id) {
            m.audio = None;
            *mb = 0;
        }
    }

    fn settings(&self) -> Settings {
        self.settings.clone()
    }
    fn set_start_with_windows(&mut self, on: bool) {
        self.settings.start_with_windows = on;
    }
    fn set_appearance(&mut self, a: Appearance) {
        self.settings.appearance = a;
    }
    fn set_acrylic_blur(&mut self, on: bool) {
        self.settings.acrylic_blur = on;
    }
    fn check_hotkey(&self, label: &str) -> HotkeyCheck {
        if label == "Ctrl + Space" {
            HotkeyCheck::Taken
        } else {
            HotkeyCheck::Free
        }
    }
    fn set_hotkey(&mut self, label: &str) -> HotkeyCheck {
        let c = self.check_hotkey(label);
        if c == HotkeyCheck::Free {
            self.settings.hotkey = label.into();
        }
        c
    }

    fn cleanup(&self) -> Cleanup {
        let mut c = self.cleanup.clone();
        c.refused = c.refused || (self.sc.cleanup_refused && c.mode == CleanupMode::Off);
        c
    }
    fn providers(&self) -> Vec<String> {
        ["OpenAI", "Anthropic", "Google"].map(String::from).to_vec()
    }
    fn check_cleanup(&mut self, mode: CleanupMode, provider: &str, key_or_address: &str) -> Result<(), Refused> {
        // Sample rule: a key of 20 characters or more works; a server address must be https.
        let ok = match mode {
            CleanupMode::Cloud => key_or_address.trim().len() >= 20,
            CleanupMode::OwnServer => key_or_address.trim().starts_with("https://"),
            CleanupMode::Off => true,
        };
        self.sc.cleanup_refused = false;
        self.cleanup.refused = !ok;
        if ok {
            self.cleanup.mode = mode;
            self.cleanup.provider = provider.into();
            self.cleanup.key_saved = mode == CleanupMode::Cloud;
            self.cleanup.server = if mode == CleanupMode::OwnServer { key_or_address.into() } else { String::new() };
            Ok(())
        } else {
            self.cleanup.mode = CleanupMode::Off;
            Err(Refused)
        }
    }
    fn remove_cleanup_key(&mut self) {
        self.cleanup.key_saved = false;
        self.cleanup.mode = CleanupMode::Off;
    }
    fn turn_cleanup_off(&mut self) {
        self.cleanup.mode = CleanupMode::Off;
        self.cleanup.refused = false;
        self.sc.cleanup_refused = false;
    }

    fn privacy(&self) -> Privacy {
        let with_audio: Vec<_> = self.meetings.iter().filter(|(m, _)| m.audio.is_some()).collect();
        Privacy {
            takes: self.stats.takes_total,
            recordings: with_audio.len() as u32,
            recordings_mb: with_audio.iter().map(|(_, mb)| *mb).sum(),
        }
    }
    fn wipe(&mut self, what: Wipe) {
        let audio = |s: &mut Self| {
            for (m, mb) in s.meetings.iter_mut() {
                m.audio = None;
                *mb = 0;
            }
        };
        match what {
            Wipe::History => {
                self.history.clear();
                self.stats = HistoryStats { words_today: 0, takes_today: 0, takes_total: 0 };
            }
            Wipe::MeetingAudio => audio(self),
            Wipe::Everything => {
                self.history.clear();
                self.stats = HistoryStats { words_today: 0, takes_today: 0, takes_total: 0 };
                self.words.clear();
                self.snippets.clear();
                self.meetings.clear();
                self.styles.retain(|s| s.app == "All other apps");
                self.cleanup.key_saved = false;
                self.cleanup.mode = CleanupMode::Off;
            }
        }
    }
    fn open_data_folder(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_search_and_delete() {
        let mut b = SampleBackend::new(Scenario::default());
        assert_eq!(b.history("").len(), 5);
        assert_eq!(b.history("KEYBOARD").len(), 1);
        assert!(b.history("invoice").is_empty());
        b.delete_take(2);
        assert_eq!(b.history("keyboard").len(), 0);
        assert_eq!(b.history_stats().takes_total, 1283);
    }

    #[test]
    fn snippet_phrase_rules() {
        let mut b = SampleBackend::new(Scenario::default());
        assert_eq!(b.check_snippet("", None), Err(SnippetError::Empty));
        assert_eq!(b.check_snippet("Sign Off", None), Err(SnippetError::Taken));
        assert_eq!(b.check_snippet("sign off", Some("sign off")), Ok(()));
        b.save_snippet(None, "thanks", "Many thanks").unwrap();
        assert_eq!(b.snippets().len(), 5);
        b.save_snippet(Some("thanks"), "cheers", "Cheers").unwrap();
        assert!(b.snippets().iter().any(|s| s.phrase == "cheers") && !b.snippets().iter().any(|s| s.phrase == "thanks"));
    }

    #[test]
    fn dictionary_ignores_duplicates_and_blanks() {
        let mut b = SampleBackend::new(Scenario::default());
        b.add_word("  grpc ");
        b.add_word("");
        assert_eq!(b.words().len(), 6);
        b.add_word("Zig");
        assert_eq!(b.words().last().unwrap(), "Zig");
        b.rename_word("Zig", "Ziggy");
        b.delete_word("Ziggy");
        assert_eq!(b.words().len(), 6);
    }

    #[test]
    fn hotkey_taken_is_not_saved() {
        let mut b = SampleBackend::new(Scenario::default());
        assert_eq!(b.set_hotkey("Ctrl + Space"), HotkeyCheck::Taken);
        assert_eq!(b.settings().hotkey, "F8");
        assert_eq!(b.set_hotkey("F9"), HotkeyCheck::Free);
        assert_eq!(b.settings().hotkey, "F9");
    }

    #[test]
    fn refused_key_leaves_cleanup_off() {
        let mut b = SampleBackend::new(Scenario::default());
        assert!(b.check_cleanup(CleanupMode::Cloud, "OpenAI", "sk-example-123").is_err());
        assert_eq!(b.cleanup().mode, CleanupMode::Off);
        assert!(b.cleanup().refused);
        assert!(b.check_cleanup(CleanupMode::Cloud, "OpenAI", "sk-example-1234567890123").is_ok());
        assert_eq!(b.status().sends_to.as_deref(), Some("OpenAI"));
    }

    #[test]
    fn download_drops_resumes_and_finishes() {
        let mut b = SampleBackend::new(Scenario { model_installed: false, drop_at: Some(0.62), ..Scenario::default() });
        b.start_download("tiny");
        assert!(matches!(b.download(), Download::Downloading { .. }));
        std::thread::sleep(std::time::Duration::from_millis(1800));
        assert!(matches!(b.download(), Download::Stopped { received_mb: 48, total_mb: 78, .. }), "{:?}", b.download());
        b.resume_download();
        std::thread::sleep(std::time::Duration::from_millis(1500));
        assert!(matches!(b.download(), Download::Checking { .. } | Download::Done { .. }));
        std::thread::sleep(std::time::Duration::from_millis(900));
        assert!(matches!(b.download(), Download::Done { .. }));
        b.dismiss_download();
        assert!(matches!(b.models()[2].state, ModelState::InUse));
        assert_eq!(b.status().dictation, Dictation::Ready);
    }

    #[test]
    fn mismatch_reports_both_hashes() {
        let mut b = SampleBackend::new(Scenario { model_installed: false, mismatch: true, ..Scenario::default() });
        b.start_download("tiny");
        // The sample clock decides when the check ends, so wait for it rather than guess.
        for _ in 0..80 {
            if !matches!(b.download(), Download::Downloading { .. } | Download::Checking { .. }) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(matches!(b.download(), Download::Mismatch { .. }), "{:?}", b.download());
    }

    #[test]
    fn states_follow_the_scenario() {
        let b = SampleBackend::new(Scenario { mic_blocked: true, ..Scenario::default() });
        assert_eq!(b.status().dictation, Dictation::MicrophoneOff);
        let b = SampleBackend::new(Scenario { model_installed: false, ..Scenario::default() });
        assert_eq!(b.status().dictation, Dictation::NoModel);
        let b = SampleBackend::new(Scenario { recording_from: Some(724), ..Scenario::default() });
        assert!(matches!(b.status().dictation, Dictation::Meeting(ref t) if t == "12:04"));
    }

    #[test]
    fn wipes_report_in_privacy() {
        let mut b = SampleBackend::new(Scenario::default());
        assert_eq!(b.privacy(), Privacy { takes: 1284, recordings: 3, recordings_mb: 92 });
        b.wipe(Wipe::MeetingAudio);
        assert_eq!(b.privacy().recordings, 0);
        b.wipe(Wipe::History);
        assert_eq!(b.privacy().takes, 0);
    }
}
