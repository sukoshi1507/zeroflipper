// SPDX-License-Identifier: MIT
//! The music of the games, written on the device by the engine of ZeroAIComposer: its network writes a melody over
//! chords, its band and its synthesiser play it. A thread aside, of low priority, composes the next pieces while the
//! game goes on with what it has; until the first one is ready, and when the player asks for it, ZeroFlipper's own
//! "Neon Drain" ([`crate::tune`]) is heard. The title always keeps "Neon Drain", whose bars its show follows.

use crate::tune;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use zeroaicomposer_core::music::{Form, Timbre, ALL_STYLE_NAMES};
use zeroaicomposer_core::settings::Settings;
use zeroaicomposer_core::{song, sound};

/// The choices of the G key: ZeroFlipper's own tune, then the styles of the engine.
pub const GENRES: usize = 1 + ALL_STYLE_NAMES.len();
pub const SYNTHWAVE: usize = 9;
/// What the multiball plays, and what it plays when the game already plays that.
const FRANTIC: [usize; 2] = [10, 6]; // Techno, Phonk

pub fn genre_name(genre: usize) -> &'static str {
    match genre {
        0 => "NEON DRAIN",
        g => ALL_STYLE_NAMES[(g - 1) % ALL_STYLE_NAMES.len()],
    }
}

/// A loop of sound and where it has got to: the mixer moves `at`, so that a tune taken up again goes on.
#[derive(Clone, Debug)]
pub struct Track {
    pub id: u32,
    pub pcm: Arc<Vec<i16>>,
    pub at: Arc<AtomicUsize>,
    pub bpm: u16,
}

impl Track {
    pub fn new(id: u32, pcm: Vec<i16>, bpm: u16) -> Track {
        Track { id, pcm: Arc::new(pcm), at: Arc::new(AtomicUsize::new(0)), bpm }
    }
}

/// Lays the echo that rings after a piece over its beginning, so that it loops without a hole.
fn looped(mut pcm: Vec<i16>, tail: usize) -> Vec<i16> {
    let body = pcm.len().saturating_sub(tail);
    if body > tail {
        for i in 0..tail {
            pcm[i] = pcm[i].saturating_add(pcm[body + i]);
        }
        pcm.truncate(body);
    }
    pcm
}

/// A whole piece of the engine in `genre` (not 0): the sound of one loop, and its tempo. The same seed, the same piece.
pub fn compose(genre: usize, seed: u64) -> (Vec<i16>, u16) {
    let settings = Settings { style: (genre.clamp(1, GENRES - 1) - 1) as u8, form: Form::Long, band: true, sound: Timbre::Fm, ..Settings::default() };
    let piece = song::compose(&settings, seed);
    let bpm = piece.bpm;
    (looped(sound::render(&piece, 4), sound::TAIL), bpm)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Own,
    Game,
    Multiball,
}

struct Order {
    slot: Slot,
    genre: usize,
    seed: u64,
    id: u32,
}

fn worker(orders: Receiver<Order>, done: Sender<(Slot, usize, Track)>) {
    // composing must not make the game stutter; the threads the engine starts inherit this
    // SAFETY: only lowers the priority of this thread.
    unsafe { libc::nice(10) };
    for o in orders {
        let (pcm, bpm) = if o.slot == Slot::Own { (tune::pcm().to_vec(), tune::BPM.round() as u16) } else { compose(o.genre, o.seed) };
        if done.send((o.slot, o.genre, Track::new(o.id, pcm, bpm))).is_err() {
            return;
        }
    }
}

pub struct Jukebox {
    orders: Sender<Order>,
    done: Receiver<(Slot, usize, Track)>,
    pub genre: usize,
    own: Option<Track>,
    /// The piece of the games and that of the multiball, each with its genre.
    game: Option<(usize, Track)>,
    multiball: Option<(usize, Track)>,
    next_id: u32,
    seed: u64,
}

