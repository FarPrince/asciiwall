// The app's state and its worker threads, in plain Rust. Everything here runs on the UI thread except the closures
// handed to std::thread::spawn, which report back through [Post].
use ascii_core::atlas::Grid;
use ascii_core::dirs::{config_dir, fonts_dir};
use ascii_core::mask::{self, Stroke};
use ascii_core::pixmap::{place, Placement};
use ascii_core::settings::{builtin_presets, Settings};
use ascii_core::{export, render, Cache, Font, Fonts, Frame, Pixmap, Scene, View};
use ascii_cutout::{infer, model};
use serde_json::{json, Map, Value};
use sha2::{Digest as _, Sha256};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

pub type Job = Box<dyn FnOnce(&mut App) + Send>;
/// Runs a closure on the UI thread with the app, then refreshes what QML sees.
pub type Post = Arc<dyn Fn(Job) + Send + Sync>;
/// Hands a finished preview frame to the preview item.
pub type FrameSink = Arc<dyn Fn(Frame) + Send + Sync>;

/// The reference app's Google Fonts, as paths in github.com/google/fonts.
/// Family, path in the google/fonts repository, and SHA-256 of the file at the commit in GOOGLE_FONTS_BASE.
pub const GOOGLE_FONTS: [(&str, &str, &str); 16] = [
    (
        "Anonymous Pro",
        "ofl/anonymouspro/AnonymousPro-Regular.ttf",
        "46d8b9a5f4b38fc9d30f3cdd676d4c6f78a9bef949bb1a8304216cc731eb87f8",
    ),
    (
        "Courier Prime",
        "ofl/courierprime/CourierPrime-Regular.ttf",
        "72f793376f8e2841656bf21d77a5de010f2929bd6956a22ee848ad0c7eb978af",
    ),
    (
        "Cutive Mono",
        "ofl/cutivemono/CutiveMono-Regular.ttf",
        "96a36a00079058684982f61ee334323f8b501d7b68dcecd6049a4f9177e3a62c",
    ),
    (
        "Fira Mono",
        "ofl/firamono/FiraMono-Regular.ttf",
        "2e00b0cf3106a3d792f35711b7722740b76c02ee7300ea8c60f940584b7a8ac9",
    ),
    (
        "IBM Plex Mono",
        "ofl/ibmplexmono/IBMPlexMono-Regular.ttf",
        "6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46",
    ),
    (
        "Inconsolata",
        "ofl/inconsolata/Inconsolata[wdth,wght].ttf",
        "23ded25b447074d00659392bf9b1123d89df55cb07b0ad9bfef3366d199b5fcb",
    ),
    (
        "JetBrains Mono",
        "ofl/jetbrainsmono/JetBrainsMono[wght].ttf",
        "48715a42ec242c21e9f02692891e147d022299a52e48d5e413e1a942193ffeda",
    ),
    (
        "Martian Mono",
        "ofl/martianmono/MartianMono[wdth,wght].ttf",
        "c3467843ec1c2574b05fbcfd7147c7bfbcf63ddca8fc2bcb9d117f1bfb1b22e7",
    ),
    (
        "Nova Mono",
        "ofl/novamono/NovaMono.ttf",
        "972003afed7bf63cbc20c83f06899354ebaf006a3a9fdcd40ef228cc1df55ae9",
    ),
    (
        "Overpass Mono",
        "ofl/overpassmono/OverpassMono[wght].ttf",
        "49f230e10251608f0ae1a2ce46be768d7b9ddcbe5cdca2e9f6b762fcbce1ae4f",
    ),
    (
        "Roboto Mono",
        "ofl/robotomono/RobotoMono[wght].ttf",
        "66a80e79d17e4c7cabd162e2916578a4cc08fd19eef6e2a643305eae9c567b2b",
    ),
    (
        "Share Tech Mono",
        "ofl/sharetechmono/ShareTechMono-Regular.ttf",
        "9ceab1f87414829af259c0f537573ae03ef7dd3147c0b27a36a1a0beb6732677",
    ),
    (
        "Source Code Pro",
        "ofl/sourcecodepro/SourceCodePro[wght].ttf",
        "b400fc584e10aff25d0e775ce181b4fc1c5ea1b5dc37b81aeb2084375b945790",
    ),
    (
        "Space Mono",
        "ofl/spacemono/SpaceMono-Regular.ttf",
        "95837e182baeeada83368f7748db28357f0a1b75c6b84ff7065b5edf933c8e18",
    ),
    (
        "Ubuntu Mono",
        "ufl/ubuntumono/UbuntuMono-Regular.ttf",
        "b35dd9d2131d5d83a9b87fe9ad22c6288fa3d17688d43302c14da29812417d63",
    ),
    (
        "VT323",
        "ofl/vt323/VT323-Regular.ttf",
        "cf4de751ada78ceac033dbe16a687742939995b77bc2a052ae17a4957958594d",
    ),
];
const GOOGLE_FONTS_BASE: &str = "https://raw.githubusercontent.com/google/fonts/97b86ff6f36da243cc5de16185f9e82eebec2970/";

