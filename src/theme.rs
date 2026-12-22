//! Shared colours, fonts and widget styling.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals};

/// The interface colours. Read them through the functions below (`accent()`, `text()`, ...), so
/// every palette applies.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub accent: Color32,
    pub accent_soft: Color32,
    pub text: Color32,
    pub subtle: Color32,
    pub muted: Color32,
    pub border: Color32,
    pub border_soft: Color32,
    pub panel: Color32,
    pub canvas_bg: Color32,
    pub soft: Color32,
    pub hover: Color32,
    pub pink: Color32,
    /// The artboard's outline.
    pub edge: Color32,
    /// Text fields and other sunken areas.
    pub field: Color32,
    /// A button at rest.
    pub control: Color32,
    /// A button's outline under the pointer.
    pub control_edge: Color32,
    /// Outline width of buttons and fields.
    pub stroke: f32,
}

pub const LIGHT: Palette = Palette {
    accent: Color32::from_rgb(37, 94, 220),
    accent_soft: Color32::from_rgb(232, 240, 255),
    text: Color32::from_rgb(23, 32, 48),
    subtle: Color32::from_rgb(84, 98, 120),
    muted: Color32::from_rgb(96, 109, 129),
    border: Color32::from_rgb(226, 232, 243),
    border_soft: Color32::from_rgb(236, 240, 247),
    panel: Color32::from_rgb(255, 255, 255),
    canvas_bg: Color32::from_rgb(238, 241, 246),
    soft: Color32::from_rgb(246, 248, 252),
    hover: Color32::from_rgb(239, 243, 251),
    pink: Color32::from_rgb(200, 30, 110),
    edge: Color32::from_rgb(215, 222, 234),
    field: Color32::from_rgb(252, 253, 255),
    control: Color32::from_rgb(243, 246, 251),
    control_edge: Color32::from_rgb(198, 212, 240),
    stroke: 1.0,
};

/// For people who need stronger contrast: text reaches 7:1 and outlines 3:1 on every surface.
pub const HIGH_CONTRAST: Palette = Palette {
    accent: Color32::from_rgb(0, 51, 160),
    accent_soft: Color32::from_rgb(222, 232, 255),
    text: Color32::from_rgb(0, 0, 0),
    subtle: Color32::from_rgb(28, 28, 28),
    muted: Color32::from_rgb(40, 40, 40),
    border: Color32::from_rgb(70, 70, 70),
    border_soft: Color32::from_rgb(100, 100, 100),
    panel: Color32::from_rgb(255, 255, 255),
    canvas_bg: Color32::from_rgb(232, 232, 232),
    soft: Color32::from_rgb(244, 244, 244),
    hover: Color32::from_rgb(222, 232, 255),
    pink: Color32::from_rgb(150, 0, 75),
    edge: Color32::from_rgb(0, 0, 0),
    field: Color32::from_rgb(255, 255, 255),
    control: Color32::from_rgb(244, 244, 244),
    control_edge: Color32::from_rgb(0, 0, 0),
    stroke: 1.5,
};

static HIGH_CONTRAST_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the high-contrast palette is in use.
pub fn high_contrast() -> bool {
    HIGH_CONTRAST_ON.load(std::sync::atomic::Ordering::Relaxed)
}

/// Switch the high-contrast palette on or off and restyle the interface.
pub fn set_high_contrast(ctx: &egui::Context, on: bool) {
    HIGH_CONTRAST_ON.store(on, std::sync::atomic::Ordering::Relaxed);
    apply_style(ctx);
}

fn palette() -> &'static Palette {
    if high_contrast() {
        &HIGH_CONTRAST
    } else {
        &LIGHT
    }
}

