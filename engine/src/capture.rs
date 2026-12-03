// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// 16 kHz mono frames for one take. The engine does not open a device.
pub trait Capture {
    fn push(&mut self, pcm: &[i16]);
    fn take(&mut self) -> Vec<i16>;
    fn discard(&mut self);
}

/// In-memory capture. `discard` drops the frames from the finished take.
#[derive(Debug, Default)]
pub struct MemoryCapture {
    frames: Vec<i16>,
}

impl MemoryCapture {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

impl Capture for MemoryCapture {
    fn push(&mut self, pcm: &[i16]) {
        self.frames.extend_from_slice(pcm);
    }

    fn take(&mut self) -> Vec<i16> {
        std::mem::take(&mut self.frames)
    }

    fn discard(&mut self) {
        self.frames.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discard_drops_the_take() {
        let mut capture = MemoryCapture::new();
        capture.push(&[1, 2, 3]);
        capture.discard();
        assert!(capture.is_empty());
        assert!(capture.take().is_empty());
    }

    #[test]
    fn take_returns_the_frames_once() {
        let mut capture = MemoryCapture::new();
        capture.push(&[4, 5]);
        assert_eq!(capture.take(), vec![4, 5]);
        assert!(capture.is_empty());
    }
}
