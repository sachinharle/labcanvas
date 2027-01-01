//! LabCanvas's document model, icon library, PNG export, theme and translations: the parts the
//! desktop app (`src/main.rs`, `src/app.rs`) and the command-line interface share.

#[macro_use]
pub mod i18n;
pub mod commands;
pub mod export;
pub mod icon_data;
pub mod library;
pub mod model;
pub mod theme;
