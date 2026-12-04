// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

//! Default-microphone capture for one take.
//!
//! WASAPI shared mode converts the device mix to 16 kHz mono 16-bit PCM.
//! Frames live only until the take ends. This module does not write them anywhere.

pub const SAMPLE_RATE: u32 = 16_000;

/// Little-endian 16-bit frames from one capture packet.
/// A silent packet is zeros and the bytes are not read as audio.
pub fn frames_from_packet(bytes: &[u8], silent: bool) -> Vec<i16> {
    let count = bytes.len() / 2;
    if silent {
        return vec![0; count];
    }
    bytes
        .chunks_exact(2)
        .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
        .collect()
}

pub fn peak(frames: &[i16]) -> i16 {
    frames
        .iter()
        .copied()
        .map(i16::saturating_abs)
        .max()
        .unwrap_or(0)
}

#[cfg(windows)]
mod device {
    use std::sync::atomic::{AtomicBool, Ordering};

    use windows::Win32::Media::Audio::{
        eCapture, eConsole, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
        IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX,
        WAVE_FORMAT_PCM,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    use super::{frames_from_packet, SAMPLE_RATE};

    pub struct Microphone {
        client: IAudioClient,
        capture: IAudioCaptureClient,
    }

    impl Microphone {
        pub fn open() -> Result<Self, String> {
            ensure_com()?;
            unsafe {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                        .map_err(|err| format!("audio device list failed: {err}"))?;
                let device = enumerator
                    .GetDefaultAudioEndpoint(eCapture, eConsole)
                    .map_err(|err| format!("no default microphone: {err}"))?;
                let client: IAudioClient = device
                    .Activate(CLSCTX_ALL, None)
                    .map_err(|err| format!("microphone open failed: {err}"))?;
                let format = pcm_format();
                client
                    .Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                            | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                        0,
                        0,
                        &format,
                        None,
                    )
                    .map_err(|err| format!("microphone format failed: {err}"))?;
                let capture = client
                    .GetService::<IAudioCaptureClient>()
                    .map_err(|err| format!("microphone buffer failed: {err}"))?;
                client
                    .Start()
                    .map_err(|err| format!("microphone start failed: {err}"))?;
                Ok(Self { client, capture })
            }
        }

        pub fn drain(&self) -> Result<Vec<i16>, String> {
            let mut frames = Vec::new();
            unsafe {
                loop {
                    let packet = self
                        .capture
                        .GetNextPacketSize()
                        .map_err(|err| format!("microphone read failed: {err}"))?;
                    if packet == 0 {
                        break;
                    }
                    let mut data = std::ptr::null_mut();
                    let mut count = 0u32;
                    let mut flags = 0u32;
                    self.capture
                        .GetBuffer(&mut data, &mut count, &mut flags, None, None)
                        .map_err(|err| format!("microphone read failed: {err}"))?;
                    if count > 0 && count < 1_000_000 {
                        let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
                        if silent || data.is_null() {
                            frames.extend(std::iter::repeat(0).take(count as usize));
                        } else {
                            let bytes = std::slice::from_raw_parts(data, count as usize * 2);
                            frames.extend(frames_from_packet(bytes, false));
                        }
                    }
                    self.capture
                        .ReleaseBuffer(count)
                        .map_err(|err| format!("microphone read failed: {err}"))?;
                }
            }
            Ok(frames)
        }

        pub fn stop_and_drain(&self) -> Result<Vec<i16>, String> {
            unsafe {
                self.client
                    .Stop()
                    .map_err(|err| format!("microphone stop failed: {err}"))?;
            }
            self.drain()
        }
    }

    impl Drop for Microphone {
        fn drop(&mut self) {
            unsafe {
                let _ = self.client.Stop();
            }
        }
    }

    fn pcm_format() -> WAVEFORMATEX {
        let block = 2u16;
        WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: SAMPLE_RATE,
            nAvgBytesPerSec: SAMPLE_RATE * block as u32,
            nBlockAlign: block,
            wBitsPerSample: 16,
            cbSize: 0,
        }
    }

    fn ensure_com() -> Result<(), String> {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.load(Ordering::SeqCst) {
            return Ok(());
        }
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr.is_err() {
                return Err(format!("audio runtime failed: {hr}"));
            }
        }
        STARTED.store(true, Ordering::SeqCst);
        Ok(())
    }
}

#[cfg(windows)]
pub use device::Microphone;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_bytes_become_16_bit_frames() {
        let frames = frames_from_packet(&[0x00, 0x00, 0xff, 0x7f, 0x00, 0x80], false);
        assert_eq!(frames, vec![0, i16::MAX, i16::MIN]);
    }

    #[test]
    fn a_silent_packet_is_zeros() {
        let frames = frames_from_packet(&[0x11, 0x22, 0x33, 0x44], true);
        assert_eq!(frames, vec![0, 0]);
        assert_eq!(peak(&frames), 0);
    }

    #[test]
    fn peak_uses_the_loudest_sample() {
        assert_eq!(peak(&[1, -40, 12]), 40);
        assert_eq!(peak(&[i16::MIN]), i16::MAX);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "opens the default microphone"]
    fn default_microphone_yields_frames() {
        let mic = Microphone::open().expect("default microphone");
        std::thread::sleep(std::time::Duration::from_millis(250));
        let frames = mic.stop_and_drain().expect("drain");
        assert!(!frames.is_empty(), "capture returned no frames");
    }
}
