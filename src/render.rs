// SPDX-License-Identifier: MIT
//! The tables on the screen. This file draws Neon, in synthwave dress, and what all tables share; [`crate::space`] draws
//! Zero Odyssey and [`crate::arcade`] Zero Arcade
//! [`crate::club`] Zero Club, [`crate::legends`] Zero Legends
//! and [`crate::stage`] Zero Stage. What never moves is painted once on two 320x600 pictures: the backdrop
//! (sky, floor, halos of the neon tubes) and a layer over it (mountains, tubes, lettering). Each frame copies the 170
//! rows the camera looks at, slips the sun and the moving floor between the two, and draws the living things on top.

use crate::arcade;
use crate::club;
use crate::game::{Cue, Game, Message, Prize, Signal, BALLS, LOCKS, MESSAGE_FRAMES, MULTI};
use crate::gfx::{Font, Frame, H, W};
use crate::legends;
use crate::physics::{Vec2, FLIPPER_BASE_R, FLIPPER_TIP_R};
use crate::space;
use crate::stage;
use crate::synthwave::{self as sw, CYAN, MAGENTA, NIGHT, ORANGE, PINK, VIOLET, YELLOW};
use crate::table::{Kind, Table, TableId, BUMPERS, HEIGHT, LANE_X, MIDDLE, OUTLANE_X, PLUNGER_Y, POSTS, ROLLOVERS, SAUCER, SPINNER_X, SPINNER_Y};
use crate::tune;
use crate::Lang;
use zerostack_cardputer3d::mix;

/// Height of the score bar over the picture.
const HUD: i32 = 12;
/// Where the sky meets the floor on the table.
const HORIZON: i32 = 300;
const SUN_R: i32 = 78;

/// The colours of what all tables share, in the dress of each.
struct Look {
    /// Chevrons of the launch lane, lit and dim.
    lane: (u32, u32),
    /// Flippers at rest: edge, body, shine.
    flipper: (u32, u32, u32),
    /// The two faces of the spinner.
    spinner: (u32, u32),
    /// The running line under the score bar, and the bar behind the score.
    line: &'static [u32],
    bar: [u32; 2],
    /// Words of the score bar: label, multiplier, best score.
    words: (u32, u32, u32),
    letters: fn(i32, i32) -> u32,
}

fn look(table: TableId) -> Look {
    match table {
        TableId::Neon => Look {
            lane: (CYAN, 0x482880),
            flipper: (CYAN, 0xe01890, PINK),
            spinner: (PINK, CYAN),
            line: &[CYAN, MAGENTA, ORANGE, MAGENTA, CYAN],
            bar: [0x1c0840, 0x06010f],
            words: (PINK, CYAN, 0xa088e0),
            letters: sw::chrome,
        },
        TableId::Odyssey => Look {
            lane: (space::AMBER, 0x483018),
            flipper: (space::AMBER, 0xa82818, 0xff9060),
            spinner: (space::AMBER, space::TEAL),
            line: &[space::AMBER, space::RED, space::CREAM, space::TEAL, space::AMBER],
            bar: [0x2c1808, 0x080402],
            words: (space::AMBER, space::TEAL, 0xb0a088),
            letters: space::metal,
        },
        TableId::Arcade => Look {
            lane: (arcade::LIME, 0x184020),
            flipper: (arcade::LIME, 0x208838, 0xc0ffc0),
            spinner: (arcade::GOLD, arcade::RED),
            line: &[arcade::RED, arcade::GOLD, arcade::LIME, arcade::BLUE, arcade::PURPLE, arcade::RED],
            bar: [0x000000, 0x000000],
            words: (arcade::LIME, arcade::GOLD, 0xc0a0ff),
            letters: arcade::bands,
        },
        TableId::Club => Look {
            lane: (club::GOLD, 0x483018),
            flipper: (club::GOLD, 0x682030, 0xf0a0a8),
            spinner: (club::IVORY, club::WINE),
            line: &[club::GOLD, club::IVORY, club::GOLD, club::WINE, club::GOLD],
            bar: [0x281408, 0x0c0604],
            words: (club::GOLD, club::JADE, 0xc8b090),
            letters: club::brass,
        },
        TableId::Legends => Look {
            lane: (legends::LEAF, 0x203818),
            flipper: (legends::GILT, 0x285830, 0xb8f090),
            spinner: (legends::GILT, legends::LEAF),
            line: &[legends::LEAF, legends::GILT, legends::RUNE, legends::GILT, legends::LEAF],
            bar: [0x0c2818, 0x020a06],
            words: (legends::GILT, legends::RUNE, 0x90b880),
            letters: legends::gilt,
        },
        TableId::Stage => Look {
            lane: (stage::AMP, 0x482008),
            flipper: (stage::WHITE, 0xb01828, 0xff9088),
            spinner: (stage::HOT, stage::VOLT),
            line: &[stage::HOT, stage::AMP, stage::GRASS, stage::VOLT, stage::HOT],
            bar: [0x280810, 0x080204],
            words: (stage::AMP, stage::VOLT, 0xc0a0b0),
            letters: stage::poster,
        },
    }
}

#[derive(Clone, Copy)]
struct Spark {
    pos: (f32, f32),
    vel: (f32, f32),
    life: f32,
    colour: u32,
}

#[derive(Clone, Copy)]
struct Popup {
    pos: (f32, f32),
    value: u32,
    age: u32,
}

/// A ring that grows from a blow.
#[derive(Clone, Copy)]
struct Wave {
    pos: (f32, f32),
    colour: u32,
    reach: f32,
    age: u32,
}

/// Lightning between two bumpers struck one after the other.
#[derive(Clone, Copy)]
struct Bolt {
    from: (f32, f32),
    to: (f32, f32),
    age: u32,
}

const WAVE_FRAMES: u32 = 24;
/// Frames between two flashes of the whole screen, at the least: fewer than three a second.
const FLASH_GAP: u32 = 22;
const FLASH_FRAMES: u32 = 12;
const WARP_FRAMES: u32 = 36;

#[derive(Default)]
struct Effects {
    sparks: Vec<Spark>,
    popups: Vec<Popup>,
    waves: Vec<Wave>,
    bolts: Vec<Bolt>,
    /// Colour, strength and frames left.
    flash: Option<(u32, f32, u32)>,
    flashed_at: Option<u32>,
    /// Frames left of the glow down each side of the screen.
    sides: [(u32, u32); 2],
    /// Frames left of the torn picture.
    glitch: u32,
    /// Frames left of the beam of the kickback.
    beam: u32,
    /// Frames left of the red tide rising from the drain.
    tide: u32,
    /// Frames left of the stars stretching.
    warp: u32,
    /// Frames since the game ended.
    ended: u32,
    /// The last bumper struck, and when.
    last_bumper: Option<(usize, u32)>,
}

pub struct Painter {
    pub table: TableId,
    back: Frame,
    /// The whole table, small; made when first asked for.
    small: Option<Frame>,
    /// Nothing written over the table.
    bare: bool,
    front: Frame,
    /// The last places of each ball, for its trail.
    trails: [[(i32, i32); 9]; MULTI as usize],
    fx: Effects,
    frames: u32,
    dice: u32,
    /// No flashes of the whole screen, no torn picture.
    pub calm: bool,
}

/// The colour of the tubes of the walls, cyan up in the sky and magenta down on the floor.
fn wall_colour(y: f32) -> u32 {
    sw::ramp(&[CYAN, CYAN, 0x7078ff, MAGENTA, MAGENTA], y / HEIGHT)
}

