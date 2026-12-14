// SPDX-License-Identifier: MIT
//! What is made without playing: the screenshots, by an automatic player, the sound files, and the readings of the
//! accelerometer.

use crate::cli::Shot;
use crate::game::{self, Controls, Game};
use crate::gfx::{self, Frame, H, W};
use crate::imu::{self, Sense, Sensor};
use crate::jukebox::{self, FIRST_GENRE};
use crate::{chooser, gh0st, physics, render, table, title, Lang};
use std::path::Path;
use std::time::{Duration, Instant};
use zerostack_cardputer3d::synth::RATE;

/// The scenes `--png` knows.
pub const SCENES: [&str; 32] = [
    "title",
    "choose",
    "play",
    "pause",
    "over",
    "hit",
    "lock",
    "multiball",
    "jackpot",
    "kickback",
    "orbit",
    "tilt",
    "ship",
    "shield",
    "jump",
    "act",
    "finale",
    "brick",
    "warp",
    "slot",
    "level",
    "record",
    "bar",
    "jam",
    "stone",
    "wake",
    "dragon",
    "fire",
    "slain",
    "speaker",
    "spot",
    "encore",
];

pub fn wav(pcm: &[i16]) -> Vec<u8> {
    let data = pcm.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0001_0001, RATE, RATE * 2, 0x0010_0002] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend(pcm.iter().flat_map(|s| s.to_le_bytes()));
    out
}

pub fn png(frame: &Frame, path: &Path) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), W as u32, H as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = frame.pixels().iter().flat_map(|&v| gfx::unpack(v).to_be_bytes()[1..].to_vec()).collect();
    encoder.write_header().and_then(|mut w| w.write_image_data(&data)).map_err(|e| e.to_string())
}

/// A simple player for the captures: it launches, and flips when a ball comes down on a flipper.
pub fn autopilot(g: &Game, n: u32) -> Controls {
    let coming =
        |x0: f32, x1: f32, y0: f32, y1: f32| g.world.balls.iter().any(|b| b.vel.y > 0.0 && b.pos.x > x0 && b.pos.x < x1 && b.pos.y > y0 && b.pos.y < y1);
    // the two at the bottom: from just behind the pivot to the middle of the table
    let (left, right) = (g.world.flippers[0].pivot, g.world.flippers[1].pivot);
    // one higher up: along its length, from a little above to a little below
    let upper = |side: f32| {
        g.world.flippers.iter().skip(2).filter(|f| f.side == side).any(|f| {
            let (near, far) = (f.pivot.x - side, f.pivot.x + side * (f.len + 1.0));
            coming(near.min(far), near.max(far), f.pivot.y - 16.0, f.pivot.y + 24.0)
        })
    };
    Controls {
        left: coming(left.x - 5.0, table::MIDDLE + 4.0, left.y - 26.0, left.y + 27.0) || upper(1.0),
        right: coming(table::MIDDLE - 4.0, right.x + 5.0, right.y - 26.0, right.y + 27.0) || upper(-1.0),
        plunger: g.ready() && n % 90 < 50,
        plunger_pressed: g.ready() && n.is_multiple_of(90),
        nudge: false,
    }
}

/// One frame of the automatic player, with its effects.
pub fn watch(g: &mut Game, painter: &mut render::Painter, n: u32) -> Vec<game::Cue> {
    g.frame(autopilot(g, n));
    let signals = std::mem::take(&mut g.cues);
    signals.iter().for_each(|s| painter.react(s, g));
    signals.iter().map(|s| s.cue).collect()
}

