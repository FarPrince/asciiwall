// From image to cells: the average colour (and mask value) under every cell, then tone, strength, the character
// and the colour of each.
use crate::atlas::{Grid, Kind, BRAILLE_BITS};
use crate::pixmap::{resample, Pixmap, Placement};
use crate::settings::{parse_colour, Settings};

/// The image averaged over a grid: RGBA per cell (alpha 0: the image does not reach there) and the mask per cell.
pub struct Samples {
    pub cols: usize,
    pub rows: usize,
    pub rgba: Vec<u8>,
    pub mask: Vec<u8>,
}

/// Averages the placed image over cols x rows cells of cw x ch pixels starting at (ox, oy), all in wallpaper pixels.
/// `mask` is one byte per source pixel.
pub fn sample(src: &Pixmap, mask: Option<&[u8]>, p: Placement, ox: f64, oy: f64, cw: f64, ch: f64, cols: usize, rows: usize) -> Samples {
    let mut out = Samples { cols, rows, rgba: vec![0; cols * rows * 4], mask: vec![255; cols * rows] };
    // the cells whose centre is on the image
    let c0 = (((p.x - ox) / cw - 0.5).ceil().max(0.0)) as usize;
    let c1 = ((((p.x + p.w - ox) / cw - 0.5).floor() + 1.0).clamp(0.0, cols as f64)) as usize;
    let r0 = (((p.y - oy) / ch - 0.5).ceil().max(0.0)) as usize;
    let r1 = ((((p.y + p.h - oy) / ch - 0.5).floor() + 1.0).clamp(0.0, rows as f64)) as usize;
    if c1 <= c0 || r1 <= r0 {
        return out;
    }
    let (sw, sh) = (src.w as f64, src.h as f64);
    let (l, t) = p.to_source(ox + c0 as f64 * cw, oy + r0 as f64 * ch, sw, sh);
    let (r, b) = p.to_source(ox + c1 as f64 * cw, oy + r1 as f64 * ch, sw, sh);
    let (nw, nh) = ((c1 - c0) as u32, (r1 - r0) as u32);
    let part = resample(&src.rgba, src.w, src.h, 4, (l, t, r - l, b - t), nw, nh);
    let mpart = mask
        .filter(|m| m.len() == src.w as usize * src.h as usize)
        .map(|m| resample(m, src.w, src.h, 1, (l, t, r - l, b - t), nw, nh));
    for y in 0..nh as usize {
        let o = (r0 + y) * cols + c0;
        out.rgba[o * 4..(o + nw as usize) * 4].copy_from_slice(&part[y * nw as usize * 4..(y + 1) * nw as usize * 4]);
        if let Some(m) = &mpart {
            out.mask[o..o + nw as usize].copy_from_slice(&m[y * nw as usize..(y + 1) * nw as usize]);
        }
    }
    out
}

