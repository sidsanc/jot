// Copyright (C) 2026 Siddhant Sancheti. SPDX-License-Identifier: AGPL-3.0-or-later

/// What the listening pill is showing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Surface {
    Idle,
    Listening { partial: String },
    Holding { take_id: u64, text: String },
    HeardNothing,
}

/// Five bars from a microphone peak. Silence stays at zero.
pub fn level_bars(peak: i16) -> u8 {
    match peak.unsigned_abs() {
        0..400 => 0,
        400..1_200 => 1,
        1_200..3_000 => 2,
        3_000..7_000 => 3,
        7_000..14_000 => 4,
        _ => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_draws_no_bars() {
        assert_eq!(level_bars(0), 0);
        assert_eq!(level_bars(200), 0);
    }

    #[test]
    fn a_voice_raises_the_bars() {
        assert_eq!(level_bars(8_000), 4);
        assert_eq!(level_bars(i16::MAX), 5);
    }
}
