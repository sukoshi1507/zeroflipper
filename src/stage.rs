// SPDX-License-Identifier: MIT
//! Zero Stage on the screen: a concert in the dark. A truss of lamps over the arch, walls of cable lit in neon,
//! towers of loudspeakers, drums for bumpers, a follow spot that roams the boards, and the crowd at the bottom
//! raising its hands as the hype rises. All drawn by code.

use crate::game::{Game, HYPE_FULL};
use crate::gfx::{Font, Frame, H, W};
use crate::synthwave::{self as sw};
use crate::table::{spot, Kind, Table, HEIGHT, LANE_X, MIDDLE, SPEAKERS, SPOT_R};
use crate::Lang;
use zerostack_cardputer3d::mix;

pub const HOT: u32 = 0xff3030;
pub const AMP: u32 = 0xffb000;
pub const WHITE: u32 = 0xf8f4ff;
pub const VOLT: u32 = 0x30e8ff;
pub const GRASS: u32 = 0x40d860;
const DARK: u32 = 0x0c0408;

/// Letters of a poster: white, then yellow, then red.
pub fn poster(row: i32, height: i32) -> u32 {
    let k = row as f32 / height as f32;
    if k < 0.58 {
        sw::ramp(&[0xffffff, 0xffe060, 0xff9000], k / 0.58)
    } else if k < 0.65 {
        0x300008
    } else {
        sw::ramp(&[0xc01020, 0xff4838, 0xffb0a0], (k - 0.65) / 0.35)
    }
}

pub fn backdrop(table: &Table) -> Frame {
    let h = HEIGHT as i32;
    let mx = MIDDLE as i32;
    let mut b = Frame::new(W as i32, h);
    sw::gradient(&mut b, 0, 320, 0, h, &[0x08040c, 0x100814, 0x180a14, 0x14080c, 0x0a0408, 0x040204]);
    // a brick wall at the back, then the boards of the stage
    for (row, y) in (20..420).step_by(11).enumerate() {
        b.veil(8, y, LANE_X as i32 - 8, 1, 0x603038, 0.16);
        for x in ((8 + (row as i32 % 2) * 12)..LANE_X as i32).step_by(24) {
            b.veil(x, y, 1, 11, 0x603038, 0.16);
        }
    }
    for (i, y) in (420..h).step_by(12).enumerate() {
        b.rect(8, y, LANE_X as i32 - 8, 11, mix(0x241008, 0x0c0604, i as f32 / 15.0));
    }
    // the pools of the stage lamps
    for (x, y, r, c, k) in [(74, 190, 84, 0xd02030, 0.22), (228, 190, 84, 0x2060e0, 0.22), (151, 330, 110, 0x7020a0, 0.15), (151, 470, 80, 0xe08000, 0.10)] {
        b.glow(x, y, r, c, k);
    }
    let canopy = |x: i32| mix(0x040204, 0x1c0c20, 0.5 + 0.5 * (x as f32 * 0.48).sin());
    for x in 0..W as i32 {
        let k = (x as f32 - 160.0) / 152.0;
        let top = if k.abs() < 1.0 { 156.0 - 140.0 * (1.0 - k * k).sqrt() } else { 156.0 };
        b.rect(x, 0, 1, top as i32, canopy(x));
        if !(8..312).contains(&x) {
            b.rect(x, 156, 1, h - 156, canopy(x));
        }
    }
    sw::gradient(&mut b, LANE_X as i32 + 1, 311 - LANE_X as i32, 165, h, &[0x100810, 0x040204]);
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::halo(&mut b, s.a, s.b, 8.0, if (s.a.0 + s.b.0) / 2.0 < mx as f32 { HOT } else { VOLT }, 0.24),
            Kind::Sling(_) => sw::halo(&mut b, s.a, s.b, 10.0, AMP, 0.5),
            _ => {}
        }
    }
    for m in table.bumpers {
        b.glow(m.x as i32, m.y as i32, 28, WHITE, 0.14);
    }
    b
}