fn backdrop(table: &Table) -> Frame {
    let h = HEIGHT as i32;
    let mx = MIDDLE as i32;
    let mut b = Frame::new(W as i32, h);
    sw::gradient(&mut b, 0, 320, 0, HORIZON, &[NIGHT, 0x10052e, 0x240a4a, 0x4a0e62, 0x8c1a6c]);
    sw::gradient(&mut b, 0, 320, HORIZON, h, &[0x3c0a52, 0x1c0638, 0x10042a, 0x0a0220, 0x14042c]);
    sw::stars(&mut b, 150, 10, 300, 20, 220, 0.0);
    // the halo of the sun, and its light on the floor
    b.glow(mx, HORIZON - 30, 128, 0xff2880, 0.30);
    sw::rays(&mut b, mx, HORIZON, h, 9, LANE_X as i32, 46, MAGENTA, 0.42);
    for x in 9..LANE_X as i32 {
        b.light(x, HORIZON, PINK, 0.9);
        b.light(x, HORIZON + 1, MAGENTA, 0.5);
    }
    // outside the arch and the walls is night
    for x in 0..W as i32 {
        let k = (x as f32 - 160.0) / 152.0;
        let top = if k.abs() < 1.0 { 156.0 - 140.0 * (1.0 - k * k).sqrt() } else { 156.0 };
        b.rect(x, 0, 1, top as i32, 0x030108);
    }
    for x in [0, 312] {
        b.rect(x, 156, 8, h - 156, 0x030108);
    }
    sw::stars(&mut b, 40, 0, 320, 0, 70, 1.0);
    // the launch lane
    sw::gradient(&mut b, LANE_X as i32 + 1, 311 - LANE_X as i32, 165, h, &[0x12052e, 0x06020f]);
    // the halos of the tubes
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::halo(&mut b, s.a, s.b, 9.0, wall_colour((s.a.1 + s.b.1) / 2.0), 0.55),
            Kind::Sling(_) => sw::halo(&mut b, s.a, s.b, 10.0, ORANGE, 0.65),
            _ => {}
        }
    }
    for (i, bumper) in BUMPERS.iter().enumerate() {
        b.glow(bumper.x as i32, bumper.y as i32, 30, [MAGENTA, CYAN, VIOLET][i], 0.45);
    }
    b
}

fn front(table: &Table) -> Frame {
    let h = HEIGHT as i32;
    let mx = MIDDLE as i32;
    let mut f = Frame::new(W as i32, h);
    sw::mountains(&mut f, &[(9, 20), (30, 44), (47, 22), (62, 31), (84, 6), (96, 0)], HORIZON, VIOLET);
    sw::mountains(&mut f, &[(206, 0), (220, 12), (240, 36), (256, 20), (273, 40), (LANE_X as i32, 17)], HORIZON, VIOLET);
    // the name on the floor, in chrome
    f.logo("ZERO", mx, 345, 2, 0x501068, |row| mix(sw::chrome(row, 40), NIGHT, 0.22), |_| 0);
    f.logo("FLIPPER", mx, 399, 2, 0x501068, |row| mix(sw::chrome(row, 40), NIGHT, 0.22), |_| 0);
    f.centred("OUTRUN THE DRAIN", mx, 445, Font::Tiny, 0x9860d0);
    for i in 0..3 {
        let y = 481 - i * 9;
        f.line((mx - 7, y), (mx, y - 7), 1, mix(NIGHT, CYAN, 0.35 + i as f32 * 0.2));
        f.line((mx, y - 7), (mx + 7, y), 1, mix(NIGHT, CYAN, 0.35 + i as f32 * 0.2));
    }
    f.centred("DRAIN", mx, 588, Font::Tiny, 0xd04080);
    // the sling bodies, with their stripes
    for m in [false, true] {
        let p = |x: f32, y: i32| ((if m { 2.0 * MIDDLE - x } else { x }) as i32, y);
        f.triangle([p(56.0, 450), p(56.0, 500), p(82.0, 514)], 0x22084a);
        for k in 1..5 {
            f.line(p(57.0, 452 + k * 11), p(57.0 + k as f32 * 5.0, 452 + k * 13), 1, 0x6a1c9c);
        }
    }
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::tube(&mut f, s.a, s.b, wall_colour((s.a.1 + s.b.1) / 2.0)),
            Kind::Sling(_) => sw::tube(&mut f, s.a, s.b, ORANGE),
            Kind::Gate => f.line((s.a.0 as i32, s.a.1 as i32), (s.b.0 as i32, s.b.1 as i32), 1, 0x8878c0),
            Kind::Target(_) => {}
        }
    }
    // the cup of the saucer, the posts of the spinner, the mouth of the kickback
    let (x, y, r) = (SAUCER.x as i32, SAUCER.y as i32, SAUCER.r as i32);
    f.disc(x, y, r + 3, VIOLET);
    f.disc(x, y, r + 1, 0x05010e);
    f.centred("LOCK", x + 1, y - 22, Font::Tiny, 0x9860d0);
    for x in [SPINNER_X.0 as i32, SPINNER_X.1 as i32] {
        f.disc(x, SPINNER_Y as i32, 2, 0xc8c0e8);
    }
    for p in POSTS {
        let (x, y, r) = (p.x as i32, p.y as i32, p.r as i32);
        f.disc(x, y, r + 1, MAGENTA);
        f.disc(x, y, r - 1, 0x2a0a4c);
        f.disc(x - 1, y - 1, 1, 0xffffff);
    }
    f
}

/// The great announcements, in chrome across the screen; the others go in a small card.
fn banner_of(m: Message, lang: Lang) -> Option<(String, u32)> {
    if let Message::Level(n) = m {
        return Some((format!("{} {n}", lang.pick("NIVEAU", "LEVEL")), arcade::LIME));
    }
    let (text, colour) = match m {
        Message::Multiball => (lang.pick("MULTIBILLE !", "MULTIBALL!"), CYAN),
        Message::Jackpot => ("JACKPOT !", YELLOW),
        Message::SuperJackpot => ("SUPER JACKPOT", MAGENTA),
        Message::SkillShot => (lang.pick("BIEN VISÉ !", "SKILL SHOT!"), 0x70ff90),
        Message::Tilt => ("TILT", 0xff2030),
        Message::Act(2) => (lang.pick("ACTE II", "ACT II"), space::AMBER),
        Message::Act(_) => (lang.pick("ACTE III", "ACT III"), space::AMBER),
        Message::Finale => (lang.pick("LE FINAL !", "THE FINALE!"), space::RED),
        Message::ToTheBar => (lang.pick("AU BAR !", "TO THE BAR!"), club::JADE),
        Message::Jam => ("JAM SESSION", club::GOLD),
        Message::Solo => (lang.pick("SOLO !", "SOLO !"), club::JADE),
        Message::Encore => (lang.pick("RAPPEL !", "ENCORE!"), stage::AMP),
        Message::Wake => (lang.pick("LE DRAGON !", "THE DRAGON!"), legends::FIRE),
        Message::Hoard => (lang.pick("LE TRÉSOR !", "THE HOARD!"), legends::GILT),
        Message::Victory => (lang.pick("VICTOIRE !", "VICTORY!"), space::TEAL),
        _ => return None,
    };
    Some((text.to_owned(), colour))
}

fn text_of(m: Message, lang: Lang) -> String {
    match m {
        Message::Saved => lang.pick_owned("BILLE SAUVÉE !", "BALL SAVED!"),
        Message::Lost(0) => lang.pick_owned("BILLE PERDUE", "BALL LOST"),
        Message::Lost(bonus) => format!("{}  BONUS {bonus}", lang.pick("BILLE PERDUE", "BALL LOST")),
        Message::Multiplier => lang.pick_owned("MULTIPLICATEUR +1", "MULTIPLIER UP"),
        Message::Lock(n) => format!("{} {n}/{LOCKS}", lang.pick("BILLE VERROUILLÉE", "BALL LOCKED")),
        Message::Kickback => lang.pick_owned("RENVOI RÉARMÉ", "KICKBACK LIT"),
        Message::Warning => lang.pick_owned("ATTENTION AU TILT", "TILT WARNING"),
        Message::CoreOpen => lang.pick_owned("BOUCLIERS ABATTUS !", "SHIELDS DOWN!"),
        Message::Docked => lang.pick_owned("AMARRAGE", "DOCKED"),
        Message::Spotlight => lang.pick_owned("EN PLEINE LUMIÈRE", "IN THE SPOTLIGHT"),
        Message::Wish => lang.pick_owned("LE PUITS ÉCLAIRE UNE RUNE", "THE WELL LIGHTS A RUNE"),
        Message::Scratch => lang.pick_owned("TOURNÉE : LE DISQUE REPART À L'ENVERS", "A ROUND: THE RECORD TURNS BACK"),
        Message::Prize(Prize::Points(p)) => format!("{} : {p}", lang.pick("SURPRISE", "SURPRISE")),
        Message::Prize(Prize::Multiplier) => lang.pick_owned("SURPRISE : MULTIPLICATEUR +1", "SURPRISE: MULTIPLIER UP"),
        Message::Prize(Prize::Kickback) => lang.pick_owned("SURPRISE : RENVOI RÉARMÉ", "SURPRISE: KICKBACK LIT"),
        Message::Prize(Prize::Bomb) => lang.pick_owned("SURPRISE : BOMBE !", "SURPRISE: BOMB!"),
        _ => banner_of(m, lang).map_or_else(String::new, |b| b.0),
    }
}

