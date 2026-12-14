// SPDX-License-Identifier: MIT
//! Zero Legends on the screen: a forest at night under the moon, standing stones with their runes, a dragon asleep in
//! the dark until they are all lit, mushrooms for bumpers, a well, fireflies and mist. All drawn by code.

use crate::game::{Game, STONES_ALL};
use crate::gfx::{Font, Frame, H, W};
use crate::synthwave::{self as sw};
use crate::table::{dragon, Kind, Table, BREATH_REACH, DRAGON_R, HEIGHT, LANE_X, MIDDLE, STONES};
use crate::Lang;
use zerostack_cardputer3d::mix;

pub const LEAF: u32 = 0x78c850;
pub const RUNE: u32 = 0x60f0d0;
pub const FIRE: u32 = 0xff8020;
pub const GILT: u32 = 0xf0d070;
pub const MOON: u32 = 0xd8e8ff;
pub const BERRY: u32 = 0xc83848;
const NIGHT: u32 = 0x041008;

/// Gold leaf over green: the letters of an old book.
pub fn gilt(row: i32, height: i32) -> u32 {
    let k = row as f32 / height as f32;
    if k < 0.55 {
        sw::ramp(&[0xfffbe0, 0xf0d070, 0xb08830], k / 0.55)
    } else if k < 0.62 {
        0x284018
    } else {
        sw::ramp(&[0x509038, 0x98e068, 0xe8ffc8], (k - 0.62) / 0.38)
    }
}

fn pine(f: &mut Frame, x: i32, foot: i32, tall: i32, colour: u32) {
    f.rect(x - 1, foot - 6, 3, 6, mix(colour, 0x302010, 0.5));
    for k in 0..4 {
        let top = foot - tall + k * tall / 5;
        let half = 5 + k * tall / 16;
        f.triangle([(x, top), (x - half, top + tall / 3), (x + half, top + tall / 3)], colour);
    }
}

pub fn backdrop(table: &Table) -> Frame {
    let h = HEIGHT as i32;
    let mx = MIDDLE as i32;
    let mut b = Frame::new(W as i32, h);
    sw::gradient(&mut b, 0, 320, 0, h, &[0x020818, 0x06142a, 0x0a2430, 0x0c2c20, 0x0c2014, 0x08140c]);
    for i in 0..70u32 {
        let r = i.wrapping_add(11).wrapping_mul(2_654_435_761);
        b.put(12 + (r >> 9) as i32 % 276, 20 + (r >> 3) as i32 % 190, [0x506080, 0x8090b0, 0x707050][i as usize % 3]);
    }
    // the moon behind the trees
    b.glow(234, 92, 46, MOON, 0.22);
    b.disc(234, 92, 17, 0x6878a0);
    b.disc(231, 89, 14, 0x8898bc);
    // three ranks of forest, nearer and darker
    for (foot, tall, colour, step) in [(300, 44, 0x0e3038, 17), (440, 62, 0x0b2820, 23), (600, 84, 0x07180e, 29)] {
        let mut x = 6;
        let mut i = 0;
        while x < LANE_X as i32 {
            pine(&mut b, x, foot + (i * 13) % 17, tall - (i * 19) % 21, colour);
            x += step - (i * 7) % 9;
            i += 1;
        }
    }
    // the dark of the lair, and the clearing of the stones
    b.glow(mx, dragon(0.0).0 .1 as i32, 70, 0x000000, 0.75);
    b.glow(mx, 296, 100, 0x207860, 0.20);
    b.glow(mx, 500, 90, 0x608030, 0.12);
    for i in 0..90 {
        let a = i as f32 * std::f32::consts::TAU / 90.0;
        b.light(mx + (a.cos() * 82.0) as i32, 300 + (a.sin() * 46.0) as i32, RUNE, 0.25);
    }
    let canopy = |x: i32| mix(0x02100a, 0x14482a, 0.5 + 0.5 * ((x as f32 * 0.41).sin() * (x as f32 * 0.13).cos()));
    for x in 0..W as i32 {
        let k = (x as f32 - 160.0) / 152.0;
        let top = if k.abs() < 1.0 { 156.0 - 140.0 * (1.0 - k * k).sqrt() } else { 156.0 };
        b.rect(x, 0, 1, top as i32, canopy(x));
        if !(8..312).contains(&x) {
            b.rect(x, 156, 1, h - 156, canopy(x));
        }
    }
    sw::gradient(&mut b, LANE_X as i32 + 1, 311 - LANE_X as i32, 165, h, &[0x08140c, 0x020804]);
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::halo(&mut b, s.a, s.b, 7.0, LEAF, 0.20),
            Kind::Sling(_) => sw::halo(&mut b, s.a, s.b, 10.0, RUNE, 0.45),
            _ => {}
        }
    }
    for m in table.bumpers {
        b.glow(m.x as i32, m.y as i32, 28, BERRY, 0.22);
    }
    b
}

