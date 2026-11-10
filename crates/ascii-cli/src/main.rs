// The converter without a window: for tests, scripts and batches.
use ascii_core::mask;
use ascii_core::settings::{builtin_presets, Settings};
use ascii_core::{export, render, Cache, Fonts, Pixmap, Scene, View};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

const HELP: &str = "ascii-cli: image to ASCII-art wallpaper

  ascii-cli render IMAGE -o OUT.png [options]
      --preset NAME          start from a built-in style (see: ascii-cli presets)
      --settings FILE.json   apply settings saved as JSON
      --set KEY=VALUE        set one setting (repeatable), e.g. --set fontSize=12 --set charset=dense
      --size WxH             wallpaper size, e.g. 3840x2160
      --compression LEVEL    none (default), fast, balanced, smallest
      --mask FILE.png        a cutout mask (white keeps); turns the cutout on
      --strokes FILE.json    brush strokes over the mask, in image pixels, as a list of
                             {keep: true|false, radius: N, points: [[x, y], ...]}; turns the cutout on
      --cutout               make the mask with the AI model (it must already be downloaded)
      --txt FILE.txt         also write the characters as text
      --scale F              render smaller (what the app's preview does), e.g. 0.25
      --view matte|blanked   the cutout or blanked-cells view instead of the wallpaper
  ascii-cli cutout IMAGE -o MASK.png     run the AI cutout and save its matte
  ascii-cli model [--download]           where the model is, and whether it is in place
  ascii-cli fonts                        the font families that can be used
  ascii-cli presets                      the built-in styles
  ascii-cli keys                         every setting and its default
";

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2);
}

fn fonts() -> Fonts {
    let mut f = Fonts::system();
    f.add_dir(&ascii_cutout::model::data_dir().join("fonts"));
    f
}

fn load_mask(path: &str, w: u32, h: u32) -> Vec<u8> {
    let m = Pixmap::load(path).unwrap_or_else(|e| fail(&e));
    let grey: Vec<u8> = m.rgba.chunks_exact(4).map(|p| ((p[0] as u32 * 54 + p[1] as u32 * 183 + p[2] as u32 * 19) >> 8) as u8).collect();
    if (m.w, m.h) == (w, h) {
        grey
    } else {
        ascii_core::pixmap::resample(&grey, m.w, m.h, 1, (0.0, 0.0, m.w as f64, m.h as f64), w, h)
    }
}

