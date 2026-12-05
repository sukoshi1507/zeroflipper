// SPDX-License-Identifier: MIT
//! Zero Arcade on the screen: everything in big pixels. A night of blocks over a blocky town, walls built of tiles,
//! the wall of bricks, two crossing pipes, a mystery slot, arcade buttons for bumpers and the lines of a tube. The
//! sprites are our own; nothing is taken from any game.

use crate::game::{Game, Prize};
use crate::gfx::{Font, Frame, H, W};
use crate::synthwave::{self as sw};
use crate::table::{brick, Kind, Table, BRICKS, BRICK_COLS, BRICK_H, BRICK_W, HEIGHT, LANE_X, MIDDLE};
use crate::Lang;
use zerostack_cardputer3d::mix;

pub const LIME: u32 = 0x60f060;
pub const RED: u32 = 0xff4050;
pub const GOLD: u32 = 0xffd030;
pub const BLUE: u32 = 0x4078ff;
pub const PURPLE: u32 = 0xb060ff;
const NIGHT: u32 = 0x060818;
const ROWS: [u32; 3] = [RED, GOLD, LIME];

const BUG: [&str; 8] = ["..#..#..", "...##...", ".######.", "##.##.##", "########", ".#.##.#.", "#......#", ".#....#."];
const HEART: [&str; 7] = [".##.##.", "#######", "#######", "#######", ".#####.", "..###..", "...#..."];
const STAR: [&str; 7] = ["...#...", "...#...", "#######", ".#####.", "..###..", ".##.##.", ".#...#."];
const COIN: [&str; 7] = ["..###..", ".#...#.", "#..#..#", "#..#..#", "#..#..#", ".#...#.", "..###.."];

/// Hard bands of colour, as letters were painted on the old machines.
pub fn bands(row: i32, height: i32) -> u32 {
    [0xffffff, GOLD, 0xff9030, RED, PURPLE][(row.max(0) * 5 / height.max(1)).min(4) as usize]
}

fn sprite(f: &mut Frame, art: &[&str], x: i32, y: i32, scale: i32, colour: u32) {
    for (j, line) in art.iter().enumerate() {
        for (i, c) in line.chars().enumerate() {
            if c == '#' {
                f.rect(x + i as i32 * scale, y + j as i32 * scale, scale, scale, colour);
            }
        }
    }
}

/// A wall of tiles from `a` to `b`.
fn tiles(f: &mut Frame, a: (f32, f32), b: (f32, f32), colour: u32) {
    let long = (b.0 - a.0).hypot(b.1 - a.1);
    let n = (long / 4.0).ceil().max(1.0) as i32;
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let (x, y) = ((a.0 + (b.0 - a.0) * k).round() as i32, (a.1 + (b.1 - a.1) * k).round() as i32);
        let c = if i % 2 == 0 { colour } else { mix(colour, 0x000000, 0.3) };
        f.rect(x - 2, y - 2, 4, 4, c);
        f.rect(x - 2, y - 2, 4, 1, mix(c, 0xffffff, 0.6));
    }
}

fn wall_colour(y: f32) -> u32 {
    if y < 190.0 {
        BLUE
    } else if y < 440.0 {
        PURPLE
    } else {
        BLUE
    }
}

