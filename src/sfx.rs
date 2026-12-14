// SPDX-License-Identifier: MIT
//! The sound effects, all synthesised: sweeps, rings and bursts of noise. One short piece of PCM for each [`Cue`],
//! worked out once.

use crate::game::Cue;
use std::f32::consts::TAU;
use std::sync::OnceLock;
use zerostack_cardputer3d::synth::{freq, noise, RATE};

/// The shape of a tone.
#[derive(Clone, Copy)]
enum Wave {
    Square,
    Sine,
    Triangle,
}

struct Sound {
    mix: Vec<f32>,
    seed: u32,
}

impl Sound {
    fn new(secs: f32) -> Sound {
        Sound { mix: vec![0.0; (secs * RATE as f32) as usize], seed: 0x5f1d_0e77 }
    }

    /// A tone gliding from `from` to `to` hertz, fading out.
    fn sweep(mut self, at: f32, secs: f32, from: f32, to: f32, gain: f32, wave: Wave) -> Sound {
        let (start, n) = ((at * RATE as f32) as usize, (secs * RATE as f32) as usize);
        let mut phase = 0.0f32;
        for i in 0..n {
            let Some(s) = self.mix.get_mut(start + i) else { break };
            let k = i as f32 / n as f32;
            phase = (phase + from * (to / from).powf(k) / RATE as f32).fract();
            let v = match wave {
                Wave::Square => {
                    if phase < 0.5 {
                        0.6
                    } else {
                        -0.6
                    }
                }
                Wave::Sine => (phase * TAU).sin(),
                Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
            };
            *s += v * gain * (1.0 - k) * (1.0 - k) * (i as f32 / 30.0).min(1.0);
        }
        self
    }

    /// Noise through a low pass: `smooth` 0 hisses, near 1 rumbles.
    fn burst(mut self, at: f32, secs: f32, gain: f32, smooth: f32) -> Sound {
        let (start, n) = ((at * RATE as f32) as usize, (secs * RATE as f32) as usize);
        let mut held = 0.0f32;
        for i in 0..n {
            let Some(s) = self.mix.get_mut(start + i) else { break };
            let k = i as f32 / n as f32;
            held += (noise(&mut self.seed) - held) * (1.0 - smooth);
            *s += held * gain * (1.0 - k).powi(3) / (1.0 - smooth * 0.7);
        }
        self
    }

    /// Notes one after the other.
    fn run(mut self, at: f32, step: f32, notes: &[i8], long: f32, gain: f32, wave: Wave) -> Sound {
        for (i, &n) in notes.iter().enumerate() {
            self = self.sweep(at + i as f32 * step, long, freq(n), freq(n), gain, wave);
        }
        self
    }

    fn pcm(self) -> Vec<i16> {
        self.mix.iter().map(|s| (s.clamp(-1.0, 1.0) * 30_000.0) as i16).collect()
    }
}

/// Which piece a cue plays.
fn index(cue: Cue) -> usize {
    match cue {
        Cue::Flipper => 0,
        Cue::Knock => 1,
        Cue::Bumper(i) => 2 + i.min(2),
        Cue::Sling(_) => 5,
        Cue::Target => 6,
        Cue::Lamp => 7,
        Cue::Spin => 8,
        Cue::Saucer => 9,
        Cue::Eject => 10,
        Cue::Lock => 11,
        Cue::Multiball => 12,
        Cue::MultiballOver => 13,
        Cue::Jackpot => 14,
        Cue::SuperJackpot => 15,
        Cue::Multiplier => 16,
        Cue::SkillShot => 17,
        Cue::Combo(n) => 18 + (n.clamp(2, 5) as usize - 2),
        Cue::Kickback => 22,
        Cue::Nudge => 23,
        Cue::Warning => 24,
        Cue::Tilt => 25,
        Cue::Launch => 26,
        Cue::Saved => 27,
        Cue::Lost => 28,
        Cue::Over => 29,
        Cue::Ship => 30,
        Cue::Shield => 31,
        Cue::Core => 32,
        Cue::Jump => 33,
        Cue::Act => 34,
        Cue::Brick => 35,
        Cue::Warp => 36,
        Cue::Prize => 37,
        Cue::Level => 38,
        Cue::Key(i) => 39 + i.min(6),
        Cue::Solo => 46,
        Cue::Jam => 47,
        Cue::Scratch => 48,
        Cue::Stone(i) => 49 + i.min(4),
        Cue::Wake => 54,
        Cue::Wound => 55,
        Cue::Slain => 56,
        Cue::Breath => 57,
        Cue::Well => 58,
        Cue::Speaker(i) => 59 + i.min(1),
        Cue::Thump => 61,
        Cue::Spot => 62,
        Cue::Encore => 63,
        Cue::Backstage => 64,
    }
}

