//! Assembly tab: toolbar, instances + mate features list, viewport with
//! per-instance transforms, selection, implicit mate connector inference on
//! hover, mate / relation / mate connector / pattern dialogs, insert panel
//! with place-on-click, triad manipulator (move, rotate, typed values),
//! snap mode, show-mates mode, exploded views with a step editor, named
//! positions, per-instance configurations, replace instance, mate
//! animation, interference check and BOM. Panels live in `assembly_panels.rs`.
//!
//! Evaluation (Part Studio regeneration + solve) runs in a background task;
//! drags and animation re-solve the cached [`Prepared`] problem off the UI
//! thread and only update instance transforms. Every change commits through
//! [`DocModel::edit_tab`], folding in the latest solved placements.

use crate::actions::*;
use crate::assembly_mate_dialog::{ConnectorLabeler, MateDialog, MateDialogEvent, mate_icon};
use crate::assembly_scene::{self, AsmBuilt, AsmGpuCache, AsmPickTarget, AsmSceneOptions, Highlights, ManipHandle, OriginLook, OverlayPick, Triad};
use crate::assets::icon_path;
use crate::os_menu::OsContextMenuExt as _;
use crate::doc_model::{DocEvent, DocModel};
use crate::gpu::Gpu;
use crate::navigation::{self as nav, RotateDir};
use crate::scene_builder::{ConnectorLook, PickKind};
use crate::theme::with_alpha;
use crate::viewport::{Viewport, ViewportEvent};
use glam::{DVec2, DVec3};
use std::rc::Rc;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::assembly::analysis;
use noshape_model::assembly::eval::{AssemblyEvaluator, AssemblyResult, InferencePoint, InstanceNode, NodeKind, PartOccurrence, SolveOptions, frame_to_placement, inference_candidates, placement_to_frame};
use noshape_model::assembly::solver::Frame;
use noshape_model::assembly::{
    AsmMateConnector, Assembly, ExplodeStep, ExplodedView, Instance, InstanceId, InstancePattern, InstanceSource, Mate, MateConnectorRef, MateId, MateType, NamedPosition, PatternKind, Placement, StudioContents,
    Relation, RelationType, SubassemblyLock,
};
use noshape_model::configuration::ConfigValues;
use noshape_model::display::BodyKind;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::reference::{BodyId, FeatureId, Inference, Reference};
use noshape_render::StandardView;
use noshape_units::ExprValue;
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

/// A part offered by the Insert panel: (body, name, bounds).
/// (body, name, bounds, is a surface)
type CatalogPart = (BodyId, String, Option<(DVec3, DVec3)>, bool);
/// Inference candidates for a hovered entity: ((path, entity), occurrence index, points).
type InferCache = ((Vec<InstanceId>, Reference), usize, Vec<InferencePoint>);

/// Resolves parts inserted from other documents (version-pinned snapshots).
use noshape_ops::assembly::Visibility;
use noshape_ops::derived::ExternalDocs as AppExternal;

/// A Part Studio or Assembly offered by the Insert panel.
#[derive(Clone, Debug)]
struct CatalogStudio {
    tab: TabId,
    name: String,
    parts: Vec<CatalogPart>,
    /// Sketches with geometry (Insert › Sketches filter).
    sketches: Vec<(FeatureId, String)>,
    /// Composite parts among `parts` (Insert › Composite parts filter).
    composites: Vec<BodyId>,
    /// It has a sheet metal model (Insert › Flat patterns filter).
    sheet_metal: bool,
}

#[derive(Clone, Debug, Default)]
struct Catalog {
    studios: Vec<CatalogStudio>,
    assemblies: Vec<(TabId, String)>,
}

/// The floating mate toolbar being moved by its handle (`AsmUi::hud_grab`: the press and the anchor then).
#[derive(Clone)]
pub struct HudDrag(pub Arc<Mutex<(Point<Pixels>, DVec2)>>);

struct HudDragGhost;

impl Render for HudDragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct MateSession {
    dialog: Entity<MateDialog>,
    /// Index of the mate being edited (None for a new mate).
    editing: Option<MateId>,
    /// Solve pressed: previews solve every mate (no stationary side held).
    solve_all: bool,
    /// Opened by letting go over a snap target: checked against the other mates from the start, unlike a mate picked in
    /// its dialog (live hm0101-asm-snapsub2 s28: it and the Revolute it fights red).
    snapped: bool,
    /// Heads-up checkmark position (viewport-local) once both connectors are picked.
    hud: Option<DVec2>,
    /// The placements solved when the dialog opened: what live's REST still reads while the dialog hides its preview.
    opened_at: HashMap<InstanceId, Placement>,
    /// The edited mate's free values as the dialog opened.
    opened_values: Option<[f64; 4]>,
    _sub: Subscription,
}

impl MateSession {
    /// The edited Ball stands in line, its hand turn dropped: a limit changed, or its axis turned.
    fn ball_in_line(&self, m: &noshape_model::assembly::Mate, cx: &App) -> bool {
        let d = self.dialog.read(cx);
        m.mate_type == MateType::Ball && self.editing.is_some() && !self.solve_all && (d.limits_changed() || d.turned)
    }
}

struct RelationSession {
    kind: RelationType,
    a: Option<MateId>,
    b: Option<MateId>,
    ratio: Entity<InputState>,
    reverse: bool,
    editing: Option<MateId>,
    /// The value field has the keyboard (for the dialog's state, live asm-gear-relation-ratio-reverse).
    ratio_focused: bool,
    /// The value as last applied (Tab or leaving the field): an edit past it is an Undo step.
    ratio_applied: String,
    /// The dialog's own Undo / Redo: a type switch, Reverse direction, an applied value (live
    /// asm-relation-type-switch, asm-linear-relation-reverse: ✓ on and Undo while the title is still red).
    history: (Vec<RelationSnap>, Vec<RelationSnap>),
    _ratio_sub: Subscription,
}

/// A relation dialog's state for its Undo.
#[derive(Clone)]
struct RelationSnap {
    kind: RelationType,
    a: Option<MateId>,
    b: Option<MateId>,
    reverse: bool,
    ratio: String,
    /// What the step from here hid or showed beside the dialog, before and after.
    shown: Option<(Visibility, Visibility)>,
}

impl RelationSession {
    fn snap(&self) -> RelationSnap {
        RelationSnap { kind: self.kind, a: self.a, b: self.b, reverse: self.reverse, ratio: self.ratio_applied.clone(), shown: None }
    }

    /// ✓ is on once the dialog was changed, the title still red (live asm-relation-type-switch,
    /// asm-linear-relation-reverse; a first mate picked: asm43-gear-ratio1 s42), not by a part hidden beside it
    /// (hm0101-asm-hidebeside s31).
    fn changed(&self) -> bool {
        self.a.is_some() || self.b.is_some() || self.history.0.iter().chain(&self.history.1).any(|s| s.shown.is_none())
    }

    /// Before a change: remember the state for Undo.
    fn note(&mut self) {
        self.note_step(self.snap());
    }

    fn note_step(&mut self, step: RelationSnap) {
        self.history.0.push(step);
        self.history.1.clear();
    }

    /// The value field's edit applied (Tab, Enter, leaving it): an Undo step when it changed.
    fn apply_ratio(&mut self, cx: &App) {
        let now = self.ratio.read(cx).value().to_string();
        if now != self.ratio_applied {
            self.note();
            self.ratio_applied = now;
        }
    }
}

#[path = "assembly_panels.rs"]
mod panels;
pub use panels::*;


/// Key in `expanded` that marks the "Mate features" folder as collapsed.
const MATE_FEATURES_COLLAPSED: InstanceId = InstanceId(u64::MAX);

/// One item of the instance list, built when it is on screen.
type ListRowFn = Rc<dyn Fn(&mut AssemblyView, &mut Context<AssemblyView>) -> AnyElement>;
/// Expanded-set keys under a subassembly's path: its pattern rows (open)
/// and its Mate features folder (collapsed).
const NESTED_PATTERN_BIT: u64 = 1 << 62;
const NESTED_MATES_COLLAPSED: InstanceId = InstanceId(u64::MAX - 1);
actions!(assembly_view, [RelationValueTab, PatternCountTab]);

/// Tab in the relation dialog's value field and in a pattern's Instance count (bindings outrank key listeners, and
/// the field's own Tab would win).
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", RelationValueTab, Some("RelationValue")),
        KeyBinding::new("tab", RelationValueTab, Some("RelationValue > Input")),
        KeyBinding::new("tab", PatternCountTab, Some("PatternCount")),
        KeyBinding::new("tab", PatternCountTab, Some("PatternCount > Input")),
    ]);
}

/// The relation dialog's types, in the live select's order.
/// How near (px) the pointer brings a hovered face's connector to one of its inference dots, in x and in y (a square:
/// live asm-feel3-1118 kept a dot at (25, 46) and (47, 40), lost it at (26, 48) and (49, 42)), and a hovered edge's to
/// one of its ends (asm/feel-1117).
/// The triad's centre ball dragged over a part: the face under the pointer, its inference points and the one the ball
/// sits on (`triad_snap`).
#[derive(Clone)]
struct BallSnap {
    path: Vec<InstanceId>,
    entity: Reference,
    marks: Vec<crate::scene_builder::InferenceMark>,
    chosen: usize,
}

/// The centre ball's ring (px): a snapped point this near the pointer lets go of it (live triad-snap-1121: ~8 px).
const BALL_RING_PX: f64 = 8.0;

/// W's prompt while the zoom-window mode is armed (live keys-1118, as the Part Studio's).
const ROW_LIGHT_DELAY: Duration = Duration::from_millis(190);
const MATE_ROW_LIGHT_DELAY: Duration = Duration::from_millis(240);
const ROW_CLEAR_DELAY: Duration = Duration::from_millis(200);
const ZOOM_WINDOW_PROMPT: &str = "Drag to create zoom bounding box.";
/// A mate dialog's first-picked connector, faded (live2 recheck-1119 asm2: alpha 0.20 on all three channels).
const FIRST_PICK_OPACITY: f32 = 0.2;
const RELATION_KINDS: [RelationType; 4] = [RelationType::Gear, RelationType::RackAndPinion, RelationType::Screw, RelationType::Linear];

#[path = "assembly_behaviors.rs"]
mod behaviors;
pub use behaviors::*;
pub use props::StaleContexts;

#[path = "assembly_standard.rs"]
mod standard_content;
#[path = "assembly_standard_custom.rs"]
mod standard_custom;
#[path = "assembly_thumbs.rs"]
mod thumbs;
#[path = "assembly_insert_typed.rs"]
mod insert_typed;
#[path = "assembly_interference.rs"]
mod interference;
#[path = "assembly_props.rs"]
mod props;
pub use props::{open_assembly_metadata, open_assembly_metadata_mass_later};
#[path = "assembly_search.rs"]
mod search;
#[path = "assembly_positions.rs"]
mod positions;
#[path = "assembly_bom.rs"]
mod bom_panel;
#[path = "assembly_mass.rs"]
pub mod mass;
// What an agent's call asks of this view (live mode).
#[path = "agent_window/assembly.rs"]
mod agent_window;
#[path = "assembly_reflection.rs"]
mod reflection;
#[path = "assembly_ui_state.rs"]
mod ui_state;
#[path = "assembly_config_keys.rs"]
mod config_keys;
#[path = "assembly_config.rs"]
mod config_panel;
#[path = "assembly_toolbar.rs"]
mod toolbar;
#[path = "assembly_open.rs"]
mod open;
#[cfg(test)]
#[path = "assembly_ui_tests.rs"]
mod ui_tests;
#[cfg(test)]
#[path = "assembly_feel_tests.rs"]
mod feel_tests;
#[cfg(test)]
#[path = "assembly_hover_matrix_tests.rs"]
mod hover_matrix_tests;
pub use toolbar::{AsmToolbarPrefs, shortcut_catalog};
pub use open::decode_cached_display_early;
pub use standard_content::*;

struct DragState {
    top: InstanceId,
    press: DVec2,
    /// When the press was (live's client starts a drag after more than 2 px and 50 ms).
    pressed_at: std::time::Instant,
    started: bool,
    /// Grab point in instance coordinates, drag plane point/normal (world).
    local: DVec3,
    plane_point: DVec3,
    plane_normal: DVec3,
    pending: Option<DVec3>,
    busy: bool,
    /// Manipulator handle being dragged (translate / rotate), the instances
    /// it moves and their placements when the drag started.
    handle: Option<ManipHandle>,
    ids: Vec<InstanceId>,
    start: HashMap<InstanceId, Placement>,
    /// Ring drag: start direction from the center in the ring plane.
    ring_v0: DVec3,
    /// Current displacement along the axis (m) or angle about it (rad).
    value: f64,
    /// What `value` was at the press: an arrow dragged again counts on from its last drag.
    base: f64,
    /// Plane drag: cursor hit on the drag plane at the press, and the
    /// current displacement in that plane.
    grab0: DVec3,
    offset: DVec3,
    /// Center (ball) drag: the manipulator frame shown, the one at the pointer (taken on release) and the snap.
    triad_preview: Option<Frame>,
    ball_snap: Option<BallSnap>,
    /// Where the pointer last moved the ball: a new result (the faces' inference points) snaps it again there.
    ball_at: Option<DVec2>,
    /// Explode step editing: the drag builds a step instead of moving instances.
    explode: bool,
    /// Free drag of a part of a flexible subassembly (the path of the child dragged, from the top-level instance;
    /// deeper through flexible subassemblies inside it).
    nested: Option<Vec<InstanceId>>,
    /// The target (and `value`) the last solve was started for: a repeated
    /// pointer position isn't solved again.
    solved: Option<(DVec3, f64)>,
    /// Every instance's placement when the drag started: a drag of
    /// instances solves each step from there (live asm drag probes 3: the
    /// end pose depends only on where the drag ends).
    origin: HashMap<InstanceId, Placement>,
    /// The last step landed the dragged points (`Prepared::solve_drag`).
    landed: bool,
    /// Let go while a solve was still running: the move is made when it lands (a quick drag: asm-drag-free-part).
    released: bool,
    /// Esc during an arrow / ring drag (live manip-feel-1118 m9): the value box is gone; the instance stays where
    /// it is dragged and the release keeps it, with no box.
    no_box: bool,
    /// A step of the drag moved something, also when the drag ends back where it began.
    moved: bool,
}

impl DragState {
    /// Whether `placements` are the drag's start (a solve comes back a rounding away from it).
    fn at_start(&self, placements: &[(InstanceId, Placement)]) -> bool {
        placements.iter().all(|(id, p)| self.origin.get(id).is_some_and(|o| o.to_dmat4().abs_diff_eq(p.to_dmat4(), 1e-6)))
    }
}

/// What a click in the graphics area does after a drag of the triad (live hm1224-asm-triaddrag, -triad2, -triad3).
#[derive(Clone, Copy, PartialEq)]
pub enum AfterTriadDrag {
    /// An arrow or a ring dragged: a click on what is selected changes nothing, nor does the first elsewhere.
    Settled,
    /// The same, after that first click: the next on empty space clears the selection.
    Clicked,
    /// Its ball or a plane square dragged: the first click changes nothing when it is on empty space.
    FirstClick,
}

/// The entity a Snap mode drag was pressed on, as it lay then.
struct PressedFace {
    on: Reference,
    /// Its inference points: the reference, the connector and its place in the world.
    points: Vec<(Reference, MateConnectorRef, DVec3)>,
    /// From the world into the dragged part.
    into_part: Frame,
}

/// Snap mode drag: a connector of one instance dragged onto another's.
struct SnapDrag {
    top: InstanceId,
    /// The flexible subassembly's part that is dragged on its own.
    nested: Option<Vec<InstanceId>>,
    press: DVec2,
    started: bool,
    /// Connectors on the dragged instance (Ctrl cycles) and the current one.
    sources: Vec<MateConnectorRef>,
    /// The pressed face, until the connector is chosen again as the drag starts.
    face: Option<PressedFace>,
    source_ix: usize,
    /// Target connector under the cursor.
    target: Option<MateConnectorRef>,
    /// Placement of the dragged instance (or part) when the drag started.
    start: Placement,
    /// What a part without mates follows the pointer from: its placement and held point (world), as pressed and then as
    /// it last snapped (live hm0101-asm-snapoff).
    held: (Placement, DVec3),
    /// Camera plane normal for the free follow.
    normal: DVec3,
}

/// Text colour of a Mate features row: suppressed / inactive and hidden
/// rows grey (live qa5 asm-056: hidden mates in #999, icons dimmed),
/// failing ones in the list's error red (live2 fields.json mateList.error: rgb(170,37,45), as a failed feature row).
fn feature_row_color(inactive: bool, ok: bool, hidden: bool) -> Rgba {
    if inactive {
        noshape_ui::role::text_faint()
    } else if !ok && hidden {
        // A hidden mate in error: faded red (live2 errors-1118 tips: rgb(196, 139, 148)).
        noshape_ui::role::assembly_failed_hidden()
    } else if !ok {
        noshape_ui::role::danger_text()
    } else if hidden {
        noshape_ui::role::text_faint()
    } else {
        noshape_ui::role::text_primary()
    }
}

/// The Insert dialog's line when a search matches nothing: bold dark 12 px at the list's top left (live2 errors-1119 q3).
/// Insert's current-document list by name, A → Z or Z → A (live2 asm-dialogs-1119 q-ins-sort; A → Z by default).
fn sort_by_name<T>(mut items: Vec<T>, name: impl Fn(&T) -> &String, desc: bool) -> Vec<T> {
    items.sort_by(|a, b| {
        let o = name(a).to_lowercase().cmp(&name(b).to_lowercase());
        if desc { o.reverse() } else { o }
    });
    items
}

fn insert_no_match(text: &'static str) -> Div {
    div().debug_selector(|| "ins-no-match".into()).px(noshape_ui::spaced(12.)).py(noshape_ui::spaced(14.)).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(text)
}

/// The amber warning on a fixed (or grounded) icon's lower right while more than one part is fixed (live2 errors-1119
/// a2-p1warn).
fn fixed_warning_badge(selector: String, cx: &App) -> Div {
    crate::ui::warning_mark(cx).debug_selector(move || selector)
}

/// From the list's edge to the rows of the mates, `levels` in. Classic: under their folder's name; elsewhere their arrows
/// stand under its arrow, as the instances' do.
fn mates_side(own: f32, levels: usize) -> Pixels {
    if noshape_ui::floating() { px(noshape_ui::tree_level(own, levels)) } else { noshape_ui::spaced(own) }
}

/// Live's "related-highlight" list row (live 305): #ecf0f4 with a
/// #90cef1 line under it.
pub(super) fn related_row<E: Styled + ParentElement>(d: E) -> E {
    crate::ui::related_line(d.bg(noshape_ui::related(noshape_ui::role::assembly_related())))
}

/// A relation's icon (its toolbar button's).
fn relation_icon(kind: RelationType) -> &'static str {
    match kind {
        RelationType::Gear => "gear-relation",
        RelationType::RackAndPinion => "rack-pinion",
        RelationType::Screw => "screw-relation",
        RelationType::Linear => "linear-relation",
    }
}

/// A row of the Mate features list.
struct FeatureRow {
    id: MateId,
    /// Its dialog is open (a new feature, or an edited group): drawn selected.
    open: bool,
    icon: SharedString,
    name: String,
    ok: bool,
    inactive: bool,
    /// Suppressed itself (struck through); only inactive (an instance it uses is suppressed): italic alone (live2
    /// errors-1119 a6).
    suppressed: bool,
    message: Option<String>,
    has_limits: bool,
    /// Mate indicator hidden (None: no eye icon).
    hidden: Option<bool>,
    tooltip: Option<String>,
    /// A mate's flyout (its head and read-only parameter rows), shown as its row's tooltip.
    flyout: Option<(String, Vec<crate::assembly_flyout::FlyRow>)>,
    /// Implicit mate connectors listed under the mate (label, connector).
    implicit: Vec<(String, MateConnectorRef)>,
}

/// What of the "Explode step" dialog has the keyboard besides its number field: the field taking picks, the type menu
/// after a choice in it, or nothing once a pick stays in that field (live ex135-*).
#[derive(Clone, Copy, PartialEq)]
pub enum StepFocus {
    Field,
    Kind,
    Away,
}

/// Explode step edit dialog.
/// The "Explode step" dialog (live assembly/805–813): a step just made by
/// a drag (`created`) or one being edited (double click / Edit…).
pub struct StepEdit {
    pub view: usize,
    pub step: usize,
    pub created: bool,
    /// A value committed in it, its type or Specify direction changed: the dialog takes the step's name (live workflow
    /// 24 s09, ex135-rotation s15, ex135-specify-direction s15: "Explode step 1").
    pub named: bool,
    pub rotation: bool,
    pub instances: Vec<InstanceId>,
    /// ☐ Specify direction / axis and the picked direction (its Z).
    pub specify: bool,
    pub direction: Option<MateConnectorRef>,
    /// The icon right of Direction / Axis: the other way (live2 hm1223-explodeflip).
    pub flip: bool,
    /// Distance or Rotation angle.
    pub value: Entity<crate::quantity_field::QuantityInput>,
    pub lines: bool,
    pub line_refs: Vec<MateConnectorRef>,
    /// Field taking picks: 0 Instances, 1 direction / axis, 2 explode line entities.
    pub active: u8,
    pub focus: StepFocus,
    /// The step's direction (translation) or axis (rotation) as dragged.
    pub base_dir: DVec3,
    pub pivot: Option<[f64; 3]>,
    pub _sub: Subscription,
}

/// A triad ring drag's angle as live's client snaps it (live feel/mates.json): the step is the coarsest of 5°, 1°,
/// 0.1° whose arc at the pointer's distance from the centre (`radius_px`) is at most 50 px, taken within 0.4 × (1 +
/// level / 3) of a step, else the angle is free (live 2759: 15°, 25°, 35°).
fn ring_snap(angle: f64, radius_px: f64) -> f64 {
    let level = [5.0, 1.0].iter().position(|deg: &f64| radius_px * deg.to_radians() <= 50.0).unwrap_or(2);
    let step = [5.0f64, 1.0, 0.1][level].to_radians();
    let n = angle / step;
    if (n - n.round()).abs() <= 0.4 * (1.0 + level as f64 / 3.0) { n.round() * step } else { angle }
}

/// An instance row's "Has degrees of freedom" glyph: a free top-level instance's, never a subassembly's (live
/// behaviours "DOF display": not even with no mates; qa IMP-ASM-ROW-ICON, an imported assembly of subassemblies).
fn shows_dof_glyph(kind: NodeKind, dof: Option<usize>, fixed_or_dyn_suppressed: bool) -> bool {
    dof.is_some_and(|d| d > 0) && !fixed_or_dyn_suppressed && kind != NodeKind::Assembly
}

/// A triad arrow drag's distance: snapped to `step`, or as dragged with Shift held (live manip-feel-1118: 3.827 mm;
/// Ctrl changes nothing).
fn triad_arrow_value(s: f64, step: Option<f64>, shift: bool) -> f64 {
    match step {
        Some(step) if !shift => (s / step).round() * step,
        _ => s,
    }
}

/// A triad ring drag's angle: [`ring_snap`], or as dragged with Shift held (live manip-feel-1118: 28.352 deg).
fn triad_ring_value(angle: f64, radius_px: f64, shift: bool) -> f64 {
    if shift { angle } else { ring_snap(angle, radius_px) }
}

/// [`AssemblyView::arrow_snap_step`] for an arrow that spans `px_per_mm` pixels per millimetre, in a document whose
/// length unit is `unit_m` metres (metres): live's manipulator rule, 10^(round(log10(100 px in the unit)) − 2) of the
/// unit (live triad-step-1118: 0.01 mm at 0.0288 mm/px, 0.1 mm from 0.0343 to 0.291, 1 mm from 0.518).
fn arrow_snap_step_for(px_per_mm: f64, unit_m: f64) -> Option<f64> {
    let span = 100.0 / px_per_mm * 1e-3 / unit_m;
    (px_per_mm > 1e-9 && span.is_finite() && span > 0.0).then(|| 10f64.powf(span.log10().round() - 2.0) * unit_m)
}

/// Where on the line `point + axis·s` the ray `origin + dir·t` passes closest: `s` (None when they are parallel).
fn axis_param(point: DVec3, axis: DVec3, origin: DVec3, dir: DVec3) -> Option<f64> {
    let w = point - origin;
    let (a, b, c) = (axis.dot(axis), axis.dot(dir), dir.dot(dir));
    let (dd, e) = (axis.dot(w), dir.dot(w));
    let den = a * c - b * b;
    (den.abs() >= 1e-12).then(|| (b * e - c * dd) / den)
}

/// An explode drag's distance as live rounds it (qa5 EXV5, live 805: "Distance 18.9 mm"): 0.1 mm (0.01 in in
/// imperial workspaces). A ring's angle snaps as the triad's (`ring_snap`: 5° steps at a usual radius, live2
/// asm-views.json dragRing; live 810's "55 deg").
pub fn explode_drag_round(v: f64, units: &noshape_units::UnitPrefs) -> f64 {
    use noshape_units::LengthUnit as L;
    let step = if matches!(units.length, L::Inch | L::Foot | L::Yard) {
        0.000254
    } else {
        0.0001
    };
    (v / step).round() * step
}

/// A pickable mate connector drawn over the graphics: the assembly's own, or one of a part's Part Studio (its
/// occurrence's path and the connector).
#[derive(Clone)]
enum OverlayConnector {
    Assembly(MateId),
    Part((noshape_model::assembly::eval::InstancePath, Reference)),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SidePanel {
    Bom,
    /// Assembly configurations (live "Configuration panel").
    Configurations,
    Explode,
    Positions,
    /// Onshape's Variable table (docked like the Part Studio's).
    Variables,
}

/// A selectable instance-list row (Shift+click ranges).
#[derive(Clone, Copy, Debug, PartialEq)]
enum ListItem {
    Instance(InstanceId),
    Pattern(MateId),
}

pub struct AssemblyView {
    pub tab: TabId,
    doc: Entity<DocModel>,
    gpu: Gpu,
    pub viewport: Entity<Viewport>,
    /// Variable Studio tables in the Variable table panel.
    var_tables: HashMap<TabId, AnyView>,
    /// View cube hover cell and last painted origin (`view_cube`).
    cube_hover: Option<crate::view_cube::CubeCell>,
    cube_origin: Option<Point<Pixels>>,
    /// Cached parts of the view (toolbar, list rows, graphics overlay): see
    /// `crate::cached_slice`.
    slices: Option<AsmSlices>,
    evaluator: Arc<Mutex<AssemblyEvaluator>>,
    result: Arc<AssemblyResult>,
    built: Option<AsmBuilt>,
    /// What `built` was built from: its occurrences' signature and the options.
    built_key: Option<(Vec<u64>, AsmSceneOptions)>,
    cache: Arc<Mutex<AsmGpuCache>>,
    /// The meshes of hidden instances outlined while their list row is hovered.
    outline_meshes: assembly_scene::OutlineMeshes,
    /// Bumped by every scene build: a background build that finishes after a newer one is dropped.
    scene_seq: u64,
    /// A scene being built off the UI thread (an evaluation's, the cached open's); `built` is the previous one.
    scene_task: Option<Task<()>>,
    eval_seq: u64,
    eval_task: Option<Task<()>>,
    catalog: Catalog,
    /// The catalog parts' exact boxes being worked out (after the assembly's evaluation).
    catalog_boxes: Option<Task<()>>,
    selected: Vec<InstanceId>,
    selected_mate: Option<MateId>,
    list_hover_mate: Option<MateId>,
    hover: Option<AsmPickTarget>,
    /// Hovered manipulator handle and overlay item (origin / connector).
    manip_hover: Option<ManipHandle>,
    /// A press with the triad open, before the pick there is back: its drag waits for it (`PressPick`).
    press_unsure: Option<DVec2>,
    /// The last press's position and the triad before it: a triad the click shows or moves under the still pointer
    /// is drawn unlit until the pointer moves (live asm/hover-list-1122 a04).
    manip_click: Option<(DVec2, Option<Frame>)>,
    /// The lit mate glyph or connector has a part under it, which a press there drags.
    glyph_over_part: bool,
    /// A press on such a glyph, by its click count: its click when released without a drag.
    glyph_press: Option<usize>,
    hover_overlay: Option<OverlayPick>,
    /// Assembly connector ids in overlay pick order.
    overlay_connectors: Vec<OverlayConnector>,
    overlay_sig: Vec<f64>,
    pointer: DVec2,
    /// Inference candidates (body coordinates) for the hovered entity, and the chosen index.
    infer: Option<InferCache>,
    infer_choice: Option<usize>,
    /// The pointer's first move onto the hovered entity: a face's centroid.
    infer_entry: Option<crate::viewport::PointerEntry>,
    /// The hovered vertex was reached from a face or edge: its connector glyph shows (live mc-infer-1122 reach-corner
    /// d=6..0); straight from empty space it doesn't.
    infer_vertex_glyph: bool,
    /// The inference's face is curved: outlined round its whole image (live mc-infer-1122 asm-cyl10).
    infer_curved: bool,
    mate: Option<MateSession>,
    relation: Option<RelationSession>,
    /// The relation dialog's type select (live dom/dialog-relation-*:
    /// `os-select-bootstrap`, the mate dialog's select).
    relation_select: Entity<crate::os_select::OsSelect>,
    /// Replicate's match scope select (live dom/dialog-asm-replicate-*:
    /// `os-select-bootstrap`).
    replicate_select: Entity<crate::os_select::OsSelect>,
    insert_open: bool,
    insert_rigid: bool,
    drag: Option<DragState>,
    anim: Option<AnimState>,
    panel: Option<SidePanel>,
    right_fit: crate::ui::RightFit,
    explode: Option<usize>,
    isolate: Option<noshape_model::assembly::OccurrenceSet>,
    show_mates: bool,
    show_connectors: bool,
    /// Onshape behaviours state (menus, filter, rename, transparency...).
    ui: AsmUi,
    /// ☰ › Print…: the Print setup panel and its frame (app-core print_setup).
    print: Option<crate::print_setup::PrintPanel>,
    expanded: HashSet<Vec<InstanceId>>,
    message: Option<(bool, String)>,
    /// Notices `message` showed before the newest, still open (live: toasts stack).
    toasts: crate::toasts::ToastQueue<bool>,
    /// Assembly mate connector dialog.
    mc: Option<McSession>,
    /// Pattern / mirror / replicate dialog.
    pattern: Option<PatternSession>,
    /// Snap mode (Shift+S): `Some(source)` once the first connector is picked.
    snap: Option<Option<MateConnectorRef>>,
    /// Show mates mode (H): the hovered (else the selected) instance shows its mates.
    show_mates_mode: bool,
    /// Inserted instances following the cursor until a click places them.
    placing: Option<Vec<InstanceId>>,
    placing_point: Option<DVec3>,
    /// Typed value for the last manipulator drag.
    manip_value: Option<ManipValue>,
    /// Exploded view step editing, playback position (steps) and the preview step.
    explode_edit: bool,
    explode_progress: Option<f64>,
    explode_preview: Option<ExplodeStep>,
    renaming: Option<(RenameTarget, Entity<InputState>)>,
    /// Enter handler of the active transient input (rename / named position).
    transient_sub: Option<Subscription>,
    config_panel: Option<ConfigSession>,
    replace_panel: Option<ReplaceSession>,
    /// Repositioned manipulator: instances it belongs to and its frame
    /// relative to the first one's placement (follows the part).
    triad: Option<(Vec<InstanceId>, Frame)>,
    /// Manipulator context menu (position, handle).
    snap_drag: Option<SnapDrag>,
    /// The snap drag was started on a fixed instance (only a click picks).
    snap_fixed: bool,
    /// A Part Studio changed: re-sync part patterns / replicates after the next evaluation.
    pattern_resync: bool,
    step_edit: Option<StepEdit>,
    ctrl_down: bool,
    /// Shift held while picking: lock mate inference to the hovered entity.
    infer_locked: bool,
    /// Insert from another document: the document's versions and the chosen one.
    /// Newer version of each external reference (None: up to date), and keys being checked.
    ext_updates: HashMap<String, Option<noshape_ops::nested_updates::Newer>>,
    ext_checking: HashSet<String>,
    focus: FocusHandle,
    /// A linear / circular pattern's flip icon, Tab's stop after Instance count.
    /// Each pattern direction's flip icon, tabbed to from its Instance count.
    pattern_flip_focus: [FocusHandle; 3],
    fitted_once: bool,
    _subs: Vec<Subscription>,
}

/// Requests from the assembly view to the document window.
pub enum AssemblyViewEvent {
    /// Switch to another tab (instance menu > Switch to Part Studio / Assembly).
    ActivateTab(TabId),
    /// Instance menu › Switch to Part Studio on a part: that Part Studio with the part selected (live
    /// asm-menu-switch-to-part-studio).
    ShowPart(TabId, noshape_model::reference::BodyId),
    /// Instance menu › Where used for <part>… (live, Professional: asm-triad-move-to-origin-free): the part's Part
    /// Studio with its Where used panel open.
    WhereUsed(TabId, noshape_model::reference::BodyId),
    /// The list's Where used…: the rail's Where used panel, in place: the top-level row's on this assembly, a
    /// subassembly instance's on its assembly (live Pro asm-menu-unlock 11-26), a part instance's on its Part Studio
    /// (live asm-instance-menu-where-used: the assembly stays, nothing selected).
    WhereUsedTab(TabId),
    /// The same of another document's assembly, by its instance's name.
    WhereUsedLinked(crate::derived::ExternalRef, String),
    /// Instance menu › Edit in context: open the Part Studio with the
    /// assembly as context graphics.
    EditInContext(TabId, Box<crate::assembly_context::AssemblyContext>),
    /// Edit in context on another document's part (live 2464): that document's Main opened on its Part Studio, the
    /// context snapshot `install` stored there (as `noshape_ops::in_context::install` takes it).
    EditInContextOther(Box<OtherInContext>),
}

/// [`AssemblyViewEvent::EditInContextOther`]: the other document, its Part Studio, the context to show and the context
/// snapshot to store there (as `noshape_ops::in_context::install` takes it).
pub struct OtherInContext {
    pub path: std::path::PathBuf,
    pub studio: TabId,
    pub ctx: crate::assembly_context::AssemblyContext,
    pub install: (u32, Option<noshape_model::in_context::AssemblyContext>),
}

impl EventEmitter<AssemblyViewEvent> for AssemblyView {}

impl Focusable for AssemblyView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

use noshape_ops::assembly::contains_assembly;

/// The message slot's bubble: red for an error, else blue.
fn asm_bubble_kind(err: &bool) -> crate::os_ui::BubbleKind {
    if *err { crate::ui::AlertKind::Error.into() } else { crate::ui::AlertKind::Info.into() }
}

impl AssemblyView {
    fn toast_parts(&mut self) -> (&mut crate::toasts::ToastQueue<bool>, &mut Option<(bool, String)>) {
        (&mut self.toasts, &mut self.message)
    }

    /// Create Drawing… of this assembly: the Insert view panel starts with the
    /// last applied named position and the chosen display state (live
    /// drawing/1106; asb).
    pub fn drawing_prefill(&self, cx: &App) -> (noshape_model::drawing::AsmPosition, Option<String>) {
        let asm = self.assembly(cx);
        let pos = self.ui.np_applied.filter(|i| asm.is_some_and(|a| *i < a.named_positions.len())).map_or(noshape_model::drawing::AsmPosition::Default, noshape_model::drawing::AsmPosition::Position);
        let ds = self.ui.ds_selected.and_then(|i| asm.and_then(|a| a.display_states.get(i)).map(|d| d.name.clone()));
        (pos, ds)
    }

    pub fn new(doc: Entity<DocModel>, tab: TabId, gpu: Gpu, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Read before `doc` moves into the view: the document's assembly evaluator (derived parts' sources, DER8).
        let assemblies = doc.read(cx).assemblies.clone();
        let viewport = cx.new(|cx| {
            let mut vp = Viewport::new(gpu.clone(), window, cx);
            // An empty assembly's view (live hm1226-asm-bomrows4 s1: 3252.98 mm high, a 2 m cube about the origin fitted).
            vp.camera.fit_box(DVec3::NEG_ONE, DVec3::ONE, 1.0);
            vp.draw_on_at(gpui_kit::Edges::all(true));
            vp
        });
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&viewport, window, Self::on_viewport_event));
        // Typing into a selected BOM cell edits it, before any shortcut sees
        // the key (live; qa5 A11).
        let weak = cx.entity().downgrade();
        subs.push(cx.intercept_keystrokes(move |ev, window, cx| {
            let Some(view) = weak.upgrade() else { return };
            // A shortcut closes the graphics menu, then does its work.
            if view.read(cx).ui.ctx_menu.as_ref().is_some_and(|(_, menu, _)| menu.focus_handle(cx).contains_focused(window, cx) && menu.read(cx).closed_by_key(&ev.keystroke)) {
                view.update(cx, |this, cx| {
                    this.ui.ctx_menu = None;
                    window.focus(&this.focus, cx);
                    cx.notify();
                });
                crate::os_menu::send_again(&ev.keystroke, window, cx);
                return;
            }
            if view.update(cx, |this, cx| this.np_cell_key(&ev.keystroke, window, cx) || this.cfg_cell_key(&ev.keystroke, window, cx)) {
                cx.stop_propagation();
                return;
            }
            let taken = if ev.keystroke.key == "delete" && ev.keystroke.modifiers.number_of_modifiers() == 0 {
                view.update(cx, |this, cx| this.bom_clear_selected(window, cx))
            } else {
                let Some(text) = bom_panel::typed_text(&ev.keystroke) else { return };
                view.update(cx, |this, cx| this.bom_type_into(&text, window, cx))
            };
            if taken {
                cx.stop_propagation();
            }
        }));
        // The workspace draws this view as a cached view (`front_host`):
        // anything the document changes renders it again.
        subs.push(cx.observe(&doc, |_, _, cx| cx.notify()));
        let relation_select = cx.new(|_| crate::os_select::OsSelect::new("rel-type"));
        subs.push(cx.subscribe_in(&relation_select, window, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, window, cx| {
            let crate::os_select::OsSelectEvent::Picked(id) = ev;
            if let Some(k) = RELATION_KINDS.iter().copied().find(|k| noshape_ops::assembly::relation_name(*k) == id.as_ref()) {
                // The type box keeps the keyboard (live asm-relation-type-switch: its unlabelled input).
                this.ui.checkbox_focus = Some("");
                this.set_relation_kind(k, window, cx);
            }
        }));
        let replicate_select = cx.new(|_| crate::os_select::OsSelect::new("rep-scope"));
        subs.push(cx.subscribe_in(&replicate_select, window, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, _, cx| {
            use noshape_model::assembly::ReplicateScope;
            let crate::os_select::OsSelectEvent::Picked(id) = ev;
            let Some(o) = ReplicateScope::FACE.iter().chain(ReplicateScope::EDGE.iter()).copied().find(|o| o.label() == id.as_ref()) else { return };
            // (The value already shown changes nothing, the keyboard staying in the box: live rp133-tooltips s8.)
            let changed = this.pattern.as_ref().is_some_and(|p| this.replicate_scope(p, cx) != o);
            if let Some(p) = &mut this.pattern {
                if changed {
                    // Live (asm-replicate-match-features): an Undo step of the dialog, ✓ on, its field takes the next picks.
                    p.note_toggle();
                    p.scope_refs.clear();
                    p.active = Some(2);
                }
                p.scope = Some(o);
            }
            // The scope box keeps the keyboard (its unlabelled input, live asm-replicate-match-features); with the
            // instances picked, the scope's field takes it (live mistake-asm-replicate-features-nothing s5).
            if changed && this.pattern.as_ref().is_some_and(|p| !p.seeds.is_empty() && p.active == Some(2)) {
                this.ui.checkbox_focus = None;
                this.ui.keyboard_away = false;
            } else {
                this.ui.checkbox_focus = Some("");
            }
            this.update_pattern_preview(cx);
            cx.notify();
        }));
        // Esc on the open match list leaves the keyboard in the scope box (live rp133-peek1 s7: its unlabelled input).
        subs.push(cx.subscribe_in(&replicate_select, window, |this: &mut Self, _, _: &crate::os_select::OsSelectDismissed, _, cx| {
            this.ui.checkbox_focus = Some("");
            cx.notify();
        }));
        // Theming › Dark mode re-sets the graphics preferences: rebuild in the new colors.
        subs.push(cx.observe_global::<crate::graphics_prefs::GraphicsGlobal>(|this, cx| {
            // The perspective field of view follows the preference, as in
            // the Part Studio.
            let fov = (crate::graphics_prefs::get(cx).fov_deg as f64).to_radians();
            this.viewport.update(cx, |vp, _| vp.camera.fov_y = fov);
            this.ui.graphics = crate::graphics_prefs::get(cx);
            this.rebuild_scene(false, cx);
        }));
        subs.push(cx.subscribe_in(&doc, window, |this: &mut Self, _, ev: &DocEvent, window, cx| match ev {
            // Any tab can affect an assembly (Part Studios, sub-assemblies).
            DocEvent::TabChanged(t) => {
                // Target geometry of part patterns / replicates may have changed.
                if *t != this.tab {
                    this.pattern_resync = true;
                }
                this.schedule_eval(window, cx)
            }
            DocEvent::TabsChanged | DocEvent::UnitsChanged { .. } => this.schedule_eval(window, cx),
            DocEvent::ConfigShown { tab, values } if *tab == this.tab => this.show_config(values.clone(), window, cx),
            DocEvent::Reloaded => {
                this.close_mate(window, cx);
                // The toolbar shows a viewed version's bar at once, before the evaluation ends: a new slice (the
                // cached one, reused since its last paint, doesn't take a notification).
                if this.slices.is_some() {
                    let toolbar = this.toolbar_slice(cx);
                    if let Some(s) = this.slices.as_mut() {
                        s.toolbar = toolbar;
                    }
                }
                cx.notify();
                this.schedule_eval(window, cx)
            }
            DocEvent::Error(msg) => crate::toasts::notice(this, Self::toast_parts, (true, msg.clone()), cx),
            DocEvent::Info(msg) => crate::toasts::notice(this, Self::toast_parts, (false, msg.clone()), cx),
            DocEvent::NoticeOver(msg) => crate::toasts::over(this, Self::toast_parts, msg, cx),
            _ => {}
        }));
        let mut this = Self {
            tab,
            doc,
            gpu,
            viewport,
            var_tables: HashMap::new(),
            cube_hover: None,
            cube_origin: None,
            slices: None,
            // The document's (its drawings reuse its Part Studios' regenerations); Derived parts and custom features
            // read their sources as in the Part Studio (qa5 DER8).
            evaluator: assemblies,
            result: Arc::new(AssemblyResult::default()),
            built: None,
            built_key: None,
            cache: Default::default(),
            outline_meshes: Default::default(),
            scene_seq: 0,
            scene_task: None,
            eval_seq: 0,
            eval_task: None,
            catalog: Catalog::default(),
            catalog_boxes: None,
            selected: Vec::new(),
            selected_mate: None,
            list_hover_mate: None,
            hover: None,
            manip_hover: None,
            press_unsure: None,
            manip_click: None,
            glyph_over_part: false,
            glyph_press: None,
            hover_overlay: None,
            overlay_connectors: Vec::new(),
            overlay_sig: Vec::new(),
            pointer: DVec2::ZERO,
            infer: None,
            infer_choice: None,
            infer_entry: None,
            infer_vertex_glyph: false,
            infer_curved: false,
            mate: None,
            relation: None,
            relation_select,
            replicate_select,
            insert_open: false,
            insert_rigid: false,
            drag: None,
            anim: None,
            panel: None,
            right_fit: Default::default(),
            explode: None,
            isolate: None,
            show_mates: false,
            show_connectors: false,
            // Onshape's Insert dialog starts with the Parts filter on.
            ui: AsmUi { insert_filter: (true, false), tb_prefs: toolbar::AsmToolbarPrefs::load(), list_properties: crate::assembly_hooks::instance_list_properties(), graphics: crate::graphics_prefs::get(cx), ..Default::default() },
            print: None,
            expanded: HashSet::new(),
            message: None,
            toasts: Default::default(),
            mc: None,
            pattern: None,
            snap: None,
            show_mates_mode: false,
            placing: None,
            placing_point: None,
            manip_value: None,
            explode_edit: false,
            explode_progress: None,
            explode_preview: None,
            renaming: None,
            transient_sub: None,
            config_panel: None,
            replace_panel: None,
            triad: None,
            snap_drag: None,
            snap_fixed: false,
            pattern_resync: false,
            step_edit: None,
            ctrl_down: false,
            infer_locked: false,
            ext_updates: HashMap::new(),
            ext_checking: HashSet::new(),
            focus: cx.focus_handle(),
            pattern_flip_focus: [cx.focus_handle(), cx.focus_handle(), cx.focus_handle()],
            fitted_once: false,
            _subs: subs,
        };
        this.schedule_eval(window, cx);
        this
    }

    /// A part instance of a Composite part.
    fn is_composite_source(&self, source: &InstanceSource, cx: &App) -> bool {
        match source {
            InstanceSource::Part { studio, body, .. } => match self.doc.read(cx).session.doc.tab(*studio).map(|t| &t.content) {
                Some(TabContent::PartStudio(ps)) => ps.feature(body.feature).is_some_and(|f| f.type_id == "compositePart"),
                _ => false,
            },
            _ => false,
        }
    }

    /// The instance's Part Studio has configuration inputs (live qa5 CA1:
    /// such parts are listed with the configured part icon).
    fn is_configured_source(&self, source: &InstanceSource, cx: &App) -> bool {
        match source {
            InstanceSource::Part { studio, .. } | InstanceSource::PartStudio { studio, .. } => match self.doc.read(cx).session.doc.tab(*studio).map(|t| &t.content) {
                Some(TabContent::PartStudio(ps)) => !ps.configuration.inputs.is_empty(),
                _ => false,
            },
            _ => false,
        }
    }

    /// The instance the mate dialog's preview moves, once both its ends are picked.
    fn mate_preview_top(&self, cx: &App) -> Option<InstanceId> {
        let d = self.mate.as_ref()?.dialog.read(cx);
        let (Some(a), Some(b)) = (&d.a, &d.b) else { return None };
        let m = Mate::new(MateId(0), String::new(), d.mate_type(), a.clone(), b.clone());
        Some(noshape_ops::assembly::mate_preview_moving(self.assembly(cx)?, &m))
    }

    fn assembly<'a>(&self, cx: &'a App) -> Option<&'a Assembly> {
        match &self.doc.read(cx).session.doc.tab(self.tab)?.content {
            TabContent::Assembly(a) => Some(&**a),
            _ => None,
        }
    }

    fn units(&self, cx: &App) -> noshape_units::UnitPrefs {
        self.doc.read(cx).session.doc.settings.units
    }

    /// The variables an assembly field's expression sees (its inserted
    /// Variable Studios, then its configuration variables in the chosen configuration), for the number fields' evaluation.
    pub(super) fn variable_scope(&self, cx: &App) -> std::collections::BTreeMap<String, noshape_units::Quantity> {
        let Some(a) = self.assembly(cx) else { return Default::default() };
        let mut vars = noshape_model::variables::refs_variables(&self.doc.read(cx).session.doc, &a.variable_studios);
        vars.extend(a.configuration.inputs_only().variable_values(&self.ui.config_values, &self.units(cx)));
        vars
    }

    // ------------------------------------------------------------ evaluation

    /// Assembly to evaluate (with the mate being edited applied) and solve options.
    /// Mate `id` as the assembly has it in the chosen configuration (not the dialog's edit of it).
    fn effective_mate(&self, id: MateId, cx: &App) -> Option<noshape_model::assembly::Mate> {
        let a = self.assembly(cx)?;
        if !a.has_configured() {
            return a.mate(id).cloned();
        }
        let mut a = a.clone();
        a.apply_configuration(&self.ui.config_values);
        a.mate(id).cloned()
    }

    fn effective(&self, cx: &App) -> Option<(Assembly, SolveOptions)> {
        let mut asm = self.assembly(cx)?.clone();
        // The configuration chosen above the instance list.
        if asm.has_configured() {
            asm.apply_configuration(&self.ui.config_values);
        }
        // Replace instance: the picked replacement is previewed in place
        // before ✓ (live 842: drawn selected, mates that no longer resolve red).
        if let Some(s) = &self.replace_panel
            && let Some((source, base)) = &s.replacement
        {
            for id in &s.instances {
                asm.replace_instance(*id, source.clone(), base, s.all);
            }
        }
        self.with_part_studio_edit(&mut asm, cx);
        // A pattern dialog previews its pattern while open (live qa5 6: the
        // pattern's copies appear as soon as it opens; qa5 A8).
        // A Replicate with no scope or no match shows no copies (live rp133-reedit-individual s26).
        if let Some(s) = &self.pattern
            && let Some(pat) = self.pattern_from_session(s, cx).ok().or_else(|| self.unscoped_replicate(s, cx))
        {
            let id = pat.id;
            match asm.patterns.iter().position(|p| p.id == id) {
                Some(i) => asm.patterns[i] = pat.clone(),
                None => asm.patterns.push(pat.clone()),
            }
            if s.kind.matched() {
                match analysis::matched_targets(&self.result, &asm, &pat, &self.units(cx)) {
                    Ok(t) => {
                        let made = asm.sync_matched_pattern(id, t);
                        if !s.matched.is_empty() {
                            asm.number_copies_as_matched(id, &made, &s.matched);
                        }
                    }
                    Err(_) if s.kind == PatternDialogKind::Replicate => {
                        asm.sync_matched_pattern(id, Vec::new());
                    }
                    Err(_) => {}
                }
            } else {
                asm.sync_pattern(id);
            }
        }
        let mut opts = SolveOptions::default();
        if let Some(s) = &self.mate
            && let Some(mut m) = s.dialog.read(cx).to_mate(cx)
        {
            // Crossed limits leave the preview where it was (live pl134/sl134-limits-inverted s22).
            let crossed = s.dialog.read(cx).crossed_limits();
            m.limits.retain(|(k, _)| !crossed.contains(&k.as_str()));
            let fixed = |id: InstanceId| asm.instance(id).is_some_and(|i| i.fixed);
            // One of two free parts stays put (until Solve solves every
            // mate): for a new mate the one live keeps (`new_mate_stays`),
            // else the second connector's.
            if !s.solve_all && !fixed(m.a.instance) && !fixed(m.b.instance) {
                let stays = if s.editing.is_none() && m.mate_type != MateType::Width { noshape_model::assembly::eval::new_mate_stays(&self.result, &m, &self.units(cx)) } else { m.b.instance };
                opts.hold.push(stays);
            }
            // Until Solve only this mate is solved (help: Mates), so instances
            // mated to the moving one stay where they are.
            if !s.solve_all {
                opts.only_mate = Some(m.id);
                opts.new_mate = s.editing.is_none() && !s.snapped;
            }
            // A new mate brings its connectors together (free values zero;
            // live qa5 A4: Slider flip turns the block over onto the plate).
            if s.editing.is_none() && !s.solve_all {
                opts.hold_values.extend(noshape_model::assembly::eval::new_mate_holds(&m, &self.units(cx)));
            }
            // An edited mate keeps its free values, so Flip / Reorient (A / Q) turn the free part (live mate-keys-1118:
            // Q turns pin-block's pin −90° about the Revolute's axis). The first change of its limits (ticked, or a new
            // value) puts them back to zero (live asm40-slider-drag-then-limits s24, hm1222-userflow5 s168); the next
            // ones go on from the preview (mate limits r1-r4: 30°, then a maximum of 5 → 5°).
            if let Some(v) = s.editing.filter(|_| !s.solve_all).and_then(|id| self.result.solved.mate_values.get(&id)) {
                let units = self.units(cx);
                let home = s.dialog.read(cx).limits_changed() && s.opened_values.is_some_and(|o| o.iter().zip(v).all(|(o, v)| (o - v).abs() < 1e-9));
                opts.hold_values.extend(noshape_model::assembly::eval::mate_dofs(m.mate_type).iter().map(|(ix, _)| (m.id, *ix, noshape_model::assembly::eval::held_in_limits(&m, *ix, if home { 0.0 } else { v[*ix] }, &units))));
            }
            // An edited Ball goes back in line at its limit's first change and stays so (live asm41-ball s35); at Opposite
            // direction too, turned over, and back in line at the next (live hm1227-asm-balledit2 t1 and t2 s30, s34), and
            // at Reorient, with its quarter turn (hm1229-asm-ballreorientc t1 and t2 s33).
            if s.ball_in_line(&m, cx) {
                opts.hold_values.extend(noshape_model::assembly::eval::new_mate_holds(&m, &self.units(cx)));
            }
            // A crossed pair's free value stays where the preview had it (live pl134-limits-inverted s22: Planar X at 5 mm
            // with the maximum typed at -5).
            if let Some(last) = self.result.solved.mate_values.get(&m.id) {
                let crossed: Vec<usize> = crossed.iter().filter_map(|k| noshape_model::assembly::eval::limit_index(k)).collect();
                for h in opts.hold_values.iter_mut().filter(|h| h.0 == m.id && crossed.contains(&h.1)) {
                    h.2 = last[h.1];
                }
            }
            match s.editing.and_then(|id| asm.mates.iter().position(|x| x.id == id)) {
                Some(i) => asm.mates[i] = m,
                None => asm.mates.push(m),
            }
        }
        // A mate left incomplete (a chip's ×, both ends on one instance) leaves the parts where its preview had them
        // (live asm371-chip-x-repick s8: the pin stays at its preview pose).
        if let Some(s) = &self.mate
            && s.dialog.read(cx).to_mate(cx).is_none()
        {
            for (id, p) in &self.result.solved.placements {
                if s.opened_at.get(id) != Some(p)
                    && let Some(i) = asm.instance_mut(*id)
                {
                    i.placement = *p;
                }
            }
        }
        // The open Group dialog's group: its errors show as it opens (live2 asm-dialogs-1119 grp: "Mate cannot be added
        // between member of same group." on Revolute 1 at once).
        if let Some((editing, ids)) = self.ui.group.clone()
            && (!ids.is_empty() || !self.ui.group_patterns.is_empty())
        {
            noshape_ops::assembly::commit_group(&mut asm, editing, ids, self.ui.group_patterns.clone());
        }
        // Parts dragged with a Mate connector's dialog open stay there while it previews.
        if self.mc.as_ref().is_some_and(|s| s.dragged) {
            noshape_ops::assembly::fold_solved(&mut asm, &self.result);
        }
        // Mate connector being edited: previewed as a regular assembly connector.
        if let Some(s) = self.mc.as_ref().filter(|s| !s.implicit)
            && let Some(c) = s.to_connector(cx)
        {
            match asm.connectors.iter().position(|x| x.id == c.id) {
                Some(i) => asm.connectors[i] = c,
                None => asm.connectors.push(c),
            }
        }
        Some((asm, opts))
    }

    pub fn schedule_eval(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_implicit_mc(cx);
        let Some((asm, opts)) = self.effective(cx) else { return };
        self.load_cached_result(&asm, window, cx);
        if self.ui.opened_at.is_none() {
            self.ui.opened_at = Some(std::time::Instant::now());
            self.ui.loading_timer = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(crate::display_cache::LOADING_DELAY).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            }));
        }
        let doc = self.doc.read(cx).session.doc.clone();
        let evaluator = self.evaluator.clone();
        let explode = self.explode;
        let self_tab = self.tab;
        // A big assembly (the last result's, or the cached one's): its bodies get their coarser levels too.
        let big = big_scene(&self.result);
        // On a software rasteriser a big scene's dense bodies draw their proxies: made here, off the UI thread.
        let proxies = big && self.gpu.is_software();
        self.eval_seq += 1;
        let seq = self.eval_seq;
        self.eval_task = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(10)).await;
            let (result, catalog, regens) = cx
                .background_spawn(async move {
                    // Below the UI thread and the frames (threads.rs).
                    noshape_render::threads::lower_priority();
                    let mut ev = evaluator.lock();
                    ev.retain_tabs(&doc);
                    ev.set_coarser_levels(big);
                    // `NOSHAPE_PERF`: a.eval (evaluate after an edit), a.eval_catalog
                    // (the Insert catalog), a.eval_apply (UI thread).
                    static FIRST: std::sync::Once = std::sync::Once::new();
                    FIRST.call_once(|| noshape_render::perf::milestone("open: first regen started"));
                    let t = std::time::Instant::now();
                    let result = ev.evaluate(&doc, &asm, &opts, explode);
                    if proxies {
                        result.occurrences.iter().filter_map(|o| o.coarser.first()).for_each(|m| m.warm_proxy());
                    }
                    noshape_render::perf::record("a.eval", t.elapsed());
                    let tc = std::time::Instant::now();
                    let tabs = doc.ordered_tabs().into_iter().filter(|t| matches!(t.content, TabContent::PartStudio(_))).map(|t| (t.id, ConfigValues::default())).collect();
                    ev.prewarm(&doc, tabs);
                    let mut catalog = Catalog::default();
                    let mut studios = Vec::new();
                    for t in doc.ordered_tabs() {
                        match &t.content {
                            TabContent::PartStudio(ps) => studios.push((t, ps, ev.studio(&doc, t.id, &ConfigValues::default()))),
                            TabContent::Assembly(_) if !contains_assembly(&doc, t.id, self_tab, 0) => catalog.assemblies.push((t.id, t.name.clone())),
                            _ => {}
                        }
                    }
                    for (t, ps, r) in &studios {
                        let composites: Vec<BodyId> = r.as_ref().map(|r| r.display.bodies.iter().filter(|b| ps.feature(b.id.feature).is_some_and(|f| f.type_id == "compositePart")).map(|b| b.id.clone()).collect()).unwrap_or_default();
                        let parts = r
                            .as_ref()
                            .map(|r| {
                                r.display
                                    .bodies
                                    .iter()
                                    .filter(|b| matches!(b.kind, BodyKind::Solid | BodyKind::Surface))
                                    .map(|b| (b.id.clone(), b.name.clone(), b.bounds, b.kind == BodyKind::Surface))
                                    .collect()
                            })
                            .unwrap_or_default();
                        let sketches = r.as_ref().map(|r| r.context.sketches.iter().filter(|s| s.sketch.entities().any(|e| !e.construction)).map(|s| (s.feature, s.name.clone())).collect()).unwrap_or_default();
                        let sheet_metal = ps.features.iter().any(|f| f.type_id == "sheetMetalStart");
                        catalog.studios.push(CatalogStudio { tab: t.id, name: t.name.clone(), parts, sketches, composites, sheet_metal });
                    }
                    noshape_render::perf::record("a.eval_catalog", tc.elapsed());
                    log::info!(target: "perf", "assembly: evaluated in {:.0} ms, catalog {:.0} ms", tc.duration_since(t).as_secs_f64() * 1e3, tc.elapsed().as_secs_f64() * 1e3);
                    let regens: Vec<(TabId, Arc<noshape_model::regen::RegenResult>)> = studios.iter().filter_map(|(t, _, r)| Some((t.id, r.clone()?))).collect();
                    (result, catalog, regens)
                })
                .await;
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                if seq != this.eval_seq {
                    return;
                }
                this.eval_task = None;
                this.catalog = catalog;
                // The parts' exact boxes (live qa5 A18: a repeat insert lands at exactly bbox/8; the display box has
                // OCCT's gap) after the assembly is up: before it they were 3 s of asm-xdev-subs' cold open.
                this.catalog_boxes = Some(cx.spawn(async move |this, cx| {
                    let boxes = cx.background_spawn(async move { exact_boxes(&regens) }).await;
                    let _ = this.update(cx, |this: &mut Self, _| {
                        for s in &mut this.catalog.studios {
                            for p in &mut s.parts {
                                if let Some(b) = boxes.get(&(s.tab, p.0.clone())) {
                                    p.2 = Some(*b);
                                }
                            }
                        }
                    });
                }));
                let t = std::time::Instant::now();
                // First seen big (an open with no cached result): once more with the coarser levels (only meshing:
                // the studios' features stay cached).
                let again = !big && big_scene(&result);
                this.apply_result(Arc::new(result), window, cx);
                noshape_render::perf::record("a.eval_apply", t.elapsed());
                log::info!(target: "perf", "assembly: applied in {:.0} ms, again {again}", t.elapsed().as_secs_f64() * 1e3);
                this.note_open_result(cx);
                this.note_real_result(window, cx);
                if again {
                    this.schedule_eval(window, cx);
                }
            });
        }));
        cx.notify();
    }

    /// The triad's centre ball dragged to `position`: it follows the pointer on the screen-parallel plane through it;
    /// over a part it sits on the face's nearest inference point, the triad unturned; the release leaves the triad where
    /// the ball is (live triad-snap-1121).
    fn move_ball(&mut self, position: DVec2, cx: &mut Context<Self>) {
        let Some(d) = &self.drag else { return };
        let (pp, n, g0) = (d.plane_point, d.plane_normal, d.grab0);
        let rot = self.manipulator(cx).map(|f| f.rotation).unwrap_or_default();
        let free = Frame::new(pp + (self.ray_plane(position, pp, n, cx).unwrap_or(g0) - g0), rot);
        let snap = self.triad_snap(position, cx);
        let shown = snap.as_ref().map_or(free, |s| Frame::new(s.marks[s.chosen].origin, rot));
        if let Some(d) = self.drag.as_mut() {
            d.triad_preview = Some(shown);
            d.ball_snap = snap;
            d.ball_at = Some(position);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The opening assembly's loading message (live2 feedback.json documentLoad, as a Part Studio's): "Loading studio
    /// data…" until its first evaluation (or its cached result) is in, after a moment.
    pub(crate) fn loading_message(&self) -> Option<&'static str> {
        if self.ui.real_result_in || self.ui.cached_view || self.ui.opened_at.is_none_or(|t| t.elapsed() < crate::display_cache::LOADING_DELAY) {
            return None;
        }
        Some("Loading studio data…")
    }

    fn apply_result(&mut self, result: Arc<AssemblyResult>, _window: &mut Window, cx: &mut Context<Self>) {
        let before = std::mem::replace(&mut self.result, result);
        self.keep_inference(&before, cx);
        if let Some(at) = self.drag.as_ref().filter(|d| d.started && d.handle == Some(ManipHandle::Center)).and_then(|d| d.ball_at) {
            self.move_ball(at, cx);
        }
        // The readout follows the new geometry, and picks of parts that are
        // gone (undone in their Part Studio) drop out (qa4 round 5 s4).
        let result = self.result.clone();
        self.ui.entity_sel.retain(|k| analysis::pick_exists(&result, k));
        self.update_entity_measure();
        self.refresh_center_of_mass(cx);
        if std::mem::take(&mut self.pattern_resync) && self.mate.is_none() && self.pattern.is_none() {
            self.resync_patterns(cx);
        }
        self.check_external_updates(cx);
        self.publish_stale_contexts(cx);
        if self.explode.is_some() || self.placing.is_some() {
            // Re-apply display-only state (explode playback, cursor placement).
            self.update_placing(cx);
            self.apply_display(cx);
            if std::mem::take(&mut self.ui.drop_on_result) {
                self.drop_when_placed(cx);
            }
        }
        self.refresh_pattern_matches(cx);
        // Only placements changed (a mate dialog's preview, a solve): the
        // built scene follows them (pins-assembly-1000: a rebuild was ~17 ms
        // on the UI thread).
        let same = self.built_key.as_ref().is_some_and(|(sig, opts)| *sig == assembly_scene::occurrence_signature(&self.result) && opts.same_display(&self.scene_options(cx)));
        if same && self.scene_task.is_none() && self.built.as_mut().is_some_and(|b| assembly_scene::retransform(b, &self.result)) {
            self.refresh_scene(true, cx);
        } else {
            self.rebuild_scene_in_background(cx);
        }
        if !self.fitted_once && let Some(bounds) = self.fit_bounds() {
            self.fitted_once = true;
            let inset = self.fit_inset();
            self.viewport.update(cx, |vp, cx| {
                (vp.fit_bounds, vp.fit_inset_left) = (Some(bounds), inset);
                vp.camera.set_view(StandardView::Trimetric);
                vp.zoom_to_fit(false, cx)
            });
        }
        if let Some(s) = &self.mate {
            let id = s.dialog.read(cx).id;
            let status = self.result.mates.iter().find(|m| m.id == id);
            let msg = status.filter(|m| !m.ok).and_then(|m| m.message.clone());
            let inactive = status.filter(|m| m.inactive).and_then(|m| m.message.clone());
            // Instances whose part is gone (live E15).
            let lost: HashMap<InstanceId, String> = self.result.nodes.iter().filter(|n| n.error.as_ref().is_some_and(|e| !e.is_empty()) && n.path.len() == 1).map(|n| (n.path[0], n.name.clone())).collect();
            let units = self.units(cx);
            let unresolvable = matches!(msg.as_deref(), Some("Mate cannot resolve mate connectors." | "Selection is invalid."));
            let off: Vec<InstanceId> = self.assembly(cx).map(|a| a.instances.iter().filter(|i| i.suppressed).map(|i| i.id).collect()).unwrap_or_default();
            s.dialog.update(cx, |d, cx| {
                d.lost = (0..4).filter_map(|i| d.field(i).and_then(|c| lost.get(&c.instance)).map(|n| (i, n.clone()))).collect();
                d.instance_lost = !d.lost.is_empty();
                let name = |c: &MateConnectorRef| self.result.node(&[c.instance]).map(|n| n.name.clone()).unwrap_or_default();
                d.unresolved = (0..4).filter_map(|i| d.field(i).filter(|c| unresolvable && !self.result.pick_resolves(c, &units)).map(|c| (i, name(c)))).collect();
                // A Tangent's lost face: "Missing entity of <instance>" (live errors-1123 mates).
                if d.mate_type == MateType::Tangent {
                    d.lost.extend(std::mem::take(&mut d.unresolved));
                }
                d.dimmed = (0..4).filter(|&i| d.field(i).is_some_and(|c| off.contains(&c.instance))).collect();
                if d.a.is_some() && d.b.is_some() {
                    d.status = msg;
                }
                d.inactive = inactive;
                cx.notify();
            });
        }
        cx.notify();
    }

    fn scene_options(&self, cx: &App) -> AsmSceneOptions {
        let mut o = AsmSceneOptions { isolate: self.isolate.clone(), ..Default::default() };
        if let Some(z) = self.active_zebra() {
            o.zebra = Some(noshape_render::Zebra { stripes: z.stripes, flip: z.flip });
            o.hide_edges = !z.show_edges;
        }
        // Reflection analysis: edges follow Show edges from the moment the
        // dialog opens (live analysis/10), the environment once chosen.
        if let Some(s) = self.active_reflection() {
            o.hide_edges = !s.show_edges;
        }
        o.reflection = self.scene_reflection(cx);
        if let Some(t) = &self.ui.transparent {
            o.ghost_paths = t.clone();
        }
        if let Some(s) = &self.ui.section {
            o.section = s.planes.iter().map(|p| p.clip()).collect();
            // Exclude: the listed instances stay whole; Include: only they are cut.
            o.section_skip = if s.include { self.result.occurrences.iter().map(|oc| oc.top()).filter(|t| !s.items.contains(t)).collect() } else { s.items.iter().copied().collect() };
            o.section_selected = s.dialog.as_ref().filter(|d| d.chosen).map(|d| d.active);
        }
        o.display_mode = self.ui.display_mode;
        o.hidden_edges_visible = self.ui.hidden_edges_visible;
        // Live (mates.json insert_dialog): the instance on the pointer shows its hidden edges through other parts.
        o.xray_tops = self.placing.iter().flatten().copied().collect();
        // So does the part a mate's preview moves (live feel cov-1120 A2: a Fastened block sunk into the other, its
        // edges a thin amber box through it).
        // (An edited mate's moving part takes the selected look instead: live asm/mate-edit-look-1122.)
        if self.mate.as_ref().is_some_and(|s| s.editing.is_none()) {
            o.preview_tops.extend(self.mate_preview_top(cx));
        }
        o.xray_tops.extend(o.preview_tops.iter().copied());
        o.tangent_edges = self.ui.tangent_edges;
        o.graphics = self.ui.graphics;
        o.software = self.gpu.is_software();
        // Interference detection: everything see-through around the red
        // overlaps, still pickable for Instances to analyze (live 736).
        if self.interference_shown() && o.isolate.is_none() {
            o.isolate = Some(HashSet::new());
            o.pick_dimmed = true;
        }
        if self.isolate.is_some() {
            let internal = self.ui.iso_internal;
            o.dim_alpha = Some(crate::isolate_ui::isolate_alpha(crate::isolate_ui::remembered_knob(internal, cx), internal));
            o.front_internal = internal;
        } else if self.ui.transparent.is_some() {
            o.dim_alpha = self.ui.transparency;
        }
        if self.isolate.is_some() || self.ui.transparent.is_some() {
            // Only with Select transparent geometry: Alt doesn't pick faded instances (live asm-hover-combined-1126 (5)).
            o.pick_dimmed = self.ui.select_transparent;
        }
        if let Some(s) = &self.snap_drag
            && s.started
        {
            o.ghost_tops.insert(s.top);
        }
        o
    }

    fn rebuild_scene(&mut self, geometry_changed: bool, cx: &mut Context<Self>) {
        let opts = self.scene_options(cx);
        // (Never waits on a background build holding the cache: it goes behind it instead.)
        let Some(mut cache) = self.cache.try_lock() else { return self.rebuild_scene_in_background(cx) };
        let built = assembly_scene::build(&self.result, &opts, &mut cache, self.gpu.uploader());
        drop(cache);
        self.scene_seq += 1;
        self.scene_task = None;
        self.install_scene(built, opts, geometry_changed, cx);
    }

    /// Built at once, after a background build still holding the cache: the page takes the scene right away.
    fn rebuild_scene_for_print(&mut self, cx: &mut Context<Self>) {
        drop(self.cache.lock());
        self.rebuild_scene(true, cx);
    }

    /// A new evaluation's scene, built off the UI thread (infento's took 0.6 s); the previous one stays drawn, without
    /// picks, until it is in.
    fn rebuild_scene_in_background(&mut self, cx: &mut Context<Self>) {
        self.scene_seq += 1;
        let seq = self.scene_seq;
        let (result, opts, cache, up) = (self.result.clone(), self.scene_options(cx), self.cache.clone(), self.gpu.uploader().clone());
        let queued = std::time::Instant::now();
        let build = cx.background_spawn(async move {
            let start = std::time::Instant::now();
            let mut cache = cache.lock();
            let locked = std::time::Instant::now();
            let built = assembly_scene::build(&result, &opts, &mut cache, &up);
            let ms = |a: std::time::Instant, b: std::time::Instant| (b - a).as_secs_f64() * 1e3;
            log::info!(target: "perf", "assembly scene: waited {:.0} ms to start, {:.0} ms for the cache, built in {:.0} ms", ms(queued, start), ms(start, locked), ms(locked, std::time::Instant::now()));
            (built, opts)
        });
        self.scene_task = Some(cx.spawn(async move |this, cx| {
            let (built, opts) = build.await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if this.scene_seq != seq {
                    return;
                }
                this.scene_task = None;
                this.install_scene(built, opts, true, cx);
                cx.notify();
            });
        }));
    }

    fn install_scene(&mut self, built: AsmBuilt, opts: AsmSceneOptions, geometry_changed: bool, cx: &mut Context<Self>) {
        self.built_key = Some((assembly_scene::occurrence_signature(&self.result), opts));
        let (prio, class) = (built.picks.priority_fn(), built.picks.class_fn());
        self.built = Some(built);
        // (The model's frame is the first with its scene: built in the background.)
        if let Some(what) = self.ui.scene_milestone.take() {
            noshape_render::perf::arm_frame_milestone(what);
        }
        self.viewport.update(cx, |vp, _| {
            vp.pick_priority = prio;
            vp.pick_class = class;
        });
        // (The press capture's pick bound and model follow the scene.)
        self.update_capture(cx);
        self.refresh_scene(geometry_changed, cx);
    }

    /// After a drag step: the built scene's instances follow the new
    /// placements (no rebuild of picks and instances; 1000 pins rebuilt
    /// every frame cost ~20 ms), or a rebuild when the occurrences changed.
    fn move_scene(&mut self, cx: &mut Context<Self>) {
        let moved = self.scene_task.is_none() && self.built.as_mut().is_some_and(|b| assembly_scene::retransform(b, &self.result));
        if moved {
            self.refresh_scene(true, cx);
        } else {
            self.rebuild_scene(true, cx);
        }
    }

    fn triad_size(&self) -> f64 {
        self.result.bounds().map(|(a, b)| (b - a).length() * 0.06).unwrap_or(0.01).clamp(0.002, 1.0)
    }

    /// Instance rows drawn "related-highlight" (live 305): the selected
    /// mate's instances; none while a mate's connector is open from its chip
    /// (live 578: then only its owner's row, selected; see `chip_mc_owner`).
    fn related_instances(&self, cx: &App) -> Vec<InstanceId> {
        if self.chip_mc_owner().is_some() {
            return Vec::new();
        }
        // (Not while a pattern's dialog is open: its seed's row is selected alone, live asm42-linear-pattern-edit-later s28,
        // rp133-reedit-individual s21.)
        let mut tops = self.selected_mate.filter(|id| self.pattern.as_ref().is_none_or(|p| p.editing != Some(*id))).map(|id| self.mate_instances(id, cx)).unwrap_or_default();
        tops.extend(self.selected.iter().copied().filter(|t| self.pattern.is_none() && self.picked_inside(*t)));
        tops.extend(self.mate_dialog_connectors(cx).into_iter().map(|(_, owner)| owner));
        // The Driving mate selector's mates relate their instances (live asm-mate-menu-edit-driver-mate), and so do the
        // mates picked for a new relation (asm43-gear-ratio1 s42); an opened one's don't (asm42-rack-drag-slider-reverse
        // s67, asm42-gear-reverse-edit s62, asm42-screw-edit-reverse s37).
        let new_relation = self.relation.as_ref().filter(|r| r.editing.is_none()).map(|_| self.relation_picks()).unwrap_or_default();
        tops.extend(self.ui.np_driver.iter().flat_map(|d| d.mates.iter()).chain(&new_relation).flat_map(|m| self.mate_instances(*m, cx)));
        // Live hm1226-asm-bomrows: a selected BOM row counts a part inside.
        tops.extend(self.ui.bom_rows.iter().flat_map(|l| &l.instances).filter(|p| p.len() > 1).map(|p| p[0]));
        tops
    }

    /// A pattern's or Replicate's row is related while one of its copies is picked (live rp133-delete-copy s22: a face;
    /// rp517-copy-row-tip s17: its row).
    pub(super) fn pattern_related(&self, id: MateId, asm: &Assembly) -> bool {
        let copy = |i: InstanceId| asm.generated_by(i).is_some_and(|g| g.id == id);
        self.ui.entity_sel.iter().any(|(path, _)| path.first().is_some_and(|t| copy(*t))) || self.selected.iter().any(|i| copy(*i)) || (self.scope_on_copy(asm) && self.pattern.as_ref().is_some_and(|p| p.editing == Some(id)))
    }

    /// An open Replicate's scope holds a face of one of its own copies, a new one's only in the preview (live
    /// rp517-features-two s9, rp517-repick-removes s12: its row related).
    pub(super) fn scope_on_copy(&self, asm: &Assembly) -> bool {
        let Some(p) = self.pattern.as_ref().filter(|p| p.kind == PatternDialogKind::Replicate) else { return false };
        p.scope_refs.iter().any(|r| asm.instance(r.instance).is_none() || p.editing.is_some_and(|id| asm.generated_by(r.instance).is_some_and(|g| g.id == id)))
    }

    /// The named mate connectors in the open mate dialog's fields, with their instances: their rows show as selected
    /// and their instances' as related (live asm40-mc-front-face s15).
    pub(super) fn mate_dialog_connectors(&self, cx: &App) -> Vec<(MateId, InstanceId)> {
        let Some(d) = self.mate.as_ref().map(|s| s.dialog.read(cx)) else { return Vec::new() };
        d.slots().into_iter().flatten().filter_map(|c| c.connector.map(|id| (id, c.instance))).filter(|(_, i)| *i != InstanceId::ORIGIN).collect()
    }

    /// A subassembly selected only through entities of its parts: its row is related, not selected (live2 asm-feel
    /// (3b): the collapsed sub's row grey).
    fn picked_inside(&self, top: InstanceId) -> bool {
        let mut of_top = self.ui.entity_sel.iter().filter(|(p, _)| p[0] == top).peekable();
        of_top.peek().is_some() && of_top.all(|(p, _)| p.len() > 1)
    }

    /// The top instance owning the connector open from a mate's chip.
    fn chip_mc_owner(&self) -> Option<InstanceId> {
        let c = self.mc.as_ref().filter(|m| m.for_mate.is_some())?.on.as_ref()?;
        Some(c.path.first().copied().unwrap_or(c.instance))
    }

    /// The part in an open Tangent dialog's active box.
    fn tangent_part(&self, cx: &App) -> Option<InstanceId> {
        self.mate.as_ref()?.dialog.read(cx).tangent_part()
    }

    /// The mates in an open relation dialog.
    pub(super) fn relation_picks(&self) -> Vec<MateId> {
        self.relation.as_ref().map(|r| [r.a, r.b].into_iter().flatten().collect()).unwrap_or_default()
    }

    fn mate_instances(&self, id: MateId, cx: &App) -> Vec<InstanceId> {
        let Some(a) = self.assembly(cx) else { return vec![] };
        if let Some(m) = a.mate(id) {
            return m.instances();
        }
        if let Some(p) = a.pattern(id) {
            return p.seeds.iter().copied().chain(p.generated.iter().map(|g| g.instance)).collect();
        }
        if let Some(g) = a.groups.iter().find(|g| g.id == id) {
            return a.group_members(g);
        }
        a.connector(id).map(|c| vec![c.owner()]).unwrap_or_default()
    }

    /// Push highlight state + overlays to the viewport.
    fn refresh_scene(&mut self, geometry_changed: bool, cx: &mut Context<Self>) {
        // What a press does follows the selection shown (a cleared selection's next press on empty space boxes, not
        // only after a hover came: the T1 box test failed under load, 11-20).
        self.update_capture(cx);
        // Entities of instances no longer selected drop out (a list click or
        // Space replaced the selection).
        let before = self.ui.entity_sel.len();
        let selected = self.selected.clone();
        self.ui.entity_sel.retain(|(p, _)| selected.contains(&p[0]));
        if self.ui.entity_sel.len() != before {
            self.update_entity_measure();
        }
        // Instances selected through their entities show only those (amber);
        // the others (list rows, boxes) are filled whole.
        // A pattern's other field active: the selection is that field's pick, its entity outlined, not the Instances
        // (live 64: Mirror plane's face; as the recorder reads it).
        let pattern_pick = self.pattern.as_ref().and_then(|p| p.active.map(|k| [&p.axis, &p.axis2, &p.axis3].get(k).and_then(|a| (*a).clone())));
        let tops: Vec<InstanceId> = if pattern_pick.is_some() { Vec::new() } else { self.selected.iter().copied().filter(|t| !self.ui.entity_sel.iter().any(|(p, _)| p[0] == *t)).collect() };
        let Some(built) = &self.built else { return };
        let mut h = Highlights { selected_tops: tops, selected_entities: self.ui.entity_sel.clone(), entities_only: pattern_pick.is_some(), ..Default::default() };
        if let Some(Some(c)) = &pattern_pick {
            let mut path = c.path.clone();
            path.push(c.instance);
            let entity = match &c.reference {
                Reference::Implicit { on, .. } => (**on).clone(),
                r => r.clone(),
            };
            h.selected_entities.push((path, entity));
        }
        // A mate's connector open from its chip (live assembly/578,
        // MATE-CONNECTOR-PANEL-HIGHLIGHT): only its origin entity is shown,
        // selected; no whole-part amber.
        let chip_mc = self.mc.as_ref().filter(|m| m.for_mate.is_some()).and_then(|m| m.on.clone());
        if let Some(c) = &chip_mc {
            let mut path = c.path.clone();
            path.push(c.instance);
            h.selected_entities.push((path, c.reference.clone()));
        }
        let size = self.triad_size();
        let units = self.units(cx);
        // (Picking a mate connector shows its own hover look, below.) An instance on the pointer from Insert lights
        // nothing under it (live feel/mates insert-preview-follows-pointer.png), unless Snap mode looks for a face.
        let placing_free = (self.placing.is_some() && self.snap.is_none()) || self.ui.placed_at == Some(self.pointer);
        // Live (behaviours "feel (3D): assembly", FEEL-ASM-DRAG-LIT): nothing lit while an instance is dragged.
        let dragging = self.drag.as_ref().is_some_and(|d| d.started && d.handle.is_none());
        let dialog_mate = self.mate.as_ref().and_then(|s| s.dialog.read(cx).to_mate(cx));
        let moving = dialog_mate.as_ref().and(self.mate_preview_top(cx));
        let still = self.mate.as_ref().is_some_and(|s| s.hud.is_some() && self.manip_click.is_some_and(|(at, _)| s.hud == Some(at)));
        // Editing an exploded view, the selected instance lights nothing under the pointer (live asm-hover-combined-1126
        // (7) j7b: 0 px after its step); nor does the part a mate's preview moves under an arriving pointer ((4) d4a).
        let explode_selected = |t: &AsmPickTarget| self.explode_edit && t.path.first().is_some_and(|top| self.selected.contains(top));
        let previewed = |t: &AsmPickTarget| !still && moving.is_some() && t.path.first() == moving.as_ref();
        if let Some(t) = self.hover.as_ref().filter(|t| !placing_free && !dragging && !explode_selected(t) && !previewed(t))
            && matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex)
            && self.pick_mode(cx) != Some(PickMode::Inference)
        {
            h.hover_entity = Some((t.path.clone(), t.reference.clone()));
            // Live (behaviours "Assembly selection model" (1)): a hovered face
            // shows its boundary edges orange, no fill.
            // Live2 asm-feel (3b): and the part's silhouette, only that part's inside a subassembly.
            if t.kind == PickKind::Face {
                h.hover_outline = Some((t.path.clone(), t.reference.clone()));
                h.hover_part = Some(t.path.clone());
            }
        }
        let mate_glyph = |h: &mut Highlights, ms: &noshape_model::assembly::eval::MateStatus, strong: bool, scale: f64| {
            for f in [ms.frame_a, ms.frame_b].into_iter().flatten() {
                h.triads.push(Triad { frame: f, size: size * scale, strong });
            }
            if let (Some(a), Some(b)) = (ms.frame_a, ms.frame_b)
                && a.origin.distance(b.origin) > 1e-9
            {
                h.mate_lines.push((a.origin, b.origin, strong));
            }
        };
        // A selected mate with a rotation shows its value arc (live 305z);
        // so does the mate dialog's Animate preview (live 575).
        for d in self.value_dims(cx) {
            match d.shape {
                behaviors::ValueShape::Arc(arc) => h.value_arcs.push(arc),
                behaviors::ValueShape::Line(line) => h.value_lines.push(line),
            }
        }
        // Mate highlight: a selected mate shows only its mated faces /
        // edges amber (live 305, qa5 MT7); a hovered row its instances.
        // Both show the connector triads.
        // The mate dialog's mate, once both connectors are in: the lettered triad, its glyph, the face that stays filled
        // the picks' yellow and the moving part unfilled, its edges through the other (live feel cov-1120 A2; a selected
        // mate's faces amber, live 2220).
        let shown_mate = dialog_mate.as_ref().map(|m| m.id).or(self.selected_mate);
        let in_dialog = dialog_mate.is_some();
        let selected_mate = dialog_mate.or_else(|| self.selected_mate.and_then(|id| self.assembly(cx).and_then(|a| a.mate(id).cloned())));
        if let Some(m) = &selected_mate {
            for c in m.connectors() {
                let entity = match &c.reference {
                    Reference::Implicit { on, .. } if matches!(**on, Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_)) => Some((**on).clone()),
                    r @ (Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_)) => Some(r.clone()),
                    _ => None,
                };
                if let Some(e) = entity {
                    let mut path = vec![c.instance];
                    path.extend(c.path.iter().copied());
                    match moving {
                        Some(top) if path[0] == top => {}
                        // The part it sits on outlined as the first pick's was (live workflows-1122 08 s07 / s08).
                        Some(_) => {
                            h.picked_parts.push(path.clone());
                            h.picked_entities.push((path, e));
                        }
                        None if in_dialog => h.selected_entities.push((path, e)),
                        // A mate selected (its row or glyph): its faces as a mate dialog's picks, #e5b826 inside a
                        // #ffc20e line (live asm-hover-matrix-1128 s4a: (229,184,38), (255,194,14)).
                        None => h.picked_entities.push((path, e)),
                    }
                }
            }
        }
        // A relation dialog's mates as shown ones: their instances lit, their triads (live wf25 step 28, Gear 1).
        let relation_mates = self.relation.as_ref().map(|r| [r.a, r.b]).unwrap_or_default();
        for mid in [shown_mate, self.lit_mate()].into_iter().chain(relation_mates).flatten() {
            // A hovered mate row outlines its parts, as an instance row (live errors-1123 mates *-vp: faces plain, edges
            // #ffc685; behaviours "Hovering a mate row also outlines its mated parts orange").
            if Some(mid) == self.lit_mate() && shown_mate != Some(mid) && !relation_mates.contains(&Some(mid)) {
                h.hover_tops.extend(self.mate_instances(mid, cx));
            } else if selected_mate.as_ref().is_none_or(|m| m.id != mid) {
                h.accent_tops.extend(self.mate_instances(mid, cx));
            }
            if let Some(ms) = self.result.mates.iter().find(|m| m.id == mid) {
                mate_glyph(&mut h, ms, true, 1.0);
            }
            if let Some(c) = self.result.connectors.iter().find(|c| c.id == mid)
                && let Some(f) = c.frame
            {
                h.triads.push(Triad { frame: f, size: size * 1.2, strong: true });
            }
        }
        if let Some(mid) = self.ui.mate_picked_through.filter(|_| self.pick_mode(cx).is_some()) {
            h.hover_tops.extend(self.mate_instances(mid, cx));
        }
        // Shown mates draw their glyphs alone at rest, no connector triads (live2 mate-glyphs 11-17: the triad only
        // once the mate is selected).
        // Instance row hovered in the list: outlined in the graphics area, not tinted (live asm/feel-1117).
        if let Some(top) = self.lit_instance() {
            h.hover_tops.push(top);
        }
        h.hover_occurrences = self.bom_hovered_occurrences();
        h.selected_occurrences = self.bom_selected_occurrences();
        h.selected_tops.extend(match &self.ui.menu_row {
            Some(MenuRow::ExplodeStep(_, _, ids)) if !self.ui.menu_row_dark => ids.clone(),
            Some(_) => Vec::new(),
            None => self.ui.step_hover.clone(),
        });
        if let Some(m) = &self.ui.measure {
            h.selected_entities.extend(m.iter().cloned());
        }
        h.selected_entities.extend(self.mass_picked_faces());
        self.interference_highlights(&mut h);
        // The instances to analyze show selected while the dialog is open;
        // around red overlaps they are see-through and neutral (live 736).
        if let Some(d) = &self.ui.interference {
            h.selected_tops = if d.rows.is_empty() { d.instances.clone() } else { Vec::new() };
        }
        // Group dialog: its instances are shown selected.
        if let Some((_, ids)) = &self.ui.group {
            h.selected_tops = ids.clone();
            // Its patterns' copies too (live 1681: the copy drawn selected).
            if let Some(a) = self.assembly(cx) {
                h.selected_tops.extend(a.patterns.iter().filter(|p| self.ui.group_patterns.contains(&p.id)).flat_map(|p| p.generated.iter().map(|g| g.instance)));
            }
        }
        // Show mates mode (live 1667): hovering an instance shows only its
        // mates' indicators (below) besides the usual outline, no tint; a
        // selected instance's mates also draw their connector triads (b3).
        if self.show_mates_mode
            && let (Some(top), Some(asm)) = (self.selected.first().copied(), self.assembly(cx))
        {
            for m in asm.mates.iter().filter(|m| m.uses_instance(top)) {
                if let Some(ms) = self.result.mates.iter().find(|x| x.id == m.id) {
                    mate_glyph(&mut h, ms, true, 0.9);
                }
            }
        }
        if self.show_connectors {
            let mut seen = HashSet::new();
            for o in &self.result.occurrences {
                if o.hidden || !seen.insert(o.path.clone()) {
                    continue;
                }
                let t = noshape_model::assembly::eval::matrix_frame(&o.transform);
                for c in &o.context.connectors {
                    let f = t.mul(&Frame::from_axes(c.origin, c.z, c.x));
                    h.triads.push(Triad { frame: f, size: size * 0.7, strong: false });
                }
            }
            // The mates' connectors too, implicit ones included (live
            // assembly/ks-k-1: both ends of each mate; ASM-K-IMPLICIT-MCS).
            for m in self.result.mates.iter().filter(|m| !m.inactive) {
                for f in [m.frame_a, m.frame_b].into_iter().flatten() {
                    h.triads.push(Triad { frame: f, size: size * 0.7, strong: false });
                }
            }
        }
        let picking = self.pick_mode(cx).is_some();
        let hovered_overlay = self.hover_overlay;
        // Assembly origin and assembly mate connectors (pickable).
        // Hovered in a mate dialog's field it stays as it is (live asm-rehover-pick-1129: nothing preselected).
        h.origin = (!self.ui.origin_hidden || picking).then_some((size * 0.8, self.ui.ps_in_context.is_some() && hovered_overlay == Some(OverlayPick::Origin)));
        h.origin_triad = self.origin_as_triad(cx);
        // (Hovered in the view outside a pick: live asm-hover-matrix-1128 s6a, a 14 px disc #efbf85.)
        let viewport_hover = !picking && self.ui.ps_in_context.is_none() && hovered_overlay == Some(OverlayPick::Origin);
        // Picked in a mate dialog or selected: its own disc, hovered or not (s6f, s6c / s6d).
        let origin_picked = self.mate.as_ref().is_some_and(|s| s.dialog.read(cx).connectors().iter().any(|c| c.is_origin()));
        h.origin_disc = if origin_picked {
            Some((14.0, OriginLook::Picked))
        } else if self.ui.origin_selected {
            Some((14.0, OriginLook::Selected))
        } else if self.origin_lit() {
            Some((18.0, OriginLook::Hovered))
        } else {
            viewport_hover.then_some((14.0, OriginLook::Hovered))
        };
        let mut overlay_connectors = Vec::new();
        if let Some(asm) = self.assembly(cx) {
            let editing_mc = self.mc.as_ref().map(|m| m.id);
            for c in &self.result.connectors {
                let hidden = asm.connector(c.id).is_some_and(|x| x.hidden) && editing_mc != Some(c.id) && self.selected_mate != Some(c.id);
                if let Some(f) = c.frame
                    && !hidden
                {
                    let i = overlay_connectors.len();
                    let hl = hovered_overlay == Some(OverlayPick::Connector(i)) || editing_mc == Some(c.id) || self.selected_mate == Some(c.id);
                    h.connectors.push((f, size * 0.9, if hl { ConnectorLook::Hovered } else { ConnectorLook::Rest }, 1.0));
                    overlay_connectors.push(OverlayConnector::Assembly(c.id));
                }
            }
        }
        // A part's own Part Studio mate connectors, on the part that owns them (live hover-matrix-1121 as2, qa
        // FEEL-ASM-PS-MC-MISSING): hovered or selected, the part outlined in tan; clicked, selected as its entity.
        let mut seen = HashSet::new();
        // A selected one hovered: the triad on it lights its centre ring (live as2-mc-selhover: blue).
        let mut mc_selected_hovered = false;
        for o in &self.result.occurrences {
            if o.hidden || !seen.insert(o.path.clone()) {
                continue;
            }
            let t = noshape_model::assembly::eval::matrix_frame(&o.transform);
            for c in o.context.connectors.iter().filter(|c| o.context.connector_owners.iter().any(|(r, b)| *r == c.reference && *b == o.body)) {
                let i = overlay_connectors.len();
                let key = (o.path.clone(), c.reference.clone());
                let hl = hovered_overlay == Some(OverlayPick::Connector(i));
                let look = if self.ui.entity_sel.contains(&key) { ConnectorLook::Selected } else if hl { ConnectorLook::Hovered } else { ConnectorLook::Rest };
                mc_selected_hovered |= hl && look == ConnectorLook::Selected;
                if look != ConnectorLook::Rest {
                    h.mc_owner = Some(o.path.clone());
                }
                h.connectors.push((t.mul(&Frame::from_axes(c.origin, c.z, c.x)), size * 0.9, look, 1.0));
                overlay_connectors.push(OverlayConnector::Part(key));
            }
        }
        self.overlay_connectors = overlay_connectors;
        // Mate indicators (pickable): displayed mates, plus the hovered /
        // selected one; while a mate's fields take picks only the displayed ones (live hm0101-asm-hideothers2), under the
        // pointer as if not there.
        let mut overlay_mates = Vec::new();
        let mut lit_glyphs = Vec::new();
        // A full mate dialog still takes picks (its last field keeps the
        // focus, live R5) but shows its mate's indicator (live 2220).
        let mate_full = self.mate.as_ref().is_some_and(|s| s.dialog.read(cx).connectors_complete());
        if (!picking || self.mate.is_some()) && let Some(asm) = self.assembly(cx) {
            let shown_mode: Vec<MateId> = match (self.show_mates_mode, self.hover.as_ref().map(|t| t.path[0]).or_else(|| self.selected.first().copied())) {
                (true, Some(top)) => asm.mates.iter().filter(|m| m.uses_instance(top)).map(|m| m.id).collect(),
                _ => Vec::new(),
            };
            // Live (assembly/2220): a new mate's indicator shows at its
            // connectors while its dialog is open (it is only in the preview).
            let new_mate = self.new_mate(cx).map(|d| d.id);
            for ms in &self.result.mates {
                let pending = new_mate == Some(ms.id) && asm.mate(ms.id).is_none();
                let visible = match asm.mate(ms.id) {
                    Some(m) => (self.show_mates && !m.hidden && !ms.inactive) || (!picking && (self.selected_mate == Some(m.id) || self.lit_mate() == Some(m.id) || shown_mode.contains(&m.id))) || ((!picking || mate_full) && shown_mate == Some(m.id)),
                    None if pending => true,
                    None => continue,
                };
                let suppressed = asm.mate(ms.id).is_some_and(|m| m.suppressed);
                let Some(f) = ms.frame_b.or(ms.frame_a) else { continue };
                if visible {
                    let i = overlay_mates.len();
                    let under_pick = picking && self.ui.mate_picked_through == Some(ms.id);
                    let hl = match (hovered_overlay == Some(OverlayPick::Mate(i)) || under_pick, shown_mate == Some(ms.id)) {
                        (false, false) => assembly_scene::MateGlyphLit::No,
                        (true, false) => assembly_scene::MateGlyphLit::Hovered,
                        (false, true) => assembly_scene::MateGlyphLit::Selected,
                        (true, true) => assembly_scene::MateGlyphLit::SelectedHovered,
                    };
                    let st = if ms.inactive || suppressed {
                        assembly_scene::MateGlyphState::Inactive
                    } else if !ms.ok {
                        assembly_scene::MateGlyphState::Error
                    } else {
                        assembly_scene::MateGlyphState::Ok
                    };
                    let ty = asm.mate(ms.id).map(|m| m.mate_type).or_else(|| self.mate.as_ref().map(|s| s.dialog.read(cx).mate_type())).unwrap_or(MateType::Fastened);
                    if matches!(hl, assembly_scene::MateGlyphLit::Hovered | assembly_scene::MateGlyphLit::SelectedHovered) {
                        lit_glyphs.push(ms.id);
                    }
                    h.mate_glyphs.push((f, hl, st, ty));
                    // A hovered glyph outlines the face it sits on (live2 mate-glyphs: the face outline light orange).
                    if hovered_overlay == Some(OverlayPick::Mate(i))
                        && let Some(m) = asm.mate(ms.id)
                    {
                        let c = if ms.frame_b.is_some() { &m.b } else { &m.a };
                        let face = match &c.reference {
                            Reference::Implicit { on, .. } if matches!(**on, Reference::Face(_)) => Some((**on).clone()),
                            r @ Reference::Face(_) => Some(r.clone()),
                            _ => None,
                        };
                        if let Some(face) = face {
                            let mut path = vec![c.instance];
                            path.extend(c.path.iter().copied());
                            h.hover_outline = Some((path, face));
                        }
                    }
                    overlay_mates.push(ms.id);
                }
            }
            // A new mate that is shown has its glyph, in error, at its first pick already (live hm0101-asm-matesmenu).
            let lone = self.new_mate(cx).filter(|d| self.show_mates && !d.hidden && !overlay_mates.contains(&d.id));
            if let Some(d) = lone
                && let Some(f) = d.slots().iter().flatten().next().and_then(|c| self.result.connector_world(c, &self.units(cx)))
            {
                h.mate_glyphs.push((f, assembly_scene::MateGlyphLit::No, assembly_scene::MateGlyphState::Error, d.mate_type));
                overlay_mates.push(d.id);
            }
        }
        self.ui.overlay_mates = overlay_mates;
        self.ui.lit_glyphs = lit_glyphs;
        // Dialog connectors + inference preview.
        let mut chosen: Vec<MateConnectorRef> = Vec::new();
        // A mate dialog's first pick alone: its connector at 20 % (disc and axes), its entity selected yellow and its part
        // outlined (live2 asm-dialogs-1119 hz row 2, recheck-1119 asm2 (2); the band's colour live workflows-1122 08 s06).
        let mut first_pick: Vec<Frame> = Vec::new();
        if let Some(s) = &self.mate {
            let d = s.dialog.read(cx);
            // The entity a connector sits on, with its instance path.
            let entity_of = |c: &MateConnectorRef| {
                let shown = self.ui.pick_on.iter().find(|(k, _)| k == c).map(|(_, e)| e.clone());
                let e = match (&c.reference, shown) {
                    (_, Some(e)) => e,
                    (Reference::Implicit { on, .. }, None) if matches!(**on, Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_)) => (**on).clone(),
                    (r @ (Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_)), None) => r.clone(),
                    _ => return None,
                };
                let mut path = vec![c.instance];
                path.extend(c.path.iter().copied());
                Some((path, e))
            };
            // A hovered chip's entity, yellow-green (live2 asm-dialogs-1119 chip).
            if let Some(e) = d.hovered_field.and_then(|f| d.slots().get(f).cloned().flatten()).and_then(|c| entity_of(&c)) {
                h.query_entities.push(e);
            }
            match d.connectors().as_slice() {
                [c] if !d.connectors_complete() => {
                    first_pick.extend(self.result.connector_world(c, &units));
                    if !c.is_origin() {
                        h.picked_parts.push(std::iter::once(c.instance).chain(c.path.iter().copied()).collect());
                    }
                    h.picked_entities.extend(entity_of(c));
                }
                // An existing mate edited (live asm/mate-edit-look-1122 a4): the moving part amber (the selected look,
                // its outline through the other), the other part's silhouette banded, one triad at the mate's origin.
                cs if s.editing.is_some() && cs.len() >= 2 => {
                    h.triads.extend(self.result.connector_world(cs[0], &units).map(|frame| Triad { frame, size, strong: false }));
                    let moving = self.mate_preview_top(cx);
                    for c in cs.iter().filter(|c| !c.is_origin()) {
                        if moving == Some(c.instance) {
                            h.selected_tops.push(c.instance);
                        } else {
                            h.picked_parts.push(std::iter::once(c.instance).chain(c.path.iter().copied()).collect());
                        }
                    }
                }
                cs => chosen.extend(cs.iter().map(|c| (*c).clone())),
            }
        }
        if let Some(Some(src)) = &self.snap {
            chosen.push(src.clone());
        }
        if let Some(s) = &self.snap_drag
            && s.started
        {
            chosen.extend(s.sources.get(s.source_ix).cloned());
            chosen.extend(s.target.clone());
        }
        if self.explode.is_some() {
            h.trails = self.result.explode_trails.clone();
        }
        for c in &chosen {
            if let Some(f) = self.result.connector_world(c, &units) {
                h.triads.push(Triad { frame: f, size, strong: false });
            }
        }
        // Inference points to draw (origin, X, Z) and the one under the pointer.
        let mut marks: Vec<crate::scene_builder::InferenceMark> = Vec::new();
        let mut chosen = None;
        if picking
            && self.pick_mode(cx) == Some(PickMode::Inference)
            && let Some(((_, entity), occ, cands)) = &self.infer
            && let Some(o) = self.result.occurrences.get(*occ)
            && (self.infer_locked || self.hover.as_ref().is_some_and(|h| h.occ == *occ))
            && (still || moving != Some(o.top()))
        {
            // A pick re-hovered later: its yellow under the glyph, no outline or other points (live mc-infer-1122
            // 2-hover-fc, picked-asm: qa FEEL-MC-ASM-PICKED-REHOVER).
            let repicked = self.manip_click.is_none() && h.picked_entities.iter().any(|(p, r)| *p == o.path && r == entity);
            // Live (qa5/asm-041, assembly/31-*): a hovered face is outlined
            // (no fill), an edge or vertex highlighted; its inference points
            // are small white dots, the one under the pointer the mate
            // connector glyph. Shift keeps the entity locked.
            match entity {
                _ if repicked => {}
                Reference::Face(_) => {
                    h.hover_outline = Some((o.path.clone(), entity.clone()));
                    h.hover_outline_image = self.infer_curved;
                }
                _ => h.hover_entity = Some((o.path.clone(), entity.clone())),
            }
            let t = noshape_model::assembly::eval::matrix_frame(&o.transform);
            // Live (3d.json): a vertex's dot larger than an edge midpoint's.
            marks = cands
                .iter()
                .map(|p| {
                    let w = t.mul(&p.frame);
                    crate::scene_builder::InferenceMark::new(w.origin, w.x(), w.z(), &p.reference).doubled(p.rim_centre_too)
                })
                .collect();
            // A vertex's own point: its white corner mark over the vertex's hover disc, no connector glyph (live
            // hover-matrix-1121 b5-fastened-vertex, qa FEEL-ASM-MATE-VERTEX); reached from its face or edge, the
            // glyph stays (mc-infer-1122 reach-asm-corner, qa FEEL-MC-VERTEX-FROM-FACE-ASM).
            chosen = self.infer_choice.filter(|_| !matches!(entity, Reference::Vertex(_)) || self.infer_vertex_glyph);
            h.hover_vertex_open = matches!(entity, Reference::Vertex(_)) && chosen.is_none() && !repicked;
            if repicked {
                marks = chosen.and_then(|c| marks.get(c).copied()).into_iter().collect();
                chosen = (!marks.is_empty()).then_some(0);
            }
        }
        // A mate dialog's picked face under the pointer keeps the hover look after its click, and once both picks are in
        // (live workflows-1122 08 s06 / s07: plain, not filled, its boundary and its part's outline lit; yellow once the
        // pointer leaves, and yellow under a re-hover: mc-infer-1122 picked-asm, qa FEEL-MC-ASM-PICKED-REHOVER).
        // The pointer still where the second pick's click was, with the moved part now under it (wf08 s07: Part 2 brought onto
        // Part 1's top): Part 1's top as hovered all the same, the moved part's face under the pointer lit as hovered.
        let hovered = self.hover.as_ref().filter(|t| matches!(t.reference, Reference::Face(_))).map(|t| (t.path.clone(), t.reference.clone()));
        // Once both picks are in, a re-hovered pick drops its yellow too (live asm-hover-combined-1126 (2): plain, its
        // edges #f0d090).
        let under = hovered.filter(|k| (self.manip_click.is_some() || moving.is_some()) && h.hover_outline.as_ref().is_none_or(|o| o == k) && h.picked_entities.contains(k)).or_else(|| still.then(|| h.picked_entities.iter().find(|(_, r)| matches!(r, Reference::Face(_))).cloned()).flatten());
        if self.mate.is_some()
            && let Some((path, face)) = under
        {
            h.picked_entities.retain(|(p, r)| *p != path || *r != face);
            if h.hover_outline.is_none() {
                h.hover_outline = Some((path.clone(), face));
            }
            h.hover_part = Some(path);
        }
        // A dragged section base on geometry: the snapped entity in orange
        // and the mate-connector glyph at the point (live: unsnapped, the
        // plain blue ring).
        if let Some(d) = &self.ui.section_drag
            && let Some(s) = &d.snap
        {
            match s.entity {
                Reference::Face(_) => h.hover_outline = Some((s.path.clone(), s.entity.clone())),
                _ => h.hover_entity = Some((s.path.clone(), s.entity.clone())),
            }
            let (z, x) = (d.plane0.dir(), d.plane0.x);
            marks = s.dots.iter().map(|p| (*p, x, z)).chain([(s.point, x, z)]).map(Into::into).collect();
            chosen = Some(s.dots.len());
        }
        // The triad's ball snapped: the face's inference look and the connector glyph where the ball sits.
        if let Some(s) = self.drag.as_ref().and_then(|d| d.ball_snap.as_ref()) {
            h.hover_outline = Some((s.path.clone(), s.entity.clone()));
            marks = s.marks.clone();
            chosen = Some(s.chosen);
        }
        // Live 1851 / qa5 asm-041: white dots and the hovered connector's
        // glyph at screen size, as the Part Studio's (scene InferenceMarks).
        let marks: Vec<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>> = if marks.is_empty() {
            self.ui.inference_marks = None;
            Vec::new()
        } else {
            let key: Vec<u64> = marks.iter().flat_map(|m| [m.origin.x, m.origin.y, m.origin.z, m.x.x, m.x.y, m.x.z, m.z.x, m.z.y, m.z.z, f64::from(m.shape as u8)]).map(f64::to_bits).chain([chosen.map_or(u64::MAX, |c| c as u64)]).collect();
            let fresh = self.ui.inference_marks.as_ref().filter(|(k, _)| *k == key).map(|(_, m)| m.clone());
            let m = fresh.unwrap_or_else(|| {
                let m = crate::scene_builder::InferenceMarks::new(marks.iter().copied(), chosen);
                self.ui.inference_marks = Some((key, m.clone()));
                m
            });
            vec![m]
        };
        // (Nothing is drawn at the pointer while placing: live2 asm-dialogs-1119 insz.)
        let frame = self.manipulator(cx);
        // (Windows CI: a loaded runner's move onto a click's new triad read the face from the pick before it.)
        let manip_redrawn = std::mem::replace(&mut self.ui.manip_drawn, frame) != frame;
        let unlit = self.manip_click.is_some_and(|(_, f)| f != frame);
        let lit = self.manip_hover.filter(|_| !unlit).or(mc_selected_hovered.then_some(ManipHandle::Center));
        h.manipulator = frame.map(|f| (f, self.manip_size(cx), lit.or(self.ui.manip_selected)));
        self.triad_drag_marks(&mut h, cx);
        h.section = self.section_glyph(cx);
        h.explode_triad = self.explode_edit;
        // An explode step being made / edited: one arrow along the move
        // instead of the triad (live 805, 810).
        if self.explode_edit {
            let arrow = match (&self.drag, &self.step_edit) {
                (Some(d), _) if self.explode_preview.is_some() => match d.handle {
                    Some(ManipHandle::Axis(_)) => Some((d.plane_normal * if d.value < 0.0 { -1.0 } else { 1.0 }, false)),
                    Some(ManipHandle::Ring(_)) => Some((d.plane_normal, true)),
                    _ => None,
                },
                (_, Some(se)) => Some((self.step_arrow_dir(cx).unwrap_or(se.base_dir), se.rotation)),
                _ => None,
            };
            if let Some((dir, rotation)) = arrow
                && let Some((f, s, _)) = h.manipulator.take()
            {
                h.step_arrow = Some((f.origin, dir, s, rotation));
            }
        }
        // Pickable overlays changed: the pick buffer must be redrawn too.
        let mut sig: Vec<f64> = Vec::new();
        if let Some((f, s, _)) = &h.manipulator {
            sig.extend([f.origin.x, f.origin.y, f.origin.z, *s]);
        }
        if let Some(g) = &h.section {
            sig.extend([g.base.x, g.base.y, g.base.z, g.dir.x, g.dir.y, g.dir.z, g.x.x, g.x.y, g.x.z, g.wpp]);
        }
        if let Some((s, _)) = h.origin {
            sig.push(s);
        }
        for (f, s, _, o) in &h.connectors {
            sig.extend([f.origin.x, f.origin.y, f.origin.z, f.rotation.x, f.rotation.y, f.rotation.z, *s, f64::from(*o)]);
        }
        for f in &first_pick {
            sig.extend([f.origin.x, f.origin.y, f.origin.z, f.rotation.x, f.rotation.y, f.rotation.z]);
        }
        for (f, _, _, _) in &h.mate_glyphs {
            sig.extend([f.origin.x, f.origin.y, f.origin.z, f.rotation.x, f.rotation.y, f.rotation.z]);
        }
        let geometry_changed = geometry_changed || sig != self.overlay_sig;
        self.overlay_sig = sig;
        // Live 3d.json explicit_mate_connector: the 36 px disc of the Part Studio's connectors, its pick the disc.
        let first_pick: Option<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>> = (!first_pick.is_empty()).then(|| {
            crate::scene_builder::ConnectorGlyphs::faded(first_pick.iter().map(|f| (f.origin, f.x(), f.z(), crate::scene_builder::ConnectorLook::Rest, 0)), FIRST_PICK_OPACITY) as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>
        });
        let connector_glyphs: Option<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>> = (!h.connectors.is_empty()).then(|| {
            let items = h.connectors.iter().enumerate().map(|(i, (f, _, look, _))| {
                (f.origin, f.x(), f.z(), *look, assembly_scene::overlay_id(built, OverlayPick::Connector(i)))
            });
            crate::scene_builder::ConnectorGlyphs::picked(items) as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>
        });
        let mate_glyphs: Option<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>> = (!h.mate_glyphs.is_empty()).then(|| {
            let takes_pointer = |i: usize| !picking || self.mate.as_ref().is_some_and(|s| (s.dialog.read(cx).id == self.ui.overlay_mates[i]) == mate_full);
            let glyph_pick = |i| if takes_pointer(i) { assembly_scene::overlay_id(built, OverlayPick::Mate(i)) } else { assembly_scene::NOT_PICKED };
            let items = h.mate_glyphs.iter().enumerate().map(|(i, (f, hl, st, ty))| (*f, glyph_pick(i), *hl, *st, *ty)).collect();
            std::sync::Arc::new(assembly_scene::MateGlyphs { items }) as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>
        });
        // Live (mates.json after_second_pick): a mate's axes 50 px long at any zoom; the triads' relative sizes kept.
        let base = self.triad_size();
        let ground = self.ui.ground.map(|frame| std::sync::Arc::new(assembly_scene::GroundGlyph { frame }) as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>);
        let screen_triads: Option<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>> = (!h.triads.is_empty()).then(|| {
            let items = std::mem::take(&mut h.triads).into_iter().map(|t| (t.frame, assembly_scene::MATE_AXIS_PX * t.size / base, t.strong)).collect();
            std::sync::Arc::new(assembly_scene::ScreenTriads { items }) as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>
        });
        let mut scene = assembly_scene::with_highlights(built, &self.result, &h, self.gpu.uploader());
        if let Some(top) = self.lit_instance() {
            assembly_scene::outline_hidden(&mut scene, built, &self.result, top, &mut self.outline_meshes, self.gpu.uploader());
        }
        for &top in &self.selected {
            assembly_scene::ghost_hidden(&mut scene, &self.result, top, &mut self.outline_meshes, self.gpu.uploader());
        }
        if let Some(slot) = self.ui.cap_hover.filter(|_| self.ui.section.is_some()).and_then(|k| scene.clip_hovered.get_mut(k)) {
            *slot = true;
        }
        // Live asm-views2-1118: while the section's handle is dragged its caps are the tan hatched preview on every instance.
        let dragged = self.ui.section.as_ref().filter(|_| self.ui.section_drag.as_ref().is_some_and(|d| d.moved)).and_then(|s| s.dialog.as_ref()).map(|d| d.active);
        if let Some(slot) = dragged.and_then(|k| scene.clip_selected.get_mut(k)) {
            *slot = true;
        }
        // Onshape's cursors (docs/parity/cursors.md): the selection count,
        // and the snap-mate cursor while a drag is snapped to a target
        // connector (Onshape: alignSnapData with target data shows it,
        // clearTargetSnapData removes it).
        let (count, snapping, fixed_drag) = (self.selected.len(), self.snap_drag.as_ref().is_some_and(|s| s.target.is_some()), self.ui.fixed_drag.is_some());
        // Zoom to fit: the instances' own bounds (the scene's lag a new
        // insert: qa5 A1 cropped the first part), clear of the dialog.
        let (fit_bounds, fit_inset) = (self.fit_bounds(), self.fit_inset());
        let camera_geometry: Vec<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>> = marks.into_iter().chain(connector_glyphs).chain(first_pick).chain(mate_glyphs).chain(screen_triads).chain(ground).collect();
        #[cfg(test)]
        {
            self.ui.camera_geometry = camera_geometry.clone();
        }
        self.viewport.update(cx, |vp, cx| {
            (vp.fit_bounds, vp.fit_inset_left) = (fit_bounds, fit_inset);
            vp.selection_count = count;
            vp.tool_cursor = if fixed_drag {
                Some(crate::cursor::AppCursor::NoDrop)
            } else {
                snapping.then_some(crate::cursor::AppCursor::SnapMate)
            };
            vp.set_camera_geometry(camera_geometry, cx);
            if manip_redrawn {
                vp.redraw_pick();
            }
            vp.set_scene(Arc::new(scene), geometry_changed, cx)
        });
    }

    /// Instances the manipulator moves.
    fn manip_targets(&self, cx: &App) -> Vec<InstanceId> {
        if self.mate.is_some() || self.pattern.is_some() || self.anim.is_some() || self.placing.is_some() || self.snap.is_some() || self.snap_drag.is_some() || self.pick_mode(cx).is_some() || self.selected.is_empty() || self.ui.group.is_some() || self.replace_panel.is_some() || self.ui.interference.is_some() {
            return vec![];
        }
        let Some(asm) = self.assembly(cx) else { return vec![] };
        if self.explode_edit {
            // Explode steps move any visible instances (fixed ones too).
            return self.selected.iter().copied().filter(|id| asm.instance(*id).is_some_and(|i| !i.suppressed && !i.hidden)).collect();
        }
        if self.selected.len() != 1 {
            return vec![];
        }
        let id = self.selected[0];
        match asm.instance(id) {
            Some(i) if !i.fixed && !i.suppressed && !i.hidden => vec![id],
            _ => vec![],
        }
    }

    /// Move manipulator frame: at the bounds center of the instances it moves, world-aligned.
    /// A triad drag (live manip-feel-1118 m9): the other handles faded, and from a tick at where the dragged handle
    /// started a line (arrow) or an arc (ring) to where it is.
    fn triad_drag_marks(&self, h: &mut Highlights, cx: &App) {
        if let Some(d) = self.drag.as_ref().filter(|d| d.started && !d.explode && d.handle.is_some_and(|h| h != ManipHandle::Center))
            && let Some((f, size, _)) = h.manipulator
        {
            h.manip_dragging = true;
            let tick = size * 0.12;
            h.drag_dim = match d.handle {
                Some(ManipHandle::Axis(_)) => {
                    let across = d.plane_normal.any_orthonormal_vector();
                    let vp = self.viewport.read(cx);
                    let view = vp.project(d.plane_point).map_or(DVec3::Z, |p| vp.ray(p).1);
                    let across = d.plane_normal.cross(view).try_normalize().unwrap_or(across);
                    Some(assembly_scene::DragDim::Line { start: d.plane_point - d.plane_normal * d.base, end: d.plane_point + d.plane_normal * (d.value - d.base), tick: across * tick })
                }
                Some(ManipHandle::Ring(k)) => {
                    let axes = [f.x(), f.y(), f.z()];
                    let now = f.origin + axes[k] * (size * 0.94);
                    let from = d.plane_point + glam::DQuat::from_axis_angle(d.plane_normal, -d.value) * (now - d.plane_point);
                    let radial = (from - d.plane_point).normalize_or_zero();
                    Some(assembly_scene::DragDim::Arc { center: d.plane_point, from, axis: d.plane_normal, sweep: d.value, tick: radial * tick })
                }
                _ => None,
            };
        }
    }

    fn manipulator(&self, cx: &App) -> Option<Frame> {
        let ids = self.manip_targets(cx);
        if ids.is_empty() || (!self.ui.inserted_selection.is_empty() && self.selected == self.ui.inserted_selection) {
            return None;
        }
        let mut bb: Option<(DVec3, DVec3)> = None;
        for id in &ids {
            if let Some((a, b)) = self.result.instance_bounds(*id) {
                bb = Some(bb.map(|(x, y)| (x.min(a), y.max(b))).unwrap_or((a, b)));
            }
        }
        if let Some(f) = self.drag.as_ref().and_then(|d| d.triad_preview) {
            return Some(f);
        }
        if let Some((tids, local)) = &self.triad
            && *tids == ids
            && let Some(p) = self.result.solved.placement(ids[0])
        {
            // (On the part where an exploded view shows it: live workflow 24 s05-s09.)
            let moved = self.exploded_move(ids[0]).unwrap_or_default();
            return Some(moved.mul(&placement_to_frame(&p).mul(local)));
        }
        let center = bb.map(|(a, b)| (a + b) * 0.5).or_else(|| self.result.solved.placement(ids[0]).map(|p| DVec3::from(p.translation)))?;
        Some(Frame::new(center, glam::DQuat::IDENTITY))
    }

    /// The move an exploded view shows an instance with: its displayed frame over its mated one.
    pub(crate) fn exploded_move(&self, id: InstanceId) -> Option<Frame> {
        self.explode?;
        let o = self.result.occurrences.iter().find(|o| o.top() == id && o.flex.is_none())?;
        let p = self.result.solved.placement(id)?;
        let mated = noshape_model::assembly::eval::frame_matrix(&placement_to_frame(&p)) * o.inner;
        Some(noshape_model::assembly::eval::matrix_frame(&(o.transform * mated.inverse())))
    }

    // ------------------------------------------------------------ editing

    /// Commit a change to the assembly, folding in the latest solved placements.
    /// An edit that changes the order of the exploded views or named positions: one undo step that also keeps the
    /// document's drawing views of this assembly on the same one (they refer to them by position).
    fn edit_view_list(&mut self, desc: &str, list: noshape_model::drawing::AssemblyViewList, change: noshape_model::drawing::ListChange, cx: &mut Context<Self>, f: impl FnOnce(&mut Assembly)) {
        // Labelled as the tab's own edits ("Assembly 1 :: Move down").
        let label = format!("{} :: {desc}", self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.as_str()).unwrap_or_default());
        self.edit_doc(&label, cx, |doc, tab| {
            if let Some(TabContent::Assembly(a)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                f(a);
            }
            doc.remap_assembly_views(tab, list, change);
        });
    }

    fn edit<R>(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Assembly) -> R) -> Option<R> {
        self.edit_as(desc, false, cx, f)
    }

    /// [`Self::edit`] that is no undo step (live: saving or deleting a named view leaves Undo as it was).
    pub(super) fn edit_not_undoable(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Assembly)) {
        let tab = self.tab;
        self.doc.update(cx, |doc, cx| {
            doc.edit_tab_not_undoable(tab, desc, cx, |c| {
                if let TabContent::Assembly(a) = c {
                    f(a);
                }
            });
        });
    }

    /// [`Self::edit`] as an undo step even when it changes nothing (live: Hide mates on hidden mates).
    pub(super) fn edit_step<R>(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Assembly) -> R) -> Option<R> {
        self.edit_as(desc, true, cx, f)
    }

    fn edit_as<R>(&mut self, desc: &str, step: bool, cx: &mut Context<Self>, f: impl FnOnce(&mut Assembly) -> R) -> Option<R> {
        let result = &self.result;
        let tab = self.tab;
        self.doc.update(cx, |doc, cx| {
            let edit = |c: &mut TabContent| {
                if let TabContent::Assembly(a) = c {
                    noshape_ops::assembly::fold_solved(a, result);
                    Some(f(a))
                } else {
                    None
                }
            };
            if step { doc.edit_tab_step(tab, desc, cx, edit) } else { doc.edit_tab(tab, desc, cx, edit) }.flatten()
        })
    }

    /// [`Self::edit`] of what is hidden. Beside an open mate, relation, Group, pattern or Mate connector dialog it is a step
    /// of the dialog, stored only with its ✓ (live hm0101-asm-hideothers, -hidebeside, -hidebeside2); beside Insert it belongs to that session's step.
    pub(super) fn change_visibility(&mut self, desc: &str, step: bool, cx: &mut Context<Self>, f: impl FnOnce(&mut Assembly)) {
        if self.doc.read(cx).session.read_only() {
            self.edit_as(desc, step, cx, f);
            return;
        }
        if self.mate.is_none() && self.ui.group.is_none() && self.relation.is_none() && self.mc.is_none() && self.pattern.is_none() {
            if self.insert_open && self.ui.std.editing.is_none() {
                let mut hides = std::mem::take(&mut self.ui.insert_hides);
                if let Some(Some(change)) = self.edit_insert(desc, cx, |a| Visibility::change(a, f)) {
                    hides.0.push(change);
                    hides.1.clear();
                }
                self.ui.insert_hides = hides;
                self.ui.hid_beside_insert = true;
            } else {
                self.edit_as(desc, step, cx, f);
            }
            return;
        }
        let tab = self.tab;
        let change = self.doc.update(cx, |doc, cx| {
            let change = doc.session.draft_assembly_visibility(tab, f)?;
            cx.emit(DocEvent::TabChanged(tab));
            Some(change)
        });
        let Some((before, after)) = change else {
            // Show mates and Hide mates are a step also when nothing changes (live hm0101-asm-matesmenu).
            if let Some(s) = self.mate.as_ref().filter(|_| step) {
                s.dialog.update(cx, |d, cx| {
                    d.note_change();
                    cx.notify();
                });
            }
            return;
        };
        if let Some(dialog) = self.mate.as_ref().map(|m| m.dialog.clone()) {
            dialog.update(cx, |d, cx| {
                d.note_visibility(before, after);
                cx.notify();
            });
        } else if let Some(m) = &mut self.mc {
            m.note_visibility(before, after);
        } else if self.ui.group.is_some() {
            self.note_group_visibility(before, after);
        } else if let Some(p) = &mut self.pattern {
            p.note_visibility(before, after);
        } else if let Some(r) = &mut self.relation {
            let step = RelationSnap { shown: Some((before, after)), ..r.snap() };
            r.note_step(step);
        }
        cx.notify();
    }

    /// Undo or Redo of a dialog's step that hid or showed something.
    pub(super) fn put_visibility(&mut self, v: &Visibility, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| {
            doc.session.put_drafted_assembly_visibility(self.tab, v);
            cx.emit(DocEvent::TabChanged(self.tab));
        });
    }

    /// ✓: what was hidden beside the dialog is stored with its edit.
    pub(super) fn keep_visibility(&mut self, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, _| doc.session.keep_drafted_visibility(self.tab));
    }

    /// ✗: it is as before the dialog.
    pub(super) fn drop_visibility(&mut self, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| {
            if doc.session.drop_drafted_visibility(self.tab) {
                cx.emit(DocEvent::TabChanged(self.tab));
            }
        });
    }

    /// [`Self::edit`] for an Insert session (and a paste): its instances and
    /// their placing are one undo step (live undoes a whole Insert session
    /// at once), committed by [`Self::end_insert_step`] or the next edit.
    pub(super) fn edit_insert<R>(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Assembly) -> R) -> Option<R> {
        self.ui.insert_dropped = None;
        self.ui.insert_hides = Default::default();
        self.ui.hid_beside_insert &= self.doc.read(cx).has_pending();
        let result = &self.result;
        let tab = self.tab;
        self.doc.update(cx, |doc, cx| {
            doc.edit_tab_deferred(tab, desc, cx, |c| {
                if let TabContent::Assembly(a) = c {
                    noshape_ops::assembly::fold_solved(a, result);
                    Some(f(a))
                } else {
                    None
                }
            })
            .flatten()
        })
    }

    /// Commit the Insert session's step (see [`Self::edit_insert`]).
    pub(super) fn end_insert_step(&mut self, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| doc.flush_pending(cx));
    }

    fn insert_part(&mut self, studio: TabId, body: Option<CatalogPart>, cx: &mut Context<Self>) -> Option<InstanceId> {
        let studio_name = self.doc.read(cx).session.doc.tab(studio).map(|t| t.name.clone()).unwrap_or_default();
        let part = body.map(|(b, n, bb, _)| (b, n, bb));
        let desc = noshape_ops::assembly::insert_description(&studio_name, part.as_ref());
        // Configuration chosen in the Insert dialog (Onshape: set it before clicking the item).
        let config = self.ui.insert_config.get(&studio).cloned().unwrap_or_default();
        // Live (hm1227-asm-insert-rows-again3 and -again4): further copies stand off from this dialog's earlier ones, once
        // a click in the view has placed something only the dialog's first part's.
        let (earlier, clicked) = (self.ui.insert_inserted.clone(), self.ui.insert_clicked);
        let copies = move |source: &InstanceSource, a: &Assembly| {
            let mut mine = earlier.iter().filter_map(|id| a.instance(*id)).map(|i| &i.source);
            if clicked && mine.clone().next() != Some(source) {
                return 0;
            }
            mine.by_ref().filter(|s| *s == source).count()
        };
        self.gather_picked(cx);
        self.edit_insert(&desc, cx, |a| noshape_ops::assembly::insert_part_after(a, studio, &studio_name, part, config, copies))
    }

    /// Puts what is on the pointer back where it was inserted, before a further pick: all of it keeps its places to each
    /// other (live hm1227-asm-insert-rows-again3).
    pub(super) fn gather_picked(&mut self, cx: &mut Context<Self>) {
        if !self.insert_open || self.placing.is_none() || self.ui.insert_picked.is_empty() {
            return;
        }
        let mut solved = self.result.solved.clone();
        for (id, pl) in &mut solved.placements {
            if let Some((_, place)) = self.ui.insert_picked.iter().find(|(i, _)| i == id) {
                *pl = *place;
            }
        }
        self.apply_solved(solved, cx);
    }

    /// Start placing freshly inserted instances: they follow the cursor until a click.
    fn start_placing(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        if self.insert_open {
            self.ui.insert_inserted.extend(ids.iter().copied());
            let places: Vec<_> = self.assembly(cx).map(|a| ids.iter().filter_map(|id| a.instance(*id)).map(|i| (i.id, i.placement)).collect()).unwrap_or_default();
            self.ui.insert_picked.extend(places);
            if let Some(a) = self.assembly(cx).cloned() {
                self.ui.insert_picked.retain(|(id, _)| a.instance(*id).is_some());
            }
        }
        // The first insert into an empty assembly stays at the origin
        // (origins aligned) and doesn't follow the cursor (live, help); it
        // is selected (amber, its row too; live qa5 1.4).
        if self.assembly(cx).is_some_and(|a| noshape_ops::assembly::inserted_into_empty(a, &ids)) {
            self.leave_inserted(ids, cx);
            return;
        }
        // Everything picked since the last click follows, the last picked's box centre under the pointer.
        let all = if self.insert_open { self.ui.insert_picked.iter().map(|p| p.0).collect() } else { ids.clone() };
        self.follow_pointer(all, cx);
        self.ui.place_anchor = ids.clone();
        // Only the last picked is selected while they hang there (live hm1227-asm-insert-esc1 s7).
        self.select_only(ids);
    }

    /// Freshly inserted instances stay where they came in, selected.
    pub(super) fn leave_inserted(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        if !self.insert_open {
            self.end_insert_step(cx);
        }
        self.ui.inserted_selection = ids.clone();
        self.select_only(ids);
        self.selected_mate = None;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Instances following the cursor until a click; a paste places them under the pointer at once, into an empty
    /// assembly too (live everyday-1125: "Part 1 <1>" at the pointer's projection).
    pub(super) fn follow_pointer(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        // Live Onshape: the instance following the cursor is selected (amber),
        // and deselected once it is placed (assembly/04, 06).
        self.select_only(ids.clone());
        // (Not solved yet just after its insert: its own placement, identity for standard content, so it turns back
        // to that off a snap: live 2736's bolt.)
        let stored = |id: &InstanceId| self.assembly(cx).and_then(|a| a.instance(*id)).map(|i| i.placement);
        self.ui.place_rotations = ids.iter().filter_map(|id| self.result.solved.placement(*id).or_else(|| stored(id)).map(|p| (*id, p.rotation))).collect();
        self.ui.place_anchor = ids.clone();
        self.placing = Some(ids);
        self.placing_point = None;
        self.ui.place_moved = false;
        self.ui.place_snap = None;
        self.ui.place_src_ix = 0;
        // Live Onshape shows no hint while the instance follows the cursor.
        self.viewport.update(cx, |vp, _| vp.tool_captures_left = false);
        cx.notify();
    }

    /// Pasted instances being placed go to the pointer at once when it is over the graphics, unselected (live
    /// keys-1118: Ctrl+V with the pointer on the part).
    pub(super) fn place_at_pointer(&mut self, cx: &mut Context<Self>) {
        let Some(ids) = self.placing.clone() else { return };
        self.selected.retain(|id| !ids.contains(id));
        if self.viewport.read(cx).pointer_inside() {
            self.ui.place_moved = true;
            self.update_placing(cx);
        }
        self.rebuild_scene(true, cx);
        cx.notify();
    }

    fn insert_and_place(&mut self, studio: TabId, body: Option<CatalogPart>, cx: &mut Context<Self>) {
        // Replace instance's picker: the item becomes the replacement.
        let config = self.ui.insert_config.get(&studio).cloned().unwrap_or_default();
        let picked = match &body {
            Some((b, n, _, _)) => (InstanceSource::Part { studio, body: b.clone(), config }, n.clone()),
            None => (InstanceSource::PartStudio { studio, config }, self.doc.read(cx).session.doc.tab(studio).map(|t| t.name.clone()).unwrap_or_default()),
        };
        if self.pick_replacement(picked.0, picked.1, cx) {
            return;
        }
        if let Some(id) = self.insert_part(studio, body, cx) {
            self.start_placing(vec![id], cx);
        }
    }

    /// Insert › Sketches: a sketch of a Part Studio as an instance.
    fn insert_sketch(&mut self, studio: TabId, sketch: FeatureId, name: String, cx: &mut Context<Self>) {
        let config = self.ui.insert_config.get(&studio).cloned().unwrap_or_default();
        if self.pick_replacement(InstanceSource::Sketch { studio, sketch, config: config.clone() }, name.clone(), cx) {
            return;
        }
        self.gather_picked(cx);
        let id = self.edit_insert(&format!("Insert : {name}"), cx, |a| noshape_ops::assembly::insert_sketch(a, studio, sketch, &name, config));
        if let Some(id) = id {
            self.start_placing(vec![id], cx);
        }
    }

    fn insert_studio_parts(&mut self, s: CatalogStudio, cx: &mut Context<Self>) {
        let config = self.ui.insert_config.get(&s.tab).cloned().unwrap_or_default();
        if self.pick_replacement(InstanceSource::PartStudio { studio: s.tab, config }, s.name.clone(), cx) {
            return;
        }
        if self.insert_rigid {
            self.insert_and_place(s.tab, None, cx);
        } else {
            if s.parts.is_empty() {
                return;
            }
            let config = self.ui.insert_config.get(&s.tab).cloned().unwrap_or_default();
            let parts: Vec<_> = s.parts.into_iter().map(|(b, n, bb, _)| (b, n, bb)).collect();
            let desc = noshape_ops::assembly::insert_description(&s.name, parts.last());
            self.gather_picked(cx);
            let ids = self.edit_insert(&desc, cx, |a| noshape_ops::assembly::insert_studio_parts(a, s.tab, &s.name, parts, config));
            self.start_placing(ids.unwrap_or_default(), cx);
        }
    }

    fn insert_assembly(&mut self, tab: TabId, name: String, cx: &mut Context<Self>) {
        let config = self.ui.insert_config.get(&tab).cloned().unwrap_or_default();
        if self.pick_replacement(InstanceSource::Assembly { assembly: tab, config }, name.clone(), cx) {
            return;
        }
        let config = self.ui.insert_config.get(&tab).cloned().unwrap_or_default();
        self.gather_picked(cx);
        let id = self.edit_insert(&format!("Insert : {name}"), cx, |a| {
            let id = InstanceId(a.next_id());
            let n = a.next_instance_name(&name);
            a.instances.push(Instance { id, name: n, source: InstanceSource::Assembly { assembly: tab, config: config.clone() }, placement: Placement::default(), fixed: false, hidden: false, suppressed: false, lock: SubassemblyLock::Flexible, nested: Vec::new(), nested_deep: Vec::new(), best_tessellation: false, library_content: false, contents: Default::default(), reference_designator: None, unsuppressed_if: None });
            id
        });
        if let Some(id) = id {
            self.start_placing(vec![id], cx);
        }
    }

    /// World point under the cursor for placement: on the view ray at the assembly origin's depth (the plane through the
    /// origin across the view: live 2509), over a face too (live asm418-insert-two-parts s6, -part1-twice, -cancel-x: the
    /// pointer 16 px inside Part 2's side face).
    fn cursor_world_point(&self, cx: &App) -> Option<DVec3> {
        let vp = self.viewport.read(cx);
        let (o, d) = vp.ray(self.pointer);
        // (Not only in front of the eye: the origin can be behind a close view's eye.)
        let n = vp.camera.forward();
        let den = d.dot(n);
        (den.abs() > 1e-9).then(|| o + d * ((DVec3::ZERO - o).dot(n) / den))
    }

    /// Standard content placed on empty space goes by its own mate connector's origin (live 2906; of two, a nut's or
    /// washer's, the one whose Z is the part's +Z), an inch countersunk head by its 82 degree cone's apex from the head
    /// diameter (live's #10-24: −5.2887 mm; our table's head height draws that bolt's cone flatter). World point, for one
    /// instance being placed.
    fn std_mating_point(&self, ids: &[InstanceId], cx: &App) -> Option<DVec3> {
        let [id] = ids else { return None };
        let spec = self.assembly(cx)?.instance(*id)?.source.standard()?.clone();
        let o = self.result.occurrences.iter().find(|o| o.path == [*id])?;
        let inch = noshape_model::assembly::standard::component(&spec).is_some_and(|c| c.inch);
        let countersunk = [&spec.component, &spec.class].iter().any(|t| t.to_lowercase().contains("countersunk"));
        if inch && countersunk && let Some((lo, hi)) = o.local_bounds {
            return Some(o.transform.transform_point3(DVec3::new(0.0, 0.0, -(hi.x.max(-lo.x)) / 41f64.to_radians().tan())));
        }
        let up = o.transform.transform_vector3(DVec3::Z);
        let units = self.units(cx);
        let own = self.explicit_connectors(*id).iter().filter_map(|c| self.result.connector_world(c, &units)).max_by(|a, b| a.z().dot(up).total_cmp(&b.z().dot(up)));
        Some(own.map_or_else(|| o.transform.transform_point3(DVec3::ZERO), |f| f.origin))
    }

    /// Move the instances being placed so that their bounding box's centre is at the cursor point (live 2509).
    fn update_placing(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(ids) = self.placing.clone() else { return false };
        // Until the cursor moves over the graphics area the instance stays
        // where it was inserted (live qa5 A18: ✓ right away keeps it there).
        if !self.ui.place_moved {
            return false;
        }
        // Snap mode: an inserted instance with explicit mate connectors snaps
        // onto mate connectors of the others (Onshape "Insert and drag to snap").
        if ids.len() == 1 && (self.snap.is_some() || self.std_placing(ids[0], cx)) && self.update_insert_snap(ids[0], cx) {
            return true;
        }
        self.ui.place_snap = None;
        let Some(p) = self.cursor_world_point(cx) else { return false };
        self.placing_point = Some(p);
        let Some((lo, hi)) = self.anchor_bounds() else { return false };
        let delta = p - self.std_mating_point(&ids, cx).unwrap_or((lo + hi) * 0.5);
        let unturn = ids.iter().any(|id| self.ui.place_rotations.iter().any(|(i, r)| i == id && self.result.solved.placement(*id).is_some_and(|p| p.rotation != *r)));
        if delta.length() < 1e-12 && !unturn {
            return false;
        }
        let mut solved = self.result.solved.clone();
        for (id, pl) in &mut solved.placements {
            if !ids.contains(id) {
                continue;
            }
            pl.translation = (DVec3::from(pl.translation) + delta).into();
            // Off a snap target the instance turns back to how it was inserted (live: a free drop keeps its frame).
            if let Some((_, r)) = self.ui.place_rotations.iter().find(|(i, _)| i == id) {
                pl.rotation = *r;
            }
        }
        if unturn {
            // The bounds moved with the rotation: put their anchor back under the cursor.
            self.apply_solved(solved, cx);
            return self.update_placing_after_unturn(&ids, p, cx);
        }
        self.apply_solved(solved, cx);
        true
    }

    /// The box around the instances whose centre follows the pointer.
    fn anchor_bounds(&self) -> Option<(DVec3, DVec3)> {
        let boxes = self.ui.place_anchor.iter().filter_map(|id| self.result.instance_bounds(*id));
        boxes.reduce(|(lo, hi), (a, b)| (lo.min(a), hi.max(b)))
    }

    /// [`update_placing`](Self::update_placing) after turning the instances back: their anchor to `p`.
    fn update_placing_after_unturn(&mut self, ids: &[InstanceId], p: DVec3, cx: &mut Context<Self>) -> bool {
        let Some((lo, hi)) = self.anchor_bounds() else { return true };
        let delta = p - self.std_mating_point(ids, cx).unwrap_or((lo + hi) * 0.5);
        let mut solved = self.result.solved.clone();
        for (id, pl) in &mut solved.placements {
            if ids.contains(id) {
                pl.translation = (DVec3::from(pl.translation) + delta).into();
            }
        }
        self.apply_solved(solved, cx);
        true
    }

    /// The instances being placed stay where they are now, unselected, their drop joining their insert's undo step
    /// (a paste: live2 paste-1119).
    pub(super) fn drop_placing(&mut self, cx: &mut Context<Self>) {
        self.ui.drop_on_result = false;
        let Some(ids) = self.placing.take() else { return };
        self.placing_point = None;
        self.ui.place_snap = None;
        let name = self.assembly(cx).and_then(|a| a.instance(ids[0]).map(|i| i.name.clone())).unwrap_or_default();
        self.edit_insert(&format!("Place : {name}"), cx, |_| {});
        self.selected.retain(|s| !ids.contains(s));
        if !self.insert_open {
            self.end_insert_step(cx);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    fn finish_placing(&mut self, commit: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.drop_on_result = false;
        let Some(ids) = self.placing.take() else { return };
        self.placing_point = None;
        self.message = None;
        self.ui.insert_picked.clear();
        self.ui.insert_clicked |= commit;
        if commit {
            let name = self.assembly(cx).and_then(|a| a.instance(ids[0]).map(|i| i.name.clone())).unwrap_or_default();
            match self.ui.place_snap.take() {
                // Snapped: a Fastened mate between the two mate connectors.
                Some((src, dst)) => {
                    self.edit(&format!("Insert : Fastened ({name})"), cx, |a| {
                        let id = MateId(a.next_id());
                        let n = a.next_feature_name("Fastened");
                        // Live 1704: the frames coincide (Z axes equal).
                        let mut m = Mate::new(id, n, MateType::Fastened, src, dst);
                        m.flip_primary = true;
                        a.mates.push(m);
                    });
                }
                // The drop joins the insert's undo step (live: one step).
                None => {
                    self.edit_insert(&format!("Place : {name}"), cx, |_| {});
                }
            }
            self.selected.retain(|s| !ids.contains(s));
            if self.insert_open {
                self.ui.placed_at = Some(self.pointer);
            }
        } else {
            self.selected.retain(|s| !ids.contains(s));
            self.schedule_eval(window, cx);
        }
        if !self.insert_open {
            self.end_insert_step(cx);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// A menu's instances: the selection, plus the right-clicked instance when it isn't in it (the selection itself
    /// stays as it is: live msa436-two-instance-rows s3 "Copy 2 items").
    fn targets(&self, id: Option<InstanceId>) -> Vec<InstanceId> {
        let mut out = self.selected.clone();
        out.extend(id.filter(|i| !self.selected.contains(i)));
        out
    }

    fn set_fixed(&mut self, ids: Vec<InstanceId>, fixed: bool, cx: &mut Context<Self>) {
        if ids.is_empty() {
            self.message = Some((false, "Select instances to fix or unfix.".into()));
            cx.notify();
            return;
        }
        self.edit(noshape_ops::assembly::fix_description(fixed), cx, |a| noshape_ops::assembly::set_fixed(a, &ids, fixed));
        self.selected.retain(|i| !ids.contains(i));
    }

    /// Instance menu "Use best available tessellation" / "Use automatic
    /// tessellation setting" (the same slot, live assembly/110).
    pub(super) fn set_best_tessellation(&mut self, ids: Vec<InstanceId>, on: bool, cx: &mut Context<Self>) {
        self.edit(noshape_ops::assembly::best_tessellation_description(on), cx, |a| noshape_ops::assembly::set_best_tessellation(a, &ids, on));
    }

    /// A hovered instance or mate row lights its geometry after live's delay (~190 ms, a mate's ~240) and lets it go
    /// ~200 ms after the pointer leaves (live psui/asm-row-hover-delay-1201). Entering another such row restarts the
    /// light's timer; leaving for empty space doesn't stop it.
    fn list_row_hover(&mut self, row: ListRow, hovered: bool, cx: &mut Context<Self>) {
        if hovered {
            self.ui.list_pointer = Some(row);
            let delay = match row {
                ListRow::Instance(_) => ROW_LIGHT_DELAY,
                ListRow::Mate(_) => MATE_ROW_LIGHT_DELAY,
            };
            let task = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(delay).await;
                let _ = this.update(cx, |this, cx| {
                    this.ui.list_light_next = None;
                    this.light_list_row(row, true, cx);
                });
            });
            self.ui.list_light_next = Some((row, task));
            return;
        }
        if self.ui.list_pointer == Some(row) {
            self.ui.list_pointer = None;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ROW_CLEAR_DELAY).await;
            let _ = this.update(cx, |this, cx| {
                if this.ui.list_pointer == Some(row) {
                    return;
                }
                if this.ui.list_light_next.as_ref().is_some_and(|(r, _)| *r == row) {
                    this.ui.list_light_next = None;
                }
                this.light_list_row(row, false, cx);
            });
        })
        .detach();
    }

    /// `row`'s menu opens: the row and what it lights stay lit until the menu closes.
    pub(super) fn hold_menu_row(&mut self, row: MenuRow, cx: &mut Context<Self>) {
        self.ui.menu_row = Some(row);
        self.ui.menu_row_dark = crate::os_menu::beside_a_menu(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub(super) fn menu_on(&self, row: &MenuRow) -> bool {
        self.ui.menu_row.as_ref() == Some(row)
    }

    fn origin_lit(&self) -> bool {
        match &self.ui.menu_row {
            Some(row) => *row == MenuRow::Origin && !self.ui.menu_row_dark,
            None => self.ui.origin_row_hover,
        }
    }

    /// The instance its row lights: the one whose menu is open, else the one under the pointer.
    fn lit_instance(&self) -> Option<InstanceId> {
        match &self.ui.menu_row {
            Some(MenuRow::Instance(path)) if !self.ui.menu_row_dark => path.first().copied(),
            Some(_) => None,
            None => self.ui.list_hover,
        }
    }

    /// The mate, connector or pattern its row lights, as [`Self::lit_instance`].
    fn lit_mate(&self) -> Option<MateId> {
        match &self.ui.menu_row {
            Some(MenuRow::Mate(id)) if !self.ui.menu_row_dark => Some(*id),
            Some(_) => None,
            None => self.list_hover_mate,
        }
    }

    fn light_list_row(&mut self, row: ListRow, lit: bool, cx: &mut Context<Self>) {
        let changed = match row {
            ListRow::Instance(id) if lit => self.ui.list_hover.replace(id) != Some(id),
            ListRow::Instance(id) => self.ui.list_hover == Some(id) && self.ui.list_hover.take().is_some(),
            ListRow::Mate(id) if lit => self.list_hover_mate.replace(id) != Some(id),
            ListRow::Mate(id) => self.list_hover_mate == Some(id) && self.list_hover_mate.take().is_some(),
        };
        if changed {
            self.refresh_scene(false, cx);
        }
    }

    fn set_hidden(&mut self, ids: Vec<InstanceId>, hidden: bool, cx: &mut Context<Self>) {
        self.change_visibility(noshape_ops::assembly::hide_description(hidden), false, cx, |a| noshape_ops::assembly::set_hidden(a, &ids, hidden));
        // Hide and Fix leave the instances they took unselected (live asm418-hide-two-then-show-all s11, -two-rows-menu s13).
        self.selected.retain(|i| !ids.contains(i));
    }

    fn set_suppressed(&mut self, ids: Vec<InstanceId>, s: bool, cx: &mut Context<Self>) {
        let values = self.ui.config_values.clone();
        self.edit(noshape_ops::assembly::suppress_description(s), cx, |a| noshape_ops::assembly::set_suppressed(a, &ids, s, &values));
    }

    fn delete_instances(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        self.edit(noshape_ops::assembly::DELETE_INSTANCES, cx, |a| noshape_ops::assembly::delete_instances(a, &ids));
        self.selected.retain(|i| !ids.contains(i));
    }

    fn delete_mate(&mut self, id: MateId, cx: &mut Context<Self>) {
        let Some(desc) = self.assembly(cx).map(|a| noshape_ops::assembly::delete_mate_description(a, id)) else { return };
        self.edit(&desc, cx, |a| noshape_ops::assembly::delete_mate(a, id));
        if self.selected_mate == Some(id) {
            self.selected_mate = None;
        }
    }

    /// Delete several mates in one step.
    pub(super) fn delete_mates(&mut self, ids: Vec<MateId>, cx: &mut Context<Self>) {
        let desc = format!("Delete {} items", ids.len());
        self.edit(&desc, cx, |a| {
            for id in &ids {
                noshape_ops::assembly::delete_mate(a, *id);
            }
        });
        self.selected_mate = None;
        self.ui.more_mates.clear();
    }

    fn toggle_mate_suppressed(&mut self, id: MateId, cx: &mut Context<Self>) {
        let values = self.ui.config_values.clone();
        self.edit("Suppress mate", cx, |a| noshape_ops::assembly::toggle_mate_suppressed(a, id, &values));
    }

    /// Group tool: opens the Group dialog with the selection as preselection.
    fn create_group(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<InstanceId> = self.assembly(cx).map(|a| self.selected.iter().copied().filter(|id| a.generated_by(*id).is_none()).collect()).unwrap_or_default();
        let patterns: Vec<MateId> = self.assembly(cx).map(|a| {
            let mut v: Vec<MateId> = self.selected.iter().filter_map(|id| a.generated_by(*id).map(|p| p.id)).collect();
            v.dedup();
            v
        }).unwrap_or_default();
        self.open_group(None, ids, patterns, cx);
    }

    fn accept_group(&mut self, cx: &mut Context<Self>) {
        let Some((editing, ids)) = self.ui.group.take() else { return };
        let patterns = self.ui.group_patterns.clone();
        if ids.is_empty() && patterns.is_empty() {
            self.message = Some((false, noshape_ops::assembly::GROUP_TOO_FEW.into()));
            self.ui.group = Some((editing, ids));
            cx.notify();
            return;
        }
        self.ui.group_patterns.clear();
        self.keep_visibility(cx);
        self.edit(noshape_ops::assembly::group_description(editing.is_some()), cx, |a| noshape_ops::assembly::commit_group(a, editing, ids, patterns));
        // ✓ clears the selection (live2 asm-dialogs-1119 gok).
        self.clear_selection();
        self.update_capture(cx);
        cx.notify();
    }

    // ------------------------------------------------------------ mate dialog

    fn labeler(&self, cx: &App) -> ConnectorLabeler {
        let names: HashMap<Vec<InstanceId>, String> = {
            let mut m = HashMap::new();
            fn walk(nodes: &[InstanceNode], m: &mut HashMap<Vec<InstanceId>, String>) {
                for n in nodes {
                    m.insert(n.path.clone(), n.name.clone());
                    walk(&n.children, m);
                }
            }
            walk(&self.result.nodes, &mut m);
            if let Some(a) = self.assembly(cx) {
                for i in &a.instances {
                    m.entry(vec![i.id]).or_insert_with(|| i.name.clone());
                }
            }
            m
        };
        let mc_names: HashMap<MateId, String> = self.assembly(cx).map(|a| a.connectors.iter().map(|c| (c.id, c.name.clone())).collect()).unwrap_or_default();
        Arc::new(move |c: &MateConnectorRef| {
            let mut path = vec![c.instance];
            path.extend(c.path.iter().copied());
            if let Some(id) = c.connector {
                let name = mc_names.get(&id).cloned().unwrap_or_else(|| "Mate connector".into());
                // A named connector reads with its instance (live asm40-mc-front-face: "Mate connector 1 of Part 1 <1>").
                return match names.get(&path) {
                    Some(inst) if c.instance != InstanceId::ORIGIN => format!("{name} of {inst}"),
                    _ => name,
                };
            }
            if c.instance == InstanceId::ORIGIN {
                return "Assembly origin".into();
            }
            let inst = names.get(&path).cloned().unwrap_or_else(|| "Instance".into());
            // Onshape names inferred (implicit) connectors "Mate connector of <instance>".
            let what = match &c.reference {
                Reference::Implicit { .. } | Reference::MateConnector { .. } => "Mate connector".to_string(),
                other => other.kind_label().to_string(),
            };
            format!("{what} of {inst}")
        })
    }

    fn start_mate(&mut self, t: MateType, window: &mut Window, cx: &mut Context<Self>) {
        if self.wait_for_model(Box::new(move |this, window, cx| this.start_mate(t, window, cx)), cx) {
            return;
        }
        let started = std::time::Instant::now();
        self.start_mate_inner(t, window, cx);
        noshape_render::perf::record("a.mate_open", started.elapsed());
    }

    fn start_mate_inner(&mut self, t: MateType, window: &mut Window, cx: &mut Context<Self>) {
        self.close_mate(window, cx);
        self.ui.pick_on.clear();
        self.insert_open = false;
        self.ui.mate_spent = None;
        // Live hs373: a mate opened with a face or a part selected drops the selection and opens empty.
        self.select_only(Vec::new());
        self.ui.entity_sel.clear();
        let Some(asm) = self.assembly(cx) else { return };
        let id = MateId(asm.next_id());
        let name = asm.next_feature_name(t.name());
        let dummy = MateConnectorRef::origin();
        let mate = Mate { hidden: true, ..Mate::new(id, name, t, dummy.clone(), dummy) };
        self.open_mate_dialog(mate, None, window, cx);
    }

    fn edit_mate(&mut self, id: MateId, window: &mut Window, cx: &mut Context<Self>) {
        if self.wait_for_model(Box::new(move |this, window, cx| this.edit_mate(id, window, cx)), cx) {
            return;
        }
        // Configure assembly features mode: the mate's parameters are picked.
        if self.ui.cfg_mode.is_some() {
            self.configure_pick_mate(id, window, cx);
            return;
        }
        self.close_mate(window, cx);
        // A configured connector or pattern opens with the chosen configuration's values (as a mate does).
        let configured = self.assembly(cx).filter(|a| a.has_configured()).map(|a| a.configured(&self.ui.config_values));
        let asm = configured.as_ref().or(self.assembly(cx));
        if let Some(c) = asm.and_then(|a| a.connector(id).cloned()) {
            self.open_mc(Some(c), window, cx);
            return;
        }
        if let Some(p) = asm.and_then(|a| a.pattern(id).cloned()) {
            self.open_pattern_edit(p, window, cx);
            return;
        }
        if let Some(g) = self.assembly(cx).and_then(|a| a.groups.iter().find(|g| g.id == id).cloned()) {
            self.open_group(Some(g.id), g.instances, g.patterns, cx);
            return;
        }
        if let Some(r) = self.assembly(cx).and_then(|a| a.relations.iter().find(|r| r.id == id).cloned()) {
            self.open_relation(r.relation_type, Some(r), window, cx);
            return;
        }
        let Some(m) = self.assembly(cx).map(|a| a.configured(&self.ui.config_values)).and_then(|a| a.mate(id).cloned()) else { return };
        self.open_mate_dialog(m, Some(id), window, cx);
    }

    fn open_mate_dialog(&mut self, mate: Mate, editing: Option<MateId>, window: &mut Window, cx: &mut Context<Self>) {
        let labeler = self.labeler(cx);
        let is_new = editing.is_none();
        let units = self.doc.read(cx).session.doc.settings.units;
        let variables = self.variable_scope(cx);
        let defaults: Vec<(MateType, String)> = match self.assembly(cx).filter(|_| is_new) {
            Some(a) => MateType::ALL.iter().map(|t| (*t, a.next_feature_name(t.name()))).collect(),
            None => Vec::new(),
        };
        let dialog = cx.new(|cx| {
            let mut d = MateDialog::new(mate, is_new, labeler, units, variables, window, cx);
            d.default_names = defaults;
            d
        });
        let sub = cx.subscribe_in(&dialog, window, |this: &mut Self, _, ev: &MateDialogEvent, window, cx| match ev {
            MateDialogEvent::Changed => {
                this.schedule_eval(window, cx);
                this.refresh_scene(false, cx);
            }
            MateDialogEvent::Accept => this.accept_mate(window, cx),
            MateDialogEvent::AcceptAndNew => this.accept_mate_and_new(window, cx),
            MateDialogEvent::Animate => this.toggle_mate_preview(window, cx),
            MateDialogEvent::EditConnector(field) => this.edit_dialog_connector(*field, window, cx),
            MateDialogEvent::HoverField => this.refresh_scene(false, cx),
            MateDialogEvent::ConfigureParam(param) => this.configure_mate_param(param, cx),
            MateDialogEvent::CheckboxFocused(label) => this.ui.checkbox_focus = Some(label),
            MateDialogEvent::FieldFocused => {
                this.ui.checkbox_focus = None;
                this.ui.mate_field_focus = true;
            }
            MateDialogEvent::Solve => {
                if let Some(s) = &mut this.mate {
                    s.solve_all = true;
                }
                this.schedule_eval(window, cx);
            }
            MateDialogEvent::Cancel => this.close_mate(window, cx),
        });
        dialog.update(cx, |d, cx| window.focus(&d.focus_handle(cx), cx));
        // Live (asm-mate-edit-escape): a double click's selection goes; the dialog's row shows as selected instead.
        if editing.is_some() {
            self.selected_mate = None;
        }
        let opened_at = self.result.solved.placements.iter().cloned().collect();
        let opened_values = editing.and_then(|id| self.result.solved.mate_values.get(&id)).copied();
        self.mate = Some(MateSession { dialog, editing, solve_all: false, snapped: false, hud: None, opened_at, opened_values, _sub: sub });
        self.ui.mate_field_focus = true;
        self.viewport.update(cx, |vp, _| vp.tool_captures_left = false);
        self.schedule_eval(window, cx);
        cx.notify();
    }

    /// A length relation's bare number takes the document's unit as it is applied (live asm-screw-relation-distance:
    /// "3" reads "3 mm" after Tab).
    fn relation_value_units(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let unit = self.doc.read(cx).session.doc.settings.units.length.symbol();
        let Some(r) = &self.relation else { return };
        if !matches!(r.kind, RelationType::Screw | RelationType::RackAndPinion) {
            return;
        }
        let text = r.ratio.read(cx).value().trim().to_string();
        if text.parse::<f64>().is_ok() {
            r.ratio.update(cx, |st, cx| st.set_value(format!("{text} {unit}"), window, cx));
        }
    }

    /// Undo / redo in an open relation dialog. False when none is open.
    fn relation_undo(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(r) = &mut self.relation else { return false };
        let now = r.snap();
        let mut shown = None;
        let (from, to) = if redo { (&mut r.history.1, &mut r.history.0) } else { (&mut r.history.0, &mut r.history.1) };
        if let Some(s) = from.pop() {
            to.push(RelationSnap { shown: s.shown.clone(), ..now });
            shown = s.shown.map(|(before, after)| if redo { after } else { before });
            (r.kind, r.a, r.b, r.reverse) = (s.kind, s.a, s.b, s.reverse);
            r.ratio_applied = s.ratio.clone();
            r.ratio.update(cx, |st, cx| st.set_value(s.ratio, window, cx));
        }
        if let Some(v) = shown {
            self.put_visibility(&v, cx);
        }
        cx.notify();
        true
    }

    /// Edit standard content holds Undo and Redo, but for its Update.
    pub(super) fn std_undo(&self, redo: bool, cx: &App) -> bool {
        self.ui.std.editing.is_some() && (redo || !self.history_state(cx).0)
    }

    /// Undo / redo in an open pattern dialog: its toggles. False when no pattern dialog is open.
    fn pattern_undo(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(p) = &mut self.pattern else { return false };
        let shown = p.visibility_step(redo);
        if p.undo_toggle(redo) {
            // The number fields show their restored values.
            let fields: Vec<_> = p.value_fields().into_iter().cloned().zip(p.values_seen.clone()).collect();
            for (q, text) in fields {
                if q.read(cx).text() != text {
                    q.update(cx, |q, cx| q.set_text(text, window, cx));
                }
            }
            // The Instances box follows the selection: it shows the restored picks.
            self.selected = p.seeds.clone();
            self.update_pattern_preview(cx);
        }
        if let Some(v) = shown {
            self.put_visibility(&v, cx);
        }
        cx.notify();
        true
    }

    /// Undo / redo in an open Mate connector dialog: its picks. False when none is open.
    fn mc_undo(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let stand: HashMap<InstanceId, Placement> = self.result.solved.placements.iter().cloned().collect();
        let Some(m) = &mut self.mc else { return false };
        let shown = m.visibility_step(redo);
        let back = m.swap_drag(redo, stand);
        if m.undo_pick(redo) {
            if let Some(v) = shown {
                self.put_visibility(&v, cx);
            }
            if let Some(back) = back {
                self.put_back(&back, cx);
                self.refresh_scene(false, cx);
            }
            self.schedule_eval(window, cx);
        }
        cx.notify();
        true
    }

    /// The instances of `back` stand there again.
    fn put_back(&mut self, back: &HashMap<InstanceId, Placement>, cx: &mut Context<Self>) {
        for (id, p) in &mut Arc::make_mut(&mut self.result).solved.placements {
            if let Some(q) = back.get(id) {
                *p = *q;
            }
        }
        self.apply_display(cx);
    }

    /// Undo / redo in an open mate dialog: its connector picks (live 1962).
    /// False when no mate dialog is open (the document's undo then).
    fn mate_undo(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.mate.as_ref().map(|m| m.dialog.clone()) else { return false };
        let before = d.read(cx).slots();
        let stand: HashMap<InstanceId, Placement> = self.result.solved.placements.iter().cloned().collect();
        if let Some(v) = d.read(cx).visibility_step(redo) {
            self.put_visibility(&v, cx);
        }
        let back = d.update(cx, |d, cx| {
            let back = d.swap_drag(redo, stand);
            d.undo_pick(redo, window, cx);
            back
        });
        if let Some(back) = back {
            self.put_back(&back, cx);
        }
        // Live 2023: the part a pick was undone on offers nothing (no inference, no pick) until the pointer leaves it.
        if !redo {
            let after = d.read(cx).slots();
            let undone = before.iter().zip(&after).find_map(|(b, a)| b.as_ref().filter(|_| a.is_none()));
            if let Some(c) = undone {
                let occ = self.result.occurrences.iter().position(|o| o.path.iter().copied().eq(std::iter::once(c.instance).chain(c.path.iter().copied())));
                self.ui.mate_spent = occ.map(|o| (o, self.pointer));
                self.infer = None;
                self.infer_choice = None;
            }
        }
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// The ground glyph's frame for a fixed instance's drag at `position` (live asm/drag-feel-1122): on the face under
    /// the pointer, lying in its plane facing the viewer, its long side along the face's own x (BaseR_hold: the top
    /// face's edges).
    fn ground_glyph_at(&self, position: DVec2, cx: &App) -> Option<Frame> {
        let (t, p) = self.raycast_hit(position, &[], cx)?;
        let o = self.result.occurrences.get(t.occ)?;
        let at = Reference::Implicit { on: Box::new(t.reference.clone()), inference: Inference::Centroid };
        let f = noshape_model::assembly::eval::resolve_connector_in(&o.context, Some(&o.body), &at, &self.units(cx))?;
        let f = noshape_model::assembly::eval::matrix_frame(&o.transform).mul(&f);
        let n = if f.z().dot(self.viewport.read(cx).ray(position).1) > 0.0 { -f.z() } else { f.z() };
        Some(Frame::from_axes(p, n, f.x()))
    }

    /// The toolbar's Undo / Redo (they dispatch the actions, so an open mate dialog takes them).
    fn undo_redo(&self, cx: &App) -> AnyElement {
        crate::ui::undo_redo_actions(self.history_state(cx), cx)
    }

    /// Undo / Redo for the toolbar: a mate or Group dialog's pick history while it is open.
    pub(super) fn history_state(&self, cx: &App) -> (bool, bool) {
        match &self.mate {
            Some(m) => m.dialog.read(cx).pick_history(),
            None if self.mc.is_some() => self.mc.as_ref().map_or((false, false), |m| (!m.picks_undo.is_empty(), !m.picks_redo.is_empty())),
            None if self.ui.group.is_some() => (!self.ui.group_picks.0.is_empty(), !self.ui.group_picks.1.is_empty()),
            None if self.pattern.is_some() => self.pattern.as_ref().map_or((false, false), |p| (!p.toggle_history.0.is_empty(), !p.toggle_history.1.is_empty())),
            None if self.relation.is_some() => self.relation.as_ref().map_or((false, false), |r| (!r.history.0.is_empty(), !r.history.1.is_empty())),
            // The Driving mate selector has no picks to undo (live asm-mate-menu-edit-driver-mate).
            None if self.ui.np_driver.is_some() => (false, false),
            // Nor the Dynamic suppression panel (live: Undo off while it is open).
            None if self.ui.dynamic_suppression.is_some() => (false, false),
            // Edit standard content has only its Update to take back (live hm1231-asm-mystd11, -mystd13, -stdupd2).
            None if self.ui.std.editing.is_some() => (self.doc.read(cx).has_pending(), false),
            // Nor Animate mate, until it is closed (live asm433-rev-animate-play s13-s25, -slider-animate-limits).
            None if self.anim.is_some() => (false, false),
            // The Insert dialog opens with Undo off, on again from its first pick (live asm26-flow-insert-parts s12).
            None if self.insert_open && self.inserted_count(cx) == 0 && self.placing.as_ref().is_none_or(|p| p.is_empty()) => {
                let d = self.doc.read(cx);
                (d.has_pending() && self.ui.hid_beside_insert, d.can_redo())
            }
            // Nor a dragged step's dialog until a value is committed in it (live ex135-negative s11-s18: "Explode step").
            None if self.step_edit.as_ref().is_some_and(|s| s.created && !s.named) => (false, self.doc.read(cx).can_redo()),
            // Undo and Redo grey out while an instance is dragged, by itself or by the triad, until the release (live
            // asm/drag-feel-1122, hm1224-asm-multidrag s53, -triaddrag); a fixed one moves nothing and keeps them, as the
            // triad's ball does.
            None if self.drag.as_ref().is_some_and(|d| d.started && d.handle != Some(ManipHandle::Center) && !d.explode) && self.ui.fixed_drag.is_none() => (false, false),
            None => {
                let d = self.doc.read(cx);
                (d.can_undo(), d.can_redo() || self.insert_open && (self.ui.insert_dropped.is_some() || !self.ui.insert_hides.1.is_empty()))
            }
        }
    }

    fn accept_mate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = &self.mate else { return };
        // Incomplete or limits crossed: ✓ is disabled and Enter does nothing, no message (live asm-cylindrical-pin-hole,
        // live2 errors-1119 a5).
        let Some(m) = s.dialog.read(cx).to_committed_mate(cx).filter(|_| s.dialog.read(cx).can_accept(cx)) else { return };
        let editing = s.editing;
        let in_line = s.ball_in_line(&m, cx);
        self.mate = None;
        self.ui.checkbox_focus = None;
        if self.anim.as_ref().is_some_and(|a| a.preview) {
            self.anim = None;
        }
        let desc = noshape_ops::assembly::mate_description(&m, editing.is_some());
        let values = self.ui.config_values.clone();
        // A new mate's preview moved its moving part alone; its mated group follows it rigidly (live
        // new-mate-preview-1119), so the full solve leaves the other side where it is.
        let carry = editing.is_none().then(|| self.assembly(cx)).flatten().filter(|_| !m.lacks_second_entity()).and_then(|a| {
            let moving = noshape_ops::assembly::mate_preview_moving(a, &m);
            let other = if moving == m.a.instance { m.b.instance } else { m.a.instance };
            let group = self.result.prepared.mated_group(&moving, m.id, &other)?;
            let to = self.result.solved.placement(moving)?.to_dmat4() * a.instance(moving)?.placement.to_dmat4().inverse();
            Some(group.into_iter().filter_map(|g| Some((g, Placement::from_dmat4(&(to * a.instance(g)?.placement.to_dmat4()))))).collect::<Vec<_>>())
        });
        // A real edit puts the mate back to its home position, clamped into its limits; ✓ with nothing changed keeps
        // the dragged pose (live asm/hinge-limits-1125). A Ball brought in line stays so, also turned there and back
        // (live hm1229-asm-ballreorientc s55, hm1227-asm-balledit2 s38).
        if let Some(id) = editing
            && !matches!(m.mate_type, MateType::Fastened | MateType::Tangent | MateType::Width)
            && (in_line || self.effective_mate(id, cx).is_some_and(|before| before != m))
        {
            let units = self.units(cx);
            let home = [0, 1, 2, 3].map(|ix| noshape_model::assembly::eval::held_in_limits(&m, ix, 0.0, &units));
            let mut opts = SolveOptions { locks: vec![(id, home)], ..Default::default() };
            if in_line {
                opts.hold_values = noshape_model::assembly::eval::new_mate_holds(&m, &units);
                // Of two free parts the one the preview left still stays still.
                let free = |id: InstanceId| self.assembly(cx).and_then(|a| a.instance(id)).is_some_and(|i| !i.fixed);
                opts.hold.extend((free(m.a.instance) && free(m.b.instance)).then_some(m.b.instance));
            }
            let solved = self.result.prepared.solve(&opts);
            self.apply_solved(solved, cx);
        }
        self.keep_visibility(cx);
        // Solved placements of the preview (which includes this mate) are folded in.
        self.edit(&desc, cx, |a| {
            // (Its own row may have been hidden or shown meanwhile.)
            let hidden = editing.and_then(|id| a.mate(id)).map_or(m.hidden, |now| now.hidden);
            let shown = (editing.is_none() && !hidden).then_some(m.id);
            noshape_ops::assembly::commit_mate(a, Mate { hidden, ..m }, editing, &values);
            a.set_mates_hidden(shown.as_slice(), false);
            for (g, p) in carry.into_iter().flatten() {
                if let Some(i) = a.instance_mut(g) {
                    i.placement = p;
                }
            }
        });
        window.focus(&self.focus, cx);
        self.infer = None;
        cx.notify();
    }

    /// Shift+Enter / heads-up checkmark: commit the mate and start a new one
    /// of the same type (the dialog stays open).
    fn accept_mate_and_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(t) = self.mate.as_ref().map(|s| s.dialog.read(cx).mate_type) else { return };
        let ok = self.mate.as_ref().is_some_and(|s| s.dialog.read(cx).can_accept(cx));
        self.accept_mate(window, cx);
        if ok {
            self.start_mate(t, window, cx);
        }
    }

    fn close_mate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.anim.as_ref().is_some_and(|a| a.preview) {
            self.anim = None;
        }
        if self.mate.take().is_some() {
            self.drop_visibility(cx);
            self.ui.checkbox_focus = None;
            window.focus(&self.focus, cx);
            self.infer = None;
            self.schedule_eval(window, cx);
            cx.notify();
        }
    }

    // ------------------------------------------------------------ relations

    fn open_relation(&mut self, kind: RelationType, existing: Option<Relation>, window: &mut Window, cx: &mut Context<Self>) {
        let again = existing.clone();
        if self.wait_for_model(Box::new(move |this, window, cx| this.open_relation(kind, again, window, cx)), cx) {
            return;
        }
        let kind = existing.as_ref().map(|r| r.relation_type).unwrap_or(kind);
        let text = existing.as_ref().map(|r| r.ratio.text.clone()).unwrap_or_else(|| noshape_ops::assembly::relation_default_ratio(kind).into());
        let text_applied = text.clone();
        let ratio = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let ratio_sub = cx.subscribe_in(&ratio, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
            // Enter applies the value, its unit written in, and selects it all (live asm42-rack-typed s52).
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.relation_value_units(window, cx);
                if let Some(r) = &mut this.relation {
                    r.apply_ratio(cx);
                }
                st.update(cx, |s, cx| s.select_all(window, cx));
                cx.notify();
                return;
            }
            if let (Some(r), InputEvent::Focus | InputEvent::Blur) = (&mut this.relation, ev) {
                r.ratio_focused = matches!(ev, InputEvent::Focus);
                if matches!(ev, InputEvent::Blur) {
                    r.apply_ratio(cx);
                }
            }
        });
        // A new relation starts empty (a selected mate is the preselection);
        // mates are then picked in the list or the graphics area.
        let pre = self.selected_mate.filter(|id| self.assembly(cx).and_then(|a| a.mate(*id)).is_some_and(|m| m.mate_type.dof() > 0));
        self.relation = Some(RelationSession {
            kind,
            a: existing.as_ref().map(|r| r.mates[0]).or(pre),
            b: existing.as_ref().filter(|r| r.relation_type != RelationType::Screw).map(|r| r.mates[1]),
            ratio,
            reverse: existing.as_ref().is_some_and(|r| r.reverse),
            editing: existing.map(|r| r.id),
            ratio_focused: false,
            ratio_applied: text_applied,
            history: Default::default(),
            _ratio_sub: ratio_sub,
        });
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The relation dialog's type select: the value row takes the new
    /// type's default unless it was edited (live: one dialog, four types).
    fn set_relation_kind(&mut self, kind: RelationType, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = &mut self.relation else { return };
        if r.kind == kind {
            return;
        }
        r.note();
        let old_default = noshape_ops::assembly::relation_default_ratio(r.kind);
        if r.ratio.read(cx).value().trim() == old_default {
            let text = noshape_ops::assembly::relation_default_ratio(kind);
            r.ratio.update(cx, |s, cx| s.set_value(text, window, cx));
            r.ratio_applied = text.to_string();
        }
        r.kind = kind;
        if kind == RelationType::Screw {
            r.b = None;
        }
        cx.notify();
    }

    fn relation_valid(&self, cx: &App) -> bool {
        let Some(r) = &self.relation else { return false };
        self.assembly(cx).is_some_and(|a| noshape_ops::assembly::check_relation(a, r.kind, r.a, r.b).is_ok())
    }

    fn accept_relation(&mut self, cx: &mut Context<Self>) {
        let Some(r) = &self.relation else { return };
        let Some(mates) = self.assembly(cx).and_then(|a| noshape_ops::assembly::check_relation(a, r.kind, r.a, r.b).ok()) else { return };
        let Some(r) = self.relation.take() else { return };
        self.ui.checkbox_focus = None;
        self.ui.number_focus = None;
        let ratio = ExprValue::new(r.ratio.read(cx).value().to_string());
        let (kind, reverse, editing) = (r.kind, r.reverse, r.editing);
        // The coupling is measured from the mates' current values.
        let base = self.assembly(cx).and_then(|asm| self.result.relation_base(asm, kind, mates));
        self.keep_visibility(cx);
        self.edit(&noshape_ops::assembly::relation_description(kind), cx, |asm| {
            noshape_ops::assembly::commit_relation(asm, editing, kind, mates, ratio, reverse, base);
        });
    }

    // ------------------------------------------------------------ explode, positions

    fn toggle_explode_panel(&mut self, cx: &mut Context<Self>) {
        if self.wait_for_model(Box::new(|this, _, cx| this.toggle_explode_panel(cx)), cx) {
            return;
        }
        self.panel = if self.panel == Some(SidePanel::Explode) { None } else { Some(SidePanel::Explode) };
        if self.panel.is_none() {
            self.explode_edit = false;
        }
        cx.notify();
    }

    /// A step with an instance that is suppressed (also by the chosen configuration) or gone: it and its view are red in
    /// the Exploded views list (Onshape help "Exploded views": "that exploded view will go red").
    fn explode_step_error(&self, step: &ExplodeStep, cx: &App) -> Option<&'static str> {
        let asm = self.assembly(cx)?;
        let instances: Vec<_> = step.instances.iter().map(|id| asm.instance(*id)).collect();
        if instances.iter().any(Option::is_none) {
            return Some("Failed to resolve all instances.");
        }
        let suppressed = |i: &Instance| i.suppressed || self.result.nodes.iter().any(|n| n.path.as_slice() == [i.id] && n.suppressed);
        instances.into_iter().flatten().any(suppressed).then_some("One or more explode step instances are suppressed.")
    }

    fn explode_view(&self, cx: &App) -> Option<ExplodedView> {
        let mut v = self.explode.and_then(|i| self.assembly(cx).and_then(|a| a.exploded_views.get(i).cloned()))?;
        if let Some(p) = &self.explode_preview {
            v.steps.push(p.clone());
        }
        // The step being edited shows the dialog's values (live preview).
        if let Some(se) = self.step_edit.as_ref().filter(|se| Some(se.view) == self.explode)
            && let Some(step) = self.step_from_edit(cx)
            && se.step < v.steps.len()
        {
            v.steps[se.step] = step;
        }
        Some(v)
    }

    /// Re-apply placements + exploded view (playback position, preview step)
    /// to the current result without rebuilding the scene.
    fn apply_display(&mut self, cx: &mut Context<Self>) {
        let view = self.explode_view(cx);
        let progress = match (&self.explode_progress, &self.explode_preview) {
            (_, Some(_)) => f64::INFINITY,
            (Some(p), None) => *p,
            (None, None) => f64::INFINITY,
        };
        let r = Arc::make_mut(&mut self.result);
        let solved = r.solved.clone();
        r.apply_placements_progress(solved, view.as_ref().map(|v| (v, progress)));
    }

    /// Re-apply placements + explode to the current result (display only).
    fn reapply_display(&mut self, cx: &mut Context<Self>) {
        self.apply_display(cx);
        self.move_scene(cx);
        cx.notify();
    }

    /// Show solved placements (keeping the exploded view, if any).
    fn apply_solved(&mut self, solved: noshape_model::assembly::eval::Solved, cx: &mut Context<Self>) {
        Arc::make_mut(&mut self.result).solved = solved;
        self.apply_display(cx);
    }

    fn activate_explode(&mut self, i: Option<usize>, cx: &mut Context<Self>) {
        // Done (qa5 EXV4, live 823): the view's row stays expanded with its
        // steps, and nothing stays selected (no triad).
        if i.is_none()
            && let Some(prev) = self.explode
        {
            self.ui.explode_open.insert(prev);
            self.select_only(Vec::new());
            self.ui.entity_sel.clear();
            self.selected_mate = None;
            self.triad = None;
        }
        self.explode = i;
        self.explode_progress = None;
        self.explode_preview = None;
        // A step's value box doesn't outlive explode mode.
        self.manip_value = None;
        if i.is_none() {
            self.explode_edit = false;
        }
        self.reapply_display(cx);
    }

    /// Row menu › Activate <view>, and a double-click on the row (live2 hm1226-explode-reset, hm1227-explode-missing: each
    /// one fits, also when all is in view; Done and Add exploded view leave the camera): the view jumps to its exploded state and the camera to fit it, in one frame (live
    /// asm-views2-1118: two changed frames, the view and the parts, no motion between; no player; a plain row click
    /// only selects).
    fn activate_explode_and_fit(&mut self, i: usize, cx: &mut Context<Self>) {
        self.ui.explode_sel = Some((i, None));
        self.explode_edit = true;
        self.activate_explode(Some(i), cx);
        self.viewport.update(cx, |vp, cx| vp.zoom_to_fit(false, cx));
    }

    /// Add exploded view (panel footer, top row menu): a new empty view in
    /// explode mode, "Editing Explode N [Done]" (live assembly/62; the how-to
    /// is the panel's info box, not a message).
    fn add_exploded_view(&mut self, cx: &mut Context<Self>) {
        let n = self.assembly(cx).map(|a| a.exploded_views.len()).unwrap_or(0);
        let name = format!("Explode {}", n + 1);
        let view = ExplodedView { name: name.clone(), steps: vec![], start: self.result.solved.placements.clone() };
        self.edit(&format!("Insert : {name}"), cx, |a| a.exploded_views.push(view));
        self.select_only(Vec::new());
        self.selected_mate = None;
        self.explode_edit = true;
        self.panel = Some(SidePanel::Explode);
        self.activate_explode(Some(n), cx);
    }

    /// An inactive view's "Reset starting position": its steps start from where the parts are now; nothing moves until it
    /// is activated (live hm1226-explode-reset, one undo step).
    fn reset_explode_start(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(name) = self.assembly(cx).and_then(|a| a.exploded_views.get(i).map(|v| v.name.clone())) else { return };
        let now = self.result.solved.placements.clone();
        self.edit(&format!("Reset starting position : {name}"), cx, |a| {
            if let Some(v) = a.exploded_views.get_mut(i) {
                v.start = now;
            }
        });
    }

    /// An inactive view's "Duplicate" (live 1720): a copy after it, named
    /// as a duplicated named position ("Explode 1 Copy 1", live asm-explode-duplicate).
    fn duplicate_exploded_view(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let Some(mut v) = asm.exploded_views.get(i).cloned() else { return };
        v.name = noshape_ops::assembly::duplicate_exploded_view_name(asm, &v.name);
        let name = v.name.clone();
        self.edit_view_list(&format!("Duplicate : {name}"), noshape_model::drawing::AssemblyViewList::ExplodedViews, noshape_model::drawing::ListChange::Inserted(i + 1), cx, |a| a.exploded_views.insert(i + 1, v));
        if let Some(e) = self.explode.filter(|e| *e > i) {
            self.explode = Some(e + 1);
        }
    }

    fn delete_exploded_view(&mut self, i: usize, cx: &mut Context<Self>) {
        let name = self.assembly(cx).and_then(|a| a.exploded_views.get(i).map(|v| v.name.clone())).unwrap_or_default();
        self.edit_view_list(&format!("Delete : {name}"), noshape_model::drawing::AssemblyViewList::ExplodedViews, noshape_model::drawing::ListChange::Removed(i), cx, |a| {
            if i < a.exploded_views.len() {
                a.exploded_views.remove(i);
            }
        });
        match self.explode {
            Some(e) if e == i => self.activate_explode(None, cx),
            Some(e) if e > i => self.explode = Some(e - 1),
            _ => {}
        }
    }

    fn push_explode_step(&mut self, step: ExplodeStep, cx: &mut Context<Self>) {
        let Some(i) = self.explode else { return };
        self.edit("Edit : Explode step", cx, |a| {
            if let Some(v) = a.exploded_views.get_mut(i) {
                v.steps.push(step);
            }
        });
        self.explode_progress = None;
    }

    fn delete_explode_step(&mut self, k: usize, cx: &mut Context<Self>) {
        let Some(i) = self.explode else { return };
        self.edit("Delete : Explode step", cx, |a| {
            if let Some(v) = a.exploded_views.get_mut(i)
                && k < v.steps.len()
            {
                v.steps.remove(k);
            }
        });
        self.explode_progress = None;
        self.reapply_display(cx);
    }

    fn set_explode_progress(&mut self, p: f64, cx: &mut Context<Self>) {
        self.explode_progress = Some(p);
        self.reapply_display(cx);
    }

    // ------------------------------------------------------------ animation

    /// Onshape's split toggle at the viewport's left edge (as the Part
    /// Studio's): collapses or restores the Instances list.
    fn render_list_toggle(&self, cx: &mut Context<Self>) -> Option<Div> {
        let toggle = noshape_ui::list_toggle(div().id("asm-list-toggle").debug_selector(|| "asm-list-toggle".into()).occlude(), || crate::assets::icon("treelist", 20., cx).into_any_element())?;
        let toggle = toggle.tooltip(crate::ui::tooltip(self.list_tip())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_list(cx)));
        Some(div().absolute().top_0().bottom_0().left_0().flex().items_center().child(toggle))
    }

    /// The selected entities' measurement left of the evaluation tools (live
    /// "Assembly selection model": "Area: 2321.460 mm²", two faces "Min dist …
    /// Center dist … Max dist …", nothing for three); as the Part Studio's.
    fn selection_readout(&self, cx: &App) -> Option<AnyElement> {
        use noshape_model::regen::measure::{Measurement, quick_line};
        let picked = self.ui.entity_sel.len() + self.selected_connectors(cx).len();
        if self.ui.measure.is_some() || picked == 0 {
            return None;
        }
        let line = quick_line(&self.ui.entity_measure, picked);
        if line.is_empty() {
            return None;
        }
        let units = self.units(cx);
        // As the Measure panel's and the Part Studio's: "90.000 deg" (live2 asm-dialogs-1119 mz).
        let fmt = |x: f64, dim: noshape_units::Dim| crate::measure_panel::format(noshape_units::Quantity::new(x, dim), &units);
        // "12.5 mm" -> the number (monospace, underlined) and its unit.
        let value = |text: String| {
            let (num, unit) = text.split_once(' ').map(|(n, u)| (n.to_string(), u.to_string())).unwrap_or((text, String::new()));
            h_flex().gap(noshape_ui::between(2.)).child(noshape_ui::measure_number(num, false).text_color(noshape_ui::role::text_primary())).child(div().child(unit))
        };
        let length = noshape_units::Dim::LENGTH;
        let mut row = h_flex().gap(noshape_ui::between(12.)).pr(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary()).whitespace_nowrap().map(noshape_ui::corner_values);
        for (label, m) in line {
            let item = h_flex().gap(noshape_ui::between(4.)).child(format!("{label}:"));
            row = row.child(match m {
                Measurement::Point(pt) => item.child(value(fmt(pt.x, length))).child(value(fmt(pt.y, length))).child(value(fmt(pt.z, length))),
                m => item.child(value(match m {
                    Measurement::Length(x) | Measurement::Radius(x) | Measurement::Diameter(x) => fmt(x, length),
                    Measurement::Area(x) => fmt(x, noshape_units::Dim { length: 2, angle: 0 }),
                    Measurement::Volume(x) => fmt(x, noshape_units::Dim { length: 3, angle: 0 }),
                    Measurement::Angle(x) => fmt(x, noshape_units::Dim::ANGLE),
                    Measurement::Percent(x) => format!("{} %", noshape_units::to_fixed(x, 2)),
                    Measurement::Distance { distance, .. } => fmt(distance, length),
                    Measurement::Point(_) => String::new(),
                })),
            });
        }
        Some(row.into_any_element())
    }

    /// Model evaluation tools at the bottom right (live assembly/10, as the
    /// Part Studio's): Measure, Analysis tools and Mass properties, three
    /// 30x30 buttons 5 px apart on white at 75%.
    fn render_evaluation_tools(&self, cx: &mut Context<Self>) -> AnyElement {
        let btn = |id: &'static str, icon: &'static str, on: bool, cx: &App| crate::ui::icon_button(id, icon, 30., on, cx);
        // Their tooltips above them, as the Part Studio's (the parity suite clicks them by it: "button:Mass properties").
        let tip = |id: &'static str, b: Button, text: &'static str| crate::ui::with_tip(div().id(id).debug_selector(|| id.replace("-tip", "-button")).child(b), text, crate::ui::TipSide::Above);
        h_flex()
            .id("asm-eval-tools")
            .debug_selector(|| "asm-eval-tools".into())
            .occlude()
            .map(noshape_ui::corner_tools)
            // As far from an open panel as the strip.
            .when(noshape_ui::floating() && self.pane_docked(), |d| d.right(px(noshape_ui::t().shell.side - crate::ui::RIGHT_GUTTER)))
            .children(self.selection_readout(cx))
            .child(tip("asm-eval-measure-tip", btn("asm-eval-measure", "measure", self.ui.measure.is_some(), cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_measure(cx))), "Show measure details ([)"))
            // Live: Show analysis tools opens the tool list; Display mass and
            // section properties toggles the Mass properties dialog.
            .child(tip("asm-eval-analysis-tip", btn("asm-eval-analysis", "analysis-tools", false, cx).on_click(cx.listener(|this, ev: &ClickEvent, window, cx| this.open_analysis_menu(ev.position(), window, cx))), "Show analysis tools"))
            .child(tip("asm-eval-mass-tip", btn("asm-eval-mass", "mass-properties", self.ui.mass.is_some(), cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_mass(window, cx))), "Display mass and section properties"))
            .map(|bar| if self.ui.measure.is_some() { noshape_ui::unless_covered(bar).into_any_element() } else { bar.into_any_element() })
    }

    // ------------------------------------------------------------ interference

    // ------------------------------------------------------------ viewport events

    fn pick(&self, id: Option<u32>) -> Option<AsmPickTarget> {
        // (Not from the previous scene while the new result's is built: its occurrences may be gone.)
        id.filter(|_| self.scene_task.is_none()).and_then(|id| self.built.as_ref()?.picks.get(id).cloned())
    }

    fn overlay(&self, id: Option<u32>) -> Option<OverlayPick> {
        id.filter(|_| self.scene_task.is_none()).and_then(|id| self.built.as_ref().and_then(|b| assembly_scene::overlay_pick(b, id)))
    }

    /// What viewport clicks currently feed (a dialog's connector field, snap mode...).
    /// The origin drawn as a triad while it can be picked as a mate connector's origin; a pattern field's edge pick
    /// keeps the ringed origin (live workflows-1123 04 s5, qa FEEL-ASM-PATTERN-PICK-LOOK).
    pub(super) fn origin_as_triad(&self, cx: &App) -> bool {
        self.pick_mode(cx) == Some(PickMode::Inference)
    }

    pub(super) fn pick_mode(&self, cx: &App) -> Option<PickMode> {
        if self.std_auto_size_active() || self.mass_face_picking() {
            return Some(PickMode::Entity);
        }
        if let Some(s) = &self.mate {
            let d = s.dialog.read(cx);
            if d.awaiting_pick() {
                return Some(if d.picks_entities() { PickMode::Entity } else { PickMode::Inference });
            }
        }
        // Replicate's "Parts to find match in": parts, faces or edges. A
        // linear pattern's Direction and a circular one's Axis take the edge
        // (or face) itself, which pre-highlights on hover (live; ASM-DIR-NO-HOVER:
        // as mate connector inference nothing highlighted and a click could
        // take a vertex). A bare circle edge or cylinder gives its axis.
        if self.pattern.as_ref().is_some_and(|p| p.active == Some(2) || (matches!(p.kind, PatternDialogKind::Linear | PatternDialogKind::Circular) && p.active.is_some())) {
            return Some(PickMode::Entity);
        }
        // Snap mode's own picks wait while an inserted instance is being
        // placed: its click places it (snapped: with a Fastened mate).
        if self.mc.as_ref().is_some_and(|m| m.active) || self.pattern.as_ref().is_some_and(|p| p.active.is_some()) || (self.snap.is_some() && self.placing.is_none()) || self.mass_connector_picking() {
            return Some(PickMode::Inference);
        }
        None
    }

    /// A new result (a preview, a solve, an undo) under a resting pointer: the entity's points stay, the one nearest the
    /// pointer chosen. Starting over would jump to the face's middle, its point for a pointer only just come onto it.
    fn keep_inference(&mut self, before: &AssemblyResult, cx: &mut Context<Self>) {
        let Some((key, occ, cands)) = self.infer.take() else { return };
        if self.drag.is_some() || self.pick_mode(cx) != Some(PickMode::Inference) {
            return;
        }
        let Some(was) = before.occurrences.get(occ) else { return };
        let Some(now) = self.result.occurrences.iter().position(|o| o.path == was.path && o.body == was.body) else { return };
        let o = &self.result.occurrences[now];
        let cands = if Arc::ptr_eq(&o.context, &was.context) { cands } else { inference_candidates(&o.context, Some(&o.body), &key.1, &self.units(cx)) };
        if cands.is_empty() {
            return;
        }
        if let Some(h) = self.hover.as_mut().filter(|h| h.occ == occ) {
            h.occ = now;
        }
        self.infer = Some((key, now, cands));
        self.update_inference(cx);
    }

    /// The shown mate whose glyph `pick` is while a mate dialog picks (the dialog's own takes its pick itself).
    fn mate_picked_through(&self, pick: Option<u32>, cx: &App) -> Option<MateId> {
        let Some(OverlayPick::Mate(i)) = self.overlay(pick) else { return None };
        let mate = *self.ui.overlay_mates.get(i)?;
        let own = self.mate.as_ref()?.dialog.read(cx).id == mate;
        (!own && self.pick_mode(cx).is_some()).then_some(mate)
    }

    /// The face straight under `at`, no edge near it: what a mate's glyph lets a pick through to (live
    /// hm0101-asm-mateunder: its symbol 2 px from an edge, the face taken).
    fn face_through_glyph(&self, at: DVec2, cx: &App) -> Option<AsmPickTarget> {
        self.raycast(at, &[], cx).map(|t| self.coplanar_tie(t, at, cx))
    }

    fn update_inference(&mut self, cx: &mut Context<Self>) -> bool {
        let awaiting = self.pick_mode(cx) == Some(PickMode::Inference);
        let old = self.infer_choice;
        if !awaiting {
            self.infer_choice = None;
            return old.is_some();
        }
        // The part a pick was just undone on: nothing until the pointer has left it (live 2023).
        // (Left for another part here; for the background in the hover's own handler.)
        if let (Some((spent, _)), Some(h)) = (self.ui.mate_spent, &self.hover) {
            if h.occ == spent {
                self.infer = None;
                self.infer_choice = None;
                return old.is_some();
            }
            self.ui.mate_spent = None;
        }
        // Shift (lock mate inference) keeps the current entity's points while
        // the cursor moves elsewhere; the nearest one is chosen.
        let locked = self.infer_locked && self.infer.is_some();
        let mut entered = false;
        if !locked {
            let Some(h) = self.hover.clone() else {
                // (Off it, so coming back is entering again.)
                self.infer = None;
                self.infer_choice = None;
                return old.is_some();
            };
            let key = (h.path.clone(), h.reference.clone());
            if self.infer.as_ref().is_none_or(|(k, occ, _)| *k != key || *occ != h.occ) {
                self.infer_vertex_glyph = noshape_model::assembly::inference::vertex_glyph(&h.reference, self.infer.as_ref().map(|((_, r), _, _)| (r, self.infer_vertex_glyph)));
                let units = self.units(cx);
                let o = self.result.occurrences.get(h.occ);
                let cands = o.map(|o| inference_candidates(&o.context, Some(&o.body), &h.reference, &units)).unwrap_or_default();
                self.infer_curved = matches!(h.reference, Reference::Face(_)) && o.is_some_and(|o| !noshape_model::assembly::standard::planar_face(&o.context, Some(&o.body), &h.reference));
                self.infer = Some((key, h.occ, cands));
                self.infer_choice = None;
                self.infer_entry = Some(self.viewport.read(cx).pointer_entry(self.pointer));
                entered = true;
            }
        }
        let Some((key, occ, cands)) = &self.infer else { return false };
        let Some(o) = self.result.occurrences.get(*occ) else { return false };
        let vp = self.viewport.read(cx);
        let first_move = self.infer_entry.as_mut().is_some_and(|e| e.holds(self.pointer, vp)) && !locked;
        let points = cands.iter().map(|p| (&p.reference, vp.project(o.transform.transform_point3(p.frame.origin)))).collect();
        self.infer_choice = noshape_model::assembly::inference::choose(&noshape_model::assembly::inference::OnScreen { on: &key.1, points }, self.pointer, first_move);
        // (Another entity with the same choice index changed too: Shift released by a move over the cylinder top,
        // qa FEEL-MC-ASM-SHIFT-RELEASE.)
        entered || old != self.infer_choice
    }

    fn update_capture(&mut self, cx: &mut Context<Self>) {
        // An open Section view dialog takes clicks for its fields (a press on
        // an instance armed a drag, so its faces never reached the dialog).
        let section_dialog = self.ui.section.as_ref().is_some_and(|s| s.dialog.is_some());
        let free = self.mate.is_none() && self.anim.is_none() && self.placing.is_none() && self.pick_mode(cx).is_none() && !self.show_mates_mode && self.ui.group.is_none() && self.ui.measure.is_none() && self.ui.interference.is_none() && self.replace_panel.is_none() && self.step_edit.is_none() && !section_dialog;
        // Snap mode: pressing on geometry starts a snap drag (a click still picks).
        let snapping = self.snap.is_some() && self.mate.is_none() && self.hover.is_some();
        // Live ("nav2 selection" (7)): with something selected a left-drag
        // from empty space moves the selection (no box).
        let selection_drag = free && !self.explode_edit && self.hover.is_none() && self.manip_hover.is_none() && self.hover_overlay.is_none() && !self.selected.is_empty();
        // A mate dialog's press on a part drags it too; one that doesn't drag is the dialog's pick (live
        // asm453-hud-commit-then-drag: the pin turns with Revolute 2 open); a Mate connector's too (hm1225-asm-mcdrag s10).
        let mate_drag = (self.mate.is_some() || self.mc.is_some()) && self.anim.is_none() && self.placing.is_none() && self.snap.is_none() && self.hover.is_some() && self.hover_overlay.is_none() && !self.explode_edit;
        // A mate glyph or connector over a part: a drag from there moves the part (live hm1224-asm-ctrlbox2 s23).
        self.glyph_over_part = free
            && !self.explode_edit
            && self.snap.is_none()
            && matches!(self.hover_overlay, Some(OverlayPick::Mate(_) | OverlayPick::Connector(_)))
            && self.raycast(self.viewport.read(cx).pointer_position(), &[], cx).is_some();
        let on_glyph = self.glyph_over_part;
        let capture = snapping || selection_drag || mate_drag || on_glyph || matches!(self.hover_overlay, Some(OverlayPick::Section(_))) || (free && (self.manip_hover.is_some() || (self.hover.is_some() && !self.explode_edit)));
        // A press on a part drags it before its hover arrived too (asm-drag-free-part).
        let below = (free && !self.explode_edit && self.snap.is_none()).then(|| self.built.as_ref().map(assembly_scene::overlay_base)).flatten();
        let probe = below.map(|_| self.capture_probe());
        self.viewport.update(cx, |vp, _| {
            vp.tool_captures_left = capture;
            // (Ctrl over a part: its context menu on the click, not a part drag: live sel-gestures-1122 asm-06.)
            vp.ctrl_boxes = selection_drag || on_glyph || (free && !self.explode_edit && self.hover.is_some() && self.manip_hover.is_none());
            vp.capture_picks_below = below;
            vp.capture_probe = probe;
        });
    }

    /// Connector chosen by a click in pick mode.
    fn chosen_connector(&mut self, pick: Option<u32>, cx: &mut Context<Self>) -> Option<MateConnectorRef> {
        let through = self.mate_picked_through(pick, cx).is_some();
        match self.overlay(pick).filter(|_| !through) {
            Some(OverlayPick::Origin) => return Some(MateConnectorRef::origin()),
            Some(OverlayPick::Connector(i)) => return self.overlay_connector_ref(i),
            Some(OverlayPick::Manip(_)) | Some(OverlayPick::Mate(_)) | Some(OverlayPick::Section(_)) => return None,
            None => {}
        }
        if self.pick_mode(cx) == Some(PickMode::Inference) && self.infer_locked {
            // Shift held: the locked entity's chosen point, wherever the click lands.
            self.update_inference(cx);
            return self.infer.as_ref().zip(self.infer_choice).and_then(|(((path, _), _, c), i)| c.get(i).map(|x| x.connector(path)));
        }
        let target = if through { self.face_through_glyph(self.pointer, cx) } else { self.pick(pick) }?;
        if self.pick_mode(cx) == Some(PickMode::Entity) {
            return Some(MateConnectorRef::on(target.path[0], target.path[1..].to_vec(), target.reference.clone()));
        }
        self.hover = Some(target.clone());
        self.update_inference(cx);
        let (path, c) = self.infer.as_ref().zip(self.infer_choice).and_then(|(((path, _), _, c), i)| c.get(i).map(|x| (path.clone(), x.connector(path))))?;
        (path == target.path).then_some(c)
    }

    /// Feed a picked connector to whatever is waiting for one.
    fn deliver_connector(&mut self, c: MateConnectorRef, window: &mut Window, cx: &mut Context<Self>) {
        // Mass and section properties' "Mate connector for reference frame".
        if self.mass_set_reference(c.clone(), cx) {
            return;
        }
        if let Some(dialog) = self.mate.as_ref().map(|s| s.dialog.clone())
            && dialog.read(cx).awaiting_pick()
        {
            if dialog.read(cx).picks_entities() && (c.connector.is_some() || c.instance == InstanceId::ORIGIN) {
                self.message = Some((false, "Geometry is not supported for tangent mate.".into()));
                return;
            }
            let is_new = self.mate.as_ref().is_some_and(|s| s.editing.is_none());
            dialog.update(cx, |d, cx| d.set_connector(c, cx));
            // Tangent's first entity passes the keyboard on to its second field (live asm-tangent-mate-pin-side).
            if dialog.read(cx).picks_entities() && !dialog.read(cx).connectors_complete() {
                self.ui.mate_field_focus = true;
            }
            // Both connectors picked: the heads-up checkmark appears at the cursor.
            if is_new && dialog.read(cx).connectors_complete() {
                // Default primary-axis alignment (`default_flip_primary`: the
                // moving instance keeps its orientation, a tie aligns; Onshape's
                // flip = !flip_primary). A Tangent stays unflipped.
                let units = self.units(cx);
                let (a, b) = { let d = dialog.read(cx); (d.field(0).cloned(), d.field(1).cloned()) };
                if let (Some(a), Some(b), MateType::Tangent) = (&a, &b, dialog.read(cx).mate_type) {
                    let mate = dialog.read(cx).id;
                    let inside = self.assembly(cx).is_some_and(|asm| self.result.tangent_lies_inside(asm, mate, a, b, &units));
                    dialog.update(cx, |d, cx| d.set_starts_inside(inside, cx));
                }
                if let (Some(a), Some(b)) = (a, b)
                    && dialog.read(cx).mate_type != MateType::Tangent
                    && let Some(agree) = noshape_ops::assembly::default_flip_primary(&self.result, &a, &b, &units)
                {
                    dialog.update(cx, |d, cx| d.set_flip(agree, cx));
                    if let Some(turn) = noshape_ops::assembly::default_reorient(&self.result, &a, &b, &units) {
                        dialog.update(cx, |d, cx| d.set_reorient(turn, cx));
                    }
                }
                let at = self.pointer;
                if let Some(s) = &mut self.mate {
                    s.hud = Some(at);
                }
            }
            return;
        }
        if let Some(m) = &mut self.mc
            && m.active
        {
            if c.connector.is_some() {
                self.message = Some((false, "Pick geometry or the origin for a mate connector.".into()));
                return;
            }
            let before = m.picks();
            m.picks_undo.push(before);
            m.picks_redo.clear();
            m.picked = true;
            match m.slot {
                0 => m.on = Some(c),
                s => m.extra[s - 1] = Some(c),
            }
            // Live (auto-advance, request 1650): each field takes one pick and passes the focus to the next shown
            // one (Between entity, the Realign axes); the last keeps it, a new pick replacing.
            let shown = [Some(0), m.between.then_some(1), m.realign.then_some(2), m.realign.then_some(3)];
            if m.no_advance != Some(m.slot)
                && let Some(next) = shown.into_iter().flatten().find(|s| *s > m.slot)
            {
                m.slot = next;
                // The next box takes the keyboard too (live asm-mate-connector-between-faces-ok s5, realign-edge s7).
                m.picked = false;
            }
            self.schedule_eval(window, cx);
            return;
        }
        if let Some(p) = &mut self.pattern
            && let Some(slot) = p.active
        {
            if slot == 2 {
                // Replicate: toggle a part (Match faces in parts) or an entity.
                let parts = self.pattern.as_ref().is_some_and(|p| self.replicate_scope(p, cx).takes_parts());
                let e = noshape_model::assembly::ScopeEntity { instance: c.instance, path: c.path.clone(), entity: (!parts).then(|| c.reference.clone()) };
                if let Some(p) = &mut self.pattern {
                    match p.scope_refs.iter().position(|x| *x == e) {
                        Some(i) => {
                            p.scope_refs.remove(i);
                        }
                        None => p.scope_refs.push(e),
                    }
                }
                // The pick takes the keyboard from the field (live asm-replicate-parts-block-ok s6).
                self.ui.keyboard_away = true;
                self.update_pattern_preview(cx);
                cx.notify();
                return;
            }
            // A linear pattern's direction on an edge runs along the edge (live).
            let c = if p.kind == PatternDialogKind::Linear { c.linear_direction() } else { c };
            // Picked in the graphics area: the keyboard leaves the dialog (live asm-linear-pattern-commit step 5).
            p.note_toggle();
            self.ui.keyboard_away = true;
            // Live (auto-advance, request 1650): Direction (≤1) moves the focus on to the second Direction when it
            // shows, filled or not; the last direction field keeps it (a new pick replaces).
            match slot {
                0 => {
                    p.axis = Some(c);
                    p.active = if p.second { Some(1) } else { Some(0) };
                }
                1 => {
                    p.axis2 = Some(c);
                    p.active = if p.third { Some(2) } else { Some(1) };
                }
                _ => {
                    p.axis3 = Some(c);
                    p.active = Some(2);
                }
            }
            // The preview at once (live workflows-1123 04 s5 / s9, 05 s5: the instances by 350-780 ms).
            self.update_pattern_preview(cx);
            return;
        }
        if self.snap.is_some() {
            self.snap_pick(c, cx);
        }
    }

    fn snap_pick(&mut self, c: MateConnectorRef, cx: &mut Context<Self>) {
        match self.snap.clone() {
            Some(None) => {
                if c.instance == InstanceId::ORIGIN {
                    self.message = Some((false, "Snap: first click a face or mate connector on the instance to move.".into()));
                    return;
                }
                self.snap = Some(Some(c));
                self.message = Some((false, "Snap: now click the target face or mate connector.".into()));
            }
            Some(Some(src)) => {
                if c.instance == src.instance && c.instance != InstanceId::ORIGIN {
                    self.message = Some((false, "Snap: pick the target on a different instance.".into()));
                    return;
                }
                self.perform_snap(src, c, cx);
                self.snap = Some(None);
            }
            None => {}
        }
    }

    /// Move the source connector's instance onto the target, frames aligned, and fasten them.
    fn perform_snap(&mut self, src: MateConnectorRef, dst: MateConnectorRef, cx: &mut Context<Self>) {
        let units = self.units(cx);
        let Some(mut next) = self.assembly(cx).cloned() else { return };
        // As the agent API's assembly_snap (noshape_ops::assembly::snap).
        if let Err(m) = noshape_ops::assembly::snap(&mut next, &self.result, src, dst, &units) {
            self.message = Some((m.contains("resolved"), m.into()));
            return;
        }
        self.edit(noshape_ops::assembly::SNAP_DESCRIPTION, cx, |a| *a = next);
        self.message = Some((false, "Snapped and fastened. Pick another pair, or press Shift+S to leave snap mode.".into()));
    }

    /// The number on the selection-count cursor (also shown over the navbar).
    pub fn selection_cursor_count(&self, cx: &App) -> usize {
        self.viewport.read(cx).selection_count
    }

    /// A click on a mate glyph selects the mate (highlighted in the list), or fills the relation dialog's next mate
    /// field; on a mate connector it selects the connector.
    fn click_mate_overlay(&mut self, o: OverlayPick, window: &mut Window, cx: &mut Context<Self>) {
        match o {
            OverlayPick::Mate(i) => {
                let id = self.ui.overlay_mates.get(i).copied();
                if let (Some(id), true) = (id, self.relation.is_some()) {
                    self.pick_relation_mate(id, cx);
                } else if let (Some(id), true) = (id, self.ui.cfg_mode.is_some()) {
                    self.configure_pick_mate(id, window, cx);
                } else {
                    self.selected_mate = id;
                    self.select_only(Vec::new());
                    self.ui.origin_selected = false;
                }
            }
            OverlayPick::Connector(i) => match self.overlay_connectors.get(i).cloned() {
                Some(OverlayConnector::Assembly(id)) => {
                    self.selected_mate = Some(id);
                    self.select_only(Vec::new());
                    self.ui.origin_selected = false;
                }
                // A part's connector: its entity, the move manipulator at its origin (live as2 mc-selected).
                Some(OverlayConnector::Part((path, reference))) => {
                    let Some(occ) = self.result.occurrences.iter().position(|o| o.path == path) else { return };
                    let at = self.connector_world_origin(i);
                    self.ui.entity_sel.clear();
                    self.select_only(Vec::new());
                    self.select_entity(AsmPickTarget { path, reference, kind: PickKind::Connector, occ, anchor: None });
                    if let (Some(at), [top]) = (at, &self.selected[..])
                        && let Some(p) = self.result.solved.placement(*top)
                    {
                        self.triad = Some((vec![*top], placement_to_frame(&p).inverse().mul(&Frame::new(at, glam::DQuat::IDENTITY))));
                    }
                }
                None => {}
            },
            _ => {}
        }
    }

    /// The mate connector reference of the `i`th pickable connector.
    pub(super) fn overlay_connector_ref(&self, i: usize) -> Option<MateConnectorRef> {
        match self.overlay_connectors.get(i)? {
            OverlayConnector::Assembly(id) => {
                let c = self.result.connectors.iter().find(|c| c.id == *id)?;
                Some(MateConnectorRef::assembly_connector(c.id, c.owner))
            }
            OverlayConnector::Part((path, reference)) => Some(MateConnectorRef::on(path[0], path[1..].to_vec(), reference.clone())),
        }
    }

    /// Where the `i`th pickable part connector's origin is now (world).
    fn connector_world_origin(&self, i: usize) -> Option<glam::DVec3> {
        let OverlayConnector::Part((path, reference)) = self.overlay_connectors.get(i)? else { return None };
        let o = self.result.occurrences.iter().find(|o| o.path == *path)?;
        let c = o.context.connectors.iter().find(|c| c.reference == *reference)?;
        Some(o.transform.transform_point3(c.origin))
    }

    /// The keyboard's modifiers changed: from the view's own listener, or the workspace's (gpui sends the event along the
    /// focused element's path only, and the focus may be outside the view while the pointer is in its graphics).
    pub fn modifiers_changed(&mut self, modifiers: Modifiers, cx: &mut Context<Self>) {
        // A Control tap cycles the dragged connector in snap mode
        // (Control on a Mac too: live's Control-only keys).
        let ctrl = modifiers.control;
        if ctrl && !self.ctrl_down {
            self.cycle_snap_source(cx);
        }
        self.ctrl_down = ctrl;
        // Shift (hold) locks mate inference to the hovered entity.
        if modifiers.shift != self.infer_locked {
            self.infer_locked = modifiers.shift;
            if self.update_inference(cx) || self.pick_mode(cx).is_some() {
                self.refresh_scene(false, cx);
            }
        }
    }

    fn on_viewport_event(&mut self, _: &Entity<Viewport>, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            ViewportEvent::Hover(id) => {
                // Shift as the keyboard has it now: a move's hover comes before its PointerMove (qa FEEL-MC-SHIFT-NEAREST-ASM:
                // held, the move onto another part took it; released, the lock stayed).
                self.infer_locked = window.modifiers().shift;
                if self.drag.as_ref().is_some_and(|d| d.started) {
                    return;
                }
                // Nothing under the pointer (it left the graphics): the click's still-pointer looks end.
                if id.is_none() && self.manip_click.take().is_some() {
                    self.refresh_scene(false, cx);
                }
                let through = self.mate_picked_through(*id, cx);
                let through_changed = std::mem::replace(&mut self.ui.mate_picked_through, through) != through;
                let overlay = self.overlay(*id).filter(|_| through.is_none());
                let manip = match overlay {
                    Some(OverlayPick::Manip(h)) => Some(h),
                    _ => None,
                };
                let ov = overlay.filter(|o| !matches!(o, OverlayPick::Manip(_)));
                let changed_overlay = manip != self.manip_hover || ov != self.hover_overlay;
                self.manip_hover = manip;
                self.hover_overlay = ov;
                let at = self.viewport.read(cx).pointer_position();
                let t = if through.is_some() { self.face_through_glyph(at, cx) } else if overlay.is_some() { None } else { self.pick(*id).map(|t| self.coplanar_tie(self.part_at_pixel(t, at, cx), at, cx)) };
                // A section cap under the pointer lights every cap of its plane; leaving the graphics keeps it.
                let cap = id.and_then(noshape_render::section_cap_of_pick).filter(|_| self.ui.section.as_ref().is_some_and(|s| !s.planes.is_empty()));
                let left = id.is_none() && !self.viewport.read(cx).pointer_inside();
                let cap_changed = !left && cap != self.ui.cap_hover;
                if cap_changed {
                    self.ui.cap_hover = cap;
                }
                let changed = cap_changed || changed_overlay || through_changed || t.as_ref().map(|t| (&t.path, &t.reference)) != self.hover.as_ref().map(|h| (&h.path, &h.reference));
                self.hover = t;
                if self.hover.is_some() {
                    noshape_render::perf::arm_frame_milestone_once("open: first hover lit");
                }
                // The pointer on the background (it moved since the undo: a rebuilt scene's empty pick isn't one)
                // ends the undone part's pause (live 2023): by a pick there, not a highlight a fast move cleared
                // before its pick (a 5 mm jump over the same part: UIP-ASM-FASTENED-FLAKY).
                let on_background = self.viewport.read(cx).pick_under_pointer() == Some(None);
                if self.hover.is_none() && overlay.is_none() && on_background && self.ui.mate_spent.is_some_and(|(_, at)| at != self.pointer) {
                    self.ui.mate_spent = None;
                }
                self.update_capture(cx);
                // (A move's hover can come before its PointerMove.)
                self.pointer = at;
                let inf = self.update_inference(cx);
                if changed || inf {
                    self.refresh_scene(false, cx);
                }
            }
            // (Along one edge the part drawn at the pointer changes too.)
            ViewportEvent::HoverMoved(id) => {
                if self.drag.is_some() || self.hover.is_none() || self.overlay(Some(*id)).is_some() {
                    return;
                }
                let at = self.viewport.read(cx).pointer_position();
                let Some(edge) = self.pick(Some(*id)).filter(|t| matches!(t.kind, PickKind::Edge | PickKind::Vertex)) else { return };
                let t = self.coplanar_tie(self.part_at_pixel(edge, at, cx), at, cx);
                if self.hover.as_ref().is_some_and(|h| h.path == t.path && h.reference == t.reference) {
                    return;
                }
                self.hover = Some(t);
                self.update_capture(cx);
                self.refresh_scene(false, cx);
            }
            ViewportEvent::PointerMove { position, modifiers } => {
                if self.ui.placed_at.is_some_and(|p| p != *position) {
                    self.ui.placed_at = None;
                    self.refresh_scene(false, cx);
                }
                self.pointer = *position;
                if self.manip_click.is_some_and(|(at, _)| at != *position) {
                    self.manip_click = None;
                    self.refresh_scene(false, cx);
                }
                // (Within one glyph it can come over a part or leave it.)
                if self.drag.is_none() && matches!(self.hover_overlay, Some(OverlayPick::Mate(_) | OverlayPick::Connector(_))) {
                    self.update_capture(cx);
                }
                // (And over another face.)
                if self.drag.is_none() && self.ui.mate_picked_through.is_some() && self.pick_mode(cx).is_some() {
                    let t = self.face_through_glyph(*position, cx);
                    if t.as_ref().map(|t| (&t.path, &t.reference)) != self.hover.as_ref().map(|h| (&h.path, &h.reference)) {
                        self.hover = t;
                        self.update_capture(cx);
                        self.refresh_scene(false, cx);
                    }
                }
                // A context menu's face only lasts while its menu is open.
                self.ui.menu_face = None;
                // Shift (hold) locks mate inference to the entity under the cursor.
                self.infer_locked = modifiers.shift;
                if self.placing.is_some() {
                    self.ui.place_moved = true;
                    if self.update_placing(cx) {
                        self.rebuild_scene(true, cx);
                    }
                } else if self.pick_mode(cx).is_some() && self.update_inference(cx) {
                    self.refresh_scene(false, cx);
                }
            }
            ViewportEvent::Click { pick, position, modifiers, .. } => {
                self.focus_from_viewport(window, cx);
                self.ui.select_other = None;
                self.ui.ctx_menu = None;
                self.ui.mini_toolbar = None;
                self.pointer = *position;
                self.manip_click = Some((*position, self.manipulator(cx)));
                // The keyboard leaves the Explode step dialog's field (live ex135-rotation s18).
                if let Some(s) = &mut self.step_edit {
                    s.focus = StepFocus::Away;
                }
                // The Mate connector dialog's too, whether the click picks anything or not (live hm1227-asm-mc-spline-far
                // s55: a spline's side, nothing picked).
                if let Some(m) = &mut self.mc {
                    m.picked = true;
                }
                // Clicking a triad handle selects it (its context menu needs that).
                let manip = match self.overlay(*pick) {
                    Some(OverlayPick::Manip(h)) => Some(h),
                    _ => None,
                };
                if manip.is_some() || self.ui.manip_selected.is_some() {
                    self.ui.manip_selected = manip;
                    self.refresh_scene(false, cx);
                    if manip.is_some() {
                        return;
                    }
                }
                if self.placing.is_some() {
                    // Only a click after the cursor moved over the viewport places
                    // (the click that chose the item in the Insert panel does not).
                    if self.placing_point.is_some() {
                        self.update_placing(cx);
                        self.finish_placing(true, window, cx);
                    }
                    return;
                }
                if self.std_auto_size_active() {
                    // Auto-size fastener: the clicked hole sizes the part.
                    if let Some(t) = self.pick(*pick) {
                        self.std_pick_hole(t, cx);
                    }
                    return;
                }
                if self.mass_face_picking() {
                    // Mass and section properties › Face: Faces to measure.
                    if let Some(t) = self.pick(*pick) {
                        self.mass_pick_face(t, cx);
                    }
                    return;
                }
                if self.step_edit.is_some() {
                    // Explode step dialog: picks go to its active field.
                    if let Some(t) = self.pick(*pick) {
                        self.step_edit_pick(t, cx);
                    }
                    return;
                }
                if self.ui.section.as_ref().is_some_and(|s| s.dialog.is_some()) {
                    // Section view dialog: picks go to its active field.
                    if let Some(t) = self.pick(*pick) {
                        self.section_pick(t, cx);
                    }
                    return;
                }
                if self.ui.measure.is_some() {
                    // Measure tool: clicked entities are measured.
                    if let Some(t) = self.pick(*pick) {
                        self.measure_pick(t, cx);
                    }
                } else if self.replace_panel.is_some() {
                    // Replace instance: clicking an instance adds or removes it.
                    if let Some(top) = self.pick(*pick).map(|t| t.path[0]) {
                        self.toggle_replace_instance(top, cx);
                    }
                } else if self.ui.interference.is_some() {
                    // Interference detection: clicking an instance adds or removes it.
                    if let Some(top) = self.pick(*pick).map(|t| t.path[0]) {
                        self.toggle_interference_instance(top, cx);
                    }
                } else if self.ui.group.is_some() {
                    // Group dialog: clicking an instance adds or removes it.
                    if let Some(top) = self.pick(*pick).map(|t| t.path[0]) {
                        self.toggle_group_member(top, cx);
                    }
                } else if self.ui.ps_in_context.is_some() {
                    // Origin of new Part Studio: the origin's or an assembly connector's glyph fills its field (live
                    // asm-create-part-studio-in-context-finished: the Origin picked, its row selected).
                    let picked = match self.overlay(*pick) {
                        Some(OverlayPick::Origin) => Some(behaviors::PsOrigin::Origin),
                        Some(OverlayPick::Connector(i)) => match self.overlay_connectors.get(i) {
                            Some(OverlayConnector::Assembly(id)) => Some(behaviors::PsOrigin::Connector(*id)),
                            _ => None,
                        },
                        _ => None,
                    };
                    if let Some(o) = picked {
                        self.ui.ps_in_context = Some(o);
                        cx.notify();
                    }
                } else if self.pick_mode(cx).is_some() {
                    let chosen = self.chosen_connector(*pick, cx);
                    // A pattern's refused pick still takes the keyboard from the field (live rp517-parts-pin s9).
                    if chosen.is_none() && self.pattern.is_some() {
                        self.ui.keyboard_away = true;
                        cx.notify();
                    }
                    if let Some(c) = chosen {
                        if let (Reference::Implicit { on, .. }, Some(((_, hovered @ Reference::Edge(_)), _, _))) = (&c.reference, &self.infer)
                            && **on != *hovered
                        {
                            self.ui.pick_on.push((c.clone(), hovered.clone()));
                        }
                        self.deliver_connector(c, window, cx);
                    }
                } else if let Some(o @ (OverlayPick::Mate(_) | OverlayPick::Connector(_))) = self.overlay(*pick) {
                    self.click_mate_overlay(o, window, cx);
                } else if self.overlay(*pick) == Some(OverlayPick::Origin) {
                    self.select_origin(false);
                } else {
                    let target = self.pick(*pick);
                    self.click_select(target, *position, modifiers.shift || modifiers.secondary(), window, cx);
                }
                self.refresh_scene(false, cx);
                cx.notify();
            }
            ViewportEvent::ToolDown { position, click_count, .. } => {
                self.glyph_press = (self.glyph_over_part && self.raycast(*position, &[], cx).is_some()).then_some(*click_count);
                self.manip_click = Some((*position, self.manipulator(cx)));
                // A drag leaves the mate dialog's field focused; its click takes the focus (live asm453-hud-commit-then-drag
                // s13 vs s4).
                let field = self.ui.mate_field_focus;
                self.focus_from_viewport(window, cx);
                self.ui.mate_field_focus = field && self.mate.is_some();
                // (The Explode step dialog's too: live ex135-rotation s18.)
                if let Some(s) = &mut self.step_edit {
                    s.focus = StepFocus::Away;
                }
                self.ui.ctx_menu = None;
                self.ui.mini_toolbar = None;
                // A press on a hovered mate glyph or connector is its click, never the face behind it (the viewport
                // sends tool events when the last hover was geometry: a press right after the glyph took the hover).
                if let Some(o @ (OverlayPick::Mate(_) | OverlayPick::Connector(_))) = self.hover_overlay
                    && self.glyph_press.is_none()
                    && self.placing.is_none()
                    && self.snap.is_none()
                    && self.pick_mode(cx).is_none()
                {
                    self.click_mate_overlay(o, window, cx);
                    self.refresh_scene(false, cx);
                    cx.notify();
                    return;
                }
                if self.start_section_drag(*position, cx) {
                    return;
                }
                // Dragging moves instances through the solver: the real evaluation's. A press on a part still
                // selects it on release (ToolDrag says to wait once it would drag).
                if self.ui.cached_view && (self.manip_hover.is_some() || self.placing.is_some()) {
                    self.say_waiting(cx);
                    return;
                }
                if self.start_manip_drag(*position, cx) {
                    return;
                }
                // An inserted instance being placed: its click places it
                // (snapped: with a Fastened mate, live 1704), not snap
                // mode's own drag of what is under the pointer.
                // (In snap mode the viewport sends tool events, no Click.)
                if self.placing.is_some() {
                    if self.snap.is_some() && self.placing_point.is_some() {
                        self.pointer = *position;
                        self.update_placing(cx);
                        self.finish_placing(true, window, cx);
                    }
                    return;
                }
                if self.snap.is_some() {
                    self.start_snap_drag(*position, cx);
                    return;
                }
                // (The ray below knows no triad.)
                if self.hover.is_none() && self.manipulator(cx).is_some() && self.viewport.read(cx).pick_under_pointer().is_none() {
                    self.press_unsure = Some(*position);
                    self.viewport.update(cx, |v, cx| v.pick_press(*position, cx));
                }
                // What is under the press, also before the pick buffer's hover caught up (a press right after the
                // pointer got there: asm-drag-free-part).
                let under = self.hover.clone().or_else(|| self.pick(self.viewport.read(cx).pick_under_pointer().flatten())).or_else(|| self.raycast_reach(*position, cx)).map(|t| self.coplanar_tie(self.part_at_pixel(t, *position, cx), *position, cx));
                // (Its click, when it doesn't drag, is on that too.)
                if self.hover.is_none() && self.glyph_press.is_none() {
                    self.hover = under.clone();
                }
                if under.is_none() && !self.selected.is_empty() && !self.explode_edit {
                    self.start_selection_drag(*position, cx);
                    return;
                }
                let Some(t) = under else { return };
                let top = t.path[0];
                let nested = self.dragged_alone(&t.path);
                let (origin, dir) = self.viewport.read(cx).ray(*position);
                let part = self.result.occurrences.iter().filter(|o| o.path.starts_with(&t.path)).filter_map(|o| o.world_bounds()).reduce(|(x, y), (a, b)| (x.min(a), y.max(b)));
                let center = part.or_else(|| self.result.instance_bounds(top)).map(|(a, b)| (a + b) * 0.5).unwrap_or(DVec3::ZERO);
                // Held where the pointer's ray crosses the screen-parallel plane through the part's centre, whatever was
                // pressed, and brought nearest the pointer on screen (live hinge-drag-anchor-1130: 18 drags on a Revolute
                // within 1.4°; Cylindrical: hm1226-cylhold, hm1226-drag16-asm-cyl80 within 0.8°; Pin slot: hm1227-asm-limturn):
                // its box's centre, not its mass's (hm1229-asm-held-ell), the pressed part's own in a
                // subassembly too, also a locked one (hm0101-asm-heldsub3, -heldlock).
                let grab = origin + dir * (center - origin).dot(dir);
                let ids = if nested.is_some() { vec![top] } else { self.dragged_with(top, cx) };
                self.drag = Some(self.free_drag(*position, top, grab, ids, nested, cx));
            }
            ViewportEvent::PressPick { position, pick } if self.press_unsure == Some(*position) => {
                self.press_unsure = None;
                let Some(OverlayPick::Manip(h)) = self.overlay(*pick) else { return };
                let pressed_at = self.drag.as_ref().map(|d| d.pressed_at);
                self.manip_hover = Some(h);
                self.hover = None;
                if self.start_manip_drag(*position, cx)
                    && let (Some(d), Some(at)) = (&mut self.drag, pressed_at)
                {
                    d.pressed_at = at;
                }
                self.refresh_scene(false, cx);
            }
            ViewportEvent::ToolDrag { .. } if self.press_unsure.is_some() => {}
            ViewportEvent::ToolDrag { position, .. } => {
                self.manip_click = None;
                if self.drag_section(*position, window.modifiers().shift, cx) {
                    return;
                }
                if let Some(s) = &self.snap_drag {
                    let choosing = s.face.is_some();
                    self.update_snap_drag(*position, cx);
                    // (With nothing to snap to, what its mates hold goes on as a plain drag, from the move after the one
                    // that chose the connector, the third: live hm0101-asm-snaprel.)
                    if self.drag.is_none() || choosing || self.snap_drag.as_ref().is_some_and(|s| !s.started || s.target.is_some()) {
                        return;
                    }
                }
                let Some(d) = &self.drag else { return };
                // Live drag-delay-1120: the first move past 2 px and 50 ms drags, taking the whole delta from the press.
                if !d.started && position.distance(d.press) > 2.0 && d.pressed_at.elapsed() > std::time::Duration::from_millis(50) {
                    if self.ui.cached_view {
                        self.drag = None;
                        self.say_waiting(cx);
                        return;
                    }
                    let (top, explode, free) = (d.top, d.explode, d.handle.is_none());
                    self.drag.as_mut().unwrap().started = true;
                    if free {
                        self.ui.after_triad_drag = None;
                    } else {
                        self.manip_value = None;
                    }
                    // A fixed instance does not move (live 562: no-drop cursor and
                    // the fix glyph, no message).
                    if !explode && self.assembly(cx).and_then(|a| a.instance(top)).is_some_and(|i| i.fixed) {
                        self.ui.fixed_drag = Some(*position);
                        self.ui.ground = self.ground_glyph_at(*position, cx);
                        // Nothing stays pre-highlighted while dragging it (live 562).
                        self.hover = None;
                        self.refresh_scene(false, cx);
                    }
                }
                let Some(d) = &self.drag else { return };
                if !d.started {
                    return;
                }
                if self.ui.fixed_drag.is_some() {
                    self.ui.fixed_drag = Some(*position);
                    cx.notify();
                }
                let (origin, dir) = self.viewport.read(cx).ray(*position);
                match d.handle {
                    Some(ManipHandle::Ring(_)) => {
                        let (center, axis, v0) = (d.plane_point, d.plane_normal, d.ring_v0);
                        let Some(v) = self.ring_vector(*position, center, axis, cx) else { return };
                        let angle = v0.cross(v).dot(axis).atan2(v0.dot(v));
                        let radius_px = self.viewport.read(cx).project(center).map_or(0.0, |c| c.distance(*position));
                        let angle = triad_ring_value((d.base + angle) % std::f64::consts::TAU, radius_px, window.modifiers().shift);
                        let d = self.drag.as_mut().unwrap();
                        d.value = angle;
                        d.pending = Some(DVec3::ZERO);
                        self.show_drag_value(window, cx);
                    }
                    Some(ManipHandle::Axis(_)) => {
                        let axis = d.plane_normal;
                        // Closest point on the axis line to the cursor ray, from where the arrow was grabbed.
                        let Some(s) = axis_param(d.plane_point, axis, origin, dir) else { return };
                        let mut s = s - (d.grab0 - d.plane_point).dot(axis);
                        if d.explode {
                            s = explode_drag_round(s, &self.units(cx));
                        } else {
                            s = triad_arrow_value(s, self.arrow_snap_step(d.plane_point, axis, cx), window.modifiers().shift);
                        }
                        let p = d.plane_point + axis * s;
                        let d = self.drag.as_mut().unwrap();
                        d.value = d.base + s;
                        d.pending = Some(p);
                        self.show_drag_value(window, cx);
                    }
                    Some(ManipHandle::Plane(_)) => {
                        let (pp, n, g0) = (d.plane_point, d.plane_normal, d.grab0);
                        let Some(hit) = self.ray_plane(*position, pp, n, cx) else { return };
                        let d = self.drag.as_mut().unwrap();
                        d.offset = hit - g0;
                        d.pending = Some(pp + d.offset);
                    }
                    Some(ManipHandle::Center) => {
                        self.move_ball(*position, cx);
                        return;
                    }
                    None => {
                        let denom = dir.dot(d.plane_normal);
                        if denom.abs() < 1e-9 {
                            return;
                        }
                        let t = (d.plane_point - origin).dot(d.plane_normal) / denom;
                        self.drag.as_mut().unwrap().pending = Some(origin + dir * t);
                    }
                }
                if self.drag.as_ref().is_some_and(|d| d.explode) {
                    self.update_explode_preview(cx);
                } else if !self.drag.as_ref().is_some_and(|d| d.busy) {
                    self.run_drag_solve(window, cx);
                }
            }
            ViewportEvent::ToolUp { modifiers, .. } => {
                self.press_unsure = None;
                if self.end_section_drag(window, cx) {
                    return;
                }
                // The no-drop cursor goes with the release (live icons2 10-23 (b), asm-fixed-drag-1118).
                if self.ui.fixed_drag.take().is_some() {
                    self.ui.ground = None;
                    self.refresh_scene(false, cx);
                    cx.notify();
                }
                if let Some(s) = &self.snap_drag {
                    if !s.started || s.target.is_some() || self.drag.as_ref().is_none_or(|d| !d.started) {
                        self.drag = None;
                        self.finish_snap_drag(window, cx);
                        return;
                    }
                    self.snap_drag = None;
                    self.snap = Some(None);
                    self.rebuild_scene(true, cx);
                }
                let glyph = self.glyph_press.take();
                let Some(d) = self.drag.take() else { return };
                if let (false, Some(h)) = (d.started, d.handle) {
                    // A click on a triad handle selects it (right-click it for its menu).
                    self.ui.manip_selected = Some(h);
                    self.refresh_scene(false, cx);
                    // (The value box keeps the keyboard: live hm1224-asm-triaddrag s20.)
                    self.refocus_manip_value(window, cx);
                    cx.notify();
                    return;
                }
                if d.handle == Some(ManipHandle::Center) {
                    // The manipulator keeps its new frame relative to the part.
                    if d.started
                        && let Some(f) = d.triad_preview
                        && let Some(p) = self.result.solved.placement(d.ids[0])
                    {
                        let shown = self.exploded_move(d.ids[0]).unwrap_or_default().mul(&placement_to_frame(&p));
                        self.triad = Some((d.ids.clone(), shown.inverse().mul(&f)));
                        self.ui.after_triad_drag = Some((AfterTriadDrag::FirstClick, self.selected.clone()));
                    }
                    self.refresh_scene(false, cx);
                    cx.notify();
                    return;
                }
                if d.started && !d.explode && (d.busy || d.pending.is_some()) {
                    // The last pointer position's solve still to land: the move is made then.
                    let solve = !d.busy;
                    self.drag = Some(DragState { released: true, ..d });
                    if solve {
                        self.run_drag_solve(window, cx);
                    }
                    return;
                }
                if d.started {
                    self.finish_drag(d, window, cx);
                } else if d.handle.is_none() && (self.mate.is_some() || self.mc.is_some() || glyph.is_some()) {
                    // (Through the viewport's click: its pick may not be back yet.)
                    let (at, m) = (d.press, *modifiers);
                    self.viewport.update(cx, |vp, cx| vp.click_at(at, m, glyph.unwrap_or(1), cx));
                    return;
                } else if d.handle.is_none() {
                    // A press on geometry that didn't drag: a click.
                    let t = self.hover.clone();
                    self.click_select(t, d.press, modifiers.shift || modifiers.secondary(), window, cx);
                    self.refresh_scene(false, cx);
                }
                cx.notify();
            }
            ViewportEvent::BoxSelect { ids, modifiers, crossing, rect } => {
                // Live ("nav2 selection" (7), 10-25; ui-asmbox 10-26): a box
                // (with nothing selected; otherwise the drag moves the
                // selection) selects whole part occurrences: a crossing box
                // those it touches, a window only those wholly inside it.
                if self.pick_mode(cx).is_some() || self.placing.is_some() {
                    return;
                }
                // Live (sel-gestures-1122): Shift adds, Ctrl (Cmd) removes what the box takes.
                let remove = modifiers.control || modifiers.platform;
                if !(modifiers.shift || remove) {
                    self.clear_selection();
                }
                let mut occurrences: Vec<InstanceId> = ids.iter().filter_map(|id| self.pick(Some(*id))).map(|t| t.path[0]).collect();
                if !*crossing {
                    let (lo, hi) = (rect.0.min(rect.1), rect.0.max(rect.1));
                    let vp = self.viewport.read(cx);
                    let inside = |top: InstanceId| {
                        self.result.occurrences.iter().filter(|o| o.top() == top && !o.hidden).all(|o| {
                            o.mesh.positions.iter().all(|p| {
                                let w = o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
                                vp.project(w).is_some_and(|s| s.x >= lo.x && s.x <= hi.x && s.y >= lo.y && s.y <= hi.y)
                            })
                        })
                    };
                    occurrences.retain(|o| inside(*o));
                }
                for o in occurrences {
                    if remove {
                        // Only a part comes off: a selected face or edge of it stays (live hm1224-asm-box3 s116, s122,
                        // hm1224-asm-ctrlbox2), with its instance.
                        let entities = &self.ui.entity_sel;
                        self.selected.retain(|x| *x != o || entities.iter().any(|(p, _)| p[0] == o));
                    } else if !self.selected.contains(&o) {
                        self.selected.push(o);
                    }
                }
                // (A selected mate or mate connector stays under a Ctrl box, live hm1224-asm-ctrlbox2.)
                if !remove {
                    self.selected_mate = None;
                }
                self.ui.scroll_to_selection = true;
                if self.triad.as_ref().is_some_and(|(ids, _)| *ids != self.selected) {
                    self.triad = None;
                }
                self.refresh_scene(false, cx);
                cx.notify();
            }
            // A box zoomed ends the zoom-window mode and its prompt.
            ViewportEvent::CameraChanged if !self.viewport.read(cx).zoom_window => {
                if self.end_zoom_window_prompt() {
                    cx.notify();
                }
            }
            ViewportEvent::ContextMenu { pick, position } => {
                // (While a mate dialog picks, its glyph lets this through too.)
                let through = self.mate_picked_through(*pick, cx).is_some();
                if let Some(OverlayPick::Mate(i)) = self.overlay(*pick)
                    && !through
                    && let Some(id) = self.ui.overlay_mates.get(i).copied()
                {
                    // Mate indicator context menu (Edit, Animate...).
                    self.selected_mate = Some(id);
                    self.select_only(Vec::new());
                    self.open_mate_menu(id, *position, window, cx);
                    return;
                }
                // Live (skb-move-origin-menu-graphics.png, behaviours "skb
                // (10-24) section base snap + move to origin" (2)): an instance,
                // selected or not, gets the instance menu; empty space the
                // general menu. The selected instance's triad or face: its menu
                // with Move to origin first (live ~14029, ~4632; ASM-TRIAD-MENU).
                let under = if through { self.face_through_glyph(self.viewport.read(cx).pointer_position(), cx) } else { self.pick(*pick) };
                self.ui.menu_face = under.clone().filter(|t| t.kind == PickKind::Face);
                // The menu's face items (View normal to, Select other…) read what is under the pointer: the click's own
                // pick, as a quick right-click can come before the hover caught up (asm-section-view-edit).
                let picked = under.as_ref().map(|t| t.path[0]);
                if under.is_some() {
                    self.hover = under;
                }
                let handle = match self.overlay(*pick) {
                    Some(OverlayPick::Manip(h)) => Some(h),
                    _ => None,
                };
                // On the triad: the face under it (live asm-triad-rotate-90-undo: a ring over a face has View normal to).
                if handle.is_some() {
                    self.hover = self.raycast(self.pointer, &[], cx).filter(|t| t.kind == PickKind::Face);
                }
                let top = if handle.is_some() { self.selected.first().copied() } else { picked };
                // The triad shows for a list selection too (at its bounds
                // centre, ASM-TRIAD-MENU reopened), not only a placed one.
                // Live (audit 1943 (5)): a handle's own items come first
                // (the selected instance's face: the centre's).
                let selected = self.manipulator(cx).is_some() && top.is_some_and(|t| self.selected.contains(&t));
                self.ui.menu_handle = selected.then(|| handle.unwrap_or(ManipHandle::Center));
                self.open_graphics_menu(top, *position, window, cx);
                cx.notify();
            }
            _ => {}
        }
    }

    /// Unit vector from a ring center toward the cursor, in the ring plane.
    fn ring_vector(&self, position: DVec2, center: DVec3, axis: DVec3, cx: &App) -> Option<DVec3> {
        let (o, d) = self.viewport.read(cx).ray(position);
        let den = d.dot(axis);
        let p = if den.abs() > 1e-6 {
            o + d * ((center - o).dot(axis) / den)
        } else {
            // Edge-on ring: closest point of the ray to the center.
            o + d * (center - o).dot(d)
        };
        let v = (p - center) - axis * (p - center).dot(axis);
        (v.length() > 1e-12).then(|| v.normalize())
    }

    /// Rigid motion of a manipulator drag: translation along the axis by
    /// `value`, rotation by `value` about it through the triad center, or
    /// translation by `offset` in a plane.
    fn manip_motion(handle: ManipHandle, axis: DVec3, center: DVec3, value: f64, offset: DVec3) -> Frame {
        match handle {
            ManipHandle::Axis(_) => Frame::new(axis * value, glam::DQuat::IDENTITY),
            ManipHandle::Ring(_) => {
                let r = glam::DQuat::from_axis_angle(axis.normalize(), value);
                Frame::new(center - r * center, r)
            }
            ManipHandle::Plane(_) => Frame::new(offset, glam::DQuat::IDENTITY),
            ManipHandle::Center => Frame::default(),
        }
    }

    /// Start placements moved by a rigid motion.
    fn moved_placements(m: &Frame, start: &HashMap<InstanceId, Placement>) -> Vec<(InstanceId, Placement)> {
        start.iter().map(|(id, p)| (*id, frame_to_placement(&m.mul(&placement_to_frame(p))))).collect()
    }

    fn manip_targets_for(handle: ManipHandle, axis: DVec3, center: DVec3, value: f64, start: &HashMap<InstanceId, Placement>) -> Vec<(InstanceId, Placement)> {
        Self::moved_placements(&Self::manip_motion(handle, axis, center, value, DVec3::ZERO), start)
    }

    /// The selected instances a drag moves.
    fn selected_free(&self, cx: &App) -> Vec<InstanceId> {
        let Some(asm) = self.assembly(cx) else { return Vec::new() };
        self.selected.iter().copied().filter(|id| asm.instance(*id).is_some_and(|i| !i.fixed && !i.suppressed && !i.hidden)).collect()
    }

    /// The part of a flexible subassembly that a press on `path` drags on its own (Onshape).
    fn dragged_alone(&self, path: &[InstanceId]) -> Option<Vec<InstanceId>> {
        (2..=path.len()).rev().map(|n| path[..n].to_vec()).find(|p| self.result.prepared.is_flexible_child(p))
    }

    /// A drag in the plane of the screen of `ids`, or of the flexible subassembly's part `nested`, by the world point
    /// `grab` of `top`.
    fn free_drag(&self, position: DVec2, top: InstanceId, grab: DVec3, ids: Vec<InstanceId>, nested: Option<Vec<InstanceId>>, cx: &App) -> DragState {
        let pose = match &nested {
            Some(k) => self.result.solved.nested_world(k).unwrap_or_default(),
            None => self.result.solved.placement(top).map(|p| placement_to_frame(&p)).unwrap_or_default(),
        };
        let start = if ids != [top] { ids.iter().filter_map(|id| self.result.solved.placement(*id).map(|p| (*id, p))).collect() } else { HashMap::new() };
        DragState {
            top: ids[0],
            press: position,
            pressed_at: std::time::Instant::now(),
            started: false,
            local: pose.inverse().transform_point(grab),
            plane_point: grab,
            plane_normal: self.viewport.read(cx).camera.forward(),
            pending: None,
            busy: false,
            handle: None,
            ids,
            start,
            ring_v0: DVec3::ZERO,
            value: 0.0,
            base: 0.0,
            grab0: grab,
            offset: DVec3::ZERO,
            triad_preview: None,
            ball_snap: None,
            ball_at: None,
            explode: false,
            nested,
            solved: None,
            origin: self.result.solved.placements.iter().cloned().collect(),
            landed: true,
            released: false,
            no_box: false,
            moved: false,
        }
    }

    /// The instances a drag of `top` moves by the same move: `top` and the other selected ones, `top` selected or not; a
    /// fixed one stays, also when it is the one dragged (live hm1224-asm-multidrag2, -3, -4).
    fn dragged_with(&self, top: InstanceId, cx: &App) -> Vec<InstanceId> {
        let others: Vec<InstanceId> = self.selected_free(cx).into_iter().filter(|id| *id != top).collect();
        let fixed = self.assembly(cx).and_then(|a| a.instance(top)).is_none_or(|i| i.fixed);
        std::iter::once(top).filter(|_| !fixed || others.is_empty()).chain(others.iter().copied()).collect()
    }

    /// A press on the lit triad handle takes it.
    fn start_manip_drag(&mut self, position: DVec2, cx: &mut Context<Self>) -> bool {
        let (Some(h), Some(f)) = (self.manip_hover, self.manipulator(cx)) else { return false };
        let ids = self.manip_targets(cx);
        let top = ids[0];
        let axes = [f.x(), f.y(), f.z()];
        let axis = match h {
            ManipHandle::Axis(k) | ManipHandle::Plane(k) => axes[k],
            ManipHandle::Ring(k) => axes[ManipHandle::ring_axis(k)],
            ManipHandle::Center => self.viewport.read(cx).camera.forward(),
        };
        let pose = self.result.solved.placement(top).map(|p| placement_to_frame(&p)).unwrap_or_default();
        let local = pose.inverse().transform_point(f.origin);
        let (start, base) = self.triad_drag_goes_on(h, axis, &ids).unwrap_or_else(|| (ids.iter().filter_map(|id| self.result.solved.placement(*id).map(|p| (*id, p))).collect(), 0.0));
        let ring_v0 = if matches!(h, ManipHandle::Ring(_)) { self.ring_vector(position, f.origin, axis, cx).unwrap_or(DVec3::X) } else { DVec3::ZERO };
        // An arrow keeps its grab point on the axis (live manip-feel-1118 m9: the first update reads 0 mm).
        let grab0 = match h {
            ManipHandle::Plane(_) | ManipHandle::Center => self.ray_plane(position, f.origin, axis, cx).unwrap_or(f.origin),
            ManipHandle::Axis(_) => {
                let (o, dir) = self.viewport.read(cx).ray(position);
                f.origin + axis * axis_param(f.origin, axis, o, dir).unwrap_or(0.0)
            }
            ManipHandle::Ring(_) => DVec3::ZERO,
        };
        // (Else the box goes when the drag starts: a click on the triad leaves it, live hm1224-asm-triaddrag s20.)
        if self.explode_edit {
            self.manip_value = None;
        }
        self.drag = Some(DragState {
            top,
            press: position,
            pressed_at: std::time::Instant::now(),
            started: false,
            local,
            plane_point: f.origin,
            plane_normal: axis,
            pending: None,
            busy: false,
            handle: Some(h),
            ids,
            start,
            ring_v0,
            value: base,
            base,
            grab0,
            offset: DVec3::ZERO,
            triad_preview: None,
            ball_snap: None,
            ball_at: None,
            explode: self.explode_edit,
            nested: None,
            solved: None,
            origin: self.result.solved.placements.iter().cloned().collect(),
            landed: true,
            released: false,
            no_box: false,
            moved: false,
        });
        true
    }

    /// A left-drag from empty space with something selected (live "nav2
    /// selection" (7): Part 1 <1> moved with the pointer): the selected
    /// instances that can move follow the pointer in the view plane through
    /// their bounds' centre; a fixed one shows the no-drop cursor.
    fn start_selection_drag(&mut self, position: DVec2, cx: &mut Context<Self>) {
        let ids = self.selected_free(cx);
        let mut bb: Option<(DVec3, DVec3)> = None;
        for id in if ids.is_empty() { &self.selected } else { &ids } {
            if let Some((a, b)) = self.result.instance_bounds(*id) {
                bb = Some(bb.map(|(x, y)| (x.min(a), y.max(b))).unwrap_or((a, b)));
            }
        }
        let center = bb.map(|(a, b)| (a + b) * 0.5).unwrap_or(DVec3::ZERO);
        let normal = self.viewport.read(cx).camera.forward();
        let grab = self.ray_plane(position, center, normal, cx).unwrap_or(center);
        let start: HashMap<InstanceId, Placement> = ids.iter().filter_map(|id| self.result.solved.placement(*id).map(|p| (*id, p))).collect();
        self.drag = Some(DragState {
            top: ids.first().copied().unwrap_or(self.selected[0]),
            press: position,
            pressed_at: std::time::Instant::now(),
            started: false,
            local: DVec3::ZERO,
            plane_point: grab,
            plane_normal: normal,
            pending: None,
            busy: false,
            handle: None,
            ids,
            start,
            ring_v0: DVec3::ZERO,
            value: 0.0,
            base: 0.0,
            grab0: grab,
            offset: DVec3::ZERO,
            triad_preview: None,
            ball_snap: None,
            ball_at: None,
            explode: false,
            nested: None,
            solved: None,
            origin: self.result.solved.placements.iter().cloned().collect(),
            landed: true,
            released: false,
            no_box: false,
            moved: false,
        });
    }

    /// Cursor ray hit on a plane.
    fn ray_plane(&self, position: DVec2, point: DVec3, normal: DVec3, cx: &App) -> Option<DVec3> {
        let (o, d) = self.viewport.read(cx).ray(position);
        let den = d.dot(normal);
        if den.abs() < 1e-9 {
            return None;
        }
        Some(o + d * ((point - o).dot(normal) / den))
    }

    fn update_explode_preview(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.drag else { return };
        let step = match d.handle {
            Some(ManipHandle::Axis(_)) => ExplodeStep::translate(d.ids.clone(), (d.plane_normal * d.value).into()),
            Some(ManipHandle::Ring(_)) => ExplodeStep::rotate(d.ids.clone(), d.plane_normal.into(), d.value, d.plane_point.into()),
            Some(ManipHandle::Plane(_)) => ExplodeStep::translate(d.ids.clone(), d.offset.into()),
            Some(ManipHandle::Center) | None => return,
        };
        self.explode_preview = Some(step);
        self.reapply_display(cx);
    }

    /// A click in the graphics area outside dialogs (live behaviours
    /// "Assembly selection model"): a double click clears the selection;
    /// clicks on faces, edges and vertices select them (additive), their
    /// instances' rows too; an empty click clears.
    pub(super) fn click_select(&mut self, target: Option<AsmPickTarget>, position: DVec2, additive: bool, window: &mut Window, cx: &mut Context<Self>) {
        // A pattern's pick in the graphics area (Instances or Direction): the keyboard leaves the dialog (live
        // asm-linear-pattern-commit steps 3 and 5).
        if self.pattern.is_some() {
            self.ui.keyboard_away = true;
        }
        self.ui.root_selected = false;
        let now = std::time::Instant::now();
        let double = self.ui.last_click.is_some_and(|(t, p)| now.duration_since(t) < std::time::Duration::from_millis(500) && (p - position).length() < 4.0);
        self.ui.last_click = Some((now, position));
        if !double && !additive && self.kept_after_triad_drag(target.as_ref()) {
            self.refocus_manip_value(window, cx);
            return;
        }
        if double {
            self.clear_selection();
        } else {
            // A pattern's Instances field takes the whole instance (live 63: Part 2 <1> lit whole, an INSTANCE selected).
            // So does a click while an exploded view is being edited (live workflow 24 s03: an INSTANCE, the part lit
            // whole).
            let instances_field = self.pattern.as_ref().is_some_and(|p| p.active.is_none()) || (self.explode_edit && self.step_edit.is_none());
            match target {
                Some(t) if instances_field => self.select_target(Some(t), true, true, cx),
                // Live (sel-gestures-1122): a click, plain or with Shift, on a selected face or instance keeps it.
                Some(t) if matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex) => self.select_entity(t),
                // Mass properties shows the selection as its chips; an empty
                // click keeps a dialog's chips (live qa5 pass 7).
                None if self.ui.mass.is_some() => {}
                // Editing an exploded view, an empty click keeps the selection (live asm-hover-combined-1126 (7)).
                None if self.explode_edit => {}
                None if !additive => {
                    // A selected mate connector stays (live hm1224-asm-ctrlbox2: clicked by its row; a mate goes).
                    let connector = self.selected_connector();
                    self.clear_selection();
                    self.selected_mate = connector;
                }
                target => self.select_target(target, additive, false, cx),
            }
            self.triad_at_click(position, cx);
        }
        noshape_render::perf::arm_frame_milestone(noshape_render::perf::CLICK_DRAWN);
        self.ui.scroll_to_selection = true;
    }

    /// Whether a plain click on `target` changes nothing because the triad was dragged last: the selection, the triad and
    /// its value box stay (live hm1224-asm-triaddrag s17, s20, s129, hm1224-asm-triad2 s21).
    fn kept_after_triad_drag(&mut self, target: Option<&AsmPickTarget>) -> bool {
        let Some((after, selected)) = self.ui.after_triad_drag.take() else { return false };
        if selected != self.selected {
            return false;
        }
        let next = match (after, target) {
            (AfterTriadDrag::FirstClick, _) => return target.is_none(),
            (after, Some(t)) if self.ui.entity_sel.iter().any(|(p, r)| *p == t.path && *r == t.reference) => after,
            (AfterTriadDrag::Settled, None) => AfterTriadDrag::Clicked,
            // Another part's face, the value box open (live hm1224-asm-triad4).
            (AfterTriadDrag::Settled, Some(_)) if self.manip_value.is_some() => AfterTriadDrag::Clicked,
            _ => return false,
        };
        self.ui.after_triad_drag = Some((next, selected));
        true
    }

    /// A face, edge or vertex clicked: added to the selection (a selected one
    /// stays); its instance's row is selected while it has selected entities.
    pub(super) fn select_entity(&mut self, t: AsmPickTarget) {
        // A mate connector's row stays selected beside it (live msa436-mate-connector-face s12: FEATURE, then FACE).
        if !(self.selected_connector().is_some() && matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex)) {
            self.selected_mate = None;
        }
        self.manip_value = None;
        self.ui.after_triad_drag = None;
        let key = (t.path.clone(), t.reference.clone());
        if !self.ui.entity_sel.contains(&key) {
            self.ui.entity_sel.push(key);
        }
        let top = t.path[0];
        if self.ui.entity_sel.iter().any(|(p, _)| p[0] == top) {
            if !self.selected.contains(&top) {
                self.selected.push(top);
            }
        } else {
            self.selected.retain(|x| *x != top);
        }
        self.update_entity_measure();
        if self.triad.as_ref().is_some_and(|(ids, _)| *ids != self.selected) {
            self.triad = None;
        }
        self.ui.manip_selected = None;
    }

    /// The assembly origin selected beside the entities (as a face's click); `replace` (its row clicked plainly) clears
    /// the rest first, `toggle` (its row with Shift or Ctrl) takes a selected origin out.
    pub(crate) fn select_origin(&mut self, replace: bool) {
        if replace {
            self.clear_selection();
        }
        self.ui.root_selected = false;
        self.selected_mate = None;
        self.ui.origin_selected = true;
    }

    /// The selected row's mate connector.
    fn selected_connector(&self) -> Option<MateId> {
        self.selected_mate.filter(|id| self.result.connectors.iter().any(|c| c.id == *id))
    }

    /// These instances selected in place of the others and of what the BOM table's rows count.
    pub(super) fn select_only(&mut self, ids: Vec<InstanceId>) {
        self.selected = ids;
        self.ui.bom_rows.clear();
    }

    /// Clear the instance and entity selection.
    pub(crate) fn clear_selection(&mut self) {
        self.ui.origin_selected = false;
        self.select_only(Vec::new());
        self.ui.range_patterns.clear();
        self.selected_mate = None;
        self.ui.more_mates.clear();
        self.ui.entity_sel.clear();
        self.update_entity_measure();
        self.triad = None;
        self.ui.after_triad_drag = None;
        self.ui.manip_selected = None;
        self.ui.inserted_selection.clear();
    }

    /// The bottom-right readout's measurements of the selected entities.
    /// (Cheap: render starts the measurement off the UI thread, `ensure_entity_measure`.)
    fn update_entity_measure(&mut self) {
        self.ui.entity_measure.clear();
        self.ui.entity_measure_for = None;
        self.ui.entity_measure_task = None;
    }

    fn select_target(&mut self, target: Option<AsmPickTarget>, additive: bool, toggle: bool, _cx: &mut Context<Self>) {
        self.selected_mate = None;
        self.manip_value = None;
        self.ui.after_triad_drag = None;
        match target {
            Some(t) => {
                let top = t.path[0];
                if additive {
                    if let Some(i) = self.selected.iter().position(|x| *x == top) {
                        if toggle {
                            self.selected.remove(i);
                        }
                    } else {
                        self.selected.push(top);
                    }
                } else {
                    self.select_only(vec![top]);
                    self.ui.origin_selected = false;
                }
            }
            None if !additive => {
                self.select_only(Vec::new());
            }
            None => {}
        }
        // A repositioned manipulator belongs to its instances until they are deselected.
        if self.triad.as_ref().is_some_and(|(ids, _)| *ids != self.selected) {
            self.triad = None;
        }
        self.ui.manip_selected = None;
    }

    /// Onshape shows the triad at the point where a single instance was
    /// clicked, along the part's own axes (live hm1224-asm-triaddrag s104).
    fn triad_at_click(&mut self, position: DVec2, cx: &App) {
        let [top] = self.selected[..] else { return };
        let (Some(hit), Some(p)) = (self.ray_hit(position, |path| path[0] == top, cx), self.result.solved.placement(top)) else { return };
        let shown = self.exploded_move(top).unwrap_or_default().mul(&placement_to_frame(&p));
        self.triad = Some((vec![top], Frame::new(shown.inverse().transform_point(hit), glam::DQuat::IDENTITY)));
    }

    /// Where the pointer's ray first meets the shown occurrences whose path passes `keep` (world).
    fn ray_hit(&self, position: DVec2, keep: impl Fn(&[InstanceId]) -> bool, cx: &App) -> Option<DVec3> {
        self.ray_meets(position, |occ| keep(&occ.path) && !occ.hidden, cx)
    }

    /// The hidden instances whose parts the pointer's ray meets.
    fn hidden_under_pointer(&self, cx: &App) -> Vec<InstanceId> {
        if !self.viewport.read(cx).pointer_inside() {
            return Vec::new();
        }
        let hidden = self.assembly(cx).map_or_else(Vec::new, |a| a.instances.iter().filter(|i| i.hidden).map(|i| i.id).collect());
        hidden.into_iter().filter(|id| self.ray_meets(self.pointer, |occ| occ.top() == *id, cx).is_some()).collect()
    }

    fn ray_meets(&self, position: DVec2, keep: impl Fn(&PartOccurrence) -> bool, cx: &App) -> Option<DVec3> {
        let (o, d) = self.viewport.read(cx).ray(position);
        let mut best: Option<f64> = None;
        for occ in self.result.occurrences.iter().filter(|occ| keep(occ)) {
            let inv = occ.transform.inverse();
            let (lo, ld) = (inv.transform_point3(o), inv.transform_vector3(d));
            let m = &occ.mesh;
            let pos = |i: u32| m.positions.get(i as usize).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).unwrap_or_default();
            for t in m.indices.as_chunks::<3>().0 {
                if let Some(tt) = panels::ray_triangle(lo, ld, pos(t[0]), pos(t[1]), pos(t[2]))
                    && best.is_none_or(|b| tt < b)
                {
                    best = Some(tt);
                }
            }
        }
        best.map(|t| o + d * t)
    }

    /// A drag let go: an explode step is made, or the instances' move.
    fn finish_drag(&mut self, d: DragState, window: &mut Window, cx: &mut Context<Self>) {
        // (The handle used isn't left lit once released; the pointer's next move hovers what is under it.)
        if d.handle.is_some() {
            self.manip_hover = None;
        }
        if d.explode {
            // Live asm-views2-1118: a short drag (4–10 px) makes a 0 mm step too.
            if let Some(step) = self.explode_preview.take() {
                self.push_explode_step(step, cx);
                // Live 805: the "Explode step" dialog opens at once.
                if let Some(k) = self.explode_view(cx).map(|v| v.steps.len().saturating_sub(1)) {
                    self.open_step_edit(k, true, window, cx);
                }
            }
            self.reapply_display(cx);
            return;
        }
        let name = self.assembly(cx).and_then(|a| a.instance(d.top).map(|i| i.name.clone())).unwrap_or_default();
        let fixed = self.assembly(cx).and_then(|a| a.instance(d.top)).is_some_and(|i| i.fixed);
        if fixed {
            self.ui.fixed_drag = None;
            self.ui.ground = None;
            cx.notify();
            return;
        }
        // A drag with a mate dialog open is the dialog's: its ✓ keeps it, Esc puts the part back (live
        // asm453-hud-commit-then-drag s19).
        if let Some(m) = &self.mate {
            m.dialog.update(cx, |dialog, cx| {
                dialog.note_drag(d.origin);
                cx.notify();
            });
            cx.notify();
            return;
        }
        // (So with the Mate connector dialog: its ✓ and one Undo take the connector and the moves together.)
        if let Some(m) = &mut self.mc {
            m.note_drag(d.origin);
            cx.notify();
            return;
        }
        // Held where it was by its mates (at a limit, say), it moved nothing: no step (live asm433-rev-limits-drag-undo s37,
        // hm1224-asm-multidrag2 s196, Redo stays on). Dragged away and back it is one (hm1228-asm-draglim-parallel s214-s217).
        if d.moved || !d.at_start(&self.result.solved.placements) {
            self.edit_step(&format!("Move : {name}"), cx, |_| {});
        } else if d.nested.is_some() {
            self.edit(&format!("Move : {name}"), cx, |_| {});
        }
        let after = match d.handle {
            Some(ManipHandle::Axis(_) | ManipHandle::Ring(_)) => Some(AfterTriadDrag::Settled),
            Some(ManipHandle::Plane(_)) => Some(AfterTriadDrag::FirstClick),
            _ => None,
        };
        if let Some(after) = after {
            self.ui.after_triad_drag = Some((after, self.selected.clone()));
        }
        if d.handle.is_some() && !d.no_box {
            self.open_manip_value(&d, window, cx);
        }
    }

    fn run_drag_solve(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = &mut self.drag else { return };
        let Some(target) = d.pending.take() else { return };
        if d.solved == Some((target, d.value)) {
            return;
        }
        let last = d.solved.replace((target, d.value));
        d.busy = true;
        let prepared = self.result.prepared.clone();
        let start: HashMap<InstanceId, Placement> = self.result.solved.placements.iter().cloned().collect();
        let mut opts = match d.handle {
            Some(h @ ManipHandle::Ring(_)) => SolveOptions { targets: Self::manip_targets_for(h, d.plane_normal, d.plane_point, d.value, &d.start), start: Some(start), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() },
            Some(h @ (ManipHandle::Axis(_) | ManipHandle::Plane(_))) if self.result.prepared.moves_alone(&d.top) => {
                // Free instance: exact translation from the drag start.
                let m = Self::manip_motion(h, d.plane_normal, d.plane_point, d.value, d.offset);
                SolveOptions { targets: Self::moved_placements(&m, &d.start), start: Some(start), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() }
            }
            // Several dragged at once, all free: they move in the plane of the screen, never turning.
            None if !d.start.is_empty() && d.start.keys().all(|id| self.result.prepared.moves_alone(id)) => {
                let m = Frame::new(target - d.grab0, glam::DQuat::IDENTITY);
                SolveOptions { targets: Self::moved_placements(&m, &d.start), start: Some(d.origin.clone()), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() }
            }
            // Several dragged at once, from a part or from empty space: each instance keeps its offset to the grab point.
            None if !d.start.is_empty() => {
                let drags = d.ids.iter().filter_map(|id| d.start.get(id).map(|p| (*id, placement_to_frame(p).inverse().transform_point(d.grab0), target))).collect();
                SolveOptions { drags, drag_view: Some(d.plane_normal), start: Some(d.origin.clone()), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() }
            }
            // A free instance dragged by its face moves in the plane of the screen, never turning (Onshape: unmated
            // instances move freely in the plane of the screen; the point drag turned it 1–2° on a 20 px drag).
            None if d.nested.is_none() && self.result.prepared.moves_alone(&d.top) && d.origin.contains_key(&d.top) => {
                let p = d.origin[&d.top];
                let grabbed = placement_to_frame(&p).transform_point(d.local);
                let m = Frame::new(target - grabbed, glam::DQuat::IDENTITY);
                SolveOptions { targets: Self::moved_placements(&m, &HashMap::from([(d.top, p)])), start: Some(d.origin.clone()), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() }
            }
            // (The pointer's ray, along the view: live asm drag probes.)
            _ => match &d.nested {
                Some(k) => SolveOptions { nested_drags: vec![(k.clone(), d.local, target)], drag_view: Some(d.plane_normal), start: Some(start), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() },
                None => SolveOptions { drags: vec![(d.top, d.local, target)], drag_view: Some(d.plane_normal), drag_last: last.and(start.get(&d.top).copied()), start: Some(d.origin.clone()), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() },
            },
        };
        // From the drag's start: each grabbed point there, then substeps.
        let from: Vec<DVec3> = opts.drags.iter().map(|(id, local, _)| d.origin.get(id).map_or(*local, |p| placement_to_frame(p).transform_point(*local))).collect();
        // The instance list keeps its DOF glyphs while dragging; the drag's
        // "Move" edit re-evaluates them.
        opts.skip_dof = true;
        let (dof, instance_dof) = (self.result.solved.dof, self.result.solved.instance_dof.clone());
        // `NOSHAPE_PERF`: a.drag_solve (background solve), a.drag_apply (UI
        // thread: apply + scene rebuild), a.drag_step (target to applied).
        let asked = std::time::Instant::now();
        let try_one = d.landed;
        cx.spawn_in(window, async move |this, cx| {
            let (solved, landed) = cx
                .background_spawn(async move {
                    let t = std::time::Instant::now();
                    let (mut s, landed) = if from.is_empty() { (prepared.solve(&opts), true) } else { prepared.solve_drag(&opts, &from, try_one) };
                    noshape_render::perf::record("a.drag_solve", t.elapsed());
                    s.dof = dof;
                    s.instance_dof = instance_dof;
                    (s, landed)
                })
                .await;
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                let Some(d) = &mut this.drag else { return };
                d.busy = false;
                // (It has snapped meanwhile.)
                if this.snap_drag.as_ref().is_some_and(|s| s.target.is_some()) {
                    return;
                }
                d.landed = landed;
                d.moved |= !d.at_start(&solved.placements);
                let again = d.pending.is_some();
                let t = std::time::Instant::now();
                this.apply_solved(solved, cx);
                this.move_scene(cx);
                noshape_render::perf::record("a.drag_apply", t.elapsed());
                noshape_render::perf::record("a.drag_step", asked.elapsed());
                if again {
                    this.run_drag_solve(window, cx);
                } else if this.drag.as_ref().is_some_and(|d| d.released)
                    && let Some(d) = this.drag.take()
                {
                    this.finish_drag(d, window, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// What zoom to fit frames: the visible instances and, while it's shown, the assembly's origin (live
    /// hm1227-asm-insert-rows-again4 s23: the first part inserted away from it; none of 575 live fits leaves it out).
    fn fit_bounds(&self) -> Option<(DVec3, DVec3)> {
        let (lo, hi) = self.result.bounds()?;
        Some(if self.ui.origin_hidden { (lo, hi) } else { (lo.min(DVec3::ZERO), hi.max(DVec3::ZERO)) })
    }

    /// What zoom to fit leaves out at the view's left: a 220 px feature dialog, not the Insert dialog (live fits the first
    /// insert to the whole graphics area: qa ASM-INSERT-FIRST-FIT-BESIDE-DIALOG, workflows 06 s19, 07 s25).
    fn fit_inset(&self) -> f64 {
        if self.ui.left_open && !self.insert_open { f64::from(f32::from(noshape_ui::beside_form(244.))) } else { 0.0 }
    }

    /// A triad arrow drag's snap step (metres), from what 100 px spans along the arrow ([`arrow_snap_step_for`]).
    fn arrow_snap_step(&self, at: DVec3, axis: DVec3, cx: &App) -> Option<f64> {
        let vp = self.viewport.read(cx);
        let (a, b) = (vp.project(at)?, vp.project(at + axis.normalize_or_zero() * 1e-3)?);
        arrow_snap_step_for(a.distance(b), self.units(cx).length.meters())
    }

    fn view(&mut self, v: StandardView, cx: &mut Context<Self>) {
        self.viewport.update(cx, |vp, cx| vp.animate_to_view(v, cx));
    }

    // ------------------------------------------------------------ render: toolbar

    fn render_toolbar(&mut self, viewport_w: f32, cx: &mut Context<Self>) -> AnyElement {
        // Live docver-1121: a version replaces the toolbar with its bar.
        if let Some(version) = self.doc.read(cx).session.viewing_version() {
            return crate::version_bar::render("assembly-version-bar", &self.doc, crate::version_bar::version_text(&version, true), Vec::new(), true, cx);
        }
        let sep = crate::ui::tool_separator;
        // Tool search's "Highlight tool in toolbar": `#fcda7f`, border `#fab601`.
        let found = self.search_found_icon();
        let lit = move |b: Button, icon: &str| b.when(found == Some(icon), crate::ui::search_highlight);
        // Tooltips: title (+ shortcut), then the description after a pause.
        // (A ui-parity target by its tooltip's name: `tool:Revolute mate`.)
        let rich = |id: &'static str, tip: &'static str, icon: &str, b: Button| {
            let el = crate::ui::with_bar_tooltip(SharedString::from(format!("tt-{id}")), tip, search::tool_description(icon), b).into_any_element();
            crate::ui_script::wrap(el, || format!("tool:{}", tip.split(" (").next().unwrap_or(tip)))
        };
        let tool = |this: &Self, id: &'static str, icon: &'static str, tip: &'static str, on: bool, cx: &mut Context<Self>, f: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let _ = this;
            rich(id, tip, icon, lit(crate::ui::tool_button(id, icon, on, cx), icon).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| f(this, window, cx))))
        };
        let mate = |this: &Self, id: &'static str, t: MateType, tip: &'static str, cx: &mut Context<Self>| {
            let on = this.mate.as_ref().is_some_and(|m| m.dialog.read(cx).mate_type() == t);
            let icon = crate::assembly_mate_dialog::mate_icon_name(t);
            rich(id, tip, icon, lit(crate::ui::tool_button(id, icon, on, cx), icon).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.start_mate(t, window, cx))))
        };
        let relation = |id: &'static str, icon: &'static str, tip: &'static str, kind: RelationType, cx: &mut Context<Self>| {
            rich(id, tip, icon, lit(crate::ui::tool_button(id, icon, false, cx), icon).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_relation(kind, None, window, cx))))
        };
        // Editing a named position: only Undo / Redo, and the yellow
        // "Editing <name> [Done]" banner at the top centre (live 105).
        let banner = self.render_np_banner(cx).or_else(|| self.explode_banner(cx));
        if let Some(banner) = banner {
            // The row keeps its full width (only Undo / Redo are in flow):
            // the banner centres in it (live 62: x 868–1090 of 40–1919).
            return crate::ui::toolbar()
                .w_full()
                .relative()
                .child(self.undo_redo(cx))
                .child(div().absolute().top(px(0.)).left_0().right_0().map(noshape_ui::toolbar_middle).flex().justify_center().child(banner))
                .into_any_element();
        }
        // Configure assembly features: the toolbar greyed out with the yellow
        // banner over it (live 192).
        let cfg_banner = self.render_cfg_banner(cx);
        // Onshape's assembly toolbar, in its order (live DOM, 1.222): no
        // dropdowns; exploded views, named positions, interference and the
        // BOM live in the right panel rail.
        // Tool sets in the user's order without removed tools (Customize
        // toolbar), each built by its id.
        let prefs = self.toolbar_prefs();
        let mut bar = crate::ui::toolbar().child(self.undo_redo(cx));
        let sets = prefs.sets();
        let (collapse_from, left_out_from) = if self.ui.tb_custom.is_some() { (usize::MAX, usize::MAX) } else { toolbar::collapse_from(&sets, prefs.hide_search, viewport_w) };
        for (pos, (set, ids)) in sets.into_iter().enumerate().take(left_out_from) {
            let tools: Vec<AnyElement> = ids
                .iter()
                .map(|id| match *id {
                    "tb-update-refs" => {
                        // Live 607, 621: enabled (blue) only while another
                        // document has a newer version than the one referenced.
                        let enabled = self.has_newer_references(cx);
                        rich(
                            "tb-update-refs",
                            "Update all references to latest versions",
                            "update-all-button",
                            // Disabled: faded to 0.4 (live 607 vs 621).
                            gpui_kit::component::Disableable::disabled(crate::ui::tool_button("tb-update-refs", "update-all-button", false, cx), !enabled).when(!enabled, |b| b.opacity(noshape_ui::faded(0.4))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_reference_manager(None, cx))),
                        )
                        .into_any_element()
                    }
                    // Also `tool:Insert`, by its label (live's runner takes a tool's title or text).
                    "tb-insert" => crate::ui_script::wrap(rich("tb-insert", "Insert parts and assemblies (i)", "insert", lit(crate::ui::text_tool_button("tb-insert", "insert", "Insert", self.insert_open, cx), "insert").on_click(cx.listener(|this, _: &ClickEvent, w, cx| this.toggle_insert(w, cx)))), || "tool:Insert".into()),
                    "tb-mc" => tool(self, "tb-mc", "mate-connector-assembly", "Mate connector (ctrl+m)", self.mc.is_some(), cx, |this, w, cx| this.open_mc(None, w, cx)).into_any_element(),
                    "tb-fastened" => mate(self, "tb-fastened", MateType::Fastened, "Fastened mate (m)", cx).into_any_element(),
                    "tb-revolute" => mate(self, "tb-revolute", MateType::Revolute, "Revolute mate (m)", cx).into_any_element(),
                    "tb-slider" => mate(self, "tb-slider", MateType::Slider, "Slider mate (m)", cx).into_any_element(),
                    "tb-planar" => mate(self, "tb-planar", MateType::Planar, "Planar mate (m)", cx).into_any_element(),
                    "tb-cyl" => mate(self, "tb-cyl", MateType::Cylindrical, "Cylindrical mate (m)", cx).into_any_element(),
                    "tb-pinslot" => mate(self, "tb-pinslot", MateType::PinSlot, "Pin slot mate (m)", cx).into_any_element(),
                    "tb-ball" => mate(self, "tb-ball", MateType::Ball, "Ball mate (m)", cx).into_any_element(),
                    "tb-parallel" => mate(self, "tb-parallel", MateType::Parallel, "Parallel mate (m)", cx).into_any_element(),
                    "tb-tangent" => mate(self, "tb-tangent", MateType::Tangent, "Tangent mate", cx).into_any_element(),
                    "tb-width" => mate(self, "tb-width", MateType::Width, "Width mate", cx).into_any_element(),
                    "tb-group" => tool(self, "tb-group", "group", "Group", self.ui.group.is_some(), cx, |this, _, cx| this.create_group(cx)).into_any_element(),
                    "tb-snap" => tool(self, "tb-snap", "snap-mode", "Snap mode (shift+s)", self.snap.is_some(), cx, |this, w, cx| this.toggle_snap(w, cx)).into_any_element(),
                    "tb-show-mates" => tool(self, "tb-show-mates", "show-mates", "Show mates mode (h)", self.show_mates_mode, cx, |this, _, cx| this.toggle_show_mates_mode(cx)).into_any_element(),
                    "tb-replicate" => tool(self, "tb-replicate", "replicate", "Replicate", false, cx, |this, w, cx| this.open_pattern(PatternDialogKind::Replicate, w, cx)).into_any_element(),
                    "tb-replace" => tool(self, "tb-replace", "replace-part", "Replace instance", self.replace_panel.is_some(), cx, |this, _, cx| this.replace_selected(cx)).into_any_element(),
                    "tb-linpat" => tool(self, "tb-linpat", "linear-pattern", "Assembly linear pattern", false, cx, |this, w, cx| this.open_pattern(PatternDialogKind::Linear, w, cx)).into_any_element(),
                    "tb-circpat" => tool(self, "tb-circpat", "circular-pattern", "Assembly circular pattern", false, cx, |this, w, cx| this.open_pattern(PatternDialogKind::Circular, w, cx)).into_any_element(),
                    "tb-mirror" => tool(self, "tb-mirror", "mirror", "Assembly mirror", false, cx, |this, w, cx| this.open_pattern(PatternDialogKind::Mirror, w, cx)).into_any_element(),
                    "tb-gear" => relation("tb-gear", "gear-relation", "Gear relation", RelationType::Gear, cx).into_any_element(),
                    "tb-rack" => relation("tb-rack", "rack-pinion", "Rack and pinion relation", RelationType::RackAndPinion, cx).into_any_element(),
                    "tb-screw" => relation("tb-screw", "screw-relation", "Screw relation", RelationType::Screw, cx).into_any_element(),
                    "tb-linear" => relation("tb-linear", "linear-relation", "Linear relation", RelationType::Linear, cx).into_any_element(),
                    "tb-display-states" => tool(self, "tb-display-states", "display-states", "Display states", self.ui.display_states, cx, |this, w, cx| this.toggle_display_states(w, cx)).into_any_element(),
                    _ => tool(self, "tb-ps-in-context", "create-partstudio-incontext", "Create Part Studio in context", self.ui.ps_in_context.is_some(), cx, |this, _, cx| this.open_ps_in_context(false, cx)).into_any_element(),
                })
                .collect();
            bar = bar.child(sep()).child(self.render_toolset(set, tools, ids, pos >= collapse_from, cx));
        }
        let bar = bar
            .child(crate::ui::search_tools_line().filter(|_| !prefs.hide_search).unwrap_or_else(|| div().w(noshape_ui::spaced(10.))))
            .when(!prefs.hide_search, |d| {
                d.child(crate::ui::search_tools_toggle("asm-search", self.ui.tool_search.is_some()).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    if this.ui.tool_search.is_some() {
                        this.close_tool_search(window, cx);
                    } else {
                        this.open_tool_search(window, cx);
                    }
                })))
            })
            // Live (qa5 pass 7, A16): no "Solving…" text while the assembly solves.
            .child(div().flex_1());
        // Right-click: Customize toolbar… / Hide "Search tools" (live 331z).
        let menu = self.toolbar_menu(cx.entity());
        let bar = div().id("asm-toolbar").child(bar).os_context_menu(menu);
        match cfg_banner {
            Some(banner) => div()
                .relative()
                .child(div().opacity(noshape_ui::faded(0.4)).child(bar))
                .child(div().id("tb-cfg-block").occlude().absolute().top_0().left_0().size_full())
                .child(div().absolute().top(px(0.)).left_0().right_0().map(noshape_ui::toolbar_middle).flex().justify_center().child(banner))
                .into_any_element(),
            None => bar.into_any_element(),
        }
    }

    /// Onshape's right panel rail (§3.6): 33 x 34 white buttons with `#aaa`
    /// outlines, flush with the right edge and vertically centered.
    fn render_panel_rail(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let exploded = self.explode.is_some();
        let any_open = self.panel.is_some() || exploded;
        let btn = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                // As the Part Studio's strip (live assembly/181-*, dk-942).
                .map(|d| noshape_ui::strip_cell(d, any_open, on))
                .child(crate::assets::icon(icon, 20., cx))
                .map(|d| crate::ui::with_side_bar_tip(d, tip, noshape_ui::TipBar::Strip))
                .map(|d| crate::ui_script::mark(d, || format!("button:{tip}")))
        };
        let toggle = |this: &mut Self, panel: SidePanel, cx: &mut Context<Self>| {
            this.panel = if this.panel == Some(panel) { None } else { Some(panel) };
            cx.notify();
        };
        // Docked pane open: the strip sits at the pane's left edge (live 181,
        // part-studio/77).
        let docked = self.pane_docked();
        let strip = div()
            .flex()
            .flex_col()
            // Its clicks and hover never reach the model, as the Part Studio's.
            .occlude()
            .debug_selector(|| "asm-rail".into())
            .map(noshape_ui::strip)
            // Live strip (assembly/181-*): BOM Table, Configuration panel,
            // Exploded views, Named positions, (Simulation: excluded),
            // Variable table. Interference is in the top row's menu
            // (Check interference…), Animate in the mate row's.
            .child(btn("rail-bom", "bom", "BOM Table", self.panel == Some(SidePanel::Bom), cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| toggle(this, SidePanel::Bom, cx))))
            .child(btn("rail-config", "configuration", "Configuration panel", self.panel == Some(SidePanel::Configurations), cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| toggle(this, SidePanel::Configurations, cx))))
            .child(btn("rail-explode", "explode", "Exploded views", exploded || self.panel == Some(SidePanel::Explode), cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_explode_panel(cx))))
            .child(btn("rail-named", "named-position", "Named positions", self.panel == Some(SidePanel::Positions), cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| toggle(this, SidePanel::Positions, cx))))
            .child(btn("rail-variables", "variable-table", "Variable table", self.panel == Some(SidePanel::Variables), cx).when(!noshape_ui::floating(), |d| d.mt(noshape_ui::spaced(16.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| toggle(this, SidePanel::Variables, cx))))
            .child(noshape_ui::strip_place(self.ui.rail_at.clone()));
        let strip = div()
            // A new id when the strip moves: gpui keeps an element's tooltip
            // while it is painted, so the button that docked the pane would
            // keep its tooltip at the pointer after the strip moved away.
            .id(if docked { "rail-docked" } else { "rail" })
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(if docked { -crate::ui::RIGHT_GUTTER } else { 0. }))
            .flex()
            .items_center()
            // Centred as live's six buttons (Simulation, excluded, is the
            // 5th), with live's 17 px gap above Variable table: centres
            // y 428 461 494 527 577 at 1080 (zz-rail-probe3).
            .pb(noshape_ui::spaced(34.))
            .child(if self.ui.measure.is_some() { noshape_ui::unless_covered(strip).into_any_element() } else { strip.into_any_element() });
        crate::ui::beside_right_panel(docked, Some(strip.into_any_element()), None).into_any_element()
    }

    // ------------------------------------------------------------ render: list

    /// An instance's list row, a ui-parity target (`instance:<name>`).
    fn instance_row(&self, node: Option<&InstanceNode>, inst: Option<&Instance>, path: Vec<InstanceId>, depth: usize, cx: &mut Context<Self>) -> AnyElement {
        let name = inst.map(|i| i.name.clone()).or_else(|| node.map(|n| n.name.clone())).unwrap_or_default();
        let row = self.instance_row_inner(node, inst, path, depth, cx);
        crate::ui_script::wrap_row(row, || format!("instance:{name}"))
    }

    fn instance_row_inner(&self, node: Option<&InstanceNode>, inst: Option<&Instance>, path: Vec<InstanceId>, depth: usize, cx: &mut Context<Self>) -> AnyElement {
        let top = path[0];
        let is_top = path.len() == 1;
        let name = inst.map(|i| i.name.clone()).or_else(|| node.map(|n| n.name.clone())).unwrap_or_default();
        let kind = node.map(|n| n.kind).unwrap_or(match inst.map(|i| &i.source) {
            Some(InstanceSource::Assembly { .. }) => NodeKind::Assembly,
            Some(InstanceSource::PartStudio { .. }) => NodeKind::PartStudio,
            _ => NodeKind::Part,
        });
        // Live 1720: parts fixed inside a subassembly show no fix icon in the
        // parent's list (fixing is per assembly level).
        let fixed = is_top && inst.map(|i| i.fixed).unwrap_or_else(|| node.is_some_and(|n| n.fixed));
        let hidden = inst.map(|i| i.hidden).unwrap_or_else(|| node.is_some_and(|n| n.hidden));
        // Dynamic suppression shows through the evaluated node.
        let suppressed = inst.is_some_and(|i| i.suppressed) || node.is_some_and(|n| n.suppressed);
        let error = node.and_then(|n| n.error.clone());
        // Show instance list properties: the release state pill.
        let state = inst.filter(|_| self.ui.list_properties).map(|i| self.instance_state(i, cx));
        // Suppressed by a Dynamic suppression expression: gray italic, struck
        // through, an ƒx glyph in place of the DOF glyph (live assembly/141).
        let dyn_suppressed = suppressed && inst.is_some_and(|i| i.unsuppressed_if.is_some());
        // Live E15: "Part 2 <1> has error: Failed to resolve instance." (the badge repeats it).
        // A pattern copy in error (live 1754 (C)) is red with just its name.
        // Every row's label has its name as its tooltip, cut off or not (live2 asm-feel2 (a)).
        // A hidden one's ends " (Hidden)", as a hidden mate's (live Pro asm-hover-hidden-instance-row 11-26).
        let tail = if hidden { " (Hidden)" } else { "" };
        let row_tip: SharedString = if let Some(e) = error.as_ref().filter(|e| !e.is_empty()) {
            format!("{name} has error: {e}{tail}").into()
        } else if dyn_suppressed {
            format!("{name} (Suppressed with expression)").into()
        } else if suppressed {
            // Live2 errors-1119 a6: "Part 2 <1> (Suppressed)".
            format!("{name} (Suppressed)").into()
        } else {
            format!("{name}{tail}").into()
        };
        // More than one part fixed: the warning sits on the fixed icon, its tooltip live's words alone (live2
        // errors-1119 a2-p1warn).
        let fixed_warn = is_top && fixed && self.assembly(cx).is_some_and(|a| a.fixed_instances().len() > 1);
        let fixed_tip = if fixed_warn { "More than one part is fixed" } else { "Part is fixed" };
        let ext_key = inst.and_then(|i| i.source.external_key().map(|k| k.to_string()));
        let update = ext_key.as_ref().and_then(|k| self.ext_updates.get(k).cloned().flatten()).zip(ext_key.clone());
        // Version references (live 617, 620): ⋮ "Versioned part from current /
        // other document", a blue badge once the other document has a newer version.
        let own_path = self.doc.read(cx).session.path.clone();
        let versioned = ext_key.as_ref().and_then(|k| crate::derived::ExternalRef::parse(k)).map(|r| crate::derived::same_document(&r.path, &own_path));
        // Pinned (live 2464): the pinned icon, "Pinned versioned part from other document", no newer badge.
        let pinned = is_top && self.assembly(cx).is_some_and(|a| a.pinned_references.contains(&top));
        let newer_badge = update.is_some() && versioned == Some(false) && !pinned;
        let dof = if is_top { node.and_then(|n| n.dof) } else { None };
        // An open Group dialog's instances are highlighted (live 1681).
        // (A pattern's other field active: its pick's instance, not the Instances (asm-linear-pattern-commit); none for a
        // Mirror plane, a mate connector (live 64).)
        let pattern_pick = self.pattern.as_ref().and_then(|p| p.active.map(|k| [&p.axis, &p.axis2, &p.axis3].get(k).and_then(|a| a.as_ref().map(|c| c.instance)).filter(|_| p.kind != PatternDialogKind::Mirror)));
        let picked = match pattern_pick {
            Some(pick) => pick == Some(top),
            None => self.selected.contains(&top) && !self.picked_inside(top),
        };
        let selected = is_top && (picked || self.chip_mc_owner() == Some(top) || self.tangent_part(cx) == Some(top) || self.ui.group.as_ref().is_some_and(|(_, ids)| ids.contains(&top)));
        let has_children = node.is_some_and(|n| !n.children.is_empty());
        let expanded = self.expanded.contains(&path);
        let icon = match kind {
            // Standard content has its own icon in the Instances list (Onshape).
            NodeKind::Part if inst.is_some_and(|i| i.source.standard().is_some()) => "standard-content",
            // Sketch instances carry the sketch icon (live 123), composite
            // parts the composite icon (live 326).
            NodeKind::Part if inst.is_some_and(|i| matches!(i.source, InstanceSource::Sketch { .. })) => "sketch",
            NodeKind::Part if inst.is_some_and(|i| self.is_composite_source(&i.source, cx)) => "composite-part",
            NodeKind::Part if inst.is_some_and(|i| self.is_configured_source(&i.source, cx)) => "part-configured",
            NodeKind::Part => "part",
            NodeKind::PartStudio => "part-studio",
            // Live2 m10: a "-Mirrored" assembly's Derived mirror node.
            NodeKind::Assembly if inst.is_some_and(|i| matches!(i.source, InstanceSource::DerivedMirror { .. })) => "derived-mirror",
            NodeKind::Assembly if node.is_some_and(|n| n.rigid) => "sub-assembly-rigid",
            NodeKind::Assembly => "sub-assembly",
        };
        let warning = if is_top && !fixed_warn { self.instance_warning(top, cx) } else { None }.map(|w| SharedString::from(format!("{name} has warning: {w}")));
        let color = instance_row_color(suppressed, hidden, error.is_some());
        let p2 = path.clone();
        let p3 = path.clone();
        let row = h_flex()
            .id(SharedString::from(format!("inst-{}", path.iter().map(|i| i.0.to_string()).collect::<Vec<_>>().join("-"))))
            .group(SharedString::from(format!("inst-row-{}", top.0)))
            .debug_selector({
                let name = name.clone();
                move || format!("inst-row {name}")
            })
            // Rows span the list: a name is cut short before its icons, and the flyout starts at the list's edge
            // (live2 errors-1119 a1 x 243, a2).
            .w_full()
            .map(crate::ui::list_band)
            // Live assembly/10: part icon x 66, name x 86.
            .pl(noshape_ui::tree_side(7. + depth as f32 * 22., depth))
            .pr(noshape_ui::spaced(3.))
            .joined()
            .gap(noshape_ui::tree_gap(3.))
            .text_size(px(crate::ui::ROW_TEXT))
            .text_color(color)
            .when(selected, |d| d.bg(noshape_ui::role::state_selected()))
            .when(!selected && is_top && self.related_instances(cx).contains(&top), related_row)
            .when(!selected && self.menu_on(&MenuRow::Instance(path.clone())), |d| d.bg(noshape_ui::role::row_hover()))
            .when(!selected, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
            .child(
                div()
                    .id(SharedString::from(format!("exp-{}", path.iter().map(|i| i.0.to_string()).collect::<Vec<_>>().join("-"))))
                    .w(noshape_ui::length::slot_xs())
                    .map(noshape_ui::tree_fold)
                    .when(has_children, |d| {
                        noshape_ui::row_fold(d, crate::ui::glyph(if expanded { "expander-down" } else { "expander-right" }, 14., noshape_ui::role::icon_faint())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if !this.expanded.remove(&p2) {
                                this.expanded.insert(p2.clone());
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }))
                    }),
            )
            // In error: the red ! badge on its icon, as a failing mate's (live2 errors-1118 oe15).
            .child(div().relative().flex_none().child(crate::ui::marked_tree_icon(icon, suppressed || hidden, error.as_ref().map(|_| crate::ui::IconMark::Error), cx)).when(error.is_some(), |d| d.child(crate::ui::error_mark(0., cx))))
            .child(match self.rename_field(behaviors::RenameRow::Instance(top), cx).filter(|_| is_top) {
                Some(field) => field,
                // The state glyphs follow the name (Onshape), not the row's right edge.
                None => suppressed_text(div().min_w_0().truncate().mr(noshape_ui::spaced(2.)), suppressed || dyn_suppressed).child(crate::ui::user_text(name.clone())).into_any_element(),
            })
            .when_some(state, |d, s| d.child(Self::state_pill(s)))
            .when(fixed, |d| {
                d.child(crate::assembly_flyout::with_row_tip(
                    div()
                        .id(SharedString::from(format!("fixed-{}", top.0)))
                        .debug_selector({
                            let s = format!("fixed {name}");
                            move || s
                        })
                        .relative()
                        .flex_none()
                        .child(crate::assets::icon(&icon_path("list-fixed"), 20., cx))
                        .when(fixed_warn, |d| d.child(fixed_warning_badge(format!("fixed-warning {name}"), cx))),
                    fixed_tip.to_string(),
                ))
            })
            .when_some(inst.map(|i| i.lock.clone()).filter(|l| is_top && !l.is_flexible()), |d, lock| {
                // Lock icon of a locked subassembly (click to unlock).
                let tip = self.lock_tip(top, &lock, cx);
                d.child(
                    div()
                        .id(SharedString::from(format!("lock-{}", top.0)))
                        .map(|d| noshape_ui::row_end(d, px(0.), noshape_ui::tree_gap(3.), svg().path(icon_path("lock")).size(noshape_ui::glyph_step(10.5)).text_color(noshape_ui::role::text_secondary())))
                        .cursor_pointer()
                        .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(w, cx))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            this.set_sub_lock(top, SubassemblyLock::Flexible, cx);
                        })),
                )
            })
            .when(dyn_suppressed && is_top, |d| d.child(svg().path(icon_path("function")).size(noshape_ui::length::glyph_md()).flex_none().text_color(noshape_ui::role::text_faint())))
            // Live (extras-1118 and every capture): "Has degrees of freedom", no count.
            .when(shows_dof_glyph(kind, dof, fixed || dyn_suppressed), |d| {
                d.child(div().id(SharedString::from(format!("dof-{}", top.0))).flex_none().child(crate::assets::icon(&icon_path("list-free"), 20., cx)).tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new("Has degrees of freedom").build(w, cx)))
            })
            // In-context arrows (Assembly contexts of its Part Studio).
            .when(is_top, |d| d.children(self.context_icons(top, cx)))
            .when_some(warning.filter(|_| error.is_none()), |d, w| d.child(div().id(SharedString::from(format!("warn-{}", top.0))).debug_selector({
                let s = format!("warn {name}");
                move || s
            }).child(crate::assets::icon(&icon_path("warning"), 12., cx)).tooltip(move |win, cx| gpui_kit::component::tooltip::Tooltip::new(w.clone()).build(win, cx))))
            .when_some(versioned.filter(|_| is_top), |d, own| {
                // Another document's Assembly (live 1742 (B)): "Versioned assembly from other document".
                let noun = if node.is_some_and(|n| n.linked.is_some()) { "assembly" } else { "part" };
                let tip: SharedString = if pinned {
                    format!("Pinned versioned {noun} from other document")
                } else if newer_badge {
                    format!("Versioned {noun} from other document with newer version")
                } else if own {
                    format!("Versioned {noun} from current document")
                } else {
                    format!("Versioned {noun} from other document")
                }
                .into();
                d.child(
                    div()
                        .id(SharedString::from(format!("ver-{}", top.0)))
                        .flex_none()
                        .child(crate::assets::icon(&icon_path(if pinned { "inserted-version-pin" } else if newer_badge { "inserted-version-update" } else { "list-versioned" }), 14., cx))
                        .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(w, cx)),
                )
            })
            .child(div().flex_1())
            .when(is_top, |d| {
                // Eye icon on hover (kept visible on hidden instances).
                d.child(
                    div().when(!hidden, |d| crate::ui::hover_reveal(d, SharedString::from(format!("inst-row-{}", top.0)))).child(
                        // (Live hover-list-1122 a01: a ~15 px wide eye, qa FEEL-ASM-ROW-EYE-ICON.)
                        div()
                            .id(SharedString::from(format!("eye-{}", top.0)))
                            .map(|d| noshape_ui::row_end(d, px(0.), noshape_ui::spaced(3.), crate::assets::icon(if hidden { "eye-off" } else { "eye" }, noshape_ui::eye_size(20.).into(), cx)))
                            .debug_selector({
                                let s = format!("eye {name}");
                                move || s
                            })
                            .cursor_pointer()
                            .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(if hidden { "Show" } else { "Hide" }).build(w, cx))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.set_hidden(vec![top], !hidden, cx)
                            })),
                    ),
                )
            })
            .on_hover(cx.listener(move |this, h: &bool, _, cx| this.list_row_hover(ListRow::Instance(top), *h, cx)))
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                this.ui.root_selected = false;
                if this.ui.interference.is_some() {
                    this.toggle_interference_instance(p3[0], cx);
                    return;
                }
                if this.replace_panel.is_some() {
                    this.toggle_replace_instance(p3[0], cx);
                    return;
                }
                if this.ui.group.is_some() {
                    this.toggle_group_member(p3[0], cx);
                    return;
                }
                let top = p3[0];
                // Live2 fields.json doubleClickInstance: the instance's Part Studio, the assembly displayed round it.
                if ev.click_count() >= 2 && !ev.modifiers().shift && !ev.modifiers().control {
                    if !this.selected.contains(&top) {
                        this.selected.push(top);
                    }
                    this.show_in_context(vec![top], cx);
                    return;
                }
                // Live (behaviours "skb (10-24) section base snap + move to
                // origin" (3)): Ctrl+click opens the row's menu for the
                // selection, which stays as it is.
                if ev.modifiers().control && !ev.modifiers().shift {
                    // The entries are read here: the menu builds at once,
                    // while this view is being updated.
                    let entries = this.instance_menu(top, false, cx);
                    let view = cx.entity();
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_menu(m, entries, view, window, cx));
                    if !menu.read(cx).is_empty() {
                        crate::os_menu::open(ev.position() + point(px(0.), noshape_ui::spaced(2.)), menu, window, cx);
                    }
                    return;
                }
                // A mate dialog takes no instance row (live hm1224-asm-dialoghover s37).
                if this.mate.is_some() {
                    return;
                }
                // Clicks are additive, a selected mate's row included (live
                // asm-select-mate-row); a selected row toggles off; Shift+click
                // adds the visible rows from the last clicked one.
                let order = this.visible_list_order(cx);
                let current: Vec<ListItem> = this.selected.iter().copied().map(ListItem::Instance).chain(this.ui.range_patterns.iter().copied().map(ListItem::Pattern)).collect();
                // Live2 fields.json: after a click that took a row off, a Shift range starts at the top row.
                let anchor = this.ui.list_anchor.map(ListItem::Instance).or_else(|| order.first().cloned());
                let picked = noshape_model::interaction::list_click(&order, &current, anchor.as_ref(), &ListItem::Instance(top), ev.modifiers().shift);
                this.selected = picked.iter().filter_map(|i| if let ListItem::Instance(id) = i { Some(*id) } else { None }).collect();
                this.ui.range_patterns = picked.iter().filter_map(|i| if let ListItem::Pattern(id) = i { Some(*id) } else { None }).collect();
                this.ui.list_anchor = this.selected.contains(&top).then_some(top);
                this.refresh_scene(false, cx);
                cx.notify();
            }));
        if !is_top {
            // Live 1723: a row inside an expanded subassembly has its own menu.
            let view = cx.entity();
            let p4 = path.clone();
            return row
                .os_context_menu(move |menu, window, cx| {
                    view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Instance(p4.clone()), cx));
                    let entries = view.read(cx).nested_instance_menu(p4.clone(), cx);
                    fill_menu(menu, entries, view.clone(), window, cx)
                })
                .into_any_element();
        }
        let row = if crate::os_menu::is_open(cx) {
            row
        } else if is_top && error.as_ref().is_none_or(|e| e.is_empty()) {
            let v = cx.entity();
            crate::assembly_flyout::with_instance_tip(row, row_tip.to_string(), move |cx| v.read(cx).instance_configuration_shown(top, cx))
        } else {
            crate::assembly_flyout::with_row_tip(row, row_tip.to_string())
        };
        // Drag and drop: reorder (drives BOM order), joining the target's folder.
        let row = row
            .relative()
            .drag_threshold(behaviors::LIST_DRAG_PX)
            .on_drag(behaviors::InstanceDrag { id: top, label: name.clone().into(), offset: Point::default() }, |d, offset, _, cx| cx.new(|_| behaviors::InstanceDrag { offset, ..d.clone() }))
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<behaviors::InstanceDrag>, _, cx| {
                // Live asm-feel3-1118: the line moves from the gap above the row to the one below at the row's middle
                // (hm1224-asm-treedrag s11: on it, below).
                let at = e.bounds.contains(&e.event.position).then(|| (top, e.event.position.y >= e.bounds.center().y));
                if at.is_some() && this.ui.list_drop != at {
                    this.ui.list_drop = at;
                    cx.notify();
                } else if at.is_none() && this.ui.list_drop.is_some_and(|(r, _)| r == top) {
                    this.ui.list_drop = None;
                    cx.notify();
                }
            }))
            .when_some(self.ui.list_drop.filter(|(r, _)| *r == top && cx.has_active_drag()), |d, (_, after)| d.child(behaviors::list_drop_line(after)))
            .on_drop(cx.listener(move |this, d: &behaviors::InstanceDrag, _, cx| {
                let after = this.ui.list_drop.take().is_some_and(|(r, after)| r == top && after);
                if d.id == top {
                    return;
                }
                let id = d.id;
                // Dropped onto a subassembly: into it (Onshape); else reorder.
                if this.assembly(cx).and_then(|a| a.instance(top)).is_some_and(|i| matches!(i.source, InstanceSource::Assembly { .. })) {
                    let ids = if this.selected.contains(&id) { this.selected.clone() } else { vec![id] };
                    this.move_into_subassembly(ids, top, cx);
                } else {
                    this.edit("Reorder instances", cx, |a| {
                        let order: Vec<InstanceId> = a.instances.iter().map(|i| i.id).collect();
                        a.move_instance(id, behaviors::list_drop_before(&order, id, top, after))
                    });
                }
            }));
        let view = cx.entity();
        row.os_context_menu(move |menu, window, cx| {
            // Live (audit 1943 (2)): with instances selected, the right-clicked row joins them.
            view.update(cx, |v, cx| {
                v.hold_menu_row(MenuRow::Instance(vec![top]), cx);
                if !v.selected.is_empty() && !v.selected.contains(&top) {
                    v.selected.push(top);
                    v.refresh_scene(false, cx);
                    cx.notify();
                }
            });
            let entries = view.read(cx).instance_menu(top, false, cx);
            fill_menu(menu, entries, view.clone(), window, cx)
        })
        .into_any_element()
    }

    fn push_children(&self, node: &InstanceNode, depth: usize, rows: &mut Vec<AnyElement>, cx: &mut Context<Self>) {
        if !self.expanded.contains(&node.path) {
            return;
        }
        // Live (behaviours "skasm (2026-10-28, P3) Move to new subassembly
        // without dependents …", request 1582): an expanded subassembly lists
        // its instances, its patterns (their copies under the pattern's caret)
        // and its own Mate features folder.
        let sub = if node.kind == NodeKind::Assembly { self.node_assembly(&node.path, cx) } else { None };
        let generated = |c: &InstanceNode| sub.as_ref().is_some_and(|a| c.path.last().is_some_and(|id| a.generated_by(*id).is_some()));
        for c in node.children.iter().filter(|c| !generated(c)) {
            rows.push(self.instance_row(Some(c), None, c.path.clone(), depth, cx));
            self.push_children(c, depth + 1, rows, cx);
        }
        let Some(sub) = sub else { return };
        let nested_row = |key: Vec<InstanceId>, caret: Option<bool>, icon: String, name: String, depth: usize, cx: &mut Context<Self>| {
            let k2 = key.clone();
            h_flex()
                .id(SharedString::from(format!("nest-{}", key.iter().map(|i| i.0.to_string()).collect::<Vec<_>>().join("-"))))
                .map(crate::ui::list_band)
                .pl(noshape_ui::tree_side(7. + depth as f32 * 22., depth))
                .pr(noshape_ui::spaced(3.))
                .gap(noshape_ui::between(3.))
                .text_size(px(crate::ui::ROW_TEXT))
                .text_color(noshape_ui::role::text_primary())
                .hover(|d| d.bg(noshape_ui::role::row_hover()))
                .child(noshape_ui::tree_fold(div().w(noshape_ui::length::slot_xs())).when_some(caret, |d, open| {
                    d.child(crate::ui::glyph(if open { "expander-down" } else { "expander-right" }, 14., noshape_ui::role::icon_faint()))
                }))
                .when(!icon.is_empty(), |d| d.child(crate::ui::tree_icon(&icon, false, cx)))
                .child(div().min_w_0().truncate().child(crate::ui::user_text(name)))
                .when(caret.is_some(), |d| {
                    d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.expanded.remove(&k2) {
                            this.expanded.insert(k2.clone());
                        }
                        cx.notify();
                    }))
                })
                .into_any_element()
        };
        for pat in &sub.patterns {
            let mut key = node.path.clone();
            key.push(InstanceId(NESTED_PATTERN_BIT | pat.id.0));
            let open = self.expanded.contains(&key);
            let icon = match pat.kind {
                PatternKind::Linear { .. } | PatternKind::PartPattern { .. } => "linear-pattern",
                PatternKind::Circular { .. } => "circular-pattern",
                PatternKind::Mirror { .. } => "mirror",
                PatternKind::Replicate { .. } => "replicate",
            };
            rows.push(nested_row(key, Some(open), icon_path(icon).to_string(), pat.name.clone(), depth, cx));
            if open {
                for c in node.children.iter().filter(|c| c.path.last().is_some_and(|id| pat.generated.iter().any(|g| g.instance == *id))) {
                    rows.push(self.instance_row(Some(c), None, c.path.clone(), depth + 1, cx));
                    self.push_children(c, depth + 2, rows, cx);
                }
            }
        }
        let mut key = node.path.clone();
        key.push(NESTED_MATES_COLLAPSED);
        let open = !self.expanded.contains(&key);
        // The folder toggles the collapsed key (open by default, as the top level's).
        let k2 = key.clone();
        rows.push(
            h_flex()
                .id(SharedString::from(format!("nest-mates-{}", node.path.iter().map(|i| i.0.to_string()).collect::<Vec<_>>().join("-"))))
                .map(crate::ui::list_band)
                .pl(noshape_ui::tree_side(7. + depth as f32 * 22., depth))
                .gap(noshape_ui::tree_gap(3.))
                .text_size(px(crate::ui::ROW_TEXT))
                .text_color(noshape_ui::role::text_primary())
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::role::row_hover()))
                .child(noshape_ui::tree_sign(div().w(noshape_ui::length::slot_xs())).child(crate::ui::glyph(if open { "expander-down" } else { "expander-right" }, 14., noshape_ui::role::icon_faint())))
                .child(format!("Mate features ({})", sub.listed_mate_count()))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if !this.expanded.remove(&k2) {
                        this.expanded.insert(k2.clone());
                    }
                    cx.notify();
                }))
                .into_any_element(),
        );
        if open {
            for m in sub.mates.iter().filter(|m| sub.mate_generated_by(m.id).is_none()) {
                let mut key = node.path.clone();
                key.push(InstanceId(NESTED_PATTERN_BIT | (1 << 61) | m.id.0));
                rows.push(nested_row(key, None, mate_icon(m.mate_type).to_string(), m.name.clone(), depth + 1, cx));
            }
        }
    }

    /// The content of the subassembly at `path` (top-level instance first).
    /// The instance an occurrence path ends at (in its own subassembly).
    pub(super) fn occurrence_instance(&self, path: &[InstanceId], cx: &App) -> Option<Instance> {
        let (last, parent) = path.split_last()?;
        self.node_assembly(parent, cx)?.instance(*last).cloned()
    }

    pub(super) fn node_assembly(&self, path: &[InstanceId], cx: &App) -> Option<Assembly> {
        let doc = &self.doc.read(cx).session.doc;
        let mut asm = self.assembly(cx)?.clone();
        for id in path {
            let InstanceSource::Assembly { assembly, .. } = &asm.instance(*id)?.source else { return None };
            asm = match &doc.tab(*assembly)?.content {
                TabContent::Assembly(a) => (**a).clone(),
                _ => return None,
            };
        }
        Some(asm)
    }

    fn feature_row(&self, f: FeatureRow, cx: &mut Context<Self>) -> AnyElement {
        let FeatureRow { id, open, icon, name, ok, inactive, suppressed, message, has_limits, hidden, tooltip, flyout, implicit } = f;
        // The added mates only count beside a selected one (clicks that
        // clear `selected_mate` leave them).
        // (And the mate whose dialog is open, live asm-mate-menu-edit.)
        let selected = self.selected_mate == Some(id) || (self.selected_mate.is_some() && self.ui.more_mates.contains(&id)) || open || self.mate.as_ref().is_some_and(|m| m.editing == Some(id));
        let accent = noshape_ui::role::accent_fill();
        let dim = hidden == Some(true);
        let being_made = self.new_mate(cx).is_some_and(|d| d.id == id);
        let color = feature_row_color(inactive, ok, dim);
        let expanded = self.ui.expanded_mates.contains(&id);
        // Live assembly/752: search results as a list have no chevron column.
        let flat = self.ui.filter_flat && !self.ui.filter.is_empty();
        let can_expand = !implicit.is_empty() && !flat;
        let tip = match (&message, tooltip) {
            // Mates: the tooltip already starts "<name> has error: …".
            (Some(_), Some(t)) => Some(t),
            // Live E5: "Gear 1 (Inactive: One or more mates is inactive or suppressed)".
            (Some(m), None) if inactive => Some(format!("{name} (Inactive: {m})")),
            (Some(m), None) => Some(format!("{name} has error: {m}")),
            (None, t) => t,
        };
        let row = h_flex()
            .id(SharedString::from(format!("mate-{}", id.0)))
            .group(SharedString::from(format!("mate-row-{}", id.0)))
            .debug_selector({
                let name = name.clone();
                move || format!("mate-row {name}")
            })
            .w_full()
            .map(crate::ui::list_band)
            .pl(noshape_ui::tree_side(5., 0))
            .pr(noshape_ui::spaced(3.))
            .joined()
            .gap(noshape_ui::tree_gap(3.))
            .text_size(px(crate::ui::ROW_TEXT))
            .text_color(color)
            // A selected mate feature's row has the related line too, also a new one's (live assembly/305, feel3-1118 r8,
            // conflict/cf-2, gear/gr-0); an instance's doesn't.
            .when(selected, |d| crate::ui::related_line(d.bg(noshape_ui::role::state_selected())))
            .when(!selected && self.menu_on(&MenuRow::Mate(id)), |d| d.bg(noshape_ui::role::row_hover()))
            .when(!selected, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
            .child(div().id(SharedString::from(format!("mexp-{}", id.0))).w(noshape_ui::spaced(if flat { 0. } else { 12. })).when(!flat, noshape_ui::tree_fold).when(can_expand, |d| {
                noshape_ui::row_fold(d, crate::ui::glyph(if expanded { "expander-down" } else { "expander-right" }, 14., noshape_ui::role::icon_faint())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if !this.ui.expanded_mates.remove(&id) {
                        this.ui.expanded_mates.insert(id);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
            }))
            // Live (request 1559, cf-6): a failing feature's icon carries the
            // red "!" disc at its lower right.
            .child(
                div()
                    .flex_none()
                    .relative()
                    .map(noshape_ui::tree_sign)
                    .when(dim, |d| d.opacity(noshape_ui::muted(0.5)))
                    .child(crate::ui::marked_icon(&icon, 14., noshape_ui::t().size.xs.height, (!ok && !inactive).then_some(crate::ui::IconMark::Error), cx))
                    .when(!ok && !inactive, |d| d.child(crate::ui::error_mark(0., cx))),
            )
            .child(match self.rename_field(behaviors::RenameRow::Feature(id), cx) {
                Some(field) => field,
                None => suppressed_text(div().flex_1().truncate().when(inactive, |d| d.italic()), suppressed).child(crate::ui::user_text(name.clone())).into_any_element(),
            })
            .when(has_limits, |d| {
                let n = name.clone();
                d.child(div().id(SharedString::from(format!("mlim-{}", id.0))).child(crate::assets::icon(&icon_path("mate-limits"), 12., cx)).tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(format!("{n} has limits")).build(w, cx)))
            })
            .when_some(hidden.filter(|_| !being_made), |d, hidden| {
                // Eye icon (shown on hover, or always while hidden) toggles the mate indicator.
                d.child(
                    div()
                        .opacity(0.)
                        .group_hover(SharedString::from(format!("mate-row-{}", id.0)), |d| d.opacity(1.))
                        .child(crate::ui::row_eye(SharedString::from(format!("meye-{}", id.0)), hidden, noshape_ui::spaced(3.), Some(if hidden { "Show" } else { "Hide" }), cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            this.set_mates_hidden(vec![id], !hidden, cx);
                        }))),
                )
            })
            // No row tooltip while a context menu is open (it would cover the menu).
            // A mate's, in error too: its flyout under its tooltip's first line (live2 asm-feel (1), errors-1118 tips);
            // another row's: its tip in the flyout's bar.
            .map(|d| match (tip.filter(|_| !crate::os_menu::is_open(cx)), flyout) {
                (Some(m), Some((head, rows))) => crate::assembly_flyout::with_mate_flyout(d, head, rows, m),
                // (A group's or relation's: the same grey-blue bar right of the list, live2 asm-dialogs-1119 gok.)
                (Some(m), None) => crate::assembly_flyout::with_row_tip(d, m),
                (None, _) => d,
            })
            // Drag a row onto another of the same kind to reorder (Onshape).
            .on_drag(behaviors::MateDrag { id, label: name.clone().into() }, |d, _, _, cx| cx.new(|_| d.clone()))
            .map(|d| noshape_ui::drops_above::<behaviors::MateDrag, _>(d, format!("mate-row-{}", id.0), move |st| st.border_t_2().border_color(accent)))
            .on_drop(cx.listener(move |this, d: &behaviors::MateDrag, _, cx| {
                if d.id != id {
                    this.edit("Reorder", cx, |a| {
                        a.move_feature_before(d.id, id);
                    });
                }
            }))
            .on_hover(cx.listener(move |this, h: &bool, _, cx| this.list_row_hover(ListRow::Mate(id), *h, cx)))
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                if ev.click_count() >= 2 {
                    this.edit_mate(id, window, cx);
                    return;
                }
                // Configure assembly features: a click opens the mate's
                // parameters for picking (live 194).
                if this.ui.cfg_mode.is_some() && this.configure_pick_mate(id, window, cx) {
                    return;
                }
                if this.pick_mode(cx).is_some() {
                    return;
                }
                if this.relation.is_some() {
                    // Relation dialog: clicking a mate fills the next mate field.
                    this.pick_relation_mate(id, cx);
                    return;
                }
                // Animate: clicking the animated mate's row opens the DOF chooser.
                if this.anim.as_ref().is_some_and(|a| !a.preview && a.mate == id) {
                    this.open_dof_chooser(cx);
                    return;
                }
                // Ctrl+click or Cmd+click adds a mate to the selection (or takes
                // it out), on every OS (live's lists: `metaKey || ctrlKey`).
                let m = ev.modifiers();
                if (m.control || m.platform) && this.selected_mate.is_some_and(|s| s != id) {
                    if let Some(i) = this.ui.more_mates.iter().position(|x| *x == id) {
                        this.ui.more_mates.remove(i);
                    } else {
                        this.ui.more_mates.push(id);
                    }
                } else {
                    this.ui.more_mates.clear();
                    this.selected_mate = if this.selected_mate == Some(id) { None } else { Some(id) };
                }
                this.select_only(Vec::new());
                this.refresh_scene(false, cx);
                cx.notify();
            }));
        let view = cx.entity();
        let main = row
            .os_context_menu(move |menu, window, cx| {
                view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Mate(id), cx));
                let v = view.read(cx);
                let many: Vec<MateId> = v.selected_mate.into_iter().flat_map(|s| std::iter::once(s).chain(v.ui.more_mates.iter().copied())).collect();
                let entries = if many.len() > 1 && many.contains(&id) { v.mates_menu(many, cx) } else { v.mate_menu(id, cx) };
                fill_menu(menu, entries, view.clone(), window, cx)
            })
            .into_any_element();
        if !(expanded && can_expand) {
            return main;
        }
        // Implicit mate connectors are listed under the mate that uses them.
        let mut col = v_flex().gap_px().child(main);
        for (k, (label, _)) in implicit.into_iter().enumerate() {
            col = col.child(
                h_flex()
                    .id(SharedString::from(format!("mimp-{}-{k}", id.0)))
                    .h(noshape_ui::md(22.))
                    .pl(noshape_ui::spaced(32.))
                    .gap(noshape_ui::room(5.25))
                    .rounded(noshape_ui::corner(3.5))
                    .map(noshape_ui::row_scale)
                    .when(noshape_ui::floating(), noshape_ui::list_item)
                    .text_size(noshape_ui::text_step(10.5))
                    .text_color(noshape_ui::role::text_secondary())
                    .hover(|d| d.bg(noshape_ui::role::state_hover()))
                    .child(crate::assets::icon(&icon_path("mate-connector"), 12., cx))
                    .child(div().flex_1().truncate().child(crate::ui::user_text(label)))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        let new = if *h { Some(id) } else { None };
                        if this.list_hover_mate != new {
                            this.list_hover_mate = new;
                            this.refresh_scene(false, cx);
                        }
                    })),
            );
        }
        col.into_any_element()
    }

    /// Top-level assembly row (click selects every instance; its menu has Unfix all, Expand all...).
    fn assembly_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        // Live (A15): the root row highlights when it was clicked, not
        // whenever every instance happens to be selected.
        let all_selected = self.ui.root_selected && self.assembly(cx).is_some_and(|a| !a.instances.is_empty() && a.instances.iter().all(|i| self.selected.contains(&i.id)));
        // Live (behaviours 1222, 13414; locale table): the fix-within icon
        // on the top row while something at this level is fixed.
        let grounded = self.assembly(cx).and_then(|a| {
            let fixed = a.fixed_instances().len();
            let to_origin = a.mates.iter().any(|m| !m.suppressed && m.mate_type == MateType::Fastened && (m.a.is_origin() || m.b.is_origin()));
            (fixed > 0).then_some(if fixed > 1 {
                "More than one part inside is fixed"
            } else if to_origin {
                "Contains both fixed part(s) and part(s) fastened to origin"
            } else {
                "Part(s) inside are fixed"
            })
        });
        // Live (qa5 A19): the root row carries an error badge while a feature
        // (or the pattern being defined) is in error.
        let creating = self.mate.as_ref().filter(|m| m.editing.is_none()).map(|m| m.dialog.read(cx).id);
        let has_error = self.result.has_errors_besides(creating)
            || self.pattern.as_ref().is_some_and(|s| s.editing.is_none() && self.pattern_from_session(s, cx).is_err());
        // (Live errors-1123 mates: "Assembly contains mate error" for a failed mate.)
        let error_tip = if self.result.mates.iter().any(|m| !m.ok) { "Assembly contains mate error" } else { "Assembly contains error" };
        let view = cx.entity();
        h_flex()
            .id("asm-top-row")
            .w_full()
            .map(crate::ui::list_band)
            // Live assembly/10: no caret column; icon x 47, name x 66.
            .pl(noshape_ui::tree_side(5., 0))
            .pr(noshape_ui::room(3.5))
            .gap(noshape_ui::tree_gap(4.))
            .text_size(px(crate::ui::ROW_TEXT))
            .text_color(noshape_ui::role::text_primary())
            .when(all_selected, |d| d.bg(noshape_ui::role::state_selected()))
            .when(self.menu_on(&MenuRow::Root), |d| d.bg(noshape_ui::role::state_hover()))
            .hover(|d| d.bg(noshape_ui::role::state_hover()))
            // Live (request 1559, cf-6): the error badge (the red ⬇ disc) sits
            // on the icon's lower right, 12 px from 7 px into it (errors-1123
            // mates); its tooltip (E15) "Assembly contains error".
            .child(
                div()
                    .w(noshape_ui::spaced(16.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .map(noshape_ui::tree_sign)
                    .relative()
                    .debug_selector(|| "asm-root-icon".into())
                    .child(crate::ui::marked_icon("assembly", 16., noshape_ui::t().size.xs.height, has_error.then_some(crate::ui::IconMark::ErrorWithin), cx))
                    .when(has_error, |d| d.child(crate::ui::error_within_mark(cx).id("asm-error").debug_selector(|| "asm-error".into()).tooltip(crate::ui::tooltip(error_tip)))),
            )
            .child(match self.rename_field(behaviors::RenameRow::Instance(InstanceId::ORIGIN), cx) {
                Some(field) => field,
                None => div().min_w_0().truncate().child(crate::ui::user_text(name)).into_any_element(),
            })
            // Grounded: something in the assembly is fixed (Onshape's arrow onto ground).
            .when_some(grounded, |d, tip| {
                d.child(crate::assembly_flyout::with_row_tip(
                    div()
                        .id("asm-grounded")
                        .debug_selector(|| "asm-grounded".into())
                        .relative()
                        .flex_none()
                        .child(crate::assets::icon(&icon_path("list-grounded"), 20., cx))
                        .when(tip == "More than one part inside is fixed", |d| d.child(fixed_warning_badge("asm-grounded-warning".into(), cx))),
                    tip.to_string(),
                ))
            })
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.select_root(cx);
                this.refresh_scene(false, cx);
                cx.notify();
            }))
            .os_context_menu(move |menu, window, cx| {
                view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Root, cx));
                let entries = view.read(cx).assembly_menu(cx);
                fill_menu(menu, entries, view.clone(), window, cx)
            })
            .into_any_element()
    }

    /// The assembly itself selected, by its row in the list or in the BOM table.
    pub(super) fn select_root(&mut self, cx: &App) {
        let all = self.assembly(cx).map(|a| a.instances.iter().filter(|i| a.generated_by(i.id).is_none()).map(|i| i.id).collect()).unwrap_or_default();
        self.select_only(all);
        self.selected_mate = None;
        self.ui.root_selected = true;
    }

    /// Read-only description of a mate's offsets and limits (row tooltip).
    fn mate_tooltip(&self, m: &Mate) -> String {
        self.mate_tooltip_with(m, self.mate_fault(m.id))
    }

    /// Why a mate failed or is inactive (true).
    fn mate_fault(&self, id: MateId) -> Option<(bool, String)> {
        self.result.mates.iter().find(|s| s.id == id).and_then(|s| s.message.clone().map(|e| (s.inactive, e)))
    }

    fn mate_tooltip_with(&self, m: &Mate, fault: Option<(bool, String)>) -> String {
        // Live: "<name> (Hidden)" / "<name> has error: <message> (Hidden)",
        // then the mate's parameter summary.
        // Live E4: "Revolute 2 (Inactive: One or more instances is suppressed) (Hidden)".
        let mut head = match fault {
            Some((true, e)) => format!("{} (Inactive: {e})", m.name),
            Some((false, e)) => format!("{} has error: {e}", m.name),
            None => m.name.clone(),
        };
        // Live2 fields.json mateList.suppressed: "Fastened 1 (Suppressed)".
        if m.suppressed {
            head.push_str(" (Suppressed)");
        }
        if m.hidden || !self.show_mates {
            head.push_str(" (Hidden)");
        }
        // Then the dialog's rows by their labels: the type, its checkboxes (live: "Revolute" / "Offset" / "Limits",
        // "Tangent propagation"; behaviours 8733, E9; Simulation is left out), a set offset with its values.
        let t = m.mate_type;
        let mut lines = vec![head, t.name().to_string()];
        if t == MateType::Tangent {
            lines.push("Tangent propagation".into());
        }
        let (ox, oy, oz, orot) = noshape_model::assembly::eval::offset_axes(t);
        let mut offs: Vec<String> = Vec::new();
        for (label, e) in [("X", &m.offset_x), ("Y", &m.offset_y), ("Z", &m.offset_z)] {
            if let Some(e) = e.as_ref().filter(|e| !e.text.trim().is_empty()) {
                offs.push(format!("{label} {}", e.text));
            }
        }
        if let Some(e) = m.rotation.as_ref().filter(|e| !e.text.trim().is_empty()) {
            offs.push(format!("rotation {} about {}", e.text, ["X", "Y", "Z"][(m.rotation_axis as usize).min(2)]));
        }
        if ox || oy || oz || orot {
            lines.push(if offs.is_empty() { "Offset".into() } else { format!("Offset: {}", offs.join(", ")) });
        }
        // A set limit's values sit in the flyout's boxes, which live's recorder doesn't read (asm26-hinge-limits-ok s28).
        if !m.limits.is_empty() || !noshape_model::assembly::eval::limit_keys(t).is_empty() {
            lines.push("Limits".into());
        }
        lines.join("\n")
    }

    /// A mate's flyout (live2 asm-feel (1)): its tooltip's head, then its parameters read-only, only the type while they
    /// are all at their defaults and the mate regenerates (Revolute: "Revolute"; with Limits ticked: the type, Offset, Limits, each limit or "No
    /// minimum" / "No maximum"; Simulation is left out).
    fn mate_flyout(&self, m: &Mate) -> (String, Vec<crate::assembly_flyout::FlyRow>) {
        self.mate_flyout_with(m, self.mate_fault(m.id))
    }

    fn mate_flyout_with(&self, m: &Mate, fault: Option<(bool, String)>) -> (String, Vec<crate::assembly_flyout::FlyRow>) {
        use crate::assembly_flyout::FlyRow;
        let flagged = fault.is_some();
        let head = self.mate_tooltip_with(m, fault).lines().next().unwrap_or_default().to_string();
        let t = m.mate_type;
        let mut rows = vec![FlyRow::Text(t.name().to_string())];
        let set = |e: &Option<ExprValue>| e.as_ref().is_some_and(|e| !e.text.trim().is_empty());
        let offset = set(&m.offset_x) || set(&m.offset_y) || set(&m.offset_z) || set(&m.rotation);
        // (A Fastened lists its two at their defaults too: live errors-1118 tips, 10-24 "Fastened 1 (Hidden)"; so does a
        // failing or inactive mate, every row unticked: live errors-1123 mates.)
        if !(offset || !m.limits.is_empty() || t == MateType::Fastened || flagged) {
            return (head, rows);
        }
        let (ox, oy, oz, orot) = noshape_model::assembly::eval::offset_axes(t);
        if ox || oy || oz || orot {
            rows.push(FlyRow::Check("Offset".into(), offset));
        }
        if !noshape_model::assembly::eval::limit_keys(t).is_empty() {
            rows.push(FlyRow::Check("Limits".into(), !m.limits.is_empty()));
            for (_, l) in &m.limits {
                rows.push(FlyRow::Text(l.min.as_ref().map(|e| e.text.clone()).unwrap_or_else(|| "No minimum".into())));
                rows.push(FlyRow::Text(l.max.as_ref().map(|e| e.text.clone()).unwrap_or_else(|| "No maximum".into())));
            }
        }
        (head, rows)
    }

    /// A mate's row in Mate features (None when the filter hides it).
    /// A mate's list row, a ui-parity target (`mate:<name>`).
    fn mate_list_row(&self, m: &Mate, result: &AssemblyResult, cx: &mut Context<Self>) -> Option<AnyElement> {
        let name = m.name.clone();
        self.mate_list_row_inner(m, result, cx).map(|row| crate::ui_script::wrap_row(row, || format!("mate:{name}")))
    }

    fn mate_list_row_inner(&self, m: &Mate, result: &AssemblyResult, cx: &mut Context<Self>) -> Option<AnyElement> {
        let st = result.mates.iter().find(|s| s.id == m.id);
        let ok = st.is_none_or(|s| s.ok);
        let inactive = m.suppressed || st.is_some_and(|s| s.inactive);
        let hidden = m.hidden || !self.show_mates;
        if !self.feature_passes(noshape_model::assembly::ops::RowKind::Mate, &m.name, !ok, inactive, hidden, !m.limits.is_empty()) {
            return None;
        }
        // Live (asm-root-menu-expand-all): the children read "Mate connector".
        let implicit: Vec<(String, MateConnectorRef)> = m.connectors().filter(|c| c.connector.is_none() && !c.is_origin()).map(|c| ("Mate connector".to_string(), c.clone())).collect();
        Some(self.feature_row(
            FeatureRow { id: m.id, open: false, icon: mate_icon(m.mate_type), name: m.name.clone(), ok, inactive, suppressed: m.suppressed, message: st.and_then(|s| s.message.clone()), has_limits: !m.limits.is_empty(), hidden: Some(hidden), tooltip: Some(self.mate_tooltip(m)), flyout: Some(self.mate_flyout(m)), implicit },
            cx,
        ))
    }

    /// A pattern's row with, when expanded, its instances and its mates.
    #[allow(clippy::too_many_arguments)]
    /// A pattern's rows; false when the filter hides some of them.
    fn push_pattern_rows(&self, p: &InstancePattern, asm: &Assembly, result: &AssemblyResult, filtering: bool, rows: &mut Vec<AnyElement>, selected_row: &mut Option<usize>, cx: &mut Context<Self>) -> bool {
        let err = result.pattern_errors.iter().find(|(id, _)| *id == p.id).map(|(_, m)| m.clone());
        let named = self.feature_passes(noshape_model::assembly::ops::RowKind::Pattern, &p.name, false, p.suppressed, false, false);
        // Filtering (live, behaviours "qa (2026-10-27, P2) assembly instance
        // list: Filter by name finds pattern instances"): the pattern's
        // matching instances, under its row opened for them, and a "…" row
        // for its others (ASM-FILTER-PATTERN-INSTANCES: they were never found).
        if filtering {
            let hits: Vec<&Instance> = p.generated.iter().filter_map(|g| asm.instance(g.instance)).filter(|i| self.instance_passes(i, result.node(&[i.id]), cx)).collect();
            if hits.is_empty() {
                if named {
                    rows.push(self.pattern_row(p, err, false, cx));
                }
                return named && p.generated.is_empty();
            }
            let tree = !self.ui.filter_flat;
            if tree {
                rows.push(self.pattern_row(p, err, true, cx));
            }
            for inst in &hits {
                if selected_row.is_none() && self.selected.first() == Some(&inst.id) {
                    *selected_row = Some(rows.len());
                }
                rows.push(self.instance_row(result.node(&[inst.id]), Some(inst), vec![inst.id], usize::from(tree), cx));
            }
            if tree && hits.len() < p.generated.len() {
                rows.push(h_flex().h(px(crate::ui::row_h())).flex_none().pl(noshape_ui::tree_side(28. + 22., 2)).text_size(px(crate::ui::ROW_TEXT)).text_color(noshape_ui::role::text_primary()).child("...").into_any_element());
            }
            return true;
        }
        if !named {
            return false;
        }
        let open = self.expanded.contains(&vec![InstanceId(p.id.0)]);
        rows.push(self.pattern_row(p, err, open, cx));
        if open {
            for g in &p.generated {
                if let Some(inst) = asm.instance(g.instance) {
                    if selected_row.is_none() && self.selected.first() == Some(&inst.id) {
                        *selected_row = Some(rows.len());
                    }
                    rows.push(self.instance_row(result.node(&[inst.id]), Some(inst), vec![inst.id], 1, cx));
                }
            }
            // Live (qa5 asm-056): "Replicate 1 ▸ Part 3 <2>, ▸ Mate features (1)",
            // that folder collapsed at first.
            let mates: Vec<&Mate> = asm.pattern_mates(p).collect();
            if !mates.is_empty() && !filtering {
                let key = vec![InstanceId(p.id.0), MATE_FEATURES_COLLAPSED];
                let open = self.expanded.contains(&key);
                let pid = p.id;
                rows.push(
                    crate::ui::tree_row(SharedString::from(format!("pat-mates-{}", p.id.0)), false)
                        .pl(noshape_ui::tree_side(5. + 22., 1))
                        .cursor_pointer()
                        .child(crate::ui::caret(open))
                        .child(format!("Mate features ({})", mates.len()))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            let key = vec![InstanceId(pid.0), MATE_FEATURES_COLLAPSED];
                            if !this.expanded.remove(&key) {
                                this.expanded.insert(key);
                            }
                            cx.notify();
                        }))
                        .into_any_element(),
                );
                if open {
                    for m in mates {
                        if let Some(row) = self.mate_list_row(m, result, cx) {
                            rows.push(div().pl(mates_side(17. + 22., 1)).child(row).into_any_element());
                        }
                    }
                }
            }
        }
        true
    }

    /// The instance and pattern rows in the order they show in the list (as
    /// `render_list` lays them out): folders' and patterns' instances where
    /// expanded. Subassembly children select their top-level instance, so
    /// they add nothing here; folder rows aren't selectable (live: a Shift
    /// range onto "Mate features" adds nothing).
    fn visible_list_order(&self, cx: &App) -> Vec<ListItem> {
        let Some(asm) = self.assembly(cx) else { return Vec::new() };
        let filtering = !self.ui.filter.is_empty();
        let mut out = Vec::new();
        let mut shown_folders: HashSet<MateId> = HashSet::new();
        let mut shown_patterns: HashSet<MateId> = HashSet::new();
        let pattern = |p: &InstancePattern, out: &mut Vec<ListItem>| {
            out.push(ListItem::Pattern(p.id));
            if self.expanded.contains(&vec![InstanceId(p.id.0)]) {
                out.extend(p.generated.iter().map(|g| g.instance).filter(|id| asm.instance(*id).is_some()).map(ListItem::Instance));
            }
        };
        for inst in &asm.instances {
            if let Some(p) = asm.generated_by(inst.id) {
                if shown_patterns.insert(p.id) {
                    pattern(p, &mut out);
                }
                continue;
            }
            if !filtering && let Some(folder) = asm.folder_of_instance(inst.id) {
                if shown_folders.insert(folder.id) && self.expanded.contains(&vec![InstanceId(folder.id.0)]) {
                    out.extend(folder.instances.iter().copied().filter(|m| asm.instance(*m).is_some()).map(ListItem::Instance));
                }
                continue;
            }
            if self.instance_passes(inst, self.result.node(&[inst.id]), cx) {
                out.push(ListItem::Instance(inst.id));
            }
        }
        for p in asm.patterns.iter().filter(|p| !shown_patterns.contains(&p.id)) {
            pattern(p, &mut out);
        }
        out
    }

    /// The instance list (Onshape's "Instances" tree): only the rows on
    /// screen are built (a gpui `list` over row builders; pins-assembly-1000
    /// built all 1000 rows on every selection change).
    fn render_list(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(asm) = self.assembly(cx).cloned() else { return div().into_any_element() };
        let result = self.result.clone();
        let filtering = !self.ui.filter.is_empty();
        // Live assembly/753: with ≡ off (the default) the matches stay in
        // their tree, under the top row, and a "…" row stands for the rest.
        let tree = filtering && !self.ui.filter_flat;
        let mut rows: Vec<ListRowFn> = Vec::new();
        let mut selected_row: Option<usize> = None;
        // Top-level nodes by instance (`AssemblyResult::node` searches them in turn).
        let top: HashMap<InstanceId, &InstanceNode> = result.nodes.iter().filter_map(|n| Some((*n.path.first()?, n))).filter(|(_, n)| n.path.len() == 1).collect();
        if self.ui.cached_view {
            rows.push(Rc::new(|this: &mut Self, _: &mut Context<Self>| this.render_regenerating_row().unwrap_or_else(|| div().into_any_element())));
        }
        if !filtering || tree {
            rows.push(Rc::new(|this: &mut Self, cx: &mut Context<Self>| {
                let row = this.assembly_row(cx);
                crate::ui_script::wrap_row(row, || format!("instance:{}", this.doc.read(cx).session.doc.tab(this.tab).map(|t| t.name.as_str()).unwrap_or_default()))
            }));
        }
        if !filtering {
            rows.push(Rc::new(|this: &mut Self, cx: &mut Context<Self>| this.origin_row(cx)));
        }
        // An instance's row and, when it is expanded, its children (one item).
        let instance_rows = |rows: &mut Vec<ListRowFn>, id: InstanceId, depth: usize, children: bool| {
            rows.push(Rc::new(move |this: &mut Self, cx: &mut Context<Self>| {
                let inst = this.assembly(cx).and_then(|a| a.instance(id)).cloned();
                let result = this.result.clone();
                this.instance_row(result.node(&[id]), inst.as_ref(), vec![id], depth, cx)
            }));
            if children && top.get(&id).is_some_and(|n| self.expanded.contains(&n.path)) {
                rows.push(Rc::new(move |this: &mut Self, cx: &mut Context<Self>| {
                    let result = this.result.clone();
                    let mut out = Vec::new();
                    if let Some(n) = result.node(&[id]) {
                        this.push_children(n, depth + 1, &mut out, cx);
                    }
                    v_flex().children(out).into_any_element()
                }));
            }
        };
        // Rows made eagerly by a helper (a pattern's): one item, rebuilt when shown.
        let pattern_item = |rows: &mut Vec<ListRowFn>, pid: MateId| {
            rows.push(Rc::new(move |this: &mut Self, cx: &mut Context<Self>| {
                let (Some(asm), result) = (this.assembly(cx).cloned(), this.result.clone()) else { return div().into_any_element() };
                let Some(p) = asm.pattern(pid) else { return div().into_any_element() };
                let (mut out, mut sel) = (Vec::new(), None);
                let filtering = !this.ui.filter.is_empty();
                this.push_pattern_rows(p, &asm, &result, filtering, &mut out, &mut sel, cx);
                v_flex().children(out).into_any_element()
            }));
        };
        let mut shown_folders: HashSet<MateId> = HashSet::new();
        // Live (behaviours "skb (10-24) section base snap + move to origin"
        // (3)): a pattern's row sits in the instance order, where its first
        // instance is ("<3>, Linear pattern 1, <5>").
        let mut shown_patterns: HashSet<MateId> = HashSet::new();
        // Instances or patterns the filter hides: the "…" row stands for them
        // (live: none when only the Origin and the mates folder go).
        let mut hidden = false;
        // A pattern's rows are made once here for what they tell (hidden
        // rows, the selection's row), then again when shown.
        let pattern = |this: &Self, rows: &mut Vec<ListRowFn>, selected_row: &mut Option<usize>, p: &InstancePattern, cx: &mut Context<Self>| -> bool {
            let (mut out, mut sel) = (Vec::new(), None);
            let shown = this.push_pattern_rows(p, &asm, &result, filtering, &mut out, &mut sel, cx);
            if sel.is_some() && selected_row.is_none() {
                *selected_row = Some(rows.len());
            }
            pattern_item(rows, p.id);
            shown
        };
        for inst in &asm.instances {
            if let Some(p) = asm.generated_by(inst.id) {
                if shown_patterns.insert(p.id) {
                    hidden |= !pattern(self, &mut rows, &mut selected_row, p, cx);
                }
                continue;
            }
            // Folders show at the place of their first member (not while filtering).
            if !filtering && let Some(folder) = asm.folder_of_instance(inst.id) {
                if shown_folders.insert(folder.id) {
                    let fid = folder.id;
                    rows.push(Rc::new(move |this: &mut Self, cx: &mut Context<Self>| {
                        let f = this.assembly(cx).and_then(|a| a.folders.iter().find(|f| f.id == fid).cloned());
                        f.map(|f| this.folder_row(&f, cx)).unwrap_or_else(|| div().into_any_element())
                    }));
                    if self.expanded.contains(&vec![InstanceId(folder.id.0)]) {
                        for m in &folder.instances {
                            let Some(mi) = asm.instance(*m) else { continue };
                            if selected_row.is_none() && self.selected.first() == Some(&mi.id) {
                                selected_row = Some(rows.len());
                            }
                            instance_rows(&mut rows, mi.id, 1, true);
                        }
                    }
                }
                continue;
            }
            let node = top.get(&inst.id).copied();
            if !self.instance_passes(inst, node, cx) {
                hidden = true;
                continue;
            }
            if selected_row.is_none() && self.selected.first() == Some(&inst.id) {
                selected_row = Some(rows.len());
            }
            instance_rows(&mut rows, inst.id, 0, !filtering);
        }
        let folder_item = |rows: &mut Vec<ListRowFn>, fid: MateId| {
            rows.push(Rc::new(move |this: &mut Self, cx: &mut Context<Self>| {
                let f = this.assembly(cx).and_then(|a| a.folders.iter().find(|f| f.id == fid).cloned());
                f.map(|f| this.folder_row(&f, cx)).unwrap_or_else(|| div().into_any_element())
            }));
        };
        if !filtering {
            // Empty instance folders.
            for folder in asm.folders.iter().filter(|f| f.instances.is_empty() && f.features.is_empty()) {
                folder_item(&mut rows, folder.id);
            }
        } else {
            // Filtered rows are flat; `:folder` lists the folders.
            for folder in asm.folders.iter().filter(|f| self.folder_passes(f)) {
                folder_item(&mut rows, folder.id);
            }
        }
        // Patterns not placed with their instances (none generated) go last.
        for p in asm.patterns.iter().filter(|p| !shown_patterns.contains(&p.id)) {
            hidden |= !pattern(self, &mut rows, &mut selected_row, p, cx);
        }
        if self.pending_pattern_row(cx).is_some() {
            rows.push(Rc::new(|this: &mut Self, cx: &mut Context<Self>| this.pending_pattern_row(cx).unwrap_or_else(|| div().into_any_element())));
        }
        // The mates folder and its rows (and the filter's "…"): one item.
        rows.push(Rc::new(move |this: &mut Self, cx: &mut Context<Self>| v_flex().w_full().children(this.mates_section(hidden, cx)).into_any_element()));
        // The list keeps its scroll position across rebuilds.
        let state = self.ui.list_state.get_or_insert_with(|| ListState::new(0, ListAlignment::Top, noshape_ui::spaced(300.))).clone();
        if state.item_count() != rows.len() {
            let top = state.logical_scroll_top();
            state.reset(rows.len());
            state.scroll_to(top);
        } else {
            state.remeasure();
        }
        // Selecting in the graphics area scrolls the list to the row.
        if std::mem::take(&mut self.ui.scroll_to_selection)
            && let Some(ix) = selected_row
        {
            state.scroll_to_reveal_item(ix);
        }
        let rows = Rc::new(rows);
        let view = cx.entity();
        list(state, move |ix, _, cx| {
            let Some(f) = rows.get(ix).cloned() else { return div().into_any_element() };
            // The list drops an item's own margin: the column keeps the 1 px above and below a row's fill.
            v_flex().w_full().child(view.update(cx, |this, cx| f(this, cx))).into_any_element()
        })
        .size_full()
        .into_any_element()
    }

    /// The instance list's mate features folder, its rows and the filter's
    /// "…" (`hidden`: the instance rows had some hidden).
    fn mates_section(&mut self, hidden: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(asm) = self.assembly(cx).cloned() else { return Vec::new() };
        let result = self.result.clone();
        let filtering = !self.ui.filter.is_empty();
        let tree = filtering && !self.ui.filter_flat;
        let mut rows: Vec<AnyElement> = Vec::new();
        // Connectors, mates, relations and groups in creation order (their
        // ids count up; live request 1541: "Fastened 1 · Mate connector 1";
        // ASM-MC-LIST-ORDER: connectors came first).
        let mut items: Vec<(MateId, AnyElement)> = Vec::new();
        for c in &asm.connectors {
            let st = result.connectors.iter().find(|s| s.id == c.id);
            let msg = st.and_then(|s| s.message.clone());
            if !self.feature_passes(noshape_model::assembly::ops::RowKind::Connector, &c.name, msg.is_some(), c.suppressed, c.hidden, false) {
                continue;
            }
            let row = self.connector_row(c, msg, cx);
            items.push((c.id, crate::ui_script::wrap_row(row, || format!("mate:{}", c.name))));
        }
        for m in &asm.mates {
            // Live (qa5 asm-056): a pattern's mates are listed under its row.
            if !filtering && asm.mate_generated_by(m.id).is_some() {
                continue;
            }
            if let Some(row) = self.mate_list_row(m, &result, cx) {
                items.push((m.id, row));
            }
        }
        for r in &asm.relations {
            let st = result.relations.iter().find(|s| s.id == r.id);
            let ok = st.is_none_or(|s| s.ok);
            let inactive = r.suppressed || st.is_some_and(|s| s.inactive);
            if !self.feature_passes(noshape_model::assembly::ops::RowKind::Relation, &r.name, !ok, inactive, false, false) {
                continue;
            }
            let icon = icon_path(relation_icon(r.relation_type));
            let row = self.feature_row(FeatureRow { id: r.id, open: false, icon, name: r.name.clone(), ok, inactive, suppressed: r.suppressed, message: st.and_then(|s| s.message.clone()), has_limits: false, hidden: None, tooltip: None, flyout: None, implicit: vec![] }, cx);
            items.push((r.id, crate::ui_script::wrap_row(row, || format!("mate:{}", r.name))));
        }
        // Live (behaviours "qa (2026-10-28, P3) assembly E2 follow-up"; GROUP-ROW-ERROR):
        // a group over mated members is red with the mates' error.
        const SAME_GROUP: &str = "Mate cannot be added between member of same group.";
        for g in &asm.groups {
            let members = asm.group_members(g);
            let err = asm.mates.iter().any(|m| {
                let i = m.instances();
                i.len() >= 2 && i.iter().all(|x| members.contains(x)) && result.mates.iter().any(|s| s.id == m.id && s.message.as_deref() == Some(SAME_GROUP))
            });
            if !self.feature_passes(noshape_model::assembly::ops::RowKind::Group, &g.name, err, g.suppressed, false, false) {
                continue;
            }
            // Live 1681 / 1694: a hidden group's row is grey, "Group 1
            // (Hidden)", as a hidden mate's; shown, black and just its name.
            // The group being edited: its row selected, the name bold black.
            let editing = self.ui.group.as_ref().is_some_and(|e| e.0 == Some(g.id));
            let hidden = (g.hidden || !self.show_mates) && !editing;
            let tail = if hidden { " (Hidden)" } else { "" };
            let tooltip = Some(if err { format!("{} has error: {SAME_GROUP}{tail}", g.name) } else { format!("{}{tail}", g.name) });
            let row = self.feature_row(FeatureRow { id: g.id, open: editing, icon: icon_path("group"), name: g.name.clone(), ok: !err, inactive: g.suppressed, suppressed: g.suppressed, message: err.then(|| SAME_GROUP.to_string()), has_limits: false, hidden: Some(hidden), tooltip, flyout: None, implicit: vec![] }, cx);
            let row = if editing { div().font_weight(noshape_ui::bold()).child(row).into_any_element() } else { row };
            // Live's runner finds a group's row as an instance list row too (asm418-group-row-menu s14).
            let row = crate::ui_script::wrap_row(row, || format!("mate:{}", g.name));
            items.push((g.id, crate::ui_script::wrap_row(row, || format!("instance:{}", g.name))));
        }
        items.sort_by_key(|(id, _)| id.0);
        let (mut mate_ids, mut mate_rows): (Vec<MateId>, Vec<AnyElement>) = items.into_iter().unzip();
        // Live: a new relation's row ("Gear 1", selected, bold) is in the
        // list while its dialog is open.
        let new_relation = self.relation.as_ref().filter(|r| r.editing.is_none()).map(|r| (r.kind, self.relation_name(cx)));
        if let Some((kind, name)) = new_relation.clone() {
            mate_rows.push(
                crate::ui::related_line(crate::ui::tree_row("rel-new", true))
                    .child(noshape_ui::tree_fold(div().w(noshape_ui::spaced(12.))))
                    .child(noshape_ui::tree_sign(div()).child(crate::assets::icon(&icon_path(relation_icon(kind)), 14., cx)))
                    .child(div().flex_1().truncate().font_weight(noshape_ui::bold()).child(crate::ui::user_text(name)))
                    .into_any_element(),
            );
            mate_ids.push(MateId(u64::MAX));
        }
        // Live (assembly/2219): a new mate's row ("Revolute 1", selected, red
        // until both connectors are picked) is in the list while its dialog
        // is open.
        let new_mate = self.mate.as_ref().filter(|m| m.editing.is_none()).map(|m| m.dialog.read(cx)).filter(|d| !asm.mates.iter().any(|m| m.id == d.id)).map(|d| (d.id, d.mate_type, d.name.clone(), d.a.is_some() && d.b.is_some() && !d.same_instance(), d.a.is_some() || d.b.is_some(), d.same_instance(), d.regen_error(cx).is_some()));
        if let Some((id, mate_type, name, complete, _, same, red)) = new_mate.clone() {
            let message = if same { Some(crate::assembly_mate_dialog::SAME_INSTANCE.to_string()) } else { (!complete).then(|| "Mate cannot resolve mate connectors.".to_string()) };
            let target = format!("mate:{name}");
            // Its tooltip is a saved mate's once both connectors are picked (live mistake-asm-spline-mate-same-part s7).
            let picked = self.mate.as_ref().and_then(|m| m.dialog.read(cx).picked_mate(cx));
            let fault = message.clone().map(|e| (false, e));
            let tooltip = picked.as_ref().map(|m| self.mate_tooltip_with(m, fault.clone()));
            let flyout = picked.as_ref().map(|m| self.mate_flyout_with(m, fault));
            // Live errors-1123 mates: red with its "!" while its title is (bad limits while creating).
            let row = self.feature_row(FeatureRow { id, open: true, icon: mate_icon(mate_type), name, ok: complete && !red, inactive: false, suppressed: false, message, has_limits: false, hidden: self.new_mate(cx).map(|d| d.hidden), tooltip, flyout, implicit: vec![] }, cx);
            // (Hoverable as the list's other mates: live mistake-asm-spline-mate-same-part s7 hovers it in error.)
            mate_rows.push(crate::ui_script::wrap_row(row, move || target));
            mate_ids.push(id);
        }
        // Live (asm-mate-connector-on-face): a new mate connector's row ("Mate connector 1", selected, red until its
        // origin is picked) is in the list while its dialog is open (not one opened from a mate's chip).
        let new_mc = self.mc.as_ref().filter(|s| !s.editing && s.for_mate.is_none() && !asm.connectors.iter().any(|c| c.id == s.id)).map(|s| (s.id, s.name.clone(), s.on.is_some() && s.pending_error().is_none()));
        if let Some((id, name, ok)) = new_mc.clone() {
            let row = self.feature_row(FeatureRow { id, open: true, icon: icon_path("mate-connector-assembly"), name, ok, inactive: false, suppressed: false, message: None, has_limits: false, hidden: None, tooltip: None, flyout: None, implicit: vec![] }, cx);
            mate_rows.push(row);
            mate_ids.push(id);
        }
        // Live 1693: a new group's row ("Group 1", grey, selected) is in the
        // list while its dialog is open; red bold with its "!" while its members are mated (live2 recheck-1119 (4)).
        let new_group = self.ui.group.as_ref().filter(|g| g.0.is_none()).map(|g| (asm.next_feature_name("Group"), g.1.clone()));
        if let Some((name, members)) = new_group.clone() {
            let err = asm.mates.iter().any(|m| {
                let i = m.instances();
                i.len() >= 2 && i.iter().all(|x| members.contains(x)) && result.mates.iter().any(|s| s.id == m.id && s.message.as_deref() == Some(SAME_GROUP))
            });
            let row = if err {
                let tooltip = Some(format!("{name} has error: {SAME_GROUP}"));
                let row = self.feature_row(FeatureRow { id: MateId(u64::MAX), open: true, icon: icon_path("group"), name, ok: false, inactive: false, suppressed: false, message: Some(SAME_GROUP.to_string()), has_limits: false, hidden: None, tooltip, flyout: None, implicit: vec![] }, cx);
                div().debug_selector(|| "group-new error".into()).font_weight(noshape_ui::bold()).child(row).into_any_element()
            } else {
                // No line under it, unlike a new mate's; red until the first pick (live2 hm1222-grprow).
                crate::ui::tree_row("group-new", true)
                    .debug_selector(|| if members.is_empty() { "group-new empty".into() } else { "group-new".into() })
                    .text_color(if members.is_empty() { noshape_ui::role::danger_text() } else { noshape_ui::role::text_faint() })
                    .font_weight(noshape_ui::bold())
                    .child(noshape_ui::tree_fold(div().w(noshape_ui::spaced(12.))))
                    .child(noshape_ui::tree_sign(div()).child(crate::assets::icon(&icon_path("group"), 14., cx)))
                    .child(div().flex_1().truncate().child(crate::ui::user_text(name)))
                    .into_any_element()
            };
            mate_rows.push(row);
            mate_ids.push(MateId(u64::MAX));
        }
        let mate_hidden = filtering && mate_ids.iter().filter(|id| id.0 != u64::MAX).count() < asm.connectors.len() + asm.mates.len() + asm.relations.len() + asm.groups.len();
        let mate_rows = if filtering { mate_rows } else { self.fold_mate_rows(&asm, mate_ids, mate_rows, cx) };
        // Onshape's instance list: the filter row, the "Instances (N)" header
        // with its new-folder button, then one tree that ends with the
        // collapsible "Mate features (N)" folder holding the mates.
        let mates_open = !self.expanded.contains(&vec![MATE_FEATURES_COLLAPSED]);
        let mate_count = asm.listed_mate_count() + usize::from(new_relation.is_some()) + usize::from(new_mate.is_some()) + usize::from(new_group.is_some()) + usize::from(new_mc.is_some());
        let creating = new_mate.as_ref().map(|m| m.0);
        let mate_error = result.mates.iter().any(|m| !m.ok && Some(m.id) != creating) || result.relations.iter().any(|r| !r.ok);
        if !filtering || (tree && !mate_rows.is_empty()) {
            let folder = crate::ui::tree_row("mates-folder", false)
                    // Live (ui-parity asm-fastened-two-faces): also while a new mate has a picked connector.
                    .when(self.selected_mate.is_some_and(|id| asm.mates.iter().any(|m| m.id == id)) || new_mate.as_ref().is_some_and(|m| m.4) || self.mate.as_ref().is_some_and(|m| m.editing.is_some()) || self.ui.np_driver.is_some() || !self.relation_picks().is_empty(), related_row)
                    .cursor_pointer()
                    .child(crate::ui::caret(mates_open))
                    // Live (request 1559, cf-6): a red ⬇ disc before the name
                    // while a mate is in error; its tooltip (E15) "Mate error".
                    .when(mate_error, |d| d.child(div().id("mates-error").flex_none().child(crate::assets::icon(&icon_path("regen-error"), 16., cx)).tooltip(crate::ui::tooltip("Mate error"))))
                    .child(div().flex_1().child(format!("Mate features ({mate_count})")))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let key = vec![MATE_FEATURES_COLLAPSED];
                        if !this.expanded.remove(&key) {
                            this.expanded.insert(key);
                        }
                        cx.notify();
                    }))
                    .into_any_element();
            rows.push(crate::ui_script::wrap_row(folder, || "instance:Mate features".into()));
        }
        if filtering && !tree {
            rows.extend(mate_rows);
        } else if mates_open && !mate_rows.is_empty() {
            // Live assembly/751, 753: the folder's rows hang off a 1 px #d7d7d7
            // line under its caret (x 9) that ends in an 8 px tick.
            rows.push(
                // (Each row spans the list, so its flyout starts right of it: live2 recheck-1119 (5) / (7).)
                v_flex()
                    .relative()
                    .w_full()
                    .children(mate_rows.into_iter().map(|r| div().w_full().pl(mates_side(17., 0)).child(r)))
                    .child(noshape_ui::list_guide(div().absolute().left(noshape_ui::spaced(9.)).top_0().bottom_0().w(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())))
                    .child(noshape_ui::list_guide(div().absolute().left(noshape_ui::spaced(5.)).bottom_0().w(noshape_ui::spaced(8.)).h(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())))
                    .into_any_element(),
            );
        }
        if tree && (hidden || mate_hidden) {
            // The "…" (live: text at x 28 of the list), past the rows shown.
            rows.push(h_flex().h(px(crate::ui::row_h())).flex_none().pl(noshape_ui::tree_side(28., 1)).text_size(px(crate::ui::ROW_TEXT)).text_color(noshape_ui::role::text_primary()).child("...").into_any_element());
        }
        rows
    }

    /// The head of the instance list: the configurations box, the filter
    /// and the "Instances (N)" row. Rendered with the view, outside the rows'
    /// cached slice, so the filter box's keystrokes and caret blinks leave
    /// the rows cached (the filter notifies them when it changes).
    /// The "Instances (N)" count: top-level rows, a pattern being defined counting its row (live extras-1118,
    /// "Instances (3)" for a block, a pin and the new red "Linear pattern 1").
    fn instance_count(&self, cx: &App) -> usize {
        let pending = usize::from(self.pattern.as_ref().is_some_and(|s| s.editing.is_none()));
        self.assembly(cx).map_or(0, |a| {
            let generated: std::collections::HashSet<InstanceId> = a.patterns.iter().flat_map(|p| p.generated.iter().map(|g| g.instance)).collect();
            top_level_rows(a.instances.iter().map(|i| i.id), &generated, a.patterns.len() + pending)
        })
    }

    fn render_list_head(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let instances = self.instance_count(cx);
        // A configured assembly: the Configurations box above the list (live 191).
        let mut head: Vec<AnyElement> = self.render_asm_config_box(cx).into_iter().collect();
        head.push(self.render_list_filter(cx));
        // Live assembly/752–753: no "Instances (N)" row while filtering.
        if !self.ui.filter.is_empty() {
            return head;
        }
        head.push(
            // Live assembly/10: like the Part Studio's "Features (n)" row.
            h_flex()
                .h(noshape_ui::md(30.))
                .flex_none()
                .pl(noshape_ui::tree_title(4.))
                .pr(noshape_ui::tree_title_end(6.))
                .justify_between()
                .child(div().text_size(px(crate::ui::ROW_TEXT)).font_weight(if noshape_ui::floating() { noshape_ui::medium() } else { noshape_ui::semibold() }).text_color(noshape_ui::role::text_primary()).child(format!("Instances ({instances})")))
                .child(
                    h_flex()
                        .gap(noshape_ui::room(3.5))
                        // New folder (around the selection, or empty).
                        .child(Button::new("asm-new-folder").child(crate::assets::icon("new-folder", 20., cx)).ghost().p_0().map(|b| noshape_ui::icon_square(b, 24., 24.)).tooltip("Create new folder").on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let ids = this.selected.clone();
                            this.folder_from_instances(ids, window, cx);
                        }))),
                )
                .into_any_element(),
        );
        head
    }

    // ------------------------------------------------------------ render: panels

    /// A panel's frame, `width` wide, with Onshape's grey × (`btn-close`, live dom dialog-animate).
    pub(super) fn panel_frame_with(title: &str, width: f32, body: impl IntoElement, close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, id: &'static str) -> Div {
        // Onshape dialog frame: white at 95%, no border or radius, 28 px header (§3.9).
        v_flex()
            .max_h(noshape_ui::text_line(560.))
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, width))
            .text_color(noshape_ui::role::text_primary())
            .child(
                h_flex()
                    .h(noshape_ui::md(28.))
                    .flex_none()
                    .pl(noshape_ui::spaced(6.))
                    // Live `ns-dialog-header`: white, 1 px `#d7d7d7` under it.
                    .bg(noshape_ui::role::surface_panel())
                    .map(|d| noshape_ui::line_over_fields(d, noshape_ui::role::border_subtle()))
                    .text_size(noshape_ui::text_step(13.))
                    .font_weight(noshape_ui::medium())
                    .map(noshape_ui::own_header)
                    .child(noshape_ui::form_title(div()).truncate().child(title.to_string()))
                    // Live (dom dialog-animate): an 11 px #333 × at opacity .5; the icon
                    // itself carries .58, so .86 here.
                    .child(Button::new(id).debug_selector(move || id.into()).ghost().child(crate::ui::glyph("close", 21., noshape_ui::role::text_primary())).map(|b| crate::ui_script::mark(b, || "button:close".into())).opacity(noshape_ui::whole(0.86)).p_0().rounded(noshape_ui::corner(0.)).map(|b| noshape_ui::header_end(noshape_ui::icon_square(b, 28., 28.))).on_click(close)),
            )
            .map(|d| {
                if !noshape_ui::floating() {
                    return d.child(body);
                }
                // In a low window its settings scroll.
                d.min_h_0().child(div().id("panel-settings").min_h_0().overflow_y_scroll().child(body))
            })
    }

    /// Onshape's floating mate toolbar after both connectors are picked:
    /// a drag handle (◻◻◻), the mate type select, flip, reorient, Solve,
    /// commit-and-new (green ✓) and cancel (✕).
    fn render_mate_hud(&self, at: DVec2, dialog: Entity<MateDialog>, cx: &mut Context<Self>) -> AnyElement {
        let t = dialog.read(cx).mate_type();
        let border = noshape_ui::role::border_field();
        let icon_btn = |id: &'static str, icon: &'static str, tip: &'static str, cx: &App| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .size(noshape_ui::item_height(28.))
                .when(noshape_ui::floating(), |d| d.flex_none())
                .flex()
                .items_center()
                .justify_center()
                .rounded(noshape_ui::corner(4.))
                .border_1()
                .border_color(border)
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::pane_button)
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                .tooltip(crate::ui::tooltip(tip))
                .child(crate::assets::icon(&icon_path(icon), 22., cx))
        };
        let d1 = dialog.clone();
        let types = [MateType::Slider, MateType::Cylindrical, MateType::Revolute, MateType::PinSlot, MateType::Planar, MateType::Ball, MateType::Fastened, MateType::Parallel];
        let type_select = Button::new("mate-hud-type")
            .custom(
                gpui_kit::component::button::ButtonCustomVariant::new(cx)
                    .color(gpui_kit::transparent_white())
                    .foreground(noshape_ui::role::text_primary().into())
                    .hover(gpui_kit::transparent_white())
                    .active(gpui_kit::transparent_white())
                    .shadow(false),
            )
            .w(noshape_ui::length::field_lg())
            .h(noshape_ui::md(26.))
            .px(noshape_ui::spaced(6.))
            .rounded_none()
            .border_b_1()
            .border_color(noshape_ui::role::border_subtle())
            .map(noshape_ui::choice_box)
            .tooltip("Mate type")
            .child(h_flex().w_full().child(div().flex_1().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(t.name())).child(crate::ui::menu_arrow("ui-caret-down", 8., noshape_ui::role::text_primary())))
            .os_dropdown_menu("mate-hud-type-dd", true, move |mut menu, _, _| {
                for mt in types {
                    let d = d1.clone();
                    menu = menu.item(crate::os_menu::OsMenuItem::new(mt.name()).icon_name(crate::assembly_mate_dialog::mate_icon_name(mt)).on_click(move |_, _, cx| d.update(cx, |d, cx| d.set_type(mt, cx))));
                }
                menu
            });
        let (grab, press) = (self.ui.hud_grab.clone(), self.ui.hud_grab.clone());
        let (d2, d3, d4) = (dialog.clone(), dialog.clone(), dialog);
        // Live2 (REQUESTS 18:20, mate-toolbar-flip-q.png): the 310×51 panel's top left ~12 px right of and 14 px
        // below the second pick, kept inside the graphics area (pushed in from the right edge, live 93). `at` and the
        // toolbar's place are both the graphics area's own coordinates.
        let size = self.viewport.read(cx).page_size();
        // New's is as wide as its buttons: about 340 px.
        let width = if noshape_ui::floating() { 340. } else { 310. };
        let x = (at.x + 12.).min(size.x - width - 10.).max(4.);
        let grip = f64::from(f32::from(noshape_ui::xs(12.)));
        let y = (at.y + 14.).min(size.y - 39. - grip - f64::from(noshape_ui::side_room(0.)) - 4.).max(4.);
        div()
            .id("mate-hud")
            .debug_selector(|| "mate-hud".into())
            .absolute()
            .left(px(x as f32))
            .top(px(y as f32))
            .when(!noshape_ui::floating(), |d| d.w(noshape_ui::text_width(310.)))
            .bg(noshape_ui::role::form_fill())
            .border_1()
            .border_color(border)
            .rounded(px(noshape_ui::t().radius.control))
            .map(noshape_ui::form_edge)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            // It follows the pointer from the press (gpui starts a drag only past its threshold).
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<HudDrag>, _, cx| {
                let (press, start) = *e.drag(cx).0.lock();
                let moved = e.event.position - press;
                if let Some(s) = &mut this.mate
                    && let Some(h) = &mut s.hud
                {
                    *h = start + DVec2::new(f64::from(f32::from(moved.x)), f64::from(f32::from(moved.y)));
                    cx.notify();
                }
            }))
            .child(
                // Drag handle header.
                div()
                    .id("mate-hud-drag")
                    .debug_selector(|| "mate-hud-drag".into())
                    .h(noshape_ui::xs(12.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_b_1()
                    .border_color(border)
                    .cursor_grab()
                    .text_size(noshape_ui::text_step(9.33))
                    .line_height(noshape_ui::text_line(11.))
                    .text_color(noshape_ui::role::text_primary())
                    .map(noshape_ui::grip)
                    // The anchor of the toolbar where it stands (inside the graphics), so it moves at once.
                    .on_mouse_down(MouseButton::Left, move |e, _, _| *press.lock() = (e.position, DVec2::new(x - 12., y - 14.)))
                    .on_drag(HudDrag(grab), |_, _, _, cx| cx.new(|_| HudDragGhost)),
            )
            .child(
                h_flex()
                    .h(noshape_ui::md(35.) + px(noshape_ui::side_room(0.)))
                    .pb(px(noshape_ui::side_room(0.)))
                    .px(px(noshape_ui::side_room(5.)))
                    .joined().gap(noshape_ui::between(3.))
                    .child(type_select.when(noshape_ui::floating(), |b| b.flex_none()))
                    .child(div().flex_1())
                    // Live mate-hud.txt: the same icon as the dialog's flip.
                    .child(icon_btn("mate-hud-flip", crate::assembly_mate_dialog::flip_icon_name(!d2.read(cx).flip_primary), "Flip primary axis", cx).on_click(move |_, _, cx| d2.update(cx, |d, cx| d.flip(cx))))
                    .child(icon_btn("mate-hud-reorient", "flip-circular-opposite", "Reorient secondary axis", cx).on_click(move |_, _, cx| d3.update(cx, |d, cx| d.reorient(cx))))
                    .child(
                        div()
                            .id("mate-hud-solve")
                            .debug_selector(|| "mate-hud-solve".into())
                            .when(noshape_ui::floating(), |d| d.flex_none())
                            .map(|d| crate::ui_script::mark(d, || "button:Solve full assembly".into()))
                            .h(noshape_ui::item_height(28.))
                            .px(noshape_ui::spaced(7.))
                            .flex()
                            .items_center()
                            .rounded(noshape_ui::corner(4.))
                            .border_1()
                            .border_color(noshape_ui::role::border_control())
                            .bg(noshape_ui::role::surface_panel())
                            .cursor_pointer()
                            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                            .text_size(noshape_ui::text_step(14.))
                            .text_color(noshape_ui::role::text_primary())
                            .map(noshape_ui::pane_button)
                            .tooltip(crate::ui::tooltip("Solve full assembly"))
                            .child("Solve")
                            .on_click(move |_, _, cx| d4.update(cx, |_, cx| cx.emit(MateDialogEvent::Solve)))
                            .map(|d| crate::ui_script::mark(d, || "button:Solve full assembly".into())),
                    )
                    .child(
                        div()
                            .id("mate-hud-ok")
                            .debug_selector(|| "mate-hud-ok".into())
                            .when(noshape_ui::floating(), |d| d.flex_none())
                            .map(|d| crate::ui_script::mark(d, || "button:Commit current mate and start a new mate".into()))
                            .size(noshape_ui::item_height(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(noshape_ui::corner(4.))
                            .bg(noshape_ui::role::success_fill())
                            .map(noshape_ui::page_accept)
                            .cursor_pointer()
                            .tooltip(crate::ui::tooltip("Commit current mate and start a new mate"))
                            .child(crate::ui::glyph("check", 18., noshape_ui::accept_ink(noshape_ui::role::text_on_accent())))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.accept_mate_and_new(window, cx)))
                            .map(|d| crate::ui_script::mark(d, || "button:Commit current mate and start a new mate".into())),
                    )
                    .child(
                        div()
                            .id("mate-hud-cancel")
                            .debug_selector(|| "mate-hud-cancel".into())
                            .when(noshape_ui::floating(), |d| d.flex_none())
                            .size(noshape_ui::item_height(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(noshape_ui::corner(4.))
                            .border_1()
                            .border_color(noshape_ui::role::border_control())
                            .bg(noshape_ui::role::surface_panel())
                            .cursor_pointer()
                            .map(noshape_ui::page_cancel_box)
                            .when(noshape_ui::floating(), |d| d.border_0())
                            .tooltip(crate::ui::tooltip("Cancel"))
                            .cursor(gpui_kit::CursorStyle::Arrow).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_mate(window, cx))),
                    ),
            )
            .into_any_element()
    }

    /// The Insert panel's catalog tree (see `AsmSlices::insert_body`).
    fn render_insert_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let query = self.ui.insert_query.trim().to_lowercase();
        let desc = self.ui.insert_memory.as_ref().is_some_and(|m| m.current_desc);
        let hit = |name: &str| query.is_empty() || name.to_lowercase().contains(&query);
        let (source, tab) = (self.ui.insert_source, self.ui.insert_tab);
        // Tree rows: expander, 70x40 thumbnail cell, name (13.33 px light).
        self.request_insert_thumbs(cx);
        // A hovered split button keeps its row untinted (live wf07 s19).
        let quiet: Vec<String> = self.ui.insert_cfg_btn_hover.map(|t| vec![format!("ins-ps-{t}"), format!("ins-asm-{t}")]).unwrap_or_default();
        let item_row = |id: SharedString, indent: f32, expander: Option<AnyElement>, icon: &'static str, thumb: Option<Arc<RenderImage>>, name: String, cx: &App| {
            let row_name = name.clone();
            let selector = format!("ins-row {name}");
            let lit = !quiet.iter().any(|q| q.as_str() == id.as_ref());
            h_flex()
                .id(id)
                .debug_selector(move || selector)
                .map(|d| crate::ui_script::mark(d, move || format!("list_row:{row_name}")))
                .flex_none()
                .h(noshape_ui::lg(40.))
                .pl(noshape_ui::spaced(4. + indent))
                .cursor_pointer()
                .map(noshape_ui::list_item)
                .when(lit, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                .child(div().w(noshape_ui::spaced(14.)).h_full().flex_none().flex().items_center().children(expander))
                .child(div().w(noshape_ui::text_width(70.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(match thumb {
                    Some(img) => gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                    None => crate::assets::icon(&icon_path(icon), 28., cx).into_any_element(),
                }))
                // Live (assembly/03): hovering a row shows its name in a tooltip.
                .tooltip(crate::ui::user_tooltip(name.clone()))
                .child(div().flex_1().min_w_0().pl(noshape_ui::spaced(4.)).truncate().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::light()).child(crate::ui::user_text(name)))
        };
        let mut body = v_flex().id("insert-body").size_full().overflow_y_scroll();
        if source == 2 {
            let (content, buttons) = if self.std_custom_on() { self.render_custom_content(window, cx) } else { self.render_standard_content(false, cx) };
            body = body.child(div().pt(noshape_ui::spaced(1.)).child(content));
            if let Some(buttons) = buttons {
                return v_flex().size_full().child(body.flex_1().min_h_0()).child(buttons).into_any_element();
            }
        } else if source == 1 {
            body = body.child(self.render_insert_other(window, cx));
        } else if tab == 0 {
            let mut any = false;
            for s in sort_by_name(self.catalog.studios.clone(), |s| &s.name, desc) {
                let studio_hit = hit(&s.name);
                // Type filters: none on shows everything, else the union of the
                // selected types (Parts, Sketches, Surfaces).
                let (only_parts, only_surfaces) = self.ui.insert_filter;
                let only_sketches = self.ui.insert_sketches;
                let composites_on = self.ui.insert_composites;
                // Flat patterns: none are listed, so it narrows to nothing.
                let any_filter = only_parts || only_surfaces || only_sketches || composites_on || self.ui.insert_flat;
                let is_composite = |p: &CatalogPart| s.composites.contains(&p.0);
                let kind_ok = |p: &CatalogPart| if is_composite(p) { composites_on } else { !any_filter || (only_parts && !p.3) || (only_surfaces && p.3) };
                // Composite parts first, then the parts (live 320).
                let mut parts: Vec<CatalogPart> = s.parts.iter().filter(|p| (studio_hit || hit(&p.1)) && kind_ok(p)).cloned().collect();
                parts.sort_by_key(|p| !is_composite(p));
                let sketches: Vec<(FeatureId, String)> = if !any_filter || only_sketches { s.sketches.iter().filter(|k| studio_hit || hit(&k.1)).cloned().collect() } else { Vec::new() };
                // A studio with no parts or sketches isn't listed, its name searched for or not (live2 errors-1119 q3).
                if parts.is_empty() && sketches.is_empty() && (!studio_hit || (s.parts.is_empty() && s.sketches.is_empty())) {
                    continue;
                }
                any = true;
                let s2 = s.clone();
                let open = !self.ui.insert_collapsed.contains(&s.tab) && !self.insert_rigid;
                let st = s.tab;
                // The chevron expands / collapses; the rest of the row inserts the studio.
                let expander = (!self.insert_rigid).then(|| {
                    div()
                        .id(SharedString::from(format!("ins-ps-exp-{}", s.tab)))
                        .size(noshape_ui::length::glyph_md())
                        .flex()
                        .items_center()
                        .justify_center()
                        .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 10., noshape_ui::role::text_primary()))))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if !this.ui.insert_collapsed.remove(&st) {
                                this.ui.insert_collapsed.insert(st);
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }))
                        .into_any_element()
                });
                let cfg_button = self.insert_config_button(s.tab, false, cx);
                body = body.child(item_row(SharedString::from(format!("ins-ps-{}", s.tab)), 0., expander, "part-studio", self.insert_dialog_thumb(s.tab, None), s.name.clone(), cx).children(cfg_button.map(|b| h_flex().flex_none().child(b).child(div().w(noshape_ui::spaced(4.))))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.insert_studio_parts(s2.clone(), cx))));
                if open && let Some(el) = self.render_insert_config(s.tab, window, cx) {
                    body = body.child(div().pl(noshape_ui::spaced(50.)).pr(noshape_ui::room(7.)).child(el));
                }
                if open && !self.insert_waits(s.tab) {
                    for part in parts {
                        let part2 = part.clone();
                        let tab = s.tab;
                        body = body.child(
                            Self::insert_part_row(item_row(SharedString::from(format!("ins-part-{}-{}", s.tab, part.0)), 22., None, if s.composites.contains(&part.0) { "composite-part" } else if part.3 { "surface-body" } else { "part" }, self.insert_dialog_thumb(s.tab, Some(&part.0)), part.1.clone(), cx), Some(tab), cx, move |this, cx| this.insert_and_place(tab, Some(part2.clone()), cx)),
                        );
                    }
                    // Sketches are listed under the parts (live assembly/121).
                    for (feature, name) in sketches {
                        let tab = s.tab;
                        let n2 = name.clone();
                        let thumb = self.insert_dialog_thumb(s.tab, Some(&noshape_model::assembly::eval::sketch_body_id(feature)));
                        body = body.child(
                            Self::insert_part_row(item_row(SharedString::from(format!("ins-sk-{}-{}", s.tab, feature.0)), 22., None, "sketch", thumb, name, cx), Some(tab), cx, move |this, cx| this.insert_sketch(tab, feature, n2.clone(), cx)),
                        );
                    }
                }
            }
            if !any {
                body = body.child(if query.is_empty() { div().p(noshape_ui::room(7.)).text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_faint()).child("No Part Studios with parts.") } else { insert_no_match("No Part Studios match current search.") });
            }
        } else {
            let list = sort_by_name(self.catalog.assemblies.iter().filter(|(_, n)| hit(n)).cloned().collect(), |a| &a.1, desc);
            if list.is_empty() {
                body = body.child(if query.is_empty() { div().p(noshape_ui::room(7.)).text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_faint()).child("No Assemblies available.") } else { insert_no_match("No assemblies match current search.") });
            }
            for (tab, name) in list {
                let n2 = name.clone();
                let cfg_button = self.insert_config_button(tab, false, cx);
                body = body.child(item_row(SharedString::from(format!("ins-asm-{tab}")), 0., None, "assembly", None, name, cx).children(cfg_button.map(|b| h_flex().flex_none().child(b).child(div().w(noshape_ui::spaced(4.))))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.insert_assembly(tab, n2.clone(), cx))));
                // A configured assembly: its configuration inputs before inserting.
                if let Some(el) = self.render_insert_config(tab, window, cx) {
                    body = body.child(div().pl(noshape_ui::spaced(40.)).pr(noshape_ui::room(7.)).child(el));
                }
            }
        }
        body.into_any_element()
    }

    /// The Insert panel: its parts are cached views around the search box
    /// (`AsmSlices::insert_*`), so a keystroke or caret blink in the box
    /// rebuilds none of them.
    fn render_insert_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let s = self.slices(cx);
        let picking = self.picking_replacement();
        let source0 = self.ui.insert_source == 0;
        let row = || StyleRefinement::default().w_full().flex_none();
        let frame = v_flex()
            .id(if picking { "rep-picker" } else { "insert-panel" })
            .when(picking, |d| d.occlude().h(noshape_ui::text_line(559.)))
            .when(!picking, |d| d.h(noshape_ui::text_line(587.)))
            .w(noshape_ui::length::pane())
            .max_h_full()
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| this.insert_pressed_beside(window, cx)))
            .child(crate::cached_slice::Slice::sized(&s.insert_top, row(), cx))
            .children(if source0 { self.insert_search_box(cx) } else { None })
            .when(source0 && self.ui.insert_tab == 0, |d| d.child(crate::cached_slice::Slice::sized(&s.insert_filters, row(), cx)))
            // The catalog tree (the search notifies it).
            .child(s.insert_body.cached(StyleRefinement::default().w_full().flex_1().min_h_0()));
        if picking {
            frame.into_any_element()
        } else {
            frame.child(crate::cached_slice::Slice::sized(&s.insert_footer, row(), cx)).into_any_element()
        }
    }

    /// A part of the Insert panel (see `render_insert_panel`).
    fn render_insert_part(&mut self, part: InsertPart, cx: &mut Context<Self>) -> AnyElement {
        let (source, tab) = (self.ui.insert_source, self.ui.insert_tab);
        // Onshape dialog tabs: 12 px, the active one blue (500) with a 2 px
        // blue bottom line, a light gray line under the group.
        let dtab = |id: &'static str, label: &'static str, on: bool, w: f32, h: f32, cx: &mut Context<Self>, f: fn(&mut AsmUi)| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, move || format!("tab:{label}")))
                .w(px(w))
                .h(px(h))
                .px(noshape_ui::spaced(14.))
                .flex()
                .items_center()
                .justify_center()
                .text_center()
                .text_size(noshape_ui::text_step(12.))
                .line_height(noshape_ui::text_line(21.6))
                .cursor_pointer()
                .text_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_primary() })
                .when(on, |d| d.font_weight(noshape_ui::medium()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                .map(|d| noshape_ui::pane_tab(d, on))
                // 100 px tabs wrap their label on two lines (Onshape).
                .child(div().w_full().whitespace_normal().child(label))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    f(&mut this.ui);
                    cx.notify();
                }))
        };
        let group_line = noshape_ui::seam(noshape_ui::role::surface_well());
        let mut head = v_flex().flex_none().child(
            h_flex()
                .h(noshape_ui::xl(54.))
                .border_b_1()
                .border_color(group_line)
                .map(|d| noshape_ui::source_tabs(d, noshape_ui::side_room(0.))).child(noshape_ui::even_tab(dtab("ins-src-cur", "Current document", source == 0, 100., 54., cx, |u| u.insert_source = 0)))
                .child(noshape_ui::even_tab(dtab("ins-src-other", "Other documents", source == 1, 100., 54., cx, |u| u.insert_source = 1)))
                .child(noshape_ui::even_tab(dtab("ins-src-std", "Standard content", source == 2, 100., 54., cx, |u| u.insert_source = 2))),
        );
        if source == 0 {
            // Document name, workspace and the version buttons.
            let doc_name = self.doc.read(cx).name();
            let square = |id: &'static str, icon: &'static str, tip: &'static str, cx: &App| {
                div()
                    .id(id)
                    .map(|d| crate::ui_script::mark(d, move || format!("button:{tip}")))
                    .size(noshape_ui::item_height(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_control())
                    .cursor_pointer()
                    .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                    .map(noshape_ui::pane_button)
                    .child(crate::assets::icon(&icon_path(icon), 20., cx))
                    .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(tip).build(w, cx))
            };
            head = head
                .child(
                    h_flex()
                        .h(noshape_ui::lg(40.))
                        .px(px(noshape_ui::side_room(6.)))
                        .joined()
                        .gap(noshape_ui::between(6.))
                        .border_b_1()
                        .border_color(group_line)
                        .map(noshape_ui::document_row)
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .pl(noshape_ui::text_inset())
                                .child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).line_height(noshape_ui::text_line(19.)).child(crate::ui::user_text(doc_name)))
                                .child(h_flex().gap(noshape_ui::room(3.5)).opacity(noshape_ui::muted(0.5)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(16.)).child(crate::ui::glyph("branch", 10., noshape_ui::role::text_primary())).child(noshape_store::DEFAULT_BRANCH_NAME)),
                        )
                        // Live ver-insert-create-version: the Insert dialog closes for Create version's (Cancel leaves neither).
                        .child(square("ins-create-version", "version", "Create version…", cx).on_click(cx.listener(|this, _: &ClickEvent, w, cx| {
                            this.close_insert(w, cx);
                            crate::assembly_hooks::create_version(this.doc.clone(), w, cx);
                        })))
                        .child(square("ins-version-graph", "version-graph", "Version graph", cx).on_click(|_, w, cx| w.dispatch_action(Box::new(crate::actions::ToggleVersionGraph), cx))),
                )
                .child(
                    h_flex()
                        .h(noshape_ui::md(32.))
                        .border_b_1()
                        .border_color(group_line)
                        .map(|d| noshape_ui::first_tabs(d, noshape_ui::side_room(0.), px(0.)))
                        .child(dtab("ins-tab-ps", "Part Studios", tab == 0, 150., 32., cx, |u| u.insert_tab = 0))
                        .child(dtab("ins-tab-asm", "Assemblies", tab == 1, 150., 32., cx, |u| u.insert_tab = 1)),
                );
            // The search box is the panel's own (see `render_insert_panel`).
            if part == InsertPart::Top {
                return v_flex().child(self.render_insert_header(cx)).child(head).into_any_element();
            }
            head = v_flex().flex_none();
            if tab == 0 {
                // Type filters (Parts, and Surfaces when there are any) and
                // "Insert entire Part Studio as rigid" at the right.
                let has_surfaces = self.catalog.studios.iter().any(|s| s.parts.iter().any(|p| p.3));
                // Live (assembly/01 vs 320): the Composite parts toggle only when a Part Studio has one.
                let has_composites = self.catalog.studios.iter().any(|s| !s.composites.is_empty());
                let has_sheet_metal = self.catalog.studios.iter().any(|s| s.sheet_metal);
                let fk = self.ui.insert_sketches;
                let fc = self.ui.insert_composites;
                let (fp, fs) = self.ui.insert_filter;
                let rigid = self.insert_rigid;
                // Replace instance's picker (live 840): Parts, Sketches,
                // Surfaces, Flat patterns; no composite or rigid toggles.
                let picking = self.picking_replacement();
                let fl = self.ui.insert_flat;
                if picking {
                    head = head.child(
                        h_flex()
                            .h(noshape_ui::lg(42.))
                            .pt(noshape_ui::spaced(6.))
                            .px(px(noshape_ui::side_room(6.)))
                            .pb(noshape_ui::spaced(6.))
                            .joined()
                            .gap(noshape_ui::between(6.))
                            .border_b_1()
                            .border_color(noshape_ui::seam(noshape_ui::role::border_subtle()))
                            .child(panels::type_filter("rep-f-parts", "part", "Parts", fp, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.insert_filter.0 = !this.ui.insert_filter.0;
                                cx.notify();
                            })))
                            .child(panels::type_filter("rep-f-sketch", "insert-sketches", "Sketches", fk, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.insert_sketches = !this.ui.insert_sketches;
                                cx.notify();
                            })))
                            .child(panels::type_filter("rep-f-surf", "surface-body", "Surfaces", fs, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.insert_filter.1 = !this.ui.insert_filter.1;
                                cx.notify();
                            })))
                            .child(panels::type_filter("rep-f-flat", "flat-pattern", "Flat patterns", fl, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.insert_flat = !this.ui.insert_flat;
                                cx.notify();
                            }))),
                    );
                } else {
                head = head.child(
                    h_flex()
                        .h(noshape_ui::lg(42.))
                        .pt(noshape_ui::spaced(6.))
                        .px(px(noshape_ui::side_room(6.)))
                        .pb(noshape_ui::spaced(6.))
                        .joined()
                        .gap(noshape_ui::between(6.))
                        .border_b_1()
                        .border_color(noshape_ui::seam(noshape_ui::role::border_subtle()))
                        .child(panels::type_filter("ins-f-parts", "part", "Parts", fp, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.insert_filter.0 = !this.ui.insert_filter.0;
                            cx.notify();
                        })))
                        // Live 320: Parts, Composite parts (off), Sketches (off).
                        .when(has_composites, |d| {
                            d.child(panels::type_filter("ins-f-composite", "composite-part", "Composite parts", fc, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.insert_composites = !this.ui.insert_composites;
                                cx.notify();
                            })))
                        })
                        .child(panels::type_filter("ins-f-sketch", "insert-sketches", "Sketches", fk, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.insert_sketches = !this.ui.insert_sketches;
                            cx.notify();
                        })))
                        // Flat patterns only with a sheet metal model (live workflows-1123 16 s2: Parts and Sketches alone).
                        .when(has_sheet_metal, |d| {
                            d.child(panels::type_filter("ins-f-flat", "flat-pattern", "Flat patterns", fl, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.insert_flat = !this.ui.insert_flat;
                                cx.notify();
                            })))
                        })
                        .when(has_surfaces, |d| {
                            d.child(panels::type_filter("ins-f-surf", "surface-body", "Surfaces", fs, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.insert_filter.1 = !this.ui.insert_filter.1;
                                cx.notify();
                            })))
                        })
                        .child(div().flex_1())
                        .child(panels::type_filter("insert-rigid", "insert-rigid", "Insert entire Part Studio as rigid", rigid, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.insert_rigid = !this.insert_rigid;
                            cx.notify();
                        }))),
                );
                }
            }
        }
        match part {
            // Not the current document: no search box, the head is all top.
            InsertPart::Top => return v_flex().child(self.render_insert_header(cx)).child(head).into_any_element(),
            InsertPart::Filters => return head.into_any_element(),
            InsertPart::Footer => {}
        }
        // Footer: inserted count, then the gray "Undo to remove instances" info row.
        let inserted = self.inserted_count(cx);
        let footer = v_flex()
            .flex_none()
            // Live 610–611: no count on Other documents' category list (612:
            // shown again once a document is open).
            .when(!(self.ui.insert_source == 1 && self.ui.insert_other_doc.as_ref().is_none_or(|d| d.graph)) && self.ui.insert_source != 2, |d| d.child(h_flex().debug_selector(|| "ins-inserted".into()).h(px(if noshape_ui::floating() { 28. } else { 22. })).pr(px(noshape_ui::text_side(4.))).justify_end().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::semibold()).child(format!("Inserted: {inserted}"))))
            .when(self.ui.insert_source == 1 && self.ui.insert_other_doc.is_none(), |d| d.child(div().h(noshape_ui::spaced(22.))))
            .child(
                h_flex()
                    .h(noshape_ui::md(28.))
                    .pl(px(noshape_ui::text_side(5.)))
                    .pr(px(noshape_ui::side_room(5.)))
                    .gap(noshape_ui::between_words(3.))
                    .bg(noshape_ui::role::surface_well())
                    .border_t_1().border_color(noshape_ui::rule(noshape_ui::role::border_subtle()))
                    .map(noshape_ui::settings_foot)
                    .text_size(noshape_ui::text_step(12.))
                    .text_color(noshape_ui::role::text_secondary())
                    // Live 1667: a hint only (Ctrl+Z / the toolbar's Undo
                    // take the last insert out); clicking it does nothing.
                    .child(crate::ui::glyph("undo", 16., noshape_ui::role::text_secondary()))
                    .child(div().flex_1().child("Undo to remove instances"))
                    // Live dialog-assembly-insert: the 14 px help 4 px from the bottom right.
                    .relative()
                    .child(div().absolute().right(px(noshape_ui::side_room(4.))).bottom(noshape_ui::inset(4.)).child(props::help_dot("Inserting instances"))),
            );
        footer.into_any_element()
    }

    /// The Insert panel's title bar (or the replacement picker's).
    fn render_insert_header(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Replace instance's "Select replacement component" picker (live
        // 840–841): the same panel, 559 px, titled so, with only ✕ and no
        // Inserted / Undo footer.
        if self.picking_replacement() {
            return noshape_ui::form_header()
                        .child(noshape_ui::form_title(div()).truncate().child("Select replacement component"))
                        .child(
                            div()
                                .id("rep-picker-close")
                                .map(|d| noshape_ui::cancel_box(d, false))
                                .opacity(noshape_ui::whole(0.5))
                                .cursor_pointer()
                                .child(noshape_ui::cancel_sign(crate::os_ui::glyph(crate::os_ui::GLYPH_CLOSE, 20., noshape_ui::role::text_primary())))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    if let Some(s) = &mut this.replace_panel {
                                        s.picking = false;
                                    }
                                    cx.notify();
                                })),
                        )
                        .into_any_element();
        }
        let inserted = self.inserted_count(cx);
        // Header: title, green check (dim until something is inserted), red X.
                noshape_ui::form_header()
                    .child(noshape_ui::form_title(div()).truncate().child("Insert parts and assemblies"))
                    .child(
                        div()
                            .id("insert-ok")
                            .map(|d| noshape_ui::accept_box(d, inserted == 0, false))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.accept_insert(window, cx))),
                    )
                    .child(noshape_ui::form_cancel("insert-close", || crate::assets::icon("dialog-cancel", 24., cx).into_any_element()).cursor(gpui_kit::CursorStyle::Arrow).map(|b| crate::ui_script::mark(b, || "button:cancel".into())).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_insert(window, cx))))
                    .into_any_element()
    }

    /// The relation feature dialog (live behaviours.md "Assembly relation
    /// dialogs"): "<Type> 1" ✓ ✕, an unlabelled type select, the Mate(s)
    /// query, Relation ratio / Distance per revolution, ☐ Reverse direction.
    fn render_relation_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(r) = &self.relation else { return div().into_any_element() };
        let kind = r.kind;
        let name = self.relation_name(cx);
        let valid = self.relation_valid(cx);
        let ok_on = valid || r.changed();
        // Live E6 / E7: "Gear 3 did not regenerate properly: Gear relations
        // require two rotational degrees of freedom.", also while the mates
        // are missing (live's empty dialog).
        let title_tip = self
            .assembly(cx)
            .and_then(|a| noshape_ops::assembly::check_relation(a, kind, r.a, r.b).err())
            .map(|(typed, e)| if typed { e } else { noshape_model::assembly::eval::relation_requirement(kind).to_string() })
            .map(|e| format!("{name} did not regenerate properly: {e}"));
        let items = RELATION_KINDS.iter().map(|k| (SharedString::from(noshape_ops::assembly::relation_name(*k)), SharedString::from(noshape_ops::assembly::relation_name(*k)))).collect();
        self.relation_select.update(cx, |sel, _| sel.set_items(items, noshape_ops::assembly::relation_name(kind)));
        let select = div().w(noshape_ui::row_width(194.)).h(noshape_ui::select_height(28.)).child(self.relation_select.clone());
        let rows: Vec<AnyElement> = [r.a, r.b]
            .into_iter()
            .enumerate()
            .filter_map(|(slot, id)| {
                let m = self.assembly(cx)?.mate(id?)?;
                let label = noshape_ops::assembly::relation_mate_label(kind, slot, m.mate_type, &m.name);
                // Live (dom/dialog-relation-*-filled): the chip's tooltip is its
                // label, the × "Delete <label>" empties that slot.
                Some(
                    crate::os_ui::query_row(SharedString::from(format!("rel-mate-{slot}")), label.clone())
                        .tooltip(crate::ui::tooltip(label.clone()))
                        .child(
                            div()
                                .id(SharedString::from(format!("rel-mate-x-{slot}")))
                                .map(crate::os_ui::query_x)
                                .cursor_pointer()
                                .tooltip(crate::ui::tooltip(format!("Delete {label}")))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(r) = &mut this.relation {
                                        r.note();
                                        if slot == 0 {
                                            r.a = None;
                                        } else {
                                            r.b = None;
                                        }
                                    }
                                    this.refresh_scene(false, cx);
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                )
            })
            .collect();
        let value_label = noshape_ops::assembly::relation_value_label(kind);
        // Tab applies the value and takes the keyboard to Reverse direction (live asm-gear-relation-ratio-reverse).
        let value = crate::os_ui::param_row(
            value_label,
            crate::ui_script::mark(
                div().id("rel-value").w_full().tooltip(crate::ui::tooltip(format!("{value_label}: {}", r.ratio.read(cx).value()))).key_context("RelationValue").on_action(cx.listener(|this, _: &RelationValueTab, window, cx| {
                    this.relation_value_units(window, cx);
                    if let Some(r) = &mut this.relation {
                        r.apply_ratio(cx);
                        r.ratio_focused = false;
                    }
                    this.ui.checkbox_focus = Some("Reverse direction");
                    window.focus(&this.focus, cx);
                    cx.notify();
                })).child(crate::os_ui::input_h(Input::new(&r.ratio).appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::typed_side(3.)).when(noshape_ui::numbers_at_end(), |i| i.text_right()), 25.)),
                move || format!("field:{value_label}"),
            ),
        );
        let body = v_flex()
            .pb(noshape_ui::last_room(2.))
            .child(div().id("rel-type-field").tooltip(crate::ui::tooltip("Relation type")).child(select))
            // The Mate(s) field is active while the dialog is open.
            .child(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(crate::os_ui::query_box("rel-mates", "Mate(s)", true, rows)))
            .child(div().h(noshape_ui::spaced(5.)))
            .child(value)
            // Live dom/dialog-relation-*: the help ? at the right of the
            // Reverse direction row, 3 px above its bottom.
            .child(h_flex().items_end().child(crate::os_ui::param_checkbox("rel-rev", "Reverse direction", r.reverse).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(r) = &mut this.relation {
                    r.note();
                    r.reverse = !r.reverse;
                }
                // The clicked checkbox keeps the keyboard (live asm-linear-relation-reverse).
                this.ui.checkbox_focus = Some("Reverse direction");
                cx.notify();
            }))).child(div().flex_1()).child(div().mr(noshape_ui::inset(4.)).mb(noshape_ui::inset(3.)).child(crate::ui::help_mark("Relations", noshape_ui::role::icon_help()))));
        v_flex()
            .id("relation-dialog")
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::narrow_header()
                    .child(
                        div()
                            .id("rel-title")
                            .flex_1()
                            
                            
                            .text_color(if valid { noshape_ui::role::text_primary() } else { noshape_ui::role::danger_text() })
                            .truncate()
                            .map(|d| match title_tip {
                                Some(t) => d.tooltip(crate::ui::tooltip(t)),
                                None => d.tooltip(crate::ui::user_tooltip(name.clone())),
                            })
                            .child(crate::ui::user_text(name)),
                    )
                    .child(
                        div()
                            .id("rel-ok")
                            .map(|d| noshape_ui::accept_box(d, !ok_on, true))
                            .when(ok_on, |d| d.cursor_pointer())
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_relation(cx))),
                    )
                    .child(
                        div()
                            .id("rel-cancel")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.relation = None;
                                this.drop_visibility(cx);
                                this.ui.checkbox_focus = None;
                                this.ui.number_focus = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(body)
            .into_any_element()
    }

    /// The open relation dialog's feature name ("Gear 1"; an edited one keeps its own).
    fn relation_name(&self, cx: &App) -> String {
        let Some(r) = &self.relation else { return String::new() };
        let Some(a) = self.assembly(cx) else { return String::new() };
        match r.editing.and_then(|id| a.relations.iter().find(|x| x.id == id)) {
            Some(x) => x.name.clone(),
            None => a.next_feature_name(noshape_ops::assembly::relation_name(r.kind)),
        }
    }

    /// One table view per Variable Studio shown in this Assembly.
    fn sync_var_tables(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let studios: Vec<TabId> = noshape_model::variables::element_studios(&self.doc.read(cx).session.doc, self.tab).into_iter().filter(|r| r.external.is_none()).map(|r| r.studio).collect();
        self.var_tables.retain(|k, _| studios.contains(k));
        for s in studios {
            if !self.var_tables.contains_key(&s) {
                let (doc, host) = (self.doc.clone(), self.tab);
                let view = crate::assembly_hooks::variable_table(doc, s, host, window, cx);
                self.var_tables.insert(s, view);
            }
        }
    }

    /// Onshape's Assembly Variable table: the same docked panel as the Part
    /// Studio's (712 px, "Variable table" tab title, `#eee` footer with the
    /// "Create Variable Studio | ▴" split button and `?`), listing the
    /// Variable Studio tables inserted here.
    fn render_variables_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let refs = noshape_model::variables::element_studios(&self.doc.read(cx).session.doc, self.tab);
        let tables: Vec<AnyElement> = refs
            .iter()
            .enumerate()
            .filter_map(|(k, r)| match &r.external {
                // Another document's studio: read-only (Onshape).
                Some(_) => crate::assembly_hooks::readonly_variable_table(&self.doc, self.tab, r, k, refs.len(), window, cx),
                None => self.var_tables.get(&r.studio).map(|v| v.clone().into_any_element()),
            })
            .map(|t| div().pb(noshape_ui::spaced(10.)).child(t).into_any_element())
            .collect();
        let empty = tables.is_empty();
        crate::ui::right_docked_resizable(v_flex().id("asm-variables"))
            .debug_selector(|| "docked-pane".into())
            .occlude()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(crate::ui::RIGHT_GUTTER))
            .right_0()
            .bg(noshape_ui::role::surface_panel())
            .border_l_1()
            .border_color(noshape_ui::role::border_subtle())
            .map(noshape_ui::pane_side)
            .child(
                div().h(noshape_ui::md(30.)).flex_none().pt(noshape_ui::spaced(4.)).child(
                    div()
                        .h(noshape_ui::md(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_b_2()
                        .border_color(noshape_ui::role::accent_fill())
                        .text_size(noshape_ui::text_step(13.33))
                        .font_weight(noshape_ui::medium())
                        .text_color(noshape_ui::role::text_emphasis())
                        .map(noshape_ui::boxed_pane_name)
                        .child("Variable table"),
                ),
            )
            .child(
                v_flex()
                    .id("asm-variables-body")
                    .flex_1()
                    .p(noshape_ui::spaced(5.))
                    .map(|d| noshape_ui::pane_tables(d, 0.))
                    .overflow_y_scroll()
                    .children(tables)
                    .when(empty, |d| {
                        d.child(
                            v_flex()
                                .items_center()
                                .pt(px(noshape_ui::empty_top(120.)))
                                .gap(px(noshape_ui::empty_gap(10.)))
                                .child(crate::ui::empty_icon("variable-table", div().opacity(noshape_ui::whole(0.15)).child(crate::assets::icon("variable-table", 180., cx))))
                                .child(noshape_ui::empty_text(div().max_w(noshape_ui::text_width(400.) + px(noshape_ui::side_room(8.)) * 2.).px(px(noshape_ui::side_room(8.))).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).text_center()).child("Add variables to drive features in the Assembly.")),
                        )
                    }),
            )
            .child(
                h_flex()
                    .h(noshape_ui::lg(40.))
                    .flex_none()
                    .px(px(noshape_ui::side_room(10.)))
                    .bg(noshape_ui::role::surface_well())
                    .border_t_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(|d| noshape_ui::tables_foot(d, 0.))
                    .child(div().flex_1().flex().justify_center().child(crate::assembly_hooks::variable_panel_footer(self.doc.clone(), self.tab, cx)))
                    .child(crate::ui::help_mark("Variable tables", noshape_ui::role::icon_help_faint())),
            )
            .into_any_element()
    }

    /// The dialogs at the viewport's left (Insert, Mate, Relation, …) and
    /// what floats with them (the mate toolbar, the mass dialog's extras).
    /// Not cached: they hold the fields being typed in. Drawn by the
    /// workspace in front of this view (`front_host`): over the view cube
    /// (`under`), under the docked panes and menus (`overlay`).
    fn render_left_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        // Left column: insert panel / mate dialog / relation dialog / animation.
        // Live (dom dialog-assembly-insert, dialog-mate-*, dialog-animate): the
        // dialogs sit flush at the viewport's top left (x 246, y 79).
        let mut left = v_flex().id("asm-left-dialogs").debug_selector(|| "asm-left-dialogs".into()).occlude().min_h_0().gap(noshape_ui::room(7.));
        let mut any_left = false;
        if self.insert_open {
            left = left.child(self.render_insert_panel(cx));
            any_left = true;
        }
        if self.ui.std.editing.is_some() {
            left = left.child(self.render_standard_edit_panel(window, cx));
            any_left = true;
        }
        // A connector opened from the mate dialog's chip docks to its right
        // (live 578: the Mate connector dialog at x 467, beside the mate's).
        let mc_beside = self.mate.is_some() && self.mc.as_ref().is_some_and(|m| m.for_mate.is_some());
        if let Some((dialog, hud)) = self.mate.as_ref().map(|s| (s.dialog.clone(), s.hud)) {
            // Live (qa5 MT4): the chip whose connector the panel edits is bold.
            let editing = self.mc.as_ref().and_then(|m| m.for_mate);
            if dialog.read(cx).editing_field != editing {
                dialog.update(cx, |d, cx| {
                    d.editing_field = editing;
                    cx.notify();
                });
            }
            if mc_beside {
                let mc = self.render_mc_panel(cx);
                left = left.child(h_flex().items_start().gap(noshape_ui::between(1.)).child(dialog.clone()).child(mc));
            } else {
                left = left.child(dialog.clone());
            }
            any_left = true;
            if let Some(at) = hud.filter(|_| dialog.read(cx).connectors_complete()) {
                out.push(self.render_mate_hud(at, dialog, cx));
            }
        }
        if self.relation.is_some() {
            left = left.child(self.render_relation_panel(cx));
            any_left = true;
        }
        if self.anim.as_ref().is_some_and(|a| !a.preview) {
            left = left.child(self.render_anim_panel(cx));
            any_left = true;
        }
        if let Some(d) = self.render_folder_name(cx) {
            left = left.child(d);
            any_left = true;
        }
        if let Some(r) = self.render_reflection_dialog(window, cx) {
            left = left.child(r);
            any_left = true;
        }
        if let Some(z) = self.render_zebra_dialog(cx) {
            left = left.child(z);
            any_left = true;
        }
        // Interference detection opens at live's default place, not in the
        // left column: a 600 x 80 rect snapped to the graphics area's right
        // edge, left = W - 600, top = H - 401, the dialog at its top left
        // (behaviours.md, analysis/90–91; shared with the Part Studio).
        if let Some(d) = self.render_interference_dialog(cx) {
            out.push(div().absolute().right(noshape_ui::spaced(600. - 220.)).bottom(noshape_ui::spaced(401.)).w(noshape_ui::text_width(220.)).h_0().child(crate::ui::nudged_panel(d, self.ui.panels.get("asm-interference"))).into_any_element());
        }
        if self.ui.mass.is_some() {
            let mut els = self.render_mass_dialog(cx).into_iter();
            if let Some(dialog) = els.next() {
                left = left.child(crate::ui::nudged_panel(dialog, self.ui.panels.get("asm-mass")));
                any_left = true;
            }
            out.extend(els);
        }
        if self.mc.is_some() && !mc_beside {
            left = left.child(self.render_mc_panel(cx));
            any_left = true;
        }
        if self.pattern.is_some() {
            left = left.child(self.render_pattern_panel(cx));
            any_left = true;
        }
        if let Some(d) = self.render_derived_mirror_panel(cx) {
            left = left.child(d);
            any_left = true;
        }
        if self.config_panel.is_some() {
            left = left.child(self.render_config_panel(cx));
            any_left = true;
        }
        if self.replace_panel.is_some() {
            // The picker beside it moves with the dialog.
            let el = self.render_replace_panel(cx);
            left = left.child(crate::ui::nudged_panel(el, self.ui.panels.get("asm-replace")));
            any_left = true;
        }
        if self.step_edit.is_some() {
            left = left.child(self.render_step_edit(cx));
            any_left = true;
        }
        if self.ui.display_states {
            left = left.child(self.render_display_states(cx));
            any_left = true;
        }
        if self.ui.group.is_some() {
            left = left.child(self.render_group_dialog(cx));
            any_left = true;
        }
        if let Some(el) = self.render_np_driver(cx) {
            left = left.child(el);
            any_left = true;
        }
        if let Some(el) = self.render_ps_in_context_dialog(cx) {
            left = left.child(el);
            any_left = true;
        }
        if let Some(el) = self.render_reference_manager(cx) {
            left = left.child(el);
            any_left = true;
        }
        if let Some(el) = self.render_dynamic_suppression(cx) {
            left = left.child(el);
            any_left = true;
        }
        if let Some(el) = self.render_named_views(cx) {
            left = left.child(crate::ui::nudged_panel(el, self.ui.panels.get("asm-named-views")));
            any_left = true;
        }
        // Graphics preferences (Camera and render options), in the dialog place.
        if let Some((d, _)) = &self.ui.graphics_dialog {
            left = left.child(d.clone());
            any_left = true;
        }
        if let Some(el) = self.render_section(cx) {
            left = left.child(crate::ui::nudged_panel(el, self.ui.panels.get("asm-section")));
            any_left = true;
        }
        if let Some(el) = self.render_isolate_panel(cx) {
            left = left.child(crate::ui::nudged_panel(el, self.ui.panels.get("asm-isolate")));
            any_left = true;
        }
        // ☰ › Print… (live studios 2349): the panel in the dialogs' place, its frame over the graphics.
        if let Some(state) = &self.print {
            out.push(crate::print_setup::frame(&state.setup, &self.viewport, cx));
            left = left.child(crate::print_setup::panel(state, &cx.entity(), Self::on_print_action));
            any_left = true;
        }
        if self.ui.left_open != any_left {
            self.ui.left_open = any_left;
            let inset = if any_left { f64::from(f32::from(noshape_ui::beside_form(244.))) } else { 0.0 };
            self.viewport.update(cx, |vp, _| vp.fit_inset_left = inset);
        }
        if any_left {
            out.push(noshape_ui::form_ended(left, 1., 3.).into_any_element());
        }
        out
    }

    /// ☰ › Print… (live studios 2349): the Print setup panel and its frame over the graphics.
    pub fn open_print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.print = Some(crate::print_setup::PrintPanel::open(window, cx));
        cx.notify();
    }

    fn on_print_action(&mut self, a: crate::print_setup::Action, window: &mut Window, cx: &mut Context<Self>) {
        use crate::print_setup::Action;
        let Some(state) = &mut self.print else { return };
        match a {
            Action::Print | Action::Download => {
                let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_else(|| "Assembly".into());
                let setup = state.setup.clone();
                let source = crate::print_setup::source(self, &self.viewport.clone(), Self::rebuild_scene_for_print, cx);
                crate::print_setup::export(&self.doc, a == Action::Print, source, &setup, &name, window, cx);
                self.print = None;
                window.focus(&self.focus, cx);
            }
            Action::Close => {
                self.print = None;
                window.focus(&self.focus, cx);
            }
            _ => state.apply(a),
        }
        cx.notify();
    }

    fn render_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        if let Some(m) = self.loading_message() {
            out.push(crate::display_cache::loading_overlay(m));
        }
        let docked = |pane: AnyElement| {
            let frame = div().debug_selector(|| "docked-pane".into()).absolute().top_0().bottom_0().left(px(crate::ui::RIGHT_GUTTER - 1.)).right_0().border_l_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::pane_side);
            crate::ui::beside_right_panel(true, None, Some(frame.child(pane).into_any_element())).into_any_element()
        };
        if self.panel == Some(SidePanel::Variables) {
            let pane = self.render_variables_panel(window, cx);
            out.push(crate::ui::beside_right_panel(true, None, Some(pane)).into_any_element());
        } else if self.panel == Some(SidePanel::Configurations) {
            out.push(docked(self.render_asm_config_panel(window, cx)));
        } else if self.panel == Some(SidePanel::Bom) {
            // Docked 712 px pane, like the variable table (live 181).
            out.push(docked(self.render_bom_panel(window, cx)));
        } else if self.panel == Some(SidePanel::Positions) {
            // Docked 712 px pane, like the variable table (live 150).
            out.push(docked(self.render_np_pane(window, cx)));
        } else if self.panel == Some(SidePanel::Explode) {
            // Docked 712 px pane (live 181-strip-exploded-views).
            out.push(docked(self.render_explode_panel(cx)));
        }
        if let Some(el) = self.render_section_value(cx) {
            out.push(el);
        }
        if let Some(el) = self.render_manip_value(cx) {
            out.push(el);
        }
        // Shift+R (live keys-1118): the Part Studio's "Viewing in high quality" bar at the graphics area's top.
        if self.ui.high_quality {
            let bar = crate::os_ui::high_quality_bar(cx.listener(|this, _: &ClickEvent, w, cx| this.on_camera_action(crate::camera_menu::Action::HighQuality, w, cx)));
            out.push(div().absolute().top_0().left_0().right_0().flex().justify_center().child(bar).into_any_element());
        }
        if let Some(el) = self.render_cfg_toast(cx) {
            out.push(el);
        }
        if self.explode.is_some() && !self.explode_edit {
            out.push(div().absolute().bottom(noshape_ui::room(10.5)).right(noshape_ui::room(10.5)).px(noshape_ui::room(7.)).py(noshape_ui::room(3.5)).rounded(noshape_ui::corner(5.25)).bg(with_alpha(noshape_ui::role::accent_fill(), 0.25)).text_size(noshape_ui::text_step(10.5)).map(noshape_ui::page_card).child("Exploded view").into_any_element());
        }
        // The next waiting notice once the slot is empty (live dx/toast-stack-1125).
        self.toasts.pump(&mut self.message);
        let mut top = None;
        if let Some((err, msg)) = self.message.clone() {
            // Info notices fade after 5 s like the Part Studio's, or what their link says (errors stay until dismissed;
            // qa4: a notice must not linger).
            // (The zoom-window prompt goes with its mode instead.)
            let fading = (msg.clone(), self.toasts.turn());
            if !err && msg != ZOOM_WINDOW_PROMPT && self.ui.msg_fading.as_ref() != Some(&fading) {
                self.ui.msg_fading = Some(fading.clone());
                let stays = self.doc.read(cx).notice_link(&msg).map_or(Duration::from_secs(5), |l| l.stays);
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(stays).await;
                    let _ = this.update(cx, |this: &mut Self, cx| {
                        if this.ui.msg_fading.as_ref() == Some(&fading) && this.message.as_ref().is_some_and(|(e, t)| !*e && *t == fading.0) {
                            this.message = None;
                            this.ui.msg_fading = None;
                            this.doc.update(cx, |d, cx| d.end_notice(&fading.0, cx));
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            // Onshape's message bubble, top center of the viewport.
            let view = cx.entity();
            top = Some(
                crate::doc_model::notice_bubble("asm-toast", asm_bubble_kind(&err), msg.to_string(), &self.doc, move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                    view.update(cx, |this, cx| {
                        this.message = None;
                        cx.notify();
                    })
                }, cx)
                .into_any_element(),
            );
        }
        let prompt = self.interference_bubble(cx);
        if let Some(toasts) = crate::toasts::column_with_prompt(top, prompt) {
            out.push(
                div()
                    .absolute()
                    .top(noshape_ui::spaced(9.))
                    .left_0()
                    .right_0()
                    // Centered on the window (live), not the graphics area.
                    .pr(px(crate::ui::rail_w() + if self.ui.list_collapsed { 0. } else { crate::ui::left_panel_w(self.tab) }))
                    .flex()
                    .justify_center()
                    .child(toasts)
                    .into_any_element(),
            );
        }
        // The Insert dialog's or Edit Part Studio instance's ✕ / Esc (live session-asm-1119 2b, hm1227-asm-rigid-edit3): blue, top centre, with Restore.
        if let Some(message) = self.ui.cancelled.as_ref().map(|c| c.message) {
            let view = cx.entity();
            let close = cx.entity();
            out.push(
                div()
                    .absolute()
                    .top(noshape_ui::spaced(9.))
                    .left_0()
                    .right_0()
                    .pr(px(crate::ui::rail_w() + if self.ui.list_collapsed { 0. } else { crate::ui::left_panel_w(self.tab) }))
                    .flex()
                    .justify_center()
                    .child(crate::os_ui::message_bubble_with_link(
                        "asm-insert-cancelled",
                        crate::ui::AlertKind::Info,
                        message,
                        "Restore",
                        move |_: &ClickEvent, _: &mut Window, cx: &mut App| view.update(cx, |this, cx| this.restore_cancelled(cx)),
                        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                            close.update(cx, |this, cx| {
                                this.ui.cancelled = None;
                                cx.notify();
                            })
                        },
                        cx,
                    ))
                    .into_any_element(),
            );
        }
        // Standard content's red toasts (live: stacked at the top centre).
        if !self.ui.std.toasts.is_empty() {
            let mut col = v_flex().gap(noshape_ui::between(4.)).items_center();
            for (i, t) in self.ui.std.toasts.iter().enumerate() {
                col = col.child(crate::os_ui::message_bubble(
                    SharedString::from(format!("std-toast-{i}")),
                    crate::ui::AlertKind::Error,
                    t.clone(),
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if i < this.ui.std.toasts.len() {
                            this.ui.std.toasts.remove(i);
                        }
                        cx.notify();
                    }),
                    cx,
                ));
            }
            out.push(
                div()
                    .absolute()
                    .top(noshape_ui::spaced(9.))
                    .left_0()
                    .right_0()
                    .pr(px(crate::ui::rail_w() + if self.ui.list_collapsed { 0. } else { crate::ui::left_panel_w(self.tab) }))
                    .flex()
                    .justify_center()
                    .child(col)
                    .into_any_element(),
            );
        }
        if let Some(el) = self.render_mini_toolbar(cx) {
            out.push(el);
        }
        if let Some((s, _)) = &self.ui.shortcut_sheet {
            out.push(s.clone().into_any_element());
        }
        out.extend(self.ui.input_dialog.as_ref().map(|(d, _)| d.clone().into_any_element()));
        if let Some(el) = self.render_select_other(cx) {
            out.push(el);
        }
        if let Some(el) = self.render_tool_search(cx) {
            out.push(el);
        }
        if let Some(el) = self.render_np_toast(cx) {
            out.push(el);
        }
        out.extend(self.render_mate_values(cx));
        out.extend(self.render_center_of_mass(cx));
        if let Some(el) = self.render_measure(window, cx) {
            out.push(el);
        }
        if let Some(m) = self.render_graphics_menu(window, cx) {
            out.push(crate::os_menu::layer_behind(window, 3));
            out.push(m);
        }
        out
    }

    /// Arrow keys / view cube arrows: Onshape's 250 ms rotation steps.
    fn rotate_by(&mut self, dx_deg: f64, dy_deg: f64, cx: &mut Context<Self>) {
        let (dir, deg) = nav::step_from_degrees(dx_deg, dy_deg);
        self.viewport.update(cx, |vp, cx| vp.rotate_step(dir, deg, cx));
    }

    fn render_view_controls(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Onshape: the same View cube as the Part Studio, 15 px from the
        // graphics area's top-right corner, with the camera menu under it.
        use crate::view_cube::{CubeHooks, view_cube};
        // The cube is drawn into the 3D frame (perf).
        let hover = self.cube_hover;
        self.viewport.update(cx, |vp, cx| vp.set_view_cube(Some(hover), cx));
        let menu = self.render_camera_menu(cx);
        let hooks = CubeHooks {
            state: |this: &mut Self| (&mut this.cube_hover, &mut this.cube_origin),
            rotation: |this: &Self, cx| this.viewport.read(cx).camera.rotation,
            click: |this, cell, cx| {
                let rot = cell.rotation();
                this.viewport.update(cx, |vp, cx| vp.animate_to_rotation_fit(rot, cx));
            },
            rotate: |this, dx, dy, cx| this.rotate_by(dx, dy, cx),
            roll: |this, deg, cx| {
                let dir = if deg > 0.0 { RotateDir::CounterClockwise } else { RotateDir::Clockwise };
                this.viewport.update(cx, |vp, cx| vp.rotate_step(dir, deg.abs(), cx));
            },
            placed: |this, at, cx| this.viewport.update(cx, |vp, cx| vp.set_view_cube_origin(at, cx)),
        };
        let size = self.viewport.read(cx).size();
        let cube = view_cube(menu, hooks, size, cx);
        // A docked 712 px pane narrows the graphics area (live 181): the cube
        // stays 15 px from the pane's left edge.
        // The canvas is narrowed by a docked pane: the cube stays 15 px from
        // its right edge (the overlay spans the pane too).
        // 14 px down as the Part Studio's (live VC8: the ▾ button at y 218 and its
        // menu at 246 in both).
        let cube = div().absolute().top(noshape_ui::spaced(14.)).right(noshape_ui::spaced(15.)).child(cube).into_any_element();
        crate::ui::beside_right_panel(self.pane_docked(), Some(cube), None).into_any_element()
    }

    /// Whether a 712 px pane is docked at the right (BOM, Configurations,
    /// Exploded views, Named positions, Variable table).
    pub(super) fn pane_docked(&self) -> bool {
        matches!(self.panel, Some(SidePanel::Bom | SidePanel::Configurations | SidePanel::Positions | SidePanel::Variables | SidePanel::Explode))
    }

    /// The camera menu under the cube (Onshape's "Camera and render options").
    fn render_camera_menu(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let perspective = self.viewport.read(cx).camera.projection == noshape_render::Projection::Perspective;
        // Live ("qa5 assembly camera menu", VC8): the Part Studio's menu
        // without Orient normal to sketch on edit and Highlight boundary edges.
        let state = crate::camera_menu::State {
            perspective,
            has_selection: !self.selected.is_empty(),
            mode: self.ui.display_mode,
            hidden_edges: self.ui.hidden_edges_visible,
            tangent: self.ui.tangent_edges,
            high_quality: self.ui.high_quality,
            section_on: self.ui.section.as_ref().is_some_and(|s| !s.planes.is_empty()),
            section_dialog: self.ui.section.as_ref().is_some_and(|s| s.dialog.is_some()),
            show_section: true,
            orient: None,
            boundary: None,
        };
        // As the Part Studio's (live part-studio/21, 53): no fill at rest, #eaeaea
        // on hover, #e5e5e5 while its menu is open; an 8x4 #333 caret; the menu
        // in camera style, its right border at the button's right edge + 1.
        let open = self.ui.camera_menu.as_ref().is_some_and(|m| crate::os_menu::is_open_menu(m, cx));
        let bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let probe = bounds.clone();
        let button = crate::camera_menu::button("asm-camera-menu", open, cx)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                let b = bounds.get();
                let view = view.clone();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| crate::camera_menu::build(m.camera(), state, &view, Self::on_camera_action, window, cx));
                this.ui.camera_menu = Some(menu.downgrade());
                crate::os_menu::open_anchored(point(b.right() + noshape_ui::hairline(), b.bottom()), Anchor::TopRight, menu, window, cx);
            }));
        crate::ui::with_tip(div().id("asm-camera-menu-tip").debug_selector(|| "asm-camera-menu".into()).relative().child(button).child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full()), "Camera and render options", crate::ui::TipSide::Left).into_any_element()
    }

    /// Keep the camera for "Previous view" (before a view change).
    pub fn push_camera_history(&mut self, cx: &App) {
        let cam = self.viewport.read(cx).camera;
        if self.ui.cam_history.last() != Some(&cam) {
            self.ui.cam_history.push(cam);
            if self.ui.cam_history.len() > 50 {
                self.ui.cam_history.remove(0);
            }
        }
    }

    /// Shift+V / camera menu "Named views…": opens the dialog, its name field focused; open, it stays (live
    /// display-modes-1125: Shift+V doesn't close it).
    fn open_named_views(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((st, _)) = &self.ui.named_views {
            st.update(cx, |s, cx| s.focus(window, cx));
            return;
        }
        // Live (qa5 KB2): Esc in "New view name" closes the dialog at once.
        let st = cx.new(|cx| InputState::new(window, cx).revert_on_escape(false));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &gpui_kit::component::input::InputEvent, window, cx| {
            if matches!(ev, gpui_kit::component::input::InputEvent::Change) {
                // The "in use" alert goes once the field is cleared (live display-modes-1125).
                if st.read(cx).value().is_empty() {
                    this.ui.named_view_taken = false;
                }
                cx.notify();
            }
            // The field keeps the keyboard for the next name (live ui-parity named-views-add), as in a Part Studio.
            if matches!(ev, gpui_kit::component::input::InputEvent::PressEnter { .. }) {
                this.on_named_views_action(crate::named_views_dialog::Action::Add, window, cx);
            }
        });
        st.update(cx, |s, cx| s.focus(window, cx));
        self.ui.named_views = Some((st, sub));
        self.ui.named_view_taken = false;
        cx.notify();
    }

    fn render_named_views(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (st, _) = self.ui.named_views.as_ref()?;
        let st = st.clone();
        let views: Vec<String> = self.assembly(cx).map(|a| a.named_views.iter().map(|v| v.name.clone()).collect()).unwrap_or_default();
        if self.ui.named_view_picked.as_ref().is_some_and(|n| !views.contains(n)) {
            self.ui.named_view_picked = None;
        }
        let props = crate::named_views_dialog::Props { views, picked: self.ui.named_view_picked.clone(), taken: self.ui.named_view_taken };
        Some(crate::named_views_dialog::render(props, &st, "asm-named-views", &cx.entity(), Self::on_named_views_action, cx))
    }

    /// Picking a saved view in the Named views dialog (and view_camera's
    /// named view): its camera and section.
    fn apply_named_view(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(v) = self.assembly(cx).and_then(|a| a.named_views.iter().find(|v| v.name == name).cloned()) else { return };
        // Named views restore the section state too (Onshape).
        if !v.section.is_empty() || self.ui.section.is_some() {
            self.ui.section = (!v.section.is_empty()).then(|| AsmSection {
                planes: v.section.iter().map(|q| AsmSectionPlane::new(DVec3::new(q[0], q[1], q[2]) * q[3], DVec3::new(q[0], q[1], q[2]), DVec3::new(q[0], q[1], q[2]).any_orthonormal_vector())).collect(),
                ..Default::default()
            });
            self.rebuild_scene(false, cx);
        }
        self.push_camera_history(cx);
        self.viewport.update(cx, |vp, cx| {
            let mut to = vp.camera;
            to.target = DVec3::from_array(v.target);
            to.rotation = glam::DQuat::from_array(v.rotation).normalize();
            to.distance = v.distance;
            to.projection = if v.perspective { noshape_render::Projection::Perspective } else { noshape_render::Projection::Orthographic };
            vp.animate_to_named_view(to, cx);
        });
    }

    /// The Named views dialog's buttons and list ([`crate::named_views_dialog`]).
    fn on_named_views_action(&mut self, a: crate::named_views_dialog::Action, window: &mut Window, cx: &mut Context<Self>) {
        use crate::named_views_dialog::Action;
        match a {
            Action::Close => {
                if self.ui.named_views.take().is_some() {
                    window.focus(&self.focus, cx);
                }
            }
            Action::Add => {
                let Some((st, _)) = &self.ui.named_views else { return };
                let st = st.clone();
                let typed = st.read(cx).value().to_string();
                let names: Vec<String> = self.assembly(cx).map(|a| a.named_views.iter().map(|v| v.name.clone()).collect()).unwrap_or_default();
                // A blank name does nothing; a used one shows "Name is already in use" and keeps the text (live
                // display-modes-1125).
                let name = match crate::named_views_dialog::new_view_name(&typed, names.iter().map(String::as_str)) {
                    Ok(Some(name)) => name,
                    // (Enter on an emptied field: no alert either.)
                    Ok(None) => {
                        self.ui.named_view_taken &= !typed.is_empty();
                        cx.notify();
                        return;
                    }
                    Err(_) => {
                        self.ui.named_view_taken = true;
                        cx.notify();
                        return;
                    }
                };
                let cam = self.viewport.read(cx).camera;
                let section = self.ui.section.as_ref().map(|s| s.planes.iter().map(|p| { let (n, d) = p.clip(); [n.x, n.y, n.z, d] }).collect()).unwrap_or_default();
                let view = noshape_model::partstudio::NamedView { name: name.clone(), target: cam.target.to_array(), rotation: cam.rotation.to_array(), distance: cam.distance, perspective: cam.projection == noshape_render::Projection::Perspective, section };
                // Not an undo step (live ui-parity named-views-add: Undo stays off after the view is saved).
                self.edit_not_undoable(&format!("Save view : {name}"), cx, |asm| {
                    asm.named_views.push(view);
                });
                // Live walk7 7-saved: the select then reads the saved view, its remove button on.
                self.ui.named_view_picked = Some(name);
                self.ui.named_view_taken = false;
                st.update(cx, |s, cx| s.set_value("", window, cx));
            }
            Action::Pick(name) => {
                self.apply_named_view(&name, cx);
                self.ui.named_view_picked = Some(name);
            }
            Action::Remove => {
                let Some(name) = self.ui.named_view_picked.take() else { return };
                self.edit_not_undoable(&format!("Delete view : {name}"), cx, |asm| asm.named_views.retain(|v| v.name != name));
            }
        }
        cx.notify();
    }

    /// The camera menu's picks ([`crate::camera_menu`]).
    pub fn on_camera_action(&mut self, a: crate::camera_menu::Action, w: &mut Window, cx: &mut Context<Self>) {
        use crate::camera_menu::Action;
        match a {
            Action::View(sv) => {
                self.push_camera_history(cx);
                self.view(sv, cx);
            }
            Action::GraphicsPrefs => {
                let dialog = cx.new(crate::graphics_prefs_dialog::GraphicsPrefsDialog::new);
                let sub = cx.subscribe(&dialog, |this: &mut Self, _, _: &crate::graphics_prefs_dialog::GraphicsPrefsEvent, cx| {
                    this.ui.graphics_dialog = None;
                    cx.notify();
                });
                w.focus(&dialog.focus_handle(cx), cx);
                self.ui.graphics_dialog = Some((dialog, sub));
                cx.notify();
            }
            Action::NamedViews => self.open_named_views(w, cx),
            Action::PreviousView => {
                if let Some(cam) = self.ui.cam_history.pop() {
                    self.viewport.update(cx, |vp, cx| vp.animate_to(cam, cx));
                }
            }
            Action::ZoomFit => {
                self.push_camera_history(cx);
                self.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx));
            }
            Action::ZoomWindow => {
                self.push_camera_history(cx);
                let on = self.viewport.update(cx, |vp, cx| {
                    vp.zoom_window = !vp.zoom_window;
                    cx.notify();
                    vp.zoom_window
                });
                // Live keys-1118 (W): the Part Studio's blue bubble while the mode is armed.
                if on {
                    self.message = Some((false, ZOOM_WINDOW_PROMPT.into()));
                } else {
                    self.end_zoom_window_prompt();
                }
                cx.notify();
            }
            Action::ZoomSelection => {
                self.push_camera_history(cx);
                let ids = self.selected.clone();
                self.zoom_to_instances(ids, cx);
            }
            Action::Perspective => self.viewport.update(cx, |vp, cx| {
                let p = if vp.camera.projection == noshape_render::Projection::Perspective { noshape_render::Projection::Orthographic } else { noshape_render::Projection::Perspective };
                vp.set_projection(p, cx);
            }),
            Action::Display(dm) => {
                self.ui.display_mode = dm;
                self.rebuild_scene(false, cx);
            }
            Action::HiddenEdges(on) => {
                self.ui.hidden_edges_visible = on;
                self.rebuild_scene(false, cx);
            }
            Action::Tangent(t) => {
                self.ui.tangent_edges = t;
                self.rebuild_scene(false, cx);
            }
            Action::HighQuality => {
                // Onshape's assembly refinement threshold while viewing in high quality.
                self.ui.high_quality = !self.ui.high_quality;
                let error_px = if self.ui.high_quality { noshape_render::scene::MESH_ERROR_PX_HIGH_QUALITY_ASSEMBLY } else { noshape_render::scene::MESH_ERROR_PX };
                self.viewport.update(cx, |vp, cx| {
                    vp.style.detail.mesh_error_px = error_px;
                    cx.notify();
                });
            }
            Action::Section if self.ui.section.as_ref().is_some_and(|s| !s.planes.is_empty()) => self.turn_off_section(cx),
            Action::Section => self.toggle_section(w, cx),
            Action::EditSection => self.edit_section(cx),
            // Part Studio only (not in the assembly's menu).
            Action::Orient | Action::Boundary => {}
        }
        cx.notify();
    }
}

/// A part of the Insert panel (`render_insert_part`).
#[derive(Clone, Copy, PartialEq)]
enum InsertPart {
    /// The title bar and what is above the search box.
    Top,
    /// The type filters under it.
    Filters,
    Footer,
}

/// The assembly's cached slices (see `crate::cached_slice`): a keystroke or a
/// caret blink in the list filter re-renders the view but reuses these.
#[derive(Clone)]
struct AsmSlices {
    toolbar: Entity<crate::cached_slice::Slice<AssemblyView>>,
    /// The instance list's rows (the filter notifies them when it changes).
    rows: Entity<crate::cached_slice::Slice<AssemblyView>>,
    /// Over the left dialogs: docked panes, the mate toolbar's menus, notices,
    /// the right strip (`render_left_layer` is between `under` and this).
    overlay: Entity<crate::cached_slice::Slice<AssemblyView>>,
    /// Under the left dialogs: the list toggle and the view cube (it follows
    /// the camera). `overlay` is over them.
    under: Entity<crate::cached_slice::Slice<AssemblyView>>,
    /// The Insert panel's catalog tree (its search notifies it), and its
    /// parts around the search box.
    insert_body: Entity<crate::cached_slice::Slice<AssemblyView>>,
    insert_top: Entity<crate::cached_slice::Slice<AssemblyView>>,
    insert_filters: Entity<crate::cached_slice::Slice<AssemblyView>>,
    insert_footer: Entity<crate::cached_slice::Slice<AssemblyView>>,
    /// The left dialogs, `overlay` and the Tools panel, drawn by the
    /// workspace in front of this view (`front_host`); not cached.
    front: Entity<crate::cached_slice::Slice<AssemblyView>>,
}

impl AssemblyView {
    fn slices(&mut self, cx: &mut Context<Self>) -> AsmSlices {
        if let Some(s) = &self.slices {
            return s.clone();
        }
        use crate::cached_slice::Slice;
        let me = cx.entity();
        let toolbar = self.toolbar_slice(cx);
        let rows = Slice::new(
            &me,
            |this, _, cx| {
                let t = std::time::Instant::now();
                let list = this.render_list(cx);
                noshape_render::perf::record("a.list_render", t.elapsed());
                list
            },
            cx,
        );
        let overlay = Slice::new(&me, |this, window, cx| this.render_overlay_slice(window, cx), cx);
        let under = Slice::new(&me, |this, _, cx| this.render_under_slice(cx), cx);
        let insert_body = Slice::new(&me, |this, window, cx| this.render_insert_body(window, cx), cx);
        let insert_top = Slice::new(&me, |this, _, cx| this.render_insert_part(InsertPart::Top, cx), cx);
        let insert_filters = Slice::new(&me, |this, _, cx| this.render_insert_part(InsertPart::Filters, cx), cx);
        let insert_footer = Slice::new(&me, |this, _, cx| this.render_insert_part(InsertPart::Footer, cx), cx);
        let front = Slice::new(&me, |this, window, cx| this.render_front_host(window, cx), cx);
        // The view cube and labels follow the camera (the list doesn't:
        // orbiting rebuilt every row each frame); all read the document.
        for s in [&overlay, &under] {
            Slice::observing(s, &self.viewport, cx);
        }
        for s in [&rows, &overlay, &under, &insert_body, &insert_top, &insert_filters, &insert_footer] {
            Slice::observing(s, &self.doc, cx);
        }
        let s = AsmSlices { toolbar, rows, overlay, under, insert_body, insert_top, insert_filters, insert_footer, front };
        self.slices = Some(s.clone());
        s
    }

    fn toolbar_slice(&self, cx: &mut Context<Self>) -> Entity<crate::cached_slice::Slice<Self>> {
        let toolbar = crate::cached_slice::Slice::new(&cx.entity(), |this, window, cx| this.render_toolbar(f32::from(window.viewport_size().width), cx), cx);
        crate::cached_slice::Slice::observing(&toolbar, &self.doc, cx);
        toolbar
    }

    /// The list filter changed: only the rows show it.
    pub(super) fn filter_rows_changed(&self, cx: &mut Context<Self>) {
        if let Some(s) = &self.slices {
            s.rows.update(cx, |_, cx| cx.notify());
        }
    }

    /// The view the workspace draws in front of this one, over its list and
    /// graphics area, and its top (under the toolbar). It holds the left
    /// dialogs (Insert, Mate, … with their fields), so a keystroke or a caret
    /// blink there renders it and not this view, which the workspace draws
    /// as a cached view (gpui renders a notifying view's ancestors again).
    pub fn front_host(&mut self, cx: &mut Context<Self>) -> (AnyView, f32) {
        (self.slices(cx).front.into(), crate::ui::toolbar_h())
    }

    /// The front layer (`front_host`), laid out as this view's area under
    /// the toolbar: the left dialogs, the `overlay` slice and the toolbar's
    /// Tools panel, in that order (as they were drawn in this view), with
    /// the assembly's key context, actions and click-to-focus.
    fn render_front_host(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let slices = self.slices(cx);
        let list_w = if self.ui.list_collapsed { 0. } else { crate::ui::left_panel_w(self.tab) };
        let tb_panel = self.render_tb_custom_panel(window, cx);
        let graphics = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(list_w))
            .right_0()
            .children(self.render_left_layer(window, cx))
            .child(slices.overlay.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full()));
        // "AssemblyFront" marks the layer in the focus path (a focus handle
        // here would take the focus of every click in it, fields included).
        self.with_actions(div().size_full().relative().key_context("Assembly AssemblyFront"), cx)
            .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                this.ui.checkbox_focus = None;
                this.ui.number_focus = None;
                this.ui.keyboard_away = false;
                // A list row's rename field sits inside the view, so it never blurs: the press commits it (live
                // asm-feel3-1118).
                if this.ui.rename.is_some() {
                    this.commit_row_rename(cx);
                    window.focus(&this.focus, cx);
                }
                // As the view's own (see `render`), the front layer counting
                // as inside it.
                if !this.focus.contains_focused(window, cx) && !window.context_stack().iter().any(|c| c.contains("AssemblyFront")) {
                    window.focus(&this.focus, cx);
                }
            }))
            .child(graphics)
            .children(tb_panel)
            .into_any_element()
    }

    /// The Insert panel's search changed: only its catalog tree shows it.
    pub(super) fn insert_search_changed(&self, cx: &mut Context<Self>) {
        if let Some(s) = &self.slices {
            s.insert_body.update(cx, |_, cx| cx.notify());
        }
    }

    fn render_under_slice(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .size_full()
            .relative()
            // Live assembly/10: the Part Studio's list toggle and evaluation tools.
            .children(self.render_list_toggle(cx))
            // The view cube and the canvas tools under the dialogs: a dialog
            // reaching the cube (the replacement picker beside Replace instance
            // with a docked pane) is drawn over it, like live.
            .child(self.render_view_controls(cx))
            .into_any_element()
    }

    fn render_overlay_slice(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let overlay = self.render_overlay(window, cx);
        let rail = self.render_panel_rail(cx);
        // The strip first: the tool search, menus and notices reaching the
        // right edge are drawn over it (live: Alt+C's ten results pass it).
        div().size_full().relative().child(rail).children(overlay).into_any_element()
    }
}

impl AssemblyView {
    /// Esc.
    /// Enter with the focus in the graphics or the list accepts the open dialog, as its ✓ (behaviours "Enter
    /// accepts the open dialog"); a focused dialog takes Enter itself first.
    fn on_accept(&mut self, _: &Accept, window: &mut Window, cx: &mut Context<Self>) {
        if self.mate.is_some() {
            self.accept_mate(window, cx);
        } else if self.mc.is_some() {
            self.accept_mc(window, cx);
        } else if self.ui.folder_name.is_some() {
            self.close_folder_name(true, window, cx);
        } else if self.replace_panel.is_some() {
            self.accept_replace(cx);
        } else if self.pattern.is_some() {
            self.accept_pattern(cx);
        } else if self.ui.group.is_some() {
            self.accept_group(cx);
        } else if self.relation.is_some() {
            self.accept_relation(cx);
        } else if self.ui.section.as_ref().is_some_and(|s| s.dialog.is_some()) {
            self.close_section_dialog(true, window, cx);
        } else if self.step_edit.is_some() {
            // Live asm-views2-1118: Enter keeps the step.
            self.accept_step_edit(cx);
        }
    }

    /// Clears the zoom-window prompt (W); whether it was shown.
    fn end_zoom_window_prompt(&mut self) -> bool {
        let shown = self.message.as_ref().is_some_and(|(_, m)| m == ZOOM_WINDOW_PROMPT);
        if shown {
            self.message = None;
        }
        shown
    }

    fn on_cancel(&mut self, _: &Cancel, window: &mut Window, cx: &mut Context<Self>) {
        // Esc during a snap-mode drag does nothing: the release still moves the part, and snap mode stays on (live
        // snapmode-1118).
        if self.snap_drag.as_ref().is_some_and(|s| s.started) {
            return;
        }
        // Esc while a box is held: the box goes, the release selects nothing (live hm1224-asm-box3 s143-146).
        if self.viewport.update(cx, |vp, cx| vp.cancel_box(cx)) {
            return;
        }
        // Esc during a triad arrow / ring drag (button held): only the value box goes (live manip-feel-1118 m9).
        if self.drop_dragged_box() {
            window.focus(&self.focus, cx);
            cx.notify();
            return;
        }
        // Esc leaves the zoom-window mode (W) first.
        if self.viewport.read(cx).zoom_window {
            self.viewport.update(cx, |vp, cx| {
                vp.zoom_window = false;
                cx.notify();
            });
            self.end_zoom_window_prompt();
            cx.notify();
            return;
        }
        if self.close_input_dialog(window, cx) {
            return;
        }
        // Insert › Other documents' Sort menu (live insert-sort-1118: Esc closes it, the dialog stays).
        if self.ui.insert_sort_menu.take().is_some() {
            cx.notify();
            return;
        }
        // ☰ › Print…'s panel first (live studios 2349: Esc closes it).
        if self.print.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
            return;
        }
        // Esc also dismisses an info notice (Onshape's go with Esc).
        if self.message.as_ref().is_some_and(|(err, _)| !*err) {
            self.message = None;
        }
        // And the Named positions and configuration toasts (live asm-menu-add-to-named-positions,
        // asm-menu-configure-suppression).
        self.ui.np_toast = None;
        self.ui.cfg_toast = None;
        if self.cancel_bom_cell(cx) {
            window.focus(&self.focus, cx);
        } else if self.step_edit.is_some() {
            // Live asm-views2-1118: Esc on a step a drag just made removes it and also ends the explode editing.
            if self.step_edit.as_ref().is_some_and(|s| s.created) {
                self.cancel_step_edit(cx);
                self.message = None;
                self.activate_explode(None, cx);
            } else {
                self.cancel_step_edit(cx);
            }
            cx.notify();
        } else if self.ui.std.editing.is_some() {
            // Edit standard content closes as its ✕ (live asm-standard-content-edit-instance).
            self.std_edit_cancel(cx);
        } else if self.insert_open && self.placing.as_ref().is_some_and(|p| !p.is_empty()) {
            // Live (feel mates insert_dialog): an instance on the pointer goes alone, the dialog stays.
            self.drop_pending_insert(window, cx);
        } else if self.placing.is_some() || self.insert_open {
            // Esc cancels the insertion as ✕ (live: the inserted instances go).
            self.cancel_insert(window, cx);
        } else if self.mate.is_some() {
            self.close_mate(window, cx);
        } else if self.anim.is_some() {
            // The Animate mate dialog (it stayed open on Esc).
            self.close_animation(window, cx);
        } else if self.ui.cfg_mode.is_some() {
            self.finish_configure_features(window, cx);
        } else if self.snap.is_some() {
            self.toggle_snap(window, cx);
        } else if self.mc.is_some() {
            self.close_mc(window, cx);
        } else if self.ui.folder_name.is_some() {
            self.close_folder_name(false, window, cx);
        } else if self.replace_panel.is_some() {
            self.close_replace(cx);
        } else if self.ui.interference.is_some() {
            self.close_interference(cx);
        } else if self.ui.reflection_dialog.is_some() {
            self.close_reflection(false, cx);
        } else if self.ui.zebra_dialog.is_some() {
            self.close_zebra(false, cx);
        } else if self.ui.mass.is_some() {
            self.ui.mass = None;
            cx.notify();
        } else if self.ui.dynamic_suppression.is_some() {
            // As its ✕, and the target isn't selected any more (live asm-menu-dynamic-suppression-edit-expression).
            self.ui.dynamic_suppression = None;
            self.ui.dyn_applied = None;
            self.select_only(Vec::new());
            self.selected_mate = None;
            window.focus(&self.focus, cx);
            self.refresh_scene(false, cx);
            cx.notify();
        } else if let Some(p) = self.pattern.take() {
            // Its Configure goes with it, and the toast that said so (live asm-pattern-field-configure).
            if !p.cfg_pending.is_empty() {
                self.ui.cfg_toast = None;
            }
            // Live: cancelling leaves nothing selected (an edit's row, a new one's picks: asm-mirror-two-picks).
            self.select_only(Vec::new());
            self.selected_mate = None;
            self.drop_visibility(cx);
            cx.notify();
        } else if self.ui.group.is_some() {
            self.close_group(cx);
        } else if self.ui.np_driver.is_some() {
            self.close_np_driver(cx);
        } else if self.ui.ps_in_context.is_some() || self.ui.ref_manager.is_some() {
            self.ui.ps_in_context = None;
            self.ui.ref_manager = None;
            cx.notify();
        } else if self.config_panel.is_some() {
            // Change configuration opened from the menu leaves the focus on the page: Esc closes it there too (live
            // asm-menu-change-configuration).
            self.cancel_config(cx);
        } else if self.ui.dynamic_suppression.is_some() {
            self.ui.dynamic_suppression = None;
            cx.notify();
        } else if self.explode_edit {
            // Live (qa5 P2-A3, behaviours "qa5 (10-26 p6)" (3)): Esc leaves
            // exactly as Done: plain row, no rollback bar, assembled again.
            self.message = None;
            self.activate_explode(None, cx);
            cx.notify();
        } else if self.ui.display_states {
            // Live (asm-display-states-open-escape): Esc closes the Display states panel.
            self.toggle_display_states(window, cx);
        } else if self.ui.shortcut_sheet.is_some() {
            self.toggle_shortcut_sheet(window, cx);
        } else if self.ui.ctx_menu.is_some() || self.ui.mini_toolbar.is_some() || self.ui.select_other.is_some() {
            self.ui.select_other = None;
            self.ui.ctx_menu = None;
            self.ui.mini_toolbar = None;
            cx.notify();
        } else if self.ui.measure.is_some() {
            self.toggle_measure(cx);
        } else if self.ui.section.as_ref().is_some_and(|s| s.dialog.is_some()) {
            self.close_section_dialog(false, window, cx);
        } else if self.ui.named_views.is_some() {
            // Live (behaviours "Esc on tool panels"): the first Esc closes
            // Named views, with the focus in the graphics too.
            self.on_named_views_action(crate::named_views_dialog::Action::Close, window, cx);
        } else if self.exit_isolate(cx) {
        } else {
            // Esc keeps the selection (live 312; Space clears it).
            self.insert_open = false;
            self.relation = None;
            self.drop_visibility(cx);
            self.ui.checkbox_focus = None;
            self.ui.number_focus = None;
            self.refresh_scene(false, cx);
            cx.notify();
        }
    }
}

impl AssemblyView {
    /// A Tab in the mate dialog from a ticked checkbox or a limit box: the next box takes the keyboard.
    fn mate_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(dialog) = self.mate.as_ref().map(|m| m.dialog.clone()) else { return false };
        let Some(st) = dialog.read(cx).tab_target(self.ui.checkbox_focus, window, cx) else { return false };
        dialog.update(cx, |d, cx| d.commit_focused_limit(window, cx));
        self.ui.checkbox_focus = None;
        // As a browser's Tab into a field: its text selected, so typing replaces "No minimum".
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        cx.notify();
        true
    }

    /// The assembly's actions and modifier handling, on its root and on the
    /// front layer the workspace draws over it (`front_host`), so they reach
    /// it from a focused field in either.
    fn with_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root
            .on_action(cx.listener(|this, _: &InsertInstance, window, cx| this.toggle_insert(window, cx)))
            // Tab from a mate dialog's ticked Limits or Offset goes into its first box, and on through the limit
            // boxes (live workflow 25 s07 / s09: the unlabelled min input, then the max).
            .on_action(cx.listener(|this, _: &DialogTab, window, cx| {
                if !this.mate_tab(window, cx) {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &FocusNavbar, window, cx| {
                if !this.mate_tab(window, cx) {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &FastenMate, window, cx| this.start_mate(MateType::Fastened, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleMates, _, cx| this.toggle_mates(cx)))
            .on_action(cx.listener(|this, _: &ToggleShowMatesMode, _, cx| this.toggle_show_mates_mode(cx)))
            .on_action(cx.listener(|this, _: &ToggleSnapMode, window, cx| this.toggle_snap(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleMateConnectors, _, cx| {
                this.show_connectors = !this.show_connectors;
                this.refresh_scene(false, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &DeleteSelection, _, cx| {
                if this.selected_mate.is_some() && !this.ui.more_mates.is_empty() {
                    let ids: Vec<MateId> = this.selected_mate.into_iter().chain(this.ui.more_mates.iter().copied()).collect();
                    this.delete_mates(ids, cx);
                } else if let Some(m) = this.selected_mate {
                    this.delete_mate(m, cx);
                } else {
                    // A pattern's or Replicate's copy stays, selected (live rp133-delete-copy s25).
                    let copies: Vec<InstanceId> = this.assembly(cx).map(|a| a.patterns.iter().flat_map(|p| p.generated.iter().map(|g| g.instance)).collect()).unwrap_or_default();
                    let ids = this.selected.iter().copied().filter(|i| !copies.contains(i)).collect();
                    this.delete_instances(ids, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &HideSelected, _, cx| this.hide_hovered_or_selected(cx)))
            .on_action(cx.listener(|this, _: &ShowAll, _, cx| this.show_hidden(cx)))
            .on_action(cx.listener(|this, _: &IsolateSelected, _, cx| {
                let ids = this.hovered_or_selected();
                this.isolate_cmd(false, ids, cx);
            }))
            .on_action(cx.listener(|this, _: &TransparentSelected, _, cx| {
                let ids = this.hovered_or_selected();
                this.isolate_cmd(true, ids, cx);
            }))
            .on_action(cx.listener(|this, _: &Copy, _, cx| this.copy_selection(cx)))
            .on_action(cx.listener(|this, _: &Paste, _, cx| this.paste_instances(cx)))
            .on_action(cx.listener(|this, _: &RenameSelected, window, cx| this.rename_selected(window, cx)))
            .on_action(cx.listener(|this, _: &ShortcutToolbar, _, cx| {
                if this.viewport.read(cx).pointer_inside() {
                    this.toggle_mini_toolbar(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleShortcutHelp, window, cx| this.toggle_shortcut_sheet(window, cx)))
            .on_action(cx.listener(|this, _: &MateConnectorTool, window, cx| this.open_mc(None, window, cx)))
            .on_action(cx.listener(|this, _: &SelectOther, _, cx| this.select_other(false, cx)))
            .on_action(cx.listener(|this, _: &MeasureTool, _, cx| this.toggle_measure(cx)))
            .on_action(cx.listener(|this, _: &SectionView, window, cx| this.toggle_section(window, cx)))
            .on_action(cx.listener(|this, _: &NamedViews, window, cx| this.open_named_views(window, cx)))
            .on_action(cx.listener(|this, _: &ZoomWindow, window, cx| this.on_camera_action(crate::camera_menu::Action::ZoomWindow, window, cx)))
            .on_action(cx.listener(|this, _: &ViewNormal, _, cx| this.view_normal(cx)))
            .on_action(cx.listener(|this, _: &HideConstruction, _, cx| this.hide_construction(cx)))
            .on_action(cx.listener(|this, _: &SelectOtherPrevious, _, cx| this.select_other(true, cx)))
            .on_action(cx.listener(|this, _: &FlipPrimaryAxis, window, cx| this.flip_or_reorient(true, window, cx)))
            .on_action(cx.listener(|this, _: &ReorientSecondaryAxis, window, cx| this.flip_or_reorient(false, window, cx)))
            .on_action(cx.listener(|this, _: &ClearSelection, _, cx| {
                if this.panel == Some(SidePanel::Bom) && this.ui.bom_pressed {
                    return;
                }
                this.clear_selection();
                this.refresh_scene(false, cx);
                cx.notify();
            }))
            .on_modifiers_changed(cx.listener(|this, ev: &ModifiersChangedEvent, _, cx| this.modifiers_changed(ev.modifiers, cx)))
            .on_action(cx.listener(|this, _: &SearchTools, window, cx| this.open_tool_search(window, cx)))
            .on_action(cx.listener(Self::on_cancel))
            .on_action(cx.listener(Self::on_accept))
            // Live 1962: in an open mate dialog Undo / Redo take its connector picks back (the dialog stays).
            .on_action(cx.listener(|this, _: &Undo, window, cx| {
                if !this.std_undo(false, cx) && !this.undo_insert_hide(false, cx) && !this.mate_undo(false, window, cx) && !this.mc_undo(false, window, cx) && !this.group_undo(false, cx) && !this.pattern_undo(false, window, cx) && !this.relation_undo(false, window, cx) && this.ui.np_driver.is_none() && this.anim.is_none() {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &Redo, window, cx| {
                if !this.std_undo(true, cx) && !this.undo_insert_hide(true, cx) && !this.mate_undo(true, window, cx) && !this.mc_undo(true, window, cx) && !this.group_undo(true, cx) && !this.pattern_undo(true, window, cx) && !this.relation_undo(true, window, cx) && !this.redo_dropped_insert(window, cx) && this.ui.np_driver.is_none() && this.anim.is_none() {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &ViewFront, _, cx| this.view(StandardView::Front, cx)))
            .on_action(cx.listener(|this, _: &ViewBack, _, cx| this.view(StandardView::Back, cx)))
            .on_action(cx.listener(|this, _: &ViewLeft, _, cx| this.view(StandardView::Left, cx)))
            .on_action(cx.listener(|this, _: &ViewRight, _, cx| this.view(StandardView::Right, cx)))
            .on_action(cx.listener(|this, _: &ViewTop, _, cx| this.view(StandardView::Top, cx)))
            .on_action(cx.listener(|this, _: &ViewBottom, _, cx| this.view(StandardView::Bottom, cx)))
            .on_action(cx.listener(|this, _: &ViewIsometric, _, cx| this.view(StandardView::Isometric, cx)))
            .on_action(cx.listener(|this, _: &ZoomToFit, _, cx| this.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx))))
            // Shift+R, a "3D view" shortcut: assemblies too (qa5 VC8).
            .on_action(cx.listener(|this, _: &ViewHighQuality, w, cx| this.on_camera_action(crate::camera_menu::Action::HighQuality, w, cx)))
            // View navigation keys, as in the Part Studio (navigation.rs).
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.viewport.update(cx, |vp, cx| vp.zoom_step(true, cx))))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.viewport.update(cx, |vp, cx| vp.zoom_step(false, cx))))
            .on_action(cx.listener(|this, _: &RotateLeft, _, cx| this.rotate_by(-nav::ROTATE_ANGLE_DEG, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateRight, _, cx| this.rotate_by(nav::ROTATE_ANGLE_DEG, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateUp, _, cx| this.rotate_by(0.0, -nav::ROTATE_ANGLE_DEG, cx)))
            .on_action(cx.listener(|this, _: &RotateDown, _, cx| this.rotate_by(0.0, nav::ROTATE_ANGLE_DEG, cx)))
            .on_action(cx.listener(|this, _: &RotateLeftFine, _, cx| this.rotate_by(-nav::PRECISION_ROTATE_ANGLE_DEG, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateRightFine, _, cx| this.rotate_by(nav::PRECISION_ROTATE_ANGLE_DEG, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateUpFine, _, cx| this.rotate_by(0.0, -nav::PRECISION_ROTATE_ANGLE_DEG, cx)))
            .on_action(cx.listener(|this, _: &RotateDownFine, _, cx| this.rotate_by(0.0, nav::PRECISION_ROTATE_ANGLE_DEG, cx)))
            .on_action(cx.listener(|this, _: &RotateLeft90, _, cx| this.rotate_by(-nav::COARSE_ROTATE_ANGLE_DEG, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateRight90, _, cx| this.rotate_by(nav::COARSE_ROTATE_ANGLE_DEG, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateUp90, _, cx| this.rotate_by(0.0, -nav::COARSE_ROTATE_ANGLE_DEG, cx)))
            .on_action(cx.listener(|this, _: &RotateDown90, _, cx| this.rotate_by(0.0, nav::COARSE_ROTATE_ANGLE_DEG, cx)))
            .on_action(cx.listener(|this, _: &PanLeft, _, cx| this.viewport.update(cx, |vp, cx| vp.pan_step(-1.0, 0.0, cx))))
            .on_action(cx.listener(|this, _: &PanRight, _, cx| this.viewport.update(cx, |vp, cx| vp.pan_step(1.0, 0.0, cx))))
            .on_action(cx.listener(|this, _: &PanUp, _, cx| this.viewport.update(cx, |vp, cx| vp.pan_step(0.0, -1.0, cx))))
            .on_action(cx.listener(|this, _: &PanDown, _, cx| this.viewport.update(cx, |vp, cx| vp.pan_step(0.0, 1.0, cx))))
    }
}

impl Render for AssemblyView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (docked, list) = (self.pane_docked(), (!self.ui.list_collapsed).then_some(self.tab));
        crate::ui::fit_right_panel(&mut self.right_fit, docked, list, noshape_ui::pane_margin(), true, window);
        // What GPUI still draws that follows the camera (perf: otherwise
        // camera moves are only presented): mate values and their edit
        // boxes, the center of mass marker, the manipulator value box.
        let follows = self.manip_value.is_some() || self.ui.com.is_some() || self.anim.as_ref().is_some_and(|a| a.preview) || (self.anim.is_none() && self.mate.is_none() && (self.ui.value_edit.is_some() || self.selected_mate.is_some()));
        self.viewport.update(cx, |vp, _| vp.set_ui_follows_camera(follows));
        if std::mem::take(&mut self.ui.eval_requested) {
            self.schedule_eval(window, cx);
        }
        self.ensure_filter_input(window, cx);
        self.sync_cfg_fields(window, cx);
        self.ensure_entity_measure(cx);
        if self.panel == Some(SidePanel::Configurations) {
            self.ensure_cfg_filter(window, cx);
        }
        if std::mem::take(&mut self.ui.preview_done) {
            self.finish_mate_preview(window, cx);
        }
        if self.panel == Some(SidePanel::Variables) {
            self.sync_var_tables(window, cx);
        }
        if self.ui.menu_row.is_some() && !crate::os_menu::is_open(cx) {
            self.ui.menu_row = None;
            self.refresh_scene(false, cx);
        }
        let slices = self.slices(cx);
        let list_head = self.render_list_head(cx);
        // Moved panel dialogs reopen where they were left (live keeps each
        // panel's rect: Interference detection opened at the remembered place).
        self.with_actions(v_flex(), cx)
            .size_full()
            .key_context("Assembly")
            .track_focus(&self.focus)
            .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                this.ui.panel_focus = false;
                this.ui.checkbox_focus = None;
                this.ui.number_focus = None;
                this.ui.keyboard_away = false;
                // Keep keyboard shortcuts working after clicking the viewport or lists,
                // without stealing focus from an input that just took it.
                if !this.focus.contains_focused(window, cx) {
                    window.focus(&this.focus, cx);
                }
            }))
            // Customizing: drawn every frame (a dragged tool leaves the bar
            // while the drag runs, and nothing notifies the cached slice).
            .child(crate::ui::studio_toolbar(if self.ui.tb_custom.is_some() {
                slices.toolbar.clone().into_any_element()
            } else {
                slices.toolbar.clone().cached(StyleRefinement::default().size_full()).into_any_element()
            }))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::LeftSplitDrag>, _, cx| {
                        let beside = this.pane_docked();
                        if crate::ui::drag_left_panel(e, this.tab, beside) {
                            cx.notify();
                        }
                    }))
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::RightSplitDrag>, window, cx| {
                        let list = (!this.ui.list_collapsed).then_some(this.tab);
                        crate::ui::drag_right_panel(e, crate::ui::RightPane::Model, noshape_ui::pane_margin(), list, window, cx);
                    }))
                    .when(!self.ui.list_collapsed, |d| {
                        d.child(
                            div().w(px(crate::ui::left_panel_w(self.tab))).h_full().flex_none().child(
                                noshape_ui::list_panel()
                                    .children(noshape_app_core::picture_area::covers_view())
                                    .when(!noshape_ui::floating(), |d| d.border_t_0().border_b_0())
                                    .children(list_head)
                                    .child(slices.rows.clone().cached(StyleRefinement::default().w_full().flex_1().min_h_0())),
                            ),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .relative()
                            .bg(noshape_ui::ground_fill(noshape_ui::role::surface_app()))
                            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::PanelMove>, _, cx| {
                                this.ui.panels.drag(e, cx);
                                cx.notify();
                            }))
                            // A docked 712 px pane narrows the graphics area (live
                            // 181: the canvas, its fit and its bottom-right tools end
                            // at the pane).
                            // (live asm43-explode-step: 1673 px wide, 955 with
                            // Exploded views: 712 px and the 6 px splitter).
                            .child(crate::ui::beside_right_panel(self.pane_docked(), Some(
                                div()
                                    .size_full()
                                    .relative()
                                    .child(self.viewport.clone())
                                    .when(!self.ui.list_collapsed, |d| d.child(crate::ui::left_splitter()))
                                    .child(self.render_evaluation_tools(cx))
                                    .into_any_element(),
                            ), None))
                            // The left dialogs and `overlay` are drawn in
                            // front of it by the workspace (`front_host`).
                            .child(slices.under.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full())),
                    ),
                // So is the customize toolbar's Tools panel, over the list
                // and graphics.
            )
    }
}

#[cfg(test)]
mod tests {
    use super::feature_row_color;

    /// qa5 MT7: the mate angle reads as live ("0°" at 0, three decimals otherwise).
    #[test]
    fn mate_angle_labels_trim_zeros() {
        use super::behaviors::mate_angle_label;
        assert_eq!(mate_angle_label(0.0), "0");
        assert_eq!(mate_angle_label(275.326), "275.326");
        assert_eq!(mate_angle_label(90.5), "90.5");
        use super::behaviors::mate_angle_sweep;
        assert_eq!(mate_angle_sweep(-1e-12), 0.0, "0°, not a full turn");
        assert_eq!(mate_angle_sweep(1e-9), 0.0);
        assert!((mate_angle_sweep(-0.5f64.to_radians()) - 359.5f64.to_radians()).abs() < 1e-12);
    }

    /// qa5 EXV5: explode distances round to 0.1 mm like live; a ring's angle in 5° steps at a usual radius (live2
    /// asm-views.json dragRing).
    #[test]
    fn explode_drag_values_round() {
        use super::explode_drag_round;
        assert!((super::ring_snap(36.4f64.to_radians(), 100.0).to_degrees() - 35.0).abs() < 1e-9);
        let mm = noshape_units::UnitPrefs::default();
        assert!((explode_drag_round(0.012436, &mm) - 0.0124).abs() < 1e-12);
        let inch = noshape_units::UnitPrefs { length: noshape_units::LengthUnit::Inch, ..Default::default() };
        assert!((explode_drag_round(0.0254 * 0.7432, &inch) / 0.0254 - 0.74).abs() < 1e-9);
    }

    /// Live triad-step-1118 (12 zooms, Top view, mm document): the arrow's step follows the zoom, rounded not floored
    /// (0.163 and 0.291 mm/px step 0.1 mm, not 1 mm); thresholds at 0.0316 and 0.316 mm/px.
    #[test]
    fn arrow_drags_snap_to_a_step_that_follows_the_zoom() {
        use super::arrow_snap_step_for;
        let step = |mm_per_px: f64| arrow_snap_step_for(1.0 / mm_per_px, 1e-3).unwrap() * 1e3;
        for (mm_per_px, want) in [(0.0288, 0.01), (0.0343, 0.1), (0.071, 0.1), (0.163, 0.1), (0.291, 0.1), (0.518, 1.0), (0.923, 1.0), (1.645, 1.0)] {
            assert!((step(mm_per_px) / want - 1.0).abs() < 1e-9, "{mm_per_px} mm/px: {} mm, live {want}", step(mm_per_px));
        }
        // An inch document steps in inches: 100 px over 2.54 mm/px is 10 in, so 0.1 in.
        assert!((arrow_snap_step_for(1.0 / 2.54, 0.0254).unwrap() / 0.00254 - 1.0).abs() < 1e-9);
    }

    /// Live 2759 / feel mates.json: a ring drag snaps to 5° near the triad, within 0.4 of a step, finer far out.
    #[test]
    fn ring_drags_snap_to_a_step_that_follows_the_pointer_radius() {
        use super::ring_snap;
        let snap = |deg: f64, radius_px: f64| ring_snap(deg.to_radians(), radius_px).to_degrees();
        for (raw, want) in [(14.2, 15.0), (26.4, 25.0), (34.9, 35.0), (-1.9, 0.0), (-38.1, -40.0), (2.5, 2.5), (-37.4, -37.4)] {
            assert!((snap(raw, 120.0) - want).abs() < 1e-9, "{raw} -> {}", snap(raw, 120.0));
        }
        // 5° spans more than 50 px from 573 px out: whole degrees; 0.1° from 2865 px.
        assert!((snap(37.4, 1000.0) - 37.0).abs() < 1e-9);
        assert!((snap(37.46, 5000.0) - 37.5).abs() < 1e-9);
    }

    /// qa5 A3: new mates are hidden, and hidden rows are listed in grey.
    #[test]
    fn hidden_mate_rows_are_grey() {
        assert_eq!(feature_row_color(false, true, true), noshape_ui::role::text_faint());
        assert_eq!(feature_row_color(false, true, false), noshape_ui::role::text_primary());
        assert_eq!(feature_row_color(false, false, false), noshape_ui::role::danger_text());
        if !noshape_ui_test_support::in_classic(module_path!(), "hidden_mate_rows_are_grey", crate::theme::set_dark) {
            return;
        }
        assert_eq!(noshape_ui::role::danger_text(), gpui_kit::rgb(0xaa252d));
        assert_eq!(noshape_ui::role::text_faint(), gpui_kit::rgb(0x999999));
    }
}

/// A suppressed row's name in the instance list (instances, mates,
/// patterns): grey italic struck through, as Onshape's `suppressed` rows
/// (live assembly/198 "Revolute 1", 140–142; qa5 P2-A5).
pub fn suppressed_text(d: Div, suppressed: bool) -> Div {
    d.when(suppressed, |d| d.italic().line_through())
}

/// The text of a row that fails: one red for every kind of row, where Classic has a brighter one for some.
pub(crate) fn failing_ink() -> Rgba {
    if noshape_ui::floating() { noshape_ui::role::danger_text() } else { noshape_ui::role::form_error() }
}

/// An instance row's text: a hidden or suppressed one #333 at half opacity (#999), a failing one red, a fixed one as any
/// other (live asm-everyday-1125 "Row look").
fn instance_row_color(suppressed: bool, hidden: bool, failing: bool) -> Rgba {
    if suppressed || hidden {
        noshape_ui::role::text_faint()
    } else if failing {
        failing_ink()
    } else {
        noshape_ui::role::text_primary()
    }
}

#[cfg(test)]
mod suppressed_text_tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn a_hidden_mate_in_error_is_faded_red() {
        assert_eq!(feature_row_color(false, false, true), noshape_ui::role::assembly_failed_hidden());
        assert_eq!(feature_row_color(false, false, false), noshape_ui::role::danger_text());
        assert_eq!(feature_row_color(false, true, true), noshape_ui::role::text_faint());
    }

    /// Live asm-everyday-1125 "Row look": a fixed instance's row text unchanged rgb(51,51,51); a hidden or suppressed
    /// one rgb(51,51,51) at opacity 0.5 on white.
    #[::core::prelude::v1::test]
    fn instance_rows_fixed_plain_hidden_and_suppressed_faded() {
        let (plain, faint) = (noshape_ui::role::text_primary(), noshape_ui::role::text_faint());
        assert_eq!([(false, false), (false, true), (true, false)].map(|(suppressed, hidden)| instance_row_color(suppressed, hidden, false)), [plain, faint, faint]);
        if !noshape_ui_test_support::in_classic(module_path!(), "instance_rows_fixed_plain_hidden_and_suppressed_faded", crate::theme::set_dark) {
            return;
        }
        assert_eq!(instance_row_color(false, false, false), gpui_kit::rgb(0x333333), "fixed (or plain)");
        assert_eq!(instance_row_color(false, true, false), gpui_kit::rgb(0x999999), "hidden");
        assert_eq!(instance_row_color(true, false, false), gpui_kit::rgb(0x999999), "suppressed");
    }

    #[::core::prelude::v1::test]
    fn suppressed_rows_are_italic_and_struck_through() {
        let mut d = suppressed_text(div(), true);
        let t = d.text_style();
        assert_eq!(t.font_style, Some(FontStyle::Italic));
        assert!(t.strikethrough.is_some());
        let mut plain = suppressed_text(div(), false);
        let t = plain.text_style();
        assert!(t.font_style.is_none() && t.strikethrough.is_none());
    }
}

/// The "Instances (N)" count: live counts the list's top-level rows, an
/// instance outside any pattern or a pattern / Replicate row, not every
/// instance (4 parts + Replicate 1 + 2 patterns read "Instances (7)" with
/// 10 instances; behaviours "(6) Patterns"; qa5 P2-A6).
fn top_level_rows(instances: impl Iterator<Item = InstanceId>, generated: &std::collections::HashSet<InstanceId>, patterns: usize) -> usize {
    instances.filter(|i| !generated.contains(i)).count() + patterns
}

/// Scene triangles from which an assembly's bodies get their coarser display levels (live refines a big assembly's
/// occurrences from Coarse by screen-space error, live2 tess-1118; asm-xdev-subs has 2.1 M at Fine). Under it nothing
/// changes.
const BIG_SCENE_TRIANGLES: usize = 1_000_000;

/// Whether `r` draws more than [`BIG_SCENE_TRIANGLES`] at its finest levels.
fn big_scene(r: &AssemblyResult) -> bool {
    r.occurrences.iter().map(|o| o.mesh.indices.len() / 3).sum::<usize>() > BIG_SCENE_TRIANGLES
}

#[cfg(test)]
mod instance_count_tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn instances_header_counts_top_level_rows() {
        // Part 1 <1>, Part 2 <1> and Circular pattern 1 with 3 copies.
        let ids: Vec<InstanceId> = (1..=5).map(InstanceId).collect();
        let generated: std::collections::HashSet<InstanceId> = ids[2..].iter().copied().collect();
        assert_eq!(top_level_rows(ids.iter().copied(), &generated, 1), 3);
        assert_eq!(top_level_rows(ids.iter().copied(), &Default::default(), 0), 5);
    }
}

/// The exact boxes of the Part Studios' parts (and surfaces), by studio and body, worked out on every core.
fn exact_boxes(regens: &[(TabId, Arc<noshape_model::regen::RegenResult>)]) -> std::collections::HashMap<(TabId, BodyId), (DVec3, DVec3)> {
    noshape_render::threads::lower_priority();
    let bodies: Vec<(TabId, &noshape_model::regen::context::Body)> = regens
        .iter()
        .flat_map(|(tab, r)| r.display.bodies.iter().filter(|b| matches!(b.kind, BodyKind::Solid | BodyKind::Surface)).filter_map(move |b| r.context.bodies.iter().find(|c| c.id == b.id).map(|c| (*tab, &**c))))
        .collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = bodies.len().div_ceil(threads).max(1);
    std::thread::scope(|s| {
        let handles: Vec<_> = bodies
            .chunks(chunk)
            .map(|c| {
                s.spawn(move || {
                    noshape_render::threads::lower_priority();
                    c.iter().filter_map(|(tab, b)| Some(((*tab, b.id.clone()), b.shape.bounding_box(true).ok().map(|bb| (bb.min, bb.max))?))).collect::<Vec<_>>()
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    })
}
