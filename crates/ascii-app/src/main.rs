mod app;
mod bridge;
mod desktop;
mod scheme;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Ask the desktop's portal for file dialogs. Plasma's own platform theme can only show its
    // dialogs in a widgets application, so without this Qt falls back to its plain built-in one.
    if std::env::var_os("QT_QPA_PLATFORMTHEME").is_none() {
        std::env::set_var("QT_QPA_PLATFORMTHEME", "xdgdesktopportal");
    }
    let mut app = QGuiApplication::new();
    if let Some(mut a) = app.as_mut() {
        a.as_mut().set_application_name(&QString::from("AsciiWall"));
        a.as_mut().set_organization_name(&QString::from("AsciiWall"));
    }
    // the Wayland app id: the desktop finds the window's name and icon in the desktop file of this name
    QGuiApplication::set_desktop_file_name(&QString::from("io.github.farprince.asciiwall"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        engine.as_mut().add_import_path(&QString::from("qrc:/qt/qml"));
        // APP_QML: another root file (the off-screen test driver). Debug builds only: a release must not run whatever
        // QML its environment names.
        let main = "qrc:/qt/qml/AsciiWall/qml/Main.qml".to_string();
        let url = if cfg!(debug_assertions) { std::env::var("APP_QML").unwrap_or(main) } else { main };
        engine.load(&QUrl::from(url.as_str()));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