pub fn front(table: &Table) -> Frame {
    let mut f = Frame::new(W as i32, HEIGHT as i32);
    let mx = MIDDLE as i32;
    f.logo("ZERO", mx, 416, 2, NIGHT, |row| mix(gilt(row, 40), NIGHT, 0.30), |_| 0);
    f.logo("LEGENDS", mx, 464, 1, NIGHT, |row| mix(gilt(row, 20), NIGHT, 0.20), |_| 0);
    f.centred("ONCE UPON A BALL", mx, 589, Font::Tiny, 0x709858);
    for m in [false, true] {
        let p = |x: f32, y: i32| ((if m { 2.0 * MIDDLE - x } else { x }) as i32, y);
        f.triangle([p(56.0, 450), p(56.0, 500), p(82.0, 514)], 0x0c2c24);
        for k in 0..4 {
            let (x, y) = p(60.0 + (k % 2) as f32 * 6.0, 465 + k * 10);
            f.disc(x, y, 2, 0x286858);
        }
    }
    for s in &table.segments {
        let (a, b) = ((s.a.0.round() as i32, s.a.1.round() as i32), (s.b.0.round() as i32, s.b.1.round() as i32));
        match s.kind {
            // the walls are roots and branches, with a leaf here and there
            Kind::Wall => {
                f.line(a, b, 3, 0x68482c);
                f.line(a, b, 1, 0xb89058);
                let long = (s.a.0 - s.b.0).hypot(s.a.1 - s.b.1);
                if long > 20.0 {
                    for i in 1..(long / 17.0) as i32 + 1 {
                        let k = i as f32 * 17.0 / long;
                        let (x, y) = ((s.a.0 + (s.b.0 - s.a.0) * k) as i32, (s.a.1 + (s.b.1 - s.a.1) * k) as i32);
                        let side = if i % 2 == 0 { 3 } else { -3 };
                        f.disc(x + side, y, 2, LEAF);
                        f.disc(x + side, y - 1, 1, 0xc8f8a0);
                    }
                }
            }
            Kind::Sling(_) => sw::tube(&mut f, s.a, s.b, RUNE),
            Kind::Gate => f.line(a, b, 1, 0x688860),
            Kind::Target(_) => {}
        }
    }
    // the well: a ring of stones
    let well = table.saucer;
    let (x, y) = (well.x as i32, well.y as i32);
    f.disc(x, y, well.r as i32 + 5, 0x585c68);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        f.disc(x + (a.cos() * 11.0) as i32, y + (a.sin() * 11.0) as i32, 2, 0x9094a4);
    }
    f.disc(x, y, well.r as i32 + 1, 0x041420);
    f.centred("WELL", x + 1, y + 17, Font::Tiny, 0x88b0c0);
    for x in [table.spinner_x.0 as i32 - 3, table.spinner_x.1 as i32 + 3] {
        f.disc(x, table.spinner_y as i32, 2, GILT);
    }
    for p in table.posts {
        let (x, y, r) = (p.x as i32, p.y as i32, p.r as i32);
        f.disc(x, y, r + 1, 0x806038);
        f.disc(x, y, r - 1, 0xb89058);
        f.disc(x - 1, y - 1, 1, 0xfff0c8);
    }
    f
}

/// Behind the walls: fireflies that drift, and mist along the ground.
pub fn sky(f: &mut Frame, g: &Game, cam: i32, dx: i32, slow: f32) {
    for i in 0..22u32 {
        let r = i.wrapping_add(41).wrapping_mul(2_246_822_519);
        let (x, y) = (24 + (r >> 9) as i32 % 250, 60 + (r >> 3) as i32 % 480);
        let x = x + ((slow * 0.6 + i as f32).sin() * 11.0) as i32 + dx;
        let y = y + ((slow * 0.9 + i as f32 * 1.7).cos() * 9.0) as i32 - cam;
        let shine = (slow * 1.9 + i as f32 * 0.8).sin();
        if shine > 0.0 && x > 10 && x < LANE_X as i32 && y > 0 && y < H as i32 {
            let colour = if g.multiball { GILT } else { 0xc8ff70 };
            f.light(x, y, colour, shine);
            f.glow(x, y, 4, colour, 0.35 * shine);
        }
    }
    for i in 0..5 {
        let x = 30 + (i * 71 + (slow * 7.0) as i32) % 240;
        let y = 380 + i * 47 - cam;
        if y > -26 && y < H as i32 + 26 {
            f.glow(x + dx, y, 26, 0x90b8b0, 0.09);
        }
    }
}

