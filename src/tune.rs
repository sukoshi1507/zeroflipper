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
const CHORDS: [(u8, [u8; 3]); 8] = [
    (45, [69, 72, 76]),
    (41, [65, 69, 72]),
    (48, [67, 72, 76]),
    (43, [67, 71, 74]),
    (45, [69, 72, 76]),
    (41, [65, 69, 72]),
    (50, [65, 69, 74]),
    (40, [64, 68, 71]),
];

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

/// "Opening Night", the theme of Zero Odyssey: eight bars of a march in D minor, horns over timpani and snare.
const MARCH_STEP: usize = 3150;
pub const MARCH_BPM: u16 = 105;
const MARCH_CHORDS: [(u8, [u8; 3]); 8] = [
    (38, [62, 65, 69]),
    (34, [62, 65, 70]),
    (41, [65, 69, 72]),
    (36, [64, 67, 72]),
    (38, [62, 65, 69]),
    (43, [62, 67, 70]),
    (34, [62, 65, 70]),
    (45, [64, 69, 73]),
];
/// Eighth notes.
const HORNS: [u8; 64] = [
    74, H, H, 72, 74, H, 77, H, 82, H, H, H, 81, 79, 77, H, //
    81, H, 79, 77, 72, H, H, R, 76, H, 79, H, 84, H, H, R, //
    86, H, H, 84, 82, 81, 77, H, 79, H, 82, H, 86, H, 82, H, //
    89, H, 86, H, 82, H, 81, H, 81, H, H, H, 85, H, H, R,
];

fn march() -> Vec<i16> {
    let total = MARCH_STEP * 16 * 8;
    let (mut dry, mut horns, mut strings) = (vec![0.0f32; total], vec![0.0f32; total], vec![0.0f32; total]);
    let mut seed = 0x0d55_e711;
    for (bar, (root, notes)) in MARCH_CHORDS.into_iter().enumerate() {
        let start = bar * 16 * MARCH_STEP;
        for n in notes {
            pulse(&mut strings, start, 16 * MARCH_STEP - 400, freq(n as i8 - 12), 0.35, 0.035, 0.006);
        }
        for i in 0..16 {
            let at = start + i * MARCH_STEP;
            if i % 4 == 0 {
                triangle_bass(&mut dry, at, 3 * MARCH_STEP, freq(root as i8 + if i % 8 == 4 { 7 } else { 0 }), 0.36);
            }
            if i == 0 || i == 8 || i == 14 {
                kick(&mut dry, at);
            }
            // the snare of the march, with its rolls
            if matches!(i, 4 | 7 | 8 | 12) || (bar % 4 == 3 && i >= 12) {
                hit(&mut dry, at, 0.07, if i % 4 == 0 { 0.17 } else { 0.1 }, false, 0.2, &mut seed);
            }
        }
        if bar % 4 == 0 {
            hit(&mut dry, start, 1.1, 0.13, true, 0.0, &mut seed);
        }
    }
    let mut e = 0;
    while e < HORNS.len() {
        let mut len = 1;
        while e + len < HORNS.len() && HORNS[e + len] == H {
            len += 1;
        }
        if HORNS[e] != R && HORNS[e] != H {
            let (at, long) = (e * 2 * MARCH_STEP, len * 2 * MARCH_STEP - 350);
            pulse(&mut horns, at, long, freq(HORNS[e] as i8 - 12), 0.3, 0.12, 0.007);
            pulse(&mut horns, at, long, freq(HORNS[e] as i8), 0.18, 0.055, 0.007);
        }
        e += len;
    }
    let mut mix = dry;
    add_with_echo(&mut mix, &horns, &[(MARCH_STEP * 2, 0.25), (MARCH_STEP * 5, 0.12)]);
    add_with_echo(&mut mix, &strings, &[(MARCH_STEP * 3, 0.3)]);
    finish(&mix, 21_000.0)
}

pub fn overture() -> &'static [i16] {
    static T: OnceLock<Vec<i16>> = OnceLock::new();
    T.get_or_init(march)
}

/// "Insert Coin", the theme of Zero Arcade: eight quick bars in C major, two pulses and noise.
const COIN_STEP: usize = 2205;
pub const COIN_BPM: u16 = 150;
const COIN_ROOTS: [u8; 8] = [48, 45, 41, 43, 48, 45, 50, 43];
/// Eighth notes.
const COIN_LEAD: [u8; 64] = [
    72, 76, 79, 76, 84, H, 79, R, 81, 76, 72, 76, 81, H, 83, 84, //
    77, 81, 84, 81, 89, H, 84, 81, 79, 83, 86, 83, 91, H, R, 79, //
    84, 84, R, 79, 76, 79, 84, 88, 88, 86, 84, 81, 84, H, 81, R, //
    86, 89, 86, 81, 77, 81, 86, H, 91, 89, 86, 83, 79, 83, 86, R,
];

