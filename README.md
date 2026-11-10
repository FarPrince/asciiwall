# AsciiWall

Turns an image into an ASCII-art wallpaper: a PNG at exactly the size you ask for.
Written in Rust, with a Qt Quick interface through CXX-Qt (no C++ files).

- Character sets: Simple, Dense, Blocks, Braille, Binary, or your own.
- Colour: the image's own colours, boosted, one colour, or a two-colour gradient.
- Shadows to black, an AI cutout of the subject, and a keep/remove brush.
- Glow, text shadow, chromatic aberration, scanlines, grain, background image.
- Style and size presets you can add to and delete.
- PNG compression of your choice (None by default) and plain-text export.

## Install (Fedora)

Download the `.rpm` from the [releases page](https://github.com/FarPrince/asciiwall/releases) and install it:

```bash
sudo dnf install ./asciiwall-0.1.2-1.fc45.x86_64.rpm
```

The spec file is `crates/ascii-app/packaging/asciiwall.spec`.

## Build

Fedora packages:

```bash
sudo dnf install rust cargo qt6-qtbase-private-devel qt6-qtdeclarative-devel onnxruntime
```

Then:

```bash
cargo build --release
```

This gives `target/release/asciiwall` (the app) and `target/release/ascii-cli` (the same converter without a window).

`.cargo/config.toml` builds for the CPU of the machine doing the build (`target-cpu=native`).
For a binary that runs on other machines, delete that line or build with `RUSTFLAGS="-C target-cpu=x86-64-v2"`.

## Install for your user (optional)

```bash
install -Dm755 target/release/asciiwall ~/.local/bin/asciiwall
install -Dm644 crates/ascii-app/packaging/io.github.farprince.asciiwall.desktop -t ~/.local/share/applications/
install -Dm644 crates/ascii-app/packaging/io.github.farprince.asciiwall.svg -t ~/.local/share/icons/hicolor/scalable/apps/
```

## The cutout model

The cutout uses ISNet (`isnet-general-use.onnx`, 179 MB), run locally with the system's ONNX Runtime.
The app downloads it only when you press Download in the Cutout section, from rembg's model storage on GitHub,
into `~/.local/share/asciiwall/models/`, and checks its SHA-256 before using it.
Everything else, including the brush, works without it.

## Fonts

Any installed monospace font can be used. The font picker also lists 16 Google Fonts families;
each is fetched on request from the `google/fonts` repository into `~/.local/share/asciiwall/fonts/`.

## Command line

```bash
ascii-cli render photo.jpg -o wall.png --size 3840x2160 --preset "Warm ramp"
```

`ascii-cli` with no arguments lists every option; `ascii-cli keys` lists every setting.

## Example

`examples/fallen-angel/result.png` was made from Cabanel's *Fallen Angel* with:

```bash
ascii-cli render "Fallen_Angel_(Alexandre_Cabanel)_crop.jpg" -o result.png --preset "Bold dither" \
  --size 5760x3232 --cutout --strokes examples/fallen-angel/strokes.json --set cutoutThreshold=80
```

## Tests

```bash
cargo test -p ascii-core
```

`tests/driver.qml` drives the real window off-screen and saves screenshots; its header says how to run it.
`tools/check-icons.py` checks the icon code points against the bundled Material Icons font
(`crates/ascii-app/assets/`, Apache-2.0, built into the program).

## Where things are kept

| What | Where |
|---|---|
| Settings, presets, sizes | `~/.config/asciiwall/` |
| Model and downloaded fonts | `~/.local/share/asciiwall/` |
| Cached cutouts | `~/.cache/asciiwall/` |
