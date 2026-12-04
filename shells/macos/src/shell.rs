// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

use jot_engine::{Delivery, Session, SessionError, Speech};

use crate::field::{Field, FieldState};

/// What the menu-bar pill is showing. The window is drawn on a Mac.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Surface {
    Idle,
    Listening { partial: String },
    Holding { take_id: u64, text: String },
    HeardNothing,
}

pub struct MacosShell<S: Speech> {
    session: Session<S>,
    surface: Surface,
}

impl<S: Speech> MacosShell<S> {
    pub fn new(speech: S) -> Self {
        Self {
            session: Session::new(speech),
            surface: Surface::Idle,
        }
    }

    pub fn surface(&self) -> &Surface {
        &self.surface
    }

    pub fn session(&self) -> &Session<S> {
        &self.session
    }

    /// Hotkey down. The pill is listening before any audio arrives.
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
    /// stays on the pill until `copy`.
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

    pub fn cancel(&mut self) {
        self.session.cancel();
        self.surface = Surface::Idle;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FixtureField;
    use jot_engine::FixedSpeech;

    fn shell(text: &str) -> MacosShell<FixedSpeech> {
        MacosShell::new(FixedSpeech::new(text))
    }

    #[test]
    fn the_pill_is_listening_before_any_audio() {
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
        assert_eq!(shell.hotkey_up(&mut field).unwrap(), "hello.");
        assert_eq!(field.inserted, vec!["hello.".to_string()]);
        assert_eq!(shell.surface(), &Surface::Idle);
        assert_eq!(shell.session().library().history().len(), 1);
    }

    #[test]
    fn an_unverified_field_keeps_the_text_on_the_pill_until_copy() {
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
