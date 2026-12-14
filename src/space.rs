// SPDX-License-Identifier: MIT
//! Zero Odyssey on the screen: a space opera in a picture house. A ringed planet behind drifting stars, hull plates for
//! walls, the bulbs of a marquee along the arch, film perforations down the sides; over it the moons, the fortress and
//! its turning shields, the squadron, the beam of the bay and the mouth of the hyperspace. All of it drawn by code, and
//! all of it our own: nothing is taken from any film.

use crate::game::Game;
use crate::gfx::{Font, Frame, H, W};
use crate::synthwave::{self as sw};
use crate::table::{ship, Kind, Table, HEIGHT, LANE_X, MIDDLE, SHIELDS, SHIPS};
use crate::Lang;
use zerostack_cardputer3d::mix;

pub const AMBER: u32 = 0xffb040;
pub const TEAL: u32 = 0x38d8d0;
pub const RED: u32 = 0xff4030;
pub const CREAM: u32 = 0xfff0d0;
const STEEL: u32 = 0x7890a8;
const DEEP: u32 = 0x03060f;
const PLANET: (i32, i32, i32) = (151, 384, 66);

/// Bronze above, a hard horizon, cold steel below.
pub fn metal(row: i32, height: i32) -> u32 {
    let k = row as f32 / height as f32;
    if k < 0.52 {
        sw::ramp(&[0x804018, 0xffa040, 0xffe0a0, 0xffffff], k / 0.52)
    } else if k < 0.58 {
        0x281008
    } else {
        sw::ramp(&[0x105060, 0x38c0c0, 0xa0f0f0, 0xffffff], (k - 0.58) / 0.42)
    }
}

fn planet(f: &mut Frame) {
    let (cx, cy, r) = PLANET;
    f.glow(cx, cy, r + 26, 0xff7030, 0.22);
    // the far half of the ring, the globe, then the near half
    let ring = |f: &mut Frame, near: bool| {
        for i in 0..720 {
            let a = i as f32 / 720.0 * std::f32::consts::TAU;
            if (a.sin() > 0.0) != near {
                continue;
            }
            for (k, radius) in [(0.5, 94.0), (0.8, 100.0), (0.65, 104.0), (0.3, 112.0)] {
                let (x, y) = (a.cos() * radius, a.sin() * radius * 0.24 - a.cos() * radius * 0.16);
                f.light(cx + x as i32, cy + y as i32, 0xd8b890, k * 0.55);
            }
        }
    };
    ring(f, false);
    for y in -r..=r {
        for x in -r..=r {
            let (u, v) = (x as f32 / r as f32, y as f32 / r as f32);
            if u * u + v * v > 1.0 {
                continue;
            }
            let z = (1.0 - u * u - v * v).sqrt();
            let sun = (z * 0.55 - u * 0.65 - v * 0.5).clamp(0.0, 1.0);
            let band = ((v * 9.0 + u * 2.5 + (u * 7.0).sin() * 0.5).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let ground = sw::ramp(&[0x702818, 0xc86830, 0x90482c, 0xe8a060], band);
            // kept dim: the ball must stay the brightest thing
            f.put(cx + x, cy + y, mix(0x070a18, ground, 0.08 + 0.5 * sun));
        }
    }
    ring(f, true);
}

pub fn backdrop(table: &Table) -> Frame {
    let h = HEIGHT as i32;
    let mut b = Frame::new(W as i32, h);
    sw::gradient(&mut b, 0, 320, 0, h, &[0x02040c, 0x061226, 0x0a1c30, 0x120c22, 0x08040e]);
    for (x, y, r, c, k) in
        [(60, 110, 90, TEAL, 0.14), (250, 250, 100, 0x8040c0, 0.16), (40, 340, 80, 0xff6030, 0.10), (200, 60, 70, 0x4060ff, 0.12), (150, 540, 110, TEAL, 0.07)]
    {
        b.glow(x, y, r, c, k);
    }
    sw::stars(&mut b, 220, 10, 280, 14, 560, 0.0);
    planet(&mut b);
    // outside the arch and the walls: the black of the picture house
    for x in 0..W as i32 {
        let k = (x as f32 - 160.0) / 152.0;
        let top = if k.abs() < 1.0 { 156.0 - 140.0 * (1.0 - k * k).sqrt() } else { 156.0 };
        b.rect(x, 0, 1, top as i32, 0x120306);
    }
    for x in [0, 312] {
        b.rect(x, 156, 8, h - 156, 0x0c0a08);
        // the perforations of a film
        for y in (160..h).step_by(12) {
            b.rect(x + 2, y, 4, 6, 0x584830);
        }
    }
    sw::gradient(&mut b, LANE_X as i32 + 1, 311 - LANE_X as i32, 165, h, &[0x14100c, 0x060404]);
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::halo(&mut b, s.a, s.b, 7.0, TEAL, 0.30),
            Kind::Sling(_) => sw::halo(&mut b, s.a, s.b, 10.0, RED, 0.6),
            _ => {}
        }
    }
    for (i, m) in table.bumpers.iter().enumerate() {
        b.glow(m.x as i32, m.y as i32, 28, [AMBER, TEAL, RED][i], 0.3);
    }
    b
}

