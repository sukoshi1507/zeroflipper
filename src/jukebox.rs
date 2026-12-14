// SPDX-License-Identifier: MIT
//! The music of the games, written on the device by the engine of ZeroAIComposer: its network writes a melody over
//! chords, its band and its synthesiser play it. A thread aside, of low priority, composes the next pieces while the
//! game goes on with what it has; until the first one is ready, and when the player asks for it, ZeroFlipper's own
//! "Neon Drain" ([`crate::tune`]) is heard. The title always keeps "Neon Drain", whose bars its show follows.

use crate::table::{TableId, TABLES};
use crate::tune;
use std::borrow::Cow;
use std::collections::VecDeque;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use zeroaicomposer_core::music::{Form, Timbre, ALL_STYLE_NAMES};
use zeroaicomposer_core::settings::Settings;
use zeroaicomposer_core::{song, sound};

/// The choices of the G key: ZeroFlipper's own tune, then the styles of the engine.
pub const GENRES: usize = 1 + ALL_STYLE_NAMES.len();
pub const SYNTHWAVE: usize = 9;
/// What the games of each table play at first.
pub const FIRST_GENRE: [usize; TABLES.len()] = [SYNTHWAVE, 3, 1, 8, CELTIC, ROCK]; // 3: Classical, 1: Chiptune, 8: Jazz
/// What the multiball plays, and what it plays when the game already plays that.
const FRANTIC: [usize; 2] = [10, 6]; // Techno, Phonk
/// The quiet styles, whose multiball plays funk instead.
const QUIET: [usize; 5] = [2, 8, 11, 12, 14]; // Blues, Jazz, Reggae, Bossa, Lo-fi
const FUNK: usize = 13;
/// Folk turns to Celtic during a multiball, and Celtic to Rock.
const FOLK: usize = 4;
const ROCK: usize = 15;
const CELTIC: usize = 16;

/// The name of a tune or of a style of the engine; names are not translated.
pub fn genre_name(table: TableId, genre: usize) -> &'static str {
    match genre {
        0 => ["NEON DRAIN", "OPENING NIGHT", "INSERT COIN", "LAST CALL", "THE OLD STONES", "SOUNDCHECK"][table.index()],
        g => ALL_STYLE_NAMES[(g - 1) % ALL_STYLE_NAMES.len()],
    }
}

/// A loop of sound and where it has got to: the mixer moves `at`, so that a tune taken up again goes on.
#[derive(Clone, Debug)]
pub struct Track {
    pub id: u32,
    /// Borrowed for ZeroFlipper's own tunes, which are kept once for the whole run; owned for a composed piece.
    pub pcm: Arc<Cow<'static, [i16]>>,
    pub at: Arc<AtomicUsize>,
    pub bpm: u16,
}

