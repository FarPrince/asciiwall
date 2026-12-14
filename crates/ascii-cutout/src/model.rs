// The model file: where it lives, whether it is there, and downloading it (only ever on the user's say-so).
use sha2::{Digest as _, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

pub use ascii_core::dirs::{cache_dir, config_dir, data_dir};

pub const NAME: &str = "isnet-general-use.onnx";
/// rembg keeps its model weights as the assets of a release tagged v0.0.0 ("Models"); its code releases carry none.
pub const URL: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx";
pub const SIZE: u64 = 178_648_008;
/// Of the file whose size and rembg's own MD5 (fc16ebd8b0c10d971d3513d564d01e29) matched on the first download
/// (GitHub publishes no SHA-256 for it).
pub const SHA256: &str = "60920e99c45464f2ba57bee2ad08c919a52bbf852739e96947fbb4358c0d964a";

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

/// Reads to the end in 64 kB steps, handing each step to `each`; `cancel` is checked between steps.
fn read_chunks(reader: &mut dyn Read, cancel: Option<&AtomicBool>, mut each: impl FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
    let mut buf = vec![0u8; 1 << 16];
    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err("cancelled".into());
        }
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        each(&buf[..n])?;
    }
}

/// Downloads the model to a .part file, checks its size and checksum, and only then renames it into place.
/// `progress` gets (bytes so far, total). Returns the file's SHA-256.
pub fn download(cancel: &AtomicBool, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let dest = path();
    fs::create_dir_all(dest.parent().unwrap()).map_err(|e| e.to_string())?;
    let part = dest.with_extension("onnx.part");
    let result = (|| -> Result<String, String> {
        let resp = ascii_core::net::agent().get(URL).call().map_err(|e| e.to_string())?;
        let mut file = fs::File::create(&part).map_err(|e| e.to_string())?;
        let mut sha = Sha256::new();
        let mut done = 0u64;
        read_chunks(&mut resp.into_reader(), Some(cancel), |chunk| {
            done += chunk.len() as u64;
            if done > SIZE {
                return Err("the file is larger than expected".into());
            }
            sha.update(chunk);
            file.write_all(chunk).map_err(|e| e.to_string())?;
            progress(done, SIZE);
            Ok(())
        })?;
        file.sync_all().map_err(|e| e.to_string())?;
        if done != SIZE {
            return Err(format!("got {done} bytes, expected {SIZE}"));
        }
        let sha = hex(&sha.finalize());
        if sha != SHA256 {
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
    read_chunks(&mut f, None, |chunk| {
        sha.update(chunk);
        Ok(())
    })?;
    Ok(hex(&sha.finalize()))
}

/// Whether the file in place is the one that was downloaded. Slower than [is_ready] (it reads 170 MB), so it runs once,
/// before the model is loaded: a file that was swapped afterwards must not reach the ONNX parser.
pub fn verify() -> Result<(), String> {
    if sha256_file(&path())? == SHA256 {
        Ok(())
    } else {
        Err("the cutout model file does not match its checksum: delete it and download it again".into())
    }
}
