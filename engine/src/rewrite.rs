// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// Second step of a take. Audio never reaches this port.
pub trait Rewrite {
    fn enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    /// Cleaned text, or an error so the caller keeps the resolved transcript.
    fn rewrite(&mut self, text: &str) -> Result<String, RewriteError>;
}

/// Cleanup could not return text. The message must not contain the transcript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RewriteError;

/// Stub. Enabling it does not call a provider.
#[derive(Debug, Default)]
pub struct PassthroughRewrite {
    enabled: bool,
}

impl PassthroughRewrite {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Rewrite for PassthroughRewrite {
    fn enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn rewrite(&mut self, text: &str) -> Result<String, RewriteError> {
        Ok(text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disabled_rewrite_is_not_asked_to_change_text() {
        let rewrite = PassthroughRewrite::new();
        assert!(!rewrite.enabled());
    }

    #[test]
    fn an_enabled_stub_returns_the_same_text() {
        let mut rewrite = PassthroughRewrite::new();
        rewrite.set_enabled(true);
        assert_eq!(rewrite.rewrite("hello.").unwrap(), "hello.");
    }
}