fn jingle() -> Vec<i16> {
    let total = COIN_STEP * 16 * 8;
    let (mut dry, mut lead) = (vec![0.0f32; total], vec![0.0f32; total]);
    let mut seed = 0x1c01_0b17;
    for (bar, root) in COIN_ROOTS.into_iter().enumerate() {
        let start = bar * 16 * COIN_STEP;
        for i in 0..16 {
            let at = start + i * COIN_STEP;
            // a bass that jumps by octaves
            if i % 2 == 0 {
                pulse(&mut dry, at, 2 * COIN_STEP - 500, freq((root + [0, 12, 7, 12][i / 2 % 4]) as i8 - 12), 0.5, 0.13, 0.0);
            }
            if i % 8 == 0 {
                kick(&mut dry, at);
            }
            if i % 8 == 4 {
                hit(&mut dry, at, 0.09, 0.2, false, 0.15, &mut seed);
            }
            if i % 2 == 1 {
                hit(&mut dry, at, 0.018, 0.07, true, 0.0, &mut seed);
            }
        }
    }
    let mut e = 0;
    while e < COIN_LEAD.len() {
        let mut len = 1;
        while e + len < COIN_LEAD.len() && COIN_LEAD[e + len] == H {
            len += 1;
        }
        if COIN_LEAD[e] != R && COIN_LEAD[e] != H {
            pulse(&mut lead, e * 2 * COIN_STEP, len * 2 * COIN_STEP - 450, freq(COIN_LEAD[e] as i8), 0.25, 0.12, 0.004);
        }
        e += len;
    }
    let mut mix = dry;
    add_with_echo(&mut mix, &lead, &[(COIN_STEP * 3, 0.25)]);
    finish(&mix, 21_000.0)
}

pub fn coin() -> &'static [i16] {
    static T: OnceLock<Vec<i16>> = OnceLock::new();
    T.get_or_init(jingle)
}

/// "Last Call", the theme of Zero Club: eight bars of a slow swing, a walking bass under brushes and a muted horn. The
/// grid is the triplet.
const SWING_STEP: usize = 4800;
pub const SWING_BPM: u16 = 92;
/// For each bar the four notes the bass walks, then the chord.
const SWING_BARS: [([u8; 4], [u8; 3]); 8] = [
    ([36, 40, 43, 45], [64, 67, 70]),
    ([41, 45, 48, 49], [63, 65, 69]),
    ([36, 40, 43, 46], [64, 67, 70]),
    ([36, 38, 39, 40], [64, 70, 74]),
    ([41, 45, 48, 45], [63, 65, 69]),
    ([42, 45, 48, 45], [63, 66, 69]),
    ([43, 41, 38, 35], [65, 69, 71]),
    ([36, 43, 38, 43], [64, 67, 70]),
];
/// Twelve triplets a bar.
const SWING_HORN: [[u8; 12]; 8] = [
    [R, R, 67, 70, H, 72, 75, H, H, 72, H, R],
    [69, H, H, R, R, 65, 69, H, 72, 70, H, H],
    [67, H, H, H, H, R, R, R, 63, 64, H, 67],
    [70, H, 67, 64, H, H, R, R, R, R, R, R],
    [R, R, 72, 75, H, 77, 81, H, H, 77, H, R],
    [78, H, 75, 72, H, 69, 72, H, H, H, R, R],
    [74, H, 71, 69, H, 67, 65, H, 62, 65, H, 69],
    [72, H, H, H, H, H, R, R, R, 67, H, R],
];

