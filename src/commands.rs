//! Registered commands: every change the panels, the canvas and the automation interface make to a
//! figure (house rule 14).
//!
//! A [`Command`] is plain data, serialised as JSON with a `"command"` tag, so the GUI, the CLI and
//! the MCP server run the same edits through [`apply`]. A command that cannot be done returns an
//! error and leaves the figure unchanged; nothing is skipped silently (house rule 15).

use serde::{Deserialize, Deserializer, Serialize};

use crate::model::{self, Align, ArrowHeads, Doc, Item, ItemKind, Rgb};

/// One change to a figure.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// Replace the figure with an empty page.
    NewCanvas {
        width: f32,
        height: f32,
        #[serde(default = "white")]
        background: Rgb,
        #[serde(default)]
        grid: bool,
        #[serde(default)]
        title: Option<String>,
    },
    /// Replace the figure with a built-in template (an index into [`model::template_infos`]).
    LoadTemplate { index: usize },
    /// Change page-level settings; fields left out of `set` keep their value.
    SetFigure { set: FigurePatch },
    /// Add an item on top of the stack. Its `id` is ignored; the new id is returned.
    AddItem { item: Item },
    /// Change one item; fields left out of `set` keep their value.
    UpdateItem { id: u64, set: ItemPatch },
    /// Remove an item.
    RemoveItem { id: u64 },
    /// Copy an item, offset down and to the right, on top of the stack. Returns the copy's id.
    DuplicateItem { id: u64 },
    /// Move an item to a position in the stack, 0 being the bottom; clamped to the stack.
    RestackItem { id: u64, index: usize },
}

/// Page-level settings for [`Command::SetFigure`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FigurePatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Rgb>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snap: Option<bool>,
}

/// Item fields for [`Command::UpdateItem`]. Frame fields apply to every item; the others only to
/// the kinds named on them, and an error names a field that doesn't apply.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ItemPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cx: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cy: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<f32>,
    /// Degrees.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rot: Option<f32>,
    /// 0 to 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    /// Icons: the library key of the artwork.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Text: font size in figure pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,
    /// Text and connectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Rgb>,
    /// Text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    /// Shapes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<Rgb>,
    /// Shapes: an outline colour, or `null` for no outline.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "present")]
    pub stroke: Option<Option<Rgb>>,
    /// Shapes: the outline width; lines: the line width.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f32>,
    /// Shapes: the corner radius.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    /// Connectors: the line weight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
    /// Connectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heads: Option<ArrowHeads>,
    /// Connectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dashed: Option<bool>,
    /// Connectors: sideways bow, as a fraction of the length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<f32>,
}

/// A field given in JSON, `null` included, is `Some`; a field left out is `None`.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

fn white() -> Rgb {
    [255, 255, 255]
}

/// What a command did that its caller may need.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// The id of the item the command created, if it created one.
    pub created: Option<u64>,
    /// Whether the command replaced the whole figure.
    pub replaced: bool,
}

/// The command names and what each does, for help text and the automation interface.
pub const REGISTRY: &[(&str, &str)] = &[
    (
        "new_canvas",
        "Replace the figure with an empty page: width, height, background, grid, title.",
    ),
    (
        "load_template",
        "Replace the figure with a built-in template: index.",
    ),
    (
        "set_figure",
        "Change page settings: title, width, height, background, grid, snap.",
    ),
    (
        "add_item",
        "Add an item (icon, text, shape or connector) on top: item.",
    ),
    (
        "update_item",
        "Change an item's frame, opacity or style: id and the fields to change.",
    ),
    ("remove_item", "Remove an item: id."),
    ("duplicate_item", "Copy an item on top of the stack: id."),
    (
        "restack_item",
        "Move an item in the stack, 0 being the bottom: id, index.",
    ),
];

/// The smallest page side, in figure pixels.
const MIN_PAGE: f32 = 120.0;
/// The largest page side, so an export stays within memory.
const MAX_PAGE: f32 = 8000.0;

