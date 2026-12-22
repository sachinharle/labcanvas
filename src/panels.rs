//! The left icon library and the right inspector.

use crate::commands::{Command, FigurePatch, ItemPatch};
use eframe::egui::{
    self, Align2, Color32, FontId, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};
use egui::Frame;

use crate::icon_data::IconDef;
use crate::library::{self, CATEGORIES, NEW_CATEGORY};
use crate::model::{self, Align, ArrowHeads, ItemKind, ShapeKind};
use crate::{theme, App, LibTab, ModalKind};

const SWATCHES: &[[u8; 3]] = &[
    [22, 33, 58],
    [100, 116, 139],
    [46, 107, 246],
    [34, 160, 107],
    [236, 72, 153],
    [249, 168, 37],
    [139, 92, 246],
    [255, 255, 255],
];

/// Heights above the library's footer: the gap, then the separator line.
const FOOTER_GAP: f32 = 4.0;
const FOOTER_LINE: f32 = 6.0;

pub fn library_panel(app: &mut App, root: &mut egui::Ui) {
    let ctx = root.ctx().clone();
    egui::Panel::left("library_panel")
        .exact_size(286.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(theme::panel())
                .inner_margin(Margin::symmetric(12, 10))
                .stroke(Stroke::new(1.0, theme::border())),
        )
        .show(root, |ui| {
            theme::panel_group(ui, Some(tl!("Library")));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tl!("Library"))
                        .size(15.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(craft_i18n::fmt(
                            tl!("{n} open"),
                            &[("n", &app.icons.defs().len().to_string())],
                        ))
                        .size(10.0)
                        .color(theme::muted()),
                    );
                });
            });
            ui.add_space(6.0);
            tabs(ui, app);
            ui.add_space(8.0);

            // The tab's list takes all the height it is given, so keep the footer's back: the gap,
            // the separator and one row of controls, with the spacing before each.
            let spacing = ui.spacing();
            let footer =
                FOOTER_GAP + FOOTER_LINE + spacing.interact_size.y + spacing.item_spacing.y * 2.0;
            let size = Vec2::new(ui.available_width(), ui.available_height() - footer);
            ui.allocate_ui(size, |ui| {
                ui.set_min_size(size);
                match app.tab {
                    LibTab::Icons => icons_tab(app, ui, &ctx),
                    LibTab::Templates => templates_tab(app, ui, &ctx),
                    LibTab::Layers => layers_tab(app, ui),
                }
            });

            ui.add_space(FOOTER_GAP);
            ui.add(egui::Separator::default().spacing(FOOTER_LINE));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tl!("3 open image libraries"))
                        .size(9.5)
                        .color(theme::muted()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::flat(
                        ui,
                        egui::Button::new(RichText::new(tl!("Credits")).size(9.5)),
                    )
                    .clicked()
                    {
                        app.modal = Some(ModalKind::Credits);
                    }
                });
            });
        });
}

fn tabs(ui: &mut egui::Ui, app: &mut App) {
    let options = [
        (LibTab::Icons, "Icons"),
        (LibTab::Templates, "Templates"),
        (LibTab::Layers, "Layers"),
    ];
    let gap = 3.0;
    let w = (ui.available_width() - gap * 2.0) / 3.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (tab, label) in options {
            let label = tl!(label);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
            let selected = app.tab == tab;
            theme::describe(ui, &resp, egui::Role::Tab, label, Some(selected));
            let fill = if selected {
                theme::soft()
            } else if resp.hovered() {
                theme::hover()
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(r, 8.0, fill);
            if selected {
                ui.painter().rect_stroke(
                    r,
                    8.0,
                    Stroke::new(1.0, theme::border()),
                    StrokeKind::Inside,
                );
            }
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(11.5),
                if selected {
                    theme::text()
                } else {
                    theme::subtle()
                },
            );
            if resp.clicked() {
                app.tab = tab;
            }
        }
    });
}

fn icons_tab(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    let mut search = std::mem::take(&mut app.search);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut search)
                .hint_text(tl!("Search the icon library"))
                .margin(Vec2::new(9.0, 5.0)),
        )
        .accessible_name(tl!("Search the icon library"));
        if !search.is_empty()
            && theme::flat(ui, egui::Button::new(RichText::new("✕").size(10.0)))
                .accessible_name(tl!("Clear search"))
                .clicked()
        {
            search.clear();
        }
    });
    app.search = search;
    ui.add_space(6.0);

    let cat = app.category;
    let defs = app.icons.defs();
    egui::ScrollArea::horizontal()
        .id_salt("category_scroll")
        .max_height(30.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if theme::chip(
                    ui,
                    &craft_i18n::fmt(tl!("All {n}"), &[("n", &defs.len().to_string())]),
                    cat.is_none(),
                )
                .clicked()
                {
                    app.category = None;
                }
                let new_count = library::count_new(defs);
                if new_count > 0
                    && theme::chip(
                        ui,
                        &craft_i18n::fmt(tl!("New {n}"), &[("n", &new_count.to_string())]),
                        cat == Some(NEW_CATEGORY),
                    )
                    .clicked()
                {
                    app.category = Some(NEW_CATEGORY);
                }
                for c in CATEGORIES {
                    let label = craft_i18n::fmt(
                        tl!("{category} {n}"),
                        &[
                            ("category", tl!(c)),
                            ("n", &library::count_in(defs, c).to_string()),
                        ],
                    );
                    if theme::chip(ui, &label, cat == Some(*c)).clicked() {
                        app.category = Some(c);
                    }
                }
            });
        });
    ui.add_space(6.0);

    let defs: Vec<IconDef> = library::filtered(app.icons.defs(), app.category, &app.search)
        .into_iter()
        .copied()
        .collect();
    if defs.is_empty() {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(tl!("No icons match that search"))
                    .size(12.0)
                    .color(theme::subtle()),
            );
            ui.label(
                RichText::new(tl!("Try a broader word like “cell” or “DNA”"))
                    .size(10.5)
                    .color(theme::muted()),
            );
        });
        return;
    }

    let available = ui.available_width();
    egui::ScrollArea::vertical()
        .id_salt("icon_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let gap = 6.0;
            let tile = ((available - gap * 2.0) / 3.0).floor().max(60.0);
            // The grid is one Tab stop: only the icon under the cursor takes focus, and the
            // arrow keys move the cursor, so Tab gets past 241 icons in one press.
            app.lib_cursor = app.lib_cursor.min(defs.len() - 1);
            let mut moved = None;
            let mut first = true;
            for (row, chunk) in defs.chunks(LIB_COLUMNS).enumerate() {
                if !first {
                    ui.add_space(gap);
                }
                first = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (col, def) in chunk.iter().enumerate() {
                        let index = row * LIB_COLUMNS + col;
                        if let Some(to) = icon_tile(app, ui, ctx, def, tile, index, defs.len()) {
                            moved = Some(to);
                        }
                    }
                });
            }
            if let Some(to) = moved {
                app.lib_cursor = to;
                ui.memory_mut(|m| m.request_focus(lib_tile_id(defs[to].key)));
            }
            ui.add_space(6.0);
        });
}