pub fn front(table: &Table) -> Frame {
    let mut f = Frame::new(W as i32, HEIGHT as i32);
    let mx = MIDDLE as i32;
    f.logo("ZERO", mx, 354, 2, 0x201008, |row| mix(metal(row, 40), DEEP, 0.3), |_| 0);
    f.logo("ODYSSEY", mx, 406, 2, 0x201008, |row| mix(metal(row, 40), DEEP, 0.3), |_| 0);
    f.centred("A PINBALL PICTURE", mx, 452, Font::Tiny, 0xb08850);
    // a clapper board over the drain
    f.rect(mx - 13, 474, 27, 15, 0x202830);
    f.rect(mx - 13, 468, 27, 5, 0xc8c0b0);
    for k in 0..4 {
        f.line((mx - 12 + k * 7, 472), (mx - 8 + k * 7, 468), 2, 0x101010);
    }
    f.centred("TAKE 1", mx + 1, 478, Font::Tiny, 0xb0a890);
    f.centred("VOID", mx, 588, Font::Tiny, 0xa05040);
    for m in [false, true] {
        let p = |x: f32, y: i32| ((if m { 2.0 * MIDDLE - x } else { x }) as i32, y);
        f.triangle([p(56.0, 450), p(56.0, 500), p(82.0, 514)], 0x2c0c0c);
        for k in 1..5 {
            f.line(p(57.0, 452 + k * 11), p(57.0 + k as f32 * 5.0, 452 + k * 13), 1, 0x802818);
        }
    }
    for s in &table.segments {
        let (a, b) = ((s.a.0.round() as i32, s.a.1.round() as i32), (s.b.0.round() as i32, s.b.1.round() as i32));
        match s.kind {
            Kind::Wall => {
                f.line(a, b, 3, STEEL);
                f.line(a, b, 1, 0xe0f4ff);
            }
            Kind::Sling(_) => sw::tube(&mut f, s.a, s.b, RED),
            Kind::Gate => f.line(a, b, 1, 0x887860),
            Kind::Target(_) => {}
        }
    }
    // rivets where the long plates join
    for s in table.segments.iter().filter(|s| s.kind == Kind::Wall && (s.a.0 - s.b.0).hypot(s.a.1 - s.b.1) > 25.0) {
        for (x, y) in [s.a, s.b] {
            f.disc(x.round() as i32, y.round() as i32, 2, AMBER);
        }
    }
    let bay = table.saucer;
    f.disc(bay.x as i32, bay.y as i32, bay.r as i32 + 3, 0xa87830);
    f.disc(bay.x as i32, bay.y as i32, bay.r as i32 + 1, 0x020308);
    f.centred("DOCK", bay.x as i32 - 2, bay.y as i32 - 24, Font::Tiny, 0xc8a060);
    for x in [table.spinner_x.0 as i32 - 3, table.spinner_x.1 as i32 + 3] {
        f.disc(x, table.spinner_y as i32, 2, CREAM);
    }
    for p in table.posts {
        let (x, y, r) = (p.x as i32, p.y as i32, p.r as i32);
        f.disc(x, y, r + 1, AMBER);
        f.disc(x, y, r - 1, 0x302010);
        f.disc(x - 1, y - 1, 1, 0xffffff);
    }
    f
}

