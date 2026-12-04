// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

use jot_engine::{Delivery, PassthroughRewrite, Rewrite, Session, SessionError, Speech};

use crate::field::{Field, FieldState};
use crate::pill::Surface;

pub struct WindowsShell<S: Speech, R: Rewrite = PassthroughRewrite> {
    session: Session<S, R>,
    surface: Surface,
    cleanup_skipped: bool,
}

impl<S: Speech> WindowsShell<S, PassthroughRewrite> {
    pub fn new(speech: S) -> Self {
        Self::with_cleanup(speech, PassthroughRewrite::new())
    }
}

impl<S: Speech, R: Rewrite> WindowsShell<S, R> {
    pub fn with_cleanup(speech: S, rewrite: R) -> Self {
        Self {
            session: Session::with_rewrite(speech, rewrite),
            surface: Surface::Idle,
            cleanup_skipped: false,
        }
    }

    pub fn surface(&self) -> &Surface {
        &self.surface
    }

    pub fn cleanup_skipped(&self) -> bool {
        self.cleanup_skipped
    }

    pub fn session(&self) -> &Session<S, R> {
        &self.session
    }

    /// Drop the open take and any samples it was holding.
    pub fn cancel(&mut self) {
        self.session.cancel();
        self.surface = Surface::Idle;
    }

    /// Hotkey down. The listening surface is set before any audio arrives.
    pub fn hotkey_down(&mut self) -> Result<(), SessionError> {
        self.session.start_in_app(None)?;
        self.surface = Surface::Listening {
            partial: String::new(),
        };
        Ok(())
    }

    pub fn push_audio(&mut self, pcm: &[i16]) -> Result<(), SessionError> {
        self.session.push_audio(pcm)?;
        self.surface = Surface::Listening {
            partial: self.session.partial(),
        };
        Ok(())
    }

    /// Hotkey up. Inserts when the field can be verified. Otherwise the text
    /// stays on the pill until `copy`. Returns the transcript either way.
    pub fn hotkey_up<F: Field>(&mut self, field: &mut F) -> Result<String, SessionError> {
        let outcome = match self.session.stop() {
            Ok(outcome) => outcome,
            Err(SessionError::EmptyTranscript) => {
                self.surface = Surface::HeardNothing;
                return Err(SessionError::EmptyTranscript);
            }
            Err(err) => return Err(err),
        };
        let text = outcome.text.clone();
        self.cleanup_skipped = outcome.rewrite_skipped
            && self.session.rewrite_enabled()
            && !outcome.used_snippet;
        match field.insert(&text) {
            FieldState::Ready => {
                self.session
                    .acknowledge(outcome.take_id, Delivery::Inserted)?;
                self.surface = Surface::Idle;
            }
            FieldState::Unverified => {
                self.surface = Surface::Holding {
                    take_id: outcome.take_id,
                    text: text.clone(),
                };
            }
        }
        Ok(text)
    }

    /// Copy from the pill. This is an explicit delivery, so history records it.
    pub fn copy(&mut self) -> Result<String, SessionError> {
        let Surface::Holding { take_id, text } = &self.surface else {
            return Err(SessionError::UnknownTake);
        };
        let take_id = *take_id;
        let text = text.clone();
        self.session.acknowledge(take_id, Delivery::Copied)?;
        self.surface = Surface::Idle;
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FixtureField;
    use jot_engine::FixedSpeech;

    fn shell(text: &str) -> WindowsShell<FixedSpeech> {
        WindowsShell::new(FixedSpeech::new(text))
    }

    #[test]
    fn listening_shows_before_any_audio() {
        let mut shell = shell("hello period");
        shell.hotkey_down().unwrap();
        assert_eq!(
            shell.surface(),
            &Surface::Listening {
                partial: String::new()
            }
        );
    }

    #[test]
    fn release_inserts_into_a_ready_field_and_records_history() {
        let mut shell = shell("hello period");
        let mut field = FixtureField::ready();
        shell.hotkey_down().unwrap();
        shell.push_audio(&[1, 2, 3]).unwrap();
        shell.hotkey_up(&mut field).unwrap();
        assert_eq!(field.inserted, vec!["hello.".to_string()]);
        assert_eq!(shell.surface(), &Surface::Idle);
        assert_eq!(shell.session().library().history().len(), 1);
    }

    #[test]
    fn an_unverified_field_keeps_the_text_until_copy() {
        let mut shell = shell("keep this");
        let mut field = FixtureField::unverified();
        shell.hotkey_down().unwrap();
        shell.push_audio(&[1]).unwrap();
        shell.hotkey_up(&mut field).unwrap();
        assert!(field.inserted.is_empty());
        assert!(shell.session().library().history().is_empty());
        match shell.surface() {
            Surface::Holding { text, .. } => assert_eq!(text, "keep this"),
            other => panic!("expected holding, got {other:?}"),
        }
        assert_eq!(shell.copy().unwrap(), "keep this");
        assert_eq!(shell.session().library().history().len(), 1);
        assert_eq!(shell.surface(), &Surface::Idle);
    }

    #[test]
    fn silence_stores_nothing() {
        let mut shell = shell("");
        let mut field = FixtureField::ready();
        shell.hotkey_down().unwrap();
        shell.push_audio(&[0]).unwrap();
        let err = shell.hotkey_up(&mut field).unwrap_err();
        assert_eq!(err, SessionError::EmptyTranscript);
        assert_eq!(shell.surface(), &Surface::HeardNothing);
        assert!(field.inserted.is_empty());
        assert!(shell.session().library().history().is_empty());
    }

    #[test]
    fn cancel_drops_the_open_take() {
        let mut shell = shell("gone");
        let mut field = FixtureField::ready();
        shell.hotkey_down().unwrap();
        shell.push_audio(&[1, 2, 3]).unwrap();
        shell.cancel();
        assert_eq!(shell.surface(), &Surface::Idle);
        let err = shell.hotkey_up(&mut field).unwrap_err();
        assert_eq!(err, SessionError::NotListening);
        assert!(field.inserted.is_empty());
        assert!(shell.session().library().history().is_empty());
    }

    #[test]
    fn a_second_press_cancels_the_open_take() {
        let mut shell = shell("second take");
        let mut field = FixtureField::ready();
        shell.hotkey_down().unwrap();
        shell.push_audio(&[1]).unwrap();
        shell.hotkey_down().unwrap();
        shell.push_audio(&[1, 2]).unwrap();
        shell.hotkey_up(&mut field).unwrap();
        assert_eq!(field.inserted, vec!["second take".to_string()]);
        assert_eq!(shell.session().library().history().len(), 1);
    }
}
