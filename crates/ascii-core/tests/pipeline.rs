use ascii_core::atlas::{self, Grid};
use ascii_core::mask::{compose, Stroke};
use ascii_core::pixmap::{place, resample};
use ascii_core::settings::{parse_colour, Settings};
use ascii_core::{render, Cache, Fonts, Pixmap, Scene, View};
use std::sync::atomic::AtomicBool;

fn font() -> ascii_core::Font {
    Fonts::system().load("", false).expect("a monospace font is installed")
}

/// A horizontal ramp from black to white with a coloured band, w x h.
fn test_image(w: u32, h: u32) -> Pixmap {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let v = (x * 255 / (w - 1)) as u8;
            if y > h / 3 && y < h / 2 {
                px.extend([v, v / 2, 255 - v, 255]);
            } else {
                px.extend([v, v, v, 255]);
            }
        }
    }
    Pixmap::new(w, h, px)
}

fn scene<'a>(s: &'a Settings, img: &'a Pixmap, font: &'a ascii_core::Font, mask: Option<&'a [u8]>, scale: f32) -> Scene<'a> {
    Scene { settings: s, source: img, mask, mask_rev: 1, background: None, font, scale, view: View::Normal }
}

#[test]
fn grid_covers_the_wallpaper() {
    let f = font();
    for (w, h, size, lh) in [(1920, 1080, 14.0, 1.0), (3840, 2160, 9.0, 1.3), (1080, 1920, 33.0, 2.0), (640, 480, 1.0, 1.0)] {
        let s = Settings { width: w, height: h, font_size: size, line_height: lh, ..Settings::default() };
        let g = Grid::new(&s, &f);
        assert_eq!(g.cw, g.cw.round());
        assert_eq!(g.ch, g.ch.round());
        assert!(g.x0 <= 0.0 && g.y0 <= 0.0);
        assert!(g.x0 + g.cols as f32 * g.cw >= w as f32);
        assert!(g.y0 + g.rows as f32 * g.ch >= h as f32);
        assert!(g.x0 > -g.cw && g.y0 > -g.ch, "no whole cell hangs off the edge");
    }
}

#[test]
fn ramps_run_from_light_to_heavy() {
    let f = font();
    // the built-in sets keep their own order
    let s = Settings::default();
    assert_eq!(atlas::ramp(&s, &f).iter().collect::<String>(), atlas::SIMPLE);
    // a custom set, given heavy-first with repeats, comes out deduplicated and light-first
    let s = Settings { charset: "custom".into(), custom_chars: "@@#. .".into(), ..Settings::default() };
    assert_eq!(atlas::ramp(&s, &f), vec![' ', '.', '#', '@']);
}

#[test]
fn blank_cells_are_exactly_the_background() {
    let f = font();
    let img = test_image(400, 200);
    let s = Settings { width: 800, height: 400, font_size: 10.0, shadow_cutoff: 50.0, bg_colour: "#0a0b0c".into(), ..Settings::default() };
    assert!(s.effects_off());
    let frame = render(&scene(&s, &img, &f, None, 1.0), &mut Cache::default(), &AtomicBool::new(false)).unwrap();
    assert_eq!((frame.w, frame.h), (800, 400));
    let bg = parse_colour(&s.bg_colour);
    // the left third of the ramp is far below the cutoff: every pixel there is the background, byte for byte
    for y in 0..400usize {
        for x in 0..250usize {
            let p = &frame.rgba[(y * 800 + x) * 4..(y * 800 + x) * 4 + 4];
            assert_eq!(p, &[bg[0], bg[1], bg[2], 255], "at {x},{y}");
        }
    }
    // and the bright side has ink
    let inked = (0..400usize).any(|y| (600..800usize).any(|x| frame.rgba[(y * 800 + x) * 4..(y * 800 + x) * 4 + 3] != bg));
    assert!(inked);
}

#[test]
fn the_mask_blanks_what_it_removes() {
    let f = font();
    let img = test_image(400, 200);
    // remove the right half
    let mut mask = vec![255u8; 400 * 200];
    for y in 0..200 {
        for x in 200..400 {
            mask[y * 400 + x] = 0;
        }
    }
    let s = Settings { width: 800, height: 400, font_size: 10.0, cutout_enabled: true, ..Settings::default() };
    let frame = render(&scene(&s, &img, &f, Some(&mask), 1.0), &mut Cache::default(), &AtomicBool::new(false)).unwrap();
    for y in 0..400usize {
        for x in 420..800usize {
            assert_eq!(&frame.rgba[(y * 800 + x) * 4..(y * 800 + x) * 4 + 3], &[0, 0, 0]);
        }
    }
    // "background" keeps the other side instead
    let s = Settings { cutout_output: "background".into(), ..s };
    let frame = render(&scene(&s, &img, &f, Some(&mask), 1.0), &mut Cache::default(), &AtomicBool::new(false)).unwrap();
    for y in 0..400usize {
        for x in 0..380usize {
            assert_eq!(&frame.rgba[(y * 800 + x) * 4..(y * 800 + x) * 4 + 3], &[0, 0, 0]);
        }
    }
}

