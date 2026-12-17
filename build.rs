//! Embeds the optional build inputs: Inter from craft-fonts, and translation catalogs from
//! craft-i18n.
//!
//! Translations: `CRAFT_I18N_DIR` names a storytold/craft-i18n checkout (absolute path). Unset,
//! the interface is English, its source language. `CRAFT_I18N_REQUIRED=1` makes a missing
//! checkout a build error. See craft-i18n-build's README.
//!
//! Set `CRAFT_FONTS_DIR` to an absolute path of a storytold/craft-fonts checkout to embed the
//! faces in `WANTED` from its `fonts/latin-manifest.txt`. Unset, the app builds with egui's
//! default fonts. `CRAFT_FONTS_REQUIRED=1` turns a missing or broken checkout into a build error,
//! so a release can't ship without Inter by accident. See craft-fonts' `docs/integration.md`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The faces LabCanvas uses, as (family, style) in the manifest.
const WANTED: &[(&str, &str)] = &[("Inter", "Regular")];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if let Err(e) = craft_i18n_build::Catalogs::new("labcanvas").write("craft_i18n.rs") {
        println!("cargo::error={e}");
    }
    println!("cargo::rerun-if-env-changed=CRAFT_FONTS_DIR");
    println!("cargo::rerun-if-env-changed=CRAFT_FONTS_REQUIRED");
    let required = std::env::var_os("CRAFT_FONTS_REQUIRED").is_some();
    let mut src = String::from("pub static CRAFT_FONTS: &[CraftFont] = &[\n");
    match std::env::var_os("CRAFT_FONTS_DIR").map(PathBuf::from) {
        Some(dir) => match craft_fonts(&dir) {
            Ok(entries) => src.push_str(&entries),
            Err(e) if required => println!("cargo::error=CRAFT_FONTS_DIR={}: {e}", dir.display()),
            Err(e) => println!(
                "cargo::warning=building without craft-fonts: CRAFT_FONTS_DIR={}: {e}",
                dir.display()
            ),
        },
        None if required => {
            println!("cargo::error=CRAFT_FONTS_REQUIRED is set but CRAFT_FONTS_DIR is missing");
        }
        None => {}
    }
    src.push_str("];\n");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("craft_fonts.rs");
    if let Err(e) = std::fs::write(&out, src) {
        println!("cargo::error=writing {}: {e}", out.display());
    }
}

/// One `CraftFont { .. }` initialiser per wanted face found in the Latin manifest.
fn craft_fonts(dir: &Path) -> Result<String, String> {
    let manifest = dir.join("fonts/latin-manifest.txt");
    println!("cargo::rerun-if-changed={}", manifest.display());
    let text =
        std::fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let mut out = String::new();
    let mut found = Vec::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split(" | ").map(str::trim).collect();
        let [family, style, file, ..] = f.as_slice() else {
            return Err(format!("malformed manifest line: {line}"));
        };
        if !WANTED.contains(&(*family, *style)) {
            continue;
        }
        let path = dir
            .join(file)
            .canonicalize()
            .map_err(|e| format!("{file}: {e}"))?;
        println!("cargo::rerun-if-changed={}", path.display());
        found.push((*family, *style));
        let _ = writeln!(
            out,
            "    CraftFont {{ family: {family:?}, style: {style:?}, bytes: include_bytes!({:?}) }},",
            path.display().to_string(),
        );
    }
    for &(family, style) in WANTED {
        if !found.contains(&(family, style)) {
            return Err(format!(
                "{family} {style} is not in fonts/latin-manifest.txt"
            ));
        }
    }
    Ok(out)
}