fn builtin_sizes() -> Vec<Value> {
    [
        ("1080p", 1920, 1080),
        ("4K", 3840, 2160),
        ("Laptop", 2256, 1504),
        ("S25+", 1440, 3120),
    ]
    .iter()
    .map(|(n, w, h)| json!({"name": n, "w": w, "h": h}))
    .collect()
}

fn builtin_styles() -> Vec<Value> {
    builtin_presets().into_iter().map(|(name, style)| json!({"name": name, "style": style})).collect()
}

struct RenderJob {
    id: u64,
    settings: Settings,
    source: Arc<Pixmap>,
    mask: Option<Arc<Vec<u8>>>,
    mask_rev: u64,
    background: Option<Arc<Pixmap>>,
    font: Font,
    scale: f32,
    view: View,
}

impl RenderJob {
    fn scene(&self) -> Scene<'_> {
        Scene {
            settings: &self.settings,
            source: &self.source,
            mask: self.mask.as_ref().map(|m| m.as_slice()),
            mask_rev: self.mask_rev,
            background: self.background.as_deref(),
            font: &self.font,
            scale: self.scale,
            view: self.view,
        }
    }
}

/// The render thread's one-slot inbox: a newer request replaces the waiting one and stops the running one.
struct RenderQueue {
    slot: Mutex<Option<RenderJob>>,
    wake: Condvar,
    cancel: AtomicBool,
}

pub struct App {
    post: Post,
    queue: Arc<RenderQueue>,
    pub settings: Settings,
    pub ui: Map<String, Value>,
    pub presets: Vec<Value>,
    pub sizes: Vec<Value>,
    fonts: Fonts,
    font: Option<Font>,
    source: Option<Arc<Pixmap>>,
    source_path: String,
    /// SHA-256 of the image file: the key of its cached matte
    source_hash: String,
    background: Option<Arc<Pixmap>>,
    /// The model's matte, at source size
    matte: Option<Arc<Vec<u8>>>,
    /// The matte after threshold and feather (None: nothing to cut, everything is kept)
    base: Option<Arc<Vec<u8>>>,
    strokes: Vec<Stroke>,
    stroke_open: bool,
    /// base + strokes: what the renderer gets
    mask: Option<Arc<Vec<u8>>>,
    mask_rev: u64,
    pub view: i32,
    preview_px: (u32, u32),
    job_id: u64,
    pub busy: bool,
    pub exporting: bool,
    pub last_export: String,
    pub toast_rev: i32,
    pub toast_text: String,
    pub cutout_busy: bool,
    pub downloading: bool,
    pub download_progress: f64,
    download_cancel: Arc<AtomicBool>,
    pub runtime_error: String,
    font_jobs: Vec<String>,
    pub system_dark: bool,
    accent: Option<u32>,
    image_seed: Option<u32>,
    pub reduced_motion: bool,
    pub window_active: bool,
    dirty: bool,
    /// The colour scheme for the (seed, dark) it was made from: building it is the dearest part of a snapshot
    scheme_cache: RefCell<Option<((u32, bool), String)>>,
    /// The font family list and the Google Fonts list (which touches the disk), until the fonts change
    font_lists: (Vec<String>, String),
}

/// Everything QML binds to, gathered in one go.
pub struct Snapshot {
    pub cfg: String,
    pub ui: String,
    pub scheme: String,
    pub dark: bool,
    pub reduced_motion: bool,
    pub window_active: bool,
    pub has_image: bool,
    pub image_name: String,
    pub image_info: String,
    pub grid_info: String,
    pub busy: bool,
    pub exporting: bool,
    pub last_export: String,
    pub fonts: Vec<String>,
    pub font_name: String,
    pub presets: String,
    pub sizes: String,
    pub toast_rev: i32,
    pub toast_text: String,
    pub model_ready: bool,
    pub cutout_busy: bool,
    pub has_matte: bool,
    pub stroke_count: i32,
    pub downloading: bool,
    pub download_progress: f64,
    pub runtime_error: String,
    pub gfonts: String,
    pub view: i32,
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

fn write_json(path: &Path, v: &Value) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("json.part");
    let written = std::fs::write(&tmp, serde_json::to_string_pretty(v).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, path));
    if let Err(e) = written {
        eprintln!("asciiwall: could not save {}: {e}", path.display());
    }
}

