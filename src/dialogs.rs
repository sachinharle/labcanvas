//! Modal dialogs: templates, export, save/open, credits and help.

use crate::commands::Command;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Color32, FontId, Frame, Id, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};

use crate::export;
use crate::model::{self, Doc, Rgb};
use crate::{modifier_text, shortcut_text, theme, App, ModalKind};

const EXPORT_DIR: &str = "exports";
pub const PROJECT_DIR: &str = "projects";

const CANVAS_PRESETS: &[(&str, &str, f32, f32)] = &[
    ("Slide", "16:9 widescreen", 1280.0, 720.0),
    ("Square", "Post or social image", 1080.0, 1080.0),
    ("A4 portrait", "Print-friendly page", 794.0, 1123.0),
    ("A4 landscape", "Print-friendly page", 1123.0, 794.0),
];

const CANVAS_BACKGROUNDS: &[(&str, Rgb)] = &[
    ("White", [255, 255, 255]),
    ("Warm paper", [250, 248, 242]),
    ("Cool mist", [241, 246, 252]),
];

impl App {
    pub fn open_new_canvas(&mut self) {
        self.new_canvas.title = tl!("Untitled figure").into();
        self.modal = Some(ModalKind::NewCanvas);
    }

    pub fn open_export(&mut self) {
        self.export_name = slug(&self.doc.title);
        self.export_scale = self.export_scale.clamp(1, 3);
        self.modal = Some(ModalKind::Export);
    }

    pub fn open_projects(&mut self) {
        self.project_files = list_projects(&self.project_dir);
    }

    /// Show the save dialog, suggesting the figure's own file or, for one without a file, its
    /// title.
    pub fn open_save(&mut self, ctx: &egui::Context) {
        self.save_name = match self.saved_as.get(&self.figure) {
            Some(file) => file.strip_suffix(".json").unwrap_or(file).to_string(),
            None => slug(&self.doc.title),
        };
        self.switch_dialog(ctx, ModalKind::Save);
    }

    /// Show dialog `kind`, in place of one that is already open if there is one, and move the
    /// focus to its first control.
    pub fn switch_dialog(&mut self, ctx: &egui::Context, kind: ModalKind) {
        if self.modal_open && self.modal != Some(kind) {
            if let Some(id) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
            self.modal_focus_pending = true;
            ctx.request_repaint();
        }
        self.modal = Some(kind);
    }
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(kind) = app.modal else {
        return_focus(app, ctx);
        return;
    };
    if !app.modal_open {
        // Opening: remember what had focus and take it from the controls behind the dialog.
        // egui lays a new dialog out unseen on its first frame, so its first control takes focus
        // on the next one.
        app.modal_open = true;
        app.modal_opener = ctx.memory(|m| m.focused());
        if let Some(id) = app.modal_opener {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        app.modal_focus_pending = true;
        ctx.request_repaint();
    } else if app.modal_focus_pending {
        app.modal_focus_pending = false;
        if ctx.memory(|m| m.focused()).is_none() {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::Next));
        }
    }
    let resp = egui::Modal::new(Id::unique("labcanvas_modal"))
        .backdrop_color(Color32::from_black_alpha(80))
        .frame(
            Frame::new()
                .fill(theme::panel())
                .corner_radius(16.0)
                .stroke(Stroke::new(1.0, theme::border()))
                .inner_margin(Margin::same(20))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 12],
                    blur: 36,
                    spread: 0,
                    color: Color32::from_black_alpha(60),
                }),
        )
        .show(ctx, |ui| match kind {
            ModalKind::NewCanvas => new_canvas_modal(app, ui, ctx),
            ModalKind::Templates => templates_modal(app, ui, ctx),
            ModalKind::Export => export_modal(app, ui, ctx),
            ModalKind::Save => save_modal(app, ui, ctx),
            ModalKind::Open => open_modal(app, ui, ctx),
            ModalKind::Credits => credits_modal(app, ui),
            ModalKind::Help => help_modal(ui, app.prefs.get().keyboard.single_key),
            ModalKind::Unsaved => unsaved_modal(app, ui, ctx),
            ModalKind::Replace => replace_modal(app, ui, ctx),
        });
    if resp.should_close() {
        app.modal = None;
    }
    // Leaving the save dialog, or its question about replacing a file, any way but by saving
    // calls the close off.
    if !matches!(app.modal, Some(ModalKind::Save | ModalKind::Replace)) {
        app.closing = false;
    }
    if app.modal.is_none() {
        return_focus(app, ctx);
    }
}

/// After a dialog closes, however it closed, give focus back to the control that opened it.
/// egui keeps the controls behind a dialog out of reach for one more frame after it closes, so
/// the focus goes back on the frame after that.
fn return_focus(app: &mut App, ctx: &egui::Context) {
    if app.modal_open {
        app.modal_open = false;
        app.modal_focus_pending = false;
        app.modal_returning = true;
        ctx.request_repaint();
    } else if app.modal_returning {
        app.modal_returning = false;
        if let Some(id) = app.modal_opener.take() {
            ctx.memory_mut(|m| m.request_focus(id));
        }
    }
}

