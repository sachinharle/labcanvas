#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
extern crate labcanvas;

mod canvas;
mod dialogs;
mod panels;
mod prefs;

// The shared library's modules, under the paths the app's own modules use.
use commands::{Command, ItemPatch};
pub use labcanvas::{commands, export, i18n, icon_data, library, model, theme};

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use eframe::egui;
use egui::{Color32, FontId, Frame, Margin, Pos2, Sense, Stroke, Vec2};

use export::ExportFont;
use library::IconStore;
use model::{Doc, Item, ItemKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Text,
    Arrow,
    Rect,
    Ellipse,
    Triangle,
    Line,
    Pan,
}

impl Tool {
    pub fn title(&self) -> &'static str {
        match self {
            Tool::Select => tl!("Select"),
            Tool::Text => tl!("Text"),
            Tool::Arrow => tl!("Arrow"),
            Tool::Rect => tl!("Rectangle"),
            Tool::Ellipse => tl!("Ellipse"),
            Tool::Triangle => tl!("Triangle"),
            Tool::Line => tl!("Line"),
            Tool::Pan => tl!("Pan"),
        }
    }

    /// The letter that picks the tool: alone, or with Alt when single-key shortcuts are off.
    pub fn key(&self) -> egui::Key {
        match self {
            Tool::Select => egui::Key::V,
            Tool::Text => egui::Key::T,
            Tool::Arrow => egui::Key::A,
            Tool::Rect => egui::Key::R,
            Tool::Ellipse => egui::Key::O,
            Tool::Triangle => egui::Key::G,
            Tool::Line => egui::Key::L,
            Tool::Pan => egui::Key::H,
        }
    }

    pub const ALL: [Tool; 8] = [
        Tool::Select,
        Tool::Text,
        Tool::Arrow,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Triangle,
        Tool::Line,
        Tool::Pan,
    ];

    pub fn hint(&self) -> &'static str {
        match self {
            Tool::Select => {
                tl!("Drag an item to move it · drag empty space to pan · scroll to zoom")
            }
            Tool::Text => tl!("Click on the figure to place a text label"),
            Tool::Arrow => tl!("Drag on the figure to draw an arrow"),
            Tool::Rect => tl!("Drag on the figure to draw a rectangle"),
            Tool::Ellipse => tl!("Drag on the figure to draw an ellipse"),
            Tool::Triangle => tl!("Drag on the figure to draw a triangle"),
            Tool::Line => tl!("Drag on the figure to draw a line"),
            Tool::Pan => tl!("Drag anywhere to move around the figure"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibTab {
    Icons,
    Templates,
    Layers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalKind {
    NewCanvas,
    Templates,
    Export,
    Save,
    Open,
    Credits,
    Help,
    /// The window was asked to close with unsaved changes.
    Unsaved,
    /// The name to save under belongs to another project file.
    Replace,
}

#[derive(Clone, Debug)]
pub struct NewCanvasDraft {
    /// 0–3 are the page presets; 4 is a custom size.
    pub preset: usize,
    pub width: f32,
    pub height: f32,
    pub bg: model::Rgb,
    pub title: String,
    pub grid: bool,
}

impl Default for NewCanvasDraft {
    fn default() -> Self {
        Self {
            preset: 0,
            width: 1280.0,
            height: 720.0,
            bg: [255, 255, 255],
            title: tl!("Untitled figure").into(),
            grid: false,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Drag {
    None,
    Pan {
        last: Pos2,
    },
    Move {
        id: u64,
        grab: (f32, f32),
        start: (f32, f32),
        pushed: bool,
    },
    Resize {
        id: u64,
        handle: usize,
        start: Item,
        pushed: bool,
    },
    Rotate {
        id: u64,
        center: (f32, f32),
        start_angle: f32,
        start_rot: f32,
        pushed: bool,
    },
    ArrowEnd {
        id: u64,
        end: usize,
        other: (f32, f32),
        pushed: bool,
    },
    Create {
        id: u64,
        start: (f32, f32),
        shape: CreateKind,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateKind {
    Rect,
    Ellipse,
    Triangle,
    Line,
    Arrow,
}

pub struct ShotCfg {
    pub path: PathBuf,
}

pub struct ShotState {
    pub path: PathBuf,
    pub done: Arc<AtomicBool>,
    pub failed: Arc<AtomicBool>,
    pub requested: bool,
    pub started: Instant,
    pub frames: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Guide {
    pub vertical: bool,
    pub pos: f32,
}

pub struct App {
    pub doc: Doc,
    pub sel: Option<u64>,
    pub tool: Tool,
    pub zoom: f32,
    pub pan: Vec2,
    pub need_fit: bool,
    pub drag: Drag,
    /// Earlier and undone states, each with the number of the figure it belongs to.
    pub undo: Vec<(Doc, u64)>,
    pub redo: Vec<(Doc, u64)>,
    /// The number of the figure on the canvas. A new canvas, a template or an opened project
    /// is another figure; undo can bring an earlier one back.
    pub figure: u64,
    /// The last number given to a figure.
    last_figure: u64,
    /// The project file each figure was opened from or last saved to. Saving a figure to its
    /// own file doesn't ask before replacing it.
    pub saved_as: BTreeMap<u64, String>,
    pub undo_key: Option<String>,
    pub undo_time: f64,
    pub icons: IconStore,
    pub export_font: Option<ExportFont>,
    pub font_error: Option<String>,
    pub search: String,
    pub category: Option<&'static str>,
    /// The library icon that Tab reaches: the grid is one Tab stop and the arrow keys move
    /// this cursor between icons.
    pub lib_cursor: usize,
    pub tab: LibTab,
    pub editing_text: Option<u64>,
    pub focus_text_field: bool,
    pub toast: Option<(String, f64)>,
    /// What the last keyboard move, resize or turn did to the item with this id, said in the
    /// status bar while that item stays selected.
    pub edit_note: Option<(u64, String)>,
    /// The input time of the current frame, for notices raised outside a widget.
    pub clock: f64,
    pub modal: Option<ModalKind>,
    /// Whether a dialog was showing last frame, and the widget that had focus when it opened,
    /// which gets focus back when it closes.
    pub modal_open: bool,
    pub modal_opener: Option<egui::Id>,
    pub modal_focus_pending: bool,
    pub modal_returning: bool,
    /// Close the window once the figure is saved: Save was chosen when asked before closing.
    pub closing: bool,
    pub new_canvas: NewCanvasDraft,
    pub export_scale: u32,
    pub export_name: String,
    pub save_name: String,
    /// The folder project files are kept in.
    pub project_dir: PathBuf,
    pub project_files: Vec<PathBuf>,
    pub guides: Vec<Guide>,
    pub shot: Option<ShotState>,
    /// Whether the figure has changes that are not saved to a project file.
    pub dirty: bool,
    pub show_toolbar_tip: bool,
    /// The text size last announced, as egui's zoom factor.
    pub text_zoom: f32,
    /// The canvas's area on screen last frame, for keyboard placement.
    pub canvas_rect: Option<egui::Rect>,
    /// The person's display choices, saved between runs.
    pub prefs: craft_settings::SettingsStore<prefs::Prefs>,
    /// The desktop's display preferences, which apply where the person has made no choice.
    pub system: prefs::System,
    /// `system`'s generation when its preferences were last applied.
    system_seen: u64,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<ShotCfg>) -> Self {
        theme::install(&cc.egui_ctx);
        let doc = model::starter();
        let mut icons = IconStore::new(theme::ui_font().to_vec());
        // Warm the icon cache off the critical path a little.
        for key in ["cell_animal", "membrane_receptor", "chromatin"] {
            let _ = icons.tree(key);
        }
        let export_font = match ExportFont::new(theme::ui_font()) {
            Ok(f) => Some(f),
            Err(e) => {
                eprintln!("export font unavailable: {e}");
                None
            }
        };
        // The screenshot mode and tests neither read nor change a person's settings or follow
        // the desktop, so their pictures and results don't depend on the machine.
        let (store, system) = if shot.is_some() || cfg!(test) {
            (
                prefs::open(craft_settings::Location::Memory),
                prefs::System::none(),
            )
        } else {
            let ctx = cc.egui_ctx.clone();
            (
                prefs::open(craft_settings::Location::Auto),
                prefs::System::watch(move || ctx.request_repaint()),
            )
        };
        let mut app = Self {
            doc,
            sel: None,
            tool: Tool::Select,
            zoom: 0.8,
            pan: Vec2::ZERO,
            need_fit: true,
            drag: Drag::None,
            undo: Vec::new(),
            redo: Vec::new(),
            figure: 0,
            last_figure: 0,
            saved_as: BTreeMap::new(),
            undo_key: None,
            undo_time: 0.0,
            icons,
            export_font,
            font_error: None,
            search: String::new(),
            category: None,
            lib_cursor: 0,
            tab: LibTab::Icons,
            editing_text: None,
            focus_text_field: false,
            toast: None,
            edit_note: None,
            clock: 0.0,
            modal: None,
            modal_open: false,
            modal_opener: None,
            modal_focus_pending: false,
            modal_returning: false,
            closing: false,
            new_canvas: NewCanvasDraft::default(),
            export_scale: 2,
            export_name: "figure".into(),
            save_name: "figure".into(),
            project_dir: dialogs::PROJECT_DIR.into(),
            project_files: Vec::new(),
            guides: Vec::new(),
            shot: shot.map(|s| ShotState {
                path: s.path,
                done: Arc::new(AtomicBool::new(false)),
                failed: Arc::new(AtomicBool::new(false)),
                requested: false,
                started: Instant::now(),
                frames: 0,
            }),
            dirty: false,
            show_toolbar_tip: true,
            text_zoom: 1.0,
            canvas_rect: None,
            system_seen: system.generation(),
            prefs: store,
            system,
        };
        app.apply_display(&cc.egui_ctx, true);
        #[cfg(target_os = "macos")]
        if app.shot.is_none() && !cfg!(test) {
            install_app_menu(&cc.egui_ctx);
        }
        app
    }

    /// Set contrast and text size from the person's saved choices, or the desktop's where they
    /// made none. At start-up it only ever switches high contrast on, as a fresh process starts
    /// with it off.
    fn apply_display(&mut self, ctx: &egui::Context, startup: bool) {
        let chosen = &self.prefs.get().display;
        let hc = prefs::contrast(chosen.high_contrast, self.system.contrast());
        if hc != theme::high_contrast() && (hc || !startup) {
            theme::set_high_contrast(ctx, hc);
        }
        let size = prefs::text_size(chosen.text_size, self.system.text_size());
        ctx.set_zoom_factor(size);
        // Not the person's change: neither announced nor saved as their choice.
        self.text_zoom = size;
    }

    /// Save the person's display choices. One that matches what the desktop asks for is saved
    /// as no choice, so the app goes on following the desktop.
    fn choose_display(&mut self, high_contrast: Option<bool>, text_size: Option<f32>) {
        let (system_hc, system_size) = (self.system.contrast(), self.system.text_size());
        self.prefs.update(|p| {
            if let Some(hc) = high_contrast {
                p.display.high_contrast = (hc != prefs::contrast(None, system_hc)).then_some(hc);
            }
            if let Some(size) = text_size {
                let follows = (size - prefs::text_size(None, system_size)).abs() < 0.001;
                p.display.text_size = (!follows).then_some(size);
            }
        });
    }

    pub fn now(&self, ctx: &egui::Context) -> f64 {
        ctx.input(|i| i.time)
    }

    pub fn notify(&mut self, msg: impl Into<String>, now: f64) {
        self.toast = Some((msg.into(), now));
    }

    /// Run a registered command on the figure. An error changes nothing and is shown as a
    /// notice. Returns the id of an item the command created.
    pub fn exec(&mut self, cmd: Command) -> Option<u64> {
        match commands::apply(&mut self.doc, &cmd) {
            Ok(applied) => {
                // A replaced figure starts clean, as an opened one does.
                self.dirty = !applied.replaced;
                if applied.replaced {
                    self.start_figure();
                    self.sel = None;
                    self.editing_text = None;
                    self.need_fit = true;
                }
                applied.created
            }
            Err(e) => {
                self.notify(e, self.clock);
                None
            }
        }
    }

    /// Change fields of one item through [`Command::UpdateItem`].
    pub fn update(&mut self, id: u64, set: ItemPatch) {
        self.exec(Command::UpdateItem { id, set });
    }

    pub fn push_undo(&mut self) {
        // Any edit makes the last keyboard edit's note out of date; a keyboard edit sets a new
        // one after this.
        self.edit_note = None;
        self.undo.push((self.doc.clone(), self.figure));
        if self.undo.len() > 80 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
    }

    pub fn change_prop(&mut self, key: &str, now: f64) {
        let stale = self.undo_key.as_deref() != Some(key) || now - self.undo_time > 1.2;
        if stale {
            self.push_undo();
            self.undo_key = Some(key.to_string());
        }
        self.undo_time = now;
    }

    pub fn undo(&mut self) {
        if let Some((prev, figure)) = self.undo.pop() {
            self.redo.push((self.doc.clone(), self.figure));
            self.doc = prev;
            self.figure = figure;
            self.sel = None;
            self.editing_text = None;
            self.dirty = true;
        }
    }

    pub fn redo(&mut self) {
        if let Some((next, figure)) = self.redo.pop() {
            self.undo.push((self.doc.clone(), self.figure));
            self.doc = next;
            self.figure = figure;
            self.sel = None;
            self.editing_text = None;
            self.dirty = true;
        }
    }

    pub fn selected_item(&self) -> Option<&Item> {
        self.sel.and_then(|id| self.doc.find(id))
    }

    pub fn delete_selected(&mut self) {
        if let Some(id) = self.sel {
            self.push_undo();
            self.exec(Command::RemoveItem { id });
            self.sel = None;
        }
    }

    pub fn duplicate_selected(&mut self) {
        if let Some(id) = self.sel {
            self.push_undo();
            if let Some(new_id) = self.exec(Command::DuplicateItem { id }) {
                self.sel = Some(new_id);
            }
        }
    }

    pub fn reorder_selected(&mut self, forward: bool) {
        let Some(id) = self.sel else { return };
        let Some(idx) = self.doc.items.iter().position(|i| i.id == id) else {
            return;
        };
        let target = if forward {
            (idx + 1).min(self.doc.items.len().saturating_sub(1))
        } else {
            idx.saturating_sub(1)
        };
        if target != idx {
            self.push_undo();
            self.exec(Command::RestackItem { id, index: target });
        }
    }

    /// The figure now on the canvas is another one, not yet tied to a project file.
    fn start_figure(&mut self) {
        self.last_figure += 1;
        self.figure = self.last_figure;
    }

    /// Tie the figure on the canvas to project file `name`, and any other figure off it.
    pub fn tie_to_file(&mut self, name: String) {
        self.saved_as.retain(|_, other| *other != name);
        self.saved_as.insert(self.figure, name);
    }

    pub fn load_doc(&mut self, doc: Doc) {
        self.doc = doc;
        self.start_figure();
        self.sel = None;
        self.editing_text = None;
        self.need_fit = true;
        self.dirty = false;
    }

    pub fn title_text(&self) -> String {
        self.doc.title.clone()
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // An open dialog owns the keyboard: Esc closes it and nothing behind it changes. A
        // text field owns its keys too, Cmd/Ctrl+Z and the letters included. Any other focused
        // control (a button, a toggle) keeps only the keys it uses itself: Enter and Space work
        // it, the arrows and Tab move focus and Esc lets focus go. The rest of the shortcuts
        // still work, so a keyboard user need not leave the control first.
        let focused = ctx.memory(|m| m.focused());
        let on_item = self
            .sel
            .is_some_and(|id| focused == Some(canvas::item_node_id(id)));
        if self.modal.is_some() || ctx.text_edit_focused() {
            return;
        }
        let control = focused.is_some() && !on_item;
        let (cmd, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        // A letter or [ and ] runs its shortcut alone, or with Alt when single-key shortcuts
        // are off (WCAG 2.1.4); never with Cmd/Ctrl, which belong to other shortcuts.
        let single_key = self.prefs.get().keyboard.single_key;
        let letter_ok = ctx.input(|i| !i.modifiers.command && i.modifiers.alt != single_key);
        if ctx.input(|i| i.key_pressed(egui::Key::Z)) {
            if cmd && shift {
                self.redo();
            } else if cmd {
                self.undo();
            }
        }
        if cmd && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.open_new_canvas();
        }
        if cmd && ctx.input(|i| i.key_pressed(egui::Key::D)) {
            self.duplicate_selected();
        }
        if !control
            && ctx
                .input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
            && self.editing_text.is_none()
        {
            self.delete_selected();
        }
        if !control && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.editing_text.is_some() {
                self.editing_text = None;
            } else {
                self.sel = None;
            }
        }
        // Arrow keys move the selection; with Alt they resize it and with Cmd/Ctrl they pan the
        // view. [ and ] turn it. Enter places what the drawing tool would draw. Together they
        // do by keyboard what the canvas does by dragging (house rule 21).
        let alt = ctx.input(|i| i.modifiers.alt);
        let step = if shift { 10.0 } else { 1.0 };
        let mut arrows = Vec2::ZERO;
        // On another control the arrows move focus; leave them to it.
        for (key, by) in [
            (egui::Key::ArrowLeft, Vec2::new(-1.0, 0.0)),
            (egui::Key::ArrowRight, Vec2::new(1.0, 0.0)),
            (egui::Key::ArrowUp, Vec2::new(0.0, -1.0)),
            (egui::Key::ArrowDown, Vec2::new(0.0, 1.0)),
        ] {
            if !control && ctx.input(|i| i.key_pressed(key)) {
                arrows += by;
            }
        }
        if arrows != Vec2::ZERO && cmd {
            // Move the view the way the arrow points.
            self.pan -= arrows * if shift { 200.0 } else { 40.0 };
        } else if arrows != Vec2::ZERO {
            if let Some(item) = self.sel.and_then(|id| self.doc.find(id)) {
                let id = item.id;
                let set = if let (true, ItemKind::Text { size, .. }) = (alt, &item.kind) {
                    // A text box fits its text, so its size is its font size, as when dragging
                    // a handle.
                    ItemPatch {
                        size: Some((size + (arrows.x - arrows.y) * step).max(MIN_KEY_SIZE)),
                        ..Default::default()
                    }
                } else if alt {
                    ItemPatch {
                        w: Some((item.w + arrows.x * step).max(MIN_KEY_SIZE)),
                        h: Some((item.h - arrows.y * step).max(MIN_KEY_SIZE)),
                        ..Default::default()
                    }
                } else {
                    ItemPatch {
                        cx: Some(item.cx + arrows.x * step),
                        cy: Some(item.cy + arrows.y * step),
                        ..Default::default()
                    }
                };
                self.push_undo();
                self.update(id, set);
                self.note_edit(id, if alt { Edit::Resize } else { Edit::Move });
            }
        }
        let mut turn = 0.0;
        if letter_ok && ctx.input(|i| i.key_pressed(egui::Key::OpenBracket)) {
            turn -= 15.0;
        }
        if letter_ok && ctx.input(|i| i.key_pressed(egui::Key::CloseBracket)) {
            turn += 15.0;
        }
        if turn != 0.0 {
            if let Some(item) = self.sel.and_then(|id| self.doc.find(id)) {
                let id = item.id;
                let rot = turn_angle(item.rot, turn);
                self.push_undo();
                self.update(
                    id,
                    ItemPatch {
                        rot: Some(rot),
                        ..Default::default()
                    },
                );
                self.note_edit(id, Edit::Turn);
            }
        }
        if !control
            && ctx.input(|i| i.key_pressed(egui::Key::Enter))
            && self.editing_text.is_none()
            && !matches!(self.tool, Tool::Select | Tool::Pan)
        {
            self.place_with_keyboard();
        }

        if letter_ok {
            for tool in Tool::ALL {
                if ctx.input(|i| i.key_pressed(tool.key())) {
                    self.tool = tool;
                }
            }
        }
    }

    /// The keys for a letter or [ ] shortcut as they work now: the key alone, or with Alt
    /// (Option on a Mac) when single-key shortcuts are off.
    pub fn letter_keys(&self, ctx: &egui::Context, key: egui::Key) -> String {
        let alt = if self.prefs.get().keyboard.single_key {
            egui::Modifiers::NONE
        } else {
            egui::Modifiers::ALT
        };
        ctx.format_shortcut(&egui::KeyboardShortcut::new(alt, key))
    }

    /// A tool's name with the keys that pick it, as its toolbar button says it.
    pub fn tool_name(&self, ctx: &egui::Context, tool: Tool) -> String {
        craft_i18n::fmt(
            tl!("{tool} ({keys})"),
            &[
                ("tool", tool.title()),
                ("keys", &self.letter_keys(ctx, tool.key())),
            ],
        )
    }

    /// Say in the status bar what a keyboard edit did, since the item's new place, size or
    /// angle is otherwise only seen (house rule 21).
    fn note_edit(&mut self, id: u64, edit: Edit) {
        let Some(item) = self.doc.find(id) else {
            return;
        };
        let n = |v: f32| format!("{v:.0}");
        let note = match (edit, &item.kind) {
            (Edit::Move, _) => craft_i18n::fmt(
                tl!("Moved to {x}, {y}"),
                &[("x", &n(item.cx)), ("y", &n(item.cy))],
            ),
            (Edit::Resize, ItemKind::Text { size, .. }) => {
                craft_i18n::fmt(tl!("Font size {n}"), &[("n", &n(*size))])
            }
            (Edit::Resize, _) => craft_i18n::fmt(
                tl!("Resized to {w} by {h} px"),
                &[("w", &n(item.w)), ("h", &n(item.h))],
            ),
            (Edit::Turn, _) => {
                craft_i18n::fmt(tl!("Turned to {angle}°"), &[("angle", &n(item.rot))])
            }
        };
        self.edit_note = Some((id, note));
    }

    /// High contrast and text size (house rule 21). Text size is egui's zoom, which also follows
    /// Cmd/Ctrl with + and -; `announce_text_size` reads any change out.
    fn display_menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.menu_button(egui::RichText::new(tl!("Display")).size(12.5), |ui| {
            let mut hc = theme::high_contrast();
            if ui.checkbox(&mut hc, tl!("High contrast")).changed() {
                theme::set_high_contrast(&ctx, hc);
                self.choose_display(Some(hc), None);
                let msg = if hc {
                    tl!("High contrast on")
                } else {
                    tl!("High contrast off")
                };
                self.notify(msg, self.clock);
            }
            let mut single = self.prefs.get().keyboard.single_key;
            if ui
                .checkbox(&mut single, tl!("Single-key shortcuts"))
                .on_hover_text(tl!(
                    "Letters and [ ] run shortcuts alone. Off, they need Alt (Option on a Mac)."
                ))
                .changed()
            {
                self.prefs.update(|p| p.keyboard.single_key = single);
                let msg = if single {
                    tl!("Single-key shortcuts on").to_owned()
                } else {
                    craft_i18n::fmt(
                        tl!("Single-key shortcuts off: {keys} picks the select tool, and so on"),
                        &[("keys", &self.letter_keys(&ctx, egui::Key::V))],
                    )
                };
                self.notify(msg, self.clock);
            }
            ui.separator();
            ui.label(craft_i18n::fmt(
                tl!("Text size {n}%"),
                &[("n", &format!("{:.0}", ctx.zoom_factor() * 100.0))],
            ));
            let shortcut = |s: &egui::KeyboardShortcut| ctx.format_shortcut(s);
            use egui::gui_zoom::kb_shortcuts as keys;
            if ui
                .add(egui::Button::new(tl!("Larger text")).shortcut_text(shortcut(&keys::ZOOM_IN)))
                .clicked()
            {
                egui::gui_zoom::zoom_in(&ctx);
            }
            if ui
                .add(
                    egui::Button::new(tl!("Smaller text")).shortcut_text(shortcut(&keys::ZOOM_OUT)),
                )
                .clicked()
            {
                egui::gui_zoom::zoom_out(&ctx);
            }
            if ui
                .add(
                    egui::Button::new(tl!("Reset text size"))
                        .shortcut_text(shortcut(&keys::ZOOM_RESET)),
                )
                .clicked()
            {
                // Back to the desktop's text size, or 100% where it says none.
                ctx.set_zoom_factor(prefs::text_size(None, self.system.text_size()));
            }
        });
    }

    /// Say the new text size when it changes, from the Display menu or the keyboard.
    fn announce_text_size(&mut self, ctx: &egui::Context) {
        let zoom = ctx.zoom_factor();
        if (zoom - self.text_zoom).abs() > 0.001 {
            self.text_zoom = zoom;
            self.choose_display(None, Some(zoom));
            let msg = craft_i18n::fmt(
                tl!("Text size {n}%"),
                &[("n", &format!("{:.0}", zoom * 100.0))],
            );
            self.notify(msg, self.clock);
        }
    }

    fn top_bar(&mut self, root: &mut egui::Ui) {
        egui::Panel::top("top_bar")
            .exact_size(60.0)
            .frame(
                Frame::new()
                    .fill(theme::panel())
                    .inner_margin(Margin::symmetric(16, 0))
                    .stroke(Stroke::new(1.0, theme::border())),
            )
            .show(root, |ui| {
                theme::panel_group(ui, Some(tl!("Top bar")));
                ui.horizontal_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(rect, 11.0, theme::accent());
                    // A small DNA-ish mark: two crossed strands with rungs.
                    let a = rect.center() + Vec2::new(-8.0, -9.0);
                    let b = rect.center() + Vec2::new(-8.0, 9.0);
                    let c = rect.center() + Vec2::new(8.0, -9.0);
                    let d = rect.center() + Vec2::new(8.0, 9.0);
                    let white = Stroke::new(1.6, Color32::WHITE);
                    p.line_segment([a, d], white);
                    p.line_segment([c, b], white);
                    for t in [-0.5f32, 0.0, 0.5] {
                        let y = rect.center().y + t * 12.0;
                        p.line_segment(
                            [
                                Pos2::new(rect.center().x - 5.0, y),
                                Pos2::new(rect.center().x + 5.0, y),
                            ],
                            Stroke::new(1.2, Color32::from_white_alpha(210)),
                        );
                    }

                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new("LabCanvas")
                                .size(17.0)
                                .strong()
                                .color(theme::text()),
                        );
                        ui.label(
                            egui::RichText::new(tl!("Open science illustrator"))
                                .size(10.0)
                                .color(theme::muted()),
                        );
                    });

                    ui.add_space(10.0);
                    let (sep, _) = ui.allocate_exact_size(Vec2::new(1.0, 26.0), Sense::hover());
                    ui.painter().rect_filled(sep, 0.0, theme::border());
                    ui.add_space(10.0);

                    ui.add(
                        egui::TextEdit::singleline(&mut self.doc.title)
                            .font(FontId::proportional(14.0))
                            .desired_width(250.0)
                            .frame(Frame::NONE)
                            .hint_text(tl!("Figure title")),
                    )
                    .accessible_name(tl!("Figure title"));
                    ui.add_space(2.0);
                    let new_canvas = egui::Button::new(
                        egui::RichText::new(tl!("+  New canvas"))
                            .size(12.0)
                            .color(theme::accent()),
                    )
                    .fill(theme::accent_soft())
                    .stroke(Stroke::NONE)
                    .corner_radius(8.0);
                    if ui
                        .add(new_canvas)
                        .on_hover_text(craft_i18n::fmt(
                            tl!("Start over on an empty page ({keys})"),
                            &[(
                                "keys",
                                &shortcut_text(ui.ctx(), egui::Modifiers::COMMAND, egui::Key::N),
                            )],
                        ))
                        .clicked()
                    {
                        self.open_new_canvas();
                    }
                    if theme::flat(
                        ui,
                        egui::Button::new(
                            egui::RichText::new(tl!("Templates"))
                                .size(12.0)
                                .color(theme::subtle()),
                        ),
                    )
                    .on_hover_text(tl!("Browse ready-made layouts"))
                    .clicked()
                    {
                        self.modal = Some(ModalKind::Templates);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let export = egui::Button::new(
                            egui::RichText::new(tl!("  Export PNG  "))
                                .size(13.0)
                                .color(Color32::WHITE),
                        )
                        .fill(theme::accent())
                        .stroke(Stroke::NONE)
                        .corner_radius(9.0);
                        if ui.add(export).clicked() {
                            self.open_export();
                        }
                        ui.add_space(2.0);
                        let can_redo = !self.redo.is_empty();
                        let can_undo = !self.undo.is_empty();
                        if theme::flat_enabled(
                            ui,
                            can_redo,
                            egui::Button::new(egui::RichText::new(tl!("Redo")).size(11.5)),
                        )
                        .on_hover_text(craft_i18n::fmt(
                            tl!("Redo ({keys})"),
                            &[(
                                "keys",
                                &shortcut_text(
                                    ui.ctx(),
                                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                                    egui::Key::Z,
                                ),
                            )],
                        ))
                        .clicked()
                        {
                            self.redo();
                        }
                        if theme::flat_enabled(
                            ui,
                            can_undo,
                            egui::Button::new(egui::RichText::new(tl!("Undo")).size(11.5)),
                        )
                        .on_hover_text(craft_i18n::fmt(
                            tl!("Undo ({keys})"),
                            &[(
                                "keys",
                                &shortcut_text(ui.ctx(), egui::Modifiers::COMMAND, egui::Key::Z),
                            )],
                        ))
                        .clicked()
                        {
                            self.undo();
                        }
                        ui.add_space(2.0);
                        if theme::flat(
                            ui,
                            egui::Button::new(egui::RichText::new(tl!("Save")).size(12.5)),
                        )
                        .on_hover_text(tl!("Save the figure as a project file"))
                        .clicked()
                        {
                            self.open_save(ui.ctx());
                        }
                        if theme::flat(
                            ui,
                            egui::Button::new(egui::RichText::new(tl!("Open")).size(12.5)),
                        )
                        .clicked()
                        {
                            self.open_projects();
                            self.modal = Some(ModalKind::Open);
                        }
                        self.display_menu(ui);
                        if theme::flat(ui, egui::Button::new(egui::RichText::new("?").size(14.0)))
                            // A screen reader would say "question mark".
                            .accessible_name(tl!("Quick start and shortcuts"))
                            .on_hover_text(tl!("Quick start and shortcuts"))
                            .clicked()
                        {
                            self.modal = Some(ModalKind::Help);
                        }
                    });
                });
            });
    }

    fn status_bar(&mut self, root: &mut egui::Ui) {
        egui::Panel::bottom("status_bar")
            .exact_size(30.0)
            .frame(
                Frame::new()
                    .fill(theme::soft())
                    .inner_margin(Margin::symmetric(14, 0))
                    .stroke(Stroke::new(1.0, theme::border_soft())),
            )
            .show(root, |ui| {
                theme::panel_group(ui, Some(tl!("Status bar")));
                ui.horizontal_centered(|ui| {
                    let hint = if let Some(item) = self.selected_item() {
                        let extra = match &item.kind {
                            ItemKind::Icon { icon } => self
                                .icons
                                .find(icon)
                                .map(|d| tl!(d.title).to_string())
                                .unwrap_or_else(|| icon.clone()),
                            ItemKind::Text { text, .. } => {
                                format!("\u{201c}{}\u{201d}", first_line(text))
                            }
                            _ => item.type_name().to_string(),
                        };
                        craft_i18n::fmt(
                            tl!("{kind} selected · {detail}"),
                            &[("kind", item.type_name()), ("detail", &extra)],
                        )
                    } else {
                        self.tool.hint().to_string()
                    };
                    ui.label(egui::RichText::new(hint).size(11.0).color(theme::subtle()));
                    // The last keyboard edit, read out without moving focus (house rule 21).
                    if self
                        .edit_note
                        .as_ref()
                        .is_some_and(|(id, _)| self.sel != Some(*id))
                    {
                        self.edit_note = None;
                    }
                    if let Some((_, note)) = &self.edit_note {
                        let label = ui.label(
                            egui::RichText::new(format!("· {note}"))
                                .size(11.0)
                                .color(theme::text()),
                        );
                        ui.ctx().accesskit_node_builder(label.id, |node| {
                            node.set_live(egui::accesskit::Live::Polite);
                        });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::flat(
                            ui,
                            egui::Button::new(egui::RichText::new(tl!("Fit")).size(11.0)),
                        )
                        .clicked()
                        {
                            self.need_fit = true;
                        }
                        if theme::flat(ui, egui::Button::new(egui::RichText::new("+").size(13.0)))
                            .accessible_name(tl!("Zoom in"))
                            .on_hover_text(tl!("Zoom in"))
                            .clicked()
                        {
                            self.zoom = (self.zoom * 1.2).min(4.0);
                        }
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", self.zoom * 100.0))
                                .size(11.0)
                                .color(theme::subtle()),
                        );
                        if theme::flat(ui, egui::Button::new(egui::RichText::new("−").size(13.0)))
                            .accessible_name(tl!("Zoom out"))
                            .on_hover_text(tl!("Zoom out"))
                            .clicked()
                        {
                            self.zoom = (self.zoom / 1.2).max(0.1);
                        }
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{} × {} px · {} objects",
                                self.doc.width as i32,
                                self.doc.height as i32,
                                self.doc.items.len()
                            ))
                            .size(11.0)
                            .color(theme::muted()),
                        );
                    });
                });
            });
    }

    fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some((msg, at)) = self.toast.clone() else {
            return;
        };
        let now = self.now(ctx);
        let age = now - at;
        if age > 4.2 {
            self.toast = None;
            return;
        }
        let alpha = if age > 3.4 {
            ((4.2 - age) / 0.8).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("toast"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(screen.center().x - 220.0, screen.bottom() - 92.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(
                        22,
                        32,
                        48,
                        (238.0 * alpha) as u8,
                    ))
                    .corner_radius(12.0)
                    .inner_margin(Margin::symmetric(18, 11))
                    .show(ui, |ui| {
                        ui.set_max_width(440.0);
                        let label = ui.label(
                            egui::RichText::new(msg)
                                .size(12.5)
                                .color(Color32::from_white_alpha((245.0 * alpha) as u8)),
                        );
                        // Announce the notice without moving focus (house rule 21).
                        ui.ctx().accesskit_node_builder(label.id, |node| {
                            node.set_live(egui::accesskit::Live::Polite);
                        });
                    });
            });
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    }

    fn shot_ui(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        shot.frames += 1;
        ctx.request_repaint();
        if shot.done.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if !shot.requested && shot.frames >= 120 {
            shot.requested = true;
            let path = shot.path.clone();
            let done = shot.done.clone();
            let failed = shot.failed.clone();
            ctx.request_screenshot(move |image| {
                match save_color_image(&image, &path) {
                    Ok(()) => {
                        println!("screenshot saved to {}", path.display());
                    }
                    Err(e) => {
                        eprintln!("screenshot failed: {e}");
                        failed.store(true, Ordering::SeqCst);
                    }
                }
                done.store(true, Ordering::SeqCst);
            });
        }
        if shot.started.elapsed().as_secs_f32() > 40.0 && !shot.requested {
            eprintln!("screenshot timed out before the window drew");
            std::process::exit(1);
        }
    }
}