/// A path from what a file dialog or a drop gives: a file:// URL or a plain path.
pub fn local_path(s: &str) -> String {
    let Some(rest) = s.strip_prefix("file://") else { return s.to_string() };
    let b = rest.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%' && i + 3 <= b.len()).then(|| std::str::from_utf8(&b[i + 1..i + 3]).ok()).flatten();
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn load_fonts() -> Fonts {
    let mut f = Fonts::system();
    let _ = std::fs::create_dir_all(fonts_dir());
    f.add_dir(&fonts_dir());
    f
}

fn name_of(v: &Value) -> &str {
    v.get("name").and_then(|n| n.as_str()).unwrap_or("")
}

/// Replaces the entry of that name, or appends one.
fn upsert(list: &mut Vec<Value>, name: &str, entry: Value) {
    match list.iter_mut().find(|p| name_of(p) == name) {
        Some(p) => *p = entry,
        None => list.push(entry),
    }
}

/// Whether there was an entry at `i` to remove.
fn remove_at(list: &mut Vec<Value>, i: usize) -> bool {
    let found = i < list.len();
    if found {
        list.remove(i);
    }
    found
}

fn fmt_bytes(b: u64) -> String {
    if b >= 1_000_000 {
        format!("{:.1} MB", b as f64 / 1e6)
    } else {
        format!("{:.0} kB", b as f64 / 1e3)
    }
}

impl App {
    pub fn new(post: Post, sink: FrameSink) -> App {
        let cfg = config_dir();
        let mut settings = Settings::default();
        if let Some(Value::Object(m)) = read_json(&cfg.join("settings.json")) {
            settings.apply(&m);
        }
        let ui = match read_json(&cfg.join("ui.json")) {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        };
        let presets = match read_json(&cfg.join("presets.json")) {
            Some(Value::Array(a)) => a,
            _ => builtin_styles(),
        };
        let sizes = match read_json(&cfg.join("sizes.json")) {
            Some(Value::Array(a)) => a,
            _ => builtin_sizes(),
        };
        let fonts = load_fonts();
        let font = fonts.load(&settings.font_family, settings.bold);

        let queue = Arc::new(RenderQueue { slot: Mutex::new(None), wake: Condvar::new(), cancel: AtomicBool::new(false) });
        {
            let (queue, post) = (queue.clone(), post.clone());
            std::thread::spawn(move || {
                let mut cache = Cache::default();
                loop {
                    let job = {
                        let mut slot = queue.slot.lock().unwrap();
                        loop {
                            if let Some(j) = slot.take() {
                                queue.cancel.store(false, Ordering::Relaxed);
                                break j;
                            }
                            slot = queue.wake.wait(slot).unwrap();
                        }
                    };
                    if let Some(frame) = render(&job.scene(), &mut cache, &queue.cancel) {
                        sink(frame);
                        let id = job.id;
                        post(Box::new(move |app| {
                            if app.job_id == id {
                                app.busy = false;
                            }
                        }));
                    }
                }
            });
        }
        {
            let post = post.clone();
            crate::desktop::watch_accent(move |c| post(Box::new(move |app| app.accent = c)));
        }

        let mut app = App {
            post,
            queue,
            settings,
            ui,
            presets,
            sizes,
            fonts,
            font,
            source: None,
            source_path: String::new(),
            source_hash: String::new(),
            background: None,
            matte: None,
            base: None,
            strokes: Vec::new(),
            stroke_open: false,
            mask: None,
            mask_rev: 0,
            view: 0,
            preview_px: (0, 0),
            job_id: 0,
            busy: false,
            exporting: false,
            last_export: String::new(),
            toast_rev: 0,
            toast_text: String::new(),
            cutout_busy: false,
            downloading: false,
            download_progress: 0.0,
            download_cancel: Arc::new(AtomicBool::new(false)),
            runtime_error: String::new(),
            font_jobs: Vec::new(),
            system_dark: true,
            accent: crate::desktop::kdeglobals_accent(),
            image_seed: None,
            reduced_motion: crate::desktop::reduced_motion(),
            window_active: true,
            dirty: false,
            scheme_cache: RefCell::new(None),
            font_lists: (Vec::new(), String::new()),
        };
        app.refresh_font_lists();
        if let Some(path) = app.ui.get("lastImage").and_then(|v| v.as_str()).map(String::from) {
            if Path::new(&path).exists() {
                app.open_image(&path);
            }
        }
        let bg = app.settings.bg_image.clone();
        if !bg.is_empty() && bg != "source" {
            app.load_background(&bg);
        }
        app
    }

    // ── what QML sees ──

    pub fn dark(&self) -> bool {
        match self.ui.get("theme").and_then(|v| v.as_str()) {
            Some("light") => false,
            Some("dark") => true,
            _ => self.system_dark,
        }
    }

    fn seed(&self) -> u32 {
        let from_image = self.ui.get("accentMode").and_then(|v| v.as_str()) == Some("image");
        from_image.then_some(self.image_seed).flatten().or(self.accent).unwrap_or(crate::scheme::FALLBACK_SEED)
    }

    pub fn snapshot(&self) -> Snapshot {
        let grid_info = match (&self.font, &self.source) {
            (Some(f), Some(_)) => {
                let g = Grid::new(&self.settings, f);
                format!("{} × {} characters", g.cols, g.rows)
            }
            _ => String::new(),
        };
        let (seed, dark) = (self.seed(), self.dark());
        let mut cache = self.scheme_cache.borrow_mut();
        if cache.as_ref().map(|c| c.0) != Some((seed, dark)) {
            *cache = Some(((seed, dark), crate::scheme::scheme_json(seed, dark)));
        }
        let scheme = cache.as_ref().map(|c| c.1.clone()).unwrap_or_default();
        drop(cache);
        Snapshot {
            cfg: self.settings.to_json(),
            ui: Value::Object(self.ui.clone()).to_string(),
            scheme,
            dark,
            reduced_motion: self.reduced_motion,
            window_active: self.window_active,
            has_image: self.source.is_some(),
            image_name: Path::new(&self.source_path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            image_info: self.source.as_ref().map(|s| format!("{} × {}", s.w, s.h)).unwrap_or_default(),
            grid_info,
            busy: self.busy,
            exporting: self.exporting,
            last_export: self.last_export.clone(),
            fonts: self.font_lists.0.clone(),
            font_name: self.font.as_ref().map(|f| f.family.clone()).unwrap_or_default(),
            presets: Value::Array(self.presets.clone()).to_string(),
            sizes: Value::Array(self.sizes.clone()).to_string(),
            toast_rev: self.toast_rev,
            toast_text: self.toast_text.clone(),
            model_ready: model::is_ready(),
            cutout_busy: self.cutout_busy,
            has_matte: self.matte.is_some(),
            stroke_count: self.strokes.len() as i32,
            downloading: self.downloading,
            download_progress: self.download_progress,
            runtime_error: self.runtime_error.clone(),
            gfonts: self.font_lists.1.clone(),
            view: self.view,
        }
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast_text = text.into();
        self.toast_rev += 1;
    }

    // ── settings ──

    pub fn set(&mut self, key: &str, value: Value) {
        let before = self.settings.clone();
        if !self.settings.set(key, value) || self.settings == before {
            return;
        }
        self.after_change(&before);
    }

    /// Sets the font size that gives [cols] characters across (or as near as whole-pixel cells allow).
    pub fn set_columns(&mut self, cols: u32) {
        let Some(font) = &self.font else { return };
        let (adv, _, _) = font.em_metrics();
        let cell = (self.settings.width as f32 / cols.max(1) as f32).round().max(2.0);
        self.set("fontSize", json!(cell / adv));
    }

    pub fn reset(&mut self, key: &str) {
        if let Some(v) = Settings::default().to_value().get(key) {
            self.set(key, v.clone());
        }
    }

    /// What has to follow a change of settings: the font, the mask, the background image, a new preview.
    fn after_change(&mut self, before: &Settings) {
        let s = &self.settings;
        if s.font_family != before.font_family || s.bold != before.bold {
            self.font = self.fonts.load(&self.settings.font_family, self.settings.bold);
        }
        if s.cutout_threshold != before.cutout_threshold || s.cutout_feather != before.cutout_feather {
            self.rebuild_mask(true);
        }
        if self.settings.bg_image != before.bg_image {
            let bg = self.settings.bg_image.clone();
            if bg.is_empty() || bg == "source" {
                self.background = None;
            } else {
                self.load_background(&bg);
            }
        }
        self.dirty = true;
        self.request_render();
    }

    pub fn set_ui(&mut self, key: &str, value: Value) {
        if self.ui.get(key) != Some(&value) {
            self.ui.insert(key.to_string(), value);
            self.dirty = true;
        }
    }

    /// Writes settings, presets and window state to ~/.config/asciiwall if anything changed.
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let cfg = config_dir();
        write_json(&cfg.join("settings.json"), &Value::Object(self.settings.to_value()));
        write_json(&cfg.join("ui.json"), &Value::Object(self.ui.clone()));
        write_json(&cfg.join("presets.json"), &Value::Array(self.presets.clone()));
        write_json(&cfg.join("sizes.json"), &Value::Array(self.sizes.clone()));
    }

    // ── presets ──

    pub fn apply_preset(&mut self, i: usize) {
        let Some(Value::Object(style)) = self.presets.get(i).and_then(|p| p.get("style")).cloned() else { return };
        let before = self.settings.clone();
        self.settings.apply(&style);
        if self.settings != before {
            self.after_change(&before);
        }
    }
    pub fn save_preset(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        upsert(&mut self.presets, name, json!({"name": name, "style": self.settings.style()}));
        self.dirty = true;
        self.toast(format!("Saved the style “{name}”"));
    }
    pub fn delete_preset(&mut self, i: usize) {
        self.dirty |= remove_at(&mut self.presets, i);
    }
    /// Puts back the built-in styles that were deleted (or changed); the user's own stay.
    pub fn restore_presets(&mut self) {
        Self::restore(&mut self.presets, builtin_styles());
        self.dirty = true;
    }
    fn restore(list: &mut Vec<Value>, builtin: Vec<Value>) {
        let own: Vec<Value> = list.iter().filter(|p| !builtin.iter().any(|b| name_of(b) == name_of(p))).cloned().collect();
        *list = builtin;
        list.extend(own);
    }

    pub fn apply_size(&mut self, i: usize) {
        let Some(p) = self.sizes.get(i).cloned() else { return };
        let (Some(w), Some(h)) = (p.get("w").and_then(|v| v.as_u64()), p.get("h").and_then(|v| v.as_u64())) else { return };
        let before = self.settings.clone();
        self.settings.width = w as u32;
        self.settings.height = h as u32;
        self.settings = self.settings.clone().clamped();
        if self.settings != before {
            self.after_change(&before);
        }
    }
    pub fn save_size(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        upsert(&mut self.sizes, name, json!({"name": name, "w": self.settings.width, "h": self.settings.height}));
        self.dirty = true;
        self.toast(format!("Saved the size “{name}”"));
    }
    pub fn delete_size(&mut self, i: usize) {
        self.dirty |= remove_at(&mut self.sizes, i);
    }
    pub fn restore_sizes(&mut self) {
        Self::restore(&mut self.sizes, builtin_sizes());
        self.dirty = true;
    }

    // ── images ──

    /// Decodes on a worker; with the image comes its cached matte, if the cutout was run on it before.
    pub fn open_image(&mut self, path: &str) {
        let path = local_path(path);
        let post = self.post.clone();
        std::thread::spawn(move || {
            let loaded = Pixmap::load(&path);
            let hash = model::sha256_file(Path::new(&path)).unwrap_or_default();
            let cached = loaded.as_ref().ok().and_then(|img| {
                let m = Pixmap::load(matte_path(&hash).to_str()?).ok()?;
                ((m.w, m.h) == (img.w, img.h)).then(|| m.rgba.chunks_exact(4).map(|p| p[0]).collect::<Vec<u8>>())
            });
            post(Box::new(move |app| match loaded {
                Ok(img) => {
                    app.image_seed = crate::scheme::image_seed(&img.rgba, img.w, img.h);
                    app.source = Some(Arc::new(img));
                    app.source_path = path.clone();
                    app.source_hash = hash;
                    app.strokes.clear();
                    app.stroke_open = false;
                    app.matte = cached.map(Arc::new);
                    app.rebuild_mask(false);
                    app.set_ui("lastImage", path.into());
                    app.request_render();
                }
                Err(e) => app.toast(format!("Could not open the image: {e}")),
            }));
        });
    }

    pub fn close_image(&mut self) {
        self.source = None;
        self.source_path.clear();
        self.matte = None;
        self.base = None;
        self.mask = None;
        self.strokes.clear();
        self.image_seed = None;
        self.ui.remove("lastImage");
        self.dirty = true;
    }

    fn load_background(&mut self, path: &str) {
        let path = local_path(path);
        let post = self.post.clone();
        std::thread::spawn(move || {
            let loaded = Pixmap::load(&path);
            post(Box::new(move |app| match loaded {
                Ok(img) => {
                    if app.settings.bg_image == path {
                        app.background = Some(Arc::new(img));
                        app.request_render();
                    }
                }
                Err(e) => {
                    app.toast(format!("Could not open the background: {e}"));
                    app.set("bgImage", "".into());
                }
            }));
        });
    }

    pub fn open_background(&mut self, path: &str) {
        self.set("bgImage", local_path(path).into());
    }

    // ── preview ──

    /// The preview item's size in device pixels. The wallpaper is rendered to fit it (never larger than itself).
    pub fn set_preview_size(&mut self, w: u32, h: u32) {
        if self.preview_px != (w, h) {
            self.preview_px = (w, h);
            self.request_render();
        }
    }

    pub fn set_view(&mut self, v: i32) {
        if self.view != v {
            self.view = v;
            self.request_render();
        }
    }

    fn mask_wanted(&self) -> bool {
        self.settings.cutout_enabled || self.view == 1
    }

    pub fn request_render(&mut self) {
        let (Some(source), Some(font)) = (self.source.clone(), self.font.clone()) else { return };
        if self.preview_px.0 == 0 || self.preview_px.1 == 0 {
            return;
        }
        let scale = (self.preview_px.0 as f32 / self.settings.width as f32)
            .min(self.preview_px.1 as f32 / self.settings.height as f32)
            .min(1.0);
        self.job_id += 1;
        self.busy = true;
        let job = RenderJob {
            id: self.job_id,
            settings: self.settings.clone(),
            source,
            mask: self.mask_wanted().then(|| self.mask.clone()).flatten(),
            mask_rev: self.mask_rev,
            background: self.background.clone(),
            font,
            scale,
            view: match self.view {
                1 => View::Matte,
                2 => View::Blanked,
                _ => View::Normal,
            },
        };
        *self.queue.slot.lock().unwrap() = Some(job);
        self.queue.cancel.store(true, Ordering::Relaxed);
        self.queue.wake.notify_one();
    }

    // ── mask and brush ──

    /// Rebuilds the mask from the matte and the strokes. `base_too` when the threshold or feather changed.
    fn rebuild_mask(&mut self, base_too: bool) {
        let Some(src) = self.source.clone() else { return };
        let (w, h) = (src.w as usize, src.h as usize);
        if base_too || self.base.is_none() {
            self.base = self
                .matte
                .as_ref()
                .map(|m| Arc::new(mask::base(Some(m.as_slice()), w, h, self.settings.cutout_threshold, self.settings.cutout_feather)));
        }
        self.mask = if self.base.is_none() && self.strokes.is_empty() {
            None
        } else {
            let mut m = match &self.base {
                Some(b) => b.as_ref().clone(),
                None => vec![255u8; w * h],
            };
            for s in &self.strokes {
                mask::paint(&mut m, w, h, s);
            }
            Some(Arc::new(m))
        };
        self.mask_rev += 1;
    }

    fn placement(&self) -> Option<Placement> {
        let src = self.source.as_ref()?;
        let s = &self.settings;
        Some(place(s.fit.as_str(), s.scale, s.offset_x, s.offset_y, s.width as f64, s.height as f64, src.w as f64, src.h as f64))
    }

    /// A point of the preview item (in its own units, with its size) as a source-image point.
    fn to_source(&self, x: f64, y: f64, item_w: f64, item_h: f64) -> Option<(f32, f32)> {
        let src = self.source.as_ref()?;
        let p = self.placement()?;
        let (wx, wy) = (x / item_w.max(1.0) * self.settings.width as f64, y / item_h.max(1.0) * self.settings.height as f64);
        let (sx, sy) = p.to_source(wx, wy, src.w as f64, src.h as f64);
        Some((sx as f32, sy as f32))
    }

    /// Starts a stroke. `size` is the brush's diameter in wallpaper pixels.
    pub fn stroke_begin(&mut self, x: f64, y: f64, item_w: f64, item_h: f64, keep: bool, size: f64) {
        let (Some(pt), Some(p), Some(src)) = (self.to_source(x, y, item_w, item_h), self.placement(), self.source.clone()) else { return };
        let radius = (size / 2.0 / p.w * src.w as f64).max(0.5) as f32;
        self.strokes.push(Stroke { keep, radius, points: vec![pt] });
        self.stroke_open = true;
        self.paint_last(1);
    }

    pub fn stroke_to(&mut self, x: f64, y: f64, item_w: f64, item_h: f64) {
        if !self.stroke_open {
            return;
        }
        let Some(pt) = self.to_source(x, y, item_w, item_h) else { return };
        let Some(s) = self.strokes.last_mut() else { return };
        if s.points.last() == Some(&pt) {
            return;
        }
        s.points.push(pt);
        self.paint_last(2);
    }

    pub fn stroke_end(&mut self) {
        self.stroke_open = false;
    }

    /// Paints the last `n` points of the newest stroke onto the mask, without redoing the strokes before it.
    fn paint_last(&mut self, n: usize) {
        let (Some(src), Some(s)) = (self.source.clone(), self.strokes.last()) else { return };
        let (w, h) = (src.w as usize, src.h as usize);
        let tail = Stroke { keep: s.keep, radius: s.radius, points: s.points[s.points.len().saturating_sub(n)..].to_vec() };
        if self.mask.is_none() {
            self.mask = Some(Arc::new(match &self.base {
                Some(b) => b.as_ref().clone(),
                None => vec![255u8; w * h],
            }));
        }
        if let Some(m) = self.mask.as_mut() {
            mask::paint(Arc::make_mut(m).as_mut_slice(), w, h, &tail);
        }
        self.mask_rev += 1;
        self.request_render();
    }

    pub fn undo_stroke(&mut self) {
        if self.strokes.pop().is_some() {
            self.stroke_open = false;
            self.rebuild_mask(false);
            self.request_render();
        }
    }

    pub fn clear_strokes(&mut self) {
        if !self.strokes.is_empty() {
            self.strokes.clear();
            self.stroke_open = false;
            self.rebuild_mask(false);
            self.request_render();
        }
    }

    // ── cutout ──

    pub fn run_cutout(&mut self) {
        let Some(src) = self.source.clone() else { return };
        if self.cutout_busy {
            return;
        }
        self.cutout_busy = true;
        let (post, hash) = (self.post.clone(), self.source_hash.clone());
        std::thread::spawn(move || {
            let start = std::time::Instant::now();
            let result = infer::matte(&src);
            if let Ok(m) = &result {
                if !hash.is_empty() {
                    let path = matte_path(&hash);
                    let _ = std::fs::create_dir_all(path.parent().unwrap());
                    let rgba: Vec<u8> = m.iter().flat_map(|&v| [v, v, v, 255]).collect();
                    let _ = export::write_png(&path, src.w, src.h, &rgba, "fast");
                }
            }
            let secs = start.elapsed().as_secs_f32();
            post(Box::new(move |app| {
                app.cutout_busy = false;
                match result {
                    Ok(m) => {
                        // the image may have been swapped while the model ran
                        if app.source.as_ref().is_some_and(|s| s.id == src.id) {
                            app.matte = Some(Arc::new(m));
                            app.runtime_error.clear();
                            if !app.settings.cutout_enabled {
                                app.set("cutoutEnabled", true.into());
                            }
                            app.rebuild_mask(true);
                            app.request_render();
                            app.toast(format!("Cutout done in {secs:.1} s"));
                        }
                    }
                    Err(e) => {
                        app.runtime_error = e.clone();
                        app.toast(e);
                    }
                }
            }));
        });
    }

    /// Forgets the model's matte (the brush strokes stay).
    pub fn clear_matte(&mut self) {
        if self.matte.take().is_some() {
            self.base = None;
            if !self.source_hash.is_empty() {
                let _ = std::fs::remove_file(matte_path(&self.source_hash));
            }
            self.rebuild_mask(true);
            self.request_render();
        }
    }

    /// Fetches the model. Called only from the download dialog's confirm button.
    pub fn download_model(&mut self) {
        if self.downloading || model::is_ready() {
            return;
        }
        self.downloading = true;
        self.download_progress = 0.0;
        self.download_cancel = Arc::new(AtomicBool::new(false));
        let (post, cancel) = (self.post.clone(), self.download_cancel.clone());
        std::thread::spawn(move || {
            let mut last = 0u64;
            let result = model::download(&cancel, &mut |done, total| {
                let step = done * 200 / total.max(1);
                if step != last {
                    last = step;
                    let f = done as f64 / total.max(1) as f64;
                    post(Box::new(move |app| app.download_progress = f));
                }
            });
            post(Box::new(move |app| {
                app.downloading = false;
                match result {
                    Ok(_) => app.toast("The cutout model is ready"),
                    Err(e) if e == "cancelled" => app.toast("Download cancelled"),
                    Err(e) => app.toast(format!("The download failed: {e}")),
                }
            }));
        });
    }

    pub fn cancel_download(&mut self) {
        self.download_cancel.store(true, Ordering::Relaxed);
    }

    // ── export ──

    pub fn default_export_name(&self, ext: &str) -> String {
        let stem = Path::new(&self.source_path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or("wallpaper".into());
        format!("{stem}-ascii-{}x{}.{ext}", self.settings.width, self.settings.height)
    }

    fn export_job(&self) -> Option<RenderJob> {
        Some(RenderJob {
            id: 0,
            settings: self.settings.clone(),
            source: self.source.clone()?,
            mask: self.settings.cutout_enabled.then(|| self.mask.clone()).flatten(),
            mask_rev: self.mask_rev,
            background: self.background.clone(),
            font: self.font.clone()?,
            scale: 1.0,
            view: View::Normal,
        })
    }

    /// Renders at full size and writes the PNG, on a worker.
    pub fn export_png(&mut self, path: &str) {
        let path = local_path(path);
        let Some(job) = self.export_job() else { return };
        if self.exporting {
            return;
        }
        self.exporting = true;
        if let Some(dir) = Path::new(&path).parent() {
            self.set_ui("exportDir", dir.to_string_lossy().into_owned().into());
        }
        let post = self.post.clone();
        std::thread::spawn(move || {
            let result = render(&job.scene(), &mut Cache::default(), &AtomicBool::new(false))
                .ok_or_else(|| "the render was interrupted".to_string())
                .and_then(|f| export::write_png(Path::new(&path), f.w, f.h, &f.rgba, &job.settings.png_compression));
            post(Box::new(move |app| {
                app.exporting = false;
                match result {
                    Ok(saved) => {
                        let name = Path::new(&path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        app.last_export = json!({
                            "path": path, "name": name, "bytes": saved.bytes, "size": fmt_bytes(saved.bytes),
                            "seconds": saved.seconds, "level": job.settings.png_compression,
                        })
                        .to_string();
                        app.toast(format!("Saved {name} · {} · {:.2} s", fmt_bytes(saved.bytes), saved.seconds));
                    }
                    Err(e) => app.toast(format!("Could not save: {e}")),
                }
            }));
        });
    }

    /// The wallpaper's characters as text.
    pub fn text(&self) -> String {
        let Some(job) = self.export_job() else { return String::new() };
        let scene = Scene { background: None, ..job.scene() };
        ascii_core::render::text(&scene, &mut Cache::default())
    }

    pub fn export_text(&mut self, path: &str) {
        let path = local_path(path);
        let text = self.text();
        match export::write_text(Path::new(&path), &text) {
            Ok(s) => self.toast(format!("Saved the text · {}", fmt_bytes(s.bytes))),
            Err(e) => self.toast(format!("Could not save: {e}")),
        }
    }

    // ── fonts ──

    fn reload_fonts(&mut self) {
        self.fonts.rescan_dir(&fonts_dir());
        self.font = self.fonts.load(&self.settings.font_family, self.settings.bold);
        self.refresh_font_lists();
    }

    /// Rebuilds what `snapshot` shows of the fonts. Call after the fonts, or the downloads in progress, change.
    fn refresh_font_lists(&mut self) {
        let gfonts: Vec<Value> = GOOGLE_FONTS
            .iter()
            .map(|(family, path, _)| {
                let file = fonts_dir().join(Path::new(path).file_name().unwrap());
                json!({"family": family, "installed": file.exists() || self.fonts.has(family), "busy": self.font_jobs.iter().any(|f| f == family)})
            })
            .collect();
        self.font_lists = (self.fonts.families(), Value::Array(gfonts).to_string());
    }

    /// Copies a font file into the app's fonts folder and selects it. The file is checked first, so a bad one never
    /// replaces a font of the same name that is already there.
    pub fn add_font_file(&mut self, path: &str) {
        let path = local_path(path);
        let src = Path::new(&path);
        let Some(name) = src.file_name() else { return };
        let data = match read_font(src) {
            Ok(d) => d,
            Err(e) => {
                self.toast(e);
                return;
            }
        };
        let dest = fonts_dir().join(name);
        if let Err(e) = install_font(&dest, &data) {
            self.toast(format!("Could not add the font: {e}"));
            return;
        }
        self.reload_fonts();
        match self.fonts.family_of(&dest) {
            Some(family) => {
                self.set("fontFamily", family.clone().into());
                self.toast(format!("Added {family}"));
            }
            None => self.toast("That file is not a font this app can read"),
        }
    }

    /// Fetches one of the listed Google Fonts into the app's fonts folder. Called from its download button.
    pub fn download_font(&mut self, family: &str) {
        let Some((family, rel, sha256)) = GOOGLE_FONTS.iter().find(|(f, ..)| *f == family).copied() else { return };
        if self.font_jobs.iter().any(|f| f == family) {
            return;
        }
        self.font_jobs.push(family.to_string());
        self.refresh_font_lists();
        let post = self.post.clone();
        std::thread::spawn(move || {
            let result = fetch_font(rel, sha256);
            post(Box::new(move |app| {
                app.font_jobs.retain(|f| f != family);
                app.refresh_font_lists();
                match result {
                    Ok(dest) => {
                        app.reload_fonts();
                        let name = app.fonts.family_of(&dest).unwrap_or(family.to_string());
                        app.set("fontFamily", name.clone().into());
                        app.toast(format!("Downloaded {name}"));
                    }
                    Err(e) => app.toast(format!("Could not download {family}: {e}")),
                }
            }));
        });
    }
}

fn matte_path(hash: &str) -> PathBuf {
    model::cache_dir().join("mattes").join(format!("{hash}.png"))
}

/// The most a font file may be (the biggest of the listed ones is well under this).
const FONT_MAX: u64 = 8 << 20;

/// Reads a file the user picked, and checks that it is a font and not absurdly large.
fn read_font(path: &Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut data = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(FONT_MAX + 1).read_to_end(&mut data))
        .map_err(|e| format!("Could not read the font: {e}"))?;
    if data.len() as u64 > FONT_MAX {
        return Err("That font file is too large".into());
    }
    if !ascii_core::fonts::is_font(&data) {
        return Err("That file is not a font this app can read".into());
    }
    Ok(data)
}

/// Writes the font next to its final name and renames it into place.
fn install_font(dest: &Path, data: &[u8]) -> Result<(), String> {
    std::fs::create_dir_all(fonts_dir()).map_err(|e| e.to_string())?;
    let part = dest.with_extension("part");
    std::fs::write(&part, data).map_err(|e| e.to_string())?;
    std::fs::rename(&part, dest).map_err(|e| {
        let _ = std::fs::remove_file(&part);
        e.to_string()
    })
}

fn fetch_font(rel: &str, sha256: &str) -> Result<PathBuf, String> {
    use std::io::Read;
    let url = format!("{GOOGLE_FONTS_BASE}{}", rel.replace('[', "%5B").replace(']', "%5D").replace(',', "%2C"));
    let resp = ascii_core::net::agent().get(&url).call().map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    resp.into_reader().take(FONT_MAX + 1).read_to_end(&mut data).map_err(|e| e.to_string())?;
    if data.len() as u64 > FONT_MAX {
        return Err("the file is larger than expected".into());
    }
    if format!("{:x}", Sha256::digest(&data)) != sha256 {
        return Err("the file does not match the expected checksum".into());
    }
    if !ascii_core::fonts::is_font(&data) {
        return Err("the file is not a font".into());
    }
    let dest = fonts_dir().join(Path::new(rel).file_name().unwrap());
    install_font(&dest, &data)?;
    Ok(dest)
}