/// A rune of three strokes, another for each stone.
fn rune(f: &mut Frame, x: i32, y: i32, i: usize, colour: u32) {
    let strokes: [((i32, i32), (i32, i32)); 3] = match i {
        0 => [((0, -5), (0, 5)), ((0, -3), (3, 0)), ((3, 0), (0, 2))],
        1 => [((-2, -5), (-2, 5)), ((-2, -5), (3, -1)), ((-2, 1), (3, 5))],
        2 => [((0, -5), (0, 5)), ((-3, -2), (0, -5)), ((0, -5), (3, -2))],
        3 => [((-3, -4), (3, 4)), ((3, -4), (-3, 4)), ((-3, -4), (-3, 4))],
        _ => [((-2, -5), (-2, 5)), ((2, -5), (2, 5)), ((-2, -2), (2, 2))],
    };
    for (a, b) in strokes {
        f.line((x + a.0, y + a.1), (x + b.0, y + b.1), 1, colour);
    }
}

/// The dragon's head at (`x`, `y`), seen from in front.
fn head(f: &mut Frame, x: i32, y: i32, awake: bool, struck: bool, t: f32) {
    let r = DRAGON_R as i32;
    let skin = if struck {
        0xffffff
    } else if awake {
        0x389048
    } else {
        0x1c4030
    };
    let beat = if awake { ((t * 5.0).sin() * 5.0) as i32 } else { 8 };
    for side in [-1, 1] {
        f.triangle([(x + side * 9, y - 2), (x + side * 36, y - 16 + beat), (x + side * 24, y + 7)], mix(skin, 0x000000, 0.45));
        f.line((x + side * 9, y - 2), (x + side * 36, y - 16 + beat), 1, skin);
        f.triangle([(x + side * 5, y - 8), (x + side * 13, y - 19), (x + side * 11, y - 5)], if awake { GILT } else { 0x706848 });
    }
    f.disc(x, y - 2, r - 1, skin);
    f.disc(x, y + 6, r - 5, mix(skin, 0x000000, 0.2));
    f.rect(x - 1, y - 14, 3, 7, mix(skin, 0xffffff, 0.35));
    for side in [-1, 1] {
        if awake {
            f.disc(x + side * 5, y - 3, 3, FIRE);
            f.rect(x + side * 5, y - 5, 1, 5, 0x200800);
            f.glow(x + side * 5, y - 3, 7, FIRE, 0.5);
        } else {
            f.line((x + side * 8, y - 3), (x + side * 2, y - 2), 1, 0x88a878);
        }
        f.put(x + side * 3, y + 7, 0x000000);
        if awake {
            f.triangle([(x + side * 6, y + 10), (x + side * 4, y + 15), (x + side * 2, y + 11)], 0xf8f0d8);
        }
    }
}

/// Everything that lives on this table apart from what all tables have.
pub fn features(f: &mut Frame, g: &Game, cam: i32, dx: i32, t: f32) {
    let at = |x: f32, y: f32| (x.round() as i32 + dx, y.round() as i32 - cam);
    let seen = |y: i32| y > -80 && y < H as i32 + 80;
    let awake = g.world.awake.is_some();
    // the standing stones
    for (i, s) in STONES.iter().enumerate() {
        let (x, y) = at(s.x, s.y);
        if !seen(y) {
            continue;
        }
        let lit = g.stones_lit[i] || awake;
        if lit {
            f.glow(x, y, 20, RUNE, 0.35 + 0.2 * (t * 3.0 + i as f32).sin());
        }
        let r = s.r as i32;
        f.disc(x, y, r, 0x585c68);
        f.rect(x - r, y - r - 5, 2 * r + 1, r + 6, 0x585c68);
        f.disc(x, y - r - 4, r - 1, 0x707484);
        f.rect(x - r, y - r - 4, 2, r + 6, 0x9498a8);
        rune(f, x, y - 3, i, if lit { RUNE } else { 0x2c3440 });
    }
    // the dragon, or its sleep
    let ((px, py), _) = dragon(g.world.awake.unwrap_or(0.0));
    let (x, y) = at(px, py);
    if seen(y) {
        head(f, x, y, awake, g.dragon_flash > 0, t);
        if !awake && !g.multiball {
            for k in 0..3 {
                let phase = (t * 0.45 + k as f32 / 3.0).fract();
                f.text("z", x + 16 + (phase * 16.0) as i32, y - 12 - (phase * 24.0) as i32, Font::Tiny, mix(0x182830, MOON, 1.0 - phase));
            }
        }
    }
    if let Some(strength) = g.world.breath() {
        // the fire it breathes down
        for i in 0..70u32 {
            let r = i.wrapping_add(g.frames / 2).wrapping_mul(2_654_435_761);
            let down = ((r >> 7) % 1000) as f32 / 1000.0;
            let across = ((r >> 17) % 1000) as f32 / 500.0 - 1.0;
            let (fx, fy) = at(px + across * (6.0 + down * 30.0), py + 12.0 + down * BREATH_REACH * strength);
            if seen(fy) {
                let colour = mix(0xffe880, BERRY, down);
                f.disc(fx, fy, 1 + (down * 2.0) as i32, colour);
                if i % 5 == 0 {
                    f.glow(fx, fy, 9, FIRE, 0.4);
                }
            }
        }
    }
    // the water of the well catches the moon
    let well = g.world.table.saucer;
    let (x, y) = at(well.x, well.y);
    if seen(y) {
        f.glow(x, y, 16, 0x40a0c0, 0.22 + 0.14 * (t * 1.6).sin());
    }
}

