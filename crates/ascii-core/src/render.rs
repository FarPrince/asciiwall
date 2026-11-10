// The renderer: settings + image (+ mask, + background image) in, pixels out. One function serves the export
// (scale 1) and the preview (a smaller scale); the grid is always worked out at export size.
use crate::atlas::{self, Atlas, Grid, Kind};
use crate::cells::{self, Layout, Samples};
use crate::effects;
use crate::fonts::Font;
use crate::pixmap::{draw_placed, place, resample, Pixmap};
use crate::settings::{parse_colour, Settings};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View {
    Normal,
    /// The image itself with the removed parts tinted: for brushing the cutout.
    Matte,
    /// The render, with the cells that were blanked tinted.
    Blanked,
}

pub struct Scene<'a> {
    pub settings: &'a Settings,
    pub source: &'a Pixmap,
    /// One byte per source pixel: 255 keeps, 0 removes. Used when the cutout is on.
    pub mask: Option<&'a [u8]>,
    /// Changes whenever the mask's contents do (the caches are keyed on it).
    pub mask_rev: u64,
    /// The background image when settings.bg_image names a file ("source" uses the source image).
    pub background: Option<&'a Pixmap>,
    pub font: &'a Font,
    pub scale: f32,
    pub view: View,
}

pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
    pub cols: usize,
    pub rows: usize,
}

/// What a render can reuse from the one before it: dragging a colour slider should not resample the image.
#[derive(Default)]
pub struct Cache {
    atlas: Option<(String, Arc<Atlas>)>,
    samples: Option<(String, Arc<(Samples, Option<Samples>)>)>,
    background: Option<(String, Arc<Vec<u8>>)>,
}

fn out_size(s: &Settings, scale: f32) -> (usize, usize) {
    (
        ((s.width as f32 * scale).round() as usize).max(1),
        ((s.height as f32 * scale).round() as usize).max(1),
    )
}

fn get_atlas(scene: &Scene, grid: &Grid, cache: &mut Cache) -> Arc<Atlas> {
    let s = scene.settings;
    let key = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}",
        scene.font.family, scene.font.bold, s.font_size, s.line_height, s.charset, s.custom_chars, scene.scale, s.width
    );
    if let Some((k, a)) = &cache.atlas {
        if *k == key {
            return a.clone();
        }
    }
    let a = Arc::new(atlas::build(s, scene.font, grid, scene.scale));
    cache.atlas = Some((key, a.clone()));
    a
}

fn get_samples(scene: &Scene, grid: &Grid, kind: Kind, cache: &mut Cache) -> Arc<(Samples, Option<Samples>)> {
    let s = scene.settings;
    let use_mask = s.cutout_enabled && scene.mask.is_some();
    let key = format!(
        "{}|{}|{}|{}|{}|{}|{:?}|{}x{}|{:?}|{}",
        scene.source.id, s.fit, s.scale, s.offset_x, s.offset_y, use_mask, grid, s.width, s.height, kind,
        if use_mask { scene.mask_rev } else { 0 }
    );
    if let Some((k, v)) = &cache.samples {
        if *k == key {
            return v.clone();
        }
    }
    let p = place(s.fit.as_str(), s.scale, s.offset_x, s.offset_y, s.width as f64, s.height as f64, scene.source.w as f64, scene.source.h as f64);
    let mask = if use_mask { scene.mask } else { None };
    let (ox, oy, cw, ch) = (grid.x0 as f64, grid.y0 as f64, grid.cw as f64, grid.ch as f64);
    let main = cells::sample(scene.source, mask, p, ox, oy, cw, ch, grid.cols, grid.rows);
    let sub = (kind == Kind::Braille)
        .then(|| cells::sample(scene.source, None, p, ox, oy, cw / 2.0, ch / 4.0, grid.cols * 2, grid.rows * 4));
    let v = Arc::new((main, sub));
    cache.samples = Some((key, v.clone()));
    v
}