pub fn capture(shot: &Shot, lang: Lang) -> Result<(), String> {
    let mut frame = Frame::new(W as i32, H as i32);
    let (seconds, scene, table) = (shot.at, shot.scene, shot.table);
    if scene == "title" {
        title::render(&mut frame, seconds, lang, 123_450, shot.sensor);
    } else if scene == "choose" {
        let mut painter = render::Painter::new(&table::Table::of(table));
        let music = jukebox::genre_name(table, FIRST_GENRE[table.index()]);
        chooser::render(&mut frame, seconds, lang, table, painter.miniature(), 123_450, music);
    } else {
        let mut g = Game::on(table);
        let mut painter = render::Painter::new(&g.world.table);
        let end = (seconds * physics::FPS as f32) as u32;
        let delay = shot.after;
        // the automatic player until `--at`; then, for the scenes of one event, a ball is sent at what makes it, and
        // the picture is taken `--after` frames later (`hit`: after the next bumper)
        for n in 0..end {
            watch(&mut g, &mut painter, n);
            painter.draw(&mut frame, &g, lang, 123_450, false);
        }
        let aim = |g: &mut Game, x: f32, y: f32, vx: f32, vy: f32| {
            g.world.balls = vec![physics::Ball::new(physics::vec2(x, y), physics::vec2(vx, vy))];
            g.camera.y = (y - 85.0).clamp(0.0, game::Camera::MAX);
        };
        match scene {
            "lock" => aim(&mut g, table::SAUCER.x, table::SAUCER.y - 11.0, 0.0, 90.0),
            "jackpot" => {
                g.world.targets_down = [false, true, true, true, true, true];
                aim(&mut g, 30.0, 338.0, -300.0, 0.0);
            }
            "kickback" => aim(&mut g, table::OUTLANE_X, 540.0, 0.0, 150.0),
            "orbit" => aim(&mut g, 24.0, 345.0, 0.0, -420.0),
            "multiball" => g.start_multiball(),
            "ship" => {
                let ((x, y), _) = table::ship(1, g.world.secs);
                aim(&mut g, x, y + 20.0, 0.0, -420.0);
            }
            "shield" => {
                g.film.act = 3;
                g.world.ships_down = [true; 3];
                aim(&mut g, 151.0, 244.0, 0.0, -500.0);
            }
            "jump" => aim(&mut g, 278.0, 330.0, 0.0, -380.0),
            "brick" => aim(&mut g, 120.0, 232.0, 0.0, -430.0),
            "warp" => aim(&mut g, 62.0, 372.0, 0.0, -330.0),
            "slot" => aim(&mut g, table::MIDDLE, 274.0, 0.0, 120.0),
            "level" => {
                g.world.bricks = [0; table::BRICKS];
                g.world.bricks[17] = 1;
                let (x, y) = table::brick(17);
                aim(&mut g, x + 9.0, y + 24.0, 0.0, -430.0);
            }
            "record" => aim(&mut g, 120.0, 200.0, 20.0, 40.0),
            "bar" => {
                let s = g.world.table.saucer;
                aim(&mut g, s.x, s.y - 11.0, 0.0, 90.0);
            }
            "jam" => {
                g.keys_lit = [true; table::KEYS];
                let s = g.world.table.saucer;
                aim(&mut g, s.x, s.y - 11.0, 0.0, 90.0);
            }
            "stone" => aim(&mut g, table::MIDDLE, 300.0, 0.0, -260.0),
            "wake" => {
                g.stones_lit = [true; game::STONES_ALL];
                g.stones_lit[2] = false;
                aim(&mut g, table::MIDDLE, 300.0, 0.0, -260.0);
            }
            "dragon" => {
                g.world.awake = Some(0.0);
                aim(&mut g, table::MIDDLE, 178.0, 0.0, 220.0);
            }
            "fire" => {
                g.world.awake = Some(2.45);
                aim(&mut g, 66.0, 232.0, 0.0, -40.0);
            }
            "slain" => {
                g.world.awake = Some(0.0);
                g.wounds = 2;
                aim(&mut g, table::MIDDLE, 178.0, 0.0, 220.0);
            }
            "speaker" => aim(&mut g, 96.0, 284.0, 0.0, -300.0),
            "spot" => {
                let (x, y) = table::spot(0.5);
                aim(&mut g, x, y + 28.0, 0.0, -220.0);
            }
            "encore" => {
                g.hype = game::HYPE_FULL - 2;
                aim(&mut g, 96.0, 284.0, 0.0, -300.0);
            }
            "act" => {
                g.world.ships_down = [true, false, true];
                let ((x, y), _) = table::ship(1, g.world.secs);
                aim(&mut g, x, y + 20.0, 0.0, -420.0);
            }
            "finale" => {
                g.film.act = 3;
                g.world.shields_down = [true; 3];
                aim(&mut g, 151.0, 240.0, 0.0, -500.0);
            }
            "tilt" => {
                aim(&mut g, 150.0, 300.0, 0.0, 0.0);
                for _ in 0..3 {
                    g.frame(game::Controls { nudge: true, ..Default::default() });
                }
            }
            _ => {}
        }
        if scene == "multiball" || scene == "tilt" {
            let signals = std::mem::take(&mut g.cues);
            signals.iter().for_each(|s| painter.react(s, &g));
        }
        let mut since = None;
        let mut n = end;
        while !["play", "pause", "over"].contains(&scene) && since.unwrap_or(0) < delay && n < end + 7200 {
            let cues = watch(&mut g, &mut painter, n);
            painter.draw(&mut frame, &g, lang, 123_450, false);
            let wanted = match scene {
                "hit" => cues.iter().any(|c| matches!(c, game::Cue::Bumper(_))),
                "lock" => cues.contains(&game::Cue::Saucer),
                "jackpot" => cues.contains(&game::Cue::Jackpot),
                "kickback" => cues.contains(&game::Cue::Kickback),
                "ship" => cues.contains(&game::Cue::Ship),
                "shield" => cues.contains(&game::Cue::Shield),
                "jump" => cues.contains(&game::Cue::Jump),
                "act" => cues.contains(&game::Cue::Act),
                "speaker" => cues.contains(&game::Cue::Speaker(0)),
                "spot" => cues.contains(&game::Cue::Spot),
                "encore" => cues.contains(&game::Cue::Encore),
                "stone" => cues.contains(&game::Cue::Stone(2)),
                "wake" => cues.contains(&game::Cue::Wake),
                "dragon" => cues.contains(&game::Cue::Wound),
                "fire" => cues.contains(&game::Cue::Breath),
                "slain" => cues.contains(&game::Cue::Slain),
                "bar" => cues.contains(&game::Cue::Scratch),
                "jam" => cues.contains(&game::Cue::Jam),
                "brick" => cues.contains(&game::Cue::Brick),
                "warp" => cues.contains(&game::Cue::Warp),
                "slot" => cues.contains(&game::Cue::Prize),
                "level" => cues.contains(&game::Cue::Level),
                "finale" => cues.contains(&game::Cue::Multiball),
                _ => true,
            };
            since = since.map(|k: u32| k + 1).or(wanted.then_some(0));
            n += 1;
        }
        g.over |= scene == "over";
        let paused = scene == "pause";
        if scene == "over" {
            for _ in 0..delay {
                g.frames += 1;
                painter.draw(&mut frame, &g, lang, 123_450, false);
            }
        }
        painter.draw(&mut frame, &g, lang, 123_450, paused);
    }
    png(&frame, &shot.out)
}