/// Icons per row in the library grid.
const LIB_COLUMNS: usize = 3;

/// The id of a library icon's tile, the same every frame so focus can move to it.
pub fn lib_tile_id(key: &str) -> egui::Id {
    egui::Id::unique(("library_tile", key))
}

/// Where an arrow key moves the library cursor from `index` in a grid of `len` icons.
fn lib_step(index: usize, len: usize, key: egui::Key) -> Option<usize> {
    let to = match key {
        egui::Key::ArrowLeft => index.checked_sub(1)?,
        egui::Key::ArrowRight => index + 1,
        egui::Key::ArrowUp => index.checked_sub(LIB_COLUMNS)?,
        egui::Key::ArrowDown => index + LIB_COLUMNS,
        egui::Key::Home => 0,
        egui::Key::End => len - 1,
        _ => return None,
    };
    (to < len && to != index).then_some(to)
}

/// Draws one library icon and returns where the cursor should move, if an arrow key or a
/// screen reader moved it.
fn icon_tile(
    app: &mut App,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    def: &IconDef,
    w: f32,
    index: usize,
    len: usize,
) -> Option<usize> {
    let size = Vec2::new(w, w + 16.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let id = lib_tile_id(def.key);
    let current = app.lib_cursor == index;
    // A screen reader can still move to any icon: a focus request there moves the cursor.
    let asked = ui.input(|i| i.has_accesskit_action_request(id, egui::accesskit::Action::Focus));
    let sense = if current || asked {
        Sense::click()
    } else {
        Sense::CLICK
    };
    let resp = ui.interact(rect, id, sense);
    theme::describe(ui, &resp, egui::Role::Button, tl!(def.title), None);
    if !current {
        ui.ctx().accesskit_node_builder(id, |node| {
            node.add_action(egui::accesskit::Action::Focus);
        });
    }
    let mut moved = (asked && !current).then_some(index);
    if resp.gained_focus() {
        resp.scroll_to_me(None);
    }
    if resp.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        for key in [
            egui::Key::ArrowLeft,
            egui::Key::ArrowRight,
            egui::Key::ArrowUp,
            egui::Key::ArrowDown,
            egui::Key::Home,
            egui::Key::End,
        ] {
            if ui.input(|i| i.key_pressed(key)) {
                moved = lib_step(index, len, key).or(moved);
            }
        }
    }
    let hovered = resp.hovered();
    ui.painter().rect_filled(
        rect,
        9.0,
        if hovered {
            theme::soft()
        } else {
            Color32::WHITE
        },
    );
    ui.painter().rect_stroke(
        rect,
        9.0,
        Stroke::new(
            1.0,
            if hovered {
                theme::accent()
            } else {
                theme::border_soft()
            },
        ),
        StrokeKind::Inside,
    );
    let ppp = ctx.pixels_per_point();
    let px = ((w - 14.0) * ppp).clamp(48.0, 512.0);
    if let Some(tex) = app.icons.texture(ctx, def.key, px) {
        let img = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + (w + 2.0) * 0.5),
            Vec2::splat((w - 16.0).max(24.0)),
        );
        ui.painter().image(
            tex.id(),
            img,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    if def.is_new {
        ui.painter().circle_filled(
            Pos2::new(rect.right() - 8.0, rect.top() + 8.0),
            3.2,
            theme::accent(),
        );
    }
    let label = truncate(def.title, if w < 72.0 { 11 } else { 14 });
    ui.painter().text(
        Pos2::new(rect.center().x, rect.bottom() - 8.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(9.0),
        if hovered {
            theme::text()
        } else {
            theme::subtle()
        },
    );
    let resp = resp.on_hover_text(format!(
        "{}\n{} · {} · {}\n{}",
        def.title, def.category, def.license, def.source, def.author
    ));
    if resp.clicked() {
        add_icon(app, ctx, def.key);
    }
    moved
}

fn add_icon(app: &mut App, ctx: &egui::Context, key: &str) {
    let aspect = app.icons.aspect(key).clamp(0.15, 6.0);
    let (w, h) = if aspect >= 1.0 {
        (160.0, 160.0 / aspect)
    } else {
        (160.0 * aspect, 160.0)
    };
    let cx = app.doc.width * 0.5;
    let cy = app.doc.height * 0.5;
    let item = model::Item::icon(key, cx, cy, w, h);
    app.push_undo();
    let Some(id) = app.exec(Command::AddItem { item }) else {
        return;
    };
    app.sel = Some(id);
    app.tool = crate::Tool::Select;
    app.need_fit = false;
    let title = app
        .icons
        .find(key)
        .map(|d| tl!(d.title).to_string())
        .unwrap_or_else(|| key.to_string());
    let now = app.now(ctx);
    let credit = app
        .icons
        .find(key)
        .map(|d| format!("{} · {}", d.source, d.license))
        .unwrap_or_else(|| tl!("open image").to_string());
    app.notify(
        craft_i18n::fmt(
            tl!("Added “{title}” to the centre of the figure · {credit}"),
            &[("title", &title), ("credit", &credit)],
        ),
        now,
    );
}

fn templates_tab(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    ui.label(
        RichText::new(tl!("Ready-made layouts you can restyle"))
            .size(10.5)
            .color(theme::subtle()),
    );
    ui.add_space(8.0);
    egui::ScrollArea::vertical()
        .id_salt("template_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (i, (name, desc)) in model::template_infos().iter().enumerate() {
                if template_card(ui, i, name, desc) {
                    app.push_undo();
                    app.exec(Command::LoadTemplate { index: i });
                    app.tab = LibTab::Icons;
                    let now = app.now(ctx);
                    app.notify(
                        craft_i18n::fmt(
                            tl!("Started from the “{name}” template — everything is editable"),
                            &[("name", tl!(name))],
                        ),
                        now,
                    );
                }
                ui.add_space(8.0);
            }
        });
}

