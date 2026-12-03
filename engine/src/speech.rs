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

/// Test double for a model that has already passed a digest check.
/// It does not read a file or run a model. The Windows shell loads the
/// real file only after `digest_matches` succeeds.
#[derive(Debug, Clone, Default)]
pub struct ModelSpeech {
    model_path: Option<String>,
    expected_digest: Option<String>,
    actual_digest: Option<String>,
    transcript: String,
    heard: usize,
}

impl ModelSpeech {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_verified_model(
        path: impl Into<String>,
        digest: impl Into<String>,
        transcript: impl Into<String>,
    ) -> Self {
        let digest = digest.into();
        Self {
            model_path: Some(path.into()),
            expected_digest: Some(digest.clone()),
            actual_digest: Some(digest),
            transcript: transcript.into(),
            heard: 0,
        }
    }

    pub fn with_mismatched_digest(path: impl Into<String>) -> Self {
        Self {
            model_path: Some(path.into()),
            expected_digest: Some("expected".into()),
            actual_digest: Some("actual".into()),
            transcript: "should not be used".into(),
            heard: 0,
        }
    }

    fn model_ready(&self) -> bool {
        match (
            self.model_path.as_deref(),
            self.expected_digest.as_deref(),
            self.actual_digest.as_deref(),
        ) {
            (Some(path), Some(expected), Some(actual))
                if !path.is_empty() && expected == actual =>
            {
                true
            }
            _ => false,
        }
    }
}

impl Speech for ModelSpeech {
    fn ready(&self) -> bool {
        self.model_ready()
    }

    fn reset(&mut self) {
        self.heard = 0;
    }

    fn push(&mut self, pcm: &[i16]) {
        self.heard += pcm.len();
    }

    fn partial(&self) -> String {
        if self.model_ready() && self.heard > 0 {
            self.transcript.clone()
        } else {
            String::new()
        }
    }

    fn finish(&mut self) -> String {
        self.partial()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_speech_refuses_without_a_matching_digest() {
        let missing = ModelSpeech::new();
        assert!(!missing.ready());
        let mismatch = ModelSpeech::with_mismatched_digest("models/tiny.bin");
        assert!(!mismatch.ready());
    }

    #[test]
    fn model_speech_accepts_a_verified_model() {
        let mut speech = ModelSpeech::with_verified_model("models/tiny.bin", "abc", "hello");
        assert!(speech.ready());
        speech.push(&[1]);
        assert_eq!(speech.finish(), "hello");
    }
}