/// Prints the readings of the accelerometer for some seconds and marks the knocks: to find the thresholds and axes.
pub fn imu_log(seconds: f32) -> Result<(), String> {
    let sensor = Sensor::find(Path::new(imu::DEVICES)).ok_or("no accelerometer on this device")?;
    let mut detector = imu::Detector::new(Sense::Medium.threshold().unwrap_or(6.0));
    let start = Instant::now();
    println!("ms,x,y,z,knock_x,knock_y,knock_z");
    while start.elapsed().as_secs_f32() < seconds && !gh0st::quit_requested() {
        let a = sensor.read().ok_or("the accelerometer stopped answering")?;
        let knock = detector.feed(a, Instant::now()).map_or_else(|| ",,".to_owned(), |j| format!("{:.2},{:.2},{:.2}", j[0], j[1], j[2]));
        println!("{},{:.2},{:.2},{:.2},{knock}", start.elapsed().as_millis(), a[0], a[1], a[2]);
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::TABLES;

    #[test]
    fn a_wav_says_how_long_it_is() {
        let out = wav(&[1, -1, 0x1234]);
        let word = |at: usize| u32::from_le_bytes(out[at..at + 4].try_into().unwrap());
        assert_eq!((out.len(), &out[..4], &out[8..16], &out[36..40]), (50, &b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        // chunk size, format size, PCM mono, rate, bytes a second, 2 bytes of 16 bits a sample, data size
        assert_eq!([4, 16, 20, 24, 28, 32, 40].map(word), [42, 16, 0x0001_0001, RATE, RATE * 2, 0x0010_0002, 6]);
        assert_eq!(&out[44..], [1, 0, 0xff, 0xff, 0x34, 0x12]);
    }

    #[test]
    fn the_automatic_player_scores_on_every_table() {
        for id in TABLES {
            let mut g = Game::on(id);
            for n in 0..60 * physics::FPS {
                g.frame(autopilot(&g, n));
                g.cues.clear();
            }
            assert!(g.score > 1000, "{id:?} {}", g.score);
        }
    }
}
