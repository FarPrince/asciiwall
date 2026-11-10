// The cutout mask: the model's matte (or nothing), a threshold and feather on it, and the brush strokes on top.
// Strokes are kept apart from the matte, so running the model again never loses them.
use crate::effects;
use rayon::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    /// true paints "keep", false paints "remove"
    pub keep: bool,
    /// in source pixels
    pub radius: f32,
    /// the path, in source pixels
    pub points: Vec<(f32, f32)>,
}

/// The matte after the threshold and the feather, one byte per source pixel (255 keeps).
/// Without a matte everything is kept.
pub fn base(matte: Option<&[u8]>, w: usize, h: usize, threshold: f32, feather: f32) -> Vec<u8> {
    match matte.filter(|m| m.len() == w * h) {
        Some(src) => {
            // a soft step around the threshold: the matte's own edges stay smooth, the half-sure areas are decided
            let t = (threshold / 100.0).clamp(0.01, 0.99) * 255.0;
            let k = 24.0f32;
            let lut: Vec<u8> = (0..256)
                .map(|v| {
                    let x = ((v as f32 - (t - k)) / (2.0 * k)).clamp(0.0, 1.0);
                    (x * x * (3.0 - 2.0 * x) * 255.0).round() as u8
                })
                .collect();
            let out: Vec<u8> = src.par_iter().map(|&v| lut[v as usize]).collect();
            if feather > 0.0 { effects::blur::<1>(&out, w, h, feather) } else { out }
        }
        None => vec![255u8; w * h],
    }
}

/// The mask the renderer uses: the base with every stroke painted over it, in order.
pub fn compose(matte: Option<&[u8]>, w: usize, h: usize, threshold: f32, feather: f32, strokes: &[Stroke]) -> Vec<u8> {
    let mut m = base(matte, w, h, threshold, feather);
    for s in strokes {
        paint(&mut m, w, h, s);
    }
    m
}

/// Stamps a stroke: a round brush dragged along the path, with a one-pixel soft edge.
pub fn paint(m: &mut [u8], w: usize, h: usize, s: &Stroke) {
    let r = s.radius.max(0.5);
    let target: f32 = if s.keep { 255.0 } else { 0.0 };
    let seg = |m: &mut [u8], a: (f32, f32), b: (f32, f32)| {
        let x0 = ((a.0.min(b.0) - r - 1.0).floor().max(0.0)) as usize;
        let y0 = ((a.1.min(b.1) - r - 1.0).floor().max(0.0)) as usize;
        let x1 = ((a.0.max(b.0) + r + 2.0).ceil().min(w as f32)) as usize;
        let y1 = ((a.1.max(b.1) + r + 2.0).ceil().min(h as f32)) as usize;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = if len2 > 0.0 { (((px - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
                let d = ((px - a.0 - t * dx).powi(2) + (py - a.1 - t * dy).powi(2)).sqrt();
                let cov = (r + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let v = &mut m[y * w + x];
                    *v = (*v as f32 + (target - *v as f32) * cov).round() as u8;
                }
            }
        }
    };
    match s.points.len() {
        0 => {}
        1 => seg(m, s.points[0], s.points[0]),
        _ => {
            for p in s.points.windows(2) {
                seg(m, p[0], p[1]);
            }
        }
    }
}