/// A struck string: the note, its octave and a little hammer.
fn piano(note: i8) -> Sound {
    Sound::new(0.5)
        .sweep(0.0, 0.48, freq(note), freq(note), 0.36, Wave::Triangle)
        .sweep(0.0, 0.3, freq(note + 12), freq(note + 12), 0.14, Wave::Sine)
        .burst(0.0, 0.012, 0.3, 0.3)
}

/// A stone that rings like a bell.
fn chime(note: i8) -> Sound {
    Sound::new(0.75)
        .sweep(0.0, 0.72, freq(note + 12), freq(note + 12), 0.3, Wave::Sine)
        .sweep(0.0, 0.35, freq(note + 31), freq(note + 31), 0.12, Wave::Sine)
        .sweep(0.0, 0.5, freq(note), freq(note), 0.14, Wave::Triangle)
}

fn all() -> Vec<Vec<i16>> {
    use Wave::{Sine, Square, Triangle};
    let bumper = |top: f32| Sound::new(0.14).sweep(0.0, 0.13, top, top / 4.0, 0.42, Square).burst(0.0, 0.03, 0.4, 0.1);
    let combo = |up: i8| Sound::new(0.3).run(0.0, 0.05, &[72 + up, 76 + up, 79 + up, 84 + up], 0.09, 0.25, Square);
    let jackpot = Sound::new(1.0).run(0.0, 0.07, &[69, 73, 76, 81, 76, 81, 85, 88], 0.2, 0.3, Square).burst(0.0, 0.5, 0.25, 0.2).sweep(
        0.55,
        0.45,
        freq(93),
        freq(93),
        0.25,
        Triangle,
    );
    let siren = (0..4).fold(Sound::new(1.4), |s, i| s.sweep(i as f32 * 0.3, 0.3, 300.0, 1400.0, 0.3, Square));
    let super_jackpot = (0..10)
        .fold(Sound::new(1.0), |s, i| s.sweep(i as f32 * 0.075, 0.12, freq(76 + i as i8 * 2), freq(88 + i as i8 * 2), 0.28, Square))
        .burst(0.0, 0.9, 0.2, 0.5);
    [
        Sound::new(0.07).burst(0.0, 0.05, 0.5, 0.75).sweep(0.0, 0.06, 160.0, 70.0, 0.35, Sine),
        Sound::new(0.04).burst(0.0, 0.035, 0.22, 0.4).sweep(0.0, 0.03, 900.0, 500.0, 0.12, Triangle),
        bumper(1300.0),
        bumper(1600.0),
        bumper(1050.0),
        Sound::new(0.12).burst(0.0, 0.1, 0.5, 0.3).sweep(0.0, 0.1, 220.0, 760.0, 0.3, Square),
        Sound::new(0.28).sweep(0.0, 0.27, 1760.0, 1750.0, 0.3, Sine).sweep(0.0, 0.18, 2637.0, 2620.0, 0.18, Sine).burst(0.0, 0.025, 0.5, 0.0),
        Sound::new(0.16).run(0.0, 0.05, &[81, 88], 0.1, 0.25, Triangle),
        Sound::new(0.03).sweep(0.0, 0.025, 2400.0, 1900.0, 0.22, Square),
        Sound::new(0.5).run(0.0, 0.06, &[84, 79, 76, 72, 67, 64], 0.12, 0.28, Triangle).burst(0.0, 0.4, 0.2, 0.9),
        Sound::new(0.35).burst(0.0, 0.2, 0.75, 0.6).sweep(0.0, 0.3, 90.0, 620.0, 0.35, Sine),
        Sound::new(0.45).run(0.1, 0.11, &[57, 64, 69], 0.2, 0.28, Square),
        siren,
        Sound::new(0.4).run(0.0, 0.1, &[69, 64, 57], 0.2, 0.25, Triangle),
        jackpot,
        super_jackpot,
        Sound::new(0.55).run(0.0, 0.09, &[60, 64, 67, 72], 0.28, 0.22, Square),
        Sound::new(0.65).run(0.0, 0.055, &[88, 91, 95, 100, 95, 100], 0.2, 0.24, Triangle),
        combo(0),
        combo(2),
        combo(4),
        combo(7),
        Sound::new(0.45).burst(0.0, 0.18, 0.9, 0.5).sweep(0.02, 0.4, 110.0, 1500.0, 0.4, Square),
        Sound::new(0.14).burst(0.0, 0.12, 0.55, 0.93).sweep(0.0, 0.12, 85.0, 50.0, 0.4, Sine),
        Sound::new(0.3).run(0.0, 0.15, &[70, 70], 0.1, 0.35, Square),
        Sound::new(0.9).sweep(0.0, 0.85, 140.0, 38.0, 0.55, Square).burst(0.0, 0.7, 0.4, 0.85),
        Sound::new(0.4).burst(0.0, 0.35, 0.4, 0.55).sweep(0.0, 0.35, 140.0, 900.0, 0.25, Triangle),
        Sound::new(0.35).run(0.0, 0.12, &[74, 86], 0.18, 0.3, Square),
        Sound::new(0.8).sweep(0.0, 0.75, 520.0, 55.0, 0.4, Triangle).burst(0.1, 0.6, 0.18, 0.9),
        Sound::new(1.6).run(0.0, 0.28, &[69, 65, 62, 57], 0.45, 0.3, Square).sweep(1.1, 0.5, 110.0, 40.0, 0.35, Sine),
        // a ship blows up
        Sound::new(0.45).burst(0.0, 0.4, 0.75, 0.7).sweep(0.0, 0.2, 900.0, 90.0, 0.3, Square),
        // a shield plate shatters
        Sound::new(0.4).burst(0.0, 0.12, 0.5, 0.05).sweep(0.0, 0.35, 2900.0, 600.0, 0.25, Triangle).sweep(0.02, 0.3, 2100.0, 400.0, 0.2, Sine),
        // the reactor hums back
        Sound::new(0.3).sweep(0.0, 0.28, 130.0, 65.0, 0.5, Sine).sweep(0.0, 0.2, 392.0, 380.0, 0.2, Triangle),
        // into the hyperspace
        Sound::new(0.8).sweep(0.0, 0.55, 60.0, 2200.0, 0.3, Square).burst(0.35, 0.4, 0.45, 0.8).sweep(0.5, 0.3, 1400.0, 220.0, 0.25, Sine),
        // an act begins: three calls of a horn
        Sound::new(0.9).run(0.0, 0.13, &[62, 69, 74], 0.22, 0.3, Square).sweep(0.4, 0.45, freq(78), freq(78), 0.25, Square).sweep(
            0.4,
            0.45,
            freq(69),
            freq(69),
            0.2,
            Triangle,
        ),
        // a brick breaks
        Sound::new(0.1).burst(0.0, 0.05, 0.4, 0.2).sweep(0.0, 0.08, 620.0, 1240.0, 0.3, Square),
        // down one pipe and up the other
        Sound::new(0.55).run(0.0, 0.045, &[72, 67, 64, 60, 55, 60, 64, 67, 72, 79], 0.06, 0.3, Square),
        // the slot rattles and pays
        Sound::new(0.95).run(0.0, 0.06, &[76, 79, 76, 79, 76, 79, 76, 79], 0.04, 0.2, Square).run(0.55, 0.08, &[84, 88, 91], 0.2, 0.3, Square),
        // the level is cleared
        Sound::new(1.3).run(0.0, 0.1, &[60, 64, 67, 72, 76, 79, 84], 0.14, 0.28, Square).sweep(0.75, 0.5, freq(88), freq(88), 0.28, Square).sweep(
            0.75,
            0.5,
            freq(72),
            freq(72),
            0.25,
            Triangle,
        ),
        // the seven keys: the blues scale of C
        piano(60),
        piano(63),
        piano(65),
        piano(66),
        piano(67),
        piano(70),
        piano(72),
        // a lick of a muted horn
        Sound::new(0.9).run(0.0, 0.11, &[72, 75, 77, 78, 79, 82], 0.16, 0.26, Square).sweep(0.66, 0.22, freq(84), freq(83), 0.25, Square),
        // the band joins in
        Sound::new(1.2).run(0.0, 0.09, &[48, 55, 60, 63, 67, 70, 74, 79], 0.5, 0.2, Triangle).burst(0.7, 0.45, 0.3, 0.1),
        // a hand on the record
        Sound::new(0.45)
            .sweep(0.0, 0.14, 180.0, 900.0, 0.3, Triangle)
            .sweep(0.15, 0.12, 900.0, 150.0, 0.3, Triangle)
            .sweep(0.28, 0.16, 150.0, 640.0, 0.28, Triangle)
            .burst(0.0, 0.4, 0.2, 0.35),
        // five stones that ring
        chime(62),
        chime(65),
        chime(67),
        chime(69),
        chime(72),
        // the roar of a waking dragon
        Sound::new(1.1).sweep(0.0, 0.75, 70.0, 190.0, 0.3, Square).sweep(0.5, 0.55, 190.0, 55.0, 0.3, Square).burst(0.0, 1.05, 0.3, 0.08),
        // a blow
        Sound::new(0.4).sweep(0.0, 0.3, 420.0, 90.0, 0.34, Square).burst(0.0, 0.18, 0.45, 0.2),
        // victory, and gold pouring
        Sound::new(1.5).run(0.0, 0.12, &[62, 66, 69, 74, 69, 74, 78, 81], 0.2, 0.28, Triangle).run(
            0.95,
            0.045,
            &[86, 90, 93, 98, 93, 90, 98, 102, 98, 105],
            0.06,
            0.16,
            Sine,
        ),
        // fire
        Sound::new(0.95).burst(0.0, 0.9, 0.34, 0.12).burst(0.1, 0.6, 0.18, 0.5).sweep(0.0, 0.8, 120.0, 80.0, 0.14, Triangle),
        // drops falling in the well
        Sound::new(0.8).sweep(0.0, 0.07, 500.0, 1300.0, 0.3, Sine).sweep(0.18, 0.07, 620.0, 1700.0, 0.26, Sine).sweep(0.4, 0.09, 420.0, 1100.0, 0.2, Sine),
        // the two loudspeakers: a chord of a loud guitar on each
        Sound::new(0.35).sweep(0.0, 0.33, freq(40), freq(40), 0.22, Square).sweep(0.0, 0.33, freq(47), freq(47), 0.16, Square).sweep(
            0.0,
            0.33,
            freq(52),
            freq(52),
            0.12,
            Square,
        ),
        Sound::new(0.35).sweep(0.0, 0.33, freq(43), freq(43), 0.22, Square).sweep(0.0, 0.33, freq(50), freq(50), 0.16, Square).sweep(
            0.0,
            0.33,
            freq(55),
            freq(55),
            0.12,
            Square,
        ),
        // the thump: soft, it comes often
        Sound::new(0.18).sweep(0.0, 0.16, 95.0, 42.0, 0.22, Sine),
        // the spot: a flash of brass
        Sound::new(0.45).run(0.0, 0.05, &[76, 80, 83, 88], 0.2, 0.24, Square).burst(0.0, 0.1, 0.2, 0.6),
        // the crowd roars and a chord rings
        Sound::new(1.6).burst(0.0, 1.55, 0.3, 0.22).burst(0.2, 1.2, 0.16, 0.55).run(0.0, 0.12, &[52, 59, 64, 68, 71, 76], 0.7, 0.14, Square),
        // a door, and two voices
        Sound::new(0.5).burst(0.0, 0.07, 0.4, 0.15).sweep(0.12, 0.14, 330.0, 440.0, 0.24, Triangle).sweep(0.28, 0.2, 440.0, 392.0, 0.24, Triangle),
    ]
    .map(Sound::pcm)
    .into()
}

