//! Minimal text rendering on top of tiny-skia pixmaps using ab_glyph.
//! Fonts are loaded from C:\Windows\Fonts at runtime (nothing embedded -> small exe)
//! and glyph outlines are parsed lazily, so memory stays at roughly the font file sizes.

use ab_glyph::{point, Font, FontVec, GlyphId, PxScale, ScaleFont};
use std::collections::HashMap;
use tiny_skia::Pixmap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    Hand, // speech bubbles (Segoe Print)
    Ui,   // panel text (Segoe UI)
    Bold, // panel titles (Segoe UI Bold)
}

struct Glyph {
    w: usize,
    h: usize,
    left: i32,
    top: i32,
    bmp: Vec<u8>,
}

pub struct Text {
    fonts: Vec<(Face, FontVec)>,
    cache: HashMap<(Face, char, u32), Option<Glyph>>,
}

fn load(names: &[&str]) -> Option<FontVec> {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    for n in names {
        if let Ok(bytes) = std::fs::read(format!("{}\\Fonts\\{}", dir, n)) {
            if let Ok(f) = FontVec::try_from_vec(bytes) {
                return Some(f);
            }
        }
    }
    None
}

impl Text {
    pub fn new() -> Text {
        let mut fonts = Vec::new();
        if let Some(f) = load(&["segoeprb.ttf", "segoepr.ttf", "segoeuib.ttf", "arialbd.ttf", "arial.ttf"]) {
            fonts.push((Face::Hand, f));
        }
        if let Some(f) = load(&["segoeui.ttf", "arial.ttf"]) {
            fonts.push((Face::Ui, f));
        }
        if let Some(f) = load(&["segoeuib.ttf", "arialbd.ttf", "arial.ttf"]) {
            fonts.push((Face::Bold, f));
        }
        Text { fonts, cache: HashMap::new() }
    }

    fn idx(&self, face: Face) -> Option<usize> {
        self.fonts.iter().position(|(f, _)| *f == face).or(if self.fonts.is_empty() { None } else { Some(0) })
    }

    /// Picks the font for a char: requested face, falling back to the others (e.g. ♪ lives in Segoe Print).
    fn pick(&self, face: Face, c: char) -> Option<(&FontVec, GlyphId)> {
        let i = self.idx(face)?;
        let f = &self.fonts[i].1;
        let g = f.glyph_id(c);
        if g.0 != 0 {
            return Some((f, g));
        }
        for (_, o) in &self.fonts {
            let g2 = o.glyph_id(c);
            if g2.0 != 0 {
                return Some((o, g2));
            }
        }
        Some((f, g))
    }

    fn scale(f: &FontVec, px: f32) -> PxScale {
        let upem = f.units_per_em().unwrap_or(1000.0);
        PxScale::from(px * f.height_unscaled() / upem)
    }

    fn advance(&self, face: Face, c: char, px: f32) -> f32 {
        match self.pick(face, c) {
            Some((f, g)) => f.as_scaled(Self::scale(f, px)).h_advance(g),
            None => 0.0,
        }
    }

    fn glyph(&mut self, face: Face, c: char, px: f32) -> Option<&Glyph> {
        let key = (face, c, (px * 4.0) as u32);
        if !self.cache.contains_key(&key) {
            if self.cache.len() > 600 {
                self.cache.clear();
            }
            let g = self.pick(face, c).and_then(|(f, gid)| {
                let glyph = gid.with_scale_and_position(Self::scale(f, px), point(0.0, 0.0));
                let og = f.outline_glyph(glyph)?;
                let b = og.px_bounds();
                let w = b.width().ceil() as usize;
                let h = b.height().ceil() as usize;
                let mut bmp = vec![0u8; w * h];
                og.draw(|x, y, cov| {
                    let i = y as usize * w + x as usize;
                    if i < bmp.len() {
                        bmp[i] = (cov.clamp(0.0, 1.0) * 255.0) as u8;
                    }
                });
                Some(Glyph { w, h, left: b.min.x.floor() as i32, top: b.min.y.floor() as i32, bmp })
            });
            self.cache.insert(key, g);
        }
        self.cache.get(&key).and_then(|g| g.as_ref())
    }

    pub fn line_height(&self, face: Face, px: f32) -> f32 {
        match self.idx(face) {
            Some(i) => {
                let f = &self.fonts[i].1;
                let s = f.as_scaled(Self::scale(f, px));
                s.height() + s.line_gap()
            }
            None => px * 1.3,
        }
    }

    pub fn ascent(&self, face: Face, px: f32) -> f32 {
        match self.idx(face) {
            Some(i) => {
                let f = &self.fonts[i].1;
                f.as_scaled(Self::scale(f, px)).ascent()
            }
            None => px,
        }
    }

    pub fn width(&mut self, face: Face, px: f32, s: &str) -> f32 {
        s.chars().map(|c| self.advance(face, c, px)).sum()
    }

    /// Greedy word wrap.
    pub fn wrap(&mut self, face: Face, px: f32, s: &str, max_w: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut cur = String::new();
        for word in s.split(' ') {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
            if self.width(face, px, &cand) > max_w && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }

    /// Draws text with its baseline at (x, y). Color is straight RGBA.
    pub fn draw(&mut self, pm: &mut Pixmap, face: Face, px: f32, x: f32, y: f32, s: &str, rgba: [u8; 4]) {
        let pw = pm.width() as i32;
        let ph = pm.height() as i32;
        let mut pen = x;
        for c in s.chars() {
            let adv = self.advance(face, c, px);
            let bx = pen.round() as i32;
            let by = y.round() as i32;
            if let Some(g) = self.glyph(face, c, px) {
                let data = pm.data_mut();
                for row in 0..g.h {
                    let py = by + g.top + row as i32;
                    if py < 0 || py >= ph {
                        continue;
                    }
                    for col in 0..g.w {
                        let pxx = bx + g.left + col as i32;
                        if pxx < 0 || pxx >= pw {
                            continue;
                        }
                        let cov = g.bmp[row * g.w + col] as u32;
                        if cov == 0 {
                            continue;
                        }
                        let a = cov * rgba[3] as u32 / 255;
                        let i = ((py * pw + pxx) * 4) as usize;
                        let inv = 255 - a;
                        for k in 0..3 {
                            let src = rgba[k] as u32 * a / 255;
                            data[i + k] = (src + data[i + k] as u32 * inv / 255) as u8;
                        }
                        data[i + 3] = (a + data[i + 3] as u32 * inv / 255) as u8;
                    }
                }
            }
            pen += adv;
        }
    }

    /// Draws text centered horizontally on `cx`.
    pub fn draw_centered(&mut self, pm: &mut Pixmap, face: Face, px: f32, cx: f32, y: f32, s: &str, rgba: [u8; 4]) {
        let w = self.width(face, px, s);
        self.draw(pm, face, px, cx - w / 2.0, y, s, rgba);
    }
}
