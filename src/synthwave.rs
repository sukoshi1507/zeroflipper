// SPDX-License-Identifier: MIT
//! The synthwave scenery shared by the title and the table: night sky, striped setting sun, wire mountains, a floor
//! grid in perspective, neon tubes, palm trees and chrome lettering. All drawn by code.

use crate::gfx::Frame;
use zerostack_cardputer3d::mix;

pub const CYAN: u32 = 0x28e8ff;
pub const MAGENTA: u32 = 0xff28b0;
pub const PINK: u32 = 0xff70c8;
pub const ORANGE: u32 = 0xff8a30;
pub const YELLOW: u32 = 0xffe460;
pub const VIOLET: u32 = 0x8a40ff;
pub const NIGHT: u32 = 0x07021a;

/// The colour `k` (0 to 1) of the way along evenly spaced stops.
pub fn ramp(stops: &[u32], k: f32) -> u32 {
    let at = k.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i = (at as usize).min(stops.len() - 2);
    mix(stops[i], stops[i + 1], at - i as f32)
}

/// A vertical gradient over the rows `top..bottom`, dithered so that the 16 bit panel shows no steps.
pub fn gradient(f: &mut Frame, x: i32, w: i32, top: i32, bottom: i32, stops: &[u32]) {
    const BAYER: [f32; 4] = [-0.375, 0.125, 0.375, -0.125];
    for y in top..bottom {
        let k = (y - top) as f32 / (bottom - top).max(1) as f32;
        let step = 6.0 / (bottom - top).max(1) as f32;
        let tone = [0, 1].map(|p| ramp(stops, k + BAYER[((y & 1) * 2 + p) as usize] * step));
        for xx in x..x + w {
            f.put(xx, y, tone[(xx & 1) as usize]);
        }
    }
}

pub fn stars(f: &mut Frame, count: u32, x: i32, w: i32, top: i32, h: i32, t: f32) {
    for i in 0..count {
        let r = i.wrapping_add(7).wrapping_mul(2_654_435_761);
        let r2 = r.rotate_left(13).wrapping_mul(2_246_822_519);
        let (px, py) = (x + (r >> 8) as i32 % w, top + (r2 >> 8) as i32 % h);
        let twinkle = 0.55 + 0.45 * (t * (1.0 + (i % 5) as f32 * 0.7) + i as f32).sin();
        let colour = if i % 7 == 0 { CYAN } else { 0xd8d0ff };
        f.light(px, py, colour, twinkle * 0.8);
        if i % 23 == 0 && twinkle > 0.8 {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                f.light(px + dx, py + dy, colour, 0.35);
            }
        }
    }
}

/// The setting sun, cut by dark stripes that slide down and widen towards the horizon. Only what is above `horizon`.
pub fn sun(f: &mut Frame, x: i32, cy: i32, r: i32, horizon: i32, t: f32, dim: f32) {
    for dy in -r..=r {
        let y = cy + dy;
        if y >= horizon || y < 0 {
            continue;
        }
        let k = (dy + r) as f32 / (2 * r) as f32;
        // below the first third, one stripe every 9 rows, thicker lower down
        if k > 0.36 {
            let phase = (dy as f32 - t * 7.0).rem_euclid(9.0);
            if phase < (k - 0.3) * 8.0 {
                continue;
            }
        }
        let half = ((r * r - dy * dy) as f32).sqrt() as i32;
        let colour = mix(0x701468, ramp(&[0xfff2a0, YELLOW, ORANGE, 0xff3890, 0xc01890], k), dim);
        f.rect(x - half, y, 2 * half + 1, 1, colour);
    }
}

/// A range of wire mountains standing on `horizon`: a dark body, a bright ridge, a few facets.
pub fn mountains(f: &mut Frame, ridge: &[(i32, i32)], horizon: i32, edge: u32) {
    for w in ridge.windows(2) {
        let ((x0, h0), (x1, h1)) = (w[0], w[1]);
        for x in x0..x1 {
            let h = h0 + (h1 - h0) * (x - x0) / (x1 - x0).max(1);
            f.rect(x, horizon - h, 1, h, 0x12052c);
        }
    }
    for w in ridge.windows(2) {
        let ((x0, h0), (x1, h1)) = (w[0], w[1]);
        let (a, b) = ((x0, horizon - h0), (x1, horizon - h1));
        f.line(a, ((x0 + x1) / 2 + 3, horizon), 1, mix(0x12052c, edge, 0.35));
        f.line(b, ((x0 + x1) / 2 + 3, horizon), 1, mix(0x12052c, edge, 0.35));
        f.line(a, b, 1, edge);
    }
}