/// A shortcut as this platform writes it: ⌘Z on a Mac whose font has the symbol, Cmd+Z on one
/// whose font doesn't, and Ctrl+Z on Windows and Linux.
pub fn shortcut_text(ctx: &egui::Context, modifiers: egui::Modifiers, key: egui::Key) -> String {
    ctx.format_shortcut(&egui::KeyboardShortcut::new(modifiers, key))
}

/// A modifier key alone, written as [`shortcut_text`] writes it: ⌘ or Cmd on a Mac, Ctrl
/// elsewhere.
pub fn modifier_text(ctx: &egui::Context, modifiers: egui::Modifiers) -> String {
    let with_key = shortcut_text(ctx, modifiers, egui::Key::A);
    with_key
        .strip_suffix('A')
        .unwrap_or(&with_key)
        .trim_end_matches('+')
        .to_owned()
}

/// A keyboard edit `App::note_edit` says out loud.
#[derive(Clone, Copy)]
enum Edit {
    Move,
    Resize,
    Turn,
}

/// The smallest width or height Alt with the arrow keys shrinks an item to.
const MIN_KEY_SIZE: f32 = 4.0;

/// An angle turned by `by` degrees, kept within -180 to 180 like the inspector's field.
fn turn_angle(rot: f32, by: f32) -> f32 {
    let r = (rot + by + 180.0).rem_euclid(360.0) - 180.0;
    if r == -180.0 {
        180.0
    } else {
        r
    }
}