/// What moves behind the walls: stars falling slowly towards the player, and the red alert of the finale.
pub fn sky(f: &mut Frame, g: &Game, cam: i32, dx: i32, slow: f32) {
    let rush = if g.film.finale { 3.0 } else { 1.0 };
    for i in 0..46u32 {
        let r = i.wrapping_add(11).wrapping_mul(2_654_435_761);
        let near = 1 + i % 3;
        let x = 10 + (r >> 9) as i32 % 282;
        let y = ((r >> 3) as i32 % 600 + (slow * rush * 14.0 * near as f32) as i32).rem_euclid(600) - cam;
        if y >= 0 && y < H as i32 {
            for k in 0..near as i32 {
                f.light(x + dx, y - k, if i % 5 == 0 { AMBER } else { 0xc0e8ff }, 0.5 - 0.14 * k as f32);
            }
        }
    }
    if g.film.finale {
        let k = 0.2 + 0.25 * (slow * 6.0).sin().abs();
        for d in 0..16 {
            for y in 0..H as i32 {
                let fade = k * (1.0 - d as f32 / 16.0);
                f.light(9 + d + dx, y, RED, fade);
                f.light(LANE_X as i32 - 1 - d + dx, y, RED, fade);
            }
        }
    }
}

fn arrow(f: &mut Frame, x: i32, y: i32, way: i32, on: bool) {
    if on {
        f.glow(x, y, 10, AMBER, 0.7);
    }
    let c = if on { CREAM } else { 0x705020 };
    for k in [0, 6] {
        f.line((x - 5, y + k * way), (x, y + (k - 5) * way), 1, c);
        f.line((x, y + (k - 5) * way), (x + 5, y + k * way), 1, c);
    }
}

/// Everything that lives on this table apart from what all tables have.
pub fn features(f: &mut Frame, g: &Game, cam: i32, dx: i32, t: f32) {
    let table = &g.world.table;
    let at = |x: f32, y: f32| (x.round() as i32 + dx, y.round() as i32 - cam);
    let seen = |y: i32| y > -70 && y < H as i32 + 70;
    let blink = g.frames % 30 < 18;
    // the bulbs of the marquee, running round the arch
    for i in 1..36 {
        let a = std::f32::consts::PI * (1.0 - i as f32 / 36.0);
        let (x, y) = at(160.0 + 156.5 * a.cos(), 156.0 - 144.5 * a.sin());
        if seen(y) {
            let lit = (i + g.frames / 6).is_multiple_of(4) || g.film.finale && g.frames % 16 < 8;
            f.disc(x, y, 1, if lit { CREAM } else { 0x805828 });
            if lit {
                f.glow(x, y, 7, AMBER, 0.6);
            }
        }
    }
    // the beam of the bay: rings closing on it
    let bay = table.saucer;
    let (x, y) = at(bay.x, bay.y);
    if seen(y) {
        let holding = g.world.balls.iter().any(|b| b.held > 0);
        for k in 0..3 {
            let turn = (t * if holding { 2.2 } else { 0.8 } + k as f32 / 3.0).fract();
            let r = table.pull * (1.0 - turn) + 8.0;
            for i in 0..48 {
                let a = i as f32 / 48.0 * std::f32::consts::TAU;
                if a.cos() * r + bay.x < LANE_X - 1.0 && i % 2 == 0 {
                    f.light(x + (a.cos() * r) as i32, y + (a.sin() * r) as i32, TEAL, 0.75 * turn);
                }
            }
        }
        f.glow(x, y, if holding { 28 } else { 15 }, TEAL, if holding { 0.9 } else { 0.4 });
    }
    // the mouth of the hyperspace and where it lets out
    for h in table.warps {
        let (x, y) = at(h.mouth.x, h.mouth.y);
        if seen(y) {
            f.glow(x, y, 20, 0x4080ff, 0.55);
            f.disc(x, y, h.mouth.r as i32 - 1, 0x020414);
            for k in 0..26 {
                let u = (k as f32 / 26.0 + t * 0.9).fract();
                let a = k as f32 * 1.7 + t * 6.0;
                let r = (1.0 - u) * 13.0;
                f.light(x + (a.cos() * r) as i32, y + (a.sin() * r) as i32, if k % 3 == 0 { 0xffffff } else { 0x60a0ff }, u);
            }
        }
        let (x, y) = at(h.exit.0, h.exit.1);
        if seen(y) {
            for i in 0..20 {
                let a = i as f32 / 20.0 * std::f32::consts::TAU + t * 2.0;
                f.light(x + (a.cos() * 9.0) as i32, y + (a.sin() * 9.0) as i32, 0x60a0ff, if i % 2 == 0 { 0.6 } else { 0.15 });
            }
        }
    }
    // the fortress: a reactor in a hexagon, behind its plates
    if let Some(fort) = table.fortress {
        let (cx, cy) = at(fort.core.x, fort.core.y);
        if seen(cy) {
            let open = g.world.shields_down == [true; SHIELDS];
            let struck = f32::from(g.core_flash) / 20.0;
            let hot = if open || g.film.finale { RED } else { AMBER };
            f.glow(cx, cy, 24 + (struck * 18.0) as i32, hot, 0.35 + 0.5 * struck + if open && blink { 0.3 } else { 0.0 });
            let corner = |k: usize, r: f32| {
                let a = t * 0.6 + k as f32 * std::f32::consts::FRAC_PI_3;
                (cx + (a.cos() * r).round() as i32, cy + (a.sin() * r).round() as i32)
            };
            let r = fort.core.r + struck * 2.0;
            for k in 0..6 {
                f.triangle([(cx, cy), corner(k, r), corner(k + 1, r)], mix(if k % 2 == 0 { hot } else { 0x802010 }, 0xffffff, struck * 0.8));
                f.line(corner(k, r), corner(k + 1, r), 1, CREAM);
            }
            f.disc(cx, cy, 3, if blink { 0xffffff } else { hot });
            for i in 0..SHIELDS {
                let plate = fort.plate(i, g.world.secs).map(|(x, y)| at(x, y));
                if g.world.shields_down[i] {
                    continue;
                }
                for w in plate.windows(2) {
                    sw::halo(f, (w[0].0 as f32, w[0].1 as f32), (w[1].0 as f32, w[1].1 as f32), 7.0, TEAL, 0.45);
                }
                for w in plate.windows(2) {
                    f.line(w[0], w[1], 3, TEAL);
                    f.line(w[0], w[1], 1, 0xe8ffff);
                }
            }
        }
    }
    if table.squadron {
        for i in 0..SHIPS {
            let ((x, y), _) = ship(i, g.world.secs);
            let (x, y) = at(x, y);
            if !seen(y) || g.world.ships_down[i] {
                continue;
            }
            f.glow(x, y, 14, [RED, AMBER, RED][i], 0.4);
            // a flying saucer: a dome, a wide rim, running lights
            f.disc(x, y - 3, 3, TEAL);
            f.disc(x - 1, y - 4, 1, 0xffffff);
            for (dy, half) in [(-2, 4), (-1, 7), (0, 8), (1, 7), (2, 4)] {
                f.rect(x - half, y + dy, 2 * half + 1, 1, sw::ramp(&[0xf0f0f8, 0xa8b0c0, 0x505868], (dy + 2) as f32 / 4.0));
            }
            for k in -1..=1 {
                let lit = (g.frames / 8 + i as u32) % 3 == (k + 1) as u32;
                f.put(x + 4 * k, y + 1, if lit { 0xffffff } else { RED });
            }
        }
    }
    // arrows towards what the story wants next
    if !g.film.finale {
        match g.film.act {
            1 => [88.0, 214.0].into_iter().for_each(|x| {
                let (x, y) = at(x, 284.0);
                arrow(f, x, y, 1, blink);
            }),
            2 => {
                let (x, y) = at(278.0, 338.0 - 8.0);
                arrow(f, x, y, 1, blink);
            }
            _ => {
                let (x, y) = at(MIDDLE, 296.0);
                arrow(f, x, y, 1, blink);
            }
        }
    }
}

