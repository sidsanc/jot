// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Windows shell. It starts a take when the hotkey goes down, and inserts
//! the result when the hotkey comes up.

mod cleanup;
mod field;
mod mic;
mod pill;
#[cfg(windows)]
mod pill_window;
mod shell;
#[cfg(windows)]
mod speech;

pub use cleanup::ConfiguredCleanup;
pub use field::{Field, FieldState, FixtureField};
pub use jot_engine::{Delivery, Phase, SessionError};
#[cfg(windows)]
pub use mic::Microphone;
pub use mic::peak;
pub use pill::Surface;
#[cfg(windows)]
pub use pill_window::{holding_for_copy, PillWindow};
pub use shell::WindowsShell;
#[cfg(windows)]
pub use speech::{ensure_model, WhisperSpeech};
