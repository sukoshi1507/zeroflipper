// SPDX-License-Identifier: MIT
//! Zero Club on the screen: a late night room in Art Deco. Wood and brass under a velvet curtain, smoke drifting
//! through the lamps, the great turning record, cymbals for bumpers, a row of piano keys and the bar. All drawn by
//! code.

use crate::game::{Game, KEYS_ALL};
use crate::gfx::{Font, Frame, H, W};
use crate::synthwave::{self as sw};
use crate::table::{key, Kind, Table, HEIGHT, KEYS, LANE_X, MIDDLE};
use crate::Lang;
use zerostack_cardputer3d::mix;

pub const GOLD: u32 = 0xe8b858;
pub const IVORY: u32 = 0xf4ead0;
pub const WINE: u32 = 0xa02840;
pub const SMOKE: u32 = 0xb0a0c0;
pub const JADE: u32 = 0x48b890;
const DARK: u32 = 0x140a06;

/// Brass: bright at the top, a dark line, warm below.
pub fn brass(row: i32, height: i32) -> u32 {
    let k = row as f32 / height as f32;
    if k < 0.5 {
        sw::ramp(&[0xfff6d8, 0xf0cc70, 0xa87828], k / 0.5)
    } else if k < 0.57 {
        0x402808
    } else {
        sw::ramp(&[0xc89038, 0xf8dc90, 0xfff6d8], (k - 0.57) / 0.43)
    }
}

/// A fan of Art Deco rays opening upwards from (`x`, `y`).
fn fan(f: &mut Frame, x: i32, y: i32, from: f32, to: f32, colour: u32, k: f32) {
    for ray in 0..13 {
        let a = std::f32::consts::PI * (1.0 + ray as f32 / 12.0);
        let mut d = from;
        while d < to {
            let (px, py) = (x + (a.cos() * d) as i32, y + (a.sin() * d) as i32);
            if px > 9 && px < LANE_X as i32 {
                f.light(px, py, colour, k * (1.0 - d / to * 0.6));
            }
            d += 1.0;
        }
    }
    for ring in [from, (from + to) / 2.0, to] {
        for i in 0..180 {
            let a = std::f32::consts::PI * (1.0 + i as f32 / 180.0);
            let px = x + (a.cos() * ring) as i32;
            if px > 9 && px < LANE_X as i32 {
                f.light(px, y + (a.sin() * ring) as i32, colour, k * 0.8);
            }
        }
    }
}

pub fn backdrop(table: &Table) -> Frame {
    let h = HEIGHT as i32;
    let mx = MIDDLE as i32;
    let mut b = Frame::new(W as i32, h);
    sw::gradient(&mut b, 0, 320, 0, h, &[0x1c0c10, 0x24120c, 0x2c180c, 0x201008, 0x120806]);
    // the boards of the floor
    for x in (8..LANE_X as i32).step_by(22) {
        b.veil(x, 0, 1, h, 0x000000, 0.45);
        b.veil(x + 1, 0, 1, h, 0x805030, 0.18);
        for y in ((x * 37 % 70)..h).step_by(97) {
            b.veil(x + 1, y, 21, 1, 0x000000, 0.35);
        }
    }
    for (x, y, r, c, k) in [(60, 130, 90, 0xff9040, 0.16), (246, 300, 100, WINE, 0.22), (151, 232, 96, 0xffc060, 0.12), (80, 470, 90, 0x8040a0, 0.10)] {
        b.glow(x, y, r, c, k);
    }
    fan(&mut b, mx, 506, 40.0, 112.0, GOLD, 0.30);
    // the velvet curtain outside the arch and beside the walls
    let fold = |x: i32| mix(0x20040a, 0x781428, 0.5 + 0.5 * (x as f32 * 0.55).sin());
    for x in 0..W as i32 {
        let k = (x as f32 - 160.0) / 152.0;
        let top = if k.abs() < 1.0 { 156.0 - 140.0 * (1.0 - k * k).sqrt() } else { 156.0 };
        b.rect(x, 0, 1, top as i32, fold(x));
        if !(8..312).contains(&x) {
            b.rect(x, 156, 1, h - 156, fold(x));
        }
    }
    sw::gradient(&mut b, LANE_X as i32 + 1, 311 - LANE_X as i32, 165, h, &[0x180c08, 0x080402]);
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::halo(&mut b, s.a, s.b, 7.0, GOLD, 0.22),
            Kind::Sling(_) => sw::halo(&mut b, s.a, s.b, 10.0, JADE, 0.5),
            _ => {}
        }
    }
    for m in table.bumpers {
        b.glow(m.x as i32, m.y as i32, 28, GOLD, 0.25);
    }
    b
}