fn template_card(ui: &mut egui::Ui, index: usize, name: &str, desc: &str) -> bool {
    let (name, desc) = (tl!(name), tl!(desc));
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 108.0), Sense::click());
    theme::describe(ui, &resp, egui::Role::Button, name, None);
    let hovered = resp.hovered();
    let p = ui.painter();
    p.rect_filled(rect, 11.0, Color32::WHITE);
    p.rect_stroke(
        rect,
        11.0,
        Stroke::new(
            1.0,
            if hovered {
                theme::accent()
            } else {
                theme::border()
            },
        ),
        StrokeKind::Inside,
    );
    let thumb = Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::new(76.0, 92.0));
    p.rect_filled(thumb, 7.0, theme::rgb([248, 250, 254]));
    p.rect_stroke(
        thumb,
        7.0,
        Stroke::new(1.0, theme::border_soft()),
        StrokeKind::Inside,
    );
    draw_template_thumb(p, thumb, index);
    p.text(
        Pos2::new(thumb.right() + 10.0, rect.top() + 18.0),
        Align2::LEFT_TOP,
        name,
        FontId::proportional(12.0),
        theme::text(),
    );
    let clipped = Rect::from_min_max(
        Pos2::new(thumb.right() + 10.0, rect.top() + 38.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - 8.0),
    );
    let pp = p.with_clip_rect(clipped);
    for (i, line) in wrap_text(desc, 26).iter().take(2).enumerate() {
        pp.text(
            Pos2::new(thumb.right() + 10.0, rect.top() + 38.0 + i as f32 * 14.0),
            Align2::LEFT_TOP,
            line,
            FontId::proportional(9.5),
            theme::subtle(),
        );
    }
    p.text(
        Pos2::new(thumb.right() + 10.0, rect.bottom() - 18.0),
        Align2::LEFT_TOP,
        tl!("Use template →"),
        FontId::proportional(9.5),
        if hovered {
            theme::accent()
        } else {
            theme::muted()
        },
    );
    resp.clicked()
}

