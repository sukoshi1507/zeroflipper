// SPDX-License-Identifier: MIT
//! The tunes and the effects, mixed as they go and fed to `pw-cat` (else `aplay`). The family's player loops one piece
//! and so cannot add effects; this one writes small blocks, only a few hundredths of a second ahead of the ear, so that a
//! bumper is heard when it is struck. Dropping the [`Mixer`] kills the player: nothing is left behind.

use crate::game::Cue;
use crate::jukebox::Track;
use crate::sfx;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use zerostack_cardputer3d::synth::RATE;

const BLOCK: usize = 256;
/// Samples written ahead of the clock: 60 ms.
const LEAD: u64 = RATE as u64 * 60 / 1000;
/// Effects heard at once; beyond, the oldest stops.
const VOICES: usize = 6;

/// Samples over which one tune gives way to another.
const FADE: u32 = RATE / 5;

/// A tune being played: its loop and how loud it has come, 0 to [`FADE`].
struct Reel {
    track: Track,
    level: u32,
}

impl Reel {
    fn next(&mut self) -> i32 {
        let at = self.track.at.load(Ordering::Relaxed) % self.track.pcm.len().max(1);
        self.track.at.store(at + 1, Ordering::Relaxed);
        i32::from(self.track.pcm.get(at).copied().unwrap_or(0))
    }
}

#[derive(Default)]
struct Desk {
    music: Option<Reel>,
    /// The tune that is leaving.
    leaving: Option<Reel>,
    voices: Vec<(&'static [i16], usize)>,
}

impl Desk {
    fn play(&mut self, piece: &'static [i16]) {
        // the same effect again starts over rather than piling up
        self.voices.retain(|v| v.0.as_ptr() != piece.as_ptr());
        if self.voices.len() >= VOICES {
            self.voices.remove(0);
        }
        self.voices.push((piece, 0));
    }

    fn turn_to(&mut self, track: Option<Track>) {
        self.leaving = self.music.take().or(self.leaving.take());
        self.music = track.map(|track| Reel { track, level: 0 });
    }

