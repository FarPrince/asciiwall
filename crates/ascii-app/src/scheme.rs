// Material 3 Expressive colours around a seed, as in Harmony: the primary roles are the seed's own vivid tones, the
// neutrals the calm tonal-spot ones, and secondary and tertiary the expressive variant's contrasting hues.
use material_colors::color::Rgb;
use material_colors::dynamic_color::{DynamicScheme, Variant};
use material_colors::quantize::{Quantizer, QuantizerCelebi};
use material_colors::score::Score;

/// Used when the desktop gives no accent colour.
pub const FALLBACK_SEED: u32 = 0xFF4C_6FD0;

fn argb(c: Rgb) -> u32 {
    0xFF00_0000 | (c.red as u32) << 16 | (c.green as u32) << 8 | c.blue as u32
}

/// The scheme as the JSON that Scheme.qml reads: role name to "#aarrggbb".
pub fn scheme_json(seed: u32, dark: bool) -> String {
    let rgb = Rgb::from_u32(seed & 0xFF_FFFF);
    // A grey accent has no hue of its own: the colourful variants would invent one (a grey seed came out cyan),
    // so it gets the greyscale scheme.
    let grey = rgb.red.max(rgb.green).max(rgb.blue) - rgb.red.min(rgb.green).min(rgb.blue) < 16;
    let pick = |v: Variant| DynamicScheme::by_variant(rgb, if grey { &Variant::Monochrome } else { &v }, dark, None);
    let calm = pick(Variant::TonalSpot);
    let vivid = pick(Variant::Vibrant);
    let bold = pick(Variant::Expressive);
    let roles: Vec<(&str, u32)> = vec![
        ("primary", argb(vivid.primary())),
        ("onPrimary", argb(vivid.on_primary())),
        ("primaryContainer", argb(vivid.primary_container())),
        ("onPrimaryContainer", argb(vivid.on_primary_container())),
        ("inversePrimary", argb(vivid.inverse_primary())),
        ("secondary", argb(bold.secondary())),
        ("onSecondary", argb(bold.on_secondary())),
        ("secondaryContainer", argb(bold.secondary_container())),
        ("onSecondaryContainer", argb(bold.on_secondary_container())),
        ("tertiary", argb(bold.tertiary())),
        ("onTertiary", argb(bold.on_tertiary())),
        ("tertiaryContainer", argb(bold.tertiary_container())),
        ("onTertiaryContainer", argb(bold.on_tertiary_container())),
        ("error", argb(calm.error())),
        ("onError", argb(calm.on_error())),
        ("errorContainer", argb(calm.error_container())),
        ("onErrorContainer", argb(calm.on_error_container())),
        ("surface", argb(calm.surface())),
        ("onSurface", argb(calm.on_surface())),
        ("onSurfaceVariant", argb(calm.on_surface_variant())),
        ("surfaceContainerLowest", argb(calm.surface_container_lowest())),
        ("surfaceContainerLow", argb(calm.surface_container_low())),
        ("surfaceContainer", argb(calm.surface_container())),
        ("surfaceContainerHigh", argb(calm.surface_container_high())),
        ("surfaceContainerHighest", argb(calm.surface_container_highest())),
        ("inverseSurface", argb(calm.inverse_surface())),
        ("onInverseSurface", argb(calm.inverse_on_surface())),
        ("outline", argb(calm.outline())),
        ("outlineVariant", argb(calm.outline_variant())),
    ];
    let map: serde_json::Map<String, serde_json::Value> =
        roles.into_iter().map(|(k, v)| (k.to_string(), format!("#{v:08x}").into())).collect();
    serde_json::Value::Object(map).to_string()
}

/// The dominant colour of an image (RGBA pixels), quantized and scored as material_color_utilities does.
pub fn image_seed(rgba: &[u8], w: u32, h: u32) -> Option<u32> {
    let small = ascii_core::pixmap::resample(rgba, w, h, 4, (0.0, 0.0, w as f64, h as f64), 64, 64);
    let pixels: Vec<Rgb> = small.chunks_exact(4).filter(|p| p[3] > 200).map(|p| Rgb::new(p[0], p[1], p[2])).collect();
    if pixels.is_empty() {
        return None;
    }
    let result = QuantizerCelebi::quantize(&pixels, 128);
    if result.color_to_count.is_empty() {
        return None;
    }
    Score::score(&result.color_to_count, Some(1), None, None).first().map(|&c| argb(c))
}