fn first_line(s: &str) -> String {
    let line = s.lines().next().unwrap_or("").trim();
    if line.chars().count() > 32 {
        let cut: String = line.chars().take(31).collect();
        format!("{cut}…")
    } else {
        line.to_string()
    }
}

/// Replace winit's default app menu, whose Quit (⌘Q) ends the process without asking, with one
/// whose Quit asks the window to close, so `App::logic` can ask about unsaved changes.
#[cfg(target_os = "macos")]
fn install_app_menu(ctx: &egui::Context) {
    use craft_window::native_menu::{install_app_menu_with, system_title, AppMenu};
    let named = |text: &'static str| craft_i18n::fmt(text, &[("app", "LabCanvas")]);
    let mut menu = AppMenu::english("LabCanvas");
    menu.about = named(tl!("About {app}"));
    menu.hide = named(tl!("Hide {app}"));
    menu.quit = named(tl!("Quit {app}"));
    menu.services = system_title("Services");
    menu.hide_others = system_title("Hide Others");
    menu.show_all = system_title("Show All");
    let ctx = ctx.clone();
    let on_quit = move |id: &str, _| {
        if id == craft_quit::QUIT_MENU_ID {
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            ctx.request_repaint();
        }
    };
    if let Err(e) = install_app_menu_with(&menu, craft_quit::QUIT_MENU_ID, Arc::new(on_quit)) {
        eprintln!("app menu unavailable, so Quit won't ask about unsaved changes: {e}");
    }
}

