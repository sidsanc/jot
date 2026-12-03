// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Android shell. The floating button cannot type until the disclosure is
//! accepted. The service inserts dictated text and does not read the field.

mod field;
mod shell;

pub use field::{Field, FieldState, FixtureField};
pub use shell::{AndroidError, AndroidShell, Surface};
