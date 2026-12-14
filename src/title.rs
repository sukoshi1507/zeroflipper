// SPDX-License-Identifier: MIT
//! The title, which is also the help: a striped sun setting behind wire mountains and
//! palms, a floor grid on the beat, the name in chrome, a checkered ball bouncing as on an Amiga, a card that changes
//! every four bars of [`crate::tune`], and a sine scroller.

use crate::gfx::{Font, Frame, H, W};
use crate::synthwave::{self as sw, CYAN, MAGENTA, NIGHT, VIOLET, YELLOW};
use crate::tune;
use crate::Lang;
use std::sync::OnceLock;
use zerostack_cardputer3d::demo::fx::copper;
use zerostack_cardputer3d::demo::Timeline;
use zerostack_cardputer3d::mix;

const SCENE_BARS: [u32; 4] = [4, 4, 4, 4];
pub const TIMELINE: Timeline = Timeline::new(tune::BPM, &SCENE_BARS);

/// A magenta and white checkered sphere, turning, lit from the upper left, with a rim of cyan light.
fn boing(f: &mut Frame, cx: f32, cy: f32, r: f32, turn: f32) {
    const TILT: f32 = 0.3;
    f.glow(cx as i32, cy as i32, r as i32 + 9, MAGENTA, 0.55);
    for y in (cy - r) as i32..=(cy + r) as i32 {
        for x in (cx - r) as i32..=(cx + r) as i32 {
            let (u, v) = ((x as f32 - cx) / r, (y as f32 - cy) / r);
            if u * u + v * v > 1.0 {
                continue;
            }
            let z = (1.0 - u * u - v * v).sqrt();
            let (u2, v2) = (u * TILT.cos() - v * TILT.sin(), u * TILT.sin() + v * TILT.cos());
            let lon = u2.atan2(z) + turn;
            let lat = v2.clamp(-1.0, 1.0).asin();
            let dark = ((lon * 8.0 / std::f32::consts::PI).floor() + (lat * 8.0 / std::f32::consts::PI).floor()) as i32 & 1 == 0;
            let light = (0.35 + 0.65 * (z * 0.7 - u * 0.4 - v * 0.5)).clamp(0.2, 1.0);
            f.put(x, y, mix(NIGHT, if dark { 0xff2098 } else { 0xf0f4ff }, light));
            if z < 0.45 && u + v > 0.0 {
                f.light(x, y, CYAN, (0.45 - z) * 1.6);
            }
        }
    }
}

fn card_lines(scene: usize, lang: Lang, high: u32, sensor: bool) -> Vec<(String, u32)> {
    let p = |fr: &str, en: &str| lang.pick_owned(fr, en);
    match scene {
        0 => vec![
            (p("ZEROSTACK PRÉSENTE", "ZEROSTACK PRESENTS"), 0xffffff),
            (p("un flipper pour CardputerZero", "a pinball for the CardputerZero"), 0x80e8ff),
            (format!("{} {high:08}", p("MEILLEUR SCORE", "HIGH SCORE")), 0xffe060),
            (p("Z / M : choisir la table", "Z / M: choose the table"), 0xff80c0),
        ],
        1 => vec![
            (p("Raquettes : Z à gauche, M à droite", "Flippers: Z on the left, M right"), 0xffffff),
            (p("Espace : tenir, puis lâcher la bille", "Space: hold, then launch the ball"), 0xffe060),
            (p("B secouer  P pause  S son  F flashs", "B nudge  P pause  S sound  F flashes"), 0x80e8ff),
            // the sensor is only spoken of where there is one
            if sensor {
                (p("T morceau  G genre  I coups réels", "T piece  G genre  I real knocks"), 0xff80c0)
            } else {
                (p("T autre morceau  G genre musical", "T another piece  G kind of music"), 0xff80c0)
            },
        ],
        2 => vec![
            (p("Lettres Z-E-R-O : multiplicateur", "Z-E-R-O letters: multiplier"), 0xffffff),
            (p("Trou et tourniquet : une lettre", "Hole and spinner: one letter"), 0x80e8ff),
            (p("Lettre qui clignote : tir d'adresse", "Blinking letter: skill shot"), 0x80ff90),
            (p("Six cibles à terre : jackpot", "All six targets down: jackpot"), 0xffe060),
        ],
        _ => vec![
            (p("Trou de gauche 2 fois : MULTIBILLE", "Left hole twice: MULTIBALL"), 0xffe060),
            (p("En multibille : super jackpot", "During multiball: super jackpot"), 0xff80c0),
            (p("Cibles de gauche : renvoi réarmé", "Left targets: kickback lit again"), 0x80ff90),
            (p("Enchaînez les tirs : combos", "Chain your shots: combos"), 0xffffff),
        ],
    }
}

/// Where the sky meets the floor on the title.
const GROUND: i32 = 112;