pub fn front(table: &Table) -> Frame {
    let mut f = Frame::new(W as i32, HEIGHT as i32);
    let mx = MIDDLE as i32;
    if let Some(r) = table.record {
        // the record: black wax, its grooves catching a little light
        let (x, y, r) = (r.x as i32, r.y as i32, r.r as i32);
        f.disc(x, y, r + 3, 0x786048);
        f.disc(x, y, r + 1, 0x302418);
        f.disc(x, y, r, 0x08060a);
        for ring in (19..r - 1).step_by(3) {
            let steps = ring * 7;
            for i in 0..steps {
                let a = i as f32 / steps as f32 * std::f32::consts::TAU;
                f.put(x + (a.cos() * ring as f32).round() as i32, y + (a.sin() * ring as f32).round() as i32, if ring % 2 == 0 { 0x201a24 } else { 0x181420 });
            }
        }
    }
    f.logo("ZERO", mx, 414, 2, DARK, |row| mix(brass(row, 40), DARK, 0.28), |_| 0);
    f.logo("CLUB", mx, 462, 2, DARK, |row| mix(brass(row, 40), DARK, 0.28), |_| 0);
    f.centred("LIVE EVERY NIGHT", mx, 588, Font::Tiny, 0xb08858);
    for m in [false, true] {
        let p = |x: f32, y: i32| ((if m { 2.0 * MIDDLE - x } else { x }) as i32, y);
        f.triangle([p(56.0, 450), p(56.0, 500), p(82.0, 514)], 0x0c2c20);
        for k in 1..5 {
            f.line(p(57.0, 452 + k * 11), p(57.0 + k as f32 * 5.0, 452 + k * 13), 1, 0x2c7858);
        }
    }
    for s in &table.segments {
        let (a, b) = ((s.a.0.round() as i32, s.a.1.round() as i32), (s.b.0.round() as i32, s.b.1.round() as i32));
        match s.kind {
            Kind::Wall => {
                f.line(a, b, 3, 0xa87830);
                f.line(a, b, 1, 0xfff0c0);
            }
            Kind::Sling(_) => sw::tube(&mut f, s.a, s.b, JADE),
            Kind::Gate => f.line(a, b, 1, 0x907858),
            Kind::Target(_) => {}
        }
    }
    // brass studs at the joints
    for s in table.segments.iter().filter(|s| s.kind == Kind::Wall && (s.a.0 - s.b.0).hypot(s.a.1 - s.b.1) > 25.0) {
        for (x, y) in [s.a, s.b] {
            f.disc(x.round() as i32, y.round() as i32, 2, IVORY);
        }
    }
    // the bar: a coaster, and a glass drawn beside it
    let bar = table.saucer;
    let (x, y) = (bar.x as i32, bar.y as i32);
    f.disc(x, y, bar.r as i32 + 3, 0xa87830);
    f.disc(x, y, bar.r as i32 + 1, 0x080402);
    f.triangle([(x - 8, y - 29), (x + 8, y - 29), (x, y - 20)], 0x784058);
    f.line((x - 8, y - 29), (x + 8, y - 29), 1, IVORY);
    f.line((x - 8, y - 29), (x, y - 20), 1, IVORY);
    f.line((x + 8, y - 29), (x, y - 20), 1, IVORY);
    f.line((x, y - 20), (x, y - 14), 1, IVORY);
    f.line((x - 4, y - 14), (x + 4, y - 14), 1, IVORY);
    f.disc(x + 2, y - 27, 1, JADE);
    f.centred("BAR", x + 1, y + 15, Font::Tiny, 0xc8a060);
    for x in [table.spinner_x.0 as i32, table.spinner_x.1 as i32] {
        f.disc(x, table.spinner_y as i32, 2, IVORY);
    }
    for p in table.posts {
        let (x, y, r) = (p.x as i32, p.y as i32, p.r as i32);
        f.disc(x, y, r + 1, GOLD);
        f.disc(x, y, r - 1, 0x301c08);
        f.disc(x - 1, y - 1, 1, 0xffffff);
    }
    f
}

