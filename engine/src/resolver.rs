// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

use crate::library::Library;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub text: String,
    pub used_snippet: bool,
    pub style_id: Option<String>,
}

/// Punctuation first. A snippet match replaces the utterance and skips style.
/// Style is recorded for a later rewrite. It does not change the text.
pub fn resolve(raw: &str, app: Option<&str>, library: &Library) -> Resolved {
    let spoken = apply_punctuation(raw);
    let key = spoken.trim().to_lowercase();
    if let Some(expansion) = library.snippet(&key) {
        return Resolved {
            text: expansion,
            used_snippet: true,
            style_id: None,
        };
    }
    Resolved {
        text: spoken.trim().to_string(),
        used_snippet: false,
        style_id: library.style_for(app),
    }
}

fn apply_punctuation(input: &str) -> String {
    let phrases = [
        ("new paragraph", "\n\n"),
        ("new line", "\n"),
        ("question mark", "?"),
        ("exclamation mark", "!"),
        ("period", "."),
        ("comma", ","),
    ];
    let mut text = input.to_string();
    for (phrase, mark) in phrases {
        text = replace_phrase(&text, phrase, mark);
    }
    tidy_marks(&text)
}

fn replace_phrase(input: &str, phrase: &str, mark: &str) -> String {
    let lower = input.to_lowercase();
    if lower.len() != input.len() {
        return input.to_string();
    }
    let phrase = phrase.to_lowercase();
    let mut out = String::new();
    let mut i = 0;
    let bytes = lower.as_str();
    while let Some(found) = bytes[i..].find(&phrase) {
        let start = i + found;
        let end = start + phrase.len();
        let boundary_before = start == 0 || !is_word(bytes.as_bytes()[start - 1]);
        let boundary_after = end == bytes.len() || !is_word(bytes.as_bytes()[end]);
        if boundary_before && boundary_after {
            out.push_str(&input[i..start]);
            out.push_str(mark);
            i = end;
        } else {
            let next = start + 1;
            out.push_str(&input[i..next]);
            i = next;
        }
    }
    out.push_str(&input[i..]);
    out
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

fn tidy_marks(input: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if matches!(chars[i], '.' | ',' | '?' | '!') {
            while out.ends_with(' ') {
                out.pop();
            }
            out.push(chars[i]);
            i += 1;
            if i < chars.len() && chars[i] == ' ' {
                let next_is_break = chars.get(i + 1).is_some_and(|c| *c == '\n');
                if !next_is_break {
                    out.push(' ');
                }
                i += 1;
            }
            continue;
        }
        if chars[i] == '\n' {
            out.push('\n');
            i += 1;
            while i < chars.len() && chars[i] == ' ' {
                i += 1;
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Library;

    #[test]
    fn punctuation_runs_before_a_snippet_match() {
        let mut library = Library::new();
        library.add_snippet("ship it.", "Shipped.");
        let resolved = resolve("ship it period", None, &library);
        assert!(resolved.used_snippet);
        assert_eq!(resolved.text, "Shipped.");
        assert!(resolved.style_id.is_none());
    }

    #[test]
    fn style_is_recorded_when_no_snippet_matches() {
        let mut library = Library::new();
        library.set_style("Slack", "casual");
        let resolved = resolve("hello period new line next", Some("Slack"), &library);
        assert_eq!(resolved.text, "hello.\nnext");
        assert_eq!(resolved.style_id.as_deref(), Some("casual"));
        assert!(!resolved.used_snippet);
    }

    #[test]
    fn period_inside_a_word_is_left_alone() {
        let library = Library::new();
        let resolved = resolve("periodical review", None, &library);
        assert_eq!(resolved.text, "periodical review");
    }
}