/// A smoked pane with neon edges, for messages.
fn card(f: &mut Frame, lines: &[(&str, Font, u32)], y: i32, t: f32) {
    let w = lines.iter().map(|(s, font, _)| font.width(s)).max().unwrap_or(0) + 26;
    let h: i32 = lines.iter().map(|(_, font, _)| font.height() + 2).sum::<i32>() + 10;
    let x = MIDDLE as i32 - w / 2;
    f.veil(x, y, w, h, NIGHT, 0.82);
    for i in 0..w {
        let k = (i as f32 / w as f32 + t * 0.5).fract();
        let c = sw::ramp(&[CYAN, MAGENTA, YELLOW, CYAN], k);
        f.rect(x + i, y, 1, 1, c);
        f.rect(x + w - 1 - i, y + h - 1, 1, 1, c);
        for d in 1..4 {
            f.light(x + i, y - d, c, 0.4 / d as f32);
            f.light(x + w - 1 - i, y + h - 1 + d, c, 0.4 / d as f32);
        }
    }
    f.rect(x, y, 1, h, MAGENTA);
    f.rect(x + w - 1, y, 1, h, CYAN);
    let mut at = y + 6;
    for (s, font, c) in lines {
        f.centred(s, MIDDLE as i32, at, *font, *c);
        at += font.height() + 2;
    }
}

impl Painter {
    pub fn new(table: &Table) -> Painter {
        let (back, front) = match table.id {
            TableId::Neon => (backdrop(table), front(table)),
            TableId::Odyssey => (space::backdrop(table), space::front(table)),
            TableId::Arcade => (arcade::backdrop(table), arcade::front(table)),
            TableId::Club => (club::backdrop(table), club::front(table)),
            TableId::Legends => (legends::backdrop(table), legends::front(table)),
            TableId::Stage => (stage::backdrop(table), stage::front(table)),
        };
        Painter {
            table: table.id,
            back,
            front,
            small: None,
            bare: false,
            trails: [[(-99, -99); 9]; MULTI as usize],
            fx: Effects::default(),
            frames: 0,
            dice: 0x5eed,
            calm: false,
        }
    }

    /// The whole table at a quarter of its size, 80x150.
    pub fn miniature(&mut self) -> &Frame {
        if self.small.is_none() {
            let mut g = Game::on(self.table);
            // a moment with nothing blinking over the picture
            g.frames = 50;
            let mut view = Frame::new(W as i32, H as i32);
            let mut whole = Frame::new(W as i32, HEIGHT as i32);
            self.bare = true;
            let rows = H as i32 - HUD - 1;
            for k in 0..4 {
                let top = (k * rows - HUD - 1).min(HEIGHT as i32 - H as i32);
                g.camera.y = top as f32;
                self.draw(&mut view, &g, Lang::En, 0, false);
                for y in HUD + 1..H as i32 {
                    for x in 0..W as i32 {
                        whole.put(x, top + y, view.at(x, y).unwrap_or(0));
                    }
                }
            }
            self.bare = false;
            let mut small = Frame::new(W as i32 / 4, HEIGHT as i32 / 4);
            for y in 0..HEIGHT as i32 / 4 {
                for x in 0..W as i32 / 4 {
                    let mut sum = [0u32; 3];
                    for (dx, dy) in (0..4).flat_map(|a| (0..4).map(move |b| (a, b))) {
                        let c = whole.at(4 * x + dx, 4 * y + dy).unwrap_or(0);
                        for (s, shift) in sum.iter_mut().zip([16, 8, 0]) {
                            *s += c >> shift & 255;
                        }
                    }
                    // a little brighter, or thin lines would be lost
                    let [r, g, b] = sum.map(|s| (s / 12).min(255));
                    small.put(x, y, r << 16 | g << 8 | b);
                }
            }
            self.small = Some(small);
        }
        self.small.get_or_insert_with(|| Frame::new(1, 1))
    }

