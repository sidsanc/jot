// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Live transcription: what the speech model hears so far, while you speak.
//!
//! The finished take is always transcribed again from the start, with the
//! accurate settings. These words are only for reading along.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// New audio needed before the model looks again: 0.4 s at 16 kHz.
const STEP: usize = 6_400;
const RATE: usize = 16_000;

/// The words to show. `steady` has stopped changing; `rest` still might.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiveWords {
    pub steady: String,
    pub rest: String,
    /// The take is over and `steady` is the whole transcript, before cleanup.
    pub complete: bool,
}

#[derive(Default)]
struct Take {
    audio: Vec<f32>,
    words: LiveWords,
}

/// Shared by the speech model, its live worker and the window.
#[derive(Default)]
pub struct Live {
    /// Goes up whenever the current work stops mattering.
    turn: AtomicU64,
    take: Mutex<Take>,
    wake: Condvar,
}

impl Live {
    pub fn words(&self) -> LiveWords {
        self.take
            .lock()
            .map(|take| take.words.clone())
            .unwrap_or_default()
    }

    /// Forget the take. Nothing said in it is kept.
    pub(crate) fn reset(&self) {
        if let Ok(mut take) = self.take.lock() {
            self.turn.fetch_add(1, Ordering::SeqCst);
            *take = Take::default();
        }
        self.wake.notify_one();
    }

    pub(crate) fn push(&self, samples: &[f32]) {
        if let Ok(mut take) = self.take.lock() {
            take.audio.extend_from_slice(samples);
        }
        self.wake.notify_one();
    }

    /// Stop listening along, so the final pass has the processor to itself.
    pub(crate) fn pause(&self) {
        if let Ok(mut take) = self.take.lock() {
            self.turn.fetch_add(1, Ordering::SeqCst);
            take.audio = Vec::new();
        }
        self.wake.notify_one();
    }

    pub(crate) fn complete(&self, text: &str) {
        if let Ok(mut take) = self.take.lock() {
            take.words = LiveWords {
                steady: text.to_string(),
                rest: String::new(),
                complete: true,
            };
        }
    }

    #[cfg(test)]
    pub(crate) fn show_words(&self, steady: &str, rest: &str) {
        if let Ok(mut take) = self.take.lock() {
            take.words = LiveWords {
                steady: steady.into(),
                rest: rest.into(),
                complete: false,
            };
        }
    }

    pub(crate) fn turn(&self) -> &AtomicU64 {
        &self.turn
    }

    /// Read along until the process ends. `open` makes a transcriber, which is
    /// kept only while there is audio, because it holds a lot of memory.
    pub(crate) fn follow<T>(
        &self,
        mut open: impl FnMut() -> Option<T>,
        mut transcribe: impl FnMut(&mut T, &[f32], u64) -> Option<String>,
    ) {
        let mut tool: Option<T> = None;
        let mut mine = 0;
        let mut seen = 0;
        let mut settled = String::new();
        let mut last: Vec<String> = Vec::new();
        // Words two passes agreed on. They stay as they are until the take ends.
        let mut fixed: Vec<String> = Vec::new();
        loop {
            let audio = {
                let Ok(mut take) = self.take.lock() else {
                    return;
                };
                loop {
                    let turn = self.turn.load(Ordering::SeqCst);
                    if turn != mine {
                        mine = turn;
                        seen = 0;
                        settled.clear();
                        last.clear();
                        fixed.clear();
                    }
                    if take.audio.len() >= seen + STEP {
                        break take.audio.clone();
                    }
                    if take.audio.is_empty() && tool.is_some() {
                        // Freeing it takes a moment; do not hold up the microphone.
                        drop(take);
                        tool = None;
                        let Ok(again) = self.take.lock() else { return };
                        take = again;
                        continue;
                    }
                    let Ok(again) = self.wake.wait_timeout(take, Duration::from_secs(5)) else {
                        return;
                    };
                    take = again.0;
                }
            };
            if tool.is_none() {
                tool = open();
            }
            let Some(worker) = tool.as_mut() else { return };
            let cut = settle_point(&audio);
            let heard = transcribe(worker, &audio[..cut.unwrap_or(audio.len())], mine);
            let Ok(mut take) = self.take.lock() else {
                return;
            };
            if self.turn.load(Ordering::SeqCst) != mine {
                continue;
            }
            let text = heard.unwrap_or_default();
            if let Some(cut) = cut {
                // A pause a while ago: those words are done, and their audio can go.
                join(&mut settled, &text);
                take.audio.drain(..cut);
                seen = 0;
                // What was already heard past the cut still counts as one pass.
                let done = text.split_whitespace().count();
                last = std::mem::take(&mut last).into_iter().skip(done).collect();
                fixed.clear();
                continue;
            }
            seen = audio.len();
            let words: Vec<String> = text.split_whitespace().map(str::to_string).collect();
            let agreed = words
                .iter()
                .zip(&last)
                .take_while(|(a, b)| same(a, b))
                .count();
            if agreed > fixed.len() {
                fixed.extend_from_slice(&words[fixed.len()..agreed]);
            }
            let mut steady = settled.clone();
            join(&mut steady, &fixed.join(" "));
            let rest = words.get(fixed.len()..).unwrap_or_default().join(" ");
            take.words = LiveWords {
                steady,
                rest,
                complete: false,
            };
            last = words;
        }
    }
}