fn title(ui: &mut egui::Ui, heading: &str, sub: &str) {
    let (heading, sub) = (tl!(heading), tl!(sub));
    ui.label(
        RichText::new(heading)
            .size(19.0)
            .strong()
            .color(theme::text()),
    );
    ui.label(RichText::new(sub).size(11.0).color(theme::subtle()));
    ui.add_space(12.0);
}

fn close_row(ui: &mut egui::Ui) -> bool {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::Button::new(RichText::new(tl!("Close")).size(11.5)).corner_radius(8.0))
                .clicked()
        })
        .inner
    })
    .inner
}

fn new_canvas_modal(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.set_width(604.0);
    title(
        ui,
        "New blank canvas",
        "Choose a page size and background. You can add openly licensed icons, shapes and text straight away.",
    );

    ui.label(
        RichText::new(tl!("Page size"))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.add_space(4.0);
    let mut chosen: Option<usize> = None;
    egui::Grid::new("new_canvas_presets")
        .num_columns(2)
        .spacing(Vec2::new(10.0, 8.0))
        .show(ui, |ui| {
            for (i, (name, desc, w, h)) in CANVAS_PRESETS.iter().enumerate() {
                if canvas_preset_card(ui, name, desc, *w, *h, app.new_canvas.preset == i) {
                    chosen = Some(i);
                }
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
            if canvas_preset_card(
                ui,
                "Custom",
                "Set your own width and height",
                app.new_canvas.width,
                app.new_canvas.height,
                app.new_canvas.preset == 4,
            ) {
                chosen = Some(4);
            }
        });
    if let Some(i) = chosen {
        app.new_canvas.preset = i;
        if i < CANVAS_PRESETS.len() {
            let (_, _, w, h) = CANVAS_PRESETS[i];
            app.new_canvas.width = w;
            app.new_canvas.height = h;
        }
    }

    if app.new_canvas.preset == 4 {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tl!("Width"))
                    .size(10.0)
                    .color(theme::subtle()),
            );
            ui.add(
                egui::DragValue::new(&mut app.new_canvas.width)
                    .speed(10.0)
                    .range(240.0..=4096.0)
                    .suffix(" px"),
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new(tl!("Height"))
                    .size(10.0)
                    .color(theme::subtle()),
            );
            ui.add(
                egui::DragValue::new(&mut app.new_canvas.height)
                    .speed(10.0)
                    .range(240.0..=4096.0)
                    .suffix(" px"),
            );
        });
    }

    ui.add_space(12.0);
    ui.label(
        RichText::new(tl!("Background"))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        for (name, color) in CANVAS_BACKGROUNDS {
            if background_swatch(ui, name, *color, app.new_canvas.bg == *color) {
                app.new_canvas.bg = *color;
            }
        }
    });

    ui.add_space(12.0);
    let label = ui.label(
        RichText::new(tl!("Figure title"))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.add(
        egui::TextEdit::singleline(&mut app.new_canvas.title)
            .desired_width(f32::INFINITY)
            .hint_text(tl!("Untitled figure")),
    )
    .labelled_by(label.id);
    ui.add_space(6.0);
    ui.checkbox(
        &mut app.new_canvas.grid,
        RichText::new(tl!("Show a light alignment grid")).size(10.5),
    );

    ui.add_space(14.0);
    ui.horizontal(|ui| {
        let create = egui::Button::new(
            RichText::new(tl!("Create blank canvas"))
                .size(12.5)
                .color(Color32::WHITE),
        )
        .fill(theme::accent())
        .stroke(Stroke::NONE)
        .corner_radius(9.0)
        .min_size(Vec2::new(170.0, 34.0));
        if ui.add(create).clicked() {
            app.push_undo();
            let typed = app.new_canvas.title.trim();
            app.exec(Command::NewCanvas {
                width: app.new_canvas.width,
                height: app.new_canvas.height,
                background: app.new_canvas.bg,
                grid: app.new_canvas.grid,
                title: (!typed.is_empty()).then(|| typed.to_string()),
            });
            app.tab = crate::LibTab::Icons;
            app.modal = None;
            let now = app.now(ctx);
            app.notify(
                tl!("Blank canvas ready — click an icon or press T to add text"),
                now,
            );
            return;
        }
        let undo = shortcut_text(ui.ctx(), egui::Modifiers::COMMAND, egui::Key::Z);
        ui.label(
            RichText::new(craft_i18n::fmt(
                tl!("Everything stays editable, and {undo} brings the old figure back."),
                &[("undo", &undo)],
            ))
            .size(9.5)
            .color(theme::muted()),
        );
    });

    if close_row(ui) {
        app.modal = None;
    }
}

