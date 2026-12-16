// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later
//! The J.O.T Windows app window, in Slint with the CPU renderer.
//!
//! `AppBackend` is the one interface to everything behind the window; `sample::SampleBackend`
//! is an in-memory version with the wireframes' sample data.

slint::include_modules!();

pub mod app;
pub mod backend;
pub mod glass;
pub mod platform;
pub mod ribbon;
pub mod sample;

pub use app::{run, run_with, Options};