fn draw_template_thumb(p: &egui::Painter, r: Rect, index: usize) {
    let accent = theme::accent();
    let navy = theme::text();
    let soft = theme::accent_soft();
    let x = r.left();
    let y = r.top();
    p.rect_filled(
        Rect::from_min_size(Pos2::new(x + 10.0, y + 9.0), Vec2::new(40.0, 3.0)),
        1.5,
        navy.gamma_multiply(0.7),
    );
    match index {
        0 | 1 => {
            let cols = if index == 0 { 3 } else { 4 };
            let cw = (r.width() - 16.0 - (cols as f32 - 1.0) * 3.0) / cols as f32;
            for i in 0..cols {
                let cx = x + 8.0 + i as f32 * (cw + 3.0);
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(cx, y + 24.0), Vec2::new(cw, 30.0)),
                    3.0,
                    Color32::WHITE,
                );
                p.rect_stroke(
                    Rect::from_min_size(Pos2::new(cx, y + 24.0), Vec2::new(cw, 30.0)),
                    3.0,
                    Stroke::new(1.0, theme::border()),
                    StrokeKind::Inside,
                );
                p.circle_filled(Pos2::new(cx + cw * 0.5, y + 37.0), 7.0, soft);
                p.circle_filled(Pos2::new(cx + cw * 0.5, y + 37.0), 3.5, accent);
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(cx + 2.0, y + 60.0), Vec2::new(cw - 4.0, 2.0)),
                    1.0,
                    theme::border(),
                );
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(cx + 5.0, y + 65.0), Vec2::new(cw - 10.0, 2.0)),
                    1.0,
                    theme::border_soft(),
                );
            }
        }
        2 => {
            for i in 0..5 {
                let cx = x + 8.0 + i as f32 * 13.0;
                p.circle_filled(Pos2::new(cx + 5.0, y + 44.0), 6.0, soft);
                p.circle_stroke(Pos2::new(cx + 5.0, y + 44.0), 6.0, Stroke::new(1.2, accent));
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(cx, y + 58.0), Vec2::new(10.0, 2.0)),
                    1.0,
                    theme::border(),
                );
            }
            p.rect_filled(
                Rect::from_min_size(
                    Pos2::new(x + 8.0, y + 32.0),
                    Vec2::new(r.width() - 16.0, 2.0),
                ),
                1.0,
                theme::border_soft(),
            );
        }
        3 => {
            for i in 0..3 {
                let cx = x + 8.0 + i as f32 * 21.0;
                let col = if i == 2 {
                    theme::pink().gamma_multiply(0.8)
                } else {
                    soft
                };
                p.circle_filled(Pos2::new(cx + 8.0, y + 40.0), 8.0, col);
                p.circle_stroke(
                    Pos2::new(cx + 8.0, y + 40.0),
                    8.0,
                    Stroke::new(1.2, if i == 2 { theme::pink() } else { accent }),
                );
                if i < 2 {
                    p.line_segment(
                        [
                            Pos2::new(cx + 17.0, y + 40.0),
                            Pos2::new(cx + 20.0, y + 40.0),
                        ],
                        Stroke::new(1.2, accent),
                    );
                }
            }
            p.rect_filled(
                Rect::from_min_size(Pos2::new(x + 8.0, y + 56.0), Vec2::new(56.0, 12.0)),
                3.0,
                theme::rgb([247, 249, 253]),
            );
        }
        _ => {
            p.circle_stroke(
                Pos2::new(r.center().x, y + 44.0),
                14.0,
                Stroke::new(1.3, theme::border()),
            );
            p.line_segment(
                [
                    Pos2::new(r.center().x - 8.0, y + 44.0),
                    Pos2::new(r.center().x + 8.0, y + 44.0),
                ],
                Stroke::new(1.3, theme::border()),
            );
        }
    }
}

fn layers_tab(app: &mut App, ui: &mut egui::Ui) {
    ui.label(
        RichText::new(tl!("Top of the stack first · click to select"))
            .size(10.0)
            .color(theme::muted()),
    );
    ui.add_space(4.0);
    let items: Vec<(u64, &'static str, String)> = app
        .doc
        .items
        .iter()
        .rev()
        .map(|item| {
            let label = item_label(app, item);
            (item.id, kind_glyph(item), label)
        })
        .collect();
    egui::ScrollArea::vertical()
        .id_salt("layer_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if items.is_empty() {
                ui.add_space(18.0);
                ui.label(
                    RichText::new(tl!(
                        "No objects yet — add an icon or start from a template."
                    ))
                    .size(11.0)
                    .color(theme::subtle()),
                );
                return;
            }
            for (id, glyph, label) in items {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                let selected = app.sel == Some(id);
                theme::describe(ui, &resp, egui::Role::ListItem, &label, Some(selected));
                if selected {
                    ui.painter().rect_filled(rect, 7.0, theme::accent_soft());
                } else if resp.hovered() {
                    ui.painter().rect_filled(rect, 7.0, theme::hover());
                }
                ui.painter().text(
                    Pos2::new(rect.left() + 14.0, rect.center().y),
                    Align2::CENTER_CENTER,
                    glyph,
                    FontId::proportional(8.5),
                    if selected {
                        theme::accent()
                    } else {
                        theme::subtle()
                    },
                );
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    Pos2::new(rect.left() + 28.0, rect.top()),
                    Pos2::new(rect.right() - 34.0, rect.bottom()),
                ));
                clip.text(
                    Pos2::new(rect.left() + 28.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(11.0),
                    theme::text(),
                );
                ui.painter().text(
                    Pos2::new(rect.right() - 10.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    format!(
                        "{:.0}%",
                        app.doc.find(id).map_or(1.0, |i| i.opacity) * 100.0
                    ),
                    FontId::proportional(8.5),
                    theme::muted(),
                );
                if resp.clicked() {
                    app.sel = Some(id);
                    app.editing_text = None;
                }
            }
        });
}

/// The name an item goes by in the layer list and on the canvas's accessibility tree: an icon's
/// title, a text's first line, or the kind of shape.
pub fn item_label(app: &App, item: &model::Item) -> String {
    match &item.kind {
        ItemKind::Icon { icon } => app
            .icons
            .find(icon)
            .map(|d| tl!(d.title).to_string())
            .unwrap_or_else(|| icon.clone()),
        ItemKind::Text { text, .. } => {
            let line = text.lines().next().unwrap_or("").trim().to_string();
            if line.is_empty() {
                tl!("Empty text").to_string()
            } else {
                line
            }
        }
        _ => item.type_name().to_string(),
    }
}

fn kind_glyph(item: &model::Item) -> &'static str {
    match &item.kind {
        ItemKind::Icon { .. } => "IC",
        ItemKind::Text { .. } => "T",
        ItemKind::Shape { shape, .. } => match shape {
            ShapeKind::Rect => "SQ",
            ShapeKind::Ellipse => "EL",
            ShapeKind::Triangle => "TR",
            ShapeKind::Line => "LN",
        },
        ItemKind::Arrow { .. } => "AR",
    }
}