/// The opaque backdrop: the background colour, with the background image (placed, blurred, dimmed) over it.
fn get_background(scene: &Scene, w: usize, h: usize, cache: &mut Cache) -> Arc<Vec<u8>> {
    let s = scene.settings;
    let img = match s.bg_image.as_str() {
        "" => None,
        "source" => Some(scene.source),
        _ => scene.background,
    };
    let key = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}x{}",
        img.map(|i| i.id).unwrap_or(0), s.bg_colour, s.bg_fit, s.bg_scale, s.bg_x, s.bg_y, s.bg_blur, s.bg_dim, w, h
    );
    if let Some((k, v)) = &cache.background {
        if *k == key {
            return v.clone();
        }
    }
    let bg = parse_colour(&s.bg_colour);
    let mut buf: Vec<u8> = [bg[0], bg[1], bg[2], 255].repeat(w * h);
    if let Some(img) = img {
        let p = place(s.bg_fit.as_str(), s.bg_scale, s.bg_x, s.bg_y, w as f64, h as f64, img.w as f64, img.h as f64);
        draw_placed(img, p, w as u32, h as u32, &mut buf);
        if s.bg_blur > 0.0 {
            buf = effects::blur::<4>(&buf, w, h, s.bg_blur * scene.scale / 2.0);
        }
        if s.bg_dim > 0.0 {
            let k = (s.bg_dim / 100.0 * 256.0) as u32;
            buf.par_chunks_mut(4).for_each(|p| {
                for c in 0..3 {
                    p[c] = ((p[c] as u32 * (256 - k) + bg[c] as u32 * k) >> 8) as u8;
                }
                p[3] = 255;
            });
        }
    }
    let v = Arc::new(buf);
    cache.background = Some((key, v.clone()));
    v
}

fn cell_px(origin: f32, i: usize, size: f32) -> i32 {
    (origin + i as f32 * size).round() as i32
}

/// The text layer: every cell's tile in its colour, as premultiplied RGBA. Drawn in bands of pixel rows, in parallel.
fn draw_text(layout: &Layout, atlas: &Atlas, grid: &Grid, scale: f32, w: usize, h: usize, cancel: &AtomicBool) -> Vec<u8> {
    let mut layer = vec![0u8; w * h * 4];
    let (cws, chs) = (grid.cw * scale, grid.ch * scale);
    let (gx, gy) = (grid.x0 * scale, grid.y0 * scale);
    let band = (chs.ceil() as usize).max(16);
    layer.par_chunks_mut(band * w * 4).enumerate().for_each(|(bi, px)| {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let y0 = (bi * band) as i32;
        let y1 = y0 + (px.len() / (w * 4)) as i32;
        let lo = (((y0 - atlas.th as i32 + atlas.pad_y) as f32 - gy) / chs).floor() as i64 - 1;
        let hi = (((y1 + atlas.pad_y) as f32 - gy) / chs).ceil() as i64 + 1;
        for r in lo.max(0)..hi.min(layout.rows as i64) {
            let r = r as usize;
            let ty = cell_px(gy, r, chs) - atlas.pad_y;
            if ty >= y1 || ty + atlas.th as i32 <= y0 {
                continue;
            }
            for c in 0..layout.cols {
                let i = r * layout.cols + c;
                let a = layout.alpha[i] as u32;
                if a == 0 {
                    continue;
                }
                let t = layout.tile[i] as usize;
                let b = atlas.bbox[t];
                if b[2] <= b[0] {
                    continue;
                }
                let tx = cell_px(gx, c, cws) - atlas.pad_x;
                let tile = atlas.tile(t);
                let col = layout.colour[i];
                let ya = (ty + b[1] as i32).max(y0);
                let yb = (ty + b[3] as i32).min(y1);
                let xa = (tx + b[0] as i32).max(0);
                let xb = (tx + b[2] as i32).min(w as i32);
                for y in ya..yb {
                    let trow = &tile[(y - ty) as usize * atlas.tw..];
                    let drow = &mut px[(y - y0) as usize * w * 4..];
                    for x in xa..xb {
                        let cov = trow[(x - tx) as usize] as u32;
                        if cov == 0 {
                            continue;
                        }
                        let al = (cov * a + 127) / 255;
                        let d = &mut drow[x as usize * 4..x as usize * 4 + 4];
                        let inv = 255 - al;
                        for k in 0..3 {
                            d[k] = ((col[k] as u32 * al + d[k] as u32 * inv + 127) / 255) as u8;
                        }
                        d[3] = (al + (d[3] as u32 * inv + 127) / 255) as u8;
                    }
                }
            }
        }
    });
    layer
}