pub fn accent() -> Color32 {
    palette().accent
}
pub fn accent_soft() -> Color32 {
    palette().accent_soft
}
pub fn text() -> Color32 {
    palette().text
}
pub fn subtle() -> Color32 {
    palette().subtle
}
pub fn muted() -> Color32 {
    palette().muted
}
pub fn border() -> Color32 {
    palette().border
}
pub fn border_soft() -> Color32 {
    palette().border_soft
}
pub fn panel() -> Color32 {
    palette().panel
}
pub fn canvas_bg() -> Color32 {
    palette().canvas_bg
}
pub fn soft() -> Color32 {
    palette().soft
}
pub fn hover() -> Color32 {
    palette().hover
}
pub fn pink() -> Color32 {
    palette().pink
}
pub fn edge() -> Color32 {
    palette().edge
}
pub fn field() -> Color32 {
    palette().field
}
pub fn control() -> Color32 {
    palette().control
}
pub fn control_edge() -> Color32 {
    palette().control_edge
}

/// A font from the optional craft-fonts build input (see `build.rs`).
pub struct CraftFont {
    pub family: &'static str,
    pub style: &'static str,
    pub bytes: &'static [u8],
}

// `pub static CRAFT_FONTS: &[CraftFont]`, empty unless built with `CRAFT_FONTS_DIR`.
include!(concat!(env!("OUT_DIR"), "/craft_fonts.rs"));

/// Inter Regular, when the build embedded it from craft-fonts.
fn inter() -> Option<&'static [u8]> {
    CRAFT_FONTS
        .iter()
        .find(|f| f.family == "Inter" && f.style == "Regular")
        .map(|f| f.bytes)
}

/// The proportional font for the interface, icon text and export: Inter from craft-fonts, or
/// egui's default proportional font when the build has no craft-fonts.
pub fn ui_font() -> &'static [u8] {
    static FALLBACK: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(|| {
        let defs = egui::FontDefinitions::default();
        defs.families
            .get(&FontFamily::Proportional)
            .and_then(|names| names.first())
            .and_then(|name| defs.font_data.get(name))
            .map(|data| (*data.font).as_ref().to_vec())
            .unwrap_or_default()
    });
    inter().unwrap_or_else(|| FALLBACK.as_slice())
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(inter) = inter() {
        fonts.font_data.insert(
            "inter".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(inter)),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "inter".to_owned());
    }
    ctx.set_fonts(fonts);
    apply_style(ctx);
}

/// Style egui's own widgets from the current palette.
fn apply_style(ctx: &egui::Context) {
    let p = palette();
    let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(19.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.0, FontFamily::Monospace),
    );

    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size.y = 26.0;
    style.spacing.scroll.bar_width = 7.0;
    style.spacing.scroll.floating = true;

    let v = &mut style.visuals;
    *v = Visuals::light();
    v.override_text_color = Some(text());
    v.panel_fill = panel();
    v.window_fill = panel();
    v.faint_bg_color = soft();
    v.extreme_bg_color = field();
    v.selection.bg_fill = accent().gamma_multiply(0.22);
    v.selection.stroke = Stroke::new(p.stroke, accent());
    v.hyperlink_color = accent();
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.widgets.noninteractive.bg_fill = panel();
    v.widgets.noninteractive.weak_bg_fill = soft();
    v.widgets.noninteractive.bg_stroke = Stroke::new(p.stroke, border());
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, text());
    v.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    v.widgets.inactive.bg_fill = control();
    v.widgets.inactive.weak_bg_fill = control();
    v.widgets.inactive.bg_stroke = Stroke::new(p.stroke, border());
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, text());
    v.widgets.inactive.corner_radius = CornerRadius::same(8);

    v.widgets.hovered.bg_fill = hover();
    v.widgets.hovered.weak_bg_fill = hover();
    v.widgets.hovered.bg_stroke = Stroke::new(p.stroke, control_edge());
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, text());
    v.widgets.hovered.corner_radius = CornerRadius::same(8);

    v.widgets.active.bg_fill = accent_soft();
    v.widgets.active.weak_bg_fill = accent_soft();
    v.widgets.active.bg_stroke = Stroke::new(p.stroke, accent());
    v.widgets.active.fg_stroke = Stroke::new(1.0, text());
    v.widgets.active.corner_radius = CornerRadius::same(8);

    v.widgets.open.bg_fill = hover();
    v.widgets.open.weak_bg_fill = hover();
    v.widgets.open.bg_stroke = Stroke::new(p.stroke, border());
    v.widgets.open.corner_radius = CornerRadius::same(8);

    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(40),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(30),
    };

    ctx.set_style_of(egui::Theme::Light, style);
    ctx.set_theme(egui::ThemePreference::Light);
}

