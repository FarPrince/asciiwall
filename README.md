<h1 align="center">AsciiWall</h1>

<p align="center">
  <b>Turn any image into an ASCII-art wallpaper.</b><br>
  A PNG at exactly the size you ask for. Rust core, Qt Quick interface through CXX-Qt.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-GPLv3-blue" alt="GPL-3.0-or-later license">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Qt%20Quick-orange" alt="Rust and Qt Quick">
</p>

<p align="center">
  <img src="docs/images/presets.png" width="760" alt="A sunset image next to three ASCII renderings made with the Warm ramp, Symbols and Bold dither presets">
</p>

<p align="center">
  <img src="docs/images/app.png" width="760" alt="The asciiwall window: the Effects page on the left and a live preview of a classical painting rendered as coloured ASCII characters on the right, with preset tabs and the Export PNG button along the bottom">
</p>

## Features

- **Character sets:** Simple, Dense, Blocks, Braille, Binary, or your own.
- **Colour:** the image's own colours, boosted, one colour, or a two-colour gradient.
- **Cutout:** shadows to black, an AI cutout of the subject, and a keep/remove brush.
- **Effects:** glow, text shadow, chromatic aberration, scanlines, grain, background image.
- **Presets** for style and size, which you can add to and delete.
- **Output:** PNG compression of your choice (None by default) and plain-text export.
- **Command line:** `ascii-cli` does the same conversion with no window.

## Install (Fedora)

Download the `.rpm` from the [releases page](https://github.com/FarPrince/asciiwall/releases) and install it:

```bash
sudo dnf install ./asciiwall-0.1.2-1.fc45.x86_64.rpm
```

The spec file is `crates/ascii-app/packaging/asciiwall.spec`.

## Command line

```bash
ascii-cli render photo.jpg -o wall.png --size 3840x2160 --preset "Warm ramp"
```

`ascii-cli` with no arguments lists every option, and `ascii-cli keys` lists every setting.

## Example

[`examples/fallen-angel/result.png`](examples/fallen-angel/result.png) was made from Cabanel's *Fallen Angel* with:

```bash
ascii-cli render "Fallen_Angel_(Alexandre_Cabanel)_crop.jpg" -o result.png --preset "Bold dither" \
  --size 5760x3232 --cutout --strokes examples/fallen-angel/strokes.json --set cutoutThreshold=80
```

The preset comparison above was made from a generated sunset image with `--preset` plus a few `--set` tweaks (font size and brightness).

<details>
<summary><b>Build from source</b></summary>

Fedora packages:

```bash
sudo dnf install rust cargo qt6-qtbase-private-devel qt6-qtdeclarative-devel onnxruntime
```

Then:

```bash
cargo build --release
```

This gives `target/release/asciiwall` (the app) and `target/release/ascii-cli` (the converter without a window).

`.cargo/config.toml` builds for the CPU of the machine doing the build (`target-cpu=native`). For a binary that runs on other machines, delete that line or build with `RUSTFLAGS="-C target-cpu=x86-64-v2"`.

Install for your user:

```bash
install -Dm755 target/release/asciiwall ~/.local/bin/asciiwall
install -Dm644 crates/ascii-app/packaging/io.github.farprince.asciiwall.desktop -t ~/.local/share/applications/
install -Dm644 crates/ascii-app/packaging/io.github.farprince.asciiwall.svg -t ~/.local/share/icons/hicolor/scalable/apps/
```

</details>

<details>
<summary><b>The cutout model and fonts</b></summary>

**Cutout.** It uses ISNet (`isnet-general-use.onnx`, 179 MB), run locally with the system's ONNX Runtime. The app downloads it only when you press Download in the Cutout section, from rembg's model storage on GitHub into `~/.local/share/asciiwall/models/`, and checks its SHA-256 before using it. Everything else, including the brush, works without it.

**Fonts.** Any installed monospace font works. The font picker also lists 16 Google Fonts families, each fetched on request from the `google/fonts` repository into `~/.local/share/asciiwall/fonts/`.

</details>

<details>
<summary><b>Tests and where files are kept</b></summary>

```bash
cargo test -p ascii-core
```

`tests/driver.qml` drives the real window off-screen and saves screenshots; its header says how to run it. `tools/check-icons.py` checks the icon code points against the bundled Material Icons font (`crates/ascii-app/assets/`, Apache-2.0, built into the program).

| What | Where |
|---|---|
| Settings, presets, sizes | `~/.config/asciiwall/` |
| Model and downloaded fonts | `~/.local/share/asciiwall/` |
| Cached cutouts | `~/.cache/asciiwall/` |

</details>

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). The example uses a public-domain painting. Vendored KDAB code keeps its own SPDX headers.