fn frantic(genre: usize) -> usize {
    FRANTIC[usize::from(genre == FRANTIC[0])]
}

impl Jukebox {
    pub fn new(genre: usize, seed: u64) -> Jukebox {
        let (orders, inbox) = channel();
        let (outbox, done) = channel();
        std::thread::spawn(move || worker(inbox, outbox));
        let mut j = Jukebox { orders, done, genre: genre % GENRES, own: None, game: None, multiball: None, next_id: 0, seed };
        j.ask(Slot::Own, 0);
        j.refresh();
        j
    }

    fn ask(&mut self, slot: Slot, genre: usize) {
        self.seed = self.seed.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        let _ = self.orders.send(Order { slot, genre, seed: self.seed ^ self.seed >> 29, id: self.next_id });
        self.next_id += 1;
    }

    /// Asks for other pieces; the old ones play until the new ones are ready.
    pub fn refresh(&mut self) {
        if self.genre > 0 {
            self.ask(Slot::Game, self.genre);
            self.ask(Slot::Multiball, frantic(self.genre));
        }
    }

    pub fn set_genre(&mut self, genre: usize) {
        if genre % GENRES != self.genre {
            self.genre = genre % GENRES;
            (self.game, self.multiball) = (None, None);
            self.refresh();
        }
    }

    /// Takes in what has been composed; returns the tempo of a new piece for the games.
    pub fn poll(&mut self) -> Option<u16> {
        let mut news = None;
        while let Ok((slot, genre, track)) = self.done.try_recv() {
            match slot {
                Slot::Own => self.own = Some(track),
                // a piece of a genre the player has since left is dropped
                Slot::Game if genre == self.genre => {
                    news = Some(track.bpm);
                    self.game = Some((genre, track));
                }
                Slot::Multiball if self.genre > 0 && genre == frantic(self.genre) => self.multiball = Some((genre, track)),
                _ => {}
            }
        }
        news
    }

    /// What should be heard now.
    pub fn track(&self, title: bool, multiball: bool) -> Option<&Track> {
        if title || self.genre == 0 {
            return self.own.as_ref();
        }
        let wanted = if multiball { self.multiball.as_ref().or(self.game.as_ref()) } else { self.game.as_ref() };
        wanted.map(|w| &w.1).or(self.own.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn the_engine_writes_a_loop_of_sound_the_same_for_the_same_seed() {
        let (a, bpm) = compose(SYNTHWAVE, 7);
        assert_eq!(genre_name(SYNTHWAVE), "Synthwave");
        assert_eq!((genre_name(FRANTIC[0]), genre_name(FRANTIC[1])), ("Techno", "Phonk"));
        assert!((60..=200).contains(&bpm));
        assert!(a.len() > 30 * sound::RATE as usize && a.iter().any(|s| s.unsigned_abs() > 8000));
        assert!(a == compose(SYNTHWAVE, 7).0 && a != compose(SYNTHWAVE, 8).0);
        assert_eq!(sound::RATE, zerostack_cardputer3d::synth::RATE);
    }

    #[test]
    fn the_echo_after_a_piece_is_laid_over_its_start() {
        assert_eq!(looped(vec![10, 10, 10, 10, 10, 10, 3, 4], 2), [13, 14, 10, 10, 10, 10]);
    }

    #[test]
    fn the_own_tune_serves_until_a_piece_is_ready_and_the_title_keeps_it() {
        let mut j = Jukebox::new(SYNTHWAVE, 1);
        let start = Instant::now();
        let mut news = None;
        while news.is_none() || j.multiball.is_none() {
            news = j.poll().or(news);
            assert!(start.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(20));
        }
        let ids = |title, multi| j.track(title, multi).unwrap().id;
        assert_eq!(ids(true, false), 0);
        assert!(ids(false, false) != 0 && ids(false, true) != ids(false, false));
        j.set_genre(0);
        assert_eq!(j.track(false, true).unwrap().id, 0);
    }
}