fn canvas_preset_card(
    ui: &mut egui::Ui,
    name: &str,
    desc: &str,
    page_w: f32,
    page_h: f32,
    selected: bool,
) -> bool {
    let (name, desc) = (tl!(name), tl!(desc));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(286.0, 76.0), Sense::click());
    theme::describe(ui, &resp, egui::Role::Button, name, Some(selected));
    let hovered = resp.hovered();
    let p = ui.painter();
    let fill = if selected {
        theme::accent_soft()
    } else if hovered {
        theme::hover()
    } else {
        Color32::WHITE
    };
    p.rect_filled(rect, 10.0, fill);
    p.rect_stroke(
        rect,
        10.0,
        Stroke::new(
            if selected { 1.5 } else { 1.0 },
            if selected {
                theme::accent()
            } else {
                theme::border()
            },
        ),
        StrokeKind::Inside,
    );

    let max = Vec2::new(40.0, 52.0);
    let scale = (max.x / page_w.max(1.0)).min(max.y / page_h.max(1.0));
    let pv = Vec2::new(page_w * scale, page_h * scale);
    let pv_rect = Rect::from_center_size(Pos2::new(rect.left() + 32.0, rect.center().y), pv);
    p.rect_filled(pv_rect, 2.0, Color32::WHITE);
    p.rect_stroke(
        pv_rect,
        2.0,
        Stroke::new(1.0, Color32::from_rgb(203, 212, 226)),
        StrokeKind::Inside,
    );
    let inset = pv_rect.shrink(4.0);
    if inset.width() > 8.0 && inset.height() > 10.0 {
        p.rect_filled(
            Rect::from_min_size(inset.min, Vec2::new(inset.width() * 0.55, 3.0)),
            1.0,
            theme::accent().gamma_multiply(0.55),
        );
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(inset.left(), inset.top() + 8.0),
                Vec2::new(inset.width() * 0.78, 2.0),
            ),
            1.0,
            Color32::from_rgb(218, 225, 236),
        );
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(inset.left(), inset.top() + 13.0),
                Vec2::new(inset.width() * 0.62, 2.0),
            ),
            1.0,
            Color32::from_rgb(218, 225, 236),
        );
    }

    p.text(
        Pos2::new(rect.left() + 62.0, rect.top() + 16.0),
        egui::Align2::LEFT_TOP,
        name,
        FontId::proportional(12.5),
        theme::text(),
    );
    p.text(
        Pos2::new(rect.left() + 62.0, rect.top() + 35.0),
        egui::Align2::LEFT_TOP,
        desc,
        FontId::proportional(9.5),
        theme::subtle(),
    );
    p.text(
        Pos2::new(rect.left() + 62.0, rect.top() + 51.0),
        egui::Align2::LEFT_TOP,
        format!("{} × {} px", page_w.round() as i32, page_h.round() as i32),
        FontId::proportional(9.5),
        theme::muted(),
    );

    if selected {
        let c = Pos2::new(rect.right() - 15.0, rect.top() + 15.0);
        p.circle_filled(c, 7.0, theme::accent());
        p.line_segment(
            [c + Vec2::new(-3.0, 0.1), c + Vec2::new(-0.7, 2.6)],
            Stroke::new(1.5, Color32::WHITE),
        );
        p.line_segment(
            [c + Vec2::new(-0.7, 2.6), c + Vec2::new(3.2, -2.4)],
            Stroke::new(1.5, Color32::WHITE),
        );
    }

    resp.clicked()
}

fn background_swatch(ui: &mut egui::Ui, name: &str, color: Rgb, selected: bool) -> bool {
    let name = tl!(name);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(86.0, 42.0), Sense::click());
    theme::describe(ui, &resp, egui::Role::Button, name, Some(selected));
    let p = ui.painter();
    let chip = Rect::from_min_size(rect.min, Vec2::new(34.0, 34.0));
    p.rect_filled(chip, 8.0, theme::rgb(color));
    p.rect_stroke(
        chip,
        8.0,
        Stroke::new(
            if selected { 2.0 } else { 1.0 },
            if selected {
                theme::accent()
            } else {
                theme::border()
            },
        ),
        StrokeKind::Inside,
    );
    p.text(
        Pos2::new(chip.right() + 7.0, rect.top() + 5.0),
        egui::Align2::LEFT_TOP,
        name,
        FontId::proportional(9.5),
        if selected {
            theme::text()
        } else {
            theme::subtle()
        },
    );
    resp.clicked()
}

