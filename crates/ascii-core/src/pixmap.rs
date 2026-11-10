// A decoded image (RGBA, 8 bits), and the resizing helpers the pipeline shares.
use fast_image_resize as fr;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub struct Pixmap {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
    /// Unique per loaded image: the renderer's caches are keyed on it.
    pub id: u64,
}

impl Pixmap {
    pub fn new(w: u32, h: u32, rgba: Vec<u8>) -> Pixmap {
        assert_eq!(rgba.len(), w as usize * h as usize * 4);
        Pixmap { w, h, rgba, id: NEXT_ID.fetch_add(1, Ordering::Relaxed) }
    }

    /// Decodes PNG, JPEG, WebP, BMP or TIFF, turned as its EXIF orientation says.
    pub fn load(path: &str) -> Result<Pixmap, String> {
        use image::ImageDecoder;
        let reader = image::ImageReader::open(path)
            .map_err(|e| format!("{path}: {e}"))?
            .with_guessed_format()
            .map_err(|e| format!("{path}: {e}"))?;
        let mut decoder = reader.into_decoder().map_err(|e| format!("{path}: {e}"))?;
        let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
        let mut img = image::DynamicImage::from_decoder(decoder).map_err(|e| format!("{path}: {e}"))?;
        img.apply_orientation(orientation);
        let rgba = img.into_rgba8();
        let (w, h) = rgba.dimensions();
        if w == 0 || h == 0 {
            return Err(format!("{path}: empty image"));
        }
        Ok(Pixmap::new(w, h, rgba.into_raw()))
    }
}

/// Where an image lands on the wallpaper, in wallpaper pixels (it may reach past the edges, or leave bars).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `fit`: cover, contain or stretch; `scale` on top of it; `off_x`/`off_y` in percent of the wallpaper's size.
pub fn place(fit: &str, scale: f32, off_x: f32, off_y: f32, out_w: f64, out_h: f64, src_w: f64, src_h: f64) -> Placement {
    let (mut w, mut h) = match fit {
        "stretch" => (out_w, out_h),
        "contain" => {
            let k = (out_w / src_w).min(out_h / src_h);
            (src_w * k, src_h * k)
        }
        _ => {
            let k = (out_w / src_w).max(out_h / src_h);
            (src_w * k, src_h * k)
        }
    };
    w *= scale as f64;
    h *= scale as f64;
    Placement {
        x: (out_w - w) / 2.0 + off_x as f64 / 100.0 * out_w,
        y: (out_h - h) / 2.0 + off_y as f64 / 100.0 * out_h,
        w,
        h,
    }
}

impl Placement {
    pub fn scaled(&self, s: f64) -> Placement {
        Placement { x: self.x * s, y: self.y * s, w: self.w * s, h: self.h * s }
    }
    /// A wallpaper point as a source-image point.
    pub fn to_source(&self, x: f64, y: f64, src_w: f64, src_h: f64) -> (f64, f64) {
        ((x - self.x) / self.w * src_w, (y - self.y) / self.h * src_h)
    }
}

/// Resamples the crop (in source pixels, clamped to the image) of an image with `channels` bytes per pixel (1 or 4)
/// to dw x dh. Shrinking averages over the area; enlarging interpolates.
pub fn resample(src: &[u8], sw: u32, sh: u32, channels: usize, crop: (f64, f64, f64, f64), dw: u32, dh: u32) -> Vec<u8> {
    let pt = if channels == 4 { fr::PixelType::U8x4 } else { fr::PixelType::U8 };
    let (mut l, mut t, mut w, mut h) = crop;
    if l < 0.0 { w += l; l = 0.0; }
    if t < 0.0 { h += t; t = 0.0; }
    w = w.min(sw as f64 - l).max(1e-3);
    h = h.min(sh as f64 - t).max(1e-3);
    l = l.min(sw as f64 - w).max(0.0);
    t = t.min(sh as f64 - h).max(0.0);
    let shrink = w / dw as f64 > 1.0 || h / dh as f64 > 1.0;
    let alg = fr::ResizeAlg::Convolution(if shrink { fr::FilterType::Box } else { fr::FilterType::Bilinear });
    let src = fr::images::ImageRef::new(sw, sh, src, pt).expect("source buffer");
    let mut dst = fr::images::Image::new(dw.max(1), dh.max(1), pt);
    let opts = fr::ResizeOptions::new().crop(l, t, w, h).resize_alg(alg);
    fr::Resizer::new().resize(&src, &mut dst, &opts).expect("resize");
    dst.into_vec()
}

/// Draws a placed RGBA image over an opaque RGBA canvas (out_w x out_h). The canvas shows through where the image
/// does not reach, and through the image's own transparency.
pub fn draw_placed(img: &Pixmap, p: Placement, out_w: u32, out_h: u32, canvas: &mut [u8]) {
    let x0 = p.x.max(0.0).round() as i64;
    let y0 = p.y.max(0.0).round() as i64;
    let x1 = (p.x + p.w).min(out_w as f64).round() as i64;
    let y1 = (p.y + p.h).min(out_h as f64).round() as i64;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (sx0, sy0) = p.to_source(x0 as f64, y0 as f64, img.w as f64, img.h as f64);
    let (sx1, sy1) = p.to_source(x1 as f64, y1 as f64, img.w as f64, img.h as f64);
    let (dw, dh) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let part = resample(&img.rgba, img.w, img.h, 4, (sx0, sy0, sx1 - sx0, sy1 - sy0), dw, dh);
    for y in 0..dh as usize {
        let row = &part[y * dw as usize * 4..(y + 1) * dw as usize * 4];
        let o = ((y0 as usize + y) * out_w as usize + x0 as usize) * 4;
        let dst = &mut canvas[o..o + dw as usize * 4];
        for (d, s) in dst.chunks_exact_mut(4).zip(row.chunks_exact(4)) {
            let a = s[3] as u32;
            if a == 255 {
                d[..3].copy_from_slice(&s[..3]);
            } else if a > 0 {
                for i in 0..3 {
                    d[i] = ((s[i] as u32 * a + d[i] as u32 * (255 - a) + 127) / 255) as u8;
                }
            }
        }
    }
}