    fn random(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice % 1000) as f32 / 1000.0
    }

    fn burst(&mut self, pos: (f32, f32), count: u32, speed: f32, colour: u32) {
        for _ in 0..count {
            let (angle, v) = (self.random() * std::f32::consts::TAU, speed * (0.35 + 0.65 * self.random()));
            let life = 0.25 + 0.35 * self.random();
            self.fx.sparks.push(Spark { pos, vel: (angle.cos() * v, angle.sin() * v), life, colour });
        }
        let over = self.fx.sparks.len().saturating_sub(260);
        self.fx.sparks.drain(..over);
    }

    fn wave(&mut self, pos: (f32, f32), reach: f32, colour: u32) {
        self.fx.waves.push(Wave { pos, colour, reach, age: 0 });
    }

    fn flash(&mut self, colour: u32, strength: f32) {
        if !self.calm && self.fx.flashed_at.is_none_or(|at| self.frames.saturating_sub(at) >= FLASH_GAP) {
            (self.fx.flash, self.fx.flashed_at) = (Some((colour, strength.min(0.5), FLASH_FRAMES)), Some(self.frames));
        }
    }

    fn glitch(&mut self, frames: u32) {
        if !self.calm {
            self.fx.glitch = frames;
        }
    }

    /// Forgets a game that is over when another starts.
    fn sync(&mut self, g: &Game) {
        if g.frames < self.frames {
            self.fx = Effects::default();
            self.trails = [[(-99, -99); 9]; MULTI as usize];
            self.frames = g.frames;
        }
    }

    /// Starts the effects of something that happened.
    pub fn react(&mut self, s: &Signal, g: &Game) {
        self.sync(g);
        let at = (s.at.x, s.at.y);
        let middle = (MIDDLE, g.camera.y + 80.0);
        match s.cue {
            Cue::Knock => self.burst(at, 4, 60.0, 0xc0e0ff),
            Cue::Bumper(i) => {
                let colour = [MAGENTA, CYAN, YELLOW][i.min(2)];
                self.burst(at, 14, 130.0, colour);
                self.wave(at, 34.0, colour);
                // two bumpers within half a second: lightning between them
                if let Some((other, when)) = self.fx.last_bumper {
                    if other != i && g.frames.saturating_sub(when) < 32 {
                        let from = g.world.table.bumpers[other];
                        self.fx.bolts.push(Bolt { from: (from.x, from.y), to: at, age: 0 });
                        self.flash(colour, 0.22);
                    }
                }
                self.fx.last_bumper = Some((i, g.frames));
            }
            Cue::Sling(i) => {
                self.burst(at, 12, 120.0, ORANGE);
                self.wave(at, 22.0, ORANGE);
                self.fx.sides[i.min(1)] = (ORANGE, 18);
            }
            Cue::Target => {
                self.burst(at, 18, 120.0, YELLOW);
                self.wave(at, 26.0, YELLOW);
                self.flash(YELLOW, 0.2);
                self.fx.sides[usize::from(at.0 > MIDDLE)] = (YELLOW, 20);
            }
            Cue::Lamp => {
                self.burst(at, 12, 80.0, CYAN);
                self.wave(at, 20.0, CYAN);
            }
            Cue::Spin => self.burst(at, 3, 90.0, PINK),
            Cue::Saucer => {
                self.wave(at, 52.0, VIOLET);
                self.burst(at, 22, 90.0, VIOLET);
                self.flash(VIOLET, 0.35);
            }
            Cue::Eject => {
                self.wave(at, 40.0, CYAN);
                self.burst(at, 20, 160.0, CYAN);
            }
            Cue::Multiball => {
                self.flash(0xffffff, 0.5);
                self.glitch(24);
                for k in 0..6 {
                    self.burst((50.0 + 40.0 * k as f32, middle.1 + (k % 2) as f32 * 40.0 - 20.0), 16, 170.0, [MAGENTA, CYAN, YELLOW][k % 3]);
                }
            }
            Cue::Jackpot | Cue::SuperJackpot => {
                self.flash(PINK, 0.5);
                self.wave(at, 90.0, YELLOW);
                self.wave(middle, 150.0, MAGENTA);
                for k in 0..7 {
                    self.burst((46.0 + 36.0 * k as f32, middle.1 - 30.0 + (k * 23 % 60) as f32), 18, 180.0, [MAGENTA, CYAN, YELLOW, ORANGE, PINK][k % 5]);
                }
            }
            Cue::SkillShot | Cue::Multiplier => {
                self.flash(CYAN, 0.35);
                for (x, y) in ROLLOVERS {
                    self.burst((x, y), 14, 110.0, 0x70ff90);
                }
            }
            Cue::Combo(n) => {
                self.wave(at, 30.0 + 6.0 * n as f32, PINK);
                self.fx.sides = [(PINK, 24); 2];
            }
            Cue::Kickback => {
                self.fx.beam = 24;
                self.flash(0x60ff90, 0.35);
                self.burst(at, 30, 170.0, 0x70ff90);
            }
            Cue::Nudge | Cue::Warning => {
                self.fx.sides = [(if s.cue == Cue::Nudge { CYAN } else { 0xff3030 }, 14); 2];
                self.glitch(5);
            }
            Cue::Tilt => {
                self.flash(0xff1020, 0.5);
                self.glitch(60);
            }
            Cue::Launch => {
                self.burst((at.0, at.1 + 8.0), 14, 90.0, CYAN);
                self.fx.sides[1] = (CYAN, 22);
            }
            Cue::Lost | Cue::Over => {
                self.fx.tide = 40;
                self.glitch(14);
                self.burst(at, 20, 120.0, 0xff4060);
            }
            Cue::Saved => {
                self.fx.tide = 20;
                self.burst(at, 16, 120.0, 0x70ff90);
            }
            Cue::Ship => {
                self.burst(at, 40, 180.0, space::AMBER);
                self.wave(at, 46.0, space::RED);
                self.flash(space::AMBER, 0.2);
            }
            Cue::Shield => {
                self.burst(at, 26, 150.0, space::TEAL);
                self.wave(at, 30.0, space::TEAL);
                self.flash(space::TEAL, 0.25);
            }
            Cue::Core => {
                self.burst(at, 18, 140.0, space::RED);
                self.wave(at, 44.0, space::AMBER);
            }
            Cue::Jump => {
                self.fx.warp = WARP_FRAMES;
                let out = g.world.table.warps.first().map_or(at, |h| h.exit);
                self.wave(at, 36.0, 0x60a0ff);
                self.wave(out, 40.0, 0x60a0ff);
                self.burst(out, 24, 150.0, 0x80c0ff);
            }
            Cue::Act => {
                self.fx.sides = [(space::AMBER, 40); 2];
                self.flash(space::AMBER, 0.3);
            }
            Cue::Brick => {
                let colour = [arcade::RED, arcade::GOLD, arcade::LIME][((at.1 - 168.0) / 11.0).clamp(0.0, 2.0) as usize];
                self.burst(at, 12, 130.0, colour);
                self.wave(at, 14.0, colour);
            }
            Cue::Warp => {
                let out = g.world.table.warps.iter().find(|w| w.mouth.x == at.0).map_or(at, |w| w.exit);
                self.wave(at, 30.0, arcade::PURPLE);
                self.wave(out, 42.0, arcade::PURPLE);
                self.burst(out, 26, 150.0, arcade::PURPLE);
                self.fx.sides[usize::from(out.0 > MIDDLE)] = (arcade::PURPLE, 24);
            }
            Cue::Prize => {
                self.burst(at, 30, 130.0, arcade::GOLD);
                self.wave(at, 56.0, arcade::GOLD);
                self.flash(arcade::GOLD, 0.3);
            }
            Cue::Level => {
                self.flash(0xffffff, 0.45);
                self.glitch(20);
                for k in 0..8 {
                    self.burst((50.0 + 29.0 * k as f32, 180.0), 16, 190.0, [arcade::RED, arcade::GOLD, arcade::LIME, arcade::BLUE][k % 4]);
                }
            }
            Cue::Key(i) => {
                let (x, y) = crate::table::key(i);
                self.wave((x, y), 18.0, club::GOLD);
                self.burst((x, y), 7, 70.0, club::IVORY);
            }
            Cue::Solo => {
                self.wave(at, 60.0, club::JADE);
                self.burst(at, 26, 150.0, club::JADE);
                self.fx.sides = [(club::JADE, 26); 2];
            }
            Cue::Jam => {
                self.flash(club::GOLD, 0.45);
                for (x, y) in (0..crate::table::KEYS).map(crate::table::key) {
                    self.burst((x, y), 12, 150.0, club::GOLD);
                }
            }
            Cue::Scratch => {
                self.wave(at, 44.0, club::GOLD);
                self.burst(at, 18, 110.0, club::WINE);
                if let Some(r) = g.world.table.record {
                    self.wave((r.x, r.y), r.r, club::IVORY);
                }
                self.glitch(8);
            }
            Cue::Stone(_) => {
                self.wave(at, 20.0, legends::RUNE);
                self.burst(at, 9, 90.0, legends::RUNE);
            }
            Cue::Wake => {
                self.flash(legends::FIRE, 0.45);
                self.glitch(16);
                for (x, y) in crate::table::STONES.map(|s| (s.x, s.y)) {
                    self.wave((x, y), 34.0, legends::RUNE);
                }
                self.fx.sides = [(legends::FIRE, 30); 2];
            }
            Cue::Wound => {
                self.flash(legends::FIRE, 0.25);
                self.wave(at, 40.0, legends::FIRE);
                self.burst(at, 22, 170.0, legends::LEAF);
            }
            Cue::Slain => {
                self.flash(0xffffff, 0.5);
                self.glitch(24);
                for k in 0..6 {
                    self.burst((at.0 - 60.0 + 24.0 * k as f32, at.1), 18, 200.0, legends::GILT);
                }
                self.wave(at, 90.0, legends::GILT);
            }
            Cue::Breath => self.fx.sides = [(legends::FIRE, 24); 2],
            Cue::Well => {
                self.wave(at, 26.0, legends::MOON);
                self.wave(at, 44.0, legends::RUNE);
                self.burst(at, 18, 110.0, legends::MOON);
            }
            Cue::Speaker(i) => {
                let colour = if i == 0 { stage::HOT } else { stage::VOLT };
                self.wave(at, 38.0, colour);
                self.burst(at, 14, 140.0, colour);
            }
            Cue::Spot => {
                self.wave(at, 30.0, stage::AMP);
                self.burst(at, 20, 120.0, stage::WHITE);
            }
            Cue::Encore => {
                self.flash(stage::WHITE, 0.5);
                self.glitch(22);
                for k in 0..8 {
                    self.burst((52.0 + 29.0 * k as f32, 260.0), 16, 200.0, [stage::HOT, stage::AMP, stage::GRASS, stage::VOLT][k % 4]);
                }
                self.fx.sides = [(stage::AMP, 34); 2];
            }
            Cue::Backstage => {
                self.wave(at, 40.0, stage::AMP);
                self.burst(at, 20, 130.0, stage::AMP);
            }
            Cue::Thump | Cue::Flipper | Cue::Lock | Cue::MultiballOver => {}
        }
        if s.points > 0 && !matches!(s.cue, Cue::Spin | Cue::Over | Cue::Lost | Cue::Prize) {
            let y = if matches!(s.cue, Cue::Combo(_) | Cue::Multiplier) { at.1 - 30.0 } else { at.1 - 16.0 };
            self.fx.popups.push(Popup { pos: (at.0.clamp(30.0, 270.0), y), value: s.points, age: 0 });
        }
    }

    /// Moves the effects on by the frames played since the last picture.
    fn age(&mut self, g: &Game) {
        self.sync(g);
        let passed = g.frames.saturating_sub(self.frames).min(6);
        self.frames = g.frames;
        let dt = passed as f32 / 60.0;
        let fx = &mut self.fx;
        for s in &mut fx.sparks {
            s.pos = (s.pos.0 + s.vel.0 * dt, s.pos.1 + s.vel.1 * dt);
            s.vel = (s.vel.0 * (1.0 - 2.0 * dt), s.vel.1 * (1.0 - 2.0 * dt) + 160.0 * dt);
            s.life -= dt;
        }
        fx.sparks.retain(|s| s.life > 0.0);
        fx.popups.iter_mut().for_each(|p| p.age += passed);
        fx.popups.retain(|p| p.age < 40);
        fx.waves.iter_mut().for_each(|w| w.age += passed);
        fx.waves.retain(|w| w.age < WAVE_FRAMES);
        fx.bolts.iter_mut().for_each(|b| b.age += passed);
        fx.bolts.retain(|b| b.age < 12);
        fx.flash = fx.flash.and_then(|(c, k, left)| (left > passed).then(|| (c, k, left - passed)));
        for side in &mut fx.sides {
            side.1 = side.1.saturating_sub(passed);
        }
        for left in [&mut fx.glitch, &mut fx.beam, &mut fx.tide, &mut fx.warp] {
            *left = left.saturating_sub(passed);
        }
        fx.ended = if g.over { fx.ended + passed } else { 0 };
    }

    pub fn draw(&mut self, f: &mut Frame, g: &Game, lang: Lang, high: u32, paused: bool) {
        self.age(g);
        let t = g.frames as f32 / 60.0;
        // the scenery moves 20 times a second: enough for the eye, and fewer rows to send to the panel
        let slow = (g.frames / 3 * 3) as f32 / 60.0;
        let beat = (slow * tune::BPM / 60.0).fract();
        let cam = g.camera.y.round() as i32;
        let dx = if g.shake > 0 { [2, -2, 1, -1][g.frames as usize % 4] } else { 0 };
        let mx = MIDDLE as i32 + dx;
        f.window(&self.back, cam, dx);
        let neon = self.table == TableId::Neon;
        let dress = look(self.table);
        // each table has its own height of sun: none at all on Odyssey
        let sun_y = if neon { HORIZON - 34 - cam } else { -999 };
        match self.table {
            TableId::Neon => {}
            TableId::Odyssey => space::sky(f, g, cam, dx, slow),
            TableId::Arcade => arcade::sky(f, g, cam, dx, slow),
            TableId::Club => club::sky(f, g, cam, dx, slow),
            TableId::Legends => legends::sky(f, g, cam, dx, slow),
            TableId::Stage => stage::sky(f, g, cam, dx, slow),
        }
        // multiball: the sun throws turning rays
        if g.multiball && sun_y > -130 {
            for k in 0..12 {
                let a = slow * 1.4 + k as f32 * std::f32::consts::TAU / 12.0;
                for r in (SUN_R + 6..170).step_by(2) {
                    let (x, y) = (mx + (a.cos() * r as f32) as i32, sun_y + (a.sin() * r as f32) as i32);
                    if x > 9 && x < LANE_X as i32 && y < HORIZON - cam {
                        let colour = if k % 2 == 0 { CYAN } else { MAGENTA };
                        f.light(x, y, colour, 0.45 * (1.0 - r as f32 / 170.0) + 0.08);
                        f.light(x + 1, y, colour, 0.2);
                    }
                }
            }
        }
        if neon && cam < HORIZON {
            let pulse = if g.multiball { 0.8 + 0.2 * (1.0 - beat) } else { 0.62 };
            sw::sun(f, mx, sun_y, SUN_R, HORIZON - cam, slow, pulse);
        }
        if neon && cam + H as i32 > HORIZON {
            let grid = if g.tilted {
                0xff1020
            } else if g.multiball {
                [MAGENTA, CYAN, YELLOW, VIOLET][(slow * tune::BPM / 60.0) as usize % 4]
            } else {
                MAGENTA
            };
            let speed = if g.multiball { 2.0 } else { 1.0 };
            sw::bars(f, HORIZON, HEIGHT as i32, cam, 9 + dx, LANE_X as i32 + dx, 13, slow * speed * tune::BPM / 60.0, grid, 0.34 + 0.2 * (1.0 - beat));
        }
        f.overlay(&self.front, cam, dx);
        let at = |x: f32, y: f32| (x.round() as i32 + dx, y.round() as i32 - cam);
        let seen = |y: i32| y > -60 && y < H as i32 + 60;

        // chevrons of the launch lane, running up
        for i in 0..9 {
            let (x, y) = at(303.0, 210.0 + i as f32 * 40.0);
            if seen(y) {
                let lit = (i + g.frames / 5) % 9 < 2;
                let (bright, dim) = dress.lane;
                let c = if lit { bright } else { dim };
                f.line((x - 5, y), (x, y - 7), 1, c);
                f.line((x, y - 7), (x + 5, y), 1, c);
                if lit {
                    f.glow(x, y - 4, 8, bright, 0.4);
                }
            }
        }
        // rollover lamps Z E R O
        for (i, &(x, y)) in ROLLOVERS.iter().enumerate() {
            let (x, y) = at(x, y);
            if !seen(y) {
                continue;
            }
            let colour = [CYAN, PINK, YELLOW, 0x70ff90][i];
            if g.skill == Some(i) && g.frames % 20 < 12 && !g.lamps[i] {
                f.glow(x, y, 19, 0x70ff90, 0.9);
                f.disc(x, y, 8, 0xffffff);
                f.text(&"ZERO"[i..i + 1], x - 2, y - 4, Font::Small, NIGHT);
            } else if g.lamps[i] {
                f.glow(x, y, 17, colour, 0.75 + 0.25 * (t * 8.0 + i as f32).sin());
                f.disc(x, y, 8, colour);
                f.text(&"ZERO"[i..i + 1], x - 2, y - 4, Font::Small, NIGHT);
            } else {
                f.disc(x, y, 8, mix(NIGHT, colour, 0.5));
                f.disc(x, y, 7, 0x16072e);
                f.text(&"ZERO"[i..i + 1], x - 2, y - 4, Font::Small, mix(NIGHT, colour, 0.75));
            }
        }
        // drop targets and slings
        for s in &g.world.table.segments {
            if let Kind::Target(i) = s.kind {
                let (x, y) = at(s.a.0, s.a.1);
                let h = (s.b.1 - s.a.1) as i32;
                if seen(y) && !g.world.targets_down[i] {
                    f.glow(x, y + h / 2, 12, YELLOW, 0.35);
                    f.rect(x - 3, y, 7, h, ORANGE);
                    f.rect(x - 2, y + 1, 5, h - 2, YELLOW);
                    f.rect(x - 2, y + 1 + ((g.frames / 2 + i as u32 * 5) % (h as u32 + 20)).min(h as u32 - 3) as i32, 5, 1, 0xffffff);
                } else if seen(y) {
                    f.rect(x - 1, y, 3, h, 0x301450);
                }
            }
            if let Kind::Sling(i) = s.kind {
                if g.sling_flash[i] > 0 {
                    let (a, b) = (at(s.a.0, s.a.1), at(s.b.0, s.b.1));
                    sw::halo(f, (a.0 as f32, a.1 as f32), (b.0 as f32, b.1 as f32), 15.0, YELLOW, f32::from(g.sling_flash[i]) / 8.0);
                    f.line(a, b, 5, 0xffffe0);
                }
            }
        }
        // the saucer: a vortex, with a lamp for each lock
        let (x, y) = at(SAUCER.x, SAUCER.y);
        if neon && seen(y) {
            let holding = g.world.balls.iter().any(|b| b.held > 0);
            let hot = holding || g.multiball;
            f.glow(x, y, if hot { 30 } else { 18 }, if g.multiball { MAGENTA } else { VIOLET }, if hot { 0.6 + 0.4 * (1.0 - (t * 4.0).fract()) } else { 0.4 });
            for k in 0..14 {
                let turn = (t * if hot { 2.4 } else { 0.8 } + k as f32 / 14.0).fract();
                let (a, r) = (k as f32 * 2.4 + t * if hot { 9.0 } else { 3.0 }, (1.0 - turn) * 15.0);
                f.light(x + (a.cos() * r) as i32, y + (a.sin() * r) as i32, if k % 2 == 0 { CYAN } else { PINK }, turn);
            }
            for i in 0..LOCKS {
                let lit = i < g.locks || g.multiball && g.frames % 16 < 8;
                f.disc(x - 4 + 8 * i as i32, y + 18, 2, if lit { YELLOW } else { 0x3c1860 });
            }
        }
        // the spinner: a blade seen turning
        let span = g.world.table.spinner_x;
        let (x, y) = at((span.0 + span.1) / 2.0, g.world.table.spinner_y);
        if seen(y) {
            let turn = (g.spin_angle * std::f32::consts::PI).cos();
            let half = 1 + (turn.abs() * 7.0) as i32;
            if g.spin > 0.0 {
                f.glow(x, y, 26, dress.spinner.0, (g.spin / 16.0).min(0.8));
            }
            f.rect(x - 13, y - half, 27, 2 * half, if turn > 0.0 { dress.spinner.0 } else { dress.spinner.1 });
            f.rect(x - 13, y - half, 27, 1, 0xffffff);
            f.rect(x - 15, y, 31, 1, 0xc8c0e8);
        }
        // the kickback, in the left outlane
        let (x, y) = at(OUTLANE_X, 562.0);
        if g.world.kickback && seen(y) {
            let k = 0.5 + 0.5 * (t * 5.0).sin();
            f.glow(x, y - 6, 14, 0x40ff80, 0.4 + 0.5 * k);
            for i in 0..2 {
                f.line((x - 6, y - i * 7), (x, y - 7 - i * 7), 1, 0x80ffb0);
                f.line((x, y - 7 - i * 7), (x + 6, y - i * 7), 1, 0x80ffb0);
            }
        }
        if self.fx.beam > 0 {
            let k = self.fx.beam as f32 / 24.0;
            for yy in 0..(580 - cam).min(H as i32) {
                for d in -9i32..=9 {
                    f.light(OUTLANE_X as i32 + dx + d, yy, if d.abs() < 2 { 0xffffff } else { 0x40ff90 }, k * (1.0 - d.abs() as f32 / 10.0));
                }
            }
        }
        // lightning between bumpers
        let bolts: Vec<Bolt> = self.fx.bolts.clone();
        for b in bolts {
            let (a, z) = (at(b.from.0, b.from.1), at(b.to.0, b.to.1));
            let mut last = a;
            for i in 1..=7 {
                let k = i as f32 / 7.0;
                let jitter = if i < 7 { 14.0 } else { 0.0 };
                let next = (
                    a.0 + ((z.0 - a.0) as f32 * k + (self.random() - 0.5) * jitter) as i32,
                    a.1 + ((z.1 - a.1) as f32 * k + (self.random() - 0.5) * jitter) as i32,
                );
                sw::halo(f, (last.0 as f32, last.1 as f32), (next.0 as f32, next.1 as f32), 6.0, CYAN, 0.7 * (1.0 - b.age as f32 / 12.0));
                f.line(last, next, 1, 0xffffff);
                last = next;
            }
        }
        // pop bumpers: neon rings around a pulsing core, and a shock wave when struck
        for (i, b) in g.world.table.bumpers.iter().enumerate() {
            let (x, y) = at(b.x, b.y);
            if !seen(y) {
                continue;
            }
            let struck = f32::from(g.bumper_flash[i]) / 8.0;
            match self.table {
                TableId::Neon => {}
                TableId::Odyssey => {
                    space::moon(f, x, y, b.r as i32, i, struck, t);
                    continue;
                }
                TableId::Arcade => {
                    arcade::button(f, x, y, b.r as i32, i, struck);
                    continue;
                }
                TableId::Club => {
                    club::cymbal(f, x, y, b.r as i32, i, struck, g.frames);
                    continue;
                }
                TableId::Legends => {
                    legends::toadstool(f, x, y, b.r as i32, i, struck);
                    continue;
                }
                TableId::Stage => {
                    stage::drum(f, x, y, b.r as i32, i, struck);
                    continue;
                }
            }
            let colour = [MAGENTA, CYAN, VIOLET][i];
            let struck = f32::from(g.bumper_flash[i]) / 8.0;
            let r = b.r as i32 + (struck * 2.5) as i32;
            if struck > 0.0 {
                f.glow(x, y, 40, colour, struck);
            }
            f.disc(x, y, r, if struck > 0.6 { 0xffffff } else { colour });
            f.disc(x, y, r - 3, 0x14052c);
            f.disc(x, y, r - 5, mix(colour, 0xffffff, struck));
            f.disc(x, y, r - 7, 0x14052c);
            f.glow(x, y, r - 5, YELLOW, 0.5 + 0.5 * (1.0 - beat));
            f.disc(x, y, 2, 0xffffff);
            for k in 0..8 {
                let a = t * (2.0 + i as f32 * 0.4) + k as f32 * std::f32::consts::FRAC_PI_4;
                f.put(x + (a.cos() * (r - 1) as f32).round() as i32, y + (a.sin() * (r - 1) as f32).round() as i32, 0xffffff);
            }
        }
        match self.table {
            TableId::Neon => {}
            TableId::Odyssey => space::features(f, g, cam, dx, t),
            TableId::Arcade => arcade::features(f, g, cam, dx, t),
            TableId::Club => club::features(f, g, cam, dx, t),
            TableId::Legends => legends::features(f, g, cam, dx, t),
            TableId::Stage => stage::features(f, g, cam, dx, t),
        }
        // the plunger, its spring and the power gauge
        let pull = (g.charge * 11.0) as i32;
        let (px, py) = at(303.0, PLUNGER_Y);
        f.rect(px - 7, py + pull, 15, 2, CYAN);
        f.rect(px - 7, py + pull + 2, 15, 2, 0x1c60a0);
        for k in 0..5 {
            let y = py + pull + 5 + k * (20 - pull) / 5;
            f.line((px - 5, y), (px + 5, y + 2), 1, PINK);
        }
        if g.charge > 0.0 {
            f.glow(px, py + pull, 16, CYAN, g.charge);
            for k in 0..12 {
                let lit = (k as f32) < g.charge * 12.0;
                let c = sw::ramp(&[CYAN, VIOLET, MAGENTA, ORANGE, YELLOW], k as f32 / 11.0);
                f.rect(px - 27, py - 6 - k * 5, 9, 3, if lit { c } else { mix(NIGHT, c, 0.25) });
                if lit {
                    f.glow(px - 23, py - 5 - k * 5, 7, c, 0.35);
                }
            }
        }
        // flippers: dark glass edged with neon
        for (which, flipper) in g.world.flippers.iter().enumerate() {
            let (a, b): (Vec2, Vec2) = (flipper.pivot, flipper.tip());
            let body = |f: &mut Frame, grow: f32, colour: u32| {
                for k in 0..=24 {
                    let k = k as f32 / 24.0;
                    let p = a + (b - a) * k;
                    let (x, y) = at(p.x, p.y);
                    f.disc(x, y, (FLIPPER_BASE_R + (FLIPPER_TIP_R - FLIPPER_BASE_R) * k + grow).round() as i32, colour);
                }
            };
            let (from, to) = (at(a.x, a.y), at(b.x, b.y));
            // a ball in its funnel: an upper flipper calls
            let funnel = which.checked_sub(2).and_then(|i| g.world.table.funnels.get(i));
            let coming = funnel.is_some_and(|z| g.world.balls.iter().any(|b| b.pos.x > z.0 && b.pos.x < z.1 && b.pos.y > z.2 && b.pos.y < z.3));
            if !seen(from.1) {
                continue;
            }
            // cyan at rest, gold when raised
            let (rest, core, shine) = dress.flipper;
            let edge = if flipper.held { YELLOW } else { rest };
            if coming {
                f.glow((from.0 + to.0) / 2, (from.1 + to.1) / 2, 34, YELLOW, if g.frames % 10 < 5 { 0.8 } else { 0.35 });
            }
            sw::halo(f, (from.0 as f32, from.1 as f32), (to.0 as f32, to.1 as f32), 12.0, edge, if flipper.held { 0.75 } else { 0.4 });
            body(f, 1.0, edge);
            body(f, -0.3, core);
            f.line((from.0, from.1 - 1), (to.0, to.1 - 1), 1, shine);
            f.disc(from.0, from.1, 2, 0xffffff);
        }
        // the balls: chrome spheres that mirror the sunset, with trails of light
        if !g.over {
            for (n, ball) in g.world.balls.iter().enumerate().take(MULTI as usize) {
                let p = ball.pos;
                let here = (p.x.round() as i32, p.y.round() as i32);
                self.trails[n].rotate_right(1);
                self.trails[n][0] = here;
                if ball.vel.len() > 220.0 {
                    for (i, &(x, y)) in self.trails[n].iter().enumerate().skip(1).rev() {
                        let far = (x - here.0).abs() + (y - here.1).abs();
                        if far > 3 && far < 130 {
                            let k = 1.0 - i as f32 / 9.0;
                            let tail = if g.multiball { [YELLOW, ORANGE, MAGENTA] } else { [CYAN, VIOLET, MAGENTA] };
                            f.glow(x + dx, y - cam, 3 + (k * 4.0) as i32, sw::ramp(&tail, i as f32 / 8.0), 0.8 * k);
                        }
                    }
                }
                let (x, y) = at(p.x, p.y);
                // a ball out of sight is pointed at from the edge
                if y < HUD || y > H as i32 + 4 {
                    let (edge, way) = if y < HUD { (HUD + 5, -1) } else { (H as i32 - 4, 1) };
                    f.glow(x, edge, 9, YELLOW, 0.8);
                    f.triangle([(x - 4, edge - 3 * way), (x + 4, edge - 3 * way), (x, edge + 3 * way)], YELLOW);
                    continue;
                }
                f.glow(x, y, 11, 0xc0e0ff, 0.45);
                f.disc(x, y, 6, 0x05010e);
                for (dy, half) in [(-4, 2), (-3, 3), (-2, 4), (-1, 4), (0, 4), (1, 4), (2, 4), (3, 3), (4, 2)] {
                    f.rect(x - half, y + dy, 2 * half + 1, 1, sw::ramp(&[0xffffff, 0xb0ecff, 0x5878e0, 0x38106c, 0xff50a8, 0xffd080], (dy + 4) as f32 / 8.0));
                }
                f.rect(x - 2, y - 3, 2, 2, 0xffffff);
            }
        }
        // shock waves, sparks and points
        for w in &self.fx.waves {
            let k = w.age as f32 / WAVE_FRAMES as f32;
            let (x, y) = at(w.pos.0, w.pos.1);
            let r = 6.0 + w.reach * (1.0 - (1.0 - k) * (1.0 - k));
            let steps = (r * 5.0) as i32;
            for i in 0..steps {
                let a = i as f32 / steps as f32 * std::f32::consts::TAU;
                f.light(x + (a.cos() * r) as i32, y + (a.sin() * r) as i32, w.colour, 1.0 - k);
                f.light(x + (a.cos() * (r - 1.5)) as i32, y + (a.sin() * (r - 1.5)) as i32, 0xffffff, (1.0 - k) * 0.5);
            }
        }
        for s in &self.fx.sparks {
            let (x, y) = at(s.pos.0, s.pos.1);
            let k = (s.life * 3.0).min(1.0);
            f.light(x, y, 0xffffff, k);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                f.light(x + dx, y + dy, s.colour, k);
            }
            let tail = at(s.pos.0 - s.vel.0 * 0.03, s.pos.1 - s.vel.1 * 0.03);
            f.light(tail.0, tail.1, s.colour, k);
        }
        for p in &self.fx.popups {
            let (x, y) = at(p.pos.0, p.pos.1 - p.age as f32 * 0.5);
            if p.age < 30 || p.age % 4 < 2 {
                f.centred(&p.value.to_string(), x, y, if p.value >= 5_000 { Font::Big } else { Font::Small }, if p.age % 8 < 4 { YELLOW } else { 0xffffff });
            }
        }
        // the glow down the sides, the tide of the drain, the flash
        for (i, &(colour, left)) in self.fx.sides.iter().enumerate() {
            if left > 0 {
                for d in 0..22 {
                    let k = (1.0 - d as f32 / 22.0).powi(2) * (left as f32 / 18.0).min(1.0);
                    let x = if i == 0 { d } else { W as i32 - 1 - d };
                    for y in HUD..H as i32 {
                        f.light(x, y, colour, k);
                    }
                }
            }
        }
        if self.fx.tide > 0 {
            let rise = (self.fx.tide as f32 / 40.0 * 54.0) as i32;
            for i in 0..rise {
                let y = H as i32 - 1 - i;
                for x in 0..W as i32 {
                    f.light(x, y, 0xff1848, 0.75 * (1.0 - i as f32 / rise as f32));
                }
            }
        }
        if let Some((colour, k, left)) = self.fx.flash {
            f.veil(0, HUD, W as i32, H as i32 - HUD, colour, k * left as f32 / FLASH_FRAMES as f32);
        }

        if self.fx.warp > 0 && !self.calm {
            space::warp(f, self.fx.warp, WARP_FRAMES);
        }
        if self.bare {
            return;
        }
        // the score bar
        sw::gradient(f, 0, W as i32, 0, HUD, &dress.bar);
        for x in 0..W as i32 {
            let c = sw::ramp(dress.line, (x as f32 / 320.0 + t * 0.25).fract());
            f.rect(x, HUD, 1, 1, c);
            f.light(x, HUD + 1, c, 0.5);
            f.light(x, HUD + 2, c, 0.2);
        }
        // the words of the bar: label, multiplier, best score
        let (label, times, best) = dress.words;
        let score = format!("{:08}", g.score);
        f.text(&score, 5, 2, Font::Small, 0x58104c);
        f.text(&score, 4, 1, Font::Small, YELLOW);
        f.text(&format!("x{}", g.multiplier), 58, 1, Font::Small, times);
        let balls = lang.pick("BILLE", "BALL");
        f.text(balls, 82, 1, Font::Small, label);
        let after = 86 + Font::Small.width(balls);
        for i in 0..BALLS {
            let x = after + i as i32 * 8;
            let left = i + g.ball <= BALLS && !g.over;
            f.disc(x + 2, 5, 2, if left { 0xd8f4ff } else { 0x30184c });
        }
        if g.multiball {
            f.text(lang.pick("MULTIBILLE", "MULTIBALL"), 150, 1, Font::Small, if g.frames % 20 < 10 { YELLOW } else { MAGENTA });
        } else if g.saving() && g.frames % 20 < 12 {
            f.text(lang.pick("SAUVEUR", "SAVER"), 156, 1, Font::Small, 0x70ffa0);
        }
        let record = format!("HI {high:08}");
        f.text(&record, W as i32 - 4 - Font::Small.width(&record), 1, Font::Small, best);
        // where the camera looks on the whole table
        f.rect(W as i32 - 3, HUD + 4, 2, H as i32 - HUD - 6, 0x201040);
        let span = (H as i32 - HUD - 6) as f32 / HEIGHT;
        f.rect(W as i32 - 3, HUD + 4 + (g.camera.y * span) as i32, 2, (H as f32 * span) as i32, CYAN);

        // what the table asks for, under the score
        let objective = match self.table {
            TableId::Neon => None,
            TableId::Odyssey => Some(space::objective(g, lang)),
            TableId::Arcade => Some(arcade::objective(g, lang)),
            TableId::Club => Some(club::objective(g, lang)),
            TableId::Legends => Some(legends::objective(g, lang)),
            TableId::Stage => {
                stage::gauge(f, g, HUD);
                Some(stage::objective(g, lang))
            }
        };
        if let Some(line) = objective.filter(|_| !g.over) {
            let w = Font::Tiny.width(&line) + 10;
            f.veil(MIDDLE as i32 - w / 2, HUD + 3, w, 10, 0x000000, 0.7);
            f.centred(&line, MIDDLE as i32, HUD + 4, Font::Tiny, if g.film.finale && g.frames % 20 < 10 { space::RED } else { space::CREAM });
        }
        let banner = g.message.and_then(|(m, left)| banner_of(m, lang).map(|b| (b, left)));
        if self.fx.glitch > 0 {
            for k in 0..6 {
                let y = HUD + 2 + ((self.random() * (H as i32 - HUD - 8) as f32) as i32);
                let shift = ((self.random() - 0.5) * 34.0) as i32;
                for yy in y..y + 2 + k % 3 {
                    let row: Vec<u32> = (0..W as i32).map(|x| f.at(x, yy).unwrap_or(0)).collect();
                    for x in 0..W as i32 {
                        f.put(x, yy, row[(x - shift).rem_euclid(W as i32) as usize]);
                    }
                    for x in 0..W as i32 {
                        f.light(x, yy, if k % 2 == 0 { CYAN } else { MAGENTA }, 0.16);
                    }
                }
            }
        }
        if paused {
            card(
                f,
                &[
                    ("PAUSE", Font::Big, 0xffffff),
                    (lang.pick("P : reprendre   H : aide   Échap : titre", "P: resume   H: help   Esc: title"), Font::Tiny, CYAN),
                ],
                62,
                t,
            );
        } else if g.over && self.table == TableId::Odyssey {
            space::credits(f, g, lang, self.fx.ended);
        } else if g.over && self.table == TableId::Arcade {
            arcade::over(f, g, lang, self.fx.ended);
        } else if g.over && self.table == TableId::Club {
            club::last_call(f, g, lang);
        } else if g.over && self.table == TableId::Legends {
            legends::the_end(f, g, lang);
        } else if g.over && self.table == TableId::Stage {
            stage::show_over(f, g, lang);
        } else if g.over {
            card(
                f,
                &[
                    ("GAME OVER", Font::Big, PINK),
                    (&format!("{:08}", g.score), Font::Big, YELLOW),
                    (lang.pick("Espace : rejouer   Échap : titre", "Space: again   Esc: title"), Font::Tiny, CYAN),
                ],
                50,
                t,
            );
        } else if let Some(((text, colour), left)) = banner {
            announce(f, &text, colour, dress.letters, MESSAGE_FRAMES.saturating_sub(left), left, t);
        } else if let Some((m, _)) = g.message.filter(|(m, left)| !matches!(m, Message::Prize(_)) || *left <= MESSAGE_FRAMES - arcade::REEL_FRAMES) {
            card(f, &[(&text_of(m, lang), Font::Small, 0xffffff)], 34, t);
        } else if g.ready() && g.charge == 0.0 && g.frames % 60 < 42 {
            card(f, &[(lang.pick("MAINTENEZ ESPACE, PUIS LÂCHEZ", "HOLD SPACE, THEN LET GO"), Font::Tiny, 0xffffff)], 34, t);
        }
    }
}