pub fn inspector_panel(app: &mut App, root: &mut egui::Ui) {
    let ctx = root.ctx().clone();
    egui::Panel::right("inspector_panel")
        .exact_size(276.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(theme::panel())
                .inner_margin(Margin::symmetric(14, 12))
                .stroke(Stroke::new(1.0, theme::border())),
        )
        .show(root, |ui| {
            theme::panel_group(ui, Some(tl!("Inspector")));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tl!("Inspector"))
                        .size(15.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.sel.is_some()
                        && theme::flat(ui, egui::Button::new(RichText::new(tl!("Done")).size(10.0)))
                            .on_hover_text(tl!("Deselect (Esc)"))
                            .clicked()
                    {
                        app.sel = None;
                        app.editing_text = None;
                    }
                });
            });
            ui.add_space(4.0);
            match app.sel {
                Some(id) if app.doc.find(id).is_some() => item_inspector(app, ui, &ctx, id),
                _ => canvas_inspector(app, ui, &ctx),
            }
        });
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(10.0);
    ui.label(
        RichText::new(title.to_uppercase())
            .size(9.0)
            .strong()
            .color(theme::muted()),
    );
    ui.add_space(2.0);
}

fn canvas_inspector(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context) {
    let now = app.now(ctx);
    ui.label(
        RichText::new(tl!("Canvas"))
            .size(13.0)
            .strong()
            .color(theme::text()),
    );
    ui.label(
        RichText::new(tl!("Nothing selected. Pick an object to edit its style."))
            .size(10.5)
            .color(theme::subtle()),
    );

    section(ui, tl!("Figure"));
    let mut title = app.doc.title.clone();
    if ui
        .add(
            egui::TextEdit::singleline(&mut title)
                .hint_text(tl!("Figure title"))
                .desired_width(f32::INFINITY),
        )
        .accessible_name(tl!("Figure title"))
        .changed()
    {
        app.change_prop("doc_title", now);
        app.exec(Command::SetFigure {
            set: FigurePatch {
                title: Some(title),
                ..Default::default()
            },
        });
    }

    ui.add_space(6.0);
    ui.label(
        RichText::new(tl!("Page size"))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.horizontal_wrapped(|ui| {
        for (w, h, label) in [
            (1280.0f32, 720.0f32, "16:9"),
            (1200.0, 1200.0, "Square"),
            (1600.0, 900.0, "HD"),
        ] {
            if theme::chip(
                ui,
                tl!(label),
                (app.doc.width - w).abs() < 1.0 && (app.doc.height - h).abs() < 1.0,
            )
            .clicked()
            {
                app.change_prop("doc_size", now);
                app.exec(Command::SetFigure {
                    set: FigurePatch {
                        width: Some(w),
                        height: Some(h),
                        ..Default::default()
                    },
                });
                app.need_fit = true;
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let mut w = app.doc.width;
        if ui
            .add(
                egui::DragValue::new(&mut w)
                    .speed(1.0)
                    .range(320.0..=4096.0)
                    .prefix(tl!("W ")),
            )
            .accessible_name(tl!("W (page width)"))
            .changed()
        {
            app.change_prop("doc_w", now);
            app.exec(Command::SetFigure {
                set: FigurePatch {
                    width: Some(w),
                    ..Default::default()
                },
            });
            app.need_fit = true;
        }
        let mut h = app.doc.height;
        if ui
            .add(
                egui::DragValue::new(&mut h)
                    .speed(1.0)
                    .range(240.0..=4096.0)
                    .prefix(tl!("H ")),
            )
            .accessible_name(tl!("H (page height)"))
            .changed()
        {
            app.change_prop("doc_h", now);
            app.exec(Command::SetFigure {
                set: FigurePatch {
                    height: Some(h),
                    ..Default::default()
                },
            });
            app.need_fit = true;
        }
    });

    section(ui, tl!("Background"));
    ui.horizontal(|ui| {
        let mut bg = app.doc.bg;
        if color_row(ui, &mut bg) {
            app.change_prop("doc_bg", now);
            app.exec(Command::SetFigure {
                set: FigurePatch {
                    background: Some(bg),
                    ..Default::default()
                },
            });
        }
    });

    section(ui, tl!("Guides"));
    let mut grid = app.doc.grid;
    if ui.checkbox(&mut grid, tl!("Show grid")).changed() {
        app.exec(Command::SetFigure {
            set: FigurePatch {
                grid: Some(grid),
                ..Default::default()
            },
        });
    }
    let mut snap = app.doc.snap;
    if ui
        .checkbox(&mut snap, tl!("Snap to guides"))
        .on_hover_text(tl!(
            "Align object centres and edges to the page and to other objects"
        ))
        .changed()
    {
        app.exec(Command::SetFigure {
            set: FigurePatch {
                snap: Some(snap),
                ..Default::default()
            },
        });
    }

    section(ui, tl!("About"));
    ui.label(
        RichText::new(tl!("LabCanvas is a free, open illustrator for life-science figures. Icons come from open libraries (Bioicons CC0, Reactome and DBCLS CC BY 4.0). See Image credits."))
            .size(10.0)
            .color(theme::subtle()),
    );
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .add(egui::Button::new(
                RichText::new(tl!("Image credits")).size(10.5),
            ))
            .clicked()
        {
            app.modal = Some(ModalKind::Credits);
        }
        if ui
            .add(egui::Button::new(
                RichText::new(tl!("Quick start")).size(10.5),
            ))
            .clicked()
        {
            app.modal = Some(ModalKind::Help);
        }
    });
}

fn item_inspector(app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context, id: u64) {
    let Some(item) = app.doc.find(id).cloned() else {
        app.sel = None;
        return;
    };
    let now = app.now(ctx);
    ui.horizontal(|ui| {
        ui.painter().text(
            Pos2::new(ui.cursor().left() + 8.0, ui.cursor().top() + 12.0),
            Align2::CENTER_CENTER,
            kind_glyph(&item),
            FontId::proportional(8.5),
            theme::accent(),
        );
        ui.add_space(18.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(item.type_name())
                    .size(13.0)
                    .strong()
                    .color(theme::text()),
            );
            let sub = match &item.kind {
                ItemKind::Icon { icon } => app
                    .icons
                    .find(icon)
                    .map(|d| d.author.to_string())
                    .unwrap_or_else(|| tl!("Icon").into()),
                ItemKind::Text { text, .. } => crate::i18n::I18N.trn(
                    crate::i18n::lang(),
                    text.chars().count() as u64,
                    "{n} character",
                    "{n} characters",
                ),
                ItemKind::Shape { shape, .. } => shape.label().to_string(),
                ItemKind::Arrow { .. } => tl!("Connector").to_string(),
            };
            ui.label(RichText::new(sub).size(9.0).color(theme::muted()));
        });
    });

    section(ui, tl!("Layout"));
    egui::Grid::new("layout_grid")
        .num_columns(2)
        .spacing(Vec2::new(6.0, 5.0))
        .show(ui, |ui| {
            ui.label(RichText::new(tl!("X")).size(10.0).color(theme::subtle()));
            let mut v = item.cx;
            if ui
                .add(egui::DragValue::new(&mut v).speed(1.0).suffix(" px"))
                .accessible_name(tl!("X (centre)"))
                .changed()
            {
                app.change_prop("cx", now);
                app.update(
                    id,
                    ItemPatch {
                        cx: Some(v),
                        ..Default::default()
                    },
                );
            }
            ui.end_row();
            ui.label(RichText::new(tl!("Y")).size(10.0).color(theme::subtle()));
            let mut v = item.cy;
            if ui
                .add(egui::DragValue::new(&mut v).speed(1.0).suffix(" px"))
                .accessible_name(tl!("Y (centre)"))
                .changed()
            {
                app.change_prop("cy", now);
                app.update(
                    id,
                    ItemPatch {
                        cy: Some(v),
                        ..Default::default()
                    },
                );
            }
            ui.end_row();
            ui.label(RichText::new(tl!("W")).size(10.0).color(theme::subtle()));
            let mut v = item.w;
            if ui
                .add(
                    egui::DragValue::new(&mut v)
                        .speed(1.0)
                        .range(1.0..=6000.0)
                        .suffix(" px"),
                )
                .accessible_name(tl!("W (width)"))
                .changed()
            {
                app.change_prop("w", now);
                app.update(
                    id,
                    ItemPatch {
                        w: Some(v),
                        ..Default::default()
                    },
                );
            }
            ui.end_row();
            ui.label(RichText::new(tl!("H")).size(10.0).color(theme::subtle()));
            let mut v = item.h;
            if ui
                .add(
                    egui::DragValue::new(&mut v)
                        .speed(1.0)
                        .range(0.0..=6000.0)
                        .suffix(" px"),
                )
                .accessible_name(tl!("H (height)"))
                .changed()
            {
                app.change_prop("h", now);
                app.update(
                    id,
                    ItemPatch {
                        h: Some(v),
                        ..Default::default()
                    },
                );
            }
            ui.end_row();
        });

    if !item.is_text() {
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tl!("Angle"))
                    .size(10.0)
                    .color(theme::subtle()),
            );
            let mut v = item.rot;
            if ui
                .add(
                    egui::DragValue::new(&mut v)
                        .speed(0.5)
                        .range(-180.0..=180.0)
                        .suffix("°"),
                )
                .accessible_name(tl!("Angle"))
                .changed()
            {
                app.change_prop("rot", now);
                app.update(
                    id,
                    ItemPatch {
                        rot: Some(v),
                        ..Default::default()
                    },
                );
            }
            if theme::flat(ui, egui::Button::new(RichText::new("0°").size(9.0))).clicked() {
                app.change_prop("rot", now);
                app.update(
                    id,
                    ItemPatch {
                        rot: Some(0.0),
                        ..Default::default()
                    },
                );
            }
        });
    } else {
        ui.label(
            RichText::new(tl!("Text stays upright for legibility."))
                .size(9.0)
                .color(theme::muted()),
        );
    }

    ui.add_space(3.0);
    ui.horizontal(|ui| {
        let label = ui.label(
            RichText::new(tl!("Opacity"))
                .size(10.0)
                .color(theme::subtle()),
        );
        let mut v = item.opacity;
        if ui
            .add(
                egui::Slider::new(&mut v, 0.05..=1.0)
                    .show_value(false)
                    .custom_formatter(|n, _| format!("{:.0}%", n * 100.0)),
            )
            .labelled_by(label.id)
            .changed()
        {
            app.change_prop("opacity", now);
            app.update(
                id,
                ItemPatch {
                    opacity: Some(v),
                    ..Default::default()
                },
            );
        }
        ui.label(
            RichText::new(format!("{:.0}%", v * 100.0))
                .size(9.5)
                .color(theme::subtle()),
        );
    });

    match &item.kind {
        ItemKind::Text {
            text,
            size,
            color,
            align,
        } => {
            section(ui, tl!("Text"));
            let mut t = text.clone();
            if ui
                .add(
                    egui::TextEdit::multiline(&mut t)
                        .desired_width(f32::INFINITY)
                        .desired_rows(2)
                        .font(FontId::proportional(12.0)),
                )
                .accessible_name(tl!("Text"))
                .changed()
            {
                app.change_prop("text", now);
                app.update(
                    id,
                    ItemPatch {
                        text: Some(t),
                        ..Default::default()
                    },
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tl!("Size")).size(10.0).color(theme::subtle()));
                let mut s = *size;
                if ui
                    .add(
                        egui::DragValue::new(&mut s)
                            .speed(0.5)
                            .range(6.0..=200.0)
                            .suffix(" pt"),
                    )
                    .accessible_name(tl!("Size"))
                    .changed()
                {
                    app.change_prop("size", now);
                    app.update(
                        id,
                        ItemPatch {
                            size: Some(s),
                            ..Default::default()
                        },
                    );
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for (a, label) in [
                    (Align::Left, "Left"),
                    (Align::Center, "Centre"),
                    (Align::Right, "Right"),
                ] {
                    if theme::chip(ui, tl!(label), *align == a).clicked() {
                        app.change_prop("align", now);
                        app.update(
                            id,
                            ItemPatch {
                                align: Some(a),
                                ..Default::default()
                            },
                        );
                    }
                }
            });
            ui.add_space(5.0);
            let mut c = *color;
            if color_row(ui, &mut c) {
                app.change_prop("text_color", now);
                app.update(
                    id,
                    ItemPatch {
                        color: Some(c),
                        ..Default::default()
                    },
                );
            }
        }
        ItemKind::Shape {
            shape,
            fill,
            stroke,
            stroke_width,
            radius,
        } => {
            section(ui, tl!("Shape"));
            ui.horizontal(|ui| {
                ui.label(RichText::new(tl!("Fill")).size(10.0).color(theme::subtle()));
                let mut c = *fill;
                if color_row(ui, &mut c) {
                    app.change_prop("fill", now);
                    app.update(
                        id,
                        ItemPatch {
                            fill: Some(c),
                            ..Default::default()
                        },
                    );
                }
            });
            if *shape != ShapeKind::Line {
                let mut has_stroke = stroke.is_some();
                if ui.checkbox(&mut has_stroke, tl!("Outline")).changed() {
                    app.change_prop("stroke_on", now);
                    app.update(
                        id,
                        ItemPatch {
                            stroke: Some(if has_stroke {
                                Some([199, 209, 227])
                            } else {
                                None
                            }),
                            ..Default::default()
                        },
                    );
                }
                if let Some(sc) = stroke {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tl!("Line")).size(10.0).color(theme::subtle()));
                        let mut c = *sc;
                        if color_row(ui, &mut c) {
                            app.change_prop("stroke_color", now);
                            app.update(
                                id,
                                ItemPatch {
                                    stroke: Some(Some(c)),
                                    ..Default::default()
                                },
                            );
                        }
                        let mut w = *stroke_width;
                        if ui
                            .add(
                                egui::DragValue::new(&mut w)
                                    .speed(0.2)
                                    .range(0.5..=40.0)
                                    .suffix(" px"),
                            )
                            .accessible_name(tl!("Outline thickness"))
                            .changed()
                        {
                            app.change_prop("stroke_w", now);
                            app.update(
                                id,
                                ItemPatch {
                                    stroke_width: Some(w),
                                    ..Default::default()
                                },
                            );
                        }
                    });
                }
                if *shape == ShapeKind::Rect {
                    ui.horizontal(|ui| {
                        let label = ui.label(
                            RichText::new(tl!("Corner"))
                                .size(10.0)
                                .color(theme::subtle()),
                        );
                        let mut r = *radius;
                        if ui
                            .add(egui::Slider::new(&mut r, 0.0..=90.0).show_value(true))
                            .labelled_by(label.id)
                            .changed()
                        {
                            app.change_prop("radius", now);
                            app.update(
                                id,
                                ItemPatch {
                                    radius: Some(r),
                                    ..Default::default()
                                },
                            );
                        }
                    });
                }
            } else {
                ui.horizontal(|ui| {
                    let mut w = *stroke_width;
                    if ui
                        .add(
                            egui::DragValue::new(&mut w)
                                .speed(0.2)
                                .range(0.5..=40.0)
                                .prefix(tl!("Thickness "))
                                .suffix(" px"),
                        )
                        .accessible_name(tl!("Thickness"))
                        .changed()
                    {
                        app.change_prop("line_w", now);
                        app.update(
                            id,
                            ItemPatch {
                                stroke_width: Some(w),
                                ..Default::default()
                            },
                        );
                    }
                });
            }
        }
        ItemKind::Arrow {
            color,
            width,
            heads,
            dashed,
            curve,
        } => {
            section(ui, tl!("Connector"));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tl!("Colour"))
                        .size(10.0)
                        .color(theme::subtle()),
                );
                let mut c = *color;
                if color_row(ui, &mut c) {
                    app.change_prop("arrow_color", now);
                    app.update(
                        id,
                        ItemPatch {
                            color: Some(c),
                            ..Default::default()
                        },
                    );
                }
            });
            ui.horizontal(|ui| {
                let label = ui.label(
                    RichText::new(tl!("Weight"))
                        .size(10.0)
                        .color(theme::subtle()),
                );
                let mut w = *width;
                if ui
                    .add(egui::Slider::new(&mut w, 1.0..=14.0).show_value(true))
                    .labelled_by(label.id)
                    .changed()
                {
                    app.change_prop("arrow_w", now);
                    app.update(
                        id,
                        ItemPatch {
                            width: Some(w),
                            ..Default::default()
                        },
                    );
                }
            });
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                if theme::chip(ui, tl!("One head"), *heads == ArrowHeads::End).clicked() {
                    app.change_prop("heads", now);
                    app.update(
                        id,
                        ItemPatch {
                            heads: Some(ArrowHeads::End),
                            ..Default::default()
                        },
                    );
                }
                if theme::chip(ui, tl!("Two heads"), *heads == ArrowHeads::Both).clicked() {
                    app.change_prop("heads", now);
                    app.update(
                        id,
                        ItemPatch {
                            heads: Some(ArrowHeads::Both),
                            ..Default::default()
                        },
                    );
                }
            });
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                let mut d = *dashed;
                if ui.checkbox(&mut d, tl!("Dashed")).changed() {
                    app.change_prop("dashed", now);
                    app.update(
                        id,
                        ItemPatch {
                            dashed: Some(d),
                            ..Default::default()
                        },
                    );
                }
            });
            ui.horizontal(|ui| {
                let label = ui.label(RichText::new(tl!("Bow")).size(10.0).color(theme::subtle()));
                let mut c = *curve;
                if ui
                    .add(egui::Slider::new(&mut c, -0.6..=0.6).show_value(false))
                    .labelled_by(label.id)
                    .changed()
                {
                    app.change_prop("curve", now);
                    app.update(
                        id,
                        ItemPatch {
                            curve: Some(c),
                            ..Default::default()
                        },
                    );
                }
                if theme::flat(
                    ui,
                    egui::Button::new(RichText::new(tl!("Straight")).size(9.0)),
                )
                .clicked()
                {
                    app.change_prop("curve", now);
                    app.update(
                        id,
                        ItemPatch {
                            curve: Some(0.0),
                            ..Default::default()
                        },
                    );
                }
            });
        }
        ItemKind::Icon { icon } => {
            section(ui, tl!("Icon"));
            let info = app.icons.find(icon);
            let title = info
                .map(|d| tl!(d.title).to_string())
                .unwrap_or_else(|| icon.clone());
            let author = info.map(|d| d.author.to_string()).unwrap_or_default();
            let license = info
                .map(|d| d.license.to_string())
                .unwrap_or_else(|| tl!("open licence").into());
            let source = info
                .map(|d| d.source.to_string())
                .unwrap_or_else(|| tl!("open library").into());
            Frame::new()
                .fill(theme::soft())
                .corner_radius(9.0)
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(title)
                            .size(11.0)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new(format!("{author} · {license} · {source}"))
                            .size(9.0)
                            .color(theme::muted()),
                    );
                    if info.is_some_and(|d| d.is_new) {
                        ui.label(
                            RichText::new(tl!("New in this version"))
                                .size(8.5)
                                .color(theme::accent()),
                        );
                    }
                });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new(
                        RichText::new(tl!("Swap icon")).size(10.5),
                    ))
                    .clicked()
                {
                    app.tab = LibTab::Icons;
                    app.search.clear();
                    app.category = None;
                }
                if ui
                    .add(egui::Button::new(
                        RichText::new(tl!("Keep aspect")).size(10.5),
                    ))
                    .on_hover_text(tl!("Match the height to the icon's natural proportions"))
                    .clicked()
                {
                    let aspect = app.icons.aspect(icon).max(0.1);
                    app.change_prop("aspect", now);
                    let w = app.doc.find(id).map(|it| it.w);
                    if let Some(w) = w {
                        app.update(
                            id,
                            ItemPatch {
                                h: Some(w / aspect),
                                ..Default::default()
                            },
                        );
                    }
                }
            });
        }
    }

    section(ui, tl!("Arrange"));
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(egui::Button::new(
                RichText::new(tl!("Duplicate")).size(10.5),
            ))
            .on_hover_text(crate::shortcut_text(
                ui.ctx(),
                egui::Modifiers::COMMAND,
                egui::Key::D,
            ))
            .clicked()
        {
            app.duplicate_selected();
        }
        if ui
            .add(egui::Button::new(RichText::new(tl!("Forward")).size(10.5)))
            .on_hover_text(tl!("Bring one layer forward"))
            .clicked()
        {
            app.reorder_selected(true);
        }
        if ui
            .add(egui::Button::new(RichText::new(tl!("Back")).size(10.5)))
            .on_hover_text(tl!("Send one layer back"))
            .clicked()
        {
            app.reorder_selected(false);
        }
    });
    ui.add_space(4.0);
    let delete = egui::Button::new(
        RichText::new(tl!("Delete object"))
            .size(10.5)
            .color(theme::pink()),
    );
    if ui.add(delete).clicked() {
        app.delete_selected();
    }
}

