// Every option of a render, as one struct. The app keeps it as JSON (camelCase keys), which is also the format of
// saved settings and of presets (a preset is a JSON object holding only the style keys).
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    // ── output ──
    pub width: u32,
    pub height: u32,
    /// none, fast, balanced, smallest
    pub png_compression: String,

    // ── image placement ──
    /// cover, contain, stretch
    pub fit: String,
    /// 1 = as the fit gives it
    pub scale: f32,
    /// percent of the wallpaper's width / height
    pub offset_x: f32,
    pub offset_y: f32,

    // ── text ──
    pub font_family: String,
    pub bold: bool,
    /// CSS pixels at export size
    pub font_size: f32,
    pub line_height: f32,
    /// simple, dense, blocks, braille, binary, custom
    pub charset: String,
    pub custom_chars: String,
    /// 0..100: how far a cell may stray from its own character
    pub jitter: f32,
    /// noise (random per cell) or ordered (a regular dither pattern)
    pub jitter_mode: String,
    pub seed: u32,

    // ── tone ──
    pub brightness: f32, // -100..100
    pub contrast: f32,   // -100..100
    pub gamma: f32,      // 0.2..3
    pub invert: bool,
    pub edge_boost: f32, // 0..100

    // ── colour ──
    /// source, boosted, single, gradient
    pub colour_mode: String,
    pub text_colour: String,
    pub gradient_to: String,
    /// degrees, 0 = left to right, 90 = top to bottom
    pub gradient_angle: f32,
    /// percent, used by the boosted mode
    pub saturation: f32,
    /// percent: multiplies the image's colours (bright ones clip to full)
    pub colour_gain: f32,
    /// 0..100: how far a cell's colour may stray in hue and brightness
    pub colour_jitter: f32,
    /// 0..100: lifts dark source colours towards full brightness
    pub colour_lift: f32,
    pub bg_colour: String,

    // ── shadows to black ──
    pub shadow_cutoff: f32,   // 0..100
    pub shadow_softness: f32, // 0..100

    // ── cutout ──
    pub cutout_enabled: bool,
    /// subject, background, dim
    pub cutout_output: String,
    pub cutout_threshold: f32, // 0..100
    pub cutout_feather: f32,   // source pixels
    pub cutout_dim: f32,       // 0..100, how much the other side is dimmed in the dim mode

    // ── effects ──
    pub glow_radius: f32,   // px, 0 = off
    pub glow_strength: f32, // 0..200
    pub text_shadow_x: f32,
    pub text_shadow_y: f32,
    pub text_shadow_blur: f32,
    pub text_shadow_colour: String,
    pub text_shadow_opacity: f32, // 0..100, 0 = off
    pub aberration: f32,          // px, 0 = off
    pub scanlines: f32,           // 0..100, 0 = off
    pub scanline_spacing: f32,    // px
    pub grain: f32,               // 0..100, 0 = off

    // ── background image ──
    /// "" (none), "source" (the image being converted) or a file path
    pub bg_image: String,
    pub bg_fit: String,
    pub bg_scale: f32,
    pub bg_x: f32,
    pub bg_y: f32,
    pub bg_blur: f32, // px
    pub bg_dim: f32,  // 0..100
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            width: 1920,
            height: 1080,
            png_compression: "none".into(),
            fit: "cover".into(),
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            font_family: String::new(),
            bold: false,
            font_size: 14.0,
            line_height: 1.0,
            charset: "simple".into(),
            custom_chars: " .:-=+*#%@".into(),
            jitter: 0.0,
            jitter_mode: "noise".into(),
            seed: 1,
            brightness: 0.0,
            contrast: 0.0,
            gamma: 1.0,
            invert: false,
            edge_boost: 0.0,
            colour_mode: "source".into(),
            text_colour: "#e8e6e3".into(),
            gradient_to: "#7aa2f7".into(),
            gradient_angle: 90.0,
            saturation: 150.0,
            colour_gain: 100.0,
            colour_jitter: 0.0,
            colour_lift: 0.0,
            bg_colour: "#000000".into(),
            shadow_cutoff: 0.0,
            shadow_softness: 0.0,
            cutout_enabled: false,
            cutout_output: "subject".into(),
            cutout_threshold: 50.0,
            cutout_feather: 0.0,
            cutout_dim: 80.0,
            glow_radius: 0.0,
            glow_strength: 100.0,
            text_shadow_x: 2.0,
            text_shadow_y: 2.0,
            text_shadow_blur: 4.0,
            text_shadow_colour: "#000000".into(),
            text_shadow_opacity: 0.0,
            aberration: 0.0,
            scanlines: 0.0,
            scanline_spacing: 4.0,
            grain: 0.0,
            bg_image: String::new(),
            bg_fit: "cover".into(),
            bg_scale: 1.0,
            bg_x: 0.0,
            bg_y: 0.0,
            bg_blur: 0.0,
            bg_dim: 50.0,
        }
    }
}