pub fn backdrop(table: &Table) -> Frame {
    let h = HEIGHT as i32;
    let mut b = Frame::new(W as i32, h);
    // a sky in steps
    for (i, c) in [0x040612, 0x060a1c, 0x080e28, 0x0c1234, 0x14143c, 0x1c1440, 0x241240, 0x200c34].into_iter().enumerate() {
        b.rect(0, i as i32 * 75, W as i32, 75, c);
    }
    for i in 0..110u32 {
        let r = i.wrapping_add(5).wrapping_mul(2_654_435_761);
        let (x, y) = (12 + (r >> 9) as i32 % 276, 20 + (r >> 3) as i32 % 380);
        b.rect(x & !1, y & !1, 2, 2, [0x606890, 0x9098c0, 0x706050][i as usize % 3]);
    }
    // a town of blocks, its windows lit here and there
    let mut x = 8;
    for (i, tall) in [58, 92, 40, 74, 116, 66, 36, 100, 54, 82, 48].into_iter().enumerate() {
        let w = 20 + (i as i32 * 7) % 16;
        b.rect(x, 448 - tall, w, tall, 0x101440);
        b.rect(x, 448 - tall, w, 2, 0x282c70);
        for wy in (448 - tall + 6..440).step_by(8) {
            for wx in (x + 3..x + w - 3).step_by(6) {
                if (wx * 7 + wy * 3 + i as i32) % 5 == 0 {
                    b.rect(wx, wy, 3, 3, 0x806c28);
                }
            }
        }
        x += w + 2;
        if x > LANE_X as i32 - 20 {
            break;
        }
    }
    // a floor of checks
    for y in (448..h).step_by(8) {
        for x in (0..W as i32).step_by(8) {
            b.rect(x, y, 8, 8, if (x / 8 + y / 8) % 2 == 0 { 0x140c30 } else { 0x0c0820 });
        }
    }
    for x in 0..W as i32 {
        let k = ((x & !3) as f32 + 2.0 - 160.0) / 152.0;
        let top = if k.abs() < 1.0 { 156.0 - 140.0 * (1.0 - k * k).sqrt() } else { 156.0 };
        b.rect(x, 0, 1, top as i32, 0x000000);
    }
    for x in [0, 312] {
        b.rect(x, 156, 8, h - 156, 0x000000);
    }
    b.rect(LANE_X as i32 + 1, 165, 311 - LANE_X as i32, h - 165, 0x04040c);
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::halo(&mut b, s.a, s.b, 7.0, wall_colour((s.a.1 + s.b.1) / 2.0), 0.25),
            Kind::Sling(_) => sw::halo(&mut b, s.a, s.b, 9.0, RED, 0.5),
            _ => {}
        }
    }
    b
}

pub fn front(table: &Table) -> Frame {
    let mut f = Frame::new(W as i32, HEIGHT as i32);
    let mx = MIDDLE as i32;
    f.logo("ZERO", mx, 404, 2, 0x181048, |row| mix(bands(row, 40), NIGHT, 0.35), |_| 0);
    f.logo("ARCADE", mx, 448, 1, 0x181048, |row| mix(bands(row, 20), NIGHT, 0.25), |_| 0);
    sprite(&mut f, &HEART, mx - 62, 486, 2, 0x903048);
    sprite(&mut f, &STAR, mx + 48, 486, 2, 0x907820);
    f.centred("INSERT COIN", mx, 590, Font::Tiny, 0x9060d0);
    for m in [false, true] {
        let p = |x: f32, y: i32| ((if m { 2.0 * MIDDLE - x } else { x }) as i32, y);
        f.triangle([p(56.0, 450), p(56.0, 500), p(82.0, 514)], 0x300818);
        for k in 0..4 {
            let (x, y) = p(59.0 + (k % 2) as f32 * 5.0, 464 + k * 10);
            f.rect(x - 2, y, 4, 4, 0x902038);
        }
    }
    for s in &table.segments {
        match s.kind {
            Kind::Wall => tiles(&mut f, s.a, s.b, wall_colour((s.a.1 + s.b.1) / 2.0)),
            Kind::Sling(_) => tiles(&mut f, s.a, s.b, RED),
            Kind::Gate => f.line((s.a.0 as i32, s.a.1 as i32), (s.b.0 as i32, s.b.1 as i32), 1, 0x7078a0),
            Kind::Target(_) => {}
        }
    }
    // the pipes: where one goes in, and where it comes out
    for w in table.warps {
        let (x, y) = (w.mouth.x as i32, w.mouth.y as i32);
        f.rect(x - 11, y - 2, 23, 30, 0x482078);
        f.rect(x - 7, y - 2, 3, 30, 0x8858c8);
        f.rect(x - 14, y - 10, 29, 9, PURPLE);
        f.rect(x - 14, y - 10, 29, 2, 0xe0b8ff);
        f.rect(x - 9, y - 1, 19, 4, 0x080010);
        let (x, y) = (w.exit.0 as i32, w.exit.1 as i32);
        for (dx, dy) in [(-9, -9), (7, -9), (-9, 7), (7, 7)] {
            f.rect(x + dx, y + dy, 3, 3, PURPLE);
        }
    }
    let slot = table.saucer;
    let (x, y) = (slot.x as i32, slot.y as i32);
    f.rect(x - 13, y - 13, 27, 27, GOLD);
    f.rect(x - 11, y - 11, 23, 23, 0x302000);
    f.disc(x, y, slot.r as i32 + 1, 0x000000);
    f.centred("SLOT", x + 1, y + 17, Font::Tiny, 0xc0a040);
    for x in [table.spinner_x.0 as i32 - 3, table.spinner_x.1 as i32 + 3] {
        f.rect(x - 2, table.spinner_y as i32 - 2, 4, 4, 0xffffff);
    }
    for p in table.posts {
        let (x, y, r) = (p.x as i32, p.y as i32, p.r as i32);
        f.rect(x - r, y - r, 2 * r + 1, 2 * r + 1, GOLD);
        f.rect(x - r + 2, y - r + 2, 2 * r - 3, 2 * r - 3, 0x604010);
    }
    f
}