/// What never moves on the title, painted once: the sky with the ground under it, and the mountains on their own layer.
fn still() -> &'static (Frame, Frame) {
    static STILL: OnceLock<(Frame, Frame)> = OnceLock::new();
    STILL.get_or_init(|| {
        let (mut back, mut ridges) = (Frame::new(W as i32, H as i32), Frame::new(W as i32, H as i32));
        sw::gradient(&mut back, 0, W as i32, 0, GROUND, &[NIGHT, 0x12062e, 0x2c0a50, 0x601068, 0xa82070]);
        sw::gradient(&mut back, 0, W as i32, GROUND, H as i32, &[0x46085c, 0x14032c, 0x07010f]);
        sw::rays(&mut back, 160, GROUND, 156, 0, W as i32, 62, MAGENTA, 0.65);
        sw::mountains(&mut ridges, &[(0, 17), (21, 35), (40, 15), (58, 27), (82, 7), (104, 14), (118, 0)], GROUND, VIOLET);
        sw::mountains(&mut ridges, &[(202, 0), (218, 13), (236, 6), (262, 30), (281, 14), (300, 37), (320, 19)], GROUND, VIOLET);
        (back, ridges)
    })
}

fn scenery(f: &mut Frame, t: f32, kick: f32) {
    let (back, ridges) = still();
    f.rows(back, 0, GROUND);
    sw::stars(f, 70, 0, W as i32, 0, 80, t);
    // a shooting star every few seconds
    let shot = (t / 3.7).fract();
    if shot < 0.18 {
        let n = (t / 3.7) as i32;
        let (x, y) = (30 + (n * 97).rem_euclid(230), 6 + (n * 13).rem_euclid(30));
        for i in 0..18 {
            f.light(x + (shot * 320.0) as i32 - i * 2, y + (shot * 110.0) as i32 - i * 2 / 3, 0xe0f0ff, 1.0 - i as f32 / 18.0);
        }
    }
    f.glow(160, GROUND - 12, 96, 0xff2880, 0.3 + 0.2 * kick);
    sw::sun(f, 160, GROUND - 17, 47, GROUND, t, 1.0);
    f.overlay(ridges, 0, 0);
    f.rows(back, GROUND, H as i32);
    sw::bars(f, GROUND, 156, 0, 0, W as i32, 8, t * tune::BPM / 60.0, MAGENTA, 0.55 + 0.4 * kick);
    for x in 0..W as i32 {
        f.light(x, GROUND, 0xffb0e0, 0.9);
        f.light(x, GROUND + 1, MAGENTA, 0.6);
        f.light(x, GROUND - 1, MAGENTA, 0.4);
    }
    sw::palm(f, 17, 133, 58, 1, t);
    sw::palm(f, 303, 138, 66, -1, t);
}