impl eframe::App for App {
    /// Hold a close, from the window's button, the system or Quit, while the figure has unsaved
    /// changes, and ask about them. Here and not in `ui`, which doesn't run for a hidden window.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.shot.is_some() || !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.dirty {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.closing = false;
            self.switch_dialog(ctx, ModalKind::Unsaved);
        } else if craft_quit::quit() {
            // On macOS the process ends by itself; closing an eframe window there can crash.
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }

    fn on_exit(&mut self) {
        if let Err(e) = self.prefs.flush() {
            eprintln!("display settings not saved: {e}");
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.clock = self.now(&ctx);
        self.handle_shortcuts(&ctx);
        self.announce_text_size(&ctx);
        if self.system.generation() != self.system_seen {
            self.system_seen = self.system.generation();
            self.apply_display(&ctx, false);
        }
        // Save changed choices once they settle, waking for it if nothing else does.
        let now = Instant::now();
        if let Some(due) = self.prefs.tick(now).next_deadline {
            ctx.request_repaint_after(due.saturating_duration_since(now));
        }
        self.top_bar(ui);
        self.status_bar(ui);
        panels::library_panel(self, ui);
        panels::inspector_panel(self, ui);
        egui::CentralPanel::no_frame()
            .frame(Frame::new().fill(theme::canvas_bg()).inner_margin(0))
            .show(ui, |ui| {
                theme::panel_group(ui, None);
                self.canvas_ui(ui);
            });
        dialogs::show(self, &ctx);
        self.toast_ui(&ctx);
        self.shot_ui(&ctx);
    }
}