/// What moves behind the walls: blinking pixels, and a bug that walks across the sky.
pub fn sky(f: &mut Frame, g: &Game, cam: i32, dx: i32, slow: f32) {
    for i in 0..24u32 {
        let r = i.wrapping_add(31).wrapping_mul(2_246_822_519);
        let (x, y) = (12 + (r >> 9) as i32 % 276, 20 + (r >> 3) as i32 % 330 - cam);
        if (slow * 2.0 + i as f32 * 0.37).fract() < 0.5 {
            f.rect((x & !1) + dx, y & !1, 2, 2, [0xffffff, GOLD, 0x80d0ff][i as usize % 3]);
        }
    }
    let walk = (slow * 22.0) as i32 % 520;
    let x = if walk < 260 { 14 + walk } else { 14 + 519 - walk };
    let y = 366 - cam + ((slow * 4.0) as i32 % 2) * 2;
    sprite(f, &BUG, x + dx, y, 2, mix(NIGHT, LIME, 0.45));
    if g.multiball {
        for i in 0..14 {
            let x = 16 + (i * 53) % 268;
            let y = ((i * 97) as f32 + slow * 120.0) as i32 % 440 - cam;
            sprite(f, if i % 2 == 0 { &COIN } else { &STAR }, x + dx, y, 1, GOLD);
        }
    }
}

fn prize_word(p: Prize) -> &'static str {
    match p {
        Prize::Points(2_000) => "2000",
        Prize::Points(5_000) => "5000",
        Prize::Points(_) => "10000",
        Prize::Multiplier => "MULTI",
        Prize::Kickback => "KICK",
        Prize::Bomb => "BOOM",
    }
}

/// Everything that lives on this table apart from what all tables have.
pub fn features(f: &mut Frame, g: &Game, cam: i32, dx: i32, t: f32) {
    let table = &g.world.table;
    let at = |x: f32, y: f32| (x.round() as i32 + dx, y.round() as i32 - cam);
    let seen = |y: i32| y > -60 && y < H as i32 + 60;
    for i in 0..BRICKS {
        let hits = g.world.bricks[i];
        if hits == 0 {
            continue;
        }
        let (x, y) = brick(i);
        let (x, y) = at(x, y);
        if !seen(y) {
            continue;
        }
        let (w, h) = (BRICK_W as i32, BRICK_H as i32);
        let c = if hits > 1 { 0xb8c0d8 } else { ROWS[i / BRICK_COLS] };
        f.rect(x, y, w, h, mix(c, 0x000000, 0.55));
        f.rect(x + 1, y + 1, w - 2, h - 2, c);
        f.rect(x + 1, y + 1, w - 2, 2, mix(c, 0xffffff, 0.6));
        f.rect(x + 1, y + h - 3, w - 2, 2, mix(c, 0x000000, 0.25));
        // a glint running along the wall
        if (g.frames / 4) as usize % 40 == i % BRICK_COLS + i / BRICK_COLS {
            f.rect(x + 3, y + 3, 4, 4, 0xffffff);
        }
    }
    for (k, w) in table.warps.iter().enumerate() {
        let (x, y) = at(w.mouth.x, w.mouth.y);
        if seen(y) {
            for i in 0..3 {
                let rise = ((t * 18.0) as i32 + i * 9 + k as i32 * 4) % 27;
                let (ax, ay) = (x, y + 22 - rise);
                if ay > y + 3 {
                    f.rect(ax - 1, ay, 3, 2, 0xe0b8ff);
                    f.rect(ax - 4, ay + 2, 3, 2, 0xe0b8ff);
                    f.rect(ax + 2, ay + 2, 3, 2, 0xe0b8ff);
                }
            }
            f.glow(x, y - 6, 16, PURPLE, 0.3 + 0.3 * (t * 4.0 + k as f32 * 3.0).sin().abs());
        }
        let (x, y) = at(w.exit.0, w.exit.1);
        if seen(y) {
            f.glow(x, y, 11, PURPLE, 0.35);
        }
    }
    // the slot: lamps round it, and its reel while it holds a ball
    let slot = table.saucer;
    let (x, y) = at(slot.x, slot.y);
    if seen(y) {
        let holding = g.world.balls.iter().any(|b| b.held > 0);
        for k in 0..12 {
            let side = k / 3;
            let along = (k % 3) * 9 - 9;
            let (lx, ly) = [(along, -13), (13, along), (-along, 13), (-13, -along)][side as usize];
            let lit = (k as u32 + g.frames / if holding { 2 } else { 9 }).is_multiple_of(3);
            f.rect(x + lx - 1, y + ly - 1, 3, 3, if lit { 0xffffff } else { 0x806000 });
        }
        if holding {
            f.glow(x, y, 30, GOLD, 0.6);
            const REEL: [&str; 6] = ["2000", "MULTI", "5000", "BOOM", "KICK", "10000"];
            let word = match g.message {
                // the reel stops on what was won just before the ball leaves
                Some((crate::game::Message::Prize(p), left)) if left <= crate::game::MESSAGE_FRAMES - REEL_FRAMES => prize_word(p),
                _ => REEL[(g.frames / 3) as usize % REEL.len()],
            };
            f.rect(x - 20, y + 15, 41, 14, GOLD);
            f.rect(x - 19, y + 16, 39, 12, 0x000000);
            f.centred(word, x, y + 18, Font::Tiny, 0xffffff);
        }
    }
    // the lines of the tube
    for y in (HUD_ROWS..H as i32).step_by(4) {
        f.veil(0, y, W as i32, 1, 0x000000, 0.22);
    }
}

