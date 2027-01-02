//! Sketch mode integration for the Part Studio view: routes viewport input
//! to the [`SketchEditor`], renders the sketch toolbar, dimension labels,
//! constraint glyphs, inference icons, inline value entry and tool option
//! boxes, and regenerates synchronously so dragging and drawing feel
//! immediate.

use super::PartStudioView;
use super::value_ink::Value;
use crate::actions::*;
use crate::assets::icon_path;
use crate::os_menu::{OsContextMenuExt as _, OsMenuItem};
use crate::sketch_mode::{ConstraintTool, DropRest, EditOutcome, ExternalSnap, PickList, PressHold, SketchEditor, Tool};
use crate::theme::with_alpha;
use crate::viewport::{Viewport, ViewportEvent};
use glam::{DVec2, DVec3};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Disableable as _, Icon, WindowExt as _, Selectable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::display::{FeatureStatus, PlaneFrame};
use noshape_model::reference::{DatumPlane, FeatureId, Reference};
use noshape_model::regen::RegenOptions;
use noshape_model::sketch_feature::{DimTolerance, SketchData, ToleranceKind};
use noshape_model::sketch_pattern::{CIRCULAR_COUNTS, linear_counts, whole_count};
use noshape_render::{Drawable, Ink, Instance, LineData, PointData};
use noshape_scene::dimension_labels::{LabelPlaces, carrying_labels};
use noshape_scene::view_look;
use noshape_units::{Dim, Quantity};
use std::collections::HashMap;
use std::sync::Arc;

/// NOSHAPE_SNAP_TRACE: log each pointer move's snap in viewport px.
static SNAP_TRACE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("NOSHAPE_SNAP_TRACE").is_some());

actions!(sketch_entry, [SketchEntryTab, SketchEntryBackTab, SketchEntryCancel, SketchHintTab, SketchHintBackTab, SketchDimBoxTab, SketchHelp]);

/// Keys of the on-the-fly value box: Tab (the value with its unit,
/// selected, or the other box), Esc. Alt+arrows do nothing (live).
pub(super) fn entry_key_bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("tab", SketchEntryTab, Some("SketchEntry")),
        KeyBinding::new("shift-tab", SketchEntryBackTab, Some("SketchEntry")),
        KeyBinding::new("escape", SketchEntryCancel, Some("SketchEntry")),
        // The dimension box: Tab formats its text (live sketch-edit-feel-1122).
        KeyBinding::new("tab", SketchDimBoxTab, Some("SketchDimBox")),
        KeyBinding::new("shift-tab", SketchDimBoxTab, Some("SketchDimBox")),
        // With no input open (the hints showing): the other hint (live).
        KeyBinding::new("tab", SketchHintTab, Some("Sketch")),
        KeyBinding::new("shift-tab", SketchHintBackTab, Some("Sketch")),
        // F1: help on the current or last sketch tool, in a sketch only (live shortcuts-1123).
        KeyBinding::new("f1", SketchHelp, Some("Sketch")),
    ]
}

/// The guide's sketch section, F1's page before any tool was used.
pub(super) const SKETCH_HELP: &str = "Sketch tools";

static BIND_ENTRY_KEYS: std::sync::Once = std::sync::Once::new();

// The sketch toolbar's groups and their order (shared with the agent API's
// ui_search_tools).
use noshape_ops::tool_search::{SKETCH_CONSTRAINT_TOOLS as CONSTRAINT_TOOLS, SKETCH_DRAW_TOOLS as DRAW_TOOLS, SKETCH_EDIT_TOOLS as EDIT_TOOLS, SKETCH_INSERT_TOOLS as INSERT_TOOLS, SKETCH_USE_TOOLS as USE_TOOLS};

pub(super) use noshape_ops::tool_search::all_sketch_tools;

/// Live Onshape's default two-row S toolbar, in reading order.
pub(super) const SKETCH_SHORTCUT_TOOLS: [Tool; 10] = [Tool::Line, Tool::CornerRect, Tool::CenterRect, Tool::Circle, Tool::Arc3, Tool::Spline, Tool::Point, Tool::Use, Tool::Trim, Tool::Dimension];

thread_local! {
    /// Last tool used from each toolbar group (keyed by the group's first tool).
    static LAST_IN_GROUP: std::cell::RefCell<HashMap<String, Tool>> = std::cell::RefCell::new(HashMap::new());
    /// Insert image's picture while its box is drawn: the pending bytes' address, the picture decoded on load and its
    /// texture once uploaded.
    static IMAGE_PREVIEW: std::cell::RefCell<Option<(usize, noshape_render::ImageData, Option<noshape_render::ImageHandle>)>> = Default::default();
}

/// A text's letter: the region inside it, or its outline.
fn picks_letter(r: &Reference) -> bool {
    match r {
        Reference::SketchRegion { key, .. } => text_letter_glyph(key).is_some(),
        Reference::SketchEntity { entity, .. } => noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(*entity)).is_some(),
        _ => false,
    }
}

/// A letter of a text: a region bounded by glyph outlines only. One of its glyphs stands for the text (live text23-delete:
/// a click inside a letter selects the text).
pub(super) fn text_letter_glyph(key: &[u32]) -> Option<noshape_sketch::EntityId> {
    let ents = key.get(1..).filter(|k| !k.is_empty())?;
    let glyph = |k: &u32| noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(k >> 1)).is_some();
    ents.iter().all(glyph).then(|| noshape_sketch::EntityId(ents[0] >> 1))
}

/// A sketch copied with the feature menu's Copy sketch, as the sketch-entity clipboard a Ctrl+V in an open sketch pastes
/// (live ev1212-sketch-copy-paste-new-sketch s23: its curves at the pointer, selected, the Transform tool on).
fn copied_sketch_clip(text: &str) -> Option<String> {
    let mut v = noshape_model::deep_names::read_json::<serde_json::Value>(text.as_bytes()).ok()?;
    let features = serde_json::from_value::<Vec<noshape_model::partstudio::Feature>>(v.get_mut("noshape_features")?.take()).ok()?;
    features.iter().find_map(|f| match f.params.get("sketch") {
        Some(noshape_model::ParamValue::Sketch(d)) if f.type_id == "sketch" => noshape_scene::sketch_mode::clip_of_sketch(d),
        _ => None,
    })
}

/// An edit that took `before` past `max` characters, as a `maxlength` field takes it: only the start of the inserted
/// text that fits, the caret (a byte offset) after it. None when it fits.
fn cap_insert(before: &str, after: &str, max: usize) -> Option<(String, usize)> {
    let a: Vec<char> = after.chars().collect();
    if a.len() <= max {
        return None;
    }
    let b: Vec<char> = before.chars().collect();
    let pre = b.iter().zip(&a).take_while(|(x, y)| x == y).count();
    let suf = b[pre..].iter().rev().zip(a[pre..].iter().rev()).take_while(|(x, y)| x == y).count();
    let inserted = &a[pre..a.len() - suf];
    let fit = max.saturating_sub(pre + suf).min(inserted.len());
    let head: String = a[..pre].iter().chain(&inserted[..fit]).collect();
    let caret = head.len();
    let kept: String = head.chars().chain(a[a.len() - suf..].iter().copied()).take(max).collect();
    let caret = caret.min(kept.len());
    Some((kept, caret))
}

fn remember_group_tool(tool: Tool) {
    for g in DRAW_TOOLS.iter().chain(USE_TOOLS).chain(EDIT_TOOLS).chain(INSERT_TOOLS) {
        if g.len() > 1 && g.contains(&tool) {
            LAST_IN_GROUP.with(|m| m.borrow_mut().insert(format!("{:?}", g[0]), tool));
        }
    }
}

/// Search tools' highlight on a sketch toolbar button, named `search-lit:<name>` for the tests.
fn search_lit(button: Button, lit: bool, name: String) -> Button {
    if !lit {
        return button;
    }
    crate::ui::search_highlight(button).debug_selector(move || format!("search-lit:{name}"))
}

/// The point of segment `a`–`b` nearest `p`.
fn closest_on_segment(p: DVec2, a: DVec2, b: DVec2) -> DVec2 {
    let ab = b - a;
    let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    a + ab * t
}

/// Whether `p` is in the triangle `t`, either way round.
fn in_triangle(p: DVec2, t: &[DVec2; 3]) -> bool {
    let side = |a: DVec2, b: DVec2| (b - a).perp_dot(p - a);
    let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
    s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
}

/// What [`area_seen_between`] weighs: half a line's width (px), the pixels' place in the pointer's, how much an area's
/// width counts beside its distance.
struct SeenBetween { half_line: f64, sampled: DVec2, width_counts: f64 }

/// A sketch's regions (fitted to live hm1226-strip-region and hm1224-thinmass).
const REGIONS_SEEN: SeenBetween = SeenBetween { half_line: 1.5, sampled: DVec2::new(0.0, 0.25), width_counts: 1.0 };
/// The faces beside a thin one, the nearest nearly always (live hm1226-strip-face to -strip-face3).
const FACES_SEEN: SeenBetween = SeenBetween { half_line: 1.26, sampled: DVec2::new(0.16, 0.4), width_counts: 0.2 };

/// Which area a pick at `at` (px) takes between `lines` drawn over the areas, as live: of the areas with pixels in the
/// 11 px square round the pointer that no line covers, the nearest and widest. `area` gives a point's.
fn area_seen_between<A: std::marker::Copy + PartialEq>(rule: &SeenBetween, lines: &[[DVec2; 2]], at: DVec2, area: impl Fn(DVec2) -> Option<A>) -> Option<A> {
    const REACH: i32 = 5;
    let origin = at.floor() + rule.sampled;
    // (An area, its pixels, the nearest one's distance.)
    let mut seen: Vec<(A, u32, f64)> = Vec::new();
    for dy in -REACH..=REACH {
        for dx in -REACH..=REACH {
            let step = DVec2::new(f64::from(dx), f64::from(dy));
            let q = origin + step;
            if lines.iter().any(|l| closest_on_segment(q, l[0], l[1]).distance(q) < rule.half_line) {
                continue;
            }
            let Some(k) = area(q) else { continue };
            match seen.iter_mut().find(|s| s.0 == k) {
                Some(s) => (s.1, s.2) = (s.1 + 1, s.2.min(step.length())),
                None => seen.push((k, 1, step.length())),
            }
        }
    }
    let score = |s: &(A, u32, f64)| (1.0 + s.2 / (f64::from(REACH) * std::f64::consts::SQRT_2)) * (1.0 - rule.width_counts * f64::from(s.1) / f64::from((2 * REACH + 1).pow(2)));
    seen.iter().min_by(|a, b| score(a).total_cmp(&score(b))).map(|s| s.0)
}

/// How wide (px) a strip is at `at`, square to the nearest of `lines`, its edges: between the two that run along it there.
/// `inside`: whether a point is the strip's. None: no strip.
fn strip_width(lines: &[[DVec2; 2]], at: DVec2, inside: impl Fn(DVec2) -> bool) -> Option<f64> {
    // (The pointer's pixel may be the strip's a little outside it.)
    const BESIDE: f64 = 1.0;
    let off = |l: &[DVec2; 2]| closest_on_segment(at, l[0], l[1]).distance(at);
    // (An edge seen end on is a point.)
    let drawn = || lines.iter().filter(|l| l[0].distance(l[1]) > 1e-3);
    let nearest = drawn().min_by(|a, b| off(a).total_cmp(&off(b)))?;
    let along = (nearest[1] - nearest[0]).normalize();
    let across = along.perp();
    let mut crossed: Vec<f64> = drawn()
        .filter(|l| (l[1] - l[0]).normalize().dot(along).abs() > 0.9)
        .filter_map(|l| {
            let (a, b) = (l[0] - at, l[1] - at);
            let (from, to) = (a.dot(along), b.dot(along));
            (from * to <= 0.0).then(|| a.lerp(b, from / (from - to)).dot(across))
        })
        .collect();
    crossed.sort_by(f64::total_cmp);
    let away = |w: &[f64]| w[0].max(-w[1]).max(0.0);
    crossed.windows(2)
        .filter(|w| away(w) <= BESIDE && w[1] - w[0] > 0.1 && inside(at + across * (w[0] + w[1]) / 2.0))
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .map(|w| w[1] - w[0])
}

fn group_face(group: &[Tool]) -> Tool {
    LAST_IN_GROUP.with(|m| m.borrow().get(&format!("{:?}", group[0])).copied()).unwrap_or(group[0])
}

/// View-side state of the sketch editor (GPUI input entities), stored in
/// [`SketchEditor::ui`] so it lives exactly as long as the sketch session.
#[derive(Default)]
pub(super) struct SketchUi {
    /// Input of the active on-the-fly dimension box (while typing).
    otf_input: Option<(Entity<InputState>, Subscription)>,
    /// Its text was refused on Enter: live's hover text for why; the box drawn invalid until the next Enter (live
    /// value-box-look-1123).
    otf_error: Option<String>,
    opts: HashMap<&'static str, Entity<InputState>>,
    opt_subs: Vec<Subscription>,
    /// The Text dialog's field: a textarea, Enter types a new line (live sketch-tools-1123 text.md).
    text_area: Option<(Entity<TextareaState>, Subscription)>,
    text_dialog_focused: bool,
    /// Constraint manager panel state (`None`: closed).
    cm: Option<ConstraintManager>,
    /// Profile inspector open, and the focused issue.
    pi: Option<usize>,
    /// Bezier whose degree is being edited.
    degree_edit: Option<(noshape_sketch::EntityId, Entity<InputState>, Subscription)>,
    /// Distance box of the pending offset.
    offset_input: Option<(Entity<InputState>, Subscription)>,
    /// Its text doesn't evaluate to a distance: drawn red (live).
    offset_invalid: bool,
    /// Open pattern glyph menu: pattern id and viewport position.
    pub(super) pattern_menu: Option<(u32, f32, f32)>,
    /// Dimension whose tolerance panel is open.
    tol_open: Option<noshape_sketch::ConstraintId>,
    /// Hover reference the Use preview was computed for.
    use_preview_for: Option<Reference>,
    /// Open dimension context menu: constraint and viewport position.
    pub(super) dim_menu: Option<(noshape_sketch::ConstraintId, f32, f32)>,
    /// The dimension whose label (in the frame) the pointer is over.
    label_hover: Option<noshape_sketch::ConstraintId>,
    /// The dimension whose dimension or extension line the pointer is on.
    dim_line_hover: Option<noshape_sketch::ConstraintId>,
    /// Pattern instance-count label being typed into (`3x`).
    count_edit: Option<(crate::sketch_mode::PatternHandle, Entity<InputState>, Subscription)>,
    /// The Transform value box open when the canvas was pressed: an empty click gives it the focus back.
    xf_box_at_press: Option<crate::sketch_mode::PatternHandle>,
    /// The pattern label a click selected (orange, as a dimension's; live: a double-click opens it).
    pattern_label_picked: Option<crate::sketch_mode::PatternHandle>,
    /// The count entered in `count_edit` was refused: the box stays open, drawn invalid, until the next Enter.
    count_invalid: bool,
    /// The finished pattern whose label `count_edit` types into (no pattern tool on).
    finished_edit: Option<u32>,
    /// The dimension box's `#` variable autofill list (live, qa4
    /// DIM-AUTOCOMPLETE: "(x) #var 10 mm", then "(x) New variable…").
    dim_completion: Option<crate::var_complete::VarCompletion>,
    /// A pattern's spacing box's autofill list (live sk38-linear-spacing-edit-later s46: "mm", "max(", "min(").
    count_completion: Option<crate::var_complete::VarCompletion>,
    /// Insert DXF or DWG / Insert image: the select-item dialog, and the
    /// DXF or DWG picked for its ✓.
    insert_panel: Option<(Entity<crate::select_item::SelectItemPanel>, Subscription)>,
    insert_pick: Option<String>,
}

/// Constraint manager filters and list state.
#[derive(Default)]
pub(super) struct ConstraintManager {
    auto_select: bool,
    types: std::collections::BTreeSet<&'static str>,
    /// "Internal" / "External".
    modes: std::collections::BTreeSet<&'static str>,
    /// "Driven" / "Solved" / "Errors".
    status: std::collections::BTreeSet<&'static str>,
    by_entity: bool,
    removed: std::collections::HashSet<u32>,
    collapsed: bool,
}

/// The Constraint manager's Type filters, in live's order with their icons
/// (sk-tool-profile-inspector-and-constraint-manager, live 1715).
const CM_TYPES: [(&str, &str); 22] = [
    ("Coincident", "coincident"),
    ("Concentric", "concentric"),
    ("Parallel", "parallel"),
    ("Tangent", "tangent"),
    ("Horizontal", "horizontal"),
    ("Vertical", "vertical"),
    ("Perpendicular", "perpendicular"),
    ("Equal", "equal"),
    ("Midpoint", "midpoint"),
    ("Normal", "normal"),
    ("Pierce", "pierce"),
    ("Symmetric", "symmetric"),
    ("Fix", "fix"),
    ("Curvature", "curvature"),
    ("Flow", "flow"),
    ("Quadrant", "quadrant"),
    ("Intersection", "intersection"),
    ("Offset", "offset"),
    ("Linear pattern", "sketch-linear-pattern"),
    ("Circular pattern", "sketch-circular-pattern"),
    ("Projected", "use"),
    ("Dimension", "dimension"),
];
/// A redraw once a hover just begun has lasted [`POINT_PASS`] (a point's row shows then).
fn redraw_after_point_pass(cx: &mut Context<PartStudioView>) {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(POINT_PASS + std::time::Duration::from_millis(5)).await;
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
}

/// Left entities' glyphs linger (`ui.glyph_linger`, each for its own [`GLYPH_LINGER`] on the app's clock, so a test
/// drives it); this timer redraws as each one ends and stops after the last (nothing else may draw then).
fn glyph_linger_redraw(cx: &mut Context<PartStudioView>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            let next = this.update(cx, |this, cx| {
                let now = cx.background_executor().now();
                let before = this.ui.glyph_linger.len();
                this.ui.glyph_linger.retain(|(_, t)| now.saturating_duration_since(*t) < GLYPH_LINGER);
                if this.ui.glyph_linger.len() != before {
                    cx.notify();
                }
                let next = this.ui.glyph_linger.iter().map(|(_, t)| (*t + GLYPH_LINGER).saturating_duration_since(now)).min();
                if next.is_none() {
                    this.ui.glyph_linger_task = None;
                    cx.notify();
                }
                next
            });
            let Ok(Some(wait)) = next else { break };
            cx.background_executor().timer(wait + std::time::Duration::from_millis(5)).await;
        }
    })
}

/// The line being drawn's length in the sketch plane: cap height (px) and colour (live sk/inference-*-at: small, the
/// rubber band's light blue).
const PREVIEW_TEXT_PX: f64 = 9.0;
/// How near a dimension's line the pointer hovers it, in px.
const DIM_LINE_REACH_PX: f64 = 4.0;
/// Half the side of the square with no tool on that a curve lights in.
const SELECT_SQUARE_PX: f64 = 5.6;
/// A line's active on-the-fly box in the sketch plane: 24 px high, 5 px side padding, 1 px border and 14 px text in
/// `#788188` on white at 80 % (live workflow 05: (235,241,245) over the face's (155,187,206)).
const OTF_BOX_TEXT_PX: f64 = PREVIEW_TEXT_PX * 14.0 / 13.0;
const OTF_BOX_FILL_ALPHA: f32 = 0.8;
/// A point of another shown sketch, picked by a Select click in a sketch (a shown sketch point's ~10 px hover disc).
const OTHER_SKETCH_POINT_REACH_PX: f64 = 5.0;
const OTHER_SKETCH_CURVE_REACH_PX: f64 = 6.0;
/// A constraint glyph's box and icon colours (live bundle tokens, live-exploration §1.9): white, hovered #fcda7f,
/// selected #fab601; blue tints for external references; red boxes with white icons for conflicts. No outline. Selected
/// wins over hovered.
#[cfg(test)]
fn constraint_glyph_colors(conflict: bool, external: bool, selected: bool, hovered: bool) -> (u32, u32) {
    let look = view_look::tile(conflict, external, selected, hovered);
    (look.fill, look.ink)
}

/// How far the middle of a curve's row of `n` constraint tiles stands from the curve, `(nx, ny)` the way there: at least
/// 10 px between them at any count (live constraint-glyphs-1209, live2 hm1225-slottiles2: 23.5 to 60.9 px, to 0.1).
fn row_off(n: f32, nx: f32, ny: f32) -> f32 {
    10.0 + 10.0 * n * nx.abs() + 10.0 * ny.abs()
}

/// The box of a constraint's tile.
fn tile_box<T: Styled>(tile: T, look: &view_look::TileLook) -> T {
    let tile = tile.bg(gpui_kit::rgb_static(look.fill)).rounded(px(look.radius));
    match look.edge {
        Some(edge) => tile.border_1().border_color(gpui_kit::rgb_static(edge)),
        None => tile,
    }
}

/// The clear margin round a constraint glyph's 20 px tile that still hovers it, to the pointer's pixel centre: 5 px
/// above, left of and below the tile's pixels, a little less right; once lit 5 all round, no more (live2 sktools-1118: lit to
/// 14 px from its centre; hm1227-sk-dimtile s96: lit 24 px right of the tile's left edge; te150-trim-middle: off at 25;
/// te150e-t7: lit 5 px above the tile; ev1215-zprobe-perp-c:
/// lit 5 px under it coming from the right, a slide holds it there, not 6).
const GLYPH_MARGIN: f32 = 5.0;
/// A constraint's tile, and the lines that lead from it: down from it, beside it, and from its corner.
const GLYPH_TILE: f32 = 20.0;
const HANGING_LEADER: f32 = 14.0;
const SIDE_LEADER: f32 = 10.0;
const CORNER_LEADER: (f32, f32) = (7.0, 6.0);

/// Whether the tile standing at `from` covers `v` along one axis, on the whole pixels it is drawn on.
fn tile_covers(from: f32, v: f32) -> bool {
    (from.floor()..from.floor() + GLYPH_TILE).contains(&v)
}

/// How long a left entity's glyphs stay shown after its orange goes, so the pointer can reach them (live2 feel-1417:
/// 0.4–0.7 s).
const GLYPH_LINGER: std::time::Duration = std::time::Duration::from_millis(550);
/// A point hovered for less than this was passed over: no row (live2 POINT-ROW-DELAY: third frame, 120-197 ms,
/// median ~134).
const POINT_PASS: std::time::Duration = std::time::Duration::from_millis(134);
const CM_MODES: [(&str, &str); 3] = [("Internal", "cm-internal"), ("External", "cm-external"), ("In context", "cm-in-context")];
const CM_STATUS: [(&str, &str); 3] = [("Driven", "cm-driven"), ("Solved", "cm-solved"), ("Errors", "cm-errors")];

/// A constraint's Type filter in the Constraint manager: dimensions are one
/// type, a Collinear is a Coincident between lines.
fn cm_type(c: &noshape_sketch::Constraint) -> &'static str {
    match c.kind {
        _ if c.is_dimension() => "Dimension",
        noshape_sketch::ConstraintKind::Collinear { .. } => "Coincident",
        _ => c.kind.name(),
    }
}

/// Live's 220 px tool dialog (Profile inspector, Constraint manager): the
/// feature dialog's frame and 29 px header with a title and a grey ✕.
fn diag_dialog(id: &'static str, title: &'static str, on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    v_flex()
        .id(id)
        .absolute()
        .occlude()
        .bg(noshape_ui::form_fill())
        .map(|d| noshape_ui::narrow_form(d, noshape_ui::card_width(220.)))
        .text_color(noshape_ui::role::text_primary())
        .child(
            noshape_ui::narrow_header()
                .child(noshape_ui::form_title(div()).child(title))
                .child(div().id(SharedString::from(format!("{id}-close"))).map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(icon_px("close", 13.0, noshape_ui::role::text_mark()))).on_click(on_close)),
        )
}

/// A sketch dimension's tolerances, as its menu lists them.
const TOLERANCES: [(ToleranceKind, &str); 7] = [
    (ToleranceKind::None, "No tolerance"),
    (ToleranceKind::Symmetrical, "Symmetrical"),
    (ToleranceKind::Deviation, "Deviation"),
    (ToleranceKind::Limits, "Limits"),
    (ToleranceKind::Min, "Min"),
    (ToleranceKind::Max, "Max"),
    (ToleranceKind::Basic, "Basic"),
];

/// A sketch dimension's tolerance and precision: a card of settings under its value.
fn tolerance_card(cid: noshape_sketch::ConstraintId, tol: DimTolerance, fields: [&Entity<InputState>; 2], view: Entity<PartStudioView>) -> AnyElement {
    let of = view.clone();
    let kinds = TOLERANCES.iter().map(|t| t.1.to_string()).collect();
    let kind = crate::os_ui::select_field("sk-tol-kind", kinds, TOLERANCES.iter().position(|t| t.0 == tol.kind).unwrap_or(0), move |i, window, cx| {
        of.update(cx, |this, cx| this.set_tolerance(cid, window, cx, |t| t.kind = TOLERANCES[i].0));
    });
    let decimals = std::iter::once("Workspace precision".to_string()).chain((0..=6).map(|n| format!("{:.n$}", 0.0))).collect();
    let precision = crate::os_ui::select_field("sk-tol-prec", decimals, tol.precision.map_or(0, |n| usize::from(n) + 1), move |i, window, cx| {
        view.update(cx, |this, cx| this.set_tolerance(cid, window, cx, |t| t.precision = i.checked_sub(1).map(|n| n as u8)));
    });
    let names: &[&'static str] = match tol.kind {
        ToleranceKind::Symmetrical => &["±"],
        ToleranceKind::Deviation | ToleranceKind::Limits => &["Upper", "Lower"],
        _ => &[],
    };
    let values = names.iter().zip(fields).map(|(name, st)| crate::os_ui::param_row(*name, crate::os_ui::input_h(Input::new(st).appearance(false).px(noshape_ui::typed_side(3.)), 24.)));
    noshape_ui::narrow_form(v_flex(), noshape_ui::t().dimension.width - 2. * noshape_ui::side_room(0.))
        .occlude()
        .bg(noshape_ui::form_fill())
        .pb(px(noshape_ui::side_room(0.)))
        .child(crate::os_ui::param_row("Tolerance", kind))
        .children(values)
        .child(crate::os_ui::param_row("Precision", precision))
        .into_any_element()
}

/// The dialogs' ? in the bottom right corner.
fn diag_help(topic: &'static str) -> Div {
    let sign = crate::ui::help_sign(topic, 15.6, noshape_ui::role::icon_help());
    if noshape_ui::floating() { noshape_ui::padded_help(4., 0.).child(sign) } else { h_flex().justify_end().px(noshape_ui::spaced(4.)).pb(noshape_ui::spaced(4.)).child(sign) }
}

/// Display name of a sketch entity in the constraint manager ("Line 4").
fn entity_name(sk: &noshape_sketch::Sketch, e: noshape_sketch::EntityId) -> String {
    use noshape_sketch::EntityKind as K;
    let k = match sk.kind(e) {
        Some(K::Point) => "Point",
        Some(K::Line) => "Line",
        Some(K::Circle) => "Circle",
        Some(K::Arc) => "Arc",
        Some(K::Ellipse) => "Ellipse",
        Some(K::EllipticalArc) => "Elliptical arc",
        Some(K::BSpline) => "Bezier",
        Some(K::FitSpline) => "Spline",
        Some(K::Conic) => "Conic",
        None => "Entity",
    };
    format!("{k} {}", e.0)
}

/// Configuration parameter id of a sketch dimension.
fn configured_dim_key(cid: noshape_sketch::ConstraintId) -> String {
    noshape_ops::studio::configured_dim_key(cid.0)
}

/// A sketch context menu entry's action on the view.
type SketchMenuAction = Box<dyn Fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)>;

/// Style changes of sketch text from the options box.
#[derive(Clone, Copy)]
enum TextStyle {
    Font(&'static str),
    Bold,
    Italic,
    FlipHorizontal,
    FlipVertical,
}

/// Unit of an on-canvas pattern / transform value (`None`: an instance count).
/// A Transform value box's text (live editing-gaps4): the rotation in degrees ("20 deg"), the scale factor to 8
/// decimals ("1.28916351"; a typed 2 reads "2", live tr170-scale-type). A turn either way reads without a sign (live2
/// hm1220-xfbox c: 15 clockwise "15 deg").
fn transform_value_text(h: crate::sketch_mode::PatternHandle, v: f64, units: &noshape_units::UnitPrefs) -> String {
    use crate::sketch_mode::PatternHandle as H;
    if h == H::Scale {
        let t = format!("{v:.8}");
        return t.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if matches!(h, H::MoveX | H::MoveY) {
        return noshape_units::format_quantity(Quantity::new(v, Dim::LENGTH), units);
    }
    let deg = v.to_degrees().abs();
    if (deg - deg.round()).abs() < 1e-9 { format!("{} deg", deg.round()) } else { format!("{} deg", (deg * 1e4).round() / 1e4) }
}

fn pattern_value_dim(h: crate::sketch_mode::PatternHandle) -> Option<Dim> {
    use crate::sketch_mode::PatternHandle as H;
    match h {
        H::LinearStep | H::LinearSecondStep | H::MoveX | H::MoveY => Some(Dim::LENGTH),
        H::CircularAngle | H::Rotate => Some(Dim::ANGLE),
        H::Scale => Some(Dim::UNITLESS),
        _ => None,
    }
}

/// A constraint tile's icon: in the new look the toolbar's own, and in the tile's ink where that is lit
/// or in conflict.
fn tile_icon(name: &str, look: &view_look::TileLook, plain: bool, cx: &App) -> AnyElement {
    if !view_look::new_look() {
        return icon_px(name, 18.0, gpui_kit::rgb_static(look.ink)).into_any_element();
    }
    const SIDE: f32 = 16.0;
    if plain { crate::assets::icon(name, SIDE, cx) } else { crate::assets::icon_inked(name, SIDE, look.ink, cx) }
}

/// A used curve's own mark on its middle, `lit` with its colour when hovered or picked.
fn used_mark(lit: Option<noshape_theme::Color>) -> Div {
    let new = view_look::new_look();
    let own = &crate::theme::view().sketch_mark;
    match lit {
        Some(c) => div().size(px(view_look::size(12., own.lit))).rounded(noshape_ui::round()).bg(crate::theme::rgba(c)),
        None if new => div()
            .size(px(own.hollow))
            .rounded(noshape_ui::round())
            .border(px(own.ring))
            .border_color(crate::theme::rgba(crate::theme::view().sketch.defined))
            .bg(crate::theme::rgba(crate::theme::view().handle.idle.middle)),
        None => div().size(noshape_ui::dot(9.)).rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(noshape_ui::role::text_strong()).bg(noshape_ui::role::surface_panel()),
    }
}

/// The rounding, in px, of the box behind a dimension's value in the new look: an `sm` item's, as high as it is.
fn value_corner() -> f32 {
    noshape_ui::t().size.sm.radius
}

/// The line from a tile to what it belongs to.
fn leader_ink() -> Rgba {
    crate::theme::rgba(crate::theme::view().sketch_label.leader)
}

fn icon_px(name: &str, size: f32, color: Rgba) -> Icon {
    Icon::empty().path(icon_path(name)).text_color(color).with_size(px(size))
}

/// Tools whose picks of a part's edges and corners make unseen copies in the sketch, which go with the tool when unused.
fn picks_from_the_model(tool: Tool) -> bool {
    matches!(tool, Tool::Dimension | Tool::Constraint(_) | Tool::Offset)
}

impl PartStudioView {
    /// Id of the sketch feature being edited (if the dialog is a sketch).
    /// A Sketch dialog is open with its plane field still empty.
    pub(super) fn sketch_without_plane(&self, cx: &App) -> bool {
        self.edit.as_ref().is_some_and(|e| {
            let d = e.dialog.read(cx);
            d.feature.type_id == "sketch" && d.feature.params.query("sketchPlane").is_empty()
        })
    }

    /// The Sketch dialog's plane field clicked and shown active (sh419-edit-plane-front s4).
    pub(super) fn plane_field_shown(&self, cx: &App) -> bool {
        self.edit.as_ref().is_some_and(|e| {
            let d = e.dialog.read(cx);
            d.feature.type_id == "sketch" && d.plane_shows_focus && d.active_query.as_deref() == Some("sketchPlane")
        })
    }

    pub(super) fn editing_sketch_id(&self, cx: &App) -> Option<FeatureId> {
        let e = self.edit.as_ref()?;
        let d = e.dialog.read(cx);
        (d.feature.type_id == "sketch").then_some(d.feature.id)
    }

    /// Create/update/drop the sketch editor to match the edit session.
    pub(super) fn sync_sketch_editor(&mut self, cx: &mut Context<Self>) {
        let drop_editor = |this: &mut Self, cx: &mut Context<Self>| {
            if let Some(ed) = this.sketch.take() {
                this.doc.update(cx, |d, _| d.sketch_fillet_radius = Some(ed.fillet_radius));
                (this.opts.editing_sketch, this.opts.sketch_plane, this.opts.sketch_normal, this.opts.sketch_dragging) = (None, None, None, false);
                this.viewport.update(cx, |vp, _| vp.tool_captures_left = false);
            }
        };
        let Some(id) = self.editing_sketch_id(cx) else {
            drop_editor(self, cx);
            return;
        };
        BIND_ENTRY_KEYS.call_once(|| cx.bind_keys(entry_key_bindings()));
        let plane = self.edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.query("sketchPlane").first().cloned());
        // Undo past the plane's pick un-picks it (live 1853): the plane-less dialog again.
        if plane.is_none() {
            drop_editor(self, cx);
            return;
        }
        let frame = self.display.sketches.iter().find(|s| s.feature == id).map(|s| s.frame).or(match plane {
            Some(Reference::Plane(DatumPlane::Top)) => Some(PlaneFrame::TOP),
            Some(Reference::Plane(DatumPlane::Front)) => Some(PlaneFrame::FRONT),
            Some(Reference::Plane(DatumPlane::Right)) => Some(PlaneFrame::RIGHT),
            _ => None,
        });
        let Some(frame) = frame else { return };
        match &mut self.sketch {
            Some(ed) if ed.feature == id => {
                // A new sketch plane places the frame again (Onshape
                // `onPlaneChange`).
                if ed.frame != frame {
                    ed.frame = frame;
                    ed.frame_bounds = None;
                }
            }
            _ => {
                if let Some(r) = self.sketch.as_ref().map(|ed| ed.fillet_radius) {
                    self.doc.update(cx, |d, _| d.sketch_fillet_radius = Some(r));
                }
                self.sketch = Some(SketchEditor::new(id, frame));
                if let Some(e) = self.edit.as_mut() {
                    e.sketch_reached = true;
                }
                // A spline from before handle arms gets them, so its handles can be picked and constrained: the
                // draft's starting state (not an undo step), regenerated so the scene has them.
                if let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) {
                    let added = dialog.update(cx, |d, _| d.sketch_data_mut().is_some_and(|data| data.sketch.add_all_handle_arms()));
                    if added {
                        let f = dialog.read(cx).feature.clone();
                        if let Some(e) = &mut self.edit {
                            e.history.rebase(&f);
                        }
                        self.ui.regen_for_arms = true;
                    }
                }
                self.follow_draft_counts(cx);
                // Lines from before it was opened give no Perpendicular until woken (live sk36-trim-rect-top-dims s58).
                let opened_below = self.sketch_data(cx).map(|d| d.sketch.max_entity_id());
                if let Some(ed) = &mut self.sketch {
                    ed.opened_below = opened_below;
                }
                // Its own entities picked outside it are let go: the sketch's selection starts empty (live
                // sk37-construction-circle-diameter s57: no readout).
                self.selection.retain(|r| !matches!(r, Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } if *sketch == id));
                let length = self.doc.read(cx).session.doc.settings.units.length;
                let pending = self.sketch_pending_options.take();
                if let Some(ed) = &mut self.sketch {
                    ed.apply_unit_defaults(length);
                    // Options ticked before the plane was picked.
                    if let Some(o) = pending {
                        ed.set_show_constraints(o.show_constraints);
                        ed.show_expressions = o.show_expressions;
                        ed.show_errors = o.show_errors;
                    }
                    if let Some(r) = self.doc.read(cx).sketch_fillet_radius {
                        ed.fillet_radius = r;
                    }
                }
                // A fresh sketch starts with no tool active (live
                // sketch/00, 01, 44: no toolbar button is down after the
                // plane is picked).
            }
        }
        // (The entering regeneration may have come in before the editor existed: its solve is in the context.)
        self.take_solved_draft(None, cx);
        self.place_sketch_frame(plane.as_ref(), cx);
        self.update_conflicts();
        (self.opts.editing_sketch, self.opts.sketch_plane) = (Some(id), plane);
        self.opts.sketch_normal = self.sketch.as_ref().map(|ed| ed.frame.normal);
        self.viewport.update(cx, |vp, _| vp.tool_captures_left = true);
        // A sketch on the flat: drawn in the flat view (live 2468: it zooms to the flat).
        if let Some(fvp) = self.flat_sketch_vp(cx) {
            fvp.update(cx, |vp, cx| {
                vp.tool_captures_left = true;
                vp.zoom_to_fit(true, cx);
            });
        }
    }

    pub(super) fn leave_sketch(&mut self, cx: &mut Context<Self>) {
        // A solve still running never lands in the next sketch.
        if self.ui.sketch_solve.take().is_some() {
            self.end_pending(self.regen_seq, cx);
        }
        (self.ui.sketch_drag, self.ui.drag_next, self.ui.drag_release) = (None, None, None);
        self.ui.sketch_waiting.clear();
        if let Some(ed) = self.sketch.take() {
            self.ui.last_sketch_frame = Some(ed.frame);
            // What lit in sketch mode goes with it (qa STALE-SKETCH-HOVER: a cancelled sketch's point stayed drawn at its
            // remembered place, a region's outline after ✓); the viewport's next pick lights what is under the pointer.
            self.hover = None;
            (self.ui.hover_pick, self.ui.hover_raw, self.ui.sketch_gpu_hover) = (None, None, None);
            (self.ui.sketch_hover_held_at, self.ui.sketch_hover_kept, self.ui.sketch_hover_held_by_esc, self.ui.sketch_hover_spent) = (None, None, false, None);
            self.doc.update(cx, |d, _| d.sketch_fillet_radius = Some(ed.fillet_radius));
            self.dim_input = None;
            (self.opts.editing_sketch, self.opts.sketch_plane, self.opts.sketch_normal, self.opts.sketch_dragging) = (None, None, None, false);
            // Live: "Sketch could not be solved." and "A constraint must involve something from the sketch." go when
            // the sketch closes.
            if self.message.as_ref().is_some_and(|(_, m)| [crate::sketch_mode::SKETCH_NOT_SOLVED, crate::sketch_mode::CONSTRAINT_NEEDS_SKETCH, crate::sketch_mode::NOTHING_DELETED].contains(&m.as_str())) {
                self.message = None;
            }
            self.ui.not_solved_closed_at = None;
            self.viewport.update(cx, |vp, _| (vp.tool_captures_left, vp.pick_on_move) = (false, false));
            if let Some(f) = &self.flat_view {
                let fvp = f.read(cx).viewport.clone();
                fvp.update(cx, |vp, _| vp.tool_captures_left = false);
                f.update(cx, |v, cx| v.show_sketch_scene(None, cx));
            }
        }
    }

    /// Copy the solver's conflicting constraints into the editor (red glyphs/dims), and show "Sketch could not be
    /// solved." while the edited sketch doesn't solve, clearing it once it does (live errors-1118: the yellow bubble as
    /// an over-constrained sketch opens and after an edit leaves it so; live2 sketch-state (4)).
    pub(super) fn update_conflicts(&mut self) {
        let Some(ed) = &mut self.sketch else { return };
        let f = ed.feature;
        let solved = self.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == f));
        let report = solved.map(|s| &s.report);
        ed.conflicting = report.map(|r| r.conflicting().to_vec()).unwrap_or_default();
        let failed = report.is_some_and(|r| !r.is_solved());
        let shown = self.message.as_ref().is_some_and(|(_, m)| m == crate::sketch_mode::SKETCH_NOT_SOLVED);
        let count = solved.map(|s| s.sketch.constraints().count());
        if self.ui.not_solved_closed_at.is_some() && self.ui.not_solved_closed_at != count {
            self.ui.not_solved_closed_at = None;
        }
        if failed && self.message.is_none() && self.ui.not_solved_closed_at.is_none() {
            self.message = Some((FeatureStatus::Warning, crate::sketch_mode::SKETCH_NOT_SOLVED.into()));
        } else if !failed && shown {
            self.message = None;
        }
    }

    pub(super) fn ui_mut(&mut self) -> Option<&mut SketchUi> {
        let ed = self.sketch.as_mut()?;
        if !ed.ui.as_ref().is_some_and(|u| u.is::<SketchUi>()) {
            ed.ui = Some(Box::new(SketchUi::default()));
        }
        ed.ui.as_mut()?.downcast_mut::<SketchUi>()
    }

    /// A pattern box's open autofill list (`state.list` of the parity suite).
    pub(super) fn count_completion_state(&self, cx: &App) -> Option<serde_json::Value> {
        let units = self.doc.read(cx).session.doc.settings.units;
        let ui = self.ui_ref().filter(|u| u.count_edit.is_some())?;
        ui.count_completion.as_ref().map(|c| c.ui_state(Some((&self.sketch_variables(cx), &units))))
    }

    /// The dimension box's open autofill list (`state.list` of the parity suite).
    pub(super) fn dim_completion_state(&self, cx: &App) -> Option<serde_json::Value> {
        let units = self.doc.read(cx).session.doc.settings.units;
        self.ui_ref()?.dim_completion.as_ref().map(|c| c.ui_state(Some((&self.sketch_variables(cx), &units))))
    }

    /// The sketch's value box (a tool's on-the-fly box, the offset's distance, a pattern's or Transform handle's box)
    /// holding the keyboard (live tr171: a Transform arrow's box keeps it after the drag).
    pub(super) fn focused_value_box<'a>(&'a self, window: &Window, cx: &'a App) -> Option<&'a InputState> {
        let ui = self.ui_ref()?;
        let count = ui.count_edit.as_ref().map(|e| e.1.read(cx));
        [&ui.otf_input, &ui.offset_input].into_iter().flatten().map(|b| b.0.read(cx)).chain(count).find(|s| s.focus_handle(cx).is_focused(window))
    }

    /// A click off the option/value fields leaves them. An open dimension box stays, unfocused, its text formatted, and
    /// the sketch takes its typed value; a reopened dimension's Esc then puts the old one back, a new one's keeps it
    /// (live dim-click-away-1129, all 7 cases). The click goes on to select.
    fn leave_dim_box(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.focus.is_focused(window) {
            window.focus(&self.focus, cx);
        }
        let Some((cid, st)) = self.dim_input.as_ref().map(|(c, st, _)| (*c, st.clone())) else { return };
        if self.ui.dim_box_typed && !self.ui.dim_invalid {
            let reopened = self.sketch.as_ref().is_some_and(|s| s.dim_edit.as_ref().is_some_and(|d| d.constraint == cid && !d.created));
            let before = self.sketch_data(cx);
            let (units, vars, text) = (self.doc.read(cx).session.doc.settings.units, self.sketch_variables(cx), st.read(cx).value().to_string());
            if matches!(self.with_sketch(cx, |ed, data| ed.apply_dimension(data, cid, &text, &units, &vars)), Some(Ok(()))) {
                if reopened && self.ui.dim_restore.as_ref().is_none_or(|(c, _)| *c != cid) {
                    self.ui.dim_restore = before.map(|b| (cid, b));
                }
                self.regen_sync(window, cx);
            }
        }
        if self.dim_input.is_some() {
            self.format_dim_box(cid, &st, window, cx);
        }
    }

    /// The sketch's Insert an image or Insert DXF or DWG picker is open (read as the dialog: live dxf485-insert-fix s9).
    pub(super) fn insert_picker_open(&self) -> bool {
        self.ui_ref().is_some_and(|u| u.insert_panel.is_some())
    }

    /// A pattern tool's count or spacing box is open: live reads no selection until Enter (sk38-*-count-typed s29-s33).
    pub(super) fn pattern_box_open(&self) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.tool.is_pattern() && ed.tool != crate::sketch_mode::Tool::Transform) && self.ui_ref().is_some_and(|u| u.count_edit.is_some())
    }

    pub(super) fn ui_ref(&self) -> Option<&SketchUi> {
        self.sketch.as_ref()?.ui.as_ref()?.downcast_ref::<SketchUi>()
    }

    /// Run `f` with the editor and the draft sketch data.
    /// The drawing tool's acquired point follows the pointer and the hover (scene `track_acquired`); redrawn when it
    /// changes.
    fn track_acquired(&mut self, cx: &mut Context<Self>) {
        let before = self.sketch.as_ref().and_then(|s| s.acquired);
        let after = self.with_sketch(cx, |ed, data| {
            ed.track_acquired(&data.sketch);
            ed.acquired
        });
        if after.is_some_and(|a| a != before) {
            self.refresh_scene(false, cx);
        }
    }

    pub(super) fn with_sketch<R>(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut SketchEditor, &mut SketchData) -> R) -> Option<R> {
        // A dimension solve off the UI thread owns the sketch until it's in (`commit_dimension`).
        if self.ui.sketch_solve.is_some() {
            return None;
        }
        let dialog = self.edit.as_ref()?.dialog.clone();
        // A slow sketch's edits solve without the DOF analysis (its regeneration, off the UI thread, analyzes it).
        let quick = self.sketch_solves_slowly(cx);
        let mut editor = self.sketch.take()?;
        let r = dialog.update(cx, |d, _| {
            d.sketch_data_mut().map(|data| {
                data.sketch.set_quick_solves(quick);
                // (A drag's labels go along at its release, in the editor.)
                let labels = (!editor.geometry_dragging()).then(|| LabelPlaces::of(data));
                let r = f(&mut editor, data);
                if let Some(labels) = labels.filter(|_| !editor.geometry_dragging()) {
                    labels.carry(data);
                }
                data.sketch.set_quick_solves(false);
                r
            })
        });
        self.sketch = Some(editor);
        if let Some(e) = self.edit.as_mut() {
            e.sketch_reached = true;
        }
        r
    }

    /// The workspace units changed from `old`: the open sketch's unitless
    /// dimensions keep their size (`quantity_text::pin_sketch_data`).
    pub(super) fn pin_draft_units(&mut self, old: &noshape_units::UnitPrefs, cx: &mut Context<Self>) {
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        dialog.update(cx, |d, _| {
            if let Some(data) = d.sketch_data_mut() {
                noshape_model::quantity_text::pin_sketch_data(data, old);
            }
        });
    }

    /// A Variable Studio change: the open sketch's dimension expressions take the new values and the draft re-solves
    /// (live qa vars-a s153: the sketch shows the new size as its Part Studio comes back, before OK). True when one
    /// changed.
    pub(super) fn reevaluate_draft_dimensions(&mut self, cx: &mut Context<Self>) -> bool {
        if self.sketch.is_none() {
            return false;
        }
        let followed = self.follow_draft_counts(cx);
        let units = self.doc.read(cx).session.doc.settings.units;
        let vars = self.sketch_variables(cx);
        let changed = self.with_sketch(cx, |_, data| {
            let mut changed = false;
            for (cid, expr) in data.dimension_exprs.clone() {
                let id = noshape_sketch::ConstraintId(cid);
                let Some(c) = data.sketch.constraint(id).filter(|c| c.driving).cloned() else { continue };
                let Ok(q) = noshape_units::evaluate_as(&expr.text, crate::sketch_mode::dim_unit(&c.kind), &units, &vars) else { continue };
                let line_length = matches!(c.kind, noshape_sketch::ConstraintKind::Length { curve, .. } if data.sketch.kind(curve) == Some(noshape_sketch::EntityKind::Line));
                let value = q.value / crate::sketch_mode::dim_display_scale(&c.kind);
                let value = if line_length { value.abs() } else { value };
                if !value.is_finite() || c.value().is_some_and(|v| (v - value).abs() <= 1e-12 * value.abs().max(1.0)) {
                    continue;
                }
                changed |= data.sketch.set_dimension_value(id, value).is_ok();
            }
            if changed {
                data.sketch.solve();
            }
            changed
        });
        followed || changed == Some(true)
    }

    /// The open sketch's patterns take the counts their expressions come to now: no step of the user's. True when one
    /// changed.
    fn follow_draft_counts(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(was) = self.sketch_data(cx).filter(|d| d.patterns.iter().any(|p| p.texts.count.is_some() || p.texts.second_count.is_some())) else { return false };
        let units = self.doc.read(cx).session.doc.settings.units;
        let vars = self.sketch_variables(cx);
        let take = |data: &mut SketchData| carrying_labels(data, |data| data.follow_count_texts(&units, &vars));
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return false };
        let mut now = (*was).clone();
        if !take(&mut now) {
            return false;
        }
        dialog.update(cx, |d, _| {
            if let Some(data) = d.sketch_data_mut() {
                *data = now;
            }
        });
        if let (Some(now), Some(e)) = (self.sketch_data(cx), &mut self.edit) {
            e.history.take_solve(&was, &now, take);
        }
        true
    }

    /// The scene's regions follow a geometry drag starting or ending (their fill hidden while it lasts).
    fn sync_sketch_dragging(&mut self, cx: &mut Context<Self>) {
        let dragging = self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging());
        if self.opts.sketch_dragging != dragging {
            self.opts.sketch_dragging = dragging;
            // The fill is in the built scene (qa FEEL-SKETCH-REGION-FILL-AFTER-DRAG: a refresh left it off after the release).
            self.rebuild_scene(cx);
        }
    }

    /// The open sketch's data, shared with the dialog's draft (every frame of sketch mode reads it: no copy).
    pub(super) fn sketch_data(&self, cx: &App) -> Option<std::sync::Arc<SketchData>> {
        self.edit.as_ref().and_then(|e| e.dialog.read(cx).sketch_data_shared())
    }

    /// Regenerate immediately on the UI thread (sketch edits are cheap: only
    /// the sketch is evaluated, upstream results come from the cache).
    pub(super) fn regen_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Every sketch edit regenerates through here: record it for Ctrl+Z. (An edit before the opening's solve came
        // in: the draft is what the user works on.)
        self.draft_checkpoint(cx);
        // The refusal stays through picks, tools and Escape until an edit goes in (live2 hm1228-sk-ofsarcheld t1 s83:
        // the Offset accepted; hm1224-fixplane s87: a Fix).
        if self.message.as_ref().is_some_and(|(_, m)| m == crate::sketch_mode::CONSTRAINT_NEEDS_SKETCH) {
            self.message = None;
        }
        if let Some(ed) = self.sketch.as_mut() {
            ed.draft_solved = true;
        }
        // A slow sketch (fuzz fz211: its regeneration ~0.4 s) regenerates off the UI thread.
        if self.sketch_solves_slowly(cx) || self.model_still_computes(cx) {
            self.schedule_regen(window, cx);
            return;
        }
        let Some((studio, upto)) = self.effective_studio(cx) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let config = self.current_config(&studio);
        let editing_sketch = self.sketch.as_ref().map(|s| s.feature);
        self.regen_seq += 1;
        let result = {
            let mut regen = self.regen.lock();
            let document_variables = noshape_model::variables::element_variables(&self.doc.read(cx).session.doc, self.tab);
            let derived: Arc<dyn noshape_model::regen::derived::DerivedProvider> = self.doc.read(cx).derived_provider();
            regen.regenerate(&studio, &config, &units, &RegenOptions { upto, editing_sketch, document_variables, derived: Some(derived), ..Default::default() })
        };
        // It supersedes a background run (entering the sketch's): that one's pending state and overlay go with it.
        self.regen_task = None;
        self.pending = None;
        self.pending_timer = None;
        self.context = Some(result.context.clone());
        self.take_solved_draft(Some(&studio), cx);
        self.update_conflicts();
        // Geometry let go is drawn with its fills at once, not built twice.
        self.opts.sketch_dragging = self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging());
        self.apply_display(Arc::new(result.display), window, cx);
        // The profile inspector follows every edit (resolved issues disappear).
        self.update_profile_issues(cx);
    }

    /// The opened sketch's draft takes the geometry the regeneration solved and shows (hat15b's Sketch 1, 1.1 mm off
    /// its stored place after an upstream change: its line lit with the pointer 30 px beside it, a click on it took the
    /// region), once, before any edit; and on every regeneration its dimensions' values, their expressions evaluated
    /// (user 12-17 strong-hook: #inner_width 50 -> 48 mm, the draft kept 50, and its first edit solved the slot's wall
    /// back 2 mm from the one shown: the "50" drawn off it, its corner dark under the pointer). A run of the draft as it
    /// is now gives it its places too: a variable changed with the sketch open moved the curves shown, while the pointer,
    /// the dimensions and the icons stayed with the old ones (user 12-29, a clip's flap).
    /// `input` is the studio the regeneration ran on (none: the one the draft was opened from, before any edit).
    pub(super) fn take_solved_draft(&mut self, input: Option<&noshape_model::partstudio::PartStudio>, cx: &mut Context<Self>) {
        let Some(ed) = self.sketch.as_mut() else { return };
        let Some(solved) = self.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == ed.feature)).cloned() else { return };
        let input = input.and_then(|s| s.features.iter().find(|f| f.id == ed.feature)).and_then(|f| match f.params.get("sketch") {
            Some(noshape_model::ParamValue::Sketch(d)) => Some(d.clone()),
            _ => None,
        });
        let first = !std::mem::replace(&mut ed.draft_solved, true);
        // A value only where the run had the expression and value the draft has now: a run from before a typed edit
        // (still in flight, or with regeneration paused) never takes the typed value back.
        let draft = self.sketch_data(cx);
        let same = |id: noshape_sketch::ConstraintId| match (&input, &draft) {
            (Some(i), Some(d)) => {
                let text = |x: &SketchData| x.dimension_exprs.get(&id.0).map(|e| e.text.clone());
                let value = |x: &SketchData| x.sketch.constraint(id).and_then(|c| c.kind.value());
                text(i).is_some() && text(i) == text(d) && value(i) == value(d)
            }
            _ => input.is_none() && first,
        };
        let stale = |sk: &noshape_sketch::Sketch| {
            sk.constraints().any(|c| c.driving && solved.sketch.constraint(c.id).is_some_and(|s| std::mem::discriminant(&s.kind) == std::mem::discriminant(&c.kind) && s.kind.value() != c.kind.value()))
        };
        let dragging = self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging());
        let of_draft = !dragging && matches!((&input, &draft), (Some(i), Some(d)) if std::sync::Arc::ptr_eq(i, d) || i.sketch.same_content(&d.sketch));
        let behind = draft.as_ref().is_some_and(|d| stale(&d.sketch) || (of_draft && d.sketch.stands_off(&solved.sketch)));
        if !first && !behind {
            return;
        }
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        let take = |data: &mut SketchData| {
            carrying_labels(data, |data| {
                let values = data.sketch.adopt_values_where(&solved.sketch, same);
                let changed = ((first || of_draft) && data.sketch.adopt_geometry(&solved.sketch)) || values;
                // (On opening too: a driven value otherwise stayed the one from before a variable's change.)
                let measured = (first || (changed && of_draft)) && data.sketch.update_driven_dimensions();
                changed || measured
            })
        };
        // (The draft's starting state, as the handle arms: not an undo step.)
        if !dialog.update(cx, |d, _| d.sketch_data_mut().is_some_and(&take)) {
            return;
        }
        let (Some(was), Some(now)) = (&draft, self.sketch_data(cx)) else { return };
        if let Some(e) = &mut self.edit {
            e.history.take_solve(was, &now, take);
        }
    }

    /// A drawing tool's snap onto model geometry uses it: a model edge's centre, the edge itself, a woken edge.
    fn link_external_snaps(&mut self, cx: &mut Context<Self>) {
        // A snap onto a circular model edge's centre uses the circle, the new point concentric with it.
        if let Some(ExternalSnap::Centre { reference, .. }) = self.sketch.as_ref().filter(|s| s.tool.draws()).and_then(|s| s.external_snap.clone())
            && let Some(id) = self.external_entity(&reference, false, true, cx)
            && let Some(ed) = &mut self.sketch
        {
            ed.link_centre_snap(id);
        }
        // A snap onto a model edge links the new point to it.
        if let Some(ExternalSnap::Edge { reference, .. }) = self.sketch.as_ref().filter(|s| s.tool.draws()).and_then(|s| s.external_snap.clone())
            && let Some(id) = self.external_entity(&reference, false, true, cx)
            && let Some(ed) = &mut self.sketch
        {
            ed.link_edge_snap(id);
        }
        // A perpendicular to a woken model edge uses the edge (live sketch-gaps 1c); a place plumb with one woken corner
        // and level with another uses both.
        while let Some(r) = self.sketch.as_ref().filter(|s| s.tool.draws()).and_then(|s| s.needs_woken_edge().cloned())
            && let Some(id) = self.external_entity(&r, false, true, cx)
            && let Some(data) = self.sketch_data(cx)
            && let Some(ed) = &mut self.sketch
        {
            ed.link_woken_edge(&data.sketch, id);
            if ed.needs_woken_edge() == Some(&r) {
                break;
            }
        }
    }

    /// Each piece a trim drag trims is an undo step of its own (live sk28-trim-drag-through-undo s40), not the gesture.
    fn checkpoint_trimmed_pieces(&mut self, cx: &mut Context<Self>) {
        let Some(ed) = &mut self.sketch else { return };
        if !ed.trimming_path() {
            return;
        }
        let pieces = std::mem::take(&mut ed.trimmed_pieces);
        let Some(e) = &mut self.edit else { return };
        let current = e.dialog.read(cx).feature.clone();
        let mut f = current.clone();
        for d in pieces {
            f.params.set("sketch", noshape_model::params::ParamValue::Sketch(std::sync::Arc::new(d)));
            e.history.checkpoint(&f);
        }
        e.history.checkpoint(&current);
    }

    fn apply_outcome(&mut self, out: EditOutcome, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.sketch.as_mut().and_then(|s| s.toast.take()) {
            self.message = Some((noshape_model::display::FeatureStatus::Warning, text));
        }
        // Live's 5 s bubble (text23-move-drag: shown 4.2 s after the press, gone by 6.7 s; tx177-drag: shown at 4.6 s).
        if let Some(text) = self.sketch.as_mut().and_then(|s| s.flash.take()) {
            self.flash_info(text, cx);
        }
        if out.changed {
            self.regen_sync(window, cx);
        } else if out.redraw {
            self.refresh_scene(false, cx);
        }
        cx.notify();
    }

    /// A left entity's glyph row lingers for [`GLYPH_LINGER`], each left one for its own (a row the pointer heads for
    /// stays while another line is crossed on the way).
    fn linger_glyphs(&mut self, e: noshape_sketch::EntityId, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        // A point only passed over leaves no row (live2 hm1219-hovcomb354 a: a walk 8 px by a corner wakes nothing).
        let passed = self.ui.hover_began.is_some_and(|(x, t)| x == e && now.saturating_duration_since(t) < POINT_PASS)
            && self.sketch_data(cx).is_some_and(|d| d.sketch.kind(e) == Some(noshape_sketch::EntityKind::Point));
        if passed {
            self.ui.glyph_row_places.remove(&e);
            return;
        }
        if let Some(ed) = &mut self.sketch {
            ed.glyph_entity = Some((e, std::time::Instant::now()));
        }
        self.ui.glyph_linger.retain(|(x, _)| *x != e);
        self.ui.glyph_linger.push((e, now));
        if self.ui.glyph_linger_task.is_none() {
            self.ui.glyph_linger_task = Some(glyph_linger_redraw(cx));
        }
    }

    /// The constraint glyph drawn under a viewport point, and whether the point is on a glyph row at all (its glyphs'
    /// span, the 2 px gaps between them included).
    /// The glyph whose clear margin (not its tile) the pointer is on: [`GLYPH_MARGIN`] round the tile, its edges
    /// half-open as the wrapper's.
    fn glyph_margin_under(&self, at: DVec2, lit: Option<noshape_sketch::ConstraintId>) -> Option<noshape_sketch::ConstraintId> {
        let (x, y) = (at.x as f32, at.y as f32);
        // Right of the tile a fresh margin ends between two pixels; a held one is whole.
        let within = |b: f32, v: f32, far: f32| b - GLYPH_MARGIN <= v && v < b + 20.0 + far;
        let right = |c| if Some(c) == lit { GLYPH_MARGIN } else { GLYPH_MARGIN - 0.25 };
        let hits: Vec<_> = self.ui.glyph_boxes.iter().filter(|(c, _, bx, by)| within(*bx, x, right(*c)) && within(*by, y, GLYPH_MARGIN)).collect();
        // Overlapping squares: the tile drawn on top inside its own box, else the nearest centre (live
        // constraint-glyphs-1209).
        let on_tile = |bx: f32, by: f32| tile_covers(bx, x) && tile_covers(by, y);
        let off = |bx: f32, by: f32| (bx + 10.0 - x).powi(2) + (by + 10.0 - y).powi(2);
        hits.iter().rev().find(|(_, _, bx, by)| on_tile(*bx, *by)).or_else(|| hits.iter().min_by(|a, b| off(a.2, a.3).total_cmp(&off(b.2, b.3)))).map(|(c, ..)| *c)
    }

    /// The replay's NOSHAPE_UIP_DUMP record at window point `at`: the glyph tiles drawn (constraint, entity, top-left),
    /// the glyph on or in its margin under `at`, the sketch's and graphics' hovers and selections, the inference.
    pub fn ui_pick_dump(&self, at: Point<Pixels>, cx: &App) -> serde_json::Value {
        let o = self.viewport.read(cx).origin();
        let p = DVec2::new(f64::from(f32::from(at.x - o.x)), f64::from(f32::from(at.y - o.y)));
        let ed = self.sketch.as_ref();
        let lit = ed.and_then(|ed| ed.hover_constraint);
        let (on, row) = self.glyph_under(p);
        let (ro, rd) = self.viewport.read(cx).ray(p);
        let hit = ed.and_then(|ed| ed.plane_point(ro, rd));
        let reach = hit.and_then(|q| self.sketch_reach_pick(q, cx));
        serde_json::json!({
            "at": [p.x, p.y],
            "glyphs": self.ui.glyph_boxes.iter().map(|(c, e, x, y)| serde_json::json!([c.0, e.0, x, y])).collect::<Vec<_>>(),
            "glyphOn": on.map(|c| c.0), "glyphRow": row, "glyphMargin": self.glyph_margin_under(p, lit).map(|c| c.0),
            "sketchHover": ed.and_then(|ed| ed.hover).map(|e| e.0), "sketchPick": reach.map(|e| e.0), "sketchPoint": hit.map(|q| [q.x, q.y]), "litConstraint": lit.map(|c| c.0),
            "sketchSelection": ed.map(|ed| ed.selection.iter().map(|e| e.0).collect::<Vec<_>>()),
            "selectedConstraints": ed.map(|ed| ed.selected_constraints.iter().map(|c| c.0).collect::<Vec<_>>()),
            "hover": format!("{:?}", self.hover),
            "glyphTile": self.ui.glyph_tile.map(|c| c.0), "glyphYielded": self.ui.glyph_yielded.map(|c| c.0),
            "labelHover": self.ui_ref().is_some_and(|u| u.label_hover.is_some()),
            "sketch": ed.map(|ed| ed.inference_dump(self.sketch_data(cx).as_ref().map(|d| &d.sketch))),
        })
    }

    /// The topmost tile under viewport point `at` and the entity it is drawn on. (Half-open, as live's 20 px of pixels:
    /// hm1224-ses-arcprofile s170, a press on the row right below the tile drags the arc; a point's tile too, as it is drawn:
    /// hm1223-feel-flange s213, the pixel right of a corner's Coincident is on the Tangent under it.)
    fn glyph_box_under(&self, at: DVec2) -> Option<(noshape_sketch::ConstraintId, noshape_sketch::EntityId)> {
        let (x, y) = (at.x as f32, at.y as f32);
        self.ui.glyph_boxes.iter().rev().find(|(_, _, bx, by)| tile_covers(*bx, x) && tile_covers(*by, y)).map(|(c, e, ..)| (*c, *e))
    }

    /// The part edge a used curve comes from whose own tile, centred on the curve's middle, is under `at`: Use takes the
    /// edge's middle there, wherever the edge itself is drawn (live2 hm1220-edgepick-use-tilt, two takes: from the tile's
    /// second row, 4 px above the edge over the face, to 12 px below it; hm1219-sktools3-use s70).
    fn use_tile_edge(&self, at: DVec2, cx: &App) -> Option<Reference> {
        self.sketch.as_ref().filter(|ed| !ed.show_constraints)?;
        let (tile, on) = self.glyph_box_under(at)?;
        crate::sketch_mode::use_glyph_entity(tile).filter(|e| *e == on)?;
        self.sketch_data(cx)?.external_refs.get(&on.0).filter(|r| matches!(r, Reference::Edge(_)) && self.edge_midpoint(r).is_some()).cloned()
    }

    fn glyph_under(&self, at: DVec2) -> (Option<noshape_sketch::ConstraintId>, bool) {
        let (x, y) = (at.x as f32, at.y as f32);
        let boxes = &self.ui.glyph_boxes;
        let on = self.glyph_box_under(at).map(|(c, _)| c);
        let row = on.is_some()
            || boxes.iter().any(|(_, e, bx, by)| {
                (*by..*by + 20.0).contains(&y)
                    && boxes.iter().any(|(_, f, cx, cy)| (f == e || *cx - *bx < 22.5) && cy == by && *cx > *bx && (*bx..*cx + 20.0).contains(&x))
            });
        (on, row)
    }

    /// A used curve lies on the model edge the GPU picks: the menu takes the curve under the cursor, as a click does
    /// (live sketch-used-ctrl-multiselect s80: "Delete 2 sketch entities" with the used line selected and the spline
    /// under it).
    fn used_curve_under_cursor(&self, cx: &App) -> Option<noshape_sketch::EntityId> {
        let at = self.sketch.as_ref()?.cursor?;
        self.sketch_pick_at(at, cx).filter(|e| self.sketch_data(cx).is_some_and(|d| d.sketch.entity(*e).is_some_and(|x| x.external)))
    }

    fn hovered_sketch_entity(&self, cx: &App) -> Option<noshape_sketch::EntityId> {
        let ed = self.sketch.as_ref()?;
        let e = match &self.hover {
            Some(Reference::SketchEntity { sketch, entity }) if *sketch == ed.feature => noshape_sketch::EntityId(*entity),
            Some(Reference::SketchRegion { sketch, key }) if *sketch == ed.feature => text_letter_glyph(key)?,
            _ => return None,
        };
        // Text glyph outlines are derived geometry: they stand for their text
        // box when selecting / transforming, and are ignored by other tools.
        if noshape_sketch::text::glyph_text_id(e).is_some() {
            if !(ed.tool == Tool::Select || ed.tool.is_pattern()) {
                return None;
            }
            let d = self.edit.as_ref()?.dialog.read(cx);
            let data = d.sketch_data()?;
            let t = data.text_of_entity(e)?;
            return data.texts.iter().find(|x| x.id == t).and_then(|x| x.box_lines.first()).map(|l| noshape_sketch::EntityId(*l));
        }
        // Points that are not fully constrained win over overlapping fully
        // constrained ones (Onshape selection priority).
        if let Some(res) = self.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == ed.feature))
            && res.report.state(e) == Some(noshape_sketch::ConstraintState::FullyConstrained)
            && let Some(pos) = res.sketch.point(e)
        {
            let r = ed.world_per_px * 6.0;
            let better = res
                .sketch
                .entities()
                .filter(|x| x.id != e && x.kind() == noshape_sketch::EntityKind::Point)
                .filter(|x| res.report.state(x.id).is_some_and(|st| st != noshape_sketch::ConstraintState::FullyConstrained))
                .filter_map(|x| res.sketch.point(x.id).map(|q| (x.id, (q - pos).length())))
                .filter(|(_, d)| *d <= r)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((id, _)) = better {
                return Some(id);
            }
        }
        Some(e)
    }

    /// Snap candidate from the hovered model vertex / edge / other sketch's entity (sketching on parts), or a
    /// circular model edge's centre in the plane, lit or not (live: a CONCENTRIC point, below the coincident points
    /// and above the curves).
    fn model_snap(&self, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        if let Some(ed) = &self.sketch {
            ed.model_lines.get_or_init(|| model_straight_edges(&self.display, &ed.frame));
            ed.sketch_lines.get_or_init(|| other_sketch_lines(&self.display, &ed.frame, ed.feature));
            ed.sketch_rounds.get_or_init(|| other_sketch_rounds(&self.display, &ed.frame, ed.feature));
        }
        let own = matches!(&self.hover, Some(Reference::SketchEntity { sketch, .. }) if Some(*sketch) == self.sketch.as_ref().map(|ed| ed.feature));
        let lit = self.unhovered_snap(self.hover.as_ref().and_then(|r| self.model_snap_of(r, cursor, vp)), own, cursor, vp).or_else(|| self.unpicked_sketch_curve_snap(cursor, vp));
        if matches!(lit, Some(ExternalSnap::Vertex { .. } | ExternalSnap::Edge { midpoint: true, .. })) {
            return lit;
        }
        self.centre_snap(cursor, vp).or(lit)
    }

    /// Another shown sketch's curve in the plane within a shown curve's reach of the pointer (live arc-reach-1203: 6.75 px)
    /// while no pick covers the pointer yet: on a loaded host the moves come 300 ms apart and each GPU answer after the
    /// next move, so a line crossed on the way never lit (live2 hm1218-parx s161, PARALLEL to Sketch 1's line).
    fn unpicked_sketch_curve_snap(&self, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        if vp.pick_at_pointer_without(&|_| false).is_some() {
            return None;
        }
        let ed = self.sketch.as_ref()?;
        let at = vp.project(ed.frame.to_world(cursor))?;
        let screen = |q: DVec2| vp.project(ed.frame.to_world(q));
        let off = |a: DVec2, z: DVec2| {
            let t = ((at - a).dot(z - a) / (z - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
            (a + (z - a) * t).distance(at)
        };
        let lines = ed.sketch_lines.get()?.iter().filter_map(|(r, a, z)| Some((r, off(screen(*a)?, screen(*z)?))));
        let rounds = ed.sketch_rounds.get()?.iter().filter_map(|(r, pts)| {
            let mut last = screen(*pts.first()?)?;
            let mut near = f64::INFINITY;
            for q in &pts[1..] {
                let next = screen(*q)?;
                near = near.min(off(last, next));
                last = next;
            }
            Some((r, near))
        });
        let (r, _) = lines
            .chain(rounds)
            .filter(|&(_, d)| d <= 6.75)
            .min_by(|x, y| x.1.total_cmp(&y.1))?;
        self.model_snap_of(r, cursor, vp)
    }

    /// A circular model edge's centre in the sketch's plane within a point's 15 px square of the pointer.
    fn centre_snap(&self, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        let ed = self.sketch.as_ref()?;
        let centres = ed.model_centres.get_or_init(|| model_circle_centres(&self.display, &ed.frame));
        let at = vp.project(ed.frame.to_world(cursor))?;
        centres.iter().find_map(|(c, r)| {
            let d = (vp.project(ed.frame.to_world(*c))? - at).abs();
            (d.x.max(d.y) < 7.5).then(|| ExternalSnap::Centre { position: *c, reference: r.clone() })
        })
    }

    /// A lit model vertex or edge, or another sketch's point or curve, as a snap (live/feel/sketch-snaps.json
    /// "modelEntities", "toolSets": other sketches' entities are offered as the model's): only one lying in the
    /// sketch's plane (off it nothing is offered), a point as a 15 px square on screen, a curve as a 15 px band (a
    /// straight one's midpoint first, as a point).
    fn model_snap_of(&self, r: &Reference, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        let ed = self.sketch.as_ref()?;
        let frame = ed.frame;
        let half_px = 7.5;
        let to_screen = |w: DVec3| vp.project(w);
        let cursor_s = to_screen(frame.to_world(cursor))?;
        let in_plane = |w: DVec3| (frame.to_world(frame.to_local(w)) - w).length() < 1e-6;
        let world = |v: &[f32; 3]| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64);
        let point = |w: DVec3| {
            let d = (to_screen(w)? - cursor_s).abs();
            (in_plane(w) && d.x.max(d.y) < half_px).then(|| ExternalSnap::Vertex { position: frame.to_local(w), reference: r.clone() })
        };
        let curve = |pl: &[[f32; 3]]| {
            if !pl.iter().all(|v| in_plane(world(v))) {
                return None;
            }
            let pts: Vec<DVec2> = pl.iter().map(|v| frame.to_local(world(v))).collect();
            // A circle's radius takes nothing from a curve round its own centre (live tc586 s37: no TANGENT to Sketch 1's
            // circle, the radius where the pointer is), but one that touches it there does (s31, s53: TANGENT to it).
            if ed.radius_centre().is_some_and(|c| round(&pts, c)) {
                return self.beside_round_centre(cursor, vp);
            }
            edge_snap(r, &pts, cursor, &|q| to_screen(frame.to_world(q)))
        };
        match r {
            // The vertex's own point (the mesh keeps an f32 copy: 34.749999642 for 34.75 mm, the user's hat15b).
            Reference::Vertex(n) => {
                let exact = self.context.as_ref().and_then(|c| {
                    let (bi, vi) = *c.bodies.find_untracked(noshape_model::regen::context::LookupKind::Vertex, n).first()?;
                    c.bodies[bi].shape.sub_shape(noshape_kernel::ShapeType::Vertex, vi).ok()?.vertex_point().ok()
                });
                let shown = || {
                    let b = self.display.bodies.iter().find(|b| b.vertex_refs.contains(r))?;
                    let i = b.vertex_refs.iter().position(|x| x == r)?;
                    Some(world(b.mesh.vertices.get(i)?))
                };
                point(exact.or_else(shown)?)
            }
            Reference::Edge(_) => {
                let b = self.display.bodies.iter().find(|b| b.edge_refs.contains(r))?;
                let i = b.edge_refs.iter().position(|x| x == r)?;
                curve(b.mesh.edges.get(i)?)
            }
            Reference::SketchEntity { sketch, entity } if *sketch != ed.feature => {
                let s = self.display.sketches.iter().find(|s| s.feature == *sketch && !s.hidden)?;
                match s.points.iter().find(|p| p.entity == *entity) {
                    Some(p) => point(world(&p.position)),
                    None => curve(&s.curves.iter().find(|c| c.entity == *entity)?.points),
                }
            }
            _ => None,
        }
    }

    /// The nearest snap on another shown sketch's curve on this sketch's plane that isn't round the drawn circle's centre.
    fn beside_round_centre(&self, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        let ed = self.sketch.as_ref()?;
        let (frame, centre) = (ed.frame, ed.radius_centre()?);
        let screen = |q: DVec2| vp.project(frame.to_world(q));
        let cursor_s = screen(cursor)?;
        let shown = self.display.sketches.iter().filter(|s| !s.hidden && s.feature != ed.feature);
        let near = shown.flat_map(|s| s.curves.iter().map(|c| (s.feature, c))).filter_map(|(sketch, c)| {
            let pts: Vec<DVec2> = c.points.iter().map(|v| {
                let w = DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64);
                let q = frame.to_local(w);
                ((frame.to_world(q) - w).length() < 1e-6).then_some(q)
            }).collect::<Option<_>>()?;
            if round(&pts, centre) {
                return None;
            }
            let snap = edge_snap(&Reference::SketchEntity { sketch, entity: c.entity }, &pts, cursor, &screen)?;
            Some((drawn_distance(&pts, cursor_s, &screen)?, snap))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }

    /// What the snap is with `hovered` the hover's own (none over the open sketch's own geometry, `own`): a point
    /// outside the sketch on its plane (another sketch's, live 11-17 sketch-snap-1117: lit at 6–7 px along x, a circle's
    /// centre at 5–8, its 15 px square, where the GPU's 5 px point pick lit it at 5 / 4) beats an edge; then the
    /// hovered snap; then an edge on the plane. Over the sketch's own geometry only a model vertex on the plane, which
    /// the sketch's points then rank against (live hm1218-snapprio c2 s649: the block's corner, not the midpoint of the
    /// line the pointer is on).
    fn unhovered_snap(&self, hovered: Option<ExternalSnap>, own: bool, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        if matches!(hovered, Some(ExternalSnap::Vertex { .. })) {
            return hovered;
        }
        if own {
            return hovered.or_else(|| self.plane_vertex_snap(cursor, vp));
        }
        // (Of the hovered edge and another on the plane, the nearer on screen: live ev1213-face-sketch-line-start-2p5-off-
        // model-corner, the top edge 3.6 px away, not the side 4.9 px away the GPU lit.)
        let nearer = |h: Option<ExternalSnap>| {
            let Some((at, lit)) = h.as_ref().and_then(|s| match s {
                ExternalSnap::Edge { position, reference, midpoint: false, .. } => Some((*position, reference.clone())),
                _ => None,
            }) else {
                return h;
            };
            let Some(frame) = self.sketch.as_ref().map(|ed| ed.frame) else { return h };
            let Some(cursor_s) = vp.project(frame.to_world(cursor)) else { return h };
            let seen = |q: DVec2| vp.project(frame.to_world(q)).map_or(f64::MAX, |s| (s - cursor_s).length());
            match self.plane_edge_snap(cursor, vp) {
                Some(ExternalSnap::Edge { position, reference, midpoint: false, tangent }) if reference != lit && seen(position) + 1.0 < seen(at) => Some(ExternalSnap::Edge { position, reference, midpoint: false, tangent }),
                _ => h,
            }
        };
        self.plane_point_snap(cursor, vp).or_else(|| self.plane_vertex_snap(cursor, vp)).or_else(|| nearer(hovered)).or_else(|| self.plane_edge_snap(cursor, vp))
    }

    /// The nearest model vertex on this sketch's plane within the 15 px square round the pointer's pixel centre, seen or
    /// behind a part (live ps-undo-redo-keys: a line from the block's far bottom corner on Top gets COINCIDENT there, no
    /// VERTICAL to the Origin; live2 hm1219-snapk2 a s281: the corner 6.5 px under the pixel centre lit, 7.5 under its
    /// pixel point; hm1218-snapprio s571: the corner 7.8 px over it, the line's midpoint).
    fn plane_vertex_snap(&self, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        let ed = self.sketch.as_ref()?;
        let frame = ed.frame;
        let cursor_s = (vp.project(frame.to_world(cursor))? - DVec2::new(0.5, -0.5) + 1e-6).floor() + 0.5;
        let vertices = ed.model_vertices.get_or_init(|| model_plane_vertices(&self.display, &frame));
        let near = |q: &DVec2| vp.project(frame.to_world(*q)).map(|at| (at - cursor_s).abs()).filter(|d| d.x.max(d.y) < 7.5).map(|d| d.length());
        let (r, q, _) = vertices.iter().filter_map(|(r, q)| Some((r, q, near(q)?))).min_by(|a, b| a.2.total_cmp(&b.2))?;
        Some(ExternalSnap::Vertex { position: *q, reference: r.clone() })
    }

    /// The nearest point of another shown sketch on this sketch's plane within the 15 px square round the pointer.
    fn plane_point_snap(&self, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        let ed = self.sketch.as_ref()?;
        let frame = ed.frame;
        let cursor_s = vp.project(frame.to_world(cursor))?;
        let mut best: Option<(f64, ExternalSnap)> = None;
        for s in self.display.sketches.iter().filter(|s| !s.hidden && s.feature != ed.feature) {
            for p in &s.points {
                let w = DVec3::new(p.position[0] as f64, p.position[1] as f64, p.position[2] as f64);
                if (frame.to_world(frame.to_local(w)) - w).length() >= 1e-6 {
                    continue;
                }
                let Some(at) = vp.project(w) else { continue };
                let d = (at - cursor_s).abs();
                let (box_d, dist) = (d.x.max(d.y), d.length());
                if box_d < 7.5 && best.as_ref().is_none_or(|b| dist < b.0) {
                    best = Some((dist, ExternalSnap::Vertex { position: frame.to_local(w), reference: Reference::SketchEntity { sketch: s.feature, entity: p.entity } }));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The model edges on the sketch plane snap without being hovered (live 11-17 sketch-snap-1117: the block's edge on
    /// the plane takes the end at 7 px, its middle the midpoint, in a normal view where the block's top edge, drawn over
    /// it, is the one lit): the nearest straight one within reach.
    fn plane_edge_snap(&self, cursor: DVec2, vp: &Viewport) -> Option<ExternalSnap> {
        let ed = self.sketch.as_ref()?;
        let frame = ed.frame;
        let screen = |q: DVec2| vp.project(frame.to_world(q));
        let cursor_s = screen(cursor)?;
        // The nearest as drawn (a midpoint by its own place).
        let seen = |snap: &ExternalSnap, a: DVec2, z: DVec2| match snap {
            ExternalSnap::Edge { position, midpoint: true, .. } => screen(*position).map_or(f64::MAX, |s| (s - cursor_s).length()),
            _ => drawn_distance(&[a, z], cursor_s, &screen).unwrap_or(f64::MAX),
        };
        ed.model_lines.get()?.iter().filter_map(|(r, a, z)| edge_snap(r, &[*a, *z], cursor, &screen).map(|s| (seen(&s, *a, *z), s))).min_by(|x, y| x.0.total_cmp(&y.0)).map(|x| x.1)
    }

    /// Whether sketch entity `e` is within live's pick reach of plane point `p`, on screen
    /// (SKETCH-SCREEN-SPACE-REACH): a point in its 16 px pick square (live tarc581); a curve outside the sketch's regions within the 5 px square round
    /// the pointer (woolsthorpe MOUSE_PICK_RADIUS_PX), inside one 7 px straight out. The Dimension tool reaches a curve
    /// in a square round the pointer's pixel (live2 hm1217-dimreach, hm1217-dimslope2).
    pub(super) fn in_sketch_reach(&self, e: noshape_sketch::EntityId, p: DVec2, cx: &App) -> bool {
        let Some(ed) = self.sketch.as_ref() else { return false };
        let Some(d) = self.sketch_data(cx) else { return false };
        // The line kept for a plane an earlier pick took is the plane's, picked by the plane's own reach (live
        // hm1227-sk-planeedge2 s88, s148: a second point's tie 6 px right of it refused).
        if matches!(ed.tool, Tool::Dimension | Tool::Constraint(_)) && d.keeps_plane(e) {
            return false;
        }
        let r = ed.world_per_px * 10.0;
        // Live (live2 11-17 hover-p0): a line lights to 7 px in sketch mode (8 gives the region or plane), a point to 10.
        // (Between the last offset that lights and the first that doesn't: 7 / 8 px; live fc11d's iso walk lit a 16° line
        // 8 px below it, 7.69 across, and not 9, 8.65.) Trim's piece lights to 6 px, not 7 (live2 sktools-1118).
        // The Dimension tool lights and picks a curve in a square of half side 5.76 px round the point 1 px right of
        // the pointer's pixel and a quarter pixel below it, by what a click there draws (its pixel point, half a pixel
        // right and up): a level line or a rim to 6 px above and 5 below, a 45° line to 8 and 7 (live2 hm1217-dimreach
        // a, b, c1; a distance missed 22). A line or a rim in a 10.4 x 12 px box (hm1217-dimslope2, hm1223-polyscan).
        let from_pixel = |p: DVec2, by: DVec2| match ed.screen_map {
            Some((o, ex, ey)) => {
                let c = ed.pick_pixel_centre(p, Some(self.viewport.read(cx).pointer_position())) + by;
                o + ex * c.x + ey * c.y
            }
            None => p,
        };
        let dim_at = |p: DVec2| from_pixel(p, DVec2::new(0.5, -0.25));
        let tool_at = |p: DVec2| from_pixel(p, DVec2::new(0.75, -0.75));
        // With no tool, from 1 px right of the pointer's pixel: an upright line lights 6 px left of it to 5 right, a level one
        // 5 above to 6 below (hm1222-drawreach).
        let select_at = |p: DVec2| from_pixel(p, DVec2::new(0.5, -0.5));
        let curve_r = ed.world_per_px * match ed.tool {
            Tool::Dimension | Tool::Offset => 5.76,
            // A lone circle or arc lights whole, 8 px either side (DECISIONS 12-16, live2 hms1216-trim-*).
            Tool::Trim if matches!(d.sketch.kind(e), Some(noshape_sketch::EntityKind::Circle | noshape_sketch::EntityKind::Arc)) && d.sketch.meets_nothing(e) => 8.5,
            Tool::Trim => 6.5,
            _ => crate::sketch_mode::CURVE_REACH_PX,
        };
        // Live's pick square: 5 px round the pointer's pixel (behaviours "MOUSE_PICK_RADIUS_PX"). fc11d (11-21, iso, no
        // tool, outside the region) lit a 16° line at 6 px across, not 7 (a half side of 4.85 to 5.66); qa mmq-14 took
        // a spline 5.9 px off: `SELECT_SQUARE_PX`.
        // Inside a region a level or plumb line lights no farther than outside it (hm1222-drawreach), a slanted one does.
        let square_on = || match d.sketch.curve(e) {
            Some(noshape_sketch::Curve2::Line { a, b }) => {
                let v = (ed.plane_to_screen(b) - ed.plane_to_screen(a)).abs();
                v.min_element() < 0.1 * v.max_element()
            }
            _ => false,
        };
        let rim = match d.sketch.curve(e).filter(|_| d.sketch.entity(e).is_some_and(|x| !x.construction)) {
            Some(noshape_sketch::Curve2::Circle { center, radius }) => Some((center, radius, (0.0, std::f64::consts::TAU))),
            Some(noshape_sketch::Curve2::Arc { center, radius, start_angle, end_angle }) => Some((center, radius, (start_angle, end_angle))),
            _ => None,
        };
        const TOOL_REACH: f64 = 7.5;
        let screen = ed.screen_metric();
        match (d.sketch.point(e), screen) {
            // A held point gives way to a free one in that one's own, wider reach (live2 hm1223-fixpick; live
            // sketch-hover-over-d s73): out of reach itself then, for the hover and the press alike.
            (Some(q), Some(_)) => {
                let centre = ed.pick_pixel_centre(p, Some(self.viewport.read(cx).pointer_position()));
                let square = ed.in_pixel_square(q, centre);
                let sk = &d.sketch;
                let held = |x| self.sketch_point_held(sk, x);
                let free = || ed.free_point_over_fixed(sk, centre, &held);
                let held_here = || sk.entities().any(|x| sk.point(x.id).is_some_and(|q| ed.in_pixel_square(q, centre)) && held(x.id));
                match ed.tool {
                    Tool::Trim => square,
                    _ if square => !held(e) || free().is_none(),
                    _ => free() == Some(e) && held_here(),
                }
            }
            (Some(q), None) => (q - p).length() <= r,
            // Text box lines stand for their glyphs; keep them.
            // Inside a region straight out from the curve, not a square round the pointer: live2 11-17's slanted iso
            // lines light to 7 px across them, 8 gives the region (a square's reach is ~9.6 px across a 30° line).
            (None, Some(_)) if d.text_of_entity(e).is_some() => true,
            // A circle's or an arc's rim in the line's box too, looked at only near the pointer.
            (None, Some(m)) if ed.tool == Tool::Dimension && let Some((c, r, span)) = rim => {
                const NEAR_PX: f64 = 10.0;
                d.sketch.screen_distance_to(e, p, &m).is_some_and(|x| x <= ed.world_per_px * NEAR_PX)
                    && ed.dim_box_meets_rim(c, r, span, p, Some(self.viewport.read(cx).pointer_position()))
            }
            // A construction rim by its true distance (live2 hm1223-polyscan s121: a polygon's circle 5.5 px off, inside the
            // box's corner, isn't taken).
            (None, Some(m)) if ed.tool == Tool::Dimension && matches!(d.sketch.kind(e), Some(noshape_sketch::EntityKind::Circle | noshape_sketch::EntityKind::Arc)) => {
                d.sketch.screen_distance_to(e, dim_at(p), &m).is_some_and(|x| x <= curve_r)
            }
            (None, Some(_)) if ed.tool == Tool::Dimension && let Some(noshape_sketch::Curve2::Line { a, b }) = d.sketch.curve(e) => {
                ed.dim_box_meets_segment(a, b, p, Some(self.viewport.read(cx).pointer_position()))
            }
            // Offset by the square alone (live2 hm1227-offset-reach-start, -fine, -n: a second click in it lets go of the picked
            // circle, 7.6 px off its rim at 45°; 7.0 px off a level spot of it, outside the square, places the copy).
            (None, Some(m)) if matches!(ed.tool, Tool::Dimension | Tool::Offset) => d.sketch.screen_box_distance_to(e, dim_at(p), &m).is_some_and(|x| x <= curve_r),
            // A drawing tool reaches 15 pointer pixels across a line, no tool 12 (live2 hm1222-drawreach: level 7.5 px above
            // and plumb 7.5 px right stay dark with a tool on).
            (None, Some(m)) if ed.tool.draws() => d.sketch.screen_distance_to(e, tool_at(p), &m).is_some_and(|x| x <= ed.world_per_px * TOOL_REACH),
            (None, Some(m)) if matches!(ed.tool, Tool::Select | Tool::Use) && self.sketch_region_pick_at(p).is_some() => {
                if square_on() {
                    d.sketch.screen_box_distance_to(e, select_at(p), &m).is_some_and(|x| x <= ed.world_per_px * SELECT_SQUARE_PX)
                } else {
                    d.sketch.screen_distance_to(e, p, &m).is_some_and(|x| x <= curve_r)
                }
            }
            // Sketch fillet lights what Select does (live2 hm1220-skfillet-reach: a line 2 mm from a corner to 5 px), Use too
            // (hm1220-edgepick-use13-tilt: a click 7 px below a used line takes nothing).
            (None, Some(m)) if !matches!(ed.tool, Tool::Select | Tool::Fillet | Tool::Use) || self.sketch_region_pick_at(p).is_some() => {
                d.sketch.screen_distance_to(e, p, &m).is_some_and(|x| x <= curve_r)
            }
            (None, Some(m)) => d.sketch.screen_box_distance_to(e, select_at(p), &m).is_some_and(|x| x <= ed.world_per_px * SELECT_SQUARE_PX),
            (None, None) => d.text_of_entity(e).is_some() || d.sketch.curve(e).is_some_and(|c| c.closest(p).2 <= r),
        }
    }

    /// The open sketch's entity a click at plane point `p` takes when the hover doesn't (none for a drawing tool): the
    /// nearest within [`Self::in_sketch_reach`], the reach the hover is held to (sketch-offset under load: the GPU's
    /// hover of a line 3 mm off went to nothing before the click, and a 5 px pick here missed what live hits).
    fn sketch_pick_at(&self, p: DVec2, cx: &App) -> Option<noshape_sketch::EntityId> {
        if self.sketch.as_ref()?.tool.draws() {
            return None;
        }
        self.sketch_reach_pick(p, cx)
    }

    /// [`Self::sketch_pick_at`] also with a drawing tool, what the pointer lights: a point whose pick square holds `p`
    /// before a curve (live tarc581: the line's end lights out to 8 px on both axes, the line from 8 px in, the same
    /// with the Tangent arc tool on and in Select).
    fn sketch_reach_pick(&self, p: DVec2, cx: &App) -> Option<noshape_sketch::EntityId> {
        let ed = self.sketch.as_ref()?;
        if ed.tool == Tool::Trim {
            return self.trim_pick_at(p, cx);
        }
        if let Some((arm, _)) = self.handle_tip_pick(p, cx) {
            return Some(arm);
        }
        let r = ed.world_per_px * 10.0;
        let data = self.sketch_data(cx)?;
        let screen = ed.screen_metric();
        let report = self.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == ed.feature)).map(|s| &s.report);
        let e = match screen {
            Some(_) => {
                let centre = ed.pick_pixel_centre(p, Some(self.viewport.read(cx).pointer_position()));
                let e = data.sketch.pick_on_screen_in(p, r, report, screen.as_ref(), &|q| ed.in_pixel_square(q, centre));
                let held = |e| self.sketch_point_held(&data.sketch, e);
                e.filter(|e| data.sketch.point(*e).is_some() && held(*e)).and_then(|_| ed.free_point_over_fixed(&data.sketch, centre, &held)).or(e)
            }
            None => data.sketch.pick_on_screen_in(p, r, report, None, &|q| (q - p).length() <= r),
        }?;
        let e = ed.line_before_circle(&data.sketch, e, p, Some(self.viewport.read(cx).pointer_position()));
        // A sketch point on the Origin is taken before the Origin (live sk-1 dim-hv-two-points: the line's start there);
        // so is one on a model circle's centre its snap used (live2 hm1218-glyphs s240: the snapped circle's centre).
        let on = |q: DVec2| move |x: &&noshape_sketch::Entity| !x.external && matches!(x.geometry, noshape_sketch::Geometry::Point { pos } if (pos - q).length() <= ed.world_per_px * 1e-3);
        let e = match data.sketch.entity(e).filter(|x| x.external && x.reference_only).and_then(|_| data.sketch.point(e)) {
            Some(q) => data.sketch.entities().find(on(q)).map_or(e, |x| x.id),
            None => e,
        };
        let e = ed.slot_end_or_corner(&data.sketch, e, p, Some(self.viewport.read(cx).pointer_position()));
        // A lone sketch point on a circle's centre is taken before the centre (live2 hm1219-pointpick s272, -boxhist-pp1).
        let owners = |e: noshape_sketch::EntityId| data.sketch.entities().filter(move |x| x.id != e && x.point_refs().contains(&e));
        let e = match data.sketch.point(e).filter(|_| owners(e).any(|x| x.center() == Some(e))) {
            Some(q) => data.sketch.entities().filter(on(q)).find(|x| owners(x.id).next().is_none()).map_or(e, |x| x.id),
            None => e,
        };
        // On its own curve, a curve's end takes over 8 px before it and the curve is back at 9 (live hover-pick-1120;
        // cn163-sym-lines s44: 9.4 px from a line's start, on the line, the line); on screen that is the point's square.
        if screen.is_none() && data.sketch.point(e).is_some_and(|q| (q - p).length() > ed.world_per_px * 8.5) {
            let owner = data.sketch.entities().filter(|x| x.kind() != noshape_sketch::EntityKind::Point && x.point_refs().contains(&e)).map(|x| x.id).find(|c| self.in_sketch_reach(*c, p, cx));
            if owner.is_some() {
                return owner;
            }
        }
        if data.sketch.point(e).is_none()
            && let Some(cut) = self.split_pick_at(p, cx)
        {
            return Some(cut);
        }
        if self.in_sketch_reach(e, p, cx) {
            return Some(e);
        }
        // The polygon's side, its construction circle beside it out of the Dimension tool's reach (live2 hm1223-polyscan s121).
        let circle = data.sketch.entity(e).is_some_and(|x| x.construction && x.kind() == noshape_sketch::EntityKind::Circle);
        let off = |x: noshape_sketch::EntityId| screen.map_or_else(|| data.sketch.distance_to(x, p), |m| data.sketch.screen_distance_to(x, p, &m)).unwrap_or(f64::MAX);
        let lines = data.sketch.entities().filter(|x| ed.tool == Tool::Dimension && circle && x.kind() == noshape_sketch::EntityKind::Line).map(|x| x.id);
        lines.filter(|x| self.in_sketch_reach(*x, p, cx)).min_by(|x, y| off(*x).total_cmp(&off(*y)))
    }

    /// The curve Split takes with the pointer at `p` ([`SketchEditor::split_pick`]).
    fn split_pick_at(&self, p: DVec2, cx: &App) -> Option<noshape_sketch::EntityId> {
        let ed = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Split)?;
        let at = ed.screen_map.map_or(p, |(o, ex, ey)| {
            let c = ed.pick_pixel_centre(p, Some(self.viewport.read(cx).pointer_position())) - DVec2::Y;
            o + ex * c.x + ey * c.y
        });
        let data = self.sketch_data(cx)?;
        ed.split_pick(&data, at)
    }

    /// Whether the open sketch's point `e` can't move: Fixed itself (also where that over-constrains it), or fully
    /// constrained.
    fn sketch_point_held(&self, sk: &noshape_sketch::Sketch, e: noshape_sketch::EntityId) -> bool {
        let report = self.sketch.as_ref().and_then(|ed| self.context.as_ref()?.sketches.iter().find(|s| s.feature == ed.feature)).map(|s| &s.report);
        report.is_some_and(|r| r.state(e) == Some(noshape_sketch::ConstraintState::FullyConstrained)) || sk.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Fix { entity } if entity == e))
    }

    /// The fit spline handle arm whose tip's pick square holds `p`, with no tool: live has no tip entity, a click at the
    /// tip or 10 px off it takes the arm over the curve, 11 px the spline (live2 jj3/jj4, ev1214-session-sketch-2 s96);
    /// or along the arm, its spline no nearer (below). `true` with it: taken at its tip.
    fn handle_tip_pick(&self, p: DVec2, cx: &App) -> Option<(noshape_sketch::EntityId, bool)> {
        let ed = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Select)?;
        ed.screen_metric()?;
        let sk = &self.sketch_data(cx)?.sketch;
        let centre = ed.pick_pixel_centre(p, Some(self.viewport.read(cx).pointer_position()));
        let tips = sk.entities().filter(|e| sk.is_spline_arm(e.id)).filter_map(|e| Some((e.id, sk.point(sk.endpoints(e.id)?.1)?)));
        // (Not with the pointer nearer a point it is on: live sketch-hover-over-d s65, the spline's end 2 px off, its tip
        // 14; a Fixed end gives way to the free tip.)
        let free = ed.free_point_over_fixed(sk, centre, &|e| self.sketch_point_held(sk, e)).and_then(|e| sk.point(e));
        let on_nearer_point = |tip: DVec2| sk.entities().any(|e| sk.point(e.id).is_some_and(|q| q != tip && ed.in_pixel_square(q, centre) && (q - p).length() < (tip - p).length() && !(free == Some(tip) && self.sketch_point_held(sk, e.id))));
        let tip = tips.filter(|(_, tip)| ed.in_handle_tip_square(*tip, centre) && !on_nearer_point(*tip)).min_by(|a, b| (a.1 - p).length().total_cmp(&(b.1 - p).length())).map(|x| x.0);
        // Along its arm too, where its spline runs beside it as near (within half a pixel): the arm, drawn over the spline
        // (live2 ev1214-probe-offset-pick-hexagon-selfix s101: 7.8 px off both, 2 mm from the end, the endHandle).
        let m = ed.screen_metric()?;
        let px = |e: noshape_sketch::EntityId| sk.screen_distance_to(e, p, &m).map(|x| x / ed.world_per_px);
        let beside = || {
            let arms = sk.entities().filter(|e| sk.is_spline_arm(e.id)).filter_map(|e| Some((e.id, px(e.id)?, px(e.handle_of?)?)));
            let on_point = sk.entities().any(|e| sk.point(e.id).is_some_and(|q| ed.in_pixel_square(q, centre)));
            arms.filter(|&(_, arm, spline)| !on_point && arm <= 10.0 && arm <= spline + 0.5).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
        };
        tip.map(|t| (t, true)).or_else(|| beside().map(|a| (a, false)))
    }

    /// The GPU's hover pick in sketch mode, held to live's reach: the open sketch's entity it found beyond it gives way
    /// to what a click there takes (the user's lit line whose click did nothing; a circle's centre 5 mm off lit and
    /// taken over the circle under the pointer), and so does a pick of something else with an entity in reach (the
    /// GPU's pick of a line is narrower than live's 3 mm hit in sketch-offset), so what lights is what a click acts on.
    fn sketch_hover_id(&self, id: Option<u32>, cx: &App) -> Option<u32> {
        let got = self.sketch_hover_pick(id, cx);
        let got = self.offset_past_a_point(got, cx);
        let got = self.acquired_end_past_its_curve(got, cx).or(got);
        got.filter(|i| !self.under_open_value_box(*i, cx) && !self.extend_picked(*i))
    }

    /// Whether pick `i` is the line Extend is extending or its picked end: neither lights over the pick's own band (live2
    /// hm1221-userflow4 s137).
    fn extend_picked(&self, i: u32) -> bool {
        self.sketch_entity_of_pick(i).is_some_and(|e| self.extends_from(e))
    }

    fn extends_from(&self, e: noshape_sketch::EntityId) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Extend && ed.extend_from.is_some() && (ed.extend_from == Some(e) || ed.extend_end == Some(e)))
    }

    /// Whether the pointer is on the line Extend is extending: the region behind it doesn't light either (same step).
    fn over_extended_line(&self, cx: &App) -> bool {
        let Some(ed) = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Extend && ed.extend_from.is_some()) else { return false };
        let vp = self.viewport.read(cx);
        let (o, d) = vp.ray(vp.pointer_position());
        ed.plane_point(o, d).and_then(|p| self.sketch_reach_pick(p, cx)).is_some_and(|e| self.extends_from(e))
    }

    /// Whether pick `i` is what the dimension whose value box is open measures: it doesn't light while the box is open
    /// (live2 ev1213-sketch-dimension-value-box-open-hover-other-line s35: the dimensioned line gave no hover, the other
    /// line did, s32).
    fn under_open_value_box(&self, i: u32, cx: &App) -> bool {
        let (Some((cid, ..)), Some(ed), Some(built)) = (self.dim_input.as_ref(), self.sketch.as_ref(), self.built.as_ref()) else { return false };
        let Some(Reference::SketchEntity { sketch, entity }) = built.picks.get(i).map(|t| &t.reference) else { return false };
        *sketch == ed.feature && self.sketch_data(cx).and_then(|d| d.sketch.constraint(*cid).map(|c| c.kind.entities().contains(&noshape_sketch::EntityId(*entity)))).unwrap_or(false)
    }

    /// Offset passes over a point to the nearest curve in reach, else nothing (live2 sketch-hover-state-gaps-1211 cell 4:
    /// on a point at a line's mid-span, the line).
    fn offset_past_a_point(&self, got: Option<u32>, cx: &App) -> Option<u32> {
        let Some(ed) = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Offset) else { return got };
        let Some(built) = self.built.as_ref() else { return got };
        let Some(d) = self.sketch_data(cx) else { return got };
        let Some(Reference::SketchEntity { sketch, entity }) = got.and_then(|i| built.picks.get(i)).map(|t| &t.reference) else { return got };
        if *sketch != ed.feature || d.sketch.point(noshape_sketch::EntityId(*entity)).is_none() {
            return got;
        }
        let vp = self.viewport.read(cx);
        let (o, dir) = vp.ray(vp.pointer_position());
        let Some(p) = ed.plane_point(o, dir) else { return got };
        let dist = |e: noshape_sketch::EntityId| match ed.screen_metric() {
            Some(m) => d.sketch.screen_distance_to(e, p, &m),
            None => d.sketch.distance_to(e, p),
        };
        let curve = d.sketch.entities().map(|e| e.id).filter(|e| d.sketch.point(*e).is_none() && d.text_of_entity(*e).is_none() && self.in_sketch_reach(*e, p, cx));
        let nearest = d.sketch.curve_taken(curve, ed.world_per_px * 10.0, dist)?;
        built.picks.ids_for(&Reference::SketchEntity { sketch: ed.feature, entity: nearest.0 }).first().copied()
    }

    /// A drawing tool's acquired end in place of its curve lit past that end (live 587: walking out 8 px from a line's
    /// end along it, the end stays lit, not the line).
    fn acquired_end_past_its_curve(&self, got: Option<u32>, cx: &App) -> Option<u32> {
        let ed = self.sketch.as_ref().filter(|ed| ed.tool.draws())?;
        let a = ed.acquired?;
        let built = self.built.as_ref()?;
        let Some(Reference::SketchEntity { sketch, entity }) = got.and_then(|i| built.picks.get(i)).map(|t| &t.reference) else { return None };
        let d = self.sketch_data(cx).filter(|_| *sketch == ed.feature)?;
        let e = noshape_sketch::EntityId(*entity);
        let (s, t) = d.sketch.endpoints(e)?;
        let q = d.sketch.point(a).filter(|_| a == s || a == t)?;
        let vp = self.viewport.read(cx);
        let (o, dir) = vp.ray(vp.pointer_position());
        let p = ed.plane_point(o, dir)?;
        let (at, _) = d.sketch.closest_point(e, p)?;
        (at.distance(q) <= ed.world_per_px * 1e-3).then(|| built.picks.ids_for(&Reference::SketchEntity { sketch: ed.feature, entity: a.0 }).first().copied()).flatten()
    }

    /// [`Self::sketch_hover_id`] before an acquired end takes over its curve.
    fn sketch_hover_pick(&self, id: Option<u32>, cx: &App) -> Option<u32> {
        let ed = self.sketch.as_ref()?;
        let built = self.built.as_ref()?;
        let own = |id: u32| match built.picks.get(id).map(|t| &t.reference) {
            Some(Reference::SketchEntity { sketch, entity }) if *sketch == ed.feature => Some(noshape_sketch::EntityId(*entity)),
            _ => None,
        };
        // (Where the viewport's pick was made: the pointer as it knows it, also after a press without a move. Reach is
        // measured from the pointer itself, not its pixel's centre: half a pixel across a slanted line made 7.5 px 8.1.)
        let vp = self.viewport.read(cx);
        let (o, d) = vp.ray(vp.pointer_position());
        let Some(p) = ed.plane_point(o, d) else { return id };
        let pick_of = |e: noshape_sketch::EntityId| built.picks.ids_for(&Reference::SketchEntity { sketch: ed.feature, entity: e.0 }).first().copied();
        // Trim lights the curve, also within a curve end's reach (live workflows-1122 22 s13: 2 mm, 7 px, from a line's
        // end in iso, the end piece lit and trimmed); a point only when it stands alone.
        if ed.tool == Tool::Trim {
            return self.trim_pick_at(p, cx).and_then(pick_of).or_else(|| id.filter(|i| own(*i).is_none()));
        }
        // Extend before its pick lights the curve at its end too, as its click takes it (live2 hm1221-userflow4 s136, both
        // takes: 2 px from the end the line and the end's disc).
        if ed.tool == Tool::Extend
            && ed.extend_from.is_none()
            && let (Some(q), Some(data)) = (self.sketch_reach_pick(p, cx).or_else(|| id.and_then(own)), self.sketch_data(cx))
            && data.sketch.point(q).is_some()
        {
            let sk = &data.sketch;
            let ends_there = |c: &noshape_sketch::EntityId| sk.endpoints(*c).is_some_and(|(a, b)| a == q || b == q);
            let off = |c: &noshape_sketch::EntityId| sk.distance_to(*c, p).unwrap_or(f64::MAX);
            let curve = sk.users_of_point(q).into_iter().filter(ends_there).min_by(|x, y| off(x).total_cmp(&off(y)));
            return curve.and_then(pick_of).or(id);
        }
        // Split lights the curve it cuts, not the nearest (live2 splitcross); a point in reach as elsewhere.
        if let Some(cut) = self.split_pick_at(p, cx) {
            let point = self.sketch_reach_pick(p, cx).filter(|q| self.sketch_data(cx).is_some_and(|d| d.sketch.point(*q).is_some()));
            return pick_of(point.unwrap_or(cut)).or(id);
        }
        // Intersection takes the model behind the sketch's own curves and regions (live2 hm1219-sktools3-intersect s54:
        // 3 px off the line the front face just gave, the face again, a second copy).
        if ed.tool == Tool::Intersection {
            let sketch_own = |i: u32| own(i).is_some() || built.picks.get(i).is_some_and(|t| matches!(&t.reference, Reference::SketchRegion { sketch, .. } if *sketch == ed.feature));
            return match id {
                Some(i) if sketch_own(i) => vp.pick_at_pointer_without(&sketch_own).flatten(),
                _ => id,
            };
        }
        // At the tip the tip lights (its disc), not the arm; the hover stays the arm (live2 hm1219-sktools2-spline
        // hov-endhandle, t1 = t2).
        if let Some((arm, at_tip)) = self.handle_tip_pick(p, cx) {
            let tip = self.sketch_data(cx).and_then(|d| d.sketch.endpoints(arm)).map(|e| e.1).filter(|_| at_tip);
            return tip.and_then(pick_of).or_else(|| pick_of(arm));
        }
        // Mirror before its line: a line in reach, else what lies behind the sketch's other entities, its regions and the
        // Origin (live mirror-no-line s11: on the selected circle's rim the Front plane behind it lit, not the circle's
        // inside; sketch-mirror-about-point-refused s12: a click on a point on the Origin picked the Front plane).
        if ed.tool == Tool::Mirror && !ed.has_mirror_axis() {
            let region = |i: u32| built.picks.get(i).is_some_and(|t| matches!(&t.reference, Reference::SketchRegion { sketch, .. } if *sketch == ed.feature) || t.reference == Reference::Origin);
            let skip = |i: u32| own(i).is_some_and(|e| self.mirror_skips(e, cx)) || region(i);
            let near = self.sketch_pick_at(p, cx).filter(|e| !self.mirror_skips(*e, cx)).and_then(pick_of);
            return near.or_else(|| match id {
                Some(i) if skip(i) => vp.pick_at_pointer_without(&skip).flatten(),
                _ => id,
            });
        }
        // Nothing of the sketch under the GPU's pick (a plane, a region, the background): what a click there takes. The
        // open sketch's region is the one under the pointer now, not the GPU's (a pick made mid-sweep, qa
        // USER-HOVER-STAYS-LIT: the loop stayed lit with the pointer at rest outside it).
        let Some(e) = id.and_then(own) else {
            let region = id.and_then(|i| built.picks.get(i)).is_some_and(|t| matches!(&t.reference, Reference::SketchRegion { sketch, .. } if *sketch == ed.feature));
            let near = self.sketch_reach_pick(p, cx).and_then(pick_of);
            // Seen from the back of its plane, the sketch's own regions are picked through the part's face in front (live2
            // sketch-text-bold-italic-flip-menu s35: from below the block, the text on its top face, not "Hide Part 1").
            let face = id.and_then(|i| built.picks.get(i)).is_some_and(|t| matches!(t.reference, Reference::Face(_)));
            let behind = face && vp.camera.forward().dot(ed.frame.normal) > 0.0;
            let own_region = || self.sketch_region_pick_at(p).filter(|i| built.picks.get(*i).is_some_and(|t| !self.is_imprinted_region(&t.reference)));
            let id = self.origin_over_part(id, cx).or(id);
            return if region { near.or_else(|| self.sketch_region_pick_at(p)) } else if behind { near.or_else(own_region).or(id) } else { near.or(id) };
        };
        // A point in its reach beats the line the GPU picked (live2 11-17 hover-p0: 8 px off a corner, the corner).
        let near = self.sketch_reach_pick(p, cx);
        if self.in_sketch_reach(e, p, cx) {
            // (And of points joined at one place the reach's, not the one the GPU's tie gave: live2 hm1223-feel-hook s237, a
            // line's end under the end of the arc drawn on from it.)
            // (And of a slot's end and its sides' ends, whichever disc lies on top: live2 hm1228-sk-slotuser3 s120.)
            let same_place = ed.world_per_px * 1e-3;
            let point = near.filter(|q| *q != e).filter(|q| self.sketch_data(cx).is_some_and(|d| {
                let one_slot_end = || d.sketch.slot_end_at(e).is_some_and(|end| d.sketch.slot_end_at(*q) == Some(end));
                d.sketch.point(*q).is_some_and(|at| d.sketch.point(e).is_none_or(|o| o.distance(at) <= same_place || one_slot_end()))
            }));
            // So does a text's box line over a curve the GPU picked (live2 tx161-majority-1211: tx161-horizontal-mixed s42
            // picks JFB, the frame's bottom, under a line along it).
            // (Found by reach, not by which of the two coincident lines the GPU or a distance tie gives.)
            // (Nor farther off than that curve: live sketch-hover-over-c s33 takes a rectangle's top line, a text 70 px away.)
            let px = |d: &SketchData, x: noshape_sketch::EntityId| match ed.screen_metric() {
                Some(m) => d.sketch.screen_distance_to(x, p, &m),
                None => d.sketch.distance_to(x, p),
            }.map(|v| v / ed.world_per_px);
            let text_line = self.sketch_data(cx).filter(|d| d.text_of_entity(e).is_none() && d.sketch.point(e).is_none()).and_then(|d| {
                let own = px(&d, e)?;
                let lines = d.texts.iter().flat_map(|t| t.box_lines.iter().map(|l| noshape_sketch::EntityId(*l)));
                lines.filter_map(|x| px(&d, x).filter(|v| *v <= own + 0.5).map(|v| (x, v))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(x, _)| x)
            });
            // A curve clearly nearer than the GPU's (live ev1211-polygon-dims-undo-redo s25: on a hexagon's side, its
            // construction circle 1.5 px inside, the side).
            let nearer = near.filter(|q| *q != e).filter(|q| self.sketch_data(cx).is_some_and(|d| {
                d.sketch.point(*q).is_none() && px(&d, *q).zip(px(&d, e)).is_some_and(|(a, b)| a + 0.5 < b)
            }));
            return point.or(text_line).or(nearer).and_then(pick_of).or(id);
        }
        // Past every reach (the GPU's pick holds a line to 9 px): the region under the pointer, as live (8 px off a line
        // inside the rectangle hovers the region); outside it what lies behind the sketch (live fc11d: the Front or Right
        // plane from 7 px out in iso).
        let sketch_own = |i: u32| own(i).is_some() || built.picks.get(i).is_some_and(|t| matches!(&t.reference, Reference::SketchRegion { sketch, .. } if *sketch == ed.feature));
        near.and_then(pick_of).or_else(|| self.sketch_region_pick_at(p)).or_else(|| vp.pick_at_pointer_without(&sketch_own).flatten())
    }

    /// The shown Origin in place of a part's edge or corner the GPU picked under it, unless the part is in front of it
    /// (live2 hm1218-glyphs s270 and s339, seen from below the plate: a click with no tool or the Dimension tool takes
    /// the Origin; live dov357-origin-*, seen from above: the x edge on the top face,
    /// feel's the_dimension_tool_on_the_origin_corner_takes_the_x_edge).
    fn origin_over_part(&self, id: Option<u32>, cx: &App) -> Option<u32> {
        self.sketch.as_ref()?;
        let built = self.built.as_ref()?;
        let t = built.picks.get(id?)?;
        let vp = self.viewport.read(cx);
        let at = vp.pointer_position();
        if !matches!(t.kind, crate::scene_builder::PickKind::Vertex | crate::scene_builder::PickKind::Edge) || !self.origin_under(t, at, cx) {
            return None;
        }
        let (o, d) = vp.ray(at);
        let d = d.normalize_or_zero();
        let px = (vp.ray(at + DVec2::X).0 - o).length();
        let cover = super::behaviors::ORIGIN_COVER_PX * px;
        let front = self.part_pick_depth(&t.reference, o, d, cover).is_some_and(|x| x < (-o).dot(d) - cover);
        if front {
            return None;
        }
        built.picks.ids_for(&Reference::Origin).first().copied()
    }

    /// How far along the ray `o + t d` (`d` a unit vector) the part's edge or corner `r` comes nearest the eye within
    /// `tol` of the ray.
    fn part_pick_depth(&self, r: &Reference, o: DVec3, d: DVec3, tol: f64) -> Option<f64> {
        let p = |a: &[f32; 3]| DVec3::new(f64::from(a[0]), f64::from(a[1]), f64::from(a[2]));
        let near = |q: DVec3| {
            let t = (q - o).dot(d);
            ((q - o - d * t).length() <= tol).then_some(t)
        };
        let body = |b: &&noshape_model::display::BodyDisplay| b.vertex_refs.contains(r) || b.edge_refs.contains(r);
        let b = self.display.bodies.iter().find(body)?;
        if let Some(i) = b.vertex_refs.iter().position(|v| v == r) {
            return near(p(b.mesh.vertices.get(i)?));
        }
        let line = b.mesh.edges.get(b.edge_refs.iter().position(|e| e == r)?)?;
        let closest = |a: DVec3, e: DVec3| {
            let u = e - a;
            let (uu, ud) = (u.length_squared(), u.dot(d));
            let den = uu - ud * ud;
            let s = if den > 1e-18 { (ud * (a - o).dot(d) - u.dot(a - o)) / den } else { 0.0 };
            a + u * s.clamp(0.0, 1.0)
        };
        line.windows(2).flat_map(|w| [p(&w[0]), p(&w[1]), closest(p(&w[0]), p(&w[1]))]).filter_map(near).reduce(f64::min)
    }

    /// What Trim takes at plane point `p`: a lone point in reach, else the nearest curve in reach.
    fn trim_pick_at(&self, p: DVec2, cx: &App) -> Option<noshape_sketch::EntityId> {
        let ed = self.sketch.as_ref()?;
        let d = self.sketch_data(cx)?;
        let sk = &d.sketch;
        let screen = ed.screen_metric();
        let in_reach = sk.entities().filter(|e| d.text_of_entity(e.id).is_none() && self.in_sketch_reach(e.id, p, cx));
        let (points, curves): (Vec<_>, Vec<_>) = in_reach.map(|e| e.id).partition(|e| sk.point(*e).is_some());
        // (A constrained one, on a line's mid-span, lights nothing, nor the line under it: live2 sketch-hover-state-gaps-1211
        // cell 3.)
        if let Some(q) = points.iter().copied().find(|q| sk.users_of_point(*q).is_empty()) {
            return sk.constraints_on(q).is_empty().then_some(q);
        }
        // The end of a curve that meets nothing lights itself, a centre nothing (live2 hms1215-trim-a, -b: the lone line's
        // end lit, the arc's and circle's centres dark).
        let lone_end = |q: &noshape_sketch::EntityId| {
            // (A spline's handle arms aside: live2 hms1215-trim-d jr1, the spline's end lit.)
            let users: Vec<_> = sk.users_of_point(*q).into_iter().filter(|c| sk.entity(*c).is_none_or(|e| e.handle_of.is_none())).collect();
            users.iter().all(|c| sk.meets_nothing(*c)) && users.iter().any(|c| sk.endpoints(*c).is_some_and(|(a, b)| a == *q || b == *q))
        };
        if let Some(q) = points.iter().copied().find(lone_end) {
            return Some(q);
        }
        // A fit point Trim dropped from the selection lights nothing, nor the spline under it (live2 hms1215-trim-d jr1).
        let is_end = |q: &noshape_sketch::EntityId| sk.users_of_point(*q).iter().any(|c| sk.endpoints(*c).is_some_and(|(a, b)| a == *q || b == *q));
        if points.iter().any(|q| ed.trim_dropped.contains(q) && !is_end(q)) {
            return None;
        }
        // A spline's handle tip lights the spline, as its fit point does, not the handle (live2 hms1215-trim-d jr1: the same
        // pixels lit at the tip, the fit point and on the spline).
        if let Some(spline) = points.iter().find_map(|q| sk.users_of_point(*q).into_iter().find_map(|c| sk.entity(c).and_then(|e| e.handle_of))) {
            return Some(spline);
        }
        let dist = |e: noshape_sketch::EntityId| match &screen {
            Some(m) => sk.screen_distance_to(e, p, m),
            None => sk.distance_to(e, p),
        };
        // (A lone curve lights whole too: live2 hms1215-trim-a, -d jr1 the line's middle and the spline, DECISIONS 12-16
        // hms1216-trim-* the arc.)
        curves.into_iter().filter_map(|e| Some((dist(e)?, e))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }

    /// Sketch Mirror before its line: a sketch entity of its own that is no line is no mirror line, the pick passes over
    /// it to what lies behind (live mistake-sketch-mirror-no-line: a click on the selected circle took the Front plane
    /// behind it, the circle mirrored about the horizontal axis).
    fn mirror_skips(&self, e: noshape_sketch::EntityId, cx: &App) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Mirror && !ed.has_mirror_axis())
            && self.sketch_data(cx).is_some_and(|d| d.sketch.entity(e).is_some() && d.sketch.kind(e) != Some(noshape_sketch::EntityKind::Line))
    }

    /// The GPU's hover pick outside sketch mode, held to live's reach for the shown sketches (live2 11-18 hover-p0
    /// ours-1118, live "feel (3D) retaken 11-18"): a sketch point in a part vertex's square round the pointer wins (over its
    /// lines at a corner too), a curve lights within 7 px and stays lit to 10 (the 5 px pick square reached a slanted
    /// line at 8–9). A curve out of reach gives way to what the pick finds without it. Faces and edges keep their own
    /// pick (a sketch point behind a part stays hidden). Curves measured from the pointer pixel's centre to the drawn
    /// polyline (live arc-reach-1203: a click takes a line 6.62 px off, not 6.85).
    pub(super) fn shown_sketch_hover_id(&self, id: Option<u32>, cx: &App) -> Option<u32> {
        const CURVE_REACH: f64 = 6.75;
        const CURVE_HOLD: f64 = 10.5;
        // (Out of the graphics nothing lights by reach: the pointer's last place there is no longer under it.)
        if self.sketch.is_some() || !self.viewport.read(cx).pointer_inside() {
            return id;
        }
        if let Some(beside) = self.face_beside_edges(id, cx) {
            return Some(beside);
        }
        // A dialog field reaches only for what it takes itself: Extrude's "Faces and sketch regions" keeps the pick's
        // own reach, so a small circle's region is picked inside it (qa REGION-PICK-SKETCH-SHOWN, live session-1118).
        let field = self.active_field_filter(cx);
        // Points as the field takes them (live lf115-apex s10: Loft's Profiles, a VERTEX field, takes a circle's centre).
        // A whole-sketch field takes any of them for its sketch (live tg110-align-point s9: a corner toggles Sketch 1 off).
        let whole = field.is_some_and(super::behaviors::whole_sketch_field);
        let takes_points = whole || field.is_none_or(|f| super::kind_matches(crate::scene_builder::PickKind::SketchPoint, &Reference::Origin, f));
        let takes_curves = whole || field.is_none_or(|f| f.intersects(noshape_model::params::QueryFilter::SKETCH_EDGE));
        let Some(built) = self.built.as_ref() else { return id };
        // The pick itself passes over a shown sketch's points and curves the field doesn't take (the centre point's
        // own pick covers a small disc's middle).
        let kind = |i: u32| {
            let r = &built.picks.get(i)?.reference;
            let Reference::SketchEntity { sketch, entity } = r else { return None };
            let s = self.display.sketches.iter().find(|s| s.feature == *sketch)?;
            Some(s.points.iter().any(|q| q.entity == *entity))
        };
        // A region field takes a curve for the region it bounds, at the curve's reach (live fc-1120 (3): lit 6 px outside).
        let bounds_region = |i: u32| field.zip(built.picks.get(i)).is_some_and(|(f, t)| self.curve_region(&t.reference, f).is_some());
        let refused = |i: u32| kind(i).is_some_and(|point| if point { !takes_points } else { !takes_curves && !bounds_region(i) });
        let takes_curves = takes_curves || field.is_some_and(|f| f.intersects(noshape_model::params::QueryFilter::SKETCH_REGION));
        let id = match id {
            Some(i) if refused(i) => self.viewport.read(cx).pick_at_pointer_without(&refused).flatten(),
            _ => id,
        };
        if !takes_points && !takes_curves {
            return id;
        }
        let target = id.and_then(|i| built.picks.get(i)).map(|t| t.reference.clone());
        let selected = self.hover.as_ref().is_some_and(|h| matches!(h, Reference::SketchEntity { .. }) && self.selection.contains(h));
        let open = matches!(&target, None | Some(Reference::SketchEntity { .. } | Reference::SketchRegion { .. } | Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }))
            || selected && matches!(&target, Some(Reference::Face(_)));
        if !open {
            return id;
        }
        let vp = self.viewport.read(cx);
        let at = vp.pointer_position();
        let screen = |q: &[f32; 3]| vp.project(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
        let shown = || self.display.sketches.iter().filter(|s| !s.hidden && !s.on_flat);
        let point = shown()
            .flat_map(|s| s.points.iter().map(move |q| (s.feature, q)))
            .filter_map(|(f, q)| Some((f, q.entity, screen(&q.position)?)))
            // The pointer's pixel -7 to +6 px from the point's rounded place on both axes (live hover-pick-1120 sk-along /
            // sk-perp, as a vertex: vertex-reach-1209).
            .filter(|(_, _, q)| takes_points && vp.pointer_in_vertex_square(*q))
            .min_by(|a, b| a.2.distance(at).total_cmp(&b.2.distance(at)))
            .and_then(|(f, e, _)| built.picks.ids_for(&Reference::SketchEntity { sketch: f, entity: e }).first().copied());
        if point.is_some() {
            return point;
        }
        // A curve's distance from the pointer on screen (its drawn polyline); None for a point or no shown sketch.
        let centre = at.floor() + 0.5;
        let curve_distance = |r: &Reference| -> Option<f64> {
            let Reference::SketchEntity { sketch, entity } = r else { return None };
            let s = shown().find(|s| s.feature == *sketch)?;
            let pts: Vec<DVec2> = s.curves.iter().filter(|c| c.entity == *entity).flat_map(|c| c.points.windows(2)).flat_map(|w| [screen(&w[0]), screen(&w[1])]).collect::<Option<_>>()?;
            pts.chunks(2).map(|w| centre.distance(closest_on_segment(centre, w[0], w[1]))).min_by(f64::total_cmp)
        };
        if !takes_curves {
            return id;
        }
        let out_of_reach = |i: u32| refused(i) || built.picks.get(i).and_then(|t| curve_distance(&t.reference)).is_some_and(|d| d > CURVE_REACH);
        let picked = match id {
            Some(i) if out_of_reach(i) => vp.pick_at_pointer_without(&out_of_reach).flatten(),
            _ => id,
        };
        let picked = self.region_beside_curve(picked, cx).or(picked);
        // The lit curve holds unless the pick found another sketch curve, a face or an edge; a selected one holds over a
        // face too, the pointer going along it (live2 dc574-dblmid-sel s23: jumped to its middle through the top face,
        // nothing else lights; hm1216-lmid: the click there removes it).
        let open = |i: Option<u32>| i.and_then(|i| built.picks.get(i)).is_none_or(|t| match t.reference {
            Reference::Face(_) => selected,
            Reference::SketchEntity { .. } | Reference::Edge(_) | Reference::Vertex(_) => false,
            _ => true,
        });
        match self.hover.as_ref().filter(|h| open(picked) && curve_distance(h).is_some_and(|d| d <= CURVE_HOLD)) {
            Some(h) => built.picks.ids_for(h).first().copied().or(picked),
            None => picked,
        }
    }

    /// The face a field without edges takes instead of face `id` under the pointer where that is a strip under 3.2 px wide:
    /// the one seen beside it, alike with every tool (live hm1226-strip-face to -strip-face5: its limit lies between 3.0 and
    /// 3.8 px, by the pixel hit). None: `id` itself.
    pub(super) fn face_beside_edges(&self, id: Option<u32>, cx: &App) -> Option<u32> {
        use crate::scene_builder::PickKind;
        const OWN_FROM_PX: f64 = 3.2;
        // (More of the face than so thin a strip has in the square, at any slant: not looked into.)
        const COVERED_PX: usize = 60;
        if !self.faces_only_field(cx) {
            return None;
        }
        let picks = &self.built.as_ref()?.picks;
        let face = picks.get(id?).filter(|t| t.kind == PickKind::Face)?;
        let vp = self.viewport.read(cx);
        let steps = || (-5..=5).flat_map(|y| (-5..=5).map(move |x| DVec2::new(f64::from(x), f64::from(y))));
        if steps().filter(|by| vp.id_beside_pointer(*by) == id).count() > COVERED_PX {
            return None;
        }
        let at = vp.pointer_position();
        let screen = |q: &[f32; 3]| vp.project(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
        let edges = noshape_scene::builder::face_edges(&self.display, &face.reference);
        let lines: Vec<[DVec2; 2]> = self.display.bodies.iter().filter(|b| !b.hidden)
            .flat_map(|b| b.edge_refs.iter().zip(&b.mesh.edges))
            .filter(|(e, _)| edges.contains(e))
            .flat_map(|(_, l)| l.windows(2))
            .filter_map(|w| Some([screen(&w[0])?, screen(&w[1])?]))
            .filter(|l| closest_on_segment(at, l[0], l[1]).distance(at) < 10.0)
            .collect();
        // (The face is under the pointer: a middle that near needs no pixel of its own.)
        strip_width(&lines, at, |q| q.distance(at) <= 1.0 || vp.id_beside_pointer(q - at) == id).filter(|w| *w < OWN_FROM_PX)?;
        let taken = |i: u32| Some(i) != id && picks.get(i).is_some_and(|t| t.kind == PickKind::Face) && !self.field_refuses(i, cx);
        area_seen_between(&FACES_SEEN, &lines, at, |q| vp.id_beside_pointer(q - at).filter(|i| taken(*i)))
    }

    /// The region a region field takes for the shown curve `id` under the pointer: as live's pick, one seen beside the
    /// sketch's lines (a strip its two lines cover gives the region around it: live hm1224-thinmass s173, 3.4 px wide);
    /// else the one under the pointer. None: the curve's own.
    fn region_beside_curve(&self, id: Option<u32>, cx: &App) -> Option<u32> {
        let field = self.active_field_filter(cx)?;
        let built = self.built.as_ref()?;
        let curve = &built.picks.get(id?)?.reference;
        self.curve_region(curve, field)?;
        let vp = self.viewport.read(cx);
        let of = |r: &Reference| if let Reference::SketchRegion { sketch, .. } | Reference::SketchEntity { sketch, .. } = r { Some(*sketch) } else { None };
        let seen = || {
            let sketch = self.display.sketches.iter().find(|s| Some(s.feature) == of(curve))?;
            let at = vp.pointer_position();
            let near = |q: &[DVec2]| {
                let (lo, hi) = q.iter().fold((q[0], q[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
                lo.cmple(at + 8.0).all() && hi.cmpge(at - 8.0).all()
            };
            let screen = |q: &[f32; 3]| vp.project(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
            let lines: Vec<[DVec2; 2]> = sketch.curves.iter().flat_map(|c| c.points.windows(2)).filter_map(|w| Some([screen(&w[0])?, screen(&w[1])?])).filter(|w| near(w)).collect();
            let mut areas: Vec<(usize, [DVec2; 3])> = Vec::new();
            for (k, r) in sketch.regions.iter().enumerate() {
                let p = |i: u32| r.positions.get(i as usize).and_then(screen);
                areas.extend(r.indices.as_chunks::<3>().0.iter().filter_map(|t| Some([p(t[0])?, p(t[1])?, p(t[2])?])).filter(|t| near(t)).map(|t| (k, t)));
            }
            let region = area_seen_between(&REGIONS_SEEN, &lines, at, |q| areas.iter().find(|(_, t)| in_triangle(q, t)).map(|(k, _)| *k))?;
            let key = sketch.regions[region].key.clone();
            built.picks.ids_for(&Reference::SketchRegion { sketch: sketch.feature, key }).first().copied()
        };
        if let Some(seen) = seen() {
            return Some(seen);
        }
        let (o, d) = vp.ray(vp.pointer_position());
        let (_, under) = super::nearest_region_hit(&self.display, &self.sketches_pickable_now(), o, d)?;
        built.picks.ids_for(&under).first().copied().filter(|_| of(&under) == of(curve))
    }

    /// The pick id of the open sketch's smallest region under plane point `p` (its displayed triangles).
    /// A letter's outline of text `text` within reach of the pointer (an edge's 6 px over a region): live tx186 takes
    /// the O's hole 8.9 px off its outline as the text's region, 2.5 px off as the outline.
    fn text_outline_near(&self, text: u32) -> bool {
        self.sketch.as_ref().and_then(|ed| ed.cursor).is_some_and(|p| self.text_outline_within(text, p, 6.0))
    }

    /// Whether the text of `e` (a letter's curve or one of its box's lines) is at sketch point `p`: one of its letters there,
    /// or a line of a letter or of its box within a pick's reach.
    fn text_under(&self, e: noshape_sketch::EntityId, p: DVec2, cx: &App) -> bool {
        const REACH_PX: f64 = 10.0;
        let (Some(ed), Some(d)) = (self.sketch.as_ref(), self.sketch_data(cx)) else { return false };
        let Some(t) = d.text_of_entity(e) else { return false };
        let letter = self.letter_region_at(p).and_then(|k| text_letter_glyph(&k)).and_then(|g| d.text_of_entity(g));
        let mut lines = d.texts.iter().filter(|x| x.id == t).flat_map(|x| x.box_lines.iter().copied());
        letter == Some(t)
            || self.text_outline_within(t, p, REACH_PX)
            || lines.any(|l| d.sketch.curve(noshape_sketch::EntityId(l)).is_some_and(|c| c.closest(p).2 <= ed.world_per_px * REACH_PX))
    }

    /// Whether an outline of text `text`'s letters is within `reach` px of sketch point `p`.
    fn text_outline_within(&self, text: u32, p: DVec2, reach: f64) -> bool {
        let Some(ed) = self.sketch.as_ref() else { return false };
        let Some(shown) = self.display.sketches.iter().find(|s| s.feature == ed.feature) else { return false };
        let ours = noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(noshape_sketch::text::glyph_id_base(text)));
        let local = |q: &[f32; 3]| ed.frame.to_local(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
        let reach = ed.world_per_px * reach;
        shown.curves.iter().filter(|c| noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(c.entity)) == ours).any(|c| {
            c.points.windows(2).any(|w| {
                let (a, b) = (local(&w[0]), local(&w[1]));
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
                (a + (b - a) * t).distance(p) <= reach
            })
        })
    }

    /// The straight letter outline of `text` the cursor is beside, within `reach` px, a nearer curve notwithstanding (live
    /// hm1217-tdel-dt-n1 s74: 5.1 px over the e's bar, 2.9 px off its bowl), else the nearest outline when it is straight:
    /// its direction in the world (live tx466-rightclick-edit s26: a right-click on the A's stroke has Align view with
    /// vertical axis).
    fn text_outline_line_near(&self, text: u32, reach: f64) -> Option<DVec3> {
        let ed = self.sketch.as_ref()?;
        let (p, shown) = (ed.cursor?, self.display.sketches.iter().find(|s| s.feature == ed.feature)?);
        let ours = noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(noshape_sketch::text::glyph_id_base(text)));
        let local = |q: &[f32; 3]| ed.frame.to_local(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
        let reach = ed.world_per_px * reach;
        let off = |pts: &[[f32; 3]]| {
            pts.windows(2).map(|w| {
                let (a, b) = (local(&w[0]), local(&w[1]));
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
                (a + (b - a) * t).distance(p)
            }).fold(f64::INFINITY, f64::min)
        };
        let ends = |c: &&noshape_model::display::SketchCurveDisplay| Some((local(c.points.first()?), local(c.points.last()?)));
        let straight = |c: &&noshape_model::display::SketchCurveDisplay| {
            ends(c).is_some_and(|(a, b)| (b - a).length() > 0.0 && c.points.iter().all(|q| (local(q) - a).perp_dot((b - a).normalize()).abs() < ed.world_per_px * 0.01))
        };
        let beside = |c: &&noshape_model::display::SketchCurveDisplay| ends(c).is_some_and(|(a, b)| (0.0..=(b - a).length_squared()).contains(&(p - a).dot(b - a)));
        let near: Vec<_> = shown.curves.iter().filter(|c| noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(c.entity)) == ours).filter(|c| off(&c.points) <= reach).collect();
        let by_reach = |a: &&noshape_model::display::SketchCurveDisplay, b: &&noshape_model::display::SketchCurveDisplay| off(&a.points).total_cmp(&off(&b.points));
        let c = near.iter().copied().filter(|c| straight(c) && beside(c)).min_by(by_reach).or_else(|| near.iter().copied().min_by(by_reach).filter(straight))?;
        let (a, b) = ends(&c)?;
        Some(ed.frame.to_world(b) - ed.frame.to_world(a))
    }

    /// A piece of the face the open sketch sits on outside its loops (not one of its own regions).
    fn is_imprinted_region(&self, r: &Reference) -> bool {
        let Reference::SketchRegion { sketch, key } = r else { return false };
        self.display.sketches.iter().find(|s| s.feature == *sketch).is_some_and(|s| s.regions.iter().any(|x| x.imprinted && x.key == *key))
    }

    fn sketch_region_pick_at(&self, p: DVec2) -> Option<u32> {
        let ed = self.sketch.as_ref()?;
        let shown = self.display.sketches.iter().find(|s| s.feature == ed.feature)?;
        let local = |q: &[f32; 3]| ed.frame.to_local(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
        let inside = |a: DVec2, b: DVec2, c: DVec2| {
            let s = |u: DVec2, v: DVec2| (v - u).perp_dot(p - u);
            let (x, y, z) = (s(a, b), s(b, c), s(c, a));
            (x >= 0.0 && y >= 0.0 && z >= 0.0) || (x <= 0.0 && y <= 0.0 && z <= 0.0)
        };
        let region = shown
            .regions
            .iter()
            .filter(|r| r.indices.as_chunks::<3>().0.iter().any(|t| inside(local(&r.positions[t[0] as usize]), local(&r.positions[t[1] as usize]), local(&r.positions[t[2] as usize]))))
            .min_by(|a, b| a.area.total_cmp(&b.area))?;
        self.built.as_ref()?.picks.ids_for(&Reference::SketchRegion { sketch: ed.feature, key: region.key.clone() }).first().copied()
    }

    fn snap_to_hover(&mut self, hover: Option<&Reference>, cx: &mut Context<Self>) {
        if !self.sketch.as_ref().is_some_and(|ed| ed.tool.draws()) {
            return;
        }
        let Some(data) = self.sketch_data(cx) else { return };
        let before = self.sketch.as_ref().and_then(|ed| ed.inference.clone());
        let Some(ed) = self.sketch.as_mut() else { return };
        ed.reinfer(&data.sketch);
        let (cursor, shift) = (ed.cursor, ed.shift_held);
        let own = hover.is_some_and(|r| matches!(r, Reference::SketchEntity { sketch, .. } if Some(*sketch) == self.sketch.as_ref().map(|ed| ed.feature)));
        if !shift
            && let Some(c) = cursor
            && let Some(snap) = self.unhovered_snap(hover.and_then(|r| self.model_snap_of(r, c, self.viewport.read(cx))), own, c, self.viewport.read(cx))
            && let Some(ed) = &mut self.sketch
        {
            ed.apply_external_snap(snap);
        }
        // A line lit after the last move wakes once rested on, with no move to wake it (a loaded machine's late hover).
        if let Some(wait) = self.sketch.as_ref().and_then(|ed| ed.edge_wake_due()) {
            self.ui.edge_wake_task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait + std::time::Duration::from_millis(1)).await;
                let _ = this.update(cx, |this, cx| {
                    if this.sketch.as_mut().is_some_and(|ed| ed.wake_rested_edge()) {
                        let hover = this.hover.clone();
                        this.snap_to_hover(hover.as_ref(), cx);
                    }
                });
            }));
        }
        if self.sketch.as_ref().and_then(|ed| ed.inference.as_ref()) != before.as_ref() {
            self.refresh_scene(false, cx);
            cx.notify();
        }
    }

    /// Fixes the sketch frame like Onshape's sketch plane display
    /// (`updateBounds`): centred on the bounds centre of the sketch plane's
    /// entity (a plane, face or mate connector), or, when that is off screen,
    /// where the ray through the graphics area's centre meets the plane.
    fn place_sketch_frame(&mut self, plane: Option<&Reference>, cx: &App) {
        let Some(ed) = self.sketch.as_ref().filter(|ed| ed.frame_bounds.is_none()) else { return };
        let vp = self.viewport.read(cx);
        let size = vp.size();
        if size.y < 1.0 {
            return;
        }
        let frame = ed.frame;
        let center = plane.and_then(|r| {
            if let Some(pl) = self.display.planes.iter().find(|p| &p.reference == r) {
                return Some(pl.frame.origin);
            }
            if let Some(c) = self.display.connectors.iter().find(|c| &c.reference == r) {
                return Some(c.origin);
            }
            let body = self.display.bodies.iter().chain(&self.display.context_bodies).find(|b| b.face_refs.contains(r))?;
            let face = body.face_refs.iter().position(|f| f == r)?;
            let &(first, count) = body.mesh.face_ranges.get(face)?;
            let idx = body.mesh.indices.get(first as usize..(first + count) as usize)?;
            let mut lo = DVec3::splat(f64::INFINITY);
            let mut hi = DVec3::splat(f64::NEG_INFINITY);
            for &i in idx {
                let q = DVec3::from(body.mesh.positions[i as usize].map(f64::from));
                lo = lo.min(q);
                hi = hi.max(q);
            }
            (lo.x <= hi.x).then(|| (lo + hi) * 0.5)
        });
        let mut center = center.map_or(DVec2::ZERO, |c| frame.to_local(c));
        let on_screen = vp.project(frame.to_world(center)).is_some_and(|q| q.x >= 0.0 && q.x < size.x && q.y >= 0.0 && q.y < size.y);
        if !on_screen {
            // Onshape intersects only rays at least 15 degrees off the plane
            // (sin 15 = 0.258819).
            let (o, d) = vp.ray(size * 0.5);
            if d.normalize_or_zero().dot(frame.normal).abs() >= 0.258819
                && let Some(q) = frame.intersect_ray(o, d)
            {
                center = frame.to_local(q);
            }
        }
        let wpp = vp.camera.world_per_pixel(size.y);
        if let Some(ed) = &mut self.sketch {
            ed.world_per_px = wpp;
            ed.place_frame(center, size.y);
            ed.screen_map = sketch_screen_map(vp, ed);
        }
    }

    /// The GPU's hover pick in sketch mode (and again on each move while it stands: `sketch_gpu_hover`), resolved by
    /// [`Self::sketch_hover_id`] and applied.
    /// The plane (not the sketch's own) whose outline lies nearest a viewport point, within `reach` px, and its pick id.
    fn plane_by_outline(&self, at: DVec2, reach: f64, vp: &Entity<Viewport>, cx: &App) -> Option<(Reference, u32)> {
        let picks = &self.built.as_ref()?.picks;
        let vp = vp.read(cx);
        self.display
            .planes
            .iter()
            .filter(|q| !self.is_own_sketch_plane(&q.reference, cx))
            .filter_map(|q| Some((plane_outline_px(q, at, vp), q.reference.clone(), *picks.ids_for(&q.reference).first()?)))
            .filter(|(d, ..)| *d <= reach)
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, r, id)| (r, id))
    }

    /// Whether the resolved pick is an entity of the open sketch.
    fn picks_own_sketch_entity(&self, id: Option<u32>) -> bool {
        matches!(id.and_then(|i| self.built.as_ref()?.picks.get(i)).map(|t| &t.reference), Some(Reference::SketchEntity { sketch, .. }) if self.sketch.as_ref().is_some_and(|s| s.feature == *sketch))
    }

    /// A glyph's clear margin gives way to the point its tile by the pointer stands for, a curve through that point, a
    /// point coincident with it, or the ends of its line (live te152-glyph-rim: a circle's rim 1 px below its centre's
    /// glyph lights the circle), not to a curve through a point it is tied to (live te150-trim-arc: a line started on an
    /// arc's centre, on the arc 2 px right of their Coincident's tile the tile lights and Trim's click misses), its own
    /// line, the line whose end it stands for (live te150e-r1b, -r2b: Trim's click 3 px below that end's Horizontal tile
    /// misses) or another curve, even one the constraint ties (live
    /// te152-glyph-dim: 3 px past the upright line's Vertical tile the tile lights; te150h-c7-glyphs, te150e-t7: on the
    /// level line too).
    fn glyph_yields_to(&self, glyph: noshape_sketch::ConstraintId, id: Option<u32>, cx: &App) -> bool {
        if !self.picks_own_sketch_entity(id) {
            return false;
        }
        let Some(Reference::SketchEntity { entity, .. }) = id.and_then(|i| self.built.as_ref()?.picks.get(i)).map(|t| &t.reference) else { return false };
        let picked = noshape_sketch::EntityId(*entity);
        let at = self.viewport.read(cx).pointer_position();
        let off = |b: &(noshape_sketch::ConstraintId, noshape_sketch::EntityId, f32, f32)| {
            let (x, y) = (at.x as f32, at.y as f32);
            (b.2 - x).max(x - b.2 - 20.0).max(0.0).hypot((b.3 - y).max(y - b.3 - 20.0).max(0.0))
        };
        let Some(owner) = self.ui.glyph_boxes.iter().filter(|b| b.0 == glyph).min_by(|a, b| off(a).total_cmp(&off(b))).map(|b| b.1) else { return true };
        let Some(data) = self.sketch_data(cx) else { return true };
        // A copy at the constraint's other point, which selects nothing, gives way to any point (live ea167-delete s28,
        // pg191-ellarc-delete s32: an elliptical arc's end 2 px right of the copy above its centre).
        if data.sketch.kind(picked) == Some(noshape_sketch::EntityKind::Point)
            && self.sketch.as_ref().is_some_and(|ed| ed.constraint_glyphs(&data).iter().any(|g| g.constraint == glyph && g.entity == owner && g.inert))
        {
            return true;
        }
        let refs = |e: noshape_sketch::EntityId| data.sketch.entity(e).map(|e| e.point_refs()).unwrap_or_default();
        let mut tied: Vec<_> = data.sketch.constraints().filter_map(|c| match c.kind {
            noshape_sketch::ConstraintKind::Coincident { a, b } if a == owner => Some(b),
            noshape_sketch::ConstraintKind::Coincident { a, b } if b == owner => Some(a),
            _ => None,
        }).collect();
        tied.push(owner);
        // A curve through a point tied to the owner point, unless that is another curve's point (live te150-trim-arc),
        // not through a point held on the owner curve (live te150-trim-twice: a trimmed line's end on the upright).
        let lone = data.sketch.kind(owner) == Some(noshape_sketch::EntityKind::Point) && !data.sketch.entities().any(|e| e.id != picked && e.point_refs().contains(&owner));
        // A corner's Coincident tile keeps its margin over the corner itself (live2 hm1225-corner-glyph: 4 to 7 px inside
        // an L the tile and both lines light, not the point; 9 of 9).
        let line_end = |e: noshape_sketch::EntityId| {
            data.sketch.entities().any(|c| matches!(c.kind(), noshape_sketch::EntityKind::Line | noshape_sketch::EntityKind::Arc) && c.point_refs().contains(&e))
        };
        // (Two lines drawn on from one another share the corner's point.)
        let shared = data.sketch.entities().filter(|c| matches!(c.kind(), noshape_sketch::EntityKind::Line | noshape_sketch::EntityKind::Arc) && c.point_refs().contains(&owner)).count() > 1;
        if (tied.len() > 1 || shared) && tied.contains(&picked) && tied.iter().all(|t| line_end(*t)) {
            return false;
        }
        let line = data.sketch.kind(picked) == Some(noshape_sketch::EntityKind::Line);
        tied.iter().any(|t| (picked == *t && (*t != owner || refs(owner).is_empty())) || (refs(picked).contains(t) && if *t == owner { !line } else { lone }) || refs(*t).contains(&picked))
    }

    /// The sketch's own geometry (a point or a curve) picked under the pointer, close enough to take it from a label.
    /// Live sk553-dim-hover-line-tool: with a drawing tool active a dimension's label neither lights on hover nor
    /// takes a press (the tool draws there); with Trim or Offset neither (live2 sketch-hover-state-gaps-1211 cells 3, 4).
    pub(super) fn labels_inert(&self) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.tool.draws() || matches!(ed.tool, Tool::Trim | Tool::Offset))
    }

    /// The Dimension tool has something picked: its next press places the label or picks geometry, so another dimension's
    /// label under the pointer doesn't light (live2 hm1221-userflow4 s376: the circle's centre under one lights, and is
    /// picked).
    fn placing_dimension(&self) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Dimension && !ed.tool_picks().is_empty())
    }

    /// The Dimension tool on the sketch's own geometry: it is lit and picked through another dimension's label (live2
    /// hm1223-feel-hookP s234: an arc under a digit of the width).
    fn dimensioning_geometry(&self) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Dimension && matches!(&self.hover, Some(Reference::SketchEntity { sketch, .. }) if *sketch == ed.feature))
    }

    /// The open sketch's entity scene pick `id` stands for.
    fn sketch_entity_of_pick(&self, id: u32) -> Option<noshape_sketch::EntityId> {
        let feature = self.sketch.as_ref()?.feature;
        match self.built.as_ref()?.picks.get(id).map(|t| &t.reference)? {
            Reference::SketchEntity { sketch, entity } if *sketch == feature => Some(noshape_sketch::EntityId(*entity)),
            _ => None,
        }
    }

    /// Nothing under the pointer hovers until it moves (an entity just mirrored, a chain ended by Esc).
    fn hold_sketch_hover(&mut self, at: DVec2) {
        self.ui.sketch_hover_held_at = Some(at);
        self.ui.sketch_hover_kept = None;
        self.hover = None;
        if let Some(ed) = &mut self.sketch {
            ed.hover = None;
            if !ed.mid_draw() {
                ed.inference = None;
            }
        }
    }

    /// A key changed the sketch under the still pointer: what was lit and is still there stays lit, nothing else lights
    /// until the pointer moves (live2 hoverundo: undo, redo, Delete; a dragged end follows its undo).
    pub(super) fn hold_hover_after_key(&mut self, lit: Option<noshape_sketch::EntityId>, cx: &App) {
        let kept = lit.filter(|e| self.sketch_data(cx).is_some_and(|d| d.sketch.entity(*e).is_some()));
        self.hold_sketch_hover(self.viewport.read(cx).pointer_position());
        self.ui.sketch_hover_held_by_esc = false;
        self.keep_sketch_hover(kept);
    }

    fn keep_sketch_hover(&mut self, kept: Option<noshape_sketch::EntityId>) {
        self.ui.sketch_hover_kept = kept;
        if let Some(ed) = &mut self.sketch {
            ed.hover = kept;
        }
    }

    /// A fillet or chamfer made, or its box's value entered: nothing lights under the still pointer (live2 hm1221-userflow4
    /// s211-s221).
    fn hold_hover_after_corner(&mut self, cx: &App) {
        if self.sketch.as_ref().is_some_and(|ed| matches!(ed.tool, Tool::Fillet | Tool::Chamfer)) {
            self.hold_sketch_hover(self.viewport.read(cx).pointer_position());
            self.ui.sketch_hover_held_by_esc = false;
        }
    }

    /// Whether a right press at window point `at` opens the menu of the glyph whose tile is at (`bx`, `by`): only the
    /// tile's middle does (live2 12-23, 1 px scan: a 20 px tile lights and takes a click 5 px past its edges, its menu
    /// opens from 5 px inside them; between the two the menu is that of what lies behind).
    fn right_press_on_tile(&self, at: Point<Pixels>, bx: f32, by: f32, cx: &App) -> bool {
        let o = self.viewport.read(cx).origin();
        let inside = |v: Pixels, b: f32| (b + GLYPH_MARGIN..b + 20.0 - GLYPH_MARGIN).contains(&f32::from(v));
        inside(at.x - o.x, bx) && inside(at.y - o.y, by)
    }

    /// The glyph `c`, lit under the pointer, gives the hover to what lies behind it.
    fn light_behind_glyph(&mut self, c: noshape_sketch::ConstraintId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ed) = self.sketch.as_mut().filter(|ed| ed.hover_constraint == Some(c)) {
            ed.hover_constraint = None;
        }
        let Some((gpu_id, _)) = self.ui.sketch_gpu_hover else { return };
        let vp = self.viewport.clone();
        self.ui.glyph_through = true;
        self.sketch_hover(gpu_id, &vp, window, cx);
        self.ui.glyph_through = false;
    }

    /// The letter that lights the whole text of `r`, a letter's outline or a line of the text's box.
    fn whole_text_of(&self, r: &Reference, cx: &App) -> Option<Vec<u32>> {
        let ed = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Select)?;
        let Reference::SketchEntity { sketch, entity } = r else { return None };
        let text = self.sketch_data(cx).filter(|_| *sketch == ed.feature)?.text_of_entity(noshape_sketch::EntityId(*entity))?;
        Some(vec![0, (noshape_sketch::text::glyph_id_base(text) << 1) | 1])
    }

    pub(super) fn sketch_hover(&mut self, gpu_id: Option<u32>, vp: &Entity<Viewport>, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // A pick from another place ends the hold, its move not seen yet.
        if let Some(at) = self.ui.sketch_hover_held_at.filter(|at| at.distance(vp.read(cx).pointer_position()) <= 0.5) {
            // Kept for the move that ends the hold: the pick may stay the same id, which the viewport says only once.
            self.ui.sketch_gpu_hover = Some((gpu_id, None));
            let kept = self.ui.sketch_hover_kept;
            self.hold_sketch_hover(at);
            self.keep_sketch_hover(kept);
            self.refresh_scene(false, cx);
            return true;
        }
        let id = &self.sketch_hover_id(gpu_id, cx);
        let id = &match self.ui.sketch_hover_spent {
            Some(spent) if id.is_some_and(|i| self.sketch_entity_of_pick(i) == Some(spent)) => None,
            Some(_) => {
                self.ui.sketch_hover_spent = None;
                *id
            }
            None => *id,
        };
        self.ui.sketch_gpu_hover = Some((gpu_id, *id));
        // A glyph's clear margin (not its tile) gives way to the open sketch's entity under the pointer (live sk2-1121
        // dim-circle-rims: a 5 mm circle's rim 1 px below its glyph's tile lights the circle).
        let at = vp.read(cx).pointer_position();
        // (A right press the tiles let through: what lies behind them.)
        let through = self.ui.glyph_through;
        let row = !through && self.glyph_under(at).1;
        let tile = self.ui.glyph_tile.filter(|_| !through);
        let own = self.picks_own_sketch_entity(*id);
        let lit = self.sketch.as_ref().and_then(|ed| ed.hover_constraint);
        let yields = lit.is_some_and(|c| self.glyph_yields_to(c, *id, cx));
        // A margin given way on the move to a pick that has gone stale is taken back by this pick.
        let on_label = self.ui_ref().is_some_and(|u| u.label_hover.is_some());
        let regained = (tile.is_none() && !row && lit.is_none() && !on_label && !through)
            .then(|| self.glyph_margin_under(at, None))
            .flatten()
            .filter(|c| !self.glyph_yields_to(*c, *id, cx));
        if let Some(ed) = &mut self.sketch {
            match tile {
                None if regained.is_some() => {
                    ed.hover_constraint = regained;
                    self.ui.glyph_yielded = None;
                }
                None if yields => {
                    if let Some(c) = ed.hover_constraint.take() {
                        self.ui.glyph_yielded = Some(c);
                    }
                }
                Some(c) if self.ui.glyph_yielded.is_some() => {
                    ed.hover_constraint = Some(c);
                    self.ui.glyph_yielded = None;
                }
                _ => {}
            }
        }
        // A dimension's label keeps the hover over the sketch's geometry under it, a line's end point too (live2
        // label-over-curve-1211: 0/12 lit or picked), but for the Dimension tool.
        let dimensioning = own && self.sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Dimension);
        if let Some(label) = self.ui_ref().and_then(|u| u.label_hover).filter(|_| dimensioning)
            && let Some(ed) = self.sketch.as_mut().filter(|ed| ed.hover_constraint == Some(label))
        {
            ed.hover_constraint = None;
        }
        if let Some(label) = self.ui_ref().and_then(|u| u.label_hover).filter(|_| !row && tile.is_none() && !dimensioning)
            && let Some(ed) = self.sketch.as_mut().filter(|ed| ed.hover_constraint.is_none())
        {
            ed.hover_constraint = Some(label);
            ed.hover = None;
        }
        // A dimension's line lit on the move before the pick came gives way to the sketch's geometry picked under it (live
        // sk-hover-matrix-1123 DL / DE; speed-1125 S50: the width's extension line ends on the corner).
        let line = self.ui_ref().and_then(|u| u.dim_line_hover).filter(|c| own && self.sketch.as_ref().is_some_and(|s| s.hover_constraint == Some(*c)));
        if line.is_some() {
            if let Some(u) = self.ui_mut() {
                u.dim_line_hover = None;
            }
            if let Some(ed) = &mut self.sketch {
                ed.hover_constraint = None;
            }
        }
        // While a glyph/label is hovered (or the pointer is between a row's glyphs), the geometry under it isn't.
        if self.sketch.as_ref().is_some_and(|s| s.hover_constraint.is_some()) || (row && (tile.is_some() || !own)) {
            if self.hover.take().is_some() {
                self.refresh_scene(false, cx);
            }
            return true;
        }
        let mut r = id.and_then(|id| self.built.as_ref()?.picks.get(id).map(|t| t.reference.clone()));
        let mut pick = *id;
        // With entities picked for a dimension a plane lights by its outline only, the nearest within reach, whichever
        // plane's face is under the pointer: ~2 px (live dimplane-1122, behaviours "psui plane while dimensioning":
        // qa walk 1's (72, -3) inside Front lights nothing), 6 px with an ellipse picked (live plane-behind-1121); just
        // outside every face too (live sketch-fully-defined: Right's outline 1.5 px off).
        if let Some(plane) = self.dimension_plane(r.as_ref(), vp, cx) {
            (r, pick) = plane.map_or((None, None), |(r, id)| (Some(r), Some(id)));
        }
        // Live Onshape: the sketch's own plane (or face) is never
        // pre-highlighted while sketching on it, except a face for
        // Use, which projects its edges (qa5 CTX-USE).
        let use_face = self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Use) && matches!(r, Some(Reference::Face(_)));
        // Live (live2 11-17 tools-planes, hm1218-facelit, hm1218-linelit): while a drawing tool is active no plane,
        // region or model face pre-highlights, before the first click, mid-shape and with lines drawn alike; sketch
        // entities, the origin and model edges / vertices do. Faces light once Escape ends the tool.
        let drawing = self.sketch.as_ref().is_some_and(|s| s.tool.draws())
            && matches!(r, Some(Reference::Face(_) | Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::SketchRegion { .. }));
        // (Nor a plane parallel to it: live2 hm1219-pointpick-model s27, t1 = t2: in a sketch on the block's top face the Top
        // plane under the pointer stays dark and the click clears the selection.)
        let parallel = r.as_ref().is_some_and(|r| self.parallel_to_sketch_plane(r));
        // Nor a region while a dimension is being placed over it (live2 hm1221-userflow4 s249, s283, s303, s352; with nothing
        // picked it lights).
        let placing = self.placing_dimension() && matches!(r, Some(Reference::SketchRegion { .. }));
        if drawing || placing || parallel || self.over_extended_line(cx) || (!use_face && r.as_ref().is_some_and(|r| self.is_own_sketch_plane(r, cx))) {
            if self.hover.take().is_some() {
                self.refresh_scene(false, cx);
            }
            if let Some(ed) = &mut self.sketch {
                ed.hover_region = None;
                ed.hover = None;
            }
            self.track_acquired(cx);
            self.snap_to_hover(None, cx);
            return true;
        }
        // A right press through a tile's rim lights the whole text, not the outline or box line of it there (live2
        // hm1217-tcnt-abc-n2, -tcnt-il-n2, -tdel-ab-n2: "Delete 2 sketch entities" within 5 px of the text's tile and no
        // further).
        if let Some(letter) = r.as_ref().filter(|_| through).and_then(|r| self.whole_text_of(r, cx)) {
            if let Some(ed) = &mut self.sketch {
                (ed.hover, ed.hover_region) = (None, Some(letter.clone()));
                self.hover = Some(Reference::SketchRegion { sketch: ed.feature, key: letter });
            }
            self.refresh_scene(false, cx);
            return true;
        }
        // A spline handle's tip lit stands for its arm (live has no tip entity).
        let arm_of_tip = |e: noshape_sketch::EntityId| {
            let d = self.sketch_data(cx)?;
            let sk = &d.sketch;
            sk.entities().find(|a| sk.is_spline_arm(a.id) && sk.endpoints(a.id).is_some_and(|x| x.1 == e)).map(|a| a.id)
        };
        let tip_arm = match &r {
            Some(Reference::SketchEntity { entity, .. }) if self.sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Select) => arm_of_tip(noshape_sketch::EntityId(*entity)),
            _ => None,
        };
        if let Some(ed) = &mut self.sketch {
            ed.hover_region = match &r {
                Some(Reference::SketchRegion { sketch, key }) if *sketch == ed.feature => Some(key.clone()),
                _ => None,
            };
            let ent = match &r {
                Some(Reference::SketchEntity { sketch, entity }) if *sketch == ed.feature && noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(*entity)).is_none() => Some(noshape_sketch::EntityId(*entity)),
                _ => None,
            };
            let ent = tip_arm.or(ent);
            if ed.hover != ent {
                let old = ed.hover.filter(|_| !self.ui.letter_hover);
                ed.hover = ent;
                self.ui.letter_hover = false;
                // (On a move the pick comes before the sketch's own cursor has followed.)
                let at = vp.read(cx).pointer_position();
                let (o, d) = vp.read(cx).ray(pointer_pixel_point(at));
                if let (Some(e), Some(c)) = (ent, ed.plane_point(o, d)) {
                    ed.glyph_row_at = Some((e, c));
                    self.ui.hover_began = Some((e, cx.background_executor().now()));
                    redraw_after_point_pass(cx);
                    self.ui.glyph_row_places.insert(e, c);
                    let step = self.ui.pointer_last.map_or(DVec2::ZERO, |(last, step)| if at.distance(last) > 0.0 { at - last } else { step });
                    self.ui.glyph_row_moves.insert(e, step);
                }
                if let Some(old) = old {
                    self.linger_glyphs(old, cx);
                }
                cx.notify();
            }
        }
        self.track_acquired(cx);
        // A drawing tool snaps to what is now drawn hovered (the pick arrives after the move).
        self.snap_to_hover(r.as_ref(), cx);
        // The GPU hover result arrives after PointerMove. Refresh Use
        // here as well, so stopping on an edge still previews it.
        if self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Use) {
            // The sketch origin, or a model vertex on it, offers the edge under the pointer (live sketch-tools-1123
            // use-convert: on the origin vertex the bottom edge lit; qa SKT-USE-HOVER); any other vertex is used as a point
            // (live2 hm1219-pointpick-model s71).
            if r.as_ref().is_some_and(|r| *r == Reference::Origin || self.vertex_on_sketch_origin(r, cx))
                && let Some(e) = self.model_edge_at(vp.read(cx).pointer_position(), cx)
            {
                r = Some(e);
            }
            // Over a used edge's glyph the glyph lights, not the edge (live sketch-tools-1123 use-convert); a press there
            // takes the edge's middle ([`Self::use_tile_edge`]).
            let glyph = self.glyph_under(vp.read(cx).pointer_position()).0.filter(|c| crate::sketch_mode::use_glyph_entity(*c).is_some());
            if let Some(ed) = &mut self.sketch {
                if glyph.is_some() {
                    ed.hover_constraint = glyph;
                    r = None;
                } else if ed.hover_constraint.is_some_and(|c| crate::sketch_mode::use_glyph_entity(c).is_some()) {
                    ed.hover_constraint = None;
                }
            }
            if glyph.is_none()
                && matches!(r, None | Some(Reference::Face(_) | Reference::Plane(_) | Reference::SketchRegion { .. }))
                && let Some(kept) = self.ui.use_middle.clone().filter(|e| self.at_use_middle(e, cx))
            {
                r = Some(kept);
            }
            self.hover = r;
            self.follow_use_middle(cx);
            self.update_use_preview();
            self.refresh_scene(false, cx);
            cx.notify();
            return true;
        }
        // (Picking under the pointer is off while Select other is open.)
        if self.ui.select_other.is_none() {
            self.apply_hover_pick(pick, vp, window, cx);
        }
        true
    }

    /// Handle viewport input in sketch mode. Returns true when consumed.
    pub(super) fn sketch_viewport_event(&mut self, vp: &Entity<Viewport>, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // Sketch input waits for a solve off the UI thread (the view still turns, hover still shows).
        if self.sketch_solving() && !matches!(ev, ViewportEvent::CameraChanged | ViewportEvent::Hover(_)) {
            self.view_event_waits(vp, ev, cx);
            return true;
        }
        let wpp = {
            let v = vp.read(cx);
            v.camera.world_per_pixel(v.size().y)
        };
        let to_plane = |this: &Self, pos: DVec2, cx: &App| -> Option<DVec2> {
            let (o, d) = vp.read(cx).ray(pointer_pixel_point(pos));
            this.sketch.as_ref()?.plane_point(o, d)
        };
        let wpp_changed = self.sketch.as_ref().is_some_and(|ed| (ed.world_per_px - wpp).abs() > wpp * 1e-6);
        if let Some(ed) = &mut self.sketch {
            ed.world_per_px = wpp;
            ed.screen_map = sketch_screen_map(vp.read(cx), ed);
        }
        let at = vp.read(cx).event_now();
        // (Beside every shown plane's square, or over a part's face, a still press holds nothing: live2 hm1225-slowsel,
        // -slowplane, 40 of 40, -slowface, 13 of 13.)
        let over_plane = matches!(ev, ViewportEvent::ToolDown { position, .. } if {
            let (o, d) = vp.read(cx).ray(pointer_pixel_point(*position));
            !noshape_model::interaction::planes_along_ray(&self.display, o, d, 0.0).is_empty() && self.model_face_at(*position, cx).is_none()
        });
        if let Some(ed) = &mut self.sketch {
            match ev {
                ViewportEvent::ToolDown { position, .. } => {
                    ed.hold = over_plane.then(|| PressHold::new(*position, at));
                    ed.drop_rest = Some(DropRest::new(*position, at));
                }
                ViewportEvent::ToolDrag { position, .. } | ViewportEvent::ToolUp { position, .. } => {
                    if let Some(h) = &mut ed.hold {
                        h.moved(*position, at);
                    }
                    if let Some(r) = &mut ed.drop_rest {
                        if matches!(ev, ViewportEvent::ToolUp { .. }) { r.released(*position, at) } else { r.moved(*position, at) }
                    }
                }
                _ => {}
            }
        }
        // (A slow sketch's drag step solving off the UI thread takes the pointer's moves and release when it's done.)
        if self.ui.sketch_drag.is_some() && !matches!(ev, ViewportEvent::CameraChanged | ViewportEvent::Hover(_) | ViewportEvent::ToolDrag { .. } | ViewportEvent::ToolUp { .. }) {
            return true;
        }
        match ev {
            ViewportEvent::CameraChanged => {
                // Arrowheads, glyph offsets and the name are sized in pixels.
                // Otherwise nothing to redo: what GPUI draws at projected
                // points re-renders with the viewport (`sketch_follows_camera`),
                // the rest is in the frame.
                if wpp_changed {
                    self.refresh_scene(false, cx);
                    cx.notify();
                }
                // The labels go into the plane (or back on screen) as the view turns off (onto) the sketch.
                let in_plane = self.sketch_dims_in_plane(cx);
                if std::mem::replace(&mut self.ui.sketch_dims_in_plane, in_plane) != in_plane {
                    cx.notify();
                }
                // The view moved the sketch under the resting pointer: what lit by reach is resolved again.
                if let Some((gpu, resolved)) = self.ui.sketch_gpu_hover
                    && self.sketch_hover_id(gpu, cx) != resolved
                {
                    self.sketch_hover(gpu, vp, window, cx);
                }
                false
            }
            // A dimension label in the frame (`sketch_dimension_overlay`):
            // what its GPUI element did on hover and press.
            ViewportEvent::LabelHover(id) => {
                let new = id.and_then(dim_label_of).filter(|_| !self.labels_inert() && !self.placing_dimension());
                let geometry = self.dimensioning_geometry();
                let prev = self.ui_mut().and_then(|u| std::mem::replace(&mut u.label_hover, new));
                if let Some(ed) = &mut self.sketch {
                    let hover = match new {
                        Some(c) if !geometry => Some(c),
                        None if prev.is_some() && ed.hover_constraint == prev => None,
                        _ => ed.hover_constraint,
                    };
                    if hover != ed.hover_constraint {
                        ed.hover_constraint = hover;
                        if hover.is_some() {
                            ed.hover = None;
                            self.hover = None;
                        }
                        self.refresh_scene(false, cx);
                        cx.notify();
                    }
                }
                new.is_some()
            }
            ViewportEvent::LabelDown { id, button, click_count, modifiers } => {
                let Some(cid) = dim_label_of(*id) else { return false };
                let Some(data) = self.sketch_data(cx) else { return true };
                let Some(d) = self.placed_dimension_labels(&data, cx).into_iter().find(|d| d.cid == cid) else { return true };
                match button {
                    // Live (qa4 DIM-MENU): the sketch context menu, led by
                    // the dimension's own items.
                    MouseButton::Right => {
                        self.open_sketch_context_menu(window.mouse_position(), Some(cid), window, cx);
                    }
                    // The press goes on to the editor too, which turns it
                    // into a label drag / selection.
                    // Live sk553-dim-hover-line-tool: a drawing tool's click on a label draws there.
                    MouseButton::Left if self.labels_inert() || self.dimensioning_geometry() => {}
                    MouseButton::Left => {
                        let additive = modifiers.shift || modifiers.control;
                        if *click_count >= 2 && d.driving {
                            if let Some(ed) = &mut self.sketch {
                                ed.pressed_label = Some((cid, additive, false));
                            }
                            self.open_dim_edit(cid, window, cx);
                        } else {
                            let rim = self.pressed_dim_rim(*id, vp.read(cx));
                            if let Some(ed) = &mut self.sketch {
                                (ed.pressed_label, ed.pressed_label_by_line) = (Some((cid, additive, true)), rim);
                            }
                        }
                    }
                    _ => {}
                }
                true
            }
            // An open context menu's layer covers the graphics: nothing under it hovers (live: the canvas cursor
            // default, no row tooltips under it; sketch-entity-copy-paste: the way to Copy crosses the line, unlit).
            // (A text lit whole by the right press stays so: a pick still on its way comes after it.)
            ViewportEvent::Hover(_) if self.context_menu.is_some() && matches!(&self.hover, Some(Reference::SketchRegion { sketch, .. }) if self.sketch.as_ref().is_some_and(|ed| ed.feature == *sketch)) => true,
            ViewportEvent::Hover(_) | ViewportEvent::PointerMove { .. } if self.context_menu.is_some() => false,
            ViewportEvent::Hover(gpu_id) => self.sketch_hover(*gpu_id, vp, window, cx),
            ViewportEvent::PointerMove { position, modifiers } => {
                let step = self.ui.pointer_last.map_or(DVec2::ZERO, |(last, step)| if position.distance(last) > 0.0 { *position - last } else { step });
                self.ui.pointer_last = Some((*position, step));
                // With no tool that edits left (Esc ended it) a move in place lights it again too (live2 cm1216-sk-point s20: after the Point tool and Esc a 0 px move hovers the new point).
                let tool_left = self.sketch.as_ref().is_some_and(|ed| matches!(ed.tool, Tool::Select | Tool::Dimension));
                let released = self.ui.sketch_hover_held_at.is_some_and(|h| h.distance(*position) > 0.5 || (tool_left && !self.ui.sketch_hover_held_by_esc));
                if released {
                    (self.ui.sketch_hover_held_at, self.ui.sketch_hover_kept, self.ui.sketch_hover_held_by_esc) = (None, None, false);
                    // The pick at the new place lights it, also when it is the id the hold came with (CI's software
                    // GPU: the hold's own pick may not have come back before the move).
                    vp.update(cx, |v, _| v.say_hover_again());
                }
                let Some(p) = to_plane(self, *position, cx) else { return false };
                let shift = modifiers.shift;
                let was_shift = self.sketch.as_ref().is_some_and(|s| s.shift_held);
                let alt = modifiers.alt;
                // Trim keeps the selection it started with until the pointer lights a piece; a selected curve that
                // lights whole shows no hover and keeps it, so does a glyph over a curve (live hs442-presel-trim s38;
                // sk550-trim-wide-hover-selected s38, one move along the selected line; sk547-trim-hover-selected s37,
                // the lone selected line; sk550-trim-hover-selected; a selected construction curve, cq173-trim-construction s46).
                let kept = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Trim).map(|ed| ed.selection.clone()).unwrap_or_default();
                let lit = |e: noshape_sketch::EntityId| !(kept.contains(&e) && self.sketch_data(cx).is_some_and(|d| d.sketch.meets_nothing(e) || d.sketch.entity(e).is_some_and(|x| x.construction)));
                let trim_lit = !kept.is_empty() && self.glyph_under(*position).0.is_none() && self.trim_pick_at(p, cx).is_some_and(lit);
                if let Some(out) = self.with_sketch(cx, |ed, data| {
                    if trim_lit {
                        ed.selection.clear();
                    }
                    ed.pointer_move(data, p, shift, alt)
                }) {
                    self.track_acquired(cx);
                    let snap = if shift { None } else { self.model_snap(p, vp.read(cx)) };
                    if *SNAP_TRACE {
                        let before = self.sketch.as_ref().and_then(|ed| ed.inference.as_ref().map(|i| i.kind));
                        eprintln!("snap-trace model snap {:?} over {before:?}", snap.as_ref().map(|s| match s {
                            ExternalSnap::Vertex { .. } => "vertex",
                            ExternalSnap::Centre { .. } => "centre",
                            ExternalSnap::Edge { midpoint: true, .. } => "edge midpoint",
                            ExternalSnap::Edge { .. } => "edge",
                        }));
                    }
                    if let Some(snap) = snap
                        && let Some(ed) = &mut self.sketch
                    {
                        ed.apply_external_snap(snap);
                    }
                    // NOSHAPE_SNAP_TRACE=1: the pointer and what it snaps to, in continuous viewport px (qa 11-18
                    // SKSNAP-REACH: a whole-pixel sweep can't tell 6.5 from 7.5).
                    if *SNAP_TRACE
                        && let Some(ed) = &self.sketch
                    {
                        let at = ed.inference.as_ref().and_then(|i| Some((i.kind, vp.read(cx).project(ed.frame.to_world(i.position))?)));
                        match at {
                            Some((kind, q)) => eprintln!("snap-trace pointer ({:.3}, {:.3}) {kind:?} at ({:.3}, {:.3}): d ({:.3}, {:.3}) px", position.x, position.y, q.x, q.y, position.x - q.x, position.y - q.y),
                            None => eprintln!("snap-trace pointer ({:.3}, {:.3}) none", position.x, position.y),
                        }
                    }
                    // Over a constraint glyph it alone hovers, nothing under it (live: the pre-selection is empty
                    // there), whatever the pick under the pointer says; between a row's glyphs neither.
                    let (on_glyph, on_row) = self.glyph_under(*position);
                    // glyph_boxes can lag the drawn tiles: off the tile itself, the sketch's entity under it keeps the hover.
                    let margin_yields = self.ui.glyph_tile.is_none() && on_glyph.is_some_and(|c| self.glyph_yields_to(c, self.ui.sketch_gpu_hover.and_then(|(_, id)| id), cx));
                    // On a glyph's clear margin it is decided on every move, not only as the pointer enters the
                    // margin's wrapper: the tile can move under a still pointer (its row placed as the hover starts).
                    let lit = self.sketch.as_ref().and_then(|ed| ed.hover_constraint);
                    let on_margin = (on_glyph.is_none() && !on_row)
                        .then(|| self.glyph_margin_under(*position, lit))
                        .flatten()
                        .filter(|c| !self.glyph_yields_to(*c, self.ui.sketch_gpu_hover.and_then(|(_, id)| id), cx));
                    // (Off its tile and margin, or on a margin that gives way, a lit glyph goes out.)
                    let glyph_left = lit.filter(|c| on_glyph.is_none() && on_margin.is_none() && self.ui.glyph_boxes.iter().any(|b| b.0 == *c));
                    let mut hov = if on_row || on_margin.is_some() { None } else { self.hovered_sketch_entity(cx) };
                    // A dimension's own lines hover it, with no tool on, unless the sketch's geometry is under the
                    // pointer, lit yet or not (live sk-hover-matrix-1123 DL / DE; sc183-fillet-drag-arc s37: a fillet's
                    // arc dragged by its middle, where the leader ends).
                    let pressing = self.sketch.as_ref().is_some_and(|ed| ed.pressing());
                    let on_dim = (on_glyph.is_none() && !on_row && hov.is_none() && self.ui_ref().is_none_or(|u| u.label_hover.is_none()))
                        .then(|| self.sketch.as_ref().filter(|ed| ed.tool == Tool::Select && !pressing).zip(self.sketch_data(cx)))
                        .flatten()
                        .and_then(|(ed, data)| ed.dimension_line_at(&data, &self.doc.read(cx).session.doc.settings.units, p, DIM_LINE_REACH_PX))
                        .filter(|_| self.sketch_pick_at(p, cx).is_none());
                    let was_dim = if pressing { None } else { self.ui_mut().and_then(|u| std::mem::replace(&mut u.dim_line_hover, on_dim)) };
                    if on_row || on_dim.is_some() {
                        self.hover = None;
                        hov = None;
                    }
                    let mut left = None;
                    // A letter lights alone: its text's box line shows no tiles (live text23-hover-select
                    // s22-24: none by the O's counter, hovered or picked; ours took the click).
                    let letter = hov.is_some() && self.hover.as_ref().is_some_and(picks_letter);
                    let was_letter = std::mem::replace(&mut self.ui.letter_hover, letter);
                    if let Some(ed) = &mut self.sketch {
                        if on_glyph.is_some() && !margin_yields {
                            ed.hover_constraint = on_glyph;
                        } else if on_margin.is_some() {
                            ed.hover_constraint = on_margin;
                            self.ui.glyph_yielded = None;
                        } else if on_dim.is_some() {
                            ed.hover_constraint = on_dim;
                        } else if (was_dim.is_some() && ed.hover_constraint == was_dim) || (glyph_left.is_some() && !on_row) {
                            ed.hover_constraint = None;
                        }
                        // (The row is placed where the hover starts and stays: live2 feel-1417 follow-up.)
                        if let Some(e) = hov.filter(|_| ed.hover != hov || was_letter != letter) {
                            ed.glyph_row_at = Some((e, p));
                            self.ui.hover_began = Some((e, cx.background_executor().now()));
                            redraw_after_point_pass(cx);
                            self.ui.glyph_row_places.insert(e, p);
                            self.ui.glyph_row_moves.insert(e, self.ui.pointer_last.map_or(DVec2::ZERO, |l| l.1));
                        }
                        // A line left: its glyphs linger (onto one of them, too).
                        left = ed.hover.filter(|_| ed.hover != hov && !was_letter);
                        ed.hover = hov;
                    }
                    if let Some(old) = left {
                        self.linger_glyphs(old, cx);
                    }
                    self.update_use_preview();
                    self.apply_outcome(out, window, cx);
                }
                if was_shift != shift {
                    cx.notify();
                }
                // The GPU's pick stands until it changes (the plane behind a line it still reports as the pointer
                // comes onto the line): resolved again here, so what lights is what is under the pointer now.
                // So is a plane lit by its outline only, as the pointer comes onto or leaves the outline over one face
                // or over none (live sketch-fully-defined: Right's outline 1.5 px beside the sketch's own plane).
                let by_outline = |this: &Self, id: Option<u32>| {
                    let plane = |r: &Reference| matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. });
                    let under = id.and_then(|i| this.built.as_ref()?.picks.get(i)).map(|t| &t.reference);
                    match this.dimension_plane(under, vp, cx) {
                        Some(lit) => lit.map(|(r, _)| r) != this.hover.clone().filter(plane),
                        None => matches!(under, Some(Reference::Face(_) | Reference::SketchRegion { .. })) && this.hover.as_ref().is_some_and(plane),
                    }
                };
                if let Some((gpu, resolved)) = self.ui.sketch_gpu_hover
                    && (released || self.sketch_hover_id(gpu, cx) != resolved || by_outline(self, resolved))
                {
                    self.sketch_hover(gpu, vp, window, cx);
                }
                // Let hover highlighting run too.
                false
            }
            ViewportEvent::ToolDown { position, modifiers, click_count } => {
                self.close_dim_menu(cx);
                self.ui.sketch_pressed_at = Some(*position);
                self.hover_by_place(*position, vp, cx);
                let transform = self.sketch.as_ref().is_some_and(|ed| ed.tool == crate::sketch_mode::Tool::Transform && !ed.selection.is_empty());
                let on_handle = || {
                    let (Some(ed), Some(d), Some(q)) = (self.sketch.as_ref(), self.sketch_data(cx), to_plane(self, *position, cx)) else { return false };
                    ed.handle_at(&d.sketch, q).is_some()
                };
                let open_box = self.ui_ref().and_then(|u| u.count_edit.as_ref().map(|e| e.0).or(u.xf_box_at_press)).filter(|_| transform && !on_handle());
                if let Some(ui) = self.ui_mut() {
                    ui.xf_box_at_press = open_box;
                }
                // The letter region pressed in, also once the hover has settled on its strokes (live
                // text23-hover-select s24: still the O's counter).
                // (The hover lags a quick click: a letter lit where the pointer was isn't the one pressed.)
                let text_lit = |this: &Self, e: noshape_sketch::EntityId, cx: &App| {
                    let own = |r: &Reference| matches!(r, Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } if this.sketch.as_ref().is_some_and(|ed| ed.feature == *sketch));
                    let picked = vp.read(cx).pick_under_pointer().flatten().and_then(|i| this.built.as_ref()?.picks.get(i)).is_some_and(|t| own(&t.reference));
                    picked || to_plane(this, *position, cx).is_some_and(|q| this.text_under(e, q, cx))
                };
                let region = match &self.hover {
                    Some(Reference::SketchRegion { key, .. }) if text_letter_glyph(key).is_some_and(|g| text_lit(self, g, cx)) => Some(key.clone()),
                    _ => to_plane(self, *position, cx).and_then(|q| self.letter_region_at(q)),
                };
                if let Some(ed) = &mut self.sketch {
                    ed.pressed_region = region;
                }
                // A click on the canvas with a new text's dialog open: nothing starts or commits, the focus goes back
                // to its field, all selected (live sketch-tools-1123 text.md).
                if self.sketch.as_ref().is_some_and(|s| s.pending_text.is_some()) {
                    if let Some(ui) = self.ui_mut() {
                        ui.text_dialog_focused = false;
                    }
                    cx.notify();
                    return true;
                }
                // A press on a dimension's line is one on its value (live sk-hover-matrix-1123 DL / DE).
                if let Some(cid) = self.ui_ref().and_then(|u| u.dim_line_hover)
                    && self.sketch.as_ref().is_some_and(|s| s.hover_constraint == Some(cid) && s.pressed_label.is_none())
                {
                    let additive = modifiers.shift || modifiers.control;
                    let driving = self.sketch_data(cx).is_some_and(|d| d.sketch.constraints().any(|c| c.id == cid && c.driving));
                    if *click_count >= 2 && driving {
                        if let Some(ed) = &mut self.sketch {
                            ed.pressed_label = Some((cid, additive, false));
                        }
                        self.open_dim_edit(cid, window, cx);
                    } else if let Some(ed) = &mut self.sketch {
                        (ed.pressed_label, ed.pressed_label_by_line) = (Some((cid, additive, true)), true);
                    }
                }
                let tool = self.sketch.as_ref().map(|s| s.tool);
                let overlay_pressed = self.sketch.as_ref().is_some_and(|s| s.pressed_label.is_some() || s.pressed_glyph.is_some());
                self.ui.glyph_press_tile = None;
                if let Some((cid, e, _)) = self.sketch.as_ref().and_then(|s| s.pressed_glyph)
                    && let Some(b) = self.ui.glyph_boxes.iter().find(|b| b.0 == cid && b.1 == e)
                {
                    let tile = DVec2::new(f64::from(b.2), f64::from(b.3));
                    // (From the whole pixels it is drawn on: tile 982-1001, x 1006 yes, 1007 no.)
                    self.ui.glyph_press_tile = Some(tile.floor());
                    let at = to_plane(self, tile + 10.0, cx);
                    if let Some(ed) = &mut self.sketch {
                        ed.pressed_glyph_at = at;
                    }
                }
                // Live2 "feel (sketch)" (3): Ctrl+click opens the sketch's context menu, as a right-click, for the
                // selection and what is lit; it doesn't toggle the selection. On nothing lit it waits for the release:
                // a Ctrl drag from there is a box that takes out of the selection (live sel-gestures-1122).
                if !overlay_pressed && modifiers.control && !modifiers.platform && tool == Some(Tool::Select) {
                    // The press's own place: the hover holds while a menu is open, and a Ctrl+click beside it opens the
                    // menu here (live sketch-used-ctrl-multiselect s81: the used arc then, not added to the selection).
                    if let Some(q) = to_plane(self, *position, cx)
                        && let Some(ed) = &mut self.sketch
                    {
                        ed.cursor = Some(q);
                    }
                    if self.hovered_sketch_entity(cx).is_some() || self.used_curve_under_cursor(cx).is_some() {
                        self.open_sketch_context_menu(window.mouse_position(), None, window, cx);
                        return true;
                    }
                    self.ui.sketch_ctrl_press = Some(*position);
                }
                if !overlay_pressed && tool == Some(Tool::Use) {
                    if let Some(edge) = self.use_tile_edge(*position, cx) {
                        self.use_reference(Reference::Implicit { on: Box::new(edge), inference: noshape_model::reference::Inference::Midpoint }, window, cx);
                        return true;
                    }
                    // The GPU hover may lag a quick click: the edge under the pointer then, else the face (ui-parity
                    // maker-use-face-outline: a click inside the sketch's own face used nothing). An edge in reach also
                    // beats a sketch region behind it (qa sketch-used-*: a hole's rim clicked in iso, Sketch 1's circle
                    // region lit through the hole: "That geometry can't be used"), not a lit face (a shelled box's
                    // 7 px rim uses its loop, qa FLOW-USE-OWN-FACE-REFUSED).
                    if matches!(self.hover, None | Some(Reference::SketchRegion { .. })) {
                        if let Some(edge) = self.model_edge_at(*position, cx) {
                            self.hover = Some(edge);
                        } else if self.hover.is_none() {
                            self.hover = self.model_face_at(*position, cx);
                        }
                    }
                    // At an edge's midpoint Use makes a point there, though only the edge lights (live skasm use-mid-1128).
                    let on_middle = self.ui.use_middle.clone().filter(|_| matches!(self.hover, None | Some(Reference::Face(_) | Reference::Plane(_) | Reference::SketchRegion { .. })));
                    if let Some(edge @ Reference::Edge(_)) = on_middle.or_else(|| self.hover.clone())
                        && self.at_use_middle(&edge, cx)
                    {
                        self.use_reference(Reference::Implicit { on: Box::new(edge), inference: noshape_model::reference::Inference::Midpoint }, window, cx);
                        return true;
                    }
                    self.use_hovered(window, cx);
                    return true;
                }
                if !overlay_pressed && tool == Some(Tool::Intersection) {
                    self.intersect_hovered(window, cx);
                    return true;
                }
                if !overlay_pressed {
                    self.leave_dim_box(window, cx);
                }
                let Some(p) = to_plane(self, *position, cx) else { return true };
                // What is lit is within live's reach (the hover checks it too); the GPU hover pick may lag behind a
                // quick click: checked again here, else the geometric pick for tools that act on existing entities.
                // (Reach from the pointer itself, as the hover's.)
                let hit = {
                    let (o, d) = vp.read(cx).ray(*position);
                    self.sketch.as_ref().and_then(|s| s.plane_point(o, d)).unwrap_or(p)
                };
                let text_gone = |e| self.sketch_data(cx).is_some_and(|d| d.text_of_entity(e).is_some()) && !text_lit(self, e, cx);
                let hovered = self.hovered_sketch_entity(cx).filter(|e| self.in_sketch_reach(*e, hit, cx) && !text_gone(*e) && !self.mirror_skips(*e, cx));
                // A point in reach beats a curve, as the hover's (a quick click's hover still the line through it from
                // the last place: qa FEEL-DIM-TWO-POINTS-ZERO, a line's end at the origin took the line, "0 mm").
                let near = self.sketch_pick_at(hit, cx).filter(|e| !self.mirror_skips(*e, cx));
                let is_point = |e: &noshape_sketch::EntityId| self.sketch_data(cx).is_some_and(|d| d.sketch.point(*e).is_some());
                let trim = self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Trim);
                let hovered = match (hovered, near) {
                    // (Trim: what its hover lights, never a used end left lit by the tool before.)
                    _ if trim => near,
                    (Some(e), Some(q)) if q != e && is_point(&q) && !is_point(&e) => Some(q),
                    (h, q) => h.or(q),
                };
                // A part edge's lit middle is taken before the unseen copy of an edge picked earlier, and before the Origin
                // (live2 hm1223-edgemid s392, s208).
                let unseen = |e: &noshape_sketch::EntityId| self.sketch_data(cx).is_some_and(|d| d.sketch.entity(*e).is_some_and(|x| x.reference_only));
                let middle = self.part_edge_middle_at(*position, hovered.as_ref().is_some_and(unseen), cx);
                let mid_lit = middle.is_some();
                let hovered = hovered.filter(|e| !(mid_lit && unseen(e)));
                let tip = self.handle_tip_pick(hit, cx).filter(|x| x.1).map(|x| x.0);
                if let Some(h) = hovered
                    && let Some(ed) = self.sketch.as_mut()
                {
                    ed.note_arm_pick(h, tip == Some(h));
                }
                // Dimensions and constraints to planes, model edges / vertices and
                // other sketches: a linked external reference entity stands in.
                let tool_now = self.sketch.as_ref().map(|s| s.tool);
                // The offset's value label opens its box, unless a picked curve is in reach under it (live sketch-offset:
                // a click 7 px off the picked side, on the label, drops the side) or the arrow is (live rq-1128: it flips).
                if let Some(ed) = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Offset && ed.offset_label_hovered)
                    && !hovered.is_some_and(|h| ed.offset_pending.as_ref().is_some_and(|p| p.contains(&h)))
                    && !self.sketch_data(cx).is_some_and(|data| ed.offset_arrow_at(&data.sketch, hit))
                {
                    self.open_offset_input(window, cx);
                    cx.notify();
                    return true;
                }
                let skip_plane = |r: &Reference| self.dimension_skips_plane(r, *position, cx);
                // Offset on a model face (live q-off): its outer loop, offset as one chain. With an offset pending the
                // face is space: the click places it (live sk547-offset-tool-hover, the block's top under the click).
                if hovered.is_none()
                    && tool_now == Some(Tool::Offset)
                    && self.sketch.as_ref().is_some_and(|s| s.offset_pending.is_none())
                    && let Some(face) = self.hover.clone().and_then(|r| if matches!(r, Reference::Face(_)) { Some(r) } else { self.imprinted_face(&r, cx) })
                {
                    let edges = match (self.context.clone(), self.sketch.as_ref().map(|s| s.frame)) {
                        (Some(ctx), Some(frame)) => noshape_ops::sketch_use::Model { context: &ctx, display: &self.display, frame: &frame }.outer_edge_refs(&face),
                        _ => Vec::new(),
                    };
                    let ids: Vec<noshape_sketch::EntityId> = edges.iter().filter_map(|e| self.external_entity(e, false, true, cx)).collect();
                    if let Some(out) = self.with_sketch(cx, |ed, data| {
                        let fresh = ed.offset_pending.is_none();
                        let out = ed.offset_loop(&data.sketch, ids);
                        if fresh && ed.offset_pending.is_some() {
                            ed.offset_face = Some(face.clone());
                        }
                        out
                    }) {
                        self.apply_outcome(out, window, cx);
                    }
                    cx.notify();
                    return true;
                }
                let hovered = match (hovered, middle.or_else(|| self.hover.clone()).filter(|r| !skip_plane(r)), tool_now) {
                    // Offset: a model edge or another sketch's curve offsets through a linked reference curve (live's
                    // OFFSET externalMaster), which follows the model.
                    (None, Some(r), Some(Tool::Offset))
                        if matches!(r, Reference::Edge(_)) || matches!(&r, Reference::SketchEntity { sketch, .. } if Some(*sketch) != self.sketch.as_ref().map(|s| s.feature)) =>
                    {
                        self.external_entity(&r, false, true, cx)
                    }
                    (None, Some(r @ Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. }), Some(t)) if super::behaviors::takes_edge_midpoints(t) => {
                        self.external_entity(&r, false, true, cx)
                    }
                    (None, Some(r), Some(t @ (Tool::Dimension | Tool::Constraint(_) | Tool::Mirror)))
                        if matches!(r, Reference::Edge(_) | Reference::Vertex(_) | Reference::Origin | Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::Face(_))
                            || matches!(&r, Reference::SketchEntity { sketch, .. } if Some(*sketch) != self.sketch.as_ref().map(|s| s.feature)) =>
                    {
                        let pierce = t == Tool::Constraint(ConstraintTool::Pierce) && matches!(r, Reference::Edge(_) | Reference::SketchEntity { .. });
                        // Mirror: only the mirror line may be model geometry.
                        if t == Tool::Mirror && self.sketch.as_ref().is_some_and(|s| s.has_mirror_axis()) { None } else { self.external_entity(&r, pierce, true, cx) }
                    }
                    (h, _, _) => h,
                };
                // Live (sketch.md 8.11; SKETCH-MODEL-EDGE-SELECT): with Select, a
                // model edge or vertex joins the selection (a constraint key then
                // links it); an empty click clears it with the rest.
                if tool_now == Some(Tool::Select) && hovered.is_none() {
                    // Picked at the click itself: the hover pick can lag a quick
                    // move (qa: 4 of 10 clicks missed the edge).
                    // (The Origin too: live session-1118, a corner then the Origin selected, i makes them coincident.)
                    // Another sketch's point or curve too (live workflow 12: Sketch 2's line end, then u, projects it).
                    let own = self.sketch.as_ref().map(|s| s.feature);
                    let other_sketch = |r: &Reference| matches!(r, Reference::SketchEntity { sketch, .. } if Some(*sketch) != own);
                    // A part edge's lit midpoint too (live pk-occ-sk-hidden-left-edge: POINT Part 1, as in the Part Studio).
                    let midpoint = self.hover.clone().filter(|r| matches!(r, Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. }));
                    // The lit Origin over a part's corner too (live2 hm1218-glyphs s270), before the edges there.
                    let origin = self.hover.clone().filter(|r| *r == Reference::Origin);
                    let model = self.other_sketch_point_at(*position, cx).or(origin).or_else(|| self.lit_vertex_at(*position, cx)).or(midpoint).or_else(|| self.model_edge_at(*position, cx)).or_else(|| self.hover.clone().filter(|r| matches!(r, Reference::Edge(_) | Reference::Vertex(_) | Reference::Origin) || other_sketch(r)));
                    // A plane or a part's face: selected on release unless the press becomes a box (live2 Part 2; live
                    // pi160-int-preselect, pi175-pierce-face).
                    let plane = self.hover.clone().filter(|r| matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::Face(_)) && !self.is_own_sketch_plane(r, cx));
                    if let Some(ed) = &mut self.sketch {
                        ed.model_press = None;
                        match model {
                            Some(r) => {
                                if let Some(i) = ed.model_selection.iter().position(|x| *x == r) {
                                    ed.model_selection.remove(i);
                                } else {
                                    ed.note_pick(PickList::Model);
                                    ed.model_selection.push(r);
                                }
                                self.refresh_scene(false, cx);
                                cx.notify();
                                return true;
                            }
                            None if plane.is_some() => ed.model_press = plane,
                            // (A selected plane goes on the empty click's release, not a box's press: live2
                            // hm1219-pointpick-glyph s425, the Front plane kept through a window box.)
                            None => {}
                        }
                    }
                }
                // A press with no move to its place first snaps where it is, not where the last move was.
                if self.sketch.as_ref().is_some_and(|ed| ed.tool.draws() && ed.cursor.is_some_and(|c| c != p)) {
                    self.snap_at(p, *modifiers, cx);
                }
                self.link_external_snaps(cx);
                // A click in the canvas with a value box open drops the typed value and does what it does (live2 11-17
                // value-box: mid-chain it places the next point, the segment keeping no dimension).
                if self.ui_ref().is_some_and(|u| u.otf_input.is_some()) {
                    self.close_otf_input();
                }
                let (shift, dbl) = (modifiers.shift || modifiers.control, *click_count >= 2);
                if let Some(ed) = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Select && !ed.show_constraints) {
                    self.ui.tile_row_click = ed.hover.map(|e| (e, modifiers.shift));
                }
                let edits = self.sketch.as_ref().is_some_and(|ed| !matches!(ed.tool, Tool::Select | Tool::Dimension));
                if let Some(out) = self.with_sketch(cx, |ed, data| ed.tool_down(data, p, hovered, shift, dbl)) {
                    // A click that commits a shape (not a Line chain's next point): the new curve under the still pointer
                    // drawn plain, no snap square (live sketch-tools-1123, qa SKT-POSTCOMMIT-HOVER: 3 point arc, tangent
                    // arc, ellipse).
                    // Every other tool's click that changes the sketch too: live's preselection is empty after Trim, Split,
                    // Extend, Offset, Slot, Mirror, Use, the patterns, Transform and the constraint tools (live2 hm1219-sktools*).
                    if edits && out.changed && self.sketch.as_ref().is_some_and(|ed| !ed.mid_draw()) {
                        self.hold_sketch_hover(*position);
                        self.ui.sketch_hover_held_by_esc = false;
                    }
                    if let Some(ed) = self.sketch.as_mut().filter(|ed| ed.tool == Tool::Extend && ed.extend_from.is_some() && ed.extend_from == ed.hover) {
                        (ed.hover, self.hover) = (None, None);
                    }
                    self.apply_outcome(out, window, cx);
                }
                self.sync_otf_input();
                self.sync_offset_input(window, cx);
                // A conic's rho box opens for typing right away (Onshape).
                if self.sketch.as_ref().and_then(|s| s.otf.as_ref()).is_some_and(|o| matches!(o.fields.first().map(|f| &f.kind), Some(noshape_sketch::ConstraintKind::Rho { .. })))
                    && self.ui_ref().is_none_or(|u| u.otf_input.is_none())
                {
                    self.open_otf_input(None, window, cx);
                }
                self.sync_dim_edit(window, cx);
                true
            }
            ViewportEvent::ToolDrag { position, .. } => {
                let Some(p) = to_plane(self, *position, cx) else { return true };
                // The first move after a press on a constraint tile: the tile comes along only from itself or its margin
                // (live2 hm1223-tiledrag, -tilefast: 5 px outside it yes, 6 px a selection box).
                if let Some(tile) = self.ui.glyph_press_tile.take() {
                    let (m, off) = (f64::from(GLYPH_MARGIN), *position - tile);
                    let on = |v: f64| (-m..20.0 + m).contains(&v);
                    if let Some(ed) = self.sketch.as_mut().filter(|_| !on(off.x) || !on(off.y)) {
                        ed.glyph_press_missed();
                    }
                }
                // Ctrl during a box selection removes from the selection.
                if let Some(ed) = &mut self.sketch {
                    ed.box_remove = window.modifiers().control;
                }
                if self.ui.sketch_press_data.is_none() {
                    self.ui.sketch_press_data = self.sketch_data(cx);
                }
                // (The piece trimmed where the drag was pressed is a step of its own.)
                self.checkpoint_trimmed_pieces(cx);
                if self.ui.sketch_drag.is_some() {
                    self.ui.drag_next = Some(p);
                } else if !self.drag_off_thread(p, window, cx)
                    && let Some(out) = self.with_sketch(cx, |ed, data| ed.tool_drag(data, p))
                {
                    let changed = out.changed;
                    self.apply_outcome(out, window, cx);
                    if changed {
                        self.checkpoint_trimmed_pieces(cx);
                    }
                }
                // A press-drawn line's end snaps onto model edges as a moved pointer's does (live sk31-busy-edge-hv s65).
                if self.sketch.as_ref().is_some_and(|ed| ed.press_released_at(p))
                    && !window.modifiers().shift
                    && let Some(snap) = self.model_snap(p, self.viewport.read(cx))
                    && let Some(ed) = &mut self.sketch
                {
                    ed.apply_external_snap(snap);
                    self.refresh_scene(false, cx);
                }
                self.sync_sketch_dragging(cx);
                if let Some(h) = self.sketch.as_ref().and_then(|ed| ed.xf_arrow_dragged()) {
                    self.show_xf_value(h, window, cx);
                }
                // A dragged point over a model edge lands on it (the GPU's pick under the pointer is the point itself:
                // the edge by its geometry); a corner in its 15 px square first (live2 ev1213-face-sketch-drag-line-end-
                // near-model-corner: let go 4 px from it, the end on the corner).
                if self.sketch.as_ref().is_some_and(|ed| ed.dragged_point().is_some()) {
                    let snap = self.plane_vertex_snap(p, self.viewport.read(cx)).or_else(|| self.model_edge_at(*position, cx).and_then(|r| self.model_snap_of(&r, p, self.viewport.read(cx))));
                    if let Some(ed) = &mut self.sketch {
                        ed.set_drag_external(snap);
                    }
                }
                true
            }
            ViewportEvent::ToolUp { position, modifiers } => {
                if self.ui.sketch_drag.is_some() {
                    self.ui.drag_release = Some((*position, *modifiers));
                    return true;
                }
                self.ui.sketch_press_data = None;
                let pressed_at = self.ui.sketch_pressed_at.take();
                if let Some(at) = self.ui.sketch_ctrl_press.take()
                    && (*position - at).length() < 3.0
                {
                    if let Some(ed) = &mut self.sketch {
                        ed.cancel_box();
                    }
                    self.sync_sketch_dragging(cx);
                    self.open_sketch_context_menu(window.mouse_position(), None, window, cx);
                    return true;
                }
                let Some(p) = to_plane(self, *position, cx) else { return true };
                // The release's own keys decide (as the Part Studio's box: Ctrl, Cmd on a Mac).
                if let Some(ed) = &mut self.sketch {
                    ed.box_remove = modifiers.control || modifiers.platform;
                }
                // A point dropped on a model edge or corner: it is used in the sketch, the point coincident with it.
                if let Some(ExternalSnap::Edge { reference, .. } | ExternalSnap::Vertex { reference, .. }) = self.sketch.as_ref().and_then(|ed| ed.drag_external.clone())
                    && let Some(id) = self.external_entity(&reference, false, true, cx)
                    && let Some(ed) = &mut self.sketch
                {
                    ed.drop_onto_external(id);
                }
                let model_before = self.sketch.as_ref().map(|ed| ed.model_selection.len());
                // Held 0.5 s or more over a shown plane, a click selects nothing (live longpress-1122, qa
                // FEEL-SK-LONGPRESS-SELECTS); beside the planes and with them hidden it selects (live2 hm1225-longclick).
                if self.viewport.read(cx).long_pressed()
                    && let Some(ed) = self.sketch.as_mut().filter(|ed| ed.hold.is_some())
                {
                    ed.drop_pending_click();
                }
                // A slow sketch's drop solves off the UI thread (fuzz fz211: ~0.2 s).
                let solve_later = self.sketch_solves_slowly(cx) && self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging());
                if let Some(ed) = &mut self.sketch {
                    ed.solve_on_drop = !solve_later;
                }
                // A press-drag's release is its next click, model snaps included (live sk31-busy-edge-hv s65: the end on the
                // face's edge, COINCIDENT).
                if self.sketch.as_ref().is_some_and(|ed| ed.press_released_at(p)) {
                    self.snap_at(p, *modifiers, cx);
                    self.link_external_snaps(cx);
                    if let Some(ed) = &mut self.sketch {
                        ed.release_inferred = true;
                    }
                }
                let geometry_dropped = self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging());
                let dragged = self.sketch.as_ref().and_then(|ed| ed.dragged_point());
                if let Some(out) = self.with_sketch(cx, |ed, data| ed.tool_up(data, p)) {
                    if solve_later {
                        self.solve_dropped(window, cx);
                    } else {
                        self.apply_outcome(out, window, cx);
                    }
                }
                if let Some(ed) = &mut self.sketch {
                    ed.solve_on_drop = true;
                }
                // Dropped geometry lights nothing under the pointer until it moves (live2 hm1219-hovcomb354-a S4
                // released-back: the endpoint dragged back under the pointer and let go, nothing preselected); a point
                // dragged away stays lit (live2 hoverundo: four drags of five).
                if geometry_dropped {
                    let moved = dragged.filter(|_| pressed_at.is_some_and(|at| at.distance(*position) > 3.0));
                    self.hold_sketch_hover(*position);
                    self.keep_sketch_hover(moved);
                } else if std::mem::take(&mut self.ui.hover_of_press) && !self.viewport.read(cx).hover_settled() {
                    // What the press found by place is its own: left lit, its glyphs would take the next quick click
                    // beside it (live2 hm1219-sktools4-equal s188).
                    self.hover = None;
                    if let Some(ed) = &mut self.sketch {
                        (ed.hover, ed.hover_region) = (None, None);
                    }
                }
                // A fillet / chamfer made by a drag's release opens its box (live sketch-tools-1123).
                self.sync_dim_edit(window, cx);
                self.sync_sketch_dragging(cx);
                // A plane clicked joins the selection on release: drawn selected.
                if self.sketch.as_ref().map(|ed| ed.model_selection.len()) != model_before {
                    self.refresh_scene(false, cx);
                }
                // A rotate / scale / arrow drag's value box is left open for typing, its text selected (live
                // editing-gaps4, sk2-1121 transform).
                if let Some(h) = self.sketch.as_mut().and_then(|ed| ed.xf_released.take()) {
                    self.show_xf_value(h, window, cx);
                } else if let Some(h) = self.ui_mut().and_then(|u| u.xf_box_at_press.take())
                    && self.sketch.as_ref().is_some_and(|ed| ed.tool == crate::sketch_mode::Tool::Transform && !ed.selection.is_empty())
                {
                    // An empty click leaves the pending Transform's box open and typed into, its text selected (live
                    // tr165-circle-x s36, tr171-ring-x s50: the focus stays on "9.957 mm" / "45 deg").
                    self.show_xf_value(h, window, cx);
                }
                true
            }
            ViewportEvent::Click { .. } => true,
            ViewportEvent::ContextMenu { position, .. } => {
                let dim = self.ui_ref().and_then(|u| u.dim_line_hover).filter(|c| self.sketch.as_ref().is_some_and(|s| s.hover_constraint == Some(*c)));
                self.open_sketch_context_menu(*position, dim, window, cx);
                true
            }
            _ => false,
        }
    }

    /// Overlay instances and selection/accent refs for the sketch editor.
    /// The glyph outlines of the edited sketch's texts that `refs` name (by a box line or a glyph).
    fn text_glyphs(&self, data: &SketchData, refs: &[Reference]) -> Vec<Reference> {
        let Some(f) = self.sketch.as_ref().map(|ed| ed.feature) else { return Vec::new() };
        let mut texts: Vec<u32> = refs
            .iter()
            .filter_map(|r| match r {
                Reference::SketchEntity { sketch, entity } if *sketch == f => data.text_of_entity(noshape_sketch::EntityId(*entity)),
                _ => None,
            })
            .map(noshape_sketch::text::glyph_id_base)
            .collect();
        texts.sort_unstable();
        texts.dedup();
        let Some(sk) = self.display.sketches.iter().find(|s| s.feature == f).filter(|_| !texts.is_empty()) else { return Vec::new() };
        let glyph_of = |e: u32| noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(e));
        sk.curves.iter().filter(|c| texts.iter().any(|&b| glyph_of(b) == glyph_of(c.entity) && glyph_of(c.entity).is_some())).map(|c| Reference::SketchEntity { sketch: f, entity: c.entity }).collect()
    }

    /// A letter's region hovered with Select stands for its text: its strokes light, not the region (live
    /// text23-hover-select s21).
    pub(super) fn letter_as_text(&self, r: Reference) -> Reference {
        let Some(ed) = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Select || ed.tool.is_pattern()) else { return r };
        match &r {
            Reference::SketchRegion { sketch, key } if *sketch == ed.feature => text_letter_glyph(key).map_or(r.clone(), |g| Reference::SketchEntity { sketch: *sketch, entity: g.0 }),
            _ => r,
        }
    }

    /// A hovered text's strokes, lit as hovered with it (live sketch-hover-text-states: #fcc484; selected, #fca808, wins).
    pub(super) fn hovered_text_glyphs(&self, selection: &[Reference], cx: &App) -> Vec<Reference> {
        let (Some(h), Some(data)) = (self.hover.clone().map(|h| self.letter_as_text(h)), self.sketch_data(cx)) else { return Vec::new() };
        self.text_glyphs(&data, &[h]).into_iter().filter(|g| !selection.contains(g)).collect()
    }

    pub(super) fn sketch_overlay(&self, selection: &mut Vec<Reference>, accent: &mut Vec<Reference>, cx: &App) -> Vec<Instance> {
        let Some(ed) = &self.sketch else { return Vec::new() };
        let f = ed.feature;
        let data = self.sketch_data(cx);
        selection.clear();
        let own_colour = [ed.shown_mirror_line(), ed.shown_extend_line()];
        selection.extend(ed.selection.iter().filter(|e| !own_colour.contains(&Some(**e))).map(|e| Reference::SketchEntity { sketch: f, entity: e.0 }));
        selection.extend(ed.selected_regions.iter().map(|k| Reference::SketchRegion { sketch: f, key: k.clone() }));
        selection.extend(ed.model_selection.iter().cloned());
        accent.clear();
        // Live (sketch/12): what the Dimension tool measures shows selected (amber) while the dimension is placed; with
        // its value box open it lights as hovered (live2 hm1219-dimdraw editing), as a hovered dimension's curves do.
        let tool_picks = if ed.tool == Tool::Dimension { ed.tool_picks() } else { Vec::new() };
        // A model edge or vertex it picked lights as itself (live2 hm1219-dimdraw edge-h1: the part's front edge amber).
        selection.extend(tool_picks.iter().map(|e| data.as_deref().and_then(|d| linked_model_ref(d, *e)).unwrap_or(Reference::SketchEntity { sketch: f, entity: e.0 })));
        let dim_lit = data.as_deref().map(|d| ed.dimension_lit(d)).unwrap_or_default();
        accent.extend(ed.lit_picks(data.as_deref()).iter().filter(|e| !tool_picks.contains(e) && !dim_lit.contains(e)).map(|e| Reference::SketchEntity { sketch: f, entity: e.0 }));
        let Some(data) = data else { return Vec::new() };
        // A selected text lights its strokes (live sketch-hover-text-states #fca808); the text is selected as its box lines.
        let glyphs = self.text_glyphs(&data, selection);
        selection.extend(glyphs);
        let units = self.doc.read(cx).session.doc.settings.units;
        let (lines, points) = ed.overlay(&data, &units);
        let up = self.gpu.uploader();
        let mut out = Vec::new();
        let normal = ed.frame.normal.as_vec3();
        let mut lay = |lines: &LineData, points: &PointData, ink: Ink| {
            let (rim, base) = (self.sketch_on_parts().then(|| view_look::sketch_rim(lines, points)).flatten(), Instance::new);
            let marks = |d: Drawable, layer: i32| base(d).per_primitive_color().unpickable().ignore_clip().ink(ink).layer(layer);
            if let Some((under, round)) = rim {
                let (under, round) = if ink == Ink::Other { view_look::in_other_ink(&under, &round) } else { (under, round) };
                out.push(marks(Drawable::Lines(up.upload_lines(&under)), 29));
                out.push(marks(Drawable::Points(up.upload_points(&round)), 29).pick_plane(normal));
            }
            if !lines.segments.is_empty() {
                out.push(marks(Drawable::Lines(up.upload_lines(lines)), 30));
            }
            if !points.points.is_empty() {
                out.push(marks(Drawable::Points(up.upload_points(points)), 31).pick_plane(normal));
            }
        };
        if view_look::any_asks_other_ink(&self.display.bodies) {
            lay(&lines, &points, Ink::Own);
            let (lines, points) = view_look::in_other_ink(&lines, &points);
            lay(&lines, &points, Ink::Other);
        } else {
            lay(&lines, &points, Ink::Everywhere);
        }
        let under = ed.end_dot_under_target(&data);
        if !under.points.is_empty() {
            out.push(Instance::new(Drawable::Points(up.upload_points(&under))).per_primitive_color().unpickable().ignore_clip().over_lines().layer(31));
        }
        out.extend(self.preview_length_in_plane(ed, &data, &units, cx));
        out.extend(self.otf_box_in_plane(ed, &data, &units, cx));
        // Insert image between its clicks: the picture in the box the second click would place (live G13).
        match (ed.image_preview(), ed.pending_image.as_ref()) {
            (Some(box_), Some((_, bytes, _))) => {
                let key = bytes.as_ptr() as usize;
                let handle = IMAGE_PREVIEW.with_borrow_mut(|p| {
                    let (_, picture, handle) = p.as_mut().filter(|p| p.0 == key)?;
                    Some(handle.get_or_insert_with(|| up.upload_image(picture)).clone())
                });
                if let Some(handle) = handle {
                    let [ll, lr, _, ul] = box_.map(|p| ed.frame.to_world(p).as_vec3());
                    let (x, y) = (lr - ll, ul - ll);
                    let m = glam::Mat4::from_cols(x.extend(0.0), y.extend(0.0), x.cross(y).normalize_or_zero().extend(0.0), ll.extend(1.0));
                    out.push(Instance::new(Drawable::Image(handle)).with_transform(m).unpickable().ignore_clip().layer(8));
                }
            }
            (_, None) => IMAGE_PREVIEW.with_borrow_mut(|p| *p = None),
            _ => {}
        }
        out
    }

    /// A line's active on-the-fly length box, lying in the sketch plane upright along its x axis (left to right on
    /// screen): a white box with a grey border and grey text, foreshortened with the face in a 3D view (live workflow
    /// 05, SKETCH-LENGTH-LABEL-IN-PLANE). The input that replaces it while typing stays on the screen.
    fn otf_box_in_plane(&self, ed: &SketchEditor, data: &SketchData, units: &noshape_units::UnitPrefs, cx: &App) -> Vec<Instance> {
        use noshape_model::drawing::font;
        use noshape_model::drawing::sheet::{Anchor, Text2};
        if !ed.otf_active_in_plane(data) || self.ui_ref().is_some_and(|u| u.otf_input.is_some()) {
            return Vec::new();
        }
        let labels = ed.otf_labels(data, units);
        let Some((i, (pos, value, _))) = ed.otf_boxes(data, units).into_iter().enumerate().find(|(_, b)| b.2) else { return Vec::new() };
        let text = labels.get(i).cloned().unwrap_or(value);
        let frame = ed.frame;
        let cam = &self.viewport.read(cx).camera;
        let n = if frame.normal.dot(-cam.forward()) >= 0.0 { frame.normal } else { -frame.normal };
        let u = if frame.x.dot(cam.right()) < 0.0 { -frame.x } else { frame.x };
        let v = n.cross(u);
        let wpp = ed.world_per_px;
        let centre = frame.to_world(pos) + n * (0.5 * wpp);
        // As wide as the screen box (the UI font's width; the drawing font's text is narrower).
        let half_w = (crate::sketch_mode::label_width_px(&text) * 14.0 / 16.0 + 12.0) * 0.5 * wpp;
        let t = Text2 { pos: [0.0, 0.0], height: OTF_BOX_TEXT_PX * wpp, text, angle: 0.0, anchor: Anchor::Center, pick: 0 };
        let (pts, idx) = font::text_fill(&t);
        if idx.is_empty() {
            return Vec::new();
        }
        let half_h = 12.0 * wpp;
        let f32v = |p: glam::DVec3| [p.x as f32, p.y as f32, p.z as f32];
        let mut fill = noshape_render::MeshData::default();
        let mut ink = noshape_render::MeshData::default();
        let quad = |m: &mut noshape_render::MeshData, (x0, y0, x1, y1): (f64, f64, f64, f64)| {
            let base = m.positions.len() as u32;
            for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
                m.positions.push(f32v(centre + u * x + v * y));
                m.normals.push(f32v(n));
                m.pick_ids.push(0);
            }
            m.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        quad(&mut fill, (-half_w, -half_h, half_w, half_h));
        for side in [(-half_w, -half_h, half_w, -half_h + wpp), (-half_w, half_h - wpp, half_w, half_h), (-half_w, -half_h, -half_w + wpp, half_h), (half_w - wpp, -half_h, half_w, half_h)] {
            quad(&mut ink, side);
        }
        let base = ink.positions.len() as u32;
        for p in &pts {
            ink.positions.push(f32v(centre + u * p[0] + v * p[1]));
            ink.normals.push(f32v(n));
            ink.pick_ids.push(0);
        }
        ink.indices.extend(idx.iter().map(|k| k + base));
        let up = self.gpu.uploader();
        let mut white = noshape_scene::palette::linear(noshape_scene::palette::view().sketch_tool.box_fill);
        white[3] = OTF_BOX_FILL_ALPHA;
        vec![
            Instance::new(Drawable::Mesh(up.upload_mesh(&fill))).with_color(white).unlit().unpickable().ignore_clip().on_top().layer(33),
            Instance::new(Drawable::Mesh(up.upload_mesh(&ink))).with_color(noshape_scene::palette::linear(noshape_scene::palette::view().sketch_tool.box_edge)).unlit().unpickable().ignore_clip().on_top().layer(34),
        ]
    }

    /// The line being drawn's length, lying in the sketch plane beside its middle: small light blue text running along
    /// the screen's left to right as the plane allows (live2 hm1220-sk3r-label: upright at every line angle when the plane
    /// faces the screen; a slant in iso, live hover-matrix-1121 sk/inference-horiz-to-point-at).
    fn preview_length_in_plane(&self, ed: &SketchEditor, data: &SketchData, units: &noshape_units::UnitPrefs, cx: &App) -> Option<Instance> {
        use noshape_model::drawing::font;
        use noshape_model::drawing::sheet::{Anchor, Text2};
        ed.preview_value_direction(data)?;
        let (pos, text) = ed.preview_values(data, units).into_iter().next()?;
        let frame = ed.frame;
        let cam = &self.viewport.read(cx).camera;
        // Read from the side the camera is on, left to right on screen.
        let n = if frame.normal.dot(-cam.forward()) >= 0.0 { frame.normal } else { -frame.normal };
        let right = cam.right();
        let mut u = (right - n * right.dot(n)).normalize_or_zero();
        if u == glam::DVec3::ZERO {
            u = frame.x;
        }
        let v = n.cross(u);
        let wpp = ed.world_per_px;
        let centre = frame.to_world(pos) + n * (0.5 * wpp);
        let t = Text2 { pos: [0.0, 0.0], height: PREVIEW_TEXT_PX * wpp, text, angle: 0.0, anchor: Anchor::Center, pick: 0 };
        let (pts, idx) = font::text_fill(&t);
        if idx.is_empty() {
            return None;
        }
        let f32v = |p: glam::DVec3| [p.x as f32, p.y as f32, p.z as f32];
        let mut mesh = noshape_render::MeshData::default();
        for p in &pts {
            mesh.positions.push(f32v(centre + u * p[0] + v * p[1]));
            mesh.normals.push(f32v(n));
            mesh.pick_ids.push(0);
        }
        mesh.indices = idx;
        Some(Instance::new(Drawable::Mesh(self.gpu.uploader().upload_mesh(&mesh))).with_color(noshape_scene::palette::linear(self.text_ink(Value::Drawn(0), centre, crate::theme::view().sketch_tool.preview, cx))).unlit().unpickable().ignore_clip().on_top().layer(32))
    }

    /// Use tool: preview the projection of the hovered edge / face edges.
    fn update_use_preview(&mut self) {
        let Some(ed) = &self.sketch else { return };
        if ed.tool != Tool::Use {
            if !ed.use_preview.is_empty()
                && let Some(ed) = &mut self.sketch
            {
                ed.use_preview.clear();
            }
            return;
        }
        let key = self.hover.clone();
        if self.ui_ref().is_some_and(|u| u.use_preview_for == key) {
            return;
        }
        let (frame, tol) = (ed.frame, ed.world_per_px);
        let out = match (self.hover.clone(), self.context.clone()) {
            (Some(r), Some(ctx)) => {
                let display = self.display.clone();
                noshape_ops::sketch_use::Model { context: &ctx, display: &display, frame: &frame }.use_preview(&r, tol)
            }
            _ => Vec::new(),
        };
        if let Some(ed) = &mut self.sketch {
            ed.use_preview = out;
        }
        if let Some(ui) = self.ui_mut() {
            ui.use_preview_for = key;
        }
    }

    /// Use (u, or its button) with model edges / vertices preselected:
    /// they are projected at once, the selection clears and no tool stays
    /// armed (live, behaviours "qa (2026-10-28) sketch Use (u) with
    /// preselected edges / face projects at once"; SKETCH-USE-PRESELECT).
    /// False when nothing was preselected.
    fn use_preselection(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let face = self.imprinted_selection_face(cx);
        // The sketch's own curves (none used) can't be projected into it: the error, the selection cleared, no tool
        // (qa EV1212-SKETCH-KEY-U-OWN-ENTITIES-NO-PROJECT-ERROR, live: a line and a circle selected + u).
        let used: Vec<noshape_sketch::EntityId> = self.sketch_data(cx).map(|d| d.external_refs.keys().map(|k| noshape_sketch::EntityId(*k)).collect()).unwrap_or_default();
        if let Some(ed) = self.sketch.as_mut().filter(|ed| ed.model_selection.is_empty() && face.is_none() && !ed.selection.is_empty() && ed.selection.iter().all(|e| !used.contains(e))) {
            ed.selection.clear();
            ed.message = Some(noshape_ops::sketch_use::USE_NOT_PROJECTED.into());
            self.refresh_scene(false, cx);
            cx.notify();
            return true;
        }
        let Some(ed) = self.sketch.as_mut().filter(|ed| !ed.model_selection.is_empty() || face.is_some()) else { return false };
        let mut refs = std::mem::take(&mut ed.model_selection);
        if face.is_some() {
            ed.selected_regions.clear();
        }
        refs.extend(face);
        let (frame, wpp, cursor) = (ed.frame, ed.world_per_px, ed.cursor.unwrap_or_default());
        let refs: Vec<Reference> = refs.into_iter().map(|r| self.used_source(r, cx)).collect();
        let Some(ctx) = self.context.clone() else { return true };
        let display = self.display.clone();
        let (mut changed, mut partly) = (false, false);
        let model = noshape_ops::sketch_use::Model { context: &ctx, display: &display, frame: &frame };
        for r in &refs {
            let used = self.with_sketch(cx, |_, data| noshape_ops::sketch_use::use_reference(data, model, wpp, cursor, r)) == Some(true);
            partly |= used && model.face_edges_left_out(r);
            changed |= used;
        }
        if changed {
            self.regen_sync(window, cx);
            if let Some(ed) = self.sketch.as_mut().filter(|_| partly) {
                ed.message = Some(noshape_ops::sketch_use::USE_FACE_PARTLY.into());
            }
        }
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// Project the hovered model edge (or all edges of a hovered face, or a vertex).
    fn use_hovered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = self.hover.clone() else { return };
        self.use_reference(r, window, cx);
    }

    /// What a Use of `r` uses: for the sketch's own used curve, its model edge again, a second copy (live
    /// used22-use-twice), never the sketch itself.
    fn used_source(&self, r: Reference, cx: &App) -> Reference {
        match &r {
            Reference::SketchEntity { sketch, entity } if self.sketch.as_ref().is_some_and(|ed| ed.feature == *sketch) => self.sketch_data(cx).and_then(|d| d.external_refs.get(entity).cloned()).unwrap_or(r),
            _ => self.imprinted_face(&r, cx).unwrap_or(r),
        }
    }

    /// The part's face an imprinted piece of the open sketch stands for: live of468-use-face picks the face of a sketch
    /// on it as the sketch's own face ("FACE" of the Sketch, its area), and Use / Offset take the face's edges.
    fn imprinted_face(&self, r: &Reference, cx: &App) -> Option<Reference> {
        let ed = self.sketch.as_ref()?;
        let Reference::SketchRegion { sketch, key } = r else { return None };
        let shown = self.display.sketches.iter().find(|s| s.feature == ed.feature).filter(|_| *sketch == ed.feature)?;
        if !shown.regions.iter().any(|q| q.imprinted && &q.key == key) {
            return None;
        }
        self.edit.as_ref()?.dialog.read(cx).feature.params.query("sketchPlane").first().cloned().filter(|f| matches!(f, Reference::Face(_)))
    }

    /// The face behind the open sketch's selected imprinted pieces, if any is selected.
    fn imprinted_selection_face(&self, cx: &App) -> Option<Reference> {
        let ed = self.sketch.as_ref()?;
        ed.selected_regions.iter().find_map(|k| self.imprinted_face(&Reference::SketchRegion { sketch: ed.feature, key: k.clone() }, cx))
    }

    /// Use on `r` (the Use tool's click, or the right-clicked edge's menu row).
    fn use_reference(&mut self, r: Reference, window: &mut Window, cx: &mut Context<Self>) {
        let r = self.used_source(r, cx);
        let Some(ed) = self.sketch.as_ref() else { return };
        let (frame, wpp, cursor) = (ed.frame, ed.world_per_px, ed.cursor.unwrap_or_default());
        let mut through = false;
        let (changed, partly) = match self.context.clone() {
            Some(ctx) => {
                let display = self.display.clone();
                let model = noshape_ops::sketch_use::Model { context: &ctx, display: &display, frame: &frame };
                through = model.end_on_through(&r);
                let changed = self.with_sketch(cx, |ed, data| {
                    let before: std::collections::HashSet<_> = data.sketch.entities().map(|e| e.id).collect();
                    let changed = noshape_ops::sketch_use::use_reference(data, model, wpp, cursor, &r);
                    // In construction mode the used curves are construction (live us162-q-mode).
                    if changed && ed.construction {
                        let new: Vec<_> = data.sketch.entities().filter(|e| !before.contains(&e.id) && e.kind() != noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
                        for id in new {
                            let _ = data.sketch.set_construction(id, true);
                        }
                    }
                    changed
                }) == Some(true);
                (changed, changed && model.face_edges_left_out(&r))
            }
            None => (false, false),
        };
        if changed {
            self.regen_sync(window, cx);
            if let Some(ed) = self.sketch.as_mut().filter(|_| partly) {
                ed.message = Some(noshape_ops::sketch_use::USE_FACE_PARTLY.into());
            }
        } else if let Some(ed) = &mut self.sketch {
            ed.message = Some(if through { noshape_ops::sketch_use::USE_NOT_PROJECTED } else { noshape_ops::sketch_use::USE_FAILED }.into());
        }
        cx.notify();
    }

    /// Whether the Dimension tool, with entities picked, places its dimension over plane `r` rather than picking it,
    /// so the plane doesn't light either (its outline reached: [`Self::plane_by_outline`]). Never the sketch's own, nor
    /// (ui-parity sketch-circle-dimension, qa SKETCH-DIM-PLACE-CLICK-SELECTS) with a circle picked or the plane the
    /// picked lines lie in.
    /// Off the plane's outline at viewport point `at` too: a quick click's hover can still be the plane lit over its
    /// face before the first pick (qa SKETCH-DIM-PLACE-PICKS-PLANE: workflow 01's placement made a 90° angle to Front).
    /// A constraint tool's picks too: an empty click past a pick hits no plane (live sketch-key-t-after-line s11).
    /// A plane seen edge on is picked by its trace as any other (live2 hm1224-lowlevel s539, hm1224-ses-editlate s97).
    pub(super) fn dimension_skips_plane(&self, r: &Reference, at: DVec2, cx: &App) -> bool {
        let Some(ed) = self.sketch.as_ref().filter(|s| matches!(s.tool, Tool::Dimension | Tool::Constraint(_))) else { return false };
        let picks = ed.tool_picks();
        if picks.is_empty() || !matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }) {
            return false;
        }
        let round_pick = ed.tool == Tool::Dimension && self.sketch_data(cx).is_some_and(|d| picks.iter().any(|e| matches!(d.sketch.kind(*e), Some(noshape_sketch::EntityKind::Circle | noshape_sketch::EntityKind::Arc))));
        let off_outline = || {
            let reach = self.dimension_plane_reach(cx).unwrap_or(DIM_PLANE_OUTLINE_PX);
            let Some(q) = self.display.planes.iter().find(|q| q.reference == *r) else { return true };
            let off = plane_outline_px(q, at, self.viewport.read(cx));
            let over_face = || plane_outline_px(q, pixel_right(at), self.viewport.read(cx)) <= FACE_PLANE_OUTLINE_PX && self.over_part_face(at, cx);
            off > reach && !over_face()
        };
        round_pick || self.is_own_sketch_plane(r, cx) || self.plane_holds_lines(r, &picks, cx) || off_outline()
    }

    /// The plane the Dimension tool (and a constraint tool) lights in place of `under`, what the pointer is on (`Some(None)`: nothing); `None`:
    /// `under` stands. With nothing picked yet a plane's outline wins over the sketch's region it crosses (live2
    /// hm1223-feel-flangeP s186: the Front plane's line through a ring is lit and picked).
    fn dimension_plane(&self, under: Option<&Reference>, vp: &Entity<Viewport>, cx: &App) -> Option<Option<(Reference, u32)>> {
        let by_outline = |reach: f64| self.plane_by_outline(vp.read(cx).pointer_position(), reach, vp, cx);
        // (Midpoint takes no plane there: live2 hm1226-edgeback s438.)
        let tool = self.sketch.as_ref().map(|ed| ed.tool).filter(|t| *t != Tool::Constraint(ConstraintTool::Midpoint));
        match under {
            None | Some(Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }) => self.dimension_plane_reach(cx).map(by_outline),
            // Over a part's face the Dimension tool and a constraint tool take the plane's line (live hm1227-sk-planeedge,
            // -planeedge2), over a region a constraint tool (live hm1226-edgeback s709: Coincident on the Right plane
            // seen edge on over a disc).
            Some(Reference::Face(_)) if matches!(tool, Some(Tool::Dimension | Tool::Constraint(_))) => {
                let lit = self.plane_by_outline(pixel_right(vp.read(cx).pointer_position()), FACE_PLANE_OUTLINE_PX, vp, cx)?;
                (!self.dimension_skips_plane(&lit.0, vp.read(cx).pointer_position(), cx)).then_some(Some(lit))
            }
            Some(Reference::SketchRegion { .. }) if matches!(tool, Some(Tool::Constraint(_))) => {
                by_outline(DIM_PLANE_OUTLINE_PX).map(Some)
            }
            Some(Reference::SketchRegion { sketch, .. }) => {
                self.sketch.as_ref().filter(|ed| ed.tool == Tool::Dimension && ed.tool_picks().is_empty() && ed.feature == *sketch)?;
                by_outline(DIM_PLANE_OUTLINE_PX).map(Some)
            }
            _ => None,
        }
    }

    /// With entities picked for a dimension, the reach in px of a plane's outline: ~2 px (live dimplane-1122), 6 px
    /// with an ellipse picked (live plane-behind-1121).
    fn dimension_plane_reach(&self, cx: &App) -> Option<f64> {
        let ed = self.sketch.as_ref().filter(|ed| ed.tool == Tool::Dimension && !ed.tool_picks().is_empty())?;
        Some(if self.sketch_data(cx).is_some_and(|d| !ed.takes_plane_faces(&d)) { 6.0 } else { DIM_PLANE_OUTLINE_PX })
    }

    /// Whether a part's face is what the pointer is on, at viewport point `at`.
    fn over_part_face(&self, at: DVec2, cx: &App) -> bool {
        let under = match self.viewport.read(cx).pick_under_pointer() {
            Some(id) => self.sketch_hover_id(id, cx).and_then(|id| self.built.as_ref()?.picks.get(id).map(|t| t.reference.clone())),
            None => self.reference_at(at, cx),
        };
        matches!(under, Some(Reference::Face(_)))
    }

    /// Whether `r` is the plane or face the edited sketch lies on (or a plane coincident with it).
    pub(super) fn is_own_sketch_plane(&self, r: &Reference, cx: &App) -> bool {
        let Some(ed) = self.sketch.as_ref() else { return false };
        let own = self.edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.query("sketchPlane").first().cloned());
        if own.as_ref() == Some(r) {
            return true;
        }
        if !matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }) {
            return false;
        }
        self.reference_plane(r).is_some_and(|f| {
            f.normal.cross(ed.frame.normal).length() < 1e-9 && (f.origin - ed.frame.origin).dot(ed.frame.normal).abs() < 1e-9
        })
    }

    /// Whether `r` is a datum or feature plane parallel to the open sketch's plane (its own included).
    fn parallel_to_sketch_plane(&self, r: &Reference) -> bool {
        let Some(ed) = self.sketch.as_ref() else { return false };
        matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. })
            && self.reference_plane(r).is_some_and(|f| f.normal.cross(ed.frame.normal).length() < 1e-9)
    }

    /// Whether the open sketch's lines `picks` (all lines) lie in plane `r`.
    fn plane_holds_lines(&self, r: &Reference, picks: &[noshape_sketch::EntityId], cx: &App) -> bool {
        let (Some(ed), Some(d), Some(f)) = (self.sketch.as_ref(), self.sketch_data(cx), self.reference_plane(r)) else { return false };
        let on = |q: DVec2| (ed.frame.to_world(q) - f.origin).dot(f.normal).abs() < 1e-9;
        picks.iter().all(|e| matches!(d.sketch.curve(*e), Some(noshape_sketch::Curve2::Line { a, b }) if on(a) && on(b)))
    }

    /// Plane frame of a plane-like reference (datum / feature plane, planar face).
    fn reference_plane(&self, r: &Reference) -> Option<PlaneFrame> {
        let (ctx, frame) = (self.context.clone()?, self.sketch.as_ref().map(|s| s.frame).unwrap_or(PlaneFrame::TOP));
        let display = self.display.clone();
        noshape_ops::sketch_use::Model { context: &ctx, display: &display, frame: &frame }.reference_plane(r)
    }

    /// The external sketch entity standing for a model reference, created
    /// on first use and linked so it follows the model: projected vertices,
    /// edges and other sketches' entities, plane traces, silhouettes of
    /// curved faces and (with `pierce`) the point where an edge crosses the
    /// sketch plane. `construction` marks reference-only geometry (picked
    /// by the dimension / constraint tools rather than used).
    pub(super) fn external_entity(&mut self, r: &Reference, pierce: bool, construction: bool, cx: &mut Context<Self>) -> Option<noshape_sketch::EntityId> {
        let ed = self.sketch.as_ref()?;
        let (frame, wpp, cursor) = (ed.frame, ed.world_per_px, ed.cursor.unwrap_or_default());
        let ctx = self.context.clone()?;
        let display = self.display.clone();
        self.with_sketch(cx, |_, data| noshape_ops::sketch_use::external_entity(data, noshape_ops::sketch_use::Model { context: &ctx, display: &display, frame: &frame }, wpp, cursor, r, pierce, construction))?
    }

    /// Intersection chosen with model faces selected sections them at once, as live (pi160-int-preselect).
    fn intersect_preselection(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(ed) = self.sketch.as_mut().filter(|ed| !ed.model_selection.is_empty()) else { return false };
        let (refs, frame) = (std::mem::take(&mut ed.model_selection), ed.frame);
        let Some(ctx) = self.context.clone() else { return true };
        let display = self.display.clone();
        let model = noshape_ops::sketch_use::Model { context: &ctx, display: &display, frame: &frame };
        let mut changed = false;
        for r in &refs {
            match self.with_sketch(cx, |ed, data| noshape_ops::sketch_use::intersect_face(ed, data, model, r)) {
                Some(Ok(c)) => changed |= c,
                Some(Err(m)) => {
                    if let Some(ed) = &mut self.sketch {
                        ed.message = Some(m);
                    }
                }
                None => {}
            }
        }
        if changed {
            self.regen_sync(window, cx);
        }
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// Intersection tool: section the hovered face with the sketch plane and
    /// add the resulting curves as fixed external geometry.
    fn intersect_hovered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(ctx), Some(frame)) = (self.context.clone(), self.sketch.as_ref().map(|s| s.frame)) else { return };
        let r = self.hover.clone().unwrap_or(Reference::Origin);
        let display = self.display.clone();
        match self.with_sketch(cx, |ed, data| noshape_ops::sketch_use::intersect_face(ed, data, noshape_ops::sketch_use::Model { context: &ctx, display: &display, frame: &frame }, &r)) {
            // The curves stay linked to the face and follow model changes.
            Some(Ok(true)) => self.regen_sync(window, cx),
            Some(Ok(false)) => {}
            Some(Err(m)) => {
                if let Some(ed) = &mut self.sketch {
                    ed.message = Some(m);
                }
            }
            None => {}
        }
        cx.notify();
    }

    pub(super) fn sketch_cancel(&mut self, cx: &mut Context<Self>) {
        self.sketch_cancel_leaving(false, cx);
    }

    /// Esc on the graphics. A new dimension's box left open and blurred by a click away (live sketch-edit-feel-1122)
    /// takes no keys: the Esc ends the Dimension tool and the box goes with it (live skdim18-point-line-order s37).
    pub(super) fn canvas_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let blurred = self.dim_input.as_ref().is_some_and(|(_, st, _)| !st.read(cx).focus_handle(cx).is_focused(window));
        // A reopened dimension's value applied by a click away goes back (live dim-click-away-1129).
        if let Some((_, before)) = self.ui.dim_restore.take().filter(|(c, _)| blurred && self.dim_input.as_ref().is_some_and(|(b, _, _)| b == c)) {
            self.with_sketch(cx, |_, data| *data = (*before).clone());
            self.regen_sync(window, cx);
        }
        let new_box = self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Dimension && s.dim_edit.as_ref().is_some_and(|d| d.created));
        self.sketch_cancel_leaving(blurred && new_box, cx);
    }

    fn sketch_cancel_leaving(&mut self, leave: bool, cx: &mut Context<Self>) {
        if self.ui_ref().is_some_and(|u| u.dim_menu.is_some() || u.pattern_menu.is_some()) {
            self.close_dim_menu(cx);
            return;
        }
        // Live (workflow 22 s11): Esc ending a chain leaves its end point plain under the still pointer.
        let mid_shape = self.sketch.as_ref().is_some_and(|s| s.tool.draws() && !s.clicks_empty());
        // Live sketch-dim-typed-text: past the Esc that emptied the Dimension tool's box ("0 mm", unfocused), the next
        // one is the tool's: the box goes with the tool.
        let leave_dimension = self.dim_input.is_some() && (leave || self.ui.dim_box_typed) && self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Dimension && s.dim_edit.is_some());
        let drew = self.sketch.as_ref().is_some_and(|s| s.tool.draws());
        let had_picks = self.sketch.as_ref().is_some_and(|s| picks_from_the_model(s.tool));
        let had_tool = self.sketch.as_ref().is_some_and(|s| s.tool != Tool::Select);
        let dim_picks = self.sketch.as_ref().filter(|s| s.tool == Tool::Dimension).map(|s| s.tool_picks()).unwrap_or_default();
        let under = self.ui.sketch_gpu_hover.and_then(|(_, id)| self.sketch_entity_of_pick(id?)).filter(|e| dim_picks.contains(e));
        let cancelled = self.sketch.as_mut().map(|s| s.cancel() && (!leave_dimension || s.cancel())).unwrap_or(false);
        // The plane a drawing tool left unlit lights at the next pick, also when it is the id under the pointer
        // (live2 hms1215-line-h-iso s109).
        if drew && self.sketch.as_ref().is_some_and(|s| !s.tool.draws()) {
            self.viewport.update(cx, |v, _| v.say_hover_again());
        }
        // (A plane's line a Dimension took as its second pick, no dimension placed, goes with the Escape: it was
        // nearer than an ellipse there at the next Dimension, live sketch-dim-ellipse-axes s17. So does a part's edge a
        // constraint tool or an Offset left undone took: the next click there took its unseen copy, not the edge, live2 hm1224-edgecoin s230.)
        if had_picks {
            self.with_sketch(cx, |_, data| crate::sketch_mode::prune_reference_only(data));
        }
        if cancelled && mid_shape {
            // (The hidden point of a first click on a model corner goes with the shape.)
            self.with_sketch(cx, |_, data| crate::sketch_mode::prune_reference_only(data));
            self.hold_sketch_hover(self.viewport.read(cx).pointer_position());
            self.ui.sketch_hover_held_by_esc = true;
        } else if had_tool && self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Select) {
            // The Esc that leaves a tool unlights what is under the still pointer (live2 hoverundo 4-esc1).
            self.hold_hover_after_key(None, cx);
        }
        if cancelled && under.is_some() {
            self.ui.sketch_hover_spent = under;
            self.hover = None;
            if let Some(ed) = &mut self.sketch {
                ed.hover = None;
            }
            self.refresh_scene(false, cx);
        }
        if self.sketch.as_ref().is_some_and(|s| s.offset_pending.is_none())
            && let Some(ui) = self.ui_mut()
        {
            ui.offset_input = None;
        }
        if cancelled {
            self.dim_input = None;
            self.close_otf_input();
            self.refresh_scene(false, cx);
            cx.notify();
        }
    }

    pub(super) fn sketch_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.waits_for_solve(|v, window, cx| v.sketch_delete(window, cx)) {
            return;
        }
        let gone = self.studio(cx).map(|s| noshape_ops::studio::missing_reference(&self.doc.read(cx).session.doc, s));
        let gone = move |r: &Reference| gone.as_ref().is_some_and(|g| g(r));
        let lit = self.sketch.as_ref().and_then(|ed| ed.hover);
        if self.with_sketch(cx, |ed, data| noshape_ops::sketch_use::delete_selection(ed, data, gone)) == Some(true) {
            self.hold_hover_after_key(lit, cx);
            self.regen_sync(window, cx);
        } else if self.sketch.as_ref().is_some_and(|ed| !ed.selected_regions.is_empty() && ed.selection.is_empty() && ed.selected_constraints.is_empty()) {
            self.message = Some((FeatureStatus::Warning, crate::sketch_mode::NOTHING_DELETED.into()));
            cx.notify();
        }
    }

    /// Toolbar activation: constraint tools apply to the selection first.
    pub(super) fn activate_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        if self.waits_for_solve(move |v, window, cx| v.activate_tool(tool, window, cx)) {
            return;
        }
        // (With no plane yet the tool takes the keyboard from the Sketch plane field, live2 hm1224-edgecoin s213.)
        if self.sketch_without_plane(cx) {
            window.focus(&self.focus, cx);
        }
        if tool == Tool::Use && self.use_preselection(window, cx) {
            return;
        }
        // Live (pi160-int-preselect): the preselected faces are sectioned and the tool stays on.
        if tool == Tool::Intersection && self.intersect_preselection(window, cx) {
            self.set_tool(tool, cx);
            return;
        }
        match tool {
            Tool::Constraint(c) => self.constraint(c, window, cx),
            t => {
                self.set_tool(t, cx);
                // Offset drops another sketch's picked point (live2 hms1215-offset-c s95: Sketch 1's vertex, then Offset, nothing selected).
                if t == Tool::Offset && self.drop_other_sketch_points() {
                    self.refresh_scene(false, cx);
                }
                if let Some(out) = self.with_sketch(cx, |ed, data| ed.apply_preselection(data)) {
                    self.apply_outcome(out, window, cx);
                    self.sync_dim_edit(window, cx);
                    self.sync_offset_input(window, cx);
                }
            }
        }
    }

    fn drop_other_sketch_points(&mut self) -> bool {
        let Some(ed) = self.sketch.as_mut() else { return false };
        let sketches = &self.display.sketches;
        let before = ed.model_selection.len();
        ed.model_selection.retain(|r| !matches!(r, Reference::SketchEntity { sketch, entity } if sketches.iter().any(|s| s.feature == *sketch && s.points.iter().any(|p| p.entity == *entity))));
        ed.model_selection.len() != before
    }

    fn set_tool(&mut self, tool: Tool, cx: &mut Context<Self>) {
        remember_group_tool(tool);
        // Leaving the Slot tool commits its preview (live Onshape).
        if self.with_sketch(cx, |ed, data| ed.commit_slot(data)).is_some_and(|o| o.changed) {
            self.draft_checkpoint(cx);
            self.needs_regen = true;
        }
        let drew = self.sketch.as_ref().is_some_and(|s| s.tool.draws());
        let picking = self.sketch.as_ref().map(|s| s.tool).filter(|t| picks_from_the_model(*t));
        let data = self.sketch_data(cx);
        if let Some(ed) = &mut self.sketch {
            if let Some(data) = &data {
                ed.draw_as_shown(data, tool);
            }
            ed.set_tool(tool);
        }
        // (What the tool before took from the model and didn't use goes with it, as with Escape.)
        if picking.is_some() && self.sketch.as_ref().is_some_and(|s| picking != Some(s.tool) && s.selection.is_empty() && s.tool_picks().is_empty()) {
            self.with_sketch(cx, |_, data| crate::sketch_mode::prune_reference_only(data));
        }
        if drew != tool.draws() {
            self.viewport.update(cx, |v, _| v.say_hover_again());
        }
        if tool == Tool::Trim {
            self.with_sketch(cx, |ed, data| ed.trim_started(&data.sketch));
        }
        self.push_tool_cursor(cx);
        if let Some(ui) = self.ui_mut() {
            ui.use_preview_for = None;
        }
        self.update_use_preview();
        self.close_otf_input();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    fn constraint(&mut self, c: ConstraintTool, window: &mut Window, cx: &mut Context<Self>) {
        // A selected region can't take a constraint: it goes (live2 hm1217-keysel: t).
        if let Some(ed) = self.sketch.as_mut() {
            ed.selected_regions.clear();
        }
        // Selected model edges / vertices take part as linked external entities.
        let mut model = self.sketch.as_mut().map(|ed| std::mem::take(&mut ed.model_selection)).unwrap_or_default();
        // Fix with sketch picks and a plane or a model edge fixes nothing; a face with them is left out (live2
        // hm1224-fixplane, sketch-hover-over-d s101).
        if c == ConstraintTool::Fix && self.sketch.as_ref().is_some_and(|ed| !ed.selection.is_empty()) {
            if self.selection.iter().chain(&model).any(|r| matches!(r, Reference::Plane(_) | Reference::Edge(_))) {
                self.selection.clear();
                if let Some(ed) = &mut self.sketch {
                    ed.selection.clear();
                }
                self.message = Some((noshape_model::display::FeatureStatus::Error, crate::sketch_mode::CONSTRAINT_NEEDS_SKETCH.into()));
                self.refresh_scene(false, cx);
                cx.notify();
                return;
            }
            model.retain(|r| !matches!(r, Reference::Face(_)));
        }
        // Pierce takes a model edge where it crosses the sketch plane, an edge's midpoint picked as the edge; a face, or
        // an edge along the plane, is refused (live pi175-pierce-face, pi160-pierce-parallel: live picked the edge there).
        let pierce = c == ConstraintTool::Pierce;
        if pierce {
            for r in &mut model {
                if let Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint } = r
                    && matches!(**on, Reference::Edge(_))
                {
                    *r = (**on).clone();
                }
            }
        }
        let edge = |r: &Reference| matches!(r, Reference::Edge(_) | Reference::SketchEntity { .. });
        let mut refusal = (pierce && model.iter().any(|r| !edge(r) && !matches!(r, Reference::Vertex(_)))).then_some(crate::sketch_mode::PIERCE_NEEDS_EDGE);
        for r in &model {
            if refusal.is_some() {
                break;
            }
            match self.external_entity(r, pierce && edge(r), true, cx) {
                Some(id) => {
                    if let Some(ed) = &mut self.sketch
                        && !ed.selection.contains(&id)
                    {
                        ed.selection.push(id);
                    }
                }
                None if pierce => refusal = Some(crate::sketch_mode::ENTITIES_NOT_USED),
                None => {}
            }
        }
        if let Some(text) = refusal {
            if let Some(ed) = &mut self.sketch {
                ed.selection.clear();
            }
            self.message = Some((noshape_model::display::FeatureStatus::Warning, text.into()));
            self.refresh_scene(false, cx);
            cx.notify();
            return;
        }
        let added = self.with_sketch(cx, |ed, data| ed.constraint_command(data, c)) == Some(true);
        if added {
            self.regen_sync(window, cx);
            // Live 2270: a constraint added takes the last refusal's banner away; "Sketch could not be solved." stays
            // while the sketch still doesn't solve (live sketch-hover-over-d s38: Fix in an over-defined sketch).
            if self.message.as_ref().is_some_and(|(k, m)| *k == noshape_model::display::FeatureStatus::Warning && m != crate::sketch_mode::SKETCH_NOT_SOLVED) {
                self.message = None;
            }
        }
        // Live 2270: a refusal's words in the yellow banner, kept until the next message or ×.
        if let Some(text) = self.sketch.as_mut().and_then(|s| s.refusal.take()) {
            self.message = Some((noshape_model::display::FeatureStatus::Warning, text));
        }
        // "Sketch could not be solved." (live).
        if let Some(text) = self.sketch.as_mut().and_then(|s| s.toast.take()) {
            self.message = Some((noshape_model::display::FeatureStatus::Warning, text));
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub(super) fn toggle_construction(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.with_sketch(cx, |ed, data| ed.toggle_construction(data)) == Some(true) {
            // Live sketch-hover-over-b s59, over-d s92: Q takes "Sketch could not be solved." away though the sketch
            // still doesn't solve; a constraint or dimension added brings it back (over-b s70).
            if self.message.as_ref().is_some_and(|(_, m)| m == crate::sketch_mode::SKETCH_NOT_SOLVED) {
                self.message = None;
                self.ui.not_solved_closed_at = self.sketch_data(cx).map(|d| d.sketch.constraints().count());
            }
            self.regen_sync(window, cx);
        }
        cx.notify();
    }

    /// The open sketch's selected curves, when only curves are selected.
    pub(super) fn selected_sketch_curves(&self, cx: &App) -> Vec<Reference> {
        let (Some(ed), Some(d)) = (self.sketch.as_ref(), self.sketch_data(cx)) else { return Vec::new() };
        if ed.selection.is_empty() || !ed.selected_regions.is_empty() || !ed.model_selection.is_empty() || !ed.selection.iter().all(|e| d.sketch.curve(*e).is_some()) {
            return Vec::new();
        }
        ed.selection.iter().map(|e| Reference::SketchEntity { sketch: ed.feature, entity: e.0 }).collect()
    }

    /// Accept the sketch and return references to all its regions.
    pub(super) fn finish_sketch(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Reference> {
        let Some(id) = self.sketch.as_ref().map(|s| s.feature) else { return Vec::new() };
        let regions: Vec<Reference> = self
            .display
            .sketches
            .iter()
            .find(|s| s.feature == id)
            .map(|s| s.regions.iter().map(|r| Reference::SketchRegion { sketch: id, key: r.key.clone() }).collect())
            .unwrap_or_default();
        self.accept_edit(false, window, cx);
        regions
    }

    // ------------------------------------------------------------ dimension value editing

    /// Keep the inline dimension input in sync with the editor's pending edit.
    fn sync_dim_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pending = self.sketch.as_ref().and_then(|s| s.dim_edit.clone());
        match pending {
            Some(edit) => {
                if self.dim_input.as_ref().is_some_and(|(c, _, _)| *c == edit.constraint) {
                    return;
                }
                let units = self.doc.read(cx).session.doc.settings.units;
                let text = self.sketch_data(cx).and_then(|data| crate::sketch_mode::dimension_edit_text(&data, edit.constraint, &units)).unwrap_or(edit.text);
                let state = cx.new(|cx| InputState::new(window, cx).default_value(text));
                let cid = edit.constraint;
                // (Clicking the canvas closes the box; the tolerance panel next
                // to it may take the focus without closing it.)
                let sub = cx.subscribe_in(&state, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
                    // Live (11-02, VAR-AUTOCOMPLETE-ENTER): Enter with the autofill
                    // list open inserts its highlighted entry and the box stays;
                    // when that changes nothing (`#var` typed whole), or the entry
                    // is "New variable…", it commits the typed text.
                    InputEvent::PressEnter { .. } => {
                        let text = st.read(cx).value().to_string();
                        if this.ui_ref().and_then(|u| u.dim_completion.as_ref()).is_some_and(|c| !c.picks_new(None) && c.enter_inserts(&text)) {
                            this.accept_dim_completion(cid, None, window, cx);
                            return;
                        }
                        if let Some(ui) = this.ui_mut() {
                            ui.dim_completion = None;
                        }
                        this.hold_hover_after_corner(cx);
                        this.commit_dimension(cid, &text, window, cx);
                    }
                    InputEvent::Change => {
                        this.ui.dim_invalid = false;
                        let units = this.doc.read(cx).session.doc.settings.units;
                        let committed = this.sketch_data(cx).and_then(|d| crate::sketch_mode::dimension_edit_text(&d, cid, &units));
                        this.ui.dim_box_typed |= !dim_box_untouched(committed.as_deref(), &st.read(cx).value());
                        let vars = this.sketch_variables(cx);
                        let dim = this.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| crate::sketch_mode::dim_unit(&c.kind)));
                        let list = crate::var_complete::VarCompletion::compute("dim", st.read(cx), &vars, dim);
                        if let Some(ui) = this.ui_mut() {
                            ui.dim_completion = list;
                        }
                        cx.notify();
                    }
                    _ => {}
                });
                state.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.select_all(window, cx);
                });
                // Live (qa5 F32): a Create variable popup left open with an
                // earlier box doesn't come back with this one.
                if let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) {
                    dialog.update(cx, |d, cx| d.close_external_create_variable(DIM_BOX_FIELD, cx));
                }
                self.dim_input = Some((cid, state, sub));
                self.ui.dim_restore = None;
                self.ui.dim_box_offset = Point::default();
                self.ui.dim_invalid = false;
                self.ui.dim_box_typed = false;
                if let Some(ui) = self.ui_mut() {
                    ui.dim_completion = None;
                }
            }
            None => {
                self.dim_input = None;
                self.ui.dim_restore = None;
                if let Some(ui) = self.ui_mut() {
                    ui.dim_completion = None;
                }
            }
        }
    }

    /// ↑ / ↓ / wheel in the dimension box (live: like dialog fields, the
    /// value steps by the workspace unit's step, Shift ×10, Ctrl ×0.1, stays
    /// selected and the sketch follows; the box stays open). False when the
    /// text can't step (an expression).
    fn step_dimension(&mut self, cid: noshape_sketch::ConstraintId, st: &Entity<InputState>, up: bool, mods: crate::quantity_field::StepMods, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // A configured dimension steps through Enter (it edits the active
        // configuration's value, see commit_dimension).
        if self.dimension_configuration(cid, cx).is_some() {
            return false;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let vars = self.sketch_variables(cx);
        let text = st.read(cx).value().to_string();
        let dim = noshape_units::evaluate(&text, &vars).ok().filter(|q| !q.is_unitless()).map(|q| q.dim).unwrap_or(noshape_units::Dim::LENGTH);
        let stepping = crate::quantity_field::Stepping { dim, prefs: &units, scope: &vars, integer: false, range: (None, None) };
        let Some(next) = crate::quantity_field::step_text(&text, up, mods, &stepping) else { return false };
        st.update(cx, |s, cx| {
            s.set_value(next.clone(), window, cx);
            s.select_all(window, cx);
        });
        if matches!(self.with_sketch(cx, |ed, data| ed.apply_dimension(data, cid, &next, &units, &vars)), Some(Ok(()))) {
            self.regen_sync(window, cx);
        }
        cx.notify();
        true
    }

    /// Esc in the dimension box. Live dimbox-esc-1125: the unit list open, it closes the list; a changed (or refused)
    /// box drops its text for a zero in the dimension's unit ("0 mm") and gives the sketch the keys back (qa4 F29),
    /// nothing committed, and the next Esc (the sketch's) closes it. An untouched box closes at once (qa4
    /// DIM-ESC-UNTOUCHED).
    fn dim_box_escape(&mut self, cid: noshape_sketch::ConstraintId, st: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ui) = self.ui_mut()
            && ui.dim_completion.take().is_some()
        {
            cx.notify();
            return;
        }
        let untouched = !self.ui.dim_box_typed && !self.ui.dim_invalid;
        // A chamfer's first distance goes on to its second box, as Enter (live sk28-chamfer-corner-typed-drag s23).
        if untouched && self.sketch.as_ref().is_some_and(|s| s.has_next_value_box()) {
            let text = st.read(cx).value().to_string();
            self.commit_dimension(cid, &text, window, cx);
            return;
        }
        self.ui.dim_invalid = false;
        window.focus(&self.focus, cx);
        if untouched {
            self.sketch_cancel(cx);
            return;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let dim = self.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| crate::sketch_mode::dim_unit(&c.kind)));
        let zero = noshape_units::format_quantity_with(noshape_units::Quantity::new(0.0, dim.unwrap_or(noshape_units::Dim::LENGTH)), &units, 0).replace('°', " deg");
        st.update(cx, |s, cx| s.set_value(zero, window, cx));
        cx.notify();
    }

    /// The dimension box's text as it would be applied ("41" → "41 mm"), left in the box without applying it: a click
    /// outside it or Tab (live sketch-edit-feel-1122). Text that doesn't evaluate stays as typed.
    fn format_dim_box(&mut self, cid: noshape_sketch::ConstraintId, st: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let vars = self.sketch_variables(cx);
        let Some(dim) = self.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| crate::sketch_mode::dim_unit(&c.kind))) else { return };
        let typed = st.read(cx).value().trim().trim_start_matches('=').trim().to_string();
        if noshape_units::evaluate_as(&typed, dim, &units, &vars).is_err() {
            return;
        }
        let text = noshape_model::quantity_text::commit_text(&typed, dim, &units, &vars);
        if text != st.read(cx).value().as_ref() {
            st.update(cx, |s, cx| s.set_value(text, window, cx));
        }
        cx.notify();
    }

    fn commit_dimension(&mut self, cid: noshape_sketch::ConstraintId, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.sketch_solving() {
            let text = text.to_string();
            self.waits_for_solve(move |v, window, cx| v.commit_dimension(cid, &text, window, cx));
            return;
        }
        self.ui.dim_restore = None;
        let units = self.doc.read(cx).session.doc.settings.units;
        // Enter on the untouched box keeps the exact value (the box shows it
        // rounded to 6 / 7 decimals). So does its typed value typed again, no step to undo (live
        // ev1212-sketch-dimension-dblclick-retyped-same: 30, 30 again, Ctrl+Z takes back the first).
        let vars = self.sketch_variables(cx);
        let unchanged = self.sketch_data(cx).is_some_and(|data| {
            crate::sketch_mode::dimension_edit_text(&data, cid, &units).is_some_and(|shown| shown == text.trim()) || crate::sketch_mode::same_dimension_text(&data, cid, text, &units, &vars)
        });
        if unchanged {
            let data = self.sketch_data(cx);
            if let Some(ed) = &mut self.sketch {
                // A new dimension leaves nothing selected (see below).
                if ed.dim_edit.take().is_some_and(|d| d.created) {
                    ed.selection.clear();
                    ed.selected_constraints.clear();
                }
                // A chamfer's first distance → its second (live).
                if let Some(d) = &data {
                    ed.open_next_value_box(d);
                }
            }
            self.dim_input = None;
            if self.sketch.as_ref().is_some_and(|s| s.dim_edit.is_some()) {
                self.sync_dim_edit(window, cx);
            } else {
                window.focus(&self.focus, cx);
            }
            // What it measured goes unlit at once, the pointer still (live2 hm1219-dimdraw placed-tool).
            self.refresh_scene(false, cx);
            cx.notify();
            return;
        }
        // Live (input behaviour, qa4 F6/F7): an unknown `#w` opens the Create
        // variable popup; other text that doesn't evaluate puts the field in
        // its invalid state (✓ disabled, the box stays open), no message.
        let kind = self.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| c.kind.clone()));
        let dim = kind.as_ref().map(crate::sketch_mode::dim_unit).unwrap_or(noshape_units::Dim::LENGTH);
        let typed = text.trim().trim_start_matches('=').trim();
        if noshape_units::evaluate_as(typed, dim, &units, &vars).is_err() {
            if let Some(name) = unknown_variable(typed, &vars) {
                self.open_dim_create_variable(cid, dim, name, window, cx);
            } else {
                self.ui.dim_invalid = true;
                // Live sketch-dim-typed-text: the text stays in the box, all of it selected.
                if let Some((_, st, _)) = self.dim_input.as_ref().filter(|(c, _, _)| *c == cid) {
                    st.clone().update(cx, |s, cx| s.select_all(window, cx));
                }
            }
            cx.notify();
            return;
        }
        // A configured dimension edits the value of the active configuration.
        if let Some((input, option)) = self.dimension_configuration(cid, cx) {
            let (Some(feature), key, tab, text) = (self.sketch.as_ref().map(|s| s.feature), configured_dim_key(cid), self.tab, text.trim().to_string()) else { return };
            self.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Edit configured dimension", cx, |ps| {
                    if let Some(cp) = ps.configuration.configured.iter_mut().find(|c| c.feature == feature && c.param == key && c.input == input) {
                        cp.values.insert(option, noshape_model::params::ParamValue::Expr(noshape_units::ExprValue::new(text)));
                    }
                });
            });
            if let Some(ed) = &mut self.sketch {
                ed.dim_edit = None;
            }
            self.dim_input = None;
            self.regen_sync(window, cx);
            window.focus(&self.focus, cx);
            cx.notify();
            return;
        }
        let created = self.sketch.as_ref().is_some_and(|ed| ed.dim_edit.as_ref().is_some_and(|d| d.constraint == cid && d.created));
        // A slow sketch (fuzz fz211: ~0.3 s a solve) solves off the UI thread: sketch input waits for it, and Onshape's
        // working overlay shows past its 0.9 s (pending.rs).
        if self.sketch_solves_slowly(cx) {
            // Stored with the workspace unit ("1" → "1 mm", `apply_dimension`).
            let job = self.with_sketch(cx, |ed, data| {
                let job = ed.prepare_dimension(data, cid, text, &units, &vars)?;
                let picked = (ed.selection.clone(), ed.selected_constraints.clone());
                dimension_taken(ed, data, created);
                Ok((job, data.sketch.clone(), picked))
            });
            let (job, mut sketch, picked) = match job {
                Some(Ok(j)) => j,
                Some(Err(e)) => return self.dimension_applied(Some(Err(e)), window, cx),
                None => return,
            };
            // The value is taken: its box closes, and the keys that follow are the sketch's.
            self.dim_input = None;
            self.sync_dim_edit(window, cx);
            if self.dim_input.is_none() {
                window.focus(&self.focus, cx);
            }
            self.regen_seq += 1;
            let seq = self.regen_seq;
            self.begin_pending(seq, window, cx);
            let solve = cx.background_spawn(async move {
                let report = sketch.solve_with(&job.opts);
                (job, sketch, report)
            });
            self.ui.sketch_solve = Some(cx.spawn_in(window, async move |this, cx| {
                let (job, sketch, report) = solve.await;
                let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                    this.ui.sketch_solve = None;
                    let res = this.with_sketch(cx, |ed, data| {
                        data.sketch = sketch;
                        let r = ed.finish_dimension(data, job, report);
                        if r.is_err() {
                            (ed.selection, ed.selected_constraints) = picked;
                        }
                        r
                    });
                    this.dimension_applied(res, window, cx);
                    this.end_pending(seq, cx);
                    this.take_waiting_input(window, cx);
                });
            }));
            cx.notify();
            return;
        }
        let res = self.with_sketch(cx, |ed, data| {
            // Stored with the workspace unit ("1" → "1 mm", `apply_dimension`).
            let r = ed.apply_dimension(data, cid, text, &units, &vars);
            if r.is_ok() {
                dimension_taken(ed, data, created);
            }
            r
        });
        self.dimension_applied(res, window, cx);
    }

    /// The open sketch is slow to solve (its last regeneration took 50 ms or more): its dimension edits solve and its
    /// edits regenerate off the UI thread.
    fn sketch_solves_slowly(&self, _cx: &App) -> bool {
        // Tests choose (`ui.slow_sketch`), never a loaded runner's regeneration time (Windows CI 12-17: a typed value
        // still solving off the UI thread when the sketch closed).
        #[cfg(test)]
        return self.ui.slow_sketch && self.sketch.is_some();
        #[cfg(not(test))]
        self.sketch.as_ref().is_some_and(|ed| self.display.feature_state(ed.feature).is_some_and(|s| s.time_ms >= 50.0))
    }

    /// The model computes in the background and isn't done in a moment (a sketch opened while a large document still
    /// loads): the UI thread never waits for it.
    fn model_still_computes(&self, cx: &App) -> bool {
        let now = cx.background_executor().now();
        self.regen_runs.running() > 0 && self.regen_busy_since.is_some_and(|t| now.saturating_duration_since(t) >= std::time::Duration::from_millis(50))
    }

    /// A solve off the UI thread owns the sketch: a typed dimension's, a drop's, or a released drag's last step.
    pub(super) fn sketch_solving(&self) -> bool {
        self.ui.sketch_solve.is_some() || self.ui.drag_release.is_some()
    }

    /// Input while the sketch solves is taken once the solve is in, in its order. False: it can be taken now.
    pub(super) fn waits_for_solve(&mut self, input: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static) -> bool {
        let waits = self.sketch_solving();
        if waits {
            self.ui.sketch_waiting.push_back(Box::new(input));
        }
        waits
    }

    /// A press or release on the view waits with its place on the sketch, so a view turned meanwhile keeps it there.
    /// (Moves aren't kept: the press brings its own.)
    fn view_event_waits(&mut self, vp: &Entity<Viewport>, ev: &ViewportEvent, cx: &App) {
        let position = match ev {
            ViewportEvent::ToolDown { position, .. } | ViewportEvent::ToolDrag { position } | ViewportEvent::ToolUp { position, .. } => Some(*position),
            ViewportEvent::LabelDown { .. } | ViewportEvent::ContextMenu { .. } => None,
            _ => return,
        };
        let place = position.and_then(|p| {
            let (v, ed) = (vp.read(cx), self.sketch.as_ref()?);
            let (o, d) = v.ray(pointer_pixel_point(p));
            let world = ed.frame.to_world(ed.plane_point(o, d)?);
            Some((world, v.project(world)?))
        });
        let (vp, mut ev) = (vp.clone(), ev.clone());
        self.waits_for_solve(move |v, window, cx| {
            let turned = place.and_then(|(world, was)| Some(vp.read(cx).project(world)? - was)).unwrap_or_default();
            if let ViewportEvent::ToolDown { position, .. } | ViewportEvent::ToolDrag { position } | ViewportEvent::ToolUp { position, .. } = &mut ev {
                *position += turned;
            }
            v.ui.sketch_replays = true;
            if let ViewportEvent::ToolDown { position, modifiers, .. } = &ev {
                v.sketch_viewport_event(&vp, &ViewportEvent::PointerMove { position: *position, modifiers: *modifiers }, window, cx);
            }
            v.begin_gesture(&ev, cx);
            v.sketch_viewport_event(&vp, &ev, window, cx);
            if matches!(ev, ViewportEvent::ToolUp { .. }) {
                v.end_gesture(cx);
            }
            v.ui.sketch_replays = false;
        });
    }

    fn take_waiting_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while !self.sketch_solving()
            && let Some(input) = self.ui.sketch_waiting.pop_front()
        {
            input(self, window, cx);
        }
    }

    /// ✓, Undo and Redo don't wait for the solve: the sketch holds the typed value already (its regeneration solves
    /// it), a released drag ends where it was let go, and the input that waited comes first.
    pub(super) fn end_sketch_solve(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        loop {
            if self.ui.sketch_solve.take().is_some() {
                self.end_pending(self.regen_seq, cx);
                self.draft_checkpoint(cx);
            } else if let Some((position, modifiers)) = self.ui.drag_release.take() {
                (self.ui.sketch_drag, self.ui.drag_next) = (None, None);
                let vp = self.viewport.clone();
                let (o, d) = vp.read(cx).ray(pointer_pixel_point(position));
                let at = self.sketch.as_ref().and_then(|ed| ed.plane_point(o, d));
                if let Some(out) = at.and_then(|p| self.with_sketch(cx, |ed, data| ed.tool_drag(data, p))) {
                    self.apply_outcome(out, window, cx);
                }
                self.sketch_viewport_event(&vp, &ViewportEvent::ToolUp { position, modifiers }, window, cx);
                self.end_gesture(cx);
            } else if let Some(input) = self.ui.sketch_waiting.pop_front() {
                input(self, window, cx);
            } else {
                return;
            }
        }
    }

    /// A slow sketch's geometry drag step (fuzz fz211: up to ~0.2 s) solves off the UI thread: the last solved shape
    /// stays on screen, the pointer's moves meanwhile make one next step, its release waits for the solve. False: the
    /// pointer at `p` needs no geometry solve, or the sketch is quick (solved on the UI thread).
    fn drag_off_thread(&mut self, p: DVec2, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.sketch_solves_slowly(cx) {
            return false;
        }
        let Some((step, mut sketch)) = self.with_sketch(cx, |ed, data| Some((ed.drag_step(&data.sketch, p)?, data.sketch.clone()))).flatten() else { return false };
        let solve = cx.background_spawn(async move {
            let solved = step.solve(&mut sketch);
            (step, sketch, solved)
        });
        self.ui.sketch_drag = Some(cx.spawn_in(window, async move |this, cx| {
            let (step, sketch, solved) = solve.await;
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                this.ui.sketch_drag = None;
                // (A drag ended meanwhile, Esc: the step is dropped.)
                let out = this.with_sketch(cx, |ed, data| {
                    ed.geometry_dragging().then(|| {
                        data.sketch = sketch;
                        ed.drag_stepped(data, &step, solved)
                    })
                });
                if let Some(out) = out.flatten() {
                    this.apply_outcome(out, window, cx);
                }
                this.sync_sketch_dragging(cx);
                if let Some(p) = this.ui.drag_next.take()
                    && this.drag_off_thread(p, window, cx)
                {
                    return;
                }
                if let Some((position, modifiers)) = this.ui.drag_release.take() {
                    let vp = this.viewport.clone();
                    this.sketch_viewport_event(&vp, &ViewportEvent::ToolUp { position, modifiers }, window, cx);
                    this.end_gesture(cx);
                }
                this.take_waiting_input(window, cx);
            });
        }));
        true
    }

    /// A slow sketch's dropped drag solves off the UI thread, as a typed dimension's (`commit_dimension`).
    fn solve_dropped(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut sketch) = self.sketch_data(cx).map(|d| d.sketch.clone()) else { return };
        let level = self.sketch.as_ref().and_then(|ed| ed.dropped_level);
        self.regen_seq += 1;
        let seq = self.regen_seq;
        self.begin_pending(seq, window, cx);
        let solve = cx.background_spawn(async move {
            crate::sketch_mode::solve_drop(&mut sketch, level);
            sketch
        });
        self.ui.sketch_solve = Some(cx.spawn_in(window, async move |this, cx| {
            let sketch = solve.await;
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                this.ui.sketch_solve = None;
                if this.with_sketch(cx, |_, data| data.sketch = sketch).is_some() {
                    this.regen_sync(window, cx);
                }
                this.end_pending(seq, cx);
                this.take_waiting_input(window, cx);
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// A typed dimension value applied (`res`): the box, the message and the regeneration follow.
    fn dimension_applied(&mut self, res: Option<Result<(), String>>, window: &mut Window, cx: &mut Context<Self>) {
        match res {
            Some(Ok(())) => {
                // (The next value's box, open since a slow solve began, keeps what is typed in it.)
                let next = self.sketch.as_ref().and_then(|ed| ed.dim_edit.as_ref()).map(|d| d.constraint);
                self.dim_input = self.dim_input.take().filter(|(c, _, _)| next == Some(*c));
                self.regen_sync(window, cx);
                if self.sketch.as_ref().is_some_and(|s| s.dim_edit.is_some()) {
                    self.sync_dim_edit(window, cx);
                }
                // Solvable again: the warning goes (live); it stays beside another conflict (live sketch-hover-over-b s74).
                let not_solved = self.message.as_ref().is_some_and(|(_, m)| m == crate::sketch_mode::SKETCH_NOT_SOLVED);
                if not_solved && self.sketch_data(cx).is_none_or(|d| d.sketch.holds()) {
                    self.message = None;
                }
                // A chamfer's second box keeps the focus (live sketch-tools-1123).
                if self.dim_input.is_none() {
                    window.focus(&self.focus, cx);
                    // The value taken, nothing lights under the still pointer, the dimension neither (live2
                    // hm1221-userflow4 s321, s525).
                    self.hold_sketch_hover(self.viewport.read(cx).pointer_position());
                    self.ui.sketch_hover_held_by_esc = false;
                    if let Some(u) = self.ui_mut() {
                        u.label_hover = None;
                    }
                    if let Some(ed) = &mut self.sketch {
                        ed.hover_constraint = None;
                    }
                    self.viewport.update(cx, |v, _| v.say_label_again());
                }
            }
            Some(Err(e)) if e == crate::sketch_mode::SKETCH_NOT_SOLVED => {
                // Live (qa5 dim conflict, SK1): the value is taken and the box
                // closes; the sketch shows red and Onshape's yellow "Sketch
                // could not be solved." stays until it solves or closes.
                if let Some(ed) = &mut self.sketch {
                    ed.dim_edit = None;
                }
                self.dim_input = None;
                self.regen_sync(window, cx);
                self.message = Some((FeatureStatus::Warning, e));
                window.focus(&self.focus, cx);
            }
            Some(Err(e)) if e == crate::sketch_mode::DIM_NOT_POSITIVE || e == crate::sketch_mode::DIM_NOT_NEGATIVE => {
                // Live (audit 1969: RADIUS −5): the box stays, pink, ✓ greyed.
                self.ui.dim_invalid = true;
            }
            Some(Err(e)) => {
                // Show the resulting (possibly conflicting) state, red where it fails.
                self.regen_sync(window, cx);
                self.message = Some((FeatureStatus::Error, e));
            }
            None => {}
        }
        cx.notify();
    }

    /// Pick entry `index` (the selected one when `None`) of the dimension
    /// box's autofill list: insert the variable, or "New variable…" opens
    /// the Create variable popup for the typed name.
    fn accept_dim_completion(&mut self, cid: noshape_sketch::ConstraintId, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.ui_mut().and_then(|u| u.dim_completion.take()) else { return };
        let Some(state) = self.dim_input.as_ref().filter(|d| d.0 == cid).map(|d| d.1.clone()) else { return };
        if c.picks_new(index) {
            let dim = self.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| crate::sketch_mode::dim_unit(&c.kind))).unwrap_or(noshape_units::Dim::LENGTH);
            if let Some(name) = c.new_variable.clone() {
                self.open_dim_create_variable(cid, dim, name, window, cx);
            }
        } else {
            c.accept(index, &state, window, cx);
        }
        cx.notify();
    }

    /// The Create variable popup for the dimension box (the Sketch dialog's
    /// own, drawn next to the box): `name` prefilled, the dimension's value.
    fn open_dim_create_variable(&mut self, cid: noshape_sketch::ConstraintId, dim: noshape_units::Dim, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(dialog), Some(state)) = (self.edit.as_ref().map(|e| e.dialog.clone()), self.dim_input.as_ref().filter(|d| d.0 == cid).map(|d| d.1.clone())) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let previous = self.sketch_data(cx).and_then(|d| crate::sketch_mode::dimension_edit_text(&d, cid, &units)).filter(|t| !t.contains('#')).unwrap_or_default();
        let kind = if dim == noshape_units::Dim::ANGLE { noshape_model::params::NumKind::Angle } else if dim.is_unitless() { noshape_model::params::NumKind::Real } else { noshape_model::params::NumKind::Length };
        let field = crate::feature_dialog::ExternalField { path: DIM_BOX_FIELD, state, kind: Some(kind), previous, name };
        dialog.update(cx, |d, cx| d.open_external_create_variable(field, window, cx));
    }

    pub(super) fn open_dim_edit(&mut self, cid: noshape_sketch::ConstraintId, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let text = self
            .edit
            .as_ref()
            .and_then(|e| {
                e.dialog.read(cx).sketch_data().and_then(|d| {
                    d.dimension_exprs.get(&cid.0).map(|x| x.text.clone()).or_else(|| {
                        let c = d.sketch.constraint(cid)?;
                        crate::sketch_mode::dimension_edit_text(d, c.id, &units)
                    })
                })
            })
            .unwrap_or_default();
        if let Some(ed) = &mut self.sketch {
            ed.dim_edit = Some(crate::sketch_mode::DimEdit { constraint: cid, text, created: false, compact: false, at: None });
            // The label is replaced by the input, so it never sees the hover end.
            ed.hover_constraint = None;
            // The double-click's first click selected it: a line clicked and deleted after the edit leaves it (live2
            // hm1224-ses-editlate, -editlate2, -editlate5).
            ed.selected_constraints.retain(|c| *c != cid);
        }
        self.sync_dim_edit(window, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ on-the-fly dimension boxes

    /// Key press on the view while sketching: digits start typing into the
    /// on-the-fly dimension box (or set a polygon's side count).
    fn sketch_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = &ev.keystroke.modifiers;
        if m.control || m.platform || !self.focus.contains_focused(window, cx) || window.has_focused_input(cx) {
            return;
        }
        if self.sketch_solving() {
            let ev = ev.clone();
            self.waits_for_solve(move |v, window, cx| v.sketch_key_down(&ev, window, cx));
            return;
        }
        if self.ui.sketch_drag.is_some() {
            return;
        }
        let Some(ed) = &mut self.sketch else { return };
        if m.alt {
            return;
        }
        let ch = ev.keystroke.key_char.clone().unwrap_or_else(|| ev.keystroke.key.clone());
        if ch.chars().count() != 1 {
            return;
        }
        let Some(c) = ch.chars().next() else { return };
        // Polygon: the number of sides can be typed before the circumference click.
        if matches!(ed.tool, Tool::Polygon | Tool::CircumPolygon) && ed.otf.is_none() && c.is_ascii_digit() {
            if ed.polygon_typed.len() >= 2 {
                ed.polygon_typed.clear();
            }
            ed.polygon_typed.push(c);
            if let Ok(n) = ed.polygon_typed.parse::<usize>() {
                // Live sk-2 (sketch-polygon-sides-typed): the canvas spinner shows it, no message.
                ed.polygon_sides = n.clamp(3, 50);
            }
            self.refresh_scene(false, cx);
            cx.notify();
            cx.stop_propagation();
            return;
        }
        if ed.otf.is_none() || !(c.is_ascii_digit() || matches!(c, '.' | '-' | '=' | '(')) {
            return;
        }
        // "=#name" enters a variable ("#" alone is the view shortcut).
        let first = if c == '=' { String::new() } else { c.to_string() };
        self.open_otf_input(Some(first), window, cx);
        cx.stop_propagation();
    }

    /// The model edge under a viewport point, picked geometrically (6 px):
    /// an edge at the nearest hit's depth.
    /// Another shown sketch's point within a point's reach of `position`, the nearest.
    fn other_sketch_point_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let own = self.sketch.as_ref().map(|s| s.feature);
        let vp = self.vp().read(cx);
        let at = |p: [f32; 3]| vp.project(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).map(|s| (s - position).length());
        // A point behind a part isn't taken (qa mmq-17, live s-circle#9: Sketch 1's point under Part 1's edge, the edge).
        let seen = |p: [f32; 3]| self.seen_at(DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])), vp);
        self.display
            .sketches
            .iter()
            .filter(|s| !s.hidden && Some(s.feature) != own)
            .flat_map(|s| s.points.iter().filter(|p| !p.external && !p.handle).filter_map(move |p| Some((at(p.position)?, p.position, Reference::SketchEntity { sketch: s.feature, entity: p.entity }))))
            .filter(|(d, q, _)| *d <= OTHER_SKETCH_POINT_REACH_PX && seen(*q))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.2)
    }

    /// The model vertex lit under the click, if it is there (live hover-combined-1125 5-sk-V2: the vertex lit at an
    /// edge's end is what the click selects, not that edge).
    fn lit_vertex_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let r = self.hover.clone().filter(|r| matches!(r, Reference::Vertex(_)))?;
        (self.model_vertex_on_screen(&r, cx)?.distance(position) <= 12.0).then_some(r)
    }

    /// Where the model vertex `r` is drawn on screen.
    fn model_vertex_on_screen(&self, r: &Reference, cx: &App) -> Option<DVec2> {
        let at = self.display.bodies.iter().find_map(|b| b.vertex_refs.iter().position(|v| v == r).and_then(|i| b.mesh.vertices.get(i)))?;
        self.vp().read(cx).project(DVec3::new(f64::from(at[0]), f64::from(at[1]), f64::from(at[2])))
    }

    /// A model vertex drawn on the sketch's origin.
    fn vertex_on_sketch_origin(&self, r: &Reference, cx: &App) -> bool {
        let Some(ed) = &self.sketch else { return false };
        let (Some(v), Some(o)) = (self.model_vertex_on_screen(r, cx), self.vp().read(cx).project(ed.frame.origin)) else { return false };
        v.distance(o) <= 2.0
    }

    /// A press before the hover is back (a jump, a slow machine): the hover becomes what lies at the press, as a hovered
    /// click there takes, never what lit where the pointer was (live2 hm1225-nohover-a and -b, 28 cells, two takes). A
    /// drawing tool goes by the cursor already; a lit glyph or value keeps the press.
    fn hover_by_place(&mut self, position: DVec2, vp: &Entity<Viewport>, cx: &App) {
        self.ui.hover_of_press = false;
        self.margin_gives_way(position, vp, cx);
        let Some(ed) = &self.sketch else { return };
        let held = self.ui.sketch_hover_held_at.is_some_and(|at| at.distance(position) <= 0.5);
        let overlay = ed.hover_constraint.is_some() || ed.pressed_label.is_some() || ed.pressed_glyph.is_some();
        let waited = self.ui.sketch_replays;
        if ed.tool.draws() || !waited && (vp.read(cx).hover_settled() || held || overlay) {
            return;
        }
        let known = vp.read(cx).pick_under_pointer().filter(|_| !waited).map(|id| self.sketch_hover_id(id, cx));
        let under = match known {
            Some(id) => id.and_then(|id| self.built.as_ref()?.picks.get(id).map(|t| t.reference.clone())),
            None => self.reference_at(position, cx),
        };
        let under = match self.dimension_plane(under.as_ref(), vp, cx) {
            Some(plane) => plane.map(|p| p.0),
            None => under,
        };
        let use_face = self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Use) && matches!(under, Some(Reference::Face(_)));
        let under = under.filter(|r| !self.parallel_to_sketch_plane(r) && (use_face || !self.is_own_sketch_plane(r, cx)));
        self.hover = under.map(|r| self.middle_with_no_tool(r, position, cx));
        let region = match &self.hover {
            Some(Reference::SketchRegion { sketch, key }) => Some((*sketch, key.clone())),
            _ => None,
        };
        if let Some(ed) = &mut self.sketch {
            ed.hover_region = region.filter(|r| r.0 == ed.feature).map(|r| r.1);
        }
        self.ui.hover_of_press = true;
    }

    /// A press on a tile's clear margin before the hover is back goes to the geometry the margin gives way to, as when
    /// hovered (live ea167-q s28, sp154c-tangent-arcs s40).
    fn margin_gives_way(&mut self, position: DVec2, vp: &Entity<Viewport>, cx: &App) {
        let Some((glyph, ..)) = self.sketch.as_ref().filter(|ed| !ed.tool.draws()).and_then(|ed| ed.pressed_glyph) else { return };
        if vp.read(cx).hover_settled() || self.ui.glyph_tile == Some(glyph) {
            return;
        }
        let under = self.reference_at(position, cx).and_then(|r| self.built.as_ref()?.picks.ids_for(&r).first().copied());
        if !self.glyph_yields_to(glyph, under, cx) {
            return;
        }
        if let Some(ed) = &mut self.sketch {
            ed.pressed_glyph = None;
            ed.pressed_glyph_at = None;
            ed.hover_constraint = None;
        }
    }

    /// With no tool, the middle of the part edge or another sketch's line `r` where `position` is in its window, as when
    /// hovered (live ev1213-face-sketch-use-model-edge-then-hover-it s5: a jump to the edge's middle, clicked at once, its
    /// Midpoint); else `r`.
    fn middle_with_no_tool(&self, r: Reference, position: DVec2, cx: &App) -> Reference {
        use super::behaviors::{SKETCH_MIDPOINT_WINDOW_PX, at_tool_midpoint, in_midpoint_window};
        let own = self.sketch.as_ref().filter(|s| s.tool == Tool::Select).map(|s| s.feature);
        let Some(own) = own else { return r };
        let middle = || self.vp().read(cx).project(self.edge_midpoint(&r)?);
        let there = match &r {
            Reference::Edge(_) => middle().is_some_and(|m| at_tool_midpoint(m, position)),
            Reference::SketchEntity { sketch, .. } if *sketch != own && !self.is_sketch_spline(&r, cx) => {
                middle().is_some_and(|m| in_midpoint_window(m, position, SKETCH_MIDPOINT_WINDOW_PX))
            }
            _ => false,
        };
        if there { Reference::Implicit { on: Box::new(r), inference: noshape_model::reference::Inference::Midpoint } } else { r }
    }

    /// What lies at `position`, without the GPU: the open sketch's entity in reach, another sketch's point, the Origin, a
    /// model vertex, an edge, another sketch's curve, the open sketch's region, another sketch's region, a face, a plane.
    fn reference_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let ed = self.sketch.as_ref()?;
        let vp = self.vp().read(cx);
        let (o, d) = vp.ray(position);
        let q = ed.plane_point(o, d);
        let own = |e: noshape_sketch::EntityId| Reference::SketchEntity { sketch: ed.feature, entity: e.0 };
        // Mirror before its line looks past the sketch's points, circles and regions and the Origin, as its hover does (live
        // sk28-mirror-circle-chain s24: on the Origin, the line through it).
        let mirror = ed.tool == Tool::Mirror && !ed.has_mirror_axis();
        let entity = q.filter(|_| ed.tool != Tool::Intersection).and_then(|q| if mirror { self.line_near(q, cx) } else { self.sketch_pick_at(q, cx) });
        let region = || {
            let id = self.sketch_region_pick_at(q.filter(|_| ed.tool != Tool::Intersection && !mirror)?)?;
            self.built.as_ref()?.picks.get(id).map(|t| t.reference.clone())
        };
        // (The sketch's own plane lets the one behind it through, live sketch-hover-over-d s97: Front behind Top.)
        let planes = || noshape_model::interaction::planes_along_ray(&self.display, o, d, 0.0).into_iter().map(|h| h.reference);
        // A plane seen edge-on by its line, before another's fill, as the pick takes it (live2 hm1224-ses-editlate s140).
        let traced = || {
            let picks = &self.built.as_ref()?.picks;
            let off = |r: &Reference| vp.traced_plane_reach(*picks.ids_for(r).first()?, position);
            let lines = self.display.planes.iter().map(|q| &q.reference).filter(|r| !self.is_own_sketch_plane(r, cx)).filter_map(|r| Some((r, off(r)?)));
            lines.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(r, _)| r.clone())
        };
        let plane = || traced().or_else(|| planes().find(|r| !self.is_own_sketch_plane(r, cx)));
        // Dimension takes a part edge running through the Origin, as its hover does (live2 hm1230-dim-longedge).
        let on_edge = || ed.tool == Tool::Dimension && self.model_vertex_at(position, cx).is_none() && self.model_edge_at(position, cx).is_some();
        entity
            .map(own)
            .or_else(|| self.other_sketch_point_at(position, cx))
            .or_else(|| self.origin_at(position, cx).filter(|_| !mirror && !on_edge()))
            .or_else(|| self.model_vertex_at(position, cx))
            .or_else(|| self.model_edge_at(position, cx))
            .or_else(|| self.other_sketch_curve_at(position, cx))
            .or_else(region)
            .or_else(|| self.other_sketch_region_at(position, cx))
            .or_else(|| self.model_face_at(position, cx))
            .or_else(plane)
    }

    /// The open sketch's line nearest `p` in reach, whatever else lies there.
    fn line_near(&self, p: DVec2, cx: &App) -> Option<noshape_sketch::EntityId> {
        let ed = self.sketch.as_ref()?;
        let data = self.sketch_data(cx)?;
        let sk = &data.sketch;
        let off = |e| match ed.screen_metric() {
            Some(m) => sk.screen_distance_to(e, p, &m),
            None => sk.distance_to(e, p),
        };
        let lines = sk.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| Some((e.id, off(e.id)?)));
        lines.filter(|x| x.1 <= ed.world_per_px * crate::sketch_mode::CURVE_REACH_PX).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }

    /// Whether nothing of a part lies in front of `at` on screen.
    fn seen_at(&self, at: DVec3, vp: &Viewport) -> bool {
        let Some(s) = vp.project(at) else { return false };
        let tol = vp.camera.world_per_pixel(vp.size().y) * 2.0;
        let (o, d) = vp.ray(s);
        let depth = (at - o).dot(d.normalize_or_zero());
        let hits = noshape_model::interaction::entities_along_ray(&self.display, o, d, 0.0, &|_| false, 8);
        hits.into_iter().find(|h| matches!(h.reference, Reference::Face(_))).is_none_or(|h| h.depth >= depth - tol)
    }

    /// The shown Origin, where its glyph covers `position`.
    fn origin_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let vp = self.vp().read(cx);
        self.built.as_ref().filter(|b| b.picks.has_origin())?;
        let on = vp.project(DVec3::ZERO)?.distance(position) <= super::behaviors::ORIGIN_COVER_PX;
        (on && self.seen_at(DVec3::ZERO, vp)).then_some(Reference::Origin)
    }

    /// The nearest model vertex in whose pick square `position` is, none in front of it.
    fn model_vertex_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let vp = self.vp().read(cx);
        let shown = self.display.bodies.iter().filter(|b| !b.hidden);
        shown
            .flat_map(|b| b.mesh.vertices.iter().zip(&b.vertex_refs))
            .filter_map(|(v, r)| {
                let at = DVec3::new(f64::from(v[0]), f64::from(v[1]), f64::from(v[2]));
                let on = vp.project(at).filter(|on| crate::viewport::in_vertex_square(position, *on, 1.0))?;
                let depth = (at - vp.camera.eye()).dot(vp.camera.forward());
                self.seen_at(at, vp).then(|| (on.distance(position), depth, r))
            })
            // (Of corners at one place on screen the front one, as the hover's pick.)
            .reduce(|best, c| if c.0 < best.0 - 0.15 || (c.0 <= best.0 + 0.15 && c.1 < best.1) { c } else { best })
            .map(|x| x.2.clone())
    }

    /// The nearest curve of another shown sketch within an edge's reach of `position`, nothing in front of it.
    fn other_sketch_curve_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let open = self.sketch.as_ref()?.feature;
        let vp = self.vp().read(cx);
        let world = |p: &[f32; 3]| DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
        let near = |points: &[[f32; 3]]| {
            let spans = points.windows(2).filter_map(|w| {
                let (a, b) = (world(&w[0]), world(&w[1]));
                let (p, q) = (vp.project(a)?, vp.project(b)?);
                let t = ((position - p).dot(q - p) / (q - p).length_squared().max(1e-12)).clamp(0.0, 1.0);
                Some(((p + (q - p) * t).distance(position), a + (b - a) * t))
            });
            spans.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 <= OTHER_SKETCH_CURVE_REACH_PX)
        };
        let shown = self.display.sketches.iter().filter(|s| !s.hidden && s.feature != open);
        shown
            .flat_map(|s| s.curves.iter().filter(|c| !c.external && !c.handle).filter_map(move |c| Some((near(&c.points)?, s.feature, c.entity))))
            .filter(|((_, at), ..)| self.seen_at(*at, vp))
            .min_by(|a, b| a.0.0.total_cmp(&b.0.0))
            .map(|(_, sketch, entity)| Reference::SketchEntity { sketch, entity })
    }

    /// The nearest region of another shown sketch under `position`, the smallest where they overlap (live used22-use-region:
    /// Use over a circle drawn on the part's top takes the circle, not the top's edges).
    fn other_sketch_region_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let open = self.sketch.as_ref()?.feature;
        let vp = self.vp().read(cx);
        let (o, d) = vp.ray(position);
        let d = d.normalize_or_zero();
        let corner = |q: [f32; 3]| DVec3::new(f64::from(q[0]), f64::from(q[1]), f64::from(q[2]));
        let shown = self.display.sketches.iter().filter(|s| !s.hidden && s.feature != open);
        let hits = shown.flat_map(|s| s.regions.iter().map(move |r| (s.feature, r))).filter_map(|(sketch, r)| {
            let on = |t: &[u32; 3]| {
                let [a, b, c] = t.map(|i| corner(r.positions[i as usize]));
                noshape_scene::camera_ops::ray_triangle(o, d, a, b, c)
            };
            let depth = r.indices.as_chunks::<3>().0.iter().find_map(on)?;
            self.seen_at(o + d * depth, vp).then_some((depth, sketch, r))
        });
        let level = vp.camera.world_per_pixel(vp.size().y);
        hits.reduce(|x, y| if y.0 < x.0 - level || (y.0 <= x.0 + level && y.2.area < x.2.area) { y } else { x })
            .map(|(_, sketch, r)| Reference::SketchRegion { sketch, key: r.key.clone() })
    }

    /// The nearest model face under `position`.
    fn model_face_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let (o, d) = self.vp().read(cx).ray(position);
        let hits = noshape_model::interaction::entities_along_ray(&self.display, o, d, 0.0, &|_| false, 8);
        hits.into_iter().find(|h| matches!(h.reference, Reference::Face(_))).map(|h| h.reference)
    }

    /// The middle of the part edge a click at `position` takes with a tool that takes them: the lit one, else by where the
    /// click is, over the edge itself, over its `unseen` copy from an earlier pick (live2 hm1223-edgemid s392) and before
    /// the hover is back; or what wins beside the Origin ([`Self::origin_before`]).
    fn part_edge_middle_at(&self, position: DVec2, unseen: bool, cx: &App) -> Option<Reference> {
        use noshape_model::reference::Inference;
        self.sketch.as_ref().filter(|s| super::behaviors::takes_edge_midpoints(s.tool))?;
        let lit = self.hover.as_ref().filter(|r| matches!(r, Reference::Implicit { inference: Inference::Midpoint, .. }));
        let by_place = !self.vp().read(cx).hover_settled() || (lit.is_none() && (unseen || matches!(self.hover, Some(Reference::Edge(_)))));
        if !by_place {
            return lit.cloned();
        }
        if let Some(corner) = self.lit_vertex_at(position, cx) {
            return self.origin_before(&corner, position, cx).or_else(|| lit.cloned());
        }
        let edge = self.model_edge_at(position, cx)?;
        if let Some(r) = self.origin_before(&edge, position, cx) {
            return Some(r);
        }
        let middle = self.vp().read(cx).project(self.edge_midpoint(&edge)?)?;
        super::behaviors::at_tool_midpoint(middle, position).then(|| Reference::Implicit { on: Box::new(edge), inference: Inference::Midpoint })
    }

    /// Dimension beside the Origin (DECISIONS DIM-ORIGIN-WINS-UNDER-POINTER): of the Origin, the part corner there (`other`,
    /// or one its glyph covers) and the middle of the edge there, the point nearest the pointer. None: what the pick gave
    /// (`other`) stays, as where two of them are drawn at one place (live2 hm1223-edgemid s208).
    pub(super) fn origin_before(&self, other: &Reference, position: DVec2, cx: &App) -> Option<Reference> {
        const COVERED_PX: f64 = 6.0;
        const SAME_PLACE_PX: f64 = 1.0;
        const REACH_PX: f64 = 20.0;
        self.sketch.as_ref().filter(|s| s.tool == Tool::Dimension)?;
        self.built.as_ref().filter(|b| b.picks.has_origin())?;
        let vp = self.vp().read(cx);
        let origin = vp.project(DVec3::ZERO).filter(|o| o.distance(position) <= REACH_PX)?;
        let nearer = |a: DVec2, b: DVec2| a.distance(b) > SAME_PLACE_PX && a.distance(position) < b.distance(position);
        let corner = if matches!(other, Reference::Vertex(_)) {
            Some((self.model_vertex_on_screen(other, cx)?, other.clone()))
        } else {
            let covered = |at: &DVec2| (SAME_PLACE_PX..=COVERED_PX).contains(&at.distance(origin));
            self.model_vertex_at(position, cx).and_then(|r| Some((self.model_vertex_on_screen(&r, cx)?, r))).filter(|(at, _)| covered(at))
        };
        let middle_of = |e: Reference| {
            let at = vp.project(self.edge_midpoint(&e)?)?;
            super::behaviors::at_tool_midpoint(at, position).then_some((at, e))
        };
        let own = Some(other.clone()).filter(|r| matches!(r, Reference::Edge(_)));
        let middle = own.and_then(middle_of).or_else(|| middle_of(self.model_edge_at(position, cx)?));
        let others = [corner.as_ref().map(|c| c.0), middle.as_ref().map(|m| m.0)];
        if others.iter().flatten().count() > 0 && others.iter().flatten().all(|p| nearer(origin, *p)) {
            return self.origin_at(position, cx);
        }
        let first = match (middle, corner) {
            (Some((at, e)), None) => nearer(at, origin).then_some(e),
            (Some((at, e)), Some((c, _))) if nearer(at, c) => Some(e),
            (_, c) => return c.map(|c| c.1).filter(|r| r != other),
        };
        first.filter(|e| e != other).map(|e| Reference::Implicit { on: Box::new(e), inference: noshape_model::reference::Inference::Midpoint })
    }

    fn model_edge_at(&self, position: DVec2, cx: &App) -> Option<Reference> {
        let vp = self.vp().read(cx);
        let (o, d) = vp.ray(position);
        let tol = vp.camera.world_per_pixel(vp.size().y) * 6.0;
        let hits = noshape_model::interaction::entities_along_ray(&self.display, o, d, tol, &|_| false, 8);
        let first = hits.first()?.depth;
        // Of the edges there, the nearest on screen (live ev1213-face-sketch-line-start-2p5-off-model-corner: the top
        // edge 3.6 px away, not the side 4.9 px away); of edges as near (meeting at a corner), the one running most
        // nearly across the screen (live sketch-tools-1123 use-convert: on the origin's corner the edge along x; the
        // upright edge, seen end on, drew nothing: qa SKT-USE-HOVER). The front one of two behind each other (nearest first).
        let measure = |r: &Reference| -> Option<(f64, f64)> {
            let pl = self.display.bodies.iter().find_map(|b| b.edge_refs.iter().position(|e| e == r).and_then(|i| b.mesh.edges.get(i)))?;
            let pts: Vec<DVec2> = pl.iter().filter_map(|q| vp.project(DVec3::new(f64::from(q[0]), f64::from(q[1]), f64::from(q[2])))).collect();
            let (lo, hi) = (pts.iter().copied().reduce(DVec2::min)?, pts.iter().copied().reduce(DVec2::max)?);
            let d = hi - lo;
            if d.length() < 2.0 {
                return None;
            }
            let seg = |a: DVec2, b: DVec2| {
                let ab = b - a;
                let t = if ab.length_squared() > 0.0 { ((position - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                position.distance(a + ab * t)
            };
            let near = pts.windows(2).map(|w| seg(w[0], w[1])).fold(f64::INFINITY, f64::min);
            Some((near, d.x / (d.x + d.y)))
        };
        hits.into_iter()
            .filter(|h| h.depth <= first + tol * 2.0 && matches!(h.reference, Reference::Edge(_)))
            .filter_map(|h| Some((measure(&h.reference)?, h.reference)))
            .reduce(|best, c| if c.0.0 < best.0.0 - 1.0 || (c.0.0 <= best.0.0 + 1.0 && c.0.1 > best.0.1 + 1e-3) { c } else { best })
            .map(|(_, r)| r)
    }

    /// Show an input for the active on-the-fly box: `first` replaces the
    /// suggested value (typing), `None` keeps it selected.
    fn open_otf_input(&mut self, first: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(data) = self.sketch_data(cx) else { return };
        let Some(ed) = &mut self.sketch else { return };
        let Some((_, suggested, _)) = ed.otf_boxes(&data, &units).into_iter().find(|b| b.2) else { return };
        ed.otf_typing = true;
        let init = first.clone().unwrap_or(suggested);
        let state = cx.new(|cx| InputState::new(window, cx).default_value(init.clone()));
        let sub = cx.subscribe_in(&state, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                let text = st.read(cx).value().to_string();
                this.commit_otf_input(&text, window, cx);
            }
        });
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            match &first {
                // The caret after the typed key, set after `focus` so it wins
                // over the field's select-on-focus (OTF-FIRST-KEY:
                // `set_cursor_position` focuses again, which dropped that, so
                // the key came up selected and the next one replaced it).
                Some(f) => s.set_selected_range(f.len()..f.len(), cx),
                None => s.select_all(window, cx),
            }
        });
        if let Some(ui) = self.ui_mut() {
            ui.otf_input = Some((state, sub));
        }
        self.ui.otf_box_offset = Point::default();
        cx.notify();
    }

    /// Click on a pattern's `Nx` label or an on-canvas value: type a new one.
    /// A click on a pattern's count or spacing label picks it; a double-click opens its box (live 11-04, as a
    /// dimension's).
    fn pattern_label_clicked(&mut self, h: crate::sketch_mode::PatternHandle, clicks: usize, init: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ui) = self.ui_mut() {
            ui.pattern_label_picked = (clicks < 2).then_some(h);
        }
        if clicks >= 2 {
            self.open_count_edit(h, init, window, cx);
        }
        cx.notify();
    }

    /// A Transform handle's value box, open for typing with its text selected: opened, or its text updated while it's
    /// open (an arrow's box opens while the arrow is held, live sk28-transform-shaft-drag s16).
    fn show_xf_value(&mut self, h: crate::sketch_mode::PatternHandle, window: &mut Window, cx: &mut Context<Self>) {
        use crate::sketch_mode::PatternHandle as H;
        let Some(v) = self.sketch.as_ref().map(|ed| match h {
            H::Rotate => ed.xf_angle,
            H::MoveX | H::MoveY => ed.xf_move_value(h),
            _ => ed.xf_scale,
        }) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let text = transform_value_text(h, v, &units);
        let Some(st) = self.ui_ref().and_then(|u| u.count_edit.as_ref()).filter(|e| e.0 == h).map(|e| e.1.clone()) else {
            self.open_count_edit(h, text, window, cx);
            return;
        };
        st.update(cx, |s, cx| {
            if s.value() != text.as_str() {
                s.set_value(text, window, cx);
            }
            s.focus(window, cx);
            s.select_all(window, cx);
        });
    }

    /// A finished pattern's label typed in and entered: patterned again (live sk38-linear-count-edit-later s48).
    fn finish_pattern_label_edit(&mut self, id: u32, h: crate::sketch_mode::PatternHandle, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let v = match pattern_value_dim(h) {
            Some(dim) => {
                let units = self.doc.read(cx).session.doc.settings.units;
                let vars = self.sketch_variables(cx);
                noshape_units::evaluate_as(text.trim().trim_start_matches('='), dim, &units, &vars).map(|q| q.value).map_err(|e| e.to_string())
            }
            None => {
                let counts = self.sketch_data(cx).and_then(|d| d.patterns.iter().find(|p| p.id == id).map(|p| p.counts(h == crate::sketch_mode::PatternHandle::LinearSecondCount)));
                let Some(n) = counts.and_then(|counts| self.typed_count(text, &counts, cx)) else {
                    self.refuse_count(Some(id), cx);
                    return;
                };
                Ok(n as f64)
            }
        };
        let v = match v {
            Ok(v) => v,
            Err(e) => {
                self.message = Some((FeatureStatus::Error, e));
                if let Some(ui) = self.ui_mut() {
                    ui.finished_edit = Some(id);
                }
                cx.notify();
                return;
            }
        };
        if let Some(ui) = self.ui_mut() {
            ui.count_edit = None;
        }
        window.focus(&self.focus, cx);
        match self.with_sketch(cx, |ed, data| ed.edit_finished_pattern(data, id, h, v, Some(text.trim()))) {
            Some(out) => self.apply_outcome(out, window, cx),
            None => cx.notify(),
        }
    }

    /// The instances a count's box gives: a whole number in range, typed or worked out from an expression.
    fn typed_count(&self, text: &str, counts: &std::ops::RangeInclusive<usize>, cx: &App) -> Option<usize> {
        let units = self.doc.read(cx).session.doc.settings.units;
        let q = noshape_units::evaluate_as(text.trim().trim_start_matches('='), Dim::UNITLESS, &units, &self.sketch_variables(cx)).ok()?;
        whole_count(q.value, counts)
    }

    /// A count that is none (live hm0101: "2.5", "0", "#nope"): the box stays open with its text, no message.
    fn refuse_count(&mut self, finished: Option<u32>, cx: &mut Context<Self>) {
        if let Some(ui) = self.ui_mut() {
            ui.count_invalid = true;
            ui.finished_edit = finished;
        }
        cx.notify();
    }

    fn open_count_edit(&mut self, h: crate::sketch_mode::PatternHandle, init: String, window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| InputState::new(window, cx).default_value(init));
        let sub = cx.subscribe_in(&state, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            match ev {
                InputEvent::PressEnter { .. } => {
                    let text = st.read(cx).value().to_string();
                    // As the dimension box's: Enter takes the list's entry when that changes the text.
                    if this.ui_ref().and_then(|u| u.count_completion.as_ref()).is_some_and(|c| !c.picks_new(None) && c.enter_inserts(&text)) {
                        this.accept_count_completion(None, window, cx);
                        return;
                    }
                    if let Some(ui) = this.ui_mut() {
                        ui.count_completion = None;
                    }
                    if let Some(id) = this.ui_mut().and_then(|u| u.finished_edit.take()) {
                        this.finish_pattern_label_edit(id, h, &text, window, cx);
                        return;
                    }
                    if let Some(dim) = pattern_value_dim(h) {
                        let units = this.doc.read(cx).session.doc.settings.units;
                        let vars = this.sketch_variables(cx);
                        match noshape_units::evaluate_as(text.trim().trim_start_matches('='), dim, &units, &vars) {
                            Ok(q) => {
                                if let Some(ed) = &mut this.sketch {
                                    ed.type_pattern_value(h, q.value, text.trim());
                                }
                            }
                            Err(e) => {
                                this.message = Some((FeatureStatus::Error, e.to_string()));
                                cx.notify();
                                return;
                            }
                        }
                    } else {
                        let counts = match (h, &this.sketch) {
                            (crate::sketch_mode::PatternHandle::LinearCount, Some(ed)) => linear_counts(ed.pattern_second_count),
                            (crate::sketch_mode::PatternHandle::LinearSecondCount, Some(ed)) => linear_counts(ed.pattern_count),
                            _ => CIRCULAR_COUNTS,
                        };
                        let Some(n) = this.typed_count(&text, &counts, cx) else {
                            this.refuse_count(None, cx);
                            return;
                        };
                        if let Some(ed) = &mut this.sketch {
                            ed.type_pattern_value(h, n as f64, text.trim());
                        }
                    }
                    // A Transform arrow's, ring's or scale box stays open, its value retyped and selected (live
                    // sk28-transform-dimensioned s30; tf203-ring-type: "90 deg"; tr170-scale-type: "2").
                    if matches!(h, crate::sketch_mode::PatternHandle::MoveX | crate::sketch_mode::PatternHandle::MoveY)
                        || (matches!(h, crate::sketch_mode::PatternHandle::Rotate | crate::sketch_mode::PatternHandle::Scale) && this.sketch.as_ref().is_some_and(|ed| ed.tool == crate::sketch_mode::Tool::Transform))
                    {
                        this.refresh_scene(false, cx);
                        this.show_xf_value(h, window, cx);
                        return;
                    }
                    if let Some(ui) = this.ui_mut() {
                        ui.count_edit = None;
                    }
                    window.focus(&this.focus, cx);
                    this.refresh_scene(false, cx);
                    cx.notify();
                }
                InputEvent::Blur => {
                    if let Some(ui) = this.ui_mut() {
                        // The canvas's press blurs the box first: an empty click still gives it the focus back.
                        ui.xf_box_at_press = ui.count_edit.take().map(|e| e.0);
                        ui.finished_edit = None;
                        ui.count_completion = None;
                    }
                    cx.notify();
                }
                InputEvent::Change => {
                    let dim = pattern_value_dim(h).unwrap_or(Dim::UNITLESS);
                    let list = crate::var_complete::VarCompletion::compute("pattern", st.read(cx), &this.sketch_variables(cx), Some(dim));
                    if let Some(ui) = this.ui_mut() {
                        ui.count_completion = list;
                    }
                    cx.notify();
                }
                _ => {}
            }
        });
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        if let Some(ui) = self.ui_mut() {
            ui.count_edit = Some((h, state, sub));
            ui.count_invalid = false;
            ui.count_completion = None;
        }
        cx.notify();
    }

    fn accept_count_completion(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.ui_mut().and_then(|u| u.count_completion.take()) else { return };
        let Some(st) = self.ui_ref().and_then(|u| u.count_edit.as_ref()).map(|e| e.1.clone()) else { return };
        if !c.picks_new(index) {
            c.accept(index, &st, window, cx);
        }
        cx.notify();
    }

    /// A pattern's count or spacing box, its autofill list under it taking ↑ / ↓ and Tab.
    /// `bare`: a Transform value (focused or not), in the bare box of a typed length (live hm1219-sktools3-transform
    /// drag-line-up10: 77 × 28, 1 px #1651B0 all round, a 2 px underline while focused, the value right-aligned).
    fn pattern_box(&self, st: &Entity<InputState>, bare: Option<bool>, cx: &mut Context<Self>) -> Div {
        let units = self.doc.read(cx).session.doc.settings.units;
        let list = self.ui_ref().and_then(|u| u.count_completion.as_ref()).map(|c| {
            let view = cx.entity();
            c.render_end(&self.sketch_variables(cx), &units, move |i, window, cx| view.update(cx, |this, cx| this.accept_count_completion(Some(i), window, cx)))
        });
        let input = match bare {
            Some(focused) => div()
                .relative()
                .h(noshape_ui::sm(28.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::accent_fill())
                .rounded(noshape_ui::sm_corner(2.))
                .shadow(noshape_ui::control_shadow(1., 3., 0.2))
                .map(noshape_ui::loose_field)
                .child(Input::new(st).xsmall().appearance(false).text_size(noshape_ui::text_step(13.33)).text_align(TextAlign::Right).px(noshape_ui::field_side(3.)).h(noshape_ui::text_line(25.)))
                .when(focused && !noshape_ui::floating(), |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill())))
                .into_any_element(),
            None => {
                let invalid = self.ui_ref().is_some_and(|u| u.count_invalid);
                crate::quantity_field::invalid_field_tip(div().id("sk-pattern-field").child(Input::new(st).xsmall().map(noshape_ui::name_field)), invalid, String::new()).into_any_element()
            }
        };
        div().child(input).children(list).capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
            let k = &e.keystroke;
            if k.modifiers.modified() || this.ui_ref().is_none_or(|u| u.count_completion.is_none()) {
                return;
            }
            match k.key.as_str() {
                "up" | "down" => {
                    if let Some(c) = this.ui_mut().and_then(|u| u.count_completion.as_mut()) {
                        c.move_selection(if k.key == "up" { -1 } else { 1 });
                    }
                }
                "tab" => this.accept_count_completion(None, window, cx),
                _ => return,
            }
            cx.stop_propagation();
            cx.notify();
        }))
        // (The input's own Esc would put the committed text back first.)
        .when(bare.is_none(), |d| {
            d.capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                cx.stop_propagation();
                this.pattern_box_escape(window, cx);
            }))
        })
    }

    /// Esc closes a count's or spacing's box alone, the tool stays (live hm0102-sk-patprobe s35, s45); an open list first.
    fn pattern_box_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ui) = self.ui_mut() else { return };
        if ui.count_completion.take().is_none() {
            (ui.count_edit, ui.finished_edit, ui.count_invalid) = (None, None, false);
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    fn close_otf_input(&mut self) {
        if let Some(ui) = self.ui_mut() {
            ui.otf_input = None;
            ui.otf_error = None;
        }
        if let Some(ed) = &mut self.sketch {
            ed.otf_typing = false;
        }
    }

    fn commit_otf_input(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let vars = self.sketch_variables(cx);
        let res = self.with_sketch(cx, |ed, data| ed.commit_otf(data, text, &units, &vars));
        match res {
            // Live value-box-look-1123 ("abc", "5+", "-3" Enter): the box stays open with its text all selected, drawn
            // invalid until the next Enter, no message; its hover says why.
            Some(Err(_)) if self.sketch.as_ref().is_some_and(|ed| ed.otf.is_some()) => {
                let tip = self.sketch.as_ref().and_then(|ed| ed.otf_active_dim()).map(|dim| otf_error_tip(text, dim, &units, &vars));
                if let Some(ui) = self.ui_mut() {
                    ui.otf_error = Some(tip.unwrap_or_else(|| crate::quantity_field::INVALID_TIP.to_string()));
                    if let Some((st, _)) = &ui.otf_input {
                        st.update(cx, |s, cx| s.select_all(window, cx));
                    }
                }
                cx.notify();
                return;
            }
            Some(Err(e)) => {
                self.message = Some((FeatureStatus::Error, e));
                cx.notify();
                return;
            }
            Some(Ok(())) => self.regen_sync(window, cx),
            None => {}
        }
        self.close_otf_input();
        // The next box (rectangle height, ellipse minor axis) waits on the
        // canvas as after the click: typing opens it (live).
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Tab in the box on the untouched suggestion: switch to the other box.
    fn otf_switch(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ed) = &mut self.sketch {
            ed.otf_step(delta);
        }
        self.close_otf_input();
        self.open_otf_input(None, window, cx);
        self.refresh_scene(false, cx);
    }

    /// Tab / Shift+Tab in the box (live, behaviours "skasm (2026-10-28)
    /// sketch value boxes: Tab"): on a typed value nothing is applied and the
    /// box stays, the value gets its unit ("30" → "30 mm"), all selected, so
    /// the next keys replace it; on the untouched suggestion the other box
    /// becomes the active one.
    fn otf_tab(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(st) = self.ui_ref().and_then(|u| u.otf_input.as_ref()).map(|(st, _)| st.clone()) else { return };
        let Some(dim) = self.sketch.as_ref().and_then(|ed| ed.otf_active_dim()) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let text = st.read(cx).value().to_string();
        let suggested = self.sketch_data(cx).and_then(|data| self.sketch.as_ref()?.otf_boxes(&data, &units).into_iter().find(|b| b.2).map(|b| b.1));
        if suggested.as_deref().map(str::trim) == Some(text.trim()) {
            self.otf_switch(delta, window, cx);
            return;
        }
        let vars = self.sketch_variables(cx);
        let shown = noshape_model::quantity_text::commit_text(text.trim().trim_start_matches('=').trim(), dim, &units, &vars);
        st.update(cx, |s, cx| {
            if !shown.is_empty() {
                s.set_value(shown, window, cx);
            }
            s.select_all(window, cx);
        });
        cx.notify();
    }

    /// Tab with the hints showing and no input open: switch the active one.
    /// Tab elsewhere goes on to its other bindings.
    fn otf_hint_tab(&mut self, delta: isize, cx: &mut Context<Self>) {
        if !self.otf_hint_step(delta, cx) {
            cx.propagate();
        }
    }

    /// Tab steps the on-the-fly boxes; with none it walks the bottom-right buttons as from the graphics (live
    /// offset-tab-focus-1130: Tab in a sketch focuses Measure).
    fn sketch_tab(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.otf_hint_step(delta, cx) && !self.eval_tab(delta > 0, window, cx) {
            cx.propagate();
        }
    }

    fn otf_hint_step(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let Some(ed) = self.sketch.as_mut().filter(|ed| ed.otf.is_some()) else { return false };
        ed.otf_step(delta);
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// Esc in the box: drop the boxes (the geometry stays undimensioned).
    fn cancel_otf(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_otf_input();
        if let Some(ed) = &mut self.sketch {
            ed.otf = None;
        }
        window.focus(&self.focus, cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Drop the box input when the editor dropped its boxes (new click, tool change).
    fn sync_otf_input(&mut self) {
        let gone = self.sketch.as_ref().is_none_or(|s| s.otf.is_none());
        if gone && self.ui_ref().is_some_and(|u| u.otf_input.is_some()) {
            self.close_otf_input();
        }
    }

    // ------------------------------------------------------------ tool option fields

    fn set_sketch_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(ed) = &mut self.sketch else { return };
        ed.text_string = text.to_string();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The Text dialog's textarea (one Esc closes the dialog: no revert on Esc).
    fn text_area(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Entity<TextareaState>> {
        if let Some((st, _)) = self.ui_ref().and_then(|u| u.text_area.as_ref()) {
            return Some(st.clone());
        }
        let text = self.sketch.as_ref()?.text_string.clone();
        let state = cx.new(|cx| TextareaState::new(window, cx).default_value(text));
        let sub = cx.subscribe_in(&state, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if let InputEvent::Change = ev {
                let mut t = st.read(cx).value().to_string();
                // Input stops at 250 characters, new lines included, the caret after what fit (live text23-char-limit).
                let before = this.sketch.as_ref().map(|ed| ed.text_string.clone()).unwrap_or_default();
                if let Some((kept, caret)) = cap_insert(&before, &t, 250) {
                    t = kept.clone();
                    st.update(cx, |s, cx| {
                        s.set_value(kept, window, cx);
                        s.set_selected_range(caret..caret, cx);
                    });
                }
                this.set_sketch_text(&t, cx);
            }
        });
        self.ui_mut()?.text_area = Some((state.clone(), sub));
        Some(state)
    }

    // ------------------------------------------------------------ sketch text

    /// Font / bold / italic / flip in the Text dialog.
    fn set_text_style(&mut self, style: TextStyle, cx: &mut Context<Self>) {
        // The Text dialog edits its own copy; ✓ applies it (live Onshape).
        if let Some(ed) = &mut self.sketch {
            match style {
                TextStyle::Font(f) => {
                    // A font without the face drops it, and the next Text remembers it off (live text23-font-orbitron s33).
                    let font = noshape_sketch::text::SKETCH_FONTS.iter().find(|x| x.name == f);
                    ed.text_bold &= font.is_none_or(|x| x.bold);
                    ed.text_italic &= font.is_none_or(|x| x.italic);
                    ed.text_font = f.to_string();
                }
                TextStyle::Bold => ed.text_bold = !ed.text_bold,
                TextStyle::Italic => ed.text_italic = !ed.text_italic,
                TextStyle::FlipHorizontal => ed.text_flip_horizontal = !ed.text_flip_horizontal,
                TextStyle::FlipVertical => ed.text_flip_vertical = !ed.text_flip_vertical,
            }
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Font, bold, italic (and flip for existing texts) controls.
    /// The sketch Text dialog as live's recorder reads it (runner 2026-11-14.11): the font, the B / I toggles its font
    /// has (Inter has no Italic: left out), the flips, the text and "n/250 characters".
    pub(super) fn sketch_text_ui_state(&self, cx: &App) -> Option<serde_json::Value> {
        use noshape_sketch::text::{SKETCH_DEFAULT_FONT, SKETCH_FONTS};
        use serde_json::json;
        let ed = self.sketch.as_ref().filter(|e| e.text_dialog_open())?;
        let font = SKETCH_FONTS.iter().find(|f| f.name == ed.text_font).or_else(|| SKETCH_FONTS.iter().find(|f| f.name == SKETCH_DEFAULT_FONT));
        let (has_bold, has_italic) = font.map_or((true, true), |f| (f.bold, f.italic));
        let toggle = |label: &str, on: bool| json!({ "label": label, "kind": "toggle", "checked": on });
        let mut fields = vec![json!({ "label": "Font", "kind": "select", "value": font.map_or(ed.text_font.as_str(), |f| f.name) })];
        if has_bold {
            fields.push(toggle("Bold", ed.text_bold));
        }
        if has_italic {
            fields.push(toggle("Italic", ed.text_italic));
        }
        fields.push(toggle("Flip horizontal", ed.text_flip_horizontal));
        fields.push(toggle("Flip vertical", ed.text_flip_vertical));
        let text = self.ui_ref().and_then(|u| u.text_area.as_ref()).map_or_else(|| ed.text_string.clone(), |(i, _)| i.read(cx).value().to_string());
        fields.push(json!({ "label": "Text", "kind": "input", "value": text }));
        Some(json!({ "kind": "sketch-text", "title": "Text", "fields": fields, "count": format!("{}/250 characters", ed.text_string.chars().count()) }))
    }

    fn text_style_row(&self, font: &str, bold: bool, italic: bool, flips: Option<(bool, bool)>, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let cur = font.to_string();
        // Live (dom/dialog-sketch-text): a 218 x 26 select, then the buttons.
        // Live (dom/sketch-text-fonts): 32 fonts, Open Sans by default.
        use noshape_sketch::text::{SKETCH_DEFAULT_FONT, SKETCH_FONTS};
        let at = SKETCH_FONTS.iter().position(|f| f.name == cur).or_else(|| SKETCH_FONTS.iter().position(|f| f.name == SKETCH_DEFAULT_FONT)).unwrap_or(0);
        // B / I show only for fonts that have the style (live: hidden, not greyed).
        let (has_bold, has_italic) = SKETCH_FONTS.get(at).map_or((true, true), |f| (f.bold, f.italic));
        // Live (dom dialog-sketch-text): the select 1 px in, the buttons from 251 px on, each in a 3 px margin.
        let slot = |id: &'static str| div().mx(px(noshape_ui::padded_side(3., 1.))).debug_selector(move || id.into());
        let ink = noshape_ui::tool_ink(noshape_ui::role::accent_fill());
        let letter = px(noshape_ui::padded_side(25., noshape_ui::t().size.md.icon));
        let side = |own: f32| noshape_ui::md(own);
        let mut row = h_flex().joined().child(
            crate::ui_script::mark(div().map(|d| if noshape_ui::floating() { d.flex_1().min_w_0() } else { d.ml(noshape_ui::spaced(1.)).w(noshape_ui::text_width(218.)).flex_none() }).debug_selector(|| "sk-text-font".into()), || "dropdown:Font".into()).child(
                // Live (sketch-text-font-typed-ok): the text box keeps the keyboard through a pick.
                crate::os_ui::select_field_rows("sk-text-font", SKETCH_FONTS.iter().map(|f| f.name.to_string()).collect(), at, 26., move |i, window, cx| {
                    let Some(f) = SKETCH_FONTS.get(i) else { return };
                    view.update(cx, |this, cx| {
                        this.set_text_style(TextStyle::Font(f.name), cx);
                        if let Some(text) = this.ui_ref().and_then(|u| u.text_area.as_ref().map(|t| t.0.clone())) {
                            text.update(cx, |s, cx| s.focus(window, cx));
                        }
                    });
                })
                // Live: a flat select (white, a #d7d7d7 line under it, 26 px).
                .when(!noshape_ui::floating(), |d| d.h(noshape_ui::text_line(26.)).rounded_none().border_0().border_b_1().border_color(noshape_ui::role::border_subtle()).pl(noshape_ui::spaced(6.))),
            ),
        ).child(div().w(px(noshape_ui::padded_side(29., noshape_ui::t().form.gap - 1.))).flex_none());
        row = row
            // Live (dom dialog-sketch-text): a 25 px bold "B" and italic "I" in
            // #1651b0 (33 / 30 x 30 buttons), then the two flip icons (20 px, #1651b0 too).
            .when(has_bold, |r| r.child(slot("sk-text-bold").child(crate::ui_script::mark(Button::new("sk-text-bold").child(div().text_size(letter).font_weight(noshape_ui::bold()).text_color(ink).child("B")).ghost().w(side(33.)).h(noshape_ui::md(30.)).map(noshape_ui::tall_button).selected(bold).tooltip("Bold").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_text_style(TextStyle::Bold, cx))), || "button:Bold".into()))))
            .when(has_italic, |r| r.child(slot("sk-text-italic").child(crate::ui_script::mark(Button::new("sk-text-italic").child(div().text_size(letter).italic().text_color(ink).child("I")).ghost().w(side(30.)).h(noshape_ui::md(30.)).map(noshape_ui::tall_button).selected(italic).tooltip("Italic").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_text_style(TextStyle::Italic, cx))), || "button:Italic".into()))));
        if let Some((fh, fv)) = flips {
            row = row
                .child(slot("sk-text-fliph").child(crate::ui_script::mark(Button::new("sk-text-fliph").child(crate::ui::glyph("sketch-flip-horizontal", 20., ink)).ghost().w(side(30.)).h(noshape_ui::md(30.)).map(noshape_ui::tall_button).selected(fh).tooltip("Flip horizontal").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_text_style(TextStyle::FlipHorizontal, cx))), || "button:Flip horizontal".into())))
                .child(slot("sk-text-flipv").child(crate::ui_script::mark(Button::new("sk-text-flipv").child(crate::ui::glyph("sketch-flip-vertical", 20., ink)).ghost().w(side(30.)).h(noshape_ui::md(30.)).map(noshape_ui::tall_button).selected(fv).tooltip("Flip vertical").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_text_style(TextStyle::FlipVertical, cx))), || "button:Flip vertical".into())));
        }
        row.into_any_element()
    }

    /// The Sketch dialog's display options (rows under "Disable imprinting")
    /// and its diagnostics button (footer, left of `?`), drawn inside the
    /// dialog as in Onshape. Set as the dialog's [`crate::feature_dialog::FeatureDialog::extra`].
    pub(super) fn sketch_dialog_extra(view: WeakEntity<Self>) -> crate::feature_dialog::DialogExtra {
        Arc::new(move |_, cx| {
            let Some(view) = view.upgrade() else { return (Vec::new(), None) };
            let this = view.read(cx);
            // Live (sketch/00): the options and the diagnostics button show
            // before the sketch plane is picked too, with the saved options.
            let opts = match this.sketch.as_ref() {
                Some(ed) => crate::sketch_mode::SketchOptions { show_constraints: ed.show_constraints, show_expressions: ed.show_expressions, show_errors: ed.show_errors, ..Default::default() },
                None => this.sketch_pending_options.unwrap_or_else(crate::sketch_mode::sketch_options),
            };
            let (sc, se, serr) = (opts.show_constraints, opts.show_expressions, opts.show_errors);
            let (cm_open, pi_open) = this.ui_ref().map(|u| (u.cm.is_some(), u.pi.is_some())).unwrap_or_default();
            let dialog = cx.entity().downgrade();
            let check = |id: &'static str, label: &'static str, on: bool, f: fn(&mut crate::sketch_mode::SketchOptions)| {
                let (view, dialog) = (view.clone(), dialog.clone());
                // Live: the dialog's checkbox rows (box 4 px in from the edge).
                crate::ui::os_checkbox(id, label, on)
                    .when(!noshape_ui::switches(), |d| d.ml(noshape_ui::spaced(-2.)))
                    .map(|d| crate::ui_script::mark(d, move || format!("checkbox:{label}")))
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            match &mut this.sketch {
                                Some(ed) => {
                                    let mut o = crate::sketch_mode::SketchOptions { show_constraints: ed.show_constraints, show_expressions: ed.show_expressions, show_errors: ed.show_errors, ..Default::default() };
                                    f(&mut o);
                                    ed.set_show_constraints(o.show_constraints);
                                    ed.show_expressions = o.show_expressions;
                                    ed.show_errors = o.show_errors;
                                }
                                None => f(this.sketch_pending_options.get_or_insert_with(crate::sketch_mode::sketch_options)),
                            }
                            this.refresh_scene(false, cx);
                            cx.notify();
                        });
                        let _ = dialog.update(cx, |_, cx| cx.notify());
                    })
                    .into_any_element()
            };
            let rows = vec![
                check("sk-opt-constraints", "Show constraints", sc, |o| o.show_constraints = !o.show_constraints),
                check("sk-opt-expressions", "Show expressions", se, |o| o.show_expressions = !o.show_expressions),
                check("sk-opt-errors", "Show errors", serr, |o| o.show_errors = !o.show_errors),
            ];
            // 22 px outline button, 1 px `#aaa`, radius 3.5 (live).
            let diagnostics = Button::new("sk-diagnostics")
                .child(crate::assets::icon("sketch-diagnostics", 18., cx))
                // Live (dom/dialog-sketch-empty): 3 px under the footer's top.
                .when(!noshape_ui::floating(), |b| b.relative().top(-noshape_ui::hairline()))
                .map(|b| if noshape_ui::floating() { b.ghost() } else { b.outline().rounded(noshape_ui::corner(3.5)).border_color(noshape_ui::role::border_control()) })
                .map(|b| noshape_ui::foot_icon(b, 22.))
                .p_0()
                .selected(cm_open || pi_open)
                .tooltip("Show sketch diagnostics tools")
                // (The parity suite clicks it by its tooltip.)
                .map(|b| crate::ui_script::mark(b, || "button:Show sketch diagnostics tools".into()))
                // An Onshape dropdown (os_ui), not the kit's.
                .os_dropdown_menu("sk-diagnostics-menu", false, move |m, _, _| {
                    let (v1, v2) = (view.clone(), view.clone());
                    m.item(crate::os_menu::OsMenuItem::new(if pi_open { "Turn profile inspector off" } else { "Profile inspector…" }).on_click(move |_, _, cx| v1.update(cx, |this, cx| this.toggle_profile_inspector(cx))))
                        .item(crate::os_menu::OsMenuItem::new(if cm_open { "Turn constraint manager off" } else { "Constraint manager…" }).on_click(move |_, _, cx| v2.update(cx, |this, cx| this.toggle_constraint_manager(cx))))
                })
                .into_any_element();
            (rows, Some(diagnostics))
        })
    }

    // ------------------------------------------------------------ sketch diagnostics

    pub(super) fn toggle_constraint_manager(&mut self, cx: &mut Context<Self>) {
        if let Some(ui) = self.ui_mut() {
            ui.cm = if ui.cm.is_some() { None } else { Some(ConstraintManager { auto_select: true, ..Default::default() }) };
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub(super) fn toggle_profile_inspector(&mut self, cx: &mut Context<Self>) {
        let open = self.ui_ref().is_some_and(|u| u.pi.is_some());
        if let Some(ui) = self.ui_mut() {
            ui.pi = if open { None } else { Some(0) };
        }
        if open && let Some(ed) = &mut self.sketch {
            ed.issue_highlight = None;
            ed.issue_markers.clear();
        }
        self.update_profile_issues(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Recompute the profile inspector's issues (live: resolved issues disappear).
    pub(super) fn update_profile_issues(&mut self, cx: &mut Context<Self>) {
        let Some(focus) = self.ui_ref().and_then(|u| u.pi) else { return };
        let issues = self.sketch_data(cx).map(|d| d.sketch.profile_issues()).unwrap_or_default();
        let focus = focus.min(issues.len().saturating_sub(1));
        if let Some(ui) = self.ui_mut() {
            ui.pi = Some(focus);
        }
        if let Some(ed) = &mut self.sketch {
            ed.issue_markers = issues.iter().map(|i| i.position).collect();
            ed.issue_highlight = issues.get(focus).map(|i| (i.position, i.entities.clone()));
        }
        self.refresh_scene(false, cx);
    }

    /// Constraints listed by the constraint manager with the current filters.
    fn cm_rows(&self, data: &SketchData) -> Vec<(noshape_sketch::ConstraintId, &'static str, Vec<noshape_sketch::EntityId>)> {
        let (Some(ed), Some(cm)) = (self.sketch.as_ref(), self.ui_ref().and_then(|u| u.cm.as_ref())) else { return Vec::new() };
        let sk = &data.sketch;
        let rows: Vec<(noshape_sketch::ConstraintId, &'static str, Vec<noshape_sketch::EntityId>)> = sk
            .constraints()
            .filter(|c| !matches!(c.kind, noshape_sketch::ConstraintKind::LengthRatio { .. }) && !cm.removed.contains(&c.id.0))
            .filter(|c| cm.types.is_empty() || cm.types.contains(cm_type(c)))
            .filter(|c| {
                let external = c.kind.entities().iter().any(|e| sk.entity(*e).is_some_and(|x| x.external));
                // External geometry used from an in-context snapshot.
                let in_context = c.kind.entities().iter().any(|e| data.external_refs.get(&e.0).is_some_and(|r| noshape_model::in_context::reference_uses_context(r, None)));
                let mode = if in_context { "In context" } else if external { "External" } else { "Internal" };
                cm.modes.is_empty() || cm.modes.contains(mode)
            })
            .filter(|c| {
                let st = if ed.conflicting.contains(&c.id) {
                    "Errors"
                } else if c.is_dimension() && !c.driving {
                    "Driven"
                } else {
                    "Solved"
                };
                cm.status.is_empty() || cm.status.contains(st)
            })
            // The list follows the selection (live 1716: with automatic
            // selection it is empty until something is selected; without
            // it, nothing selected lists every constraint).
            .filter(|c| {
                let picked = c.kind.entities().iter().any(|e| ed.selection.contains(e)) || ed.selected_constraints.contains(&c.id);
                picked || (!cm.auto_select && ed.selection.is_empty())
            })
            .map(|c| (c.id, c.kind.name(), c.kind.entities().to_vec()))
            .collect();
        // A circular pattern is one row (live: one CIRCULAR_PATTERN, a polygon's too), over its links' entities.
        let mut grouped: Vec<(noshape_sketch::ConstraintId, &'static str, Vec<noshape_sketch::EntityId>)> = Vec::new();
        for row in rows {
            let group = sk.constraint_group(row.0);
            match grouped.iter_mut().find(|g| g.0 != row.0 && group.contains(&g.0)) {
                Some(g) => {
                    for e in row.2 {
                        if !g.2.contains(&e) {
                            g.2.push(e);
                        }
                    }
                }
                None => grouped.push(row),
            }
        }
        let mut rows = grouped;
        if cm.by_entity {
            rows.sort_by_key(|r| (r.2.first().map(|e| e.0).unwrap_or(0), r.1));
        } else {
            rows.sort_by_key(|r| (r.1, r.0.0));
        }
        rows
    }

    fn cm_update(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut ConstraintManager)) {
        if let Some(cm) = self.ui_mut().and_then(|u| u.cm.as_mut()) {
            f(cm);
        }
        // Automatically select constraints: the listed constraints are selected.
        let auto = self.ui_ref().and_then(|u| u.cm.as_ref()).is_some_and(|c| c.auto_select);
        if auto && let Some(data) = self.sketch_data(cx) {
            let ids: Vec<noshape_sketch::ConstraintId> = self.cm_rows(&data).iter().map(|r| r.0).collect();
            if let Some(ed) = &mut self.sketch {
                ed.selected_constraints = ids;
            }
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Live (sk-tool-profile-inspector-and-constraint-manager, 1715): a 220 px
    /// dialog right of the Sketch dialog: Filters ▾ with the "Automatically
    /// select constraints" slider, Type (22 icon toggles), Mode and Status,
    /// Sort by constraint | Sort by entity, the "Entities and constraints"
    /// list ("Flow 1" over its entities) and a red Delete all.
    fn render_constraint_manager(&self, data: &SketchData, cx: &mut Context<Self>) -> Option<AnyElement> {
        let cm = self.ui_ref()?.cm.as_ref()?;
        let ed = self.sketch.as_ref()?;
        let blue = noshape_ui::role::accent_fill();
        let toggle = |id: String, tip: &'static str, icon: &'static str, on: bool, cx: &mut Context<Self>, f: Box<dyn Fn(&mut ConstraintManager)>| {
            div()
                .id(SharedString::from(id))
                // Live: six to a row, 37 px apart.
                .w(noshape_ui::grid_cell(34.))
                .h(noshape_ui::grid_cell(37.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .cursor_pointer()
                .map(noshape_ui::apart_both)
                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band())))
                .when(on, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_picked())))
                .child(crate::assets::icon(icon, 20., cx))
                .tooltip(crate::ui::tooltip(tip))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.cm_update(cx, |c| f(c))))
        };
        let heading = |t: &'static str| div().pt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::semibold()).child(t);
        let mut body = v_flex().px(noshape_ui::inset(5.)).joined().gap(noshape_ui::between(2.));
        let collapsed = cm.collapsed;
        body = body.child(
            h_flex()
                .id("cm-filters")
                .h(noshape_ui::md(30.))
                .justify_between()
                .map(|d| noshape_ui::fold_title(d, px(0.)))
                .cursor_pointer()
                .when(!noshape_ui::floating(), |d| noshape_ui::line_inside(d, noshape_ui::role::border_subtle()))
                .child(div().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::semibold()).child("Filters"))
                .child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary()))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cm_update(cx, |c| c.collapsed = !c.collapsed))),
        );
        // The slider: a blue pill with its knob right when on.
        let auto = cm.auto_select;
        body = body.child(
            h_flex()
                .id("cm-auto")
                .when(noshape_ui::floating(), |d| d.h(noshape_ui::md(30.)))
                .py(noshape_ui::spaced(4.))
                .gap(noshape_ui::between(8.))
                // As in every dialog: the label at the left, its switch at the row's end.
                .when(noshape_ui::switches(), |d| d.flex_row_reverse().justify_between())
                .cursor_pointer()
                .tooltip(crate::ui::tooltip("Automatically select constraints"))
                .child(noshape_ui::page_switch(
                    div()
                        .w(noshape_ui::text_width(34.))
                        .h(noshape_ui::text_line(18.))
                        .flex_none()
                        .rounded(noshape_ui::round())
                        .bg(if auto { blue } else { noshape_ui::role::border_swatch() })
                        .flex()
                        .items_center()
                        .when(auto, |d| d.justify_end())
                        .px(noshape_ui::spaced(2.))
                        .child(div().size(noshape_ui::length::glyph_md()).rounded(noshape_ui::round()).bg(noshape_ui::role::surface_panel())),
                    auto,
                ))
                .child(div().text_size(noshape_ui::text_step(13.33)).child("Automatically select constraints"))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cm_update(cx, |c| c.auto_select = !c.auto_select))),
        );
        if !collapsed {
            let mut types = noshape_ui::grid_rows(h_flex()).flex_wrap();
            for (t, icon) in CM_TYPES {
                types = types.child(toggle(format!("cm-t-{t}"), t, icon, cm.types.contains(t), cx, Box::new(move |c| {
                    if !c.types.remove(t) {
                        c.types.insert(t);
                    }
                })));
            }
            let mut modes = noshape_ui::grid_rows(h_flex());
            for (m, icon) in CM_MODES {
                modes = modes.child(toggle(format!("cm-m-{m}"), m, icon, cm.modes.contains(m), cx, Box::new(move |c| {
                    if !c.modes.remove(m) {
                        c.modes.insert(m);
                    }
                })));
            }
            let mut status = noshape_ui::grid_rows(h_flex());
            for (st, icon) in CM_STATUS {
                status = status.child(toggle(format!("cm-s-{st}"), st, icon, cm.status.contains(st), cx, Box::new(move |c| {
                    if !c.status.remove(st) {
                        c.status.insert(st);
                    }
                })));
            }
            body = body.child(heading("Type")).child(types).child(heading("Mode")).child(modes).child(heading("Status")).child(status);
        }
        // Sort by constraint | Sort by entity: tabs, the active one blue
        // with a 2 px blue underline.
        let by_entity = cm.by_entity;
        let tab = |id: &'static str, label: &'static str, on: bool, entity: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .flex_1()
                .h(noshape_ui::md(28.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(noshape_ui::text_step(13.33))
                .when(on, |d| d.text_color(blue).font_weight(noshape_ui::medium()).border_b_2().border_color(blue))
                .when(!on, |d| d.border_b_1().border_color(noshape_ui::role::border_subtle()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.cm_update(cx, |c| c.by_entity = entity)))
        };
        body = body.child(h_flex().mt(noshape_ui::spaced(4.)).map(|d| noshape_ui::tabs_at(d, 0.)).child(tab("cm-sort-c", "Sort by constraint", !by_entity, false, cx)).child(tab("cm-sort-e", "Sort by entity", by_entity, true, cx)));
        // "Flow 1": the constraint's type and its number among that type's.
        let mut seen: std::collections::HashMap<&'static str, usize> = std::collections::HashMap::new();
        let numbers: std::collections::HashMap<noshape_sketch::ConstraintId, usize> = data
            .sketch
            .constraints()
            .map(|c| {
                let n = seen.entry(c.kind.name()).or_insert(0);
                *n += 1;
                (c.id, *n)
            })
            .collect();
        let rows = self.cm_rows(data);
        let mut list: Vec<AnyElement> = Vec::new();
        let constraint_row = |cid: noshape_sketch::ConstraintId, name: &str, indent: bool, cx: &mut Context<Self>| -> AnyElement {
            let conflict = ed.conflicting.contains(&cid);
            let selected = ed.selected_constraints.contains(&cid);
            let label = format!("{name} {}", numbers.get(&cid).copied().unwrap_or(0));
            crate::os_ui::row_states(crate::os_ui::result_row(SharedString::from(format!("cm-row-{}-{}", cid.0, indent)), label), selected)
                .when(indent, |d| d.pl(noshape_ui::spaced(18.)))
                .when(conflict, |d| d.text_color(noshape_ui::role::danger_fill()))
                .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                    if let Some(ed) = &mut this.sketch {
                        let new = if *h { Some(cid) } else if ed.hover_constraint == Some(cid) { None } else { ed.hover_constraint };
                        if new != ed.hover_constraint {
                            ed.hover_constraint = new;
                            this.refresh_scene(false, cx);
                            cx.notify();
                        }
                    }
                }))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(ed) = &mut this.sketch {
                        if let Some(i) = ed.selected_constraints.iter().position(|c| *c == cid) {
                            ed.selected_constraints.remove(i);
                        } else {
                            ed.selected_constraints.push(cid);
                        }
                    }
                    this.refresh_scene(false, cx);
                    cx.notify();
                }))
                .into_any_element()
        };
        let entity_row = |id: String, name: String, indent: bool| -> AnyElement {
            crate::os_ui::result_row(SharedString::from(id), name).when(indent, |d| d.pl(noshape_ui::spaced(18.))).text_color(noshape_ui::role::text_secondary()).into_any_element()
        };
        if by_entity {
            let mut order: Vec<noshape_sketch::EntityId> = Vec::new();
            for (_, _, ents) in &rows {
                for e in ents {
                    if !order.contains(e) {
                        order.push(*e);
                    }
                }
            }
            for e in order {
                list.push(entity_row(format!("cm-ent-{}", e.0), entity_name(&data.sketch, e), false));
                for (cid, name, _) in rows.iter().filter(|r| r.2.contains(&e)) {
                    list.push(constraint_row(*cid, name, true, cx));
                }
            }
        } else {
            for (cid, name, ents) in &rows {
                list.push(constraint_row(*cid, name, false, cx));
                for e in ents {
                    list.push(entity_row(format!("cm-ent-{}-{}", cid.0, e.0), entity_name(&data.sketch, *e), true));
                }
            }
        }
        body = body.child(div().mt(noshape_ui::spaced(6.)).child(crate::os_ui::result_box("cm-list", "Entities and constraints", true, list)));
        // With automatic selection the listed constraints are the selected ones.
        let listed: Vec<noshape_sketch::ConstraintId> = rows.iter().map(|r| r.0).filter(|c| cm.auto_select || ed.selected_constraints.contains(c)).collect();
        let none = listed.is_empty();
        body = body.child(
            h_flex().justify_center().py(noshape_ui::spaced(6.)).child(
                crate::os_ui::danger_button("cm-delete-all", "Delete all", cx)
                    .disabled(none)
                    .tooltip("Delete all selected constraints")
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let ids = listed.clone();
                        let changed = this.with_sketch(cx, |ed, data| ids.iter().map(|c| ed.delete_constraint(data, *c)).filter(|d| *d).count() > 0);
                        if changed == Some(true) {
                            this.regen_sync(window, cx);
                        }
                    })),
            ),
        );
        // Live: right of the Sketch dialog, level with its top.
        Some(diag_dialog("cm-dialog", "Constraint manager", cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_constraint_manager(cx))).top(noshape_ui::form_top()).left(noshape_ui::beside_form(221.)).child(body).child(diag_help("Constraint manager")).into_any_element())
    }

    /// Live (1715): a 220 px dialog under the Sketch dialog's diagnostics
    /// button: a "Loose ends" list ("No loose ends found"), Previous / Next.
    fn render_profile_inspector(&self, data: &SketchData, cx: &mut Context<Self>) -> Option<AnyElement> {
        let focus = self.ui_ref()?.pi?;
        let issues = data.sketch.profile_issues();
        let mut rows: Vec<AnyElement> = Vec::new();
        if issues.is_empty() {
            rows.push(crate::os_ui::result_row("pi-none", "No loose ends found").text_color(noshape_ui::role::text_secondary()).into_any_element());
        }
        for (i, issue) in issues.iter().enumerate() {
            let names = issue.entities.iter().map(|e| entity_name(&data.sketch, *e)).collect::<Vec<_>>().join(", ");
            rows.push(
                crate::os_ui::row_states(crate::os_ui::result_row(SharedString::from(format!("pi-{i}")), format!("{}: {names}", issue.message)), i == focus)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(ui) = this.ui_mut() {
                            ui.pi = Some(i);
                        }
                        this.update_profile_issues(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        let n = issues.len();
        let step = move |d: isize| {
            move |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                if let Some(ui) = this.ui_mut()
                    && let Some(f) = ui.pi
                    && n > 0
                {
                    ui.pi = Some((f as isize + d).rem_euclid(n as isize) as usize);
                }
                this.update_profile_issues(cx);
                cx.notify();
            }
        };
        let button = |id: &'static str, label: &'static str| crate::os_ui::primary_button(id, label).disabled(n == 0).when(n == 0 && !noshape_ui::floating(), |b| b.opacity(noshape_ui::faded(0.45))).h(noshape_ui::md(28.)).px(noshape_ui::spaced(8.));
        let body = v_flex()
            .py(noshape_ui::spaced(5.))
            .px(noshape_ui::inset(5.))
            .gap(noshape_ui::between(6.))
            .child(crate::os_ui::result_box("pi-list", "Loose ends", false, rows))
            .child(h_flex().justify_end().gap(noshape_ui::between(4.)).child(button("pi-prev", "Previous").on_click(cx.listener(step(-1)))).child(button("pi-next", "Next").on_click(cx.listener(step(1)))));
        Some(diag_dialog("pi-dialog", "Profile inspector", cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_profile_inspector(cx))).top(noshape_ui::spaced(217.)).left(noshape_ui::beside_form(172.)).child(body).child(diag_help("Profile inspector")).into_any_element())
    }

    // ------------------------------------------------------------ offset distance box

    /// Close the offset distance box once no offset is pending. It doesn't
    /// open with the preview (live sketch/303; Onshape's offset manipulator
    /// has no edit view): Enter commits, clicking the distance label opens it.
    /// Commits a sketch Offset waiting on its side (Enter in the graphics, or a click on Measure: live offset-tab-focus-1130).
    pub(super) fn commit_sketch_offset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(out) = self.with_sketch(cx, |ed, data| ed.commit_offset(data)) {
            self.apply_outcome(out, window, cx);
        }
        self.sync_offset_input(window, cx);
    }

    pub(super) fn sync_offset_input(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        let pending = self.sketch.as_ref().is_some_and(|s| s.offset_pending.is_some());
        if !pending && let Some(ui) = self.ui_mut() {
            ui.offset_input = None;
        }
    }

    /// Open the offset distance box (a click on the preview's distance label).
    fn open_offset_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pending = self.sketch.as_ref().is_some_and(|s| s.offset_pending.is_some());
        if !pending || self.ui_ref().is_some_and(|u| u.offset_input.is_some()) {
            return;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let d = self.sketch.as_ref().map(|s| s.offset_distance).unwrap_or(0.0);
        let st = cx.new(|cx| InputState::new(window, cx).default_value(noshape_units::format_quantity(Quantity::new(d, Dim::LENGTH), &units)));
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            let units = this.doc.read(cx).session.doc.settings.units;
            let vars = this.sketch_variables(cx);
            let parsed = noshape_units::evaluate_as(st.read(cx).value().trim(), Dim::LENGTH, &units, &vars).ok().map(|q| q.value).filter(|v| v.is_finite() && *v != 0.0);
            match ev {
                InputEvent::Change => {
                    if let Some(ui) = this.ui_mut() {
                        ui.offset_invalid = parsed.is_none();
                    }
                    cx.notify();
                    // A negative value flips the direction.
                    if let (Some(v), Some(ed)) = (parsed, &mut this.sketch) {
                        ed.offset_distance = v.abs();
                        ed.offset_flip = v < 0.0;
                        this.refresh_scene(false, cx);
                    }
                }
                InputEvent::PressEnter { .. } => {
                    // Live: Enter on text that doesn't evaluate keeps the box open, red.
                    if parsed.is_none() {
                        return;
                    }
                    if let (Some(v), Some(ed)) = (parsed, &mut this.sketch) {
                        ed.offset_distance = v.abs();
                        ed.offset_flip = v < 0.0;
                    }
                    if let Some(out) = this.with_sketch(cx, |ed, data| ed.commit_offset(data)) {
                        this.apply_outcome(out, window, cx);
                    }
                    this.sync_offset_input(window, cx);
                    window.focus(&this.focus, cx);
                    this.sync_dim_edit(window, cx);
                }
                _ => {}
            }
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        if let Some(ui) = self.ui_mut() {
            ui.offset_input = Some((st, sub));
            ui.offset_invalid = false;
        }
        cx.notify();
    }

    /// User sketch shortcuts run before the default key bindings: a
    /// keystroke interceptor for the sketch session (only when the user
    /// defined some).
    pub(super) fn accept_sketch_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(out) = self.with_sketch(cx, |ed, data| ed.accept_text(data)) {
            self.apply_outcome(out, window, cx);
        }
        // An empty text keeps the dialog open, its box no longer focused (live text23-empty s19).
        window.focus(&self.focus, cx);
    }

    fn render_text_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.sketch.as_ref()?.text_dialog_open() {
            if let Some(ui) = self.ui_mut() { ui.text_dialog_focused = false; }
            return None;
        }
        let input = self.text_area(window, cx)?;
        if self.ui_ref().is_some_and(|u| !u.text_dialog_focused) {
            let text = self.sketch.as_ref().map(|e| e.text_string.clone()).unwrap_or_default();
            input.update(cx, |s, cx| {
                s.set_value(text, window, cx);
                s.focus(window, cx);
                s.select_all(window, cx);
            });
            if let Some(ui) = self.ui_mut() { ui.text_dialog_focused = true; }
        }
        let ed = self.sketch.as_ref()?;
        // Live sketch/132: the preview and the edit box draw in the picked font.
        let family = crate::sketch_fonts::ui_family(&ed.text_font, cx);
        let (bold, italic) = (ed.text_bold, ed.text_italic);
        let count = ed.text_string.chars().count();
        let style = self.text_style_row(&ed.text_font, ed.text_bold, ed.text_italic, Some((ed.text_flip_horizontal, ed.text_flip_vertical)), cx);
        let preview = ed.text_string.clone();
        let is_expr = ed.text_expression;
        let error = ed.message.clone();
        let view = cx.entity();
        // Live (dom/dialog-sketch-text, sketch/132): the standard feature
        // dialog in the sketch dialog's place: a 29 px header "Text" with the
        // green ✓ and ✕, the font / B / I / flips row, a grey preview box, the
        // edit box (1 px #1651b0, 18.67 px), "n/250 characters" and the ?.
        // Convert to expression / text is on the edit box's context menu.
        Some(
            v_flex()
                .id("sk-text-dialog")
                .debug_selector(|| "sk-text-dialog".into())
                .key_context("SketchEntry")
                // Live sketch-tools-1123 text.md: one Esc closes the dialog, the tool off, nothing kept.
                .on_action(cx.listener(|this, _: &SketchEntryCancel, window, cx| {
                    this.sketch_cancel(cx);
                    window.focus(&this.focus, cx);
                }))
                .map(|d| noshape_ui::form_placed(d, 0., 3.))
                .map(|d| noshape_ui::padded(d, 404., 3.))
                .occlude()
                .bg(noshape_ui::form_fill())
                .map(noshape_ui::form_edge)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::padded_header(noshape_ui::form_header(), 3.)
                        .child(noshape_ui::form_title(div()).child("Text"))
                        .child(
                            div()
                                .id("sk-text-confirm")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor(CursorStyle::Arrow)
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.accept_sketch_text(window, cx))),
                        )
                        .child(
                            div()
                                .id("sk-text-cancel")
                                .map(|d| noshape_ui::cancel_box(d, false))
                                .cursor(CursorStyle::Arrow)
                                .child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.sketch_cancel(cx);
                                    window.focus(&this.focus, cx);
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .p(noshape_ui::spaced(3.))
                        .child(div().h(px(noshape_ui::setting_row(42.))).pt(noshape_ui::nudge(6.)).child(style))
                        .child(
                            div()
                                .debug_selector(|| "sk-text-preview".into())
                                .h(noshape_ui::xl(47.))
                                .p(noshape_ui::spaced(2.))
                                // In line with the text of the edit box.
                                .when(noshape_ui::floating(), |d| d.pl(noshape_ui::spaced(16.)).flex().items_center())
                                .bg(noshape_ui::role::surface_well())
                                .border_1()
                                .border_color(noshape_ui::role::border_sample())
                                .map(noshape_ui::input_box)
                                .text_size(noshape_ui::text_step(18.))
                                .text_color(noshape_ui::role::text_sample())
                                .when_some(family.clone(), |d, f| d.font_family(f))
                                .when(bold, |d| d.font_weight(noshape_ui::bold()))
                                .when(italic, |d| d.italic())
                                .overflow_hidden()
                                .child(preview),
                        )
                        .child(div().h(px(noshape_ui::row_gap(7.))))
                        .child(
                            div()
                                .id("sk-text-edit")
                                .debug_selector(|| "sk-text-edit".into())
                                .map(|d| crate::ui_script::mark(d, || "field:Text".into()))
                                .h(noshape_ui::text_line(93.))
                                .border_1()
                                .border_color(noshape_ui::role::accent_fill())
                                .bg(noshape_ui::role::surface_panel())
                                .when_some(family, |d, f| d.font_family(f))
                                .when(bold, |d| d.font_weight(noshape_ui::bold()))
                                .when(italic, |d| d.italic())
                                .flex()
                                .flex_col()
                                .map(noshape_ui::input_box)
                                .child(Textarea::new(&input).appearance(false).text_size(noshape_ui::text_step(18.67)).px(noshape_ui::spaced(2.)))
                                // Live (sketch-text-font-typed-ok, a textarea): a click under the text puts the caret at its end.
                                .child(div().flex_1().cursor_text().on_mouse_down(MouseButton::Left, {
                                    let input = input.clone();
                                    move |_, window, cx| {
                                        input.update(cx, |s, cx| {
                                            let end = s.value().len();
                                            s.focus(window, cx);
                                            s.set_selected_range(end..end, cx);
                                        })
                                    }
                                }))
                                .os_context_menu(move |menu, _, _| {
                                    let v = view.clone();
                                    menu.item(crate::os_menu::OsMenuItem::new(if is_expr { "Convert to text" } else { "Convert to expression" }).on_click(move |_, _, cx| {
                                        v.update(cx, |this, cx| {
                                            if let Some(ed) = &mut this.sketch {
                                                ed.text_expression = !ed.text_expression;
                                            }
                                            cx.notify();
                                        })
                                    }))
                                }),
                        )
                        .child(
                            h_flex()
                                .debug_selector(|| "sk-text-count".into())
                                .mt(noshape_ui::spaced(2.))
                                .h(noshape_ui::text_line(23.))
                                .pl(noshape_ui::inset(4.))
                                .pr(noshape_ui::inset(4.))
                                .text_size(noshape_ui::text_step(12.))
                                .child(div().ml(noshape_ui::text_inset()).flex_1().text_color(if count > 250 { noshape_ui::role::text_invalid() } else { noshape_ui::role::text_primary() }).child(format!("{count}/250 characters")))
                                .child(crate::ui::help_mark("Text", noshape_ui::role::icon_help())),
                        )
                        .when_some(error, |this, error| this.child(div().mx(noshape_ui::text_inset()).px(noshape_ui::inset(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_invalid()).child(error))),
                )
                .into_any_element(),
        )
    }

    // ------------------------------------------------------------ insert DXF / image

    /// Live (sk-tool-insert-dxf-dwg, sk-tool-insert-image, 1715): Insert DXF
    /// or DWG and Insert image open the select-item dialog in the Sketch
    /// dialog's place: Current document | Other documents, the matching file
    /// tabs, Import…. A picked image is inserted at once (then its rectangle
    /// is drawn); a DXF / DWG is picked, then ✓ inserts it with the Units and
    /// Use file origin position below the list.
    pub(super) fn insert_dialog_open(&self) -> bool {
        self.sketch.as_ref().is_some_and(|e| matches!(e.tool, Tool::InsertDxf | Tool::InsertImage) && e.pending_image.is_none())
    }

    fn render_insert_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let image = self.sketch.as_ref()?.tool == Tool::InsertImage;
        if !self.insert_dialog_open() {
            if let Some(ui) = self.ui_mut() {
                ui.insert_panel = None;
                ui.insert_pick = None;
            }
            return None;
        }
        if self.ui_ref().is_some_and(|u| u.insert_panel.is_none()) {
            let editing = self.sketch.as_ref().is_some_and(|e| e.editing_image.is_some());
            let doc = self.doc.read(cx);
            let setup = crate::select_item::PanelSetup {
                mode: crate::select_item::PanelMode::Reference(if image { noshape_model::params::ReferenceKind::Image } else { noshape_model::params::ReferenceKind::Drawing2d }),
                sources: crate::fs_reference::sources(&doc.session.doc, "", |_| Vec::new()),
                doc_name: doc.name(),
                doc_path: Some(doc.session.path.clone()),
                except: String::new(),
                gpu: None,
                value: String::new(),
                // Live 1726: Insert image's Libraries (Onshape images ›
                // Environment maps).
                libraries: image,
                frame_profiles: false,
                bare: false,
            };
            let panel = cx.new(|cx| {
                let mut p = crate::select_item::SelectItemPanel::new(setup, window, cx);
                // Edit image opens on Current document with no row picked, not even the image's own file (live
                // spline-image-1125 (9), sketch-image-edit s17).
                if editing {
                    p.show_current_document();
                }
                if image {
                    p.title = Some("Insert an image");
                } else {
                    p.ok = Some(false);
                }
                p
            });
            let sub = cx.subscribe_in(&panel, window, move |this: &mut Self, panel, ev: &crate::select_item::SelectItemEvent, window, cx| {
                use crate::select_item::SelectItemEvent as E;
                match ev {
                    E::Picked(v) if image => this.insert_file_tab(v, window, cx),
                    E::Picked(v) => {
                        let v = v.clone();
                        panel.update(cx, |p, cx| {
                            p.ok = Some(!v.is_empty());
                            cx.notify();
                        });
                        if let Some(ui) = this.ui_mut() {
                            ui.insert_pick = Some(v).filter(|v| !v.is_empty());
                        }
                    }
                    E::Confirm => {
                        if let Some(v) = this.ui_ref().and_then(|u| u.insert_pick.clone()) {
                            this.insert_file_tab(&v, window, cx);
                        }
                    }
                    E::LibraryImage(name) => this.insert_library_image(name, window, cx),
                    E::PickedAll(_) => {}
                    E::Close => this.set_tool(Tool::Select, cx),
                    E::ImportFile => this.import_insert_file(image, window, cx),
                    E::CreateVersion(None) => crate::part_studio_hooks::create_version(this.doc.clone(), window, cx),
                    E::CreateVersion(Some(path)) => {
                        this.open_linked_document(path.clone(), cx);
                    }
                }
                cx.notify();
            });
            if let Some(ui) = self.ui_mut() {
                ui.insert_panel = Some((panel, sub));
            }
        }
        let panel = self.ui_ref()?.insert_panel.as_ref()?.0.clone();
        // Where the picker can't have its whole height, the units stand beside it: under it they would leave its list no room.
        let beside = !image && noshape_ui::picker_short(noshape_ui::form_height(crate::select_item::HEIGHT), window);
        let mut col = if beside { h_flex().items_start().gap(noshape_ui::card_gap(0.)) } else { v_flex().gap(px(noshape_ui::row_gap(0.))) }.child(panel);
        if !image {
            let ed = self.sketch.as_ref()?;
            // Live: Centimeter · Foot · Inch · Meter · Millimeter (the default) · Yard.
            const UNITS: [(&str, f64); 6] = [("Centimeter", 0.01), ("Foot", 0.3048), ("Inch", 0.0254), ("Meter", 1.0), ("Millimeter", 0.001), ("Yard", 0.9144)];
            let scale = ed.dxf_unit_scale.unwrap_or(0.001);
            let current = UNITS.iter().position(|u| u.1 == scale).unwrap_or(4);
            let view = cx.entity();
            let units = crate::os_ui::select_field("sk-dxf-units", UNITS.iter().map(|u| u.0.to_string()).collect(), current, move |i, _, cx| {
                view.update(cx, |this, cx| {
                    if let Some(ed) = &mut this.sketch {
                        ed.dxf_unit_scale = Some(UNITS[i].1);
                    }
                    cx.notify();
                })
            });
            let origin = crate::os_ui::checkbox("sk-dxf-origin", "Use file origin position", ed.dxf_use_origin).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(ed) = &mut this.sketch {
                    ed.dxf_use_origin = !ed.dxf_use_origin;
                }
                cx.notify();
            }));
            col = col.child(
                v_flex()
                    .debug_selector(|| "sk-dxf-settings".into())
                    .occlude()
                    .flex_none()
                    .bg(noshape_ui::form_fill())
                    .map(|d| noshape_ui::padded(d, 300., 6.))
                    .px(px(noshape_ui::side_room(6.)))
                    .pt(noshape_ui::spaced(4.))
                    .gap(noshape_ui::between(4.))
                    .map(noshape_ui::form_edge)
                    .child(if noshape_ui::floating() { crate::os_ui::param_row_plain("Units", units) } else { crate::os_ui::param_row("Units", units) })
                    .child(origin)
                    .child(diag_help("Insert DXF or DWG")),
            );
        }
        if noshape_ui::floating() {
            // The list gives the settings under it their room.
            return Some(noshape_ui::form_ended(col.min_h_0(), 0., 0.).into_any_element());
        }
        Some(col.absolute().top(noshape_ui::form_top()).left(px(noshape_ui::form_left(0.))).into_any_element())
    }

    /// The file tab `key` names (this document's tab id, or an `ext:` key of
    /// another document at a version).
    fn insert_source(&self, key: &str, cx: &App) -> Option<noshape_model::file_tab::FileTab> {
        let file = |doc: &noshape_model::Document, tab: &str| {
            doc.tabs.iter().find(|t| t.id.to_string() == tab).and_then(|t| match &t.content {
                noshape_model::document::TabContent::File(f) => Some(f.clone()),
                _ => None,
            })
        };
        match crate::derived::ExternalRef::parse(key) {
            Some(r) => file(&*crate::derived::external_snapshot(&r.path, r.microversion).ok()?, &r.tab),
            None => file(&self.doc.read(cx).session.doc, key),
        }
    }

    fn insert_file_tab(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.insert_source(key, cx) else { return };
        let Some(bytes) = f.bytes() else { return };
        if self.sketch.as_ref().is_some_and(|e| e.tool == Tool::InsertImage) {
            self.load_image_bytes(f.file_name.clone(), bytes, window, cx);
        } else {
            self.insert_dxf_bytes(&bytes, window, cx);
        }
    }

    /// Libraries › Environment maps › [Done]: the image goes to "Draw image
    /// rectangle." as a file's would; no tab is added (live 1726).
    fn insert_library_image(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(img) = crate::part_studio::environment_maps::generate(name) else { return };
        let Some(buf) = image::RgbaImage::from_raw(img.width, img.height, img.rgba) else { return };
        let mut png = Vec::new();
        if buf.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).is_ok() {
            self.load_image_bytes(format!("{name}.png"), png, window, cx);
        }
    }

    /// Import…: a file from this computer becomes a tab of the document
    /// (live: an upload) and is inserted.
    fn import_insert_file(&mut self, image: bool, window: &mut Window, cx: &mut Context<Self>) {
        let exts: &'static [&'static str] = if image { &["png", "jpg", "jpeg", "gif", "bmp", "PNG", "JPG", "JPEG"] } else { &["dxf", "DXF", "dwg", "DWG"] };
        let view = cx.entity();
        let win = window.window_handle();
        crate::file_dialogs::request_open_path("Import", "Files", exts, window, cx, move |path, cx| {
            // The fallback chooser confirms inside a window update. Defer so
            // the same window is available when regeneration needs it.
            cx.defer(move |cx| {
                let _ = win.update(cx, |_, window, cx| {
                    view.update(cx, |this, cx| {
                        let Some((name, bytes)) = this.read_import(&path, cx) else { return };
                        let tab = noshape_model::file_tab::FileTab::new(&name, &bytes, noshape_model::file_tab::now());
                        this.doc.update(cx, |d, cx| d.edit_document(&format!("Import {name}"), cx, |d| {
                            noshape_ops::import::add_file_tab(d, tab, None, None);
                        }));
                        if image {
                            this.load_image_bytes(name, bytes, window, cx);
                        } else {
                            this.insert_dxf_bytes(&bytes, window, cx);
                        }
                    })
                });
            });
        });
    }

    /// Insert DXF or DWG's ✓: the drawing's curves come in at once, nothing
    /// selected and no message (live), with a bubble for what it dropped or
    /// could not read.
    fn insert_dxf_bytes(&mut self, bytes: &[u8], window: &mut Window, cx: &mut Context<Self>) {
        let Ok(drawing) = noshape_sketch::dwg::parse_cad(bytes) else {
            self.message = Some((FeatureStatus::Warning, crate::sketch_mode::DXF_UNREADABLE.into()));
            cx.notify();
            return;
        };
        let Some(ed) = self.sketch.as_ref() else { return };
        let scale = ed.dxf_unit_scale.unwrap_or(0.001);
        let use_origin = ed.dxf_use_origin;
        let inserted = self.with_sketch(cx, |_, data| crate::sketch_mode::insert_dxf(data, &drawing, scale, use_origin));
        let Some((ids, warning)) = inserted else { return };
        if let Some(w) = warning {
            self.message = Some((FeatureStatus::Warning, w.into()));
        }
        if !ids.is_empty() {
            if let Some(ed) = &mut self.sketch {
                ed.set_tool(Tool::Select);
            }
            self.regen_sync(window, cx);
        }
        cx.notify();
    }

    /// Edit text: the Text dialog again with text `id`'s content and style (live text23-edit-rclick).
    fn edit_text_from_menu(&mut self, id: u32, cx: &mut Context<Self>) {
        let Some(d) = self.sketch_data(cx) else { return };
        if let Some(ed) = &mut self.sketch
            && ed.begin_text_edit(&d, id)
        {
            ed.selection.clear();
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Edit image: the Insert image picker again; the file picked replaces image `id` in its box.
    fn edit_image(&mut self, id: u32, cx: &mut Context<Self>) {
        self.set_tool(Tool::InsertImage, cx);
        if let Some(ed) = &mut self.sketch
            && ed.tool == Tool::InsertImage
        {
            ed.editing_image = Some(id);
        }
    }

    fn load_image_bytes(&mut self, name: String, bytes: Vec<u8>, window: &mut Window, cx: &mut Context<Self>) {
        match image::load_from_memory(&bytes).map(|img| img.to_rgba8()) {
            Ok(img) if img.width() > 0 && img.height() > 0 => {
                let (w, h) = (img.width(), img.height());
                if let Some(id) = self.sketch.as_ref().and_then(|e| e.editing_image) {
                    let aspect = w as f64 / h as f64;
                    let done = self.with_sketch(cx, |ed, data| {
                        ed.set_tool(Tool::Select);
                        data.replace_image(id, &name, &bytes, aspect)
                    });
                    match done {
                        Some(Err(e)) => self.message = Some((FeatureStatus::Error, e)),
                        Some(Ok(())) => self.apply_outcome(EditOutcome { changed: true, redraw: true }, window, cx),
                        None => {}
                    }
                    return;
                }
                let picture = noshape_render::ImageData { corners: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], width: w, height: h, rgba: img.into_raw() };
                IMAGE_PREVIEW.with_borrow_mut(|p| *p = Some((bytes.as_ptr() as usize, picture, None)));
                if let Some(ed) = &mut self.sketch {
                    ed.pending_image = Some((name, bytes, w as f64 / h as f64));
                    ed.message = Some("Draw image rectangle.".into());
                }
            }
            Ok(_) => self.message = Some((FeatureStatus::Error, "The image is empty".into())),
            Err(e) => self.message = Some((FeatureStatus::Error, format!("Could not read the image: {e}"))),
        }
        cx.notify();
    }

    // ------------------------------------------------------------ bezier degree

    fn open_degree_edit(&mut self, id: noshape_sketch::EntityId, deg: usize, window: &mut Window, cx: &mut Context<Self>) {
        let st = cx.new(|cx| InputState::new(window, cx).default_value(deg.to_string()));
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::PressEnter { .. } => this.commit_degree(id, window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        if let Some(ui) = self.ui_mut() {
            ui.degree_edit = Some((id, st, sub));
        }
        cx.notify();
    }

    /// The degree typed in a Bezier's degree box, when it is one live
    /// accepts (1..=15); otherwise the box is pink and ✓ greyed (live).
    fn typed_degree(st: &Entity<InputState>, cx: &App) -> Option<usize> {
        st.read(cx).value().trim().parse::<usize>().ok().filter(|n| (1..=15).contains(n))
    }

    fn commit_degree(&mut self, id: noshape_sketch::EntityId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(st) = self.ui_ref().and_then(|u| u.degree_edit.as_ref()).map(|(_, st, _)| st.clone()) else { return };
        let Some(n) = Self::typed_degree(&st, cx) else { return };
        let ok = self.with_sketch(cx, |_, data| {
            let r = data.sketch.set_bezier_degree(id, n);
            data.sketch.solve();
            r.is_ok()
        });
        if ok != Some(true) {
            return;
        }
        self.close_degree_edit(window, cx);
        self.regen_sync(window, cx);
    }

    fn close_degree_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ui) = self.ui_mut() {
            ui.degree_edit = None;
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ dimension tolerances

    fn set_tolerance(&mut self, cid: noshape_sketch::ConstraintId, window: &mut Window, cx: &mut Context<Self>, f: impl FnOnce(&mut noshape_model::sketch_feature::DimTolerance)) {
        let changed = self.with_sketch(cx, |_, data| {
            let t = data.dimension_tolerances.entry(cid.0).or_default();
            f(t);
            if t.kind == noshape_model::sketch_feature::ToleranceKind::None && t.precision.is_none() {
                data.dimension_tolerances.remove(&cid.0);
            }
            true
        });
        if changed == Some(true) {
            self.regen_sync(window, cx);
        }
        cx.notify();
    }

    /// The tolerance panel (type, deviations, precision) of the dimension
    /// whose value box is open (Onshape dimension context dialog).
    fn dimension_tolerance_panel(&mut self, data: &SketchData, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        use noshape_model::sketch_feature::ToleranceKind as T;
        let cid = self.dim_input.as_ref().map(|(c, _, _)| *c)?;
        if self.ui_ref()?.tol_open != Some(cid) {
            return None;
        }
        let c = data.sketch.constraint(cid)?;
        let dim = crate::sketch_mode::dim_unit(&c.kind);
        let tol = data.dimension_tolerances.get(&cid.0).copied().unwrap_or_default();
        let units = self.doc.read(cx).session.doc.settings.units;
        let field = |this: &mut Self, value: f64, upper: bool, window: &mut Window, cx: &mut Context<Self>| -> Option<Entity<InputState>> {
            let k = if upper { "tol.upper" } else { "tol.lower" };
            if let Some(st) = this.ui_ref().and_then(|u| u.opts.get(k).cloned()) {
                return Some(st);
            }
            let text = noshape_units::format_quantity(Quantity::new(value, dim), &units);
            let st = cx.new(|cx| InputState::new(window, cx).default_value(text));
            let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
                if let InputEvent::Change = ev {
                    let units = this.doc.read(cx).session.doc.settings.units;
                    let vars = this.sketch_variables(cx);
                    if let Ok(q) = noshape_units::evaluate_as(st.read(cx).value().trim(), dim, &units, &vars) {
                        this.set_tolerance(cid, window, cx, |t| if upper { t.upper = q.value.abs() } else { t.lower = q.value.abs() });
                    }
                }
            });
            let ui = this.ui_mut()?;
            ui.opts.insert(k, st.clone());
            ui.opt_subs.push(sub);
            Some(st)
        };
        let up = field(self, tol.upper, true, window, cx)?;
        let lo = field(self, tol.lower, false, window, cx)?;
        let view = cx.entity();
        if noshape_ui::floating() {
            return Some(tolerance_card(cid, tol, [&up, &lo], view));
        }
        let cur = tol.kind;
        let named = |k: T| TOLERANCES.iter().find(|t| t.0 == k).map_or("", |t| t.1);
        let v1 = view.clone();
        let kinds = crate::os_ui::choice_button(Button::new("sk-tol-kind").label(named(cur)).ghost().xsmall().dropdown_caret(true), move |mut m, _, _| {
            for (k, label) in TOLERANCES {
                let v = v1.clone();
                m = m.item(OsMenuItem::new(label).checked(k == cur).on_click(move |_, window, cx| v.update(cx, |this, cx| this.set_tolerance(cid, window, cx, |t| t.kind = k))));
            }
            m
        });
        let prec = tol.precision;
        let v2 = view.clone();
        let precision = crate::os_ui::choice_button(Button::new("sk-tol-prec")
            .label(match prec {
                None => "Workspace precision".to_string(),
                Some(n) => format!("{n} decimals"),
            })
            .ghost()
            .xsmall()
            .dropdown_caret(true), move |mut m, _, _| {
                let v = v2.clone();
                m = m.item(OsMenuItem::new("Workspace precision").checked(prec.is_none()).on_click(move |_, window, cx| v.update(cx, |this, cx| this.set_tolerance(cid, window, cx, |t| t.precision = None))));
                for n in 0..=6u8 {
                    let v = v2.clone();
                    let label = format!("{:.prec$}", 0.0, prec = n as usize);
                    m = m.item(OsMenuItem::new(label).checked(prec == Some(n)).on_click(move |_, window, cx| v.update(cx, |this, cx| this.set_tolerance(cid, window, cx, |t| t.precision = Some(n)))));
                }
                m
            });
        let row = |label: &'static str, st: &Entity<InputState>| h_flex().gap(noshape_ui::after_name(3.5)).child(div().w(noshape_ui::text_width(46.)).text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).child(label)).child(div().w(noshape_ui::text_width(90.)).child(Input::new(st).xsmall().map(noshape_ui::kit_field)));
        let mut col = v_flex().occlude().p(noshape_ui::room(5.25)).gap(noshape_ui::room(3.5)).w(noshape_ui::text_width(170.)).rounded(noshape_ui::corner(5.25)).bg(noshape_ui::role::surface_raised()).border_1().border_color(noshape_ui::role::border_control()).shadow(noshape_ui::menu_shadow()).map(noshape_ui::page_popover);
        col = col.child(h_flex().gap(noshape_ui::after_name(3.5)).child(div().text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).child("Tolerance")).child(kinds));
        match cur {
            T::Symmetrical => col = col.child(row("±", &up)),
            T::Deviation | T::Limits => col = col.child(row("Upper", &up)).child(row("Lower", &lo)),
            _ => {}
        }
        col = col.child(h_flex().gap(noshape_ui::after_name(3.5)).child(div().text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).child("Precision")).child(precision));
        Some(col.into_any_element())
    }

    // ------------------------------------------------------------ dimension context menu

    fn close_dim_menu(&mut self, cx: &mut Context<Self>) {
        if let Some(ui) = self.ui_mut()
            && (ui.dim_menu.take().is_some() | ui.pattern_menu.take().is_some())
        {
            cx.notify();
        }
    }

    pub(super) fn dim_menu_action(&mut self, cid: noshape_sketch::ConstraintId, action: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.close_dim_menu(cx);
        match action {
            "edit" => self.open_dim_edit(cid, window, cx),
            "driving" => {
                let r = self.with_sketch(cx, |ed, data| ed.toggle_driving(data, cid));
                if let Some(Err(e)) = &r {
                    self.message = Some((FeatureStatus::Warning, e.clone()));
                }
                self.regen_sync(window, cx);
            }
            "delete"
                if self.with_sketch(cx, |ed, data| ed.delete_constraint(data, cid)) == Some(true) => {
                    self.regen_sync(window, cx);
                }
            "tolerance" => {
                self.open_dim_edit(cid, window, cx);
                if let Some(ui) = self.ui_mut() {
                    ui.tol_open = Some(cid);
                    ui.opts.remove("tol.upper");
                    ui.opts.remove("tol.lower");
                }
            }
            "unconfigure" => {
                if let Some(feature) = self.sketch.as_ref().map(|s| s.feature) {
                    // Live (request 1703): "Sketch 1 length removed from Size".
                    let input = self.dimension_configuration(cid, cx).map(|c| c.0);
                    let names = self.studio(cx).map(|s| (s.feature(feature).map(|f| f.name.clone()).or_else(|| self.open_sketch_name(cx)).unwrap_or_default(), input.and_then(|id| s.configuration.inputs.iter().find(|i| i.id == id).map(|i| i.name.clone())).unwrap_or_default()));
                    let noun = self.dimension_noun(cid, cx);
                    let tab = self.tab;
                    self.doc.update(cx, |doc, cx| {
                        doc.edit_studio(tab, noshape_ops::studio::UNCONFIGURE_DIMENSION, cx, |ps| noshape_ops::studio::unconfigure_dimension(ps, feature, cid.0));
                    });
                    if let Some((sketch, input_name)) = names {
                        self.flash_for(FeatureStatus::Info, format!("{sketch} {noun} removed from {input_name}"), std::time::Duration::from_millis(6700), cx);
                    }
                }
            }
            a if a.starts_with("configure:") => {
                let input = a.trim_start_matches("configure:").to_string();
                self.configure_dimension(cid, &input, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    /// Configure dimension with a configuration input: each option starts
    /// with the dimension's current value (edit them in the configuration
    /// table, or edit the dimension with that configuration active).
    /// The open sketch's name, also while it is new (not in the studio yet: "Sketch 3").
    fn open_sketch_name(&self, cx: &App) -> Option<String> {
        self.edit.as_ref().map(|e| e.dialog.read(cx).feature.name.clone())
    }

    fn configure_dimension(&mut self, cid: noshape_sketch::ConstraintId, input: &str, cx: &mut Context<Self>) {
        let Some(feature) = self.sketch.as_ref().map(|s| s.feature) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(text) = self.sketch_data(cx).and_then(|d| noshape_ops::studio::dimension_text(&d, cid.0, &units)) else { return };
        let (input, tab) = (input.to_string(), self.tab);
        // Live (request 1703): the toast "Sketch 1 length added to Size"
        // ("angle" for an angle dimension).
        let names = self.studio(cx).map(|s| (s.feature(feature).map(|f| f.name.clone()).or_else(|| self.open_sketch_name(cx)).unwrap_or_default(), s.configuration.inputs.iter().find(|i| i.id == input).map(|i| i.name.clone()).unwrap_or_default()));
        let noun = self.dimension_noun(cid, cx);
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, noshape_ops::studio::CONFIGURE_DIMENSION, cx, |ps| {
                noshape_ops::studio::configure_dimension(ps, feature, cid.0, &input, &text);
            });
        });
        if let Some((sketch, input_name)) = names {
            self.flash_for(noshape_model::display::FeatureStatus::Info, format!("{sketch} {noun} added to {input_name}"), std::time::Duration::from_millis(6700), cx);
        }
    }

    /// The word live's configure toasts use for a dimension: "angle" for
    /// angles, else "length" (diameters, radii and distances too).
    fn dimension_noun(&self, cid: noshape_sketch::ConstraintId, cx: &App) -> &'static str {
        let angle = self.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Angle { .. } | noshape_sketch::ConstraintKind::ArcAngle { .. }))).unwrap_or(false);
        if angle { "angle" } else { "length" }
    }

    /// The configuration input and option a configured dimension currently
    /// takes its value from.
    fn dimension_configuration(&self, cid: noshape_sketch::ConstraintId, cx: &App) -> Option<(String, String)> {
        let feature = self.sketch.as_ref()?.feature;
        let studio = self.studio(cx)?;
        let key = configured_dim_key(cid);
        let cp = studio.configuration.configured.iter().find(|c| c.feature == feature && c.param == key)?;
        let values = self.current_config(studio);
        let option = studio.configuration.value_of(&values, &cp.input)?;
        Some((cp.input.clone(), option))
    }

    /// A dimension's own context-menu items (label, `dim_menu_action`):
    /// driving / driven and configuration ("Delete dimension" ends the
    /// menu). Live has no tolerance item there (behaviours "qa4 round 5 s5
    /// driven dims" (2)): tolerances are set from the value box's ±.
    fn dimension_menu_items(&self, cid: noshape_sketch::ConstraintId, cx: &App) -> Vec<(String, String)> {
        let Some(driving) = self.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| c.driving)) else { return Vec::new() };
        // Live (behaviours "(3) Right-click a sketch dimension", request
        // 1703): with a configuration input the menu starts "Configure
        // dimension" (a submenu of the inputs when there are several:
        // CONFIGURE_SUBMENU-prefixed labels), then Change to driven
        // dimension; a configured dimension has only "Unconfigure dimension".
        let mut out = Vec::new();
        if self.dimension_configuration(cid, cx).is_some() {
            out.push(("Unconfigure dimension".into(), "unconfigure".into()));
            return out;
        }
        use noshape_model::configuration::ConfigInputKind;
        if let Some(st) = self.studio(cx) {
            let inputs: Vec<_> = st.configuration.inputs.iter().filter(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })).collect();
            for i in &inputs {
                let label = if inputs.len() == 1 { "Configure dimension".to_string() } else { format!("{CONFIGURE_SUBMENU}{}", i.name) };
                out.push((label, format!("configure:{}", i.id)));
            }
        }
        out.push(((if driving { "Change to driven dimension" } else { "Change to driving dimension" }).to_string(), "driving".to_string()));
        out
    }

    fn render_dim_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (cid, x, y) = self.ui_ref()?.dim_menu?;
        let (driving, is_dim) = self.sketch_data(cx).and_then(|d| d.sketch.constraint(cid).map(|c| (c.driving, c.is_dimension())))?;
        let item = |id: &str, label: &str, icon: &'static str, action: &str, cx: &mut Context<Self>| {
            let action = action.to_string();
            Button::new(SharedString::from(id.to_string()))
                .label(SharedString::from(label.to_string()))
                .icon(icon_px(icon, 13.0, noshape_ui::role::text_primary()))
                .ghost()
                .xsmall()
                .w_full()
                .justify_start()
                .map(noshape_ui::menu_button)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.dim_menu_action(cid, &action, window, cx)))
        };
        let mut menu = v_flex().absolute().left(px(x)).top(px(y)).occlude().w(noshape_ui::text_width(170.)).p(noshape_ui::room(3.5)).gap(noshape_ui::room(1.75)).rounded(noshape_ui::corner(5.25)).bg(noshape_ui::role::surface_raised()).border_1().border_color(noshape_ui::role::border_control()).shadow(noshape_ui::large_shadow()).map(noshape_ui::page_menu);
        // Onshape: dimensions toggle driving/driven; constraints only
        // delete. Configure dimension leads (live request 1703); a
        // configured dimension has only Unconfigure dimension.
        if is_dim {
            if self.dimension_configuration(cid, cx).is_some() {
                menu = menu.child(item("sk-dim-unconf", "Unconfigure dimension", "configuration", "unconfigure", cx));
            } else {
                use noshape_model::configuration::ConfigInputKind;
                let inputs: Vec<(String, String)> = self
                    .studio(cx)
                    .map(|s| s.configuration.inputs.iter().filter(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })).map(|i| (i.id.clone(), i.name.clone())).collect())
                    .unwrap_or_default();
                let single = inputs.len() == 1;
                for (id, name) in inputs {
                    let label = if single { "Configure dimension".to_string() } else { format!("Configure dimension with {name}") };
                    menu = menu.child(item(&format!("sk-dim-conf-{id}"), &label, "configuration", &format!("configure:{id}"), cx));
                }
                menu = menu.child(item("sk-dim-driving", if driving { "Change to driven dimension" } else { "Change to driving dimension" }, "driven-dimension", "driving", cx));
            }
        }
        menu = menu.child(item("sk-dim-delete", if is_dim { "Delete dimension" } else { "Delete" }, "delete", "delete", cx));
        Some(menu.into_any_element())
    }

    // ------------------------------------------------------------ overlay rendering

    /// Dimension labels, constraint glyphs, inference icons, value entry and
    /// tool options (viewport overlay elements).
    /// The sketch's dimension labels where they show (viewport px), with
    /// their text; configured dimensions show the active configuration's
    /// value. The one being edited is included (its box goes there).
    fn placed_dimension_labels(&self, data: &SketchData, cx: &App) -> Vec<PlacedDimension> {
        let Some(ed) = self.sketch.as_ref() else { return Vec::new() };
        let units = self.doc.read(cx).session.doc.settings.units;
        let vp = self.vp().read(cx);
        let configured: std::collections::HashSet<u32> = data.sketch.constraints().filter(|c| c.is_dimension() && self.dimension_configuration(c.id, cx).is_some()).map(|c| c.id.0).collect();
        let regenerated = self.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == ed.feature)).map(|s| &s.sketch);
        let mut out = Vec::new();
        for (cid, pos, mut text, driving) in ed.dimension_labels(data, &units) {
            let anchor = ed.frame.to_world(pos);
            let Some(s) = vp.project(anchor) else { continue };
            let (x, y) = (s.x as f32, s.y as f32);
            let is_configured = configured.contains(&cid.0);
            if is_configured
                && let Some(c) = regenerated.as_ref().and_then(|s| s.constraint(cid))
                && let Some(v) = c.kind.value()
            {
                text = crate::sketch_mode::dim_value_text_tol(&c.kind, v, &units, data.dimension_tolerances.get(&cid.0));
            }
            out.push(PlacedDimension { cid, at: (x, y), anchor, text, driving, configured: is_configured });
        }
        out
    }

    /// [`Self::placed_dimension_labels`], each with whether it takes the ink for the part it lies on.
    fn inked_dimension_labels(&self, data: &SketchData, cx: &App) -> Vec<(PlacedDimension, bool)> {
        let placed = self.placed_dimension_labels(data, cx);
        let texts: Vec<_> = placed.iter().map(|d| (Value::Dimension(d.cid.0), d.anchor)).collect();
        placed.into_iter().zip(self.in_other_ink(&texts, cx)).collect()
    }

    /// Where the shown dimension label `want` is (viewport px), by its text ("25 mm") or value ("25", "R 5"): the
    /// ui-session `{"dimension": …}` target.
    pub(super) fn dimension_label_at(&self, want: &str, cx: &App) -> Result<(f32, f32), String> {
        let data = self.sketch_data(cx).ok_or("not in a sketch")?;
        let labels = self.placed_dimension_labels(&data, cx);
        let number = |s: &str| s.trim_start_matches(|c: char| !(c.is_ascii_digit() || c == '-' || c == '.')).split_whitespace().next().and_then(|n| n.parse::<f64>().ok());
        let want = want.trim();
        let found = labels.iter().find(|d| d.text == want).or_else(|| {
            let w = number(want)?;
            labels.iter().find(|d| number(&d.text).is_some_and(|n| (n - w).abs() < 1e-9))
        });
        found.map(|d| d.at).ok_or_else(|| format!("no dimension {want} shown (shown: {:?})", labels.iter().map(|d| d.text.as_str()).collect::<Vec<_>>()))
    }

    /// The middle of the text of the shown dimension `cid` (viewport px).
    #[cfg(test)]
    pub(super) fn dimension_text_at(&self, cid: noshape_sketch::ConstraintId, cx: &App) -> Option<(f32, f32)> {
        let data = self.sketch_data(cx)?;
        self.placed_dimension_labels(&data, cx).iter().find(|d| d.cid == cid).map(|d| d.at)
    }

    /// The sketch frame's name ("Sketch 1", light blue, top-left inside) as
    /// glyph contours in the sketch plane, for the frame. Onshape
    /// `updateText`: a 20 px label (`PLANE_TEXT_HEIGHT_PX`, 2 px padding)
    /// 5 px inside the top-left corner (`PLANE_TEXT_MARGIN`), shrunk to fit
    /// a small frame; pixel sizes from the zoom (`world_per_px`), so only a
    /// zoom changes them.
    pub(super) fn sketch_name_contours(&self, cx: &App) -> Vec<Vec<DVec3>> {
        let Some(ed) = self.sketch.as_ref() else { return Vec::new() };
        let (lo, hi) = ed.sketch_box();
        let name = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.name.clone()).unwrap_or_default();
        let wpp = ed.world_per_px;
        let width = super::plane_text(&name).width;
        let (text_w, text_h) = ((width * 16.5 + 4.0) * wpp, 24.0 * wpp);
        let (avail_w, avail_h) = (hi.x - lo.x - 10.0 * wpp, hi.y - lo.y - 10.0 * wpp);
        let scale = if text_w > avail_w || text_h > avail_h { (avail_w / text_w).min(avail_h / text_h) } else { 1.0 };
        let mut out = Vec::new();
        if scale > 0.0 {
            // `in_plane_text` puts the ascender 0.25 asc right of and 0.3
            // asc below the point it is given.
            let (asc, inset) = (16.5 * wpp * scale, (5.0 + 2.0 * scale) * wpp);
            let top_left = DVec2::new(lo.x + inset - 0.25 * asc, hi.y - inset + 0.3 * asc);
            super::in_plane_contours(&name, ed.frame.to_world(top_left), ed.frame.x, ed.frame.y, asc, &mut out);
        }
        out
    }

    /// The dimension labels at rest as labels in the viewport's frame (they
    /// follow the camera without a window redraw; hover and presses come
    /// back as `ViewportEvent::LabelHover` / `LabelDown`): what
    /// `render_sketch_labels` would lay out, painted the same way.
    /// Whether the open sketch's dimension labels lie in its plane: in any view but one square on to the sketch, its x to
    /// the right, live draws their text and box like geometry in the plane, at the screen label's size (dim-iso-1125).
    pub(super) fn sketch_dims_in_plane(&self, cx: &App) -> bool {
        self.sketch.as_ref().is_some_and(|ed| dims_in_plane(ed, &self.viewport.read(cx).camera))
    }

    /// Whether a dimension's value gives way at `at` to a curve beside it. Live's value is a plate over the curves, its
    /// text and about 6 px round it: a curve seen past the plate within the pointer's reach wins, on the plate too; one
    /// under it never does (live2 12-23 DIM-VALUE-HIT-BOX: lines 11 and 16 px above the text's middle, 22 beside and 18
    /// below it win; 8 above, 17 beside and 13 below never). A constraint's tile and its margin win on the value too
    /// (live2 hm1230-sk-valtileh, -valtileo: 14 px off the tile's middle, not 21), and so does a curve's end past the
    /// plate over its whole pick square (live2 hm1223-underlabel s292: 8 px off). The press reaches less far than the
    /// hover: a curve 6.5 px off lights and the drag takes the value (live2 hm1224-dimown-radius). Level with the text
    /// only a curve nearer than 4 px wins, and no end: a fillet's arc 4.5 to 5.9 px off and its end 6.5 px off leave a
    /// drag the value (live2 hm1224-dimfil). A double-click opens the value whatever curve is near (live2
    /// hm1228-sk-ofsstep s96: a line 3.6 px off).
    pub(super) fn dim_label_yields(&self, id: u64, at: DVec2, clicks: usize, vp: &crate::viewport::Viewport, cx: &App) -> bool {
        if dim_label_of(id).is_some() && self.glyph_margin_under(at, None).is_some() {
            return true;
        }
        let Some(ed) = self.sketch.as_ref().filter(|ed| !dims_in_plane(ed, &vp.camera)) else { return false };
        let (Some((middle, half)), true) = (vp.label_middle(id), dim_label_of(id).is_some()) else { return false };
        let Some(data) = self.sketch_data(cx) else { return false };
        let off = (at - middle).abs();
        if (off.x > half.x || off.y > half.y) && self.glyph_under(at).1 {
            return true;
        }
        let level = off.y < 9.9;
        let reach = if level { 4.0 } else if clicks > 0 { 6.0 } else { 6.6 };
        let (centre, plate) = dim_label_plate(middle, half);
        let px = vp.camera.world_per_pixel(vp.size().y.max(1.0));
        let (eye, along) = vp.ray(at);
        let cursor = ed.frame.to_local(eye + along * ((ed.frame.origin - eye).dot(ed.frame.normal) / along.dot(ed.frame.normal)));
        let (pixel, square) = ((at + 1e-6).floor() + 0.5, ed.point_square_px());
        let end_past_plate = |q: &DVec2| {
            vp.project(ed.frame.to_world(*q)).is_some_and(|q| (q - centre).abs().cmpge(plate - 0.5).any() && (q - pixel).abs().max_element() <= square)
        };
        // Transform's or a pattern's handle is over the value (live tr185-dim-line: the square 15 px above a length's middle).
        if ed.handle_at(&data.sketch, cursor).is_some() {
            return true;
        }
        if clicks >= 2 {
            return false;
        }
        // Only a curve that lights there takes the pointer: with no tool one in the pick square, 7 px off across a slanted
        // one, 5 or 6 off a level one.
        let lights = |e| {
            let (Some((o, ex, ey)), Some(m), false) = (ed.screen_map, ed.screen_metric(), ed.tool.draws() || ed.tool == Tool::Dimension) else { return true };
            let c = ed.pick_pixel_centre(cursor, Some(at)) + DVec2::new(0.5, -0.5);
            data.sketch.screen_box_distance_to(e, o + ex * c.x + ey * c.y, &m).is_some_and(|x| x <= SELECT_SQUARE_PX * ed.world_per_px)
        };
        data.sketch.entities().filter(|e| !e.reference_only && data.sketch.curve(e.id).is_some()).any(|e| {
            let Some(d) = data.sketch.distance_to(e.id, cursor).filter(|d| *d <= 1.5 * square * px) else { return false };
            let path = data.sketch.tessellate(e.id, 0.2 * px);
            if let (Some(a), Some(b)) = (path.first(), path.last())
                && (*a - *b).length() > 1e-9
                && !level
                && (end_past_plate(a) || end_past_plate(b))
            {
                return true;
            }
            d <= reach * px
                && lights(e.id)
                && path.windows(2).any(|w| {
                    let (Some(a), Some(b)) = (vp.project(ed.frame.to_world(w[0])), vp.project(ed.frame.to_world(w[1]))) else { return false };
                    noshape_scene::sketch_mode::clip_outside_box([a, b], centre, plate).iter().any(|[a, b]| noshape_scene::sketch_mode::segment_distance(at, *a, *b) <= reach)
                })
        })
    }

    /// The drawing tool's snap at a place of the sketch plane, model edges and corners included.
    fn snap_at(&mut self, p: DVec2, modifiers: gpui_kit::Modifiers, cx: &mut Context<Self>) {
        let (shift, alt) = (modifiers.shift, modifiers.alt);
        self.with_sketch(cx, |ed, data| ed.pointer_move(data, p, shift, alt));
        if !shift
            && let Some(snap) = self.model_snap(p, self.viewport.read(cx))
            && let Some(ed) = &mut self.sketch
        {
            ed.apply_external_snap(snap);
        }
    }

    /// Whether the press on a dimension's value was in the rim round its plate: that lights and takes a click, a drag from
    /// it box-selects (live2 hm1223-feel-states s130, two takes: 15 px below the value's middle).
    fn pressed_dim_rim(&self, id: u64, vp: &crate::viewport::Viewport) -> bool {
        self.sketch.as_ref().is_some_and(|ed| !dims_in_plane(ed, &vp.camera))
            && vp.label_middle(id).is_some_and(|(middle, half)| {
                let (centre, plate) = dim_label_plate(middle, half);
                (vp.pressed_at() - centre).abs().cmpgt(plate).any()
            })
    }

    /// Whether a part may lie under the open sketch.
    fn sketch_on_parts(&self) -> bool {
        self.display.bodies.iter().any(|b| !b.hidden)
    }

    /// The dimension labels in the sketch plane (`sketch_dims_in_plane`): glyph outlines at the 16 px label's size along
    /// the sketch x / y, centred on the label's anchor, on the hover / selected box (27 px high, 4 px padding).
    pub(super) fn sketch_dimension_fills(&self, cx: &App) -> Vec<noshape_render::overlay::WorldFill> {
        use super::shown_dims::{DIGIT_H, LABEL_ASC_PX};
        if !crate::overlay_labels::frame_sketch_labels() || !self.sketch_dims_in_plane(cx) {
            return Vec::new();
        }
        let (Some(ed), Some(data)) = (self.sketch.as_ref(), self.sketch_data(cx)) else { return Vec::new() };
        let editing = self.dim_input.as_ref().map(|(c, _, _)| *c);
        let (wpp, x, y) = (ed.world_per_px, ed.frame.x, ed.frame.y);
        let asc = LABEL_ASC_PX * wpp;
        let fill = |contours: Vec<Vec<DVec3>>, c: Rgba| noshape_render::overlay::WorldFill { contours: std::sync::Arc::new(contours), color: [c.r, c.g, c.b, c.a] };
        let rect = |c: DVec3, hw: f64, hh: f64| vec![c - x * hw - y * hh, c + x * hw - y * hh, c + x * hw + y * hh, c - x * hw + y * hh];
        let glyphs = |t: &super::PlaneText, at: DVec3| t.polylines.iter().filter(|c| c.len() >= 3).map(|c| c.iter().map(|q| at + x * (q.x * asc) + y * (q.y * asc)).collect()).collect::<Vec<_>>();
        let mut out = Vec::new();
        let on_parts = view_look::new_look() && self.sketch_on_parts();
        let corner = if view_look::new_look() { f64::from(value_corner()) * wpp } else { 0.0 };
        // A box's 1 px frame, its inner corners concentric with the outer ones.
        let frame = |c: DVec3, hw: f64, hh: f64| vec![rounded(rect(c, hw, hh), corner), rounded(rect(c, hw - wpp, hh - wpp), corner - wpp).into_iter().rev().collect()];
        for (PlacedDimension { cid, anchor, text, driving, configured, .. }, other) in self.inked_dimension_labels(&data, cx) {
            if editing == Some(cid) {
                continue;
            }
            let (bg, fg) = dimension_label_colors(ed, cid, driving, other);
            let (marker, rest) = dim_label_marker(&text);
            let marker = marker.map(|(t, color)| (super::plane_text(t), marker_color(color, bg.is_some(), fg, other)));
            let rest = super::plane_text(rest);
            let marker_w = marker.as_ref().map_or(0.0, |(t, _)| t.width * asc + 4.0 * wpp);
            let (hw, hh) = (0.5 * (marker_w + rest.width * asc) + 4.0 * wpp, 13.5 * wpp);
            if configured {
                out.push(fill(frame(anchor, hw, hh), configured_line()));
            }
            if let Some(bg) = bg {
                let edge = if configured { wpp } else { 0.0 };
                out.push(fill(vec![rounded(rect(anchor, hw - edge, hh - edge), corner - edge)], bg));
            }
            let mut origin = anchor - x * (hw - 4.0 * wpp) - y * (0.5 * DIGIT_H * asc);
            if let Some((t, color)) = &marker {
                out.push(fill(glyphs(t, origin), *color));
                origin += x * marker_w;
            }
            if bg.is_none() && let Some(rim) = text_rim(other).filter(|_| on_parts) {
                let far = f64::from(crate::theme::view().sketch_mark.rim) * wpp;
                out.extend([(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].map(|(i, j)| fill(glyphs(&rest, origin + (x * i + y * j) * far), rgb(rim))));
            }
            out.push(fill(glyphs(&rest, origin), fg));
        }
        // Offset's distance between the curve and its copy (live offset-iso-1124: the "5" in the plane), hovered on its
        // tan box.
        if self.ui_ref().is_none_or(|u| u.offset_input.is_none())
            && let Some((at, d)) = ed.offset_value_label(&data.sketch)
        {
            let units = self.doc.read(cx).session.doc.settings.units;
            let full = noshape_units::format_quantity(Quantity::new(d, Dim::LENGTH), &units);
            let t = super::plane_text(full.split(' ').next().unwrap_or_default());
            let (anchor, hw, hh) = (ed.frame.to_world(at), 0.5 * t.width * asc + 2.0 * wpp, 11.0 * wpp);
            let (hot, ink) = offset_label_colors(ed.offset_label_hot(&data.sketch), self.in_other_ink(&[(Value::Offset, anchor)], cx)[0]);
            if let Some((bg, edge)) = hot {
                out.push(fill(frame(anchor, hw, hh), edge));
                out.push(fill(vec![rounded(rect(anchor, hw - wpp, hh - wpp), corner - wpp)], bg));
            }
            out.push(fill(glyphs(&t, anchor - x * (hw - 2.0 * wpp) - y * (0.5 * DIGIT_H * asc)), ink));
        }
        out
    }

    pub(super) fn sketch_dimension_overlay(&self, window: &Window, cx: &App) -> Vec<noshape_render::overlay::Label> {
        if !crate::overlay_labels::frame_sketch_labels() {
            return Vec::new();
        }
        let (Some(ed), Some(data)) = (self.sketch.as_ref(), self.sketch_data(cx)) else { return Vec::new() };
        let editing = self.dim_input.as_ref().map(|(c, _, _)| *c);
        let in_plane = self.active_vp.is_none() && self.sketch_dims_in_plane(cx);
        let mut out = Vec::new();
        for (PlacedDimension { cid, anchor, text, driving, configured, .. }, other) in self.inked_dimension_labels(&data, cx) {
            if editing == Some(cid) {
                continue;
            }
            let (bg, fg) = dimension_label_colors(ed, cid, driving, other);
            let rim = text_rim(other).filter(|_| view_look::new_look() && self.sketch_on_parts());
            let (marker, rest) = dim_label_marker(&text);
            let mut leaves = Vec::new();
            if let Some((t, color)) = marker {
                leaves.push(crate::overlay_labels::Leaf { text: t, italic: true, color: marker_color(color, bg.is_some(), fg, other).into(), margin_right: 4.0 });
            }
            leaves.push(crate::overlay_labels::Leaf { text: rest, italic: false, color: fg.into(), margin_right: 0.0 });
            let b = crate::overlay_labels::RowBox {
                leaves,
                text_size: 16.0,
                // Live sketch/24 (SKETCH-GLYPH-LAYOUT-LOST, 74dc1f8c): the
                // hover / selected box is 27 px high, centred on the value.
                height: 27.0,
                pad_x: 4.0,
                radius: if view_look::new_look() { value_corner() } else { 4.0 },
                background: bg.map(Into::into),
                border: configured.then(|| configured_line().into()),
                // Centred on the value as laid out (live hm1217-dim-look: on the dimension line's middle).
                offset: [0.0, -13.5],
            };
            if let Some(mut l) = crate::overlay_labels::row_box(window, cx, &b, anchor, dim_label_hit(cid)) {
                // With a drawing tool on, a dimension doesn't hover or take a press: what is behind it does (live
                // sk-hover-matrix-1123 TL). With Dimension on it lights with its line (live2 ev1213-sketch-dimension-
                // tool-hover-label-and-line s44), a click selects it and a double-click opens its box (live2 ev1212-sketch-dimension-select-delete, -dblclick-edit-value).
                if self.labels_inert() {
                    l.hit = None;
                }
                // Drawn in the plane (`sketch_dimension_fills`): only the part of the plane it hovers and takes a press in.
                if in_plane {
                    l.masks.clear();
                    l.quads.iter_mut().for_each(|q| (q.background, q.border_color) = ([0.0; 4], [0.0; 4]));
                    let half = l.quads.first().map_or(0.0, |q| f64::from((q.bounds[2] - q.bounds[0]) / window.scale_factor()) * 0.5) + PLANE_LABEL_BESIDE_PX;
                    let corner = |x: f64, y: f64| anchor + (ed.frame.x * x + ed.frame.y * y) * ed.world_per_px;
                    l.hit_corners = Some([corner(-half, -PLANE_LABEL_BELOW_PX), corner(half, -PLANE_LABEL_BELOW_PX), corner(half, PLANE_LABEL_ABOVE_PX), corner(-half, PLANE_LABEL_ABOVE_PX)]);
                } else {
                    if let Some(rim) = rim.filter(|_| bg.is_none()) {
                        ring_text(&mut l, rim, window.scale_factor());
                    }
                    // Live2 12-23 DIM-VALUE-HIT-BOX: 52 x 38 px round a 29 x 12 px "Ø12" (`dim_label_yields`).
                    l.hit_margin = [7.0, 5.5];
                }
                out.push(l);
            }
        }
        out
    }

    /// The geometry a mixed measurement is kept for: the model picks, the sketch picks' points and curves, the frame.
    fn mixed_key(&self, cx: &App) -> Option<MixedKey> {
        // Picks the sketch's own readout has no rows for (a line and a spline, live measure-matrix s-line#18: Min dist)
        // measure as outside a sketch too; a text keeps its Area.
        self.sketch_measure_key(true, cx).or_else(|| {
            let (ed, data) = (self.sketch.as_ref()?, self.sketch_data(cx)?);
            let units = self.doc.read(cx).session.doc.settings.units;
            let fallback = ed.readout_entities().len() > 1 && ed.selection_readout(&data, &units).is_empty() && self.sketch_text_readout(cx).is_none();
            fallback.then(|| self.sketch_measure_key(false, cx)).flatten()
        })
    }

    /// The open sketch's picks with the model picks beside them; `mixed`: only with both kinds of pick.
    fn sketch_measure_key(&self, mixed: bool, cx: &App) -> Option<MixedKey> {
        let ed = self.sketch.as_ref()?;
        let (mut picks, mut model) = (ed.readout_entities(), self.model_picks());
        let data = self.sketch_data(cx)?;
        // A model edge, vertex or the Origin a tool picked measures as itself, not its projection (live
        // sk36-use-edge-dim-line-then-resize s26: an edge 10 mm above the sketch and a line, "Parallel dist" 18.117).
        let linked = |e: &noshape_sketch::EntityId| {
            data.sketch.entity(*e).filter(|x| x.reference_only).and_then(|_| data.external_refs.get(&e.0)).filter(|r| matches!(r, Reference::Edge(_) | Reference::Vertex(_) | Reference::Origin | Reference::Implicit { .. })).cloned()
        };
        let moved: Vec<Reference> = picks.iter().filter_map(linked).collect();
        picks.retain(|e| linked(e).is_none());
        let any_moved = !moved.is_empty();
        for r in moved {
            if !model.contains(&r) {
                model.push(r);
            }
        }
        // (Two model picks alone, one of them taken in by a tool, measure together; so does a lone corner a tool took,
        // an edge's middle or the Origin, where it is: live2 hm1218-glyphs s325 and s339, Z 0.000 under a sketch on the
        // plate's top; hm1224-edgemid2 s487 and hm1226-edgetop s180, the middle of an edge below the sketch.)
        let lone_point = matches!(model.as_slice(), [Reference::Vertex(_) | Reference::Origin | Reference::Implicit { .. }]);
        if mixed && (model.is_empty() || (picks.is_empty() && !(any_moved && (model.len() > 1 || lone_point)))) {
            return None;
        }
        if model.is_empty() && picks.is_empty() {
            return None;
        }
        let geo = picks.iter().map(|e| (data.sketch.point(*e), data.sketch.curve(*e))).collect();
        Some((model, geo, ed.frame, ed.first_pick() != PickList::Entities))
    }

    /// In a sketch, its picks with model picks beside them (a line and the Front plane an empty click added) measured
    /// together as outside a sketch (live esc-sketch-click-empty s22: "Parallel dist 0.000"); kept until the picks or
    /// their geometry change. None without both kinds of pick.
    pub(super) fn update_sketch_mixed_measure(&mut self, cx: &App) {
        let Some(key) = self.mixed_key(cx) else { return self.ui.sketch_mixed_measure = None };
        if self.ui.sketch_mixed_measure.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        let Some(ctx) = self.measure_context(&key.0, cx) else { return self.ui.sketch_mixed_measure = None };
        let frame = key.2;
        let shapes: Vec<noshape_kernel::Shape> = key.1.iter().filter_map(|g| sketch_pick_shape(&frame, g)).collect();
        let rows = noshape_model::regen::measure::measure_picks(&ctx, &shapes, &key.0, key.3);
        let line = noshape_model::regen::measure::quick_line(&rows, key.0.len() + key.1.len());
        let text = line.into_iter().map(|(label, m)| { let t = self.mixed_text(&m, cx); (label, t) }).collect();
        self.ui.sketch_mixed_measure = Some((key, text));
    }

    /// In a sketch, the Measure panel's rows of its picks and the model picks beside them, as outside a sketch (live
    /// measure-matrix s-line: two lines' Parallel dist, Max dist and Min dist with their X / Y / Z); kept until the
    /// picks or their geometry change.
    pub(super) fn sketch_panel_measurement(&mut self, cx: &App) -> Vec<(String, noshape_model::regen::measure::Measurement)> {
        let Some(key) = self.sketch_measure_key(false, cx) else { return Vec::new() };
        if let Some((k, rows)) = &self.ui.sketch_panel_measure
            && *k == key
        {
            return rows.clone();
        }
        let Some(ctx) = self.measure_context(&key.0, cx).or_else(|| self.context.clone()) else { return Vec::new() };
        let shapes: Vec<noshape_kernel::Shape> = key.1.iter().filter_map(|g| sketch_pick_shape(&key.2, g)).collect();
        let rows = noshape_model::regen::measure::measure_picks(&ctx, &shapes, &key.0, key.3);
        self.ui.sketch_panel_measure = Some((key, rows.clone()));
        rows
    }

    /// The mixed measurement while it is current (`update_sketch_mixed_measure`).
    pub(super) fn sketch_mixed_readout(&self, cx: &App) -> Option<Vec<(String, String)>> {
        let key = self.mixed_key(cx)?;
        self.ui.sketch_mixed_measure.as_ref().filter(|(k, _)| *k == key).map(|(_, rows)| rows.clone())
    }

    /// The selection's one-line readout; none while a pattern's count or spacing box is open (live
    /// sk38-*-count-typed s29: no measure until Enter).
    pub(super) fn sketch_readout(&self, ed: &SketchEditor, data: &SketchData, units: &noshape_units::UnitPrefs, cx: &App) -> Vec<(String, String)> {
        // (Hidden while geometry is dragged: live si451-drag-onto-selected s40.)
        if self.pattern_box_open() || readout_dragged_away(ed, data) || self.offset_face_pick().is_some() {
            return Vec::new();
        }
        self.sketch_mixed_readout(cx).or_else(|| self.sketch_text_readout(cx)).unwrap_or_else(|| ed.selection_readout(data, units))
    }

    /// The smallest of the open sketch's letter regions holding a sketch point.
    fn letter_region_at(&self, q: DVec2) -> Option<Vec<u32>> {
        let ed = self.sketch.as_ref()?;
        let shown = self.display.sketches.iter().find(|s| s.feature == ed.feature)?;
        let inside = |r: &noshape_model::display::SketchRegionDisplay| {
            let at = |i: u32| r.positions.get(i as usize).map(|p| ed.frame.to_local(DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))));
            r.indices.as_chunks::<3>().0.iter().any(|&[i, j, k]| {
                let (Some(a), Some(b), Some(c)) = (at(i), at(j), at(k)) else { return false };
                let s = |p: DVec2, u: DVec2, v: DVec2| (u - p).perp_dot(q - p).signum() * (u - p).perp_dot(v - p).signum() >= 0.0;
                s(a, b, c) && s(b, c, a) && s(c, a, b)
            })
        };
        shown.regions.iter().filter(|r| text_letter_glyph(&r.key).is_some() && inside(r)).min_by(|a, b| a.area.abs().total_cmp(&b.area.abs())).map(|r| r.key.clone())
    }

    /// A selected text measures as the letter region pressed in, else its letters' area.
    pub(super) fn sketch_text_readout(&self, cx: &App) -> Option<Vec<(String, String)>> {
        self.sketch_text_area(cx).map(|a| vec![("Area".to_string(), self.measure_fmt(Quantity::new(a, Dim { length: 2, angle: 0 }), cx))])
    }

    pub(super) fn sketch_text_area(&self, cx: &App) -> Option<f64> {
        let ed = self.sketch.as_ref()?;
        let data = self.sketch_data(cx)?;
        let picks = ed.readout_entities();
        // A box corner alone reads as a point (live text23-dim-corner s24).
        if picks.iter().all(|e| data.sketch.kind(*e) == Some(noshape_sketch::EntityKind::Point)) {
            return None;
        }
        let t = data.text_of_entity(*picks.first()?)?;
        if picks.iter().any(|e| data.text_of_entity(*e) != Some(t)) {
            return None;
        }
        // Some of its box's sides alone measure as lines (live text23-box-select s22: "Parallel dist").
        let glyph = |e: &noshape_sketch::EntityId| noshape_sketch::text::glyph_text_id(*e).is_some();
        if !picks.iter().any(glyph) && !data.whole_texts(&ed.selection).contains(&t) {
            return None;
        }
        let shown = self.display.sketches.iter().find(|s| s.feature == ed.feature)?;
        // Picked by a press inside one of its regions: that region (live text23-delete s22: the O's counter, 46.430 mm²).
        let pressed = ed.pressed_region.as_ref().filter(|k| data.whole_texts(&ed.selection) == [t] && text_letter_glyph(k).is_some_and(|g| data.text_of_entity(g) == Some(t)));
        if let Some(r) = pressed.and_then(|k| shown.regions.iter().find(|r| r.key == *k)) {
            return Some(r.area.abs());
        }
        // Just pasted: its box's lines, as any pasted curves (live tx161-copy-paste s36: "Length 159.003").
        if ed.reads_total(&picks) {
            return None;
        }
        // The letters' regions only, not the box's frame round them.
        let of_text = |key: &[u32]| text_letter_glyph(key).is_some_and(|g| data.text_of_entity(g) == Some(t));
        let area: f64 = shown.regions.iter().filter(|r| !r.imprinted && of_text(&r.key)).map(|r| r.area.abs()).sum();
        (area > 0.0).then_some(area)
    }

    fn mixed_text(&self, m: &noshape_model::regen::measure::Measurement, cx: &App) -> String {
        use noshape_model::regen::measure::Measurement as M;
        let l = |x: f64| self.measure_fmt(Quantity::new(x, Dim::LENGTH), cx);
        match *m {
            M::Point(w) => format!("X {}  Y {}  Z {}", l(w.x), l(w.y), l(w.z)),
            M::Length(x) | M::Radius(x) | M::Diameter(x) | M::Distance { distance: x, .. } => l(x),
            M::Area(x) => self.measure_fmt(Quantity::new(x, Dim { length: 2, angle: 0 }), cx),
            M::Volume(x) => self.measure_fmt(Quantity::new(x, Dim { length: 3, angle: 0 }), cx),
            M::Angle(x) => self.measure_fmt(Quantity::new(x, Dim::ANGLE), cx),
            M::Percent(x) => format!("{} %", noshape_units::to_fixed(x, 2)),
        }
    }

    pub(super) fn render_sketch_labels(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.sketch.is_none() {
            return Vec::new();
        }
        self.update_sketch_mixed_measure(cx);
        // Made before `data` borrows `cx` (one dimension edits at a time).
        let mut var_popup = self.edit.as_ref().map(|e| e.dialog.clone()).and_then(|d| d.update(cx, |d, cx| d.external_create_variable_popup(DIM_BOX_FIELD, window, cx)));
        let Some(data) = self.sketch_data(cx) else { return Vec::new() };
        let units = self.doc.read(cx).session.doc.settings.units;
        let mut out = Vec::new();

        // Tool options box (creates inputs lazily, needs &mut self).
        // Live (1715): no tool shows an option box; Text is edited in its
        // dialog once its box is drawn, Insert DXF / image in theirs.
        let insert_dialog = self.render_insert_dialog(window, cx);
        // Tolerance / precision panel of the dimension being edited.
        let tol_panel = self.dimension_tolerance_panel(&data, window, cx);
        let mut tol_panel = tol_panel;
        let mut tol_popup: Option<AnyElement> = None;
        // (One pattern box is open at a time.)
        let mut pattern_box = self.ui_ref().and_then(|u| u.count_edit.as_ref()).map(|e| (e.0, e.1.clone())).map(|(h, st)| {
            use crate::sketch_mode::PatternHandle as H;
            let bare = matches!(h, H::Rotate | H::Scale | H::MoveX | H::MoveY).then(|| st.read(cx).focus_handle(cx).is_focused(window));
            self.pattern_box(&st, bare, cx)
        });

        let ed = self.sketch.as_ref().expect("sketch");
        let drawn = &noshape_scene::palette::view().sketch_tool;
        let frame = ed.frame;
        let vp = self.vp().read(cx);
        let project = |q: DVec2| vp.project(frame.to_world(q)).map(|s| (s.x as f32, s.y as f32));
        // A box selection: drawn as the Part Studio's, its infill under the line (live sel-gestures-1122).
        if let Some((a, b)) = ed.box_ends().and_then(|(a, b)| vp.project(frame.to_world(a)).zip(vp.project(frame.to_world(b)))) {
            let style = if b.x < a.x { crate::viewport::BoxStyle::Crossing } else { crate::viewport::BoxStyle::Window };
            out.push(crate::viewport::box_overlay(a, b, style).into_any_element());
        }
        let editing = self.dim_input.as_ref().map(|(c, st, _)| (*c, st.clone()));

        // Polygon side spinner (live sketch/91): the editor draws "◀ 6 ▶" along
        // the ray; the ◀ / ▶ are clickable here. (The ◀ stops 2 px short of the polygon's edge: a click back on the
        // second click's spot commits it, live ev1211-polygon-dims-undo-redo s15.)
        if let Some((at, u, _)) = ed.polygon_side_control() {
            let arm = u * ed.world_per_px * crate::sketch_mode::POLYGON_SPINNER_ARROW_PX;
            for (id, k) in [("sk-polygon-less", -1.0), ("sk-polygon-more", 1.0)] {
                let Some((ax, ay)) = project(at + arm * k) else { continue };
                let delta: isize = if k < 0.0 { -1 } else { 1 };
                out.push(
                    div()
                        .id(id)
                        .absolute()
                        .left(px(ax - 7.))
                        .top(px(ay - 7.))
                        .size(noshape_ui::length::glyph_md())
                        .cursor_pointer()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(ed) = &mut this.sketch { ed.adjust_polygon_sides(delta); }
                            this.refresh_scene(false, cx); cx.notify();
                        }))
                        .into_any_element(),
                );
            }
        }

        // ---- pattern instance counts (`3x`, click to type; live sketch/136–138)
        let count_edit = self.ui_ref().and_then(|u| u.count_edit.as_ref().map(|(h, st, _)| (*h, st.clone())));
        let picked = self.ui_ref().and_then(|u| u.pattern_label_picked);
        for (h, at, n) in ed.pattern_count_labels(&data.sketch) {
            let Some((x, y)) = project(at) else { continue };
            if let Some((eh, _)) = &count_edit
                && *eh == h
            {
                out.extend(pattern_box.take().map(|b| b.absolute().left(px(x - 4.)).top(px(y - 12.)).w(noshape_ui::text_width(56.)).occlude().into_any_element()));
                continue;
            }
            // Centred on the editor's anchor (live sketch-gaps3).
            let label_w = crate::sketch_mode::label_width_px(&format!("{n}x")) as f32;
            let init = ed.pattern_count_text(&data, None, h);
            out.push(
                pattern_label_box(y, 28., picked == Some(h))
                    .id(SharedString::from(format!("sk-count-{h:?}")))
                    .debug_selector(move || format!("sk-count-{h:?}"))
                    .left(px(x - label_w * 0.5 - PATTERN_LABEL_PAD))
                    .whitespace_nowrap()
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| this.pattern_label_clicked(h, ev.click_count(), init.clone(), window, cx)))
                    .child(format!("{n}x"))
                    .into_any_element(),
            );
        }
        for (h, at, d) in ed.pattern_value_labels(&data.sketch) {
            let Some((x, y)) = project(at) else { continue };
            // The Transform's rotation, scale and arrow distance: Onshape's quantity input, 75 × 26 px (live
            // editing-gaps4); Esc closes it and the tool stays (live sk2-1121 transform).
            use crate::sketch_mode::PatternHandle as H;
            let transform = matches!(h, H::Rotate | H::Scale | H::MoveX | H::MoveY);
            if let Some((eh, _)) = &count_edit
                && *eh == h
            {
                let w = if transform { noshape_ui::value_width(77.) } else { 80. };
                let Some(boxed) = pattern_box.take() else { continue };
                let mut boxed = boxed.absolute().left(px(x - w * 0.5)).top(px(y - if transform { 14. } else { 13. })).w(px(w)).occlude();
                if transform {
                    boxed = boxed.key_context("SketchEntry").on_action(cx.listener(|this, _: &SketchEntryCancel, window, cx| {
                        if let Some(ui) = this.ui_mut() {
                            ui.count_edit = None;
                        }
                        window.focus(&this.focus, cx);
                        cx.notify();
                    }));
                }
                out.push(boxed.into_any_element());
                continue;
            }
            if transform {
                let text = transform_value_text(h, d, &units);
                out.push(
                    noshape_ui::handle_box(div().absolute().left(px(x - noshape_ui::handle_width() / 2.)).top(px(y - noshape_ui::handle_half())))
                        .id(SharedString::from(format!("sk-xf-{h:?}")))
                        .px(noshape_ui::field_side(6.))
                        .flex()
                        .items_center()
                        .justify_end()
                        .text_size(noshape_ui::text_step(13.33))
                        .text_color(noshape_ui::role::text_primary())
                        .cursor_text()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_count_edit(h, text.clone(), window, cx)))
                        .child(transform_value_text(h, d, &units))
                        .into_any_element(),
                );
                continue;
            }
            let dim = pattern_value_dim(h).unwrap_or(Dim::UNITLESS);
            let (text, init) = if dim == Dim::UNITLESS {
                (format!("{}", (d * 1000.0).round() / 1000.0), format!("{d}"))
            } else {
                // Labels read like dimensions (no unit); the field shows the unit.
                let full = noshape_units::format_quantity(Quantity::new(d, dim), &units);
                let bare = if dim == Dim::ANGLE { full.replace(" deg", "°") } else { full.split(' ').next().unwrap_or_default().to_string() };
                (bare, full)
            };
            // Centred on the spacing dimension's line (live sketch/136).
            let label_w = crate::sketch_mode::label_width_px(&text) as f32;
            out.push(
                pattern_label_box(y, 26., picked == Some(h))
                    .id(SharedString::from(format!("sk-spacing-{h:?}")))
                    .debug_selector(move || format!("sk-spacing-{h:?}"))
                    .left(px(x - label_w * 0.5 - PATTERN_LABEL_PAD))
                    .whitespace_nowrap()
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| this.pattern_label_clicked(h, ev.click_count(), init.clone(), window, cx)))
                    .child(text)
                    .into_any_element(),
            );
        }

        // ---- a finished pattern's count and spacing, double-clicked to retype (live sk38-*-edit-later s43)
        let finished = self.ui_ref().and_then(|u| u.finished_edit);
        for (id, h, at, v) in ed.finished_pattern_labels(&data) {
            let Some((x, y)) = project(at) else { continue };
            if let Some((eh, _)) = &count_edit
                && *eh == h
                && finished == Some(id)
            {
                out.extend(pattern_box.take().map(|b| b.absolute().left(px(x - 40.)).top(px(y - noshape_ui::handle_half())).w(noshape_ui::text_width(80.)).occlude().into_any_element()));
                continue;
            }
            let (text, init) = match pattern_value_dim(h) {
                Some(dim) => {
                    let full = noshape_units::format_quantity(Quantity::new(v, dim), &units);
                    (full.split(' ').next().unwrap_or_default().to_string(), full)
                }
                None => (format!("{}x", v as usize), ed.pattern_count_text(&data, Some(id), h)),
            };
            let label_w = crate::sketch_mode::label_width_px(&text) as f32;
            // The pointer and a single click go through to what lies under it (live sc194-cpat-delete-seed s33-s34).
            // A spacing's value is its own dimension: only its double-click is taken here.
            let own = h == crate::sketch_mode::PatternHandle::LinearStep && data.patterns.iter().any(|p| p.id == id && crate::sketch_mode::spacing_dimension(&data, p).is_some());
            let label = if own {
                pattern_label_frame(y, 26.).w(px(label_w + PATTERN_LABEL_PAD * 2.))
            } else {
                pattern_label_box(y, 26., false).child(text)
            };
            out.push(
                label
                    .id(SharedString::from(format!("sk-pattern-{id}-{h:?}")))
                    .debug_selector(move || format!("sk-pattern-{id}-{h:?}"))
                    .left(px(x - label_w * 0.5 - PATTERN_LABEL_PAD))
                    .whitespace_nowrap()
                    .on_mouse_down(MouseButton::Left, |ev, _, cx| {
                        if ev.click_count > 1 {
                            cx.stop_propagation();
                        }
                    })
                    .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                        if ev.click_count() < 2 {
                            return;
                        }
                        if let Some(ui) = this.ui_mut() {
                            ui.finished_edit = Some(id);
                        }
                        this.open_count_edit(h, init.clone(), window, cx);
                    }))
                    .into_any_element(),
            );
        }

        // ---- one-line measurement of the selection, left of the evaluation
        // tools at the bottom right (live: `Length: 1.003 in`, monospace value)
        // (the one element so far that doesn't follow the camera)
        let readout = self.sketch_readout(ed, &data, &units, cx);
        let fixed = usize::from(!readout.is_empty());
        if !readout.is_empty() {
            // Live psui/sketch-readouts: a circle or an arc alone leads with its tool's icon; the value as the model's
            // readout (monospace, underlined), its unit after it.
            let icon = ed.selection_readout_icon(&data).map(|name| div().mr(noshape_ui::spaced(6.)).child(crate::assets::icon(name, 20., cx)));
            let item = |(label, text): (String, String)| {
                let value = match text.split_once(' ') {
                    Some((num, unit)) if num.parse::<f64>().is_ok() => h_flex().gap(noshape_ui::between(2.)).child(noshape_ui::measure_number(num.to_string(), false).text_color(noshape_ui::role::text_secondary())).child(div().child(unit.to_string())).into_any_element(),
                    _ => div().font_family(noshape_ui::mono("monospace")).child(text).into_any_element(),
                };
                h_flex().gap(noshape_ui::room(3.5)).child(format!("{label}:")).child(value)
            };
            let mut items = readout.into_iter().map(item);
            let first = items.next();
            out.push(
                h_flex()
                    .absolute()
                    .bottom_0()
                    .right(noshape_ui::spaced(120.))
                    .h(noshape_ui::md(30.))
                    .gap(noshape_ui::between(12.))
                    .items_center()
                    .text_size(noshape_ui::text_step(13.))
                    .text_color(noshape_ui::role::text_secondary())
                    .whitespace_nowrap()
                    .map(noshape_ui::corner_values_alone)
                    .child(h_flex().items_center().children(icon).children(first))
                    .children(items)
                    .into_any_element(),
            );
        }

        // ---- the sketch frame's name: in the frame (`sketch_name_contours`)

        // ---- dimension labels (at rest drawn in the viewport's frame,
        // `sketch_dimension_overlay`, unless NOSHAPE_GPUI_LABELS)
        let gpui_labels = !crate::overlay_labels::frame_sketch_labels();
        // The value box (and its Create variable popup) draw above the
        // constraint glyphs (live qa5 VB1: a fillet's tangent glyphs sit
        // under its radius box); appended after the glyphs below.
        let mut on_top: Vec<AnyElement> = Vec::new();
        for (PlacedDimension { cid, at: (x, y), text, driving, configured: is_configured, .. }, other) in self.inked_dimension_labels(&data, cx) {
            if let Some((ec, st)) = &editing
                && *ec == cid
            {
                let allowed = data.sketch.constraint(cid).is_some_and(|c| crate::sketch_mode::tolerance_allowed(&c.kind));
                let dim_invalid = self.ui.dim_invalid;
                let box_focused = st.read(cx).focus_handle(cx).is_focused(window);
                let compact = self.sketch.as_ref().and_then(|s| s.dim_edit.as_ref()).is_some_and(|d| d.constraint == cid && d.compact);
                // The `#` autofill list under the value field, right edges lined up (live wf37 step 25: the 154 px list
                // ends at the 100 px field's right, its top on the underline's).
                let completion = self.ui_ref().and_then(|u| u.dim_completion.as_ref()).map(|c| {
                    let view = cx.entity();
                    c.render_end(&self.sketch_variables(cx), &units, move |i, window, cx| view.update(cx, |this, cx| this.accept_dim_completion(cid, Some(i), window, cx)))
                });
                // The Create variable popup for an unknown `#name`, level with
                // the box and right of it (left of it when the graphics area
                // ends first). It is drawn 107 px right of its anchor (as next
                // to a dialog field).
                if let Some(popup) = var_popup.take() {
                    let off = self.ui.dim_box_offset;
                    let box_left = x - 104.0 + f32::from(off.x);
                    let room = self.vp().read(cx).size().x as f32 - (box_left + 209.0);
                    let popup_left = if room >= 228.0 { box_left + 213.0 } else { box_left - 224.0 };
                    on_top.push(div().absolute().left(px(popup_left - 107.0)).top(px(y - 17.0) + off.y).child(popup).into_any_element());
                }
                // The box's container (live DOM: 229 x 57, 10 px past the box left, right and below) takes a click
                // there: it only leaves the box (live sk28-fillet-four-corners s21: nothing selected).
                on_top.push(
                    div()
                        .id("dim-box-margin")
                        .debug_selector(|| "dim-box-margin".into())
                        .absolute()
                        .left(px(if compact { x - 70.0 } else { x - 114.0 }) + self.ui.dim_box_offset.x)
                        .top(px(if compact { y - 13.0 } else { y - 30.0 }) + self.ui.dim_box_offset.y)
                        .w(noshape_ui::text_width(if compact { 150. } else { 229. }))
                        .h(noshape_ui::text_line(if compact { 26. } else { 57. }))
                        .occlude()
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.leave_dim_box(window, cx);
                        }))
                        .into_any_element(),
                );
                on_top.push(
                    // Onshape's dimension box (live DOM): a 13 px drag strip
                    // with "◻◻◻" over a 209 x 34 white panel (1 px `#ccc`,
                    // shadow) holding the disabled ">" expander, the 100 px
                    // underlined value field, the ± toggle and 22 px ✓ / ✗.
                    // The box is centered on the label position (live sketch/12-13).
                    v_flex()
                        .id("dim-box")
                        .debug_selector(|| "dim-box".into())
                        .key_context("SketchDimBox")
                        // Tab formats the text (units added) and keeps the box, all selected; nothing applies (live
                        // sketch-edit-feel-1122).
                        .on_action(cx.listener({
                            let st = st.clone();
                            move |this, _: &SketchDimBoxTab, window, cx| {
                                // (The autofill list takes Tab first: its entry.)
                                if this.ui_ref().is_some_and(|u| u.dim_completion.is_some()) {
                                    this.accept_dim_completion(cid, None, window, cx);
                                    return;
                                }
                                this.format_dim_box(cid, &st, window, cx);
                                st.update(cx, |s, cx| s.select_all(window, cx));
                            }
                        }))
                        .absolute()
                        .left(px(x) - noshape_ui::dimension_offset(compact) + self.ui.dim_box_offset.x)
                        .top(px(if compact { y - 13.0 } else { y - 30.0 }) + self.ui.dim_box_offset.y)
                        .map(|d| noshape_ui::dimension_box(d, compact))
                        .occlude()
                        // (The input's own Esc would put the committed text back first.)
                        .capture_action(cx.listener({
                            let st = st.clone();
                            move |this, _: &gpui_kit::component::input::Escape, window, cx| {
                                cx.stop_propagation();
                                this.dim_box_escape(cid, &st, window, cx);
                            }
                        }))
                        // ↑ / ↓ (Shift ×10, Ctrl ×0.1) and the wheel step the value.
                        .capture_key_down(cx.listener({
                            let st = st.clone();
                            move |this, e: &KeyDownEvent, window, cx| {
                                let k = &e.keystroke;
                                // (Esc: dim_box_escape.)
                                // The autofill list takes ↑ / ↓, Tab and Esc first.
                                if this.ui_ref().is_some_and(|u| u.dim_completion.is_some()) && !k.modifiers.modified() {
                                    match k.key.as_str() {
                                        "up" | "down" => {
                                            if let Some(c) = this.ui_mut().and_then(|u| u.dim_completion.as_mut()) {
                                                c.move_selection(if k.key == "up" { -1 } else { 1 });
                                            }
                                        }
                                        "tab" => this.accept_dim_completion(cid, None, window, cx),
                                        "escape" => this.dim_box_escape(cid, &st, window, cx),
                                        _ => return,
                                    }
                                    cx.stop_propagation();
                                    cx.notify();
                                    return;
                                }
                                if k.key == "escape" && !k.modifiers.modified() {
                                    cx.stop_propagation();
                                    this.dim_box_escape(cid, &st, window, cx);
                                    return;
                                }
                                if (k.key == "up" || k.key == "down") && !k.modifiers.alt {
                                    let mods = crate::quantity_field::StepMods { shift: k.modifiers.shift, ctrl: crate::quantity_field::step_ctrl(&k.modifiers) };
                                    if this.step_dimension(cid, &st, k.key == "up", mods, window, cx) {
                                        cx.stop_propagation();
                                    }
                                }
                            }
                        }))
                        .on_scroll_wheel(cx.listener({
                            let st = st.clone();
                            move |this, e: &ScrollWheelEvent, window, cx| {
                                if !st.read(cx).focus_handle(cx).is_focused(window) {
                                    return;
                                }
                                let dy = match e.delta {
                                    ScrollDelta::Lines(l) => l.y,
                                    ScrollDelta::Pixels(p) => f32::from(p.y),
                                };
                                if dy.abs() > 1e-6 {
                                    let mods = crate::quantity_field::StepMods { shift: e.modifiers.shift, ctrl: crate::quantity_field::step_ctrl(&e.modifiers) };
                                    this.step_dimension(cid, &st, dy > 0., mods, window, cx);
                                    cx.stop_propagation();
                                }
                            }
                        }))
                        .when(!compact, |b| b.child(
                            // `.dimension-dialog-drag { cursor: move }`: dragging it moves the box.
                            div()
                                .id("dim-box-drag")
                                .map(noshape_ui::dimension_grip)
                                .cursor(CursorStyle::Move)
                                .on_drag(DimBoxMove(Default::default()), |d, offset, _, cx| {
                                    *d.0.lock() = offset;
                                    cx.new(|_| DimBoxGhost)
                                })
                                .on_drag_move(cx.listener(|this, e: &DragMoveEvent<DimBoxMove>, _, cx| {
                                    let grab = *e.drag(cx).0.lock();
                                    let delta = e.event.position - grab - e.bounds.origin;
                                    this.ui.dim_box_offset += delta;
                                    cx.notify();
                                })),
                        ))
                        .child(
                            noshape_ui::dimension_row(compact, || div().w(noshape_ui::length::slot_sm()).flex().justify_center().child(crate::ui::glyph("ui-chevron-right", 12., crate::ui::fold_off_ink())))
                                // A press in the wrapper beside the field only leaves the box (live sk28-fillet-four-corners s21).
                                .when(compact, |r| r.child(div().w(noshape_ui::length::slot_sm()).h_full().on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.leave_dim_box(window, cx);
                                }))))
                                .child(div().relative().child(gpui_kit::base::input::input_frame(crate::quantity_field::invalid_field(
                                    div()
                                        .id("sk-dim-field")
                                        .debug_selector(|| "sk-dim-field".into())
                                        // Live sketch-edit-feel-1122: #1651B0 while focused, grey once the focus left.
                                        .map(|d| noshape_ui::dimension_field(d, box_focused, compact))
                                        // A press on the unfocused box takes it back, all selected.
                                        .capture_any_mouse_down(cx.listener({
                                            let st = st.clone();
                                            move |_, _: &MouseDownEvent, window, cx| {
                                                if st.read(cx).focus_handle(cx).is_focused(window) {
                                                    return;
                                                }
                                                cx.stop_propagation();
                                                st.update(cx, |s, cx| {
                                                    s.focus(window, cx);
                                                    s.select_all(window, cx);
                                                });
                                                cx.notify();
                                            }
                                        }))
                                        // Live sketch/141: right-aligned, ~13.33 px, ending 7 px from the field's edge.
                                        .child(Input::new(st).xsmall().appearance(false).text_size(noshape_ui::text_step(13.33)).text_align(TextAlign::Right).px(noshape_ui::field_side(4.)).h(noshape_ui::text_line(24.))),
                                    dim_invalid,
                                ))).children(completion))
                                .when(!compact, |r| r.child(
                                    div()
                                        .id("sk-dim-tol")
                                        // Live dom/dimension-input-box.txt: `parameter-state-toggle`,
                                        // the tolerance-precision icon (our redrawn `tolerance`) at opacity 0.5.
                                        .map(|d| noshape_ui::dimension_tool(d, allowed))
                                        .when(allowed, |d| {
                                            d.tooltip(crate::ui::tooltip("Tolerance and precision")).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                if let Some(ui) = this.ui_mut() {
                                                    ui.tol_open = if ui.tol_open == Some(cid) { None } else { Some(cid) };
                                                    ui.opts.remove("tol.upper");
                                                    ui.opts.remove("tol.lower");
                                                }
                                                cx.notify();
                                            }))
                                        })
                                        .child(crate::assets::icon("tolerance", 20., cx)),
                                )
                                .child(div().flex_1())
                                .child(
                                    div()
                                        .id("sk-dim-ok")
                                        // Live: pale green (disabled) while the field is invalid.
                                        .map(|d| noshape_ui::dimension_accept(d, dim_invalid, Icon::new(gpui_kit::component::IconName::Check).with_size(noshape_ui::glyph_step(16.)).text_color(noshape_ui::role::text_on_accent())))
                                        .on_click(cx.listener({
                                            let st = st.clone();
                                            move |this, _: &ClickEvent, window, cx| {
                                                let text = st.read(cx).value().to_string();
                                                this.commit_dimension(cid, &text, window, cx);
                                            }
                                        })),
                                )
                                .child(
                                    div()
                                        .id("sk-dim-cancel")
                                        // Its ✕ stays #bd3039 in dark (live dk-932), where a dialog's turns #ff6b6b.
                                        .map(|d| noshape_ui::dimension_cancel(d, crate::assets::icon("dim-cancel", 22., cx)))
                                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                            this.sketch_cancel(cx);
                                            window.focus(&this.focus, cx);
                                        })),
                                ))
                                .when(compact, |r| r.child(div().flex_1().h_full().on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.leave_dim_box(window, cx);
                                }))))
                        )
                        .into_any_element(),
                );
                if let Some(panel) = tol_panel.take() {
                    // Drawn last, over the constraint glyphs (live: glyphs sit
                    // under its popups; SKETCH-GLYPH-LAYOUT-LOST).
                    tol_popup = Some(div().absolute().left(px(x - noshape_ui::padded_side(70., noshape_ui::t().dimension.left))).top(px(y + 22.0)).child(panel).into_any_element());
                }
                continue;
            }
            if !gpui_labels {
                continue;
            }
            let (bg, fg) = dimension_label_colors(ed, cid, driving, other);
            // Centred on the value as laid out (live hm1217-dim-look).
            out.push(div().absolute().left(px(x - 150.0)).w(noshape_ui::length::pane()).top(px(y - 13.5)).flex().justify_center().child(
                div()
                    .id(SharedString::from(format!("dim-{}", cid.0)))
                    // Live sketch/24: 27 px high, centred on the value.
                    .h(noshape_ui::text_line(27.))
                    .px(noshape_ui::spaced(4.))
                    .flex()
                    .items_center()
                    .rounded(noshape_ui::corner(4.))
                    .when_some(bg, |d, bg| d.bg(bg))
                    // Configured dimensions have a gold outline (Onshape).
                    .when(is_configured, |d| d.border_1().border_color(configured_line()))
                    .text_size(noshape_ui::text_step(16.))
                    .text_color(fg)
                    .whitespace_nowrap()
                    .children(dim_label_parts(text, |color| marker_color(color, bg.is_some(), fg, other)))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        let h = *h && !this.labels_inert() && !this.placing_dimension();
                        if let Some(u) = this.ui_mut() {
                            u.label_hover = if h { Some(cid) } else { u.label_hover.filter(|c| *c != cid) };
                        }
                        if let Some(ed) = &mut this.sketch {
                            let new = if h { Some(cid) } else if ed.hover_constraint == Some(cid) { None } else { ed.hover_constraint };
                            if new != ed.hover_constraint {
                                ed.hover_constraint = new;
                                if new.is_some() {
                                    ed.hover = None;
                                    this.hover = None;
                                }
                                this.refresh_scene(false, cx);
                                cx.notify();
                            }
                        }
                    }))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                        // The sketch context menu led by the dimension's items
                        // (live, qa4 DIM-MENU; the viewport must not rotate).
                        cx.stop_propagation();
                        this.open_sketch_context_menu(ev.position, Some(cid), window, cx);
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                        // Not consumed: the viewport receives the press too and the
                        // editor turns it into a label drag / selection.
                        if this.labels_inert() {
                            return;
                        }
                        let additive = ev.modifiers.shift || ev.modifiers.control;
                        if ev.click_count >= 2 && driving {
                            if let Some(ed) = &mut this.sketch {
                                ed.pressed_label = Some((cid, additive, false));
                            }
                            this.open_dim_edit(cid, window, cx);
                        } else if let Some(ed) = &mut this.sketch {
                            ed.pressed_label = Some((cid, additive, true));
                        }
                    }))
                )
                .into_any_element(),
            );
        }

        // ---- bezier degree labels (double-click to change the degree)
        let degree_edit = self.ui_ref().and_then(|u| u.degree_edit.as_ref().map(|(e, st, _)| (*e, st.clone())));
        for e in data.sketch.entities() {
            let Some(deg) = data.sketch.bezier_degree(e.id) else { continue };
            let noshape_sketch::Geometry::BSpline { control, .. } = &e.geometry else { continue };
            let pts: Vec<DVec2> = control.iter().filter_map(|c| data.sketch.point(*c)).collect();
            let Some(mid) = pts.get(pts.len() / 2).copied() else { continue };
            let Some((x, y)) = project(mid) else { continue };
            let id = e.id;
            if let Some((ee, st)) = &degree_edit
                && *ee == id
            {
                let invalid = Self::typed_degree(st, cx).is_none();
                let button = |id: &'static str| div().id(id).ml(noshape_ui::spaced(4.)).size(noshape_ui::md(22.)).flex().items_center().justify_center().rounded(noshape_ui::field_corner(4.));
                out.push(
                    div()
                        .absolute()
                        .left(px(x + 10.0))
                        .top(px(y - 28.0))
                        .flex()
                        .items_center()
                        .p(noshape_ui::spaced(2.))
                        .rounded(px(noshape_ui::t().radius.popup))
                        .bg(noshape_ui::role::surface_panel())
                        .shadow(noshape_ui::menu_shadow())
                        .map(noshape_ui::page_popover)
                        .occlude()
                        .child(gpui_kit::base::input::input_frame(crate::quantity_field::invalid_field(div().id("bez-deg-field").w(noshape_ui::text_width(44.)).child(Input::new(st).xsmall().map(noshape_ui::kit_number)), invalid)))
                        .child(
                            button("bez-deg-ok")
                                .bg(noshape_ui::role::success_fill())
                                .map(noshape_ui::page_accept)
                                .rounded(noshape_ui::field_corner(4.))
                                .when(invalid, crate::ui::disabled_accept)
                                .when(!invalid, |d| d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.commit_degree(id, window, cx))))
                                .child(Icon::new(gpui_kit::component::IconName::Check).with_size(noshape_ui::glyph_step(16.)).text_color(noshape_ui::accept_ink(noshape_ui::role::text_on_accent()))),
                        )
                        .child(
                            button("bez-deg-cancel")
                                .bg(noshape_ui::role::surface_panel())
                                .border_1()
                                .border_color(noshape_ui::role::border_field())
                                .cursor_pointer()
                                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                                .map(noshape_ui::pane_button)
                                .child(crate::assets::icon("dim-cancel", 22., cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_degree_edit(window, cx))),
                        )
                        .into_any_element(),
                );
                continue;
            }
            out.push(
                div()
                    .id(SharedString::from(format!("bez-deg-{}", id.0)))
                    .absolute()
                    .left(px(x + 10.0))
                    .top(px(y - 24.0))
                    .px(noshape_ui::room(3.5))
                    .rounded(px(noshape_ui::t().radius.control))
                    .bg(with_alpha(noshape_ui::role::surface_raised(), 0.85))
                    .border_1()
                    .border_color(noshape_ui::role::border_subtle())
                    .text_size(noshape_ui::text_step(10.5))
                    .text_color(noshape_ui::role::text_primary())
                    .cursor_pointer()
                    .child(format!("Deg {deg}"))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        if ev.click_count >= 2 {
                            this.open_degree_edit(id, deg, window, cx);
                        }
                    }))
                    .into_any_element(),
            );
        }

        // ---- constraint glyphs
        // Live (audit 1969): Shift with Show constraints off shows only the
        // hovered entity's glyphs, as hover does anyway.
        let show_all = ed.show_constraints;
        let all = ed.constraint_glyphs(&data);
        // (A glyph of the row hovered keeps the whole row, live2 feel-1417.)
        let row_hovered = |e: noshape_sketch::EntityId| all.iter().any(|g| g.entity == e && ed.hover_constraint == Some(g.constraint));
        let now = cx.background_executor().now();
        let recent: Vec<noshape_sketch::EntityId> = self
            .ui
            .glyph_linger
            .iter()
            .filter(|(_, t)| now.saturating_duration_since(*t) < GLYPH_LINGER)
            .map(|(e, _)| *e)
            .chain(ed.glyph_entity.map(|(e, _)| e).filter(|e| row_hovered(*e)))
            .collect();
        // Hover badges with no tool only; a tool active leaves the band alone (live sketch/11, behaviours "qa walk 3" 9).
        let recent = if ed.tool == Tool::Select { recent } else { Vec::new() };
        // Show constraints off, a selected line's or arc's tile row shows only while it is hovered; a Shift click on a line
        // keeps its row at rest until something else is hovered, a plain click hides it while the pointer stays on it
        // (live2 hm1217-recttile a1-a3, d, recttile2-q3, an arc's too: hm1222-glyphrow2).
        let line_or_arc = |e: noshape_sketch::EntityId| !show_all && matches!(data.sketch.curve(e), Some(noshape_sketch::Curve2::Line { .. } | noshape_sketch::Curve2::Arc { .. }));
        if let Some((e, shift)) = self.ui.tile_row_click
            && (ed.tool != Tool::Select || ed.hover_constraint.is_some() || ed.hover.is_some_and(|h| h != e) || (!shift && ed.hover != Some(e)))
        {
            self.ui.tile_row_click = None;
            if !shift {
                self.ui.glyph_linger.retain(|(x, _)| *x != e);
            }
        }
        let held_row = self.ui.tile_row_click.filter(|(e, shift)| *shift && line_or_arc(*e)).map(|(e, _)| e);
        let hidden_row = self.ui.tile_row_click.filter(|(e, shift)| !*shift && line_or_arc(*e)).map(|(e, _)| e);
        let recent: Vec<_> = recent.into_iter().filter(|e| Some(*e) != hidden_row).collect();
        // A point's row shows once it has been hovered [`POINT_PASS`]: one passed over leaves none for the pointer to run
        // into (qa hovsk3 s354: a corner lit by the walk's first move put its row on line 1's middle; live2
        // hm1219-hovcomb354 a: no row but line 1's).
        let passing = self.ui.hover_began.is_some_and(|(e, t)| ed.hover == Some(e) && now.saturating_duration_since(t) < POINT_PASS && data.sketch.kind(e) == Some(noshape_sketch::EntityKind::Point));
        let hovered = ed.hover.filter(|h| ed.tool == Tool::Select && Some(*h) != hidden_row && !passing && !self.ui.letter_hover);
        // (Offset's picked curves stay selected but show no badges: live none under the picked line, qa
        // FEEL-OFFSET-PREVIEW-LOOK.)
        let badged: Vec<noshape_sketch::EntityId> = if ed.offset_pending.is_some() {
            Vec::new()
        } else {
            ed.selection.iter().copied().filter(|e| !line_or_arc(*e)).chain(held_row).collect()
        };
        let all = if show_all {
            // Each constraint once, on its first entity (live constraint-glyphs-1209), but for the copies live draws there too.
            all.into_iter().filter(|g| !g.copy || g.inert).collect()
        } else {
            let focus: Vec<noshape_sketch::EntityId> = hovered.into_iter().chain(recent.iter().copied()).chain(badged.iter().copied()).collect();
            ed.focus_glyphs(&data, all, &focus)
        };
        // None while geometry is dragged, Show constraints on or not (live fc-1120 (2): back on release).
        let dragging = ed.geometry_dragging();
        let glyphs: Vec<_> = all
            .into_iter()
            .filter(|_| !dragging)
            .filter(|g| {
                // A used entity's own use glyph always (live sketch-tools-1123 use-convert: one at a used edge's middle,
                // none at its ends).
                show_all
                    || crate::sketch_mode::use_glyph_entity(g.constraint) == Some(g.entity)
                    || hovered == Some(g.entity)
                    || recent.contains(&g.entity)
                    || badged.contains(&g.entity)
                    || ed.selected_constraints.contains(&g.constraint)
                    || ed.hover_constraint == Some(g.constraint)
            })
            .collect();
        // Glyphs per entity laid out next to it (dragged ones aside).
        // Show constraints off, a used curve's own use glyph sits centred on its middle (live sketch-tools-1123
        // use-convert: 10 x 8 on the edge), out of its row.
        let on_curve = |g: &crate::sketch_mode::GlyphInfo| !show_all && !g.on_point && crate::sketch_mode::use_glyph_entity(g.constraint) == Some(g.entity);
        let tied = if show_all { crate::sketch_mode::tied_points(&data.sketch) } else { HashMap::new() };
        let row_of = |g: &crate::sketch_mode::GlyphInfo| tied.get(&g.entity).filter(|_| g.on_point).unwrap_or(&g.entity).0;
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for g in glyphs.iter().filter(|g| g.offset.is_none() && !on_curve(g)) {
            *counts.entry(row_of(g)).or_default() += 1;
        }
        // A line's side for its glyphs (screen unit normal): below a
        // horizontal line, right of a vertical one (live, behaviours "skasm
        // (2026-10-28) rectangle glyphs and vertical dimension text"; the
        // value-box dimension takes the left).
        let line_side = |e: noshape_sketch::EntityId| -> Option<(f32, f32)> {
            let noshape_sketch::Curve2::Line { a, b } = data.sketch.curve(e)? else { return None };
            let ((ax, ay), (bx, by)) = (project(a)?, project(b)?);
            let (dx, dy) = (bx - ax, by - ay);
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-3 {
                return None;
            }
            let (nx, ny) = (-dy / len, dx / len);
            Some(if ny < -1e-3 || (ny.abs() <= 1e-3 && nx < 0.0) { (-nx, -ny) } else { (nx, ny) })
        };
        // Show constraints on, a line's tile is on the right of the line as drawn (live2 hm1218-glyphs: drawn +x in a view
        // whose x runs leftward, above it; te150h-c7-glyphs: below a line drawn rightward, right of one drawn upward).
        let line_right = |e: noshape_sketch::EntityId| -> Option<(f32, f32)> {
            let noshape_sketch::Curve2::Line { a, b } = data.sketch.curve(e)? else { return None };
            let ((ax, ay), (bx, by)) = (project(a)?, project(b)?);
            let (dx, dy) = (bx - ax, by - ay);
            let len = (dx * dx + dy * dy).sqrt();
            (len >= 1e-3).then(|| (-dy / len, dx / len))
        };
        // (A slot's cap is the first of two Tangents, to its sides.)
        let mut cap_tangents: HashMap<noshape_sketch::EntityId, usize> = HashMap::new();
        for c in data.sketch.constraints().filter(|_| show_all) {
            if let noshape_sketch::ConstraintKind::Tangent { a, .. } = c.kind {
                *cap_tangents.entry(a).or_default() += 1;
            }
        }
        let mut per_entity: HashMap<u32, usize> = HashMap::new();
        let mut boxes = Vec::new();
        // Selected points' rows in the order they were picked: a later one whose spot is taken moves (below).
        let mut glyphs = glyphs;
        glyphs.sort_by_key(|g| if g.on_point { ed.selection.iter().position(|e| *e == g.entity).unwrap_or(usize::MAX) } else { usize::MAX });
        let mut point_rows: Vec<(f32, f32, f32)> = Vec::new();
        let mut row_pointers = std::mem::take(&mut self.ui.point_row_pointers);
        row_pointers.retain(|e, _| glyphs.iter().any(|g| g.on_point && g.entity == *e));
        let mut row_slots = std::mem::take(&mut self.ui.circle_row_slots);
        row_slots.retain(|e, _| glyphs.iter().any(|g| g.entity == *e));
        let mut row_left: HashMap<u32, (f32, f32)> = HashMap::new();
        for g in glyphs {
            // Dragged glyphs sit centered on their stored offset. Live
            // (sketch/28; SKETCH-GLYPH-LAYOUT-LOST, 45690459 re-applied):
            // 20 px white boxes 22 px apart; a line's row is centred 20.5 px
            // off its midpoint, a point's glyphs (Show constraints on) sit up-left of it with a leader.
            let mut leader = false;
            let mut hang = false;
            let mut side_leader = false;
            let (x, y, dx, dy) = match g.offset {
                Some(o) => {
                    let Some((x, y)) = project(g.anchor + o) else { continue };
                    (x, y, -9.0, -9.0)
                }
                None if on_curve(&g) => {
                    let Some((x, y)) = project(g.anchor) else { continue };
                    (x, y, -10.0, -10.0)
                }
                None => {
                    // A hovered line's row (Show constraints off) at the pointer's spot on it.
                    let hover_row = !show_all && !g.on_point && (!ed.selection.contains(&g.entity) || line_or_arc(g.entity)) && (hovered == Some(g.entity) || recent.contains(&g.entity) || held_row == Some(g.entity) || !ed.selected_constraints.contains(&g.constraint));
                    let at = match (self.ui.glyph_row_places.get(&g.entity), data.sketch.curve(g.entity)) {
                        (Some(&p), Some(noshape_sketch::Curve2::Line { a, b })) if hover_row && (b - a).length_squared() > 0.0 => a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0),
                        (Some(&p), Some(noshape_sketch::Curve2::Arc { .. })) if hover_row => p,
                        _ => g.anchor,
                    };
                    let arc_row = hover_row && matches!(data.sketch.curve(g.entity), Some(noshape_sketch::Curve2::Arc { .. }));
                    let Some((x, y)) = project(at) else { continue };
                    let k = per_entity.entry(row_of(&g)).or_default();
                    let n = counts.get(&row_of(&g)).copied().unwrap_or(1) as f32;
                    let kf = *k as f32;
                    *k += 1;
                    if g.on_point && !show_all {
                        // Show constraints off: the row centred ~38.5 px from the point, at right angles to the line
                        // to the pointer, on its upper side (live glyph-taken-1125 gl5: 17 points, pointer parked at
                        // (1700, 950), within 5°); the pointer on the point, straight above (+4, -40).
                        // Its spot taken by an earlier selected point's row (6 px apart or less), the row goes left
                        // of the point, its last glyph centred at (-40, -12) (live glyph-taken-1125: past the first).
                        let (left, top) = *row_left.entry(g.entity.0).or_insert_with(|| {
                            let w = 22.0 * n - 2.0;
                            // (Turned from the pointer where the row appeared, and put while it shows: user 12-17 Sketch 4,
                            // the circle centre's Concentric glyph ran round it with the pointer and could not be clicked.)
                            let pointer = (*row_pointers.entry(g.entity).or_insert(ed.cursor)).and_then(&project);
                            let (cx, cy) = point_glyph_spot(pointer.map(|(px, py)| (px - x, py - y)));
                            let (l, t) = (cx - w / 2.0, cy - 10.0);
                            let taken = point_rows.iter().any(|&(rl, rr, rt)| (y + t - rt).abs() < 20.0 && x + l < rr + 6.0 && x + l + w > rl - 6.0);
                            let (l, t) = if taken { (-50.0 - 22.0 * (n - 1.0), -22.0) } else { (l, t) };
                            point_rows.push((x + l, x + l + w, y + t));
                            (l, t)
                        });
                        (x, y, left + 22.0 * kf, top)
                    } else if g.on_point {
                        // Show constraints on: one strip of 20 px icons, 22 px apart, centred 17 px up-left of the
                        // point, 5 px further for each icon past the first, wherever other tiles are (live
                        // glyph-tiles-1208, constraint-glyphs-1209: leaderOffset 0.8536 one icon, 1.1036 two, 1.3536 three).
                        leader = true;
                        let c = -17.0 - 5.0 * (n - 1.0);
                        (x, y, c - 10.0 - 11.0 * (n - 1.0) + 22.0 * kf, c - 10.0)
                    } else if let Some((nx, ny)) = line_side(g.entity) {
                        // Shown only because its line is (or just was)
                        // hovered (Show constraints off): the row sits ~40 px
                        // on the other side, above a horizontal line (live 1938).
                        // (A row shown for its hovered line keeps its place when one of its glyphs is selected.)
                        let hover_only = !show_all && (!ed.selection.contains(&g.entity) || line_or_arc(g.entity)) && (ed.hover == Some(g.entity) || recent.contains(&g.entity) || held_row == Some(g.entity) || !ed.selected_constraints.contains(&g.constraint));
                        // (Live te150h-c7-glyphs still, te151-trim-end-hover trim.)
                        let off = if hover_only { -39.0 } else { row_off(n, nx, ny) };
                        // Walked onto, a level or upright line's row goes beside the pointer's last move: down onto it
                        // left, up right, along it above (live2 hm1222-glyphrow; an upright one hm1217-recttile2-r s45;
                        // a slanted one's and a jump's aren't settled).
                        let step = self.ui.glyph_row_moves.get(&g.entity).copied().unwrap_or_default();
                        let walked = walked_row_spot(step, 39.0, 0.0).filter(|_| hover_only && nx.abs().min(ny.abs()) < 0.02);
                        let at = walked.zip(self.ui.glyph_row_places.get(&g.entity).copied().and_then(&project));
                        if let Some(((tx, ty), (px, py))) = at {
                            let first = if tx < -11.0 { tx - 22.0 * (n - 1.0) } else if tx < 11.0 { tx - 11.0 * (n - 1.0) } else { tx };
                            (px, py, first - 10.0 + 22.0 * kf, ty - 10.0)
                        } else {
                            let (nx, ny) = if hover_only { (nx, ny) } else { line_right(g.entity).unwrap_or((nx, ny)) };
                            (x + nx * off, y + ny * off, -10.0 - 11.0 * (n - 1.0) + 22.0 * kf, -9.0)
                        }
                    } else if arc_row {
                        // A hovered arc's row (Show constraints off), from the pointer where the hover began.
                        let (tx, ty) = arc_row_spot(self.ui.glyph_row_moves.get(&g.entity).copied().unwrap_or_default());
                        let first = if tx < -11.0 { tx - 22.0 * (n - 1.0) } else if tx < 11.0 { tx - 11.0 * (n - 1.0) } else { tx };
                        (x, y, first - 10.0 + 22.0 * kf, ty - 10.0)
                    } else if g.icon == "flow" {
                        // Live 1716: below the curve on a short grey leader.
                        hang = true;
                        (x, y, -10.0 + 22.0 * kf, 14.0)
                    } else if let (true, Some(noshape_sketch::Curve2::Circle { .. }), Some(&p)) = (hover_row, data.sketch.curve(g.entity), self.ui.glyph_row_places.get(&g.entity)) {
                        // A hovered circle's row (Show constraints off): its glyph nearest the pointer ~40 px off the
                        // pointer's last move on its screen-up side, 3 px back along it; after a jump, straight above
                        // (live2 hm1216-goff-place: 11 walked shows, 35-42 px across, -20..+9 along).
                        let Some((px, py)) = project(p) else { continue };
                        let (tx, ty) = circle_row_spot(self.ui.glyph_row_moves.get(&g.entity).copied().unwrap_or_default());
                        let first = if tx < -11.0 { tx - 22.0 * (n - 1.0) } else { tx };
                        (px, py, first - 10.0 + 22.0 * kf, ty - 10.0)
                    } else if matches!(data.sketch.curve(g.entity), Some(noshape_sketch::Curve2::Circle { .. })) {
                        // A circle's row: left of it at its centre's height on a grey leader, its last glyph centred 19 px out
                        // from the rim, the others 22 px further each, at any zoom (live2 hm1216-gconc, -gon-zd, Show constraints
                        // on: Concentric then Equal centred 41-42 and 18-20 px out; one alone 18 to 20: cg573-place-curves,
                        // sk546-drag-equal-circles-rim). A glyph gone, the row keeps its start (hm1216-gsel: Concentric deleted,
                        // Equal moves into its slot).
                        let slots = row_slots.entry(g.entity).or_insert(n);
                        *slots = slots.max(n);
                        side_leader = kf == 0.0;
                        (x, y, -29.0 - 22.0 * (*slots - 1.0) + 22.0 * kf, -9.0)
                    } else if let (true, Some(noshape_sketch::Curve2::Arc { center, .. })) = (show_all, data.sketch.curve(g.entity)) {
                        // Show constraints on, an arc's row stands out from its middle along the radius.
                        let Some((ox, oy)) = project(center) else { continue };
                        let (ux, uy) = (x - ox, y - oy);
                        let len = (ux * ux + uy * uy).sqrt().max(1e-3);
                        // (A slot's cap has its row on the inside: live2 hm1225-slottiles2.)
                        let (ux, uy) = (ux / len, uy / len);
                        let off = if cap_tangents.get(&g.entity) == Some(&2) { -row_off(n, ux, uy) } else { row_off(n, ux, uy) };
                        // (10 px a tile left of there, the tiles 22 px apart: hm1230-sk-flangetiles, rows of five and of two.)
                        (x + ux * off, y + uy * off, -10.0 * n + 22.0 * kf, -10.0)
                    } else {
                        (x, y, 6.0 + 22.0 * kf, 6.0)
                    }
                }
            };
            // On whole pixels, as drawn, so its margin is measured from what is seen (live te150-trim-middle,
            // te150e-t7: a line's tile at its float place floored across, one lower).
            let (bx, by) = ((x + dx).floor(), (y + dy).floor());
            if hang {
                out.push(div().absolute().left(px(x)).top(px(y)).w(noshape_ui::hairline()).h(px(HANGING_LEADER)).bg(leader_ink()).into_any_element());
            }
            if side_leader {
                out.push(div().absolute().left(px(x - SIDE_LEADER)).top(px(y.floor())).w(px(SIDE_LEADER)).h(noshape_ui::hairline()).bg(leader_ink()).into_any_element());
            }
            if leader {
                // Live: a 1 px #a8b2bb line from the box's corner to the point.
                out.push(
                    canvas(
                        |_, _, _| {},
                        |b, _, window, _| {
                            let mut pb = PathBuilder::stroke(noshape_ui::hairline());
                            pb.move_to(b.origin);
                            // (In the new look it ends short of the point's dot.)
                            let short = if view_look::new_look() { px(crate::theme::view().sketch_mark.dot * 0.5) } else { px(0.) };
                            pb.line_to(b.origin + point(b.size.width - short, b.size.height - short));
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, leader_ink());
                            }
                        },
                    )
                    .absolute()
                    .left(px(x - CORNER_LEADER.0))
                    .top(px(y - CORNER_LEADER.1))
                    .w(px(CORNER_LEADER.0))
                    .h(px(CORNER_LEADER.1))
                    .into_any_element(),
                );
            }
            let ring = on_curve(&g);
            let cid = g.constraint;
            let gent = g.entity;
            // Outside Use a used curve's own glyph is only drawn: a press on it takes the curve (live sketch-used-click-line
            // s81: a click on a used line's middle selects the line; ui-parity maker-*: Offset, Select, Dimension there).
            if ring && ed.tool != Tool::Use {
                out.push(
                    div()
                        .absolute()
                        .left(px(bx))
                        .top(px(by))
                        .size(noshape_ui::length::glyph_xl())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(used_mark(None))
                        .into_any_element(),
                );
                continue;
            }
            // A point's tile with Show constraints on is hit where it stands, between pixels (live2 hm1219-pointpick-glyph
            // s192, s280: the pointer 3.6 px right of the concentric and midpoint tiles at x .4 and .2 lit them).
            if leader {
                boxes.push((cid, gent, x + dx, y + dy));
            } else {
                boxes.push((cid, gent, bx, by));
            }
            let selected = ed.selected_constraints.contains(&cid);
            let hovered = ed.hover_constraint == Some(cid);
            // (Red whether or not Show errors is ticked: live errors-1118's Sketch HV, unticked.)
            let conflict = ed.conflicting.contains(&cid);
            let look = view_look::tile(conflict, g.external, selected, hovered);
            out.push(
                // (Named for the ui-script's `constraint_glyph` target.)
                crate::ui_script::mark(div(), || format!("glyph:{}:{}", g.icon, cid.0))
                    .id(SharedString::from(format!("glyph-{}-{}", cid.0, g.entity.0)))
                    .debug_selector(move || format!("glyph-{}-{}", cid.0, gent.0))
                    // Lit to 14.5 px from the tile's centre, 4.5 px past its edge, and once lit held to 15.5 (live2
                    // sktools-1118, ev1215-zprobe-perp-c): a clear margin round the tile takes the hover and the clicks.
                    .absolute()
                    .left(px(bx - GLYPH_MARGIN))
                    .top(px(by - GLYPH_MARGIN))
                    .w(px(GLYPH_TILE + 2. * GLYPH_MARGIN - if hovered { 0. } else { 1. }))
                    .h(px(GLYPH_TILE + 2. * GLYPH_MARGIN))
                    .pl(px(GLYPH_MARGIN))
                    .pt(px(GLYPH_MARGIN))
                    .cursor_pointer()
                    // Live sketch/28: plain 20 px boxes, 18 px icons. A used curve's own glyph on its middle: a 9 px black
                    // ring round white, hovered a 12 px #ffc685 disc (live sketch-tools-1123 use-1-edge-done,
                    // use-3-hover-used-edge).
                    .child(
                        div()
                            .id(SharedString::from(format!("glyph-tile-{}-{}", cid.0, g.entity.0)))
                            .size(noshape_ui::length::glyph_xl())
                            .flex()
                            .items_center()
                            .justify_center()
                            .map(|t| match (ring, hovered || selected) {
                                (false, lit) => t.map(|t| tile_box(t, &look)).child(tile_icon(g.icon, &look, !lit && !conflict, cx)),
                                (true, false) => t.child(used_mark(None)),
                                (true, true) => {
                                    let label = &crate::theme::view().sketch_label;
                                    t.child(used_mark(Some(if selected { label.used_selected } else { label.used_hover })))
                                }
                            })
                            // On the tile itself the glyph takes back a hover its clear margin gave way.
                            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                                if *h {
                                    this.ui.glyph_tile = Some(cid);
                                } else if this.ui.glyph_tile == Some(cid) {
                                    this.ui.glyph_tile = None;
                                }
                                if *h
                                    && this.ui.glyph_yielded.take().is_some()
                                    && let Some(ed) = &mut this.sketch
                                {
                                    ed.hover_constraint = Some(cid);
                                    this.hover = None;
                                    this.refresh_scene(false, cx);
                                    cx.notify();
                                }
                            })),
                    )
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        this.ui.glyph_yielded = None;
                        // Off a glyph of a lingering row: the row lingers again (to reach its next glyph).
                        let lingering = this.sketch.as_ref().is_some_and(|ed| ed.glyph_entity.is_some_and(|(e, _)| e == gent)) || this.ui.glyph_linger.iter().any(|(e, _)| *e == gent);
                        if !*h && lingering {
                            this.linger_glyphs(gent, cx);
                        }
                        // Entered on its clear margin over the open sketch's entity (picked on this move): that keeps the hover.
                        if *h && this.ui.glyph_tile != Some(cid) && this.glyph_yields_to(cid, this.ui.sketch_gpu_hover.and_then(|(_, id)| id), cx) {
                            this.ui.glyph_yielded = Some(cid);
                            return;
                        }
                        if let Some(ed) = &mut this.sketch {
                            let new = if *h { Some(cid) } else if ed.hover_constraint == Some(cid) { None } else { ed.hover_constraint };
                            if new != ed.hover_constraint {
                                ed.hover_constraint = new;
                                if new.is_some() {
                                    this.hover = None;
                                }
                                this.refresh_scene(false, cx);
                                cx.notify();
                            }
                        }
                    }))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                        // Live (qa4 round 5 s5 driven dims (3), GLYPH-MENU): a
                        // constraint glyph's menu is the sketch menu, its
                        // delete reading "Delete sketch entity".
                        if !this.right_press_on_tile(ev.position, bx, by, cx) {
                            this.light_behind_glyph(cid, window, cx);
                            return;
                        }
                        cx.stop_propagation();
                        this.open_sketch_context_menu(ev.position, Some(cid), window, cx);
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                        // Drag to move the glyph, click to select its constraint (unless its margin gave the entity under it the hover).
                        // A dimension being placed takes the tile and its margin where the press is, not one lit on the way (Show
                        // constraints on: live sf468-fillet-then-dims, 31 px off the line and 1 px under its tile no dimension;
                        // live2 ev1214-probe-dim-cutoff-showcons-t1, 35 px off and 5 px under it one).
                        let off_margin = this.sketch.as_ref().is_some_and(|ed| ed.placing_dimension()) && {
                            let o = this.viewport.read(cx).origin();
                            let at = DVec2::new(f64::from(f32::from(ev.position.x - o.x)), f64::from(f32::from(ev.position.y - o.y)));
                            this.glyph_margin_under(at, None) != Some(cid)
                        };
                        let lit = this.ui.glyph_tile == Some(cid) || (!off_margin && this.sketch.as_ref().is_some_and(|ed| ed.hover_constraint == Some(cid)));
                        // In Use a used curve's own glyph leaves the press to Use (live2 hm1219-sktools3-use s70).
                        let use_ring = ring && this.sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Use);
                        if this.ui.glyph_yielded == Some(cid) || !lit || use_ring {
                            return;
                        }
                        if let Some(ed) = &mut this.sketch {
                            ed.pressed_glyph = Some((cid, gent, ev.modifiers.shift || ev.modifiers.control));
                        }
                    }))
                    .into_any_element(),
            );
        }
        self.ui.glyph_boxes = boxes;
        self.ui.point_row_pointers = row_pointers;
        self.ui.circle_row_slots = row_slots;
        let ink_of = |text: Value, at: DVec2, c: noshape_theme::Color| crate::theme::rgba(self.text_ink(text, frame.to_world(at), c, cx));

        // ---- pattern glyphs (right-click: Edit pattern). Live (behaviours
        // "icons2 … sketch Linear pattern", sketch/2222): the glyph left of the
        // seed, a plain 20 px box like the constraint glyphs; hovering it
        // lights the whole pattern (`SketchEditor::hover_pattern`).
        // (A polygon's sides are a circular pattern in the model, with no glyph of their own.)
        for pat in data.patterns.iter().filter(|p| !p.polygon) {
            let ents: Vec<noshape_sketch::EntityId> = pat.instances.iter().flatten().map(|e| noshape_sketch::EntityId(*e)).filter(|e| data.sketch.kind(*e).is_some_and(|k| k != noshape_sketch::EntityKind::Point)).collect();
            let pid = pat.id;
            let glyph_hovered = ed.hover_pattern == Some(pid);
            let tile = view_look::tile(false, false, false, glyph_hovered);
            let hovered = glyph_hovered || ed.hover.is_some_and(|h| ents.contains(&h) || pat.seeds.contains(&h.0));
            if !(show_all || hovered) {
                continue;
            }
            // The seed's on-screen extent: the glyph sits left of it.
            let seed_px: Vec<(f32, f32)> = pat
                .seeds
                .iter()
                .map(|e| noshape_sketch::EntityId(*e))
                .flat_map(|e| if data.sketch.kind(e) == Some(noshape_sketch::EntityKind::Point) { data.sketch.point(e).into_iter().collect() } else { data.sketch.tessellate(e, ed.world_per_px * 2.0) })
                .filter_map(&project)
                .collect();
            if seed_px.is_empty() {
                continue;
            }
            let left = seed_px.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
            let (top, bottom) = seed_px.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p.1), b.max(p.1)));
            let (x, y) = (left - 6.0 - 20.0, (top + bottom) * 0.5 - 10.0);
            let icon = if pat.circular { "sketch-circular-pattern" } else { "sketch-linear-pattern" };
            out.push(
                div()
                    .id(SharedString::from(format!("pattern-glyph-{pid}")))
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .size(noshape_ui::length::glyph_xl())
                    .flex()
                    .items_center()
                    .justify_center()
                    .map(|t| tile_box(t, &tile))
                    .cursor_pointer()
                    .child(tile_icon(icon, &tile, !glyph_hovered, cx))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        if let Some(ed) = &mut this.sketch {
                            let new = if *h { Some(pid) } else if ed.hover_pattern == Some(pid) { None } else { ed.hover_pattern };
                            if new != ed.hover_pattern {
                                ed.hover_pattern = new;
                                if new.is_some() {
                                    this.hover = None;
                                }
                                this.refresh_scene(false, cx);
                                cx.notify();
                            }
                        }
                    }))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        if let Some(ui) = this.ui_mut() {
                            ui.pattern_menu = Some((pid, x + 6.0, y + 28.0));
                        }
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }

        out.append(&mut on_top);

        // ---- inference icon next to the cursor
        // (By the pointer, not the snapped point: live2's combo crops, centred on the pointer, keep the glyphs in place
        // while the point holds still.)
        let snapping = ed.tool.draws() && ed.shown_inference().is_some() || ed.dragged_point().is_some();
        if snapping
            && let Some(at) = ed.cursor.or(ed.inference.as_ref().map(|i| i.position))
            && let Some((x, y)) = project(at)
            && let icons = ed.snap_icons()
            && !icons.is_empty()
        {
            // A point on a curve alone: live's 20 x 16 #A4B2BA badge at +19 / +24 from the pointer (live2 psui-q-1211 2b).
            let on_curve = icons == ["on-curve"];
            let (x, y) = if on_curve { (vp.pointer_position().x as f32, vp.pointer_position().y as f32) } else { (x, y) };
            let (dx, dy) = if on_curve { (19.0, 24.0) } else { crate::sketch_mode::glyph_offset(icons.len()) };
            let label = &crate::theme::view().sketch_label;
            // Live (sketch/51, 52; part-studio/1032; feel/drift-1120 sk crops): the constraint icon in `#333` on a 20 px
            // box of 40 % white (unseen on the white plane), centred 30 px right of and below the pointer (at 18 px
            // our icons give live's 14 px horizontal bar and 16 px perpendicular base).
            out.push(
                h_flex()
                    .debug_selector(|| "snap-glyphs".into())
                    .absolute()
                    .left(px(x + dx))
                    .top(px(y + dy))
                    .gap(noshape_ui::room(1.75))
                    .children(icons.into_iter().map(|i| {
                        let cell = div().w(noshape_ui::length::slot_sm()).bg(crate::theme::rgba(label.snap)).flex().justify_center();
                        match i {
                            "on-curve" => cell.h(noshape_ui::text_line(16.)).bg(crate::theme::rgba(label.badge)).items_start().pt(noshape_ui::spaced(3.)).child(on_curve_badge()),
                            "midpoint-bar" => cell.h(noshape_ui::xs(20.)).items_center().child(on_curve_badge()),
                            _ => cell.h(noshape_ui::xs(20.)).items_center().child(icon_px(i, 18.0, crate::theme::rgba(label.snap_ink))),
                        }
                    }))
                    .into_any_element(),
            );
        }

        // ---- on-the-fly dimension boxes of the geometry just created
        let otf_input = self.ui_ref().and_then(|u| u.otf_input.as_ref().map(|(st, _)| st.clone()));
        let otf_error = self.ui_ref().and_then(|u| u.otf_error.clone());
        let otf_labels = ed.otf_labels(&data, &units);
        // A line's length box lies in the sketch plane (`otf_box_in_plane`).
        let in_plane_box = ed.otf_active_in_plane(&data);
        let rho_box = ed.otf.as_ref().is_some_and(|o| matches!(o.fields.first().map(|f| &f.kind), Some(noshape_sketch::ConstraintKind::Rho { .. })));
        for (i, (pos, value, active)) in ed.otf_boxes(&data, &units).into_iter().enumerate() {
            let value = otf_labels.get(i).cloned().unwrap_or(value);
            let Some((x, y)) = project(pos) else { continue };
            if active && let Some(st) = &otf_input {
                // Live value-box-look-1123 "Bare box": a 102 × 28 white frame, 1 px #1651B0 all round, shadow 0 1px 3px
                // rgba(0,0,0,.2); inside, the 100 × 26 transparent input, 13.33 px right-aligned, padding 3 at the sides,
                // underlined 2 px blue while focused (1 px grey once blurred). Invalid after an Enter: pink, a 1 px red
                // row over the grey bottom border, its hover saying why (right of the frame) until the next Enter.
                let focused = st.read(cx).focus_handle(cx).is_focused(window);
                let invalid = otf_error.is_some();
                let line = if invalid { noshape_ui::role::danger_fill() } else { noshape_ui::role::accent_fill() };
                let floating = noshape_ui::floating();
                let field = div()
                    .relative()
                    .w(px(noshape_ui::value_width(100.)))
                    .h(noshape_ui::text_line(if rho_box { 24. } else { 26. }))
                    .when(!floating, |d| d.border_b_1())
                    .border_color(if focused && !invalid { line } else { noshape_ui::role::border_subtle() })
                    .when(invalid, |d| d.bg(noshape_ui::role::danger_soft()))
                    .child(Input::new(st).xsmall().appearance(false).text_size(noshape_ui::text_step(13.33)).text_align(TextAlign::Right).px(noshape_ui::field_side(3.)).h(noshape_ui::text_line(if rho_box { 23. } else { 25. })))
                    .when(!floating && (focused || invalid), |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::hairline()).bg(line)));
                // A conic's Rho opens in a dimension's panel without its chevron and tolerance (live
                // hm1219-sktools3-conic click-control: 159 × 47 px, its left 90 px left of the label, its top 13 above).
                let standing = crate::ui::CardPlace::default();
                let handle = |bar: Stateful<Div>| {
                    let view = cx.entity();
                    crate::ui::card_handle("sketch-rho-box", bar.debug_selector(|| "sketch-otf-grip".into()), &standing, move |m, _, cx| view.update(cx, |this, cx| {
                        this.ui.otf_box_offset += m.by;
                        cx.notify();
                    }))
                };
                let moved = self.ui.otf_box_offset;
                let frame = if rho_box && floating {
                    let commit = st.clone();
                    div()
                        .id("sketch-otf-box")
                        .debug_selector(|| "sketch-otf-box".into())
                        .absolute()
                        .left(px(x - noshape_ui::value_width(172.) / 2.) + moved.x)
                        .top(px(y - 26.0) + moved.y)
                        .map(|d| noshape_ui::dimension_box(d, false))
                        .w(px(noshape_ui::value_width(172.)))
                        .occlude()
                        .child(handle(noshape_ui::dimension_grip(div().id("sketch-otf-grip"))))
                        .child(crate::ui::card_probe(&standing))
                        .child(
                            noshape_ui::dimension_row(false, div)
                                .child(crate::quantity_field::invalid_field(noshape_ui::dimension_field(div().id("sketch-otf-field"), focused, false).child(field), invalid))
                                .child(
                                    noshape_ui::dimension_accept(div().id("sketch-otf-ok").debug_selector(|| "sketch-otf-ok".into()), invalid, div())
                                        .ml(px(noshape_ui::t().space.sm))
                                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                            let text = commit.read(cx).value().to_string();
                                            this.commit_otf_input(&text, window, cx);
                                        })),
                                )
                                .child(
                                    noshape_ui::dimension_cancel(div().id("sketch-otf-cancel").debug_selector(|| "sketch-otf-cancel".into()), div())
                                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_otf(window, cx))),
                                ),
                        )
                } else if rho_box {
                    let (edge, white) = (crate::theme::rgba(crate::theme::view().sketch_label.slider_edge), noshape_ui::role::surface_panel());
                    let commit = st.clone();
                    div()
                        .id("sketch-otf-box")
                        .debug_selector(|| "sketch-otf-box".into())
                        .absolute()
                        .left(px(x - 90.0) + moved.x)
                        .top(px(y - 13.0) + moved.y)
                        .w(noshape_ui::text_width(159.))
                        .occlude()
                        .child(crate::ui::card_probe(&standing))
                        .child(handle(div().id("sketch-otf-grip").h(noshape_ui::text_line(13.)).flex().items_center().justify_center().bg(white).border_1().border_color(edge).text_size(noshape_ui::text_step(9.33)).text_color(noshape_ui::role::text_primary()).child("◻◻◻")))
                        .child(
                            h_flex()
                                .h(noshape_ui::md(34.))
                                .items_start()
                                .bg(white)
                                .border_1()
                                .border_t_0()
                                .border_color(edge)
                                .shadow(noshape_ui::menu_shadow())
                                .child(div().mt(noshape_ui::spaced(2.)).child(field))
                                .child(
                                    div()
                                        .id("sketch-otf-ok")
                                        .debug_selector(|| "sketch-otf-ok".into())
                                        .mt(noshape_ui::spaced(5.))
                                        .ml(noshape_ui::spaced(4.))
                                        .size(noshape_ui::sm(22.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(noshape_ui::sm_corner(4.))
                                        .bg(noshape_ui::role::success_fill())
                                        .when(invalid, crate::ui::disabled_accept)
                                        .cursor_pointer()
                                        .when(!invalid, |d| d.hover(|d| d.bg(noshape_ui::paint(noshape_ui::t().form.action.accept_lit))))
                                        .child(Icon::new(gpui_kit::component::IconName::Check).with_size(noshape_ui::glyph_step(16.)).text_color(noshape_ui::role::text_on_accent()))
                                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                            let text = commit.read(cx).value().to_string();
                                            this.commit_otf_input(&text, window, cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .id("sketch-otf-cancel")
                                        .debug_selector(|| "sketch-otf-cancel".into())
                                        .mt(noshape_ui::spaced(5.))
                                        .ml(noshape_ui::spaced(4.))
                                        .size(noshape_ui::sm(22.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(noshape_ui::sm_corner(4.))
                                        .bg(white)
                                        .border_1()
                                        .border_color(edge)
                                        .cursor_pointer()
                                        .hover(|d| d.bg(noshape_ui::role::state_hover()))
                                        .child(crate::assets::icon("dim-cancel", 22., cx))
                                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_otf(window, cx))),
                                ),
                        )
                } else {
                    div()
                        .id("sketch-otf-box")
                        .absolute()
                        .left(px(x - noshape_ui::value_width(102.) / 2.))
                        .top(px(y - 13.0))
                        .map(|d| noshape_ui::drawing_field(d, |d| d.shadow(noshape_ui::control_shadow(1., 3., 0.2))))
                        .child(field)
                };
                let frame = frame
                    .occlude()
                    .key_context("SketchEntry")
                    .on_action(cx.listener(|this, _: &SketchEntryTab, window, cx| this.otf_tab(1, window, cx)))
                    .on_action(cx.listener(|this, _: &SketchEntryBackTab, window, cx| this.otf_tab(-1, window, cx)))
                    .on_action(cx.listener(|this, _: &SketchEntryCancel, window, cx| this.cancel_otf(window, cx)));
                out.push(match otf_error.clone() {
                    Some(tip) => crate::ui::with_tip(frame, tip, crate::ui::TipSide::Right).into_any_element(),
                    None => frame.into_any_element(),
                });
                continue;
            }
            // Live (sketch/06): the other values stay plain like the rubber
            // band's (13 px `#449ccd`); the active one is a 24 px box, white
            // 90%, 1 px `#788188` border and gray 14 px text.
            if !active {
                let w = crate::sketch_mode::label_width_px(&value) as f32 * 13.0 / 14.0;
                out.push(div().absolute().left(px(x - w * 0.5)).top(px(y - 12.0)).text_size(noshape_ui::text_step(13.)).text_color(ink_of(Value::Entry(i), pos, drawn.preview)).whitespace_nowrap().child(value).into_any_element());
                continue;
            }
            if in_plane_box {
                continue;
            }
            let est_w = crate::sketch_mode::label_width_px(&value) as f32 * 14.0 / 16.0 + 12.0;
            out.push(
                div()
                    .absolute()
                    .left(px(x - est_w * 0.5))
                    .top(px(y - 12.0))
                    .h(noshape_ui::md(24.))
                    .px(noshape_ui::spaced(5.))
                    .flex()
                    .items_center()
                    .rounded(noshape_ui::corner(1.))
                    .bg(with_alpha(rgb(drawn.box_fill.hex()), 0.9))
                    .border_1()
                    .border_color(rgb(drawn.box_edge.hex()))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(rgb(drawn.box_text.hex()))
                    .whitespace_nowrap()
                    .child(value)
                    .into_any_element(),
            );
        }

        // ---- live values of the shape being drawn (live: `#449ccd`, 13 px, no box; the text's middle on the point: live2
        // hm1219-sktools3 arc3 ptr-mid-up rows 514-523 on a chord at 518, circ3 click-b)
        // (A line's length lies in the sketch plane: `preview_length_in_plane`.)
        let in_plane = ed.preview_value_direction(&data).is_some();
        for (i, (pos, text)) in ed.preview_values(&data, &units).into_iter().filter(|_| !in_plane).enumerate() {
            let Some((x, y)) = project(pos) else { continue };
            let w = crate::sketch_mode::label_width_px(&text) as f32 * 13.0 / 14.0;
            out.push(div().absolute().left(px(x - w * 0.5)).top(px(y - 12.0)).text_size(noshape_ui::text_step(13.)).text_color(ink_of(Value::Drawn(i), pos, drawn.preview)).whitespace_nowrap().child(text).into_any_element());
        }
        // The committed polygon's Ø in a grey box (live skasm-poly-6: bg
        // (248,249,250), 1 px (158,166,172), text (97,107,115); a readout).
        if let Some((pos, text)) = ed.polygon_readout(&units)
            && let Some((x, y)) = project(pos)
        {
            let w = crate::sketch_mode::label_width_px(&text) as f32 * 13.0 / 14.0 + 8.0;
            let noshape_theme::Tile { fill: bg, edge, ink } = &crate::theme::view().sketch_label.readout;
            let (bg, edge, ink) = (bg.hex(), edge.hex(), ink.hex());
            out.push(
                div()
                    .absolute()
                    .left(px(x - w * 0.5))
                    .top(px(y - 11.0))
                    .h(noshape_ui::text_line(22.))
                    .px(noshape_ui::spaced(4.))
                    .flex()
                    .items_center()
                    .bg(rgb(bg))
                    .border_1()
                    .border_color(rgb(edge))
                    .rounded(px(noshape_ui::t().radius.small))
                    .text_size(noshape_ui::text_step(13.))
                    .text_color(rgb(ink))
                    .whitespace_nowrap()
                    .child(text)
                    .into_any_element(),
            );
        }

        // ---- value of the dimension being placed (follows the cursor)
        if let Some((kind, pos, v)) = ed.dimension_preview(&data)
            && let Some((x, y)) = project(pos)
        {
            // Live (sketch/12, hm1217-dim-look): like a placed value, 16 px black centred on the cursor, no box.
            let text = crate::sketch_mode::dim_value_text(&kind, v / crate::sketch_mode::dim_display_scale(&kind), &units);
            out.push(div().absolute().left(px(x - 150.0)).w(noshape_ui::length::pane()).top(px(y - 11.0)).h(noshape_ui::text_line(22.)).flex().items_center().justify_center().text_size(noshape_ui::text_step(16.)).text_color(ink_of(Value::Placed, pos, drawn.ink)).whitespace_nowrap().child(text).into_any_element());
        }

        // ---- pending fillet's radius label ("R5" up-left of its leader; live sketch/1934)
        if let Some((at, r)) = ed.fillet_value_label(&data.sketch)
            && let Some((x, y)) = project(at)
        {
            let full = noshape_units::format_quantity(Quantity::new(r, Dim::LENGTH), &units);
            let text = format!("R{}", full.split(' ').next().unwrap_or_default());
            let w = crate::sketch_mode::label_width_px(&text) as f32;
            out.push(div().absolute().left(px(x - w)).top(px(y - 11.)).h(noshape_ui::text_line(22.)).flex().items_center().text_size(noshape_ui::text_step(16.)).text_color(ink_of(Value::Fillet, at, drawn.ink)).whitespace_nowrap().child(text).into_any_element());
        }

        // ---- pending chamfer's distance labels ("5", no unit; live sketch/1960)
        for (i, (at, d)) in ed.chamfer_value_labels().into_iter().enumerate() {
            let Some((x, y)) = project(at) else { continue };
            let full = noshape_units::format_quantity(Quantity::new(d, Dim::LENGTH), &units);
            let text = full.split(' ').next().unwrap_or_default().to_string();
            let w = crate::sketch_mode::label_width_px(&text) as f32;
            out.push(div().absolute().left(px(x - w * 0.5)).top(px(y - 11.)).h(noshape_ui::text_line(22.)).flex().items_center().text_size(noshape_ui::text_step(16.)).text_color(ink_of(Value::Chamfer(i), at, drawn.ink)).whitespace_nowrap().child(text).into_any_element());
        }

        // ---- pending slot's width ("Ø20", live sketch/304)
        if let Some((_, at, d)) = ed.slot_dimension()
            && let Some((x, y)) = project(at)
        {
            let full = noshape_units::format_quantity(Quantity::new(d, Dim::LENGTH), &units);
            let text = format!("Ø{}", full.split(' ').next().unwrap_or_default());
            let w = crate::sketch_mode::label_width_px(&text) as f32;
            out.push(div().absolute().left(px(x - w * 0.5)).top(px(y - 11.)).h(noshape_ui::text_line(22.)).flex().items_center().text_size(noshape_ui::text_step(16.)).text_color(ink_of(Value::Slot, at, drawn.ink)).whitespace_nowrap().child(text).into_any_element());
        }

        // ---- offset distance: its label between the curve and the copy (click
        // to type), then the box in its place
        let offset_box = self.ui_ref().and_then(|u| u.offset_input.as_ref().map(|(st, _)| st.clone()));
        let offset_invalid = self.ui_ref().is_some_and(|u| u.offset_invalid);
        let in_plane = self.sketch_dims_in_plane(cx);
        if offset_box.is_none()
            && let Some((at, d)) = ed.offset_value_label(&data.sketch)
            && let Some((x, y)) = project(at)
        {
            let full = noshape_units::format_quantity(Quantity::new(d, Dim::LENGTH), &units);
            let text = full.split(' ').next().unwrap_or_default().to_string();
            let w = crate::sketch_mode::label_width_px(&text) as f32;
            let hot = !in_plane && ed.offset_label_hot(&data.sketch);
            let (hot_box, hot_ink) = offset_label_colors(hot, false);
            let ink = if hot && view_look::new_look() { hot_ink } else { ink_of(Value::Offset, at, drawn.ink) };
            out.push(
                // Black, no box; hovered a tan box (live offset-look-1121).
                div()
                    .id("sk-offset-label")
                    .absolute()
                    .left(px(x - w * 0.5 - 2.))
                    .top(px(y - 10.))
                    .px(noshape_ui::spaced(1.))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .when_some(hot_box, |d, (bg, edge)| d.bg(bg).border_color(edge))
                    .text_size(noshape_ui::text_step(16.))
                    // In an oblique view drawn in the plane (`sketch_dimension_fills`); this box stays to hover and click.
                    .text_color(if in_plane { gpui::transparent_black() } else { ink.into() })
                    .cursor_pointer()
                    .whitespace_nowrap()
                    // (Its click is the graphics area's: a picked curve in reach under it takes the click.)
                    .on_hover(cx.listener(|this, h: &bool, _, cx| {
                        if let Some(ed) = &mut this.sketch
                            && ed.offset_label_hovered != *h
                        {
                            ed.offset_label_hovered = *h;
                            this.refresh_scene(false, cx);
                            cx.notify();
                        }
                    }))
                    .child(text)
                    .into_any_element(),
            );
        }
        if let Some(st) = offset_box
            && let Some(at) = ed.offset_value_label(&data.sketch).map(|(at, _)| at).or_else(|| ed.offset_arrow(&data.sketch).map(|(start, _)| start))
            && let Some((x, y)) = project(at)
        {
            out.push(
                div()
                    .absolute()
                    .left(px(x - noshape_ui::value_width(100.) / 2.))
                    .top(px(y - 12.0))
                    .w(px(noshape_ui::value_width(100.)))
                    .occlude()
                    .key_context("SketchEntry")
                    .on_action(cx.listener(|this, _: &SketchEntryCancel, window, cx| {
                        if let Some(ed) = &mut this.sketch {
                            ed.offset_pending = None;
                        }
                        this.sync_offset_input(window, cx);
                        window.focus(&this.focus, cx);
                        this.refresh_scene(false, cx);
                    }))
                    // Live (user 11-23): a white box with its border over the sketch; text that doesn't evaluate turns it red.
                    .child(gpui_kit::base::input::input_frame(crate::quantity_field::invalid_field(
                        div()
                            .id("sk-offset-field")
                            .debug_selector(|| "sk-offset-field".into())
                            .relative()
                            .map(noshape_ui::offset_field)
                            .child(Input::new(&st).xsmall().appearance(false).text_size(noshape_ui::text_step(13.33)).text_align(TextAlign::Right).px(noshape_ui::field_side(3.)).h(noshape_ui::md(24.)))
                            .when(!noshape_ui::floating(), |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::hairline()).bg(noshape_ui::role::accent_fill()))),
                        offset_invalid,
                    )))
                    .into_any_element(),
            );
        }

        // Anything pushed so far but the readout sits at a projected point:
        // then camera moves re-render the window.
        let follows = out.len() > fixed;

        // ---- tool options box: a small floating panel at the top of the
        // viewport, right of the feature dialog (clear of the view toggles).
        out.extend(insert_dialog);

        out.extend(tol_popup);
        if let Some(panel) = self.render_text_dialog(window, cx) {
            out.push(panel);
        }
        if let Some(panel) = self.render_constraint_manager(&data, cx) {
            out.push(panel);
        }
        if let Some(panel) = self.render_profile_inspector(&data, cx) {
            out.push(panel);
        }
        if let Some((pid, x, y)) = self.ui_ref().and_then(|u| u.pattern_menu) {
            let menu = v_flex()
                .debug_selector(|| "sk-pattern-menu".into())
                .occlude()
                .w(noshape_ui::text_width(150.))
                .p(noshape_ui::room(3.5))
                .rounded(noshape_ui::corner(5.25))
                .bg(noshape_ui::role::surface_raised())
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .shadow(noshape_ui::large_shadow())
                .map(noshape_ui::page_menu)
                .child(Button::new("sk-pattern-edit").label("Edit pattern").ghost().xsmall().w_full().justify_start().map(noshape_ui::menu_button).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(ui) = this.ui_mut() {
                        ui.pattern_menu = None;
                    }
                    let data = this.sketch_data(cx);
                    if let (Some(ed), Some(data)) = (&mut this.sketch, data) {
                        ed.edit_pattern(&data, pid);
                    }
                    this.refresh_scene(false, cx);
                    cx.notify();
                })));
            let menu = anchored().snap_to_window_with_margin(noshape_ui::window_room()).child(menu);
            out.push(div().absolute().left(px(x)).top(px(y)).child(deferred(menu)).into_any_element());
        }
        if let Some(menu) = self.render_dim_menu(cx) {
            out.push(menu);
        }
        if std::mem::replace(&mut self.ui.sketch_follows_camera, follows) != follows {
            cx.notify();
        }
        let ed = self.sketch.as_ref().expect("sketch");
        if let Some(m) = ed.message.clone() {
            if matches!(m.as_str(), crate::sketch_mode::MIRROR_LINE_PROMPT | crate::sketch_mode::MIRROR_ENTITIES_PROMPT) {
                // Live (feel/mirror 03, 05): Onshape's tool prompt, 6 px under the toolbar, centred over the graphics
                // area right of the list.
                out.push(div().absolute().top(noshape_ui::spaced(6.)).left_0().right_0().flex().justify_center().child(crate::os_ui::prompt_bubble("sketch-prompt", m, cx)).into_any_element());
            } else {
                out.push(div().absolute().bottom(noshape_ui::room(10.5)).left(noshape_ui::spaced(340.)).px(noshape_ui::room(7.)).py(noshape_ui::room(3.5)).rounded(noshape_ui::corner(5.25)).bg(with_alpha(noshape_ui::role::surface_raised(), 0.9)).text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).map(noshape_ui::pointer_note).child(m).into_any_element());
            }
        }
        out
    }

    pub(super) fn render_sketch_toolbar(&mut self, viewport_w: f32, cx: &mut Context<Self>) -> AnyElement {
        // Live (sketch/00): a new sketch's toolbar shows as soon as its
        // dialog opens, all of it (Search tools too) at 25 % until the sketch
        // plane is picked.
        let disabled = self.sketch.is_none();
        let data = self.sketch_data(cx);
        let (active, construction) = match &self.sketch {
            Some(ed) => (ed.shown_tool(), data.as_ref().is_some_and(|d| ed.construction_shown(d))),
            None => (Tool::Select, false),
        };
        // Onshape's sketch toolbar has the feature toolbar's metrics (§3.10).
        // The parity driver's names: a tool by its Onshape name, a group's caret by its face's.
        let script_name = |kind: &str, tool: Tool| format!("{kind}:{}", crate::ui::onshape_title(tool.label()).split(" (").next().unwrap_or_default());
        // Search tools' selected result, lit yellow in the toolbar (a group member not on its face lights the ⌄).
        let found = self.palette_found_sketch(cx);
        let found_tool = match found {
            Some(super::view_tools::PaletteItem::SketchTool(t)) => Some(t),
            _ => None,
        };
        let found_feature = match found {
            Some(super::view_tools::PaletteItem::Feature(id)) => Some(id),
            _ => None,
        };
        let found_construction = matches!(found, Some(super::view_tools::PaletteItem::Construction));
        let tool_btn = |tool: Tool, cx: &mut Context<Self>| {
            let button = crate::ui::tool_button(SharedString::from(format!("sk-{tool:?}")), tool.icon(), active == tool, cx);
            let el = crate::ui::with_tool_tooltip(
                SharedString::from(format!("skt-{tool:?}")),
                tool.label(),
                search_lit(button, found_tool == Some(tool), format!("{tool:?}")).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate_tool(tool, window, cx))),
            );
            crate::ui_script::wrap(el, || script_name("tool", tool))
        };
        let sep = || crate::ui::tool_separator().into_any_element();
        let group = |bar: gpui_kit::Div, group: &'static [Tool], cx: &mut Context<Self>| -> gpui_kit::Div {
            // The active member, else the last used one, is the group's face.
            let face = group.iter().copied().find(|t| *t == active).unwrap_or_else(|| group_face(group));
            if group.len() == 1 {
                return bar.child(tool_btn(face, cx));
            }
            // Live: a split tool (icon + 18 px caret, no gap, group hover)
            // whose dropdown lists the group with shortcut chips.
            let button = crate::ui::sketch_split_tool_button(SharedString::from(format!("sk-{face:?}")), face.icon(), active == face, cx);
            let main = crate::ui::with_tool_tooltip(
                SharedString::from(format!("skt-{face:?}")),
                face.label(),
                search_lit(button, found_tool == Some(face), format!("{face:?}")).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate_tool(face, window, cx))),
            );
            let main = crate::ui_script::wrap(main, || script_name("tool", face));
            let caret_lit = found_tool.is_some_and(|t| t != face && group.contains(&t));
            let view = cx.entity();
            let members: Vec<Tool> = group.to_vec();
            let caret = crate::os_ui::tool_menu(search_lit(crate::ui::tool_caret(SharedString::from(format!("skm-{:?}", group[0])), cx), caret_lit, format!("caret {face:?}")), false, move |mut menu, _, _| {
                for t in &members {
                    let (v, t) = (view.clone(), *t);
                    let label: &'static str = t.label();
                    let shortcut = label.rsplit_once(" (").map(|(_, k)| k.trim_end_matches(')')).filter(|k| k.len() <= 7);
                    // Live's row names (dom/dropdowns-sketch.json; SKETCH-RECT-DROPDOWN-NAME).
                    let name = match label.split(" (").next().unwrap_or_default() {
                        "Center rectangle" => "Center point rectangle",
                        "Use / project edges" => "Use",
                        "Sketch fillet" => "Fillet",
                        "Sketch chamfer" => "Chamfer",
                        n => n,
                    };
                    menu = menu.item(crate::ui::tool_item(name, t.icon(), shortcut).on_click(move |_, window, cx| v.update(cx, |this, cx| this.activate_tool(t, window, cx))));
                }
                menu
            });
            let caret = crate::ui_script::wrap(caret.into_any_element(), || script_name("caret", face));
            bar.child(crate::ui::tool_group(SharedString::from(format!("skg-{:?}", group[0])), main, caret))
        };
        let action_btn = |id: &'static str, icon: &'static str, tip: &'static str, action: Box<dyn Action>, cx: &mut Context<Self>| {
            let button = search_lit(crate::ui::tool_button(id, icon, false, cx).debug_selector(move || id.to_string()), found_feature == Some(icon), icon.to_string());
            // Before the plane is picked the click does nothing; Shift+E / Shift+W still do (live tm460-dialog-open s31, s36).
            let button = crate::ui::with_tool_tooltip(SharedString::from(format!("{id}-tt")), tip, button.on_click(move |_, window, cx| {
                if !disabled {
                    window.dispatch_action(action.boxed_clone(), cx)
                }
            }));
            // The runner's tool (live's runner clicks this button, not the tool search).
            crate::ui_script::wrap(button.into_any_element(), move || format!("tool:{}", tip.split(" (").next().unwrap_or(tip)))
        };
        // Undo / Redo follow the sketch's own history, greyed out with
        // nothing to undo / redo (live: both off on entering a sketch).
        let (can_undo, can_redo) = self.draft_history_state();
        let can_undo = can_undo || self.doc_edited_in_dialog(cx);
        let history_btn = |id: &'static str, icon: &'static str, tip: &'static str, action: Box<dyn Action>, enabled: bool, cx: &mut Context<Self>| {
            let button = crate::ui::tool_button(id, icon, false, cx).debug_selector(move || id.into()).opacity(if enabled { 1.0 } else { noshape_ui::faded(0.4) }).when(!enabled, |b| b.cursor(CursorStyle::OperationNotAllowed)).map(|b| noshape_ui::still_button(b, !enabled));
            crate::ui::with_tool_tooltip(SharedString::from(format!("{id}-tt")), tip, button.on_click(move |_, window, cx| {
                if enabled {
                    window.dispatch_action(action.boxed_clone(), cx);
                }
            }))
        };
        let mut bar = h_flex().h_full().flex_initial().min_w_0().overflow_hidden().joined().gap(noshape_ui::between(2.));
        bar = bar
            .child(history_btn("sk-undo", "undo", "Undo (cmd+z/ctrl+z)", Box::new(Undo), can_undo, cx))
            .child(history_btn("sk-redo", "redo", "Redo (ctrl+y/shift+cmd+z)", Box::new(Redo), can_redo, cx))
            .child(sep())
            // Extrude / Revolve accept the sketch and pre-select all its regions.
            .child(action_btn("sk-extrude", "extrude", "Extrude (Shift+E)", Box::new(Extrude), cx))
            .child(action_btn("sk-revolve", "revolve", "Revolve (Shift+W)", Box::new(Revolve), cx));
        // Live's toolbar fit (see `toolbar_collapse_from`): the tool sets
        // collapse from the right as the window narrows, Constraints first
        // ("Coincident ▾"), then Modify ("Sketch fillet ▾", with Insert), then
        // Draw ("Line ▾", with Use, Intersection and Construction); Dimension
        // has a single tool. Onshape's widths (expanded / collapsed): Draw
        // 470 / 56, Modify 298 / 56, Dimension 38, Constraints 480 / 56, after
        // Undo / Redo 70 and Extrude / Revolve 72 (that set collapses only
        // under 568 px), plus "Search tools…" 173 and 7; room = window − 40.
        let wider = noshape_ui::toolbar_set_gap() - 4.;
        // Each split tool's arrow is wider by this than Onshape's.
        let arrow = crate::ui::tool_caret_w() - 18.;
        let arrows = |sets: [&[&[Tool]]; 2]| arrow * sets.iter().flat_map(|s| s.iter()).filter(|g| g.len() > 1).count() as f32;
        let (draw, modify) = (470. + arrows([DRAW_TOOLS, USE_TOOLS]), 298. + arrows([EDIT_TOOLS, INSERT_TOOLS]));
        let shut = 56. + arrow;
        let sets = [(draw, shut), (modify, shut), (38., 38.), (480., shut)].map(|(open, shut): (f32, f32)| (open + wider, shut + wider));
        let fixed = 70. + 72. + wider + crate::ui::search_tools_w() + 7.;
        let k = (0..=sets.len())
            .rev()
            .find(|&k| fixed + sets[..k].iter().map(|w| w.0).sum::<f32>() + sets[k..].iter().map(|w| w.1).sum::<f32>() <= noshape_ui::toolbar_room(viewport_w))
            .unwrap_or(0);
        let shown = noshape_ui::toolbar_sets(fixed, sets.iter().map(|w| w.1), noshape_ui::toolbar_room(viewport_w));
        if shown > 0 {
            bar = bar.child(sep());
            if k == 0 {
                let draw: Vec<Tool> = DRAW_TOOLS.iter().chain(USE_TOOLS).flat_map(|g| g.iter().copied()).collect();
                bar = self.collapsed_sketch_group(bar, draw, true, active, cx);
            } else {
                for g in DRAW_TOOLS {
                    bar = group(bar, g, cx);
                }
                for g in USE_TOOLS {
                    bar = group(bar, g, cx);
                }
                bar = bar.child(crate::ui::with_tool_tooltip(
                    "sk-construction-tt",
                    "Construction (Q)",
                    search_lit(crate::ui::tool_button("sk-construction", "construction", construction, cx), found_construction, "Construction".into()).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_construction(window, cx))),
                ));
            }
        }
        if shown > 1 {
            bar = bar.child(sep());
            if k <= 1 {
                let edit: Vec<Tool> = EDIT_TOOLS.iter().chain(INSERT_TOOLS).flat_map(|g| g.iter().copied()).collect();
                bar = self.collapsed_sketch_group(bar, edit, false, active, cx);
            } else {
                for g in EDIT_TOOLS {
                    bar = group(bar, g, cx);
                }
                for g in INSERT_TOOLS {
                    bar = group(bar, g, cx);
                }
            }
        }
        if shown > 2 {
            bar = bar.child(sep()).child(tool_btn(Tool::Dimension, cx));
        }
        if shown > 3 {
            bar = bar.child(sep());
            if k <= 3 {
                let cons: Vec<Tool> = CONSTRAINT_TOOLS.iter().map(|c| Tool::Constraint(*c)).collect();
                bar = self.collapsed_sketch_group(bar, cons, false, active, cx);
            } else {
                for c in CONSTRAINT_TOOLS {
                    let tool = Tool::Constraint(*c);
                    // Live 2270: no constraint is dimmed for any selection; one that can't take it refuses with a message.
                    let button = crate::ui::with_tool_tooltip(
                        SharedString::from(format!("skt-{tool:?}")),
                        tool.label(),
                        search_lit(crate::ui::tool_button(SharedString::from(format!("sk-{tool:?}")), tool.icon(), active == tool, cx), found_tool == Some(tool), format!("{tool:?}"))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate_tool(tool, window, cx))),
                    );
                    bar = bar.child(crate::ui_script::wrap(button.into_any_element(), move || format!("tool:{}", tool.label().split(" (").next().unwrap_or(""))));
                }
            }
        }
        // Onshape has no "Finish" button in the toolbar: the sketch dialog's
        // green check (or Enter) closes the sketch.
        let toolbar = crate::ui::toolbar()
            .child(bar)
            .child(crate::ui::search_tools_line())
            .child(crate::ui::search_tools_toggle("sk-search", self.palette.is_some()).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_palette(window, cx))));
        if disabled {
            // (A press on it takes the keyboard from the Sketch plane field, live hm1224-edgemid2 s495.)
            let off = div()
                .id("sk-toolbar-off")
                .debug_selector(|| "sk-toolbar-off".into())
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| window.focus(&this.focus, cx)));
            return div().relative().child(toolbar.opacity(noshape_ui::faded(0.25))).child(off).into_any_element();
        }
        toolbar.into_any_element()
    }

    /// A collapsed sketch toolbar group (narrow window): the active member,
    /// else the first, with every member in its dropdown (and Construction
    /// at the end of the drawing tools).
    fn collapsed_sketch_group(&mut self, bar: gpui_kit::Div, members: Vec<Tool>, construction_item: bool, active: Tool, cx: &mut Context<Self>) -> gpui_kit::Div {
        let face = members.iter().copied().find(|t| *t == active).unwrap_or(members[0]);
        let key = format!("{:?}", members[0]);
        let found = match self.palette_found_sketch(cx) {
            Some(super::view_tools::PaletteItem::SketchTool(t)) => Some(t),
            _ => None,
        };
        let construction_found = construction_item && matches!(self.palette_found_sketch(cx), Some(super::view_tools::PaletteItem::Construction));
        let caret_lit = construction_found || found.is_some_and(|t| t != face && members.contains(&t));
        let button = crate::ui::sketch_split_tool_button(SharedString::from(format!("sk-c-{face:?}")), face.icon(), active == face, cx);
        let main = crate::ui::with_tool_tooltip(
            SharedString::from(format!("skt-c-{key}")),
            face.label(),
            search_lit(button, found == Some(face), format!("{face:?}")).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate_tool(face, window, cx))),
        );
        let view = cx.entity();
        let caret = crate::os_ui::tool_menu(search_lit(crate::ui::tool_caret(SharedString::from(format!("skm-c-{key}")), cx), caret_lit, format!("caret {face:?}")), false, move |mut menu, _, _| {
            for t in &members {
                let (v, t) = (view.clone(), *t);
                // "Line (L)": the name, and the shortcut as chips.
                let label: &'static str = t.label();
                let shortcut = label.rsplit_once(" (").map(|(_, k)| k.trim_end_matches(')')).filter(|k| k.len() <= 7);
                let name = label.split(" (").next().unwrap_or_default();
                menu = menu.item(crate::ui::tool_item(name, t.icon(), shortcut).on_click(move |_, window, cx| v.update(cx, |this, cx| this.activate_tool(t, window, cx))));
            }
            if construction_item {
                let v = view.clone();
                menu = menu.item(crate::ui::tool_item("Construction", "construction", Some("q")).on_click(move |_, window, cx| v.update(cx, |this, cx| this.toggle_construction(window, cx))));
            }
            menu
        });
        bar.child(crate::ui::tool_group(SharedString::from(format!("skg-c-{key}")), main, caret))
    }

    /// Sketch row menu "Paste into sketch": the copied sketch entities (or a copied sketch's) go into the sketch
    /// where they were copied from, the sketch stays closed and the pasted curves are selected (live ui-parity
    /// sketch-row-menu-paste-into-sketch; the `sketch_copy_entities` op's default offset).
    pub(super) fn paste_into_sketch(&mut self, id: noshape_model::reference::FeatureId, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let Ok(v) = noshape_model::deep_names::read_json::<serde_json::Value>(text.as_bytes()) else { return };
        let clip = match v.get("noshape_features") {
            // A copied sketch (Copy sketch) pastes as its entities.
            Some(features) => serde_json::from_value::<Vec<noshape_model::partstudio::Feature>>(features.clone()).ok().and_then(|fs| {
                fs.into_iter().find_map(|f| match f.params.get("sketch") {
                    Some(noshape_model::ParamValue::Sketch(d)) => Some(d.sketch.clone()),
                    _ => None,
                })
            }),
            None => v.get("noshape_sketch_entities").and_then(|c| serde_json::from_value::<noshape_sketch::Sketch>(c.clone()).ok()),
        };
        let Some(clip) = clip else { return };
        let tab = self.tab;
        let created = self.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Paste into sketch", cx, |ps| {
                let Some(noshape_model::ParamValue::Sketch(d)) = ps.feature_mut(id).and_then(|f| f.params.0.get_mut("sketch")) else { return Vec::new() };
                let d = std::sync::Arc::make_mut(d);
                let created = d.sketch.paste(&clip, DVec2::ZERO);
                d.sketch.solve();
                created.into_iter().filter(|e| d.sketch.curve(*e).is_some()).collect::<Vec<_>>()
            })
        });
        let Some(created) = created.filter(|c| !c.is_empty()) else { return };
        self.selection = created.into_iter().map(|e| Reference::SketchEntity { sketch: id, entity: e.0 }).collect();
        self.selected_features.clear();
        cx.notify();
    }

    /// Ctrl+V's and the menu's copy stay where they land, with the Transform tool on them (live cp415-paste-twice,
    /// uip sketch-entity-copy-paste: a click on it keeps the tool and the pick).
    fn paste_sketch_entities(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let text = copied_sketch_clip(&text).unwrap_or(text);
        // Live cp465-paste-constraints s60: with the pointer off the graphics (over the feature list) the copy goes where
        // it last was over them.
        // A sketch just opened has no cursor until the pointer moves: the copy goes where the pointer is (live
        // ev1212-sketch-copy-paste-new-sketch s23: Ctrl+V right after picking the plane).
        let vp = self.viewport.read(cx);
        if !vp.pointer_inside() || self.sketch.as_ref().is_some_and(|ed| ed.cursor.is_none()) {
            let (o, d) = vp.ray(pointer_pixel_point(vp.pointer_last_inside()));
            if let Some(ed) = &mut self.sketch
                && let Some(q) = ed.plane_point(o, d)
            {
                ed.cursor = Some(q);
            }
        }
        if self.with_sketch(cx, |ed, data| ed.paste_clipboard(data, &text)) == Some(true) {
            self.regen_sync(window, cx);
        }
        cx.notify();
    }

    /// Select other in a sketch (live sel-gestures-1122, sketch/230): the open sketch's curves and points under the
    /// ray come first, nearest first ("Edge of Sketch 3"), then its regions there ("Face of Sketch 3"), the face it
    /// sits on among them (live2 sketch-face-edge-menu-rows: "Face of Sketch 2" first in an empty sketch); planes
    /// parallel to the sketch's leave `found` (live lists Right and Front plane, not Top).
    pub(super) fn sketch_select_other(&self, origin: DVec3, dir: DVec3, tol: f64, found: &mut Vec<noshape_model::interaction::RayHit>, cx: &App) -> Vec<Reference> {
        let Some(ed) = self.sketch.as_ref() else { return Vec::new() };
        let f = ed.frame;
        let den = dir.dot(f.normal);
        if den.abs() < 1e-12 {
            return Vec::new();
        }
        let depth = (f.origin - origin).dot(f.normal) / den;
        found.retain(|h| {
            let plane = matches!(h.reference, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. });
            !(plane && self.reference_plane(&h.reference).is_some_and(|p| p.normal.cross(f.normal).length() < 1e-9))
        });
        let c = f.to_local(origin + dir * depth);
        let Some(data) = self.sketch_data(cx) else { return Vec::new() };
        let mut near: Vec<(f64, u32)> = data
            .sketch
            .entities()
            .filter_map(|e| {
                let d = match data.sketch.point(e.id) {
                    Some(q) => (q - c).length(),
                    None => data.sketch.curve(e.id)?.closest(c).2,
                };
                (d <= tol).then_some((d, e.id.0))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(shown) = self.display.sketches.iter().find(|s| s.feature == ed.feature) {
            let local = |q: &[f32; 3]| f.to_local(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
            // On a region's boundary curve too: the pointer within half the reach of its inside.
            let probes = [c, c + DVec2::X * tol * 0.5, c - DVec2::X * tol * 0.5, c + DVec2::Y * tol * 0.5, c - DVec2::Y * tol * 0.5];
            let inside = |a: DVec2, b: DVec2, d: DVec2| {
                probes.iter().any(|&q| {
                    let s = |u: DVec2, v: DVec2| (v - u).perp_dot(q - u);
                    let (x, y, z) = (s(a, b), s(b, d), s(d, a));
                    (x >= 0.0 && y >= 0.0 && z >= 0.0) || (x <= 0.0 && y <= 0.0 && z <= 0.0)
                })
            };
            let mut regions: Vec<_> = shown
                .regions
                .iter()
                .filter(|r| r.indices.as_chunks::<3>().0.iter().any(|t| inside(local(&r.positions[t[0] as usize]), local(&r.positions[t[1] as usize]), local(&r.positions[t[2] as usize]))))
                .collect();
            regions.sort_by(|a, b| a.area.total_cmp(&b.area));
            let regions = regions.into_iter().map(|r| Reference::SketchRegion { sketch: ed.feature, key: r.key.clone() });
            return near.into_iter().map(|(_, entity)| Reference::SketchEntity { sketch: ed.feature, entity }).chain(regions).collect();
        }
        near.into_iter().map(|(_, entity)| Reference::SketchEntity { sketch: ed.feature, entity }).collect()
    }

    /// Right-click in an active sketch: the sketch context menu (Onshape).
    /// The sketch context menu; for a dimension (`dim`), its own items lead
    /// and "Delete dimension" ends it (live, qa4 DIM-MENU).
    /// The menu's View normal to sketch plane: centred on the sketch's outline (live sketch-background-menu-normal-confirm:
    /// the lines' box middle, x 22.511), or turned about the right-clicked point in an empty sketch (live
    /// sketch-face-edge-menu-rows: the edge's point stays where it was on screen).
    fn view_sketch_normal_from_menu(&mut self, pivot: Option<DVec3>, cx: &mut Context<Self>) {
        let Some(frame) = self.sketch.as_ref().map(|ed| ed.frame) else { return };
        let outline = self.sketch_outline_centre(cx);
        self.push_camera_history(cx);
        let fwd = noshape_scene::camera_ops::normal_forward(self.viewport.read(cx).camera.forward(), frame.normal);
        self.viewport.update(cx, |vp, cx| match (outline, pivot) {
            (None, Some(p)) => vp.animate_to_direction_keeping(fwd, frame.y, p, cx),
            (centre, _) => vp.animate_to_direction_centred(fwd, frame.y, centre, cx),
        });
    }

    /// The middle of the open sketch's outline in the model, `None` while it has no geometry.
    pub(super) fn sketch_outline_centre(&self, cx: &App) -> Option<DVec3> {
        let frame = self.sketch.as_ref()?.frame;
        // (A text's letters are derived from its box: the box counts, live2 sketch-text-bold-italic-flip-menu x 34.648.)
        let d = self.sketch_data(cx)?;
        let shown = d.sketch.entities().filter(|e| noshape_sketch::text::glyph_text_id(e.id).is_none());
        let b = shown.filter_map(|e| d.sketch.entity_bbox(e.id)).fold(noshape_sketch::BBox::EMPTY, |b, e| b.union(&e));
        (b.min.x <= b.max.x).then(|| frame.to_world((b.min + b.max) * 0.5))
    }

    fn open_sketch_context_menu(&mut self, position: Point<Pixels>, dim: Option<noshape_sketch::ConstraintId>, window: &mut Window, cx: &mut Context<Self>) {
        let own = self.hovered_sketch_entity(cx);
        let used = own.is_none().then(|| self.used_curve_under_cursor(cx)).flatten();
        let hovered = own.or(used).filter(|_| dim.is_none());
        // A constraint glyph's menu has no dimension items.
        let dim_is_dimension = dim.and_then(|cid| Some(self.sketch_data(cx)?.sketch.constraint(cid)?.is_dimension())).unwrap_or(true);
        let dim_items: Vec<(String, String)> = dim.filter(|_| dim_is_dimension).map(|cid| self.dimension_menu_items(cid, cx)).unwrap_or_default();
        // A part edge's midpoint lit: the part's items only, no Use, Curve/surface analysis…, Zoom to selection or Align
        // view (live psui walk 5 p1b-20_0_10-menu).
        let midpoint_of = match &self.hover {
            Some(Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint }) if matches!(**on, Reference::Edge(_)) => Some((**on).clone()),
            _ => None,
        };
        let model_edge = used.is_none() && (matches!(self.hover, Some(Reference::Edge(_) | Reference::Face(_))) || midpoint_of.is_some());
        // Model geometry under the cursor: its part (Hide / Isolate / Make
        // transparent) and, for a straight edge, Align view (live sketch/204).
        let model_ref = self.hover.clone().filter(|_| model_edge);
        let owner = midpoint_of.clone().or_else(|| model_ref.clone());
        let model_body = owner.as_ref().and_then(|r| self.display.bodies.iter().find(|b| b.face_refs.contains(r) || b.edge_refs.contains(r)).map(|b| (b.id.clone(), b.name.clone())));
        let model_ref = model_ref.filter(|_| midpoint_of.is_none());
        let lit_model = model_ref.clone().filter(|_| hovered.is_none() && dim.is_none());
        let linear_model_edge = model_ref.as_ref().filter(|r| self.linear_edge_direction(r).is_some()).cloned();
        // A model face: Section view… and, planar, View normal to; no Curve/surface analysis… (live ctx-menus-1117 sk-model-face).
        let model_face = model_ref.clone().filter(|r| matches!(r, Reference::Face(_)));
        let planar_model_face = model_face.clone().filter(|r| self.frame_of_ref(r).is_some());
        // A plane under the cursor (live ui-parity sketch-empty-rclick-menu: the Front plane behind the sketch). The
        // sketch's own plane never hovers, yet with nothing else there it takes the right-click and is lit while the
        // menu is open (live qa walk 5 b-rclick-75-40, ctx-menus-1117 sk-empty, sk-tool-line-active).
        // A picture covers the plane: its own menu (live spline-image-1125 (9)).
        let image_at_cursor = self.sketch_data(cx).and_then(|d| {
            let ed = self.sketch.as_ref()?;
            let (bottom, _) = crate::sketch_mode::image_under(&d, ed.cursor?)?;
            d.image_of_entity(bottom)
        });
        let own_plane = (self.hover.is_none() && image_at_cursor.is_none()).then(|| self.own_plane_under_pointer(cx)).flatten();
        // While a spline is drawn no plane is lit (live2 11-17 tools-planes), yet its menu is the plane's under the
        // pointer (live sketch-spline-menu-confirm: Hide Front plane): the pick there.
        let drawing = self.sketch.as_ref().is_some_and(|s| s.tool.draws());
        let picked = || self.ui.sketch_gpu_hover.filter(|_| drawing).and_then(|(_, id)| self.built.as_ref()?.picks.get(id?).map(|t| t.reference.clone()));
        let plane_ref = self.hover.clone().or_else(picked).or_else(|| own_plane.clone()).filter(|r| hovered.is_none() && dim.is_none() && matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }));
        let own_plane_unhidable = self.sketch.as_ref().is_some_and(|s| s.tool == Tool::Dimension) && plane_ref.as_ref().is_some_and(|r| self.is_own_sketch_plane(r, cx));
        let plane_name = plane_ref.as_ref().map(|r| self.labeler(cx)(r)).unwrap_or_default();
        let lit_plane = own_plane.filter(|r| plane_ref.as_ref() == Some(r));
        let sketch_name = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.name.clone()).unwrap_or_else(|| "sketch".into());
        let this_sketch = self.sketch.as_ref().map(|e| e.feature);
        let other_sketches = self.display.sketches.iter().any(|s| Some(s.feature) != this_sketch);
        let Some(ed) = &mut self.sketch else { return };
        let pivot = ed.cursor.map(|p| ed.frame.to_world(p));
        // The menu acts on the selection and the entity under the cursor, which joins the selection only when an item
        // runs (live ui-parity sketch-entity-copy-paste: the right-click and Copy sketch entities select nothing).
        let added = hovered.filter(|h| !ed.selection.contains(h));
        if let Some(h) = added {
            ed.selection.push(h);
        }
        let n = ed.selection.len();
        let tool = ed.tool;
        let drawing_spline = matches!(tool, Tool::Spline | Tool::Bezier) && !ed.clicks_empty();
        let tool_active = tool != Tool::Select && !drawing_spline;
        // Live's headers (sketch-tools-1123): "Escape arc", "Escape fillet", "Escape chamfer", "Escape use".
        let tool_name = match tool {
            Tool::Arc3 => "arc".to_string(),
            Tool::Fillet => "fillet".to_string(),
            Tool::Chamfer => "chamfer".to_string(),
            Tool::Use => "use".to_string(),
            _ => tool.label().split(" (").next().unwrap_or("tool").to_lowercase(),
        };
        // A single selected line: Align view with vertical axis (tool menu).
        let (sel0, frame) = ((n == 1).then(|| ed.selection[0]), ed.frame);
        let single_line = sel0.zip(self.sketch_data(cx)).and_then(|(e, d)| match d.sketch.curve(e)? {
            noshape_sketch::Curve2::Line { a, b } => Some(frame.to_world(b) - frame.to_world(a)),
            _ => None,
        });
        let curves_selected = self.sketch_data(cx).is_some_and(|d| self.sketch.as_ref().is_some_and(|ed| ed.selection.iter().any(|e| d.sketch.curve(*e).is_some())));
        // Live (behaviours "skasm (2026-10-27) sketch point menus"): curves
        // only get Construction / Extrude / Revolve; curve endpoints only get
        // neither Copy nor Transform.
        let all_curves = n > 0 && self.sketch_data(cx).is_some_and(|d| self.sketch.as_ref().is_some_and(|ed| ed.selection.iter().all(|e| d.sketch.curve(*e).is_some())));
        let only_endpoints = n > 0 && self.sketch_data(cx).is_some_and(|d| self.sketch.as_ref().is_some_and(|ed| ed.selection.iter().all(|e| d.sketch.curve(*e).is_none() && !d.sketch.users_of_point(*e).is_empty())));
        let has_clip = Self::clipboard_has_sketch_entities(cx);
        // Live (spline-image-1125): a selected spline's menu starts with Insert spline points (not a used one's: live
        // sketch-used-rclick-menu-spline s81); an image's (its edge selected, or nothing hit on the picture) has Edit
        // image and Switch to <its file tab> after Confirm.
        let (spline_sel, image_menu, text_menu) = self.sketch_data(cx).zip(self.sketch.as_ref()).map(|(d, ed)| {
            let spline = n == 1
                && !tool_active
                && matches!(d.sketch.kind(ed.selection[0]), Some(noshape_sketch::EntityKind::FitSpline | noshape_sketch::EntityKind::BSpline))
                && d.sketch.entity(ed.selection[0]).is_some_and(|e| !e.external);
            let image = if n == 0 { image_at_cursor.filter(|_| hovered.is_none() && dim.is_none()) } else { ed.selection.iter().find_map(|e| d.image_of_entity(*e)) };
            let image = image.filter(|_| !tool_active).and_then(|id| {
                let name = d.images.iter().find(|i| i.id == id)?.name.clone();
                let tab = self.doc.read(cx).session.doc.tabs.iter().find(|t| matches!(&t.content, noshape_model::document::TabContent::File(f) if f.file_name == name)).map(|t| (t.id, t.name.clone()));
                Some((id, tab))
            });
            // A text right-clicked or selected alone: Edit text after Confirm (live text23-edit-rclick).
            let text = ed.selection.iter().map(|e| d.text_of_entity(*e)).collect::<Option<std::collections::BTreeSet<_>>>()
                .filter(|t| t.len() == 1 && !tool_active)
                .and_then(|t| t.first().copied());
            (spline, image, text)
        }).unwrap_or_default();
        if let Some(h) = added
            && let Some(ed) = &mut self.sketch
        {
            ed.selection.retain(|e| *e != h);
        }
        let take_added = move |this: &mut Self| {
            if let Some(h) = added
                && let Some(ed) = &mut this.sketch
                && !ed.selection.contains(&h)
            {
                ed.selection.push(h);
            }
        };
        // A sketch text's menu (live hm1217-tdel-dt-n1 s40): Edit text, Extrude…, Revolve…, the sketches' Hide,
        // Curve/surface analysis…, Section view… and View normal to through its plane; no Copy / Transform or Construction.
        // Right-clicked on a letter's outline (live tx186-edit-bold s45): Curve/surface analysis… in their place.
        let is_text = text_menu.is_some();
        // The whole text lit (a letter's region under the pointer): the right-click also preselects the text's curve there, a
        // letter's outline or a box line in reach, and Delete counts it (live2 c293: 0 to 5 px "Delete 2 sketch entities",
        // 8 px "Delete sketch entity").
        let whole_text = matches!(&self.hover, Some(Reference::SketchRegion { key, .. }) if text_letter_glyph(key).is_some());
        // The text's box line within `reach` px: its direction in the world.
        let box_line_near = |t: u32, reach: f64| {
            let (ed, d) = (self.sketch.as_ref()?, self.sketch_data(cx)?);
            let (p, m) = (ed.cursor?, ed.screen_metric()?);
            let off = |l: &noshape_sketch::EntityId| d.sketch.screen_distance_to(*l, p, &m).filter(|x| *x <= ed.world_per_px * reach);
            let line = d.texts.iter().filter(|x| x.id == t).flat_map(|x| x.box_lines.iter()).map(|l| noshape_sketch::EntityId(*l)).filter_map(|l| off(&l).map(|x| (l, x))).min_by(|a, b| a.1.total_cmp(&b.1))?.0;
            let (a, b) = d.sketch.endpoints(line)?;
            Some(ed.frame.to_world(d.sketch.point(b)?) - ed.frame.to_world(d.sketch.point(a)?))
        };
        let preselected = text_menu.filter(|_| whole_text).is_some_and(|t| self.text_outline_near(t) || box_line_near(t, 6.0).is_some());
        // Its box's line beside the pointer (the four sides and the upright middle) is taken before a letter's curve, and before
        // a straight letter edge 2 px off or more: that line lights, with Copy, Transform and Align view with vertical axis
        // (live hm1217-tdel-dt 0, 2 and 3.2 px over the bottom line, not 5.8; hm1217-tdel-i on the middle, hm1217-tcnt-il).
        let box_line = text_menu.and_then(|t| box_line_near(t, 5.0).filter(|_| self.text_outline_line_near(t, 1.8).is_none()));
        let text_face = box_line.is_none() && text_menu.is_some_and(|t| !self.text_outline_near(t));
        let text_line = text_menu.filter(|_| !text_face).and_then(|t| box_line.or_else(|| self.text_outline_line_near(t, 6.0)));
        let text_plane = self.edit.as_ref().filter(|_| text_face).and_then(|e| e.dialog.read(cx).feature.params.query("sketchPlane").first().cloned());
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, window, cx| {
            let v = view.clone();
            let item = |label: &str, f: SketchMenuAction| {
                let v = v.clone();
                // The view, hide and Select other… rows leave the right-clicked entity unselected (live2
                // sketch-used-line-menu-rows: Zoom to fit, Zoom to selection, Hide other sketches; Extrude… and the
                // analysis keep it).
                let keeps = !["Zoom to fit", "Zoom to selection", "Select other…", "Align view with vertical axis", "View normal to", "View normal to sketch plane", "Hide other sketches", "Hide all sketches"].contains(&label);
                crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, window, cx| v.update(cx, |this, cx| {
                    this.close_context_menu_in(window, cx);
                    take_added(this);
                    f(this, window, cx);
                    if let Some(h) = added.filter(|_| !keeps)
                        && let Some(ed) = &mut this.sketch
                    {
                        ed.selection.retain(|e| *e != h);
                    }
                }))
            };
            // A tool is active: "Escape <tool>" first, and the first Esc
            // exits the tool with the menu left open (live sketch/400–406).
            if tool_active {
                m = m.item(item(&format!("Escape {tool_name}"), Box::new(|this, _, cx| this.set_tool(Tool::Select, cx))));
                let v = v.clone();
                m = m.on_first_escape(move |_, cx| v.update(cx, |this, cx| this.set_tool(Tool::Select, cx)));
            }
            if let Some(cid) = dim.filter(|_| !dim_items.is_empty()) {
                let configure: Vec<(String, String)> = dim_items.iter().filter_map(|(l, a)| l.strip_prefix(CONFIGURE_SUBMENU).map(|n| (n.to_string(), a.clone()))).collect();
                if !configure.is_empty() {
                    let vs = v.clone();
                    m = m.submenu("Configure dimension", window, cx, move |mut sm, _, _| {
                        for (name, action) in &configure {
                            let (v, action) = (vs.clone(), action.clone());
                            sm = sm.item(crate::os_menu::OsMenuItem::new(name.clone()).on_click(move |_, w, cx| v.update(cx, |this, cx| {
                                this.close_context_menu(cx);
                                this.dim_menu_action(cid, &action, w, cx);
                            })));
                        }
                        sm
                    });
                }
                for (label, action) in dim_items.iter().filter(|(l, _)| !l.starts_with(CONFIGURE_SUBMENU)) {
                    let action = action.clone();
                    m = m.item(item(label, Box::new(move |this, w, cx| this.dim_menu_action(cid, &action, w, cx))));
                }
                m = m.separator();
            }
            // A spline being drawn: Confirm spline / bezier first, then Confirm <sketch> (live sketch-spline-menu-confirm).
            if drawing_spline {
                let confirm = || -> SketchMenuAction {
                    Box::new(|this, w, cx| {
                        if let Some(out) = this.with_sketch(cx, |ed, data| ed.confirm_spline(data)) {
                            this.apply_outcome(out, w, cx);
                        }
                    })
                };
                m = if tool == Tool::Spline { m.item(item("Confirm spline", confirm())) } else { m.item(item("Confirm bezier", confirm())) };
            }
            if spline_sel {
                m = m.item(item("Insert spline points", Box::new(|this, _, cx| this.set_tool(Tool::SplinePoint, cx))));
            }
            m = m.item(item(&format!("Confirm {sketch_name}"), Box::new(|this, window, cx| this.accept_edit(false, window, cx))));
            if let Some(id) = text_menu {
                m = m.item(item("Edit text", Box::new(move |this, _, cx| this.edit_text_from_menu(id, cx))));
            }
            if let Some((id, tab)) = image_menu.clone() {
                m = m.item(item("Edit image", Box::new(move |this, _, cx| this.edit_image(id, cx))));
                if let Some((tab, name)) = tab {
                    m = m.item(item(&format!("Switch to {name}"), Box::new(move |_, _, cx| cx.emit(super::PartStudioEvent::ActivateTab(tab)))));
                }
            }
            m = m.separator();
            // Live Onshape order (sketch/31, 37, 204): Confirm | Use | copy &
            // transform | analysis | selection | zoom & view | delete.
            if model_ref.is_some() && tool != Tool::Use {
                // The right-clicked geometry (the cursor is on the menu by the time its row is clicked).
                let used = model_ref.clone();
                m = m
                    .item(item("Use", Box::new(move |this, w, cx| {
                        if let Some(r) = used.clone() {
                            this.use_reference(r, w, cx);
                        }
                    })))
                    .separator();
            }
            if model_edge && n == 0 {
                if let Some((b, name)) = model_body.clone() {
                    let (b1, b2, b3) = (b.clone(), b.clone(), b);
                    m = m.item(item(&format!("Hide {name}"), Box::new(move |this, _, cx| {
                        this.set_part_hidden(&b1, true, cx);
                        this.hover = None;
                    })).icon_name("eye-off"));
                    if model_face.is_none() && let Some(r) = model_ref.clone() {
                        m = m.item(item("Curve/surface analysis…", Box::new(move |this, w, cx| {
                            this.selection = vec![r.clone()];
                            this.curve_analysis_from_menu(w, cx);
                        })));
                    }
                    m = m.item(item("Isolate…", Box::new(move |this, w, cx| {
                        let previous = std::mem::replace(&mut this.selection, vec![Reference::Body(b2.clone())]);
                        this.hover = None;
                        this.isolate(super::behaviors::IsolateMode::Isolate, w, cx);
                        this.selection = previous;
                    })));
                    m = m.item(item("Make transparent…", Box::new(move |this, w, cx| {
                        let previous = std::mem::replace(&mut this.selection, vec![Reference::Body(b3.clone())]);
                        this.hover = None;
                        this.isolate(super::behaviors::IsolateMode::Transparent, w, cx);
                        this.selection = previous;
                    })));
                    if let Some(f) = model_face.clone() {
                        m = m.item(item("Section view…", Box::new(move |this, w, cx| this.section_through(f.clone(), w, cx))).icon_name("menu-section-view"));
                    }
                } else {
                    m = m.item(item("Curve/surface analysis…", Box::new(|this, w, cx| this.curve_analysis_from_menu(w, cx))));
                }
                m = m.separator();
                m = m.item(item("Clear selection", Box::new(|this, _, cx| {
                    this.selection.clear();
                    if let Some(ed) = &mut this.sketch {
                        ed.selection.clear();
                    }
                    this.refresh_scene(false, cx);
                    cx.notify();
                })));
                // (A midpoint's Select ▸ holds only Create selection….)
                if let Some(r) = model_ref.clone().or_else(|| midpoint_of.clone()) {
                    let criteria: &[noshape_model::select::Criterion] = if midpoint_of.is_some() {
                        &[]
                    } else if matches!(r, Reference::Face(_)) {
                        &noshape_model::select::Criterion::FACE
                    } else {
                        &noshape_model::select::Criterion::SKETCH_EDGE
                    };
                    let vs = v.clone();
                    m = m.submenu("Select", window, cx, move |mut sm, _, _| {
                        for c in criteria {
                            let (v, r, c) = (vs.clone(), r.clone(), *c);
                            sm = sm.item(crate::os_menu::OsMenuItem::new(c.label()).on_click(move |_, _, cx| v.update(cx, |this, cx| {
                                this.close_context_menu(cx);
                                this.select_related(&r, c, cx);
                            })));
                        }
                        let v = vs.clone();
                        sm.item(crate::os_menu::OsMenuItem::new("Create selection…").on_click(move |_, _, cx| v.update(cx, |this, cx| {
                            this.close_context_menu(cx);
                            this.open_create_selection_at(this.ui.menu_pos, cx);
                        })))
                    });
                }
                m = m.item(item("Select other…", Box::new(|this, _, cx| this.select_other_from_menu(cx))));
                m = m.separator();
                m = m.item(item("Zoom to fit", Box::new(|_, window, cx| window.dispatch_action(Box::new(ZoomToFit), cx))));
                if let Some(r) = model_ref.clone() {
                    m = m.item(item("Zoom to selection", Box::new(move |this, _, cx| {
                        let previous = std::mem::replace(&mut this.selection, vec![r.clone()]);
                        this.zoom_to_selection(cx);
                        this.selection = previous;
                    })));
                }
                if let Some(f) = planar_model_face.clone() {
                    m = m.item(item("View normal to", Box::new(move |this, _, cx| {
                        let previous = std::mem::replace(&mut this.selection, vec![f.clone()]);
                        this.view_normal(cx);
                        this.selection = previous;
                    })));
                }
                m = m.item(item("View normal to sketch plane", Box::new(move |this, _, cx| this.view_sketch_normal_from_menu(pivot, cx))));
                if let Some(r) = linear_model_edge.clone() {
                    m = m.item(item("Align view with vertical axis", Box::new(move |this, _, cx| this.align_view_vertical(&r, cx))));
                }
                return m;
            }
            if let Some(r) = plane_ref.clone().filter(|_| n == 0) {
                let (rh, ro, rs, rz, rn, rf) = (r.clone(), r.clone(), r.clone(), r.clone(), r.clone(), r);
                if has_clip {
                    m = m.item(item("Paste sketch entities", Box::new(|this, w, cx| this.paste_sketch_entities(w, cx))));
                }
                // With Dimension on, the sketch's own plane has no Hide row of its own (live hd468-line-rclick: a
                // right-click on Top in a sketch on Top gives "Hide other planes" first; the Line tool keeps it,
                // ctx-menus-1117 sk-tool-line-active).
                if !own_plane_unhidable {
                    m = m.item(item(&format!("Hide {plane_name}"), Box::new(move |this, _, cx| {
                        this.set_visibility(std::slice::from_ref(&rh), true, cx);
                        this.hover = None;
                    })).icon_name("eye-off"));
                }
                m = m
                    .item(item("Hide other planes", Box::new(move |this, _, cx| this.hide_planes(Some(&ro), cx))))
                    .item(item("Hide all planes", Box::new(|this, _, cx| this.hide_planes(None, cx))))
                    .item(item("Section view…", Box::new(move |this, w, cx| this.section_through(rs.clone(), w, cx))).icon_name("menu-section-view"))
                    .separator()
                    .item(item("Clear selection", Box::new(|this, _, cx| {
                        this.selection.clear();
                        this.refresh_scene(false, cx);
                        cx.notify();
                    })));
                let vs = v.clone();
                m = m.submenu("Select", window, cx, move |mut sm, _, _| {
                    for c in noshape_model::select::Criterion::FACE {
                        let (v, r) = (vs.clone(), rf.clone());
                        sm = sm.item(crate::os_menu::OsMenuItem::new(c.label()).on_click(move |_, _, cx| v.update(cx, |this, cx| {
                            this.close_context_menu(cx);
                            this.select_related(&r, c, cx);
                        })));
                    }
                    let v = vs.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Create selection…").on_click(move |_, _, cx| v.update(cx, |this, cx| {
                        this.close_context_menu(cx);
                        this.open_create_selection_at(this.ui.menu_pos, cx);
                    })))
                });
                return m
                    .item(item("Select other…", Box::new(|this, _, cx| this.select_other_from_menu(cx))))
                    .separator()
                    .item(item("Zoom to fit", Box::new(|_, window, cx| window.dispatch_action(Box::new(ZoomToFit), cx))))
                    .item(item("Zoom to selection", Box::new(move |this, _, cx| {
                        let previous = std::mem::replace(&mut this.selection, vec![rz.clone()]);
                        this.zoom_to_selection(cx);
                        this.selection = previous;
                    })))
                    .item(item("View normal to", Box::new(move |this, _, cx| {
                        let previous = std::mem::replace(&mut this.selection, vec![rn.clone()]);
                        this.view_normal(cx);
                        this.selection = previous;
                    })))
                    .item(item("View normal to sketch plane", Box::new(move |this, _, cx| this.view_sketch_normal_from_menu(pivot, cx))));
            }
            if only_endpoints {
                if has_clip {
                    m = m.item(item("Paste sketch entities", Box::new(|this, w, cx| this.paste_sketch_entities(w, cx))));
                }
            } else if is_text && box_line.is_none() {
            } else if n > 0 {
                m = m.item(item("Copy sketch entities", Box::new(move |this, _, cx| {
                    let text = this.sketch_data(cx).and_then(|d| this.sketch.as_ref()?.copy_selection(&d));
                    if let Some(text) = text {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                    // (Copying selects nothing: live.)
                    if let Some(h) = added
                        && let Some(ed) = &mut this.sketch
                    {
                        ed.selection.retain(|e| *e != h);
                    }
                })));
                if has_clip {
                    m = m.item(item("Paste sketch entities", Box::new(|this, w, cx| this.paste_sketch_entities(w, cx))));
                }
                if !tool_active {
                    m = m.item(item("Transform sketch entities", Box::new(|this, _, cx| this.set_tool(Tool::Transform, cx))));
                }
            } else {
                m = m.item(item("Copy sketch", Box::new(|this, _, cx| {
                    let text = this.sketch_data(cx).and_then(|d| {
                        let ed = this.sketch.as_mut()?;
                        let previous = std::mem::replace(&mut ed.selection, d.sketch.entities().map(|e| e.id).collect());
                        let text = ed.copy_selection(&d);
                        ed.selection = previous;
                        text
                    });
                    if let Some(text) = text {
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }
                })));
            }
            if has_clip && n == 0 {
                m = m.item(item("Paste sketch entities", Box::new(|this, w, cx| this.paste_sketch_entities(w, cx))));
            }
            // Live (behaviours "qa4 round 5 s5 driven dims", a selected line,
            // SK-LINE-MENU): Construction | Extrude…, Revolve… | Hide other
            // sketches, Hide all sketches, Curve/surface analysis… (no
            // Section view…); only for curves.
            if all_curves && !tool_active && !is_text {
                m = m.separator().item(item("Construction", Box::new(|this, w, cx| this.toggle_construction(w, cx))));
                // Live (dk-976): with the tools' icons.
            }
            if all_curves && !tool_active && box_line.is_none() {
                m = m.separator().item(item("Extrude…", Box::new(|_, w, cx| w.dispatch_action(Box::new(Extrude), cx))).icon_name("extrude")).item(item("Revolve…", Box::new(|_, w, cx| w.dispatch_action(Box::new(Revolve), cx))).icon_name("revolve"));
            }
            m = m.separator();
            if n == 0 {
                m = m.item(item("Show all", Box::new(|this, _, cx| this.show_everything(cx))));
            }
            // When the Part Studio has another sketch, shown or not (live ctx-menus-1117 sk-line*, qa
            // MENU-SK-HIDE-SKETCHES); not in its only sketch (live behaviours "qa4 r5 s6b" (5)).
            if n > 0 && !tool_active && other_sketches {
                m = m.item(item("Hide other sketches", Box::new(move |this, _, cx| this.hide_sketches(this_sketch, cx)))).item(item("Hide all sketches", Box::new(|this, _, cx| this.hide_sketches(None, cx))));
            }
            // (Live hm1217-tdel-dt-n1 s40, a DOM read: the face's Curve/surface analysis… before Section view….)
            if let Some(r) = text_plane.clone().filter(|_| !tool_active) {
                m = m.item(item("Curve/surface analysis…", Box::new(|this, w, cx| this.curve_analysis_from_menu(w, cx))));
                m = m.item(item("Section view…", Box::new(move |this, w, cx| this.section_through(r.clone(), w, cx))).icon_name("menu-section-view"));
            }
            if !tool_active && !text_face && (n == 0 || curves_selected) {
                m = m.item(item("Curve/surface analysis…", Box::new(|this, w, cx| this.curve_analysis_from_menu(w, cx))));
            }
            if n > 0 {
                m = m.separator();
                m = m.item(item("Clear selection", Box::new(|this, _, cx| {
                    if let Some(ed) = &mut this.sketch {
                        ed.selection.clear();
                        ed.selected_constraints.clear();
                    }
                    this.refresh_scene(false, cx);
                    cx.notify();
                })));
                let vs = v.clone();
                m = m.submenu("Select", window, cx, move |mut sm, _, _| {
                    // Only a selection with a curve gets the related rows: a point alone has "Create selection…" (live
                    // sketch-used-select-submenu-arc s83, the used arc's midpoint; live/skasm/used-arc-select-1203).
                    for how in noshape_sketch::RelatedSelection::ALL.into_iter().filter(|_| curves_selected) {
                        let v = vs.clone();
                        sm = sm.item(crate::os_menu::OsMenuItem::new(how.label()).on_click(move |_, _, cx| v.update(cx, |this, cx| {
                            this.close_context_menu(cx);
                            take_added(this);
                            if let Some(d) = this.sketch_data(cx)
                                && let Some(ed) = &mut this.sketch
                            {
                                ed.selection = d.sketch.select_related(&ed.selection, how);
                            }
                            this.refresh_scene(false, cx);
                            cx.notify();
                        })));
                    }
                    let v = vs.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Create selection…").on_click(move |_, _, cx| v.update(cx, |this, cx| {
                        this.close_context_menu(cx);
                        this.open_create_selection_at(this.ui.menu_pos, cx);
                    })))
                });
            } else {
                // Nothing selected: only "Create selection…" (live
                // menus/rmb-sketch-empty-select-submenu.png), after a
                // separator (live rmb-sketch-linetool-empty).
                m = m.separator();
                let vs = v.clone();
                m = m.submenu("Select", window, cx, move |sm, _, _| {
                    let v = vs.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Create selection…").on_click(move |_, _, cx| v.update(cx, |this, cx| {
                        this.close_context_menu(cx);
                        this.open_create_selection_at(this.ui.menu_pos, cx);
                    })))
                });
            }
            m = m.item(item("Select other…", Box::new(|this, _, cx| this.select_other_from_menu(cx))));
            m = m.separator();
            m = m.item(item("Zoom to fit", Box::new(|_, window, cx| window.dispatch_action(Box::new(ZoomToFit), cx))));
            if curves_selected {
                m = m.item(item("Zoom to selection", Box::new(|this, _, cx| {
                    let Some(ed) = &this.sketch else { return };
                    let refs = ed.selection.iter().map(|e| Reference::SketchEntity { sketch: ed.feature, entity: e.0 }).collect();
                    let previous = std::mem::replace(&mut this.selection, refs);
                    this.zoom_to_selection(cx);
                    this.selection = previous;
                })));
            }
            let normal = || -> SketchMenuAction {
                Box::new(|this, _, cx| {
                    let prev = std::mem::take(&mut this.selection);
                    this.view_normal(cx);
                    this.selection = prev;
                })
            };
            if text_face {
                m = m.item(item("View normal to", normal()));
            }
            m = m.item(item("View normal to sketch plane", Box::new(move |this, _, cx| this.view_sketch_normal_from_menu(pivot, cx))));
            if let Some(d) = single_line.filter(|_| !is_text).or(text_line) {
                m = m.item(item("Align view with vertical axis", Box::new(move |this, _, cx| {
                    let cam = this.viewport.read(cx).camera;
                    let fwd = cam.forward();
                    let Some(mut up) = (d - fwd * d.dot(fwd)).try_normalize() else { return };
                    if up.dot(cam.up()) < 0.0 {
                        up = -up;
                    }
                    this.viewport.update(cx, |vp, cx| vp.animate_to_direction(fwd, up, cx));
                })));
            }
            if let Some(cid) = dim.filter(|_| !dim_is_dimension && n > 0 && !tool_active) {
                // A glyph right-clicked with entities selected: the glyph's constraint joins them (live cm1216-sk-constraint
                // s58, a line selected: "Delete 2 sketch entities").
                let label = format!("Delete {} sketch entities", n + 1);
                m = m.separator().item(item(&label, Box::new(move |this, w, cx| {
                    if let Some(ed) = &mut this.sketch
                        && !ed.selected_constraints.contains(&cid)
                    {
                        ed.selected_constraints.push(cid);
                    }
                    this.sketch_delete(w, cx)
                })).icon_name("menu-delete"));
            } else if let Some(cid) = dim {
                let label = if dim_is_dimension { "Delete dimension" } else { "Delete sketch entity" };
                m = m.separator().item(item(label, Box::new(move |this, w, cx| this.dim_menu_action(cid, "delete", w, cx))).icon_name("menu-delete"));
            } else if n > 0 && !tool_active {
                let n = n + usize::from(preselected);
                let label = if n == 1 { "Delete sketch entity".to_string() } else { format!("Delete {n} sketch entities") };
                m = m.separator().item(item(&label, Box::new(|this, w, cx| this.sketch_delete(w, cx))).icon_name("menu-delete"));
            }
            m
        });
        let sub = cx.subscribe_in(&menu, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.close_context_menu_in(window, cx));
        let focus = menu.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.ui.menu_focus = Some(focus);
        self.context_menu = Some((position, menu, sub));
        // The right-clicked model edge or face stays lit while the menu is open (live workflow 05 step 4).
        self.ui.menu_target = lit_plane.or(lit_model);
        // The menu ends the sketch hover: its glyph row lingers from now, gone before the menu's next click (live
        // sketch-entity-copy-paste: no glyph under the next right-click 45 px off the line).
        if let Some(e) = self.sketch.as_mut().and_then(|ed| ed.hover.take()) {
            self.linger_glyphs(e, cx);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The open sketch's own shown plane under the pointer, inside its square.
    fn own_plane_under_pointer(&self, cx: &App) -> Option<Reference> {
        let ed = self.sketch.as_ref()?;
        let vp = self.viewport.read(cx);
        let (origin, dir) = vp.ray(vp.pointer_position());
        let at = ed.frame.intersect_ray(origin, dir)?;
        self.display.planes.iter().find(|q| {
            let l = at - q.frame.origin;
            !q.hidden && self.is_own_sketch_plane(&q.reference, cx) && (l.dot(q.frame.x) - q.center.x).abs() <= q.half_width && (l.dot(q.frame.y) - q.center.y).abs() <= q.half_height
        }).map(|q| q.reference.clone())
    }

    /// Sketch keyboard actions on the view root.
    pub(super) fn with_sketch_actions(&mut self, root: Div, cx: &mut Context<Self>) -> AnyElement {
        if self.sketch.is_none() {
            // Alt down / up re-hovers at once (live: the pre-highlight goes
            // through a see-through part as soon as Alt goes down).
            return root
                .on_modifiers_changed(cx.listener(|this, ev: &ModifiersChangedEvent, _, cx| {
                    if ev.modifiers.alt != this.ui.alt_held {
                        this.ui.alt_held = ev.modifiers.alt;
                        if this.rehover(cx) {
                            this.refresh_scene(false, cx);
                        }
                    }
                }))
                .into_any_element();
        }
        root.on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.sketch_key_down(ev, window, cx)))
            .on_modifiers_changed(cx.listener(|this, ev: &ModifiersChangedEvent, _, cx| {
                let shift = ev.modifiers.shift;
                let alt = ev.modifiers.alt;
                let cursor = this.sketch.as_ref().and_then(|s| s.cursor);
                let _ = this.with_sketch(cx, |ed, data| ed.modifiers_changed(data, shift, alt));
                if !shift && let Some(p) = cursor
                    && let Some(snap) = this.model_snap(p, this.viewport.read(cx))
                    && let Some(ed) = &mut this.sketch
                {
                    ed.apply_external_snap(snap);
                }
                this.refresh_scene(false, cx);
                cx.notify();
            }))

            // Sketch versions of the document-level commands (capture phase,
            // before the Part Studio handles them).
            // Tab / Shift+Tab with no value box input open: the other hint is
            // the active box, nothing applied (live).
            .on_action(cx.listener(|this, _: &SketchHintTab, window, cx| this.sketch_tab(1, window, cx)))
            .on_action(cx.listener(|this, _: &SketchHintBackTab, window, cx| this.sketch_tab(-1, window, cx)))
            .on_action(cx.listener(|this, _: &SketchHelp, _, cx| {
                let tool = this.sketch.as_ref().and_then(|ed| if ed.tool == Tool::Select { ed.last_tool } else { Some(ed.tool) });
                noshape_app_core::help::open(tool.map_or(SKETCH_HELP, Tool::help_title), cx);
            }))
            .capture_action(cx.listener(|this, _: &crate::actions::DialogTabPrev, _, cx| this.otf_hint_tab(-1, cx)))
            .capture_action(cx.listener(|this, _: &ClearSelection, _, cx| {
                if let Some(ed) = &mut this.sketch {
                    ed.selection.clear();
                    ed.selected_constraints.clear();
                    ed.selected_regions.clear();
                }
                this.selection.clear();
                this.refresh_scene(false, cx);
                cx.notify();
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &Accept, window, cx| {
                use crate::sketch_mode::EnterTarget as E;
                // A Section view dialog over the sketch takes Enter (as ✓).
                if this.ui.section_dialog.is_some() {
                    cx.stop_propagation();
                    this.close_section_dialog(true, window, cx);
                    return;
                }
                let Some(ed) = this.sketch.as_ref() else { return };
                // Live: Enter commits the step being set up and never accepts
                // the sketch (`SketchEditor::enter_target`).
                cx.stop_propagation();
                match ed.enter_target() {
                    E::Text => this.accept_sketch_text(window, cx),
                    E::Slot => {
                        if let Some(out) = this.with_sketch(cx, |ed, data| ed.commit_slot(data)) {
                            this.apply_outcome(out, window, cx);
                        }
                    }
                    E::Corner => {
                        if let Some(out) = this.with_sketch(cx, |ed, data| ed.commit_corner(data)) {
                            if out.changed {
                                this.hold_hover_after_corner(cx);
                            }
                            this.apply_outcome(out, window, cx);
                        }
                        // Enter opens the radius value box (live sketch/115).
                        this.sync_dim_edit(window, cx);
                    }
                    E::PolygonSides => {
                        if let Some(out) = this.with_sketch(cx, |ed, data| ed.finish_polygon(data)) {
                            this.apply_outcome(out, window, cx);
                        }
                    }
                    // Live (sketch-linear / circular-pattern-click-commit): Enter doesn't commit a pattern; a click on
                    // empty space does.
                    E::Pattern => {}
                    E::Offset => {
                        this.commit_sketch_offset(window, cx);
                        // Enter opens the distance value box (live, qa4 OFF-BOX).
                        this.sync_dim_edit(window, cx);
                    }
                    E::OnTheFly => {
                        // Live Onshape: Enter while drawing places the boxed
                        // value as a driving dimension; the tool keeps going.
                        match this.with_sketch(cx, |ed, data| ed.accept_otf(data)) {
                            Some(Err(e)) => {
                                if let Some(ed) = &mut this.sketch { ed.message = Some(e); }
                            }
                            Some(Ok(true)) => this.regen_sync(window, cx),
                            _ => {}
                        }
                        this.close_otf_input();
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }
                    // A bubble that stays until the sketch closes, through Escape and other tools (live2
                    // ev1214-session-bracket-variables s197-s215).
                    E::Constraint => {
                        if this.sketch.is_some() {
                            this.message = Some((FeatureStatus::Error, crate::sketch_mode::CONSTRAINT_NEEDS_SKETCH.into()));
                        }
                        cx.notify();
                    }
                    E::Nothing => {}
                }
            }))
            // Esc in a sketch cancels the tool / chain / selection, never the
            // sketch itself, even when the focus is in the Sketch dialog.
            .capture_action(cx.listener(|this, _: &Cancel, window, cx| {
                // Esc closes the S toolbar or Select other first (live), also
                // when the focus is in the Sketch dialog, whose own Cancel
                // would end the sketch.
                // A Section view dialog over the sketch closes first (as ✕), the sketch staying open.
                if this.sketch.is_some() && this.ui.section_dialog.is_some() {
                    this.close_section_dialog(false, window, cx);
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                    return;
                }
                // So does Isolate… / Make transparent… (live2 sketch-face-edge-menu-rows s37).
                if this.sketch.is_some() && this.exit_isolate(window, cx) {
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                    return;
                }
                // And an analysis panel, its curves unselected (live sketch-used-line-menu-rows s38).
                if this.sketch.is_some() && this.close_analysis_tool(cx) {
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                    return;
                }
                if this.sketch.is_some() && (this.ui.mini_toolbar.take().is_some() || this.ui.select_other.take().is_some()) {
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                // (Zoom to window goes first only with no tool on: a tool drops, the prompt staying, also with the focus in the
                // Sketch dialog, qa EV1212-SKETCH-ESCAPE-AFTER-KEYS-CANCELS-SKETCH.)
                let zoom_first = this.viewport.read(cx).zoom_window && this.sketch.as_ref().is_none_or(|ed| ed.tool == crate::sketch_mode::Tool::Select);
                let transient = this.shortcut_sheet.is_some() || this.context_menu.is_some() || this.ui.mini_toolbar.is_some() || this.ui.select_other.is_some() || this.ui.dependencies.is_some() || zoom_first;
                if !transient && this.sketch.is_some() {
                    if let Some(ui) = this.ui_mut() {
                        ui.degree_edit = None;
                        ui.tol_open = None;
                    }
                    if let Some(Some(out)) = this.with_sketch(cx, |ed, data| ed.escape_commit(data)) {
                        this.close_otf_input();
                        this.apply_outcome(out, window, cx);
                        window.focus(&this.focus, cx);
                        cx.stop_propagation();
                        return;
                    }
                    this.canvas_escape(window, cx);
                    this.sync_offset_input(window, cx);
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                }
            }))
            // Select other (`): the shared panel, the sketch's entities first (sketch_select_other).
            .capture_action(cx.listener(|this, _: &SelectOther, _, cx| {
                this.select_other(false, cx);
                cx.stop_propagation();
            }))
            // Live (shortcuts-sk-1118): Shift+N in a sketch edits the sketch dialog's name.
            .capture_action(cx.listener(|this, _: &RenameSelected, window, cx| {
                cx.stop_propagation();
                if let Some(d) = this.edit.as_ref().map(|e| e.dialog.clone()) {
                    d.update(cx, |d, cx| d.start_title_edit(window, cx));
                }
            }))
            // Live (shortcuts-sk-1118): Ctrl+M does nothing in a sketch (no Mate connector).
            .capture_action(cx.listener(|_, _: &MateConnectorTool, _, cx| cx.stop_propagation()))
            // Live (shortcuts-sk-1118): Shift+V closes the sketch (as ✓), then opens Named views.
            .capture_action(cx.listener(|this, _: &NamedViews, window, cx| {
                cx.stop_propagation();
                if this.named_views.is_none() {
                    this.finish_sketch(window, cx);
                }
                this.open_named_views(window, cx);
            }))
            .capture_action(cx.listener(|this, _: &Copy, _, cx| {
                let text = this.sketch_data(cx).and_then(|d| this.sketch.as_ref()?.copy_selection(&d));
                if let Some(text) = text {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &Paste, window, cx| {
                this.paste_sketch_entities(window, cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &SketchLine, _, cx| this.set_tool(Tool::Line, cx)))
            .on_action(cx.listener(|this, _: &SketchArc3, _, cx| this.set_tool(Tool::Arc3, cx)))
            .on_action(cx.listener(|this, _: &SketchCircle, _, cx| this.set_tool(Tool::Circle, cx)))
            .on_action(cx.listener(|this, _: &SketchCenterRectangle, _, cx| this.set_tool(Tool::CenterRect, cx)))
            .on_action(cx.listener(|this, _: &SketchCornerRectangle, _, cx| this.set_tool(Tool::CornerRect, cx)))
            .on_action(cx.listener(|this, _: &SketchPoint, _, cx| this.set_tool(Tool::Point, cx)))
            .on_action(cx.listener(|this, _: &SketchFillet, _, cx| this.set_tool(Tool::Fillet, cx)))
            .on_action(cx.listener(|this, _: &SketchOffset, window, cx| this.activate_tool(Tool::Offset, window, cx)))
            .on_action(cx.listener(|this, _: &SketchTrim, _, cx| this.set_tool(Tool::Trim, cx)))
            .on_action(cx.listener(|this, _: &SketchExtend, _, cx| this.set_tool(Tool::Extend, cx)))
            .on_action(cx.listener(|this, _: &SketchDimension, _, cx| this.set_tool(Tool::Dimension, cx)))
            .on_action(cx.listener(|this, _: &SketchUse, window, cx| {
                if !this.use_preselection(window, cx) {
                    this.set_tool(Tool::Use, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SketchConstruction, window, cx| this.toggle_construction(window, cx)))
            .on_action(cx.listener(|this, _: &SketchTangentArcToggle, _, cx| {
                if let Some(ed) = &mut this.sketch {
                    ed.toggle_tangent_arc();
                }
                this.refresh_scene(false, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ConstraintCoincident, w, cx| this.constraint(ConstraintTool::Coincident, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintConcentric, w, cx| this.constraint(ConstraintTool::Concentric, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintCurvature, w, cx| this.constraint(ConstraintTool::Curvature, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintEqual, w, cx| this.constraint(ConstraintTool::Equal, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintFix, w, cx| this.constraint(ConstraintTool::Fix, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintHorizontal, w, cx| this.constraint(ConstraintTool::Horizontal, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintVertical, w, cx| this.constraint(ConstraintTool::Vertical, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintMidpoint, w, cx| this.constraint(ConstraintTool::Midpoint, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintNormal, w, cx| this.constraint(ConstraintTool::Normal, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintParallel, w, cx| this.constraint(ConstraintTool::Parallel, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintPerpendicular, w, cx| this.constraint(ConstraintTool::Perpendicular, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintPierce, w, cx| this.constraint(ConstraintTool::Pierce, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintSymmetric, w, cx| this.constraint(ConstraintTool::Symmetric, w, cx)))
            .on_action(cx.listener(|this, _: &ConstraintTangent, w, cx| this.constraint(ConstraintTool::Tangent, w, cx)))
            .into_any_element()
    }
}

/// The dimension box still shows its committed text (Esc closes it at once).
fn dim_box_untouched(committed: Option<&str>, current: &str) -> bool {
    committed.is_some_and(|t| t.trim() == current.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live hm1226-strip-region and hm1224-thinmass s173: what a click takes on a strip's middle (its width,
    /// the middle's place in the pointer's pixel) and about a disc's centre (its radius, the pointer's way off its centre).
    /// (Left out: a 5 px disc 1 px inside its rim, half a pixel from tipping over.)
    #[test]
    fn a_pick_between_lines_takes_the_area_seen_beside_them() {
        let at = DVec2::splat(100.0);
        let mut wrong = Vec::new();
        for (wide, middle, both, strip) in [
            (3.05, -0.1, false, false), (3.44, -0.05, false, false), (4.08, 0.03, false, true), (4.08, 0.36, true, true),
            (5.14, 0.17, false, true), (6.11, 0.3, false, true), (6.86, 0.4, false, true), (8.15, -0.43, false, true),
            (8.15, 0.23, true, true), (10.27, -0.16, false, true), (20.54, 0.18, false, true),
        ] {
            let y = [100.0 + middle - wide / 2.0, 100.0 + middle + wide / 2.0];
            let lines = y.map(|y| [DVec2::new(0.0, y), DVec2::new(200.0, y)]);
            // (Above it a region; below it one too, or the block's end.)
            let got = area_seen_between(&REGIONS_SEEN, &lines, at, |q| if q.y > y[0] && q.y < y[1] { Some(0) } else if q.y < y[0] { Some(1) } else { both.then_some(2) });
            if (got == Some(0)) != strip {
                wrong.push(format!("a strip {wide} px wide: {got:?}"));
            }
        }
        for (r, off, inside) in [
            (2.0, 0.0, false), (2.0, 1.0, false), (2.0, 2.0, false), (3.0, 0.0, false), (3.0, 2.0, false), (3.0, 4.0, false),
            (5.0, 0.0, true), (5.0, 5.0, false), (5.0, 6.0, false), (8.0, 0.0, true), (8.0, 7.0, true), (8.0, 8.0, false), (8.0, 9.0, false),
        ] {
            let frac = if r == 2.0 { 0.13 } else if r == 5.0 { 0.18 } else { -0.32 };
            let c = DVec2::new(100.0 + frac - off, 100.08);
            let on = |k: usize| c + r * DVec2::from_angle(k as f64 * std::f64::consts::TAU / 64.0);
            let lines: Vec<[DVec2; 2]> = (0..64).map(|k| [on(k), on(k + 1)]).collect();
            let got = area_seen_between(&REGIONS_SEEN, &lines, at, |q| Some(usize::from(q.distance(c) > r)));
            if (got == Some(0)) != inside {
                wrong.push(format!("a disc of {r} px, {off} px off its centre: {got:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        // (Lines all over the square: nothing.)
        let hatch: Vec<[DVec2; 2]> = (0..20).map(|k| [DVec2::new(80.0, 90.0 + f64::from(k)), DVec2::new(120.0, 90.0 + f64::from(k))]).collect();
        assert_eq!(area_seen_between(&REGIONS_SEEN, &hatch, at, |_| Some(0)), None::<i32>);
    }

    /// A strip is as wide at every slant, wherever the pointer lies on it or just beside it; a corner and an edge alone are none.
    #[test]
    fn a_strips_width_is_measured_square_to_its_edges() {
        let at = DVec2::splat(100.0);
        for slant in [0.0_f64, 30.0, 60.0, 90.0, 137.0] {
            let along = DVec2::from_angle(slant.to_radians());
            let line = |middle: DVec2, by: f64| [middle + along.perp() * by - along * 200.0, middle + along.perp() * by + along * 200.0];
            for wide in [2.0, 3.19, 3.21, 8.0] {
                for off in [0.0, 0.4, -0.4, 0.5 + 0.4 / wide, -0.5 - 0.4 / wide] {
                    let c = at + along.perp() * (off * wide);
                    // (An edge seen end on, right at the pointer, and one across the strip's end.)
                    let lines = [line(c, -wide / 2.0), line(c, wide / 2.0), [at, at], [c + along * 6.0, c + along * 6.0 + along.perp() * wide / 2.0]];
                    let got = strip_width(&lines, at, |q| (q - c).dot(along.perp()).abs() < wide / 2.0);
                    assert!(got.is_some_and(|w| (w - wide).abs() < 1e-6), "{wide} px at {slant} degrees, {off} off: {got:?}");
                }
            }
            assert_eq!(strip_width(&[line(at, 1.0)], at, |_| true), None, "an edge alone");
            let corner = at + along.perp() - along * 2.0;
            let sides = [0.0_f64, -60.0].map(|a| [corner, corner + DVec2::from_angle((slant + a).to_radians()) * 200.0]);
            assert_eq!(strip_width(&sides, at, |_| true), None, "a corner of 60 degrees");
        }
    }
    // The glob import brings GPUI's `test` attribute; use the built-in one.
    use std::prelude::v1::test;

    /// Live batch 12 sketch-hover-over-a / -c: an over-constraining dimension red #cc0000 on a #d46c74 box; selected
    /// or hovered as any other.
    #[test]
    fn an_over_constraining_dimension_is_red_on_its_box() {
        if !noshape_ui_test_support::run_in_both_looks(module_path!(), "an_over_constraining_dimension_is_red_on_its_box", crate::theme::set_dark) {
            return;
        }
        let mut ed = SketchEditor::new(FeatureId(1), PlaneFrame::TOP);
        let (c, other) = (noshape_sketch::ConstraintId(7), noshape_sketch::ConstraintId(8));
        ed.conflicting.push(c);
        let (red, plain) = (dimension_label_colors(&ed, c, true, false), dimension_label_colors(&ed, other, true, false));
        ed.selected_constraints.push(c);
        let selected = dimension_label_colors(&ed, c, true, false);
        assert!(red.0.is_some() && plain.0.is_none(), "only the over-constraining one has a box: {red:?} {plain:?}");
        assert!(red.1.r > 0.6 && red.1.g < 0.2 && red.1.b < 0.2, "in red: {red:?}");
        assert!(selected.0.is_some() && selected.0 != red.0, "selected in another box: {selected:?}");
        if view_look::new_look() {
            return;
        }
        assert_eq!(red, (Some(rgb(0xd46c74)), rgb(0xcd0000)));
        assert_eq!(plain, (None, rgb(0x000000)));
        assert_eq!(selected, (Some(rgb(0xd5a364)), rgb(0x000000)));
    }

    #[test]
    fn toolbar_groups_cover_every_tool_once() {
        let tools: Vec<Tool> = all_sketch_tools().collect();
        let mut seen = std::collections::HashSet::new();
        for t in &tools {
            assert!(seen.insert(format!("{t:?}")), "{t:?} twice");
        }
        assert!(tools.contains(&Tool::InsertDxf) && tools.contains(&Tool::Chamfer) && tools.contains(&Tool::SplinePoint));
    }

    /// qa4 DIM-ESC-UNTOUCHED: Esc closes a box still showing its committed
    /// text; a changed one reverts first.
    #[test]
    fn dimension_box_escape_closes_only_when_untouched() {
        assert!(dim_box_untouched(Some("40 mm"), "40 mm"));
        assert!(dim_box_untouched(Some("40 mm"), " 40 mm "));
        assert!(!dim_box_untouched(Some("40 mm"), "45 mm"));
        assert!(!dim_box_untouched(None, "40 mm"));
    }
}

/// Dragging the sketch dimension box by its strip (the grab point in it).
#[derive(Clone)]
pub(super) struct DimBoxMove(std::sync::Arc<parking_lot::Mutex<Point<Pixels>>>);

struct DimBoxGhost;

impl Render for DimBoxGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A dimension label's text with its expression marker drawn as Onshape
/// does (live sketch/992): a variable's grey italic "ƒx", an expression's
/// italic "ƒ", left of the number.
/// A dimension label where it shows: viewport px (`at`), and as a model
/// point plus a px shift right (`anchor`, `shift`).
struct PlacedDimension {
    cid: noshape_sketch::ConstraintId,
    at: (f32, f32),
    anchor: DVec3,
    text: String,
    driving: bool,
    configured: bool,
}

/// Onshape: 16 px black value with no box at rest (the dimension line is
/// broken around it); hover / selected get a rounded `#d9bfa0` / `#d9a566`
/// box; driven values are `#666`; conflicts red.
/// Left / right padding of a pattern label's box.
const PATTERN_LABEL_PAD: f32 = 6.;

/// A sketch pattern's count or spacing label centred on `y` (live sketch-gaps2 / 3): black 16 px regular text on an
/// opaque box `h` px high (the count 28, the spacing 26) in the sketch plane's colour, which masks the dimension
/// line and the grid under it; as a dimension's label, tan (213, 189, 158) when hovered and orange
/// (213, 163, 100) once a click picked it (live 11-04 pattern manipulators, sketch-feel-1125).
fn pattern_label_box(y: f32, h: f32, picked: bool) -> Div {
    use crate::theme::{rgba, view};
    let look = &view().sketch_label;
    let (fill, text) = if picked { (look.selected.fill, look.selected.ink) } else { (look.rest, view().sketch.defined) };
    let label = pattern_label_frame(y, h).bg(rgba(fill)).text_size(noshape_ui::text_step(16.)).text_color(rgba(text));
    if picked { label } else { label.hover(|s| s.bg(rgba(look.hover.fill)).text_color(rgba(look.hover.ink))) }
}

/// Where a pattern's label stands, with nothing drawn.
fn pattern_label_frame(y: f32, h: f32) -> Div {
    div().absolute().top(px(y - h * 0.5)).h(px(h)).px(px(PATTERN_LABEL_PAD)).flex().items_center()
}

/// The outline of a dimension that has configurations.
fn configured_line() -> Rgba {
    gpui_kit::rgb_static(noshape_ui::t().dimension.configured.hex())
}

/// A text's colour at rest; `other`: in the ink for the part it lies on.
fn over_part(c: noshape_theme::Color, other: bool) -> Rgba {
    crate::theme::rgba(if other { view_look::other_ink(c) } else { c })
}

/// The rim round a text on a part.
fn text_rim(other: bool) -> Option<u32> {
    view_look::label_rim().map(|rim| if other { crate::theme::view().other_ink.rim.hex() } else { rim })
}

/// In the new look a value's box is a constraint tile's.
/// `other`: in the ink for the part it lies on.
fn dimension_label_colors(ed: &SketchEditor, cid: noshape_sketch::ConstraintId, driving: bool, other: bool) -> (Option<Rgba>, Rgba) {
    if view_look::new_look() {
        let (conflict, selected, hovered) = (ed.conflicting.contains(&cid), ed.selected_constraints.contains(&cid), ed.hover_constraint == Some(cid));
        if conflict || selected || hovered {
            let look = view_look::tile(conflict, false, selected, hovered);
            return (Some(rgb(look.fill)), rgb(look.ink));
        }
    }
    use crate::theme::{rgba, view};
    let boxed = |look: &noshape_theme::Tile| ((look.fill.a > 0.0).then(|| rgba(look.fill)), rgba(look.ink));
    let looks = &view().sketch_label;
    if ed.selected_constraints.contains(&cid) {
        boxed(&looks.selected)
    } else if ed.hover_constraint == Some(cid) {
        boxed(&looks.hover)
    } else {
        // Dark (live dk-933): white values, driven #ccc, conflicts #ff6b6b.
        let rgba = |c| over_part(c, other);
        // An over-constraining dimension: red on a #d46c74 box (live batch 12 sketch-hover-over-a / -c).
        if ed.conflicting.contains(&cid) {
            return boxed(&looks.conflict);
        }
        let dimension = &view().dimension;
        (None, rgba(if driving { dimension.driving } else { dimension.driven }))
    }
}

/// A label's text again under itself, moved out all round in the rim's colour.
fn ring_text(l: &mut noshape_render::overlay::Label, rim: u32, scale: f32) {
    let d = (crate::theme::view().sketch_mark.rim * scale).round() as i32;
    let c = rgb(rim);
    let around = [(-d, -d), (d, -d), (-d, d), (d, d)];
    let ring: Vec<_> = l.masks.iter().flat_map(|(m, at, _)| around.map(|(x, y)| (m.clone(), [at[0] + x, at[1] + y], [c.r, c.g, c.b, 1.0]))).collect();
    l.masks.splice(0..0, ring);
}

/// A rectangle's corners (in turn round it) rounded by `r`.
fn rounded(corners: Vec<DVec3>, r: f64) -> Vec<DVec3> {
    if r <= 0.0 {
        return corners;
    }
    const STEPS: usize = 6;
    let n = corners.len();
    let toward = |a: DVec3, b: DVec3| (b - a).normalize_or_zero() * r;
    (0..n)
        .flat_map(|k| {
            let (at, before, after) = (corners[k], corners[(k + n - 1) % n], corners[(k + 1) % n]);
            let (u, v) = (toward(at, before), toward(at, after));
            (0..=STEPS).map(move |i| {
                let (sin, cos) = (i as f64 / STEPS as f64 * std::f64::consts::FRAC_PI_2).sin_cos();
                at + u * (1.0 - sin) + v * (1.0 - cos)
            })
        })
        .collect()
}

fn dims_in_plane(ed: &SketchEditor, cam: &noshape_render::Camera) -> bool {
    cam.forward().dot(ed.frame.normal).abs() < 0.999 || cam.right().dot(ed.frame.x).abs() < 0.999
}

/// How far a value drawn in the sketch's plane takes the pointer there: beside its box, over and under its middle, in the
/// plane's own pixels (live2 dim-label-box-iso-1211: at 1115, 545 on screen lit over x 1076-1146 and y 536-558).
const PLANE_LABEL_BESIDE_PX: f64 = 4.0;
const PLANE_LABEL_ABOVE_PX: f64 = 16.0;
const PLANE_LABEL_BELOW_PX: f64 = 23.5;

/// Overlay label ids of the sketch's dimension labels (`Label::hit`).
const DIM_LABEL_HIT: u64 = 1 << 40;

fn dim_label_hit(cid: noshape_sketch::ConstraintId) -> u64 {
    DIM_LABEL_HIT | cid.0 as u64
}

/// The plate a dimension's value lies on, its middle and half size from the text box's: the text and about 6 px round it
/// (below it 14 px and less than 14.5 from the middle: live2 hm1224-dimown4, two takes).
fn dim_label_plate(middle: DVec2, half: DVec2) -> (DVec2, DVec2) {
    (middle + DVec2::new(0.0, 1.875), DVec2::new(half.x + 0.5, 12.375))
}

/// The dimension a label id is for.
fn dim_label_of(hit: u64) -> Option<noshape_sketch::ConstraintId> {
    (hit & !0xffff_ffff == DIM_LABEL_HIT).then_some(noshape_sketch::ConstraintId(hit as u32))
}

/// Offset's distance as drawn in the sketch's plane: under the pointer its box's fill and edge, and its text.
fn offset_label_colors(hot: bool, other: bool) -> (Option<(Rgba, Rgba)>, Rgba) {
    use crate::theme::{rgba, view};
    if !hot {
        return (None, over_part(view().sketch_tool.ink, other));
    }
    let look = &view().sketch_label.offset;
    (Some((rgba(look.fill), rgba(look.edge))), rgba(look.ink))
}

/// A marker beside its value: in the new look, on a lit box, in the value's own ink.
/// `other`: in the ink for the part it lies on.
fn marker_color(own: Rgba, boxed: bool, value: Rgba, other: bool) -> Rgba {
    if boxed && view_look::new_look() {
        value
    } else if other {
        over_part(crate::theme::view().dimension.driven, true)
    } else {
        own
    }
}

/// A label's ƒx (variable) / ƒ (expression) marker with its color, and the
/// value after it.
fn dim_label_marker(text: &str) -> (Option<(&'static str, Rgba)>, &str) {
    let look = &crate::theme::view().sketch_label;
    if let Some(rest) = text.strip_prefix(crate::sketch_mode::VARIABLE_MARK) {
        (Some(("ƒx", crate::theme::rgba(look.variable))), rest)
    } else if let Some(rest) = text.strip_prefix(crate::sketch_mode::EXPRESSION_MARK) {
        (Some(("ƒ", crate::theme::rgba(look.expression))), rest)
    } else {
        (None, text)
    }
}

fn dim_label_parts(text: String, color_of: impl Fn(Rgba) -> Rgba) -> Vec<AnyElement> {
    match dim_label_marker(&text) {
        (Some((t, color)), rest) => vec![div().italic().mr(noshape_ui::spaced(4.)).text_color(color_of(color)).child(t).into_any_element(), rest.to_string().into_any_element()],
        (None, _) => vec![text.into_any_element()],
    }
}

/// The dimension box's path for the Sketch dialog's Create variable popup.
const DIM_BOX_FIELD: &str = "__sketch_dimension";

/// The first `#name` in `text` that isn't a known variable.
fn unknown_variable(text: &str, vars: &std::collections::BTreeMap<String, noshape_units::Quantity>) -> Option<String> {
    let mut rest = text;
    while let Some(i) = rest.find('#') {
        let after = &rest[i + 1..];
        let end = after.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(after.len());
        let name = &after[..end];
        if noshape_model::variable_table::is_identifier(name) && !vars.contains_key(name) {
            return Some(name.to_string());
        }
        rest = &after[end..];
    }
    None
}

/// Where the sketch takes the pointer at whole pixel `pos`: half a pixel right and half a pixel up (live: the sketch points
/// of 438 takes clicked at whole pixels land there, sk28-chamfer-corner-typed-drag's corners at 39.8231 and 30.4054).
pub(super) fn pointer_pixel_point(pos: DVec2) -> DVec2 {
    pos + DVec2::new(0.5, -0.5)
}

/// Screen to sketch map of the current view (sketch point under the
/// viewport's origin, sketch steps of one pixel right and down), so the
/// editor can put manipulators on pixel centres.
fn sketch_screen_map(vp: &crate::viewport::Viewport, ed: &crate::sketch_mode::SketchEditor) -> Option<(DVec2, DVec2, DVec2)> {
    let at = |x: f64, y: f64| {
        let (o, d) = vp.ray(DVec2::new(x, y));
        ed.plane_point(o, d)
    };
    let o = at(0.0, 0.0)?;
    Some((o, at(1.0, 0.0)? - o, at(0.0, 1.0)? - o))
}

/// Live's hover text for a value box's refused text (value-box-look-1123): why the text doesn't evaluate ("Enter a valid
/// expression.", "Syntax error in expression."), else the range with the value in the workspace units ("Enter a value
/// between 0 and 1000000. Current value is -3.").
/// The model edge or vertex a reference-only sketch entity was taken from (a tool's pick lights it, not its copy).
pub(super) fn linked_model_ref(data: &SketchData, e: noshape_sketch::EntityId) -> Option<Reference> {
    data.sketch.entity(e).filter(|x| x.reference_only).and_then(|_| data.external_refs.get(&e.0)).filter(|r| matches!(r, Reference::Edge(_) | Reference::Vertex(_))).cloned()
}

fn otf_error_tip(text: &str, dim: noshape_units::Dim, units: &noshape_units::UnitPrefs, vars: &dyn noshape_units::VariableScope) -> String {
    let text = noshape_model::quantity_text::commit_text(text.trim().trim_start_matches('=').trim(), dim, units, vars);
    match noshape_units::evaluate_as(&text, dim, units, vars) {
        Err(e) => crate::quantity_field::eval_message(&e),
        Ok(q) => {
            let f = units.si_factor(dim);
            let max = if dim == noshape_units::Dim::LENGTH { 1000.0 } else { std::f64::consts::TAU };
            format!("Enter a value between 0 and {}. Current value is {}.", noshape_units::format_number(max / f, 6), noshape_units::format_number(q.value / f, 6))
        }
    }
}

/// A sketch pick's point or curve and the measured key of it.
pub(super) type MixedKey = (Vec<Reference>, Vec<(Option<DVec2>, Option<noshape_sketch::Curve2>)>, PlaneFrame, bool);

/// A sketch pick in the world, for measuring with model picks: a vertex, a line, a circle or an arc as itself, any
/// other curve as a fine polyline.
fn sketch_pick_shape(frame: &PlaneFrame, (point, curve): &(Option<DVec2>, Option<noshape_sketch::Curve2>)) -> Option<noshape_kernel::Shape> {
    use noshape_sketch::Curve2;
    if let Some(p) = point {
        return noshape_kernel::make_vertex(frame.to_world(*p)).ok();
    }
    let w = |p: DVec2| frame.to_world(p);
    match curve.as_ref()? {
        Curve2::Line { a, b } => noshape_kernel::make_line(w(*a), w(*b)),
        Curve2::Circle { center, radius } => noshape_kernel::make_circle(w(*center), frame.normal, *radius),
        Curve2::Arc { center, radius, start_angle, end_angle } => noshape_kernel::make_arc(w(*center), frame.normal, frame.x, *radius, *start_angle, *end_angle),
        // A spline or an ellipse as its exact curve (a polyline is a wire: no Length, live s-arc#6 counts the spline).
        c => {
            let seg = noshape_model::regen::features::helpers_a::curve_segment(c)?;
            noshape_kernel::make_edge_2d(&noshape_model::regen::eval::kernel_plane(frame), &seg)
        }
    }
    .ok()
}

#[cfg(test)]
#[path = "sketch_ui_tests.rs"]
mod ui_tests;

/// Label prefix of a "Configure dimension ▸" submenu entry in
/// `dimension_menu_items` (several configuration inputs).
const CONFIGURE_SUBMENU: &str = "Configure dimension\u{25b8}";

/// The centres of the circular (or arc) model edges lying in `frame`'s plane, in the sketch, with their edges.
fn model_circle_centres(display: &noshape_model::display::StudioDisplay, frame: &PlaneFrame) -> Vec<(DVec2, Reference)> {
    let mut out = Vec::new();
    for b in display.bodies.iter().filter(|b| !b.hidden) {
        for (r, pl) in b.edge_refs.iter().zip(&b.mesh.edges) {
            if pl.len() < 4 {
                continue;
            }
            let w: Vec<DVec3> = pl.iter().map(|v| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64)).collect();
            if !w.iter().all(|p| (frame.to_world(frame.to_local(*p)) - *p).length() < 1e-6) {
                continue;
            }
            let q: Vec<DVec2> = w.iter().map(|p| frame.to_local(*p)).collect();
            let (a, m, z) = (q[0], q[q.len() / 3], q[2 * q.len() / 3]);
            let Some(c) = circumcentre(a, m, z) else { continue };
            let r0 = (a - c).length();
            if q.iter().all(|p| ((*p - c).length() - r0).abs() <= r0 * 1e-4) {
                out.push((c, r.clone()));
            }
        }
    }
    out
}

/// The model's straight edges lying in the sketch's plane: each one's reference, its start and direction there.
/// A snap onto a model edge given by its points on the sketch plane, the pointer at plane point `cursor`: a straight
/// edge's midpoint first (a point beats a curve) as a 15 px square, else the nearest point of the edge within 7.5 px
/// on screen (`screen` maps a plane point to the screen).
fn edge_snap(r: &Reference, pts: &[DVec2], cursor: DVec2, screen: &dyn Fn(DVec2) -> Option<DVec2>) -> Option<ExternalSnap> {
    let half_px = 7.5;
    let cursor_s = screen(cursor)?;
    let mut best: Option<(f64, DVec2, DVec2)> = None;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = b - a;
        let t = if d.length_squared() < 1e-30 { 0.0 } else { ((cursor - a).dot(d) / d.length_squared()).clamp(0.0, 1.0) };
        let q = a + d * t;
        let dist = (q - cursor).length();
        if best.is_none_or(|bb| dist < bb.0) {
            best = Some((dist, q, d));
        }
    }
    let (_, q, d) = best?;
    // (A closed curve's ends meet: it is no straight edge, its start no midpoint: live tc583 s36.)
    if let (Some(&a), Some(&z)) = (pts.first(), pts.last())
        && (z - a).length_squared() > 1e-24
        && pts.iter().all(|p| (z - a).perp_dot(*p - a).abs() <= 1e-9 * (z - a).length_squared())
    {
        let m = (a + z) * 0.5;
        let off = (screen(m)? - cursor_s).abs();
        if off.x.max(off.y) < half_px {
            return Some(ExternalSnap::Edge { position: m, tangent: (z - a).try_normalize().unwrap_or(DVec2::X), reference: r.clone(), midpoint: true });
        }
    }
    // Within reach of the edge as drawn, on screen, the end where the plane's square from the pointer meets it (live
    // ev1212-extrude-remove-slot-along-x s6, iso: the block's edge on Right 6.8 px across the screen from the pointer,
    // 9 px above it, takes the end 2.9 mm straight down the plane).
    let across = drawn_distance(pts, cursor_s, screen)?;
    // A circle's or an arc's point is on the curve itself, not on its polyline's chords (live tc583 s36: 6.5 px beside
    // a corner of it, on the circle where the pointer is nearest).
    let (q, d) = match circle_through(pts) {
        Some((u, radius)) => {
            let on = u + (cursor - u).try_normalize().unwrap_or(DVec2::X) * radius;
            let chord = pts.windows(2).map(|w| (w[1] - w[0]).length()).fold(0.0, f64::max);
            if (on - q).length() <= chord { (on, (on - u).perp()) } else { (q, d) }
        }
        None => (q, d),
    };
    // (The edge's direction there: a direction inference meets the edge along it.)
    let tangent = d.try_normalize().unwrap_or(DVec2::X);
    (across < half_px).then_some(ExternalSnap::Edge { position: q, tangent, reference: r.clone(), midpoint: false })
}

/// The centre and radius of the circle all of the polyline `pts` lies on (an arc's or a circle's), if there is one.
fn circle_through(pts: &[DVec2]) -> Option<(DVec2, f64)> {
    let n = pts.len();
    if n < 3 {
        return None;
    }
    let (a, b, c) = (pts[0], pts[n / 3] - pts[0], pts[2 * n / 3] - pts[0]);
    let cross = b.perp_dot(c);
    if cross.abs() <= 1e-9 * b.length() * c.length() {
        return None;
    }
    let u = a + DVec2::new(c.y * b.length_squared() - b.y * c.length_squared(), b.x * c.length_squared() - c.x * b.length_squared()) / (2.0 * cross);
    let radius = (pts[0] - u).length();
    pts.iter().all(|p| ((*p - u).length() - radius).abs() <= 1e-5 * radius).then_some((u, radius))
}

/// Whether the polyline `pts` lies on a circle round `centre`.
fn round(pts: &[DVec2], centre: DVec2) -> bool {
    circle_through(pts).is_some_and(|(u, radius)| (u - centre).length() <= 1e-5 * radius)
}

/// How far the polyline `pts` (plane points) is drawn from `cursor_s` on screen, px.
fn drawn_distance(pts: &[DVec2], cursor_s: DVec2, screen: &dyn Fn(DVec2) -> Option<DVec2>) -> Option<f64> {
    let drawn: Vec<DVec2> = pts.iter().map(|p| screen(*p)).collect::<Option<_>>()?;
    let segments = drawn.windows(2).map(|w| {
        let (a, d) = (w[0], w[1] - w[0]);
        let t = if d.length_squared() < 1e-12 { 0.0 } else { ((cursor_s - a).dot(d) / d.length_squared()).clamp(0.0, 1.0) };
        (a + d * t - cursor_s).length()
    });
    Some(segments.fold(f64::MAX, f64::min))
}

fn model_plane_vertices(display: &noshape_model::display::StudioDisplay, frame: &PlaneFrame) -> Vec<(Reference, DVec2)> {
    let shown = display.bodies.iter().filter(|b| !b.hidden);
    let world = |v: &[f32; 3]| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64);
    shown
        .flat_map(|b| b.vertex_refs.iter().zip(&b.mesh.vertices))
        .map(|(r, v)| (r, world(v)))
        .filter(|(_, w)| (frame.to_world(frame.to_local(*w)) - *w).length() < 1e-6)
        .map(|(r, w)| (r.clone(), frame.to_local(w)))
        .collect()
}

fn model_straight_edges(display: &noshape_model::display::StudioDisplay, frame: &PlaneFrame) -> Vec<(Reference, DVec2, DVec2)> {
    let mut out = Vec::new();
    for b in display.bodies.iter().filter(|b| !b.hidden) {
        for (r, pl) in b.edge_refs.iter().zip(&b.mesh.edges) {
            let w: Vec<DVec3> = pl.iter().map(|v| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64)).collect();
            if w.len() < 2 || !w.iter().all(|p| (frame.to_world(frame.to_local(*p)) - *p).length() < 1e-6) {
                continue;
            }
            let q: Vec<DVec2> = w.iter().map(|p| frame.to_local(*p)).collect();
            let (a, z) = (q[0], q[q.len() - 1]);
            let Some(dir) = (z - a).try_normalize() else { continue };
            if q.iter().all(|p| (*p - a).perp_dot(dir).abs() <= (z - a).length() * 1e-6) {
                out.push((r.clone(), a, z));
            }
        }
    }
    out
}

/// The other shown sketches' curves lying in `frame`'s plane, in the sketch, by reference.
fn other_sketch_curves(display: &noshape_model::display::StudioDisplay, frame: &PlaneFrame, own: FeatureId) -> Vec<(Reference, Vec<DVec2>)> {
    let mut out = Vec::new();
    for s in display.sketches.iter().filter(|s| s.feature != own && !s.hidden) {
        for c in s.curves.iter().filter(|c| !c.handle && c.points.len() >= 2) {
            let w: Vec<DVec3> = c.points.iter().map(|v| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64)).collect();
            if w.iter().all(|p| (frame.to_world(frame.to_local(*p)) - *p).length() < 1e-6) {
                out.push((Reference::SketchEntity { sketch: s.feature, entity: c.entity }, w.iter().map(|p| frame.to_local(*p)).collect()));
            }
        }
    }
    out
}

/// The ends of a curve drawn straight through `q`.
fn straight_ends(q: &[DVec2]) -> Option<(DVec2, DVec2)> {
    let (a, z) = (*q.first()?, *q.last()?);
    let dir = (z - a).try_normalize()?;
    q.iter().all(|p| (*p - a).perp_dot(dir).abs() <= (z - a).length() * 1e-6).then_some((a, z))
}

/// The other shown sketches' straight lines in the plane, by reference and ends.
fn other_sketch_lines(display: &noshape_model::display::StudioDisplay, frame: &PlaneFrame, own: FeatureId) -> Vec<(Reference, DVec2, DVec2)> {
    other_sketch_curves(display, frame, own).into_iter().filter_map(|(r, q)| straight_ends(&q).map(|(a, z)| (r, a, z))).collect()
}

/// The other shown sketches' curves in the plane that aren't straight.
fn other_sketch_rounds(display: &noshape_model::display::StudioDisplay, frame: &PlaneFrame, own: FeatureId) -> Vec<(Reference, Vec<DVec2>)> {
    other_sketch_curves(display, frame, own).into_iter().filter(|(_, q)| straight_ends(q).is_none()).collect()
}

/// A lone selected point's glyph row centre, from the point, given the pointer's offset from it (screen px, y down): ~38.5 px
/// away at right angles to the pointer, on the upper side (live glyph-taken-1125 gl5); straight above with no pointer
/// (skasm point glyph placement, iso and top alike); up-right with the pointer on it, within 8 px (live2
/// hm1219-hovcomb354 b, c: (+22, -36), (+23, -35); glyph-taken-1125 T1 +10..+28, -26..-36).
fn point_glyph_spot(pointer: Option<(f32, f32)>) -> (f32, f32) {
    const R: f32 = 38.5;
    let Some((dx, dy)) = pointer else { return (4.0, -40.0) };
    if dx * dx + dy * dy <= 64.0 {
        return (22.5, -35.0);
    }
    let len = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = if dx > 0.0 { (dy / len, -dx / len) } else { (-dy / len, dx / len) };
    (R * ux, R * uy)
}

/// A hovered circle's nearest glyph centre (Show constraints off) from the pointer, given its last move: 40 px across the
/// move, 6 px back along it; straight above after a jump or no move.
fn circle_row_spot(step: DVec2) -> (f32, f32) {
    walked_row_spot(step, 40.0, -6.0).unwrap_or((0.0, -40.0))
}

/// A hovered arc's nearest glyph centre from the pointer, given its last move: above it, or level with it once the move
/// was straight down (left) or up (right), walked or jumped (live2 hm1222-glyphrow2; sc183-arc-hover-1211).
fn arc_row_spot(step: DVec2) -> (f32, f32) {
    if step.y.abs() >= 0.5 && step.x.abs() < step.y.abs() * 0.4 {
        return (if step.y > 0.0 { -38.0 } else { 38.0 }, -2.0);
    }
    (if step.x.abs() < 0.5 { 0.0 } else { 4.0 * step.x.signum() as f32 }, -38.0)
}

/// `across` px along the perpendicular of the pointer's last move (viewport px, y down) on the screen-up side (moving
/// down: left; up: right), `along` px on along it; none after a jump or no move.
fn walked_row_spot(step: DVec2, across: f64, along: f64) -> Option<(f32, f32)> {
    let len = step.length();
    if !(0.5..=50.0).contains(&len) {
        return None;
    }
    let d = step / len;
    let n = if d.x > 0.0 { DVec2::new(d.y, -d.x) } else { DVec2::new(-d.y, d.x) };
    let at = n * across + d * along;
    Some((at.x as f32, at.y as f32))
}

/// The centre of the circle through three points (none when they are in a line).
fn circumcentre(a: DVec2, b: DVec2, c: DVec2) -> Option<DVec2> {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-24 {
        return None;
    }
    let (a2, b2, c2) = (a.length_squared(), b.length_squared(), c.length_squared());
    Some(DVec2::new((a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d, (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d))
}

/// With entities picked, the Dimension tool's reach of a plane's outline (live dimplane-1122: ~2 px).
const DIM_PLANE_OUTLINE_PX: f64 = 2.5;

/// A plane's line across a part's face, for the Dimension and constraint tools: from 6.5 px left of it to 4.5 px right,
/// not 7.5 left nor 5.5 right (live hm1227-sk-planeedge2 s133, s148, s73, s88): measured at [`pixel_right`].
const FACE_PLANE_OUTLINE_PX: f64 = 6.0;

/// The pointer where live counts it across: a pixel farther right (down a hair, so that a reach takes in its top border
/// and leaves out the lower one).
fn pixel_right(at: DVec2) -> DVec2 {
    at + DVec2::new(1.0, 0.01)
}

/// Viewport point `at`'s distance in px from plane `q`'s drawn outline.
fn plane_outline_px(q: &noshape_model::display::PlaneDisplay, at: DVec2, vp: &Viewport) -> f64 {
    let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| vp.project(q.corner(u, v)));
    (0..4)
        .filter_map(|k| {
            let (a, b) = (c[k]?, c[(k + 1) % 4]?);
            let t = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
            Some((a + (b - a) * t).distance(at))
        })
        .fold(f64::INFINITY, f64::min)
}

/// A typed dimension value taken: the box closes. Onshape (bundle: the dimension tool's commit ends in
/// `cleanUpAfterCommit`, which resets the selection list; the entity highlights go with the edit box; live sketch/15): a
/// new dimension leaves nothing selected; editing an existing one keeps the selection as it was. A chamfer's first
/// distance → its second (live).
fn dimension_taken(ed: &mut SketchEditor, data: &SketchData, created: bool) {
    ed.dim_edit = None;
    if created {
        ed.selection.clear();
        ed.selected_constraints.clear();
    }
    ed.open_next_value_box(data);
}

/// Live's point-on-curve badge glyph —■— (live2 psui-q-1211 2b): 14 x 4 px, a 4 x 2 bar each side 1 px from a 4 x 4
/// square with a 2 x 2 core.
fn on_curve_badge() -> gpui_kit::Div {
    use crate::theme::rgba;
    let look = &crate::theme::view().sketch_label;
    const SQUARE: f32 = 4.0;
    let bar = || div().w(px(SQUARE)).h(px(SQUARE * 0.5)).bg(rgba(look.badge_line));
    let square = div().size(px(SQUARE)).flex().items_center().justify_center().bg(rgba(look.badge_edge)).child(div().size(px(SQUARE * 0.5)).bg(rgba(look.badge_core)));
    h_flex().debug_selector(|| "on-curve-glyph".into()).h(px(SQUARE)).items_center().gap(noshape_ui::between(1.)).child(bar()).child(square).child(bar())
}

/// Geometry is dragged and the readout hides till the release; a used curve held in a drag doesn't move, its readout
/// stays (live used22-hover-select-held s23).
pub(super) fn readout_dragged_away(ed: &SketchEditor, data: &SketchData) -> bool {
    ed.dragged_entity().is_some_and(|e| !data.sketch.entity(e).is_some_and(|x| x.external))
}
