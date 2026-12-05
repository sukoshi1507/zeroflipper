// SPDX-License-Identifier: MIT
//! Choosing the table: a small picture of it whole, its name, what it asks for, the best score and its music. The
//! flipper keys turn from one table to the other.

use crate::arcade;
use crate::club;
use crate::legends;
use crate::stage;
use crate::gfx::{Font, Frame, H, W};
use crate::space;
use crate::synthwave::{self as sw, CYAN, MAGENTA, NIGHT, YELLOW};
use crate::table::{TableId, TABLES};
use crate::Lang;

fn about(table: TableId, lang: Lang) -> [&'static str; 3] {
    match table {
        TableId::Neon => [
            lang.pick("Coucher de soleil et néons", "Sunset and neon tubes"),
            lang.pick("Deux billes dans le trou :", "Two balls in the hole:"),
            lang.pick("la multibille", "the multiball"),
        ],
        TableId::Odyssey => [
            lang.pick("Un space opera en trois actes", "A space opera in three acts"),
            lang.pick("L'escadrille, le saut, puis", "The squadron, the jump, then"),
            lang.pick("la forteresse et le final", "the fortress and the finale"),
        ],
        TableId::Arcade => [
            lang.pick("Gros pixels et salle d'arcade", "Big pixels from the arcade"),
            lang.pick("Un mur de briques à casser,", "A wall of bricks to break,"),
            lang.pick("des tuyaux, un slot surprise", "warp pipes, a mystery slot"),
        ],
        TableId::Club => [
            lang.pick("Un club de jazz Art déco", "An Art Deco jazz club"),
            lang.pick("Le disque tourne et emporte", "The record turns and takes"),
            lang.pick("la bille ; jouez du clavier", "the ball; play the keys"),
        ],
        TableId::Legends => [
            lang.pick("Une forêt de légendes", "A forest of old tales"),
            lang.pick("Allumez les pierres levées,", "Light the standing stones,"),
            lang.pick("puis affrontez le dragon", "then face the dragon"),
        ],
        TableId::Stage => [
            lang.pick("Un soir de concert", "A concert, loud and bright"),
            lang.pick("Faites monter la salle :", "Work up the crowd:"),
            lang.pick("enceintes, projecteur, rappel", "speakers, spotlight, encore"),
        ],
    }
}

/// `picture` is the whole table, 80x150.
pub fn render(f: &mut Frame, t: f32, lang: Lang, table: TableId, picture: &Frame, high: u32, music: &str) {
    let (accent, other, sky, edge): (u32, u32, [u32; 3], u32) = match table {
        TableId::Neon => (MAGENTA, CYAN, [NIGHT, 0x1c0640, 0x500c5c], MAGENTA),
        TableId::Odyssey => (space::AMBER, space::TEAL, [0x02040c, 0x0a1830, 0x1a0c10], 0x201008),
        TableId::Arcade => (arcade::PURPLE, arcade::LIME, [0x000000, 0x0c0c30, 0x241048], 0x181048),
        TableId::Club => (club::GOLD, club::JADE, [0x1c060c, 0x2c140c, 0x100806], 0x140a06),
        TableId::Legends => (legends::GILT, legends::RUNE, [0x020a14, 0x0a2820, 0x06140a], 0x041008),
        TableId::Stage => (stage::AMP, stage::VOLT, [0x040208, 0x240818, 0x0c0408], 0x300008),
    };
    let letters: fn(i32, i32) -> u32 = match table {
        TableId::Neon => sw::chrome,
        TableId::Odyssey => space::metal,
        TableId::Arcade => arcade::bands,
        TableId::Club => club::brass,
        TableId::Legends => legends::gilt,
        TableId::Stage => stage::poster,
    };
    sw::gradient(f, 0, W as i32, 0, H as i32, &sky);
    sw::stars(f, 60, 0, W as i32, 0, H as i32, t);
    let sway = ((t * 2.0).sin() * 2.0) as i32;
    f.glow(54, 85, 70, accent, 0.18);
    f.blit(picture, 14, 10 + sway / 2);
    for (x, y, w, h) in [(12, 8, 84, 1), (12, 161, 84, 1), (12, 8, 1, 154), (95, 8, 1, 154)] {
        f.rect(x, y + sway / 2, w, h, accent);
    }
    let mx = 209;
    f.centred(lang.pick("CHOISISSEZ LA TABLE", "CHOOSE YOUR TABLE"), mx, 12, Font::Tiny, other);
    f.logo(table.name(), mx, 25, 1, edge, |row| letters(row, 20), |i| ((t * 3.0 + i as f32 * 0.5).sin() * 1.5) as i32);
    // arrows on each side of the name
    let reach = Font::Big.width(table.name()) / 2 + 16 + sway.abs();
    for way in [-1, 1] {
        let x = mx + way * reach;
        f.triangle([(x, 29), (x, 41), (x + way * 7, 35)], YELLOW);
    }
    for (i, line) in about(table, lang).into_iter().enumerate() {
        f.centred(line, mx, 56 + i as i32 * 11, Font::Small, 0xffffff);
    }
    f.centred(&format!("{} {high:08}", lang.pick("RECORD", "BEST")), mx, 96, Font::Small, YELLOW);
    f.centred(&format!("G {} : {music}", lang.pick("MUSIQUE", "MUSIC")), mx, 109, Font::Tiny, other);
    for (i, &each) in TABLES.iter().enumerate() {
        let x = mx - (TABLES.len() as i32 - 1) * 6 + i as i32 * 12;
        f.disc(x, 125, if each == table { 3 } else { 2 }, if each == table { accent } else { 0x504058 });
    }
    f.centred(lang.pick("Z / M : changer de table", "Z / M: other table"), mx, 135, Font::Tiny, 0xc0c0e0);
    if (t * 2.0).fract() < 0.75 {
        f.centred(lang.pick("ESPACE : JOUER", "SPACE: PLAY"), mx, 147, Font::Small, 0xffffff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_said_of_each_table_fits_beside_its_picture() {
        for lang in [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh] {
            for table in TABLES {
                assert!(about(table, lang).iter().all(|l| Font::Small.width(l) <= 214), "{table:?}");
                assert!(Font::Big.width(table.name()) / 2 + 28 <= 111, "{table:?}");
            }
        }
    }
}
