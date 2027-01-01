#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
extern crate labcanvas;

pub mod app;
mod canvas;
mod dialogs;
mod panels;
mod prefs;

// The shared library's modules, under the paths the app's own modules use.
pub use labcanvas::{commands, export, i18n, icon_data, library, model, theme};
// The app itself, under the paths it had when it lived in this file.
use app::*;

use std::path::PathBuf;

use eframe::egui;

fn main() -> eframe::Result {
    let mut shot: Option<ShotCfg> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            if let Some(p) = args.next() {
                shot = Some(ShotCfg {
                    path: PathBuf::from(p),
                });
            }
        } else if let Some(rest) = arg.strip_prefix("--screenshot=") {
            shot = Some(ShotCfg {
                path: PathBuf::from(rest),
            });
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("LabCanvas — open science illustrator")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1080.0, 700.0]);
    if shot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    // Only the macOS block below changes the options.
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_activate_ignoring_other_apps(false);
        }));
    }

    let started = shot.is_some();
    let result = eframe::run_native(
        "LabCanvas",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, shot)))),
    );
    if started {
        // A screenshot run is a one-shot tool: never linger after the window closes.
        std::process::exit(match &result {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("LabCanvas failed: {e}");
                1
            }
        });
    }
    result
}
