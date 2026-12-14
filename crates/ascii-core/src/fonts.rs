// Finds fonts (the system's, and files the user added) and loads one as outlines.
use ab_glyph::{Font as _, FontArc, FontRef, FontVec, VariableFont as _};
use fontdb::{Database, Source};
use std::path::{Path, PathBuf};

pub struct Fonts {
    db: Database,
    /// Folders whose fonts are offered whether or not they are monospaced (the user put them there).
    user_dirs: Vec<PathBuf>,
}

#[derive(Clone)]
pub struct Font {
    pub family: String,
    pub bold: bool,
    pub font: FontArc,
}

fn source_path(source: &Source) -> Option<&Path> {
    match source {
        Source::File(p) => Some(p.as_path()),
        Source::SharedFile(p, _) => Some(p.as_path()),
        _ => None,
    }
}

fn source_in(source: &Source, dir: &Path) -> bool {
    source_path(source).is_some_and(|p| p.starts_with(dir))
}

const PREFERRED: [&str; 6] = ["JetBrains Mono", "DejaVu Sans Mono", "Hack", "Liberation Mono", "Noto Sans Mono", "Adwaita Mono"];

impl Fonts {
    pub fn system() -> Fonts {
        let mut db = Database::new();
        db.load_system_fonts();
        Fonts { db, user_dirs: Vec::new() }
    }

    /// Adds every font in a folder (the app's own fonts folder).
    pub fn add_dir(&mut self, dir: &Path) {
        self.db.load_fonts_dir(dir);
        if !self.user_dirs.iter().any(|d| d == dir) {
            self.user_dirs.push(dir.to_path_buf());
        }
    }

    /// Forgets the fonts of a user folder and reads it again, leaving the system fonts as scanned (that scan is slow).
    pub fn rescan_dir(&mut self, dir: &Path) {
        let stale: Vec<_> = self.db.faces().filter(|f| source_in(&f.source, dir)).map(|f| f.id).collect();
        for id in stale {
            self.db.remove_face(id);
        }
        self.db.load_fonts_dir(dir);
    }

    fn is_user(&self, source: &Source) -> bool {
        self.user_dirs.iter().any(|d| source_in(source, d))
    }

    /// Monospaced text families (icon and emoji fonts left out), plus everything from the user's folders, sorted.
    pub fn families(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .db
            .faces()
            .filter(|f| f.monospaced || self.is_user(&f.source))
            .filter_map(|f| f.families.first().map(|(n, _)| n.clone()))
            .filter(|n| !n.contains("Icons") && !n.contains("Emoji") && !n.contains("Symbols"))
            .collect();
        out.sort_by_key(|n| n.to_lowercase());
        out.dedup();
        out
    }

    /// The family name of the font in a file that was loaded.
    pub fn family_of(&self, path: &Path) -> Option<String> {
        self.db.faces().find_map(|f| {
            (source_path(&f.source) == Some(path)).then(|| f.families.first().map(|(n, _)| n.clone())).flatten()
        })
    }

    pub fn has(&self, family: &str) -> bool {
        self.db.faces().any(|f| f.families.iter().any(|(n, _)| n == family))
    }

    pub fn default_family(&self) -> String {
        let all = self.families();
        PREFERRED
            .iter()
            .find(|p| all.iter().any(|f| f == *p))
            .map(|p| p.to_string())
            .or_else(|| all.first().cloned())
            .unwrap_or_default()
    }

    /// The regular (or bold) face of a family; an unknown (or empty) name gives the default family.
    pub fn load(&self, family: &str, bold: bool) -> Option<Font> {
        let name = if !family.is_empty() && self.has(family) { family.to_string() } else { self.default_family() };
        // the upright face whose weight is nearest to the one wanted (an oblique one only if there is nothing else)
        let want: i32 = if bold { 700 } else { 400 };
        let id = self
            .db
            .faces()
            .filter(|f| f.families.iter().any(|(n, _)| *n == name))
            .min_by_key(|f| (f.style != fontdb::Style::Normal, (f.weight.0 as i32 - want).abs()))
            .map(|f| f.id)?;
        let mut font = self
            .db
            .with_face_data(id, |data, index| FontVec::try_from_vec_and_index(data.to_vec(), index).ok())??;
        // a variable font opens at its default instance, which is not always the regular one
        font.set_variation(b"wght", if bold { 700.0 } else { 400.0 });
        font.set_variation(b"wdth", 100.0);
        Some(Font { family: name, bold, font: FontArc::new(font) })
    }
}

impl Font {
    /// The font's line box and advance at a CSS font size of 1 px: (advance, ascent, descent), descent negative.
    /// ab_glyph scales by ascent − descent; CSS by the em square, so the two are converted here.
    pub fn em_metrics(&self) -> (f32, f32, f32) {
        let upm = self.font.units_per_em().unwrap_or(1000.0);
        let id = self.font.glyph_id('0');
        let adv = self.font.h_advance_unscaled(id);
        let adv = if adv > 0.0 { adv } else { upm * 0.6 };
        (adv / upm, self.font.ascent_unscaled() / upm, self.font.descent_unscaled() / upm)
    }
    /// ab_glyph's scale for a CSS font size in pixels.
    pub fn px_scale(&self, css_px: f32) -> ab_glyph::PxScale {
        let upm = self.font.units_per_em().unwrap_or(1000.0);
        ab_glyph::PxScale::from(css_px * self.font.height_unscaled() / upm)
    }
}

/// Whether the bytes are a font whose outlines can be read.
pub fn is_font(data: &[u8]) -> bool {
    FontRef::try_from_slice(data).is_ok()
}