#[test]
fn placement_and_back() {
    // cover: a 2:1 image on a 1:1 wallpaper overflows sideways, centred
    let p = place("cover", 1.0, 0.0, 0.0, 1000.0, 1000.0, 400.0, 200.0);
    assert_eq!((p.x, p.y, p.w, p.h), (-500.0, 0.0, 2000.0, 1000.0));
    // contain: it fits the width and leaves bars
    let p = place("contain", 1.0, 0.0, 0.0, 1000.0, 1000.0, 400.0, 200.0);
    assert_eq!((p.x, p.y, p.w, p.h), (0.0, 250.0, 1000.0, 500.0));
    // scale and offset: 10 % of the width to the right
    let p = place("contain", 2.0, 10.0, 0.0, 1000.0, 1000.0, 400.0, 200.0);
    assert_eq!((p.x, p.y, p.w, p.h), (-400.0, 0.0, 2000.0, 1000.0));
    // a wallpaper point maps to the source point under it (what the brush uses), at any preview scale
    let (sx, sy) = p.to_source(600.0, 500.0, 400.0, 200.0);
    assert_eq!((sx, sy), (200.0, 100.0));
    let (sx, sy) = p.scaled(0.25).to_source(150.0, 125.0, 400.0, 200.0);
    assert_eq!((sx, sy), (200.0, 100.0));
}

#[test]
fn strokes_sit_on_top_of_the_matte() {
    let (w, h) = (100usize, 60usize);
    // the matte keeps the left half
    let matte: Vec<u8> = (0..w * h).map(|i| if i % w < 50 { 255 } else { 0 }).collect();
    let strokes = vec![
        Stroke { keep: true, radius: 5.0, points: vec![(80.0, 30.0)] },
        Stroke { keep: false, radius: 5.0, points: vec![(10.0, 10.0), (30.0, 10.0)] },
    ];
    let m = compose(Some(&matte), w, h, 50.0, 0.0, &strokes);
    assert_eq!(m[30 * w + 25], 255, "kept by the matte");
    assert_eq!(m[30 * w + 95], 0, "removed by the matte");
    assert_eq!(m[30 * w + 80], 255, "kept by the brush");
    assert_eq!(m[10 * w + 20], 0, "removed by the brush, along the stroke");
    assert_eq!(m[20 * w + 20], 255, "outside the brush");
    // a later stroke wins over an earlier one; removing the last stroke (undo) restores what was there
    let mut more = strokes.clone();
    more.push(Stroke { keep: false, radius: 3.0, points: vec![(80.0, 30.0)] });
    assert_eq!(compose(Some(&matte), w, h, 50.0, 0.0, &more)[30 * w + 80], 0);
    more.pop();
    assert_eq!(compose(Some(&matte), w, h, 50.0, 0.0, &more), m);
    // without a matte everything is kept, and the brush still works
    let m = compose(None, w, h, 50.0, 0.0, &strokes[1..]);
    assert_eq!((m[30 * w + 95], m[10 * w + 20]), (255, 0));
}

#[test]
fn the_preview_matches_the_export() {
    let f = font();
    let img = test_image(640, 360);
    let s = Settings { width: 1920, height: 1080, font_size: 16.0, ..Settings::default() };
    let full = render(&scene(&s, &img, &f, None, 1.0), &mut Cache::default(), &AtomicBool::new(false)).unwrap();
    let half = render(&scene(&s, &img, &f, None, 0.5), &mut Cache::default(), &AtomicBool::new(false)).unwrap();
    assert_eq!((half.w, half.h), (960, 540));
    assert_eq!((half.cols, half.rows), (full.cols, full.rows), "the grid is the export's");
    let shrunk = resample(&full.rgba, full.w, full.h, 4, (0.0, 0.0, 1920.0, 1080.0), 960, 540);
    // compared after a light blur of both: glyphs are drawn at half size, not shrunk, so pixels differ but the picture must not
    let a = resample(&shrunk, 960, 540, 4, (0.0, 0.0, 960.0, 540.0), 240, 135);
    let b = resample(&half.rgba, 960, 540, 4, (0.0, 0.0, 960.0, 540.0), 240, 135);
    let diff: u64 = a.iter().zip(&b).map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as u64).sum();
    let mean = diff as f64 / a.len() as f64;
    assert!(mean < 3.0, "mean difference {mean}");
}

#[test]
fn settings_round_trip_and_presets() {
    let mut s = Settings::default();
    assert!(s.set("fontSize", 22.into()));
    assert!(s.set("charset", "dense".into()));
    assert!(!s.set("noSuchKey", 1.into()));
    assert!(!s.set("fontSize", "big".into()), "a wrong type is refused");
    assert!(s.set("fontSize", 9999.into()));
    assert_eq!(s.font_size, 120.0, "values are clamped");
    assert_eq!(Settings::from_json(&s.to_json()), s);
    assert_eq!(Settings::from_json("not json"), Settings::default());
    let presets = ascii_core::settings::builtin_presets();
    assert_eq!(presets.len(), 4);
    for (_, style) in &presets {
        assert!(!style.contains_key("width") && !style.contains_key("pngCompression"));
        let mut t = Settings::default();
        t.apply(style);
    }
}

#[test]
fn every_png_level_holds_the_same_picture() {
    let dir = std::env::temp_dir().join(format!("asciiwall-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let img = test_image(320, 200);
    let mut sizes = Vec::new();
    for level in ascii_core::export::COMPRESSION_LEVELS {
        let path = dir.join(format!("{level}.png"));
        let saved = ascii_core::export::write_png(&path, img.w, img.h, &img.rgba, level).unwrap();
        let back = Pixmap::load(path.to_str().unwrap()).unwrap();
        assert_eq!(back.rgba, img.rgba, "{level}");
        assert!(!dir.join(format!("{level}.png.part")).exists());
        sizes.push(saved.bytes);
    }
    assert!(sizes[0] > 320 * 200 * 3, "uncompressed holds every byte");
    assert!(sizes[3] < sizes[0] / 4);
    std::fs::remove_dir_all(&dir).unwrap();
}
