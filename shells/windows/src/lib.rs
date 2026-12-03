// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Windows shell. It starts a take when the hotkey goes down, and inserts
//! the result when the hotkey comes up.

mod field;
mod pill;
mod shell;

pub use field::{Field, FieldState, FixtureField};
pub use jot_engine::{Delivery, Phase, SessionError};
pub use pill::Surface;
pub use shell::WindowsShell;