fn templates_modal(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.set_width(650.0);
    title(
        ui,
        "Start from a template",
        "Every element is editable. Templates use the same open icons as the library.",
    );
    let mut chosen: Option<usize> = None;
    egui::Grid::new("modal_templates")
        .num_columns(2)
        .spacing(Vec2::new(10.0, 10.0))
        .show(ui, |ui| {
            for (i, (name, desc)) in model::template_infos().iter().enumerate() {
                Frame::new()
                    .fill(theme::soft())
                    .corner_radius(11.0)
                    .stroke(Stroke::new(1.0, theme::border()))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(280.0);
                        ui.label(
                            RichText::new(tl!(name))
                                .size(12.5)
                                .strong()
                                .color(theme::text()),
                        );
                        ui.label(RichText::new(tl!(desc)).size(10.0).color(theme::subtle()));
                        ui.add_space(6.0);
                        if ui
                            .add(
                                egui::Button::new(RichText::new(tl!("Use template")).size(10.5))
                                    .fill(Color32::WHITE)
                                    .corner_radius(7.0),
                            )
                            .clicked()
                        {
                            chosen = Some(i);
                        }
                    });
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    if let Some(i) = chosen {
        let name = model::template_infos()[i].0;
        app.push_undo();
        app.exec(Command::LoadTemplate { index: i });
        app.modal = None;
        let now = app.now(ctx);
        app.notify(
            craft_i18n::fmt(
                tl!("Loaded the “{name}” template — edit anything you like"),
                &[("name", tl!(name))],
            ),
            now,
        );
        return;
    }
    if close_row(ui) {
        app.modal = None;
    }
}

fn export_modal(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.set_width(430.0);
    title(
        ui,
        "Export PNG",
        "Rendered offscreen at full resolution, independent of the window size.",
    );

    ui.label(
        RichText::new(tl!("Resolution"))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.horizontal(|ui| {
        for scale in 1..=3 {
            if theme::chip(ui, &format!("{scale}×"), app.export_scale == scale).clicked() {
                app.export_scale = scale;
            }
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "{} × {} px",
                (app.doc.width * app.export_scale as f32).round() as i32,
                (app.doc.height * app.export_scale as f32).round() as i32
            ))
            .size(10.0)
            .color(theme::muted()),
        );
    });
    ui.add_space(8.0);

    let label = ui.label(
        RichText::new(tl!("File name"))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.add(
        egui::TextEdit::singleline(&mut app.export_name)
            .desired_width(f32::INFINITY)
            .hint_text(tl!("figure")),
    )
    .labelled_by(label.id);
    ui.add_space(4.0);
    ui.label(
        RichText::new(craft_i18n::fmt(
            tl!("Saves to {path}"),
            &[(
                "path",
                &format!(
                    "{}/{}",
                    EXPORT_DIR,
                    export_file_name(&app.export_name, app.export_scale)
                ),
            )],
        ))
        .size(10.0)
        .color(theme::muted()),
    );

    ui.add_space(12.0);
    if ui
        .add(
            egui::Button::new(
                RichText::new(tl!("Export PNG"))
                    .size(12.5)
                    .color(Color32::WHITE),
            )
            .fill(theme::accent())
            .stroke(Stroke::NONE)
            .corner_radius(9.0)
            .min_size(Vec2::new(130.0, 32.0)),
        )
        .clicked()
    {
        match export_now(app) {
            Ok((path, w, h)) => {
                let now = app.now(ctx);
                app.notify(
                    craft_i18n::fmt(
                        tl!("Exported {w} × {h} PNG to {path}"),
                        &[
                            ("w", &w.to_string()),
                            ("h", &h.to_string()),
                            ("path", &path.display().to_string()),
                        ],
                    ),
                    now,
                );
                app.modal = None;
                return;
            }
            Err(e) => {
                let now = app.now(ctx);
                app.notify(
                    craft_i18n::fmt(
                        tl!("Could not export: {error}"),
                        &[("error", &e.to_string())],
                    ),
                    now,
                );
            }
        }
    }

    if close_row(ui) {
        app.modal = None;
    }
}

fn export_now(app: &mut App) -> Result<(PathBuf, u32, u32), String> {
    let Some(ef) = app.export_font.as_ref() else {
        return Err("the bundled Inter font could not be loaded".into());
    };
    let doc = app.doc.clone();
    let scale = app.export_scale.max(1) as f32;
    let path = PathBuf::from(EXPORT_DIR).join(export_file_name(&app.export_name, app.export_scale));
    let (w, h) = export::export_png(&doc, scale, &path, &mut app.icons, ef)?;
    Ok((path, w, h))
}

/// The question before the window closes with unsaved changes. Esc and Cancel keep it open.
fn unsaved_modal(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.set_width(420.0);
    ui.label(
        RichText::new(tl!("Save changes before closing?"))
            .size(19.0)
            .strong()
            .color(theme::text()),
    );
    ui.label(
        RichText::new(craft_i18n::fmt(
            tl!("Your changes to “{name}” will be lost if you don't save them."),
            &[("name", &app.doc.title)],
        ))
        .size(11.0)
        .color(theme::subtle()),
    );
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        let save = egui::Button::new(RichText::new(tl!("Save…")).size(12.0).color(Color32::WHITE))
            .fill(theme::accent())
            .stroke(Stroke::NONE)
            .corner_radius(9.0)
            .min_size(Vec2::new(100.0, 30.0));
        let plain = |text| {
            egui::Button::new(RichText::new(text).size(12.0))
                .corner_radius(9.0)
                .min_size(Vec2::new(0.0, 30.0))
        };
        if ui.add(save).clicked() {
            app.open_save(ctx);
            app.closing = true;
        }
        if ui.add(plain(tl!("Don't save"))).clicked() {
            app.dirty = false;
            app.modal = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if ui.add(plain(tl!("Cancel"))).clicked() {
            app.modal = None;
        }
    });
}

fn save_modal(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.set_width(420.0);
    title(
        ui,
        "Save project",
        "Project files are portable JSON. Keep them next to your figures.",
    );
    let label = ui.label(
        RichText::new(tl!("File name"))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.add(
        egui::TextEdit::singleline(&mut app.save_name)
            .desired_width(f32::INFINITY)
            .hint_text(tl!("figure")),
    )
    .labelled_by(label.id);
    let name = save_file_name(app);
    ui.label(
        RichText::new(craft_i18n::fmt(
            tl!("Saves to {path}"),
            &[("path", &app.project_dir.join(&name).display().to_string())],
        ))
        .size(10.0)
        .color(theme::muted()),
    );
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new(tl!("Save project"))
                        .size(12.0)
                        .color(Color32::WHITE),
                )
                .fill(theme::accent())
                .stroke(Stroke::NONE)
                .corner_radius(9.0)
                .min_size(Vec2::new(130.0, 30.0)),
            )
            .clicked()
        {
            let own = app.saved_as.get(&app.figure) == Some(&name);
            save_now(app, ctx, own);
        }
        if ui
            .add(egui::Button::new(
                RichText::new(tl!("Browse saved projects")).size(10.5),
            ))
            .clicked()
        {
            app.open_projects();
            app.modal = Some(ModalKind::Open);
        }
    });
    if close_row(ui) {
        app.modal = None;
    }
}

