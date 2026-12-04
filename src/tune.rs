// SPDX-License-Identifier: MIT
//! "Neon Drain", ZeroFlipper's own tune, in the manner of a four-channel tracker module: 16 bars at 125 bpm in A
//! minor, octave bass, chords played as very fast arpeggios, a lead with an echo, and drums. Synthesised with the voices
//! of `zerostack-cardputer3d`; no sample, no file.

use std::sync::OnceLock;
use zerostack_cardputer3d::synth::{add_with_echo, finish, freq, hit, kick, pulse, triangle_bass, RATE};

pub const BARS: usize = 16;
/// A sixteenth at 125 bpm, in samples: a whole number, so that the picture never drifts from the sound.
const STEP: usize = 2646;
pub const BPM: f32 = RATE as f32 * 15.0 / STEP as f32;

/// Rest, and "the note before goes on".
const R: u8 = 0;
const H: u8 = 1;

/// The chords, one a bar: root (bass) and the three notes of the arpeggio. Am F C G | Am F Dm E
const CHORDS: [(u8, [u8; 3]); 8] =
    [(45, [69, 72, 76]), (41, [65, 69, 72]), (48, [67, 72, 76]), (43, [67, 71, 74]), (45, [69, 72, 76]), (41, [65, 69, 72]), (50, [65, 69, 74]), (40, [64, 68, 71])];

/// Eight bars of eighth notes.
const LEAD: [u8; 64] = [
    76, H, 76, 79, 81, H, 76, R, 77, H, 77, 76, 72, H, 69, R, //
    79, H, 79, 76, 84, H, 79, R, 83, H, 81, 79, 74, H, H, R, //
    81, 81, R, 84, 83, 81, 79, 76, 77, H, 81, 84, 81, H, 77, R, //
    74, 77, 81, 86, 84, H, 81, H, 80, H, 83, H, 88, H, H, R,
];

fn render() -> Vec<i16> {
    let total = STEP * 16 * BARS;
    let (mut dry, mut lead, mut arp) = (vec![0.0f32; total], vec![0.0f32; total], vec![0.0f32; total]);
    let mut seed = 0xa500_0b01;
    for bar in 0..BARS {
        let start = bar * 16 * STEP;
        let (root, notes) = CHORDS[bar % 8];
        let intro = bar < 4;
        // the arpeggio: the three notes in turn, fifty times a second, as the old players did
        let tick = RATE as usize / 50;
        for k in 0..16 * STEP / tick {
            let at = start + k * tick;
            let gain = if k * tick % (4 * STEP) < 2 * STEP { 0.05 } else { 0.028 };
            pulse(&mut arp, at, tick, freq(notes[k % 3] as i8), 0.25, gain, 0.0);
        }
        for i in 0..16 {
            let at = start + i * STEP;
            if i % 2 == 0 {
                let up = if i % 4 == 2 { 12 } else { 0 };
                triangle_bass(&mut dry, at, 2 * STEP - 250, freq((root + up) as i8 - 12), 0.34);
            }
            if i % 4 == 0 || (!intro && i == 10) {
                kick(&mut dry, at);
            }
            if !intro && (i == 4 || i == 12) {
                hit(&mut dry, at, 0.13, 0.24, false, 0.35, &mut seed);
            }
            if i % 2 == 1 || (bar % 4 == 3 && i >= 12) {
                hit(&mut dry, at, 0.025, if i % 4 == 3 { 0.1 } else { 0.055 }, true, 0.0, &mut seed);
            }
        }
        if bar % 8 == 4 || bar == 0 {
            hit(&mut dry, start, 0.8, 0.14, true, 0.0, &mut seed);
        }
    }
    // the lead enters after the intro and plays the eight bars, then their second half again
    let mut e = 32;
    while e < BARS * 8 {
        let note = LEAD[(e - 32) % LEAD.len()];
        let mut len = 1;
        while e + len < BARS * 8 && LEAD[(e + len - 32) % LEAD.len()] == H {
            len += 1;
        }
        if note != R && note != H {
            pulse(&mut lead, e * 2 * STEP, len * 2 * STEP - 300, freq(note as i8), 0.5, 0.13, 0.009);
        }
        e += len;
    }
    let mut mix = dry;
    add_with_echo(&mut mix, &lead, &[(STEP * 3, 0.35), (STEP * 6, 0.15)]);
    add_with_echo(&mut mix, &arp, &[(STEP * 3, 0.3)]);
    finish(&mix, 21_000.0)
}

/// Worked out once: it takes a moment on the device.
pub fn pcm() -> &'static [i16] {
    static T: OnceLock<Vec<i16>> = OnceLock::new();
    T.get_or_init(render)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title::TIMELINE;

    #[test]
    fn the_tune_lasts_as_long_as_the_show_and_every_bar_sounds() {
        let secs = pcm().len() as f32 / RATE as f32;
        assert!((secs - TIMELINE.length()).abs() < 0.001, "{secs} {}", TIMELINE.length());
        for (i, bar) in pcm().chunks(16 * STEP).enumerate() {
            assert!(bar.iter().any(|s| s.unsigned_abs() > 800), "bar {i}");
        }
        assert_eq!(LEAD.len() % 8, 0);
    }
}
