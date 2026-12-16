// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! The one interface between the window and everything behind it.
//!
//! The window never touches the engine, the disk, the network or the microphone itself. It asks
//! an [`AppBackend`] and shows the answer. `sample::SampleBackend` is the in-memory version used
//! by `jot-ui`; the dictation backend implements the same trait.
//!
//! # What the backend must provide
//!
//! * **Calls are quick.** They run on the UI thread. Anything slow (a download, a transcript, a
//!   cleanup check, a meeting) starts in the background, and the UI reads its progress by asking
//!   again. The UI asks only while something is in flight: a timer runs while a download is
//!   going, a meeting is recording or the microphone test page is open, and stops when it ends.
//!   Nothing is polled while the window is idle.
//! * **Strings for people are ready to show.** Times ("09:41"), day names ("Today", "Yesterday"),
//!   durations ("12:04") and sizes ("488 MB") are formatted by the backend in the user's locale
//!   and in British English where the words are ours. The UI does not parse them.
//! * **Ids are `u64`** and stable. The UI only hands back ids it was given.
//! * **Deletes are real and final.** The UI asks the user first where the design says so, then
//!   calls once. After `delete_everything` the backend must also remove the cleanup key from
//!   Windows Credential Manager.
//! * **Secrets stay in the backend.** The API key goes in through `check_cleanup` and is never
//!   handed back; `cleanup().key_saved` only says whether one exists.
//! * **Privacy defaults are one-way.** `cleanup().mode` is `Off` until the user turns it on and
//!   `check_cleanup` has succeeded. A refused key leaves it off.
//! * **The microphone is open only** between `start_mic_test` and `stop_mic_test`, while a take
//!   runs, or while a meeting records. Audio from the test is dropped.
//!
//! What the engine cannot do yet (see `design/wireframes/windows-app/README.md`): history entries
//! have no time, app or duration and cannot be deleted one at a time; the dictionary, snippets
//! and styles cannot be listed or edited; meetings have no title, time or list; and the Windows
//! shell has no meeting recording, microphone choice, key choice or download progress.

pub type Id = u64;

// ---- state of the PC -----------------------------------------------------------------------