fn swing() -> Vec<i16> {
    let total = SWING_STEP * 12 * 8;
    let (mut dry, mut horn, mut keys) = (vec![0.0f32; total], vec![0.0f32; total], vec![0.0f32; total]);
    let mut seed = 0x001a_5c11;
    for (bar, (walk, chord)) in SWING_BARS.into_iter().enumerate() {
        let start = bar * 12 * SWING_STEP;
        for (beat, note) in walk.into_iter().enumerate() {
            let at = start + beat * 3 * SWING_STEP;
            triangle_bass(&mut dry, at, 3 * SWING_STEP - 600, freq(note as i8), 0.34);
            // the ride cymbal: on the beat, and skipping before the second and the fourth
            hit(&mut dry, at, 0.09, 0.055, true, 0.0, &mut seed);
            if beat % 2 == 1 {
                hit(&mut dry, at, 0.14, 0.07, false, 0.05, &mut seed);
                hit(&mut dry, at + 2 * SWING_STEP, 0.05, 0.04, true, 0.0, &mut seed);
            }
        }
        if bar % 4 == 0 {
            kick(&mut dry, start);
        }
        // the piano answers off the beat
        for at in [2, 7] {
            for n in chord {
                pulse(&mut keys, start + at * SWING_STEP, SWING_STEP * if at == 2 { 1 } else { 2 }, freq(n as i8), 0.12, 0.05, 0.0);
            }
        }
        let notes = SWING_HORN[bar];
        let mut e = 0;
        while e < notes.len() {
            let mut len = 1;
            while e + len < notes.len() && notes[e + len] == H {
                len += 1;
            }
            if notes[e] != R && notes[e] != H {
                pulse(&mut horn, start + e * SWING_STEP, len * SWING_STEP - 500, freq(notes[e] as i8), 0.4, 0.1, 0.011);
            }
            e += len;
        }
    }
    let mut mix = dry;
    add_with_echo(&mut mix, &horn, &[(SWING_STEP * 2, 0.22), (SWING_STEP * 5, 0.1)]);
    add_with_echo(&mut mix, &keys, &[(SWING_STEP, 0.2)]);
    finish(&mix, 20_000.0)
}

pub fn last_call() -> &'static [i16] {
    static T: OnceLock<Vec<i16>> = OnceLock::new();
    T.get_or_init(swing)
}

/// "The Old Stones", the theme of Zero Legends: a jig of eight bars played twice, a pipe over a drone and a frame drum.
/// The grid is the quaver, six to a bar.
const JIG_STEP: usize = 4000;
pub const JIG_BPM: u16 = 110;
/// The root of each bar.
const JIG_ROOTS: [u8; 8] = [38, 38, 36, 36, 38, 41, 36, 38];
const JIG_PIPE: [[u8; 6]; 8] = [
    [74, H, 76, 77, 76, 74],
    [81, H, 77, 74, 76, 77],
    [79, H, 76, 72, H, 76],
    [79, 81, 79, 76, 74, 72],
    [74, H, 76, 77, 79, 81],
    [84, H, 81, 77, H, 81],
    [79, 76, 72, 76, 79, 76],
    [74, H, H, 74, H, R],
];

fn jig() -> Vec<i16> {
    let total = JIG_STEP * 6 * 16;
    let (mut dry, mut pipe, mut harp) = (vec![0.0f32; total], vec![0.0f32; total], vec![0.0f32; total]);
    let mut seed = 0x000d_ace5;
    for bar in 0..16 {
        let start = bar * 6 * JIG_STEP;
        let root = JIG_ROOTS[bar % 8];
        // the drone, and the fifth over it
        triangle_bass(&mut dry, start, 6 * JIG_STEP - 200, freq(root as i8), 0.24);
        triangle_bass(&mut dry, start, 6 * JIG_STEP - 200, freq(root as i8 + 7), 0.10);
        kick(&mut dry, start);
        for e in 0..6 {
            let strong = e % 3 == 0;
            hit(&mut dry, start + e * JIG_STEP, if strong { 0.12 } else { 0.05 }, if strong { 0.09 } else { 0.045 }, !strong, 0.1, &mut seed);
        }
        // the harp joins the second time through
        if bar >= 8 {
            for (e, up) in [(0, 12), (2, 19), (3, 24), (5, 19)] {
                pulse(&mut harp, start + e * JIG_STEP, JIG_STEP, freq(root as i8 + up), 0.5, 0.07, 0.0);
            }
        }
        let notes = JIG_PIPE[bar % 8];
        let mut e = 0;
        while e < notes.len() {
            let mut len = 1;
            while e + len < notes.len() && notes[e + len] == H {
                len += 1;
            }
            if notes[e] != R && notes[e] != H {
                pulse(&mut pipe, start + e * JIG_STEP, len * JIG_STEP - 300, freq(notes[e] as i8), 0.5, 0.11, 0.008);
            }
            e += len;
        }
    }
    let mut mix = dry;
    add_with_echo(&mut mix, &pipe, &[(JIG_STEP * 3, 0.2), (JIG_STEP * 6, 0.09)]);
    add_with_echo(&mut mix, &harp, &[(JIG_STEP * 2, 0.3)]);
    finish(&mix, 20_000.0)
}

