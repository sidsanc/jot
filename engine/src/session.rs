// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

use crate::capture::{Capture, MemoryCapture};
use crate::library::{HistoryHow, Library, Meeting};
use crate::resolver::resolve;
use crate::rewrite::{PassthroughRewrite, Rewrite, RewriteError};
use crate::speech::Speech;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Listening,
    Transcribing,
    Resolving,
    Delivering,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Inserted,
    Copied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub take_id: u64,
    pub text: String,
    pub used_snippet: bool,
    pub style_id: Option<String>,
    pub audio_discarded: bool,
    pub rewrite_skipped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    ModelNotReady,
    NotListening,
    EmptyTranscript,
    UnknownTake,
}

struct Active {
    id: u64,
    app: Option<String>,
    meeting: bool,
}

#[derive(Clone)]
struct Pending {
    outcome: Outcome,
}

pub struct Session<S: Speech, R: Rewrite = PassthroughRewrite> {
    speech: S,
    library: Library,
    phase: Phase,
    next_id: u64,
    active: Option<Active>,
    pending: Vec<Pending>,
    meeting: bool,
    capture: MemoryCapture,
    rewrite: R,
}

impl<S: Speech> Session<S, PassthroughRewrite> {
    pub fn new(speech: S) -> Self {
        Self::with_rewrite(speech, PassthroughRewrite::new())
    }
}

