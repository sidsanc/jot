// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! macOS shell. Hold the hotkey, show the pill, and insert into the focused
//! field through the same session engine as Windows.
//!
//! The menu bar, the global hotkey, and the on-screen pill are attached on
//! a Mac. This crate is the take those controls drive. It compiles and tests
//! without AppKit.

mod field;
mod shell;

pub use field::{Field, FieldState, FixtureField};
pub use shell::{MacosShell, Surface};
