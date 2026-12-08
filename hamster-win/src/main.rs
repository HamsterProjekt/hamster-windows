// SPDX-License-Identifier: GPL-3.0-or-later
//! Hamster for Windows.
//!
//! WP0 build spike: opens an empty Kirigami window that uses one Rust
//! object. With `--smoke-test` the window closes itself after its first
//! frame, and the exit code says whether it worked: 0 yes, 1 the QML did
//! not load, 3 no frame within 15 seconds (see qml/Main.qml).

mod spike;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    let mut app = QGuiApplication::new();
    if let Some(mut app) = app.as_mut() {
        app.as_mut()
            .set_organization_name(&QString::from("HamsterProjekt"));
        app.as_mut()
            .set_organization_domain(&QString::from("hamsterprojekt.github.io"));
        app.as_mut().set_application_name(&QString::from("Hamster"));
    }

    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // Craft and other private Qt installs put Kirigami here.
        if let Ok(path) = std::env::var("HAMSTER_QML_IMPORT_PATH") {
            for dir in std::env::split_paths(&path) {
                engine
                    .as_mut()
                    .add_import_path(&QString::from(dir.to_string_lossy().as_ref()));
            }
        }
        // A window that fails to load leaves nothing that would ever quit:
        // stop at once with an error instead of waiting.
        engine
            .as_mut()
            .on_object_creation_failed(|_, url| {
                eprintln!("hamster: the main window did not load: {url}");
                std::process::exit(1);
            })
            .release();
        engine.as_mut().load(&QUrl::from(
            "qrc:/qt/qml/io/github/HamsterProjekt/Hamster/qml/Main.qml",
        ));
    }

    let code = app.as_mut().map(|app| app.exec()).unwrap_or(1);
    // Qt objects go before the process ends, the engine before the app.
    drop(engine);
    drop(app);
    std::process::exit(code);
}
