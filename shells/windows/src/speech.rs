// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! On-device Whisper. The model file is loaded only after its SHA-256 matches.
//! Audio stays in memory for the take and is dropped when transcription returns.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use jot_engine::{digest_matches, file_sha256, Speech};
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
};

use crate::live::Live;

pub struct SpeechModel {
    pub file_name: &'static str,
    pub sha256: &'static str,
    pub url: &'static str,
}

pub const TINY: SpeechModel = SpeechModel {
    file_name: "ggml-tiny.bin",
    sha256: "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
    url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin",
};

pub const BASE: SpeechModel = SpeechModel {
    file_name: "ggml-base.bin",
    sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
    url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin",
};

pub const SMALL: SpeechModel = SpeechModel {
    file_name: "ggml-small.bin",
    sha256: "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b",
    url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin",
};

pub fn selected_model() -> &'static SpeechModel {
    match std::env::var("JOT_SPEECH_MODEL").ok().as_deref() {
        Some("tiny") => &TINY,
        Some("base") => &BASE,
        _ => &SMALL,
    }
}

pub struct WhisperSpeech {
    context: Arc<WhisperContext>,
    samples: Vec<f32>,
    live: Option<Arc<Live>>,
}

impl WhisperSpeech {
    pub fn open(path: &Path) -> Result<Self, String> {
        let expected = digest_for(path)?;
        let matches = digest_matches(path, expected).map_err(|err| err.to_string())?;
        if !matches {
            return Err("model digest does not match".to_string());
        }
        let path = path
            .to_str()
            .ok_or_else(|| "model path is not valid text".to_string())?;
        whisper_rs::install_logging_hooks();
        let context = WhisperContext::new_with_params(path, WhisperContextParameters::default())
            .map_err(|err| format!("could not load the speech model: {err}"))?;
        Ok(Self {
            context: Arc::new(context),
            samples: Vec::new(),
            live: None,
        })
    }

    /// Read along while a take is open. Returns the words, for a window to show.
    pub fn watch(&mut self) -> Arc<Live> {
        let context = &self.context;
        let live = self.live.get_or_insert_with(|| {
            let live = Arc::new(Live::default());
            let (context, worker) = (context.clone(), live.clone());
            std::thread::spawn(move || {
                worker.follow(
                    || {
                        context
                            .create_state()
                            .map_err(|err| eprintln!("live transcription: {err}"))
                            .ok()
                    },
                    |state, audio, turn| transcribe_live(state, audio, worker.turn(), turn),
                );
            });
            live
        });
        live.clone()
    }
}

impl Speech for WhisperSpeech {
    fn ready(&self) -> bool {
        true
    }

    fn reset(&mut self) {
        self.samples.clear();
        if let Some(live) = &self.live {
            live.reset();
        }
    }

    fn push(&mut self, pcm: &[i16]) {
        self.samples.reserve(pcm.len());
        let from = self.samples.len();
        for sample in pcm {
            self.samples.push(*sample as f32 / 32768.0);
        }
        if let Some(live) = &self.live {
            live.push(&self.samples[from..]);
        }
    }

    fn partial(&self) -> String {
        let Some(live) = &self.live else {
            return String::new();
        };
        let words = live.words();
        format!("{} {}", words.steady, words.rest)
            .trim()
            .to_string()
    }

    fn finish(&mut self) -> String {
        if let Some(live) = &self.live {
            live.pause();
        }
        let samples = trim_silence(&std::mem::take(&mut self.samples));
        if samples.len() < 1_600 {
            return String::new();
        }
        match transcribe(&self.context, &samples) {
            Ok(text) => {
                if let Some(live) = &self.live {
                    live.complete(&text);
                }
                text
            }
            Err(err) => {
                eprintln!("transcription failed: {err}");
                String::new()
            }
        }
    }
}

/// Drop leading and trailing quiet frames, and shorten long quiet gaps.
/// Whisper invents words when a take is mostly silence.
fn trim_silence(samples: &[f32]) -> Vec<f32> {
    const FRAME: usize = 480;
    const THRESHOLD: f32 = 0.015;
    const KEPT_GAP: usize = 3_200;
    if samples.len() < FRAME {
        return samples.to_vec();
    }
    let voiced: Vec<bool> = samples
        .chunks(FRAME)
        .map(|frame| {
            let energy = frame.iter().map(|sample| sample.abs()).sum::<f32>() / frame.len() as f32;
            energy >= THRESHOLD
        })
        .collect();
    let Some(first) = voiced.iter().position(|frame| *frame) else {
        return Vec::new();
    };
    let last = voiced.iter().rposition(|frame| *frame).unwrap_or(first);
    let mut kept = Vec::new();
    let mut quiet = 0usize;
    for (index, frame) in voiced.iter().enumerate().take(last + 1).skip(first) {
        let start = index * FRAME;
        let end = (start + FRAME).min(samples.len());
        if *frame {
            quiet = 0;
            kept.extend_from_slice(&samples[start..end]);
        } else {
            quiet += end - start;
            if quiet <= KEPT_GAP {
                kept.extend_from_slice(&samples[start..end]);
            }
        }
    }
    kept
}