/// The same word, whatever its capitals and punctuation.
fn same(a: &str, b: &str) -> bool {
    let bare = |word: &str| {
        word.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    bare(a) == bare(b)
}

fn join(text: &mut String, more: &str) {
    let more = more.trim();
    if !text.is_empty() && !more.is_empty() {
        text.push(' ');
    }
    text.push_str(more);
}

/// Where a long stretch can be cut, so each pass stays short. It cuts in the
/// quietest quarter second, away from both ends.
fn settle_point(audio: &[f32]) -> Option<usize> {
    const FRAME: usize = 480;
    const SPAN: usize = 8;
    const QUIET: f32 = 0.015;
    if audio.len() < 10 * RATE {
        return None;
    }
    let energy: Vec<f32> = audio
        .chunks(FRAME)
        .map(|frame| frame.iter().map(|s| s.abs()).sum::<f32>() / frame.len() as f32)
        .collect();
    let (from, to) = (3 * RATE / FRAME, energy.len() - RATE / FRAME);
    let (at, level) = energy[from..to]
        .windows(SPAN)
        .enumerate()
        .map(|(i, w)| (i, w.iter().copied().fold(0.0, f32::max)))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    // Wait for a real pause, but not for ever.
    (level < QUIET || audio.len() >= 20 * RATE).then_some((from + at + SPAN / 2) * FRAME)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Instant;

    fn speech(seconds: usize) -> Vec<f32> {
        vec![0.2; seconds * RATE]
    }

    fn until(live: &Live, want: impl Fn(&LiveWords) -> bool) -> LiveWords {
        let from = Instant::now();
        loop {
            let words = live.words();
            if want(&words) {
                return words;
            }
            assert!(from.elapsed() < Duration::from_secs(3), "still {words:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// One word per second of audio, and the last word is always a guess.
    fn start() -> Arc<Live> {
        let live = Arc::new(Live::default());
        let worker = live.clone();
        std::thread::spawn(move || {
            worker.follow(
                || Some(()),
                |_, audio, _| {
                    let mut words: Vec<String> =
                        (1..audio.len() / RATE).map(|i| format!("w{i}")).collect();
                    words.push(format!("guess{}", audio.len()));
                    Some(words.join(" "))
                },
            )
        });
        live
    }

    #[test]
    fn words_settle_once_two_passes_agree() {
        let live = start();
        live.push(&speech(3));
        until(&live, |w| w.rest.starts_with("w1 w2"));
        live.push(&speech(1));
        let words = until(&live, |w| w.steady == "w1 w2");
        assert!(words.rest.starts_with("w3"));
        assert!(!words.complete);
    }

    #[test]
    fn capitals_and_commas_do_not_unsettle_a_word() {
        assert!(same("Americans,", "americans"));
        assert!(same("don't", "Don't"));
        assert!(!same("ask", "asked"));
    }

    #[test]
    fn a_reset_take_leaves_no_words() {
        let live = start();
        live.push(&speech(3));
        until(&live, |w| !w.rest.is_empty());
        live.reset();
        assert_eq!(live.words(), LiveWords::default());
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(live.words(), LiveWords::default());
    }

    #[test]
    fn the_whole_transcript_replaces_the_guesses() {
        let live = start();
        live.push(&speech(3));
        until(&live, |w| !w.rest.is_empty());
        live.pause();
        live.complete("the real words");
        std::thread::sleep(Duration::from_millis(50));
        let want = LiveWords {
            steady: "the real words".into(),
            rest: String::new(),
            complete: true,
        };
        assert_eq!(live.words(), want);
    }

    #[test]
    fn long_speech_is_cut_at_a_pause() {
        assert_eq!(settle_point(&speech(9)), None);
        assert_eq!(settle_point(&speech(12)), None);
        let mut audio = speech(12);
        audio[6 * RATE..6 * RATE + 8_000].fill(0.0);
        let cut = settle_point(&audio).expect("a cut");
        assert!((6 * RATE..6 * RATE + 8_000).contains(&cut), "cut at {cut}");
        assert!(settle_point(&speech(20)).is_some());
    }
}
