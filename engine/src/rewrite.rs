// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// Optional text rewrite. Audio never reaches this port.
pub trait Rewrite {
    fn enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    /// Returns the resolved text unchanged when no provider is configured.
    fn rewrite(&mut self, text: &str) -> String;
}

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

    fn rewrite(&mut self, text: &str) -> String {
        text.to_string()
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
        assert_eq!(rewrite.rewrite("hello."), "hello.");
    }
}
