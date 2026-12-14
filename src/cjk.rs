// SPDX-License-Identifier: MIT
//! Japanese and Chinese letters, from the Noto Sans CJK of the system (as the family's other apps do). The collection
//! is memory-mapped and never read whole; glyphs are drawn when first wanted, then kept. Without the font the game
//! stays in French and English.

use ab_glyph::{point, Font, FontRef, PxScale};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

// Debian ships Regular and Bold; Arch keeps them elsewhere
const REGULAR: [&str; 3] = [
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
];
const BOLD: [&str; 3] = [
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
];
/// Faces of the collection: the Han letters differ between the two.
const JAPANESE: u32 = 0;
const CHINESE: u32 = 2;

static IN_CHINESE: AtomicBool = AtomicBool::new(false);

/// Which shapes the Han letters take from now on.
pub fn use_chinese(yes: bool) {
    IN_CHINESE.store(yes, Ordering::Relaxed);
}

/// Whether the Han letters take their Chinese shapes.
pub fn in_chinese() -> bool {
    IN_CHINESE.load(Ordering::Relaxed)
}

/// Letters the small Latin fonts do not have: kana, Han, full width punctuation.
pub fn is_wide(c: char) -> bool {
    c >= '\u{2e80}'
}

fn mapped(paths: &[&str]) -> Option<&'static [u8]> {
    paths.iter().find_map(|p| {
        let file = std::fs::File::open(p).ok()?;
        // SAFETY: a read-only mapping of a system font, not changed while the game runs.
        let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
        Some(&Box::leak(Box::new(map))[..])
    })
}

fn face(chinese: bool, bold: bool) -> Option<&'static FontRef<'static>> {
    static FILES: [OnceLock<Option<&'static [u8]>>; 2] = [OnceLock::new(), OnceLock::new()];
    static FACES: [OnceLock<Option<FontRef<'static>>>; 4] = [OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new()];
    FACES[usize::from(chinese) * 2 + usize::from(bold)]
        .get_or_init(|| {
            let data = (*FILES[usize::from(bold)].get_or_init(|| mapped(if bold { &BOLD } else { &REGULAR })))?;
            FontRef::try_from_slice_and_index(data, if chinese { CHINESE } else { JAPANESE }).ok()
        })
        .as_ref()
}

/// True when the system has the font.
pub fn available() -> bool {
    face(false, false).is_some()
}

/// A drawn letter: where its dots go from the corner of its square cell, and how strong each is.
type Dots = Vec<(i32, i32, u8)>;

fn draw(font: &FontRef<'static>, c: char, px: i32) -> Dots {
    // ab_glyph scales by the height of the font box; a size in ems goes through the units per em
    let scale = PxScale::from(px as f32 * font.height_unscaled() / font.units_per_em().unwrap_or(1000.0));
    let baseline = (px as f32 * 0.86).round();
    let mut dots = Vec::new();
    if let Some(shape) = font.outline_glyph(font.glyph_id(c).with_scale_and_position(scale, point(0.0, baseline))) {
        let b = shape.px_bounds();
        shape.draw(|x, y, cover| {
            let cover = (cover.min(1.0) * 255.0) as u8;
            if cover > 24 {
                dots.push((b.min.x as i32 + x as i32, b.min.y as i32 + y as i32, cover));
            }
        });
    }
    dots
}

/// Calls `put` for each dot of `c` in a cell `px` wide.
pub fn glyph(c: char, px: i32, bold: bool, put: impl FnMut(i32, i32, u8)) {
    thread_local! {
        static KEPT: RefCell<HashMap<(char, i32, bool, bool), Dots>> = RefCell::default();
    }
    let chinese = IN_CHINESE.load(Ordering::Relaxed);
    let Some(font) = face(chinese, bold) else { return };
    let mut put = put;
    KEPT.with(|kept| {
        for &(x, y, cover) in kept.borrow_mut().entry((c, px, bold, chinese)).or_insert_with(|| draw(font, c, px)).iter() {
            put(x, y, cover);
        }
    });
}