/// A moon: a bumper of this table.
pub fn moon(f: &mut Frame, x: i32, y: i32, r: i32, i: usize, struck: f32, t: f32) {
    let colour = [AMBER, TEAL, RED][i.min(2)];
    if struck > 0.0 {
        f.glow(x, y, 38, colour, struck);
    }
    let r = r + (struck * 2.5) as i32;
    f.disc(x, y, r + 1, mix(colour, 0xffffff, struck));
    for k in (1..=r - 1).rev() {
        let lit = 1.0 - k as f32 / r as f32;
        f.disc(x - (r - k) / 3, y - (r - k) / 3, k, mix(mix(0x101420, colour, 0.35 + 0.5 * lit), 0xffffff, struck * 0.8));
    }
    for (dx, dy, s) in [(3, 2, 2), (-4, 4, 1), (1, -5, 1)] {
        f.disc(x + dx, y + dy, s, mix(0x101420, colour, 0.3));
    }
    // a satellite going round
    let a = t * (1.6 + i as f32 * 0.5);
    f.disc(x + (a.cos() * (r + 4) as f32) as i32, y + (a.sin() * (r + 4) as f32 * 0.45) as i32, 1, 0xffffff);
}

/// The stars stretching as the ball goes through the hyperspace; `left` of `long` frames.
pub fn warp(f: &mut Frame, left: u32, long: u32) {
    let k = left as f32 / long as f32;
    let gone = 1.0 - k;
    for i in 0..70u32 {
        let r = i.wrapping_add(3).wrapping_mul(2_654_435_761);
        let a = (r >> 8) as f32 % 628.0 / 100.0;
        let from = 14.0 + (r >> 17) as f32 % 90.0 + gone * 120.0;
        let long = 8.0 + 55.0 * (k * std::f32::consts::PI).sin();
        for s in 0..long as i32 {
            let d = from + s as f32;
            f.light(
                MIDDLE as i32 + (a.cos() * d * 1.3) as i32,
                90 + (a.sin() * d) as i32,
                if i % 4 == 0 { 0x80b0ff } else { 0xffffff },
                k.min(0.8) * s as f32 / long,
            );
        }
    }
}