/// English unless `JOT_SPEECH_LANGUAGE` says otherwise. `auto` detects.
/// A short take with no language set is where the model invents phrases.
fn speech_language() -> Option<String> {
    language_from(std::env::var("JOT_SPEECH_LANGUAGE").ok().as_deref())
}

fn language_from(value: Option<&str>) -> Option<String> {
    match value.map(str::trim) {
        Some("auto") => None,
        Some(lang) if !lang.is_empty() => Some(lang.to_ascii_lowercase()),
        _ => Some("en".to_string()),
    }
}

fn transcribe(context: &WhisperContext, samples: &[f32]) -> Result<String, String> {
    let mut state = context
        .create_state()
        .map_err(|err| format!("could not start transcription: {err}"))?;
    let mut params = FullParams::new(SamplingStrategy::BeamSearch {
        beam_size: 5,
        patience: -1.0,
    });
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(1, 8) as std::os::raw::c_int;
    params.set_n_threads(threads);
    params.set_translate(false);
    let language = speech_language();
    params.set_language(language.as_deref());
    params.set_temperature(0.0);
    params.set_no_context(true);
    params.set_no_timestamps(true);
    params.set_suppress_blank(true);
    params.set_no_speech_thold(0.6);
    params.set_logprob_thold(-1.0);
    params.set_entropy_thold(2.4);
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    state
        .full(params, samples)
        .map_err(|err| format!("transcription failed: {err}"))?;
    let count = state.full_n_segments();
    let mut text = String::new();
    for index in 0..count {
        let Some(segment) = state.get_segment(index) else {
            continue;
        };
        let segment = segment
            .to_str()
            .map_err(|err| format!("transcription failed: {err}"))?;
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(segment.trim());
    }
    Ok(text.trim().to_string())
}

/// A quick pass for reading along: greedy, and the encoder only looks at as
/// much time as was spoken. Gives up as soon as the take moves on.
fn transcribe_live(
    state: &mut WhisperState,
    audio: &[f32],
    turns: &AtomicU64,
    turn: u64,
) -> Option<String> {
    struct Watch<'a> {
        turns: &'a AtomicU64,
        turn: u64,
    }
    unsafe extern "C" fn moved_on(data: *mut std::ffi::c_void) -> bool {
        // SAFETY: `data` is the `Watch` below, which outlives the call to `full`.
        let watch = unsafe { &*(data as *const Watch) };
        watch.turns.load(Ordering::SeqCst) != watch.turn
    }
    let mut samples = trim_silence(audio);
    if samples.len() < 4_800 {
        return None;
    }
    // The model ignores clips under a second.
    let length = samples.len().max(17_600);
    samples.resize(length, 0.0);
    let seconds = length as f32 / 16_000.0;
    let language = speech_language();
    let watch = Watch { turns, turn };
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_n_threads(
        std::thread::available_parallelism()
            .map_or(2, |n| n.get() / 2)
            .clamp(1, 6) as i32,
    );
    params.set_language(language.as_deref());
    params.set_no_context(true);
    params.set_no_timestamps(true);
    params.set_single_segment(true);
    params.set_suppress_blank(true);
    params.set_temperature_inc(0.0);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    // 50 encoder steps are one second. With too few, it repeats itself.
    params.set_audio_ctx(((seconds * 50.0) as i32 + 64).clamp(384, 1500));
    params.set_max_tokens((seconds * 8.0) as i32 + 8);
    // SAFETY: the callback and its data are only used during `full`, below.
    unsafe {
        params.set_abort_callback(Some(moved_on));
        params.set_abort_callback_user_data(&watch as *const Watch as *mut std::ffi::c_void);
    }
    state.full(params, &samples).ok()?;
    let text: String = (0..state.full_n_segments())
        .filter_map(|index| state.get_segment(index))
        .filter_map(|segment| segment.to_str().ok().map(str::to_string))
        .collect();
    Some(text.trim().to_string())
}

pub fn model_path() -> PathBuf {
    models_dir().join(selected_model().file_name)
}

fn models_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("jot").join("models")
}

fn digest_for(path: &Path) -> Result<&'static str, String> {
    match path.file_name().and_then(|name| name.to_str()) {
        Some("ggml-tiny.bin") => Ok(TINY.sha256),
        Some("ggml-base.bin") => Ok(BASE.sha256),
        Some("ggml-small.bin") => Ok(SMALL.sha256),
        _ => Err("unknown speech model".to_string()),
    }
}

/// Use the selected model when its digest matches. Otherwise download it
/// over HTTPS and keep it only when the digest matches.
pub fn ensure_model() -> Result<PathBuf, String> {
    let model = selected_model();
    let path = model_path();
    if path.is_file() && digest_matches(&path, model.sha256).unwrap_or(false) {
        return Ok(path);
    }
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    eprintln!("Downloading the speech model.");
    download(model.url, &path, model.sha256)?;
    if !digest_matches(&path, model.sha256).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
        return Err("model digest does not match".to_string());
    }
    Ok(path)
}

