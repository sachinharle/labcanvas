//! The display choices a person makes (high contrast, text size), kept between runs with
//! `craft-settings`, and the desktop's own preferences, which apply while the person has made
//! no choice (house rule 21).
//!
//! Only Linux and the BSDs report contrast and text size today, through `craft-platform`'s
//! XDG Settings portal watcher; on Windows, macOS and Android [`System`] knows nothing and the
//! app starts with standard contrast and 100% text until the person changes them.

use craft_settings::{Location, Settings, SettingsStore};
use serde::{Deserialize, Serialize};

/// What is saved in LabCanvas's `config.toml`.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Prefs {
    pub display: Display,
    pub keyboard: Keyboard,
}

/// The person's display choices. `None` means no choice: follow the desktop.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Display {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high_contrast: Option<bool>,
    /// Text size as egui's zoom factor, 1.0 being 100%.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_size: Option<f32>,
}

/// The person's keyboard choices.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Keyboard {
    /// Whether a letter or [ and ] alone runs its shortcut (WCAG 2.1.4). Off, the same
    /// shortcuts need Alt (Option on a Mac), so speech input or a stray key press can't set
    /// them off.
    pub single_key: bool,
}

impl Default for Keyboard {
    fn default() -> Self {
        Self { single_key: true }
    }
}

impl Settings for Prefs {
    const APP_ID: &'static str = "labcanvas";
    const SCHEMA_VERSION: u32 = 1;
}

/// The text sizes the app accepts, from a saved file or the desktop: egui's own zoom limits.
const TEXT_SIZES: std::ops::RangeInclusive<f32> = 0.2..=5.0;

/// High contrast: the person's choice, else the desktop's, else off.
pub fn contrast(chosen: Option<bool>, system: Option<bool>) -> bool {
    chosen.or(system).unwrap_or(false)
}

/// Text size: the person's choice, else the desktop's, else 100%. A value that is not a
/// usable size (a hand-edited file, say) counts as no value.
pub fn text_size(chosen: Option<f32>, system: Option<f32>) -> f32 {
    let usable = |v: f32| v.is_finite() && TEXT_SIZES.contains(&v);
    chosen
        .filter(|v| usable(*v))
        .or(system.filter(|v| usable(*v)))
        .unwrap_or(1.0)
}

/// Open the saved choices. `Location::Memory` keeps them for this run only: the screenshot mode
/// and tests use it so they neither read nor change a person's settings.
pub fn open(location: Location) -> SettingsStore<Prefs> {
    let (store, report) = SettingsStore::open(location);
    log::debug!("display settings: {report:?}");
    store
}

/// The desktop's contrast and text-size preferences, as far as the platform reports them.
pub struct System {
    #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
    watcher: Option<craft_platform::appearance::Watcher>,
    /// Set by tests in place of a desktop.
    fixed: Option<(Option<bool>, Option<f32>)>,
}

impl System {
    /// Start watching the desktop. `wake` asks for a frame when a preference changes. Waits at
    /// most 250 ms for the first answer, so a high-contrast desktop does not flash standard.
    pub fn watch(wake: impl Fn() + Send + Sync + 'static) -> Self {
        #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
        {
            let watcher = craft_platform::appearance::Watcher::start(wake);
            if let Some(w) = &watcher {
                w.wait_first(std::time::Duration::from_millis(250));
            }
            Self {
                watcher,
                fixed: None,
            }
        }
        #[cfg(not(all(unix, not(any(target_os = "macos", target_os = "android")))))]
        {
            let _ = wake;
            Self::none()
        }
    }

    /// No desktop preferences: the screenshot mode and tests.
    pub fn none() -> Self {
        Self::fixed(None, None)
    }

    /// Fixed preferences, for tests.
    pub fn fixed(contrast: Option<bool>, text_size: Option<f32>) -> Self {
        Self {
            #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
            watcher: None,
            fixed: Some((contrast, text_size)),
        }
    }

    /// Whether the desktop asks for high contrast, if it says.
    pub fn contrast(&self) -> Option<bool> {
        if let Some((c, _)) = self.fixed {
            return c;
        }
        #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
        {
            use craft_platform::appearance::Contrast;
            self.watcher
                .as_ref()
                .and_then(|w| w.contrast())
                .map(|c| c == Contrast::High)
        }
        #[cfg(not(all(unix, not(any(target_os = "macos", target_os = "android")))))]
        None
    }

    /// The desktop's text scale (GNOME's Large Text sets 1.25), if it says.
    pub fn text_size(&self) -> Option<f32> {
        if let Some((_, t)) = self.fixed {
            return t;
        }
        #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
        {
            self.watcher.as_ref().and_then(|w| w.text_scale())
        }
        #[cfg(not(all(unix, not(any(target_os = "macos", target_os = "android")))))]
        None
    }

    /// Rises each time the desktop's preferences change.
    pub fn generation(&self) -> u64 {
        #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
        if let Some(w) = &self.watcher {
            return w.generation();
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The person's choice wins, the desktop's applies when there is none, and the default is
    // standard contrast at 100%.
    #[test]
    fn a_choice_beats_the_desktop_which_beats_the_default() {
        assert!(!contrast(None, None));
        assert!(contrast(None, Some(true)));
        assert!(!contrast(Some(false), Some(true)));
        assert!(contrast(Some(true), Some(false)));

        assert_eq!(text_size(None, None), 1.0);
        assert_eq!(text_size(None, Some(1.25)), 1.25);
        assert_eq!(text_size(Some(1.5), Some(1.25)), 1.5);
        // A broken saved value falls back to the desktop, then to 100%.
        assert_eq!(text_size(Some(f32::NAN), Some(1.25)), 1.25);
        assert_eq!(text_size(Some(40.0), None), 1.0);
    }

    // Choices survive a restart, and a file with no choices reads as none.
    #[test]
    fn choices_are_saved_and_read_back() {
        let dir = std::env::temp_dir().join(format!(
            "labcanvas-prefs-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        {
            let mut store = open(Location::Dir(dir.clone()));
            assert_eq!(store.get().display, Display::default());
            store.update(|p| {
                p.display.high_contrast = Some(true);
                p.display.text_size = Some(1.5);
            });
            store.flush().expect("settings saved");
        }
        let store = open(Location::Dir(dir.clone()));
        assert_eq!(store.get().display.high_contrast, Some(true));
        assert_eq!(store.get().display.text_size, Some(1.5));
        assert!(
            store.get().keyboard.single_key,
            "single-key shortcuts start on"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
