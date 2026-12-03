// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! On-device Whisper. The model file is loaded only after its SHA-256 matches.
//! Audio stays in memory for the take and is dropped when transcription returns.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use jot_engine::{digest_matches, file_sha256, Speech};
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters,
};

/// Published SHA-256 of ggml-tiny.bin from ggerganov/whisper.cpp.
pub const MODEL_SHA256: &str = "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21";
const MODEL_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin";

pub struct WhisperSpeech {
    context: WhisperContext,
    samples: Vec<f32>,
}

impl WhisperSpeech {
    pub fn open(path: &Path) -> Result<Self, String> {
        let matches = digest_matches(path, MODEL_SHA256).map_err(|err| err.to_string())?;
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
            context,
            samples: Vec::new(),
        })
    }
}

impl Speech for WhisperSpeech {
    fn ready(&self) -> bool {
        true
    }

    fn reset(&mut self) {
        self.samples.clear();
    }

    fn push(&mut self, pcm: &[i16]) {
        self.samples.reserve(pcm.len());
        for sample in pcm {
            self.samples.push(*sample as f32 / 32768.0);
        }
    }

    fn partial(&self) -> String {
        String::new()
    }

    fn finish(&mut self) -> String {
        let samples = std::mem::take(&mut self.samples);
        if samples.len() < 1_600 {
            return String::new();
        }
        match transcribe(&self.context, &samples) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("transcription failed: {err}");
                String::new()
            }
        }
    }
}

fn transcribe(context: &WhisperContext, samples: &[f32]) -> Result<String, String> {
    let mut state = context
        .create_state()
        .map_err(|err| format!("could not start transcription: {err}"))?;
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(1, 8) as std::os::raw::c_int;
    params.set_n_threads(threads);
    params.set_translate(false);
    params.set_language(None);
    params.set_no_context(true);
    params.set_no_timestamps(true);
    params.set_suppress_blank(true);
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

pub fn model_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("jot").join("models").join("ggml-tiny.bin")
}

/// Use the model already on disk when its digest matches. Otherwise download
/// it over HTTPS and keep it only when the digest matches.
pub fn ensure_model() -> Result<PathBuf, String> {
    let path = model_path();
    if path.is_file() && digest_matches(&path, MODEL_SHA256).unwrap_or(false) {
        return Ok(path);
    }
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    eprintln!("Downloading the speech model.");
    download(MODEL_URL, &path)?;
    if !digest_matches(&path, MODEL_SHA256).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
        return Err("model digest does not match".to_string());
    }
    Ok(path)
}

fn download(url: &str, dest: &Path) -> Result<(), String> {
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
        file.write_all(&buf[..read]).map_err(|err| err.to_string())?;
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
    if !actual.eq_ignore_ascii_case(MODEL_SHA256) {
        let _ = std::fs::remove_file(&partial);
        return Err("model digest does not match".to_string());
    }
    std::fs::rename(&partial, dest).map_err(|err| err.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    #[ignore = "loads ggml-tiny and transcribes a sample"]
    fn a_known_clip_transcribes() {
        let wav = PathBuf::from(std::env::var("JOT_SAMPLE").expect("JOT_SAMPLE"));
        let mut speech = WhisperSpeech::open(&model_path()).expect("model");
        let samples = wav_samples(&wav);
        speech.push(&samples);
        let text = speech.finish().to_lowercase();
        assert!(
            text.contains("country"),
            "transcript was {text}"
        );
    }
}