pub fn front(table: &Table) -> Frame {
    let mut f = Frame::new(W as i32, HEIGHT as i32);
    let mx = MIDDLE as i32;
    f.logo("ZERO", mx, 414, 2, DARK, |row| mix(poster(row, 40), DARK, 0.28), |_| 0);
    f.logo("STAGE", mx, 462, 2, DARK, |row| mix(poster(row, 40), DARK, 0.28), |_| 0);
    f.centred("ONE NIGHT ONLY", mx, 589, Font::Tiny, 0xa87858);
    for m in [false, true] {
        let p = |x: f32, y: i32| ((if m { 2.0 * MIDDLE - x } else { x }) as i32, y);
        f.triangle([p(56.0, 450), p(56.0, 500), p(82.0, 514)], 0x301c04);
        // a bolt
        f.line(p(63.0, 466), p(58.0, 482), 2, 0x906000);
        f.line(p(58.0, 482), p(68.0, 482), 2, 0x906000);
        f.line(p(68.0, 482), p(62.0, 497), 2, 0x906000);
    }
    for s in &table.segments {
        let (a, b) = ((s.a.0.round() as i32, s.a.1.round() as i32), (s.b.0.round() as i32, s.b.1.round() as i32));
        match s.kind {
            Kind::Wall => sw::tube(&mut f, s.a, s.b, if (s.a.0 + s.b.0) / 2.0 < mx as f32 { HOT } else { VOLT }),
            Kind::Sling(_) => sw::tube(&mut f, s.a, s.b, AMP),
            Kind::Gate => f.line(a, b, 1, 0x806878),
            Kind::Target(_) => {}
        }
    }
    // the dressing room: a star on its door
    let room = table.saucer;
    let (x, y) = (room.x as i32, room.y as i32);
    f.disc(x, y, room.r as i32 + 4, AMP);
    f.disc(x, y, room.r as i32 + 2, 0x100804);
    for k in 0..5 {
        let a = std::f32::consts::TAU * k as f32 / 5.0 - std::f32::consts::FRAC_PI_2;
        let p = |r: f32, d: f32| (x + ((a + d).cos() * r) as i32, y + ((a + d).sin() * r) as i32);
        f.triangle([p(21.0, 0.0), p(13.0, -0.28), p(13.0, 0.28)], 0xc08000);
    }
    f.centred("BACKSTAGE", x + 1, y + 24, Font::Tiny, 0xc89858);
    for x in [table.spinner_x.0 as i32 - 3, table.spinner_x.1 as i32 + 3] {
        f.disc(x, table.spinner_y as i32, 2, WHITE);
    }
    for p in table.posts {
        let (x, y, r) = (p.x as i32, p.y as i32, p.r as i32);
        f.disc(x, y, r + 1, 0x606878);
        f.disc(x, y, r - 1, 0x202430);
        f.disc(x - 1, y - 1, 1, WHITE);
    }
    f
}

/// Behind the walls: beams that sweep from the truss, more of them and faster as the hype rises.
pub fn sky(f: &mut Frame, g: &Game, cam: i32, dx: i32, slow: f32) {
    let heat = if g.multiball { 1.0 } else { g.hype as f32 / HYPE_FULL as f32 };
    let beams = 2 + (heat * 4.0) as i32;
    for i in 0..beams {
        let colour = [HOT, VOLT, AMP, GRASS, 0xc040ff, WHITE][i as usize % 6];
        let from = 30 + (i * 97) % 250;
        let sway = (slow * (0.5 + heat) + i as f32 * 1.9).sin() * 120.0;
        for y in (14..H as i32).step_by(2) {
            let far = (y + cam) as f32 / 420.0;
            let x = from as f32 + sway * far;
            let wide = 2 + (far * 7.0) as i32;
            for d in -wide..=wide {
                let px = x as i32 + d;
                if px > 9 && px < LANE_X as i32 && far < 1.4 {
                    f.light(px + dx, y, colour, 0.2 * (1.0 - d.abs() as f32 / (wide + 1) as f32) * (1.4 - far).min(1.0));
                }
            }
        }
    }
}