/// The keys a style preset carries: the look, not the wallpaper size, the image placement or the cutout.
pub const STYLE_KEYS: &[&str] = &[
    "fontFamily", "bold", "fontSize", "lineHeight", "charset", "customChars", "jitter", "jitterMode",
    "brightness", "contrast", "gamma", "invert", "edgeBoost",
    "colourMode", "textColour", "gradientTo", "gradientAngle", "saturation", "colourGain", "colourJitter", "colourLift", "bgColour",
    "shadowCutoff", "shadowSoftness",
    "glowRadius", "glowStrength", "textShadowX", "textShadowY", "textShadowBlur", "textShadowColour",
    "textShadowOpacity", "aberration", "scanlines", "scanlineSpacing", "grain",
];

impl Settings {
    pub fn from_json(text: &str) -> Settings {
        serde_json::from_str(text).unwrap_or_default()
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
    pub fn to_value(&self) -> Map<String, Value> {
        match serde_json::to_value(self).unwrap() {
            Value::Object(m) => m,
            _ => unreachable!(),
        }
    }
    /// Sets one key from a JSON value. An unknown key or a value of the wrong type leaves the settings as they were.
    pub fn set(&mut self, key: &str, value: Value) -> bool {
        let mut m = self.to_value();
        if !m.contains_key(key) {
            return false;
        }
        m.insert(key.to_string(), value);
        match serde_json::from_value::<Settings>(Value::Object(m)) {
            Ok(s) => {
                *self = s.clamped();
                true
            }
            Err(_) => false,
        }
    }
    /// Applies the keys of a JSON object (a preset, or settings read from a file).
    pub fn apply(&mut self, patch: &Map<String, Value>) {
        for (k, v) in patch {
            self.set(k, v.clone());
        }
    }
    /// The style keys of these settings, as a preset.
    pub fn style(&self) -> Map<String, Value> {
        let all = self.to_value();
        STYLE_KEYS
            .iter()
            .filter_map(|k| all.get(*k).map(|v| (k.to_string(), v.clone())))
            .collect()
    }
    pub fn clamped(mut self) -> Settings {
        let c = |v: f32, lo: f32, hi: f32, d: f32| if v.is_finite() { v.clamp(lo, hi) } else { d };
        self.width = self.width.clamp(16, 16384);
        self.height = self.height.clamp(16, 16384);
        self.scale = c(self.scale, 0.1, 10.0, 1.0);
        self.offset_x = c(self.offset_x, -100.0, 100.0, 0.0);
        self.offset_y = c(self.offset_y, -100.0, 100.0, 0.0);
        self.font_size = c(self.font_size, 1.0, 120.0, 14.0);
        self.line_height = c(self.line_height, 0.5, 2.5, 1.0);
        self.jitter = c(self.jitter, 0.0, 100.0, 0.0);
        self.brightness = c(self.brightness, -100.0, 100.0, 0.0);
        self.contrast = c(self.contrast, -100.0, 100.0, 0.0);
        self.gamma = c(self.gamma, 0.2, 3.0, 1.0);
        self.edge_boost = c(self.edge_boost, 0.0, 100.0, 0.0);
        self.saturation = c(self.saturation, 0.0, 300.0, 100.0);
        self.colour_gain = c(self.colour_gain, 0.0, 400.0, 100.0);
        self.colour_jitter = c(self.colour_jitter, 0.0, 100.0, 0.0);
        self.colour_lift = c(self.colour_lift, 0.0, 100.0, 0.0);
        self.shadow_cutoff = c(self.shadow_cutoff, 0.0, 100.0, 0.0);
        self.shadow_softness = c(self.shadow_softness, 0.0, 100.0, 0.0);
        self.cutout_threshold = c(self.cutout_threshold, 0.0, 100.0, 50.0);
        self.cutout_feather = c(self.cutout_feather, 0.0, 100.0, 0.0);
        self.cutout_dim = c(self.cutout_dim, 0.0, 100.0, 80.0);
        self.glow_radius = c(self.glow_radius, 0.0, 100.0, 0.0);
        self.glow_strength = c(self.glow_strength, 0.0, 200.0, 100.0);
        self.text_shadow_x = c(self.text_shadow_x, -50.0, 50.0, 0.0);
        self.text_shadow_y = c(self.text_shadow_y, -50.0, 50.0, 0.0);
        self.text_shadow_blur = c(self.text_shadow_blur, 0.0, 50.0, 0.0);
        self.text_shadow_opacity = c(self.text_shadow_opacity, 0.0, 100.0, 0.0);
        self.aberration = c(self.aberration, 0.0, 20.0, 0.0);
        self.scanlines = c(self.scanlines, 0.0, 100.0, 0.0);
        self.scanline_spacing = c(self.scanline_spacing, 2.0, 32.0, 4.0);
        self.grain = c(self.grain, 0.0, 100.0, 0.0);
        self.bg_scale = c(self.bg_scale, 0.1, 10.0, 1.0);
        self.bg_x = c(self.bg_x, -100.0, 100.0, 0.0);
        self.bg_y = c(self.bg_y, -100.0, 100.0, 0.0);
        self.bg_blur = c(self.bg_blur, 0.0, 100.0, 0.0);
        self.bg_dim = c(self.bg_dim, 0.0, 100.0, 0.0);
        self
    }
    /// True when nothing spills outside a cell: no glow, shadow, aberration, scanlines, grain or background image.
    pub fn effects_off(&self) -> bool {
        self.glow_radius <= 0.0
            && self.text_shadow_opacity <= 0.0
            && self.aberration <= 0.0
            && self.scanlines <= 0.0
            && self.grain <= 0.0
            && self.bg_image.is_empty()
    }
}

/// "#rgb", "#rrggbb" or "#aarrggbb" to [r, g, b]; anything else is black.
pub fn parse_colour(s: &str) -> [u8; 3] {
    let h = s.trim().trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    match h.len() {
        3 => {
            let d = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).unwrap_or(0) * 17;
            [d(0), d(1), d(2)]
        }
        6 => [p(0), p(2), p(4)],
        8 => [p(2), p(4), p(6)],
        _ => [0, 0, 0],
    }
}