impl Track {
    pub fn new(id: u32, pcm: impl Into<Cow<'static, [i16]>>, bpm: u16) -> Track {
        Track { id, pcm: Arc::new(pcm.into()), at: Arc::new(AtomicUsize::new(0)), bpm }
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
    Own(TableId),
    Game,
    Multiball,
}

struct Order {
    slot: Slot,
    genre: usize,
    seed: u64,
    id: u32,
}

/// The engine that writes a piece; [`compose`], or another in the tests.
type Engine = fn(usize, u64) -> (Vec<i16>, u16);

/// Puts an order in the queue in place of an older one for the same slot: quick presses of G or T would otherwise have
/// every piece composed, to keep only the last.
fn queue(waiting: &mut VecDeque<Order>, order: Order) {
    waiting.retain(|w| w.slot != order.slot);
    waiting.push_back(order);
}

fn worker(orders: Receiver<Order>, done: Sender<(Slot, usize, Track)>, engine: Engine) {
    // composing must not make the game stutter; the threads the engine starts inherit this
    // SAFETY: only lowers the priority of this thread.
    unsafe { libc::nice(10) };
    let mut waiting = VecDeque::new();
    loop {
        if waiting.is_empty() {
            let Ok(order) = orders.recv() else { return };
            queue(&mut waiting, order);
        }
        orders.try_iter().for_each(|order| queue(&mut waiting, order));
        let Some(o) = waiting.pop_front() else { continue };
        let track = match o.slot {
            Slot::Own(TableId::Neon) => Track::new(o.id, tune::pcm(), tune::BPM.round() as u16),
            Slot::Own(TableId::Odyssey) => Track::new(o.id, tune::overture(), tune::MARCH_BPM),
            Slot::Own(TableId::Arcade) => Track::new(o.id, tune::coin(), tune::COIN_BPM),
            Slot::Own(TableId::Club) => Track::new(o.id, tune::last_call(), tune::SWING_BPM),
            Slot::Own(TableId::Legends) => Track::new(o.id, tune::old_stones(), tune::JIG_BPM),
            Slot::Own(TableId::Stage) => Track::new(o.id, tune::soundcheck(), tune::ROCK_BPM),
            // the engine is other people's code on a seed from the clock: if it fails, the game keeps what it has
            _ => match std::panic::catch_unwind(|| engine(o.genre, o.seed)) {
                Ok((pcm, bpm)) => Track::new(o.id, pcm, bpm),
                Err(_) => {
                    eprintln!("zeroflipper: no piece for genre {} and seed {}", o.genre, o.seed);
                    continue;
                }
            },
        };
        if done.send((o.slot, o.genre, track)).is_err() {
            return;
        }
    }
}

pub struct Jukebox {
    orders: Sender<Order>,
    done: Receiver<(Slot, usize, Track)>,
    pub genre: usize,
    pub table: TableId,
    /// The tune of each table.
    own: [Option<Track>; TABLES.len()],
    /// The piece of the games and that of the multiball, each with its genre.
    game: Option<(usize, Track)>,
    multiball: Option<(usize, Track)>,
    next_id: u32,
    seed: u64,
}

fn frantic(genre: usize) -> usize {
    if genre == FOLK {
        CELTIC
    } else if genre == CELTIC {
        ROCK
    } else if QUIET.contains(&genre) {
        FUNK
    } else {
        FRANTIC[usize::from(genre == FRANTIC[0])]
    }
}

impl Jukebox {
    pub fn new(table: TableId, genre: usize, seed: u64) -> Jukebox {
        let (orders, inbox) = channel();
        let (outbox, done) = channel();
        std::thread::spawn(move || worker(inbox, outbox, compose));
        let mut j = Jukebox { orders, done, genre: genre % GENRES, table, own: Default::default(), game: None, multiball: None, next_id: 0, seed };
        for t in TABLES {
            j.ask(Slot::Own(t), 0);
        }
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

    /// The table and the genre of its games. After another genre the pieces in hand play on until those of the new one
    /// are ready; another table, or its own tune, lets them go.
    pub fn set(&mut self, table: TableId, genre: usize) {
        let genre = genre % GENRES;
        if table != self.table || genre != self.genre {
            if table != self.table || genre == 0 {
                (self.game, self.multiball) = (None, None);
            }
            (self.table, self.genre) = (table, genre);
            self.refresh();
        }
    }

    /// Takes in what has been composed; returns the tempo of a new piece for the games.
    pub fn poll(&mut self) -> Option<u16> {
        let mut news = None;
        while let Ok((slot, genre, track)) = self.done.try_recv() {
            match slot {
                Slot::Own(t) => self.own[t.index()] = Some(track),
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

    /// What should be heard now: the tune of a table when `show` names it (on its title), else the music of the game.
    pub fn track(&self, show: Option<TableId>, multiball: bool) -> Option<&Track> {
        let own = |t: TableId| self.own[t.index()].as_ref();
        if let Some(t) = show {
            return own(t);
        }
        if self.genre == 0 {
            return own(self.table);
        }
        let wanted = if multiball { self.multiball.as_ref().or(self.game.as_ref()) } else { self.game.as_ref() };
        wanted.map(|w| &w.1).or_else(|| own(self.table))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn the_engine_writes_a_loop_of_sound_the_same_for_the_same_seed() {
        let (a, bpm) = compose(SYNTHWAVE, 7);
        let name = |g| genre_name(TableId::Neon, g);
        assert_eq!((name(SYNTHWAVE), genre_name(TableId::Odyssey, FIRST_GENRE[1])), ("Synthwave", "Classical"));
        assert_eq!((name(FRANTIC[0]), name(FRANTIC[1]), name(FUNK)), ("Techno", "Phonk", "Funk"));
        assert_eq!((name(FOLK), name(ROCK), name(CELTIC)), ("Folk", "Rock", "Celtic"));
        assert_eq!((FIRST_GENRE[4], frantic(FOLK), frantic(CELTIC)), (CELTIC, CELTIC, ROCK));
        assert_eq!(QUIET.map(name), ["Blues", "Jazz", "Reggae", "Bossa", "Lo-fi"]);
        assert_eq!((name(FIRST_GENRE[3]), frantic(FIRST_GENRE[3])), ("Jazz", FUNK));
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
        let mut j = Jukebox::new(TableId::Neon, SYNTHWAVE, 1);
        let start = Instant::now();
        let mut news = None;
        while news.is_none() || j.multiball.is_none() {
            news = j.poll().or(news);
            assert!(start.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(20));
        }
        let id = |show, multi| j.track(show, multi).unwrap().id;
        assert_eq!((id(Some(TableId::Neon), false), id(Some(TableId::Odyssey), false)), (0, 1));
        assert!(id(None, false) > 5 && id(None, true) != id(None, false));
        j.set(TableId::Odyssey, 0);
        assert_eq!(j.track(None, true).unwrap().id, 1);
    }

    #[test]
    fn another_genre_keeps_the_piece_in_hand_and_another_table_drops_it() {
        let mut j = Jukebox::new(TableId::Neon, SYNTHWAVE, 1);
        j.game = Some((SYNTHWAVE, Track::new(99, vec![0; 8], 100)));
        j.set(TableId::Neon, SYNTHWAVE + 1);
        assert_eq!(j.track(None, false).unwrap().id, 99);
        j.set(TableId::Odyssey, SYNTHWAVE + 1);
        assert!(j.game.is_none());
    }

    #[test]
    fn only_the_last_order_of_a_slot_waits() {
        let order = |slot, id| Order { slot, genre: 1, seed: 0, id };
        let mut waiting = VecDeque::new();
        for (slot, id) in [(Slot::Game, 0), (Slot::Multiball, 1), (Slot::Game, 2), (Slot::Multiball, 3)] {
            queue(&mut waiting, order(slot, id));
        }
        assert_eq!(waiting.iter().map(|o| o.id).collect::<Vec<_>>(), [2, 3]);
    }

    #[test]
    fn a_panic_of_the_engine_does_not_end_the_composer() {
        fn broken(_: usize, _: u64) -> (Vec<i16>, u16) {
            panic!("broken on purpose")
        }
        let (orders, inbox) = channel();
        let (outbox, done) = channel();
        let thread = std::thread::spawn(move || worker(inbox, outbox, broken));
        orders.send(Order { slot: Slot::Game, genre: 1, seed: 1, id: 0 }).unwrap();
        orders.send(Order { slot: Slot::Own(TableId::Neon), genre: 0, seed: 2, id: 1 }).unwrap();
        assert_eq!(done.recv_timeout(Duration::from_secs(30)).unwrap().2.id, 1);
        drop(orders);
        thread.join().unwrap();
    }
}
