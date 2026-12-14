// SPDX-License-Identifier: MIT
//! Pictures in memory, in the format of the panel (RGB565), as `embedded-graphics` draw targets. The family's demo
//! effects draw on them too, in 0xRRGGBB.

use crate::cjk;
use embedded_graphics::mono_font::iso_8859_1::{FONT_10X20, FONT_5X8, FONT_6X10};
use embedded_graphics::mono_font::{MonoFont, MonoTextStyle};
use embedded_graphics::pixelcolor::raw::RawU16;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Circle, Line, PrimitiveStyle, Rectangle, Triangle};
use embedded_graphics::text::{Baseline, Text};
use std::cell::RefCell;
use std::collections::HashMap;
use zerostack_cardputer3d::{mix, Surface};

pub const W: usize = 320;
pub const H: usize = 170;

pub fn rgb(c: u32) -> Rgb565 {
    Rgb565::new((c >> 19) as u8 & 31, (c >> 10) as u8 & 63, (c >> 3) as u8 & 31)
}

pub fn pack(c: u32) -> u16 {
    RawU16::from(rgb(c)).into_inner()
}

pub fn unpack(v: u16) -> u32 {
    let (r, g, b) = (u32::from(v >> 11), u32::from(v >> 5 & 63), u32::from(v & 31));
    (r << 3 | r >> 2) << 16 | (g << 2 | g >> 4) << 8 | (b << 3 | b >> 2)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Font {
    Tiny,
    Small,
    Big,
}

impl Font {
    fn mono(self) -> &'static MonoFont<'static> {
        match self {
            Font::Tiny => &FONT_5X8,
            Font::Small => &FONT_6X10,
            Font::Big => &FONT_10X20,
        }
    }
    /// The side of the square cell of a Japanese or Chinese letter.
    fn wide(self) -> i32 {
        match self {
            Font::Tiny => 10,
            Font::Small => 11,
            Font::Big => 18,
        }
    }
    pub fn advance(self, c: char) -> i32 {
        if cjk::is_wide(c) {
            self.wide()
        } else {
            self.mono().character_size.width as i32
        }
    }
    pub fn width(self, text: &str) -> i32 {
        text.chars().map(|c| self.advance(c)).sum()
    }
    pub fn height(self) -> i32 {
        self.mono().character_size.height as i32
    }
}

/// The lit dots of a letter, row by row.
type Dots = Vec<(i32, i32)>;

/// The dots of a letter of the big font, as `logo` enlarges them: worked out once for each.
fn dots(ch: char, put: impl FnOnce(&[(i32, i32)])) {
    thread_local! {
        static KEPT: RefCell<HashMap<(char, bool), Dots>> = RefCell::default();
    }
    KEPT.with(|kept| put(kept.borrow_mut().entry((ch, cjk::in_chinese())).or_insert_with(|| rasterise(ch))));
}

fn rasterise(ch: char) -> Dots {
    let font = Font::Big;
    let mut one = Frame::new(font.wide().max(font.advance('M')), font.height());
    if cjk::is_wide(ch) {
        let wide = font.wide();
        // hard edged: a half tone would grow into a blot once enlarged
        cjk::glyph(ch, wide, true, |dx, dy, cover| {
            if cover > 110 {
                one.put(dx, dy + (font.height() - wide) / 2, 0xffffff);
            }
        });
    } else {
        one.text(ch.encode_utf8(&mut [0u8; 4]), 0, 0, font, 0xffffff);
    }
    (0..one.h).flat_map(|y| (0..one.w).map(move |x| (x, y))).filter(|&(x, y)| one.px[(y * one.w + x) as usize] != 0).collect()
}

#[derive(Clone)]
pub struct Frame {
    w: i32,
    h: i32,
    px: Vec<u16>,
}

impl Frame {
    pub fn new(w: i32, h: i32) -> Frame {
        Frame { w, h, px: vec![0; (w * h) as usize] }
    }

    pub fn pixels(&self) -> &[u16] {
        &self.px
    }

    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = pack(c);
        }
    }

    pub fn at(&self, x: i32, y: i32) -> Option<u32> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| unpack(self.px[(y * self.w + x) as usize]))
    }

    /// Fills this picture with the rows of the taller `board` from `top` down, moved `dx` sideways.
    pub fn window(&mut self, board: &Frame, top: i32, dx: i32) {
        let w = self.w as usize;
        for y in 0..self.h {
            let from = (top + y).clamp(0, board.h - 1) as usize * w;
            let row = &board.px[from..from + w];
            let out = &mut self.px[y as usize * w..(y as usize + 1) * w];
            let shift = dx.unsigned_abs() as usize;
            // the columns the shake uncovers repeat the edge of the board
            match dx.signum() {
                0 => out.copy_from_slice(row),
                1 => {
                    out[shift..].copy_from_slice(&row[..w - shift]);
                    out[..shift].fill(row[0]);
                }
                _ => {
                    out[..w - shift].copy_from_slice(&row[shift..]);
                    out[w - shift..].fill(row[w - 1]);
                }
            }
        }
    }

    /// Copies the rows `top..bottom` of `src`, a picture of the same size.
    pub fn rows(&mut self, src: &Frame, top: i32, bottom: i32) {
        let (from, to) = ((top.max(0) * self.w) as usize, (bottom.min(self.h) * self.w) as usize);
        self.px[from..to].copy_from_slice(&src.px[from..to]);
    }

    /// Turns row `y` round by `by` pixels to the right: a fault of the tube.
    pub fn shift_row(&mut self, y: i32, by: i32) {
        if (0..self.h).contains(&y) {
            let w = self.w as usize;
            self.px[y as usize * w..(y as usize + 1) * w].rotate_right(by.rem_euclid(self.w) as usize);
        }
    }

    /// Adds light: `colour` times `k` over what is there, each channel stopping at full.
    pub fn light(&mut self, x: i32, y: i32, colour: u32, k: f32) {
        let Some(under) = self.at(x, y) else { return };
        let k = (k.clamp(0.0, 1.0) * 256.0) as u32;
        let channel = |shift: u32| ((under >> shift & 255) + (((colour >> shift & 255) * k) >> 8)).min(255) << shift;
        self.put(x, y, channel(16) | channel(8) | channel(0));
    }

    /// A soft round halo of radius `r`.
    pub fn glow(&mut self, x: i32, y: i32, r: i32, colour: u32, k: f32) {
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt() / r.max(1) as f32;
                if d < 1.0 {
                    self.light(x + dx, y + dy, colour, k * (1.0 - d) * (1.0 - d));
                }
            }
        }
    }

    /// Dims a rectangle: `k` 0 leaves it, 1 makes it `colour`.
    pub fn veil(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u32, k: f32) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                let under = self.at(xx, yy).unwrap_or(0);
                self.put(xx, yy, zerostack_cardputer3d::mix(under, colour, k));
            }
        }
    }

    /// Lays over this picture the painted pixels (not zero) of the taller `layer` from its row `top` down.
    pub fn overlay(&mut self, layer: &Frame, top: i32, dx: i32) {
        for y in 0..self.h {
            let ly = top + y;
            if ly < 0 || ly >= layer.h {
                continue;
            }
            for x in 0..self.w {
                let from = x - dx;
                if from >= 0 && from < layer.w {
                    let v = layer.px[(ly * layer.w + from) as usize];
                    if v != 0 {
                        self.px[(y * self.w + x) as usize] = v;
                    }
                }
            }
        }
    }

    /// Copies the whole of `src` with its corner at (`x`, `y`).
    pub fn blit(&mut self, src: &Frame, x: i32, y: i32) {
        for sy in 0..src.h {
            for sx in 0..src.w {
                let (dx, dy) = (x + sx, y + sy);
                if dx >= 0 && dy >= 0 && dx < self.w && dy < self.h {
                    self.px[(dy * self.w + dx) as usize] = src.px[(sy * src.w + sx) as usize];
                }
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        if w > 0 && h > 0 {
            let _ = self.fill_solid(&Rectangle::new(Point::new(x, y), Size::new(w as u32, h as u32)), rgb(c));
        }
    }

    pub fn disc(&mut self, x: i32, y: i32, r: i32, c: u32) {
        let _ = Circle::with_center(Point::new(x, y), (2 * r + 1) as u32).into_styled(PrimitiveStyle::with_fill(rgb(c))).draw(self);
    }

    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), width: u32, c: u32) {
        let _ = Line::new(Point::new(a.0, a.1), Point::new(b.0, b.1)).into_styled(PrimitiveStyle::with_stroke(rgb(c), width)).draw(self);
    }

    pub fn triangle(&mut self, p: [(i32, i32); 3], c: u32) {
        let [a, b, d] = p.map(|(x, y)| Point::new(x, y));
        let _ = Triangle::new(a, b, d).into_styled(PrimitiveStyle::with_fill(rgb(c))).draw(self);
    }

    pub fn text(&mut self, s: &str, x: i32, y: i32, font: Font, c: u32) {
        let (mut x, mut rest) = (x, s);
        while !rest.is_empty() {
            let run = rest.find(cjk::is_wide).unwrap_or(rest.len());
            let (latin, after) = rest.split_at(run);
            if !latin.is_empty() {
                let _ = Text::with_baseline(latin, Point::new(x, y), MonoTextStyle::new(font.mono(), rgb(c)), Baseline::Top).draw(self);
                x += font.width(latin);
            }
            let mut chars = after.chars();
            if let Some(wide) = chars.next() {
                let side = font.wide();
                // the cell is centred on the line of the Latin letters
                let top = y + (font.height() - side) / 2;
                cjk::glyph(wide, side, font == Font::Big, |dx, dy, cover| {
                    let (px, py) = (x + dx, top + dy);
                    if let Some(under) = self.at(px, py) {
                        self.put(px, py, mix(under, c, f32::from(cover) / 255.0));
                    }
                });
                x += side;
            }
            rest = chars.as_str();
        }
    }

    /// Centred on `x`, with a black shadow.
    pub fn centred(&mut self, s: &str, x: i32, y: i32, font: Font, c: u32) {
        let left = x - font.width(s) / 2;
        self.text(s, left + 1, y + 1, font, 0);
        self.text(s, left, y, font, c);
    }

    /// Large slanted letters: each pixel of the font becomes a square of `scale`, coloured by its row (chrome, raster
    /// bars), with an outline of `edge` and a drop shadow. Letter `i` is moved down by `bob(i)`.
    #[allow(clippy::too_many_arguments)]
    pub fn logo(&mut self, s: &str, x: i32, y: i32, scale: i32, edge: u32, colour: impl Fn(i32) -> u32, bob: impl Fn(usize) -> i32) {
        let font = Font::Big;
        let tall = font.height() * scale;
        let mut left = x - font.width(s) * scale / 2 - tall / 12;
        // shadow, then outline of the whole word, then the faces: an outline never covers the letter before
        let passes: [&[(i32, i32)]; 3] = [&[(2, 3)], &[(-1, 0), (1, 0), (0, -1), (0, 1)], &[(0, 0)]];
        let start = left;
        for (pass, offsets) in passes.iter().enumerate() {
            left = start;
            for (i, ch) in s.chars().enumerate() {
                let wide = font.advance(ch);
                let top = y + bob(i);
                dots(ch, |dots| {
                    for &(gx, gy) in dots {
                        for k in 0..scale {
                            let row = gy * scale + k;
                            let slant = (tall - row) / 6;
                            let c = match pass {
                                0 => 0x10021c,
                                1 => edge,
                                _ => colour(row),
                            };
                            for &(ox, oy) in *offsets {
                                self.rect(left + gx * scale + slant + ox, top + row + oy, scale, 1, c);
                            }
                        }
                    }
                });
                left += wide * scale;
            }
        }
    }
}