pub fn old_stones() -> &'static [i16] {
    static T: OnceLock<Vec<i16>> = OnceLock::new();
    T.get_or_init(jig)
}

/// "Soundcheck", the theme of Zero Stage: eight bars of straight rock, drums, bass, a chopped guitar and a lead that
/// comes in for the second half. The grid is the semiquaver.
const ROCK_STEP: usize = 2756;
pub const ROCK_BPM: u16 = 120;
const ROCK_ROOTS: [u8; 8] = [40, 40, 43, 45, 40, 40, 38, 47];
/// The lead of the last four bars, in quavers.
const ROCK_LEAD: [[u8; 8]; 4] = [[76, H, 79, 76, 83, H, H, 79], [76, 79, 81, 83, H, 81, 79, H], [78, H, 74, 78, 81, H, 78, 74], [83, H, H, H, 81, 78, 75, H]];

fn rock() -> Vec<i16> {
    let total = ROCK_STEP * 16 * 8;
    let (mut dry, mut guitar, mut lead) = (vec![0.0f32; total], vec![0.0f32; total], vec![0.0f32; total]);
    let mut seed = 0x0000_70cc;
    for (bar, root) in ROCK_ROOTS.into_iter().enumerate() {
        let start = bar * 16 * ROCK_STEP;
        for s in 0..16 {
            let at = start + s * ROCK_STEP;
            if [0, 7, 8, 10].contains(&s) {
                kick(&mut dry, at);
            }
            if s == 4 || s == 12 {
                hit(&mut dry, at, 0.16, 0.2, true, 0.3, &mut seed);
            }
            if s % 2 == 0 {
                hit(&mut dry, at, 0.04, 0.045, true, 0.0, &mut seed);
                triangle_bass(&mut dry, at, 2 * ROCK_STEP - 400, freq(root as i8), 0.28);
            }
            // chopped fifths
            if [0, 3, 6, 10, 12, 14].contains(&s) {
                for up in [12, 19, 24] {
                    pulse(&mut guitar, at, ROCK_STEP * if s == 6 { 3 } else { 2 } - 500, freq(root as i8 + up), 0.3, 0.065, 0.004);
                }
            }
        }
        if bar >= 4 {
            let notes = ROCK_LEAD[bar - 4];
            let mut e = 0;
            while e < notes.len() {
                let mut len = 1;
                while e + len < notes.len() && notes[e + len] == H {
                    len += 1;
                }
                if notes[e] != R && notes[e] != H {
                    pulse(&mut lead, start + e * 2 * ROCK_STEP, len * 2 * ROCK_STEP - 400, freq(notes[e] as i8), 0.5, 0.12, 0.012);
                }
                e += len;
            }
        }
    }
    let mut mix = dry;
    add_with_echo(&mut mix, &guitar, &[(ROCK_STEP, 0.15)]);
    add_with_echo(&mut mix, &lead, &[(ROCK_STEP * 3, 0.28), (ROCK_STEP * 6, 0.12)]);
    finish(&mix, 21_000.0)
}

pub fn soundcheck() -> &'static [i16] {
    static T: OnceLock<Vec<i16>> = OnceLock::new();
    T.get_or_init(rock)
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

    #[test]
    fn every_bar_of_the_overture_sounds() {
        assert_eq!(overture().len(), MARCH_STEP * 128);
        assert!(overture().chunks(16 * MARCH_STEP).all(|bar| bar.iter().any(|s| s.unsigned_abs() > 800)));
        assert_eq!(coin().len(), COIN_STEP * 128);
        assert!(coin().chunks(16 * COIN_STEP).all(|bar| bar.iter().any(|s| s.unsigned_abs() > 800)));
        assert_eq!(last_call().len(), SWING_STEP * 96);
        assert_eq!(old_stones().len(), JIG_STEP * 96);
        assert_eq!(soundcheck().len(), ROCK_STEP * 128);
        assert!(soundcheck().chunks(16 * ROCK_STEP).all(|bar| bar.iter().any(|s| s.unsigned_abs() > 800)));
        assert!(old_stones().chunks(6 * JIG_STEP).all(|bar| bar.iter().any(|s| s.unsigned_abs() > 800)));
        assert!(last_call().chunks(12 * SWING_STEP).all(|bar| bar.iter().any(|s| s.unsigned_abs() > 800)));
    }
}
