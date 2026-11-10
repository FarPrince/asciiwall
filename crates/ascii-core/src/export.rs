// Writing the result: a PNG at the chosen compression level, or the characters as a text file.
use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

pub struct Saved {
    pub bytes: u64,
    pub seconds: f32,
}

pub const COMPRESSION_LEVELS: [&str; 4] = ["none", "fast", "balanced", "smallest"];

/// All four levels give the same lossless picture; they trade file size against the time it takes to save.
fn level(name: &str) -> png::Compression {
    match name {
        "fast" => png::Compression::Fast,
        "balanced" => png::Compression::Balanced,
        "smallest" => png::Compression::High,
        _ => png::Compression::NoCompression,
    }
}

fn temp_path(path: &Path) -> std::path::PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    path.with_file_name(name)
}

/// Writes opaque RGB (a wallpaper needs no alpha) to a temporary file next to `path`, then renames it into place.
pub fn write_png(path: &Path, w: u32, h: u32, rgba: &[u8], compression: &str) -> Result<Saved, String> {
    let start = Instant::now();
    let tmp = temp_path(path);
    let result = (|| -> Result<(), String> {
        let file = fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        let mut enc = png::Encoder::new(BufWriter::with_capacity(1 << 20, file), w, h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(level(compression));
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        let mut stream = writer.stream_writer().map_err(|e| e.to_string())?;
        let mut row = vec![0u8; w as usize * 3];
        for line in rgba.chunks_exact(w as usize * 4) {
            for (d, s) in row.chunks_exact_mut(3).zip(line.chunks_exact(4)) {
                d.copy_from_slice(&s[..3]);
            }
            stream.write_all(&row).map_err(|e| e.to_string())?;
        }
        stream.finish().map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
    let bytes = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    Ok(Saved { bytes, seconds: start.elapsed().as_secs_f32() })
}

pub fn write_text(path: &Path, text: &str) -> Result<Saved, String> {
    let start = Instant::now();
    let tmp = temp_path(path);
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Saved { bytes: text.len() as u64, seconds: start.elapsed().as_secs_f32() })
}