struct Prepared {
    grid: Grid,
    atlas: Arc<Atlas>,
    layout: Layout,
}

fn prepare(scene: &Scene, cache: &mut Cache) -> Prepared {
    let s = scene.settings;
    let grid = Grid::new(s, scene.font);
    let atlas = get_atlas(scene, &grid, cache);
    let samples = get_samples(scene, &grid, atlas.kind, cache);
    let layout = cells::layout(s, &grid, &samples.0, samples.1.as_ref(), atlas.kind, atlas.n);
    Prepared { grid, atlas, layout }
}

/// The wallpaper as lines of text (trailing spaces trimmed).
pub fn text(scene: &Scene, cache: &mut Cache) -> String {
    let p = prepare(scene, cache);
    let mut out = String::new();
    for r in 0..p.layout.rows {
        let mut line = String::new();
        for c in 0..p.layout.cols {
            let i = r * p.layout.cols + c;
            line.push(if p.layout.alpha[i] == 0 { ' ' } else { p.atlas.chars[p.layout.tile[i] as usize] });
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

/// Renders the scene. None when `cancel` was raised on the way (a newer request is waiting).
pub fn render(scene: &Scene, cache: &mut Cache, cancel: &AtomicBool) -> Option<Frame> {
    let s = scene.settings;
    let scale = scene.scale;
    let (w, h) = out_size(s, scale);
    let stop = || cancel.load(Ordering::Relaxed);

    if scene.view == View::Matte {
        return Some(matte_view(scene, w, h));
    }

    let p = prepare(scene, cache);
    if stop() {
        return None;
    }
    let background = get_background(scene, w, h, cache);
    if stop() {
        return None;
    }
    let mut layer = draw_text(&p.layout, &p.atlas, &p.grid, scale, w, h, cancel);
    if stop() {
        return None;
    }
    if s.aberration > 0.0 {
        effects::aberrate(&mut layer, w, ((s.aberration * scale).round() as usize).max(1));
    }

    // the blurred copies the shadow and the glow need
    let shadow = (s.text_shadow_opacity > 0.0).then(|| {
        let (dx, dy) = ((s.text_shadow_x * scale).round() as isize, (s.text_shadow_y * scale).round() as isize);
        let mut a = vec![0u8; w * h];
        a.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            let sy = y as isize - dy;
            if sy < 0 || sy >= h as isize {
                return;
            }
            for (x, o) in row.iter_mut().enumerate() {
                let sx = x as isize - dx;
                if sx >= 0 && sx < w as isize {
                    *o = layer[(sy as usize * w + sx as usize) * 4 + 3];
                }
            }
        });
        effects::blur::<1>(&a, w, h, s.text_shadow_blur * scale / 2.0)
    });
    if stop() {
        return None;
    }
    let glow = (s.glow_radius > 0.0 && s.glow_strength > 0.0).then(|| effects::blur::<4>(&layer, w, h, s.glow_radius * scale / 2.0));
    if stop() {
        return None;
    }

    let mut out: Vec<u8> = background.as_ref().clone();
    let sc = parse_colour(&s.text_shadow_colour);
    let so = (s.text_shadow_opacity / 100.0 * 256.0) as u32;
    let gk = (s.glow_strength / 100.0 * 256.0) as u32;
    out.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        let t = &layer[y * w * 4..(y + 1) * w * 4];
        if let Some(sh) = &shadow {
            for (x, d) in row.chunks_exact_mut(4).enumerate() {
                let a = (sh[y * w + x] as u32 * so) >> 8;
                if a > 0 {
                    for k in 0..3 {
                        d[k] = ((sc[k] as u32 * a + d[k] as u32 * (255 - a) + 127) / 255) as u8;
                    }
                }
            }
        }
        if let Some(g) = &glow {
            let g = &g[y * w * 4..(y + 1) * w * 4];
            for (d, g) in row.chunks_exact_mut(4).zip(g.chunks_exact(4)) {
                for k in 0..3 {
                    d[k] = (d[k] as u32 + ((g[k] as u32 * gk) >> 8)).min(255) as u8;
                }
            }
        }
        for (d, t) in row.chunks_exact_mut(4).zip(t.chunks_exact(4)) {
            let a = t[3] as u32;
            if a == 0 {
                continue;
            }
            for k in 0..3 {
                d[k] = (t[k] as u32 + (d[k] as u32 * (255 - a) + 127) / 255).min(255) as u8;
            }
        }
    });
    drop(layer);
    if stop() {
        return None;
    }
    if s.scanlines > 0.0 {
        effects::scanlines(&mut out, w, ((s.scanline_spacing * scale).round() as usize).max(2), s.scanlines / 100.0);
    }
    if s.grain > 0.0 {
        effects::grain(&mut out, w, s.grain / 100.0, s.seed);
    }

    if scene.view == View::Blanked {
        let (cws, chs) = (p.grid.cw * scale, p.grid.ch * scale);
        let (gx, gy) = (p.grid.x0 * scale, p.grid.y0 * scale);
        for r in 0..p.layout.rows {
            let (ya, yb) = (cell_px(gy, r, chs).clamp(0, h as i32) as usize, cell_px(gy, r + 1, chs).clamp(0, h as i32) as usize);
            for c in 0..p.layout.cols {
                if !p.layout.blanked[r * p.layout.cols + c] {
                    continue;
                }
                let (xa, xb) = (cell_px(gx, c, cws).clamp(0, w as i32) as usize, cell_px(gx, c + 1, cws).clamp(0, w as i32) as usize);
                for y in ya..yb {
                    for d in out[(y * w + xa) * 4..(y * w + xb) * 4].chunks_exact_mut(4) {
                        d[0] = ((d[0] as u32 * 150 + 255 * 106) >> 8) as u8;
                        d[1] = ((d[1] as u32 * 150) >> 8) as u8;
                        d[2] = ((d[2] as u32 * 150 + 110 * 106) >> 8) as u8;
                    }
                }
            }
        }
    }
    Some(Frame { w: w as u32, h: h as u32, rgba: out, cols: p.grid.cols, rows: p.grid.rows })
}

