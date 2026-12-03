// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// On-device speech. A shell streams 16 kHz mono samples. The engine never
/// opens a microphone itself.
pub trait Speech {
    fn ready(&self) -> bool;
    fn reset(&mut self);
    fn push(&mut self, pcm: &[i16]);
    fn partial(&self) -> String;
    fn finish(&mut self) -> String;
}

/// Test double. Production speech replaces this once a model file is verified.
#[derive(Debug, Clone)]
pub struct FixedSpeech {
    ready: bool,
    text: String,
    heard: usize,
}

impl FixedSpeech {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            ready: true,
            text: text.into(),
            heard: 0,
        }
    }

    pub fn unavailable() -> Self {
        Self {
            ready: false,
            text: String::new(),
            heard: 0,
        }
    }
}

impl Speech for FixedSpeech {
    fn ready(&self) -> bool {
        self.ready
    }

    fn reset(&mut self) {
        self.heard = 0;
    }

    fn push(&mut self, pcm: &[i16]) {
        self.heard += pcm.len();
    }

    fn partial(&self) -> String {
        if self.heard == 0 {
            String::new()
        } else {
            self.text.clone()
        }
    }

    fn finish(&mut self) -> String {
        if self.heard == 0 {
            String::new()
        } else {
            self.text.clone()
        }
    }
}
