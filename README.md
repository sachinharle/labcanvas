# LabCanvas

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25517121.svg)](https://doi.org/10.5281/zenodo.25517121)

LabCanvas is a free, open desktop tool for drawing life-science figures: pick
scientific icons from a built-in library, arrange them on a page with arrows and
labels, and export a high-resolution PNG. It's built for researchers and students
who need clear figures without a paid subscription.

## What it does

- **Icon library** with 323 openly licensed science icons (cells, organs,
  molecules, lab equipment, and more), searchable and filterable by category.
- **Templates** and a **New canvas** dialog with slide, square, A4 and custom
  page sizes, plus background colours and an optional grid.
- **Shapes and connectors**: rectangles, ellipses, lines, arrows and text.
- **Editing**: move, resize and rotate objects, duplicate, undo and redo,
  layers, and snapping to guides.
- **Export** to PNG at 1×, 2× or 3× resolution, rendered offscreen at full
  quality.
- **Save and open** your figures as project files. Closing the window with unsaved
  changes asks first, and so does saving over another project's file.

## Download

Packages for macOS, Windows and Linux are on the
[Releases page](https://github.com/sachinharle/labcanvas/releases): a `.dmg` for Apple Silicon or
Intel Macs, an `.exe` installer or `.msi` for Windows, and a `.deb` or AppImage for Linux. They are
not signed yet, so each system warns the first time you open LabCanvas; the release notes say how
to open it anyway.

## Installation

LabCanvas is written in Rust. You need the Rust toolchain, which includes
`cargo` (the build tool).

1. Install Rust from <https://rustup.rs> and follow the prompts.
2. Get the code:
   ```sh
   git clone https://github.com/sachinharle/labcanvas.git
   cd labcanvas
   ```
3. Build and run:
   ```sh
   cargo run --release
   ```
   The first build downloads and compiles the dependencies, so it can take a
   few minutes. Later runs are fast.

LabCanvas uses the Inter typeface from
[storytold/craft-fonts](https://github.com/storytold/craft-fonts). It is an
optional build input: without it, the app uses egui's default font. To build
with Inter, check out craft-fonts and give its absolute path:

```sh
git clone https://github.com/storytold/craft-fonts ../craft-fonts
CRAFT_FONTS_DIR=$PWD/../craft-fonts cargo run --release
```

Add `CRAFT_FONTS_REQUIRED=1` to make the build fail if the fonts can't be found.

The interface is written in English and goes through the suite's translation
system. Translations come from
[storytold/craft-i18n](https://github.com/storytold/craft-i18n), another
optional build input: set `CRAFT_I18N_DIR` to the absolute path of a checkout,
and the app follows the system language where a translation exists.

To run the automated tests:

```sh
cargo test
```

### Requirements

- A recent stable Rust toolchain (install with rustup).
- A desktop that can open a window; the app is drawn with `eframe`.
- Tested on macOS only so far. Windows and Linux have not been checked.

## Android (preview)

An APK for 64-bit Android 8.0 and later (phones, tablets and x86_64 emulators) is built from
`android/`, which runs the same app code. Install it by opening the `.apk` on the device and
allowing installs from that source when Android asks. It isn't on Google Play.

- The screen is laid out for a desktop: tablets and landscape work best; phones are cramped.
- Saved figures and exports go to the app's folder,
  `Android/data/io.github.sachinharle.labcanvas/files` (`projects/` and `exports/`), which a
  computer sees over USB. There is no Share button yet.
- Builds without the project's own signing key won't install over an earlier version: uninstall
  first (this deletes saved figures, so copy them off the device).

To build it yourself you need the Android SDK and NDK (`ANDROID_HOME`, `ANDROID_NDK_ROOT`), the
`aarch64-linux-android` Rust target, `cargo install cargo-apk resvg --locked`, and a keystore in
`CARGO_APK_RELEASE_KEYSTORE` and `CARGO_APK_RELEASE_KEYSTORE_PASSWORD`; then
`bash packaging/android-icons.sh` and, in `android/`, `cargo apk build --release`.

## Usage

1. **Start a figure.** Click **+ New canvas** (or press ⌘N) and choose a page
   size and background, or open a template from the **Templates** tab.
2. **Add icons.** Use the **Icons** tab on the left: search or pick a category,
   then click an icon to place it on the page.
3. **Arrange and connect.** Drag to move, use the corner handles to resize and
   the round handle above an object to rotate. Choose the arrow tool to connect
   two items.
4. **Label it.** Use the text tool for captions and labels.
5. **Export.** Click **Export PNG** in the top bar and pick 1×, 2× or 3×.

### Keyboard shortcuts

| Keys | Action |
| --- | --- |
| ⌘N | New blank canvas |
| V · T · A · R · O · L · H | Select, text, arrow, rectangle, ellipse, line, pan |
| ⌘Z / ⌘⇧Z | Undo and redo |
| ⌘D | Duplicate the selection |
| Delete | Remove the selection |
| Arrow keys | Nudge by 1 px (hold Shift for 10 px) |
| Scroll | Zoom around the pointer |
| Shift + scroll | Pan sideways |
| Esc | Finish text, or deselect |

### Screenshot option (for testing)

```sh
cargo run -- --screenshot shot.png
```

Starts the app without taking focus, saves a PNG of the window after about 120
frames, and exits.

## Command line and automation

`labcanvas-cli` runs the same commands as the app's panels, without a window:

```sh
cargo run --bin labcanvas-cli -- templates
cargo run --bin labcanvas-cli -- run --commands edits.json --out figure.json
cargo run --bin labcanvas-cli -- export figure.json figure.png --scale 2
```

A command file is a JSON array, for example
`[{"command": "load_template", "index": 0}, {"command": "update_item", "id": 3, "set": {"opacity": 0.5}}]`.
`labcanvas-cli commands` lists every command.

For AI agents, `labcanvas-cli mcp` serves the commands over MCP on standard
input and output. It only starts with the folders it may read from and write
to, and refuses files outside them:

```sh
labcanvas-cli mcp --automation-read-root ~/figures --automation-write-root ~/figures
```

## Icon credits and licences

The icons come from three open libraries:

- **Bioicons** (CC0 1.0 — public domain dedication, no attribution required).
- **Reactome Icon Library** (CC BY 4.0). © CSHL, OICR and EBI.
- **DBCLS Togo Picture Gallery** (CC BY 4.0). © 2016 DBCLS TogoTV.

The font, Inter, comes from craft-fonts and is licensed under the SIL Open Font
License 1.1. Full details are in `ATTRIBUTION.md`, `assets/icons/CREDITS.md` and in the app under the **Image credits**
button in the Inspector panel.

## Citing LabCanvas

If you use LabCanvas in a paper or poster, please cite it. `CITATION.cff` holds
the citation details, and GitHub's **Cite this repository** button turns them
into APA or BibTeX.

Each release is archived on Zenodo with its own DOI. To cite LabCanvas in general,
use [10.5281/zenodo.25517121](https://doi.org/10.5281/zenodo.25517121), which always
points to the newest version. To cite the exact version you used, take that
version's DOI from the Zenodo page.

## Project layout

- `src/` — application code (canvas, panels, dialogs, export).
- `assets/icons/` — the bundled SVG icons and their credits.
- `build.rs` — embeds Inter from craft-fonts when `CRAFT_FONTS_DIR` is set, and
  translation catalogs from craft-i18n when `CRAFT_I18N_DIR` is set.

## Status and limitations

- Early version: the core features work, but the interface is still being refined.
- Icons are simplified schematics, not scientifically exact depictions.
- The LabCanvas code is released under the MIT License (see `LICENSE`). The
  icons and font keep their own licences listed above.