/// A small filled button used all over the editor chrome.
pub fn chip(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let text =
        egui::RichText::new(label)
            .size(12.0)
            .color(if selected { Color32::WHITE } else { text() });
    let mut button = egui::Button::new(text)
        .corner_radius(CornerRadius::same(20))
        .min_size(egui::vec2(0.0, 24.0));
    if selected {
        button = button.fill(accent()).stroke(Stroke::NONE);
    }
    let resp = ui.add(button);
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, label));
    resp
}

/// Give a hand-drawn control its accessibility role, translated name and state, and draw a
/// focus ring while it has keyboard focus (house rule 21). `name` should start with the visible
/// label; `selected` is the pressed or chosen state of a toggle, tab or choice.
pub fn describe(
    ui: &egui::Ui,
    resp: &egui::Response,
    role: egui::Role,
    name: &str,
    selected: Option<bool>,
) {
    let enabled = ui.is_enabled();
    resp.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(role, enabled, name);
        info.selected = selected;
        info
    });
    focus_ring(ui, resp);
}

/// Publishes the panel `ui` is in as a group a screen reader can step into, called `name`, or,
/// with no name, leaves the panel out so its contents stand on their own. egui gives a panel the
/// role `Pane`, which macOS gets as an unknown element, and no bounds; VoiceOver's cursor skips
/// everything inside an element like that.
pub fn panel_group(ui: &egui::Ui, name: Option<&str>) {
    let Some(panel) = ui
        .stack()
        .iter()
        .find(|s| s.info.kind.is_some_and(|k| k.is_panel()))
    else {
        return;
    };
    ui.ctx()
        .accesskit_node_builder(panel.unique_id, |node| match name {
            Some(name) => {
                node.set_role(egui::Role::Group);
                node.set_label(name);
                node.set_bounds(node_bounds(panel.max_rect));
            }
            None => node.set_role(egui::Role::GenericContainer),
        });
}

/// `rect` as the bounds of an accessibility node. egui sets them for widgets only, so a group
/// made by hand needs them set, or macOS takes it for empty.
pub fn node_bounds(rect: egui::Rect) -> egui::accesskit::Rect {
    egui::accesskit::Rect {
        x0: rect.min.x.into(),
        y0: rect.min.y.into(),
        x1: rect.max.x.into(),
        y1: rect.max.y.into(),
    }
}

/// Draws the focus ring around a control that has keyboard focus (WCAG 2.4.7).
pub fn focus_ring(ui: &egui::Ui, resp: &egui::Response) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            resp.rect.expand(2.0),
            CornerRadius::same(9),
            Stroke::new(2.0, accent()),
            egui::StrokeKind::Outside,
        );
    }
}

/// Adds a button with no frame, which egui draws the same with and without focus, and gives
/// it the focus ring.
pub fn flat(ui: &mut egui::Ui, button: egui::Button<'_>) -> egui::Response {
    flat_enabled(ui, true, button)
}