/// A tower of loudspeaker: the cone jumps out on the beat.
fn speaker(f: &mut Frame, x: i32, y: i32, r: i32, kick: f32, struck: f32, colour: u32) {
    if kick > 0.0 || struck > 0.0 {
        f.glow(x, y, 34, colour, kick.max(struck));
    }
    // the wave of the thump, spreading
    if kick > 0.0 {
        let ring = r + 4 + ((1.0 - kick) * 24.0) as i32;
        for i in 0..80 {
            let a = i as f32 / 80.0 * std::f32::consts::TAU;
            f.light(x + (a.cos() * ring as f32) as i32, y + (a.sin() * ring as f32) as i32, colour, kick);
        }
    }
    let grow = (kick * 2.0) as i32;
    f.rect(x - r - 3, y - r - 3, 2 * r + 7, 2 * r + 7, 0x282830);
    f.rect(x - r - 2, y - r - 2, 2 * r + 5, 2 * r + 5, 0x101014);
    f.disc(x, y, r + grow, 0x686878);
    f.disc(x, y, r - 2 + grow, 0x202028);
    f.disc(x, y, r - 5 + grow, 0x34343e);
    f.disc(x, y, 4 + grow, mix(0x90909c, colour, struck));
    f.disc(x - 1, y - 1, 1, WHITE);
    for (sx, sy) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
        f.put(x + sx, y + sy, 0xb0b0c0);
    }
}

/// Everything that lives on this table apart from what all tables have.
pub fn features(f: &mut Frame, g: &Game, cam: i32, dx: i32, t: f32) {
    let at = |x: f32, y: f32| (x.round() as i32 + dx, y.round() as i32 - cam);
    let seen = |y: i32| y > -80 && y < H as i32 + 80;
    // the follow spot on the boards
    let (sx, sy) = spot(g.world.secs);
    let (x, y) = at(sx, sy);
    if seen(y) {
        let inside = g.world.balls.iter().any(|b| (b.pos.x - sx).hypot(b.pos.y - sy) < SPOT_R);
        let r = SPOT_R as i32;
        f.glow(x, y, r + 6, if inside { AMP } else { WHITE }, if inside { 0.5 } else { 0.24 });
        for i in 0..90 {
            let a = i as f32 / 90.0 * std::f32::consts::TAU + t * 0.7;
            f.light(x + (a.cos() * SPOT_R) as i32, y + (a.sin() * SPOT_R) as i32, if inside { AMP } else { WHITE }, if i % 6 < 4 { 0.75 } else { 0.15 });
        }
    }
    let kick = f32::from(g.thump) / 18.0;
    for (i, s) in SPEAKERS.iter().enumerate() {
        let (x, y) = at(s.x, s.y);
        if seen(y) {
            speaker(f, x, y, s.r as i32, kick, f32::from(g.speaker_flash[i]) / 10.0, if i == 0 { HOT } else { VOLT });
        }
    }
    // the lamps of the truss
    let (_, y) = at(0.0, 62.0);
    if seen(y) {
        for k in 0..9 {
            let (x, y) = at(46.0 + 26.0 * k as f32, 124.0);
            let colour = [HOT, AMP, GRASS, VOLT][k % 4];
            let on = (t * 2.0) as usize % 4 == k % 4 || g.multiball && (g.frames / 4) % 2 == (k as u32) % 2;
            f.disc(x, y, 3, if on { colour } else { mix(colour, 0x000000, 0.7) });
            if on {
                f.glow(x, y, 9, colour, 0.5);
            }
        }
    }
    // the crowd under the logo raises its hands with the hype
    let heat = if g.multiball { 1.0 } else { g.hype as f32 / HYPE_FULL as f32 };
    for k in 0..17 {
        let bob = ((t * (3.0 + 6.0 * heat) + k as f32 * 1.3).sin() * (1.0 + 2.0 * heat)) as i32;
        let (x, y) = at(100.0 + 6.4 * k as f32, 582.0 - ((k * 5) % 7) as f32);
        let y = y + bob;
        if !seen(y) {
            continue;
        }
        f.disc(x, y, 3, 0x1c1420);
        f.rect(x - 4, y + 3, 9, 5, 0x1c1420);
        if (k * 7) % 17 < (heat * 17.0) as i32 {
            f.line((x - 3, y + 2), (x - 5, y - 7), 1, 0x3c2c44);
            f.disc(x - 5, y - 8, 1, [HOT, AMP, VOLT][k as usize % 3]);
        }
    }
}

