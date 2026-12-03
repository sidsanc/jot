// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// Where dictated text goes. A real field is the focused control. A fixture
/// stands in for it during tests.
pub trait Field {
    fn insert(&mut self, text: &str) -> FieldState;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldState {
    /// The shell dispatched the text into the field.
    Ready,
    /// The field changed, is secure, or cannot be verified.
    Unverified,
}

/// Test double. `accept` controls whether insert succeeds.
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