/// Great chrome letters that rush in from the sides, hold, and leave upwards, over a smoked band with running lights.
#[allow(clippy::too_many_arguments)]
fn announce(f: &mut Frame, text: &str, colour: u32, letters: fn(i32, i32) -> u32, age: u32, left: u32, t: f32) {
    let arrive = (age as f32 / 14.0).min(1.0);
    let leave = 1.0 - (left as f32 / 14.0).min(1.0);
    let scale = if Font::Big.width(text) * 3 < 290 { 3 } else { 2 };
    let tall = Font::Big.height() * scale;
    let y = 74 - tall / 2 - (leave * 120.0) as i32;
    let half = (arrive * (tall / 2 + 9) as f32) as i32;
    let mid = y + tall / 2;
    f.veil(0, mid - half, W as i32, 2 * half, NIGHT, 0.7);
    for x in 0..W as i32 {
        let on = (x + (t * 90.0) as i32).rem_euclid(24) < 12;
        for edge in [mid - half, mid + half] {
            f.rect(x, edge, 1, 2, if on { colour } else { 0x401060 });
        }
    }
    let rush = ((1.0 - arrive).powi(2) * 340.0) as i32;
    f.logo(
        text,
        160 + rush,
        y,
        scale,
        colour,
        |row| letters((row + (t * 40.0) as i32).rem_euclid(tall), tall),
        |i| ((t * 9.0 + i as f32 * 0.7).sin() * 2.0) as i32,
    );
    if arrive >= 1.0 {
        sw::glint(f, 30 + ((t * 240.0) as i32).rem_euclid(260), y + 6, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::vec2;
    use crate::table::Table;

    fn signal(cue: Cue, points: u32) -> Signal {
        Signal { cue, at: vec2(102.0, 164.0), points }
    }

    #[test]
    fn a_blow_throws_effects_that_fade_and_a_new_game_starts_clean() {
        let mut g = Game::new();
        let mut p = Painter::new(&g.world.table);
        let mut f = Frame::new(W as i32, H as i32);
        g.frames = 10;
        p.draw(&mut f, &g, Lang::En, 0, false);
        p.react(&signal(Cue::Bumper(0), 100), &g);
        p.react(&signal(Cue::Bumper(1), 100), &g);
        assert!(!p.fx.sparks.is_empty() && p.fx.popups.len() == 2 && p.fx.bolts.len() == 1 && p.fx.flash.is_some());
        // the same picture again (pause) moves nothing
        let seen = (p.fx.sparks.len(), p.fx.popups[0].age);
        p.draw(&mut f, &g, Lang::En, 0, true);
        assert_eq!((p.fx.sparks.len(), p.fx.popups[0].age), seen);
        for _ in 0..90 {
            g.frames += 1;
            p.draw(&mut f, &g, Lang::En, 0, false);
        }
        assert!(p.fx.sparks.is_empty() && p.fx.popups.is_empty() && p.fx.waves.is_empty() && p.fx.flash.is_none());
        p.react(&signal(Cue::Tilt, 0), &g);
        p.draw(&mut f, &Game::new(), Lang::En, 0, false);
        assert!(p.fx.glitch == 0 && p.fx.sparks.is_empty());
    }

    #[test]
    fn flashes_are_rare_and_none_when_calm() {
        let mut g = Game::new();
        let mut p = Painter::new(&g.world.table);
        let mut f = Frame::new(W as i32, H as i32);
        let mut flashes = 0;
        for _ in 0..600 {
            g.frames += 1;
            p.draw(&mut f, &g, Lang::En, 0, false);
            let before = p.fx.flashed_at;
            p.react(&signal(Cue::SuperJackpot, 1), &g);
            flashes += u32::from(p.fx.flashed_at != before);
        }
        assert!(flashes <= 10 * 3, "{flashes}");
        p.calm = true;
        p.fx = Effects::default();
        p.react(&signal(Cue::Tilt, 0), &g);
        assert!(p.fx.flash.is_none() && p.fx.glitch == 0);
    }

    #[test]
    fn every_table_is_drawn_whole_and_small_and_differs_from_the_others() {
        let pictures = crate::table::TABLES.map(|id| {
            let mut p = Painter::new(&Table::of(id));
            let small = p.miniature().clone();
            assert_eq!(small.pixels().len(), 80 * 150);
            assert!(small.pixels().iter().filter(|v| **v != 0).count() > 6000);
            small
        });
        for (a, b) in (0..pictures.len()).flat_map(|a| (0..a).map(move |b| (a, b))) {
            let same = pictures[a].pixels().iter().zip(pictures[b].pixels()).filter(|(a, b)| a == b).count();
            assert!(same < 80 * 150 / 3, "{a} {b} {same}");
        }
    }

    #[test]
    fn the_announcements_fit_the_screen() {
        for lang in [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh] {
            for m in [
                Message::Multiball,
                Message::Jackpot,
                Message::SuperJackpot,
                Message::SkillShot,
                Message::Tilt,
                Message::Act(2),
                Message::Act(3),
                Message::Finale,
                Message::Victory,
                Message::Level(99),
                Message::Jam,
                Message::Solo,
                Message::ToTheBar,
                Message::Wake,
                Message::Hoard,
                Message::Encore,
            ] {
                let (text, _) = banner_of(m, lang).unwrap();
                assert!(Font::Big.width(&text) * 2 <= 300, "{text}");
            }
            for m in [
                Message::Lost(9_999_999),
                Message::Lock(2),
                Message::Warning,
                Message::CoreOpen,
                Message::Prize(Prize::Multiplier),
                Message::Prize(Prize::Kickback),
                Message::Scratch,
                Message::Wish,
                Message::Spotlight,
            ] {
                assert!(Font::Small.width(&text_of(m, lang)) <= 270);
            }
        }
    }
}
