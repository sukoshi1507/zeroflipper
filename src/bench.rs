// SPDX-License-Identifier: MIT
//! `--bench`: what the parts cost on this machine.

use crate::capture::watch;
use crate::game::{self, Game};
use crate::gfx::{Frame, H, W};
use crate::jukebox::{self, SYNTHWAVE};
use crate::table::TableId;
use crate::{render, sfx, title, tune, Lang};
use std::time::{Duration, Instant};
use zerostack_cardputer3d::synth::RATE;

/// What the parts cost on this machine.
pub fn bench() {
    let at = Instant::now();
    sfx::pcm(game::Cue::Flipper);
    println!("effects in {:?}", at.elapsed());
    let at = Instant::now();
    let samples = tune::pcm().len();
    println!("tune: {samples} samples in {:?}", at.elapsed());
    let at = Instant::now();
    let (piece, bpm) = jukebox::compose(SYNTHWAVE, 1);
    println!("a piece of the engine ({bpm} bpm, {:.0} s) composed and played in {:?}", piece.len() as f32 / RATE as f32, at.elapsed());
    let mut frame = Frame::new(W as i32, H as i32);
    let mut g = Game::new();
    let at = Instant::now();
    let mut painter = render::Painter::new(&g.world.table);
    println!("board painted in {:?}", at.elapsed());
    let (mut sim, mut draw) = (Duration::ZERO, Duration::ZERO);
    const N: u32 = 3600;
    for n in 0..N {
        let at = Instant::now();
        watch(&mut g, &mut painter, n);
        sim += at.elapsed();
        let at = Instant::now();
        painter.draw(&mut frame, &g, Lang::En, 0, false);
        draw += at.elapsed();
    }
    println!("physics {:?}, table {:?} per frame (score {}, ball {})", sim / N, draw / N, g.score, g.ball);
    let at = Instant::now();
    for n in 0..300 {
        title::render(&mut frame, n as f32 / 30.0, Lang::En, 0, false);
    }
    println!("title {:?} per frame", at.elapsed() / 300);
    let at = Instant::now();
    let mut g = Game::on(TableId::Odyssey);
    let mut painter = render::Painter::new(&g.world.table);
    painter.miniature();
    println!("Zero Odyssey painted, and small, in {:?}", at.elapsed());
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Odyssey {:?} per frame (score {}, act {})", at.elapsed() / N, g.score, g.film.act);
    let at = Instant::now();
    println!("its overture: {} samples in {:?}", tune::overture().len(), at.elapsed());
    let mut g = Game::on(TableId::Arcade);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Arcade {:?} per frame (score {}, level {})", at.elapsed() / N, g.score, g.level);
    let mut g = Game::on(TableId::Club);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Club {:?} per frame (score {})", at.elapsed() / N, g.score);
    let mut g = Game::on(TableId::Legends);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Legends {:?} per frame (score {}, dragons {})", at.elapsed() / N, g.score, g.slain);
    let mut g = Game::on(TableId::Stage);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Stage {:?} per frame (score {}, encores {})", at.elapsed() / N, g.score, g.encores);
}
