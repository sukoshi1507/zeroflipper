// SPDX-License-Identifier: MIT
//! The panel as a memory-mapped Linux framebuffer. Which one: the launcher's (`LV_LINUX_FBDEV_DEVICE`, else
//! `/dev/fb_lcd`), as Gh0st OS asks, else the first 320x170 16 bpp one, else `/dev/fb0`. Its size and line length are
//! asked of the driver. The frame is built in memory and only the rows that changed are copied to the mapping: the panel
//! is on a SPI bus, and the driver sends the pages that were written.

use crate::gfx::{Frame, H, W};
use memmap2::{MmapMut, MmapOptions};
use std::fs::{self, OpenOptions};

pub struct Framebuffer {
    map: MmapMut,
    stride: usize,
    /// Byte offset of our picture in the mapping (centred on a larger screen).
    origin: usize,
    shadow: Vec<u16>,
    fresh: bool,
}

/// The first framebuffer of exactly our size, from sysfs.
fn search() -> Option<String> {
    fs::read_dir("/sys/class/graphics").ok()?.flatten().find_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        name.strip_prefix("fb")?.parse::<u32>().ok()?;
        let size = fs::read_to_string(e.path().join("virtual_size")).ok()?;
        (size.trim() == format!("{W},{H}")).then(|| format!("/dev/{name}"))
    })
}

impl Framebuffer {
    pub fn open() -> Result<Framebuffer, String> {
        let (path, g) = crate::gh0st::screen_path()
            .into_iter()
            .chain(search())
            .chain(["/dev/fb0".to_owned()])
            .find_map(|p| crate::gh0st::geometry(&p).map(|g| (p, g)))
            .ok_or("no framebuffer found")?;
        let (xres, yres, bpp, stride) = g;
        if bpp != 16 || xres < W || yres < H {
            return Err(format!("{path} is {xres}x{yres} at {bpp} bpp: at least {W}x{H} at 16 bpp is needed"));
        }
        // a row shorter than its pixels would end outside the mapping
        if stride < xres * 2 {
            return Err(format!("{path}: rows of {stride} bytes for {xres} pixels"));
        }
        let file = OpenOptions::new().read(true).write(true).open(&path).map_err(|e| format!("cannot open {path}: {e}"))?;
        // SAFETY: a shared mapping of the framebuffer, whose size the driver gave; we only write to it.
        let map = unsafe { MmapOptions::new().len(stride * yres).map_mut(&file) }.map_err(|e| format!("cannot map {path}: {e}"))?;
        let origin = (yres - H) / 2 * stride + (xres - W) / 2 * 2;
        Ok(Framebuffer { map, stride, origin, shadow: vec![0; W * H], fresh: true })
    }

    /// Forgets what is on the screen: the next frame is written whole.
    pub fn invalidate(&mut self) {
        self.fresh = true;
    }

    pub fn present(&mut self, frame: &Frame) {
        for y in 0..H {
            let row = &frame.pixels()[y * W..(y + 1) * W];
            let old = &mut self.shadow[y * W..(y + 1) * W];
            if !self.fresh && row == old {
                continue;
            }
            old.copy_from_slice(row);
            let at = self.origin + y * self.stride;
            for (dst, px) in self.map[at..at + W * 2].as_chunks_mut::<2>().0.iter_mut().zip(row) {
                *dst = px.to_le_bytes();
            }
        }
        self.fresh = false;
    }
}