const HUD_ROWS: i32 = 13;
/// How long the reel of the slot turns before it shows what was won.
pub const REEL_FRAMES: u32 = 36;

/// An arcade button: a bumper of this table.
pub fn button(f: &mut Frame, x: i32, y: i32, r: i32, i: usize, struck: f32) {
    let colour = [RED, BLUE, GOLD][i.min(2)];
    if struck > 0.0 {
        f.glow(x, y, 36, colour, struck);
    }
    let sunk = if struck > 0.4 { 2 } else { 0 };
    f.disc(x, y + 1, r + 2, 0x181820);
    f.disc(x, y, r + 1, 0x9098a8);
    f.disc(x, y, r - 1, mix(colour, 0x000000, 0.55));
    f.disc(x, y - 2 + sunk, r - 3, mix(colour, 0xffffff, struck));
    f.rect(x - 4, y - 6 + sunk, 4, 3, 0xffffff);
}

/// What the level asks for, in one line.
pub fn objective(g: &Game, lang: Lang) -> String {
    let left = g.world.bricks.iter().filter(|b| **b > 0).count();
    if g.multiball {
        lang.pick_owned("BONUS STAGE : BRIQUES x2", "BONUS STAGE: BRICKS x2")
    } else {
        format!("{} {}  {} {}/{BRICKS}", lang.pick("NIVEAU", "LEVEL"), g.level, lang.pick("BRIQUES", "BRICKS"), BRICKS - left)
    }
}

/// The end of the game: the countdown of the old machines. `age` in frames.
pub fn over(f: &mut Frame, g: &Game, lang: Lang, age: u32) {
    f.veil(36, 24, 230, 132, 0x000000, 0.86);
    for (x, y, w, h) in [(36, 24, 230, 3), (36, 153, 230, 3), (36, 24, 3, 132), (263, 24, 3, 132)] {
        f.rect(x, y, w, h, PURPLE);
    }
    let mx = MIDDLE as i32;
    f.logo("GAME OVER", mx, 33, 2, 0x181048, |row| bands(row, 40), |_| 0);
    f.centred(&format!("{:08}", g.score), mx, 78, Font::Big, GOLD);
    f.centred(&format!("{} {}", lang.pick("NIVEAU ATTEINT", "LEVEL REACHED"), g.level), mx, 101, Font::Small, LIME);
    let count = 9u32.saturating_sub(age / 60);
    if count > 0 {
        f.centred(&format!("CONTINUE ?  {count}"), mx, 117, Font::Small, 0xffffff);
    } else if age % 60 < 36 {
        f.centred("INSERT COIN", mx, 117, Font::Small, RED);
    }
    for (i, art) in [HEART, HEART, HEART].iter().enumerate() {
        sprite(f, art, mx - 24 + 20 * i as i32, 131, 1, 0x402030);
    }
    f.centred(lang.pick("Espace : rejouer   Échap : titre", "Space: again   Esc: title"), mx, 143, Font::Tiny, 0x80c0ff);
}
