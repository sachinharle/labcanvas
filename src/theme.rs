//! Shared colours, fonts and widget styling.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals};

pub const ACCENT: Color32 = Color32::from_rgb(37, 94, 220);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(232, 240, 255);
pub const TEXT: Color32 = Color32::from_rgb(23, 32, 48);
pub const SUBTLE: Color32 = Color32::from_rgb(84, 98, 120);
pub const MUTED: Color32 = Color32::from_rgb(96, 109, 129);
pub const BORDER: Color32 = Color32::from_rgb(226, 232, 243);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(236, 240, 247);
pub const PANEL: Color32 = Color32::from_rgb(255, 255, 255);
pub const CANVAS_BG: Color32 = Color32::from_rgb(238, 241, 246);
pub const SOFT: Color32 = Color32::from_rgb(246, 248, 252);
pub const HOVER: Color32 = Color32::from_rgb(239, 243, 251);
pub const PINK: Color32 = Color32::from_rgb(200, 30, 110);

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
    v.override_text_color = Some(TEXT);
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.faint_bg_color = SOFT;
    v.extreme_bg_color = Color32::from_rgb(252, 253, 255);
    v.selection.bg_fill = ACCENT.gamma_multiply(0.22);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = ACCENT;
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = SOFT;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    v.widgets.inactive.bg_fill = Color32::from_rgb(243, 246, 251);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(243, 246, 251);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.corner_radius = CornerRadius::same(8);

    v.widgets.hovered.bg_fill = HOVER;
    v.widgets.hovered.weak_bg_fill = HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(198, 212, 240));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.corner_radius = CornerRadius::same(8);

    v.widgets.active.bg_fill = ACCENT_SOFT;
    v.widgets.active.weak_bg_fill = ACCENT_SOFT;
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.active.corner_radius = CornerRadius::same(8);

    v.widgets.open.bg_fill = HOVER;
    v.widgets.open.weak_bg_fill = HOVER;
    v.widgets.open.bg_stroke = Stroke::new(1.0, BORDER);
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
            .color(if selected { Color32::WHITE } else { TEXT });
    let mut button = egui::Button::new(text)
        .corner_radius(CornerRadius::same(20))
        .min_size(egui::vec2(0.0, 24.0));
    if selected {
        button = button.fill(ACCENT).stroke(Stroke::NONE);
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
    if resp.has_focus() {
        ui.painter().rect_stroke(
            resp.rect.expand(2.0),
            CornerRadius::same(9),
            Stroke::new(2.0, ACCENT),
            egui::StrokeKind::Outside,
        );
    }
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

    // House rule 21: text at least 4.5:1 on every surface it is drawn on. LabCanvas has one,
    // light, theme.
    #[test]
    fn text_colours_reach_4_5_to_1_on_every_surface() {
        let surfaces = [
            ("PANEL", PANEL),
            ("SOFT", SOFT),
            ("CANVAS_BG", CANVAS_BG),
            ("HOVER", HOVER),
            ("ACCENT_SOFT", ACCENT_SOFT),
        ];
        for (fg_name, fg) in [
            ("TEXT", TEXT),
            ("SUBTLE", SUBTLE),
            ("MUTED", MUTED),
            ("ACCENT", ACCENT),
            ("PINK", PINK),
        ] {
            for (bg_name, bg) in surfaces {
                let c = contrast(fg, bg);
                assert!(c >= 4.5, "{fg_name} on {bg_name} is {c:.2}:1");
            }
        }
        let on_accent = contrast(Color32::WHITE, ACCENT);
        assert!(on_accent >= 4.5, "white on ACCENT is {on_accent:.2}:1");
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
