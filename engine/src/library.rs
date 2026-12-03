// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryHow {
    Inserted,
    Copied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub take_id: u64,
    pub text: String,
    pub how: HistoryHow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    pub id: u64,
    pub transcript: String,
    pub audio: Vec<i16>,
    pub notes: Option<String>,
    pub notes_failed: bool,
}

#[derive(Debug, Default, Clone)]
pub struct Library {
    snippets: BTreeMap<String, String>,
    styles: BTreeMap<String, String>,
    words: Vec<String>,
    history: Vec<HistoryEntry>,
    meetings: Vec<Meeting>,
}

impl Library {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_snippet(&mut self, trigger: &str, expansion: &str) {
        self.snippets
            .insert(trigger.trim().to_lowercase(), expansion.to_string());
    }

    pub fn snippet(&self, punctuated_key: &str) -> Option<String> {
        self.snippets.get(punctuated_key).cloned()
    }

    pub fn set_style(&mut self, app: &str, style: &str) {
        self.styles
            .insert(app.trim().to_lowercase(), style.to_string());
    }

    pub fn style_for(&self, app: Option<&str>) -> Option<String> {
        let app = app?.trim().to_lowercase();
        self.styles.get(&app).cloned()
    }

    pub fn add_word(&mut self, word: &str) {
        let word = word.trim().to_string();
        if !word.is_empty() && !self.words.iter().any(|w| w.eq_ignore_ascii_case(&word)) {
            self.words.push(word);
        }
    }

    pub fn words(&self) -> &[String] {
        &self.words
    }

    pub fn record(&mut self, take_id: u64, text: &str, how: HistoryHow) {
        self.history.push(HistoryEntry {
            take_id,
            text: text.to_string(),
            how,
        });
    }

    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    pub fn save_meeting(&mut self, meeting: Meeting) {
        self.meetings.push(meeting);
    }

    pub fn meeting(&self, id: u64) -> Option<&Meeting> {
        self.meetings.iter().find(|m| m.id == id)
    }

    pub fn meeting_mut(&mut self, id: u64) -> Option<&mut Meeting> {
        self.meetings.iter_mut().find(|m| m.id == id)
    }

    pub fn delete_meeting(&mut self, id: u64) -> bool {
        let before = self.meetings.len();
        self.meetings.retain(|m| m.id != id);
        self.meetings.len() != before
    }
}
