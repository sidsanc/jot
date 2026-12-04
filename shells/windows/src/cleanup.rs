// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Cleanup is the second step. It receives the transcript, never the audio.
//! Local and enterprise are named choices. This slice does not call them.

use std::time::Duration;

use jot_engine::{Rewrite, RewriteError};

const PROMPT: &str = "Fix punctuation and capitalization in this dictated text. Do not change words. Do not add sentences, numbers, or list markers. Do not summarize. Keep names and URLs exactly. If a word is unclear, leave it. Return only the text.";

const KEY_TARGET: &str = "jot/cleanup";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CleanupMode {
    Off,
    Byok,
    SelfHosted,
    Cloud,
    Local,
    Enterprise,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CleanupChoice {
    mode: CleanupMode,
    url: String,
    model: String,
    preset: String,
}

pub struct ConfiguredCleanup {
    mode: CleanupMode,
    endpoint: String,
    model: String,
    key: String,
}

impl ConfiguredCleanup {
    pub fn load() -> Self {
        let mut choice = read_file().unwrap_or_else(|| CleanupChoice {
            mode: CleanupMode::Off,
            url: String::new(),
            model: String::new(),
            preset: String::new(),
        });
        apply_env(&mut choice);
        if let Some(preset_url) = preset_url(&choice.preset) {
            if choice.url.is_empty() {
                choice.url = preset_url.to_string();
            }
        }
        let key = resolve_key();
        let reachable = matches!(
            choice.mode,
            CleanupMode::Byok | CleanupMode::SelfHosted | CleanupMode::Cloud
        );
        let endpoint = chat_url(&choice.url);
        if reachable && (choice.model.is_empty() || !endpoint_allowed(&endpoint)) {
            eprintln!("cleanup skipped");
            return Self {
                mode: CleanupMode::Off,
                endpoint: String::new(),
                model: String::new(),
                key: String::new(),
            };
        }
        if matches!(choice.mode, CleanupMode::Byok | CleanupMode::Cloud) && key.is_empty() {
            eprintln!("cleanup skipped");
            return Self {
                mode: CleanupMode::Off,
                endpoint: String::new(),
                model: String::new(),
                key: String::new(),
            };
        }
        Self {
            mode: choice.mode,
            endpoint,
            model: choice.model,
            key,
        }
    }
}

impl Rewrite for ConfiguredCleanup {
    fn enabled(&self) -> bool {
        !matches!(self.mode, CleanupMode::Off)
    }

    fn set_enabled(&mut self, _enabled: bool) {}

    fn rewrite(&mut self, text: &str) -> Result<String, RewriteError> {
        match self.mode {
            CleanupMode::Byok | CleanupMode::SelfHosted | CleanupMode::Cloud => {
                complete(&self.endpoint, &self.model, &self.key, text)
            }
            CleanupMode::Local | CleanupMode::Enterprise | CleanupMode::Off => Err(RewriteError),
        }
    }
}

fn complete(endpoint: &str, model: &str, key: &str, text: &str) -> Result<String, RewriteError> {
    let body = serde_json::json!({
        "model": model,
        "temperature": 0,
        "messages": [
            {"role": "system", "content": PROMPT},
            {"role": "user", "content": text}
        ]
    });
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(30))
        .timeout_connect(Duration::from_secs(4))
        .build();
    let mut request = agent.post(endpoint).set("Content-Type", "application/json");
    if !key.is_empty() {
        request = request.set("Authorization", &format!("Bearer {key}"));
    }
    let response = request.send_json(body).map_err(|_| RewriteError)?;
    if response.status() != 200 {
        return Err(RewriteError);
    }
    let payload = response.into_string().map_err(|_| RewriteError)?;
    message_text(&payload).ok_or(RewriteError)
}

pub fn message_text(body: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    let text = value
        .get("choices")?
        .get(0)?
        .get("message")?
        .get("content")?
        .as_str()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn chat_url(base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/chat/completions")
    }
}

pub fn endpoint_allowed(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.to_ascii_lowercase().starts_with("https://") {
        return true;
    }
    let Some(rest) = trimmed.strip_prefix("http://") else {
        return false;
    };
    let host = rest.split(['/', ':']).next().unwrap_or("");
    host == "localhost" || host == "127.0.0.1"
}

fn preset_url(preset: &str) -> Option<&'static str> {
    match preset {
        "openai" => Some("https://api.openai.com/v1"),
        "groq" => Some("https://api.groq.com/openai/v1"),
        "openrouter" => Some("https://openrouter.ai/api/v1"),
        _ => None,
    }
}

fn read_file() -> Option<CleanupChoice> {
    let path = config_path();
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let mode = match value.get("mode").and_then(|item| item.as_str()).unwrap_or("") {
        "byok" => CleanupMode::Byok,
        "self-hosted" => CleanupMode::SelfHosted,
        "cloud" => CleanupMode::Cloud,
        "local" => CleanupMode::Local,
        "enterprise" => CleanupMode::Enterprise,
        _ => CleanupMode::Off,
    };
    Some(CleanupChoice {
        mode,
        url: value.get("url").and_then(|item| item.as_str()).unwrap_or("").to_string(),
        model: value.get("model").and_then(|item| item.as_str()).unwrap_or("").to_string(),
        preset: value.get("preset").and_then(|item| item.as_str()).unwrap_or("").to_string(),
    })
}