const ROMAN: [&str; 3] = ["I", "II", "III"];

/// What the story asks for, in one line.
pub fn objective(g: &Game, lang: Lang) -> String {
    if g.film.finale {
        return lang.pick_owned("LE FINAL : FRAPPEZ LE COEUR !", "FINALE: HIT THE CORE!");
    }
    let act = ROMAN[usize::from(g.film.act.clamp(1, 3) - 1)];
    // Japanese and Chinese wrap the number: the first act is "第1幕"
    let word = match lang {
        Lang::Ja | Lang::Zh => "第",
        _ => lang.pick("ACTE", "ACT"),
    };
    let close = if matches!(lang, Lang::Ja | Lang::Zh) { "幕" } else { "" };
    match g.film.act {
        1 => format!("{word} {act}{close}  {} {}/{SHIPS}", lang.pick("ESCADRILLE", "SQUADRON"), g.world.ships_down.iter().filter(|d| **d).count()),
        2 => format!("{word} {act}{close}  {} {}/{}", lang.pick("SAUT HYPERSPATIAL", "HYPERSPACE JUMP"), g.film.jumps, crate::game::JUMPS),
        _ if g.world.shields_down == [true; SHIELDS] => format!("{word} {act}{close}  {}", lang.pick("LE COEUR EST NU !", "THE CORE IS BARE!")),
        _ => format!("{word} {act}{close}  {} {}/{SHIELDS}", lang.pick("BOUCLIERS", "SHIELDS"), g.world.shields_down.iter().filter(|d| **d).count()),
    }
}

/// The end of the film: the credits roll under the score. `age` in frames.
pub fn credits(f: &mut Frame, g: &Game, lang: Lang, age: u32) {
    f.veil(36, 20, 230, 138, 0x000000, 0.86);
    f.rect(36, 20, 230, 1, AMBER);
    f.rect(36, 157, 230, 1, AMBER);
    let mx = MIDDLE as i32;
    let end = lang.pick("FIN", "THE END");
    if matches!(lang, Lang::Ja | Lang::Zh) {
        // their letters are too fine for stripes of metal at this size
        f.centred(end, mx, 25, Font::Big, AMBER);
    } else {
        f.logo(end, mx, 25, 1, 0x201008, |row| metal(row, 20), |_| 0);
    }
    f.centred(&format!("{:08}", g.score), mx, 48, Font::Big, CREAM);
    let p = |fr: &str, en: &str| lang.pick_owned(fr, en);
    let lines = [
        p("UN FILM DE FLIPPER", "A PINBALL PICTURE"),
        "ZERO ODYSSEY".to_owned(),
        String::new(),
        p("AU PILOTAGE : VOUS", "AT THE CONTROLS: YOU"),
        format!("{} : {}", p("ACTES JOUÉS", "ACTS PLAYED"), g.film.acts),
        format!("{} : {}", p("FINALS GAGNÉS", "FINALES PLAYED"), g.film.episodes),
        String::new(),
        p("LA BILLE : ELLE-MÊME", "THE BALL: AS ITSELF"),
        p("AUCUNE ÉTOILE N'A SOUFFERT", "NO STAR WAS HARMED"),
        String::new(),
    ];
    let tall = lines.len() as i32 * 11;
    let (top, bottom) = (72, 139);
    let rolled = (age / 4) as i32;
    for (i, line) in lines.iter().enumerate() {
        let y = top + (i as i32 * 11 - rolled).rem_euclid(tall);
        if y >= top && y <= bottom - 8 {
            f.centred(line, mx, y, Font::Small, if i == 1 { AMBER } else { 0xd0c8b8 });
        }
    }
    f.centred(lang.pick("Espace : rejouer   Échap : titre", "Space: again   Esc: title"), mx, 145, Font::Tiny, TEAL);
}