fn color_row(ui: &mut egui::Ui, color: &mut [u8; 3]) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);
        for swatch in SWATCHES {
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(17.0), Sense::click());
            let name = craft_i18n::fmt(
                tl!("Colour {hex}"),
                &[(
                    "hex",
                    &format!("#{:02x}{:02x}{:02x}", swatch[0], swatch[1], swatch[2]),
                )],
            );
            theme::describe(
                ui,
                &resp,
                egui::Role::RadioButton,
                &name,
                Some(*swatch == *color),
            );
            ui.painter()
                .circle_filled(r.center(), 7.0, theme::rgb(*swatch));
            if *swatch == *color {
                ui.painter()
                    .circle_stroke(r.center(), 7.8, Stroke::new(1.6, theme::accent()));
            } else if resp.hovered() {
                ui.painter()
                    .circle_stroke(r.center(), 7.6, Stroke::new(1.0, theme::border()));
            }
            if resp.clicked() {
                *color = *swatch;
                changed = true;
            }
        }
        if ui.color_edit_button_srgb(color).changed() {
            changed = true;
        }
    });
    changed
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

fn wrap_text(s: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in s.split_whitespace() {
        if !current.is_empty() && current.chars().count() + word.chars().count() + 1 > width {
            lines.push(current.clone());
            current.clear();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