/// A drum seen from above: a bumper of this table.
pub fn drum(f: &mut Frame, x: i32, y: i32, r: i32, i: usize, struck: f32) {
    let shell = [HOT, VOLT, AMP][i.min(2)];
    if struck > 0.0 {
        f.glow(x, y, 36, shell, struck);
    }
    f.disc(x, y, r + 2, 0xa0a8b8);
    f.disc(x, y, r, mix(shell, 0x000000, 0.25));
    f.disc(x, y, r - 3, mix(0xd8d0c0, 0xffffff, struck));
    for k in 0..6 {
        let a = k as f32 * std::f32::consts::TAU / 6.0;
        f.disc(x + (a.cos() * r as f32) as i32, y + (a.sin() * r as f32) as i32, 1, WHITE);
    }
    f.disc(x, y, 3 + (struck * 2.0) as i32, mix(0x908878, shell, struck));
}

/// What the concert asks for, in one line.
pub fn objective(g: &Game, lang: Lang) -> String {
    if g.multiball {
        lang.pick_owned("RAPPEL : ENCEINTES 1500", "ENCORE: SPEAKERS 1500")
    } else {
        format!("{} {}%", lang.pick("FAITES MONTER LA SALLE", "WORK UP THE CROWD"), g.hype * 100 / HYPE_FULL)
    }
}

/// The gauge of the hype, at the left edge of the screen.
pub fn gauge(f: &mut Frame, g: &Game, top: i32) {
    let heat = if g.multiball { 1.0 } else { g.hype as f32 / HYPE_FULL as f32 };
    let tall = H as i32 - top - 6;
    f.rect(0, top + 2, 6, tall + 2, 0x404050);
    f.rect(1, top + 3, 4, tall, 0x0c080c);
    let full = (heat * tall as f32) as i32;
    for k in 0..full {
        let colour = sw::ramp(&[GRASS, AMP, HOT], k as f32 / tall as f32);
        if k % 4 != 3 {
            f.rect(1, top + 2 + tall - k, 4, 1, colour);
        }
    }
}

/// The end of the concert: the stub of a ticket.
pub fn show_over(f: &mut Frame, g: &Game, lang: Lang) {
    f.rect(38, 24, 226, 133, 0x180810);
    sw::gradient(f, 41, 220, 27, 154, &[0x481020, 0x280c1c, 0x100818]);
    // the notches and the perforation of a ticket
    for y in [24, 156] {
        f.disc(222, y, 6, 0x000000);
    }
    for y in (36..148).step_by(7) {
        f.rect(222, y, 1, 3, 0x806070);
    }
    let mx = 131;
    f.logo(lang.pick("FIN", "THE END"), mx, 33, 2, DARK, |row| poster(row, 40), |_| 0);
    f.centred(&format!("{:08}", g.score), mx, 80, Font::Big, WHITE);
    f.centred(&format!("{} {}", lang.pick("RAPPELS :", "ENCORES:"), g.encores), mx, 105, Font::Small, AMP);
    f.centred(lang.pick("Merci, bonsoir !", "Thank you, good night!"), mx, 121, Font::Tiny, VOLT);
    f.centred(lang.pick("Espace : rejouer", "Space: again"), mx, 134, Font::Tiny, 0xd0a8b8);
    f.centred(lang.pick("Échap : titre", "Esc: title"), mx, 144, Font::Tiny, 0xd0a8b8);
    for k in 0..24 {
        f.rect(230 + (k * 13) % 29 % 3, 38 + k * 4, 26, 1 + (k * 7) % 3, 0xc8b0b8);
    }
}
