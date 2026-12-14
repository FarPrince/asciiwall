// Running ISNet. The only file that touches ONNX Runtime.
use crate::model;
use ascii_core::pixmap::resample;
use ascii_core::Pixmap;
use ort::environment::Environment;
use ort::session::builder::GraphOptimizationLevel;
use ort::session::Session;
use ort::value::Tensor;
use std::sync::{Mutex, OnceLock};

/// The network's input is fixed at 1024 x 1024 in the model file (the size it was trained on).
const SIDE: usize = 1024;

const LIBRARIES: [&str; 4] = [
    "/usr/lib64/libonnxruntime.so.1",
    "/usr/lib/x86_64-linux-gnu/libonnxruntime.so.1",
    "/usr/lib/libonnxruntime.so.1",
    "libonnxruntime.so.1",
];

static ENV: OnceLock<Result<Environment, String>> = OnceLock::new();
static SESSION: Mutex<Option<Session>> = Mutex::new(None);

fn environment() -> Result<&'static Environment, String> {
    ENV.get_or_init(|| {
        let lib = std::env::var("ORT_DYLIB_PATH").ok().or_else(|| {
            LIBRARIES.iter().find(|p| !p.starts_with('/') || std::path::Path::new(p).exists()).map(|p| p.to_string())
        });
        let lib = lib.ok_or("ONNX Runtime is not installed (sudo dnf install onnxruntime)")?;
        ort::init_from(&lib)
            .map_err(|e| format!("ONNX Runtime could not be loaded from {lib}: {e} (sudo dnf install onnxruntime)"))?
            .with_name("asciiwall")
            .build()
            .map_err(|e| format!("ONNX Runtime could not start: {e}"))
    })
    .as_ref()
    .map_err(|e| e.clone())
}

/// Whether ONNX Runtime can be loaded, and its build description.
pub fn runtime_info() -> Result<String, String> {
    environment().map(|_| ort::info().to_string())
}

/// One thread per physical core: the second thread of a core adds nothing to this kind of work.
fn threads() -> usize {
    let logical = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let smt = std::fs::read_to_string("/sys/devices/system/cpu/smt/active").map(|s| s.trim() == "1").unwrap_or(false);
    if smt { (logical / 2).max(1) } else { logical }
}

fn open() -> Result<Session, String> {
    if !model::is_ready() {
        return Err("the cutout model has not been downloaded".into());
    }
    model::verify()?;
    let env = environment()?;
    let e = |e: ort::Error| e.to_string();
    // Saving ONNX Runtime's optimised copy of the model was measured: 0.15 s saved per start for 177 MB of disk. Not kept.
    Session::builder(env)
        .map_err(e)?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|e| e.to_string())?
        .with_intra_threads(threads())
        .map_err(|e| e.to_string())?
        .commit_from_file(model::path())
        .map_err(e)
}

/// The subject matte of an image: one byte per pixel, 255 on the subject. The image is only shrunk to the network's
/// input size for this; the matte comes back at the image's own size.
pub fn matte(img: &Pixmap) -> Result<Vec<u8>, String> {
    let small = resample(&img.rgba, img.w, img.h, 4, (0.0, 0.0, img.w as f64, img.h as f64), SIDE as u32, SIDE as u32);
    // as rembg feeds ISNet: scaled by the brightest value, minus 0.5, channels first
    let peak = small.chunks_exact(4).flat_map(|p| &p[..3]).copied().max().unwrap_or(255).max(1) as f32;
    let mut input = vec![0f32; 3 * SIDE * SIDE];
    for (i, p) in small.chunks_exact(4).enumerate() {
        for c in 0..3 {
            input[c * SIDE * SIDE + i] = p[c] as f32 / peak - 0.5;
        }
    }
    let mut guard = SESSION.lock().unwrap();
    if guard.is_none() {
        *guard = Some(open()?);
    }
    let session = guard.as_mut().unwrap();
    let name = session.inputs().first().map(|i| i.name().to_string()).ok_or("the model has no input")?;
    let tensor = Tensor::from_array(([1usize, 3, SIDE, SIDE], input)).map_err(|e| e.to_string())?;
    let outputs = session.run(ort::inputs![name => tensor]).map_err(|e| e.to_string())?;
    let (_, data) = outputs[0].try_extract_tensor::<f32>().map_err(|e| e.to_string())?;
    if data.len() < SIDE * SIDE {
        return Err("the model's output has an unexpected size".into());
    }
    let data = &data[..SIDE * SIDE];
    let (lo, hi) = data.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let span = (hi - lo).max(1e-6);
    let small: Vec<u8> = data.iter().map(|&v| ((v - lo) / span * 255.0).round() as u8).collect();
    Ok(resample(&small, SIDE as u32, SIDE as u32, 1, (0.0, 0.0, SIDE as f64, SIDE as f64), img.w, img.h))
}

/// Frees the loaded model (about 700 MB while it is held).
pub fn unload() {
    *SESSION.lock().unwrap() = None;
}
