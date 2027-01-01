//! LabCanvas for Android: the desktop app's own modules, compiled into a library that Android
//! starts as a NativeActivity through `android_main`.
//!
//! The app's files are included from `../src` unchanged, under the same module names and paths
//! as in `src/main.rs`, so `crate::App`, `crate::canvas` and the rest resolve as they do there.
//! Nothing here runs on other systems: the whole crate is empty unless the target is Android.
#![cfg(target_os = "android")]

#[macro_use]
extern crate labcanvas;

#[path = "../../src/app.rs"]
pub mod app;
#[path = "../../src/canvas.rs"]
mod canvas;
#[path = "../../src/dialogs.rs"]
mod dialogs;
#[path = "../../src/panels.rs"]
mod panels;
#[path = "../../src/prefs.rs"]
mod prefs;

// The shared library's modules, under the paths the app's own modules use.
pub use labcanvas::{commands, export, i18n, icon_data, library, model, theme};
// The app itself, under the paths it has in `src/main.rs`.
use app::*;

use winit::platform::android::activity::AndroidApp;

/// Android's entry point, called by the NativeActivity glue on its own thread.
#[no_mangle]
fn android_main(android: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("LabCanvas"),
    );
    std::panic::set_hook(Box::new(|info| log::error!("LabCanvas panicked: {info}")));

    use_app_folders(&android);

    let options = eframe::NativeOptions {
        android_app: Some(android),
        ..Default::default()
    };
    let result = eframe::run_native(
        "LabCanvas",
        options,
        // winit opens Android's on-screen keyboard while a text field has focus.
        Box::new(|cc| Ok(Box::new(App::new(cc, None)))),
    );
    if let Err(e) = result {
        log::error!("LabCanvas failed: {e}");
    }
}

/// The app saves figures to `projects/` and exports to `exports/` under the current folder, and
/// its settings to `LABCANVAS_CONFIG_DIR`. Point both at the app's own storage: the external
/// folder (Android/data/io.github.sachinharle.labcanvas/files, reachable over USB and from file
/// managers) when there is one, else the internal one.
fn use_app_folders(android: &AndroidApp) {
    let internal = android.internal_data_path();
    let home = android
        .external_data_path()
        .filter(|dir| std::fs::create_dir_all(dir).is_ok())
        .or_else(|| internal.clone());
    match home {
        Some(dir) => {
            if let Err(e) = std::env::set_current_dir(&dir) {
                log::error!("can't use {} for figures: {e}", dir.display());
            }
        }
        None => log::error!("Android gave no folder for figures"),
    }
    if let Some(dir) = internal {
        std::env::set_var("LABCANVAS_CONFIG_DIR", dir.join("config"));
    }
}