/// The lines of the floor that run to the vanishing point (`vx`, `horizon`).
#[allow(clippy::too_many_arguments)]
pub fn rays(f: &mut Frame, vx: i32, horizon: i32, bottom: i32, x0: i32, x1: i32, spread: i32, colour: u32, k: f32) {
    for i in -9..=9 {
        let end = vx as f32 + (i * spread) as f32;
        for y in horizon + 1..bottom {
            let u = (y - horizon) as f32 / (bottom - horizon) as f32;
            let x = (vx as f32 + (end - vx as f32) * (0.08 + 0.92 * u)).round() as i32;
            if x >= x0 && x < x1 {
                f.light(x, y, colour, k * (0.25 + 0.75 * u));
            }
        }
    }
}

/// The lines of the floor that come towards the player. `phase` 0 to 1 moves them by one line. `shift` moves the
/// picture up, for a camera.
#[allow(clippy::too_many_arguments)]
pub fn bars(f: &mut Frame, horizon: i32, bottom: i32, shift: i32, x0: i32, x1: i32, count: i32, phase: f32, colour: u32, k: f32) {
    for i in 0..count {
        let u = (i as f32 + phase.fract()) / count as f32;
        let y = horizon + ((bottom - horizon) as f32 * u * u) as i32 - shift;
        if y <= horizon - shift || y < 0 || y >= f.pixels().len() as i32 / 320 {
            continue;
        }
        for x in x0..x1 {
            f.light(x, y, colour, k * (0.3 + 0.7 * u));
        }
    }
}

/// A neon tube from `a` to `b`: the halo it throws, to be added on the picture below.
pub fn halo(f: &mut Frame, a: (f32, f32), b: (f32, f32), reach: f32, colour: u32, k: f32) {
    let (x0, x1) = ((a.0.min(b.0) - reach) as i32, (a.0.max(b.0) + reach) as i32 + 1);
    let (y0, y1) = ((a.1.min(b.1) - reach) as i32, (a.1.max(b.1) + reach) as i32 + 1);
    let d = (b.0 - a.0, b.1 - a.1);
    let len2 = (d.0 * d.0 + d.1 * d.1).max(1e-6);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let p = (x as f32 - a.0, y as f32 - a.1);
            let u = ((p.0 * d.0 + p.1 * d.1) / len2).clamp(0.0, 1.0);
            let dist = (p.0 - d.0 * u).hypot(p.1 - d.1 * u);
            if dist < reach {
                // joined tubes must not add up at their ends
                let end = if u >= 1.0 { 0.35 } else { 1.0 };
                let near = 1.0 - dist / reach;
                f.light(x, y, colour, k * near * near * end);
            }
        }
    }
}

/// The glass of a neon tube.
pub fn tube(f: &mut Frame, a: (f32, f32), b: (f32, f32), colour: u32) {
    let a = (a.0.round() as i32, a.1.round() as i32);
    let b = (b.0.round() as i32, b.1.round() as i32);
    f.line(a, b, 3, colour);
    f.line(a, b, 1, mix(colour, 0xffffff, 0.75));
}

/// A palm tree against the sky; `lean` -1 or 1.
pub fn palm(f: &mut Frame, x: i32, ground: i32, height: i32, lean: i32, t: f32) {
    const BLACK: u32 = 0x0c0220;
    let at = |k: f32| (x + (lean as f32 * 9.0 * k * k) as i32, ground - (height as f32 * k) as i32);
    for i in 0..12 {
        let (a, b) = (at(i as f32 / 12.0), at((i + 1) as f32 / 12.0));
        f.line(a, b, if i < 6 { 4 } else { 3 }, BLACK);
    }
    let top = at(1.0);
    let sway = (t * 1.7 + x as f32).sin() * 1.5;
    for (dx, dy) in [(-22.0, 2.0), (-17.0, -9.0), (-4.0, -13.0), (11.0, -11.0), (21.0, -2.0), (14.0, 9.0), (-13.0, 11.0)] {
        let mid = (top.0 + (dx * 0.55) as i32, top.1 + (dy * 0.55 - 5.0) as i32);
        let end = (top.0 + (dx + sway) as i32, top.1 + dy as i32);
        f.line(top, mid, 3, BLACK);
        f.line(mid, end, 2, BLACK);
    }
}

/// Chrome: a blue sky mirrored in the upper half of the letters, a hard horizon, a sunset below.
pub fn chrome(row: i32, height: i32) -> u32 {
    let k = row as f32 / height as f32;
    if k < 0.52 {
        ramp(&[0x1850d0, 0x40b8ff, 0xc8f8ff, 0xffffff], k / 0.52)
    } else if k < 0.58 {
        0x30085c
    } else {
        ramp(&[0x80107c, 0xff30a0, 0xff9050, 0xfff0a0], (k - 0.58) / 0.42)
    }
}

/// A four-pointed glint.
pub fn glint(f: &mut Frame, x: i32, y: i32, size: f32) {
    let n = (size * 7.0) as i32;
    for i in 0..=n {
        let k = 1.0 - i as f32 / (n + 1) as f32;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            f.light(x + dx * i, y + dy * i, 0xffffff, k);
        }
    }
    f.glow(x, y, 4, CYAN, size);
}