fn write_grey(path: &str, w: u32, h: u32, data: &[u8]) {
    let rgba: Vec<u8> = data.iter().flat_map(|&v| [v, v, v, 255]).collect();
    export::write_png(Path::new(path), w, h, &rgba, "balanced").unwrap_or_else(|e| fail(&e));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut it = args.iter();
    match it.next().map(String::as_str) {
        Some("fonts") => {
            let f = fonts();
            for name in f.families() {
                println!("{name}{}", if name == f.default_family() { "  (default)" } else { "" });
            }
        }
        Some("presets") => {
            for (name, style) in builtin_presets() {
                println!("{name}: {}", serde_json::Value::Object(style));
            }
        }
        Some("keys") => {
            for (k, v) in Settings::default().to_value() {
                println!("{k} = {v}");
            }
        }
        Some("model") => {
            let download = it.next().map(String::as_str) == Some("--download");
            let path = ascii_cutout::model::path();
            if download && !ascii_cutout::model::is_ready() {
                println!("downloading {} ({} bytes)", ascii_cutout::model::URL, ascii_cutout::model::SIZE);
                let mut last = 0;
                ascii_cutout::model::download(&AtomicBool::new(false), &mut |done, total| {
                    let pct = done * 100 / total.max(1);
                    if pct != last {
                        last = pct;
                        eprint!("\r{pct}%");
                    }
                })
                .unwrap_or_else(|e| fail(&format!("\ndownload failed: {e}")));
                eprintln!();
            }
            println!("{}: {}", path.display(), if ascii_cutout::model::is_ready() { "ready" } else { "not downloaded" });
        }
        Some("cutout") => {
            let (mut input, mut out) = (None, None);
            while let Some(a) = it.next() {
                match a.as_str() {
                    "-o" => out = it.next().cloned(),
                    _ => input = Some(a.clone()),
                }
            }
            let (Some(input), Some(out)) = (input, out) else { fail(HELP) };
            let img = Pixmap::load(&input).unwrap_or_else(|e| fail(&e));
            let t = Instant::now();
            let matte = ascii_cutout::infer::matte(&img).unwrap_or_else(|e| fail(&e));
            eprintln!("cutout: {:.2} s", t.elapsed().as_secs_f32());
            write_grey(&out, img.w, img.h, &matte);
        }
        Some("render") => {
            let mut s = Settings::default();
            let (mut input, mut out, mut txt, mut mask_path, mut strokes_path) = (None, None, None, None, None::<String>);
            let (mut scale, mut view, mut cutout) = (1.0f32, View::Normal, false);
            while let Some(a) = it.next() {
                let mut val = || it.next().cloned().unwrap_or_else(|| fail(&format!("{a} needs a value")));
                match a.as_str() {
                    "-o" => out = Some(val()),
                    "--txt" => txt = Some(val()),
                    "--mask" => mask_path = Some(val()),
                    "--strokes" => strokes_path = Some(val()),
                    "--cutout" => cutout = true,
                    "--scale" => scale = val().parse().unwrap_or_else(|_| fail("--scale needs a number")),
                    "--view" => {
                        view = match val().as_str() {
                            "matte" => View::Matte,
                            "blanked" => View::Blanked,
                            _ => View::Normal,
                        }
                    }
                    "--compression" => {
                        s.set("pngCompression", val().into());
                    }
                    "--size" => {
                        let v = val();
                        let Some((w, h)) = v.split_once('x') else { fail("--size needs WxH") };
                        let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>()) else { fail("--size needs WxH") };
                        s.set("width", w.into());
                        s.set("height", h.into());
                    }
                    "--preset" => {
                        let name = val();
                        let Some((_, style)) = builtin_presets().into_iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)) else {
                            fail(&format!("no preset named {name}"))
                        };
                        s.apply(&style);
                    }
                    "--settings" => {
                        let path = val();
                        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| fail(&format!("{path}: {e}")));
                        match serde_json::from_str::<serde_json::Value>(&text) {
                            Ok(serde_json::Value::Object(m)) => s.apply(&m),
                            _ => fail(&format!("{path}: not a JSON object")),
                        }
                    }
                    "--set" => {
                        let kv = val();
                        let Some((k, v)) = kv.split_once('=') else { fail("--set needs KEY=VALUE") };
                        let value = serde_json::from_str(v).unwrap_or_else(|_| serde_json::Value::String(v.to_string()));
                        if !s.set(k, value) {
                            fail(&format!("cannot set {k} to {v} (see: ascii-cli keys)"));
                        }
                    }
                    _ if a.starts_with('-') => fail(&format!("unknown option {a}\n\n{HELP}")),
                    _ => input = Some(a.clone()),
                }
            }
            let (Some(input), Some(out)) = (input, out) else { fail(HELP) };
            let img = Pixmap::load(&input).unwrap_or_else(|e| fail(&e));
            let fonts = fonts();
            let font = fonts.load(&s.font_family, s.bold).unwrap_or_else(|| fail("no usable font found"));
            let matte = if let Some(p) = &mask_path {
                Some(load_mask(p, img.w, img.h))
            } else if cutout {
                let t = Instant::now();
                let m = ascii_cutout::infer::matte(&img).unwrap_or_else(|e| fail(&e));
                eprintln!("cutout: {:.2} s", t.elapsed().as_secs_f32());
                Some(m)
            } else {
                None
            };
            let strokes: Vec<mask::Stroke> = strokes_path
                .map(|p| {
                    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| fail(&format!("{p}: {e}")));
                    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{p}: {e}")));
                    v.as_array()
                        .unwrap_or_else(|| fail(&format!("{p}: not a list of strokes")))
                        .iter()
                        .map(|s| mask::Stroke {
                            keep: s["keep"].as_bool().unwrap_or(true),
                            radius: s["radius"].as_f64().unwrap_or(20.0) as f32,
                            points: s["points"]
                                .as_array()
                                .map(|a| a.iter().map(|p| (p[0].as_f64().unwrap_or(0.0) as f32, p[1].as_f64().unwrap_or(0.0) as f32)).collect())
                                .unwrap_or_default(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            if matte.is_some() || !strokes.is_empty() {
                s.cutout_enabled = true;
            }
            let mask = (matte.is_some() || !strokes.is_empty())
                .then(|| mask::compose(matte.as_deref(), img.w as usize, img.h as usize, s.cutout_threshold, s.cutout_feather, &strokes));
            let background = (!s.bg_image.is_empty() && s.bg_image != "source").then(|| Pixmap::load(&s.bg_image).unwrap_or_else(|e| fail(&e)));
            let scene = Scene {
                settings: &s,
                source: &img,
                mask: mask.as_deref(),
                mask_rev: 1,
                background: background.as_ref(),
                font: &font,
                scale,
                view,
            };
            let mut cache = Cache::default();
            let t = Instant::now();
            let frame = render(&scene, &mut cache, &AtomicBool::new(false)).expect("render");
            let render_s = t.elapsed().as_secs_f32();
            let saved = export::write_png(Path::new(&out), frame.w, frame.h, &frame.rgba, &s.png_compression).unwrap_or_else(|e| fail(&e));
            eprintln!(
                "{out}: {}x{}, {} x {} characters, font {}, render {:.2} s, save {:.2} s ({}), {:.1} MB",
                frame.w, frame.h, frame.cols, frame.rows, font.family, render_s, saved.seconds, s.png_compression,
                saved.bytes as f64 / 1e6
            );
            if let Some(path) = txt {
                let text = ascii_core::render::text(&scene, &mut cache);
                export::write_text(Path::new(&path), &text).unwrap_or_else(|e| fail(&e));
            }
        }
        _ => print!("{HELP}"),
    }
}
