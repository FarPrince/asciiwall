// The model file: where it lives, whether it is there, and downloading it (only ever on the user's say-so).
use md5::{Digest as _, Md5};
use sha2::Sha256;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

pub const NAME: &str = "isnet-general-use.onnx";
/// rembg keeps its model weights as the assets of a release tagged v0.0.0 ("Models"); its code releases carry none.
pub const URL: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx";
pub const SIZE: u64 = 178_648_008;
/// From rembg's source (its own check of this download).
pub const MD5: &str = "fc16ebd8b0c10d971d3513d564d01e29";
/// Of the file whose size and MD5 matched on the first download (GitHub publishes no SHA-256 for it).
pub const SHA256: &str = "60920e99c45464f2ba57bee2ad08c919a52bbf852739e96947fbb4358c0d964a";

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(fallback))
        .join("asciiwall")
}
/// ~/.local/share/asciiwall
pub fn data_dir() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share")
}
/// ~/.cache/asciiwall
pub fn cache_dir() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache")
}
/// ~/.config/asciiwall
pub fn config_dir() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config")
}

pub fn path() -> PathBuf {
    data_dir().join("models").join(NAME)
}

/// In place and of the right size (the checksums were checked when it was downloaded).
pub fn is_ready() -> bool {
    fs::metadata(path()).map(|m| m.len() == SIZE).unwrap_or(false)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Downloads the model to a .part file, checks its size and checksums, and only then renames it into place.
/// `progress` gets (bytes so far, total). Returns the file's SHA-256.
pub fn download(cancel: &AtomicBool, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let dest = path();
    fs::create_dir_all(dest.parent().unwrap()).map_err(|e| e.to_string())?;
    let part = dest.with_extension("onnx.part");
    let result = (|| -> Result<String, String> {
        let resp = ureq::get(URL).call().map_err(|e| e.to_string())?;
        let mut reader = resp.into_reader();
        let mut file = fs::File::create(&part).map_err(|e| e.to_string())?;
        let (mut md5, mut sha) = (Md5::new(), Sha256::new());
        let mut buf = vec![0u8; 1 << 16];
        let mut done = 0u64;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("cancelled".into());
            }
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            done += n as u64;
            if done > SIZE {
                return Err("the file is larger than expected".into());
            }
            md5.update(&buf[..n]);
            sha.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            progress(done, SIZE);
        }
        file.sync_all().map_err(|e| e.to_string())?;
        if done != SIZE {
            return Err(format!("got {done} bytes, expected {SIZE}"));
        }
        if hex(&md5.finalize()) != MD5 {
            return Err("the MD5 checksum does not match".into());
        }
        let sha = hex(&sha.finalize());
        if !SHA256.is_empty() && sha != SHA256 {
            return Err("the SHA-256 checksum does not match".into());
        }
        Ok(sha)
    })();
    match result {
        Ok(sha) => {
            fs::rename(&part, &dest).map_err(|e| e.to_string())?;
            Ok(sha)
        }
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

/// SHA-256 of a file, as hex.
pub fn sha256_file(path: &std::path::Path) -> Result<String, String> {
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Ok(hex(&sha.finalize()))
}
