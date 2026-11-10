// The grid of character cells, and the atlas: every character of the chosen set drawn once as a coverage tile.
use crate::fonts::Font;
use crate::settings::Settings;
use ab_glyph::{point, Font as _};

pub const SIMPLE: &str = " .:-=+*#%@";
pub const DENSE: &str = " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";
pub const BINARY: &str = " 01";
pub const BLOCKS: &str = " ░▒▓█";

/// The cells of a wallpaper at export size. Cell sizes are whole pixels there, so characters sit on a crisp grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    pub cw: f32,
    pub ch: f32,
    /// Where the first cell starts (zero or negative: the grid is centred, the outer cells may be cut).
    pub x0: f32,
    pub y0: f32,
}

impl Grid {
    pub fn new(s: &Settings, font: &Font) -> Grid {
        let (adv, _, _) = font.em_metrics();
        let cw = (adv * s.font_size).round().max(2.0);
        let ch = (s.font_size * s.line_height).round().max(2.0);
        let cols = (s.width as f32 / cw).ceil() as usize;
        let rows = (s.height as f32 / ch).ceil() as usize;
        Grid {
            cols,
            rows,
            cw,
            ch,
            x0: ((s.width as f32 - cols as f32 * cw) / 2.0).floor(),
            y0: ((s.height as f32 - rows as f32 * ch) / 2.0).floor(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A ramp of font glyphs, lightest first.
    Glyphs,
    /// Five shades drawn as dither patterns.
    Blocks,
    /// 256 dot patterns; the tile index is the dot bit mask.
    Braille,
}

pub struct Atlas {
    pub kind: Kind,
    pub n: usize,
    /// Tile size in pixels: the cell plus padding, as glyphs may reach outside their cell.
    pub tw: usize,
    pub th: usize,
    pub pad_x: i32,
    pub pad_y: i32,
    /// n tiles of tw x th coverage bytes
    pub cov: Vec<u8>,
    /// Per tile, the box that holds its ink: x0, y0, x1, y1 (x1 <= x0: an empty tile)
    pub bbox: Vec<[u16; 4]>,
    /// The character each tile stands for, for exporting as text
    pub chars: Vec<char>,
}

impl Atlas {
    pub fn tile(&self, i: usize) -> &[u8] {
        &self.cov[i * self.tw * self.th..(i + 1) * self.tw * self.th]
    }
    pub fn is_blank(&self, i: usize) -> bool {
        let b = self.bbox[i];
        b[2] <= b[0]
    }
}

pub fn kind_of(s: &Settings) -> Kind {
    match s.charset.as_str() {
        "blocks" => Kind::Blocks,
        "braille" => Kind::Braille,
        _ => Kind::Glyphs,
    }
}

/// The characters of the chosen set, in the order given (not yet by ink).
fn charset_chars(s: &Settings) -> Vec<char> {
    let text = match s.charset.as_str() {
        "dense" => DENSE,
        "binary" => BINARY,
        "custom" => s.custom_chars.as_str(),
        _ => SIMPLE,
    };
    let mut out: Vec<char> = Vec::new();
    for c in text.chars().filter(|c| !c.is_control()) {
        if !out.contains(&c) && out.len() < 256 {
            out.push(c);
        }
    }
    if out.is_empty() {
        out = SIMPLE.chars().collect();
    }
    out
}

/// Draws one glyph into a tile. `ox` is where the cell starts in the tile, `baseline` the baseline's y.
fn raster(font: &Font, c: char, css_px: f32, cell_w: f32, ox: f32, baseline: f32, tw: usize, th: usize, out: &mut [u8]) {
    let scale = font.px_scale(css_px);
    let id = font.font.glyph_id(c);
    let upm = font.font.units_per_em().unwrap_or(1000.0);
    let adv = font.font.h_advance_unscaled(id) / upm * css_px;
    let glyph = id.with_scale_and_position(scale, point(ox + (cell_w - adv) / 2.0, baseline));
    if let Some(o) = font.font.outline_glyph(glyph) {
        let b = o.px_bounds();
        let (bx, by) = (b.min.x as i32, b.min.y as i32);
        o.draw(|x, y, c| {
            let (px, py) = (bx + x as i32, by + y as i32);
            if px >= 0 && py >= 0 && (px as usize) < tw && (py as usize) < th {
                let v = (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                let p = &mut out[py as usize * tw + px as usize];
                *p = (*p).max(v);
            }
        });
    }
}

/// The ramp, lightest first. The built-in sets keep their own well-known order; a custom set is ordered by how much
/// ink each character has in this font, so it can be typed in any order.
pub fn ramp(s: &Settings, font: &Font) -> Vec<char> {
    let chars = charset_chars(s);
    if s.charset != "custom" {
        return chars;
    }
    let px = s.font_size.max(24.0); // measured large enough to tell near-equal glyphs apart
    let (adv, asc, _) = font.em_metrics();
    let (tw, th) = ((adv * px * 2.0).ceil() as usize + 2, (px * 2.0).ceil() as usize);
    let mut inked: Vec<(u64, usize, char)> = chars
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let mut t = vec![0u8; tw * th];
            raster(font, c, px, adv * px, adv * px * 0.5, px * 0.5 + asc * px, tw, th, &mut t);
            (t.iter().map(|&v| v as u64).sum(), i, c)
        })
        .collect();
    inked.sort_by_key(|&(ink, i, _)| (ink, i));
    inked.into_iter().map(|(_, _, c)| c).collect()
}

fn bbox_of(t: &[u8], tw: usize, th: usize) -> [u16; 4] {
    let (mut x0, mut y0, mut x1, mut y1) = (tw, th, 0usize, 0usize);
    for y in 0..th {
        for x in 0..tw {
            if t[y * tw + x] != 0 {
                x0 = x0.min(x);
                x1 = x1.max(x + 1);
                y0 = y0.min(y);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x1 <= x0 { [0, 0, 0, 0] } else { [x0 as u16, y0 as u16, x1 as u16, y1 as u16] }
}

/// Braille's dot order: dots 1–3 down the left column, 4–6 down the right, 7 and 8 at the bottom.
pub const BRAILLE_BITS: [[u8; 2]; 4] = [[0, 3], [1, 4], [2, 5], [6, 7]];

pub fn build(s: &Settings, font: &Font, grid: &Grid, scale: f32) -> Atlas {
    let kind = kind_of(s);
    let (cws, chs) = (grid.cw * scale, grid.ch * scale);
    match kind {
        Kind::Glyphs => {
            let chars = ramp(s, font);
            let px = s.font_size * scale;
            let (_, asc, desc) = font.em_metrics();
            let pad_x = (cws * 0.25).ceil() as i32;
            let pad_y = (px * 0.3).ceil() as i32;
            let tw = cws.ceil() as usize + 2 * pad_x as usize;
            let th = chs.ceil() as usize + 2 * pad_y as usize;
            let baseline = pad_y as f32 + (chs - (asc - desc) * px) / 2.0 + asc * px;
            let n = chars.len();
            let mut cov = vec![0u8; n * tw * th];
            for (i, &c) in chars.iter().enumerate() {
                raster(font, c, px, cws, pad_x as f32, baseline, tw, th, &mut cov[i * tw * th..(i + 1) * tw * th]);
            }
            let bbox = (0..n).map(|i| bbox_of(&cov[i * tw * th..(i + 1) * tw * th], tw, th)).collect();
            Atlas { kind, n, tw, th, pad_x, pad_y, cov, bbox, chars }
        }
        Kind::Blocks => {
            let (tw, th) = (cws.ceil().max(1.0) as usize, chs.ceil().max(1.0) as usize);
            let d = ((cws / 4.0).round() as usize).max(1); // one dither dot
            let n = 5;
            let mut cov = vec![0u8; n * tw * th];
            for level in 1..n {
                let t = &mut cov[level * tw * th..(level + 1) * tw * th];
                for y in 0..th {
                    for x in 0..tw {
                        let (i, j) = ((x / d) % 2, (y / d) % 2);
                        let on = match level {
                            1 => i == 0 && j == 0,
                            2 => i == j,
                            3 => !(i == 1 && j == 1),
                            _ => true,
                        };
                        t[y * tw + x] = if on { 255 } else { 0 };
                    }
                }
            }
            let bbox = (0..n).map(|i| bbox_of(&cov[i * tw * th..(i + 1) * tw * th], tw, th)).collect();
            Atlas { kind, n, tw, th, pad_x: 0, pad_y: 0, cov, bbox, chars: BLOCKS.chars().collect() }
        }
        Kind::Braille => {
            let (tw, th) = (cws.ceil().max(1.0) as usize, chs.ceil().max(1.0) as usize);
            let r = (cws.min(chs / 2.0) * 0.19).max(0.5);
            let n = 256;
            let mut cov = vec![0u8; n * tw * th];
            // each dot once, then every pattern is the brightest of its dots
            let mut dots = vec![vec![0u8; tw * th]; 8];
            for (row, bits) in BRAILLE_BITS.iter().enumerate() {
                for (col, &bit) in bits.iter().enumerate() {
                    let (cx, cy) = (cws * (0.27 + 0.46 * col as f32), chs * (row as f32 + 0.5) / 4.0);
                    for y in 0..th {
                        for x in 0..tw {
                            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                            dots[bit as usize][y * tw + x] = ((r + 0.5 - d).clamp(0.0, 1.0) * 255.0) as u8;
                        }
                    }
                }
            }
            for i in 0..n {
                let t = &mut cov[i * tw * th..(i + 1) * tw * th];
                for (bit, dot) in dots.iter().enumerate() {
                    if i & (1 << bit) != 0 {
                        for (a, b) in t.iter_mut().zip(dot) {
                            *a = (*a).max(*b);
                        }
                    }
                }
            }
            let bbox = (0..n).map(|i| bbox_of(&cov[i * tw * th..(i + 1) * tw * th], tw, th)).collect();
            let chars = (0..n).map(|i| char::from_u32(0x2800 + i as u32).unwrap()).collect();
            Atlas { kind, n, tw, th, pad_x: 0, pad_y: 0, cov, bbox, chars }
        }
    }
}