/// Run one command on a figure. On error the figure is unchanged.
pub fn apply(doc: &mut Doc, cmd: &Command) -> Result<Applied, String> {
    match cmd {
        Command::NewCanvas {
            width,
            height,
            background,
            grid,
            title,
        } => {
            let mut fresh = Doc::blank_canvas(
                page(*width, "width")?,
                page(*height, "height")?,
                *background,
            );
            fresh.grid = *grid;
            if let Some(t) = title {
                fresh.title = t.clone();
            }
            *doc = fresh;
            Ok(Applied {
                created: None,
                replaced: true,
            })
        }
        Command::LoadTemplate { index } => {
            let count = model::template_infos().len();
            if *index >= count {
                return Err(format!("no template {index}; there are {count}, from 0"));
            }
            *doc = model::template(*index);
            Ok(Applied {
                created: None,
                replaced: true,
            })
        }
        Command::SetFigure { set: p } => {
            let width = p.width.map(|w| page(w, "width")).transpose()?;
            let height = p.height.map(|h| page(h, "height")).transpose()?;
            if let Some(t) = &p.title {
                doc.title = t.clone();
            }
            if let Some(w) = width {
                doc.width = w;
            }
            if let Some(h) = height {
                doc.height = h;
            }
            if let Some(bg) = p.background {
                doc.bg = bg;
            }
            if let Some(g) = p.grid {
                doc.grid = g;
            }
            if let Some(s) = p.snap {
                doc.snap = s;
            }
            Ok(Applied::default())
        }
        Command::AddItem { item } => {
            check_frame(item.cx, item.cy, item.w, item.h, item.rot)?;
            let id = doc.push(item.clone());
            Ok(Applied {
                created: Some(id),
                replaced: false,
            })
        }
        Command::UpdateItem { id, set: patch } => {
            let item = doc.find(*id).ok_or_else(|| no_item(*id))?;
            let mut next = item.clone();
            patch_item(&mut next, patch)?;
            check_frame(next.cx, next.cy, next.w, next.h, next.rot)?;
            if let Some(slot) = doc.find_mut(*id) {
                *slot = next;
            }
            Ok(Applied::default())
        }
        Command::RemoveItem { id } => {
            if doc.remove(*id) {
                Ok(Applied::default())
            } else {
                Err(no_item(*id))
            }
        }
        Command::DuplicateItem { id } => {
            let mut copy = doc.find(*id).cloned().ok_or_else(|| no_item(*id))?;
            copy.cx += 22.0;
            copy.cy += 22.0;
            let new_id = doc.push(copy);
            Ok(Applied {
                created: Some(new_id),
                replaced: false,
            })
        }
        Command::RestackItem { id, index } => {
            let from = doc
                .items
                .iter()
                .position(|i| i.id == *id)
                .ok_or_else(|| no_item(*id))?;
            let to = (*index).min(doc.items.len().saturating_sub(1));
            let item = doc.items.remove(from);
            doc.items.insert(to, item);
            Ok(Applied::default())
        }
    }
}

fn no_item(id: u64) -> String {
    format!("no item with id {id}")
}

fn page(v: f32, what: &str) -> Result<f32, String> {
    if !v.is_finite() {
        return Err(format!("page {what} must be a number"));
    }
    Ok(v.clamp(MIN_PAGE, MAX_PAGE))
}

fn check_frame(cx: f32, cy: f32, w: f32, h: f32, rot: f32) -> Result<(), String> {
    if [cx, cy, w, h, rot].iter().all(|v| v.is_finite()) && w >= 0.0 && h >= 0.0 {
        Ok(())
    } else {
        Err("an item's position, size and angle must be numbers, with size 0 or more".into())
    }
}

/// The item's kind as the commands name it, for messages.
fn kind_name(kind: &ItemKind) -> &'static str {
    match kind {
        ItemKind::Icon { .. } => "icon",
        ItemKind::Text { .. } => "text item",
        ItemKind::Shape { .. } => "shape",
        ItemKind::Arrow { .. } => "connector",
    }
}

fn patch_item(item: &mut Item, p: &ItemPatch) -> Result<(), String> {
    let frame = [p.cx, p.cy, p.w, p.h, p.rot];
    for (slot, v) in [
        &mut item.cx,
        &mut item.cy,
        &mut item.w,
        &mut item.h,
        &mut item.rot,
    ]
    .into_iter()
    .zip(frame)
    {
        if let Some(v) = v {
            *slot = v;
        }
    }
    if let Some(o) = p.opacity {
        if !(0.0..=1.0).contains(&o) {
            return Err("opacity must be between 0 and 1".into());
        }
        item.opacity = o;
    }
    let kind_name = kind_name(&item.kind);
    let check = |field: &str, given: bool, allowed: bool| -> Result<(), String> {
        if given && !allowed {
            Err(format!("`{field}` doesn't apply to a {kind_name}"))
        } else {
            Ok(())
        }
    };
    let is_icon = matches!(item.kind, ItemKind::Icon { .. });
    let is_text = matches!(item.kind, ItemKind::Text { .. });
    let is_shape = matches!(item.kind, ItemKind::Shape { .. });
    let is_arrow = matches!(item.kind, ItemKind::Arrow { .. });
    check("icon", p.icon.is_some(), is_icon)?;
    check("text", p.text.is_some(), is_text)?;
    check("size", p.size.is_some(), is_text)?;
    check("align", p.align.is_some(), is_text)?;
    check("color", p.color.is_some(), is_text || is_arrow)?;
    check("fill", p.fill.is_some(), is_shape)?;
    check("stroke", p.stroke.is_some(), is_shape)?;
    check("stroke_width", p.stroke_width.is_some(), is_shape)?;
    check("radius", p.radius.is_some(), is_shape)?;
    check("width", p.width.is_some(), is_arrow)?;
    check("heads", p.heads.is_some(), is_arrow)?;
    check("dashed", p.dashed.is_some(), is_arrow)?;
    check("curve", p.curve.is_some(), is_arrow)?;
    for (name, v) in [
        ("size", p.size),
        ("stroke_width", p.stroke_width),
        ("radius", p.radius),
        ("width", p.width),
        ("curve", p.curve),
    ] {
        if v.is_some_and(|v| !v.is_finite() || (name != "curve" && v < 0.0)) {
            return Err(format!("`{name}` must be a number, 0 or more"));
        }
    }
    match &mut item.kind {
        ItemKind::Icon { icon } => {
            if let Some(key) = &p.icon {
                let key = crate::library::current_key(key);
                if !crate::icon_data::ICONS.iter().any(|d| d.key == key) {
                    return Err(format!("no icon `{key}` in the library"));
                }
                *icon = key.to_string();
            }
        }
        ItemKind::Text {
            text,
            size,
            color,
            align,
        } => {
            set(text, &p.text);
            set(size, &p.size);
            set(color, &p.color);
            set(align, &p.align);
        }
        ItemKind::Shape {
            fill,
            stroke,
            stroke_width,
            radius,
            ..
        } => {
            set(fill, &p.fill);
            set(stroke, &p.stroke);
            set(stroke_width, &p.stroke_width);
            set(radius, &p.radius);
        }
        ItemKind::Arrow {
            color,
            width,
            heads,
            dashed,
            curve,
        } => {
            set(color, &p.color);
            set(width, &p.width);
            set(heads, &p.heads);
            set(dashed, &p.dashed);
            set(curve, &p.curve);
        }
    }
    Ok(())
}