pub fn save_color_image(image: &egui::ColorImage, path: &std::path::Path) -> Result<(), String> {
    let w = image.width() as u32;
    let h = image.height() as u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for px in image.pixels() {
        data.push(px.r());
        data.push(px.g());
        data.push(px.b());
        data.push(px.a());
    }
    let size =
        resvg::tiny_skia::IntSize::from_wh(w, h).ok_or_else(|| "empty screenshot".to_string())?;
    let pm = resvg::tiny_skia::Pixmap::from_vec(data, size)
        .ok_or_else(|| "bad screenshot size".to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    pm.save_png(path)
        .map_err(|e| format!("could not write {}: {e}", path.display()))
}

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

#[cfg(test)]
mod display_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    /// High contrast is one switch for the whole process, so tests that flip it take turns.
    static HIGH_CONTRAST: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn high_contrast_turn() -> std::sync::MutexGuard<'static, ()> {
        HIGH_CONTRAST
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    // From the keyboard alone, a person can switch to high contrast and make the text larger,
    // and each change is said out loud.
    #[test]
    fn display_menu_and_keys_switch_contrast_and_text_size_and_say_so() {
        let _turn = high_contrast_turn();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1440.0, 900.0))
            .build_eframe(|cc| App::new(cc, None));
        harness.run();
        harness.get_by_label(tl!("Display")).focus();
        harness.run();
        harness.key_press(egui::Key::Enter);
        harness.run();
        harness.get_by_label(tl!("High contrast")).focus();
        harness.run();
        harness.key_press(egui::Key::Space);
        harness.run();
        let on = theme::high_contrast();
        theme::set_high_contrast(&harness.ctx, false);
        assert!(on, "the High contrast box did not switch the palette");
        assert!(harness.query_by_label(tl!("High contrast on")).is_some());

        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Plus);
        harness.run();
        let zoom = harness.ctx.zoom_factor();
        assert!(zoom > 1.0, "Cmd/Ctrl + did not make the text larger");
        let said = craft_i18n::fmt(
            tl!("Text size {n}%"),
            &[("n", &format!("{:.0}", zoom * 100.0))],
        );
        assert!(
            harness.query_all_by_label(&said).count() > 0,
            "the new text size was not announced"
        );
    }

    // The desktop's preferences apply until the person chooses otherwise; a choice is saved,
    // and one that matches the desktop again, or Reset text size, goes back to following it.
    #[test]
    fn display_choices_are_saved_and_the_desktop_fills_the_rest() {
        let _turn = high_contrast_turn();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1440.0, 900.0))
            .build_eframe(|cc| App::new(cc, None));
        harness.run();
        let ctx = harness.ctx.clone();
        let chosen = |h: &Harness<'_, App>| h.state().prefs.get().display.clone();

        // A high-contrast desktop with large text.
        harness.state_mut().system = prefs::System::fixed(Some(true), Some(1.25));
        harness.state_mut().apply_display(&ctx, false);
        harness.run();
        assert!(
            theme::high_contrast(),
            "the desktop's high contrast was not followed"
        );
        assert_eq!(
            ctx.zoom_factor(),
            1.25,
            "the desktop's text size was not followed"
        );
        assert_eq!(chosen(&harness), prefs::Display::default());

        // Unticking High contrast is a choice, and it is saved.
        harness.get_by_label(tl!("Display")).focus();
        harness.run();
        harness.key_press(egui::Key::Enter);
        harness.run();
        harness.get_by_label(tl!("High contrast")).focus();
        harness.run();
        harness.key_press(egui::Key::Space);
        harness.run();
        let off = !theme::high_contrast();
        let saved = chosen(&harness).high_contrast;
        // Ticking it again matches the desktop, so the app goes back to following it.
        harness.key_press(egui::Key::Space);
        harness.run();
        let back = chosen(&harness).high_contrast;
        theme::set_high_contrast(&ctx, false);
        assert!(off, "the High contrast box did not switch the palette off");
        assert_eq!(saved, Some(false), "unticking High contrast was not saved");
        assert_eq!(back, None, "matching the desktop again did not follow it");

        // Larger text is saved; Reset text size goes back to the desktop's size.
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Plus);
        harness.run();
        let zoom = ctx.zoom_factor();
        assert!(zoom > 1.25);
        assert_eq!(chosen(&harness).text_size, Some(zoom));
        // A menu button with shortcut text is named with the shortcut after its label.
        harness
            .query_by(|n| {
                n.label()
                    .is_some_and(|l| l.starts_with(tl!("Reset text size")))
            })
            .expect("the Display menu is still open")
            .click();
        harness.run();
        assert_eq!(ctx.zoom_factor(), 1.25);
        assert_eq!(chosen(&harness).text_size, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    fn harness() -> Harness<'static, App> {
        Harness::builder()
            .with_size(egui::vec2(1440.0, 900.0))
            .build_eframe(|cc| App::new(cc, None))
    }

    // A screen-reader or keyboard user reaches an item on the canvas as a node inside the
    // canvas, focusing it selects it, and the arrow keys then move the item, not the focus.
    #[test]
    fn canvas_items_are_nodes_that_focus_selects_and_arrows_move() {
        let mut harness = harness();
        harness.run();
        let (id, name, cx) = {
            let app = harness.state();
            let item = app
                .doc
                .items
                .iter()
                .find(|i| matches!(i.kind, ItemKind::Icon { .. }))
                .expect("the starter figure has an icon");
            let label = panels::item_label(app, item);
            let name = craft_i18n::fmt(
                tl!("{name}, {kind}"),
                &[("name", &label), ("kind", item.type_name())],
            );
            (item.id, name, item.cx)
        };
        let node = harness.get_by_role_and_label(egui::Role::Image, &name);
        let parent = node.parent().expect("the item node has a parent");
        assert_eq!(
            parent.accesskit_node().role(),
            egui::Role::Group,
            "the item is not inside the canvas"
        );
        node.focus();
        harness.run();
        assert_eq!(
            harness.state().sel,
            Some(id),
            "focusing the item did not select it"
        );
        let node = harness.get_by_role_and_label(egui::Role::Image, &name);
        assert!(node.accesskit_node().is_selected() == Some(true));

        harness.key_press(egui::Key::ArrowRight);
        harness.run();
        let moved = harness.state().doc.find(id).map(|i| i.cx).unwrap();
        assert!(moved > cx, "ArrowRight did not move the focused item");
        let node = harness.get_by_role_and_label(egui::Role::Image, &name);
        assert!(node.is_focused(), "ArrowRight moved focus off the item");
    }

    // VoiceOver's cursor steps into a group, but skips the contents of a pane (egui's role for a
    // panel), of an image or canvas, and of a group with no bounds, so nothing a person uses may
    // sit inside one.
    #[test]
    fn no_control_or_item_sits_where_voiceover_cannot_step_in() {
        let mut harness = harness();
        harness.run();
        let mut stuck = Vec::new();
        let mut stack = vec![(harness.root().accesskit_node(), false)];
        while let Some((node, inside)) = stack.pop() {
            if inside {
                stuck.push(node.label().unwrap_or_default());
            }
            let closed = matches!(
                node.role(),
                egui::Role::Pane | egui::Role::Unknown | egui::Role::Image | egui::Role::Canvas
            ) || (node.role() == egui::Role::Group
                && node.raw_bounds().is_none_or(|b| b.area() <= 0.0));
            stack.extend(node.children().map(|child| (child, inside || closed)));
        }
        assert!(stuck.is_empty(), "VoiceOver cannot reach {stuck:?}");
        for name in [tl!("Library"), tl!("Inspector")] {
            harness.get_by_role_and_label(egui::Role::Group, name);
        }
    }

    /// Ask the window to close, and return whether the app held it open.
    fn close_is_held(harness: &mut Harness<'_, App>) -> bool {
        let close = |h: &mut Harness<'_, App>, on: bool| {
            let events = &mut h
                .input_mut()
                .viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .events;
            events.clear();
            if on {
                events.push(egui::ViewportEvent::Close);
            }
        };
        close(harness, true);
        harness.step();
        let held = harness.state().modal == Some(ModalKind::Unsaved)
            && sent(harness, &egui::ViewportCommand::CancelClose);
        close(harness, false);
        harness.run();
        held
    }

    fn sent(harness: &Harness<'_, App>, command: &egui::ViewportCommand) -> bool {
        harness
            .output()
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .is_some_and(|v| v.commands.contains(command))
    }

    // Closing the window must not lose work: it asks first, Cancel keeps the figure as it was,
    // and only Don't save lets it go. The question works from the keyboard.
    #[test]
    fn closing_with_unsaved_changes_asks_first() {
        let mut harness = harness();
        harness.run();
        let id = harness.state().doc.items[0].id;
        harness.state_mut().sel = Some(id);
        harness.key_press(egui::Key::ArrowRight);
        harness.run();
        let edited = harness.state().doc.to_json();

        assert!(close_is_held(&mut harness), "it closed without asking");
        assert!(
            harness.get_by_label(tl!("Save…")).is_focused(),
            "the question did not take the focus"
        );
        harness.get_by_label(tl!("Cancel")).click();
        harness.run();
        assert_eq!(harness.state().modal, None);
        assert_eq!(harness.state().doc.to_json(), edited);

        assert!(close_is_held(&mut harness), "it did not ask again");
        harness.get_by_label(tl!("Save…")).click();
        harness.run();
        assert_eq!(harness.state().modal, Some(ModalKind::Save));
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(
            !harness.state().closing,
            "a save made later would close the window"
        );

        assert!(close_is_held(&mut harness), "leaving Save lost the changes");
        harness.get_by_label(tl!("Don't save")).click();
        harness.step();
        harness.step();
        assert!(!harness.state().dirty && harness.state().modal.is_none());
        assert!(
            !close_is_held(&mut harness),
            "Don't save did not let it close"
        );
    }

    // A save must not wipe out another figure's file: it asks first, and only Replace writes. A
    // figure's own file is saved again without a question, also after undo brings back a figure
    // whose file has since gone to another one.
    #[test]
    fn saving_asks_before_replacing_another_figures_file() {
        let dir = std::env::temp_dir().join(format!("labcanvas-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut harness = harness();
        harness.state_mut().project_dir = dir.clone();
        harness.state_mut().doc.title = "Cell Signalling".into();
        harness.run();
        let click = |h: &mut Harness<'_, App>, name: &str| {
            h.get_by_role_and_label(egui::Role::Button, name).click();
            h.run();
        };
        let save = |h: &mut Harness<'_, App>| {
            click(h, tl!("Save"));
            click(h, tl!("Save project"));
        };
        let file = dir.join("cell-signalling.json");
        let saved = || std::fs::read_to_string(&file).expect("the title names the file");

        save(&mut harness);
        let first = saved();
        assert_eq!(first, harness.state().doc.to_json());
        harness.state_mut().doc.items.pop();
        save(&mut harness);
        assert_eq!(harness.state().modal, None, "it asked about its own file");
        let first_edited = saved();
        assert_ne!(first_edited, first);

        // Another figure with the same title.
        harness.state_mut().push_undo();
        harness.state_mut().exec(Command::NewCanvas {
            width: 640.0,
            height: 480.0,
            background: [255, 255, 255],
            grid: false,
            title: Some("Cell signalling".into()),
        });
        harness.state_mut().dirty = true;
        assert!(close_is_held(&mut harness));
        click(&mut harness, tl!("Save…"));
        click(&mut harness, tl!("Save project"));
        assert_eq!(harness.state().modal, Some(ModalKind::Replace));
        assert_eq!(saved(), first_edited, "it replaced the file unasked");
        assert!(harness
            .get_by_label(tl!("Choose another name"))
            .is_focused());
        click(&mut harness, tl!("Choose another name"));
        assert_eq!(harness.state().modal, Some(ModalKind::Save));
        assert!(harness.state().closing, "the question called the close off");
        click(&mut harness, tl!("Save project"));
        click(&mut harness, tl!("Replace"));
        assert_eq!(harness.state().modal, None);
        let second = saved();
        assert_eq!(second, harness.state().doc.to_json());

        // Undo brings the first figure back, but the file is the second one's now.
        harness.state_mut().undo();
        harness.run();
        save(&mut harness);
        assert_eq!(harness.state().modal, Some(ModalKind::Replace));
        assert_eq!(saved(), second);
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(harness.state().dirty, "the figure still isn't saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // Looking around changes nothing, so it must not bring up the question.
    #[test]
    fn closing_after_only_looking_does_not_ask() {
        let mut harness = harness();
        harness.run();
        let canvas = harness.state().canvas_rect.expect("the canvas is drawn");
        harness.state_mut().tool = Tool::Pan;
        harness.drag_at(canvas.center());
        harness.run();
        harness.hover_at(canvas.center() + egui::vec2(60.0, 40.0));
        harness.run();
        harness.drop_at(canvas.center() + egui::vec2(60.0, 40.0));
        harness.run();
        assert!(
            harness.state().pan != Vec2::ZERO,
            "the drag did not move the view"
        );
        assert!(!close_is_held(&mut harness));
    }

    // The library's list fills the height that is left, but the footer under it has to stay in
    // the panel: a panel with too much in it draws its edge on down over the status bar.
    #[test]
    fn the_library_footer_stays_inside_the_panel() {
        let mut harness = harness();
        for zoom in [1.0, 1.3] {
            harness.ctx.set_zoom_factor(zoom);
            for tab in [LibTab::Icons, LibTab::Templates, LibTab::Layers] {
                harness.state_mut().tab = tab;
                harness.run();
                let bottom = |role, name| {
                    let node = harness.get_by_role_and_label(role, name).accesskit_node();
                    node.raw_bounds().expect("it has bounds").y1
                };
                let panel = bottom(egui::Role::Group, tl!("Library"));
                let footer = bottom(egui::Role::Button, tl!("Credits"));
                assert!(
                    footer <= panel,
                    "the footer ends at {footer}, below the panel's {panel}, at {zoom}"
                );
            }
        }
    }

    // A focused button keeps Enter, Space, the arrows, Esc and Delete for itself, but the
    // other shortcuts still work from it; a text field keeps every key.
    #[test]
    fn shortcuts_work_while_a_button_has_focus_but_not_in_a_text_field() {
        let mut harness = harness();
        harness.run();
        let (id, cx) = {
            let app = harness.state();
            let item = app.doc.items.first().expect("the starter figure has items");
            (item.id, item.cx)
        };
        harness.state_mut().sel = Some(id);
        harness.key_press(egui::Key::ArrowRight);
        harness.run();
        let cx_of = |h: &Harness<'_, App>| h.state().doc.find(id).map(|i| i.cx);
        assert_eq!(
            cx_of(&harness),
            Some(cx + 1.0),
            "ArrowRight on the canvas did not move the item"
        );

        harness.get_by_label(tl!("Display")).focus();
        harness.run();
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        harness.run();
        assert_eq!(
            cx_of(&harness),
            Some(cx),
            "Cmd/Ctrl+Z did nothing while a button had focus"
        );
        harness.key_press(egui::Key::R);
        harness.run();
        assert_eq!(
            harness.state().tool,
            Tool::Rect,
            "R did not pick the tool from a button"
        );
        harness.key_press(egui::Key::ArrowRight);
        harness.key_press(egui::Key::Delete);
        harness.run();
        assert_eq!(
            cx_of(&harness),
            Some(cx),
            "an arrow on a button moved the item"
        );

        harness.get_by_label(tl!("Search the icon library")).focus();
        harness.run();
        harness.key_press(egui::Key::V);
        harness.run();
        assert_eq!(
            harness.state().tool,
            Tool::Rect,
            "a letter typed in a text field picked a tool"
        );
    }

    // A screen reader says which number a box holds, not just "640 px", whatever is selected.
    #[test]
    fn every_number_box_in_the_inspector_has_its_own_name() {
        let mut harness = harness();
        harness.run();
        let mut picks: Vec<Option<u64>> = vec![None];
        let mut kinds = Vec::new();
        for item in &harness.state().doc.items {
            if !kinds.contains(&item.type_name()) {
                kinds.push(item.type_name());
                picks.push(Some(item.id));
            }
        }
        for pick in picks {
            harness.state_mut().sel = pick;
            harness.run();
            let names: Vec<String> = harness
                .query_all_by_role(egui::Role::SpinButton)
                .map(|n| n.accesskit_node().label().unwrap_or_default())
                .collect();
            assert!(!names.is_empty(), "no number boxes with {pick:?} selected");
            for (i, name) in names.iter().enumerate() {
                let unit = matches!(name.trim(), "" | "px" | "pt" | "°" | "W" | "H");
                assert!(!unit, "a number box is named {name:?}");
                assert!(!names[..i].contains(name), "two boxes are named {name:?}");
            }
        }
    }

    // The library grid is one Tab stop: Tab reaches one icon and the next Tab leaves the
    // grid, the arrow keys move focus between icons, and every icon stays a named button a
    // screen reader can reach.
    #[test]
    fn library_grid_is_one_tab_stop_that_arrows_move_through() {
        use egui::accesskit::Role;

        let mut harness = harness();
        harness.run();
        let defs: Vec<&str> = harness
            .state()
            .icons
            .defs()
            .iter()
            .map(|d| d.title)
            .collect();
        let (first, second, fourth) = (tl!(defs[0]), tl!(defs[1]), tl!(defs[3]));
        let tiles = harness
            .query_all_by(|n| {
                n.role() == Role::Button
                    && defs.iter().any(|d| n.label().as_deref() == Some(tl!(*d)))
            })
            .count();
        assert_eq!(
            tiles,
            defs.len(),
            "not every library icon is a named button"
        );

        let focused = |h: &Harness<'_, App>| {
            h.query_by(|n| n.is_focused())
                .and_then(|n| n.accesskit_node().label())
        };
        harness.get_by_label(tl!("Search the icon library")).focus();
        harness.run();
        // Tab moves through the category chips to the grid; count how far.
        let mut presses = 0;
        while focused(&harness).as_deref() != Some(first) {
            harness.key_press(egui::Key::Tab);
            harness.run();
            presses += 1;
            assert!(presses < 40, "Tab never reached the first library icon");
        }
        harness.key_press(egui::Key::ArrowRight);
        harness.run();
        harness.run();
        assert_eq!(
            focused(&harness).as_deref(),
            Some(second),
            "ArrowRight did not move to the next icon"
        );
        harness.key_press(egui::Key::ArrowDown);
        harness.run();
        harness.run();
        assert_eq!(
            focused(&harness).as_deref(),
            Some(tl!(defs[4])),
            "ArrowDown did not move one row down"
        );
        harness.key_press(egui::Key::ArrowLeft);
        harness.run();
        harness.run();
        assert_eq!(focused(&harness).as_deref(), Some(fourth));
        harness.key_press(egui::Key::Tab);
        harness.run();
        let after = focused(&harness);
        assert!(
            !defs.iter().any(|d| after.as_deref() == Some(tl!(*d))),
            "Tab moved to another library icon, {after:?}, instead of leaving the grid"
        );
    }

    // The starter figure has several rectangles and arrows; by ear, each needs its own name.
    #[test]
    fn no_two_canvas_items_have_the_same_name() {
        let mut harness = harness();
        harness.run();
        let node = harness
            .get_all_by_role(egui::Role::Image)
            .next()
            .expect("the starter figure has an icon");
        let canvas = node.parent().expect("the item node has a parent");
        let names: Vec<String> = canvas
            .accesskit_node()
            .children()
            .map(|n| n.label().unwrap_or_default())
            .collect();
        assert_eq!(names.len(), harness.state().doc.items.len());
        for (i, name) in names.iter().enumerate() {
            assert!(!names[..i].contains(name), "two items are named {name:?}");
        }
    }

    // A button that shows only a glyph is named for what it does, not by the glyph, which a
    // screen reader would read as "question mark", "plus" or "minus".
    #[test]
    fn glyph_buttons_are_named_for_what_they_do() {
        use egui::accesskit::Role;

        let mut harness = harness();
        harness.run();
        for glyph in ["?", "+", "−"] {
            assert!(
                harness
                    .query_all_by(
                        |n| n.role() == Role::Button && n.label().as_deref() == Some(glyph)
                    )
                    .next()
                    .is_none(),
                "a button is named {glyph:?}"
            );
        }
        let zoom = harness.state().zoom;
        harness
            .get_by_role_and_label(Role::Button, tl!("Zoom in"))
            .click();
        harness.run();
        assert!(harness.state().zoom > zoom, "Zoom in did not zoom in");
        harness
            .get_by_role_and_label(Role::Button, tl!("Zoom out"))
            .click();
        harness.run();
        assert!(
            (harness.state().zoom - zoom).abs() < 1e-4,
            "Zoom out did not zoom back out"
        );
        harness
            .get_by_role_and_label(Role::Button, tl!("Quick start and shortcuts"))
            .click();
        harness.run();
        assert!(
            matches!(harness.state().modal, Some(ModalKind::Help)),
            "the Quick start button did not open the dialog"
        );
    }

    // Single-key shortcuts can be turned off (WCAG 2.1.4). Off, a letter or ] alone does
    // nothing and the same shortcut works with Alt, which the toolbar names and the choice is
    // saved. Cmd/Ctrl with a tool's letter never picks the tool.
    #[test]
    fn single_key_shortcuts_can_be_turned_off_and_then_need_alt() {
        use egui::accesskit::Role;

        let mut harness = harness();
        harness.run();
        let named = |h: &Harness<'_, App>, name: &str| {
            h.query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some(name))
                .count()
                == 1
        };
        harness.key_press(egui::Key::R);
        harness.run();
        assert_eq!(
            harness.state().tool,
            Tool::Rect,
            "R alone picks the rectangle"
        );
        assert!(named(&harness, "Rectangle (R)"));
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        harness.run();
        assert_eq!(
            harness.state().tool,
            Tool::Rect,
            "Cmd/Ctrl+A picked the arrow tool"
        );

        harness.get_by_label(tl!("Display")).focus();
        harness.run();
        harness.key_press(egui::Key::Enter);
        harness.run();
        harness.get_by_label(tl!("Single-key shortcuts")).focus();
        harness.run();
        harness.key_press(egui::Key::Space);
        harness.run();
        assert!(!harness.state().prefs.get().keyboard.single_key);
        harness.key_press(egui::Key::Escape);
        harness.run();

        let id = harness.state().doc.items.first().map(|i| i.id).unwrap();
        harness.state_mut().sel = Some(id);
        harness.run();
        let rot = |h: &Harness<'_, App>| h.state().doc.find(id).unwrap().rot;
        let before = rot(&harness);
        harness.key_press(egui::Key::V);
        harness.key_press(egui::Key::CloseBracket);
        harness.run();
        assert_eq!(
            harness.state().tool,
            Tool::Rect,
            "V alone still picked a tool"
        );
        assert_eq!(rot(&harness), before, "] alone still turned the item");

        harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::V);
        harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::CloseBracket);
        harness.run();
        assert_eq!(
            harness.state().tool,
            Tool::Select,
            "Alt+V did not pick select"
        );
        assert_ne!(rot(&harness), before, "Alt+] did not turn the item");
        assert!(
            named(&harness, "Select (Alt+V)"),
            "the toolbar does not name the Alt shortcut"
        );

        // Quick start lists the shortcuts with Alt too.
        harness.state_mut().modal = Some(crate::ModalKind::Help);
        harness.run();
        harness.run();
        let listed = |text: &str| {
            harness
                .query_all_by(|n| n.role() == Role::Label)
                .any(|n| n.accesskit_node().value().as_deref() == Some(text))
        };
        assert!(listed("Alt + V · T · A · R · O · G · L · H"));
        assert!(listed("Alt + [ and ]"));
    }

    // A keyboard move, resize or turn is said in the status bar, politely and without moving
    // focus, and the note goes when the item is deselected.
    #[test]
    fn keyboard_edits_are_said_in_the_status_bar() {
        use egui::accesskit::{Live, Role};

        let mut harness = harness();
        harness.run();
        let id = harness
            .state()
            .doc
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Icon { .. }))
            .map(|i| i.id)
            .expect("the starter figure has an icon");
        harness.state_mut().sel = Some(id);
        harness.run();
        let note = |h: &Harness<'_, App>| {
            h.query_all_by(|n| n.role() == Role::Label)
                .find(|n| n.accesskit_node().live() == Live::Polite)
                .and_then(|n| n.accesskit_node().value())
        };
        let item = |h: &Harness<'_, App>| h.state().doc.find(id).cloned().unwrap();
        let n = |v: f32| format!("{v:.0}");

        harness.key_press(egui::Key::ArrowRight);
        harness.run();
        let it = item(&harness);
        assert_eq!(
            note(&harness),
            Some(format!("· Moved to {}, {}", n(it.cx), n(it.cy)))
        );

        harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowRight);
        harness.run();
        let it = item(&harness);
        assert_eq!(
            note(&harness),
            Some(format!("· Resized to {} by {} px", n(it.w), n(it.h)))
        );

        harness.key_press(egui::Key::CloseBracket);
        harness.run();
        let it = item(&harness);
        assert_eq!(note(&harness), Some(format!("· Turned to {}°", n(it.rot))));

        harness.key_press(egui::Key::Escape);
        harness.run();
        assert_eq!(harness.state().sel, None);
        assert_eq!(note(&harness), None, "the note outlived the selection");
    }
}