/// The question before a save replaces another figure's file. Its first button, which takes the
/// focus, goes back without replacing anything.
fn replace_modal(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.set_width(420.0);
    let name = save_file_name(app);
    ui.label(
        RichText::new(craft_i18n::fmt(
            tl!("Replace “{name}”?"),
            &[("name", &name)],
        ))
        .size(19.0)
        .strong()
        .color(theme::text()),
    );
    ui.label(
        RichText::new(tl!(
            "A project with this name is already saved. Replacing it can't be undone."
        ))
        .size(11.0)
        .color(theme::subtle()),
    );
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        let rename = egui::Button::new(
            RichText::new(tl!("Choose another name"))
                .size(12.0)
                .color(Color32::WHITE),
        )
        .fill(theme::accent())
        .stroke(Stroke::NONE)
        .corner_radius(9.0)
        .min_size(Vec2::new(150.0, 30.0));
        let replace = egui::Button::new(RichText::new(tl!("Replace")).size(12.0))
            .corner_radius(9.0)
            .min_size(Vec2::new(0.0, 30.0));
        if ui.add(rename).clicked() {
            app.switch_dialog(ctx, ModalKind::Save);
        }
        if ui.add(replace).clicked() {
            save_now(app, ctx, true);
        }
    });
}

/// The file the name in the save dialog stands for. The figure's own file keeps its name as it
/// is, even one this app would not have given it.
fn save_file_name(app: &App) -> String {
    let typed = format!("{}.json", app.save_name.trim());
    if app.saved_as.get(&app.figure) == Some(&typed) {
        typed
    } else {
        format!("{}.json", slug(&app.save_name))
    }
}

/// Save the figure under the name in the save dialog, or ask first when that would replace a
/// file and `replace` is false.
fn save_now(app: &mut App, ctx: &egui::Context, replace: bool) {
    let name = save_file_name(app);
    let path = app.project_dir.join(&name);
    let mut options = std::fs::OpenOptions::new();
    options.write(true);
    if replace {
        options.create(true).truncate(true);
    } else {
        // Fails on a file that exists, also one made since the dialog opened.
        options.create_new(true);
    }
    let result = std::fs::create_dir_all(&app.project_dir)
        .and_then(|()| options.open(&path))
        .and_then(|mut file| file.write_all(app.doc.to_json().as_bytes()));
    let now = app.now(ctx);
    match result {
        Ok(()) => {
            app.notify(
                craft_i18n::fmt(
                    tl!("Saved project to {path}"),
                    &[("path", &path.display().to_string())],
                ),
                now,
            );
            app.tie_to_file(name);
            app.dirty = false;
            app.modal = None;
            if app.closing {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        Err(e) if !replace && e.kind() == std::io::ErrorKind::AlreadyExists => {
            app.switch_dialog(ctx, ModalKind::Replace);
        }
        Err(e) => {
            let error = format!("{}: {e}", path.display());
            app.notify(
                craft_i18n::fmt(tl!("Could not save: {error}"), &[("error", &error)]),
                now,
            );
        }
    }
}

fn open_modal(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.set_width(470.0);
    title(
        ui,
        "Open a project",
        "Saved figures live in the projects folder next to the app.",
    );
    app.open_projects();
    if app.project_files.is_empty() {
        Frame::new()
            .fill(theme::soft())
            .corner_radius(10.0)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(tl!("No saved projects yet."))
                        .size(12.0)
                        .color(theme::subtle()),
                );
                ui.label(
                    RichText::new(tl!("Use the Save button to write your first .json figure."))
                        .size(10.0)
                        .color(theme::muted()),
                );
            });
    } else {
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .show(ui, |ui| {
                let mut load: Option<PathBuf> = None;
                for path in &app.project_files {
                    Frame::new()
                        .fill(Color32::WHITE)
                        .corner_radius(9.0)
                        .stroke(Stroke::new(1.0, theme::border_soft()))
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(
                                        path.file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default(),
                                    )
                                    .size(11.5)
                                    .color(theme::text()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(tl!("Open")).size(10.5),
                                                )
                                                .fill(theme::accent_soft())
                                                .corner_radius(6.0),
                                            )
                                            .clicked()
                                        {
                                            load = Some(path.clone());
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(4.0);
                }
                if let Some(path) = load {
                    match std::fs::read_to_string(&path).map_err(|e| e.to_string()) {
                        Ok(text) => match Doc::from_json(&text) {
                            Ok(doc) => {
                                let name = doc.title.clone();
                                app.load_doc(doc);
                                if let Some(file) = path.file_name() {
                                    app.tie_to_file(file.to_string_lossy().into_owned());
                                }
                                app.modal = None;
                                let now = app.now(ctx);
                                app.notify(
                                    craft_i18n::fmt(tl!("Opened “{name}”"), &[("name", &name)]),
                                    now,
                                );
                            }
                            Err(e) => {
                                let now = app.now(ctx);
                                app.notify(
                                    craft_i18n::fmt(
                                        tl!("That file is not a LabCanvas project: {error}"),
                                        &[("error", &e.to_string())],
                                    ),
                                    now,
                                );
                            }
                        },
                        Err(e) => {
                            let now = app.now(ctx);
                            app.notify(
                                craft_i18n::fmt(
                                    tl!("Could not read {path}: {error}"),
                                    &[
                                        ("path", &path.display().to_string()),
                                        ("error", &e.to_string()),
                                    ],
                                ),
                                now,
                            );
                        }
                    }
                }
            });
    }
    if close_row(ui) {
        app.modal = None;
    }
}