/// [`flat`], enabled or not.
pub fn flat_enabled(ui: &mut egui::Ui, enabled: bool, button: egui::Button<'_>) -> egui::Response {
    let resp = ui.add_enabled(enabled, button.frame(false));
    focus_ring(ui, &resp);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color32) -> f64 {
        let ch = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    // House rule 21: text at least 4.5:1 on every surface it is drawn on.
    fn check_text_contrast(p: &Palette, min: f64) {
        let surfaces = [
            ("panel", p.panel),
            ("soft", p.soft),
            ("canvas_bg", p.canvas_bg),
            ("hover", p.hover),
            ("accent_soft", p.accent_soft),
        ];
        for (fg_name, fg) in [
            ("text", p.text),
            ("subtle", p.subtle),
            ("muted", p.muted),
            ("accent", p.accent),
            ("pink", p.pink),
        ] {
            for (bg_name, bg) in surfaces {
                let c = contrast(fg, bg);
                assert!(c >= min, "{fg_name} on {bg_name} is {c:.2}:1");
            }
        }
        let on_accent = contrast(Color32::WHITE, p.accent);
        assert!(on_accent >= min, "white on accent is {on_accent:.2}:1");
    }

    #[test]
    fn text_colours_reach_4_5_to_1_on_every_surface() {
        check_text_contrast(&LIGHT, 4.5);
    }

    // High contrast: text 7:1, and every outline 3:1 against what it sits on, so the edges of
    // controls, panels and the artboard can be seen.
    #[test]
    fn high_contrast_text_reaches_7_to_1_and_outlines_3_to_1() {
        let p = &HIGH_CONTRAST;
        check_text_contrast(p, 7.0);
        for (edge_name, edge) in [
            ("border", p.border),
            ("border_soft", p.border_soft),
            ("edge", p.edge),
            ("control_edge", p.control_edge),
        ] {
            for (bg_name, bg) in [
                ("panel", p.panel),
                ("soft", p.soft),
                ("canvas_bg", p.canvas_bg),
                ("control", p.control),
            ] {
                let c = contrast(edge, bg);
                assert!(c >= 3.0, "{edge_name} on {bg_name} is {c:.2}:1");
            }
        }
    }

    // A button with no frame looks the same focused or not unless it draws the focus ring,
    // so `flat` draws it when Tab reaches the button and not before (WCAG 2.4.7).
    #[test]
    fn flat_button_shows_a_focus_ring_when_focused() {
        use egui_kittest::Harness;

        let mut harness = Harness::new_ui(|ui| {
            flat(ui, egui::Button::new("Undo"));
        });
        let ring = |h: &Harness<'_>| {
            h.output().shapes.iter().any(|c| {
                matches!(&c.shape, egui::Shape::Rect(r)
                    if r.stroke.width == 2.0 && r.stroke.color == accent())
            })
        };
        harness.run();
        assert!(
            !ring(&harness),
            "the ring shows before the button has focus"
        );
        harness.key_press(egui::Key::Tab);
        harness.run();
        assert!(ring(&harness), "no focus ring on the focused flat button");
    }

    // A hand-drawn control is reached by Tab, says what it is, and Space works it.
    #[test]
    fn described_control_is_reachable_named_and_works_by_keyboard() {
        use egui_kittest::kittest::{NodeT, Queryable};
        use egui_kittest::Harness;

        let mut harness = Harness::new_ui_state(
            |ui, on: &mut bool| {
                let (_, resp) =
                    ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
                describe(ui, &resp, egui::Role::CheckBox, "Show grid", Some(*on));
                if resp.clicked() {
                    *on = !*on;
                }
            },
            false,
        );
        harness.run();
        harness.key_press(egui::Key::Tab);
        harness.run();
        let node = harness.get_by_role_and_label(egui::Role::CheckBox, "Show grid");
        assert!(node.is_focused(), "Tab did not reach the control");
        assert_eq!(
            node.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
        harness.key_press(egui::Key::Space);
        harness.run();
        assert!(*harness.state(), "Space did not work the control");
        let node = harness.get_by_role_and_label(egui::Role::CheckBox, "Show grid");
        assert_eq!(
            node.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
    }

    // Without craft-fonts the font comes from egui's defaults; a lookup that found nothing
    // would leave export and icon text without glyphs.
    #[test]
    fn ui_font_has_latin_glyphs_with_or_without_craft_fonts() {
        let font = fontdue::Font::from_bytes(ui_font(), fontdue::FontSettings::default())
            .expect("ui font parses");
        assert!("LabCanvas".chars().all(|c| font.lookup_glyph_index(c) != 0));
    }
}
