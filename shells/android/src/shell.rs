// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

use jot_engine::{Delivery, Session, SessionError, Speech};

use crate::field::{Field, FieldState};

/// What the floating surface is showing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Surface {
    Disclosure,
    Idle,
    Listening { partial: String },
    Holding { take_id: u64, text: String },
    HeardNothing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AndroidError {
    /// The accessibility service is off. The button opens the disclosure.
    DisclosureRequired,
    EmptyTranscript,
    NotListening,
    UnknownTake,
    ModelNotReady,
}

pub struct AndroidShell<S: Speech> {
    session: Session<S>,
    surface: Surface,
    service_enabled: bool,
}

impl<S: Speech> AndroidShell<S> {
    pub fn new(speech: S) -> Self {
        Self {
            session: Session::new(speech),
            surface: Surface::Disclosure,
            service_enabled: false,
        }
    }

    pub fn surface(&self) -> &Surface {
        &self.surface
    }

    pub fn service_enabled(&self) -> bool {
        self.service_enabled
    }

    pub fn session(&self) -> &Session<S> {
        &self.session
    }

    /// The user accepts the disclosure. Only then can the service type.
    pub fn accept_disclosure(&mut self) {
        self.service_enabled = true;
        self.surface = Surface::Idle;
    }

    /// The user turns the service off. An open take is cancelled.
    pub fn disable_service(&mut self) {
        self.service_enabled = false;
        self.session.cancel();
        self.surface = Surface::Disclosure;
    }

    /// Floating button pressed. Opens the disclosure when the service is off.
    pub fn button_down(&mut self) -> Result<(), AndroidError> {
        if !self.service_enabled {
            self.surface = Surface::Disclosure;
            return Err(AndroidError::DisclosureRequired);
        }
        self.session
            .start_in_app(None)
            .map_err(AndroidError::from)?;
        self.surface = Surface::Listening {
            partial: String::new(),
        };
        Ok(())
    }

    pub fn push_audio(&mut self, pcm: &[i16]) -> Result<(), AndroidError> {
        if !self.service_enabled {
            self.surface = Surface::Disclosure;
            return Err(AndroidError::DisclosureRequired);
        }
        self.session.push_audio(pcm).map_err(AndroidError::from)?;
        self.surface = Surface::Listening {
            partial: self.session.partial(),
        };
        Ok(())
    }

    /// Floating button released. Types into the focused field, or holds the
    /// text when the field cannot be verified.
    pub fn button_up<F: Field>(&mut self, field: &mut F) -> Result<(), AndroidError> {
        if !self.service_enabled {
            self.surface = Surface::Disclosure;
            return Err(AndroidError::DisclosureRequired);
        }
        let outcome = match self.session.stop() {
            Ok(outcome) => outcome,
            Err(SessionError::EmptyTranscript) => {
                self.surface = Surface::HeardNothing;
                return Err(AndroidError::EmptyTranscript);
            }
            Err(err) => return Err(err.into()),
        };
        match field.insert(&outcome.text) {
            FieldState::Ready => {
                self.session
                    .acknowledge(outcome.take_id, Delivery::Inserted)
                    .map_err(AndroidError::from)?;
                self.surface = Surface::Idle;
            }
            FieldState::Unverified => {
                self.surface = Surface::Holding {
                    take_id: outcome.take_id,
                    text: outcome.text,
                };
            }
        }
        Ok(())
    }

    pub fn copy(&mut self) -> Result<String, AndroidError> {
        let Surface::Holding { take_id, text } = &self.surface else {
            return Err(AndroidError::UnknownTake);
        };
        let take_id = *take_id;
        let text = text.clone();
        self.session
            .acknowledge(take_id, Delivery::Copied)
            .map_err(AndroidError::from)?;
        self.surface = Surface::Idle;
        Ok(text)
    }
}

impl From<SessionError> for AndroidError {
    fn from(err: SessionError) -> Self {
        match err {
            SessionError::EmptyTranscript => Self::EmptyTranscript,
            SessionError::NotListening => Self::NotListening,
            SessionError::UnknownTake => Self::UnknownTake,
            SessionError::ModelNotReady => Self::ModelNotReady,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FixtureField;
    use jot_engine::FixedSpeech;

    fn shell(text: &str) -> AndroidShell<FixedSpeech> {
        AndroidShell::new(FixedSpeech::new(text))
    }

    #[test]
    fn the_button_opens_disclosure_until_it_is_accepted() {
        let mut shell = shell("hello");
        let mut field = FixtureField::ready();
        let err = shell.button_down().unwrap_err();
        assert_eq!(err, AndroidError::DisclosureRequired);
        assert_eq!(shell.surface(), &Surface::Disclosure);
        assert!(!shell.service_enabled());
        shell.button_up(&mut field).unwrap_err();
        assert!(field.inserted.is_empty());
        assert!(shell.session().library().history().is_empty());
    }

    #[test]
    fn after_disclosure_the_button_types_into_the_field() {
        let mut shell = shell("hello period");
        let mut field = FixtureField::ready();
        shell.accept_disclosure();
        assert!(shell.service_enabled());
        shell.button_down().unwrap();
        assert_eq!(
            shell.surface(),
            &Surface::Listening {
                partial: String::new()
            }
        );
        shell.push_audio(&[1, 2, 3]).unwrap();
        shell.button_up(&mut field).unwrap();
        assert_eq!(field.inserted, vec!["hello.".to_string()]);
        assert_eq!(shell.session().library().history().len(), 1);
        assert_eq!(shell.surface(), &Surface::Idle);
    }

    #[test]
    fn turning_the_service_off_cancels_an_open_take() {
        let mut shell = shell("hello");
        let mut field = FixtureField::ready();
        shell.accept_disclosure();
        shell.button_down().unwrap();
        shell.push_audio(&[1]).unwrap();
        shell.disable_service();
        assert_eq!(shell.surface(), &Surface::Disclosure);
        assert!(!shell.service_enabled());
        assert!(shell.session().library().history().is_empty());
        let err = shell.button_up(&mut field).unwrap_err();
        assert_eq!(err, AndroidError::DisclosureRequired);
        assert!(field.inserted.is_empty());
    }

    #[test]
    fn an_unverified_field_keeps_the_text_until_copy() {
        let mut shell = shell("keep this");
        let mut field = FixtureField::unverified();
        shell.accept_disclosure();
        shell.button_down().unwrap();
        shell.push_audio(&[1]).unwrap();
        shell.button_up(&mut field).unwrap();
        assert!(field.inserted.is_empty());
        assert!(shell.session().library().history().is_empty());
        assert_eq!(shell.copy().unwrap(), "keep this");
        assert_eq!(shell.session().library().history().len(), 1);
    }

    #[test]
    fn silence_stores_nothing() {
        let mut shell = shell("");
        let mut field = FixtureField::ready();
        shell.accept_disclosure();
        shell.button_down().unwrap();
        shell.push_audio(&[0]).unwrap();
        let err = shell.button_up(&mut field).unwrap_err();
        assert_eq!(err, AndroidError::EmptyTranscript);
        assert_eq!(shell.surface(), &Surface::HeardNothing);
        assert!(shell.session().library().history().is_empty());
    }
}