fn credits_modal(app: &mut App, ui: &mut egui::Ui) {
    ui.set_width(600.0);
    title(
        ui,
        "Image credits",
        "LabCanvas ships only openly licensed artwork. Thank you to the people who share their work.",
    );
    ui.horizontal(|ui| {
        icon_badge(ui, "CC0 1.0", "Public domain dedication");
        icon_badge(ui, "CC BY 4.0", "Attribution required");
        icon_badge(ui, "3 libraries", "Bioicons · Reactome · TogoTV");
        icon_badge(ui, "OFL 1.1", "Inter typeface");
    });
    ui.add_space(12.0);
    ui.label(
        RichText::new(craft_i18n::fmt(
            tl!("{n} scientific icons from three open libraries"),
            &[("n", &crate::icon_data::ICONS.len().to_string())],
        ))
        .size(12.0)
        .strong()
        .color(theme::text()),
    );
    ui.label(
        RichText::new(tl!(
            "CC0 artwork may be copied and remixed without attribution. CC BY 4.0 artwork stays open as long as the credit below travels with it. Every icon names its own source and licence in the library tooltip and the inspector."
        ))
        .size(10.0)
        .color(theme::subtle()),
    );
    ui.add_space(10.0);

    let mut by_source: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut by_author: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for def in crate::icon_data::ICONS {
        *by_source.entry((def.source, def.license)).or_insert(0) += 1;
        *by_author.entry((def.source, def.author)).or_insert(0) += 1;
    }

    egui::Grid::new("credits_sources")
        .num_columns(3)
        .spacing(Vec2::new(14.0, 5.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(tl!("Source"))
                    .size(9.0)
                    .strong()
                    .color(theme::muted()),
            );
            ui.label(
                RichText::new(tl!("Licence"))
                    .size(9.0)
                    .strong()
                    .color(theme::muted()),
            );
            ui.label(
                RichText::new(tl!("Icons"))
                    .size(9.0)
                    .strong()
                    .color(theme::muted()),
            );
            ui.end_row();
            for ((source, licence), count) in &by_source {
                ui.label(
                    RichText::new(*source)
                        .size(10.5)
                        .strong()
                        .color(theme::text()),
                );
                ui.label(RichText::new(*licence).size(10.0).color(theme::subtle()));
                ui.label(
                    RichText::new(count.to_string())
                        .size(10.0)
                        .color(theme::muted()),
                );
                ui.end_row();
            }
        });

    ui.add_space(8.0);
    Frame::new()
        .fill(theme::soft())
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(
                RichText::new(tl!("Required credit lines"))
                    .size(9.5)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(
                RichText::new(
                    "Bioicons — bioicons.com (CC0 1.0; individual contributors listed below). Zebrafish: © DBCLS / CC-BY-4.0.",
                )
                .size(9.0)
                .color(theme::subtle()),
            );
            ui.label(
                RichText::new(
                    "Reactome Icon Library — reactome.org/icon-lib (CC BY 4.0), © CSHL, OICR and EBI.",
                )
                .size(9.0)
                .color(theme::subtle()),
            );
            ui.label(
                RichText::new(
                    "DBCLS Togo Picture Gallery — © 2016 DBCLS TogoTV / CC-BY-4.0.",
                )
                .size(9.0)
                .color(theme::subtle()),
            );
        });
    ui.add_space(8.0);

    egui::ScrollArea::vertical()
        .id_salt("credits_authors")
        .max_height(190.0)
        .show(ui, |ui| {
            egui::Grid::new("credits_authors_grid")
                .num_columns(3)
                .spacing(Vec2::new(20.0, 4.0))
                .show(ui, |ui| {
                    for ((source, author), count) in &by_author {
                        ui.label(RichText::new(*author).size(10.0).color(theme::text()));
                        ui.label(RichText::new(*source).size(9.0).color(theme::muted()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(crate::i18n::I18N.trn(
                                    crate::i18n::lang(),
                                    *count as u64,
                                    "{n} icon",
                                    "{n} icons",
                                ))
                                .size(9.0)
                                .color(theme::muted()),
                            );
                        });
                        ui.end_row();
                    }
                });
        });

    ui.add_space(8.0);
    ui.separator();
    ui.label(
        RichText::new(tl!(
            "Typeface: Inter by Rasmus Andersson (SIL Open Font License 1.1). SVG rendering: resvg. UI: egui and eframe. Built with Rust."
        ))
        .size(9.5)
        .color(theme::muted()),
    );
    if close_row(ui) {
        app.modal = None;
    }
}