fn set<T: Clone>(slot: &mut T, value: &Option<T>) {
    if let Some(v) = value {
        *slot = v.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ShapeKind;

    fn doc_with_shape() -> (Doc, u64) {
        let mut doc = Doc::blank();
        let id = doc.push(Item::shape(
            ShapeKind::Rect,
            100.0,
            100.0,
            50.0,
            40.0,
            [1, 2, 3],
        ));
        (doc, id)
    }

    #[test]
    fn a_field_for_another_kind_is_refused_and_changes_nothing() {
        let (mut doc, id) = doc_with_shape();
        let before = doc.to_json();
        let cmd = Command::UpdateItem {
            id,
            set: ItemPatch {
                cx: Some(5.0),
                text: Some("hello".into()),
                ..Default::default()
            },
        };
        let err = apply(&mut doc, &cmd).unwrap_err();
        assert!(err.contains("text"));
        assert_eq!(doc.to_json(), before);
    }

    #[test]
    fn duplicate_lands_on_top_with_a_new_id() {
        let (mut doc, id) = doc_with_shape();
        doc.push(Item::shape(
            ShapeKind::Ellipse,
            0.0,
            0.0,
            10.0,
            10.0,
            [0, 0, 0],
        ));
        let made = apply(&mut doc, &Command::DuplicateItem { id })
            .unwrap()
            .created
            .unwrap();
        assert_ne!(made, id);
        assert_eq!(doc.items.last().map(|i| i.id), Some(made));
        assert!(doc.find(made).unwrap().cx > doc.find(id).unwrap().cx);
    }

    #[test]
    fn restack_past_the_top_clamps_to_the_top() {
        let (mut doc, id) = doc_with_shape();
        doc.push(Item::shape(
            ShapeKind::Ellipse,
            0.0,
            0.0,
            10.0,
            10.0,
            [0, 0, 0],
        ));
        apply(&mut doc, &Command::RestackItem { id, index: 99 }).unwrap();
        assert_eq!(doc.items.last().map(|i| i.id), Some(id));
    }

    #[test]
    fn stroke_null_removes_the_outline_and_a_missing_stroke_keeps_it() {
        let (mut doc, id) = doc_with_shape();
        let set: Command = serde_json::from_str(&format!(
            r#"{{"command":"update_item","id":{id},"set":{{"stroke":[9,9,9]}}}}"#
        ))
        .unwrap();
        apply(&mut doc, &set).unwrap();
        let other: Command = serde_json::from_str(&format!(
            r#"{{"command":"update_item","id":{id},"set":{{"fill":[4,4,4]}}}}"#
        ))
        .unwrap();
        apply(&mut doc, &other).unwrap();
        let outline = |doc: &Doc| match &doc.find(id).unwrap().kind {
            ItemKind::Shape { stroke, .. } => *stroke,
            _ => unreachable!(),
        };
        assert!(outline(&doc).is_some());
        let clear: Command = serde_json::from_str(&format!(
            r#"{{"command":"update_item","id":{id},"set":{{"stroke":null}}}}"#
        ))
        .unwrap();
        apply(&mut doc, &clear).unwrap();
        assert!(outline(&doc).is_none());
    }

    #[test]
    fn unknown_fields_in_json_are_refused() {
        let res: Result<Command, _> =
            serde_json::from_str(r#"{"command":"update_item","id":1,"set":{"colour":[0,0,0]}}"#);
        assert!(res.is_err());
    }

    #[test]
    fn page_sizes_are_kept_within_bounds() {
        let mut doc = Doc::blank();
        let cmd = Command::SetFigure {
            set: FigurePatch {
                width: Some(1.0e9),
                height: Some(1.0),
                ..Default::default()
            },
        };
        apply(&mut doc, &cmd).unwrap();
        assert!(doc.width <= MAX_PAGE && doc.height >= MIN_PAGE);
    }
}