static ALL: OnceLock<Vec<Vec<i16>>> = OnceLock::new();

pub fn pcm(cue: Cue) -> &'static [i16] {
    &ALL.get_or_init(all)[index(cue)]
}

/// The piece of a cue if the effects are built already.
pub fn ready(cue: Cue) -> Option<&'static [i16]> {
    ALL.get().map(|all| &all[index(cue)][..])
}

/// Builds the effects aside.
pub fn prewarm() {
    if ALL.get().is_none() {
        std::thread::spawn(|| pcm(Cue::Flipper));
    }
}

/// Every cue once, with a short silence between: to listen to them without playing.
pub fn reel() -> Vec<i16> {
    let cues = [
        Cue::Flipper,
        Cue::Knock,
        Cue::Bumper(0),
        Cue::Bumper(1),
        Cue::Bumper(2),
        Cue::Sling(0),
        Cue::Target,
        Cue::Lamp,
        Cue::Spin,
        Cue::Saucer,
        Cue::Eject,
        Cue::Lock,
        Cue::Multiball,
        Cue::MultiballOver,
        Cue::Jackpot,
        Cue::SuperJackpot,
        Cue::Multiplier,
        Cue::SkillShot,
        Cue::Combo(2),
        Cue::Combo(5),
        Cue::Kickback,
        Cue::Nudge,
        Cue::Warning,
        Cue::Tilt,
        Cue::Launch,
        Cue::Saved,
        Cue::Lost,
        Cue::Over,
        Cue::Ship,
        Cue::Shield,
        Cue::Core,
        Cue::Jump,
        Cue::Act,
        Cue::Brick,
        Cue::Warp,
        Cue::Prize,
        Cue::Level,
        Cue::Key(0),
        Cue::Key(2),
        Cue::Key(4),
        Cue::Key(6),
        Cue::Solo,
        Cue::Jam,
        Cue::Scratch,
        Cue::Stone(0),
        Cue::Stone(2),
        Cue::Stone(4),
        Cue::Wake,
        Cue::Wound,
        Cue::Slain,
        Cue::Breath,
        Cue::Well,
        Cue::Speaker(0),
        Cue::Speaker(1),
        Cue::Thump,
        Cue::Spot,
        Cue::Encore,
        Cue::Backstage,
    ];
    cues.iter().flat_map(|&c| pcm(c).iter().copied().chain(std::iter::repeat_n(0, RATE as usize / 3))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_has_a_sound_that_starts_and_ends_quietly() {
        let mut seen = 0;
        for cue in [Cue::Flipper, Cue::Bumper(9), Cue::Combo(1), Cue::Combo(99), Cue::Tilt, Cue::Over, Cue::Ship, Cue::Backstage] {
            let p = pcm(cue);
            assert!(p.iter().any(|s| s.unsigned_abs() > 2000), "{cue:?}");
            assert!(p[p.len() - 1].unsigned_abs() < 600, "{cue:?}");
            seen += 1;
        }
        assert_eq!(seen, 8);
        assert_eq!(all().len(), index(Cue::Backstage) + 1);
    }
}