/// A toadstool: a bumper of this table.
pub fn toadstool(f: &mut Frame, x: i32, y: i32, r: i32, i: usize, struck: f32) {
    let cap = [BERRY, 0xc87828, 0x8848b0][i.min(2)];
    if struck > 0.0 {
        f.glow(x, y, 36, mix(cap, 0xffffff, 0.4), struck);
    }
    let r = r + (struck * 2.0) as i32;
    f.disc(x, y + 1, r + 1, 0x180c08);
    f.disc(x, y, r, mix(cap, 0xffffff, struck * 0.7));
    f.disc(x - 2, y - 2, r - 4, mix(cap, 0xffffff, 0.2 + struck * 0.7));
    for (ox, oy, s) in [(-5, -3, 2), (4, -5, 2), (6, 3, 1), (-3, 6, 1), (1, 1, 2)] {
        f.disc(x + ox, y + oy, s, 0xfff4e0);
    }
}

/// What the tale asks for, in one line.
pub fn objective(g: &Game, lang: Lang) -> String {
    if g.multiball {
        lang.pick_owned("LE TRÉSOR : PIERRES 1000", "THE HOARD: STONES 1000")
    } else if g.world.awake.is_some() {
        format!("{} {}/{}", lang.pick("FRAPPEZ LE DRAGON", "STRIKE THE DRAGON"), g.wounds, g.dragon_needs())
    } else {
        let lit = g.stones_lit.iter().filter(|s| **s).count();
        format!("{} {lit}/{STONES_ALL}", lang.pick("ÉVEILLEZ LES RUNES", "WAKE THE RUNES"))
    }
}

/// The end of the tale: a page of parchment.
pub fn the_end(f: &mut Frame, g: &Game, lang: Lang) {
    sw::gradient(f, 40, 222, 24, 157, &[0xe8d8a8, 0xd8c088, 0xb89c68]);
    for (inset, c) in [(0, 0x684820), (3, 0x987838)] {
        for (a, b) in [((40, 24), (261, 24)), ((261, 24), (261, 156)), ((261, 156), (40, 156)), ((40, 156), (40, 24))] {
            let pull = |p: (i32, i32)| (p.0 + if p.0 == 40 { inset } else { -inset }, p.1 + if p.1 == 24 { inset } else { -inset });
            f.line(pull(a), pull(b), 1, c);
        }
    }
    let mx = MIDDLE as i32;
    f.logo(lang.pick("FIN", "THE END"), mx, 33, 2, 0xf0e0b0, |row| mix(0x783018, 0x281008, row as f32 / 40.0), |_| 0);
    // ink on parchment: no shadow under these
    let mut ink = |s: &str, y: i32, font: Font, c: u32| f.text(s, mx - font.width(s) / 2, y, font, c);
    ink(&format!("{:08}", g.score), 79, Font::Big, 0x281808);
    ink(&format!("{} {}", lang.pick("DRAGONS VAINCUS :", "DRAGONS BEATEN:"), g.slain), 104, Font::Small, 0x183820);
    ink(lang.pick("...et la forêt se rendormit.", "...and the forest slept again."), 123, Font::Tiny, 0x503010);
    ink(lang.pick("Espace : rejouer   Échap : titre", "Space: again   Esc: title"), 141, Font::Tiny, 0x682010);
}