impl OriginDimensions for Frame {
    fn size(&self) -> Size {
        Size::new(self.w as u32, self.h as u32)
    }
}

impl DrawTarget for Frame {
    type Color = Rgb565;
    type Error = core::convert::Infallible;

    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb565>>>(&mut self, pixels: I) -> Result<(), Self::Error> {
        for Pixel(p, c) in pixels {
            if p.x >= 0 && p.y >= 0 && p.x < self.w && p.y < self.h {
                self.px[(p.y * self.w + p.x) as usize] = RawU16::from(c).into_inner();
            }
        }
        Ok(())
    }

    fn fill_solid(&mut self, area: &Rectangle, c: Rgb565) -> Result<(), Self::Error> {
        let a = area.intersection(&Rectangle::new(Point::zero(), self.size()));
        let v = RawU16::from(c).into_inner();
        for y in a.top_left.y..a.top_left.y + a.size.height as i32 {
            let from = (y * self.w + a.top_left.x) as usize;
            self.px[from..from + a.size.width as usize].fill(v);
        }
        Ok(())
    }
}

impl Surface for Frame {
    fn width(&self) -> i32 {
        self.w
    }
    fn height(&self) -> i32 {
        self.h
    }
    fn set(&mut self, x: i32, y: i32, c: u32) {
        self.put(x, y, c)
    }
    fn get(&self, x: i32, y: i32) -> Option<u32> {
        self.at(x, y)
    }
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.rect(x, y, w, h, c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_go_to_the_panel_format_and_back_and_drawing_is_clipped() {
        assert_eq!((pack(0xff0000), pack(0x00ff00), pack(0x0000ff)), (0xf800, 0x07e0, 0x001f));
        assert_eq!(unpack(pack(0xffffff)), 0xffffff);
        let mut f = Frame::new(10, 10);
        f.rect(-4, -4, 8, 8, 0xffffff);
        f.disc(20, 20, 3, 0xffffff);
        assert_eq!((f.at(3, 3), f.at(4, 4), f.at(10, 0)), (Some(0xffffff), Some(0), None));
    }

    #[test]
    fn a_window_shows_the_rows_of_the_tall_board() {
        let mut board = Frame::new(4, 8);
        board.put(1, 5, 0xffffff);
        let mut view = Frame::new(4, 2);
        view.window(&board, 5, 0);
        assert_eq!(view.at(1, 0), Some(0xffffff));
        view.window(&board, 5, 1);
        assert_eq!(view.at(2, 0), Some(0xffffff));
        // shaken either way, nothing of the frame before stays at the edges
        for dx in [-2, -1, 1, 2] {
            view.rect(0, 0, 4, 2, 0xff0000);
            view.window(&board, 0, dx);
            assert!((0..4).all(|x| view.at(x, 0) == Some(0)), "{dx}");
        }
        view.window(&board, 5, 0);
        view.shift_row(0, -1);
        view.shift_row(9, 1);
        assert_eq!((view.at(0, 0), view.at(1, 0)), (Some(0xffffff), Some(0)));
    }
}