/// The placed image, with what the mask removes darkened and tinted red.
fn matte_view(scene: &Scene, w: usize, h: usize) -> Frame {
    let s = scene.settings;
    let src = scene.source;
    let mut out: Vec<u8> = [24, 24, 28, 255].repeat(w * h);
    let p = place(s.fit.as_str(), s.scale, s.offset_x, s.offset_y, s.width as f64, s.height as f64, src.w as f64, src.h as f64)
        .scaled(scene.scale as f64);
    draw_placed(src, p, w as u32, h as u32, &mut out);
    if let Some(mask) = scene.mask.filter(|m| m.len() == src.w as usize * src.h as usize) {
        // the mask over the same part of the wallpaper the image covers
        let x0 = p.x.max(0.0).round() as usize;
        let y0 = p.y.max(0.0).round() as usize;
        let x1 = ((p.x + p.w).min(w as f64).round() as usize).min(w);
        let y1 = ((p.y + p.h).min(h as f64).round() as usize).min(h);
        if x1 > x0 && y1 > y0 {
            let (l, t) = p.to_source(x0 as f64, y0 as f64, src.w as f64, src.h as f64);
            let (r, b) = p.to_source(x1 as f64, y1 as f64, src.w as f64, src.h as f64);
            let m = resample(mask, src.w, src.h, 1, (l, t, r - l, b - t), (x1 - x0) as u32, (y1 - y0) as u32);
            let mw = x1 - x0;
            let invert = s.cutout_output == "background";
            out.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
                if y < y0 || y >= y1 {
                    return;
                }
                for x in x0..x1 {
                    let mut v = m[(y - y0) * mw + (x - x0)] as u32;
                    if invert {
                        v = 255 - v;
                    }
                    let gone = 255 - v; // how removed this pixel is
                    let d = &mut row[x * 4..x * 4 + 4];
                    d[0] = ((d[0] as u32 * (255 - gone * 150 / 255) + 255 * (gone * 70 / 255)) / 255).min(255) as u8;
                    d[1] = (d[1] as u32 * (255 - gone * 190 / 255) / 255) as u8;
                    d[2] = (d[2] as u32 * (255 - gone * 170 / 255) / 255) as u8;
                }
            });
        }
    }
    let grid = Grid::new(s, scene.font);
    Frame { w: w as u32, h: h as u32, rgba: out, cols: grid.cols, rows: grid.rows }
}