/// Whether dictation can start right now. Shown at the bottom of the sidebar.
#[derive(Clone, PartialEq, Debug)]
pub enum Dictation {
    Ready,
    /// Windows blocks the microphone for desktop apps.
    MicrophoneOff,
    NoModel,
    /// A meeting is recording; F8 dictation is paused. Holds the clock, for example "12:04".
    Meeting(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Status {
    pub dictation: Dictation,
    /// The cleanup provider when text is being sent to one ("OpenAI"), else `None`, which the UI
    /// shows as "Stored on this PC only".
    pub sends_to: Option<String>,
}

// ---- history -------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Typed,
    Copied,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Take {
    pub id: Id,
    /// "Today", "Yesterday" or a date. Takes with the same label are grouped, newest first.
    pub day: String,
    pub time: String,
    pub app: String,
    pub seconds: u32,
    pub text: String,
    pub how: How,
}

#[derive(Clone, PartialEq, Debug)]
pub struct HistoryStats {
    pub words_today: u32,
    pub takes_today: u32,
    pub takes_total: u32,
}

// ---- setup, microphone and models ----------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MicAccess {
    Allowed,
    /// Windows privacy settings block desktop apps.
    Blocked,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ModelState {
    NotInstalled,
    /// Downloaded and checked, not the one in use.
    Installed,
    InUse,
    /// Being fetched or checked, as a whole percent. Another model stays in use meanwhile.
    Getting(u8),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub blurb: String,
    pub size_mb: u32,
    pub state: ModelState,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Download {
    Idle,
    Downloading { model: String, received_mb: u32, total_mb: u32, eta_secs: Option<u32> },
    /// All bytes are in; the SHA-256 is being checked.
    Checking { model: String },
    /// The connection dropped. The bytes so far are kept and `resume_download` continues.
    Stopped { model: String, received_mb: u32, total_mb: u32 },
    /// The SHA-256 differs. The file is already deleted. Values are shortened for display.
    Mismatch { model: String, expected: String, received: String },
    /// Checked and ready to use.
    Done { model: String },
}

// ---- dictionary, snippets, styles ----------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub struct Snippet {
    pub phrase: String,
    pub text: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct AppStyle {
    pub app: String,
    /// One of the names from `AppBackend::style_names`.
    pub style: String,
}

// ---- meetings ------------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub struct MeetingItem {
    pub id: Id,
    pub title: String,
    /// "Today, 14:00"
    pub when: String,
    /// "42:18"
    pub duration: String,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Notes {
    /// Headed sections, each a list of lines.
    Ready(Vec<(String, Vec<String>)>),
    Failed,
}

#[derive(Clone, PartialEq, Debug)]
pub struct MeetingDetail {
    pub item: MeetingItem,
    /// "Today, 14:00 to 14:42"
    pub range: String,
    pub notes: Notes,
    /// (time into the meeting, words), for example ("00:42", "Does it ever cover the cursor?")
    pub transcript: Vec<(String, String)>,
    /// "38 MB", or `None` when the audio has been deleted.
    pub audio: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Recording {
    pub started: String,
    pub elapsed: String,
    pub microphone: String,
    pub paused: bool,
}

// ---- settings ------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Appearance {
    /// Follows the Windows light or dark setting.
    Windows,
    Light,
    Dark,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// How the key is shown, for example "F8" or "Ctrl + Space".
    pub hotkey: String,
    pub microphone: String,
    pub start_with_windows: bool,
    pub appearance: Appearance,
    pub acrylic_blur: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum HotkeyCheck {
    Free,
    /// Another app holds it. The key cannot be saved.
    Taken,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CleanupMode {
    Off,
    Cloud,
    OwnServer,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Cleanup {
    pub mode: CleanupMode,
    pub provider: String,
    /// A key is stored in Windows Credential Manager. Its value is never returned.
    pub key_saved: bool,
    pub server: String,
    /// The last check failed. Cleanup is off.
    pub refused: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Privacy {
    pub takes: u32,
    pub recordings: u32,
    pub recordings_mb: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wipe {
    History,
    MeetingAudio,
    Everything,
}

/// Why a snippet cannot be saved.
#[derive(Clone, PartialEq, Debug)]
pub enum SnippetError {
    Empty,
    /// Another snippet already has this phrase.
    Taken,
}

/// The provider or server said no. The page shows its own words for it.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused;

pub trait AppBackend {
    // ---- the PC
    fn status(&self) -> Status;
    fn microphone_access(&self) -> MicAccess;
    /// Open the Windows microphone privacy page. The UI asks again when the window regains focus.
    fn open_microphone_settings(&mut self);
    fn version(&self) -> String;

    // ---- first run
    fn needs_setup(&self) -> bool;
    fn finish_setup(&mut self);
    fn microphones(&self) -> Vec<String>;
    fn set_microphone(&mut self, name: &str);
    /// Open the microphone for the level test on the setup page.
    fn start_mic_test(&mut self);
    fn stop_mic_test(&mut self);
    /// 0.0 to 1.0, smoothed. Only asked while the test is open.
    fn mic_level(&self) -> f32;
    /// The try-it page: what the F8 take that just ended typed into the box, if anything.
    /// Takes made there are not written to history.
    fn try_it_take(&mut self) -> Option<String>;

    // ---- speech models
    fn models(&self) -> Vec<Model>;
    fn start_download(&mut self, model: &str);
    /// Stop and delete what was downloaded.
    fn cancel_download(&mut self);
    fn resume_download(&mut self);
    fn download(&self) -> Download;
    /// Make an installed model the one in use.
    fn use_model(&mut self, model: &str);
    /// Clear a finished, stopped or failed download from `download()`.
    fn dismiss_download(&mut self);

    // ---- history
    /// Newest first. An empty `query` means all; otherwise takes whose text contains it.
    fn history(&self, query: &str) -> Vec<Take>;
    fn history_stats(&self) -> HistoryStats;
    fn delete_take(&mut self, id: Id);

    // ---- dictionary
    fn words(&self) -> Vec<String>;
    fn add_word(&mut self, word: &str);
    fn rename_word(&mut self, old: &str, new: &str);
    fn delete_word(&mut self, word: &str);

    // ---- snippets
    fn snippets(&self) -> Vec<Snippet>;
    /// Check a phrase before saving. `editing` is the phrase being edited, which may keep its name.
    fn check_snippet(&self, phrase: &str, editing: Option<&str>) -> Result<(), SnippetError>;
    fn save_snippet(&mut self, editing: Option<&str>, phrase: &str, text: &str) -> Result<(), SnippetError>;
    fn delete_snippet(&mut self, phrase: &str);

    // ---- styles
    fn styles(&self) -> Vec<AppStyle>;
    fn style_names(&self) -> Vec<(String, String)>;
    fn set_style(&mut self, app: &str, style: &str);
    fn add_style_app(&mut self, app: &str);

    // ---- meetings
    fn meetings(&self) -> Vec<MeetingItem>;
    fn meeting(&self, id: Id) -> Option<MeetingDetail>;
    fn recording(&self) -> Option<Recording>;
    fn start_meeting(&mut self);
    /// Stop recording. The backend writes the transcript, then the notes.
    fn stop_meeting(&mut self);
    fn pause_meeting(&mut self, paused: bool);
    fn retry_notes(&mut self, id: Id);
    fn delete_meeting_audio(&mut self, id: Id);

    // ---- settings
    fn settings(&self) -> Settings;
    fn set_start_with_windows(&mut self, on: bool);
    fn set_appearance(&mut self, a: Appearance);
    fn set_acrylic_blur(&mut self, on: bool);
    /// Ask whether a key can be used. Does not save it.
    fn check_hotkey(&self, label: &str) -> HotkeyCheck;
    fn set_hotkey(&mut self, label: &str) -> HotkeyCheck;

    fn cleanup(&self) -> Cleanup;
    fn providers(&self) -> Vec<String>;
    /// Try the key with the provider (or the server address) and, only if it works, turn cleanup
    /// on and keep the key. `Err` carries nothing the user needs beyond "refused".
    fn check_cleanup(&mut self, mode: CleanupMode, provider: &str, key_or_address: &str) -> Result<(), Refused>;
    fn remove_cleanup_key(&mut self);
    fn turn_cleanup_off(&mut self);

    fn privacy(&self) -> Privacy;
    fn wipe(&mut self, what: Wipe);
    fn open_data_folder(&mut self);
}
