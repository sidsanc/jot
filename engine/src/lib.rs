//! Session engine for J.O.T.
//!
//! Copyright (C) 2026 Siddhant Sancheti. Licensed under the GNU AGPL-3.0 or later.
//! See the `LICENSE` and `NOTICE` files at the repository root.
//!
//! Shells capture audio and insert text. This crate decides what a take
//! becomes, and what is allowed to stay on disk.

mod capture;
mod library;
mod model;
mod resolver;
mod rewrite;
mod session;
mod speech;

pub use capture::{Capture, MemoryCapture};
pub use library::{HistoryEntry, HistoryHow, Library, Meeting};
pub use model::{digest_matches, file_sha256};
pub use resolver::{resolve, Resolved};
pub use rewrite::{PassthroughRewrite, Rewrite, RewriteError};
pub use session::{Delivery, Outcome, Phase, Session, SessionError};
pub use speech::{FixedSpeech, ModelSpeech, Speech};