fn icon_badge(ui: &mut egui::Ui, heading: &str, sub: &str) {
    let (heading, sub) = (tl!(heading), tl!(sub));
    Frame::new()
        .fill(theme::soft())
        .corner_radius(9.0)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.label(
                RichText::new(heading)
                    .size(12.0)
                    .strong()
                    .color(theme::accent()),
            );
            ui.label(RichText::new(sub).size(9.0).color(theme::subtle()));
        });
}

/// `single_key`: whether letters and [ ] work alone, or need Alt (the Display menu's switch).
fn help_modal(ui: &mut egui::Ui, single_key: bool) {
    ui.set_width(560.0);
    // Shortcuts as this platform writes them (`shortcut_text`): ⌘ on a Mac, Ctrl elsewhere.
    let ctx = ui.ctx().clone();
    let cmd = egui::Modifiers::COMMAND;
    let keys = |m: egui::Modifiers, k: egui::Key| shortcut_text(&ctx, m, k);
    let with = |template: &str, m: egui::Modifiers| {
        craft_i18n::fmt(tl!(template), &[("key", &modifier_text(&ctx, m))])
    };
    let undo = keys(cmd, egui::Key::Z);
    title(
        ui,
        "Quick start",
        &craft_i18n::fmt(
            tl!("A short tour of the editor. Nothing here is destructive — undo with {undo}."),
            &[("undo", &undo)],
        ),
    );
    let steps = [
        ("1", "Pick an icon", "Browse the library, search for a cell or a protein and click a tile to drop it on the figure."),
        ("2", "Arrange the story", "Drag to move, use the corner handles to resize, and the round handle above to rotate."),
        ("3", "Add connectors", "Choose the arrow tool and drag between two ideas. Bow it in the inspector."),
        ("4", "Explain it", "Use the text tool for labels and captions. Text stays upright for readability."),
        ("5", "Export", "Export a 1×, 2× or 3× PNG. The export is rendered offscreen at full resolution."),
    ];
    for (num, head, body) in steps {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
            ui.painter()
                .circle_filled(r.center(), 11.0, theme::accent_soft());
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                num,
                FontId::proportional(10.5),
                theme::accent(),
            );
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(tl!(head))
                        .size(11.5)
                        .strong()
                        .color(theme::text()),
                );
                ui.label(RichText::new(tl!(body)).size(10.0).color(theme::subtle()));
            });
        });
        ui.add_space(5.0);
    }
    ui.add_space(2.0);
    ui.separator();
    ui.add_space(4.0);
    egui::Grid::new("help_shortcuts")
        .num_columns(2)
        .spacing(Vec2::new(18.0, 4.0))
        .show(ui, |ui| {
            for (keys, what) in [
                (keys(cmd, egui::Key::N), "Start a new blank canvas"),
                (
                    if single_key {
                        "V · T · A · R · O · G · L · H".to_owned()
                    } else {
                        with(
                            "{key} + V · T · A · R · O · G · L · H",
                            egui::Modifiers::ALT,
                        )
                    },
                    "Select, text, arrow, rect, ellipse, triangle, line, pan",
                ),
                (
                    format!(
                        "{} / {}",
                        undo,
                        keys(cmd | egui::Modifiers::SHIFT, egui::Key::Z)
                    ),
                    "Undo and redo",
                ),
                (keys(cmd, egui::Key::D), "Duplicate the selection"),
                (tl!("Delete").to_owned(), "Remove the selection"),
                (
                    tl!("Arrow keys").to_owned(),
                    "Nudge by 1 px (Shift for 10 px)",
                ),
                (
                    with("{key} + arrow keys", egui::Modifiers::ALT),
                    "Resize, or a text's font size: right and up grow, left and down shrink",
                ),
                (
                    if single_key {
                        tl!("[ and ]").to_owned()
                    } else {
                        with("{key} + [ and ]", egui::Modifiers::ALT)
                    },
                    "Turn the selection by 15°",
                ),
                (
                    with("{key} + arrow keys", cmd),
                    "Move the view (Shift for further)",
                ),
                (
                    tl!("Enter").to_owned(),
                    "Place a shape, line, arrow or text with the current tool",
                ),
                (tl!("Scroll").to_owned(), "Zoom around the pointer"),
                (tl!("Shift + scroll").to_owned(), "Pan sideways"),
                (tl!("Esc").to_owned(), "Finish text or deselect"),
            ] {
                ui.label(RichText::new(keys).size(10.0).strong().color(theme::text()));
                ui.label(RichText::new(tl!(what)).size(10.0).color(theme::subtle()));
                ui.end_row();
            }
        });
}

fn list_projects(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .map(|e| e.eq_ignore_ascii_case("json"))
                .unwrap_or(false)
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn export_file_name(name: &str, scale: u32) -> String {
    let base = slug(name);
    if scale > 1 {
        format!("{base}@{scale}x.png")
    } else {
        format!("{base}.png")
    }
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "figure".into()
    } else {
        trimmed
    }
}

