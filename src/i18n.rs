//! Translations through craft-i18n, with the English text as the key (house rule 16).
//!
//! Wrap user-facing text in `tl!("English text")`. Fill values with
//! `craft_i18n::fmt(tl!("Saved {name}"), &[("name", &name)])`, never by building the English
//! sentence with `format!`, so a translation can move the value. Without catalogs (the default
//! build) every lookup returns the English text.

use std::sync::{LazyLock, OnceLock};

include!(concat!(env!("OUT_DIR"), "/craft_i18n.rs"));

pub static I18N: LazyLock<craft_i18n::I18n> = LazyLock::new(|| {
    let (i18n, problems) = craft_i18n::I18n::new(CRAFT_I18N, CRAFT_I18N_OFFERED);
    problems
        .iter()
        .for_each(|p| log::warn!("translation catalog: {p}"));
    i18n
});

/// The interface language: the system's, when the build offers it, else English.
pub fn lang() -> craft_i18n::Lang {
    static LANG: OnceLock<craft_i18n::Lang> = OnceLock::new();
    *LANG.get_or_init(|| I18N.system_lang())
}

/// The translation of an English interface string.
#[macro_export]
macro_rules! tl {
    ($s:expr) => {
        $crate::i18n::I18N.t($crate::i18n::lang(), $s)
    };
}