fn download(url: &str, dest: &Path, expected_sha256: &str) -> Result<(), String> {
    let parent = dest.parent().ok_or("model folder is missing")?;
    std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    let partial = dest.with_extension("bin.partial");
    let response = ureq::AgentBuilder::new()
        .https_only(true)
        .redirects(10)
        .build()
        .get(url)
        .set("User-Agent", "jot/0.1")
        .call()
        .map_err(|err| format!("model download failed: {err}"))?;
    if response.status() != 200 {
        return Err(format!("model download failed: HTTP {}", response.status()));
    }
    let total = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(&partial).map_err(|err| err.to_string())?;
    let mut buf = [0u8; 64 * 1024];
    let mut got = 0u64;
    let mut next_mark = 10u64;
    loop {
        let read = reader.read(&mut buf).map_err(|err| err.to_string())?;
        if read == 0 {
            break;
        }
        file.write_all(&buf[..read])
            .map_err(|err| err.to_string())?;
        got += read as u64;
        if total > 0 {
            let pct = got * 100 / total;
            if pct >= next_mark {
                eprintln!("speech model {pct}%");
                next_mark = (pct / 10 + 1) * 10;
            }
        }
    }
    file.sync_all().ok();
    drop(file);
    let actual = file_sha256(&partial).map_err(|err| err.to_string())?;
    if !actual.eq_ignore_ascii_case(expected_sha256) {
        let _ = std::fs::remove_file(&partial);
        return Err("model digest does not match".to_string());
    }
    std::fs::rename(&partial, dest).map_err(|err| err.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_around_a_tone_is_removed() {
        let mut samples = vec![0.0f32; 16_000];
        for sample in samples.iter_mut().skip(8_000).take(1_600) {
            *sample = 0.2;
        }
        let kept = trim_silence(&samples);
        assert!(kept.len() < 4_000);
        assert!(kept.iter().any(|sample| *sample > 0.1));
    }

    #[test]
    fn a_silent_buffer_becomes_empty() {
        assert!(trim_silence(&vec![0.0; 8_000]).is_empty());
    }

    #[test]
    fn english_is_the_default_and_auto_detects_only_when_asked() {
        assert_eq!(language_from(None).as_deref(), Some("en"));
        assert_eq!(language_from(Some("")).as_deref(), Some("en"));
        assert_eq!(language_from(Some("EN")).as_deref(), Some("en"));
        assert_eq!(language_from(Some("auto")), None);
        assert_eq!(language_from(Some("fr")).as_deref(), Some("fr"));
    }

    fn wav_samples(path: &Path) -> Vec<i16> {
        let bytes = std::fs::read(path).expect("sample wav");
        let mut index = 12;
        while index + 8 <= bytes.len() {
            let id = &bytes[index..index + 4];
            let size = u32::from_le_bytes(bytes[index + 4..index + 8].try_into().unwrap()) as usize;
            if id == b"data" {
                let data = &bytes[index + 8..index + 8 + size];
                return data
                    .chunks_exact(2)
                    .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
                    .collect();
            }
            index += 8 + size;
        }
        panic!("wav has no data chunk");
    }

    #[test]
    #[ignore = "loads the selected speech model and transcribes a sample"]
    fn a_known_clip_transcribes() {
        let wav = PathBuf::from(std::env::var("JOT_SAMPLE").expect("JOT_SAMPLE"));
        let mut speech = WhisperSpeech::open(&model_path()).expect("model");
        let samples = wav_samples(&wav);
        speech.push(&samples);
        let text = speech.finish().to_lowercase();
        assert!(text.contains("country"), "transcript was {text}");
    }

    /// Feeds a clip at speaking speed and prints what the live window would show:
    /// `JOT_SAMPLE=<wav> cargo test --release -p jot-windows live_clip -- --ignored --nocapture`
    #[test]
    #[ignore = "loads the selected speech model and transcribes a sample"]
    fn a_live_clip_shows_words_before_the_end() {
        let wav = PathBuf::from(std::env::var("JOT_SAMPLE").expect("JOT_SAMPLE"));
        let mut speech = WhisperSpeech::open(&model_path()).expect("model");
        let live = speech.watch();
        speech.reset();
        let from = std::time::Instant::now();
        let mut shown = live.words();
        for chunk in wav_samples(&wav).chunks(1_600) {
            speech.push(chunk);
            std::thread::sleep(std::time::Duration::from_millis(100));
            let words = live.words();
            if words != shown {
                println!(
                    "{:5.1}s  {} [{}]",
                    from.elapsed().as_secs_f32(),
                    words.steady,
                    words.rest
                );
                shown = words;
            }
        }
        let all = format!("{} {}", shown.steady, shown.rest).to_lowercase();
        assert!(all.contains("country"), "only {shown:?}");
        let from = std::time::Instant::now();
        let text = speech.finish();
        println!("final after {:.1}s  {text}", from.elapsed().as_secs_f32());
        assert_eq!(live.words().steady, text);
    }
}