/// The built-in style presets, one per example look.
pub fn builtin_presets() -> Vec<(String, Map<String, Value>)> {
    let d = Settings::default();
    let mk = |name: &str, f: &dyn Fn(&mut Settings)| {
        let mut s = d.clone();
        f(&mut s);
        (name.to_string(), s.style())
    };
    vec![
        mk("Symbols", &|s| {
            s.charset = "dense".into();
            s.jitter = 30.0;
            s.font_size = 12.0;
            s.colour_mode = "boosted".into();
            s.saturation = 70.0;
            s.colour_lift = 25.0;
            s.contrast = 10.0;
            s.shadow_cutoff = 6.0;
        }),
        mk("Warm ramp", &|s| {
            s.charset = "simple".into();
            s.font_size = 14.0;
            s.colour_mode = "source".into();
            s.colour_lift = 35.0;
            s.bg_colour = "#0a0a0f".into();
            s.shadow_cutoff = 8.0;
            s.shadow_softness = 10.0;
        }),
        mk("Mono", &|s| {
            s.charset = "custom".into();
            s.custom_chars = " .:+#@".into();
            s.font_size = 12.0;
            s.colour_mode = "single".into();
            s.text_colour = "#e6e6e6".into();
            s.contrast = 35.0;
            s.brightness = 8.0;
            s.shadow_cutoff = 10.0;
        }),
        // Tuned against the Fallen Angel reference: big bold symbols, bright colour, dithered.
        mk("Bold dither", &|s| {
            s.font_family = "DejaVu Sans Mono".into();
            s.charset = "simple".into();
            s.font_size = 32.0;
            s.line_height = 1.0;
            s.bold = true;
            s.jitter = 22.0;
            s.jitter_mode = "ordered".into();
            s.gamma = 0.55;
            s.brightness = -8.0;
            s.contrast = 15.0;
            s.colour_mode = "boosted".into();
            s.saturation = 150.0;
            s.colour_gain = 120.0;
            s.colour_jitter = 45.0;
            s.bg_colour = "#0a0a0f".into();
        }),
    ]
}