/// Behind the walls: two beams of light that sway, and smoke rising through the room.
pub fn sky(f: &mut Frame, g: &Game, cam: i32, dx: i32, slow: f32) {
    for i in 0..7 {
        let phase = (slow * 0.035 + i as f32 * 0.143).fract();
        let x = 40 + (i * 83) % 220 + ((slow * 0.5 + i as f32 * 2.0).sin() * 18.0) as i32;
        let y = 600 - (phase * 640.0) as i32 - cam;
        let r = 14 + (phase * 14.0) as i32;
        if y > -r && y < H as i32 + r {
            f.glow(x + dx, y, r, SMOKE, 0.13 * (phase * std::f32::consts::PI).sin());
        }
    }
    if g.multiball {
        for (side, colour) in [(-1.0f32, WINE), (1.0, JADE)] {
            let sway = (slow * 2.2 * side).sin() * 70.0;
            for y in 14..H as i32 {
                let x = MIDDLE + side * 110.0 + (sway - side * 110.0) * y as f32 / H as f32;
                for d in -6i32..=6 {
                    let px = x as i32 + d;
                    if px > 9 && px < LANE_X as i32 {
                        f.light(px + dx, y, colour, 0.35 * (1.0 - d.abs() as f32 / 7.0));
                    }
                }
            }
        }
    }
}

/// Everything that lives on this table apart from what all tables have.
pub fn features(f: &mut Frame, g: &Game, cam: i32, dx: i32, t: f32) {
    let table = &g.world.table;
    let at = |x: f32, y: f32| (x.round() as i32 + dx, y.round() as i32 - cam);
    let seen = |y: i32| y > -70 && y < H as i32 + 70;
    if let Some(r) = table.record {
        let (x, y) = at(r.x, r.y);
        if seen(y) {
            let angle = g.world.record_angle;
            let ridden = g.world.balls.iter().any(|b| (b.pos.x - r.x).hypot(b.pos.y - r.y) < r.r);
            // the light that slides on the wax as it turns
            for (k, width) in [(0.0, 0.30), (std::f32::consts::PI, 0.22)] {
                for step in -7i32..=7 {
                    let a = angle * 0.12 + k + step as f32 * 0.045;
                    let (sin, cos) = a.sin_cos();
                    for d in (19..r.r as i32 - 2).step_by(2) {
                        f.light(
                            x + (cos * d as f32) as i32,
                            y + (sin * d as f32) as i32,
                            if ridden { GOLD } else { SMOKE },
                            width * (1.0 - step.abs() as f32 / 8.0),
                        );
                    }
                }
            }
            // the label turning, with the spindle in its middle
            f.disc(x, y, 16, WINE);
            f.disc(x, y, 14, 0x802038);
            for k in 0..3 {
                let a = angle + k as f32 * std::f32::consts::TAU / 3.0;
                f.disc(x + (a.cos() * 10.0) as i32, y + (a.sin() * 10.0) as i32, 2, if k == 0 { IVORY } else { GOLD });
            }
            f.line((x, y), (x + (angle.cos() * 13.0) as i32, y + (angle.sin() * 13.0) as i32), 1, GOLD);
            f.disc(x, y, 5, 0xd0d0d8);
            f.disc(x - 1, y - 1, 2, 0xffffff);
            // arrows round the edge show which way it drags
            for k in 0..4 {
                let a = angle * 0.5 + k as f32 * std::f32::consts::FRAC_PI_2;
                let way = g.world.record_way;
                for step in 0..6 {
                    let b = a - way * step as f32 * 0.045;
                    f.light(x + (b.cos() * (r.r + 2.0)) as i32, y + (b.sin() * (r.r + 2.0)) as i32, IVORY, 1.0 - step as f32 / 6.0);
                }
            }
            // the arm lies on the wax from the upper right
            let (px, py) = at(r.x + 62.0, r.y - 34.0);
            let (ex, ey) = at(r.x + 54.0, r.y + 2.0);
            let (sx, sy) = at(r.x + 31.0 + (t * 0.6).sin() * 1.5, r.y + 17.0);
            f.line((px, py), (ex, ey), 2, 0xc0c0c8);
            f.line((ex, ey), (sx, sy), 2, 0xc0c0c8);
            f.disc(px, py, 5, 0x888890);
            f.disc(px, py, 2, 0xffffff);
            f.rect(sx - 3, sy - 2, 7, 5, GOLD);
        }
    }
    // the keyboard
    for i in 0..KEYS {
        let (kx, ky) = key(i);
        let (x, y) = at(kx, ky);
        if !seen(y) {
            continue;
        }
        let lit = g.keys_lit[i] || g.multiball && (g.frames / 5) as usize % KEYS == i;
        if lit {
            f.glow(x, y, 15, GOLD, 0.55);
        }
        f.rect(x - 9, y - 9, 19, 19, 0x302010);
        f.rect(x - 8, y - 8, 17, 17, if lit { GOLD } else { 0x887c68 });
        f.rect(x - 8, y + 6, 17, 3, if lit { 0xfff0c0 } else { 0x605848 });
        if i != 2 && i != KEYS - 1 {
            f.rect(x + 7, y - 9, 7, 10, 0x100c0c);
        }
    }
    // a blinking sign over the logo
    let (x, y) = at(MIDDLE, 384.0);
    if seen(y) {
        let on = (t * 1.3).fract() < 0.86;
        f.centred("*  JAZZ  *", x, y, Font::Small, if on { 0xff6888 } else { 0x602838 });
        if on {
            f.glow(x, y + 5, 26, 0xff3060, 0.28);
        }
    }
}