fn apply_env(choice: &mut CleanupChoice) {
    if let Ok(mode) = std::env::var("JOT_CLEANUP_MODE") {
        choice.mode = match mode.as_str() {
            "byok" => CleanupMode::Byok,
            "self-hosted" => CleanupMode::SelfHosted,
            "cloud" => CleanupMode::Cloud,
            "local" => CleanupMode::Local,
            "enterprise" => CleanupMode::Enterprise,
            _ => CleanupMode::Off,
        };
    }
    if let Ok(url) = std::env::var("JOT_CLEANUP_URL") {
        if !url.is_empty() {
            choice.url = url;
            if matches!(choice.mode, CleanupMode::Off) {
                choice.mode = CleanupMode::Byok;
            }
        }
    }
    if let Ok(model) = std::env::var("JOT_CLEANUP_MODEL") {
        if !model.is_empty() {
            choice.model = model;
        }
    }
    if let Ok(preset) = std::env::var("JOT_CLEANUP_PRESET") {
        if !preset.is_empty() {
            choice.preset = preset;
            if matches!(choice.mode, CleanupMode::Off) {
                choice.mode = CleanupMode::Cloud;
            }
        }
    }
}

fn config_path() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    base.join("jot").join("cleanup.json")
}

fn resolve_key() -> String {
    if let Ok(key) = std::env::var("JOT_CLEANUP_KEY") {
        if !key.is_empty() {
            let _ = store_key(&key);
            return key;
        }
    }
    load_key().unwrap_or_default()
}

fn store_key(key: &str) -> Result<(), String> {
    use windows::core::PWSTR;
    use windows::Win32::Security::Credentials::{
        CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
    };

    let mut target = wide(KEY_TARGET);
    let mut user = wide("jot");
    let mut blob = key.as_bytes().to_vec();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_mut_ptr()),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: PWSTR(user.as_mut_ptr()),
        ..Default::default()
    };
    unsafe { CredWriteW(&credential, 0) }.map_err(|err| err.to_string())
}

fn load_key() -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::Security::Credentials::{
        CredFree, CredReadW, CRED_TYPE_GENERIC,
    };

    let target = wide(KEY_TARGET);
    let mut credential = std::ptr::null_mut();
    let read = unsafe {
        CredReadW(
            PCWSTR(target.as_ptr()),
            CRED_TYPE_GENERIC,
            0,
            &mut credential,
        )
    };
    if read.is_err() || credential.is_null() {
        return None;
    }
    let key = unsafe {
        let cred = &*credential;
        let bytes = std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize);
        let key = String::from_utf8(bytes.to_vec()).ok();
        CredFree(credential as *const _);
        key
    };
    key.filter(|value| !value.is_empty())
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cleanup_response_is_the_message_text() {
        let body = r#"{"choices":[{"message":{"content":"The current transcripts are not very efficient.\n\n1. Speech-to-text.\n2. Language models."}}]}"#;
        let text = message_text(body).unwrap();
        assert!(text.contains("\n\n"));
        assert!(text.contains("1. Speech-to-text"));
        assert!(text.contains("2. Language models"));
    }

    #[test]
    fn an_empty_cleanup_response_is_rejected() {
        assert!(message_text(r#"{"choices":[{"message":{"content":"  "}}]}"#).is_none());
    }

    #[test]
    fn loopback_http_is_allowed_and_other_http_is_not() {
        assert!(endpoint_allowed("https://api.openai.com/v1/chat/completions"));
        assert!(endpoint_allowed("http://127.0.0.1:11434/v1"));
        assert!(endpoint_allowed("http://localhost:11434/v1"));
        assert!(!endpoint_allowed("http://example.com/v1"));
        assert!(!endpoint_allowed("http://localhost.evil.com/v1"));
    }

    #[test]
    fn chat_url_adds_the_completions_path_once() {
        assert_eq!(
            chat_url("https://api.openai.com/v1"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            chat_url("https://api.openai.com/v1/chat/completions"),
            "https://api.openai.com/v1/chat/completions"
        );
    }

    #[test]
    #[ignore = "calls the cleanup endpoint in JOT_CLEANUP_URL"]
    fn a_configured_endpoint_cleans_this_take() {
        if std::env::var("JOT_CLEANUP_URL").is_err() {
            return;
        }
        let mut cleanup = ConfiguredCleanup::load();
        let raw = "The current transcriptors are not very efficient in it to work on the models. Make it very efficient and clean the process. So it should be always two step process. So first we'll be the speech to text like an engine for the Tasha node, taking recording and second we'll be the language model where we can further model for clean up node formatting and chat. like how openWhispr, SpeakType, https://github.com/nutanc/openvoiceflow";
        let text = cleanup.rewrite(raw).expect("cleanup");
        assert!(text.contains("https://github.com/nutanc/openvoiceflow"));
        assert!(text.contains('\n') || text.contains("1."));
    }

    #[test]
    fn presets_point_at_the_provider() {
        assert_eq!(preset_url("openai"), Some("https://api.openai.com/v1"));
        assert_eq!(preset_url("groq"), Some("https://api.groq.com/openai/v1"));
        assert_eq!(preset_url("openrouter"), Some("https://openrouter.ai/api/v1"));
        assert_eq!(preset_url("elsewhere"), None);
    }
}
