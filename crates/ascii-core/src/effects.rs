// The pixel effects. Sizes arrive already multiplied by the render scale.
use crate::cells::hash01;
use crate::pixmap::resample;
use rayon::prelude::*;

/// One box-blur pass of radius r over an image with C bytes per pixel, horizontally then vertically.
fn box_pass<const C: usize>(src: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let n = (2 * r + 1) as u32;
    let mut tmp = vec![0u8; src.len()];
    tmp.par_chunks_mut(w * C).zip(src.par_chunks(w * C)).for_each(|(d, s)| {
        let mut sum = [0u32; C];
        for k in 0..=2 * r {
            let x = (k as isize - r as isize).clamp(0, w as isize - 1) as usize;
            for c in 0..C {
                sum[c] += s[x * C + c] as u32;
            }
        }
        for x in 0..w {
            for c in 0..C {
                d[x * C + c] = ((sum[c] + n / 2) / n) as u8;
            }
            let add = (x + r + 1).min(w - 1);
            let sub = (x as isize - r as isize).max(0) as usize;
            for c in 0..C {
                sum[c] = sum[c] + s[add * C + c] as u32 - s[sub * C + c] as u32;
            }
        }
    });
    let mut out = vec![0u8; src.len()];
    out.par_chunks_mut(w * C).enumerate().for_each(|(y, d)| {
        let mut sum = vec![0u32; w * C];
        for k in 0..=2 * r {
            let yy = (y as isize + k as isize - r as isize).clamp(0, h as isize - 1) as usize;
            for (a, b) in sum.iter_mut().zip(&tmp[yy * w * C..(yy + 1) * w * C]) {
                *a += *b as u32;
            }
        }
        for (o, a) in d.iter_mut().zip(&sum) {
            *o = ((*a + n / 2) / n) as u8;
        }
    });
    out
}

/// A Gaussian-like blur (three box passes) of an image with C bytes per pixel (1 or 4). Wide blurs are done on a
/// shrunken copy, which looks the same and costs far less.
pub fn blur<const C: usize>(src: &[u8], w: usize, h: usize, sigma: f32) -> Vec<u8> {
    if sigma < 0.3 || w < 2 || h < 2 {
        return src.to_vec();
    }
    let f = ((sigma / 3.0).floor() as usize).clamp(1, 16).min(w / 2).min(h / 2).max(1);
    let (sw, sh) = ((w / f).max(1), (h / f).max(1));
    let small = if f > 1 {
        resample(src, w as u32, h as u32, C, (0.0, 0.0, w as f64, h as f64), sw as u32, sh as u32)
    } else {
        src.to_vec()
    };
    let r = ((sigma / f as f32).round() as usize).max(1);
    let mut b = small;
    for _ in 0..3 {
        b = box_pass::<C>(&b, sw, sh, r);
    }
    if f > 1 {
        resample(&b, sw as u32, sh as u32, C, (0.0, 0.0, sw as f64, sh as f64), w as u32, h as u32)
    } else {
        b
    }
}

/// Chromatic aberration on the text layer (premultiplied RGBA): red slides left and blue right by `a` pixels.
pub fn aberrate(layer: &mut [u8], w: usize, a: usize) {
    if a == 0 || w <= a {
        return;
    }
    layer.par_chunks_mut(w * 4).for_each(|row| {
        let src = row.to_vec();
        for x in 0..w {
            let l = &src[(x + a).min(w - 1) * 4..];
            let r = &src[x.saturating_sub(a) * 4..];
            let o = &mut row[x * 4..x * 4 + 4];
            o[0] = l[0];
            o[2] = r[2];
            o[3] = o[3].max(l[3]).max(r[3]);
        }
    });
}

/// Darkens the lower half of every `spacing` rows by `strength` (0..1).
pub fn scanlines(img: &mut [u8], w: usize, spacing: usize, strength: f32) {
    let k = ((1.0 - strength).clamp(0.0, 1.0) * 256.0) as u32;
    img.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        if y % spacing >= spacing / 2 {
            for p in row.chunks_exact_mut(4) {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * k) >> 8) as u8;
                }
            }
        }
    });
}

/// Film grain: the same random offset on all three channels of a pixel.
pub fn grain(img: &mut [u8], w: usize, amount: f32, seed: u32) {
    let amp = amount * 64.0;
    img.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for (x, p) in row.chunks_exact_mut(4).enumerate() {
            let n = ((hash01(x as u32, y as u32, seed ^ 0x51ED_270B) - 0.5) * 2.0 * amp) as i32;
            for c in &mut p[..3] {
                *c = (*c as i32 + n).clamp(0, 255) as u8;
            }
        }
    });
}