/// What is drawn in each cell: the atlas tile, the colour, and the opacity (0: nothing is drawn).
pub struct Layout {
    pub cols: usize,
    pub rows: usize,
    pub tile: Vec<u16>,
    pub colour: Vec<[u8; 3]>,
    pub alpha: Vec<u8>,
    /// Cells that hold image but were blanked by the shadow cutoff or the cutout (for the "show blanked" view)
    pub blanked: Vec<bool>,
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    if b <= a {
        return if x >= a { 1.0 } else { 0.0 };
    }
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Brightness 0..1 of a colour after the tone controls.
pub fn tone(s: &Settings, rgb: &[u8]) -> f32 {
    let mut l = (0.2126 * rgb[0] as f32 + 0.7152 * rgb[1] as f32 + 0.0722 * rgb[2] as f32) / 255.0;
    if s.invert {
        l = 1.0 - l;
    }
    l += s.brightness / 100.0 * 0.5;
    let k = if s.contrast >= 0.0 { 1.0 + s.contrast / 100.0 * 2.0 } else { 1.0 + s.contrast / 100.0 };
    l = ((l - 0.5) * k + 0.5).clamp(0.0, 1.0);
    if s.gamma != 1.0 {
        l = l.powf(1.0 / s.gamma);
    }
    l
}

/// A stable pseudo-random number in 0..1 for a cell.
pub fn hash01(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// `sub` is the image sampled at 2 x 4 points per cell, for Braille; `n` the number of tiles in the atlas.
pub fn layout(s: &Settings, grid: &Grid, cells: &Samples, sub: Option<&Samples>, kind: Kind, n: usize) -> Layout {
    let (cols, rows) = (cells.cols, cells.rows);
    let count = cols * rows;
    let mut lum: Vec<f32> = cells.rgba.chunks_exact(4).map(|p| tone(s, p)).collect();

    if s.edge_boost > 0.0 && cols > 2 && rows > 2 {
        let src = lum.clone();
        let at = |x: usize, y: usize| src[y * cols + x];
        for y in 1..rows - 1 {
            for x in 1..cols - 1 {
                let gx = at(x + 1, y - 1) + 2.0 * at(x + 1, y) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2.0 * at(x - 1, y) - at(x - 1, y + 1);
                let gy = at(x - 1, y + 1) + 2.0 * at(x, y + 1) + at(x + 1, y + 1) - at(x - 1, y - 1) - 2.0 * at(x, y - 1) - at(x + 1, y - 1);
                let e = (gx * gx + gy * gy).sqrt() / 4.0;
                lum[y * cols + x] = (src[y * cols + x] + e * s.edge_boost / 100.0 * 1.5).min(1.0);
            }
        }
    }

    let cut = s.shadow_cutoff / 100.0;
    let soft = s.shadow_softness / 100.0 * 0.5;
    let dim = 1.0 - s.cutout_dim / 100.0;
    let jitter = s.jitter / 100.0;
    let ordered = s.jitter_mode == "ordered";
    // the cell's offset in -0.5..0.5: random, or the next step of a 4 x 4 dither pattern
    let wobble = |x: u32, y: u32| if ordered { (BAYER[(y % 4) as usize][(x % 4) as usize] as f32 + 0.5) / 16.0 - 0.5 } else { hash01(x, y, s.seed) - 0.5 };
    let cj = s.colour_jitter / 100.0;
    let text = parse_colour(&s.text_colour);
    let to = parse_colour(&s.gradient_to);
    let (ga_x, ga_y) = (s.gradient_angle.to_radians().cos(), s.gradient_angle.to_radians().sin());
    // the gradient runs across the wallpaper's extent along its direction
    let ext = (s.width as f32 * ga_x.abs() + s.height as f32 * ga_y.abs()).max(1.0);
    let sat = s.saturation / 100.0;
    let lift = s.colour_lift / 100.0;
    let gain = s.colour_gain / 100.0;

    let mut out = Layout {
        cols,
        rows,
        tile: vec![0; count],
        colour: vec![[0; 3]; count],
        alpha: vec![0; count],
        blanked: vec![false; count],
    };
    for i in 0..count {
        let px = &cells.rgba[i * 4..i * 4 + 4];
        let cover = px[3] as f32 / 255.0;
        if cover <= 0.0 {
            continue;
        }
        let (x, y) = ((i % cols) as u32, (i / cols) as u32);
        let l = lum[i];
        let shadow = if cut <= 0.0 { 1.0 } else { smoothstep(cut, cut + soft, l) };
        let m = cells.mask[i] as f32 / 255.0;
        let keep = if !s.cutout_enabled {
            1.0
        } else {
            match s.cutout_output.as_str() {
                "background" => 1.0 - m,
                "dim" => m + (1.0 - m) * dim,
                _ => m,
            }
        };
        let strength = shadow * keep * cover;
        if strength < 0.02 {
            out.blanked[i] = true;
            continue;
        }

        let tile = if kind == Kind::Braille {
            let mut bits = 0usize;
            if let Some(sub) = sub {
                for (row, cols_bits) in BRAILLE_BITS.iter().enumerate() {
                    for (col, &bit) in cols_bits.iter().enumerate() {
                        let (sx, sy) = (x as usize * 2 + col, y as usize * 4 + row);
                        let sp = &sub.rgba[(sy * sub.cols + sx) * 4..(sy * sub.cols + sx) * 4 + 4];
                        let v = tone(s, sp) * strength;
                        let mut th = (BAYER[sy % 4][sx % 4] as f32 + 0.5) / 16.0;
                        if !ordered {
                            th += (hash01(sx as u32, sy as u32, s.seed) - 0.5) * jitter;
                        }
                        if v > th.clamp(0.03, 0.97) {
                            bits |= 1 << bit;
                        }
                    }
                }
            }
            bits
        } else {
            let v = l * strength + wobble(x, y) * jitter;
            ((v * n as f32) as isize).clamp(0, n as isize - 1) as usize
        };

        let mut c = [px[0] as f32, px[1] as f32, px[2] as f32];
        match s.colour_mode.as_str() {
            "single" => c = [text[0] as f32, text[1] as f32, text[2] as f32],
            "gradient" => {
                let cx = grid.x0 + (x as f32 + 0.5) * grid.cw - s.width as f32 / 2.0;
                let cy = grid.y0 + (y as f32 + 0.5) * grid.ch - s.height as f32 / 2.0;
                let t = ((cx * ga_x + cy * ga_y) / ext + 0.5).clamp(0.0, 1.0);
                for k in 0..3 {
                    c[k] = text[k] as f32 + (to[k] as f32 - text[k] as f32) * t;
                }
            }
            mode => {
                if mode == "boosted" {
                    let g = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
                    for v in &mut c {
                        *v = (g + (*v - g) * sat).clamp(0.0, 255.0);
                    }
                }
                if gain != 1.0 {
                    for v in &mut c {
                        *v = (*v * gain).min(255.0);
                    }
                }
                if lift > 0.0 {
                    let mx = c[0].max(c[1]).max(c[2]);
                    if mx > 0.0 {
                        let k = 1.0 + (255.0 / mx - 1.0) * lift;
                        for v in &mut c {
                            *v = (*v * k).min(255.0);
                        }
                    }
                }
            }
        }
        if cj > 0.0 && s.colour_mode != "single" {
            // a small turn of the hue (around the grey axis) and a change of brightness, different in every cell
            let turn = (hash01(x, y, s.seed ^ 0x1F3D) - 0.5) * cj * 1.6;
            let gain = 1.0 + (hash01(x, y, s.seed ^ 0x77A1) - 0.5) * cj * 0.9;
            let (sn, cs) = turn.sin_cos();
            let yy = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
            let ii = 0.596 * c[0] - 0.274 * c[1] - 0.322 * c[2];
            let qq = 0.211 * c[0] - 0.523 * c[1] + 0.312 * c[2];
            let (i2, q2) = (ii * cs - qq * sn, ii * sn + qq * cs);
            c = [yy + 0.956 * i2 + 0.621 * q2, yy - 0.272 * i2 - 0.647 * q2, yy - 1.106 * i2 + 1.703 * q2];
            for v in &mut c {
                *v = (*v * gain).clamp(0.0, 255.0);
            }
        }
        out.tile[i] = tile as u16;
        out.colour[i] = [c[0].round() as u8, c[1].round() as u8, c[2].round() as u8];
        out.alpha[i] = (strength * 255.0).round().clamp(1.0, 255.0) as u8;
    }
    out
}