impl<S: Speech, R: Rewrite> Session<S, R> {
    pub fn with_rewrite(speech: S, rewrite: R) -> Self {
        Self {
            speech,
            library: Library::new(),
            phase: Phase::Idle,
            next_id: 1,
            active: None,
            pending: Vec::new(),
            meeting: false,
            capture: MemoryCapture::new(),
            rewrite,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn library(&self) -> &Library {
        &self.library
    }

    pub fn library_mut(&mut self) -> &mut Library {
        &mut self.library
    }

    pub fn set_rewrite_enabled(&mut self, enabled: bool) {
        self.rewrite.set_enabled(enabled);
    }

    pub fn rewrite_enabled(&self) -> bool {
        self.rewrite.enabled()
    }

    pub fn begin_meeting(&mut self) {
        self.meeting = true;
    }

    pub fn end_meeting(&mut self) {
        self.meeting = false;
    }

    pub fn start_in_app(&mut self, app: Option<&str>) -> Result<u64, SessionError> {
        if !self.speech.ready() {
            return Err(SessionError::ModelNotReady);
        }
        if self.active.is_some() {
            self.cancel();
        }
        let id = self.next_id;
        self.next_id += 1;
        self.speech.reset();
        self.active = Some(Active {
            id,
            app: app.map(|a| a.to_string()),
            meeting: self.meeting,
        });
        self.capture.discard();
        self.phase = Phase::Listening;
        Ok(id)
    }

    pub fn push_audio(&mut self, pcm: &[i16]) -> Result<(), SessionError> {
        if self.active.is_none() || self.phase != Phase::Listening {
            return Err(SessionError::NotListening);
        }
        self.capture.push(pcm);
        self.speech.push(pcm);
        Ok(())
    }

    pub fn partial(&self) -> String {
        if self.phase == Phase::Listening {
            self.speech.partial()
        } else {
            String::new()
        }
    }

    pub fn stop(&mut self) -> Result<Outcome, SessionError> {
        let active = self.active.take().ok_or(SessionError::NotListening)?;
        self.phase = Phase::Transcribing;
        let transcript = self.speech.finish();
        let audio_discarded = !active.meeting;
        if transcript.trim().is_empty() {
            self.capture.discard();
            self.phase = self.resting_phase();
            return Err(SessionError::EmptyTranscript);
        }
        self.phase = Phase::Resolving;
        let resolved = resolve(&transcript, active.app.as_deref(), &self.library);
        let audio = if active.meeting {
            self.capture.take()
        } else {
            self.capture.discard();
            Vec::new()
        };
        if active.meeting {
            self.library.save_meeting(Meeting {
                id: active.id,
                transcript: transcript.clone(),
                audio,
                notes: None,
                notes_failed: false,
            });
        }
        let attempt = self.rewrite.enabled() && !resolved.used_snippet;
        let (text, rewrite_skipped) = if attempt {
            match self.rewrite.rewrite(&resolved.text) {
                Ok(cleaned) if !cleaned.trim().is_empty() => (cleaned, false),
                Ok(_) | Err(RewriteError) => (resolved.text, true),
            }
        } else {
            (resolved.text, true)
        };
        let outcome = Outcome {
            take_id: active.id,
            text,
            used_snippet: resolved.used_snippet,
            style_id: resolved.style_id,
            audio_discarded,
            rewrite_skipped,
        };
        self.pending.push(Pending {
            outcome: outcome.clone(),
        });
        self.phase = Phase::Delivering;
        Ok(outcome)
    }

    pub fn cancel(&mut self) {
        self.active = None;
        self.capture.discard();
        self.speech.reset();
        self.phase = self.resting_phase();
    }

    pub fn acknowledge(&mut self, take_id: u64, how: Delivery) -> Result<(), SessionError> {
        let index = self
            .pending
            .iter()
            .position(|p| p.outcome.take_id == take_id)
            .ok_or(SessionError::UnknownTake)?;
        let pending = self.pending.remove(index);
        let how = match how {
            Delivery::Inserted => HistoryHow::Inserted,
            Delivery::Copied => HistoryHow::Copied,
        };
        self.library.record(take_id, &pending.outcome.text, how);
        if self.phase == Phase::Delivering && self.pending.is_empty() && self.active.is_none() {
            self.phase = Phase::Idle;
        }
        Ok(())
    }

    pub fn dismiss(&mut self, take_id: u64) -> Result<(), SessionError> {
        let before = self.pending.len();
        self.pending.retain(|p| p.outcome.take_id != take_id);
        if self.pending.len() == before {
            return Err(SessionError::UnknownTake);
        }
        if self.phase == Phase::Delivering && self.pending.is_empty() && self.active.is_none() {
            self.phase = Phase::Idle;
        }
        Ok(())
    }

    pub fn fail_meeting_notes(&mut self, id: u64) -> Result<(), SessionError> {
        let meeting = self
            .library
            .meeting_mut(id)
            .ok_or(SessionError::UnknownTake)?;
        meeting.notes = None;
        meeting.notes_failed = true;
        Ok(())
    }

    pub fn retry_meeting_notes(&mut self, id: u64, notes: &str) -> Result<(), SessionError> {
        let meeting = self
            .library
            .meeting_mut(id)
            .ok_or(SessionError::UnknownTake)?;
        meeting.notes = Some(notes.to_string());
        meeting.notes_failed = false;
        Ok(())
    }

    fn resting_phase(&self) -> Phase {
        if self.pending.is_empty() {
            Phase::Idle
        } else {
            Phase::Delivering
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::FixedSpeech;

    fn session(text: &str) -> Session<FixedSpeech> {
        Session::new(FixedSpeech::new(text))
    }

    fn speak(session: &mut Session<FixedSpeech>, app: Option<&str>) -> Outcome {
        session.start_in_app(app).unwrap();
        session.push_audio(&[1, 2, 3]).unwrap();
        session.stop().unwrap()
    }

    fn speak_any<R: Rewrite>(session: &mut Session<FixedSpeech, R>) -> Outcome {
        session.start_in_app(None).unwrap();
        session.push_audio(&[1, 2, 3]).unwrap();
        session.stop().unwrap()
    }

    struct ReplacingRewrite {
        text: String,
    }

    impl ReplacingRewrite {
        fn new(text: &str) -> Self {
            Self { text: text.into() }
        }
    }

    impl Rewrite for ReplacingRewrite {
        fn enabled(&self) -> bool {
            true
        }

        fn set_enabled(&mut self, _enabled: bool) {}

        fn rewrite(&mut self, _text: &str) -> Result<String, RewriteError> {
            Ok(self.text.clone())
        }
    }

    struct FailingRewrite;

    impl Rewrite for FailingRewrite {
        fn enabled(&self) -> bool {
            true
        }

        fn set_enabled(&mut self, _enabled: bool) {}

        fn rewrite(&mut self, _text: &str) -> Result<String, RewriteError> {
            Err(RewriteError)
        }
    }

    struct TakeCleanup;

    impl Rewrite for TakeCleanup {
        fn enabled(&self) -> bool {
            true
        }

        fn set_enabled(&mut self, _enabled: bool) {}

        fn rewrite(&mut self, text: &str) -> Result<String, RewriteError> {
            assert!(text.contains("transcriptors"));
            assert!(text.contains("https://github.com/nutanc/openvoiceflow"));
            Ok(
                "The current transcripts are not very efficient.\n\nIt should always be a two-step process:\n\n1. Speech-to-text.\n2. Language models."
                    .to_string(),
            )
        }
    }

    #[test]
    fn history_is_written_only_after_insert() {
        let mut session = session("hello period");
        let outcome = speak(&mut session, None);
        assert_eq!(outcome.text, "hello.");
        assert!(outcome.audio_discarded);
        assert!(session.library().history().is_empty());
        session
            .acknowledge(outcome.take_id, Delivery::Inserted)
            .unwrap();
        assert_eq!(session.library().history().len(), 1);
        assert_eq!(session.phase(), Phase::Idle);
    }

    #[test]
    fn copy_records_history_and_dismiss_does_not() {
        let mut session = session("keep this");
        let outcome = speak(&mut session, None);
        session.dismiss(outcome.take_id).unwrap();
        assert!(session.library().history().is_empty());

        let outcome = speak(&mut session, None);
        session
            .acknowledge(outcome.take_id, Delivery::Copied)
            .unwrap();
        assert_eq!(session.library().history().len(), 1);
    }

    #[test]
    fn empty_audio_stores_nothing() {
        let mut session = session("");
        session.start_in_app(None).unwrap();
        session.push_audio(&[0, 0]).unwrap();
        let err = session.stop().unwrap_err();
        assert_eq!(err, SessionError::EmptyTranscript);
        assert!(session.library().history().is_empty());
        assert_eq!(session.phase(), Phase::Idle);
    }

    #[test]
    fn missing_model_refuses_to_start() {
        let mut session = Session::new(FixedSpeech::unavailable());
        assert_eq!(
            session.start_in_app(None).unwrap_err(),
            SessionError::ModelNotReady
        );
    }

    #[test]
    fn a_second_start_cancels_the_open_take() {
        let mut session = session("first");
        let first = session.start_in_app(None).unwrap();
        session.push_audio(&[1]).unwrap();
        let second = session.start_in_app(None).unwrap();
        assert_ne!(first, second);
        session.push_audio(&[1]).unwrap();
        let outcome = session.stop().unwrap();
        assert_eq!(outcome.take_id, second);
        session
            .acknowledge(outcome.take_id, Delivery::Inserted)
            .unwrap();
        assert_eq!(session.library().history().len(), 1);
        assert_eq!(session.library().history()[0].take_id, second);
    }

    #[test]
    fn snippet_skips_style() {
        let mut session = session("ship it period");
        session.library_mut().add_snippet("ship it.", "Shipped.");
        session.library_mut().set_style("Mail", "formal");
        let outcome = speak(&mut session, Some("Mail"));
        assert!(outcome.used_snippet);
        assert_eq!(outcome.text, "Shipped.");
        assert!(outcome.style_id.is_none());
    }

    #[test]
    fn meeting_keeps_audio_and_a_normal_take_does_not() {
        let mut session = session("notes from the room");
        let normal = speak(&mut session, None);
        assert!(normal.audio_discarded);
        assert!(session.library().meeting(normal.take_id).is_none());

        session.begin_meeting();
        let meeting = speak(&mut session, None);
        assert!(!meeting.audio_discarded);
        let stored = session.library().meeting(meeting.take_id).unwrap();
        assert_eq!(stored.audio, vec![1, 2, 3]);
        session.fail_meeting_notes(meeting.take_id).unwrap();
        assert!(session.library().meeting(meeting.take_id).unwrap().audio.len() == 3);
        session
            .retry_meeting_notes(meeting.take_id, "Decisions")
            .unwrap();
        let stored = session.library().meeting(meeting.take_id).unwrap();
        assert_eq!(stored.notes.as_deref(), Some("Decisions"));
        assert!(!stored.notes_failed);
    }

    #[test]
    fn a_disabled_cleanup_leaves_the_text_alone() {
        let mut session = session("raw words");
        let outcome = speak(&mut session, None);
        assert!(outcome.rewrite_skipped);
        assert_eq!(outcome.text, "raw words");
    }

    #[test]
    fn an_enabled_cleanup_replaces_the_text() {
        let mut session = Session::with_rewrite(
            FixedSpeech::new("raw words"),
            ReplacingRewrite::new("Clean words."),
        );
        let outcome = speak_any(&mut session);
        assert!(!outcome.rewrite_skipped);
        assert_eq!(outcome.text, "Clean words.");
    }

    #[test]
    fn a_failing_cleanup_keeps_the_resolved_transcript() {
        let mut session = Session::with_rewrite(
            FixedSpeech::new("raw words"),
            FailingRewrite,
        );
        let outcome = speak_any(&mut session);
        assert!(outcome.rewrite_skipped);
        assert_eq!(outcome.text, "raw words");
    }

    #[test]
    fn this_take_uses_the_cleanup_text_without_a_network() {
        let raw = "The current transcriptors are not very efficient in it to work on the models. like how openWhispr, SpeakType, https://github.com/nutanc/openvoiceflow";
        let mut session = Session::with_rewrite(FixedSpeech::new(raw), TakeCleanup);
        let outcome = speak_any(&mut session);
        assert!(!outcome.rewrite_skipped);
        assert!(outcome.text.contains("\n\n"));
        assert!(outcome.text.contains("1. Speech-to-text"));
        assert!(outcome.text.contains("2. Language models"));
    }

    #[test]
    fn a_snippet_skips_cleanup() {
        let mut session = Session::with_rewrite(
            FixedSpeech::new("ship it period"),
            ReplacingRewrite::new("should not be used"),
        );
        session.library_mut().add_snippet("ship it.", "Shipped.");
        let outcome = speak_any(&mut session);
        assert!(outcome.used_snippet);
        assert!(outcome.rewrite_skipped);
        assert_eq!(outcome.text, "Shipped.");
    }

    #[test]
    fn cancel_stores_nothing() {
        let mut session = session("forget me");
        session.start_in_app(None).unwrap();
        session.push_audio(&[9]).unwrap();
        session.cancel();
        assert!(session.library().history().is_empty());
        assert_eq!(session.phase(), Phase::Idle);
    }
}
