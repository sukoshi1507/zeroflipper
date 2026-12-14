// SPDX-License-Identifier: MIT
//! What every table paints the same way, in its own colours and at its own places: the dark around the playfield, the
//! halos and the walls, the bodies of the slingshots, the posts, the cup of the hole and the name on the floor. What
//! makes a table itself stays in its own file.

use crate::gfx::{Font, Frame, W};
use crate::synthwave::{self as sw};
use crate::table::{Kind, Round, Segment, Table, HEIGHT, MIDDLE};
use zerostack_cardputer3d::mix;

/// Covers what is outside the arch and beside the walls, column `x` in `colour(x)`. The arch is read at `at(x)`: the
/// column itself, or a coarser one for big pixels.
pub fn surround(b: &mut Frame, at: impl Fn(i32) -> f32, colour: impl Fn(i32) -> u32) {
    let h = HEIGHT as i32;
    for x in 0..W as i32 {
        let k = (at(x) - 160.0) / 152.0;
        let top = if k.abs() < 1.0 { 156.0 - 140.0 * (1.0 - k * k).sqrt() } else { 156.0 };
        b.rect(x, 0, 1, top as i32, colour(x));
        if !(8..312).contains(&x) {
            b.rect(x, 156, 1, h - 156, colour(x));
        }
    }
}

/// The light the walls and the slingshots throw: each with its reach and strength.
pub fn halos(b: &mut Frame, table: &Table, wall: (f32, f32), wall_colour: impl Fn(&Segment) -> u32, sling: (f32, u32, f32)) {
    for s in &table.segments {
        match s.kind {
            Kind::Wall => sw::halo(b, s.a, s.b, wall.0, wall_colour(s), wall.1),
            Kind::Sling(_) => sw::halo(b, s.a, s.b, sling.0, sling.1, sling.2),
            _ => {}
        }
    }
}

/// The ends of a segment on whole pixels.
pub fn ends(s: &Segment) -> ((i32, i32), (i32, i32)) {
    ((s.a.0.round() as i32, s.a.1.round() as i32), (s.b.0.round() as i32, s.b.1.round() as i32))
}

/// The walls and the slingshots, each as its table paints them, and the gate of the lane.
pub fn segments(f: &mut Frame, table: &Table, mut wall: impl FnMut(&mut Frame, &Segment), mut sling: impl FnMut(&mut Frame, &Segment), gate: u32) {
    for s in &table.segments {
        match s.kind {
            Kind::Wall => wall(f, s),
            Kind::Sling(_) => sling(f, s),
            Kind::Gate => {
                let (a, b) = ends(s);
                f.line(a, b, 1, gate);
            }
            Kind::Target(_) => {}
        }
    }
}

/// A rail: a thick body with a bright line along it.
pub fn rail(f: &mut Frame, s: &Segment, body: u32, shine: u32) {
    let (a, b) = ends(s);
    f.line(a, b, 3, body);
    f.line(a, b, 1, shine);
}

/// Studs where the long walls join.
pub fn studs(f: &mut Frame, table: &Table, colour: u32) {
    for s in table.segments.iter().filter(|s| s.kind == Kind::Wall && (s.a.0 - s.b.0).hypot(s.a.1 - s.b.1) > 25.0) {
        for (x, y) in [s.a, s.b] {
            f.disc(x.round() as i32, y.round() as i32, 2, colour);
        }
    }
}

/// A point of the left slingshot, or its mirror image on the right.
pub type Mirror<'a> = &'a dyn Fn(f32, i32) -> (i32, i32);

/// The bodies of the two slingshots, then what `decorate` puts on each.
pub fn slings(f: &mut Frame, fill: u32, mut decorate: impl FnMut(&mut Frame, Mirror)) {
    for m in [false, true] {
        let p = |x: f32, y: i32| ((if m { 2.0 * MIDDLE - x } else { x }) as i32, y);
        f.triangle([p(56.0, 450), p(56.0, 500), p(82.0, 514)], fill);
        decorate(f, &p);
    }
}

/// Four stripes across a slingshot.
pub fn stripes(f: &mut Frame, p: Mirror, colour: u32) {
    for k in 1..5 {
        f.line(p(57.0, 452 + k * 11), p(57.0 + k as f32 * 5.0, 452 + k * 13), 1, colour);
    }
}

/// Round posts: a rim, a dark heart and a glint.
pub fn posts(f: &mut Frame, posts: &[Round], rim: u32, core: u32, glint: u32) {
    for p in posts {
        let (x, y, r) = (p.x as i32, p.y as i32, p.r as i32);
        f.disc(x, y, r + 1, rim);
        f.disc(x, y, r - 1, core);
        f.disc(x - 1, y - 1, 1, glint);
    }
}

/// The two ends of the axle of the spinner, `out` pixels beyond its blade.
pub fn spinner_posts(f: &mut Frame, table: &Table, out: i32, colour: u32) {
    for x in [table.spinner_x.0 as i32 - out, table.spinner_x.1 as i32 + out] {
        f.disc(x, table.spinner_y as i32, 2, colour);
    }
}

/// The hole: a rim `outer` pixels beyond it, dark from `inner` pixels beyond it.
pub fn cup(f: &mut Frame, hole: Round, outer: i32, inner: i32, rim: u32, dark: u32) {
    let (x, y, r) = (hole.x as i32, hole.y as i32, hole.r as i32);
    f.disc(x, y, r + outer, rim);
    f.disc(x, y, r + inner, dark);
}

/// The name of the table on its floor, a word a line: each at its height and size, its `letters` sunk by `k` into `shade`.
pub fn name(f: &mut Frame, words: [(&str, i32, i32); 2], edge: u32, letters: fn(i32, i32) -> u32, shade: u32, k: [f32; 2]) {
    for ((word, y, scale), k) in words.into_iter().zip(k) {
        f.logo(word, MIDDLE as i32, y, scale, edge, |row| mix(letters(row, Font::Big.height() * scale), shade, k), |_| 0);
    }
}