/// A cymbal: a bumper of this table.
pub fn cymbal(f: &mut Frame, x: i32, y: i32, r: i32, i: usize, struck: f32, frames: u32) {
    let shake = if struck > 0.0 { [2, -2, 1, -1][(frames as usize + i) % 4] } else { 0 };
    if struck > 0.0 {
        f.glow(x, y, 36, GOLD, struck);
    }
    let x = x + shake;
    f.disc(x, y, r + 1, mix(0x906018, 0xffffff, struck));
    for (k, c) in [(0, 0xd8a840), (3, 0xb08028), (5, 0xe8c060), (7, 0xa87420)] {
        if r - k > 3 {
            f.disc(x, y, r - k, mix(c, 0xffffff, struck * 0.8));
        }
    }
    f.disc(x, y, 3, 0xfff0b8);
    f.line((x - r + 3, y - 2), (x - 3, y - r + 3), 1, 0xfff8e0);
}

/// What the room asks for, in one line.
pub fn objective(g: &Game, lang: Lang) -> String {
    if g.multiball {
        lang.pick_owned("JAM SESSION : TOUCHES 1000", "JAM SESSION: KEYS 1000")
    } else {
        let lit = g.keys_lit.iter().filter(|k| **k).count();
        if lit == KEYS_ALL {
            return lang.pick_owned("CLAVIER ALLUMÉ : AU BAR !", "KEYBOARD LIT: TO THE BAR!");
        }
        format!("{} {lit}/{KEYS_ALL}", lang.pick("ALLUMEZ LE CLAVIER", "LIGHT THE KEYBOARD"))
    }
}

/// The end of the night.
pub fn last_call(f: &mut Frame, g: &Game, lang: Lang) {
    f.veil(36, 24, 230, 132, 0x080404, 0.9);
    let mx = MIDDLE as i32;
    for (inset, c) in [(0, GOLD), (3, 0x705020)] {
        for (x, y, w, h) in [(36, 24, 230, 1), (36, 155, 230, 1), (36, 24, 1, 132), (265, 24, 1, 132)] {
            let (x, y) = (x + if x == 265 { -inset } else { inset }, y + if y == 155 { -inset } else { inset });
            f.rect(x, y, if w > 1 { w - 2 * inset } else { 1 }, if h > 1 { h - 2 * inset } else { 1 }, c);
        }
    }
    fan(f, mx, 64, 6.0, 30.0, GOLD, 0.5);
    f.logo("LAST CALL", mx, 62, 2, DARK, |row| brass(row, 40), |_| 0);
    f.centred(&format!("{:08}", g.score), mx, 106, Font::Big, IVORY);
    f.centred(lang.pick("Merci, et bonne nuit.", "Thank you, and good night."), mx, 129, Font::Small, SMOKE);
    f.centred(lang.pick("Espace : rejouer   Échap : titre", "Space: again   Esc: title"), mx, 144, Font::Tiny, JADE);
}
