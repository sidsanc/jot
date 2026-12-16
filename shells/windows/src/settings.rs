// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Choices this shell keeps between runs, in `%LOCALAPPDATA%\jot\settings.json`.
//! It never holds anything that was said.

use serde_json::{json, Value};

fn path() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| ".".into());
    base.join("jot").join("settings.json")
}

fn read() -> Value {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

/// Show the words while speaking. Off unless turned on: with `--live`, with
/// `JOT_LIVE_TRANSCRIPTION=1`, or with `"live_transcription": true` in the file.
pub fn live_transcription() -> bool {
    if std::env::args().any(|arg| arg == "--live") {
        return true;
    }
    match std::env::var("JOT_LIVE_TRANSCRIPTION").ok().as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => read()["live_transcription"].as_bool().unwrap_or(false),
    }
}

pub(crate) fn live_place() -> Option<(i32, i32)> {
    let place = &read()["live_window"];
    Some((place[0].as_i64()? as i32, place[1].as_i64()? as i32))
}

pub(crate) fn save_live_place(place: (i32, i32)) {
    let mut all = read();
    all["live_window"] = json!([place.0, place.1]);
    let path = path();
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    if let Err(err) = std::fs::write(&path, format!("{all:#}")) {
        eprintln!("settings: {err}");
    }
}