    fn mix(&mut self, out: &mut [i16]) {
        for o in out {
            let mut tunes = 0i32;
            if let Some(m) = &mut self.music {
                m.level = (m.level + 1).min(FADE);
                tunes += m.next() * m.level as i32 / FADE as i32;
            }
            if let Some(l) = &mut self.leaving {
                l.level = l.level.saturating_sub(1);
                tunes += l.next() * l.level as i32 / FADE as i32;
                if l.level == 0 {
                    self.leaving = None;
                }
            }
            // the tune steps back while something is shouting
            let mut sum = tunes * if self.voices.is_empty() { 8 } else { 6 } / 10;
            for v in &mut self.voices {
                sum += v.0.get(v.1).map_or(0, |s| i32::from(*s) * 7 / 10);
                v.1 += 1;
            }
            self.voices.retain(|v| v.1 < v.0.len());
            *o = sum.clamp(-32_767, 32_767) as i16;
        }
    }
}

fn spawn() -> Option<Child> {
    let rate = RATE.to_string();
    let players: [(&str, &[&str]); 2] = [
        ("pw-cat", &["--playback", "--raw", "--rate", &rate, "--channels", "1", "--format", "s16", "--latency", "40ms", "-"]),
        ("aplay", &["-q", "-t", "raw", "-f", "S16_LE", "-r", &rate, "-c", "1", "--buffer-time=80000", "-D", "default"]),
    ];
    players.iter().find_map(|(cmd, args)| Command::new(cmd).args(*args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok())
}

enum Order {
    Effect(Cue),
    Tune(Option<Track>),
}

fn feed(mut pipe: impl Write, orders: Receiver<Order>) {
    let mut desk = Desk::default();
    let mut block = [0i16; BLOCK];
    let mut bytes = [0u8; BLOCK * 2];
    let (start, mut written) = (Instant::now(), 0u64);
    loop {
        loop {
            match orders.try_recv() {
                // never waits for the effects to be built: the music would stop meanwhile
                Ok(Order::Effect(cue)) => sfx::ready(cue).into_iter().for_each(|piece| desk.play(piece)),
                Ok(Order::Tune(track)) => desk.turn_to(track),
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return,
            }
        }
        let due = (start.elapsed().as_secs_f64() * f64::from(RATE)) as u64 + LEAD;
        if written >= due {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        // after a stall, do not hurry to catch up: that would only add delay
        written = written.max(due.saturating_sub(LEAD * 2));
        desk.mix(&mut block);
        for (b, s) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(block) {
            *b = s.to_le_bytes();
        }
        if pipe.write_all(&bytes).is_err() {
            return;
        }
        written += BLOCK as u64;
    }
}

pub struct Mixer {
    child: Child,
    orders: Sender<Order>,
    tune: Option<u32>,
    /// The player takes nothing more: it has gone.
    dead: Arc<AtomicBool>,
}

/// Raises the flag when the feeder ends, however it ends.
struct Flag(Arc<AtomicBool>);

impl Drop for Flag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

impl Mixer {
    /// Starts the player, without a tune yet. None without a player program.
    pub fn start() -> Option<Mixer> {
        let mut child = spawn()?;
        let pipe = child.stdin.take()?;
        // a short pipe, or seconds of sound would wait in it
        // SAFETY: a plain fcntl on a descriptor we own.
        unsafe { libc::fcntl(pipe.as_raw_fd(), libc::F_SETPIPE_SZ, 4096) };
        let (orders, inbox) = channel();
        sfx::prewarm();
        let dead = Arc::new(AtomicBool::new(false));
        let flag = Flag(dead.clone());
        std::thread::spawn(move || {
            let _flag = flag;
            feed(pipe, inbox);
        });
        Some(Mixer { child, orders, tune: None, dead })
    }

    pub fn alive(&self) -> bool {
        !self.dead.load(Ordering::Relaxed)
    }

    /// The id of the tune playing.
    pub fn tune(&self) -> Option<u32> {
        self.tune
    }

    /// Passes to `track`, or to no music; the same one again changes nothing.
    pub fn turn_to(&mut self, track: Option<&Track>) {
        if track.map(|t| t.id) != self.tune {
            self.tune = track.map(|t| t.id);
            let _ = self.orders.send(Order::Tune(track.cloned()));
        }
    }

    pub fn play(&self, cue: Cue) {
        let _ = self.orders.send(Order::Effect(cue));
    }
}

impl Drop for Mixer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A player that lasted this long was a good one: the next failure is a new story.
const SETTLED: Duration = Duration::from_secs(10);

/// The wait before another try after `failures` in a row: 1 s, doubling up to half a minute.
fn backoff(failures: u32) -> Duration {
    Duration::from_secs((1u64 << failures.min(6).saturating_sub(1)).min(30))
}

/// The mixer as the game holds it: started when there is something to hear, started again, less and less often, when
/// its player fails or cannot be started (PipeWire may still be coming up).
#[derive(Default)]
pub struct Output {
    mixer: Option<(Mixer, Instant)>,
    failures: u32,
    retry: Option<Instant>,
    told: bool,
}

impl Output {
    /// The mixer, started if need be; `None` while there is no player.
    pub fn mixer(&mut self, now: Instant) -> Option<&mut Mixer> {
        if let Some((_, since)) = self.mixer.as_ref().filter(|(m, _)| !m.alive()) {
            if now.duration_since(*since) >= SETTLED {
                self.failures = 0;
            }
            self.mixer = None;
            self.failed(now);
        }
        if self.mixer.is_none() && self.retry.is_none_or(|at| now >= at) {
            match Mixer::start() {
                Some(m) => self.mixer = Some((m, now)),
                None => self.failed(now),
            }
        }
        self.mixer.as_mut().map(|m| &mut m.0)
    }

    fn failed(&mut self, now: Instant) {
        self.failures += 1;
        self.retry = Some(now + backoff(self.failures));
    }

    /// True once, when the player has failed several times: time to tell the player of the game.
    pub fn give_up_notice(&mut self) -> bool {
        let tell = !self.told && self.failures >= 3;
        self.told |= tell;
        tell
    }

    /// The effect, if a player is there.
    pub fn play(&self, cue: Cue) {
        if let Some((m, _)) = &self.mixer {
            m.play(cue);
        }
    }

    /// No sound wanted: the player is stopped.
    pub fn silence(&mut self) {
        self.mixer = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Takes what it is given until it has had enough.
    struct Sink(std::sync::Arc<std::sync::atomic::AtomicUsize>, usize);

    impl Write for Sink {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            let had = self.0.fetch_add(b.len(), std::sync::atomic::Ordering::Relaxed);
            if had > self.1 {
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn the_sound_is_written_at_the_pace_of_the_ear_only_a_little_ahead() {
        let taken = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (orders, inbox) = channel();
        let sink = Sink(taken.clone(), usize::MAX / 2);
        let feeder = std::thread::spawn(move || feed(sink, inbox));
        let start = Instant::now();
        std::thread::sleep(Duration::from_millis(400));
        let heard = taken.load(Ordering::Relaxed) as f64 / 2.0 / f64::from(RATE);
        let secs = start.elapsed().as_secs_f64();
        assert!(heard >= secs - 0.05 && heard <= secs + 0.1, "{heard} for {secs}");
        // dropping the orders ends the feeder
        drop(orders);
        feeder.join().unwrap();
    }

    #[test]
    fn a_player_that_goes_is_noticed_and_tried_again_less_and_less_often() {
        let (_orders, inbox) = channel::<Order>();
        let dead = Arc::new(AtomicBool::new(false));
        let flag = Flag(dead.clone());
        std::thread::spawn(move || {
            let _flag = flag;
            feed(Sink(Arc::default(), 0), inbox);
        })
        .join()
        .unwrap();
        assert!(dead.load(Ordering::Relaxed));
        assert_eq!([1, 2, 3, 6, 40].map(|n| backoff(n).as_secs()), [1, 2, 4, 30, 30]);
        let mut out = Output::default();
        let now = Instant::now();
        for _ in 0..3 {
            out.failed(now);
        }
        assert!(out.give_up_notice() && !out.give_up_notice());
    }

    #[test]
    fn effects_are_added_to_the_tune_and_end() {
        static CLICK: [i16; 3] = [1000, 1000, 1000];
        let mut desk = Desk::default();
        desk.turn_to(Some(Track::new(1, vec![100; 4], 100)));
        desk.music.as_mut().unwrap().level = FADE;
        desk.play(&CLICK);
        desk.play(&CLICK);
        assert_eq!(desk.voices.len(), 1);
        let mut out = [0i16; 6];
        desk.mix(&mut out);
        assert_eq!(out, [760, 760, 760, 80, 80, 80]);
        assert!(desk.voices.is_empty());
    }

    #[test]
    fn a_tune_gives_way_to_another_and_is_taken_up_where_it_was() {
        let (a, b) = (Track::new(1, vec![1000; 50_000], 100), Track::new(2, vec![-1000; 50_000], 100));
        let mut desk = Desk::default();
        desk.turn_to(Some(a.clone()));
        let mut out = vec![0i16; 2 * FADE as usize];
        desk.mix(&mut out);
        assert_eq!((out[0], out[out.len() - 1]), (0, 800));
        desk.turn_to(Some(b));
        desk.mix(&mut out);
        assert!(out[0] > 700 && out[out.len() - 1] == -800 && desk.leaving.is_none());
        let at = a.at.load(Ordering::Relaxed);
        assert_eq!(at, 3 * FADE as usize);
    }
}