#[allow(dead_code)]
fn hairline(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 0.0, theme::border());
    ui.painter()
        .rect_stroke(r, 0.0, Stroke::NONE, StrokeKind::Inside);
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    use crate::App;

    // A keyboard user who opens a dialog lands inside it, and Esc closes it and puts focus
    // back on the control that opened it, without touching the figure behind it.
    #[test]
    fn esc_closes_a_dialog_and_returns_focus_to_its_opener() {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1440.0, 900.0))
            .build_eframe(|cc| App::new(cc, None));
        harness.run();
        let picked = harness.state().doc.items.first().map(|i| i.id);
        harness.state_mut().sel = picked;
        harness.get_by_label(tl!("Save")).focus();
        harness.run();
        harness.key_press(egui::Key::Enter);
        harness.run();
        assert!(
            harness.state().modal.is_some(),
            "Enter did not open the dialog"
        );
        assert!(
            !harness.get_by_label(tl!("Save")).is_focused(),
            "focus stayed behind the dialog"
        );
        assert!(
            harness.query_by(|n| n.is_focused()).is_some(),
            "nothing in the dialog took focus"
        );

        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(
            harness.state().modal.is_none(),
            "Esc did not close the dialog"
        );
        assert!(
            harness.get_by_label(tl!("Save")).is_focused(),
            "focus did not go back to the button that opened the dialog"
        );
        assert_eq!(
            harness.state().sel,
            picked,
            "Esc for the dialog also cleared the selection behind it"
        );
    }

    // The Quick start and New canvas dialogs write shortcuts as the platform does: Ctrl on
    // Windows and Linux, never a ⌘ those keyboards don't have. On a Mac they write ⌘, or Cmd
    // when the font lacks the glyph (the test fonts without craft-fonts), and never Ctrl.
    #[test]
    fn dialogs_write_shortcuts_the_way_the_platform_does() {
        use crate::ModalKind;
        use egui::os::OperatingSystem;
        use egui_kittest::kittest::NodeT;

        let ctrl: (&[&str], &[&str], &str) = (&["Ctrl+N"], &["Ctrl+Z"], "⌘");
        let mac: (&[&str], &[&str], &str) = (&["⌘N", "Cmd+N"], &["⌘Z", "Cmd+Z"], "Ctrl");
        for (os, (new, undo, absent)) in [
            (OperatingSystem::Nix, ctrl),
            (OperatingSystem::Windows, ctrl),
            (OperatingSystem::Mac, mac),
        ] {
            let mut harness = Harness::builder()
                .with_size(egui::vec2(1440.0, 900.0))
                .with_os(os)
                .build_eframe(|cc| App::new(cc, None));
            harness.run();
            harness.state_mut().modal = Some(ModalKind::Help);
            harness.run();
            harness.run();
            // egui gives a label's text as its node's value.
            let text = |h: &Harness<'_, App>| -> Vec<String> {
                h.query_all_by(|n| n.role() == egui::accesskit::Role::Label)
                    .filter_map(|n| n.accesskit_node().value())
                    .collect()
            };
            let shown = text(&harness);
            let says_undo =
                |text: &[String]| text.iter().any(|t| undo.iter().any(|u| t.contains(u)));
            assert!(
                !shown.iter().any(|t| t.contains(absent)),
                "{os:?}: Quick start shows {absent}"
            );
            assert!(
                shown.iter().any(|t| new.contains(&t.as_str())),
                "{os:?}: Quick start does not list {new:?}"
            );
            assert!(
                says_undo(&shown),
                "{os:?}: Quick start does not say {undo:?}"
            );
            // The modifier is filled in, not left as a placeholder.
            assert!(
                shown
                    .iter()
                    .any(|t| t.ends_with(" + arrow keys") && !t.starts_with('{')),
                "{os:?}: the arrow-key rows have no modifier"
            );

            // The New canvas dialog says how to undo starting over.
            harness.state_mut().modal = Some(ModalKind::NewCanvas);
            harness.run();
            harness.run();
            assert!(
                says_undo(&text(&harness)),
                "{os:?}: New canvas does not say {undo:?}"
            );
        }
    }

    // Each dialog's text field is named by the label above it, so a screen reader says what to
    // type there rather than only the grey example text.
    #[test]
    fn dialog_text_fields_are_named_by_their_labels() {
        use crate::ModalKind;
        use egui::accesskit::Role;
        use egui_kittest::kittest::NodeT;

        let mut harness = Harness::builder()
            .with_size(egui::vec2(1440.0, 900.0))
            .build_eframe(|cc| App::new(cc, None));
        harness.run();
        // Behind the dialogs: the top bar's title and the icon search.
        let named = |h: &Harness<'_, App>, name: &str| {
            h.query_all_by(|n| n.role() == Role::TextInput && n.label().as_deref() == Some(name))
                .count()
        };
        assert!(named(&harness, tl!("Figure title")) > 0);
        assert_eq!(named(&harness, tl!("Search the icon library")), 1);
        for (kind, name) in [
            (ModalKind::Save, tl!("File name")),
            (ModalKind::Export, tl!("File name")),
            (ModalKind::NewCanvas, tl!("Figure title")),
        ] {
            harness.state_mut().modal = Some(kind);
            harness.run();
            harness.run();
            let field = harness
                .query_all_by(|n| n.role() == Role::TextInput)
                .find(|n| n.accesskit_node().labelled_by().next().is_some())
                .unwrap_or_else(|| panic!("{kind:?}: no text field is named by a label"));
            assert_eq!(
                field.accesskit_node().label().as_deref(),
                Some(name),
                "{kind:?}: the field is not named by its label"
            );
            harness.state_mut().modal = None;
            harness.run();
            harness.run();
        }
    }
}
