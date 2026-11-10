use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

const DIRS: [&str; 3] = ["qml", "qml/components", "qml/sections"];
const SINGLETONS: [&str; 3] = ["Theme.qml", "Icons.qml", "Cfg.qml"];

fn main() {
    let mut qml: Vec<QmlFile> = SINGLETONS
        .iter()
        .map(|f| QmlFile::from(format!("qml/{f}")).singleton(true))
        .collect();
    for dir in DIRS {
        println!("cargo::rerun-if-changed={dir}"); // a file added or removed
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        let mut files: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "qml"))
            .collect();
        files.sort();
        for f in files {
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            println!("cargo::rerun-if-changed={}", f.display());
            if dir == "qml" && SINGLETONS.contains(&name.as_str()) {
                continue;
            }
            qml.push(QmlFile::from(f));
        }
    }
    CxxQtBuilder::new_qml_module(QmlModule::new("AsciiWall").qml_files(qml))
        .files(["src/bridge.rs"])
        // the icon font travels inside the program, so nothing has to be installed system-wide for it
        .qrc_resources(["assets/MaterialIconsRound-Regular.otf"])
        .qt_module("Quick")
        .build();
    // PreviewItem derives from a Qt Quick class, so its generated code needs Qt6Quick after it on the link line
    println!("cargo::rustc-link-arg=-lQt6Quick");
}
