# Builds with cargo, which fetches the Rust crates from crates.io, so the build needs network access:
#   rpmbuild -bb asciiwall.spec        (or: mock --enable-network)
%global debug_package %{nil}
%global appid io.github.farprince.asciiwall

Name:           asciiwall
Version:        0.1.4
Release:        1%{?dist}
Summary:        Turn images into ASCII-art wallpapers

# The program is GPL-3.0-or-later. The Rust crates built into it are under MIT, Apache-2.0, BSD and similar licences,
# and the Material Icons font built into it is Apache-2.0.
License:        GPL-3.0-or-later AND Apache-2.0
URL:            https://github.com/FarPrince/asciiwall
Source0:        %{url}/archive/v%{version}/%{name}-%{version}.tar.gz

ExclusiveArch:  x86_64

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc-c++
BuildRequires:  qt6-qtbase-private-devel
BuildRequires:  qt6-qtdeclarative-devel
BuildRequires:  desktop-file-utils

Requires:       qt6-qtdeclarative%{?_isa}
Requires:       hicolor-icon-theme
# the AI cutout loads ONNX Runtime when first used; everything else works without it
Recommends:     onnxruntime%{?_isa}
Recommends:     dejavu-sans-mono-fonts

%description
AsciiWall converts an image into an ASCII-art wallpaper: a PNG at exactly the
size you ask for. It has several character sets and colour modes, a
shadows-to-black control, an AI cutout of the subject with a keep/remove
brush, glow and other effects, and style and size presets.

The package also contains ascii-cli, the same converter without a window.

%prep
%autosetup

%build
# not the build machine's CPU (.cargo/config.toml), so the package runs on any recent x86-64
export RUSTFLAGS="-C target-cpu=x86-64-v2"
cargo build --release --locked

%install
install -Dpm0755 target/release/asciiwall %{buildroot}%{_bindir}/asciiwall
install -Dpm0755 target/release/ascii-cli %{buildroot}%{_bindir}/ascii-cli
install -Dpm0644 crates/ascii-app/packaging/%{appid}.desktop -t %{buildroot}%{_datadir}/applications/
install -Dpm0644 crates/ascii-app/packaging/%{appid}.svg -t %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/%{appid}.desktop

%files
%license LICENSE crates/ascii-app/assets/MaterialIcons-LICENSE.txt
%doc README.md
%{_bindir}/asciiwall
%{_bindir}/ascii-cli
%{_datadir}/applications/%{appid}.desktop
%{_datadir}/icons/hicolor/scalable/apps/%{appid}.svg

%changelog
* Mon Dec 14 2026 FarPrince <128195764+FarPrince@users.noreply.github.com> - 0.1.4-1
- Downloads time out instead of hanging; the cutout model's checksum is verified before it is loaded
- Fonts are checked before they are installed, and Google Fonts downloads are pinned to one commit with checksums
- Much cheaper UI sync; reloading fonts rescans only the user's font folder

* Sun Dec 13 2026 FarPrince <128195764+FarPrince@users.noreply.github.com> - 0.1.3-1
- Build QML as bytecode only: the binary no longer requires libQt6Qml.so.6(Qt_X.Y_PRIVATE_API), so Qt minor upgrades are no longer blocked by this package

* Tue Nov 10 2026 FarPrince <128195764+FarPrince@users.noreply.github.com> - 0.1.2-1
- The icon font is built into the program; material-icons-fonts is no longer required

* Tue Nov 10 2026 FarPrince <128195764+FarPrince@users.noreply.github.com> - 0.1.1-1
- Output: a multiplier of the image's own size, and a "Characters across" field
- The save dialog suggests the name of the image that is open now

* Tue Nov 10 2026 FarPrince <128195764+FarPrince@users.noreply.github.com> - 0.1.0-1
- First release
