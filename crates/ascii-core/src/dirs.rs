// Where the app keeps its files (the XDG folders, each with an "asciiwall" folder inside).
use std::path::PathBuf;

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
/// The folder of fonts the user added or downloaded.
pub fn fonts_dir() -> PathBuf {
    data_dir().join("fonts")
}