pub fn render(f: &mut Frame, t: f32, lang: Lang, high: u32, sensor: bool) {
    let show = t.rem_euclid(TIMELINE.length());
    let (scene, local) = TIMELINE.scene_at(show);
    let kick = TIMELINE.kick(show);
    scenery(f, t, kick);
    // the bouncing ball and its shadow, behind the card
    let x = 52.0 + ((t * 62.0).rem_euclid(432.0) - 216.0).abs();
    let height = (t * 2.6).sin().abs();
    let y = 129.0 - height * 62.0;
    f.veil(x as i32 - 14 + (height * 6.0) as i32, 145, 30 - (height * 12.0) as i32, 3, 0x000000, 0.7);
    boing(f, x, y, 15.0, t * if (t * 62.0).rem_euclid(432.0) < 216.0 { -2.4 } else { 2.4 });

    // the name in chrome, with a tracking fault at each change of card and a glint running over it
    f.logo("ZEROFLIPPER", 160, 7, 2, mix(MAGENTA, 0xffffff, kick * 0.6), |row| sw::chrome(row, 40), |i| ((t * 3.0 + i as f32 * 0.55).sin() * 2.0) as i32);
    if local < 0.22 {
        for k in 0..5 {
            let y = 10 + (k * 17 + (t * 60.0) as i32 * 7) % 34;
            let shift = if k % 2 == 0 { 7 } else { -5 };
            f.shift_row(y, shift);
            for x in 0..W as i32 {
                f.light(x, y + 1, CYAN, 0.18);
            }
        }
    }
    let run = (t / 2.3).fract();
    if run < 0.4 {
        sw::glint(f, 52 + (run / 0.4 * 216.0) as i32, 12 + ((t / 2.3) as i32 % 3) * 12, (run / 0.4 * std::f32::consts::PI).sin());
    }
    f.veil(86, 51, 148, 12, NIGHT, 0.75);
    f.centred(lang.pick("*** LE FLIPPER NÉON ***", "*** THE NEON PINBALL ***"), 160, 53, Font::Tiny, if (t * 4.0).fract() < 0.8 { CYAN } else { 0xffffff });

    let lines = card_lines(scene, lang, high, sensor);
    let h = lines.len() as i32 * 11 + 7;
    // the card slides in at each change
    let slide = ((1.0 - (local / 0.4).min(1.0)).powi(2) * 320.0) as i32;
    let (left, accent) = (36 + slide, [CYAN, MAGENTA, YELLOW, VIOLET][scene]);
    f.veil(left, 64, 248, h, NIGHT, 0.74);
    for (y, d) in [(64, -1), (63 + h, 1)] {
        f.rect(left, y, 248, 1, accent);
        for x in left..left + 248 {
            f.light(x, y + d, accent, 0.45);
            f.light(x, y + 2 * d, accent, 0.18);
        }
    }
    for (i, (s, c)) in lines.iter().enumerate() {
        f.centred(s, 160 + slide, 68 + i as i32 * 11, Font::Small, *c);
    }

    // the sine scroller
    let text = lang.pick(
        "     ZEROFLIPPER...  LE FLIPPER NÉON QUI TIENT DANS LA POCHE !  TROIS RAQUETTES, TROIS BUMPERS, UN TOURNIQUET ET UN TROU QUI GARDE LES BILLES...  SECOUEZ LE PLATEAU, MAIS GARE AU TILT !  ET AU PROGRAMME CE SOIR : ZERO ODYSSEY, UN SPACE OPERA EN TROIS ACTES, ZERO ARCADE, BRIQUES ET GROS PIXELS, ZERO CLUB, UN DISQUE QUI TOURNE DANS LA FUMÉE, ZERO LEGENDS, UN DRAGON SOUS LA LUNE, ET ZERO STAGE, FAITES MONTER LA SALLE...  APPUYEZ SUR ESPACE !     ",
        "     ZEROFLIPPER...  THE NEON PINBALL THAT FITS IN YOUR POCKET!  THREE FLIPPERS, THREE BUMPERS, A SPINNER AND A HOLE THAT KEEPS YOUR BALLS...  SHAKE THE TABLE, BUT BEWARE OF THE TILT!  NOW SHOWING: ZERO ODYSSEY, A SPACE OPERA IN THREE ACTS, ZERO ARCADE, BRICKS AND BIG PIXELS, ZERO CLUB, A RECORD TURNING IN THE SMOKE, ZERO LEGENDS, A DRAGON UNDER THE MOON, AND ZERO STAGE, WORK UP THE CROWD...  HIT SPACE!     ",
    );
    // letters are not all of one width
    let total = Font::Big.width(text);
    let offset = ((t * 90.0) as i32).rem_euclid(total);
    let mut buffer = [0u8; 4];
    let mut left = -offset;
    for ch in text.chars().cycle() {
        let x = left;
        left += Font::Big.advance(ch);
        if x >= W as i32 {
            break;
        }
        if left <= 0 {
            continue;
        }
        let y = 124 + ((t * 5.0 + x as f32 * 0.028).sin() * 6.0) as i32;
        let s = ch.encode_utf8(&mut buffer);
        f.text(s, x + 2, y + 2, Font::Big, 0x10021c);
        f.text(s, x - 1, y, Font::Big, MAGENTA);
        f.text(s, x, y, Font::Big, sw::ramp(&[0xffffff, CYAN, 0xffffff, YELLOW, 0xffffff], (x as f32 / 420.0 + t * 0.3).fract()));
    }
    sw::gradient(f, 0, W as i32, 153, H as i32, &[0x180636, 0x05010c]);
    copper(f, 153, 3, t * 2.0);
    // the lines of an old tube
    for y in (0..153).step_by(3) {
        f.veil(0, y, W as i32, 1, 0x000000, 0.16);
    }
    let keys = lang.pick("ESPACE JOUER  Z/M TABLES  S SON  F2 LANGUE  ÉCHAP QUITTER", "SPACE PLAY  Z/M TABLES  S SOUND  F2 LANGUAGE  ESC QUIT");
    f.centred(keys, 160, 159, Font::Tiny, if (t * 2.0).fract() < 0.7 { 0xffffff } else { CYAN });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_fits_in_every_language() {
        for lang in [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh] {
            for scene in 0..SCENE_BARS.len() {
                for (s, _) in [false, true].into_iter().flat_map(|sensor| card_lines(scene, lang, 99_999_999, sensor)) {
                    assert!(Font::Small.width(&s) <= 244, "{s}");
                }
            }
            let keys = lang.pick("ESPACE JOUER  Z/M TABLES  S SON  F2 LANGUE  ÉCHAP QUITTER", "SPACE PLAY  Z/M TABLES  S SOUND  F2 LANGUAGE  ESC QUIT");
            assert!(Font::Tiny.width(keys) <= 318, "{keys}");
        }
        let mut f = Frame::new(W as i32, H as i32);
        for start in TIMELINE.starts() {
            render(&mut f, start + 1.0, Lang::Fr, 0, false);
        }
    }
}
