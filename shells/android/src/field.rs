// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// The focused field. Insert is the only operation. The shell does not read
/// the field, the window, or the screen.
pub trait Field {
    fn insert(&mut self, text: &str) -> FieldState;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldState {
    Ready,
    Unverified,
}

#[derive(Debug, Clone)]
pub struct FixtureField {
    pub accept: bool,
    pub inserted: Vec<String>,
}

impl FixtureField {
    pub fn ready() -> Self {
        Self {
            accept: true,
            inserted: Vec::new(),
        }
    }

    pub fn unverified() -> Self {
        Self {
            accept: false,
            inserted: Vec::new(),
        }
    }
}

impl Field for FixtureField {
    fn insert(&mut self, text: &str) -> FieldState {
        if self.accept {
            self.inserted.push(text.to_string());
            FieldState::Ready
        } else {
            FieldState::Unverified
        }
    }
}
