//! Onshape interaction behaviors of the Part Studio that are not tied to a
//! single panel: hide/show (Y, Shift+Y), isolate / make transparent
//! (Shift+I, Shift+T), Select other (`), the S shortcut toolbar, previous
//! view and zoom to selection/window, unified picking with filter feedback,
//! cross-highlighting between the feature list and the graphics area,
//! feature-list reordering rules and the automatic Add/Remove choices of a
//! new Extrude.

use super::manipulators::LateFrom;
use super::{FeatureDrag, PartStudioView, SketchShows, feature_icon, kind_matches};
use crate::scene_builder::{PickKind, PickTarget};
use crate::theme::with_alpha;
use glam::DVec2;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use noshape_model::display::{FeatureStatus, StudioDisplay};
use noshape_model::interaction;
use noshape_model::params::{ParamValue, ParamValues, QueryFilter};
use noshape_model::reference::{BodyId, FeatureId, Reference};
use noshape_ops::session::Undo;

/// Flange's and Hem's "Edges or side faces" box (model-data's sheet metal `SM_EDGES`).
const SM_EDGES_FILTER: QueryFilter = QueryFilter(QueryFilter::EDGE.0 | QueryFilter::PLANAR_FACE.0);
/// Corner's and Bend relief's box (model-data's `SM_CORNER`).
const SM_CORNER_FILTER: QueryFilter = QueryFilter(QueryFilter::VERTEX.0 | QueryFilter::EDGE.0 | QueryFilter::PLANAR_FACE.0);
use noshape_render::Camera;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Isolate (Shift+I) keeps the chosen parts opaque; Make transparent
/// (Shift+T) makes them transparent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolateMode {
    Isolate,
    Transparent,
}

pub struct Isolation {
    pub mode: IsolateMode,
    pub bodies: Vec<BodyId>,
    /// The transparency slider, 0 to 1: Isolate's "Adjust opacity" knob (`isolate_ui::isolate_alpha`), Make
    /// transparent's `iso_look`.
    pub opacity: f32,
    /// Isolate › Show internal geometry (unticked at each Isolate…).
    pub show_internal: bool,
    /// "Select transparent geometry": picks may land on transparent parts.
    pub select_transparent: bool,
    /// "Expand: distance" slider step, 0 to 10: parts within a growing
    /// distance join the chosen ones (`isolation_transparent`).
    pub expand: usize,
}

/// The part Ctrl+C copies when no feature is selected: the selected part,
/// else the part of the first selected face, edge or vertex.
pub(crate) fn part_to_copy(selection: &[Reference], body_of: impl Fn(&Reference) -> Option<BodyId>) -> Option<BodyId> {
    selection.iter().find_map(|r| if let Reference::Body(b) = r { Some(b.clone()) } else { None }).or_else(|| selection.iter().find_map(body_of))
}

#[cfg(test)]
mod part_to_copy_tests {
    use super::*;
    use noshape_model::reference::FeatureId;
    use std::prelude::v1::test;

    /// CTRL-C-PART: a part row's selection copies that part; a face copies its part; nothing else, nothing.
    #[test]
    fn ctrl_c_copies_the_selected_part() {
        let part = BodyId { feature: FeatureId(7), index: 0 };
        let p = part.clone();
        let body_of = move |r: &Reference| matches!(r, Reference::Face(_)).then(|| p.clone());
        assert_eq!(part_to_copy(&[Reference::Body(part.clone())], &body_of), Some(part.clone()));
        let face = Reference::Face(noshape_model::reference::TopoName::face(FeatureId(7), noshape_model::reference::Role::New(0)));
        assert_eq!(part_to_copy(&[Reference::Origin, face], &body_of), Some(part));
        assert_eq!(part_to_copy(&[Reference::Origin], &body_of), None);
    }
}

/// The Dynamic suppression box's autofill key (`UiState::cell_completion`).
pub(super) const DYN_SUPPRESSION_KEY: &str = "dyn-suppression";

/// What the Dynamic suppression dialog sets: a feature's "Unsuppressed if"
/// expression, or that of every feature in a folder.
#[derive(Clone, Copy)]
pub enum DynTarget {
    Feature(FeatureId),
    Folder(u32),
}

/// Open "Select other" list: candidates nearest first, highlighted index.
pub struct SelectOther {
    pub hits: Vec<Reference>,
    /// The highlighted entry (bold): none when opened from a menu.
    pub index: Option<usize>,
    /// Viewport-local point it was opened for: the click zone's centre.
    pub at: DVec2,
    pub in_zone: bool,
    pub moved_out: bool,
    pub scroll: ScrollHandle,
}

thread_local! {
    /// Where feature dialogs open, for every tab and session (live feel/chrome.json "dialogs": one stored layout for
    /// all feature dialogs, `panelLayoutManager.<userId>.feature-dialog`); none: the graphics area's top left.
    static FEATURE_DIALOG_POS: std::cell::Cell<Option<(f32, f32)>> = std::cell::Cell::new(
        std::fs::read_to_string(feature_dialog_pos_path()).ok().and_then(|t| serde_json::from_str::<(f32, f32)>(&t).ok()).filter(|(x, y)| x.is_finite() && y.is_finite()),
    );
}

fn feature_dialog_pos_path() -> std::path::PathBuf {
    crate::paths::config_dir().join("feature_dialog_place.json")
}

/// Where feature dialogs open (its top left in the graphics area).
pub(crate) fn feature_dialog_pos() -> Point<Pixels> {
    FEATURE_DIALOG_POS.with(|c| c.get()).map_or_else(noshape_ui::form_place, |(x, y)| point(px(x), px(y)))
}

/// A feature dialog moved to `p` (kept for every tab; [`save_feature_dialog_pos`] stores it).
pub(crate) fn set_feature_dialog_pos(p: Point<Pixels>) {
    FEATURE_DIALOG_POS.with(|c| c.set(Some((f32::from(p.x), f32::from(p.y)))));
}

/// Back to the default place (tests: the place is per thread, the config file isn't written).
#[cfg(test)]
pub(crate) fn reset_feature_dialog_pos() {
    FEATURE_DIALOG_POS.with(|c| c.set(None));
}

/// Stores the feature dialogs' place for later sessions (off the UI thread), once a move ends.
pub(crate) fn save_feature_dialog_pos(cx: &App) {
    let Some(p) = FEATURE_DIALOG_POS.with(|c| c.get()) else { return };
    cx.background_spawn(async move {
        let _ = std::fs::write(feature_dialog_pos_path(), serde_json::to_string(&p).unwrap_or_default());
    })
    .detach();
}

/// Onshape's Select other constants (woolsthorpe: SELECTION_DIALOG_OFFSET_X /
/// _Y, SELECT_OTHER_CLICK_ZONE_RADIUS_PX, _PICK_RADIUS_PX, _MAXIMUM_ELEMENTS)
/// and the dialog's size (dom/select-other-popup.txt: 220 × 149).
/// The offset as live places it (behaviours "spec: psui part-studio.md 2.16 /
/// 2.17 … Select other": the pointer + (100, 51); the bundle's −25 is from
/// another origin).
/// Where a feature dialog dragged to `p` (its top left, in the graphics area of `area`) lands (live feel/chrome.json
/// "dialogs"): inside the area, and within 10 px of its top, right or bottom edge snapped to it, 3, 0 and 2 px off;
/// the left edge doesn't snap.
pub(crate) fn place_feature_dialog(p: Point<Pixels>, size: Size<Pixels>, area: Size<Pixels>) -> Point<Pixels> {
    const REACH: f32 = 10.;
    let (w, h) = (f32::from(size.width), f32::from(size.height));
    let (aw, ah) = (f32::from(area.width), f32::from(area.height));
    let mut x = f32::from(p.x).min(aw - w).max(0.);
    let mut y = f32::from(p.y).min(ah - h).max(0.);
    if aw - (x + w) <= REACH {
        x = (aw - w).max(0.);
    }
    if y <= 3. + REACH {
        y = 3.;
    } else if ah - (y + h) <= 2. + REACH {
        y = (ah - h - 2.).max(3.);
    }
    point(px(x.round()), px(y.round()))
}

pub(super) const SELECT_OTHER_OFFSET: (f32, f32) = (100., 51.);
const SELECT_OTHER_ZONE_PX: f64 = 8.;
/// The zoom-window mode's prompt (live part-studio/psui-kb-w-armed).
pub(super) const ZOOM_WINDOW_PROMPT: &str = "Drag to create zoom bounding box.";
/// Select other's reach: live sel27-other-rclick-overlap lists Part 2's top edges 10.1 px from the pointer, not Part
/// 1's edge 11.9 px away (live's camera, 0.275 mm/px).
const SELECT_OTHER_PICK_PX: f64 = 11.;
/// The origin glyph's radius (11 px across): a model vertex under it isn't picked (live dov357-near-inside: 4.8 px off).
pub(super) const ORIGIN_COVER_PX: f64 = 5.5;
const SELECT_OTHER_MAX: usize = 20;
/// Where the S key's tools open until the toolbar has been drawn once.
const PALETTE_TOP: Pixels = px(76.);
pub(super) const SELECT_OTHER_SIZE: (f32, f32) = (220., 149.);
/// Select other's height with nothing found ("(No selections found)", live 83 px).
pub(super) const SELECT_OTHER_EMPTY_H: f32 = 83.;

/// Consumed dialog picks: (picks, accent picks, before-model, lines).
pub type ConsumedLines = (Vec<Reference>, Vec<Reference>, Vec<Reference>, Option<Reference>, usize, Vec<noshape_render::Instance>);

/// View state for the behaviors above.
/// A removed part's outline's key: the model before the feature (by address) and the part's faces.
pub type RemovedOutlineKey = (usize, Vec<Reference>);

/// Manipulator anchors of faces, by face, for the context they were computed in.
type FaceAnchors = (Arc<noshape_model::regen::context::Context>, std::collections::HashMap<Reference, Option<(glam::DVec3, glam::DVec3)>>);

/// Input on a slow sketch that waits for its solve.
pub type WaitingInput = Box<dyn FnOnce(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)>;

/// The shown faces each feature made.
type FeatureFaces = std::collections::HashMap<FeatureId, Vec<Reference>>;

pub struct UiState {
    /// The inserted Variable Studios' variables the last regeneration used.
    pub(super) regen_vars: std::collections::BTreeMap<String, noshape_units::Quantity>,
    /// Edit in context: the assembly shown around the part.
    pub(super) in_context: Option<super::in_context::InContextUi>,
    /// Assembly contexts › ⋯ › Rename…: the context and its name field.
    pub(super) context_rename: Option<(u32, Entity<gpui_kit::component::input::InputState>, std::rc::Rc<Subscription>)>,
    /// The feature whose context arrow is hovered: its context references
    /// are outlined in magenta (live assembly/506).
    pub(super) context_arrow_hover: Option<noshape_model::FeatureId>,
    pub isolate: Option<Isolation>,
    /// The plane of the sketch last closed: ui-script `sketch_point` targets after ✓ (live keeps it for a dialog
    /// the sketch went into).
    pub(super) last_sketch_frame: Option<noshape_model::display::PlaneFrame>,
    /// Derived rows whose derived sketches are listed under them (▸ open).
    pub derived_open: std::collections::HashSet<FeatureId>,
    /// Features from another document's version that has a newer one (the row's update indicator), and the type ids
    /// they were read for; read off the UI thread.
    pub outdated_linked: std::collections::HashSet<FeatureId>,
    pub linked_read: Vec<(FeatureId, String)>,
    pub linked_task: Option<gpui_kit::Task<()>>,
    /// The open dialog's feature info shown as the graphics bubble.
    pub dialog_info: Option<String>,
    /// The open Sketch dialog has no plane yet: its bubble asks for one.
    pub plane_prompt: bool,
    /// Cameras before discrete view changes (Previous view).
    pub cam_history: Vec<Camera>,
    /// Last pointer position over the viewport (viewport-local).
    pub pointer: Option<DVec2>,
    /// The pick under the pointer as the pick buffer has it (before Alt and
    /// the active field's filter), so Alt going down or up re-hovers.
    pub hover_raw: Option<PickTarget>,
    /// In sketch mode: the GPU's last hover pick and the id it was resolved to (`sketch_hover_id`), so a move that
    /// keeps the GPU's pick (the plane behind a line) still re-resolves to what is in reach under the pointer.
    pub sketch_gpu_hover: Option<(Option<u32>, Option<u32>)>,
    /// Where an entity was just mirrored or a chain ended by Esc: nothing hovers until the pointer leaves it (live
    /// workflow 22 steps 11 and 35: drawn plain under the still pointer).
    pub sketch_hover_held_at: Option<DVec2>,
    /// Where the sketch's last press was, until its release.
    pub sketch_pressed_at: Option<DVec2>,
    /// The hover is what `hover_by_place` found at the press, until its release.
    pub hover_of_press: bool,
    /// What stays lit while the hover is held.
    pub sketch_hover_kept: Option<noshape_sketch::EntityId>,
    /// The hold is an Esc's that ended a chain mid-shape: only a real move ends it (a move in place doesn't).
    pub sketch_hover_held_by_esc: bool,
    /// The Dimension tool's pick Esc dropped under the pointer: it doesn't light until the pick under the pointer is
    /// something else (live2 hm1217-hovreach c: a 1 px step leaves it unlit, e: leaving and coming back lights it).
    pub sketch_hover_spent: Option<noshape_sketch::EntityId>,
    /// The open sketch's constraint count when Q took "Sketch could not be solved." away: it stays away while the
    /// sketch keeps that count (live sketch-hover-over-b s59 to s70, over-d s92).
    pub not_solved_closed_at: Option<usize>,
    /// Where a feature dialog was accepted: nothing hovers until the pointer moves (live workflows-1123 03 steps 12-14:
    /// after Enter the bend under the still pointer drawn plain).
    pub hover_held_at: Option<DVec2>,
    /// Outside sketch mode, the GPU's hover pick and what the shown sketches' reach made of it
    /// (`shown_sketch_hover_id`), resolved again as the pointer moves.
    pub shown_sketch_gpu_hover: Option<(Option<u32>, Option<u32>)>,
    /// Alt is down: hover and clicks go through see-through parts.
    pub alt_held: bool,
    /// The pick under the pointer before midpoint snapping
    /// ([`PartStudioView::update_hover`]).
    pub hover_pick: Option<PickTarget>,
    /// The hovered edge whose midpoint marker shows: its midpoint can
    /// become the hover target ([`PartStudioView::update_hover`]).
    pub midpoint_armed: Option<Reference>,
    /// The Use tool's edge whose middle a click takes, off the edge too ([`PartStudioView::follow_use_middle`]).
    pub use_middle: Option<Reference>,
    /// What the last click took, until the pointer hovers something else.
    pub clicked_still_hovered: Option<Reference>,
    /// The last [`PartStudioView::sketch_midpoint_hidden`] answer: the curve, its midpoint on screen, hidden.
    pub midpoint_hidden: Option<(Reference, DVec2, bool)>,
    /// The hovered midpoint drawn as its edge hovered (band and dark marker), not the disc: the hover reached it from
    /// nothing or a face, not from its edge or a vertex of it ([`PartStudioView::update_hover`]); without Measure only
    /// by a jump, until the pointer's next move.
    pub midpoint_band: bool,
    /// The pointer where that look began without Measure.
    pub midpoint_band_at: Option<DVec2>,
    /// The pointer's place before its last move.
    pub pointer_before: Option<DVec2>,
    /// The hover before the one at the pointer's place, and that place ([`Self::midpoint_band`]: a pick can light the
    /// edge a moment before its midpoint at the same place).
    pub hover_left: Option<Reference>,
    /// What the list's row under the pointer lights.
    pub row_hover: Option<Reference>,
    pub hover_set_at: Option<DVec2>,
    /// Redraws when a left entity's lingering glyphs are due to go (nothing else may draw then).
    pub glyph_linger_task: Option<Task<()>>,
    /// Wakes the line the hover lit after the pointer's last move once it has rested there.
    pub edge_wake_task: Option<Task<()>>,
    /// Entities left whose glyph rows linger, each from when it was left (the app's clock).
    pub glyph_linger: Vec<(noshape_sketch::EntityId, std::time::Instant)>,
    /// Where each line's glyph row was placed: the pointer's spot on the plane when its hover started.
    pub glyph_row_places: std::collections::HashMap<noshape_sketch::EntityId, DVec2>,
    /// The pointer's last move in viewport px when each entity's hover started (a circle's row with Show constraints off).
    pub glyph_row_moves: std::collections::HashMap<noshape_sketch::EntityId, DVec2>,
    /// The sketch's hover is a letter standing for its text's box line.
    pub letter_hover: bool,
    /// The sketch entity last hovered and when (the app's clock): a point left soon after was only passed over.
    pub hover_began: Option<(noshape_sketch::EntityId, std::time::Instant)>,
    /// The pointer's last viewport position and its last move there (px).
    pub pointer_last: Option<(DVec2, DVec2)>,
    /// The pointer when each point's glyph row (Show constraints off) appeared, kept while the row shows.
    pub point_row_pointers: std::collections::HashMap<noshape_sketch::EntityId, Option<DVec2>>,
    /// The most glyphs each circle's row has had while it shows: where the row starts.
    pub circle_row_slots: std::collections::HashMap<noshape_sketch::EntityId, f32>,
    /// The entity a Select click landed on (Show constraints off) and whether Shift was held: a line's tile row then
    /// stays at rest (Shift) or hides while the pointer stays on it.
    pub tile_row_click: Option<(noshape_sketch::EntityId, bool)>,
    /// The constraint glyphs drawn last frame: (constraint, its entity, top-left in viewport px; 20 px boxes).
    pub glyph_boxes: Vec<(noshape_sketch::ConstraintId, noshape_sketch::EntityId, f32, f32)>,
    /// The glyph whose clear margin gave the hover (and the press) to the sketch entity under the pointer.
    pub glyph_yielded: Option<noshape_sketch::ConstraintId>,
    /// The pressed constraint tile's corner in the view, until the pointer's first move.
    pub glyph_press_tile: Option<DVec2>,
    /// While a right press beside a tile's middle looks for what lies behind it.
    pub glyph_through: bool,
    /// The glyph whose 20 px tile (not its clear margin) is under the pointer.
    pub glyph_tile: Option<noshape_sketch::ConstraintId>,
    /// Mate connector inference points of the hovered entity (inference.rs) and their computation.
    pub inference: Option<super::inference::InferenceHover>,
    pub inference_task: Option<Task<()>>,
    pub select_other: Option<SelectOther>,
    /// A Ctrl press on nothing in a sketch (viewport px): released there it opens the menu, dragged it is a box that
    /// takes out of the selection (live sel-gestures-1122).
    pub sketch_ctrl_press: Option<DVec2>,
    /// S shortcut toolbar position (viewport-local).
    pub mini_toolbar: Option<DVec2>,
    /// The open Camera and render options menu (its button shows pressed).
    pub camera_menu: Option<WeakEntity<crate::os_menu::OsMenu>>,
    /// Feature list search box.
    pub filter: Option<(Entity<InputState>, Subscription)>,
    pub filter_query: String,
    /// Feature row under the pointer (its geometry is highlighted).
    pub list_hover: Option<FeatureId>,
    /// The feature row hover coming (`list_hover`'s next value) and its 100 ms timer (live debounces feature hover
    /// in and out: feel/featurelist.json "geometry_highlight").
    pub list_hover_next: Option<(Option<FeatureId>, Task<()>)>,
    /// Last clicked feature (anchor of Shift+click ranges).
    pub anchor: Option<FeatureId>,
    /// Last clicked part row (anchor of the Parts list's Shift+click ranges).
    pub part_anchor: Option<BodyId>,
    /// Where the selected feature rows stand among the selection's picks (how many came before the first row): live
    /// keeps the pick order (measure-matrix mmq-07: Mate connector 1's row, then Part 1).
    pub feature_pick_at: usize,
    /// A face's feature and its sketch, lit in the list after a double-click on the face, while the selection
    /// stays as that left it (live 1957 (4): the related highlight stays after a face double-click).
    pub dblclick_related: Option<(HashSet<FeatureId>, Vec<Reference>)>,
    /// The sketches a reopened feature's fields hold: their regions pickable while it is edited, hidden or not (live
    /// b33-reg-face-circles-edit-pick-crescent: Sketch 2's crescent clicked off in Extrude 2's dialog).
    pub edit_sketches: Vec<FeatureId>,
    /// Those of them its fields no longer hold.
    pub edit_sketches_out: Vec<FeatureId>,
    /// The sketches a reopened feature's dialog shows, hidden by hand while it is open (live hm1230-hideopen-ex1: Hide
    /// other sketches; the next dialog shows them again).
    pub edit_hidden: Vec<FeatureId>,
    /// Whether the scene was last built with that double-click's sketch shown.
    pub dblclick_drawn: Vec<FeatureId>,
    /// And those of them drawn through the parts.
    pub dblclick_through_drawn: Vec<FeatureId>,
    /// Last viewport click (double-click detection).
    pub last_click: Option<(Reference, Instant)>,
    /// A box begun as a long press took something: the next click does nothing.
    pub click_off: bool,
    /// Focus of the feature list (rollback bar arrow keys).
    pub list_focus: FocusHandle,
    /// The feature list's scroll position and size (qa4: rows out of view
    /// are drawn as empty rows, `render_feature_list`).
    pub list_scroll: ScrollHandle,
    /// Feature-list autoscroll while a row or the rollback bar is dragged:
    /// px/s (positive down) and whether its loop is running.
    pub list_autoscroll: f32,
    pub list_autoscrolling: bool,
    /// The rollback bar took the keyboard (↑/↓ or a click on it) while these
    /// features were selected; it reads light blue until the selection changes.
    pub rollback_keyboard: Option<Vec<noshape_model::reference::FeatureId>>,
    /// The rollback bar under the pointer, by its place in the list (a bar moved by the keyboard isn't lit).
    pub rollback_hovered: Option<usize>,
    /// The rollback bar was just dragged: no tooltip on it until the pointer leaves it (live cov-1120 R8).
    pub rollback_tip_off: bool,
    /// The row the rollback bar was dropped on: no tooltip on it until the pointer leaves it, its hover band kept
    /// (live rollback-drop-tip-1120: none in 2.2 s, nor after a 1 px move).
    pub rollback_drop_row: Option<noshape_model::reference::FeatureId>,
    /// A feature row double-clicked: no tooltip on it until the pointer leaves it (live row-tip-dblclick-1124). When
    /// the pointer came onto a feature row; the row last pressed before its tooltip showed.
    pub row_tip_held: Option<noshape_model::reference::FeatureId>,
    /// After a drop of dragged features, the row they went in after (the one the drop line was under) and the moved
    /// rows: no tooltip on that row till the pointer moves on a row neither it nor a moved one, or leaves the list.
    /// The moved rows show theirs at once (live2 ev1212-fl-reorder-error-row-tooltip-dwell-stay: Sketch 2 dropped
    /// below Extrude 2, straight on to Extrude 2 none in 4.8 s; -above-input-tooltip-dwell-stay and the fl47 retake
    /// 08f2977e s18: the dropped row under the pointer shows its own; -reenter: after a move elsewhere, shown).
    pub row_tip_target_held: Option<(noshape_model::reference::FeatureId, Vec<noshape_model::reference::FeatureId>)>,
    /// The hold's release, once the pointer has stayed off the held row `ROW_TIP_RELEASE`.
    pub row_tip_release: Option<Task<()>>,
    pub row_early_press: Option<noshape_model::reference::FeatureId>,
    /// A quick double-click's name-only tip beside its row while the dialog is open, till the pointer leaves.
    pub row_name_tip: Option<(noshape_model::reference::FeatureId, AnyView)>,
    /// The same for a default geometry row (live sel-gestures-1122 bar-over-top-held: Top lit, its eye shown).
    pub rollback_drop_dg: Option<Reference>,
    /// The edited sketch's splines were given handle arms on entry: regenerate once the display is applied.
    pub regen_for_arms: bool,
    /// The last toast that hides by itself (`flash_for`): Esc drops it.
    pub flashed: Option<(noshape_model::display::FeatureStatus, String)>,
    /// Counts `flash_for` toasts: a toast's timer hides only its own, not a later one with the same text.
    pub flash_seq: u64,
    /// "Show dependencies" panel for a feature.
    pub dependencies: Option<FeatureId>,
    pub cube_hover: Option<super::view_cube::CubeCell>,
    pub cube_origin: Option<Point<Pixels>>,
    /// Measure details pinned open with `[`.
    pub measure_pinned: bool,
    /// A click in the graphics area took the keyboard off Measure's field (live chk21-measure-*: focus none).
    pub measure_keyboard_left: bool,
    /// Toolbar groups whose face is the last tool picked from the dropdown.
    pub toolbar_faces: std::collections::HashMap<&'static str, &'static str>,
    /// Search tools: name and description of the hovered result.
    /// Tool search: the highlighted result and "Highlight tool in toolbar".
    pub palette_sel: usize,
    /// Appearances panel: the "Sketches and curves" tab is open.
    pub appearance_sketches: bool,
    /// The Appearances panel's row texts as last drawn, top to bottom (a ui-parity state's `panels`).
    pub appearance_rows: Vec<String>,
    /// The open Graphics preferences dialog.
    pub graphics_dialog: Option<(Entity<crate::graphics_prefs_dialog::GraphicsPrefsDialog>, Subscription)>,
    pub palette_no_highlight: bool,
    /// Tool search: the viewport's top in window coordinates (the popover
    /// hangs from the window's right edge, over any right panel, as live).
    pub palette_top: std::rc::Rc<std::cell::Cell<Pixels>>,
    /// When the tool search last closed (a click on its toggle closes it
    /// through the outside click; the click itself must not reopen it).
    pub palette_closed: Option<std::time::Instant>,
    /// Variable hovered in the variable table.
    pub var_hover: Option<FeatureId>,
    /// The Variable table's own table is folded (header ⌄ / Collapse all tables).
    pub var_folded: bool,
    /// The Variable table's add row takes the focus on the next render
    /// (after a variable was added from it).
    pub var_focus_new: bool,
    /// Configured properties: the part shown ("Properties for ▾"), the
    /// selected cell (row, input id or property) and the table's focus.
    pub cp_part: Option<noshape_model::BodyId>,
    pub cp_selected: Option<(usize, String)>,
    pub cp_focus: Option<FocusHandle>,
    /// The table's input cells by row and column (`cell_input` keys; `None`
    /// for read-only cells): Enter moves down, Tab right (live 10-20 q).
    pub cp_grid: Vec<Vec<Option<String>>>,
    /// The "Variable input" / "Edit <name>" dialog of a configuration
    /// variable.
    pub var_input: Option<(Entity<crate::input_dialog::InputDialog>, Subscription)>,
    /// Inspection › Datum: its dialog and the symbol being placed.
    pub datum_edit: Option<super::annotations_ui::DatumEdit>,
    /// An annotation picked with its menu's Select.
    pub annotation_selected: Option<u32>,
    pub annotation_drag: Option<super::annotations_ui::AnnotationDrag>,
    /// Variable table: where a dragged Variable Studio table would drop
    /// (`usize::MAX`: over the Part Studio's own table, refused).
    pub var_drop: Option<usize>,
    /// A variable table column being resized: (column, the guide's x from the table's left).
    pub var_col_drag: Option<(usize, f32)>,
    /// A variable row being dragged: the row it goes before (the row count: after the last).
    pub var_row_drop: Option<usize>,
    /// A Value cell's `#` / word autofill list (the cell's key).
    pub cell_completion: Option<crate::var_complete::VarCompletion>,
    /// Per Value cell key: its variable's kind (units offered) and the variables above it (in scope).
    pub var_scope: std::collections::HashMap<String, (Option<noshape_units::Dim>, std::collections::BTreeMap<String, noshape_units::Quantity>)>,
    /// Inspection panel: the pressed tool (a pick mode until Esc) and the open ⋯.
    pub inspection_tool: Option<&'static str>,
    pub inspection_more: bool,
    /// Inspection panel: default tolerances picker and Characteristics filters.
    pub insp: super::default_tolerances::InspectionView,
    /// Custom tables panel (selected table, its result, the hovered row).
    pub ct: super::custom_tables::CtState,
    /// The Add custom features panel while open.
    pub add_features: Option<super::custom_features::AddFeatures>,
    /// Variable Studio tables shown in the Variable table panel.
    pub var_tables: std::collections::HashMap<noshape_model::document::TabId, AnyView>,
    /// Section view planes (Shift+X).
    pub section: Vec<super::section::SectionPlane>,
    /// The section planes last turned off: Shift+X brings them back, offset and all (live2 view-tools-1118).
    pub section_last: Vec<super::section::SectionPlane>,
    /// Section view dialog, and the parts excluded (false) or the only ones
    /// included (true) in the cut.
    pub section_dialog: Option<super::section::SectionDialog>,
    /// The section offset box being typed into (section.rs).
    pub section_offset_edit: Option<(Entity<gpui_kit::component::input::InputState>, Subscription)>,
    /// The section manipulator: the last ring drag (its angle shows in the
    /// value box), the base moved over the plane, a base drag, the hovered handle.
    pub section_rot: Option<super::section_manip::RingDrag>,
    pub section_base: Option<glam::DVec3>,
    pub section_base_drag: bool,
    /// What a base drag snaps to (point, entity lit) and the drag's last
    /// position (a hover pick arriving later re-snaps there).
    pub section_snap: Option<(glam::DVec3, Reference, Option<glam::DVec3>)>,
    pub section_snap_pos: Option<glam::DVec2>,
    /// The section value box (live skb "assembly section" 2–3): shown from
    /// an arrow or ring drag until Esc; the plane's offset when the arrow
    /// drag started (the box reads the distance from it).
    pub section_box: bool,
    pub section_drag0: Option<f64>,
    /// Where an arrow was pressed: the section's and Fillet's drags wait 5 px (live section-1118, manip-1118b).
    pub arrow_press: Option<glam::DVec2>,
    /// A move at least `ARROW_ARM_PX` from `arrow_press` came: the next move drags (live ad401, ad404).
    pub arrow_armed: bool,
    pub section_hover: Option<super::section_manip::SectionHandle>,
    /// Another section plane's handle under the cursor (its index).
    pub section_hover_other: Option<(usize, super::section_manip::SectionHandle)>,
    pub section_parts: Option<(bool, Vec<BodyId>)>,
    /// The Section view's Intersection tab: only the cut shows (kept after ✓ and on reopening, live2 sv2 12-12).
    pub section_intersection: bool,
    /// The section plane whose caps are under the pointer (live 2255: all its caps pre-highlighted, kept when the
    /// pointer leaves the graphics, cleared by hovering anything else there).
    pub cap_hover: Option<usize>,
    /// Open Appearance editor, and faces of a hovered appearance row.
    pub appearance_edit: Option<super::appearance::AppearanceEdit>,
    /// Tab › Show code: the code panel docked on the right (live part-studio/615); its code view once written (off
    /// the UI thread: std's feature modules load the first time).
    pub show_code: Option<Option<AnyView>>,
    pub show_code_task: Option<Task<()>>,
    /// `NOSHAPE_PERF`: the opened studio's first preview (1) and full (2) displays had their frames armed.
    pub open_frames: u8,
    /// The opened studio's first full display was applied (until then its scenes build off the UI thread).
    pub first_full_shown: bool,
    /// Opening: when, the first display (cached or real) drawn, and the timer that shows the loading state after
    /// `display_cache::LOADING_DELAY` (live2 feedback.json documentLoad).
    pub opened_at: std::time::Instant,
    pub loaded: bool,
    pub loading_timer: Option<Task<()>>,
    /// The display cache (cached_open.rs): looked up once; its display standing in (view-only) until a real one
    /// is in; the lookup and the save; the key of what is cached; an action waiting for the real model.
    pub cache_checked: bool,
    pub cached_view: bool,
    pub real_display_in: bool,
    pub cache_task: Option<Task<()>>,
    pub cache_save_task: Option<Task<()>>,
    pub cache_key: Option<String>,
    /// A List input just added: its italic "Name" row takes the keyboard when next drawn (its id).
    pub cfg_focus_new_row: Option<String>,
    /// The "No features are configured" notes the Configuration panel's last draw showed, one per input, in order.
    pub cfg_note: Vec<&'static str>,
    /// The contexts features referenced at the last regeneration (None until the first).
    pub known_contexts: Option<std::collections::HashSet<u32>>,
    /// A message the open dialog made ('New assembly context … created.' for its pick, a field's Configure), cleared
    /// when the dialog closes.
    pub context_note: Option<String>,
    /// A field configured in the open dialog: its "… added to <input>" toast, taken away with the column on cancel.
    pub configure_note: Option<String>,
    /// The regeneration's coarse (preview) display and its sequence number, cached with its full one.
    pub preview_for_cache: Option<(u64, std::sync::Arc<noshape_model::display::StudioDisplay>)>,
    pub after_regen: Option<super::cached_open::Deferred>,
    /// The open "Export as DXF/DWG" modal's File name (the suite reads its focus).
    pub cad_export_file: Option<WeakEntity<gpui_kit::component::input::InputState>>,
    pub appearance_hover: Vec<Reference>,
    /// Active analysis color map (Shift+C / Shift+D).
    pub analysis: Option<super::analysis::Analysis>,
    /// Per-vertex colors for the current display: (key, colors).
    pub vcolor_cache: Option<((usize, String), Option<super::appearance::VertexColors>)>,
    /// The curvature map's colours being worked out off the UI thread, for that key.
    pub curvature_job: Option<((usize, String), Task<()>)>,
    /// View in high quality (Shift+R).
    pub high_quality: bool,
    /// View in high quality was on in this session: Onshape keeps the Very
    /// fine meshes it refined until reload (live 10-23 a3), so the regen
    /// keeps the level after Shift+R goes off.
    pub high_quality_seen: bool,
    /// Parts list › Assign material…: the Material panel.
    pub material_panel: Option<super::material_panel::MaterialPanel>,
    /// Parts list › Where used…: its panel.
    pub where_used: Option<super::where_used::WhereUsedPanel>,
    /// Where panel dialogs were moved by their title.
    pub panels: crate::ui::PanelOffsets,
    pub cfg_box: crate::config_box::ConfigBox,
    pub cfg_fields: crate::config_field::Fields,
    /// The Create selection dialog.
    pub create_selection: Option<super::create_selection::CreateSelection>,
    /// Where the last context menu opened (window coordinates).
    pub menu_pos: Point<Pixels>,
    /// Paused regeneration: the studio when paused (for Discard).
    pub regen_paused: Option<noshape_model::partstudio::PartStudio>,
    /// Run one regeneration although paused.
    pub force_regen: bool,
    /// Regeneration times panel.
    pub show_regen_times: bool,
    /// Its sort: column (0 #, 1 Feature name, 2 Time) and descending.
    pub regen_sort: (u8, bool),
    /// Parts list: collapsed sections, height, part properties shown.
    pub collapsed_sections: HashSet<&'static str>,
    /// The parts list's share of the list panel's height once the separator
    /// was dragged (None: 35%, live).
    pub parts_height: Option<f32>,
    pub show_part_props: bool,
    /// The whole Features and parts list collapsed.
    pub list_collapsed: bool,
    /// Mass properties panel on its Face tab.
    pub mass_faces: bool,
    /// Mass properties' Face tab already said its faces aren't coplanar (once per pick, live mp412-two-faces-coplanar s10).
    pub mass_not_coplanar_said: bool,
    /// Mass properties: the graphics took the keyboard since the panel opened or a tab was clicked.
    pub mass_keyboard_left: bool,
    /// Mass properties: the selection as the panel opened or a graphics click left it; a part clicked in the list
    /// since gives "Parts to measure" the keyboard.
    pub mass_graphics_selection: Vec<Reference>,
    /// Mass properties values clicked to the unit's highest precision (live: a second click turns it back).
    pub mass_precise: std::collections::HashSet<&'static str>,
    /// The feature row clicked last, when (executor clock) and its platform press number: the list's own double-click
    /// ([`ROW_DOUBLE_CLICK`]).
    pub row_last_click: Option<(FeatureId, std::time::Instant, u64)>,
    /// The Measure, Analysis tools and Mass properties buttons' keyboard focus, Tab's stops from the graphics.
    pub eval_stops: Vec<FocusHandle>,
    /// Mass properties: "Mate connector for reference frame" is the active
    /// field (a mate connector picked in the list or graphics fills it), and
    /// the connector it holds.
    /// A part's shown center of mass (part, world point).
    pub com: Option<(BodyId, glam::DVec3)>,
    /// The center of mass being worked out off the UI thread for that part (Show center of mass on a big part).
    pub com_task: Option<(BodyId, Task<()>)>,
    pub mass_ref_active: bool,
    /// The selection Mass properties opened with: a part clicked since gives "Parts to measure" the keyboard (live
    /// mass-properties-add-part).
    pub mass_opened_with: Vec<Reference>,
    pub mass_reference: Option<Reference>,
    /// Mass and section properties › Show calculation variance, and the
    /// bounds of the parts last measured (by the model they came from: two
    /// more integrations a part, so only while ticked and once per model).
    pub mass_variance: bool,
    /// The Mass and section properties panel as the ui-parity state reads it (kept only while the driver runs).
    pub mass_state: Option<serde_json::Value>,
    /// The Measure panel as the ui-parity state reads it: its `dialog` and `measure` (kept only while the driver runs).
    pub measure_panel_state: Option<(serde_json::Value, serde_json::Value)>,
    /// Where the panel strip at the right edge was drawn: Measure covers all of it or none.
    pub rail_at: noshape_ui::StripPlace,
    /// The measured parts the no-material notice last looked at (it looks again only when they change).
    pub material_checked: Vec<BodyId>,
    /// The Mass properties tab not shown's picks (Part, Face), back when it is (live2 ev1214-session-mass-properties-tool).
    pub mass_tab_picks: [Vec<Reference>; 2],
    /// The picks a Mass properties tab click left: ✓ reads enabled till they change (live2
    /// ev1214-session-mass-properties-tool s22, s34: enabled after each tab click, disabled after the next pick). None
    /// when both tabs held the same, nothing (live mp410-face-tab s5, mp412-two-faces-wait s4, chk21-mass-face s5: disabled).
    pub mass_tab_switched: Option<Vec<Reference>>,
    /// The bottom-right Measure readout as live's recorder reads it (`measure.readout`: name, value, units).
    pub measure_readout: Vec<serde_json::Value>,
    /// The summary's last answered line, shown while a changed selection is measured (live measure-mass-1118).
    pub measure_last_line: Option<Vec<(String, noshape_model::regen::measure::Measurement)>>,
    /// A text's Area as its sketch's check mark left it, kept while it stays selected (live text23-hover-select s33).
    pub closed_text_area: Option<(Vec<Reference>, f64)>,
    /// The selection as Measure last showed it: three or more picks keep their sum in the readout once it closes.
    pub measured_in_panel: Vec<Reference>,
    /// In a sketch, its picks measured with the model picks beside them, by the picks' geometry (`sketch_mixed_measure`).
    pub sketch_mixed_measure: Option<(super::sketch::MixedKey, Vec<(String, String)>)>,
    /// The Measure panel's rows in a sketch (`sketch_panel_measurement`).
    pub sketch_panel_measure: Option<(super::sketch::MixedKey, Vec<(String, noshape_model::regen::measure::Measurement)>)>,
    /// Summary bar values clicked to 5 decimals (live measure.json "value_click": a click toggles 3 / 5), for the
    /// selection they were clicked on.
    pub measure_precise: (Vec<Reference>, std::collections::BTreeSet<String>),
    /// The summary value last clicked (its text selected, live measure.json "value_click"), for the selection it
    /// measured: Ctrl+C copies it.
    pub measure_text: Option<(Vec<Reference>, String)>,
    /// An in-feature mate connector's own editor beside the feature's dialog (live 1851), while open.
    pub sub_dialog: Option<(Entity<crate::feature_dialog::FeatureDialog>, Subscription)>,
    /// The no-material notice is due (shown ≈ 1 s after measuring; the ui-parity driver waits for it).
    pub material_notice_pending: bool,
    /// Mass properties' Part tab: the parts' mass properties and their variance, worked out off the UI thread
    /// (`crate::bg_job`), keyed by the parts, the model, their densities and whether the variance shows.
    pub mass_job: Option<crate::bg_job::BgJob<PartsMassKey, PartsMass>>,
    /// The values last shown, kept while a changed set of parts is measured (live mass-appear-1118: the old totals stay
    /// until the new ones come, no blank); cleared when the panel closes.
    pub mass_shown: Option<PartsMass>,
    /// Its Face tab's: the faces' properties, keyed by the faces, the model and the variance.
    pub face_mass_job: Option<crate::bg_job::BgJob<FaceMassKey, FaceMass>>,
    /// Mass Override changed in the open dialog (live ui-mass/10–15): the
    /// part, and its mass (kg; None = unticked, the computed mass). ✓
    /// stores it on the part; the mass box while it is typed into.
    pub mass_override_edit: Option<(BodyId, Option<f64>)>,
    pub mass_override_input: Option<(Entity<gpui_kit::component::input::InputState>, Subscription)>,
    /// The Mass box opened by ticking Override, nothing typed yet: the keyboard reads as the checkbox's (live
    /// mp413-override-mass s20), typing replaces the mass (s23).
    pub mass_override_ticked: bool,
    /// The OS's click count of the next viewport Click (`ViewportEvent::ClickCount`, sent just before it).
    pub click_count: usize,
    /// How long a failed Fillet or Chamfer's blame may rerun its picks before it gives up (`blend_blame`).
    pub blame_cap: Duration,
    /// Center of mass / inertia Override changed in the open dialog (live2 mass-override-1119): the part and the
    /// override (m in the Part Studio; kg·m² about the centre, column by column; None = unticked).
    pub com_override_edit: Option<(BodyId, Option<[f64; 3]>)>,
    pub inertia_override_edit: Option<(BodyId, Option<[f64; 9]>)>,
    /// The centre's (0–2) or an inertia cell's (3–11, row by row) box while it is typed into.
    pub mass_cell_input: Option<(usize, Entity<gpui_kit::component::input::InputState>, Subscription)>,
    /// Measure type filter (None = Show all).
    pub measure_type: Option<&'static str>,
    /// The Measure panel's Length / Angle unit selects (None = workspace units).
    pub measure_length_unit: Option<noshape_units::LengthUnit>,
    pub measure_angle_unit: Option<noshape_units::AngleUnit>,
    /// The feature dialog's size as last drawn (dragging keeps it inside the graphics area).
    pub dialog_size: std::rc::Rc<std::cell::Cell<Size<Pixels>>>,
    /// Feature dialog width after the user resized it.
    pub dialog_width: Option<Pixels>,
    /// Toolbar customization (removed tools, group order, S toolbar).
    pub toolbar: super::toolbar_prefs::ToolbarPrefs,
    /// The user's custom features as of this revision (custom_features.rs `MyCustomFeaturesRev`).
    pub my_custom_rev: u64,
    /// Customize toolbar… while it is open.
    pub tb_custom: Option<crate::toolbar_customize::Customize>,
    /// The Isolate slider being dragged (pressed on it, button still down).
    pub iso_slider_drag: Option<&'static str>,
    /// What an arrow's drag last wrote into its field (typed over, the drag stops writing).
    pub manip_last_text: Option<String>,
    /// The info message whose 5 s auto-dismiss is running (live: Onshape's
    /// message bubbles close after 5000 ms; errors and warnings stay).
    pub message_timed: Option<(noshape_model::display::FeatureStatus, String)>,
    /// When the timed message closes, and (a notice with a link) how long it stays after each input in the window:
    /// live keeps the Merge toast while the user works (workflows-1123 19: 58 s, inputs ≤ 11 s apart; left alone
    /// ≈ 35 s, 2351).
    pub message_until: Option<(Instant, Option<Duration>)>,
    /// Preview slider value (the preview blend's alpha, 0.7 at rest) and
    /// the model before the edited feature.
    pub preview_opacity: f32,
    pub preview_before: Option<Arc<StudioDisplay>>,
    /// Every feature name this view has shown, a deleted feature's too (a missing pick reads as the feature that made
    /// it, live fillet-chip-clear-missing: "Extrude 1" after Extrude 1 was deleted).
    pub feature_names: std::collections::HashMap<FeatureId, String>,
    /// Faces' manipulator anchors (centroid on the face, normal) for one context (`face_anchor`).
    pub face_anchors: std::cell::RefCell<Option<FaceAnchors>>,
    /// The shown faces each feature made, for the display applied as `display_seq` (`feature_geometry`).
    pub feature_faces: std::cell::RefCell<Option<(u64, FeatureFaces)>>,
    /// The outline of a part the open feature removes, over its preview: for the model before it (by address) and
    /// those faces; `None` inside while a background task computes it (20-28 ms for a whole part: refresh_scene ran
    /// it on every hover, c2-bottle-split's Split 1).
    pub removed_outline: Option<(RemovedOutlineKey, Option<noshape_render::Instance>)>,
    /// Regeneration context before the edited feature.
    pub before_context: Option<Arc<noshape_model::regen::context::Context>>,
    /// The edited feature's parameters when std's editing logic last ran
    /// (its `oldDefinition`; empty for a new feature's first change).
    pub std_edit_old: Option<noshape_model::params::ParamValues>,
    /// A new feature's remembered values with their defaults: std's logic first runs on load, and Onshape puts the
    /// remembered values in after it, so its next run sees them as changes (live external-thread-chamfer-undercut: the
    /// remembered 3/8 counts as a size change, the chamfer and undercut follow the thread).
    pub std_remembered: Vec<(String, noshape_model::params::ParamValue)>,
    /// The analysis panel checkbox last pressed: it holds the keyboard until the next press elsewhere.
    pub panel_check_focus: Option<String>,
    /// std's editing logic running off the UI thread (std Extrude runs a
    /// whole trial extrude for its boolean heuristics).
    pub std_edit_task: Option<Task<()>>,
    /// Raised to stop that run's FeatureScript and kernel work once a newer run or the dialog's close drops it.
    pub std_edit_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// A slow sketch's dimension solve running off the UI thread (sketch.rs `commit_dimension`): sketch input waits.
    pub sketch_solve: Option<Task<()>>,
    /// A slow sketch's drag step solving off the UI thread (sketch.rs `drag_off_thread`); the pointer's newest plane
    /// point and its release while it runs, taken up when it's done.
    pub sketch_drag: Option<Task<()>>,
    /// The sketch as the press found it, kept until the release: a held geometry drag's state reads it (live drag16-*:
    /// the sketch's geometry changes only on release; the drag preview is drawn only).
    pub sketch_press_data: Option<std::sync::Arc<noshape_model::sketch_feature::SketchData>>,
    pub drag_next: Option<DVec2>,
    pub drag_release: Option<(DVec2, gpui_kit::Modifiers)>,
    /// Input given while a slow sketch solved, taken in its order once the solve is in (`waits_for_solve`).
    pub sketch_waiting: std::collections::VecDeque<WaitingInput>,
    /// A press that waited is taken now: what it hits goes by its own place, not by the pointer's.
    pub sketch_replays: bool,
    /// Tests: every sketch counts as slow to solve (`sketch_solves_slowly`).
    #[cfg(test)]
    pub slow_sketch: bool,
    /// The `oldDefinition` of the editing logic run in flight.
    pub std_edit_run_old: Option<noshape_model::params::ParamValues>,
    /// A new feature's preview waits for std's editing logic to run once (a new Extrude on a part's face opens as
    /// New and turns Add: its New preview showed a separate part for most of a second). `Some(true)`: one was held.
    pub std_logic_first: Option<bool>,
    /// A FeatureScript manipulator being dragged (its index in the feature
    /// state's `manipulators`, where it is now: drawn there until the
    /// preview catches up), and the run of its change function.
    pub std_manip_live: Option<(usize, noshape_model::display::FeatureManipulator)>,
    pub std_manip_task: Option<(EntityId, Task<()>)>,
    /// Features stored while their last arrow's change function or std's editing logic still ran.
    pub(super) late_changes: Vec<super::manipulators::LateChange>,
    /// Those whose change came in while their ✓ was undone: Redo stores it.
    pub(super) undone_changes: Vec<super::manipulators::UndoneChange>,
    /// The Decal dialog's face and image when they last were both set
    /// (onDecalFeatureChange sizes the decal when they first are).
    pub decal_sized: Option<(noshape_model::reference::FeatureId, String)>,
    pub preview_task: Option<Task<()>>,
    /// Stops [`Self::preview_task`]'s regeneration (a closed dialog: no one wants it).
    pub preview_cancel: noshape_model::regen::RegenCancel,
    /// A scene being built off the UI thread (`apply_display_async`).
    pub scene_task: Option<Task<()>>,
    /// A cancel's check whether the document changed since the result it went back to (`restore_last_done`).
    pub restore_check: Option<Task<()>>,
    /// Add / Remove / Intersect previews (live part-studio/234-237): the tool
    /// body (the feature regenerated as New) and the task computing it.
    pub preview_tool: Option<(Arc<StudioDisplay>, noshape_model::FeatureId)>,
    /// The tool previews an Add (drawn in the preview tone, with edges).
    pub preview_tool_adds: bool,
    /// The edited feature draws its new bodies in the preview tone
    /// (sketch-based bodies: live part-studio/230; a pattern's or mirror's
    /// copies keep their parts' colours, p1audit skip-02).
    pub preview_tone: bool,
    /// A feature drag's drop slot: the hovered row and whether the cursor is
    /// in its lower half (lands after it; live F33).
    pub feature_drop: std::rc::Rc<std::cell::Cell<Option<(usize, bool)>>>,
    /// The list's scroll offset at the drag's last move over a feature row.
    pub feature_drop_scroll: f32,
    /// A feature drag's pointer x when it came onto its drop slot and now (live: every 19 px sideways steps the drop a
    /// folder level).
    pub feature_drop_x: std::rc::Rc<std::cell::Cell<Option<(f32, f32)>>>,
    /// The rollback bar is being dragged (set as its drag starts): Esc then ends the drag.
    pub rollback_held: std::rc::Rc<std::cell::Cell<bool>>,
    /// Where a drag over a folder row drops (the folder, and 0 above it, 1 inside, 2 below it).
    pub folder_drop: std::rc::Rc<std::cell::Cell<Option<(u32, u8)>>>,
    /// The line that drag shows there: the folder, below it or above, and whether it refuses the dragged one.
    pub folder_line: std::cell::Cell<Option<(u32, bool, bool)>>,
    /// The open Hole dialog's parameters last time (its linked depths).
    pub hole_prev: Option<(noshape_model::FeatureId, noshape_model::params::ParamValues)>,
    pub preview_tool_task: Option<Task<()>>,
    /// Stops [`Self::preview_tool_task`]'s regeneration.
    pub preview_tool_cancel: noshape_model::regen::RegenCancel,
    /// Measure graphics uploaded for a selection.
    pub measure_lines: Option<(Vec<Reference>, Option<MeasureHover>, Option<noshape_render::Instance>)>,
    /// The distance under the pointer, in the summary bar or the Measure panel: live draws that one measurement's
    /// dashed line (its X / Y / Z legs for a component row), nothing otherwise.
    pub measure_hover: Option<MeasureHover>,
    /// Sheet metal table and flat view: the chosen context (else the first
    /// model by name) and the collapsed tables.
    pub sm_context: Option<noshape_model::reference::FeatureId>,
    pub sm_bends_closed: bool,
    pub sm_joints_closed: bool,
    /// The Bends table's horizontal scroll.
    pub sm_bends_scroll: ScrollHandle,
    /// The table cell under the pointer: (table: 0 Bends / 1 Other joints,
    /// row, column).
    pub sm_hover: Option<(u8, usize, usize)>,
    /// The bend (index into the model's bends) whose zone is under the pointer in the flat view.
    pub sm_flat_hover: Option<usize>,
    /// The Other joints row whose Type or Style list is open: its rip lit (live workflows-1123 03 s23).
    pub sm_joint_open: Option<usize>,
    /// Enter pressed in a Bends cell's editor: its commit moves the box down a row.
    pub sm_edit_enter: bool,
    /// The bend (index into the model's bends) whose line is selected in the
    /// flat view: Shift+C analyses it (live request 1622).
    pub sm_flat_bend: Option<usize>,
    /// While a sketch on a part's flat is open in the main view: that flat drawn under it (its part and the flat's
    /// identity, the instances).
    pub flat_backdrop: Option<((noshape_model::reference::BodyId, usize), Vec<noshape_render::Instance>)>,
    /// The flat view's Select other list (live 1605 / 1622: the titled popup).
    pub sm_select_other: Option<super::sheet_metal_panel::FlatSelectOther>,
    /// The Bends cell being edited (row, column 2 Radius / 5 K Factor), and
    /// whether its field still needs the focus.
    pub sm_edit: Option<(usize, usize)>,
    pub sm_edit_focus: bool,
    /// The key typed into a selected Bends cell: its editor starts with it, the caret after it (lead 11-23: not live's
    /// glitch that keeps the first key selected).
    pub sm_edit_initial: Option<String>,
    /// The selected cell (table, row, column; column 0 selects the row).
    pub sm_cell: Option<(u8, usize, usize)>,
    /// The pressed cell was already selected: a double-click edits only such a cell (live sm-table-cell-edit-1123).
    pub sm_cell_held: bool,
    /// The selected Bends value cell's keyboard focus (typing into it edits), and whether it still needs the focus.
    pub sm_cell_focus: Option<(FocusHandle, bool)>,
    /// Dynamic suppression editor: feature, expression input.
    /// The Dynamic suppression dialog: what it sets and its input.
    pub dyn_suppression: Option<(DynTarget, Entity<InputState>, Subscription)>,
    /// Recently started tools, newest first (Search tools with no query).
    pub recent_tools: Vec<&'static str>,
    /// Camera menu "Orient normal to sketch on edit" and its state: an
    /// orientation is pending until the sketch editor opens; closing the
    /// sketch leaves the view as it is.
    pub orient_on_edit: bool,
    pub orient_pending: bool,
    /// Values of REMEMBER_PREVIOUS_VALUE parameters from the last accepted
    /// feature of each type (Onshape defaults new features to them).
    /// Remembered values committed this session, per feature type (see app-core feature_settings).
    pub remembered: std::collections::HashMap<String, crate::feature_settings::Groups>,
    /// Feature list: "Default geometry" and "Parts" folders collapsed.
    pub default_geometry_collapsed: bool,
    /// Folders the user opened (true) or closed (false) in this view, over
    /// the document's state (a new folder starts closed). View state, not
    /// an undo step (live qa4 r5 s8 (7)).
    pub folder_open: std::collections::HashMap<u32, bool>,
    /// A folder's Roll to here put the bar at its top: (folder, rollback
    /// index). The same index as a bar above the folder; the list draws it
    /// inside the open folder while the index stays (live FOLDER-MENU-ROLL-TO-HERE).
    pub rollback_folder_top: Option<(u32, usize)>,
    /// The sketches selected as list rows when a feature was started (its dialog's whole-sketch rows).
    pub row_sketches: std::collections::HashSet<FeatureId>,
    /// The folder row selected in the feature list (a click on it).
    pub selected_folder: Option<u32>,
    /// A folder just made: its row related-highlighted until the next click.
    pub fresh_folder: Option<u32>,
    /// Entity whose graphics-area context menu is open (kept highlighted).
    pub menu_target: Option<Reference>,
    /// The open context menu's focus (its items run while the menu updates, so it is not read from the menu then).
    pub menu_focus: Option<FocusHandle>,
    /// Feature whose list context menu is open: its row and geometry stay
    /// highlighted (live menus/rmb-ps-featurelist-fillet.png).
    pub list_menu: Option<FeatureId>,
    /// The view stays dark for the row whose menu is open: it was opened beside another open one.
    pub menu_dark: bool,
    /// A sketch row whose menu closed with no left click since: live keeps the sketch selected, unshown, and other
    /// rows' own menus offer Section view… through it (behaviours "psui (11-20 19:11)").
    pub menu_left: Option<FeatureId>,
    /// The default plane, Origin, part or construction plane whose row menu is open: its row and geometry stay lit, a
    /// part's eye is hidden meanwhile (live2 nav-feel-1119).
    pub menu_ref: Option<Reference>,
    /// The folder whose row menu is open: its row stays filled.
    pub menu_folder: Option<u32>,
    /// Dialog picks the preview consumed (a fillet's edges), drawn from the
    /// model before the feature: (picks, accent picks, before-model, lines).
    pub consumed_lines: Option<ConsumedLines>,
    /// "Show dimensions" of a sketch.
    pub shown_dims: Option<super::shown_dims::ShownDims>,
    /// A selected plane's resize ring under the pointer (plane, corner).
    pub plane_ring_hover: Option<(Reference, usize)>,
    /// A plane corner being dragged (plane_handles.rs).
    pub plane_drag: Option<super::plane_handles::PlaneDrag>,
    /// Planes and the Origin selected by a click in the graphics: only those planes' rings drag (live: from the list a
    /// ring press starts a box select), and only that Origin measures, as a point (live mrq-origin).
    pub picked_in_graphics: Vec<Reference>,
    /// The sketch draws something with GPUI that follows the camera (set
    /// by `render_sketch_labels`: the dimension box, glyphs, counts...).
    pub sketch_follows_camera: bool,
    /// The view is oblique to the open sketch: its dimension labels are drawn in its plane (`sketch_dims_in_plane`).
    pub sketch_dims_in_plane: bool,
    /// Entity of the hovered dialog selection row.
    pub query_hover: Option<Reference>,
    /// The pointer is over the manipulator arrow (drawn outlined).
    /// The manipulator handle under the cursor (`Viewport::manipulators`'
    /// index: a feature's first / second handle, then datum boxes).
    pub manip_hover: Option<usize>,
    /// The view's world length per pixel when the screen-sized geometry the
    /// Part Studio builds itself (hole callouts, triad hit areas, datum
    /// boxes) was last sized (perf: rebuilt on zoom, not on render).
    pub sized_for_wpp: f64,
    /// The scene being built again with its sketches' curves split for a closer view.
    pub split_task: Option<Task<()>>,
    /// Its wait for the edits to pause.
    pub split_wait: Option<Task<()>>,
    /// The sketch dimension box moved by its drag strip (reset when a box opens).
    pub dim_box_offset: Point<Pixels>,
    /// The dimension box's text doesn't evaluate (live: the field's invalid
    /// state, ✓ disabled, the box stays open; cleared by typing).
    pub dim_invalid: bool,
    /// The dimension box was typed away from its committed text (its Esc empties it rather than closing it; the input
    /// puts the committed text back before the box sees the Esc).
    pub dim_box_typed: bool,
    /// A reopened dimension's sketch before a click away applied its typed value: its Esc puts it back (live
    /// dim-click-away-1129).
    pub dim_restore: Option<(noshape_sketch::ConstraintId, std::sync::Arc<noshape_model::sketch_feature::SketchData>)>,
    /// The translate triad's hovered handle and running drag (triad.rs).
    pub triad_hover: Option<usize>,
    /// Routing curve Multiple: the point under the pointer (its ring dark blue).
    pub routing_point_hover: Option<usize>,
    /// Routing curve Multiple's value box after an arrow or ring drag.
    pub triad_box: Option<super::triad::TriadBox>,
    /// The pattern instance point under the pointer while "Instances to
    /// skip" is active (its index).
    pub toggle_hover: Option<(i64, i64)>,
    /// The point of a FeatureScript points manipulator under the cursor.
    pub std_point_hover: Option<usize>,
    pub triad_drag: Option<super::triad::TriadDrag>,
    /// Parts an open Transform moves (not copies): drawn moved and
    /// display-only, with the original as a faded, selectable ghost.
    pub transform_ghost: Vec<BodyId>,
    /// The Transform's picked edges (its axis, line or direction) on a moved part: kept on the ghost, so they draw lit.
    pub transform_ghost_edges: Vec<Reference>,
    /// Parts an open Delete part's preview deleted: drawn see-through where they were, still picked (live
    /// dp59-reclick-deselect: a re-click takes one out again).
    pub deleted_ghost: Vec<BodyId>,
    /// Default geometry row being renamed in place.
    pub dg_renaming: Option<(Reference, Entity<InputState>, Subscription)>,
    /// Parts list › Rename: the part's inline input (live part-studio/450).
    pub part_renaming: Option<(BodyId, Entity<InputState>, Subscription)>,
    /// "Show dependencies" of a default plane or the origin.
    pub plane_dependencies: Option<Reference>,
    /// "+ Configure features": picking a feature then a parameter for this input.
    pub configure_pick: Option<String>,
    /// Configurations panel: Configured properties tab shown, input kinds
    /// shown alone (List, Checkbox, Variable; none = all), folded inputs, the cell
    /// being edited (its key) and the filter text.
    pub cfg_properties_tab: bool,
    pub cfg_only_kinds: [bool; 3],
    /// The Configurations panel's filter box, last drawn (its help tooltip sits beside and under it).
    pub cfg_filter_anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    /// Its help, kept while the user types with the pointer on the box (`ui::held_help`).
    pub cfg_filter_help: crate::ui::HeldHelp,
    pub cfg_folded: std::collections::HashSet<String>,
    /// While an input is dragged by its header: the section it would land
    /// next to, and whether after it.
    pub cfg_drop: Option<(String, bool)>,
    pub cfg_editing: Option<String>,
    /// The rename input still has to take the keyboard (once, when it opens).
    pub cfg_editing_focus: bool,
    /// The configured value cell framed by a click (live `os-table-cell-selected`): typing edits it in place.
    pub cfg_framed: Option<(String, FocusHandle)>,
    /// The Variable table's selected cell (its input's key) and whether it is being edited (live vt469: a click selects
    /// the cell, typing or a double click edits it).
    pub pvar_cell: Option<(String, bool)>,
    /// What typing on the framed cell put in (replacing its value), for the input it opens.
    pub cfg_edit_initial: Option<String>,
    /// A cell to frame at the next render (it needs the window to take the keyboard): a List's first row after its
    /// add row's name + Tab (live2 ps-feel2-1118).
    pub cfg_frame_pending: Option<String>,
    /// The List input whose add row Tab left (its commit then frames the first row).
    pub cfg_tab_from_new: Option<String>,
    pub cfg_filter: Option<Entity<InputState>>,
    /// Feature list "Configurations" box: one select per List input.
    pub cfg_selects: std::collections::HashMap<String, (Entity<crate::os_select::OsSelect>, Subscription)>,
    /// Open analysis tool dialog (Curve/surface, Dihedral…) and what each
    /// tool had selected last time.
    pub analysis_tool: Option<super::analysis_tools::AnalysisTool>,
    /// The next Curve/surface analysis opens on the right-clicked entity (a context menu set the selection to it).
    pub analysis_menu_target: bool,
    /// The next Curve/surface analysis comes from Shift+C, which takes a preselection (live2 ev1214-key-shift-c-top-face-selected;
    /// the toolbar's drops it).
    pub analysis_by_key: bool,
    /// Show isocurves / ruled lines of the open dialog's feature, kept while
    /// the preview is the same.
    pub isocurves: std::cell::RefCell<Option<super::analysis_tools::IsocurveCache>>,
    pub tool_memory: super::analysis_tools::ToolMemory,
    /// Zebra stripes left on after their dialog was accepted.
    pub zebra: Option<super::analysis_tools::ZebraSettings>,
    /// Reflection analysis left on after its dialog was accepted, its
    /// uploaded environment and the open "Select image" dialog.
    pub reflection: Option<super::reflection::ReflectionSettings>,
    pub env_gpu: Option<(String, noshape_render::ImageHandle)>,
    /// Lock environment: the camera when it was ticked.
    pub env_lock: Option<noshape_render::Camera>,
    pub env_picker: Option<super::reflection::EnvPicker>,
    /// Thickness analysis (stays on after its dialog is accepted).
    pub thickness: Option<super::thickness::ThicknessState>,
    /// Pick kinds last given to the viewport (`None` in it: all).
    pub pick_filter: Option<Option<Vec<PickKind>>>,
    /// The plane left out of the picks with them (the open sketch's own).
    pub pick_unhovered: Option<Reference>,
    /// The pick ids left out with them: a sheet metal wall's faces while Flange's / Hem's edges box is active.
    pub pick_muted: Vec<u32>,
    /// The open Flatten surfaces dialog.
    pub flatten: Option<super::flatten_tool::FlattenState>,
    /// Interference detection: the hovered row of its Interferences list.
    pub interference_hover: Option<usize>,
    /// The clicked Interferences row (bold; the view zoomed to it).
    pub interference_picked: Option<usize>,
    /// Curvature color map settings (while it is on).
    pub curvature_map: Option<super::thickness::CurvatureMap>,
    /// The open Draft analysis dialog.
    pub draft: Option<super::draft_tool::DraftState>,
}

impl UiState {
    pub fn new(cx: &mut App) -> Self {
        Self {
            regen_vars: Default::default(),
            in_context: None,
            context_rename: None,
            context_arrow_hover: None,
            isolate: None,
            last_sketch_frame: None,
            derived_open: Default::default(),
            outdated_linked: Default::default(),
            linked_read: Vec::new(),
            linked_task: None,
            dialog_info: None,
            plane_prompt: false,
            cam_history: Vec::new(),
            pointer: None,
            hover_raw: None,
            sketch_gpu_hover: None,
            sketch_hover_held_at: None,
            sketch_hover_kept: None,
            sketch_pressed_at: None,
            hover_of_press: false,
            sketch_hover_held_by_esc: false,
            sketch_hover_spent: None,
            not_solved_closed_at: None,
            hover_held_at: None,
            shown_sketch_gpu_hover: None,
            alt_held: false,
            hover_pick: None,
            midpoint_armed: None,
            use_middle: None,
            clicked_still_hovered: None,
            midpoint_hidden: None,
            midpoint_band: false,
            midpoint_band_at: None,
            pointer_before: None,
            hover_left: None,
            row_hover: None,
            hover_set_at: None,
            dblclick_related: None,
            edit_sketches: Vec::new(),
            edit_sketches_out: Vec::new(),
            edit_hidden: Vec::new(),
            dblclick_drawn: Vec::new(),
            dblclick_through_drawn: Vec::new(),
            glyph_linger_task: None,
            edge_wake_task: None,
            glyph_linger: Vec::new(),
            glyph_row_places: std::collections::HashMap::new(),
            glyph_row_moves: std::collections::HashMap::new(),
            letter_hover: false,
            hover_began: None,
            pointer_last: None,
            point_row_pointers: std::collections::HashMap::new(),
            circle_row_slots: std::collections::HashMap::new(),
            tile_row_click: None,
            glyph_boxes: Vec::new(),
            glyph_yielded: None,
            glyph_press_tile: None,
            glyph_through: false,
            glyph_tile: None,
            inference: None,
            inference_task: None,
            select_other: None,
            sketch_ctrl_press: None,
            mini_toolbar: None,
            camera_menu: None,
            filter: None,
            filter_query: String::new(),
            list_hover: None,
            list_hover_next: None,
            anchor: None,
            part_anchor: None,
            feature_pick_at: 0,
            last_click: None,
            click_off: false,
            list_focus: cx.focus_handle(),
            list_scroll: ScrollHandle::new(),
            list_autoscroll: 0.0,
            list_autoscrolling: false,
            rollback_keyboard: None,
            rollback_hovered: None,
            rollback_tip_off: false,
            rollback_drop_row: None,
            row_tip_held: None,
            row_tip_target_held: None,
            row_tip_release: None,
            row_early_press: None,
            row_name_tip: None,
            rollback_drop_dg: None,
            regen_for_arms: false,
            flashed: None,
            flash_seq: 0,
            dependencies: None,
            cube_hover: None,
            cube_origin: None,
            measure_pinned: false,
            measure_keyboard_left: false,
            toolbar_faces: Default::default(),
            palette_sel: 0,
            appearance_sketches: false,
            appearance_rows: Vec::new(),
            graphics_dialog: None,
            palette_no_highlight: false,
            palette_top: std::rc::Rc::new(std::cell::Cell::new(PALETTE_TOP)),
            palette_closed: None,
            var_hover: None,
            var_folded: false,
            var_focus_new: false,
            cp_part: None,
            cp_selected: None,
            cp_focus: None,
            cp_grid: Vec::new(),
            var_input: None,
            datum_edit: None,
            annotation_selected: None,
            annotation_drag: None,
            var_drop: None,
            var_col_drag: None,
            var_row_drop: None,
            cell_completion: None,
            var_scope: Default::default(),
            inspection_tool: None,
            inspection_more: false,
            insp: Default::default(),
            ct: Default::default(),
            add_features: None,
            var_tables: Default::default(),
            section: Vec::new(),
            section_last: Vec::new(),
            section_dialog: None,
            section_offset_edit: None,
            section_rot: None,
            section_base: None,
            section_base_drag: false,
            section_snap: None,
            section_snap_pos: None,
            section_box: false,
            section_drag0: None,
            arrow_press: None,
            arrow_armed: false,
            section_hover: None,
            section_hover_other: None,
            section_parts: None,
            section_intersection: false,
            cap_hover: None,
            appearance_edit: None,
            show_code: None,
            show_code_task: None,
            open_frames: 0,
            first_full_shown: false,
            opened_at: std::time::Instant::now(),
            loaded: false,
            loading_timer: None,
            cache_checked: false,
            cached_view: false,
            real_display_in: false,
            cache_task: None,
            cache_save_task: None,
            cache_key: None,
            cfg_focus_new_row: None,
            cfg_note: Vec::new(),
            known_contexts: None,
            context_note: None,
            configure_note: None,
            preview_for_cache: None,
            after_regen: None,
            cad_export_file: None,
            appearance_hover: Vec::new(),
            analysis: None,
            vcolor_cache: None,
            curvature_job: None,
            high_quality: false,
            high_quality_seen: false,
            create_selection: None,
            material_panel: None,
            where_used: None,
            panels: Default::default(),
            cfg_box: Default::default(),
            cfg_fields: Default::default(),
            menu_pos: Point::default(),
            regen_paused: None,
            force_regen: false,
            show_regen_times: false,
            // Live (part-studio/1158): slowest first.
            regen_sort: (2, true),
            // Live part-studio/470: "Composite parts (N)" starts collapsed.
            // Live (behaviours 2176, 28516): Composite parts, Surfaces and Curves start collapsed.
            collapsed_sections: HashSet::from(["composites", "surfaces", "curves"]),
            parts_height: None,
            // Preferences › Part Studio settings › Display parts list properties.
            show_part_props: crate::part_studio_hooks::parts_list_properties(),
            list_collapsed: false,
            mass_faces: false,
            mass_not_coplanar_said: false,
            mass_keyboard_left: false,
            mass_graphics_selection: Vec::new(),
            mass_precise: Default::default(),
            row_last_click: None,
            eval_stops: Vec::new(),
            com: None,
            com_task: None,
            mass_ref_active: false,
            mass_opened_with: Vec::new(),
            mass_reference: None,
            mass_variance: false,
            mass_state: None,
            measure_panel_state: None,
            rail_at: Default::default(),
            material_checked: Vec::new(),
            mass_tab_picks: Default::default(),
            mass_tab_switched: None,
            measure_last_line: None,
            closed_text_area: None,
            measured_in_panel: Vec::new(),
            sketch_mixed_measure: None,
            sketch_panel_measure: None,
            measure_readout: Vec::new(),
            measure_precise: Default::default(),
            measure_text: None,
            sub_dialog: None,
            material_notice_pending: false,
            mass_job: None,
            mass_shown: None,
            face_mass_job: None,
            mass_override_edit: None,
            mass_override_input: None,
            mass_override_ticked: false,
            click_count: 0,
            blame_cap: Duration::from_secs(10),
            com_override_edit: None,
            inertia_override_edit: None,
            mass_cell_input: None,
            measure_type: None,
            measure_length_unit: None,
            measure_angle_unit: None,
            dialog_size: Default::default(),
            dialog_width: None,
            toolbar: super::toolbar_prefs::ToolbarPrefs::load(),
            my_custom_rev: 0,
            tb_custom: None,
            iso_slider_drag: None,
            manip_last_text: None,
            message_timed: None,
            message_until: None,
            preview_opacity: crate::feature_dialog::PREVIEW_REST,
            preview_before: None,
            feature_names: Default::default(),
            feature_faces: Default::default(),
            face_anchors: Default::default(),
            removed_outline: None,
            before_context: None,
            decal_sized: None,
            std_edit_old: None,
            std_remembered: Vec::new(),
            panel_check_focus: None,
            std_edit_task: None,
            std_edit_cancel: None,
            sketch_solve: None,
            sketch_drag: None,
            sketch_press_data: None,
            drag_next: None,
            drag_release: None,
            sketch_waiting: Default::default(),
            sketch_replays: false,
            #[cfg(test)]
            slow_sketch: false,
            std_edit_run_old: None,
            std_logic_first: None,
            std_manip_live: None,
            std_manip_task: None,
            late_changes: Vec::new(),
            undone_changes: Vec::new(),
            preview_task: None,
            preview_cancel: Default::default(),
            scene_task: None,
            restore_check: None,
            preview_tool: None,
            preview_tool_adds: false,
            preview_tone: false,
            feature_drop: Default::default(),
            feature_drop_scroll: 0.0,
            feature_drop_x: Default::default(),
            rollback_held: Default::default(),
            folder_drop: Default::default(),
            folder_line: Default::default(),
            hole_prev: None,
            preview_tool_task: None,
            preview_tool_cancel: Default::default(),
            measure_lines: None,
            measure_hover: None,
            sm_context: None,
            sm_bends_closed: false,
            sm_joints_closed: false,
            sm_bends_scroll: ScrollHandle::new(),
            sm_hover: None,
            sm_flat_hover: None,
            sm_joint_open: None,
            sm_edit_enter: false,
            sm_flat_bend: None,
            flat_backdrop: None,
            sm_select_other: None,
            sm_edit: None,
            sm_edit_focus: false,
            sm_edit_initial: None,
            sm_cell: None,
            sm_cell_held: false,
            sm_cell_focus: None,
            dyn_suppression: None,
            recent_tools: Vec::new(),
            orient_on_edit: noshape_scene::sketch_mode::sketch_options().auto_normal_view,
            orient_pending: false,
            remembered: Default::default(),
            default_geometry_collapsed: false,
            selected_folder: None,
            fresh_folder: None,
            folder_open: Default::default(),
            rollback_folder_top: None,
            row_sketches: Default::default(),
            menu_target: None,
            menu_focus: None,
            list_menu: None,
            menu_dark: false,
            menu_left: None,
            menu_ref: None,
            menu_folder: None,
            consumed_lines: None,
            shown_dims: None,
            plane_ring_hover: None,
            plane_drag: None,
            picked_in_graphics: Vec::new(),
            sketch_follows_camera: false,
            sketch_dims_in_plane: false,
            query_hover: None,
            manip_hover: None,
            sized_for_wpp: 0.0,
            split_task: None,
            split_wait: None,
            dim_box_offset: Point::default(),
            dim_invalid: false,
            dim_box_typed: false,
            dim_restore: None,
            triad_hover: None,
            routing_point_hover: None,
            triad_box: None,
            toggle_hover: None,
            std_point_hover: None,
            triad_drag: None,
            transform_ghost: Vec::new(),
            transform_ghost_edges: Vec::new(),
            deleted_ghost: Vec::new(),
            dg_renaming: None,
            part_renaming: None,
            plane_dependencies: None,
            configure_pick: None,
            cfg_properties_tab: false,
            cfg_only_kinds: [false; 3],
            cfg_filter_anchor: Default::default(),
            cfg_filter_help: Default::default(),
            cfg_folded: Default::default(),
            cfg_drop: None,
            cfg_editing: None,
            cfg_editing_focus: false,
            cfg_framed: None,
            pvar_cell: None,
            cfg_edit_initial: None,
            cfg_frame_pending: None,
            cfg_tab_from_new: None,
            cfg_filter: None,
            cfg_selects: Default::default(),
            zebra: None,
            reflection: None,
            env_gpu: None,
            env_lock: None,
            env_picker: None,
            thickness: None,
            pick_filter: None,
            pick_unhovered: None,
            pick_muted: Vec::new(),
            flatten: None,
            interference_hover: None,
            interference_picked: None,
            curvature_map: None,
            draft: None,
            analysis_tool: None,
            analysis_menu_target: false,
            analysis_by_key: false,
            isocurves: Default::default(),
            tool_memory: Default::default(),
        }
    }
}

/// The info toast while a Remove / Intersect tool misses the parts (live 234).
pub(super) const NO_INTERSECTION: &str = "Selected tools and targets do not intersect.";
/// The toast of a part rename emptied (live mistake-rename-blank).
pub(super) const NAME_REQUIRED: &str = "Name is required.";

/// Marks a Transform ghost's body id (scene only).
const GHOST_INDEX_BIT: u32 = 1 << 31;
/// How strong the grey of a Transform's old place is (live manip-feel-1118 m6: #D6DADD on top, (198, 202, 205) on the sides over white).
const GHOST_ALPHA: f32 = 0.6;
const DELETED_ALPHA: f32 = 0.27;

impl PartStudioView {
    // ------------------------------------------------------------ helpers

    /// Body owning a reference (faces, edges, vertices, the body itself).
    pub(super) fn body_of(&self, r: &Reference) -> Option<BodyId> {
        noshape_ops::studio::body_of(&self.display, r).or_else(|| {
            let before = self.ui.preview_before.as_deref().filter(|_| !self.ui.deleted_ghost.is_empty())?;
            noshape_ops::studio::body_of(before, r).filter(|b| self.ui.deleted_ghost.contains(b))
        })
    }

    /// Entities that light up when a feature is hovered or selected in the
    /// list: its sketch, plane, mate connectors and the faces it created.
    pub(super) fn feature_geometry(&self, id: FeatureId) -> Vec<Reference> {
        let mut out = Vec::new();
        if let Some(sk) = self.display.sketches.iter().find(|s| s.feature == id) {
            out.extend(sk.curves.iter().map(|c| Reference::SketchEntity { sketch: id, entity: c.entity }));
            out.extend(sk.points.iter().map(|c| Reference::SketchEntity { sketch: id, entity: c.entity }));
        }
        out.extend(self.display.planes.iter().filter(|p| p.reference == Reference::FeaturePlane(id)).map(|p| p.reference.clone()));
        out.extend(self.display.connectors.iter().filter(|c| c.reference.depends_on() == Some(id)).map(|c| c.reference.clone()));
        // The shown faces each feature made, gathered once per display (a click on a row scanned every face: ~3 ms a
        // click on cf-surface-pattern).
        let mut cache = self.ui.feature_faces.borrow_mut();
        let key = self.display_seq;
        if cache.as_ref().is_none_or(|(k, _)| *k != key) {
            let mut map: std::collections::HashMap<FeatureId, Vec<Reference>> = std::collections::HashMap::new();
            for b in self.display.bodies.iter().filter(|b| !b.hidden) {
                for r in &b.face_refs {
                    if let Some(f) = r.depends_on() {
                        map.entry(f).or_default().push(r.clone());
                    }
                }
            }
            *cache = Some((key, map));
        }
        if let Some(faces) = cache.as_ref().and_then(|(_, m)| m.get(&id)) {
            out.extend(faces.iter().cloned());
        }
        out
    }

    /// [`noshape_model::select::face_anchor`] once per face and context: it integrates the face's area for its
    /// centroid, and the manipulators asked again every time an open dialog's display landed (hat8: on the UI thread).
    pub(super) fn face_anchor(&self, ctx: &Arc<noshape_model::regen::context::Context>, r: &Reference) -> Option<(glam::DVec3, glam::DVec3)> {
        let mut cache = self.ui.face_anchors.borrow_mut();
        if cache.as_ref().is_none_or(|(c, _)| !Arc::ptr_eq(c, ctx)) {
            *cache = Some((ctx.clone(), Default::default()));
        }
        let map = &mut cache.as_mut().expect("just set").1;
        *map.entry(r.clone()).or_insert_with(|| noshape_model::select::face_anchor(ctx, r))
    }

    /// Faces standing for a whole part (parts list hover/selection).
    pub(super) fn body_geometry(&self, id: &BodyId) -> Vec<Reference> {
        self.display.body(id).map(|b| b.face_refs.clone()).unwrap_or_default()
    }

    /// The faces a feature made on parts that show Thickness analysis's colours.
    pub(super) fn mapped_faces(&self, f: FeatureId) -> Vec<Reference> {
        let Some(t) = self.ui.thickness.as_ref().filter(|t| !t.results.is_empty()) else { return Vec::new() };
        let shown: std::collections::HashSet<&Reference> = self.display.bodies.iter().filter(|b| t.results.contains_key(&b.id)).flat_map(|b| &b.face_refs).collect();
        self.feature_geometry(f).into_iter().filter(|r| shown.contains(r)).collect()
    }

    /// A selected feature row's geometry: the parts it made whole, marked by the feature itself (the builder draws them in
    /// a selected face's amber inside one silhouette, live hover-list-1122 p13), and what it changed on other parts.
    fn selected_feature_geometry(&self, f: FeatureId) -> Vec<Reference> {
        let mapped = self.mapped_faces(f);
        if !mapped.is_empty() {
            return self.feature_geometry(f).into_iter().filter(|r| !mapped.contains(r)).collect();
        }
        let made: Vec<&noshape_model::display::BodyDisplay> = self.display.bodies.iter().filter(|b| !b.hidden && b.id.feature == f && !b.face_refs.is_empty()).collect();
        if made.is_empty() {
            return self.feature_geometry(f);
        }
        let theirs: std::collections::HashSet<&Reference> = made.iter().flat_map(|b| b.face_refs.iter()).collect();
        let mut out: Vec<Reference> = self.feature_geometry(f).into_iter().filter(|r| !theirs.contains(r)).collect();
        out.extend(made.iter().map(|b| Reference::Body(b.id.clone())));
        out.push(Reference::Feature(f));
        out
    }

    /// Selection plus the geometry of selected features and parts (for the
    /// graphics-area highlight).
    pub(super) fn highlighted_selection(&self) -> Vec<Reference> {
        let mut out = Vec::new();
        for r in &self.selection {
            match r {
                // The part: the builder gives its faces the whole-part amber (live selection/09) and outlines it.
                Reference::Body(_) => out.push(r.clone()),
                Reference::Sketch(f) => out.extend(self.feature_geometry(*f)),
                Reference::Feature(f) => out.extend(self.selected_feature_geometry(*f)),
                _ => out.push(r.clone()),
            }
        }
        for f in &self.selected_features {
            out.extend(self.selected_feature_geometry(*f));
        }
        // An analysis tool's active field highlights its entities (Onshape).
        if let Some(s) = &self.ui.flatten {
            match s.active {
                0 => out.extend(s.faces.iter().cloned()),
                1 => out.extend(s.rips.iter().cloned()),
                2 => out.extend(s.origin.iter().cloned()),
                _ => out.extend(s.position.iter().cloned()),
            }
        } else if let Some(t) = &self.ui.analysis_tool {
            out.extend(if t.second_active { &t.selection2 } else { &t.selection }.iter().cloned());
        }
        out
    }

    /// Whether the active dialog field takes `t`: its kind, the region a
    /// curve bounds or the part a face is on (None: no field is active).
    pub(super) fn field_takes(&self, t: &PickTarget, cx: &App) -> Option<bool> {
        let (_, filter, _) = self.edit.as_ref()?.dialog.read(cx).active_filter()?;
        if self.edit.as_ref().is_some_and(|e| made_by(&t.reference, e.dialog.read(cx).feature.id)) {
            return Some(false);
        }
        Some((kind_matches(t.kind, &t.reference, filter) && self.face_fits(&t.reference, filter)) || self.curve_region(&t.reference, filter).is_some() || self.part_for_field(&t.reference, filter).is_some() || self.face_for_edge(&t.reference, filter).is_some() || sketch_for_field(&t.reference, filter).is_some())
    }

    /// Whether a face's surface passes a field's filter: a field of planar faces only (Extrude's "Faces and sketch
    /// regions") takes no cylinder (live BOX-FILLET-FACES: the box's two cylinders left out). Other references,
    /// fields that take any face, and faces the context can't find pass.
    pub(super) fn face_fits(&self, r: &Reference, filter: QueryFilter) -> bool {
        if !self.mesh_fits(r, filter) {
            return false;
        }
        let Reference::Face(n) = r else { return true };
        if filter.intersects(QueryFilter::FACE) {
            return true;
        }
        let Some(ctx) = self.context.as_ref() else { return true };
        let surface = ctx.bodies.iter().find_map(|b| {
            let fi = *b.find_faces(n).first()?;
            b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi).ok()?.face_surface().ok()
        });
        surface.is_none_or(|s| surface_fits(&s, filter))
    }

    /// Whether `r` is on a mesh when the field takes meshes only (live cs62-mesh-face: Constrained surface's Mesh bodies
    /// or faces leaves a block's face out).
    /// A body by its type: a solid, sheet, wire or point body (true for anything else).
    pub(super) fn body_type_fits(&self, r: &Reference, filter: QueryFilter) -> bool {
        let Reference::Body(b) = r else { return true };
        let Some(body) = self.display.body(b) else { return true };
        filter.intersects(match body.kind {
            noshape_model::display::BodyKind::Solid => QueryFilter::SOLID_BODY,
            noshape_model::display::BodyKind::Surface => QueryFilter::SHEET_BODY,
            noshape_model::display::BodyKind::Wire => QueryFilter::WIRE_BODY,
            noshape_model::display::BodyKind::Point => QueryFilter::POINT_BODY,
        })
    }

    fn mesh_fits(&self, r: &Reference, filter: QueryFilter) -> bool {
        if !filter.intersects(QueryFilter::MESH_ONLY) {
            return true;
        }
        let body = match r {
            Reference::Body(b) => Some(b.clone()),
            r => self.body_of(r),
        };
        body.and_then(|b| self.display.body(&b)).is_some_and(|b| b.is_mesh)
    }

    /// The feature whose row (or menu, or Instance inspector row) is hovered: never the one open in the dialog (live
    /// workflow 10: Extrude 1 double-clicked, the pointer still on its row, lights only its picked region), and none while a
    /// sketch is open (live sk-hover-matrix-1123: "Sketch 2" or "Block" hovered draws nothing).
    pub(super) fn row_hovered_feature(&self, cx: &App) -> Option<FeatureId> {
        if self.sketch.is_some() {
            return None;
        }
        let editing = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
        self.lit_feature_row().or(self.ui.insp.hover_feature).filter(|f| Some(*f) != editing)
    }

    /// The feature whose row lights: under the pointer, or with its menu open.
    pub(super) fn lit_feature_row(&self) -> Option<FeatureId> {
        self.ui.list_hover.or(self.ui.list_menu).filter(|_| !self.ui.menu_dark)
    }

    /// The entity hovered, in the view or by its row: the one whose row menu is open before any other. (A part's outline
    /// goes as its menu opens, its row stays filled: live hm1227-rowmenu-ps.)
    fn hovered_entity(&self) -> Option<&Reference> {
        if self.ui.menu_dark {
            return None;
        }
        self.ui.menu_ref.as_ref().filter(|r| !matches!(r, Reference::Body(_))).or(self.hover.as_ref())
    }

    /// `r`'s row menu opens: the row and what it lights stay lit until the menu closes.
    pub(super) fn hold_menu_row(&mut self, r: Reference, cx: &mut Context<Self>) {
        self.ui.menu_ref = Some(r);
        self.ui.menu_dark = crate::os_menu::beside_a_menu(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Hover target in the graphics area, expanded like the selection.
    pub(super) fn highlighted_hover(&self, cx: &App) -> Vec<Reference> {
        // A feature row lights the parts the feature made as their part rows do, by the outline only (live hover-list-1122
        // p01: Extrude 1's row, Part 1's silhouette, its inner edges plain); faces it changed on other parts as faces.
        if let Some(f) = self.row_hovered_feature(cx) {
            // A selected row hovered changes nothing (p14).
            if self.selected_features.contains(&f) || self.selection.contains(&Reference::Feature(f)) {
                return Vec::new();
            }
            let made: Vec<&noshape_model::display::BodyDisplay> = self.display.bodies.iter().filter(|b| !b.hidden && b.id.feature == f).collect();
            let theirs: std::collections::HashSet<&Reference> = made.iter().flat_map(|b| b.face_refs.iter()).collect();
            let mut out: Vec<Reference> = self.feature_geometry(f).into_iter().filter(|r| !theirs.contains(r)).collect();
            out.extend(made.iter().map(|b| Reference::Body(b.id.clone())));
            // A sketch's row lights its curves, no point of them (live2 hm1221-userflow4 s513).
            if let Some(sk) = self.display.sketches.iter().find(|s| s.feature == f && !s.curves.is_empty()) {
                out.retain(|r| !matches!(r, Reference::SketchEntity { entity, .. } if sk.points.iter().any(|p| p.entity == *entity)));
            }
            return out;
        }
        if self.ui.var_hover.is_some() {
            return self.variable_users(cx).into_iter().flat_map(|f| self.feature_geometry(f)).collect();
        }
        // A custom table row pre-highlights its entities; a part by its
        // edges only, faces keep their color (live 635).
        if let Some(refs) = &self.ui.ct.hover {
            return refs.iter().flat_map(|r| match r {
                Reference::Body(b) => self.display.body(b).map(|b| b.edge_refs.clone()).unwrap_or_default(),
                r => vec![r.clone()],
            }).collect();
        }
        if let Some(r) = &self.ui.menu_target {
            return vec![r.clone()];
        }
        // Select items to insert: a face pre-highlights its part, a curve its sketch.
        if let Some(item) = self.hovered_entity().filter(|_| self.insert_go_open()).and_then(|r| self.insert_go_item(r)) {
            return match item {
                Reference::Body(b) => self.body_geometry(&b),
                Reference::Sketch(f) => self.feature_geometry(f),
                _ => Vec::new(),
            };
        }
        // A whole part hovered (its Parts list row, or a face under a parts field) is the part itself: drawn as its
        // outline in hover orange (`with_highlights`; live "psui (2026-10-27, P2) PART-HOVER-RED look").
        // Mid-draw what the snap lands on lights, not what the pointer's pick is (the rubber band under it): the point,
        // the line for its midpoint or a point on it (live hover-matrix-1121 sk/inference-on-point-at,
        // inference-mid-of-line-at).
        if let Some((ed, e)) = self.sketch.as_ref().filter(|ed| ed.mid_draw()).and_then(|ed| Some((ed, ed.shown_inference()?.entity?))) {
            return vec![Reference::SketchEntity { sketch: ed.feature, entity: e.0 }];
        }
        // Live sketch-drag-1125: nothing lights while the open sketch's geometry is dragged (qa SKETCH-DRAG-FILLS-HOVER:
        // the pressed rim stayed orange).
        if self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging()) {
            return Vec::new();
        }
        // A sketch's region or curve under a whole-sketch field (Tag's Sketch profile) lights the sketch it picks.
        let filter = self.edit.as_ref().and_then(|e| e.dialog.read(cx).active_filter()).map(|(_, f, _)| f);
        if let Some(Reference::Sketch(f) | Reference::Feature(f)) = self.hovered_entity().zip(filter).and_then(|(r, f)| sketch_for_field(r, f)) {
            return self.feature_geometry(f);
        }
        match self.hovered_entity() {
            Some(r) if self.dimension_skips_plane(r, self.viewport.read(cx).pointer_position(), cx) => Vec::new(),
            Some(r @ Reference::Body(_)) => vec![r.clone()],
            Some(Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint }) if self.ui.midpoint_band => vec![(**on).clone()],
            // Else mid-draw the open sketch's entity under the pointer isn't recoloured.
            Some(Reference::SketchEntity { sketch, .. }) if self.sketch.as_ref().is_some_and(|ed| ed.feature == *sketch && ed.mid_draw()) => Vec::new(),
            // (Nor the Mirror tool's waiting line: live workflows-1122 22 s34, no hover band.)
            Some(Reference::SketchEntity { sketch, entity }) if self.sketch.as_ref().is_some_and(|ed| ed.feature == *sketch && ed.shown_mirror_line() == Some(noshape_sketch::EntityId(*entity))) => Vec::new(),
            // A sketch curve under a region field pre-highlights its region.
            Some(r @ Reference::SketchEntity { .. }) => {
                let filter = self.edit.as_ref().and_then(|e| e.dialog.read(cx).active_filter()).map(|(_, f, _)| f);
                vec![filter.and_then(|f| self.curve_region(r, f)).unwrap_or_else(|| r.clone())]
            }
            // A face under a parts field pre-highlights the whole part.
            Some(r @ (Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_))) => {
                let filter = self.edit.as_ref().and_then(|e| e.dialog.read(cx).active_filter()).map(|(_, f, _)| f);
                let kind = match r {
                    Reference::Face(_) => PickKind::Face,
                    Reference::Edge(_) => PickKind::Edge,
                    _ => PickKind::Vertex,
                };
                let wants_kind = filter.is_some_and(|f| kind_matches(kind, r, f));
                // (A circular edge under a cylinder field its cylinder, which the click takes.)
                match filter.filter(|_| !wants_kind).and_then(|f| self.part_for_field(r, f).or_else(|| self.face_for_edge(r, f))) {
                    Some(m @ (Reference::Body(_) | Reference::Face(_))) => vec![m],
                    _ => vec![r.clone()],
                }
            }
            Some(r) => vec![r.clone()],
            None => Vec::new(),
        }
    }

    /// Features related to the current selection (Onshape cross-highlight:
    /// selecting a face or part highlights the features that created it).
    /// The variable whose Variable table row is under the pointer and the features using it; a cell that is only selected
    /// lights nothing (live hm1231-ps-varmark).
    fn variable_users(&self, cx: &App) -> HashSet<FeatureId> {
        let Some(studio) = self.studio(cx) else { return HashSet::new() };
        let Some(r) = self.ui.var_hover.and_then(|f| noshape_model::variable_table::rows(studio).into_iter().find(|r| r.feature == f)) else { return HashSet::new() };
        let mut out = interaction::filter_features(studio, &self.display, &format!(":variable {}", r.name)).unwrap_or_default();
        out.insert(r.feature);
        out
    }

    /// Hidden sketches drawn for now: a part face double-clicked shows its feature's sketch while that selection
    /// stands (live feel/3d.json "double_click_face": Sketch 1 drawn in blue, feel/3d/dblclick-face.png), and a
    /// hidden sketch's list row hovered shows it in place, lit (live2 11-17 sel-feel 4: Sketch 1 light orange), though not
    /// while a sketch is open (live sk-hover-matrix-1123).
    pub(super) fn sketches_shown_for_now(&self) -> Vec<FeatureId> {
        let mut out = self.dblclick_sketches();
        out.extend(self.lit_feature_row().filter(|_| self.sketch.is_none()));
        out.retain(|f| self.display.sketches.iter().any(|s| s.hidden && s.feature == *f));
        out.sort();
        out.dedup();
        out
    }

    /// The hidden sketches the scene draws: those shown for now, and a reopened feature's own once nothing of them is
    /// left in its fields (live ec116-reedit-swap s22: Edit curve's line taken out, the sketch's circle is clicked).
    pub(super) fn sketches_drawn_for_now(&self) -> Vec<FeatureId> {
        let mut out = self.sketches_shown_for_now();
        out.extend(self.ui.edit_sketches_out.iter().filter(|f| self.edit.is_some() && !self.ui.edit_hidden.contains(f) && self.display.sketches.iter().any(|s| s.hidden && s.feature == **f)));
        out.sort();
        out.dedup();
        out
    }

    /// A reopened feature's own sketches its fields no longer hold (a Tag's stay hidden: live tg166-tag-reedit s32).
    pub(super) fn note_edit_sketches_out(&mut self, cx: &App) {
        let feature = self.edit.as_ref().map(|e| &e.dialog.read(cx).feature).filter(|f| f.type_id != "tag");
        self.ui.edit_sketches_out = feature.map(|f| self.ui.edit_sketches.iter().copied().filter(|id| !super::params_use(&f.params, *id)).collect()).unwrap_or_default();
    }

    /// The sketches whose regions a click can pick: those shown, and a reopened feature's own (live b33 crescent: a
    /// click on its picked region unpicks it; its look is as before, live edit-body-region).
    pub(super) fn sketches_pickable_now(&self) -> Vec<FeatureId> {
        let mut out = self.sketches_shown_for_now();
        out.extend(self.edit.as_ref().map(|_| self.ui.edit_sketches.clone()).unwrap_or_default());
        out.sort();
        out.dedup();
        out
    }

    /// The double-clicked face's feature and sketch while that selection stands (drawn through the parts).
    pub(super) fn dblclick_sketches(&self) -> Vec<FeatureId> {
        self.dblclick_lit().map(|lit| lit.iter().copied().collect()).unwrap_or_default()
    }

    /// What a double click lit, while the selection is still the one it left or only curves of the sketch it shows
    /// (drawn over the part, a click there picks them: live ed465-dblclick-graphics s12, the edge double-clicked
    /// through Sketch 1's line ends with nothing selected).
    fn dblclick_lit(&self) -> Option<&HashSet<FeatureId>> {
        let (lit, sel) = self.ui.dblclick_related.as_ref()?;
        let own = |r: &Reference| matches!(r, Reference::SketchEntity { sketch, .. } if lit.contains(sketch));
        (*sel == self.selection || (!self.selection.is_empty() && self.selection.iter().all(own))).then_some(lit)
    }

    /// The double-clicked face's sketch drawn through the part, while the selection is still the one the double click
    /// left: a curve of it picked, it is drawn in place (live dc574 s13: the top face lights over the picked line).
    pub(super) fn dblclick_through_sketches(&self) -> Vec<FeatureId> {
        let Some((lit, sel)) = self.ui.dblclick_related.as_ref() else { return Vec::new() };
        if *sel != self.selection {
            return Vec::new();
        }
        let mut out: Vec<FeatureId> = lit.iter().copied().collect();
        out.sort();
        out
    }

    pub(super) fn with_dblclick_sketch(&self, d: Arc<StudioDisplay>) -> Arc<StudioDisplay> {
        let shown = self.sketches_drawn_for_now();
        if !d.sketches.iter().any(|s| s.hidden && shown.contains(&s.feature)) {
            return d;
        }
        let mut out = (*d).clone();
        for s in out.sketches.iter_mut().filter(|s| shown.contains(&s.feature)) {
            s.hidden = false;
        }
        Arc::new(out)
    }

    pub(super) fn related_features(&self, cx: &App) -> HashSet<FeatureId> {
        let mut out = self.variable_users(cx);
        // Once a curve of the shown sketch is picked, only that sketch stays lit (live dc574 (b): Extrude 1 goes out).
        if let Some(lit) = self.dblclick_lit()
            && self.selected_features.is_empty()
        {
            let picked = |f: &FeatureId| self.selection.iter().any(|r| matches!(r, Reference::SketchEntity { sketch, .. } if sketch == f));
            let curves = self.ui.dblclick_related.as_ref().is_some_and(|(_, sel)| *sel != self.selection);
            out.extend(lit.iter().copied().filter(|f| !curves || picked(f)));
        }
        // A hovered Characteristics row lights up its feature (live tl-99a).
        out.extend(self.ui.insp.hover_feature);
        // Shown dimensions light up their sketch and the feature they were shown for (live ui-parity
        // face-menu-show-dimensions: Sketch 1 and Extrude 1).
        if let Some(d) = &self.ui.shown_dims {
            out.insert(d.sketch);
            out.extend(d.of);
        }
        // In a sketch: the sketch, while something of it is selected or picked by the Dimension tool (live ui-parity
        // sketch-delete-line, sketch-circle-dimension).
        // A selected model edge's (or plane's) reference line stands for what it was taken from: its feature lights,
        // not the sketch (live sketch-mirror-model-edge: the box's edge as the mirror line lights Extrude 1).
        let mut taken_from: Vec<Reference> = Vec::new();
        if let Some(ed) = &self.sketch {
            let data = self.sketch_data(cx);
            // (A used curve is the sketch's own: it lights the sketch, live maker-select-used-click-shift.)
            let source = |e: &noshape_sketch::EntityId| {
                data.as_ref().filter(|d| d.sketch.entity(*e).is_some_and(|x| x.reference_only)).and_then(|d| d.external_refs.get(&e.0).cloned())
            };
            // (Not while a pattern's count or spacing box is open: live reads nothing selected, sk38-*-count-typed s29;
            // nor for a pattern a click took, live2 sc194-cpat-delete-seed s35.)
            let pattern = data.as_ref().is_some_and(|d| ed.pattern_selected(d).is_some());
            let own = !self.pattern_box_open() && !pattern && ed.selection.iter().any(|e| source(e).is_none());
            // The Dimension or a constraint tool's picks, but the Origin (live sketch-dim-to-origin: it lights nothing;
            // sketch-key-t-after-line s10: Tangent's first pick lights the sketch).
            let picking = matches!(ed.tool, crate::sketch_mode::Tool::Dimension | crate::sketch_mode::Tool::Constraint(_));
            let dim_picks = if picking { ed.tool_picks() } else { Vec::new() };
            // A model entity picked into the sketch (the Dimension tool's face, a model pick) lights its feature (live
            // sketch-hover-used-states s34: Extrude 1).
            taken_from = ed.selection.iter().chain(&dim_picks).filter_map(source).chain(ed.model_selection.iter().cloned()).collect();
            let origin = |e: &noshape_sketch::EntityId| data.as_ref().is_some_and(|d| crate::sketch_mode::is_origin(&d.sketch, *e));
            // (A used edge the Dimension tool picked lights only its feature: live sk36-use-edge-dim-line-then-resize s25.)
            if own || !ed.selected_regions.is_empty() || dim_picks.iter().any(|e| !origin(e) && source(e).is_none()) {
                out.insert(ed.feature);
            }
        }
        // In a feature dialog: what its active field picked (live
        // part-studio/440: Part 1 in Transform's field lights up Extrude 1;
        // psui/m-03: not while another field is active). An open Create selection panel's picks instead (live
        // mirror-face-create-selection: the boss's face lights up Extrude 2).
        let cs_picks = self.ui.create_selection.as_ref().map(|c| c.seeds.clone());
        // A part picked into a Tag's own Part to add lights the Tag, not its creator; one it opened with lights both
        // (live tg166-form-part, tg166-tag-reedit).
        let tag_pick = |e: &super::EditSession| e.tag_part_at_open.is_none() && e.dialog.read(cx).active_field() == Some(super::TAG_PART);
        let picked = cs_picks.or_else(|| self.edit.as_ref().map(|e| if tag_pick(e) { Vec::new() } else { e.dialog.read(cx).active_refs() }));
        // Only a Form Tag that works and is the part's first (live tg216-form-remove-same s12: an error, tg219-switch-purpose
        // s11: back on Frame, tg219-two-tags s25: a second Tag on Part 1, light nothing), and not while a mate connector
        // picked into its active origin field is what's selected (live tg216-form-mc s16).
        if let Some(e) = &self.edit {
            let d = e.dialog.read(cx);
            let f = &d.feature;
            let origin_picked = d.active_field() == Some("cSysMateConnector") && !f.params.query("cSysMateConnector").is_empty();
            let parts = f.params.query(super::TAG_PART);
            let failed = matches!(d.status, Some((FeatureStatus::Error, _)));
            let tagged_before = self.studio(cx).is_some_and(|s| {
                s.features.iter().take_while(|g| g.id != f.id).any(|g| {
                    g.type_id == "tag" && !g.suppressed && g.params.is("tagPurpose", "FORM") && g.params.query(super::TAG_PART).iter().any(|r| parts.contains(r))
                })
            });
            if f.params.is("tagPurpose", "FORM") && !parts.is_empty() && !failed && !tagged_before && !origin_picked {
                out.insert(f.id);
            }
        }
        // A part's creators as before the edited feature (live ui-parity boolean-subtract: Part 1 in Targets lights up
        // Extrude 1 only, not Extrude 2 whose cut the preview shows on it).
        let display = self.edit.as_ref().and(self.ui.preview_before.as_deref()).unwrap_or(&self.display);
        let clicked = picked.is_some() && self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).clicked_rows());
        for r in picked.as_ref().unwrap_or(&self.selection).iter().chain(&taken_from) {
            // Drawn selected instead (picked_features).
            if clicked && matches!(r, Reference::Feature(_) | Reference::Sketch(_)) {
                continue;
            }
            // A dialog pick that no longer resolves lights nothing: it selects its feature's row instead (picked_features),
            // a resolving pick of the same feature still lights it (live ce438-fillet-edge-repick s26).
            if picked.is_some() && self.unresolved_pick_creator(r).is_some() {
                continue;
            }
            // A dialog's "Edge point" lights nothing (live pl94-line-angle s11, cv50-bridging-spline-to-corner s10); a
            // sketch tool's lights its edge's feature (live hm1223-userflow6 s189).
            if picked.is_some() && matches!(r, Reference::Implicit { .. }) && !taken_from.contains(r) {
                continue;
            }
            // A point on an edge (its midpoint, an end) stands for that edge (live ui-parity fillet-asymmetric-toggle:
            // an edge clicked at its midpoint lights up Extrude 1).
            let mut r = r;
            while let Reference::Implicit { on, .. } = r {
                r = on;
            }
            match r {
                // A composite part lights nothing (live cp84-nested-closed s23: Composite part 1 in a new Composite part's
                // field).
                Reference::Body(b) if display.body(b).is_some_and(|bd| bd.composite.is_some()) => {}
                Reference::Body(b) => {
                    out.insert(b.feature);
                    // And every feature that changed it, a face of its own or not (live USER-FLOW-3 s286: Part 1
                    // lights Boolean 1, the Union that added no face).
                    out.extend(display.modified_bodies.iter().filter(|(m, _)| m == b).map(|(_, f)| *f));
                    if let Some(bd) = display.body(b) {
                        out.extend(bd.face_refs.iter().filter_map(|f| f.depends_on()));
                        // A curve's edges name what changed it too (live cv50-trim-curve-planes s30: the trimmed
                        // composite curve lights Composite curve 1 and Trim curve 1).
                        if bd.kind == noshape_model::display::BodyKind::Wire {
                            out.extend(bd.edge_refs.iter().filter_map(|e| e.depends_on()));
                        }
                    }
                }
                Reference::Edge(n) | Reference::Vertex(n) => {
                    if let Some(f) = self.studio(cx).and_then(|s| super::edge_creator(n, s)) {
                        out.insert(f);
                    }
                    // An edge between two merged faces lights what merged into both (live ev1214-probe-enclosure-chip-names
                    // s103: the lip's corner edge lights Extrude 1 and Extrude 2).
                    if let noshape_model::reference::TopoName::Edge { faces, .. } = n
                        && let Some((first, rest)) = faces.split_first()
                    {
                        let merged_into = |face: &noshape_model::reference::TopoName| display.merged_faces.iter().filter(|(m, _)| face.descends_from(m)).map(|(_, f)| *f).collect::<HashSet<FeatureId>>();
                        let both = rest.iter().fold(merged_into(first), |acc, face| &acc & &merged_into(face));
                        out.extend(both);
                    }
                }
                r => {
                    if let Some(f) = r.depends_on() {
                        out.insert(f);
                    }
                    // A merged face lights the features whose faces merged into it too (live rv565-set-block s21:
                    // Extrude 2's face merged into Extrude 1's front face lights both).
                    if let Reference::Face(n) = r {
                        out.extend(display.merged_faces.iter().filter(|(m, _)| n.descends_from(m)).map(|(_, f)| *f));
                        // And a feature that gave it another surface (live USER-FLOW-3 s387: a drafted face of
                        // Extrude 1 lights Draft 1).
                        out.extend(display.reshaped_faces.iter().filter(|(m, _)| n.descends_from(m)).map(|(_, f)| *f));
                    }
                }
            }
        }
        // A Plane feature's plane picked selects its row instead (live de49-replaceface-follows-plane s34).
        if let Some(e) = &self.edit {
            let d = e.dialog.read(cx);
            for r in d.active_refs() {
                if let Reference::FeaturePlane(f) = r {
                    out.remove(&f);
                }
            }
            // A Derived with its Part Studio picked lights its own row (live der46-derived-edit-source s11, s46).
            if d.feature.type_id == "importDerived" && !d.feature.params.text("partStudio").is_empty() {
                out.insert(d.feature.id);
            }
        }
        // A warning naming only empty selections lights the edited feature's own row (live tg110-form-add s10: Tag's
        // "Form origin mate connector is outside…" with that field empty, std then using a connector of its own).
        if let Some(e) = &self.edit {
            let d = e.dialog.read(cx);
            if matches!(d.status, Some((FeatureStatus::Warning, _))) && d.only_missing_input() {
                out.insert(d.feature.id);
            }
        }
        out
    }

    /// A dialog pick that no longer resolves (its creator rolled back, deleted or failed) reads as the feature that
    /// made it: live's selection names that feature (fillet-chip-clear-missing) and selects its row
    /// (fillet-chip-edit-healthy-moment: Extrude 1 selected, not lit as related).
    pub(super) fn unresolved_pick_creator(&self, r: &Reference) -> Option<FeatureId> {
        use noshape_model::reference::TopoName;
        let n = match r {
            Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => n,
            _ => return None,
        };
        let before = self.ui.preview_before.as_deref();
        if std::iter::once(&*self.display).chain(before).any(|d| noshape_ops::studio::body_of(d, r).is_some_and(|b| d.body(&b).is_some())) {
            return None;
        }
        // (An edge or vertex: its first face's creator.)
        match n {
            TopoName::Edge { faces, .. } => faces[0].creator(),
            TopoName::Vertex { faces, .. } => faces.first().and_then(|f| f.creator()),
            n => n.creator(),
        }
    }

    /// The features the open dialog's active field picked something of that no longer resolves.
    pub(super) fn picked_features(&self, cx: &App) -> HashSet<FeatureId> {
        let Some(e) = self.edit.as_ref() else { return HashSet::new() };
        // A Plane feature's plane selects its row too (live de49-replaceface-follows-plane s34).
        let d = e.dialog.read(cx);
        let clicked = d.clicked_rows();
        d.active_refs().iter().filter_map(|r| match r {
            Reference::FeaturePlane(f) => Some(*f),
            Reference::Feature(f) | Reference::Sketch(f) if clicked => Some(*f),
            _ => self.unresolved_pick_creator(r),
        }).collect()
    }

    // ------------------------------------------------------------ picking

    /// One pick from the graphics area or a list: goes to the active dialog
    /// field (with filter feedback) or toggles the selection.
    pub(super) fn pick(&mut self, target: PickTarget, cx: &mut Context<Self>) {
        if self.insert_go_pick(&target.reference, cx) {
            return;
        }
        // The open feature's own preview geometry is never picked (PREVIEW-SELF-PICK: a fillet face of the preview
        // went in as a reference to the feature itself).
        if self.edit.as_ref().is_some_and(|e| made_by(&target.reference, e.dialog.read(cx).feature.id)) {
            return;
        }
        if let Some(dialog) = self.picking_dialog() {
            let Some((field, filter, _)) = dialog.read(cx).active_filter() else {
                if self.sketch_takes_row(&target, cx) {
                    return;
                }
                self.flash_info("Click a selection field in the dialog first.".into(), cx);
                return;
            };
            if !(kind_matches(target.kind, &target.reference, filter) && self.face_fits(&target.reference, filter)) {
                // Clicking a sketch curve while a region field is active
                // takes the region it bounds; a face, edge or vertex in a
                // parts field takes its part (Onshape).
                if let Some(region) = self.curve_region(&target.reference, filter).or_else(|| self.part_for_field(&target.reference, filter)).or_else(|| self.face_for_edge(&target.reference, filter)).or_else(|| sketch_for_field(&target.reference, filter)) {
                    dialog.update(cx, |d, cx| {
                        d.add_pick(region, cx);
                    });
                    self.refresh_scene(false, cx);
                    cx.notify();
                    return;
                }
                // Live ("qa4 round 5 s1 follow-up 2" (1)): an entity the
                // field doesn't take is neither highlighted nor picked, and
                // nothing tells you so.
                return;
            }
            // A mate connector field takes the inference point under the pointer (inference.rs).
            self.infer_at_click(&target.reference, cx);
            let inferred = self.inferred_origin(&target.reference);
            // Corner's and Bend relief's box takes a sheet metal part's thin side face as the joint's edge, its definition
            // entity (live 11-18 sm-rip-1118: a rip's side face goes in as "Edge of Sheet metal model 1").
            let taken = if filter == SM_CORNER_FILTER {
                self.side_face_edge(&target.reference)
            } else if dialog.read(cx).ty.id == "splitPart" && field == "tool" {
                // A click on a surface takes all of it (live hm1227-split-dialog s12: "Surface 1").
                self.part_for_field(&target.reference, QueryFilter::SHEET_BODY)
            } else {
                None
            };
            let taken = taken.unwrap_or_else(|| target.reference.clone());
            dialog.update(cx, |d, cx| match inferred {
                Some(o) => d.pick_connector(o, cx),
                None => d.add_pick(taken, cx),
            });
        } else if let Some(pos) = self.selection.iter().position(|r| *r == target.reference) {
            self.selection.remove(pos);
        } else {
            self.selection.push(target.reference);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// A plane's or the Origin's row clicked in an open sketch with no tool joins the sketch's picks, or leaves them, as
    /// a click on it in the graphics area does (live2 hm1224-fixplane s45).
    fn sketch_takes_row(&mut self, target: &PickTarget, cx: &mut Context<Self>) -> bool {
        if !matches!(target.kind, PickKind::Plane | PickKind::Origin) {
            return false;
        }
        let Some(ed) = self.sketch.as_mut().filter(|ed| ed.tool == crate::sketch_mode::Tool::Select) else { return false };
        if let Some(i) = ed.model_selection.iter().position(|r| *r == target.reference) {
            ed.model_selection.remove(i);
        } else {
            ed.note_pick(crate::sketch_mode::PickList::Model);
            ed.model_selection.push(target.reference.clone());
        }
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// A sheet metal part's thin side face (not a wall's broad face): its longest edge, along the joint or rim the face
    /// stands on (that edge's definition entity is the face's).
    fn side_face_edge(&self, r: &Reference) -> Option<Reference> {
        let Reference::Face(n) = r else { return None };
        let ctx = self.context.as_ref()?;
        let (b, sm) = ctx.bodies.iter().find_map(|b| Some((b, ctx.sheet_metal.get(&b.id)?)).filter(|(b, _)| b.faces.iter().any(|f| **f == *n)))?;
        let i = b.faces.iter().position(|f| **f == *n)?;
        if sm.wall_of_face(n).is_some() || b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_plane().ok().flatten().is_none() {
            return None;
        }
        let length = |e: &Reference| {
            let body = self.display.bodies.iter().find(|x| x.edge_refs.contains(e))?;
            let pl = body.mesh.edges.get(body.edge_refs.iter().position(|x| x == e)?)?;
            Some(pl.windows(2).map(|w| glam::Vec3::from(w[0]).distance(glam::Vec3::from(w[1]))).sum::<f32>())
        };
        noshape_scene::builder::face_edges(&self.display, r).into_iter().filter_map(|e| Some((length(&e)?, e))).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }

    /// The sketch region a curve bounds, when `filter` takes regions but not
    /// curves (Onshape: hovering/clicking the curve picks the region).
    pub(super) fn curve_region(&self, r: &Reference, filter: QueryFilter) -> Option<Reference> {
        let Reference::SketchEntity { sketch, entity } = r else { return None };
        if !filter.intersects(QueryFilter::SKETCH_REGION) || filter.intersects(QueryFilter::ANY_EDGE) || filter.intersects(QueryFilter::AXIS) {
            return None;
        }
        let sk = self.display.sketches.iter().find(|s| s.feature == *sketch)?;
        interaction::region_for_curve(&sk.regions, *entity).map(|reg| Reference::SketchRegion { sketch: *sketch, key: reg.key.clone() })
    }

    /// The part of a face/edge/vertex when `filter` takes parts but not that kind.
    /// The active dialog field's selection filter.
    pub(super) fn active_field_filter(&self, cx: &App) -> Option<QueryFilter> {
        self.picking_dialog().and_then(|d| d.read(cx).active_filter().map(|(_, f, _)| f))
    }

    /// The dialog graphics picks go to: an open in-feature mate connector's editor, else the feature's.
    pub(super) fn picking_dialog(&self) -> Option<Entity<crate::feature_dialog::FeatureDialog>> {
        let e = self.edit.as_ref()?;
        Some(self.ui.sub_dialog.as_ref().map(|s| s.0.clone()).unwrap_or_else(|| e.dialog.clone()))
    }

    /// Opens the editor of in-feature mate connector `sub` of the open feature (its chip's icon, live 1851): a
    /// "Mate connector" dialog with only ✕ beside the feature's, its changes previewed in the feature.
    pub(super) fn open_sub_editor(&mut self, sub: FeatureId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(parent) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        let Some(feature) = parent.read(cx).feature.sub_features.iter().find(|s| s.id == sub).cloned() else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let labeler = self.labeler(cx);
        let nested = cx.new(|cx| {
            let mut d = crate::feature_dialog::FeatureDialog::new(feature, units, labeler, cx);
            d.nested = true;
            d
        });
        let sub = cx.subscribe_in(&nested, window, |this: &mut Self, nested, ev: &crate::feature_dialog::DialogEvent, _, cx| {
            use crate::feature_dialog::DialogEvent;
            match ev {
                DialogEvent::Changed => {
                    let f = nested.read(cx).feature.clone();
                    if let Some(parent) = this.edit.as_ref().map(|e| e.dialog.clone()) {
                        parent.update(cx, |p, cx| p.set_sub_feature(&f, cx));
                    }
                }
                // Its ✕ closes it alone; the feature stays open (live).
                DialogEvent::Cancel | DialogEvent::Accept { .. } => {
                    this.ui.sub_dialog = None;
                    this.refresh_scene(false, cx);
                    cx.notify();
                }
                DialogEvent::QueryFocused => this.refresh_scene(false, cx),
                DialogEvent::HoverRef(r) if this.ui.query_hover != *r => {
                    this.ui.query_hover = r.clone();
                    this.refresh_scene(false, cx);
                }
                _ => {}
            }
        });
        self.ui.sub_dialog = Some((nested, sub));
        cx.notify();
    }

    /// Which pick kinds the graphics area offers: what the active dialog
    /// field or analysis tool can take (Onshape: only acceptable entities
    /// highlight and get picked), `None` for everything.
    pub(super) fn pick_kinds(&self, cx: &App) -> Option<Vec<PickKind>> {
        const ALL: [PickKind; 9] = [PickKind::Face, PickKind::Edge, PickKind::Vertex, PickKind::Plane, PickKind::Origin, PickKind::SketchCurve, PickKind::SketchPoint, PickKind::SketchRegion, PickKind::Connector];
        // Intersection lights faces, never a model edge or vertex (live2 hm1219-sktools3-intersect s23-s47: by the block's
        // edges, and on the front-top edge's own pixel, the face under the pointer).
        if let Some(ed) = &self.sketch {
            return (ed.tool == crate::sketch_mode::Tool::Intersection).then(|| ALL.into_iter().filter(|k| !matches!(k, PickKind::Edge | PickKind::Vertex)).collect());
        }
        // Multiple's dragged ball snaps to faces and edges, whatever the active field takes (live ball-1119).
        if self.triad_ball_dragged() {
            return Some(vec![PickKind::Face, PickKind::Edge]);
        }
        if let Some(f) = self.active_field_filter(cx) {
            let dummy = Reference::Origin;
            return Some(
                ALL.into_iter()
                    .filter(|k| {
                        kind_matches(*k, &dummy, f)
                            // A curve picks the region it bounds; part geometry picks its part; any part of a sketch its
                            // sketch in a whole-sketch field (live tg110-align-point s9: a corner toggles Sketch 1 off).
                            || (*k == PickKind::SketchCurve && f.intersects(QueryFilter::SKETCH_REGION))
                            || (matches!(k, PickKind::SketchRegion | PickKind::SketchCurve | PickKind::SketchPoint) && whole_sketch_field(f))
                            || (*k == PickKind::Face && whole_sketch_field(f) && f.intersects(QueryFilter::FEATURE))
                            || (*k == PickKind::Face && f.intersects(QueryFilter::BODY))
                            || (matches!(k, PickKind::Edge | PickKind::Vertex) && f.intersects(QueryFilter::SOLID_BODY | QueryFilter::WIRE_BODY))
                            // A circular edge picks its cylinder (face_for_edge).
                            || (*k == PickKind::Edge && cylinder_field(f))
                    })
                    .collect(),
            );
        }
        // Section view's Section planes: an edge clicked gives the face beside it (live mistake-section-view-pick-edge:
        // the block's top edge picks its top face, no message).
        if self.ui.section_dialog.as_ref().is_some_and(|d| !d.items_active) {
            return Some(vec![PickKind::Face, PickKind::Plane, PickKind::Connector]);
        }
        let t = self.ui.analysis_tool.as_ref().filter(|_| self.edit.is_none())?;
        use super::analysis_tools::ToolKind as T;
        Some(match t.kind {
            T::CurveSurface | T::Connection => vec![PickKind::Edge, PickKind::Face, PickKind::SketchCurve],
            T::Deviation if t.options.surface => vec![PickKind::Face],
            T::Deviation => vec![PickKind::Edge, PickKind::SketchCurve],
            T::Dihedral => vec![PickKind::Edge],
            T::Thickness | T::Interference => vec![PickKind::Face, PickKind::Edge, PickKind::Vertex],
            T::Draft => match self.ui.draft.as_ref().map_or(0, |d| d.active) {
                0 => vec![PickKind::Face, PickKind::Plane, PickKind::Edge],
                _ => vec![PickKind::Face, PickKind::Edge, PickKind::Vertex],
            },
            T::Flatten => match self.ui.flatten.as_ref().map_or(0, |s| s.active) {
                0 => vec![PickKind::Face],
                1 => vec![PickKind::Edge],
                2 => vec![PickKind::Vertex],
                _ => vec![PickKind::Connector],
            },
            T::Zebra | T::Reflection => return None,
        })
    }

    /// Give the viewport the pick priorities for the current filter (only
    /// when it changes).
    pub(super) fn sync_pick_filter(&mut self, cx: &mut Context<Self>) {
        let key = self.pick_kinds(cx);
        let from_square = self.sketch.as_ref().is_some_and(|ed| matches!(ed.tool, crate::sketch_mode::Tool::Select | crate::sketch_mode::Tool::Dimension));
        if self.viewport.read(cx).edges_from_square != from_square {
            self.viewport.update(cx, |vp, _| vp.edges_from_square = from_square);
        }
        // Live (behaviours "USER P0 11-17: sketch hover vs planes"): the open sketch's own plane never hovers.
        let own_plane = self.sketch.as_ref().and(self.edit.as_ref()).and_then(|e| e.dialog.read(cx).feature.params.query("sketchPlane").first().cloned())
            .filter(|r| matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. }));
        let Some(built) = &self.built else { return };
        // Live 11-17 sm-feel-1117: Flange's (and Hem's) "Edges or side faces", Corner's and Bend relief's boxes light
        // rim and bend edges and a rip's thin side face (the last two a bend end's corner too), never a wall's broad
        // faces.
        let sm_faces = |keep: &dyn Fn(&noshape_model::sheetmetal::SheetMetalData, &noshape_model::reference::TopoName) -> bool| -> Vec<u32> {
            let Some(ctx) = &self.context else { return Vec::new() };
            ctx.bodies
                .iter()
                .filter_map(|b| Some((b, ctx.sheet_metal.get(&b.id)?)))
                .flat_map(|(b, sm)| b.faces.iter().filter(|n| keep(sm, n)).flat_map(|n| built.picks.ids_for(&Reference::Face((**n).clone())).to_vec()).collect::<Vec<_>>())
                .collect()
        };
        let sm_dialog = self.picking_dialog().is_some_and(|d| d.read(cx).ty.category == noshape_model::features::Category::SheetMetal);
        let mut muted: Vec<u32> = match self.active_field_filter(cx) {
            Some(f) if f == SM_EDGES_FILTER || f == SM_CORNER_FILTER => sm_faces(&|sm, n| sm.wall_of_face(n).is_some()),
            // A sheet metal feature's face field takes walls and bends, not a wall's thin side face (an edge of the model:
            // live workflows-1123 02 s5, Tab's Flange to merge clicked on Flange 1's top edge takes its outer face).
            Some(f) if sm_dialog && f.intersects(QueryFilter::ANY_FACE) && !f.intersects(QueryFilter::EDGE) => sm_faces(&|sm, n| sm.wall_of_face(n).is_none() && sm.bend_of_face(n).is_none()),
            _ => Vec::new(),
        };
        // While the feature previews, a wall the dialog holds (either side) that the preview changed picks nothing (as a
        // held face the preview changed lights nothing: Tab's merged plate, live wf02 s5 the click passes to the wall).
        if sm_dialog && self.ui.preview_before.is_some() && let Some(d) = self.picking_dialog() {
            let held: Vec<Reference> = d.read(cx).selected_refs().into_iter().filter(|r| matches!(r, Reference::Face(_))).collect();
            let walls: Vec<(&noshape_model::sheetmetal::SheetMetalData, usize)> = self.context.iter().flat_map(|ctx| {
                held.iter().filter_map(|r| {
                    let Reference::Face(n) = r else { return None };
                    let sm = ctx.bodies.iter().find(|b| b.faces.iter().any(|f| **f == *n)).and_then(|b| ctx.sheet_metal.get(&b.id))?;
                    Some((&**sm, sm.wall_of_face(n)?.0))
                })
            }).collect();
            let on_held: Vec<Reference> = self.context.iter().flat_map(|ctx| ctx.bodies.iter().filter_map(|b| Some((b, ctx.sheet_metal.get(&b.id)?)))).flat_map(|(b, sm)| {
                b.faces.iter().filter(|n| sm.wall_of_face(n).is_some_and(|(w, _)| walls.iter().any(|(s, i)| std::ptr::eq(*s, &**sm) && *i == w))).map(|n| Reference::Face((**n).clone())).collect::<Vec<_>>()
            }).collect();
            muted.extend(self.changed_picks(&on_held).iter().flat_map(|r| built.picks.ids_for(r).to_vec()));
        }
        if self.ui.pick_filter.as_ref() == Some(&key) && self.ui.pick_unhovered == own_plane && self.ui.pick_muted == muted {
            return;
        }
        let prio = match &key {
            Some(k) => {
                let k = k.clone();
                built.picks.priority_fn_filtered(move |kind| k.contains(&kind))
            }
            None => built.picks.priority_fn(),
        };
        let mut out: Vec<u32> = own_plane.as_ref().map(|r| built.picks.ids_for(r).to_vec()).unwrap_or_default();
        out.extend(muted.iter().copied());
        let prio = match out {
            ids if !ids.is_empty() => {
                let ids: std::collections::HashSet<u32> = ids.into_iter().collect();
                std::sync::Arc::new(move |id: u32| if ids.contains(&id) { i32::MIN } else { prio(id) }) as std::sync::Arc<dyn Fn(u32) -> i32 + Send + Sync>
            }
            _ => prio,
        };
        self.ui.pick_filter = Some(key);
        self.ui.pick_unhovered = own_plane;
        self.ui.pick_muted = muted;
        let class = built.picks.class_fn(self.opts.editing_sketch);
        let body = built.picks.body_fn();
        let edge_distance = built.picks.edge_distance_fn(&self.display);
        let same_edge = built.picks.same_edge_fn(&self.display);
        // The origin's 11 px glyph, drawn over everything, covers a vertex under it.
        let cover = built.picks.has_origin().then_some((glam::DVec3::ZERO, ORIGIN_COVER_PX));
        let point = built.picks.vertex_point_fn();
        self.viewport.update(cx, |vp, _| {
            vp.pick_cover = cover;
            vp.pick_point = point;
            vp.pick_priority = prio;
            vp.pick_class = class;
            vp.pick_body = body;
            vp.pick_edge_distance = edge_distance;
            vp.pick_same_edge = same_edge;
        });
    }

    /// Whether a field of `filter` takes part `b` of its kind (a solid, a sheet).
    pub(super) fn takes_body(&self, b: &BodyId, filter: QueryFilter) -> bool {
        match self.context.as_ref().and_then(|c| c.body(b)).map(|b| b.kind) {
            Some(noshape_model::display::BodyKind::Solid) => filter.intersects(QueryFilter::SOLID_BODY),
            Some(noshape_model::display::BodyKind::Surface) => filter.intersects(QueryFilter::SHEET_BODY),
            _ => filter.intersects(QueryFilter::BODY),
        }
    }

    pub(super) fn part_for_field(&self, r: &Reference, filter: QueryFilter) -> Option<Reference> {
        // (A curve's edge gives its curve: Trim curve's Curves to adjust, live cv50-trim-curve-planes.)
        if !filter.intersects(QueryFilter::BODY | QueryFilter::WIRE_BODY) || !matches!(r, Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_)) {
            return None;
        }
        // Only a body of a kind the field takes (Split's "Entity to split with": sheets, not a solid's edge). A face the
        // preview took away is the model before it's (live ms463-extrude-remove-scope s33: the Remove cuts Part 2 away), and
        // so is one the preview merged into another part (live ev1213-bool-union-cylinder-shift-click-picked-part2 s66:
        // the cylinder's top in Union's preview of Part 1 and Part 2 toggles Part 2).
        let before = self.edit.as_ref().and(self.ui.preview_before.as_deref()).and_then(|d| noshape_ops::studio::body_of(d, r));
        let b = before.or_else(|| self.body_of(r)).or_else(|| noshape_ops::studio::body_of(self.ui.preview_before.as_deref()?, r))?;
        let kind = self.context.as_ref().and_then(|c| c.body(&b)).or_else(|| self.ui.before_context.as_ref()?.body(&b)).map(|b| b.kind);
        // A part's vertex on the Origin gives no part: the Origin is hit there (live ut460-vertex s33: Part 1's corner at
        // the Origin clicked in Merge scope adds nothing; hs363: a corner elsewhere gives Transform its part).
        if matches!(r, Reference::Vertex(_)) && kind != Some(noshape_model::display::BodyKind::Wire) && self.vertex_position(r).is_some_and(|p| p.length() < 1e-9) {
            return None;
        }
        let takes = match kind {
            Some(noshape_model::display::BodyKind::Solid) => filter.intersects(QueryFilter::SOLID_BODY),
            Some(noshape_model::display::BodyKind::Surface) => filter.intersects(QueryFilter::SHEET_BODY),
            _ => true,
        };
        (takes && self.mesh_fits(r, filter)).then_some(Reference::Body(b))
    }

    /// A circular edge in a field of cylinders and cones takes its curved face (live rh439-helix-circle-edge: the
    /// pin's top circle fills Helix's face field with "Face of Extrude 1").
    pub(super) fn face_for_edge(&self, r: &Reference, filter: QueryFilter) -> Option<Reference> {
        let Reference::Edge(n) = r else { return None };
        if !filter.intersects(QueryFilter::CYLINDRICAL_FACE) {
            return None;
        }
        self.context.as_ref()?.bodies.iter().find_map(|b| {
            let ei = *b.find_edges(n).first()?;
            let edge = b.shape.sub_shape(noshape_kernel::ShapeType::Edge, ei).ok()?;
            if !matches!(edge.edge_curve().ok()?, noshape_kernel::Curve::Circle { .. }) {
                return None;
            }
            b.shape.edge_faces().ok()?.get(ei)?.iter().find_map(|&fi| {
                let s = b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi as usize).ok()?.face_surface().ok()?;
                surface_fits(&s, filter).then(|| Reference::Face((*b.faces[fi as usize]).clone()))
            })
        })
    }

    /// Pick target for a reference shown in a list (default geometry, parts).
    pub(super) fn list_target(&self, r: &Reference) -> PickTarget {
        let kind = match r {
            Reference::Origin => PickKind::Origin,
            Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => PickKind::Plane,
            _ => PickKind::Face,
        };
        PickTarget { reference: r.clone(), kind, anchor: None }
    }

    /// Shift+click in the Parts list (live "qa4 round 4 s5 multi-part menu" (1), like the feature list): the rows
    /// from the last clicked part to this one, as the list shows them, join the selection.
    pub(super) fn select_part_range(&mut self, b: &BodyId, cx: &mut Context<Self>) {
        let order: Vec<BodyId> = ["parts", "composites", "surfaces", "curves"]
            .iter()
            .flat_map(|key| self.display.bodies.iter().filter(move |d| super::part_section(d) == *key))
            .filter(|d| interaction::filter_row(&self.ui.filter_query, &d.name, d.hidden) != Some(false))
            .map(|d| d.id.clone())
            .collect();
        let selected: Vec<BodyId> = self.selection.iter().filter_map(|r| if let Reference::Body(x) = r { Some(x.clone()) } else { None }).collect();
        let picked = list_shift_click(&order, &selected, self.ui.part_anchor.as_ref(), b);
        self.selection.retain(|r| !matches!(r, Reference::Body(_)));
        self.selection.extend(picked.into_iter().map(Reference::Body));
        self.ui.part_anchor = Some(b.clone());
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Parts list click: dialog field (parts only) or additive selection.
    pub(super) fn pick_body(&mut self, b: BodyId, cx: &mut Context<Self>) {
        let r = Reference::Body(b.clone());
        if self.insert_go_pick(&r, cx) {
            return;
        }
        // An open analysis tool takes parts-list picks too (live analysis/81:
        // "Picking parts (from the Parts list or the viewport) adds chips").
        if self.edit.is_none() && self.ui.analysis_tool.is_some() && self.analysis_pick(&r, cx) {
            return;
        }
        if let Some(e) = &self.edit {
            let dialog = e.dialog.clone();
            let Some((_, filter, _)) = dialog.read(cx).active_filter() else { return };
            // Live: a pick the field doesn't take does nothing (os74-part s7: a solid into Offset surface's sheets).
            if !self.takes_body(&b, filter) {
                return;
            }
            dialog.update(cx, |d, cx| {
                d.add_pick(r, cx);
            });
        } else if let Some(pos) = self.selection.iter().position(|x| *x == r) {
            self.selection.remove(pos);
        } else {
            self.selection.push(r);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Box selection result: into the active dialog field (filtered) or
    /// the selection; Ctrl+drag deselects (Onshape).
    pub(super) fn box_select(&mut self, ids: &[u32], crossing: bool, deselect: bool, cx: &mut Context<Self>) {
        let Some(built) = &self.built else { return };
        let targets: Vec<PickTarget> = ids.iter().filter_map(|id| built.picks.get(*id).cloned()).filter(|t| box_takes(t.kind)).collect();
        if let Some(e) = &self.edit {
            let dialog = e.dialog.clone();
            // A one-pick field (an axis, a direction) keeps its pick: live cp227-drag-past-zero s28-s31, a crossing box over
            // the part with Axis of pattern active left "Edge of Extrude 1".
            if let Some((_, filter, max)) = dialog.read(cx).active_filter()
                && max != Some(1)
            {
                let current = dialog.read(cx).selected_refs();
                // Read before the update: reading the dialog inside its own
                // update panics (BOX-DIALOG-PANIC).
                let own = dialog.read(cx).feature.id;
                let fitting: Vec<PickTarget> = targets.iter().filter(|t| self.face_fits(&t.reference, filter) && !made_by(&t.reference, own)).cloned().collect();
                // One edit: the field fills (its limit's newest picks), then the focus moves on once.
                let mut picks: Vec<Reference> = box_field_picks(&fitting, filter).into_iter().cloned().collect();
                // A parts field takes the parts the box takes, newest first (live2 tt-bool-union-box s8: a window round
                // both parts gives "Part 2", "Part 1"; tt-bool-subtract-box: Part 1 across its border isn't taken).
                let parts_field = filter.intersects(QueryFilter::BODY) && !filter.intersects(QueryFilter::ANY_FACE);
                if parts_field {
                    let in_box: HashSet<&Reference> = targets.iter().map(|t| &t.reference).collect();
                    // (Not the edited feature's own preview: a box from a Circular pattern's copy takes nothing, live cp227.)
                    let parts = self.display.bodies.iter().rev().filter(|b| !b.hidden && b.id.feature != own && self.takes_body(&b.id, filter)).filter(|b| match crossing {
                        true => b.face_refs.iter().chain(&b.edge_refs).any(|r| in_box.contains(r)),
                        false => !b.face_refs.is_empty() && b.face_refs.iter().all(|r| in_box.contains(r)),
                    });
                    picks.extend(parts.map(|b| Reference::Body(b.id.clone())));
                }
                picks.retain(|r| current.contains(r) == deselect);
                // An empty box edits nothing: ✓ stays as it was (live gd457-extrude-drag s11).
                // A parts field it fills keeps the keyboard, as a click doesn't (live2 tt-bool-union-box s8: Tools focused;
                // tt-bool-union-click s8: nothing); a faces field loses it (live gd457-extrude-drag s11).
                if !picks.is_empty() {
                    dialog.update(cx, |d, cx| {
                        d.add_picks(picks, cx);
                        d.keyboard_left &= !parts_field;
                    });
                }
            }
        } else {
            // The box's edges join the selection before its faces (live2 ev1214-session-ps-selection-modifiers s107: 12
            // edges, then 6 faces).
            let mut targets = targets;
            targets.sort_by_key(|t| matches!(t.kind, PickKind::Face));
            for t in targets.iter().filter(|t| !matches!(t.kind, PickKind::Vertex | PickKind::SketchRegion)) {
                let pos = self.selection.iter().position(|r| *r == t.reference);
                match (pos, deselect) {
                    (Some(p), true) => {
                        self.selection.remove(p);
                    }
                    (None, false) => self.selection.push(t.reference.clone()),
                    _ => {}
                }
            }
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Double-click on a sketch in the graphics area opens it for editing.
    /// `os_double`: the OS counted it a double-click (its own time and distance; our timer reads when the click is
    /// handled, which a slow frame between the two delays: Windows CI's software GPU).
    pub(super) fn is_double_click(&mut self, r: &Reference, now: Instant, os_double: bool) -> bool {
        let dbl = self.ui.last_click.as_ref().is_some_and(|(prev, t)| prev == r && (os_double || now.duration_since(*t) < Duration::from_millis(450)));
        self.ui.last_click = if dbl { None } else { Some((r.clone(), now)) };
        dbl
    }

    // ------------------------------------------------------------ preselection

    /// References standing for the selected features, for preselection:
    /// a selected sketch preselects its regions (or the sketch, or its
    /// curves) and other features themselves.
    pub(super) fn feature_preselection(&self, fields: &[QueryFilter]) -> Vec<Reference> {
        let wants = |q: QueryFilter| fields.iter().any(|f| f.intersects(q));
        let mut out = Vec::new();
        for &id in &self.selected_features {
            if let Some(sk) = self.display.sketches.iter().find(|s| s.feature == id) {
                if wants(QueryFilter::SKETCH_REGION) && !sk.regions.is_empty() {
                    // Not the regions in other regions' holes (live sketch-used-*: a plate with a hole, 1 face).
                    out.extend(sk.regions.iter().filter(|r| !r.imprinted && !r.inner).map(|r| Reference::SketchRegion { sketch: id, key: r.key.clone() }));
                } else if wants(QueryFilter::SKETCH) {
                    out.push(Reference::Sketch(id));
                } else if wants(QueryFilter::SKETCH_EDGE) {
                    out.extend(sk.curves.iter().map(|c| Reference::SketchEntity { sketch: id, entity: c.entity }));
                } else if wants(QueryFilter::SKETCH_POINT) {
                    out.extend(super::sketch_points(sk));
                }
            } else if let Some(pl) = self.display.planes.iter().find(|p| p.reference == Reference::FeaturePlane(id)) {
                out.push(pl.reference.clone());
            } else if wants(QueryFilter::FEATURE) {
                out.push(Reference::Feature(id));
            }
        }
        out
    }

    // ------------------------------------------------------------ sketches

    /// Context menu "Copy sketch" (pasted onto a plane with "Paste sketch").
    pub(super) fn copy_sketch(&mut self, id: FeatureId, cx: &mut Context<Self>) {
        let prev = std::mem::replace(&mut self.selected_features, vec![id]);
        self.copy_selected_features(cx);
        self.selected_features = prev;
    }

    /// Sketch curve menu "Copy sketch entities": the selected curves of the
    /// sketch (with the clicked one) to the clipboard, the way sketch mode
    /// copies them, ready to paste into a sketch.
    pub(super) fn copy_sketch_entities(&mut self, sketch: FeatureId, clicked: &[u32], cx: &mut Context<Self>) {
        let mut ids: Vec<noshape_sketch::EntityId> = self
            .selection
            .iter()
            .filter_map(|r| match r {
                Reference::SketchEntity { sketch: s, entity } if *s == sketch => Some(noshape_sketch::EntityId(*entity)),
                _ => None,
            })
            .collect();
        for &c in clicked {
            if !ids.contains(&noshape_sketch::EntityId(c)) {
                ids.push(noshape_sketch::EntityId(c));
            }
        }
        let Some(f) = self.studio(cx).and_then(|s| s.feature(sketch)) else { return };
        let Some(ParamValue::Sketch(data)) = f.params.get("sketch") else { return };
        let clip = data.sketch.extract(&ids);
        if let Ok(text) = serde_json::to_string(&serde_json::json!({ "noshape_sketch_entities": clip })) {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    /// Parts list "Copy here…": Transform preset to copy the parts, translated by XYZ.
    pub(super) fn copy_here(&mut self, bodies: Vec<BodyId>, window: &mut Window, cx: &mut Context<Self>) {
        self.selection = bodies.into_iter().map(Reference::Body).collect();
        self.start_feature("transform", window, cx);
        if let Some(e) = &self.edit {
            e.dialog.update(cx, |d, cx| {
                d.set_value("transformType", ParamValue::Enum("TRANSLATION_3D".into()), cx);
                d.set_value("makeCopy", ParamValue::Bool(true), cx);
            });
        }
        // The menu's setup is how the dialog opens, not a step (live ui-parity part-menu-copy-here: Undo off).
        if let Some(e) = &mut self.edit {
            e.history = super::DraftHistory::new(&e.dialog.read(cx).feature);
        }
    }

    /// Name of default geometry (renamed or Origin / Top / Front / Right).
    pub(super) fn default_name(&self, r: &Reference, cx: &App) -> String {
        if let Some(n) = self.studio(cx).and_then(|s| s.default_names.iter().find(|(x, _)| x == r).map(|(_, n)| n.clone())) {
            return n;
        }
        match r {
            Reference::Plane(noshape_model::reference::DatumPlane::Top) => "Top",
            Reference::Plane(noshape_model::reference::DatumPlane::Front) => "Front",
            Reference::Plane(noshape_model::reference::DatumPlane::Right) => "Right",
            _ => "Origin",
        }
        .to_string()
    }

    /// Rename on a default geometry row: an input in place (Enter or
    /// leaving it commits, Esc cancels).
    pub(super) fn start_default_rename(&mut self, r: Reference, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.default_name(&r, cx);
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let r2 = r.clone();
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, _, cx| match ev {
            InputEvent::PressEnter { .. } | InputEvent::Blur => {
                // Once only: Esc already closed it (the field's late blur, when a menu takes the focus, renamed the
                // plane to its own name: an undo step, and a regeneration that ate the menu's click; core-workflow 8.4).
                if this.ui.dg_renaming.take().is_none() {
                    return;
                }
                let text = st.read(cx).value().trim().to_string();
                if !text.is_empty() && text != this.default_name(&r2, cx) {
                    let r = r2.clone();
                    this.doc.update(cx, |doc, cx| {
                        doc.edit_studio(this.tab, &format!("Rename : {text}"), cx, |ps| {
                            ps.default_names.retain(|(x, _)| *x != r);
                            ps.default_names.push((r.clone(), text.clone()));
                        });
                    });
                }
                cx.notify();
            }
            _ => {}
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.ui.dg_renaming = Some((r, st, sub));
        cx.notify();
    }

    /// Parts list › Rename: an input in the row with the name selected
    /// (live dom/partslist-rename.txt); Enter or leaving it commits, Esc
    /// cancels.
    pub(super) fn start_part_rename(&mut self, body: BodyId, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.display.body(&body).map(|b| b.name.clone()).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        // An emptied name shows live's "Name is required." toast at once (live mistake-rename-blank).
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, _, cx| match ev {
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.commit_part_rename(cx),
            // A name with HTML shows "Name cannot contain HTML." as it is typed, and Enter keeps the old name (live
            // ex467-rename-html).
            InputEvent::Change => {
                let text = st.read(cx).value().trim().to_string();
                if text.is_empty() {
                    this.message = Some((noshape_model::display::FeatureStatus::Error, NAME_REQUIRED.into()));
                } else if noshape_ops::studio::name_has_html(&text) {
                    this.message = Some((noshape_model::display::FeatureStatus::Error, noshape_ops::studio::NAME_HAS_HTML.into()));
                } else if this.message.as_ref().is_some_and(|(_, m)| m == NAME_REQUIRED || m == noshape_ops::studio::NAME_HAS_HTML) {
                    this.message = None;
                }
                cx.notify();
            }
            _ => {}
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.ui.part_renaming = Some((body, st, sub));
        cx.notify();
    }

    /// The part rename box's text applied (Enter, blur, a press elsewhere); an unchanged or empty name changes nothing.
    pub(super) fn commit_part_rename(&mut self, cx: &mut Context<Self>) {
        let Some((body, st, _)) = self.ui.part_renaming.take() else { return };
        let text = st.read(cx).value().trim().to_string();
        if self.message.as_ref().is_some_and(|(_, m)| m == NAME_REQUIRED || m == noshape_ops::studio::NAME_HAS_HTML) {
            self.message = None;
        }
        let old = self.display.body(&body).map(|b| b.name.clone()).unwrap_or_default();
        if !text.is_empty() && text != old && !noshape_ops::studio::name_has_html(&text) {
            let pieces = &self.display.pieces;
            self.doc.update(cx, |doc, cx| {
                doc.edit_studio(self.tab, &noshape_ops::studio::rename_part_description(&text), cx, |ps| noshape_ops::studio::rename_part(ps, &body, &text, pieces));
            });
        }
        cx.notify();
    }

    /// Plane menu "Size to Part Studio": the plane grows to frame the parts.
    pub(super) fn size_plane_to_studio(&mut self, r: Reference, cx: &mut Context<Self>) {
        let Some((hw, hh)) = noshape_ops::studio::plane_size_to_studio(&self.display, &r) else { return };
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, noshape_ops::studio::SIZE_PLANE_DESCRIPTION, cx, |ps| noshape_ops::studio::set_plane_size(ps, &r, hw, hh));
        });
    }

    /// Whether the clipboard holds a sketch from "Copy sketch" (the menus
    /// then offer "Paste sketch").
    pub(super) fn clipboard_has_sketch(cx: &App) -> bool {
        cx.read_from_clipboard().and_then(|c| c.text()).is_some_and(|t| t.contains("\"noshape_features\"") && t.contains("\"type_id\":\"sketch\""))
    }

    /// Whether the clipboard holds sketch entities ("Copy sketch entities", a sketch's Ctrl+C).
    pub(super) fn clipboard_has_sketch_entities(cx: &App) -> bool {
        cx.read_from_clipboard().and_then(|c| c.text()).is_some_and(|t| t.contains("noshape_sketch_entities"))
    }

    /// A hidden plane's menus: "Show all planes".
    pub(super) fn show_all_planes(&mut self, cx: &mut Context<Self>) {
        let planes: Vec<Reference> = self.display.planes.iter().map(|p| p.reference.clone()).collect();
        self.set_visibility(&planes, false, cx);
    }

    /// Plane menus: "Hide other planes" (keep one) / "Hide all planes".
    pub(super) fn hide_planes(&mut self, keep: Option<&Reference>, cx: &mut Context<Self>) {
        let planes: Vec<Reference> = self.display.planes.iter().map(|p| p.reference.clone()).filter(|r| Some(r) != keep).collect();
        self.set_visibility(&planes, true, cx);
    }

    /// Shift+H (live request 1673): each sketch's own visibility: all shown
    /// when any is hidden (a consumed sketch's auto-hide too), else all
    /// hidden.
    pub(super) fn toggle_sketches(&mut self, cx: &mut Context<Self>) {
        let all: Vec<Reference> = self.display.sketches.iter().map(|s| Reference::Feature(s.feature)).collect();
        let any_hidden = self.display.sketches.iter().any(|s| s.hidden);
        self.set_visibility(&all, !any_hidden, cx);
    }

    /// p (live request 1673, 11-02): every plane's own visibility, the default ones and the features' (a Plane
    /// feature's "Plane z10" with them): all hidden when any is shown, else all shown (the opposite tie-break to
    /// Shift+H).
    pub(super) fn toggle_default_planes(&mut self, cx: &mut Context<Self>) {
        let planes: Vec<Reference> = self.display.planes.iter().map(|p| p.reference.clone()).collect();
        let any_shown = self.display.planes.iter().any(|p| !p.hidden);
        self.set_visibility(&planes, any_shown, cx);
    }

    /// Sketch menus' "Show all sketches": every hidden sketch shown, a step of the open dialog (live
    /// hm1231-hideopen-show).
    pub(super) fn show_all_sketches(&mut self, cx: &mut Context<Self>) {
        let mut all: Vec<FeatureId> = self.display.sketches.iter().filter(|s| s.hidden).map(|s| s.feature).collect();
        // The open one too where only its use hides it: its row reads shown, and it stays so after ✓ (s85).
        let open = self.sketch.as_ref().filter(|ed| ed.hidden_here || self.studio(cx).and_then(|s| s.feature(ed.feature)).is_some_and(|f| self.feature_hidden(f, cx)));
        all.extend(open.map(|ed| ed.feature));
        all.extend(self.sketches_below_the_edit(true, cx));
        all.sort();
        all.dedup();
        self.set_visibility(&all.into_iter().map(Reference::Feature).collect::<Vec<_>>(), false, cx);
    }

    /// The hidden (or shown) sketches below the open dialog's feature: rolled back, they aren't in the display. One that
    /// only its use hides is both: it reads shown, and Show all sketches keeps it so after the dialog.
    fn sketches_below_the_edit(&self, hidden: bool, cx: &App) -> Vec<FeatureId> {
        let (Some(e), Some(s)) = (&self.edit, self.studio(cx)) else { return Vec::new() };
        s.features.iter().skip(e.index).filter(|f| f.type_id == "sketch" && !self.is_open_sketch(f.id) && (self.feature_hidden(f, cx) == hidden || hidden && f.hidden)).map(|f| f.id).collect()
    }

    fn is_open_sketch(&self, id: FeatureId) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.feature == id)
    }

    /// Sketch menus "Hide other sketches" (keep one) / "Hide all sketches".
    pub(super) fn hide_sketches(&mut self, keep: Option<FeatureId>, cx: &mut Context<Self>) {
        // The one being edited too (live2 sketch-used-edge-menu-hide-revolve s12: its row hidden; hm1230-hideopen-sk1), as
        // a step of its own dialog.
        let mut shown: Vec<FeatureId> = self.display.sketches.iter().filter(|s| !s.hidden || self.shown_by_edit(s.feature, cx)).map(|s| s.feature).filter(|f| !self.is_open_sketch(*f)).collect();
        shown.extend(self.sketch.as_ref().filter(|ed| !ed.hidden_here).map(|ed| ed.feature));
        shown.extend(self.sketches_below_the_edit(false, cx));
        shown.sort();
        shown.dedup();
        let sketches: Vec<Reference> = shown.into_iter().filter(|f| Some(*f) != keep).map(Reference::Feature).collect();
        self.set_visibility(&sketches, true, cx);
    }

    /// "Paste sketch" on a plane or planar face: paste the copied sketch(es)
    /// and move them onto that plane.
    pub(super) fn paste_sketch_onto(&mut self, plane: Reference, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&text) else { return };
        let Some(Ok(features)) = v.get_mut("noshape_features").map(|f| serde_json::from_value::<Vec<noshape_model::partstudio::Feature>>(f.take())) else { return };
        let sketches: Vec<_> = features.into_iter().filter(|f| f.type_id == "sketch").collect();
        if sketches.is_empty() {
            self.flash_info("Copy a sketch first (right-click a sketch > Copy sketch).".into(), cx);
            return;
        }
        let tab = self.tab;
        let curves = self.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Paste sketch", cx, |ps| {
                let ids = noshape_ops::studio::paste_sketches_onto(ps, &sketches, plane);
                // The pasted sketches' curves end up selected (live ui-parity sketch-row-copy-paste-onto-front).
                ids.into_iter()
                    .filter_map(|id| match ps.feature(id)?.params.get("sketch") {
                        Some(noshape_model::ParamValue::Sketch(d)) => Some((id, d.sketch.entities().filter(|e| d.sketch.curve(e.id).is_some()).map(|e| e.id.0).collect::<Vec<_>>())),
                        _ => None,
                    })
                    .flat_map(|(id, es)| es.into_iter().map(move |entity| Reference::SketchEntity { sketch: id, entity }))
                    .collect::<Vec<_>>()
            })
        });
        if let Some(curves) = curves.filter(|c| !c.is_empty()) {
            self.selection = curves;
            self.selected_features.clear();
            cx.notify();
        }
    }

    /// "Copy Part 1" / Ctrl+C on a part: the part goes to the clipboard
    /// silently (live: no toast); an Assembly's Ctrl+V inserts it.
    pub(super) fn copy_part(&mut self, b: BodyId, cx: &mut Context<Self>) {
        let v = serde_json::json!({ "noshape_part": { "tab": self.tab.to_string(), "body": b } });
        cx.write_to_clipboard(ClipboardItem::new_string(v.to_string()));
    }

    /// "Copy N items" on several parts: the clipboard holds them all (`body`: the first, what a paste reads today).
    pub(super) fn copy_parts(&mut self, bodies: &[BodyId], cx: &mut Context<Self>) {
        let v = serde_json::json!({ "noshape_part": { "tab": self.tab.to_string(), "body": bodies.first(), "bodies": bodies } });
        cx.write_to_clipboard(ClipboardItem::new_string(v.to_string()));
    }

    /// Ctrl+V of a copied part in a Part Studio does nothing: no Derived
    /// dialog, no message (live, behaviours "skasm (2026-10-31, P3
    /// workflow-derived rows 29 / 30)" (b)). True when the clipboard holds one.
    pub(super) fn paste_part(&self, cx: &App) -> bool {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return false };
        serde_json::from_str::<serde_json::Value>(&text).is_ok_and(|v| v.get("noshape_part").is_some())
    }

    // ------------------------------------------------------------ dynamic suppression

    /// "Unsuppress" on a feature with an expression: drop it and leave the
    /// feature active (one undo step).
    pub(super) fn clear_dynamic_suppression(&mut self, id: FeatureId, cx: &mut Context<Self>) {
        let desc = self.studio(cx).map(|s| noshape_ops::studio::suppress_description(s, &[id], false)).unwrap_or_default();
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, &desc, cx, |ps| noshape_ops::studio::set_suppressed(ps, &[id], false));
        });
    }

    /// Open Onshape's Dynamic suppression dialog: one "Unsuppressed if"
    /// expression (the feature is active while it is true; live
    /// dom/dialog-dynamic-suppression.txt).
    pub(super) fn edit_dynamic_suppression(&mut self, id: FeatureId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_dynamic_suppression(DynTarget::Feature(id), window, cx);
    }

    /// The same on a folder: Onshape writes the expression onto every
    /// feature inside it (live ui 10-25 c); the field starts empty.
    pub(super) fn edit_folder_dynamic_suppression(&mut self, folder: u32, window: &mut Window, cx: &mut Context<Self>) {
        self.open_dynamic_suppression(DynTarget::Folder(folder), window, cx);
    }

    fn open_dynamic_suppression(&mut self, target: DynTarget, window: &mut Window, cx: &mut Context<Self>) {
        let current = self
            .studio(cx)
            .and_then(|s| match target {
                DynTarget::Feature(id) => s.feature(id).and_then(|f| f.suppression_expr.clone()),
                DynTarget::Folder(_) => None,
            })
            .unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(current));
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
            // Live (ui-parity feature-menu-edit-expression): the box lists variables, functions and constants as a
            // dialog's number field does ("true" typed: the row "true").
            InputEvent::Change => {
                this.ui.cell_completion = crate::var_complete::VarCompletion::compute(DYN_SUPPRESSION_KEY, st.read(cx), &this.display.variables, None).map(|mut c| {
                    c.new_variable = None;
                    c
                });
                cx.notify();
            }
            InputEvent::Blur => {
                this.close_dyn_completion(cx);
            }
            InputEvent::PressEnter { .. } => {
                let text = st.read(cx).value().to_string();
                match this.ui.cell_completion.take().filter(|c| c.key == DYN_SUPPRESSION_KEY && c.enter_inserts(&text)) {
                    Some(c) => {
                        c.accept(None, st, window, cx);
                        cx.notify();
                    }
                    None => this.accept_dynamic_suppression(window, cx),
                }
            }
            _ => {}
        });
        st.update(cx, |s, cx| s.focus(window, cx));
        // Live (ui-parity feature-menu-edit-expression): the feature is selected while its box is open.
        if let DynTarget::Feature(id) = target {
            self.selected_features = vec![id];
            self.refresh_scene(false, cx);
        }
        self.ui.dyn_suppression = Some((target, st, sub));
        cx.notify();
    }

    fn close_dyn_completion(&mut self, cx: &mut Context<Self>) {
        if self.ui.cell_completion.as_ref().is_some_and(|c| c.key == DYN_SUPPRESSION_KEY) {
            self.ui.cell_completion = None;
            cx.notify();
        }
    }

    /// The Dynamic suppression box closed without applying (Esc, ✕): its feature no longer selected.
    fn cancel_dynamic_suppression(&mut self, cx: &mut Context<Self>) {
        self.close_dyn_completion(cx);
        if let Some((DynTarget::Feature(id), _, _)) = self.ui.dyn_suppression.take() {
            self.selected_features.retain(|f| *f != id);
            self.refresh_scene(false, cx);
        }
        cx.notify();
    }

    fn accept_dynamic_suppression(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_dyn_completion(cx);
        let Some((target, st, _)) = self.ui.dyn_suppression.take() else { return };
        // Live (ui-parity feature-menu-edit-expression): ✓ leaves nothing selected, as Esc.
        if let DynTarget::Feature(id) = target {
            self.selected_features.retain(|f| *f != id);
            self.refresh_scene(false, cx);
        }
        let text = st.read(cx).value().to_string();
        // An empty field leaves the feature as it was (live: nothing
        // changes until an expression is committed).
        if !text.trim().is_empty() {
            let had = match target {
                DynTarget::Feature(id) => self.studio(cx).and_then(|s| s.feature(id)).is_some_and(|f| f.suppression_expr.is_some()),
                DynTarget::Folder(_) => false,
            };
            self.flash_info(if had { "Dynamic suppression updated." } else { "Dynamic suppression added." }.into(), cx);
            self.doc.update(cx, |doc, cx| {
                doc.edit_studio(self.tab, noshape_ops::studio::suppression_expr_description(Some(&text)), cx, |ps| match target {
                    DynTarget::Feature(id) => noshape_ops::studio::set_suppression_expr(ps, id, Some(text.clone())),
                    DynTarget::Folder(fd) => ps.set_folder_suppression_expr(fd, Some(text.clone())),
                });
            });
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// The 220 px feature-style dialog at the feature dialog's place:
    /// "Dynamic suppression" with ✓ ✕, the "Unsuppressed if" row, `?`.
    pub(super) fn render_dynamic_suppression(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, st, _) = self.ui.dyn_suppression.as_ref()?;
        let units = self.doc.read(cx).session.doc.settings.units;
        let completion = self.ui.cell_completion.as_ref().filter(|c| c.key == DYN_SUPPRESSION_KEY).map(|c| {
            let (view, st) = (cx.entity(), st.clone());
            c.render(&self.display.variables, &units, move |i, window, cx| {
                view.update(cx, |this, cx| {
                    if let Some(c) = this.ui.cell_completion.take() {
                        c.accept(Some(i), &st, window, cx);
                    }
                    cx.notify();
                })
            })
        });
        let field = gpui_kit::component::input::Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)).h(noshape_ui::text_line(25.));
        let help = crate::ui::help_mark("Dynamic suppression", noshape_ui::role::icon_help_strong());
        Some(
            v_flex()
                .id("dyn-suppression")
                .occlude()
                .map(|d| noshape_ui::form_placed(d, 0., 3.))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, noshape_ui::feature_room(220.)))
                .text_color(noshape_ui::role::text_primary())
                // The list open: Esc closes only the list (before the input's own Escape).
                .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, _, cx| {
                    if this.ui.cell_completion.as_ref().is_some_and(|c| c.key == DYN_SUPPRESSION_KEY) {
                        cx.stop_propagation();
                        this.close_dyn_completion(cx);
                    }
                }))
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key == "escape" {
                        this.cancel_dynamic_suppression(cx);
                        window.focus(&this.focus, cx);
                    }
                }))
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).truncate().child("Dynamic suppression"))
                        .child(
                            div()
                                .id("dyn-ok")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor_pointer()
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.accept_dynamic_suppression(window, cx))),
                        )
                        .child(
                            div()
                                .id("dyn-x")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_dynamic_suppression(cx))),
                        ),
                )
                .child(
                    h_flex()
                        .w(noshape_ui::row_width(194.))
                        .h(px(noshape_ui::setting_row(26.)))
                        .child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::text_width(96.)).flex_none().pl(noshape_ui::inset(5.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Unsuppressed if"))
                        .child(div().relative().w(noshape_ui::text_width(98.)).flex_grow(1.).border_b_1().border_color(noshape_ui::role::accent_fill()).map(noshape_ui::setting_box).child(field).children(completion)),
                )
                .child(noshape_ui::help_foot(4., true).child(help))
                .into_any_element(),
        )
    }

    // ------------------------------------------------------------ regeneration

    /// Pause regeneration on / off (off regenerates).
    pub(super) fn toggle_pause_regen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.regen_paused.take().is_some() {
            self.schedule_regen(window, cx);
        } else {
            if self.sketch.is_some() {
                self.flash_info("Sketches cannot be edited while regeneration is paused.".into(), cx);
                return;
            }
            self.ui.regen_paused = self.studio(cx).cloned();
        }
        cx.notify();
    }

    /// Paused banner buttons: regenerate (stay paused), regenerate and exit,
    /// discard unregenerated changes and exit.
    fn paused_action(&mut self, action: u8, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            0 => {
                self.ui.force_regen = true;
                self.ui.regen_paused = self.studio(cx).cloned();
                self.schedule_regen(window, cx);
            }
            1 => {
                self.ui.regen_paused = None;
                self.schedule_regen(window, cx);
            }
            _ => {
                if let Some(saved) = self.ui.regen_paused.take() {
                    self.doc.update(cx, |doc, cx| doc.edit_studio(self.tab, "Discard unregenerated changes", cx, |ps| *ps = saved));
                }
                self.schedule_regen(window, cx);
            }
        }
        cx.notify();
    }

    /// The features edited since regeneration was paused (or last
    /// regenerated): new or changed. Live 10-27: their rows are bold italic.
    pub(super) fn pending_regen(&self, cx: &App) -> std::collections::HashSet<FeatureId> {
        let (Some(saved), Some(now)) = (&self.ui.regen_paused, self.studio(cx)) else { return Default::default() };
        now.features.iter().filter(|f| saved.features.iter().find(|g| g.id == f.id) != Some(*f)).map(|f| f.id).collect()
    }

    /// Paused regeneration's banner (live 10-27, `delayed-regen-banner`):
    /// 343 × 28, amber, centred over the emptied toolbar; "Paused
    /// regeneration", then ▶| (Regenerate Part Studio: 0.4 and no tooltip
    /// while nothing waits), a green ✓ and a white ✕, 40 × 22 each. A feature
    /// dialog greys ✓ and ✕.
    pub(super) fn render_paused_banner(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pending = self.ui.regen_paused.as_ref().is_some_and(|saved| self.studio(cx) != Some(saved));
        let dialog_open = self.edit.is_some();
        let btn = |id: &'static str, bg: Rgba, (icon, size): (&'static str, f32), tip: &'static str, action: u8, cx: &mut Context<Self>| {
            div()
                .id(id)
                .w(noshape_ui::text_width(40.))
                .h(noshape_ui::md(22.))
                .flex_none()
                .rounded(noshape_ui::corner(4.))
                .bg(bg)
                .map(|d| noshape_ui::answering(d, dialog_open))
                .flex()
                .items_center()
                .justify_center()
                .child(crate::assets::icon(icon, size, cx))
                .when(dialog_open, |d| d.opacity(noshape_ui::faded(0.5)))
                .when(!dialog_open, |d| {
                    d.cursor_pointer().tooltip(crate::ui::tooltip(tip)).on_click(cx.listener(move |this, _: &ClickEvent, w, cx| this.paused_action(action, w, cx)))
                })
        };
        let play = div()
            .id("pr-regen")
            .size(noshape_ui::xs(18.))
            .flex_none()
            .mr(noshape_ui::spaced(19.))
            .rounded(noshape_ui::corner(4.))
            .map(|d| noshape_ui::answering(d, !pending))
            .child(crate::assets::icon("regen-play", 18., cx))
            .when(!pending, |d| d.opacity(noshape_ui::faded(0.4)))
            .when(pending, |d| {
                d.cursor_pointer().tooltip(crate::ui::tooltip("Regenerate Part Studio")).on_click(cx.listener(|this, _: &ClickEvent, w, cx| this.paused_action(0, w, cx)))
            });
        h_flex()
            .id("paused-banner")
            .occlude()
            .w(noshape_ui::text_width(343.))
            .flex_none()
            .pl(noshape_ui::spaced(10.))
            .pr(noshape_ui::spaced(11.))
            .map(|d| noshape_ui::button_bar(d, 28.))
            .bg(noshape_ui::role::border_editing())
            .child(div().flex_1().text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child("Paused regeneration"))
            .child(play)
            // Live's glyphs: a 12 × 8 tick, a 10 × 10 cross.
            .child(btn("pr-exit", noshape_ui::role::success_fill(), ("dialog-ok", 18.), "Regenerate features and exit", 1, cx))
            .child(div().w(noshape_ui::spaced(8.)).flex_none())
            .child(btn("pr-discard", noshape_ui::role::surface_panel(), ("dialog-cancel", 22.), "Discard unregenerated changes and exit", 2, cx))
            .into_any_element()
    }

    pub(super) fn render_regen_panels(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        if self.ui.show_regen_times {
            out.push(self.render_regen_times(cx));
        }
        out
    }

    /// Onshape's "Regeneration times" dialog (`regen-info-dialog`, live
    /// part-studio/1158, behaviours "qa5 bracket"; qa5 REG1): 350 px on the
    /// feature list's edge, a table # | Feature name | Time sorted slowest
    /// first, a blue bar under each time (its share of the total), and the
    /// footer "Total regen time: 92ms".
    fn render_regen_times(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let studio = self.studio(cx).cloned().unwrap_or_default();
        let total: f32 = self.display.features.iter().map(|f| f.time_ms).sum();
        let (col, desc) = self.ui.regen_sort;
        let mut rows: Vec<(usize, &noshape_model::partstudio::Feature, f32, bool)> = studio
            .features
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let st = self.display.feature_state(f.id);
                let failed = st.is_some_and(|s| s.status == FeatureStatus::Error);
                (i + 1, f, st.map_or(0.0, |s| s.time_ms), failed)
            })
            .collect();
        rows.sort_by(|a, b| {
            let o = match col {
                0 => a.0.cmp(&b.0),
                1 => a.1.name.cmp(&b.1.name),
                _ => a.2.total_cmp(&b.2).then_with(|| b.0.cmp(&a.0)),
            };
            if desc { o.reverse() } else { o }
        });
        let grid = noshape_ui::role::border_control();
        let line = noshape_ui::rule(grid);
        // The lines of a card end with its texts, a margin before its edges.
        let (inset, cols) = if noshape_ui::floating() { (px(noshape_ui::t().form.pad), [37., 187., 99.]) } else { (px(0.), [49., 199., 99.]) };
        let edge = |i: usize| if i == 2 { noshape_ui::seam(grid) } else { line };
        let side = |i: usize| px(if i == 0 { noshape_ui::padded_side(6., noshape_ui::t().form.text_inset) } else { 6. });
        let head = |i: u8, label: &'static str, cx: &mut Context<Self>| {
            let icon = (col == i).then_some(if desc { "sort-desc" } else { "sort-asc" });
            h_flex()
                .id(SharedString::from(format!("rt-th-{i}")))
                .w(px(cols[i as usize] + 1.))
                .h_full()
                .border_r_1()
                .border_color(edge(i as usize))
                .map(noshape_ui::sort_name)
                .cursor_pointer()
                .child(div().flex_1().pl(side(i as usize)).pr(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::bold()).child(label))
                .child(div().size(noshape_ui::md(30.)).flex().items_center().justify_center().children(icon.map(|i| crate::ui::sort_mark(Some(desc), crate::ui::glyph(i, 20., noshape_ui::role::text_primary())))))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let (c, d) = this.ui.regen_sort;
                    // Time starts slowest first; # and the name ascending.
                    this.ui.regen_sort = if c == i { (i, !d) } else { (i, i == 2) };
                    cx.notify();
                }))
        };
        let body: Vec<AnyElement> = rows
            .into_iter()
            .enumerate()
            .map(|(k, (n, f, t, failed))| {
                let id = f.id;
                let cell = |i: usize| div().w(px(cols[i] + 1.)).h_full().flex().items_center().pl(side(i)).pr(noshape_ui::spaced(6.)).border_r_1().border_color(edge(i));
                let bar = if total > 0.0 { t / total * cols[2] } else { 0.0 };
                h_flex()
                    .id(SharedString::from(format!("rt-{id}")))
                    .h(noshape_ui::sm(25.6))
                    .text_size(noshape_ui::text_step(12.))
                    .when(k % 2 == 0, |d| d.bg(noshape_ui::role::surface_stripe()))
                    .map(|d| noshape_ui::table_row(d, k == 0))
                    .child(cell(0).child(n.to_string()))
                    .child(
                        cell(1)
                            .pl(noshape_ui::spaced(5.))
                            .gap(noshape_ui::between(10.))
                            .when(failed, |d| d.text_color(noshape_ui::role::danger_text()))
                            .child(div().flex_none().opacity(noshape_ui::whole(0.8)).child(crate::assets::icon(&feature_icon(&f.type_id), 16., cx)))
                            .child(div().flex_1().min_w_0().truncate().child(crate::ui::user_text(f.name.clone()))),
                    )
                    .child(cell(2).relative().child(crate::ui::regen_time_text(t)).child(div().absolute().left_0().bottom_0().h(noshape_ui::spaced(5.)).w(px(bar)).bg(noshape_ui::role::accent_fill())))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        // Hovering a row highlights the feature's geometry.
                        this.ui.list_hover = h.then_some(id);
                        this.refresh_scene(false, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        let panel = v_flex()
            .id("regen-times")
            .debug_selector(|| "regen-times".into())
            .min_h_0()
            .occlude()
            .w(noshape_ui::text_width(351.))
            .bg(noshape_ui::role::surface_panel())
            .border_l_1()
            .border_color(noshape_ui::role::part_studio_regen_line())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::form_header()
                    .child(noshape_ui::form_title(div()).pl(noshape_ui::spaced(1.)).text_size(noshape_ui::text_step(14.)).child("Regeneration times"))
                    .child(
                        div()
                            .id("rt-close")
                            .map(|d| noshape_ui::cancel_box(d, false))
                            .cursor_pointer()
                            .opacity(noshape_ui::whole(0.5))
                            .child(noshape_ui::cancel_sign(crate::ui::glyph("close", 16., noshape_ui::role::text_strong())))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.show_regen_times = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(h_flex().flex_none().mx(inset).h(noshape_ui::md(35.)).bg(noshape_ui::table_head(noshape_ui::role::surface_quiet())).child(head(0, "#", cx)).child(head(1, "Feature name", cx)).child(head(2, "Time", cx)).map(|d| noshape_ui::line_across(d, line)))
            .child(div().id("rt-rows").mx(inset).max_h(noshape_ui::text_line(640.)).overflow_y_scroll().children(body))
            .child(
                h_flex()
                    .flex_none()
                    .h(noshape_ui::md(31.))
                    .px(px(noshape_ui::text_side(6.)))
                    .bg(noshape_ui::role::surface_well())
                    .map(noshape_ui::page_foot)
                    .text_size(noshape_ui::text_step(11.))
                    .child("Total regen time: ")
                    .child(div().font_weight(noshape_ui::bold()).child(crate::ui::regen_time_text(total))),
            );
        noshape_ui::form_ended(panel, -1., 3.).into_any_element()
    }

    // ------------------------------------------------------------ select ▸

    /// Select ▸ / Create selection: add entities related to `seed` to the
    /// active dialog field (filtered) or the selection.
    /// Select ▸ on a sketch curve: the curves of its sketch joined to it end
    /// to end (loop/chain), or only through tangent joints.
    fn sketch_related(&self, seed: &Reference, c: noshape_model::select::Criterion) -> Vec<Reference> {
        use noshape_model::select::Criterion;
        // A region: the face-type items keep it; holes, fillets and loops find
        // nothing in a sketch (live).
        if let Reference::SketchRegion { .. } = seed {
            return match c {
                Criterion::Protrusion | Criterion::Pocket | Criterion::TangentFaces | Criterion::BoundedFaces => vec![seed.clone()],
                _ => Vec::new(),
            };
        }
        let Reference::SketchEntity { sketch, entity } = seed else { return Vec::new() };
        let Some(sd) = self.display.sketches.iter().find(|s| s.feature == *sketch) else { return Vec::new() };
        let p3 = |p: &[f32; 3]| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
        let curves: Vec<(u32, Vec<glam::DVec3>)> = sd.curves.iter().map(|c| (c.entity, c.points.iter().map(p3).collect())).filter(|(_, pl): &(u32, Vec<glam::DVec3>)| pl.len() >= 2).collect();
        let Some(start) = curves.iter().position(|(e, _)| e == entity) else { return Vec::new() };
        // Straight: direction and length; curved: the radius through three points.
        let shape = |pl: &[glam::DVec3]| -> (Option<glam::DVec3>, f64) {
            let (a, b) = (pl[0], pl[pl.len() - 1]);
            let mid = pl[pl.len() / 2];
            let straight = pl.iter().all(|p| (*p - a).cross((b - a).normalize_or_zero()).length() < 1e-9 + 1e-6 * a.distance(b));
            if straight && a.distance(b) > 0.0 {
                return (Some((b - a).normalize()), a.distance(b));
            }
            // Circumradius of first, middle and a quarter point.
            let q = pl[pl.len() / 4];
            let (x, y) = (q - a, mid - a);
            let cr = x.cross(y);
            let r = if cr.length_squared() > 0.0 { (x.length() * y.length() * (x - y).length()) / (2.0 * cr.length()) } else { 0.0 };
            (None, r)
        };
        let (dir0, size0) = shape(&curves[start].1);
        let same = |s: f64| (s - size0).abs() <= 1e-7_f64.max(size0 * 1e-4);
        match c {
            Criterion::EqualRadius => {
                return curves.iter().filter(|(_, pl)| {
                    let (d, s) = shape(pl);
                    d.is_some() == dir0.is_some() && same(s)
                }).map(|(e, _)| Reference::SketchEntity { sketch: *sketch, entity: *e }).collect();
            }
            Criterion::ParallelEdges => {
                let Some(d0) = dir0 else { return Vec::new() };
                return curves.iter().filter(|(_, pl)| shape(pl).0.is_some_and(|d| d.dot(d0).abs() > 0.9998)).map(|(e, _)| Reference::SketchEntity { sketch: *sketch, entity: *e }).collect();
            }
            _ => {}
        }
        let tol = 1e-7;
        let tangent_only = c == Criterion::TangentEdges;
        let tol_g = noshape_model::analysis::ContinuityTolerances { g1_deg: 1.0, ..Default::default() };
        let mut seen = vec![false; curves.len()];
        seen[start] = true;
        let mut queue = vec![start];
        while let Some(i) = queue.pop() {
            let pl = &curves[i].1;
            for end in [pl[0], pl[pl.len() - 1]] {
                for (j, (_, other)) in curves.iter().enumerate() {
                    if seen[j] {
                        continue;
                    }
                    let joined = other[0].distance(end) < tol || other[other.len() - 1].distance(end) < tol;
                    if !joined {
                        continue;
                    }
                    if tangent_only {
                        let joint = noshape_model::analysis::curve_connections(&[pl.clone(), other.clone()], &tol_g);
                        if !joint.iter().any(|(p, k)| p.distance(end) < tol && *k >= noshape_model::analysis::Continuity::G1) {
                            continue;
                        }
                    }
                    seen[j] = true;
                    queue.push(j);
                }
            }
        }
        curves.iter().zip(seen).filter(|(_, s)| *s).map(|((e, _), _)| Reference::SketchEntity { sketch: *sketch, entity: *e }).collect()
    }

    /// Entities related to `seed` (a part face/edge or a sketch region/curve).
    pub(super) fn related(&self, seed: &Reference, c: noshape_model::select::Criterion) -> Vec<Reference> {
        let Some(ctx) = &self.context else { return Vec::new() };
        match seed {
            Reference::SketchEntity { .. } | Reference::SketchRegion { .. } => self.sketch_related(seed, c),
            _ => noshape_model::select::select_related(ctx, seed, c),
        }
    }

    pub(super) fn select_related(&mut self, seed: &Reference, c: noshape_model::select::Criterion, cx: &mut Context<Self>) {
        let Some(ctx) = self.context.clone() else { return };
        let found = match seed {
            // The other selected faces and edges bound the region; they stay
            // selected (live: face + edge stays 2 when nothing closes).
            Reference::Face(_) if c == noshape_model::select::Criterion::BoundedFaces => {
                let boundary: Vec<Reference> = self.selection.iter().filter(|r| *r != seed).cloned().collect();
                let mut found = noshape_model::select::select_bounded(&ctx, seed, &boundary);
                for r in boundary {
                    if !found.contains(&r) {
                        found.push(r);
                    }
                }
                found
            }
            _ => self.related(seed, c),
        };
        if let Some(e) = &self.edit {
            let dialog = e.dialog.clone();
            let Some((_, filter, _)) = dialog.read(cx).active_filter() else { return };
            let current = dialog.read(cx).selected_refs();
            dialog.update(cx, |d, cx| {
                // The active field takes the keyboard back (live sel27-fillet-field-select-menu s8).
                d.keyboard_left = false;
                for r in found {
                    let kind = match r {
                        Reference::Edge(_) => PickKind::Edge,
                        Reference::SketchEntity { .. } => PickKind::SketchCurve,
                        _ => PickKind::Face,
                    };
                    if kind_matches(kind, &r, filter) && !current.contains(&r) {
                        d.add_pick(r, cx);
                    }
                }
            });
        } else {
            // Each item replaces the selection with what it finds; nothing
            // found clears it (live).
            self.selection = found;
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ hide / show

    /// Y: hide what is selected, whatever is under the pointer (live hm0101-ysel), else what is under it. With a feature
    /// open, what its active field holds first (live hm0101-ex2y: an Extrude's sketch); a row under the pointer then
    /// doesn't count (live hm0101-sk1menu, hm0101-ex2yb), but for a default plane's or the Origin's in a sketch (hm0101-yrows).
    pub(super) fn hide_hovered_or_selected(&mut self, cx: &mut Context<Self>) {
        let chosen = match (&self.edit, &self.sketch) {
            (Some(e), None) => e.dialog.read(cx).active_refs(),
            _ => Vec::new(),
        };
        if !chosen.is_empty() {
            self.set_visibility(&chosen, true, cx);
            return;
        }
        let selected: Vec<Reference> = self.selection.iter().cloned().chain(self.selected_features.iter().map(|f| Reference::Feature(*f))).collect();
        let default_row = matches!(self.hover, Some(Reference::Plane(_) | Reference::Origin));
        let row_beside_a_dialog = self.edit.is_some() && self.hover.is_some() && self.hover == self.ui.row_hover && !(self.sketch.is_some() && default_row);
        let pointed = self.hover.clone().filter(|h| !row_beside_a_dialog && !self.selection.contains(h));
        let targets = match pointed {
            Some(h) if self.edit.is_some() || selected.is_empty() => vec![h],
            _ => selected,
        };
        if targets.is_empty() {
            return;
        }
        self.set_visibility(&targets, true, cx);
        self.selection.clear();
        self.selected_features.clear();
        // What is under the pointer and still shown stays lit (live hm0101-ysel: Part 2's row).
        let body = self.hover.as_ref().and_then(|h| self.body_of(h));
        if targets.iter().any(|t| Some(t) == self.hover.as_ref() || (body.is_some() && self.body_of(t) == body)) {
            self.hover = None;
        }
        cx.notify();
    }

    /// Hide or show parts, sketches, planes and default geometry. With a sketch or feature open it is a step of its
    /// dialog, stored or cancelled with it (live hm1229-var-insketch and hm1230-hideopen-ex1 for P, hm1230-hideopen-sk1 for
    /// Hide other sketches, -sk2 for a plane's Hide, hm0101-parteye-other for a part's eye, hm0101-sketch-y for Y).
    pub(super) fn set_visibility(&mut self, targets: &[Reference], hidden: bool, cx: &mut Context<Self>) {
        self.set_visibility_as(targets, hidden, Undo::Yes, cx);
    }

    fn set_visibility_as(&mut self, targets: &[Reference], hidden: bool, undo: Undo, cx: &mut Context<Self>) {
        // A feature that made parts hides its parts; sketches, planes and
        // connectors hide themselves.
        let t = noshape_ops::studio::visibility_targets(targets, |f| self.display.bodies.iter().filter(|b| b.id.feature == f).map(|b| b.id.clone()).collect(), |r| self.body_of(r));
        if t.is_empty() {
            return;
        }
        let was = self.sketch_hidden_here();
        let itself = self.sketch.as_ref().is_some_and(|ed| t.features.contains(&ed.feature));
        if self.edit.is_some() && !self.doc.read(cx).session.read_only() {
            let now = if itself { hidden } else { was };
            let used_was = self.ui.edit_hidden.clone();
            let mut used_now = used_was.clone();
            match hidden {
                true => used_now.extend(t.features.iter().copied().filter(|f| self.shown_by_edit(*f, cx))),
                false => used_now.retain(|f| !t.features.contains(f)),
            }
            let change = self.doc.update(cx, |doc, cx| {
                cx.emit(crate::doc_model::DocEvent::TabChanged(self.tab));
                doc.session.draft_visibility(self.tab, &t, hidden)
            });
            if change.is_none() && was == now && used_was == used_now {
                return;
            }
            let (before, after) = change.unzip();
            let after = SketchShows { stored: after, sketch_hidden: now, used_hidden: used_now };
            if let Some(e) = &mut self.edit {
                e.history.visibility_step(&e.dialog.read(cx).feature, SketchShows { stored: before, sketch_hidden: was, used_hidden: used_was }, after.clone());
            }
            self.show_drafted(&after, cx);
            cx.notify();
            return;
        }
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio_as(self.tab, noshape_ops::studio::visibility_description(hidden), undo, cx, |ps| noshape_ops::studio::set_visibility(ps, &t, hidden));
        });
        // Hidden parts leave the selection (live hide-two-parts-selected: none selected after Hide).
        if hidden {
            let kept: Vec<bool> = self.selection.iter().map(|r| self.body_of(r).is_none_or(|b| !t.bodies.contains(&b))).collect();
            let mut keep = kept.into_iter();
            self.selection.retain(|_| keep.next().unwrap_or(true));
        }
        let (feats, defaults, bodies) = (&t.features, &t.defaults, &t.bodies);
        // Default geometry is shown from the regeneration's display, which a
        // visibility change doesn't regenerate: update it here (it stayed
        // drawn after Hide, user bug v0.4.0). Parts too, in the next frame rather than the regeneration's (live2
        // ps-feel2-1118: Y dims the row at 73 ms, the part gone at 436; ours waited for it: 269 / 669 ms).
        if !defaults.is_empty() || !feats.is_empty() || !bodies.is_empty() {
            // A FeatureScript feature's plane is drawn while both it and its feature are shown (live 11-02).
            let (own, hidden_features): (Vec<Reference>, Vec<FeatureId>) = self.studio(cx).map(|s| (s.hidden_defaults.clone(), s.features.iter().filter(|f| f.hidden).map(|f| f.id).collect())).unwrap_or_default();
            let display = std::sync::Arc::make_mut(&mut self.display);
            for p in &mut display.planes {
                if let Reference::ConstructionPlane { feature, .. } = &p.reference {
                    p.hidden = own.contains(&p.reference) || hidden_features.contains(feature);
                } else if defaults.contains(&p.reference) || matches!(&p.reference, Reference::FeaturePlane(f) if feats.contains(f)) {
                    p.hidden = hidden;
                }
            }
            for sk in &mut display.sketches {
                if feats.contains(&sk.feature) {
                    sk.hidden = hidden;
                }
            }
            for b in &mut display.bodies {
                if bodies.contains(&b.id) {
                    b.hidden = hidden;
                }
            }
            if defaults.contains(&Reference::Origin) {
                display.show_origin = !hidden;
            }
            // Planes and the origin are baked into the built scene.
            self.rebuild_scene(cx);
        }
    }

    /// The parts, planes and sketches of `v` drawn as the studio has them, without a regeneration.
    pub(super) fn show_drafted(&mut self, v: &SketchShows, cx: &mut Context<Self>) {
        if let Some(ed) = &mut self.sketch {
            ed.hidden_here = v.sketch_hidden;
        }
        self.ui.edit_hidden = v.used_hidden.clone();
        let ids: Vec<FeatureId> = v.stored.iter().flat_map(|s| s.features()).collect();
        let sketches: Vec<(FeatureId, bool)> = self.studio(cx).map(|s| ids.iter().filter_map(|id| s.feature(*id)).map(|f| (f.id, self.feature_hidden(f, cx))).collect()).unwrap_or_default();
        let Some((own, features)) = self.studio(cx).map(|s| (s.hidden_defaults.clone(), s.features.iter().filter(|f| f.hidden).map(|f| f.id).collect::<Vec<_>>())) else { return };
        let parts: Vec<(noshape_model::BodyId, bool)> = self.studio(cx).map(|s| v.stored.iter().flat_map(|v| v.bodies()).map(|b| (b.clone(), s.part_properties.get(b).is_some_and(|p| p.hidden))).collect()).unwrap_or_default();
        let display = std::sync::Arc::make_mut(&mut self.display);
        for b in &mut display.bodies {
            if let Some((_, hidden)) = parts.iter().find(|(id, _)| *id == b.id) {
                b.hidden = *hidden;
            }
        }
        for p in &mut display.planes {
            p.hidden = own.contains(&p.reference)
                || matches!(&p.reference, Reference::FeaturePlane(f) | Reference::ConstructionPlane { feature: f, .. } if features.contains(f));
        }
        for sk in &mut display.sketches {
            if let Some((_, hidden)) = sketches.iter().find(|(f, _)| *f == sk.feature) {
                sk.hidden = *hidden;
            }
        }
        self.rebuild_scene(cx);
    }

    /// Shift+Y: show hidden selected items, otherwise every hidden part.
    pub(super) fn show_hidden(&mut self, cx: &mut Context<Self>) {
        let mut targets: Vec<Reference> = self.selection.clone();
        targets.extend(self.selected_features.iter().map(|f| Reference::Feature(*f)));
        if targets.is_empty() {
            // Live ("spec: psui part-studio.md 2.16 / 2.17"): with nothing
            // selected only the hidden parts under the pointer come back;
            // over empty graphics or the lists Shift+Y does nothing.
            let under: Vec<Reference> = self.hidden_bodies_under_pointer(cx).into_iter().map(Reference::Body).collect();
            if !under.is_empty() {
                self.set_visibility(&under, false, cx);
            }
        } else {
            // A step for Undo also when they are all shown (live hm0101-ysel).
            self.set_visibility_as(&targets, false, Undo::EvenUnchanged, cx);
            // Live shortcuts-ps-1118: Shift+Y on a selected visible part clears the selection.
            self.selection.clear();
        }
    }

    /// Hidden parts whose meshes the pointer's ray meets.
    fn hidden_bodies_under_pointer(&self, cx: &App) -> Vec<BodyId> {
        let vp = self.viewport.read(cx);
        let Some(p) = self.ui.pointer.filter(|_| vp.pointer_inside()) else { return Vec::new() };
        let (o, d) = vp.ray(p);
        let v = |m: &noshape_model::display::MeshBuffers, i: u32| glam::DVec3::from(glam::Vec3::from(m.positions[i as usize]));
        self.display
            .bodies
            .iter()
            .filter(|b| b.hidden)
            .filter(|b| b.mesh.indices.as_chunks::<3>().0.iter().any(|t| noshape_scene::camera_ops::ray_triangle(o, d, v(&b.mesh, t[0]), v(&b.mesh, t[1]), v(&b.mesh, t[2])).is_some()))
            .map(|b| b.id.clone())
            .collect()
    }

    /// Context menu "Show all": parts, sketches, planes and default geometry.
    pub(super) fn show_everything(&mut self, cx: &mut Context<Self>) {
        if self.edit.is_some() {
            let hidden: Vec<Reference> = self.studio(cx).map_or_else(Vec::new, |s| {
                let parts = s.part_properties.iter().filter(|(_, p)| p.hidden).map(|(b, _)| Reference::Body(b.clone()));
                let features = s.features.iter().filter(|f| f.hidden || self.feature_hidden(f, cx)).map(|f| Reference::Feature(f.id));
                parts.chain(features).chain(s.hidden_defaults.iter().cloned()).collect()
            });
            self.opts.show_planes = true;
            self.opts.show_sketches = true;
            self.set_visibility(&hidden, false, cx);
            self.rebuild_scene(cx);
            cx.notify();
            return;
        }
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, noshape_ops::studio::SHOW_ALL_DESCRIPTION, cx, noshape_ops::studio::show_all);
        });
        let display = std::sync::Arc::make_mut(&mut self.display);
        for p in &mut display.planes {
            if matches!(p.reference, Reference::Plane(_)) {
                p.hidden = false;
            }
        }
        display.show_origin = true;
        self.opts.show_planes = true;
        self.opts.show_sketches = true;
        self.rebuild_scene(cx);
        cx.notify();
    }

    /// The empty-space menu's Show all parts: the hidden parts shown, sketches and planes left hidden.
    pub(super) fn show_all_parts(&mut self, cx: &mut Context<Self>) {
        let hidden: Vec<Reference> = self.display.bodies.iter().filter(|b| b.hidden).map(|b| Reference::Body(b.id.clone())).collect();
        if !hidden.is_empty() {
            self.set_visibility(&hidden, false, cx);
        }
    }

    /// Shift+P: hide all construction geometry (planes, sketches).
    pub(super) fn hide_construction(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Live 1863: in the Part Studio Shift+P hides the origin, the planes and the sketches, one undo step per
        // press (not a toggle; Ctrl+Z brings back what that press hid).
        if self.sketch.is_none() {
            let mut targets: Vec<Reference> = self.display.planes.iter().map(|p| p.reference.clone()).collect();
            targets.push(Reference::Origin);
            targets.extend(self.display.sketches.iter().map(|s| Reference::Feature(s.feature)));
            self.set_visibility(&targets, true, cx);
            return;
        }
        let any_shown = self.opts.show_planes || self.opts.show_sketches;
        self.opts.show_planes = !any_shown;
        self.opts.show_sketches = !any_shown;
        let d = self.display.clone();
        self.apply_display(d, window, cx);
    }

    // ------------------------------------------------------------ isolate

    /// Parts targeted by Isolate / Make transparent: hovered or selected.
    fn isolate_targets(&self) -> Vec<BodyId> {
        let mut out: Vec<BodyId> = Vec::new();
        let hovered = self.hover.as_ref().and_then(|h| self.body_of(h));
        let from_sel = self.selection.iter().filter_map(|r| self.body_of(r));
        for b in hovered.into_iter().chain(from_sel) {
            if !out.contains(&b) {
                out.push(b);
            }
        }
        out
    }

    /// Shift+I / Shift+T (cumulative while active, like Onshape).
    pub(super) fn isolate(&mut self, mode: IsolateMode, window: &mut Window, cx: &mut Context<Self>) {
        let targets = self.isolate_targets();
        // Live 10-27: Shift+I over a faded part (it takes no hover) does
        // nothing; nor does it with no part at all (ui-parity shortcut-shift-t).
        if targets.is_empty() {
            return;
        }
        // A new panel's checkboxes start without the keyboard (live chk21-isolate s4).
        self.ui.panel_check_focus = None;
        match &mut self.ui.isolate {
            Some(iso) if iso.mode == mode => {
                for t in targets {
                    if !iso.bodies.contains(&t) {
                        iso.bodies.push(t);
                    }
                }
            }
            _ => {
                let opacity = if mode == IsolateMode::Isolate { crate::isolate_ui::remembered_knob(false, cx) } else { self.remembered_transparency(mode) };
                self.ui.isolate = Some(Isolation { mode, bodies: targets, opacity, show_internal: false, select_transparent: false, expand: 0 })
            }
        }
        // Isolating or making transparent the selected parts clears the selection (live 10-27; Make transparent:
        // shortcuts-ps-1118, Shift+T with Part 1 selected).
        self.selection.clear();
        let d = self.display.clone();
        self.apply_display(d, window, cx);
    }

    pub(super) fn exit_isolate(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(iso) = self.ui.isolate.take() else { return false };
        if iso.mode == IsolateMode::Isolate {
            crate::isolate_ui::remember_knob(iso.show_internal, iso.opacity, true, cx);
        } else {
            self.remember_transparency(iso.mode, iso.opacity);
        }
        let d = self.display.clone();
        self.apply_display(d, window, cx);
        true
    }

    /// Live keys-1118: each dialog's Transparency slider opens where the user last left it (across reloads; Isolate's
    /// and Make transparent's apart), as a remembered setting.
    fn transparency_key(mode: IsolateMode) -> &'static str {
        match mode {
            IsolateMode::Isolate => "view:isolate",
            IsolateMode::Transparent => "view:makeTransparent",
        }
    }

    fn remembered_transparency(&self, mode: IsolateMode) -> f32 {
        let key = Self::transparency_key(mode);
        let saved = self.ui.remembered.get(key).cloned().unwrap_or_else(|| crate::feature_settings::get(key));
        match saved.get("").and_then(|g| g.get("transparency")) {
            Some(noshape_model::params::ParamValue::Text(t)) => t.parse::<f32>().ok().filter(|f| (0.0..=1.0).contains(f)).unwrap_or(0.0),
            _ => 0.0,
        }
    }

    fn remember_transparency(&mut self, mode: IsolateMode, opacity: f32) {
        if self.remembered_transparency(mode) == opacity {
            return;
        }
        let key = Self::transparency_key(mode);
        let mut groups = crate::feature_settings::Groups::new();
        groups.entry(String::new()).or_default().insert("transparency".to_string(), noshape_model::params::ParamValue::Text(opacity.to_string()));
        self.ui.remembered.insert(key.to_string(), groups.clone());
        crate::feature_settings::put(key, &groups);
    }

    /// Display to build the scene from: the regenerated display with
    /// isolate/transparency applied to part colors.
    /// Parts made transparent by Isolate / Make transparent, with the
    /// "Expand: distance" neighbours (`camera_ops::expand_by_distance`).
    pub(super) fn isolation_transparent(&self) -> HashSet<BodyId> {
        let Some(iso) = &self.ui.isolate else { return HashSet::new() };
        let mut chosen: Vec<BodyId> = iso.bodies.clone();
        if iso.expand > 0
            && let Some(model) = self.zoom_fit_bounds()
        {
            let seeds: Vec<_> = iso.bodies.iter().filter_map(|b| self.display.body(b).and_then(|b| b.bounds)).collect();
            let others: Vec<_> = self.display.bodies.iter().filter(|b| !chosen.contains(&b.id)).filter_map(|b| Some((b.id.clone(), b.bounds?))).collect();
            chosen.extend(noshape_scene::camera_ops::expand_by_distance(model, &seeds, &others, iso.expand));
        }
        self.display
            .bodies
            .iter()
            .filter(|b| match iso.mode {
                IsolateMode::Isolate => !chosen.contains(&b.id),
                IsolateMode::Transparent => chosen.contains(&b.id),
            })
            .map(|b| b.id.clone())
            .collect()
    }

    /// The regeneration of the model before feature `index`, to run off the UI thread (`None` once `cancel` stopped it).
    fn model_before(&self, index: usize, cancel: noshape_model::regen::RegenCancel, cx: &App) -> Option<impl FnOnce() -> Option<ModelBefore> + Send + use<>> {
        let (studio, _) = self.effective_studio(cx)?;
        let units = self.doc.read(cx).session.doc.settings.units;
        let config = self.current_config(&studio);
        let doc_vars = noshape_model::variables::element_variables(&self.doc.read(cx).session.doc, self.tab);
        let derived: Arc<dyn noshape_model::regen::derived::DerivedProvider> = self.doc.read(cx).derived_provider();
        let custom: Arc<dyn noshape_model::custom::CustomFeatureProvider> = self.doc.read(cx).custom_features_lazy();
        let (regen, seed) = (self.regen.clone(), self.regen_seed.clone());
        Some(move || {
            let regen = super::regenerator_for(&regen, true, Some(&cancel), &seed)?;
            let opts = noshape_model::regen::RegenOptions { upto: Some(index), document_variables: doc_vars, preview_meshes: true, derived: Some(derived), custom_features: Some(custom), cancel: Some(cancel), ..Default::default() };
            let mut held = regen.lock();
            let r = held.regenerate(&studio, &config, &units, &opts);
            let finer = FinerPass::after(&r, &held, studio, config, units, opts);
            (!r.cancelled).then_some((r.display, r.context, finer))
        })
    }

    /// Regenerate the model before the edited feature (preview slider).
    pub(super) fn schedule_preview_before(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Needed for the preview slider and for drag handles on geometry the
        // feature consumes (fillet edges, shell faces).
        // Also for every open feature: bodies the feature creates are drawn
        // as Onshape's see-through preview (display_for_scene).
        if self.edit.is_none() {
            super::drop_off_thread(self.ui.preview_before.take(), cx);
            return;
        }
        let Some(index) = self.edit.as_ref().map(|e| e.index) else { return };
        self.ui.preview_cancel.abort();
        self.ui.preview_cancel = Default::default();
        let Some(before) = self.model_before(index, self.ui.preview_cancel.clone(), cx) else { return };
        self.ui.preview_task = Some(cx.spawn_in(window, async move |this, cx| {
            let made = cx.background_spawn(async move { before() }).await;
            let Some((display, context, finer)) = made else { return };
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                super::drop_off_thread((this.ui.before_context.replace(context), this.ui.preview_before.replace(Arc::new(display))), cx);
                // Changes made before the model was ready get std's editing logic now.
                if let Some(dialog) = this.edit.as_ref().map(|e| e.dialog.clone())
                    && noshape_model::custom::std_feature::has_editing_logic(&dialog.read(cx).feature.type_id)
                {
                    this.std_edit_logic(&dialog, window, cx);
                }
                // Chips of parts the feature consumes get their names now.
                if let Some(dialog) = this.edit.as_ref().map(|e| e.dialog.clone()) {
                    let labeler = this.labeler(cx);
                    dialog.update(cx, |d, cx| d.set_labeler(labeler, cx));
                }
                let d = this.display.clone();
                this.apply_display_async(d, window, cx);
            });
            let fine = match finer {
                Some(f) => cx.background_spawn(async move { f.run() }).await,
                None => None,
            };
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                this.ui.preview_task = None;
                let Some(fine) = fine else { return };
                super::drop_off_thread(this.ui.preview_before.replace(Arc::new(fine)), cx);
                let d = this.display.clone();
                this.apply_display_async(d, window, cx);
            });
        }));
    }

    /// Remove / Intersect previews: regenerate the open feature as New to get
    /// its tool body (shown see-through by `display_for_scene`).
    pub(super) fn schedule_tool_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Also a failing Add: its tool shows red (live qa5 BOOL4: "No merge
        // scope selected." with the title and the preview red).
        let tool_op = self.edit.as_ref().is_some_and(|e| {
            let f = &e.dialog.read(cx).feature;
            let failing = self.display.feature_state(f.id).is_some_and(|s| s.status == FeatureStatus::Error);
            // Live: an Add shows its tool too, over the untouched part.
            let _ = failing;
            matches!(f.type_id.as_str(), "extrude" | "revolve" | "sweep" | "loft") && matches!(f.params.enum_("operationType"), "ADD" | "REMOVE" | "INTERSECT")
        });
        if !tool_op {
            super::drop_off_thread(self.ui.preview_tool.take(), cx);
            self.ui.preview_tool_task = None;
            self.show_tool_miss(false, cx);
            return;
        }
        let Some((mut studio, upto)) = self.effective_studio(cx) else { return };
        let Some(index) = self.edit.as_ref().map(|e| e.index) else { return };
        let Some(fid) = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id) else { return };
        let adds = self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.params.enum_("operationType") == "ADD");
        if let Some(f) = studio.features.get_mut(index) {
            f.params.set("operationType", noshape_model::params::ParamValue::Enum("NEW".into()));
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let config = self.current_config(&studio);
        let doc_vars = noshape_model::variables::element_variables(&self.doc.read(cx).session.doc, self.tab);
        let derived: Arc<dyn noshape_model::regen::derived::DerivedProvider> = self.doc.read(cx).derived_provider();
        let custom: Arc<dyn noshape_model::custom::CustomFeatureProvider> = self.doc.read(cx).custom_features_lazy();
        let (regen, seed) = (self.regen.clone(), self.regen_seed.clone());
        self.ui.preview_tool_cancel.abort();
        self.ui.preview_tool_cancel = Default::default();
        let cancel = self.ui.preview_tool_cancel.clone();
        self.ui.preview_tool_task = Some(cx.spawn_in(window, async move |this, cx| {
            let made = cx
                .background_spawn(async move {
                    let regen = super::regenerator_for(&regen, true, Some(&cancel), &seed)?;
                    let opts = noshape_model::regen::RegenOptions { upto, document_variables: doc_vars, preview_meshes: true, derived: Some(derived), custom_features: Some(custom), cancel: Some(cancel), ..Default::default() };
                    let mut held = regen.lock();
                    let r = held.regenerate(&studio, &config, &units, &opts);
                    let finer = FinerPass::after(&r, &held, studio, config, units, opts);
                    (!r.cancelled).then_some((r.display, finer))
                })
                .await;
            let Some((display, finer)) = made else { return };
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                super::drop_off_thread(this.ui.preview_tool.replace((Arc::new(display), fid)), cx);
                this.ui.preview_tool_adds = adds;
                // "Selected tools and targets do not intersect." is a Remove note; a failing Add only shows its tool red
                // (BOOL4b); an Intersect leaving the parts as they were holds them whole (live sw210-intersect, no note).
                let removes = this.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.params.enum_("operationType") == "REMOVE");
                let missed = removes && this.tool_missed();
                this.show_tool_miss(missed, cx);
                let d = this.display.clone();
                this.apply_display(d, window, cx);
            });
            let fine = match finer {
                Some(f) => cx.background_spawn(async move { f.run() }).await,
                None => None,
            };
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                this.ui.preview_tool_task = None;
                let Some(fine) = fine else { return };
                super::drop_off_thread(this.ui.preview_tool.replace((Arc::new(fine), fid)), cx);
                let d = this.display.clone();
                this.apply_display_async(d, window, cx);
            });
        }));
    }

    /// The previewed tool fails: it misses every part, or its feature fails (drawn dark red, its region outlined).
    pub(super) fn tool_failed(&self) -> bool {
        let Some((_, fid)) = &self.ui.preview_tool else { return false };
        self.tool_missed() || self.display.features.iter().any(|f| f.id == *fid && f.status == noshape_model::display::FeatureStatus::Error)
    }

    /// A Remove whose tool reaches no part: every part comes out
    /// of the feature exactly as it went in, and the feature didn't fail (an
    /// empty merge scope is "No merge scope selected.", no bubble: qa
    /// BOOL4B-BUBBLE, live 1592).
    pub(super) fn tool_missed(&self) -> bool {
        let (Some((preview, fid)), Some(before)) = (&self.ui.preview_tool, &self.ui.preview_before) else { return false };
        // The preview runs the feature as New, so the feature's own error is the studio's (live errors-1123 remove-miss).
        let failed = |d: &StudioDisplay| d.feature_state(*fid).is_some_and(|s| s.status == FeatureStatus::Error);
        if failed(preview) || failed(&self.display) {
            return false;
        }
        !before.bodies.is_empty()
            && before.bodies.len() == self.display.bodies.len()
            && before.bodies.iter().zip(&self.display.bodies).all(|(a, b)| a.id == b.id && a.bounds == b.bounds && a.face_refs.len() == b.face_refs.len() && a.mesh.positions.len() == b.mesh.positions.len())
    }

    /// Live (part-studio/234): the blue info toast while the tool misses.
    fn show_tool_miss(&mut self, missed: bool, cx: &mut Context<Self>) {
        let shown = self.message.as_ref().is_some_and(|(_, m)| m == NO_INTERSECTION);
        if missed && !shown {
            self.message = Some((noshape_model::display::FeatureStatus::Info, NO_INTERSECTION.into()));
            cx.notify();
        } else if !missed && shown {
            self.message = None;
            cx.notify();
        }
    }

    /// The open dialog's bodies keep their part's color and lighting in the preview (not a Remove / Intersect tool):
    /// live edit-body-slider-1124 (at slider 1 an edited Extrude's block is its rest shade) and region-tint-1129 (a new
    /// Extrude beside the block is Part 2's gray, lit as a part: sides #868686..#aaaaaa, top #cccfd2 at 0.7).
    pub(super) fn preview_keeps_part_look(&self) -> bool {
        self.edit.is_some() && self.ui.preview_tool.is_none()
    }

    pub(super) fn preview_body_ids(&self) -> Vec<noshape_model::BodyId> {
        let (Some(_), Some(before)) = (&self.edit, &self.ui.preview_before) else { return Vec::new() };
        let old: std::collections::HashSet<&noshape_model::BodyId> = before.bodies.iter().map(|b| &b.id).collect();
        if let Some((tool, _)) = &self.ui.preview_tool {
            // A failing tool is matte as well (live errors-1123: no highlight; at 0.9 its sides (123,66,70), live (130,62,67)).
            if !self.preview_tool_blended() && !self.tool_failed() {
                return Vec::new();
            }
            return tool.bodies.iter().filter(|b| !old.contains(&b.id)).map(|b| b.id.clone()).collect();
        }
        if !self.ui.preview_tone {
            return Vec::new();
        }
        self.display.bodies.iter().filter(|b| !old.contains(&b.id)).map(|b| b.id.clone()).collect()
    }

    /// The tool bodies drawn over the parts without edges ([`Self::display_for_scene_inner`]), which have no line down
    /// their round sides either (live ticket-hole-miss-14: the red goes to the ground's colour within a pixel).
    pub(super) fn cutting_tool_ids(&self) -> Vec<noshape_model::BodyId> {
        let (Some(_), Some((tool, _)), Some(before)) = (&self.edit, &self.ui.preview_tool, &self.ui.preview_before) else { return Vec::new() };
        if self.ui.preview_tool_adds && !self.tool_failed() {
            return Vec::new();
        }
        let drawn = |id: &noshape_model::BodyId| before.bodies.iter().chain(&self.display.bodies).any(|b| b.id == *id);
        tool.bodies.iter().filter(|b| !drawn(&b.id)).map(|b| b.id.clone()).collect()
    }

    /// A Transform's ghost (its old place) shows its selection only as the part's orange band, no amber tint (live
    /// manip-feel-1118 m6).
    pub(super) fn ghost_outline_only(&self, scene: &mut noshape_render::Scene, built: &crate::scene_builder::BuiltScene, selection: &[Reference]) {
        use noshape_render::scene::state;
        let Some(before) = &self.ui.preview_before else { return };
        let mut any = false;
        // (The moved copy is display-only: a face's pick ids are the ghost's. A selected part marks the moved copy's
        // id, not the ghost's: its faces are outlined here, qa FEEL-TRANSFORM-TRIAD-LOOK.)
        for b in before.bodies.iter().filter(|b| self.ui.transform_ghost.contains(&b.id)) {
            let whole = selection.contains(&Reference::Body(b.id.clone()));
            for f in &b.face_refs {
                for &id in built.picks.ids_for(f) {
                    let st = scene.states.get(id as usize).copied().unwrap_or(0);
                    if whole || st & state::SELECTED != 0 {
                        scene.set_state(id, (st & !(state::SELECTED | state::BODY | state::TINT)) | state::OUTLINE | state::BAND);
                        any = true;
                    }
                }
            }
        }
        scene.body_outline |= any;
    }

    /// The parts an open Transform moves away from where they were (no
    /// ghost while they still coincide, or when it copies them).
    pub(super) fn deleted_ghost(&self, cx: &App) -> Vec<BodyId> {
        let (Some(e), Some(before)) = (&self.edit, &self.ui.preview_before) else { return Vec::new() };
        if e.dialog.read(cx).feature.type_id != "deleteBodies" {
            return Vec::new();
        }
        before.bodies.iter().filter(|b| !b.hidden && self.display.body(&b.id).is_none()).map(|b| b.id.clone()).collect()
    }

    pub(super) fn transform_ghost(&self, cx: &App) -> (Vec<BodyId>, Vec<Reference>) {
        let (Some(e), Some(before)) = (&self.edit, &self.ui.preview_before) else { return Default::default() };
        let d = e.dialog.read(cx);
        let p = &d.feature.params;
        if d.feature.type_id != "transform" || p.bool("makeCopy") || p.is("transformType", "COPY") {
            return Default::default();
        }
        let moved = |id: &BodyId| match (before.bodies.iter().find(|b| &b.id == id), self.display.bodies.iter().find(|b| &b.id == id)) {
            (Some(a), Some(b)) => match (a.bounds, b.bounds) {
                (Some((a0, a1)), Some((b0, b1))) => (a0 - b0).length() > 1e-9 || (a1 - b1).length() > 1e-9,
                _ => false,
            },
            _ => false,
        };
        let mut out: Vec<BodyId> = Vec::new();
        for r in p.query("entities") {
            if let Some(b) = self.body_of(r).filter(|b| !out.contains(b) && moved(b)) {
                out.push(b);
            }
        }
        // Live (manip-feel-1122, qa TRANSFORM-ROTATE-EDGE-SENSE): the axis edge picked on the moved part stays lit orange.
        let edges = ["transformAxis", "transformLine", "transformDirection"].iter().flat_map(|k| p.query(k)).filter(|r| matches!(r, Reference::Edge(_))).cloned().collect();
        (out, edges)
    }

    pub(super) fn display_for_scene_inner(&self) -> Arc<StudioDisplay> {
        // Live (part-studio/234-237): a Remove / Intersect shows its tool body
        // see-through: dark red while it doesn't reach the parts (the
        // feature fails), dark gray once it cuts.
        // Live (behaviours "psui (10-26, P1) Feature preview look"): an Add,
        // Remove or Intersect leaves the parts as they were and shows its
        // tool body (the preview blend's model with the feature): an Add's in
        // the preview tone with its edges, a Remove's / Intersect's gray, red
        // while it reaches no part or fails (part-studio/234-237), no edges.
        if let (Some(_), Some((tool, _)), Some(before)) = (&self.edit, &self.ui.preview_tool, &self.ui.preview_before) {
            let old: std::collections::HashSet<&noshape_model::BodyId> = before.bodies.iter().map(|b| &b.id).collect();
            let failed = self.tool_failed();
            let adds = self.ui.preview_tool_adds;
            let c = crate::theme::linear(if failed { crate::theme::view().tool.failed } else { crate::theme::view().tool.fill });
            let mut d = (*self.display).clone();
            // An Add: the parts as they were (the preview blend mixes the tool
            // in). A Remove / Intersect (not blended yet: its tool would hide
            // inside the uncut part) keeps the cut result with its tool see-
            // through over it, red nearly opaque.
            // Live 10-27 (behaviours "psui (10-27) "psui preview look" Extrude
            // Add"): a blended Add's model with the feature is the result
            // itself, the new volume in the part's own colour.
            let blended = adds && !failed;
            if blended {
                return self.display.clone();
            }
            for b in tool.bodies.iter().filter(|b| !old.contains(&b.id)) {
                let mut b = b.clone();
                b.color = [c[0], c[1], c[2], if blended { 1.0 } else if failed { 0.8 } else { 0.6 }];
                if !blended {
                    b.mesh = Arc::new(noshape_model::display::MeshBuffers { edges: Vec::new(), vertices: Vec::new(), ..(*b.mesh).clone() });
                }
                d.bodies.push(b);
            }
            return Arc::new(d);
        }
        // Live (part-studio/445-446): while a Transform moves parts, the
        // originals stay as faded ghosts carrying the selection outline;
        // the moved parts are display-only (scene_options).
        if let Some(before) = &self.ui.preview_before
            && !self.ui.transform_ghost.is_empty()
        {
            // Live (manip-feel-1118 m6, 1122 transform-x-drag): the old place light grey and see-through with no
            // edges, outlined orange while selected (`ghost_outline_only`); the moved part as it is, opaque in its
            // colour with its edges (qa FEEL-TRANSFORM-TRIAD-LOOK; was dark grey and see-through).
            let mut d = (*self.display).clone();
            let grey = noshape_scene::view_look::mark_line(crate::theme::linear(noshape_ui::t().part_studio.ghost), crate::theme::view().part.first);
            for b in before.bodies.iter().filter(|b| self.ui.transform_ghost.contains(&b.id)) {
                let mut b = b.clone();
                b.color = [grey[0], grey[1], grey[2], GHOST_ALPHA];
                let keep: Vec<bool> = b.edge_refs.iter().map(|r| self.ui.transform_ghost_edges.contains(r)).collect();
                let edges = b.mesh.edges.iter().zip(&keep).filter(|(_, k)| **k).map(|(e, _)| e.clone()).collect();
                b.edge_refs = b.edge_refs.iter().zip(&keep).filter(|(_, k)| **k).map(|(r, _)| r.clone()).collect();
                b.mesh = Arc::new(noshape_model::display::MeshBuffers { edges, vertices: Vec::new(), ..(*b.mesh).clone() });
                b.coarser.clear();
                // Its own id, so `display_only` (the moved copy) skips only the copy.
                b.id.index |= GHOST_INDEX_BIT;
                d.bodies.push(b);
            }
            return Arc::new(d);
        }
        // Live dp59-reclick-deselect "two": a deleted part stays where it was in its own colour, about a quarter opaque.
        if let Some(before) = &self.ui.preview_before
            && !self.ui.deleted_ghost.is_empty()
        {
            let mut d = (*self.display).clone();
            for b in before.bodies.iter().filter(|b| self.ui.deleted_ghost.contains(&b.id)) {
                let mut b = b.clone();
                b.color[3] = DELETED_ALPHA;
                d.bodies.push(b);
            }
            return Arc::new(d);
        }
        // Show dimensions leaves the parts opaque (live part-studio/40 vs
        // selection/02: no hidden edges show); their lighting shifts a
        // little (SceneOptions::dims_shown).
        let Some(iso) = &self.ui.isolate else { return self.display.clone() };
        let transparent = self.isolation_transparent();
        let look = match iso.mode {
            IsolateMode::Isolate => match crate::isolate_ui::isolate_alpha(iso.opacity, iso.show_internal) {
                a if a <= 0.0 => IsoLook::Hidden,
                a => IsoLook::SeeThrough(a),
            },
            IsolateMode::Transparent => iso_look(iso.opacity),
        };
        let mut d = (*self.display).clone();
        // Isolate fades the planes to faint outlines and the ghosts are washed
        // out after shading (`scene_options`); the origin stays (live iso-901).
        for b in &mut d.bodies {
            if transparent.contains(&b.id) {
                match look {
                    IsoLook::Ghost => {}
                    IsoLook::SeeThrough(a) => b.color[3] = b.color[3].min(a),
                    IsoLook::Hidden => b.hidden = true,
                }
            }
        }
        Arc::new(d)
    }

    /// What the hover shows for [`UiState::hover_raw`]: through see-through parts as a click takes them (Alt, or
    /// Make transparent without Select transparent geometry: live hover-matrix-1128 transp-*, 0 px lit), then only
    /// what the active field takes. True when the highlight changed.
    pub(super) fn rehover(&mut self, cx: &App) -> bool {
        let raw = self.ui.hover_raw.clone();
        let t = match (raw, self.ui.pointer) {
            (Some(t), Some(p)) if (self.ui.alt_held || self.ui.isolate.is_some()) && matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex) => {
                self.pick_through_transparent(t, p, self.ui.alt_held, cx)
            }
            (t, _) => t,
        };
        // Multiple's dragged ball snaps to any face or edge, whatever the active field takes (live ball-1119).
        let ball = |t: &PickTarget| self.triad_ball_dragged() && matches!(t.kind, PickKind::Face | PickKind::Edge) && !self.edit.as_ref().is_some_and(|e| made_by(&t.reference, e.dialog.read(cx).feature.id));
        // Rolled back, a sketch region doesn't preselect outside a dialog, though a click still takes it (live
        // hover-matrix-1129 §2).
        let rolled = self.edit.is_none() && self.studio(cx).is_some_and(|s| s.rollback_index() < s.features.len());
        let t = t.filter(|t| !(rolled && t.kind == PickKind::SketchRegion));
        // What the active field refuses gives way to the nearest it takes within the pick square (live2 hover matrix
        // 12-15: in Extrude the fillet and the hole's rim preselect the top face, an edge and a corner the side face; in
        // Fillet a corner gives way to an edge through it).
        let t = t.map(|t| if ball(&t) { t } else { self.edge_for_refused_corner(&t, cx).unwrap_or(t) });
        let t = match t {
            // (A part's corner at the origin is the shown Origin's, as a click takes it: not re-picked.)
            Some(t) if !ball(&t) && self.refuses(&t, cx) && self.edit.is_some() && self.ui.pointer.is_some_and(|p| self.origin_under(&t, p, cx)) => {
                Some(PickTarget { reference: Reference::Origin, kind: PickKind::Origin, anchor: Some(glam::DVec3::ZERO) })
            }
            Some(t) if !ball(&t) && self.refuses(&t, cx) => {
                self.viewport.read(cx).pick_at_pointer_without(&|i| self.field_refuses(i, cx)).flatten().and_then(|i| self.built.as_ref()?.picks.get(i).cloned())
            }
            t => t,
        };
        let t = t.map(|t| if ball(&t) || self.ui.alt_held { t } else { self.hover_face_exact(t, cx) });
        self.ui.hover_pick = t.filter(|t| ball(t) || self.field_takes(t, cx) != Some(false));
        self.update_hover(cx)
    }

    /// With the pointer in the pixel of a corner the active field refuses, the field takes the edge through the corner
    /// whose far end is nearest the eye (live2 hm1216-vtx/vtx3/vtx4, Fillet in Trimetric and Isometric: 14 corners, the
    /// front top one its upright, the left top one the x edge; a pixel off, the edge drawn there).
    pub(super) fn edge_for_refused_corner(&self, t: &PickTarget, cx: &App) -> Option<PickTarget> {
        let (_, filter, _) = self.edit.as_ref()?.dialog.read(cx).active_filter()?;
        let vp = self.viewport.read(cx);
        let pixel = self.ui.pointer?.floor();
        let in_pixel = |q: glam::DVec3| vp.project(q).is_some_and(|s| s.floor() == pixel);
        let p3 = |a: [f32; 3]| glam::DVec3::new(f64::from(a[0]), f64::from(a[1]), f64::from(a[2]));
        // (Under a feature's preview, the model before it first: live2 hm1217-selhov-ps, Fillet's preview rounding the
        // front top edge held in its field, the corner it took off still preselects its upright, which the preview
        // shortens.)
        let before = self.ui.preview_before.as_deref().map(|d| d.bodies.as_slice()).unwrap_or_default();
        let bodies = || before.iter().chain(&self.display.bodies);
        let polyline = |r: &Reference| bodies().find_map(|b| b.mesh.edges.get(b.edge_refs.iter().position(|x| x == r)?));
        let corner = match t.kind {
            PickKind::Vertex => t.anchor.filter(|&q| in_pixel(q))?,
            PickKind::Edge => {
                let pl = polyline(&t.reference)?;
                [pl.first()?, pl.last()?].into_iter().map(|q| p3(*q)).find(|&q| in_pixel(q))?
            }
            _ => return None,
        };
        let vertex = bodies().find_map(|b| b.vertex_refs.get(b.mesh.vertices.iter().position(|q| p3(*q).distance(corner) <= 1e-6)?))?;
        if kind_matches(PickKind::Vertex, vertex, filter) {
            return None;
        }
        let far_end = |r: &Reference| {
            let pl = polyline(r)?;
            let (a, b) = (p3(*pl.first()?), p3(*pl.last()?));
            if a.distance(corner) <= 1e-6 { Some(b) } else if b.distance(corner) <= 1e-6 { Some(a) } else { None }
        };
        let toward_eye = -vp.camera.forward();
        let built = self.built.as_ref()?;
        let feature = self.edit.as_ref()?.dialog.read(cx).feature.id;
        let through_corner = before
            .iter()
            .flat_map(|b| b.edge_refs.iter())
            .filter(|r| !made_by(r, feature) && far_end(r).is_some())
            .map(|r| PickTarget { reference: r.clone(), kind: PickKind::Edge, anchor: None });
        vp.ids_near_pointer(3.0)
            .into_iter()
            .filter_map(|i| built.picks.get(i).cloned())
            .chain(through_corner)
            .filter(|e| e.kind == PickKind::Edge && kind_matches(e.kind, &e.reference, filter) && self.field_takes(e, cx) == Some(true))
            .filter_map(|e| Some((far_end(&e.reference)?.dot(toward_eye), e)))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, e)| e)
    }

    /// Whether the active dialog field refuses the model entity a pick id stands for (faces, edges and vertices only;
    /// false outside a dialog, in a sketch or with no field active).
    pub(super) fn field_refuses(&self, id: u32, cx: &App) -> bool {
        self.built.as_ref().and_then(|b| b.picks.get(id)).is_some_and(|t| self.refuses(t, cx))
    }

    /// Whether the active field refuses a model face, edge or vertex. The edited feature's own preview is left to its
    /// own handling (a Fillet's band picks the faces it was built on, an end cap the held face past its edge).
    fn refuses(&self, t: &PickTarget, cx: &App) -> bool {
        self.sketch.is_none()
            && matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex)
            && !self.edit.as_ref().is_some_and(|e| made_by(&t.reference, e.dialog.read(cx).feature.id))
            && self.field_takes(t, cx) == Some(false)
    }

    /// Whether a click on `t` at `position` is the shown Origin's: on its glyph, on a part with a corner there, nothing
    /// in front of it (live ut460-vertex s33: Part 1's corner at the Origin clicked in Merge scope gives nothing;
    /// cs105-front-face s9 "Vertex of Origin"). The corner's own pick is under the glyph's cover, so an edge or face of
    /// the part is what the pick gives there.
    pub(super) fn origin_under(&self, t: &PickTarget, position: DVec2, cx: &App) -> bool {
        if !matches!(t.kind, PickKind::Vertex | PickKind::Edge | PickKind::Face) || !self.opts.show_origin {
            return false;
        }
        if t.kind == PickKind::Vertex && t.anchor.is_some_and(|a| a.length() < 1e-7) {
            return true;
        }
        let vp = self.viewport.read(cx);
        if vp.project(glam::DVec3::ZERO).is_none_or(|at| at.distance(position) > ORIGIN_COVER_PX) {
            return false;
        }
        let (Some(built), Some(body)) = (self.built.as_ref(), self.body_of(&t.reference)) else { return false };
        let corner = (0..built.picks.len() as u32).filter_map(|i| built.picks.get(i)).any(|c| c.kind == PickKind::Vertex && c.anchor.is_some_and(|a| a.length() < 1e-7) && self.body_of(&c.reference).as_ref() == Some(&body));
        if !corner {
            return false;
        }
        let (o, dir) = vp.ray(position);
        let dir = dir.normalize_or_zero();
        let px = (vp.ray(position + DVec2::X).0 - o).length();
        let behind = (-o).dot(dir) - 2.0 * ORIGIN_COVER_PX * px;
        let mut front = false;
        super::face_hits(&self.display, None, o, dir, |_, d| front |= d < behind);
        !front
    }

    /// Whether the active field takes faces but no edges.
    pub(super) fn faces_only_field(&self, cx: &App) -> bool {
        self.pick_kinds(cx).is_some_and(|k| k.contains(&PickKind::Face) && !k.contains(&PickKind::Edge))
    }

    /// [`Self::face_field_exact`] at the pointer; a face only the preview has there is the model's before it, as a click
    /// takes it.
    fn hover_face_exact(&self, t: PickTarget, cx: &App) -> PickTarget {
        let pointer = self.viewport.read(cx).pointer_position();
        let exact = self.face_field_exact(t.clone(), pointer, cx);
        if exact.reference == t.reference || !self.preview_hides(&exact.reference, pointer, cx) {
            return exact;
        }
        self.before_face_under(pointer, true, cx).unwrap_or(t)
    }

    /// The hover and a click in a field that takes faces but no edges, on a part's edge: the face of that part at the
    /// pointer's exact point, on the edge itself the one above it, as Section view's (live rf92-with-edge: Part 2's top right edge in
    /// Replace face's Faces to replace with takes its top face, not the side face the pick buffer had).
    pub(super) fn face_field_exact(&self, t: PickTarget, position: DVec2, cx: &App) -> PickTarget {
        if t.kind != PickKind::Face || !self.faces_only_field(cx) || !self.opts.section.is_empty() {
            return t;
        }
        let (Some(built), Some(body)) = (self.built.as_ref(), self.body_of(&t.reference)) else { return t };
        // (Nothing but this face drawn round the pointer: no ray through a heavy part's triangles at every move.)
        let own = built.picks.ids_for(&t.reference);
        let near = self.viewport.read(cx).ids_near_pointer(1.5);
        if !near.is_empty() && near.iter().all(|i| own.contains(i)) {
            return t;
        }
        let (o, dir) = self.viewport.read(cx).ray(position - DVec2::new(0.0, 0.5));
        let mut face: Option<(f64, &Reference)> = None;
        super::face_hits(&self.display, None, o, dir, |r, d| {
            if face.is_none_or(|f| d < f.0) {
                face = Some((d, r));
            }
        });
        face.filter(|(_, r)| **r != t.reference && self.body_of(r) == Some(body))
            .and_then(|(_, r)| built.picks.ids_for(r).first().and_then(|&i| built.picks.get(i)).cloned())
            .filter(|n| n.kind == PickKind::Face && self.field_takes(n, cx) == Some(true))
            // (The hover's choice beside a face its own edges cover.)
            .filter(|n| self.face_beside_edges(built.picks.ids_for(&n.reference).first().copied(), cx).is_none())
            .unwrap_or(t)
    }

    /// A pick on a see-through part goes through it: on a part made
    /// transparent by its appearance only with Alt (live "psui (2026-10-28,
    /// P1) part-studio 2.23": hover and click pick it normally, Alt the next
    /// entity behind), on Isolate's see-through parts always unless "Select
    /// transparent geometry" is ticked (then not even with Alt). The first
    /// entity of another part along the ray, if any.
    pub(super) fn pick_through_transparent(&self, t: PickTarget, position: DVec2, alt: bool, cx: &App) -> Option<PickTarget> {
        let Some(body) = self.body_of(&t.reference) else { return Some(t) };
        let iso_t = self.isolation_transparent();
        let appearance_t = |b: &BodyId| self.display.body(b).is_some_and(|d| d.color[3] < 0.99);
        let select_t = self.ui.isolate.as_ref().is_some_and(|i| i.select_transparent);
        let through = |b: &BodyId| if iso_t.contains(b) { !select_t } else { alt && appearance_t(b) };
        if !through(&body) {
            return Some(t);
        }
        let (origin, dir, tol) = {
            let vp = self.viewport.read(cx);
            let (o, d) = vp.ray(position);
            (o, d, vp.camera.world_per_pixel(vp.size().y) * 5.0)
        };
        let hit = interaction::entities_along_ray(&self.display, origin, dir, tol, &|b| through(b), 1).into_iter().next()?;
        let kind = if matches!(hit.reference, Reference::Edge(_)) { PickKind::Edge } else { PickKind::Face };
        Some(PickTarget { reference: hit.reference, kind, anchor: None })
    }

    /// Onshape's Isolate / Make transparent dialog (`isolate_ui`, live
    /// cursors/641-_Isolate): here the Expand select is "Expand: distance"
    /// (the nearest parts join).
    pub(super) fn render_isolate_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let iso = self.ui.isolate.as_ref()?;
        let title = match iso.mode {
            IsolateMode::Isolate => "Isolate",
            IsolateMode::Transparent => "Make transparent",
        };
        let dialog = crate::isolate_ui::dialog(
            crate::isolate_ui::IsoDialog {
                key: "ps-isolate",
                title,
                show_internal: (iso.mode == IsolateMode::Isolate).then_some(iso.show_internal),
                select_transparent: iso.select_transparent,
                transparency: iso.opacity,
                expand: iso.expand as f32 / 10.,
                // Live: connectivity is offered but disabled (no mates here).
                expand_options: vec!["Expand: connectivity".to_string(), "Expand: distance".to_string()],
                expand_disabled: vec![0],
                expand_ix: 1,
                expand_tip: "Expand isolate by physical proximity",
                drag: |v: &mut Self| &mut v.ui.iso_slider_drag,
                close: |v: &mut Self, window, cx| {
                    v.exit_isolate(window, cx);
                },
                // Live: the knob jumps to the other state's own position (shared with the assembly).
                toggle_internal: |v: &mut Self, window, cx| {
                    let Some((was, t)) = v.ui.isolate.as_ref().map(|i| (i.show_internal, i.opacity)) else { return };
                    // The pressed checkbox has the keyboard (live chk21-isolate s7, unlabelled).
                    v.ui.panel_check_focus = Some(String::new());
                    window.focus(&v.focus, cx);
                    crate::isolate_ui::remember_knob(was, t, true, cx);
                    let other = crate::isolate_ui::remembered_knob(!was, cx);
                    if let Some(iso) = &mut v.ui.isolate {
                        iso.show_internal = !was;
                        iso.opacity = other;
                    }
                    let d = v.display.clone();
                    v.apply_display(d, window, cx);
                },
                toggle_select: |v: &mut Self, window, cx| {
                    // (As Show internal geometry: live chk21-isolate-pick s9.)
                    v.ui.panel_check_focus = Some(String::new());
                    window.focus(&v.focus, cx);
                    if let Some(iso) = &mut v.ui.isolate {
                        iso.select_transparent = !iso.select_transparent;
                    }
                    cx.notify();
                },
                set_transparency: std::rc::Rc::new(|v: &mut Self, f, window, cx| {
                    if let Some(iso) = &mut v.ui.isolate {
                        iso.opacity = f;
                    }
                    if let Some(iso) = v.ui.isolate.as_ref().filter(|i| i.mode == IsolateMode::Isolate) {
                        crate::isolate_ui::remember_knob(iso.show_internal, f, false, cx);
                    }
                    let d = v.display.clone();
                    v.apply_display(d, window, cx);
                }),
                // Live: snaps in 10 % steps.
                set_expand: std::rc::Rc::new(move |v: &mut Self, f, window, cx| {
                    let want = (f * 10.).round() as usize;
                    if let Some(iso) = &mut v.ui.isolate
                        && iso.expand != want
                    {
                        iso.expand = want;
                        let d = v.display.clone();
                        v.apply_display(d, window, cx);
                    }
                }),
                pick_expand: std::rc::Rc::new(|_, _, _| {}),
            },
            cx,
        );
        // Live: at the graphics area's top left, like the other panel dialogs.
        Some(crate::ui::moved_panel(noshape_ui::form_placed(div(), 0., 3.).debug_selector(|| "ps-isolate".into()).child(dialog), self.ui.panels.get("ps-isolate")))
    }

    // ------------------------------------------------------------ camera

    pub fn push_camera_history(&mut self, cx: &App) {
        let cam = self.viewport.read(cx).camera;
        if self.ui.cam_history.last() != Some(&cam) {
            self.ui.cam_history.push(cam);
            if self.ui.cam_history.len() > 50 {
                self.ui.cam_history.remove(0);
            }
        }
    }

    /// Camera menu "Previous view".
    pub fn previous_view(&mut self, cx: &mut Context<Self>) {
        if let Some(cam) = self.ui.cam_history.pop() {
            self.viewport.update(cx, |vp, cx| vp.animate_to(cam, cx));
        }
    }

    pub(super) fn zoom_fit(&mut self, cx: &mut Context<Self>) {
        self.push_camera_history(cx);
        self.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx));
    }

    /// Live (ver-compare-hover-part 3): Compare zooms to fit the parts (0.25 -> 0.0475 mm/px on a 40 mm block, no
    /// planes), once the viewport has its size beside the compare panel.
    pub(super) fn fit_compare(&mut self, cx: &mut Context<Self>) {
        let Some(fitted_at) = self.compare_fit else { return };
        let size = self.viewport.read(cx).size();
        if size == fitted_at {
            self.compare_fit = None;
            return;
        }
        let Some((lo, hi)) = self.fit_bounds() else { return };
        if fitted_at == glam::DVec2::ZERO {
            self.push_camera_history(cx);
        }
        self.compare_fit = Some(size);
        self.viewport.update(cx, |vp, cx| vp.zoom_to_bounds(lo, hi, cx));
    }

    /// What zoom to fit frames (Onshape): visible parts and sketches; the
    /// default planes only when there is nothing else (`None`).
    pub(super) fn fit_bounds(&self) -> Option<(glam::DVec3, glam::DVec3)> {
        noshape_scene::camera_ops::studio_fit_bounds(&self.display, self.opts.show_sketches, self.opts.editing_sketch)
    }

    /// What Zoom to fit and the standard views frame (Onshape, live "Zoom to
    /// fit (perf 10-23 22:40)"): the visible parts and sketches, the origin
    /// point when it is shown, and the visible planes (the default ones
    /// span ±75 mm).
    pub(super) fn zoom_fit_bounds(&self) -> Option<(glam::DVec3, glam::DVec3)> {
        let origin = self.opts.show_origin && self.display.show_origin;
        self.fit_box(origin, |pl| self.opts.show_planes && !pl.hidden)
    }

    /// `bounds` with the open sketch's dimension labels, which zoom to fit frames too (live2 hm1219-hooksnap s131: a
    /// slot's width label 40 mm above its cap is the top of the view).
    pub(super) fn with_dimension_labels(&self, bounds: Option<(glam::DVec3, glam::DVec3)>, cx: &App) -> Option<(glam::DVec3, glam::DVec3)> {
        let Some((ed, data)) = self.sketch.as_ref().zip(self.sketch_data(cx)) else { return bounds };
        let labels = data.sketch.constraints().filter(|c| c.kind.value().is_some()).filter_map(|c| data.dimension_labels.get(&c.id.0));
        labels.map(|l| ed.frame.to_world(glam::DVec2::new(l[0], l[1]))).fold(bounds, |b, p| Some(b.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p)))))
    }

    /// The camera a Part Studio opens with frames its parts and the default
    /// planes' box, also when those are hidden (live, the same capture).
    pub(super) fn load_fit_bounds(&self) -> Option<(glam::DVec3, glam::DVec3)> {
        self.fit_box(true, |pl| matches!(pl.reference, noshape_model::reference::Reference::Plane(_)))
    }

    /// The parts and sketches ([`Self::fit_bounds`]), the origin point if
    /// `origin`, and the planes `planes` takes.
    fn fit_box(&self, origin: bool, planes: impl Fn(&noshape_model::display::PlaneDisplay) -> bool) -> Option<(glam::DVec3, glam::DVec3)> {
        noshape_scene::camera_ops::studio_fit_box(&self.display, self.fit_bounds(), origin, planes)
    }

    /// Logical pixels of the viewport covered by the feature dialog (top left), which Zoom to selection and an
    /// interference's pick frame beside (F and the view keys frame the whole canvas).
    pub(super) fn fit_inset_left(&self) -> f64 {
        // Live (request 1583): F in a sketch ignores the Sketch dialog and
        // frames the whole canvas, as after ✓.
        if self.edit.is_some() && self.opts.editing_sketch.is_none() { f64::from(f32::from(noshape_ui::beside_form(244.))) } else { 0.0 }
    }

    /// W: the next box drag zooms to the box (press W again to cancel).
    pub(super) fn toggle_zoom_window(&mut self, cx: &mut Context<Self>) {
        self.push_camera_history(cx);
        let on = self.viewport.update(cx, |vp, cx| {
            vp.zoom_window = !vp.zoom_window;
            cx.notify();
            vp.zoom_window
        });
        // Live ("spec: psui part-studio.md 2.11"): a blue bar at the top
        // centre while the mode is armed.
        if on {
            self.message = Some((noshape_model::display::FeatureStatus::Info, ZOOM_WINDOW_PROMPT.into()));
        } else {
            self.end_zoom_window_prompt(cx);
        }
        cx.notify();
    }

    /// The zoom-window bar goes with its mode (W again, Esc, a box zoomed).
    pub(super) fn end_zoom_window_prompt(&mut self, cx: &mut Context<Self>) {
        if self.message.as_ref().is_some_and(|(_, m)| m == ZOOM_WINDOW_PROMPT) {
            self.message = None;
            cx.notify();
        }
    }

    /// Ctrl+Shift+arrows (Onshape pans 150 px per step).
    pub(super) fn pan_by(&mut self, dx: f64, dy: f64, cx: &mut Context<Self>) {
        let step = crate::navigation::DEFAULT_PAN_AMOUNT_PX;
        self.viewport.update(cx, |vp, cx| vp.pan_step(dx / step, dy / step, cx));
    }

    /// Bounding box of the selection (parts, faces, edges, sketches, planes).
    fn selection_bounds(&self) -> Option<(glam::DVec3, glam::DVec3)> {
        let mut refs = self.selection.clone();
        for f in &self.selected_features {
            refs.extend(self.feature_geometry(*f));
        }
        noshape_scene::camera_ops::selection_bounds(&self.display, &refs)
    }

    /// Context / camera menu "Zoom to selection".
    pub(super) fn zoom_to_selection(&mut self, cx: &mut Context<Self>) {
        let Some((lo, hi)) = self.selection_bounds() else { return };
        self.zoom_to_box(lo, hi, cx);
    }

    /// "Zoom to selection" of a list row's menu: `refs`, whatever is selected.
    pub(super) fn zoom_to(&mut self, refs: Vec<Reference>, cx: &mut Context<Self>) {
        let Some((lo, hi)) = noshape_scene::camera_ops::selection_bounds(&self.display, &refs) else { return };
        self.zoom_to_box(lo, hi, cx);
    }

    /// The selection and the active field's picks of the open dialog.
    pub(super) fn selected_in_dialog(&self, cx: &App) -> Vec<Reference> {
        let mut out = self.selection.clone();
        out.extend(self.edit.iter().flat_map(|e| e.dialog.read(cx).active_refs()).filter(|r| !self.selection.contains(r)));
        out
    }

    fn zoom_to_box(&mut self, lo: glam::DVec3, hi: glam::DVec3, cx: &mut Context<Self>) {
        self.push_camera_history(cx);
        let inset = self.fit_inset_left();
        self.viewport.update(cx, |vp, cx| {
            let mut to = vp.camera;
            crate::viewport::fit_camera_to_box(&mut to, lo, hi, vp.size(), inset);
            vp.animate_to(to, cx);
        });
    }

    // ------------------------------------------------------------ select other

    /// ` (grave): list the faces and edges under the cursor, nearest first,
    /// the second one highlighted (Shift+`: the last); pressing it again in
    /// the click zone moves down the list (Onshape onSelectOtherCommand).
    pub(super) fn select_other(&mut self, backwards: bool, cx: &mut Context<Self>) {
        if self.ui.select_other.as_ref().is_some_and(|so| so.in_zone || !so.moved_out) {
            self.select_other_step(backwards, cx);
        } else {
            self.start_select_other(false, backwards, cx);
        }
    }

    /// The next (previous) entry: ` again, ↑ / ↓ (Onshape highlightNext /
    /// PreviousSelection → setCurrentSelection: bold, pre-highlighted,
    /// scrolled into view).
    pub(super) fn select_other_step(&mut self, backwards: bool, cx: &mut Context<Self>) {
        let Some(so) = &mut self.ui.select_other else { return };
        let n = so.hits.len();
        if n == 0 {
            return;
        }
        let i = if backwards { so.index.map_or(n - 1, |i| (i + n - 1) % n) } else { so.index.map_or(0, |i| (i + 1) % n) };
        so.index = Some(i);
        so.scroll.scroll_to_item(i);
        self.hover = so.hits.get(i).cloned();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Select other… from a context menu: nothing highlighted yet (Onshape
    /// startSelectOther with an event).
    pub(super) fn select_other_from_menu(&mut self, cx: &mut Context<Self>) {
        self.start_select_other(true, false, cx);
    }

    /// The last left press was a long one on something, a part's face or a shown plane's square: after a box begun so the
    /// next click does nothing (live2 hm1225-longclick; not after one begun on empty space or where a plane is hidden).
    pub(super) fn long_press_on_something(&self, vp: &crate::viewport::Viewport) -> bool {
        vp.long_press_at().is_some_and(|p| {
            let (origin, dir) = vp.ray(p);
            !interaction::planes_along_ray(&self.display, origin, dir, 0.0).is_empty()
                || interaction::entities_along_ray(&self.display, origin, dir, 0.0, &|_| false, 8)
                    .iter()
                    .any(|h| matches!(h.reference, Reference::Face(_)))
        })
    }

    fn start_select_other(&mut self, from_menu: bool, backwards: bool, cx: &mut Context<Self>) {
        let Some(at) = self.ui.pointer else { return };
        let (origin, dir, tol) = {
            let vp = self.viewport.read(cx);
            let (o, d) = vp.ray(at);
            (o, d, vp.camera.world_per_pixel(vp.size().y) * SELECT_OTHER_PICK_PX)
        };
        let iso = self.ui.isolate.as_ref().map(|i| (i.mode, i.bodies.clone()));
        let skip = move |b: &BodyId| match &iso {
            Some((IsolateMode::Isolate, keep)) => !keep.contains(b),
            Some((IsolateMode::Transparent, gone)) => gone.contains(b),
            None => false,
        };
        let mut found = interaction::entities_along_ray(&self.display, origin, dir, tol, &skip, SELECT_OTHER_MAX);
        // The planes the pointer is over join them by depth (live face-menu-select-other: "Front plane" first).
        // A plane through a face comes after it (live2 ev1214-session-ps-selection-modifiers s80: the front face's
        // Select other reads "Face of Extrude 1", then "Front plane"; face-menu-select-other: the bottom face, then Top
        // plane), so its depth gives way by a hundredth of the pick reach.
        found.extend(interaction::planes_along_ray(&self.display, origin, dir, tol).into_iter().map(|h| interaction::RayHit { depth: h.depth + tol * 0.01, ..h }));
        let mut hits = self.sketch_select_other(origin, dir, tol, &mut found, cx);
        found.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        found.truncate(SELECT_OTHER_MAX);
        // Live: each part follows its nearest face ("Face of Extrude 1",
        // "Part 1", "Face of Extrude 1" behind it).
        // In a sketch parts aren't picked: no part rows (live2 sketch-face-edge-menu-rows).
        for h in found {
            let body = self.owning_body(&h.reference).filter(|_| self.sketch.is_none() && matches!(h.reference, Reference::Face(_)));
            hits.push(h.reference);
            if let Some(b) = body.map(Reference::Body).filter(|b| !hits.contains(b)) {
                hits.push(b);
            }
        }
        // Live 10-27 (part-studio.md 3.12 / 3.13): with a dialog field active the list holds only what the field
        // accepts (Fillet: its edges and faces, no "Part 1" row).
        if let Some((_, filter, _)) = self.edit.as_ref().and_then(|e| e.dialog.read(cx).active_filter()) {
            hits.retain(|r| select_other_fits(r, filter));
        }
        hits.truncate(SELECT_OTHER_MAX);
        let n = hits.len();
        let index = (!from_menu && n > 0).then(|| if backwards { n - 1 } else { 1 % n });
        self.hover = if from_menu { None } else { index.and_then(|i| hits.get(i).cloned()) };
        let scroll = ScrollHandle::new();
        if let Some(i) = index {
            scroll.scroll_to_item(i);
        }
        self.ui.select_other = Some(SelectOther { hits, index, at, in_zone: !from_menu, moved_out: false, scroll });
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The pointer over the graphics while Select other is open: in the
    /// click zone the highlighted entry is pre-highlighted, out of it the
    /// point shows instead (Onshape onMouseMove; picking under the pointer
    /// is off meanwhile).
    pub(super) fn select_other_pointer(&mut self, position: DVec2, cx: &mut Context<Self>) {
        let Some(so) = &mut self.ui.select_other else { return };
        let in_zone = (position - so.at).length() <= SELECT_OTHER_ZONE_PX;
        if in_zone == so.in_zone {
            return;
        }
        so.moved_out |= !in_zone;
        so.in_zone = in_zone;
        self.hover = if in_zone { so.index.and_then(|i| so.hits.get(i).cloned()) } else { None };
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// A click on the graphics while Select other is open: in the click zone
    /// it takes the highlighted entry, elsewhere it only closes the list
    /// (Onshape onCanvasClick; the click selects nothing else).
    pub(super) fn select_other_click(&mut self, position: DVec2, cx: &mut Context<Self>) {
        let Some(so) = &self.ui.select_other else { return };
        if (position - so.at).length() <= SELECT_OTHER_ZONE_PX && so.index.is_some() {
            self.choose_select_other(None, cx);
        } else {
            self.ui.select_other = None;
            self.hover = None;
            self.refresh_scene(false, cx);
        }
        cx.notify();
    }

    /// Pick the highlighted (or clicked) Select other entry; Enter with
    /// nothing highlighted does nothing.
    pub(super) fn choose_select_other(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        let Some(i) = index.or(self.ui.select_other.as_ref().and_then(|so| so.index)) else { return };
        let Some(so) = self.ui.select_other.take() else { return };
        let Some(r) = so.hits.get(i).cloned() else { return };
        self.hover = None;
        if let Reference::Body(b) = r {
            self.pick_body(b, cx);
            return;
        }
        // The open sketch's own entity or region goes into the sketch's selection.
        if let Some(ed) = self.sketch.as_mut().filter(|ed| matches!(&r, Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } if *sketch == ed.feature)) {
            match r {
                Reference::SketchEntity { entity, .. } => toggle(&mut ed.selection, noshape_sketch::EntityId(entity)),
                Reference::SketchRegion { key, .. } => toggle(&mut ed.selected_regions, key),
                _ => {}
            }
            self.refresh_scene(false, cx);
            return;
        }
        let kind = if matches!(r, Reference::Edge(_)) { PickKind::Edge } else { PickKind::Face };
        self.pick(PickTarget { reference: r, kind, anchor: None }, cx);
    }

    /// Live (sketch/230–231, dom/select-other-popup.txt): a 220 px dialog
    /// 100 px right of and 25 px above the pointer, kept in the graphics
    /// area: "Select other" (13 px / 500) and the red ✕; the list in a 1 px
    /// #d7d7d7 box (also under the pointer, no scrollbar: live
    /// uip/select-other-row-click-3), 24 px rows of 13.33 px names, every
    /// second row 35 % white, the highlighted one bold; the "?" row. No
    /// point drawn where it was asked (qa FEEL-SELECT-OTHER-LOOK).
    pub(super) fn render_select_other(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let so = self.ui.select_other.as_ref()?;
        let labeler = self.labeler(cx);
        let size = self.viewport.read(cx).page_size();
        // Nothing found: the list is one row and the dialog 83 px tall (live feel/chrome.json "select_other").
        let empty = so.hits.is_empty();
        let (rows_h, height) = if empty { (f32::from(noshape_ui::md(24.)), SELECT_OTHER_EMPTY_H) } else { (noshape_ui::padded_side(90., 96.), SELECT_OTHER_SIZE.1) };
        let left = (so.at.x as f32 + SELECT_OTHER_OFFSET.0).min(size.x as f32 - f32::from(noshape_ui::card_gap(0.)) - SELECT_OTHER_SIZE.0).max(0.);
        let top = so.at.y as f32 + SELECT_OTHER_OFFSET.1;
        let top = if noshape_ui::floating() { top } else { top.min(size.y as f32 - height).max(0.) };
        // The runner's `{"select_other_row": text, "index": n}`: the nth row with that text (live 08:01).
        let mut seen: std::collections::HashMap<String, usize> = Default::default();
        let mut rows: Vec<AnyElement> = so
            .hits
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let r2 = r.clone();
                let text = labeler(r);
                let nth = seen.entry(text.to_string()).or_default();
                let mark = format!("select_other_row:{text}#{nth}");
                *nth += 1;
                h_flex()
                    .map(|d| crate::ui_script::mark(d, move || mark))
                    .id(SharedString::from(format!("so-{i}")))
                    .flex_none()
                    .h(noshape_ui::md(24.))
                    .pl(px(noshape_ui::padded_side(6., 12.)))
                    .pr(noshape_ui::spaced(20.))
                    .when(i % 2 == 1 && !noshape_ui::floating(), |d| d.bg(noshape_ui::role::assembly_stripe()))
                    .when(so.index == Some(i) && noshape_ui::floating(), |d| d.bg(noshape_ui::role::assembly_stripe()))
                    .map(noshape_ui::list_item)
                    .map(|d| noshape_ui::answering(d, false))
                    .child(div().truncate().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).when(so.index == Some(i), |d| d.font_weight(noshape_ui::bold())).child(labeler(r)))
                    // Hovering a row pre-highlights its entity (Onshape
                    // onMouseEnteredSelection); the bold row stays.
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        this.hover = if *h { Some(r2.clone()) } else { None };
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.choose_select_other(Some(i), cx);
                    }))
                    .into_any_element()
            })
            .collect();
        if rows.is_empty() {
            rows.push(
                h_flex()
                    .id("so-none")
                    .h(noshape_ui::md(24.))
                    .pl(px(noshape_ui::padded_side(6., 12.)))
                    .text_size(noshape_ui::text_step(13.33))
                    .text_color(noshape_ui::role::text_primary())
                    .child("(No selections found)")
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.ui.select_other = None;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        let close = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.ui.select_other = None;
            this.hover = None;
            this.refresh_scene(false, cx);
            cx.notify();
        });
        Some(noshape_ui::placed_dialog(
            v_flex()
                .id("select-other")
                .occlude()
                .w(px(SELECT_OTHER_SIZE.0))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::form_edge)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::form_header()
                        .child(noshape_ui::form_title(div()).pl(noshape_ui::inset(3.)).child("Select other"))
                        .child(div().id("so-close").map(|d| noshape_ui::cancel_box(d, false)).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))).on_click(close)),
                )
                .child(
                    div()
                        .id("so-list")
                        .relative()
                        .h(px(noshape_ui::framed_height(rows_h)))
                        .flex_none()
                        .border_1()
                        .border_color(noshape_ui::role::border_subtle())
                        .rounded(noshape_ui::corner(2.))
                        .map(noshape_ui::page_frame)
                        .map(noshape_ui::framed_inset)
                        .child(v_flex().id("so-rows").size_full().overflow_y_scroll().track_scroll(&so.scroll).children(rows)),
                )
                // Live: 6 px under the list, the help row: its "?" 14 px, 4 px from the right.
                .child(crate::ui::help_under_list()),
            point(px(left), px(top)),
            true,
        ))
    }

    /// Dialog picks that the feature's preview consumed (the edges of a
    /// fillet or chamfer, removed faces): Onshape keeps drawing them in the
    /// selection color where they were (live dialogs/fillet-02…04: the
    /// sharp edges orange over the rounded preview). Taken from the model
    /// before the feature; faces by their boundary edges.
    /// A dialog's picked faces and edges the feature changes (a Shell's removed face,
    /// whose name the rim keeps; a Draft's faces; a partial flange's edge): live highlights a pick
    /// as it was before the feature (Shell: the removed face's outline, the
    /// rim unlit; behaviours "psui (11-01) preview audit"), so these go to
    /// [`Self::consumed_picks_overlay`] instead of the result's face.
    pub(super) fn changed_picks(&self, selection: &[Reference]) -> Vec<Reference> {
        let (Some(_), Some(before)) = (&self.edit, &self.ui.preview_before) else { return Vec::new() };
        // A face's triangle area and box in a display (a shell's rim keeps the removed face's outer box).
        let face_shape = |d: &noshape_model::display::StudioDisplay, r: &Reference| -> Option<(f32, glam::Vec3, glam::Vec3)> {
            d.bodies.iter().filter(|b| !b.hidden).find_map(|b| {
                let fi = b.face_refs.iter().position(|f| f == r)?;
                let &(first, count) = b.mesh.face_ranges.get(fi)?;
                let idx = b.mesh.indices.get(first as usize..(first + count) as usize)?;
                let p = |i: u32| b.mesh.positions.get(i as usize).map(|p| glam::Vec3::from(*p));
                let (mut area, mut lo, mut hi) = (0.0, glam::Vec3::splat(f32::MAX), glam::Vec3::splat(f32::MIN));
                for t in idx.as_chunks::<3>().0 {
                    let (a, b, c) = (p(t[0])?, p(t[1])?, p(t[2])?);
                    area += (b - a).cross(c - a).length() * 0.5;
                    lo = lo.min(a.min(b).min(c));
                    hi = hi.max(a.max(b).max(c));
                }
                Some((area, lo, hi))
            })
        };
        // An edge's length and box: a picked edge the preview shortened (a partial flange's) is drawn whole, as it was
        // (live feel S1, qa FEEL-SM-PARTIAL-FLANGE-MANIP).
        let edge_shape = |d: &noshape_model::display::StudioDisplay, r: &Reference| -> Option<(f32, glam::Vec3, glam::Vec3)> {
            let pieces: Vec<&Vec<[f32; 3]>> = d.bodies.iter().filter(|b| !b.hidden).flat_map(|b| b.edge_refs.iter().zip(&b.mesh.edges).filter(|(e, _)| *e == r).map(|(_, pl)| pl)).collect();
            let pts = || pieces.iter().flat_map(|pl| pl.iter().map(|p| glam::Vec3::from(*p)));
            let len = pieces.iter().map(|pl| pl.windows(2).map(|w| (glam::Vec3::from(w[1]) - glam::Vec3::from(w[0])).length()).sum::<f32>()).sum();
            let lo = pts().reduce(|a, b| a.min(b))?;
            Some((len, lo, pts().fold(lo, |a, b| a.max(b))))
        };
        selection
            .iter()
            .filter(|r| match r {
                Reference::Face(_) => match (face_shape(before, r), face_shape(&self.display, r)) {
                    (Some((a, a0, a1)), Some((b, b0, b1))) => (a - b).abs() > 1e-4 * a.max(b) || (a0 - b0).length() > 1e-6 || (a1 - b1).length() > 1e-6,
                    _ => false,
                },
                Reference::Edge(_) => match (edge_shape(before, r), edge_shape(&self.display, r)) {
                    (Some((a, a0, a1)), Some((b, b0, b1))) => (a - b).abs() > 1e-4 * a.max(b) || (a0 - b0).length() > 1e-6 || (a1 - b1).length() > 1e-6,
                    _ => false,
                },
                _ => false,
            })
            .cloned()
            .collect()
    }

    pub(super) fn consumed_picks_overlay(&mut self, selection: &[Reference], accent: &[Reference], changed: &[Reference], fillet: bool) -> Vec<noshape_render::Instance> {
        use noshape_render::{Drawable, Instance, LineData};
        let (Some(_), Some(before), Some(built)) = (&self.edit, self.ui.preview_before.clone(), &self.built) else {
            self.ui.consumed_lines = None;
            return Vec::new();
        };
        let missing = |refs: &[Reference]| -> Vec<Reference> { refs.iter().filter(|r| matches!(r, Reference::Edge(_) | Reference::Face(_) | Reference::Vertex(_)) && (built.consumed(r) || changed.contains(r))).cloned().collect() };
        let (mut sel, mut acc) = (missing(selection), missing(accent));
        // Hovering its chip lights the pick the query-hover yellow-green
        // #f2ff80, consumed or not (live: qa4 round 5 s7, CHIP-HOVER).
        let hov: Vec<Reference> = self.ui.query_hover.iter().filter(|h| sel.contains(h) || acc.contains(h)).cloned().collect();
        sel.retain(|r| !hov.contains(r));
        acc.retain(|r| !hov.contains(r));
        // A hovered face next to a picked edge: the edge's band over the face's boundary line (live b3/dlg-face-otherhover13).
        let lit_face = self.hover.clone().filter(|h| matches!(h, Reference::Face(_)));
        let key = Arc::as_ptr(&before) as usize;
        if let Some((s, a, h, f, k, inst)) = &self.ui.consumed_lines
            && *s == sel
            && *a == acc
            && *h == hov
            && *f == lit_face
            && *k == key
        {
            return inst.to_vec();
        }
        // A picked face's outline is drawn whole on top, also where the model before the feature hides it (live
        // workflows-1122 11 s12: Bend's face to bend, the plate's underside, outlined all round through the plate).
        let (mut lines, mut outlines, mut discs) = (LineData::default(), LineData::default(), noshape_render::PointData::default());
        for (refs, color) in [(&acc, crate::theme::view().highlight.hover), (&sel, crate::theme::view().highlight.selected), (&hov, crate::theme::view().highlight.chip)] {
            // A picked edge Fillet's preview consumed: the selected edge's 5 px band over its round (live b3/dlg-edge-selected:
            // the 1.3 mm round between its tangent lines, #FFA90A at both, #DDA027..#FFAF25 between); a face's boundary and
            // another feature's pick (a flange's edge under its wall, bright orange) stay a line.
            let band = if fillet { noshape_render::LineSegment::CORE | noshape_render::LineSegment::BAND } else { 0 };
            let rgba = color.rgb8();
            // A picked vertex the preview takes away (Corner break's corner): its disc where it was (live workflows-1123 03
            // steps 16-20).
            for b in before.bodies.iter().filter(|b| !b.hidden) {
                for (_, p) in b.vertex_refs.iter().zip(&b.mesh.vertices).filter(|(v, _)| refs.contains(v)) {
                    discs.points.extend(crate::scene_builder::vertex_disc(*p, rgba));
                }
            }
            // The faces' edges in one pass over the bodies, then each body's edges looked up once.
            let faces: Vec<Reference> = refs.iter().filter(|r| matches!(r, Reference::Face(_))).cloned().collect();
            let face_edges = crate::scene_builder::faces_edges(&before, &faces);
            let edges: std::collections::HashSet<&Reference> = refs.iter().filter(|r| !matches!(r, Reference::Face(_))).collect();
            let outlined: std::collections::HashSet<&Reference> = face_edges.iter().flatten().flatten().collect();
            if edges.is_empty() && outlined.is_empty() {
                continue;
            }
            for b in before.bodies.iter().filter(|b| !b.hidden) {
                for (e, pl) in b.edge_refs.iter().zip(&b.mesh.edges) {
                    if edges.contains(e) {
                        let beside = |f: &Arc<noshape_model::reference::TopoName>| lit_face.as_ref().is_some_and(|h| matches!(h, Reference::Face(n) if n == &**f));
                        let over = matches!(e, Reference::Edge(noshape_model::reference::TopoName::Edge { faces, .. }) if band != 0 && faces.iter().any(beside));
                        lines.push_polyline(pl, rgba, 0, 3.0, band | if over { noshape_render::LineSegment::OVER_LIT_FACE } else { 0 });
                    } else if outlined.contains(e) {
                        outlines.push_polyline(pl, rgba, 0, 3.0, 0);
                    }
                }
            }
        }
        // Whole over the preview blend, as the other highlights (live psui-prv-05a/b).
        let post = self.built_base.is_some();
        let mut inst: Vec<Instance> = Vec::new();
        // A Shell's removed face: filled as well, a khaki at half over what's under it (live 11-01 on the 40 × 20 × 10
        // block: the rim, the walls and the floor through the opening at (173,187,174), (167,179,164) and
        // (146,151,132), live's sRGB blend of (191,180,129) at 0.5; #bcb36e at 0.47 here, within 5 of each).
        // Any other feature's picked face under its preview takes a warm tint (live2 feature-dialogs-1119 rcmp2.png:
        // Extrude's top face, a new pick and a re-edit, reads (129,136,120) mid-face under the see-through preview where
        // ours stayed (96,129,147): #998f52 at half, blended in linear light).
        let shell = self.edit.as_ref().is_some_and(|e| e.history.last.type_id == "shell");
        let removed: Vec<&Reference> = if shell { sel.iter().chain(&acc).filter(|r| changed.contains(r) && matches!(r, Reference::Face(_))).collect() } else { sel.iter().filter(|r| matches!(r, Reference::Face(_))).collect() };
        let mut mesh = noshape_render::MeshData::default();
        for r in removed {
            for b in before.bodies.iter().filter(|b| !b.hidden) {
                let Some(fi) = b.face_refs.iter().position(|f| f == r) else { continue };
                let Some(&(first, count)) = b.mesh.face_ranges.get(fi) else { continue };
                let Some(idx) = b.mesh.indices.get(first as usize..(first + count) as usize) else { continue };
                let base = mesh.positions.len() as u32;
                let mut map = std::collections::HashMap::new();
                for &i in idx {
                    let k = *map.entry(i).or_insert_with(|| {
                        mesh.positions.push(b.mesh.positions[i as usize]);
                        mesh.normals.push(b.mesh.normals.get(i as usize).copied().unwrap_or([0.0, 0.0, 1.0]));
                        mesh.pick_ids.push(0);
                        mesh.positions.len() as u32 - 1 - base
                    });
                    mesh.indices.push(base + k);
                }
            }
        }
        if !mesh.indices.is_empty() {
            let look = &crate::theme::view().highlight;
            let tint = crate::theme::linear(if shell { look.surface } else { look.body });
            let mut i = Instance::new(Drawable::Mesh(self.gpu.uploader().upload_mesh(&mesh))).with_color(tint).unlit().unpickable().ignore_clip().on_top().layer(crate::scene_builder::HIGHLIGHT_FILL_LAYER);
            if post {
                i.compare = noshape_render::scene::compare::POST;
            }
            inst.push(i);
        }
        for lines in [&lines, &outlines] {
            if lines.segments.is_empty() {
                continue;
            }
            let mut i = Instance::new(Drawable::Lines(self.gpu.uploader().upload_lines(lines))).per_primitive_color().unpickable().layer(12);
            if post {
                i.compare = noshape_render::scene::compare::POST;
            }
            // (Its hidden stretches drawn again: a face's whole outline; an edge where the new wall's faces meet it solid,
            // not dashed (qa FEEL-PICKED-EDGE-DASHED-UNDER-PREVIEW: each copy took about half its pixels).)
            inst.push(i.clone().hidden_only());
            inst.push(i);
        }
        if !discs.points.is_empty() {
            let mut i = Instance::new(Drawable::Points(self.gpu.uploader().upload_points(&discs))).per_primitive_color().unpickable().ignore_clip().over_lines().layer(20);
            if post {
                i.compare = noshape_render::scene::compare::POST;
            }
            inst.push(i);
        }
        self.ui.consumed_lines = Some((sel, acc, hov, lit_face, key, inst.clone()));
        inst
    }

    /// Measure graphics (Onshape): the hovered distance as a dashed line between its closest points, or its X (red),
    /// Y (green) and Z (blue) legs.
    pub(super) fn measure_overlay(&mut self) -> Vec<noshape_render::Instance> {
        use noshape_render::{Drawable, Instance};
        let hover = self.measure_hover_shown();
        if hover.is_none() {
            return Vec::new();
        }
        let sel = self.selection.clone();
        // Uploaded once per selection and row (refresh_scene runs on every hover).
        if let Some((s, h, inst)) = &self.ui.measure_lines
            && *s == sel
            && *h == hover
        {
            return inst.iter().cloned().collect();
        }
        let l = self.measure_hover_lines();
        // Out of the scene bounds (qa4 R1): a distance to a default plane can
        // end far out on it.
        let inst = (!l.segments.is_empty()).then(|| Instance::new(Drawable::Lines(self.gpu.uploader().upload_lines(&l))).per_primitive_color().unpickable().ignore_clip().no_bounds().layer(21));
        self.ui.measure_lines = Some((sel, hover, inst.clone()));
        inst.into_iter().collect()
    }

    /// The measure hover that draws: the summary bar's while the panel is closed, the panel's rows while it is open
    /// (a hover the closing panel never ended doesn't stay); none from the selection alone (live "ui (10-23 a)").
    fn measure_hover_shown(&self) -> Option<MeasureHover> {
        if self.edit.is_some() || self.show_mass || self.selection.len() < 2 {
            return None;
        }
        self.ui.measure_hover.clone().filter(|h| h.bar != self.ui.measure_pinned)
    }

    /// The hovered measurement's lines (live feel/measure.json "display_3d"): a black-and-white dashed line between
    /// the closest points; for a component row, the legs from one point to the other dashed in the axis colours,
    /// zero-length ones left out.
    pub(super) fn measure_hover_lines(&self) -> noshape_render::LineData {
        use noshape_render::{LineData, LineSegment};
        let mut l = LineData::default();
        let Some(hover) = self.measure_hover_shown() else { return l };
        // The measurement (`selection_measurement`, off the UI thread): no line until it arrives, which refreshes
        // the scene.
        let Some(results) = self.measure_cache.as_ref().filter(|c| c.selection == self.selection).and_then(|c| c.results.clone()) else { return l };
        let f = |v: glam::DVec3| -> [f32; 3] { v.as_vec3().into() };
        let dashed = |a: glam::DVec3, b: glam::DVec3, color: [u8; 4]| LineSegment { a: f(a), b: f(b), color, pick_id: 0, width: 2.0, style: LineSegment::DASHED | LineSegment::ON_TOP, dash_from: 0.0 };
        for (label, m) in results {
            let noshape_model::regen::measure::Measurement::Distance { a, b, .. } = m else { continue };
            if label != hover.label {
                continue;
            }
            if !hover.legs {
                l.segments.push(dashed(a, b, noshape_scene::view_look::mark([20, 20, 20, 255], crate::theme::view().origin)));
                continue;
            }
            let mut at = a;
            let axes = &crate::theme::view().axis;
            for (axis, color, own) in [(glam::DVec3::X, [0xbd, 0x30, 0x39, 255], axes.x), (glam::DVec3::Y, [0x00, 0x94, 0x00, 255], axes.y), (glam::DVec3::Z, [0x16, 0x51, 0xb0, 255], axes.z)] {
                let color = noshape_scene::view_look::mark(color, own);
                let step = axis * (b - a).dot(axis);
                if step.length() > 1e-9 {
                    l.segments.push(dashed(at, at + step, color));
                    at += step;
                }
            }
        }
        l
    }

    /// Direction of a straight part edge.
    pub(super) fn linear_edge_direction(&self, r: &Reference) -> Option<glam::DVec3> {
        noshape_scene::camera_ops::linear_edge_direction(&self.display, r).or_else(|| noshape_scene::camera_ops::linear_edge_direction(self.ui.preview_before.as_deref()?, r))
    }

    /// Edge menu "Align view with vertical axis": roll the view (keeping
    /// its direction) so the edge points up the screen.
    pub(super) fn align_view_vertical(&mut self, r: &Reference, cx: &mut Context<Self>) {
        let Some(d) = self.linear_edge_direction(r) else { return };
        let Some((fwd, up)) = noshape_scene::camera_ops::align_vertical(&self.viewport.read(cx).camera, d) else { return };
        self.push_camera_history(cx);
        self.viewport.update(cx, |vp, cx| vp.animate_to_direction(fwd, up, cx));
    }

    /// "Section view…" on a part: a plane through its center, facing the view.
    pub(super) fn section_part(&mut self, b: &BodyId, window: &mut Window, cx: &mut Context<Self>) {
        let center = self.display.body(b).and_then(|b| b.bounds).map(|(lo, hi)| (lo + hi) * 0.5).unwrap_or_default();
        let n = -self.viewport.read(cx).camera.forward();
        self.ui.section_dialog = None;
        self.restore_section(&[[n.x, n.y, n.z, n.dot(center)]], window, cx);
        self.open_section_dialog(window, cx);
    }

    /// Whether shown sketch curve `e`'s midpoint `m` (on screen at `s`) lies behind a part: the curve picks through the
    /// parts, its midpoint doesn't (live2 dc574-dblmid-unsel: under the block's top face the line's middle takes the line).
    fn sketch_midpoint_hidden(&mut self, e: &Reference, m: glam::DVec3, s: DVec2, cx: &App) -> bool {
        if let Some((r, at, hidden)) = &self.ui.midpoint_hidden
            && r == e
            && *at == s
        {
            return *hidden;
        }
        let (o, d) = self.viewport.read(cx).ray(s);
        let d = d.normalize_or_zero();
        let t = (m - o).dot(d);
        let hidden = super::face_depths(&self.display, None, o, d).into_iter().any(|f| f < t * (1.0 - 1e-4) - 1e-7);
        self.ui.midpoint_hidden = Some((e.clone(), s, hidden));
        hidden
    }

    pub(super) fn edge_midpoint(&self, r: &Reference) -> Option<glam::DVec3> {
        self.edge_midpoint_along(r).map(|(m, _)| m)
    }

    /// The midpoint of an edge or open sketch curve and the unit direction of the curve there.
    pub(super) fn edge_midpoint_along(&self, r: &Reference) -> Option<(glam::DVec3, glam::DVec3)> {
        let p3 = |a: [f32; 3]| glam::DVec3::new(a[0] as f64, a[1] as f64, a[2] as f64);
        // Open sketch curves have a midpoint too (circles have their center instead).
        let sketch_curve = match r {
            Reference::SketchEntity { sketch, entity } => self.display.sketches.iter().find(|s| s.feature == *sketch).and_then(|s| s.curves.iter().find(|c| c.entity == *entity)).map(|c| c.points.iter().map(|p| p3(*p)).collect::<Vec<_>>()),
            _ => None,
        };
        let sketch_pl = sketch_curve.filter(|pl| pl.len() >= 2 && pl[0].distance(pl[pl.len() - 1]) > 1e-9);
        // A closed part edge (a hole's rim, a cylinder's top circle) has no
        // ends and so no midpoint: live 1698 draws no marker on it and a click
        // picks the edge.
        sketch_pl.into_iter().chain(self.display.bodies.iter().filter_map(|b| {
            let ei = b.edge_refs.iter().position(|x| x == r)?;
            Some(b.mesh.edges.get(ei)?.iter().map(|p| p3(*p)).collect::<Vec<glam::DVec3>>()).filter(|pl| has_ends(pl))
        })).find_map(|pl| {
            let total: f64 = pl.windows(2).map(|w| w[0].distance(w[1])).sum();
            let mut acc = 0.0;
            for w in pl.windows(2) {
                let l = w[0].distance(w[1]);
                if acc + l >= total * 0.5 && l > 0.0 {
                    return Some((w[0].lerp(w[1], (total * 0.5 - acc) / l), (w[1] - w[0]) / l));
                }
                acc += l;
            }
            pl.first().map(|&p| (p, glam::DVec3::ZERO))
        })
    }

    /// Midpoint marker of the hovered edge or sketch curve (no sketch open;
    /// with a dialog open only when its field takes points, like Onshape);
    /// a hovered shown sketch point's disc.
    pub(super) fn midpoint_overlay(&self, cx: &App) -> Vec<noshape_render::Instance> {
        use noshape_render::{Drawable, Instance, PointData};
        let points = self.midpoint_sprites(cx);
        if points.is_empty() {
            return Vec::new();
        }
        let up = self.gpu.uploader();
        let points_at = |points: Vec<noshape_render::PointSprite>, layer: i32| Instance::new(Drawable::Points(up.upload_points(&PointData { points }))).per_primitive_color().unpickable().ignore_clip().layer(layer);
        // (Drawn after the sketches' lit points: on top, its depth hid a hovered sketch point's own lit disc.)
        // (A solid band would cut the ring in two: the ring lies whole on it.)
        let Some(band) = self.midpoint_band_piece(cx).filter(|_| !noshape_scene::view_look::solid_marks()) else { return vec![points_at(points, 22).over_lines()] };
        // Live (hover-matrix-1121 edge-hovered, mid-hovered): the lit edge's band runs over the dark ring, which shows
        // only beside it; a fill sits over the band.
        let (under, over): (Vec<_>, Vec<_>) = points.into_iter().partition(|p| p.color[..3] == [0, 0, 0] && p.style & noshape_render::PointSprite::RING != 0);
        let band = Instance::new(Drawable::Lines(up.upload_lines(&noshape_render::LineData { segments: vec![band] }))).per_primitive_color().unpickable().ignore_clip().no_bounds().over_lines();
        [(!under.is_empty()).then(|| points_at(under, 22)), Some(band), (!over.is_empty()).then(|| points_at(over, 22).over_lines())].into_iter().flatten().collect()
    }

    /// The lit edge's or sketch curve's band again over the ~12 px round its midpoint marker
    /// ([`Self::midpoint_overlay`]): its own pick id and colour, so the band is drawn with its state's look.
    fn midpoint_band_piece(&self, cx: &App) -> Option<noshape_render::LineSegment> {
        use noshape_render::LineSegment;
        let edge = match self.hover.as_ref()? {
            Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint } if self.ui.midpoint_band => &**on,
            r => r,
        };
        let color = match edge {
            Reference::Edge(_) => [0, 0, 0, 255],
            Reference::SketchEntity { sketch, entity } => {
                let sk = self.display.sketches.iter().find(|s| s.feature == *sketch)?;
                noshape_scene::builder::sketch_curve_color(&self.opts, sk, sk.curves.iter().find(|c| c.entity == *entity)?)
            }
            _ => return None,
        };
        let pick_id = *self.built.as_ref()?.picks.ids_for(edge).first()?;
        let (m, dir) = self.edge_midpoint_along(edge)?;
        let vp = self.viewport.read(cx);
        let half = dir * vp.camera.world_per_pixel(vp.size().y) * 6.0;
        Some(LineSegment { a: (m - half).as_vec3().into(), b: (m + half).as_vec3().into(), color, pick_id, width: 5.0, style: LineSegment::CORE | LineSegment::ON_TOP, dash_from: 0.0 })
    }

    /// A hovered vertex at a selected edge's end: that edge's band again over the vertex's disc, 6 px from it along
    /// the edge (live ps-owner-matrix-1124: the selected band orange across a quarter of the 11 px disc).
    pub(super) fn vertex_band_piece(&self, selection: &[Reference], cx: &App) -> Option<noshape_render::Instance> {
        use noshape_render::{Drawable, Instance, LineData, LineSegment};
        let vertex @ Reference::Vertex(_) = self.hover.as_ref()? else { return None };
        let body = self.display.bodies.iter().filter(|b| !b.hidden).find(|b| b.vertex_refs.contains(vertex))?;
        let p = glam::Vec3::from(*body.vertex_refs.iter().position(|v| v == vertex).and_then(|i| body.mesh.vertices.get(i))?);
        let (edge, dir) = body.edge_refs.iter().zip(&body.mesh.edges).filter(|(e, _)| selection.contains(e)).find_map(|(e, line)| {
            let (first, last) = (glam::Vec3::from(*line.first()?), glam::Vec3::from(*line.last()?));
            let next = if first.distance(p) < 1e-6 { line.get(1) } else if last.distance(p) < 1e-6 { line.get(line.len().checked_sub(2)?) } else { None };
            Some((e, (glam::Vec3::from(*next?) - p).normalize_or_zero()))
        })?;
        let pick_id = *self.built.as_ref()?.picks.ids_for(edge).first()?;
        let vp = self.viewport.read(cx);
        let b = p + dir * (vp.camera.world_per_pixel(vp.size().y) * 6.0) as f32;
        let band = LineSegment { a: p.into(), b: b.into(), color: [0, 0, 0, 255], pick_id, width: 5.0, style: LineSegment::ON_TOP, dash_from: 0.0 };
        // After the disc (layer 20).
        Some(Instance::new(Drawable::Lines(self.gpu.uploader().upload_lines(&LineData { segments: vec![band] }))).per_primitive_color().unpickable().ignore_clip().no_bounds().over_lines().layer(21))
    }

    /// [`Self::midpoint_overlay`]'s points.
    pub(super) fn midpoint_sprites(&self, cx: &App) -> Vec<noshape_render::PointSprite> {
        use noshape_render::{LineSegment, PointSprite};
        let mut points = Vec::new();
        let sprite = |m: glam::DVec3, color: u32, size: f32, style: u32| PointSprite { position: m.as_vec3().into(), color: [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255], pick_id: 0, size, style: LineSegment::ON_TOP | style, _pad: 0 };
        // Live (part-studio/qa4-r5-s9-6d, 6e): the midpoint target is an
        // 11 px disc with a thin darker ring 3–4 px out and a light centre:
        // orange while hovered (#f8c488, #c49a6a, #ffd8ac), yellow-orange once
        // selected (#fac012, #c4960b, #ffd65b).
        let marker = |points: &mut Vec<PointSprite>, m: glam::DVec3, look: &noshape_theme::Marker| {
            points.push(sprite(m, look.disc.hex(), 11.0, 0));
            points.push(sprite(m, look.ring.hex(), 8.0, PointSprite::RING));
            points.push(sprite(m, look.center.hex(), 5.0, 0));
        };
        for r in &self.selection {
            if let Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint } = r
                && let Some(m) = self.edge_midpoint(on)
            {
                marker(&mut points, m, &crate::theme::view().point.selected);
            }
        }
        match &self.hover {
            // The hovered midpoint target ([`Self::update_hover`]).
            // Not for Select other's highlight: it isn't a pick under the
            // pointer (Onshape suppresses mouse-move picking while it's open).
            Some(Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint }) if self.sketch.is_none() && self.ui.select_other.is_none() => {
                // Only the point lights, as the hovered marker, on a selected edge with a solid orange centre (user 11-21
                // shots hover-point*, live hover-matrix-1121 mid-paths).
                let look = if self.selection.contains(on) { &crate::theme::view().point.hover_on_selected } else { &crate::theme::view().point.hover };
                match self.edge_midpoint(on) {
                    // (Its band look: the edge hovered's dark marker, live2 hover-matrix-1211.)
                    Some(m) if self.ui.midpoint_band => points.push(sprite(m, crate::theme::view().highlight.edge_middle.hex(), 9.0, PointSprite::RING)),
                    Some(m) => marker(&mut points, m, look),
                    None => {}
                }
            }
            // A shown sketch's point outside sketch mode: a ~10 px light orange disc (live2 11-18 hover-p0 pt.png; at
            // rest a corner isn't drawn). A standalone point or a centre, drawn at rest, lights itself (fs_point). A
            // selected one keeps its selected look (live2 ev1214-sketch-hover-state-matrix, lead 12-14: no hover change).
            Some(r @ Reference::SketchEntity { sketch, entity })
                if self.sketch.is_none()
                    && !self.selection.contains(r)
                    && self.ui.select_other.is_none()
                    && self.ui.hover_pick.as_ref().is_some_and(|t| t.kind == PickKind::SketchPoint && t.reference == *r)
                    && !self.display.sketches.iter().filter(|s| s.feature == *sketch).flat_map(|s| &s.points).any(|p| p.entity == *entity && (p.standalone || p.center)) =>
            {
                if let Some(at) = self.ui.hover_pick.as_ref().and_then(|t| t.anchor) {
                    points.push(sprite(at, crate::theme::view().point.hover.disc.hex(), 10.0, 0));
                }
            }
            // Live (qa4-r5-s9-6a/6b): hovering anywhere on the edge shows a
            // 9 px dark ring at its midpoint, the edge seen through it.
            Some(r @ (Reference::Edge(_) | Reference::SketchEntity { .. }))
                if self.active_field_filter(cx).is_none_or(field_takes_points) && (self.edit.is_none() || self.active_field_filter(cx).is_some()) && self.sketch.is_none() && self.ui.select_other.is_none() =>
            {
                if let Some(m) = self.edge_midpoint(r) {
                    points.push(sprite(m, crate::theme::view().highlight.edge_middle.hex(), 9.0, PointSprite::RING));
                }
            }
            _ => {}
        }
        points
    }

    /// Whether `r` is a spline of a sketch (a B-spline or a fit spline).
    pub(super) fn is_sketch_spline(&self, r: &Reference, cx: &App) -> bool {
        let Reference::SketchEntity { sketch, entity } = r else { return false };
        let Some(f) = self.studio(cx).and_then(|s| s.features.iter().find(|f| f.id == *sketch)) else { return false };
        let Some(noshape_model::ParamValue::Sketch(data)) = f.params.get("sketch") else { return false };
        matches!(data.sketch.kind(noshape_sketch::EntityId(*entity)), Some(noshape_sketch::EntityKind::BSpline | noshape_sketch::EntityKind::FitSpline))
    }

    /// Sets the hover target from the pick under the pointer and returns
    /// whether it changed. Live (behaviours "icons2 midpoint radius", hover-matrix-1121 mid-paths): with the pointer
    /// on an edge in the 9 px square round its midpoint, the midpoint is the target from the first frame, whatever the
    /// approach (a shown sketch curve's: the 5 px pick square); it stays the target over the adjacent faces while the pointer
    /// stays in that square (the edge black).
    /// In sketch mode only a part edge's, with no tool on (live psui walk 5 p1b); never with a field that takes no points.
    /// The edge whose midpoint takes over a hovered vertex: the pointer on it (its line within a pixel) with its pixel
    /// 7.5 px at most from the midpoint each way, 8.5 while that midpoint is lit (live ms558 252 / 256 and vertex-reach-1209's
    /// arc pass: a jump (6.9, 6.0) px off it the midpoint, (7.9, 7.0) the end vertex; along the lit arc the midpoint
    /// there, the vertex at (8.9, 7.0); 3.4 px off the arc the vertex).
    fn midpoint_over_vertex(&self, cx: &App) -> Option<Reference> {
        let vertex = &self.ui.hover_pick.as_ref().filter(|t| t.kind == PickKind::Vertex)?.reference;
        let p = self.ui.pointer?;
        let picks = &self.built.as_ref()?.picks;
        let vp = self.viewport.read(cx);
        // The pick buffer's edge pixels, else the vertex's own edges by their projected lines (a raster may leave the
        // pointer's pixel to the vertex's disc).
        let picked = vp.pick_at_pointer_within(1.0, &|i| picks.get(i).is_none_or(|t| t.kind != PickKind::Edge)).flatten().and_then(|id| picks.get(id)).map(|t| t.reference.clone());
        let edge = picked.or_else(|| self.vertex_edge_within(vertex, p, 1.0, cx))?;
        let mid = self.edge_midpoint(&edge).and_then(|m| vp.project(m))?;
        let lit = matches!(&self.hover, Some(Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint }) if **on == edge);
        in_midpoint_window(mid, p.floor(), if lit { 8.5 } else { 7.5 }).then_some(edge)
    }

    /// Off the part (the pointer over the background or a plane), the edge whose selected midpoint is within
    /// [`MIDPOINT_OFF_PART_PX`] of the pointer's pixel on both axes, its edge out of reach (live2 hm1220-edgepick none-tilt
    /// t1 s99-s106, t2 s73-s78: the click 7.0 px below the bottom edge's midpoint takes it off again; 7 px below the edge
    /// away from it, the plane). One not selected is only reached by way of its edge (hm1225-edgemid-face t1: 6 and 8 px
    /// out from far, the plane; out to 8 px after resting on it).
    fn midpoint_off_part(&self, cx: &App) -> Option<Reference> {
        if self.ui.hover_pick.as_ref().is_some_and(|t| t.kind != PickKind::Plane) {
            return None;
        }
        let at = self.ui.pointer?.floor();
        let picks = &self.built.as_ref()?.picks;
        let vp = self.viewport.read(cx);
        // Edges drawn near the pointer: seen, not behind the part.
        vp.ids_near_pointer(MIDPOINT_OFF_PART_PX + 1.0)
            .into_iter()
            .filter_map(|id| picks.get(id).filter(|t| t.kind == PickKind::Edge))
            .filter_map(|t| {
                let d = (at - vp.project(self.edge_midpoint(&t.reference)?)?.round()).abs();
                (d.x <= MIDPOINT_OFF_PART_PX && d.y <= MIDPOINT_OFF_PART_PX).then(|| (t.reference.clone(), d.length_squared()))
            })
            .filter(|(e, _)| self.selection.iter().any(|r| matches!(r, Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint } if **on == *e)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(e, _)| e)
    }

    /// Whether `vertex` is an end of `edge`.
    fn vertex_ends_edge(&self, vertex: &Reference, edge: &Reference) -> bool {
        self.display.bodies.iter().any(|b| {
            let (Some(vi), Some(ei)) = (b.vertex_refs.iter().position(|v| v == vertex), b.edge_refs.iter().position(|e| e == edge)) else { return false };
            let (Some(at), Some(line)) = (b.mesh.vertices.get(vi), b.mesh.edges.get(ei)) else { return false };
            let at = glam::Vec3::from(*at);
            [line.first(), line.last()].into_iter().flatten().any(|q| glam::Vec3::from(*q).distance(at) < 1e-6)
        })
    }

    /// An edge ending at `vertex` whose projected line (at least a pixel long) passes within `px` of the pointer `p`.
    fn vertex_edge_within(&self, vertex: &Reference, p: DVec2, px: f64, cx: &App) -> Option<Reference> {
        let body = self.display.bodies.iter().filter(|b| !b.hidden).find(|b| b.vertex_refs.contains(vertex))?;
        let at = glam::Vec3::from(*body.vertex_refs.iter().position(|v| v == vertex).and_then(|i| body.mesh.vertices.get(i))?);
        let vp = self.viewport.read(cx);
        let near = |a: DVec2, b: DVec2| {
            let ab = b - a;
            let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            (a + ab * t).distance(p) <= px
        };
        body.edge_refs.iter().zip(&body.mesh.edges).find_map(|(e, line)| {
            let ends = [line.first()?, line.last()?];
            ends.iter().any(|q| glam::Vec3::from(**q).distance(at) < 1e-6).then_some(())?;
            let pts: Vec<DVec2> = line.iter().map(|q| vp.project(glam::Vec3::from(*q).as_dvec3())).collect::<Option<_>>()?;
            // Seen end-on (live dov357: a block's vertical edge from Top) it has no pixels to point at.
            let long = pts.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>() >= 1.0;
            (long && pts.windows(2).any(|w| near(w[0], w[1]))).then(|| e.clone())
        })
    }

    /// The pointer came onto (`on`) or left the list's row of `r`. Leaving clears only this row's hover: going row to row
    /// the next row's enter may come first.
    pub(super) fn hover_from_row(&mut self, r: &Reference, on: bool, cx: &mut Context<Self>) {
        if on {
            self.ui.row_hover = Some(r.clone());
        } else if self.ui.row_hover.as_ref() == Some(r) {
            self.ui.row_hover = None;
        }
        if on == (self.hover.as_ref() == Some(r)) {
            return;
        }
        self.hover = on.then(|| r.clone());
        self.refresh_scene(false, cx);
    }

    /// The part edge that hides `edge` from end to end, the nearest to the viewer.
    fn edge_in_front(&self, edge: &Reference, cx: &App) -> Option<Reference> {
        const SAME_PLACE_PX: f64 = 0.15;
        let vp = self.viewport.read(cx);
        let point = |q: &[f32; 3]| glam::Vec3::from(*q).as_dvec3();
        let depth = |p: glam::DVec3| (p - vp.camera.eye()).dot(vp.camera.forward());
        let same = |a: DVec2, b: DVec2| a.distance(b) <= SAME_PLACE_PX;
        let line = self.display.bodies.iter().find_map(|b| b.mesh.edges.get(b.edge_refs.iter().position(|e| e == edge)?))?;
        let (start, end) = (vp.project(point(line.first()?))?, vp.project(point(line.last()?))?);
        let middle = self.edge_midpoint(edge)?;
        let (at, own) = (vp.project(middle)?, depth(middle));
        let edges = self.display.bodies.iter().filter(|b| !b.hidden).flat_map(|b| b.edge_refs.iter().zip(&b.mesh.edges));
        edges
            .filter_map(|(r, l)| {
                let a = vp.project(point(l.first()?))?;
                if *r == *edge || !(same(a, start) || same(a, end)) {
                    return None;
                }
                let other = if same(a, start) { end } else { start };
                let m = self.edge_midpoint(r).filter(|_| l.last().and_then(|q| vp.project(point(q))).is_some_and(|b| same(b, other)))?;
                (vp.project(m).is_some_and(|q| same(q, at)) && depth(m) < own - 1e-7).then(|| (depth(m), r))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, r)| r.clone())
    }

    pub(super) fn update_hover(&mut self, cx: &App) -> bool {
        // The view, left for a list's row in one move, says so after the row lit.
        if self.ui.row_hover.is_some() && self.hover == self.ui.row_hover && self.ui.hover_pick.is_none() && !self.viewport.read(cx).pointer_inside() {
            self.ui.midpoint_armed = None;
            return false;
        }
        let raw = self.ui.hover_pick.as_ref().map(|t| t.reference.clone());
        // A shown sketch's line or arc takes its midpoint as a part edge does (live hover-matrix-1121 ps/sketch-linemid-*,
        // sketch-arc-*: a click there selects the midpoint); another sketch's too with Select in a sketch (live2
        // hms1215-offset-c s64: Sketch 1's edge clicked at its middle in Sketch 2, a Point readout).
        let sketch_tool = self.sketch.as_ref().map(|s| s.tool);
        let own = self.sketch.as_ref().map(|s| s.feature);
        let other_sketch_curve = |t: &PickTarget| {
            t.kind == PickKind::SketchCurve
                && (sketch_tool.is_none() || (sketch_tool == Some(crate::sketch_mode::Tool::Select) && matches!(t.reference, Reference::SketchEntity { sketch, .. } if Some(sketch) != own)))
        };
        let raw_edge = self.ui.hover_pick.as_ref().filter(|t| matches!(t.kind, PickKind::Edge) || other_sketch_curve(t)).map(|t| t.reference.clone());
        // In a sketch the front one of two edges drawn at one place, whichever the pick gave (live2 hm1224-edgemid2, em2-mini
        // s88).
        let front = raw_edge.as_ref().filter(|_| sketch_tool.is_some()).and_then(|e| self.edge_in_front(e, cx));
        let (raw, raw_edge) = if front.is_some() { (front.clone(), front) } else { (raw, raw_edge) };
        // The Dimension, Coincident and Midpoint tools take a part edge's too, straight or an arc (live2 hm1223-edgemid,
        // hm1223-userflow6 s189).
        let on_part_edge = matches!(raw_edge.as_ref().or(self.ui.midpoint_armed.as_ref()), Some(Reference::Edge(_)));
        let takes_mids = |t| t == crate::sketch_mode::Tool::Select || (on_part_edge && takes_edge_midpoints(t));
        let points_ok = sketch_tool.is_none_or(takes_mids) && self.active_field_filter(cx).is_none_or(field_takes_points) && !self.inference_applies(cx);
        let raw_edge = raw_edge.or_else(|| if points_ok && self.sketch.is_none() { self.midpoint_over_vertex(cx).or_else(|| self.midpoint_off_part(cx)) } else { None });
        // Out of the graphics nothing snaps (HOVER-VERTEX-STAYS: the pointer's last place inside kept an armed edge's
        // midpoint lit after it left).
        // (Over a vertex only `midpoint_over_vertex`'s window: an armed midpoint's would take it to 9 px.)
        let on_vertex = self.ui.hover_pick.as_ref().is_some_and(|t| t.kind == PickKind::Vertex);
        let edge = raw_edge.clone().filter(|_| points_ok).or_else(|| self.ui.midpoint_armed.clone().filter(|_| !on_vertex));
        let in_window = points_ok
            && self.viewport.read(cx).pointer_inside()
            && match (&edge, self.ui.pointer) {
                // A shown sketch spline has none (live pk-ps-spline-z20: the spline taken 2.7 px from its middle).
                (Some(e), Some(p)) if !self.is_sketch_spline(e, cx) => {
                    let curve = matches!(e, Reference::SketchEntity { .. });
                    let mid = self.edge_midpoint(e).and_then(|m| self.viewport.read(cx).project(m).map(|s| (m, s)));
                    mid.is_some_and(|(m, s)| if curve {
                        in_midpoint_window(s, p, SKETCH_MIDPOINT_WINDOW_PX) && !(self.sketch.is_none() && self.sketch_midpoint_hidden(e, m, s, cx))
                    } else if sketch_tool.is_some() {
                        at_tool_midpoint(s, p)
                    } else {
                        at_edge_midpoint(s, p)
                    })
                }
                _ => false,
            };
        let on_part = self.ui.hover_pick.as_ref().filter(|t| matches!(t.kind, PickKind::Vertex | PickKind::Edge | PickKind::Origin)).map(|t| &t.reference);
        let by_origin = edge.as_ref().filter(|_| in_window).or(on_part).zip(self.ui.pointer).and_then(|(r, p)| self.origin_before(r, p, cx));
        let in_window = in_window && by_origin.is_none();
        // (A sketch point lying on the Origin stays the pick there.)
        let by_origin = by_origin.filter(|_| !self.ui.hover_pick.as_ref().is_some_and(|t| t.kind == PickKind::SketchPoint));
        // A selected sketch line clicked and followed to its middle keeps the line there; reached from elsewhere (its end,
        // a face), even lit on the way, the midpoint takes it (live2 hm1216-lmid/lmid2: the click there removes the line,
        // or adds the midpoint; lkind s34: the selected midpoint goes).
        let along_selected = self.ui.hover_pick.as_ref().is_some_and(|t| t.kind == PickKind::SketchCurve)
            && raw_edge.as_ref().is_some_and(|e| self.hover.as_ref() == Some(e) && self.ui.clicked_still_hovered.as_ref() == Some(e) && self.selection.contains(e));
        let (snap, armed) = midpoint_hover_step(self.ui.midpoint_armed.is_some(), points_ok && raw_edge.is_some(), in_window && !along_selected);
        let target = match edge.clone().filter(|_| snap) {
            Some(e) => Some(Reference::Implicit { on: Box::new(e), inference: noshape_model::reference::Inference::Midpoint }),
            None => by_origin.or(raw),
        };
        self.ui.midpoint_armed = if snap { edge } else if armed { raw_edge } else { None };
        if target != self.hover && target != self.ui.clicked_still_hovered {
            self.ui.clicked_still_hovered = None;
        }
        if target != self.hover {
            let at = self.viewport.read(cx).pointer_position();
            if self.ui.hover_set_at.is_none_or(|p| p.distance(at) > 1.0) {
                self.ui.hover_left = self.hover.clone();
                self.ui.hover_set_at = Some(at);
            }
        }
        // Live2 hover-matrix-1211 (Measure, edge midpoint): the look is set on arrival and holds; the disc when the
        // edge (or a vertex of it) was hovered where the pointer was before, else the edge's band and the dark marker.
        if let Some(Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint }) = &target
            && target != self.hover
        {
            let from_edge = match &self.ui.hover_left {
                Some(e @ Reference::Edge(_)) => e == &**on,
                Some(v @ Reference::Vertex(_)) => self.vertex_ends_edge(v, on),
                _ => false,
            };
            // Live2 hm1225-edgemid-move (two takes): with nothing open a jump to 2 or 4 px beside the middle lights the edge
            // the same way, coming in pixel by pixel the disc at once.
            let jumped = || {
                let mid = self.edge_midpoint(on).and_then(|m| self.viewport.read(cx).project(m));
                self.sketch.is_none() && self.edit.is_none() && matches!(**on, Reference::Edge(_)) && mid.is_some_and(|m| self.ui.pointer_before.is_none_or(|p| !at_edge_midpoint(m, p)))
            };
            self.ui.midpoint_band = !from_edge && (self.ui.measure_pinned || jumped());
            self.ui.midpoint_band_at = self.ui.pointer;
        }
        // (The next move, even of a pixel, leaves the disc alone; Measure's band holds.)
        let band_over = self.ui.midpoint_band && !self.ui.measure_pinned && target == self.hover && self.ui.pointer != self.ui.midpoint_band_at;
        if band_over {
            self.ui.midpoint_band = false;
        }
        let changed = target != self.hover || band_over;
        if changed {
            noshape_render::perf::arm_frame_milestone(noshape_render::perf::HOVER_DRAWN);
        }
        self.hover = target;
        self.follow_use_middle(cx);
        changed
    }

    /// With Use an edge lit within a click's reach of its middle stays lit, over the faces beside it too, until the
    /// pointer leaves that reach (live2 hm1220-edgepick-use-iso/-tilt, two takes each: 9 px below the middle, reached
    /// from the edge, it is lit and gives the point; 9 px above, reached from the face, the face). True when it is let go.
    pub(super) fn follow_use_middle(&mut self, cx: &App) -> bool {
        let kept = self.ui.use_middle.take();
        if self.sketch.as_ref().is_none_or(|s| s.tool != crate::sketch_mode::Tool::Use) {
            return false;
        }
        let edge = match &self.hover {
            Some(e @ Reference::Edge(_)) => Some(e.clone()),
            _ => kept.clone(),
        };
        self.ui.use_middle = edge.filter(|e| self.viewport.read(cx).pointer_inside() && self.at_use_middle(e, cx));
        kept.is_some() && self.ui.use_middle.is_none()
    }

    /// Whether a Use click at the pointer takes `edge`'s middle.
    pub(super) fn at_use_middle(&self, edge: &Reference, cx: &App) -> bool {
        let vp = self.viewport.read(cx);
        self.edge_midpoint(edge).and_then(|m| vp.project(m)).is_some_and(|m| at_use_midpoint(m, vp.pointer_position()))
    }

    // ------------------------------------------------------------ S toolbar

    /// S: the shortcut toolbar at the cursor (feature tools; sketch tools
    /// in a sketch). In a sketch S re-opens it at the cursor (live
    /// sketch/38–39); elsewhere S again closes it. Esc closes it too.
    /// The S key: live opens the toolbar at the pointer over the graphics and over the lists beside them
    /// (pl383-rename-dblclick), not over the tab bar or the toolbar above.
    /// With a feature's dialog open too (live ks585-s-toolbar-pointer: over Fillet).
    pub(super) fn shortcut_toolbar_key(&mut self, window: &Window, cx: &mut Context<Self>) {
        let vp = self.viewport.read(cx);
        if !vp.pointer_inside() {
            let (origin, size, mouse) = (vp.origin(), vp.size(), window.mouse_position());
            let rel = DVec2::new(f64::from(f32::from(mouse.x - origin.x)), f64::from(f32::from(mouse.y - origin.y)));
            if rel.y < 0. || rel.y > size.y || rel.x > size.x {
                return;
            }
            self.ui.pointer = Some(rel);
        }
        self.open_mini_toolbar(cx);
    }

    /// S opens the toolbar at the pointer; a second S keeps it open (live2 ev1214-fl-f2-on-selected-extrude-row: "Boss"
    /// typed over the feature list, its two s 40 ms apart, leaves it open).
    pub(super) fn open_mini_toolbar(&mut self, cx: &mut Context<Self>) {
        // Its tools may have changed in Preferences › Shortcut toolbars.
        self.ui.toolbar = super::toolbar_prefs::ToolbarPrefs::load();
        let at = self.ui.pointer.unwrap_or_else(|| self.viewport.read(cx).size() * 0.5);
        self.ui.mini_toolbar = Some(at);
        cx.notify();
    }

    /// The S shortcut toolbar (`.os-mini-toolbar-panel`, the same panel as
    /// the assembly's: live dom/assembly-shortcut-toolbar.json, behaviours
    /// "S key", qa5 STB1): left = cursor x + 10, top = cursor y − 30; 30 px
    /// tools (20 px icons, radius 3, hover `#eaeaea`) at a 34 px pitch, five
    /// per row, rows touching, 3.5 px side padding inside a 1 px #ccc border
    /// (175 × 62); on rgba(255,255,255,.95), square corners, a 0 5 10 shadow
    /// and no tooltips.
    pub(super) fn render_mini_toolbar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let at = self.ui.mini_toolbar?;
        let btn = |id: SharedString, icon: SharedString, cx: &App| {
            noshape_ui::quick_tool(id).child(crate::assets::icon(&icon, 20., cx))
        };
        let mut buttons: Vec<AnyElement> = Vec::new();
        if self.sketch.is_some() {
            for item in super::shortcut_cmds::sketch_shortcut_toolbar(&self.ui.toolbar) {
                let tool = match item {
                    super::shortcut_cmds::SketchShortcut::Tool(t) => t,
                    super::shortcut_cmds::SketchShortcut::Command(name, icon) => {
                        buttons.push(
                            btn(SharedString::from(format!("mini-{icon}")), crate::assets::icon_path(icon), cx)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                                        cx.stop_propagation();
                                        this.ui.mini_toolbar = None;
                                        match name {
                                            "Section view" => this.toggle_section(window, cx),
                                            "Measure" => {
                                                this.ui.measure_pinned = !this.ui.measure_pinned;
                                                this.ui.measure_keyboard_left = false;
                                                this.set_show_mass(false, cx);
                                            }
                                            "Mass and section properties" => this.open_mass(cx),
                                            _ => {
                                                window.focus(&this.focus, cx);
                                                this.toggle_construction(window, cx);
                                            }
                                        }
                                        cx.notify();
                                    }),
                                )
                                .into_any_element(),
                        );
                        continue;
                    }
                    super::shortcut_cmds::SketchShortcut::Feature(id) => {
                        buttons.push(
                            btn(SharedString::from(format!("mini-{id}")), feature_icon(id), cx)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                                        cx.stop_propagation();
                                        this.ui.mini_toolbar = None;
                                        this.start_feature(id, window, cx);
                                    }),
                                )
                                .into_any_element(),
                        );
                        continue;
                    }
                };
                buttons.push(
                    btn(SharedString::from(format!("mini-{}", tool.icon())), tool.icon().into(), cx)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                this.ui.mini_toolbar = None;
                                window.focus(&this.focus, cx);
                                this.activate_tool(tool, window, cx);
                                cx.notify();
                            }),
                        )
                        .into_any_element(),
                );
            }
        } else {
            for id in self.ui.toolbar.shortcut_tools() {
                let Some(t) = noshape_model::features::get(&id) else { continue };
                let id: &'static str = t.id;
                buttons.push(
                    btn(SharedString::from(format!("mini-{id}")), feature_icon(id), cx)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                this.ui.mini_toolbar = None;
                                this.start_feature(id, window, cx);
                            }),
                        )
                        .into_any_element(),
                );
            }
        }
        // Kept inside the view (live ks585-s-toolbar-pointer): 30 px tools at a 34 px pitch, five per row.
        let (cols, n_rows) = (buttons.len().min(5) as f32, buttons.len().div_ceil(5) as f32);
        let size = noshape_ui::quick_size(buttons.len(), (9. + cols * 34. - 4., 2. + n_rows * 30.));
        let view = self.viewport.read(cx).page_size();
        let left = (at.x as f32 + 10.).min(view.x as f32 - size.0).max(0.);
        let top = (at.y as f32 - 30.).min(view.y as f32 - size.1).max(0.);
        Some(
            div()
                .id("mini-toolbar")
                .debug_selector(|| "mini-toolbar".into())
                .occlude()
                .absolute()
                .left(px(left))
                .top(px(top))
                // Live (behaviours "S key", sketch/38): 175 × 62 with its 1 px #ccc border, two rows of 30 px buttons.
                .px(noshape_ui::spaced(3.5))
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .bg(noshape_ui::role::part_studio_quick_fill())
                .map(noshape_ui::form_edge)
                .map(noshape_ui::quick_bar)
                .child(noshape_ui::quick_rows(buttons, 4., 0.))
                .into_any_element(),
        )
    }

    // ------------------------------------------------------------ feature list

    /// Search box at the top of the feature list (created on first render).
    pub(super) fn ensure_filter_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.filter.is_some() {
            return;
        }
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Filter by name or type"));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => {
                // No `cx.notify()`: the field's own notification already
                // re-renders the Part Studio (its ancestor) with the new query,
                // and of its cached slices only the rows need it.
                this.ui.filter_query = st.read(cx).value().to_string();
                this.filter_rows_changed(cx);
            }
            InputEvent::PressEnter { .. } => window.focus(&this.focus, cx),
            _ => {}
        });
        self.ui.filter = Some((st, sub));
    }

    pub(super) fn set_filter(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.filter_query = text.to_string();
        if let Some((st, _)) = &self.ui.filter {
            st.update(cx, |s, cx| s.set_value(text.to_string(), window, cx));
        }
        cx.notify();
    }

    /// Feature list click with Onshape's additive / Shift-range rules.
    pub(super) fn click_feature(&mut self, id: FeatureId, shift: bool, cx: &mut Context<Self>) {
        // Mass properties' reference field takes a mate connector's row
        // (live ui-mass/07).
        if self.show_mass && self.ui.mass_ref_active {
            if let Some(c) = self.display.connectors.iter().find(|c| matches!(c.reference, Reference::MateConnector { feature, .. } if feature == id)) {
                self.ui.mass_reference = Some(c.reference.clone());
                cx.notify();
            }
            return;
        }
        let order: Vec<FeatureId> = self.studio(cx).map(|s| s.features.iter().map(|f| f.id).collect()).unwrap_or_default();
        let from_top = shift && (self.ui.anchor.is_none() || (self.selected_features.is_empty() && self.selection.is_empty()));
        if self.selected_features.is_empty() {
            self.ui.feature_pick_at = self.selection.len();
        }
        self.selected_features = if !shift {
            interaction::list_click(&order, &self.selected_features, None, &id, false)
        } else if from_top {
            // Live: Shift with nothing selected takes the list from its top: the default geometry, then the features.
            for r in [Reference::Origin, Reference::Plane(noshape_model::reference::DatumPlane::Top), Reference::Plane(noshape_model::reference::DatumPlane::Front), Reference::Plane(noshape_model::reference::DatumPlane::Right)] {
                if !self.selection.contains(&r) {
                    self.selection.push(r);
                }
            }
            list_shift_click(&order, &self.selected_features, order.first(), &id)
        } else {
            list_shift_click(&order, &self.selected_features, self.ui.anchor.as_ref(), &id)
        };
        self.ui.selected_folder = None;
        self.ui.fresh_folder = None;
        self.ui.anchor = Some(id);
        self.ui.part_anchor = None;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The default geometry rows from Origin through `last` join the selection (Shift on a default plane's row with no
    /// feature row as anchor: live mi54-preselect s3, Part 1 selected, Shift on Right: Origin, Top, Front and Right too).
    pub(super) fn select_defaults_through(&mut self, last: &Reference, cx: &mut Context<Self>) {
        use noshape_model::reference::DatumPlane;
        for r in [Reference::Origin, Reference::Plane(DatumPlane::Top), Reference::Plane(DatumPlane::Front), Reference::Plane(DatumPlane::Right)] {
            let end = r == *last;
            if !self.selection.contains(&r) {
                self.selection.push(r);
            }
            if end {
                break;
            }
        }
        self.ui.part_anchor = None;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Drop of dragged features onto a folder row (live qa4 r5 s8 (6)): they
    /// become its first children, moved to the folder's place in the list
    /// (an empty folder's: where it is listed). One undo step; the same
    /// order check as a drop between rows.
    pub(super) fn drop_into_folder(&mut self, dragged: FeatureId, folder: u32, at_end: bool, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        let moving = self.dragged_features(dragged, cx);
        let inside: Vec<FeatureId> = studio.folder_features(folder).into_iter().filter(|f| !moving.contains(f)).collect();
        // Live (feel/featurelist.json): onto a collapsed folder's middle the features go to its end; below an
        // expanded folder's middle they become its first.
        let first = if at_end { inside.last() } else { inside.first() };
        let empty_after = studio.folder(folder).and_then(|f| f.after);
        let (to, after) = match first {
            Some(f) => (studio.index_of(*f), at_end),
            None => match empty_after {
                Some(a) => (studio.index_of(a), true),
                None => (Some(0), false),
            },
        };
        let current: Vec<FeatureId> = studio.features.iter().map(|f| f.id).collect();
        // Live (qa4 round 5 v3 s8, REORDER-INVALID): a move above a
        // dependency is done; the feature then fails on its missing selection.
        let order = to.and_then(|to| interaction::reordered_at(&studio.features, &moving, to, after)).unwrap_or(current);
        let along = self.dragged_folder(cx);
        if along.is_some_and(|f| !studio.folder_fits_in(f, Some(folder))) {
            return;
        }
        let desc = noshape_ops::studio::move_description(studio, &moving);
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, &desc, cx, |ps| {
                noshape_ops::studio::reorder(ps, &order, &moving, false);
                move_into(ps, &moving, along, Some(folder));
                // A folder with features is placed by them.
                if let Some(fd) = ps.folder_mut(folder) {
                    fd.after = None;
                }
            });
        });
    }

    /// Drop of dragged features above or below a folder row (live: a collapsed folder's top and bottom thirds, an
    /// expanded one's top half): before its first feature or after its last, in the folder's own parent.
    pub(super) fn drop_beside_folder(&mut self, dragged: FeatureId, folder: u32, below: bool, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        let moving = self.dragged_features(dragged, cx);
        let inside: Vec<FeatureId> = studio.folder_features(folder).into_iter().filter(|f| !moving.contains(f)).collect();
        let Some(&edge) = (if below { inside.last() } else { inside.first() }) else {
            return self.drop_into_folder(dragged, folder, true, cx);
        };
        let parent = studio.folder(folder).and_then(|f| f.parent);
        let Some(to) = studio.index_of(edge) else { return };
        let Some(order) = interaction::reordered_at(&studio.features, &moving, to, below) else { return };
        let along = self.dragged_folder(cx);
        if along.is_some_and(|f| !studio.folder_fits_in(f, parent)) {
            return;
        }
        let below_bar = !below && studio.rollback == Some(to);
        let desc = noshape_ops::studio::move_description(studio, &moving);
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, &desc, cx, |ps| {
                noshape_ops::studio::reorder(ps, &order, &moving, below_bar);
                move_into(ps, &moving, along, parent);
            });
        });
    }

    /// A row let go over Default geometry: nothing, unless the list scrolled there under the still pointer; then it drops
    /// at its line, carried off with the list (live2 hm1222-listdrag2).
    pub(super) fn drop_on_default_geometry(&mut self, d: &FeatureDrag, cx: &mut Context<Self>) {
        let slot = self.ui.feature_drop.take();
        let scrolled = (f32::from(self.ui.list_scroll.offset().y) - self.ui.feature_drop_scroll).abs() > 0.5;
        let Some((row, after)) = slot.filter(|_| scrolled) else { return cx.notify() };
        match d.folder {
            Some(f) => self.drop_folder_at(f, row, after, cx),
            None => self.drop_features(d.id, row, after, cx),
        }
    }

    /// Drop of dragged features onto the row at `to`: moves every selected
    /// feature when the dragged one is selected. Live (qa4 round 5 v3 s8):
    /// a move above a feature's dependencies is done all the same; the
    /// feature then fails on its missing selection.
    pub(super) fn drop_features(&mut self, dragged: FeatureId, to: usize, after: bool, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        let moving = self.dragged_features(dragged, cx);
        let Some(order) = interaction::reordered_at(&studio.features, &moving, to, after) else { return };
        let before = if after { Some(to) } else { to.checked_sub(1) };
        self.ui.row_tip_target_held = before.and_then(|b| studio.features.get(b)).filter(|f| !moving.contains(&f.id)).map(|f| (f.id, moving.clone()));
        let steps = self.ui.feature_drop_x.take().map_or(0, |(x0, x)| (x / LIST_LEVEL_PX).floor() as i32 - (x0 / LIST_LEVEL_PX).floor() as i32);
        let folder = drop_folder(studio, &moving, to, after, steps);
        let along = self.dragged_folder(cx);
        if along.is_some_and(|f| !studio.folder_fits_in(f, folder)) {
            return;
        }
        // Before the bar's first rolled-back row: below the bar.
        let below_bar = !after && studio.rollback == Some(to);
        let desc = noshape_ops::studio::move_description(studio, &moving);
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, &desc, cx, |ps| {
                // Their folder first: the order keeps each folder's features together.
                move_into(ps, &moving, along, folder);
                noshape_ops::studio::reorder(ps, &order, &moving, below_bar);
            });
        });
    }

    /// A dragged folder dropped (live2 11-14, feel/nest-drags-single.png): its features move together, `to` (a row and
    /// whether after it) placing them, and the folder goes into `parent`. Past four levels, or into itself, nothing
    /// happens (the drag showed a red line).
    pub(super) fn move_folder(&mut self, folder: u32, parent: Option<u32>, to: Option<(usize, bool)>, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        if !studio.folder_fits_in(folder, parent) {
            return;
        }
        let moving = studio.folder_features(folder);
        let order = to.and_then(|(to, after)| interaction::reordered_at(&studio.features, &moving, to, after));
        let below_bar = to.is_some_and(|(to, after)| !after && studio.rollback == Some(to));
        let desc = noshape_ops::studio::move_description(studio, &moving);
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, &desc, cx, |ps| {
                if let Some(order) = &order {
                    noshape_ops::studio::reorder(ps, order, &moving, below_bar);
                }
                if let Some(f) = ps.folder_mut(folder) {
                    f.parent = parent;
                }
            });
        });
    }

    /// A dragged folder dropped between feature rows: into the folder the drop lands in ([`drop_folder`]).
    pub(super) fn drop_folder_at(&mut self, folder: u32, to: usize, after: bool, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        let moving = studio.folder_features(folder);
        let steps = self.ui.feature_drop_x.take().map_or(0, |(x0, x)| (x / LIST_LEVEL_PX).floor() as i32 - (x0 / LIST_LEVEL_PX).floor() as i32);
        let parent = drop_folder(studio, &moving, to, after, steps);
        self.move_folder(folder, parent, Some((to, after)), cx);
    }

    /// A dragged folder dropped on folder row `target`: into it at its end (`zone` 1), or beside it in its parent.
    pub(super) fn drop_folder_on_folder(&mut self, folder: u32, target: u32, zone: u8, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        if folder == target {
            return;
        }
        let moving = studio.folder_features(folder);
        let inside: Vec<FeatureId> = studio.folder_features(target).into_iter().filter(|f| !moving.contains(f)).collect();
        let edge = |last: bool| if last { inside.last() } else { inside.first() }.and_then(|f| studio.index_of(*f));
        let (parent, to) = match zone {
            0 => (studio.folder(target).and_then(|f| f.parent), edge(false).map(|i| (i, false))),
            2 => (studio.folder(target).and_then(|f| f.parent), edge(true).map(|i| (i, true))),
            _ => (Some(target), edge(true).map(|i| (i, true))),
        };
        self.move_folder(folder, parent, to, cx);
    }

    /// What a drag of `pressed` carries (live feel/featurelist.json): the selected features and the pressed row, in
    /// list order (pressing doesn't clear the selection), and a selected folder's features.
    pub(super) fn dragged_features(&self, pressed: FeatureId, cx: &App) -> Vec<FeatureId> {
        let Some(studio) = self.studio(cx) else { return vec![pressed] };
        let inside = self.dragged_folder(cx).map(|f| studio.folder_features(f)).unwrap_or_default();
        studio.features.iter().map(|f| f.id).filter(|f| *f == pressed || self.selected_features.contains(f) || inside.contains(f)).collect()
    }

    /// A folder row's drag carries the folder with its features (live2 11-14); the folders it can't go into turn the drop
    /// line red. Selected beside features it goes as they do ("2 items" whichever row is dragged: live2 12-23, Fillet 2
    /// and New folder (2)).
    pub(super) fn folder_drag(&self, id: u32, cx: &App) -> Option<FeatureDrag> {
        let s = self.studio(cx)?;
        let inside = s.folder_features(id);
        let first = *inside.first()?;
        let beside: Vec<FeatureId> = self.selected_features.iter().copied().filter(|f| !inside.contains(f)).collect();
        if let Some(f) = beside.first().filter(|_| self.dragged_folder(cx) == Some(id)) {
            return Some(FeatureDrag { id: *f, name: format!("{} items", beside.len() + 1).into(), folder: None, refused: Default::default() });
        }
        let refused = s.folders.iter().map(|f| f.id).filter(|t| !s.folder_fits_in(id, Some(*t))).collect();
        Some(FeatureDrag { id: first, name: s.folder(id)?.name.clone().into(), folder: Some(id), refused: std::rc::Rc::new(refused) })
    }

    /// The selected folder, which a feature row's drag carries whole (live fl364-folder-drag-out s16: Extrude 2 dragged
    /// out of its selected folder takes the folder below Sketch 3).
    pub(super) fn dragged_folder(&self, cx: &App) -> Option<u32> {
        let studio = self.studio(cx)?;
        self.ui.selected_folder.filter(|f| !studio.folder_features(*f).is_empty())
    }

    /// "Show dependencies": parents above the arrow, children below.
    pub(super) fn render_dependencies(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(r) = self.ui.plane_dependencies.clone() {
            return self.render_plane_dependencies(&r, cx);
        }
        let id = self.ui.dependencies?;
        let studio = self.studio(cx)?;
        let idx = studio.index_of(id)?;
        let name = studio.features[idx].name.clone();
        let names = |ids: Vec<FeatureId>| -> Vec<(FeatureId, String, String)> { ids.into_iter().filter_map(|i| studio.feature(i).map(|f| (i, f.name.clone(), f.type_id.clone()))).collect() };
        let parents = names(interaction::feature_dependencies(&studio.features, idx));
        let children = names(interaction::feature_dependents(&studio.features, idx));
        let this_row = (id, name.clone(), studio.features[idx].type_id.clone());
        // Under-defined sketches carry the feature list's blue badge here too (live part-studio/685).
        let underdefined: std::collections::HashSet<FeatureId> =
            parents.iter().chain(children.iter()).chain(std::iter::once(&this_row)).map(|r| r.0).filter(|f| self.display.feature_state(*f).is_some_and(|s| s.underdefined)).collect();
        // Onshape (live): 300 px panel at the dialog position; 26 px rows
        // (15 px feature icon, 12 px name); the parents, a ▲ separator
        // ("Features used by …"), the feature, a ▼ separator ("Features
        // using …"), the children. Hovering a row highlights its geometry.
        let row = |(fid, n, ty): (FeatureId, String, String), cx: &mut Context<Self>| {
            h_flex()
                .id(SharedString::from(format!("dep-{fid}")))
                .h(noshape_ui::md(26.))
                .bg(noshape_ui::role::part_studio_dependency())
                .map(noshape_ui::untinted)
                .cursor_pointer()
                .map(noshape_ui::list_item)
                .map(|d| noshape_ui::room_beside(d, 5.))
                .hover(|d| d.bg(noshape_ui::role::row_hover()))
                // Live (part-studio/685): the feature list's full-colour icons (15 px ink, .8)
                // and its under-defined badge (12 px, 8 px in from the icon's top-left).
                .child(
                    div().w(noshape_ui::text_width(25.)).flex().justify_center().child(
                        div()
                            .relative()
                            .child(div().opacity(noshape_ui::whole(0.8)).child(crate::ui::marked_icon(&feature_icon(&ty), crate::ui::LIST_ICON, crate::ui::LIST_ICON, underdefined.contains(&fid).then_some(crate::ui::IconMark::Open), cx)))
                            .when(underdefined.contains(&fid), |d| d.child(crate::ui::underdefined_mark((8., 8.), cx))),
                    ),
                )
                .child(div().px(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(n))
                .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                    this.ui.list_hover = h.then_some(fid);
                    this.refresh_scene(false, cx);
                }))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.selected_features = vec![fid];
                    this.refresh_scene(false, cx);
                    cx.notify();
                }))
                .into_any_element()
        };
        let separator = |idn: &'static str, up: bool, tip: String| {
            div()
                .id(idn)
                .h(noshape_ui::sm(23.))
                .flex()
                .items_center()
                .justify_center()
                .bg(noshape_ui::role::surface_well())
                .map(|d| noshape_ui::line_above(d, noshape_ui::role::border_subtle())).map(|d| noshape_ui::line_below(d, noshape_ui::role::border_subtle()))
                .text_size(noshape_ui::text_step(10.))
                .text_color(with_alpha(noshape_ui::role::text_primary(), 0.5))
                .map(noshape_ui::group_sign)
                .child(crate::ui::written_arrow(if up { "▲" } else { "▼" }))
                .tooltip(crate::ui::tooltip(tip))
        };
        let parent_rows: Vec<AnyElement> = parents.into_iter().map(|x| row(x, cx)).collect();
        let child_rows: Vec<AnyElement> = children.into_iter().map(|x| row(x, cx)).collect();
        let me = row(this_row, cx);
        Some(
            v_flex()
                .id("dependencies")
                .occlude()
                .map(|d| noshape_ui::form_placed(d, 0., 0.))
                .w(noshape_ui::length::pane())
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::list_form)
                .child(
                    h_flex()
                        .h(noshape_ui::md(29.))
                        .px(noshape_ui::spaced(6.))
                        .justify_between()
                        .border_b_1()
                        .border_color(noshape_ui::role::border_subtle())
                        .map(noshape_ui::list_header)
                        .child(div().when(!noshape_ui::floating(), |d| d.text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::medium())).text_color(noshape_ui::role::text_primary()).child(format!("Dependencies of {name}")))
                        .child(div().id("dep-close").map(|d| noshape_ui::list_close(d, 4.)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 21., noshape_ui::role::text_primary()))).opacity(noshape_ui::whole(0.86)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.dependencies = None;
                            this.ui.list_hover = None;
                            this.refresh_scene(false, cx);
                            cx.notify();
                        }))),
                )
                .children(parent_rows)
                .child(separator("dep-up", true, format!("Features used by {name}")))
                .child(me)
                .child(separator("dep-down", false, format!("Features using {name}")))
                .children(child_rows)
                .into_any_element(),
        )
    }

    /// "Dependencies of Top": the feature rows that use a default plane or the origin.
    fn render_plane_dependencies(&mut self, r: &Reference, cx: &mut Context<Self>) -> Option<AnyElement> {
        let name = self.default_name(r, cx);
        let studio = self.studio(cx)?;
        let users: Vec<(FeatureId, String, String)> = interaction::features_using(&studio.features, r).into_iter().filter_map(|i| studio.feature(i).map(|f| (i, f.name.clone(), f.type_id.clone()))).collect();
        let rows: Vec<AnyElement> = users
            .into_iter()
            .map(|(fid, n, ty)| {
                h_flex()
                    .id(SharedString::from(format!("pdep-{fid}")))
                    .h(noshape_ui::md(26.))
                    .bg(noshape_ui::role::part_studio_dependency())
                    .map(noshape_ui::untinted)
                    .map(noshape_ui::list_item)
                    .map(|d| noshape_ui::room_beside(d, 5.))
                    .hover(|d| d.bg(noshape_ui::role::row_hover()))
                    // Live (part-studio/685): the feature list's full-colour icons (15 px ink, .8).
                .child(div().w(noshape_ui::text_width(25.)).flex().justify_center().opacity(noshape_ui::whole(0.8)).child(crate::assets::icon(&feature_icon(&ty), crate::ui::LIST_ICON, cx)))
                    .child(div().px(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(n))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        this.ui.list_hover = h.then_some(fid);
                        this.refresh_scene(false, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        let me = h_flex().h(noshape_ui::md(26.)).child(div().w(noshape_ui::text_width(25.)).flex().justify_center().child(crate::assets::icon(if matches!(r, Reference::Origin) { "origin" } else { "plane" }, 15., cx))).child(div().px(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(name.clone())));
        Some(
            v_flex()
                .id("plane-dependencies")
                .occlude()
                .map(|d| noshape_ui::form_placed(d, 0., 0.))
                .w(noshape_ui::length::pane())
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::list_form)
                .child(
                    h_flex()
                        .h(noshape_ui::md(29.))
                        .px(noshape_ui::spaced(6.))
                        .justify_between()
                        .border_b_1()
                        .border_color(noshape_ui::role::border_subtle())
                        .map(noshape_ui::list_header)
                        .child(div().when(!noshape_ui::floating(), |d| d.text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::medium())).text_color(noshape_ui::role::text_primary()).child(format!("Dependencies of {name}")))
                        .child(div().id("pdep-close").map(|d| noshape_ui::list_close(d, 4.)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 21., noshape_ui::role::text_primary()))).opacity(noshape_ui::whole(0.86)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.plane_dependencies = None;
                            this.ui.list_hover = None;
                            this.refresh_scene(false, cx);
                            cx.notify();
                        }))),
                )
                .child(me)
                .child(div().h(noshape_ui::sm(23.)).flex().items_center().justify_center().bg(noshape_ui::role::surface_well()).map(|d| noshape_ui::line_above(d, noshape_ui::role::border_subtle())).map(|d| noshape_ui::line_below(d, noshape_ui::role::border_subtle())).text_size(noshape_ui::text_step(10.)).text_color(with_alpha(noshape_ui::role::text_primary(), 0.5)).map(noshape_ui::group_sign).child(crate::ui::written_arrow("▼")))
                .children(rows)
                .into_any_element(),
        )
    }

    /// K: show or hide all mate connectors.
    pub(super) fn toggle_mate_connectors(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<(FeatureId, bool)> = self.studio(cx).map(|s| s.features.iter().filter(|f| f.type_id == "mateConnector").map(|f| (f.id, f.hidden)).collect()).unwrap_or_default();
        if ids.is_empty() {
            return;
        }
        let hide = ids.iter().any(|(_, h)| !h);
        let targets: Vec<Reference> = ids.into_iter().map(|(id, _)| Reference::Feature(id)).collect();
        self.set_visibility(&targets, hide, cx);
    }

    /// After the sketch editor opened: orient normal to it if requested.
    pub(super) fn orient_for_sketch(&mut self, cx: &mut Context<Self>) {
        if self.ui.orient_pending && self.sketch.is_some() {
            self.ui.orient_pending = false;
            self.view_normal(cx);
        }
    }

    /// When a sketch closes the view stays where it is, normal to the sketch after an orient (live2 sketch-entry-1118:
    /// ✗ leaves the view normal, it doesn't go back to the iso it came from).
    pub(super) fn end_sketch_orient(&mut self) {
        self.ui.orient_pending = false;
    }

    // ------------------------------------------------------------ remembered values

    /// Store the REMEMBER_PREVIOUS_VALUE parameters of a committed feature (live 1987: per feature type, for the
    /// user, in every document; lengths one memory for metric documents and one for inch ones). A value with a
    /// #variable is never remembered: that parameter keeps its earlier memory (live, user P0 11-17).
    pub(super) fn remember_values(&mut self, f: &noshape_model::partstudio::Feature, units: &noshape_units::UnitPrefs) {
        let Some(ty) = f.feature_type() else { return };
        let mut groups = crate::feature_settings::Groups::new();
        for spec in ty.params.iter().filter(|s| s.hints.has(noshape_model::params::Hints::REMEMBER_PREVIOUS_VALUE)) {
            if let Some(v) = f.params.get(spec.id).filter(|v| !uses_variables(v)) {
                groups.entry(remembered_group(&spec.kind, units)).or_default().insert(spec.id.to_string(), v.clone());
            }
        }
        let mine = self.ui.remembered.entry(f.type_id.clone()).or_insert_with(|| crate::feature_settings::get(&f.type_id));
        for (g, values) in &groups {
            mine.entry(g.clone()).or_default().extend(values.clone());
        }
        crate::feature_settings::put(&f.type_id, &groups);
    }

    /// A new feature opens with what the user last committed in its type: the values without units and those of
    /// the document's kind of length unit and its angle unit (never one with a #variable, kept by an older build).
    pub(super) fn apply_remembered(&self, f: &mut noshape_model::partstudio::Feature, units: &noshape_units::UnitPrefs) {
        let saved = self.ui.remembered.get(&f.type_id).cloned().unwrap_or_else(|| crate::feature_settings::get(&f.type_id));
        // Stores written before the metric / inch memories (and the ui-parity runner's seeds) keep lengths per unit,
        // "length:Millimeter": read as their system's memory, the document's own unit last, the system's group after.
        let own_unit = format!("length:{:?}", units.length);
        let mut legacy: Vec<&String> = saved.keys().filter(|g| g.strip_prefix("length:").is_some_and(|u| !matches!(u, "metric" | "imperial") && legacy_imperial(u) == (length_group(units) == "length:imperial")) && **g != own_unit).collect();
        legacy.sort();
        let groups: Vec<String> = std::iter::once(String::new()).chain(legacy.into_iter().cloned()).chain([own_unit, length_group(units), format!("angle:{:?}", units.angle)]).collect();
        let ty = noshape_model::features::get(&f.type_id);
        let is_text = |id: &str| ty.is_some_and(|t| t.params.iter().any(|s| s.id == id && matches!(s.kind, noshape_model::params::ParamKind::Text { .. })));
        for values in groups.iter().filter_map(|g| saved.get(g)) {
            for (id, v) in values.iter().filter(|(_, v)| !uses_variables(v)) {
                // A text kept as a plain value (the ui-parity runner's seed of live's "frame-library:8020/1001") is that text.
                let v = match v {
                    ParamValue::Enum(t) if is_text(id) => ParamValue::Text(t.clone()),
                    v => v.clone(),
                };
                f.params.set(id, v);
            }
        }
    }

    // ------------------------------------------------------------ dialogs

    /// Onshape's automatic choices in a new Extrude/Revolve: the operation
    /// becomes Add when the profile sits on a part (with that part as the
    /// merge scope), and choosing Remove/Intersect points the feature into
    /// the part. Fields the user set are left alone.
    pub(super) fn auto_operation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(e) = &self.edit else { return };
        // A flat sketch's region picked: the flat's Extrude, Add | Remove (live q-flat-ops-1119).
        if e.dialog.read(cx).feature.type_id == "extrude"
            && let Some(ctx) = self.context.as_ref()
            && let Some(d) = noshape_model::regen::features::extrude::domain_logic(ctx, &e.dialog.read(cx).feature.params)
        {
            e.dialog.update(cx, |dl, cx| dl.set_value_logic("domain", ParamValue::Enum(d.into()), cx));
        }
        // Live L49/L50: a tapped hole's Depth, Tapped depth and Tap
        // clearance stay linked, new or edited (std's holeEditLogic does it
        // where it runs).
        if e.dialog.read(cx).feature.type_id == "hole" && !noshape_model::custom::std_feature::has_editing_logic("hole") {
            let dialog = e.dialog.clone();
            let (id, now) = {
                let d = dialog.read(cx);
                (d.feature.id, d.feature.params.clone())
            };
            let units = self.doc.read(cx).session.doc.settings.units;
            if let Some((pid, prev)) = self.ui.hole_prev.take()
                && pid == id
            {
                let changes = noshape_model::features::hole_tables::link_tapped_depths(&prev, &now, &units);
                if !changes.is_empty() {
                    dialog.update(cx, |d, cx| {
                        for (k, v) in changes {
                            d.set_value_logic(k, v, cx);
                        }
                    });
                }
            }
            let now = dialog.read(cx).feature.params.clone();
            self.ui.hole_prev = Some((id, now));
        }
        let Some(e) = &self.edit else { return };
        // Std's editing logic runs on edits of existing features too.
        let ty = e.dialog.read(cx).feature.type_id.clone();
        if noshape_model::custom::std_feature::has_editing_logic(&ty) {
            let dialog = e.dialog.clone();
            self.std_edit_logic(&dialog, window, cx);
            return;
        }
        if !e.is_new {
            return;
        }
        let dialog = e.dialog.clone();
        // (Fill and Decal have arms there too: FILL-MERGE-WITH-ALL, they were never reached.)
        if matches!(ty.as_str(), "deleteFace" | "replaceFace" | "rib" | "mateConnector" | "moveFace" | "draft" | "fill" | "decal") {
            self.direct_edit_logic(&dialog, cx);
            return;
        }
        let changes = {
            let Some(studio) = self.studio(cx) else { return };
            let d = dialog.read(cx);
            // The model before the feature: the preview's own merge takes the picked face away (a Thicken went
            // back to New when its thickness changed, live keeps Add: ui-parity thicken-new-edit-reedit).
            let before = self.ui.preview_before.as_deref().unwrap_or(&self.display);
            noshape_ops::studio::auto_operation(studio, before, &d.feature, &|k| d.user_set.contains(k))
        };
        if changes.is_empty() {
            return;
        }
        dialog.update(cx, |d, cx| {
            for (k, v) in changes {
                d.set_value_logic(k, v, cx);
            }
        });
    }
}

/// The model before a feature: what is drawn, what it is built on, and the finer meshes still to come.
type ModelBefore = (StudioDisplay, Arc<noshape_model::regen::context::Context>, Option<FinerPass>);

/// One run of std's editing logic: the feature it is for, and what its answer goes by.
struct EditLogicRun {
    feature: noshape_model::partstudio::Feature,
    old: ParamValues,
    user_set: Vec<String>,
    creating: bool,
    clicked: String,
    units: noshape_units::UnitPrefs,
}

impl EditLogicRun {
    /// The values it changes, on the model `ctx` before the feature.
    fn changes(self, ctx: Arc<noshape_model::regen::context::Context>, cancel: Arc<std::sync::atomic::AtomicBool>) -> Vec<(String, ParamValue)> {
        let f = &self.feature;
        // Its in-feature mate connectors, built for it on the model before it (a Hole reaches the parts from them).
        let ctx = noshape_model::regen::with_sub_features(ctx, f, &self.units);
        let changed = noshape_model::custom::run::with_dialog_cancel(cancel, || {
            noshape_model::custom::std_feature::editing_logic_in_clicked((*ctx).clone(), &f.type_id, f.id, &f.name, &self.units, &self.old, &f.params, &self.user_set, self.creating, &self.clicked)
        });
        changed.into_iter().flat_map(|c| c.0).filter(|(k, v)| f.params.get(k) != Some(v)).collect()
    }
}

impl PartStudioView {
    /// Drop std's editing logic run in flight, stopping its work.
    pub(super) fn drop_std_edit_run(&mut self) {
        self.ui.std_edit_task = None;
        if let Some(c) = self.ui.std_edit_cancel.take() {
            c.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// The std "Editing Logic Function" of a feature std runs (Tab: picking
    /// the profile fills "Flange to merge" and the subtraction offset, live
    /// qa5 4.2), on the model before the feature; fields the user set are
    /// `specifiedParameters`.
    /// It runs in the background; a result for values the user has changed
    /// since is dropped (the run for the new values follows). Without the
    /// model before the feature yet, it runs once that arrives.
    pub(super) fn std_edit_logic(&mut self, dialog: &Entity<crate::feature_dialog::FeatureDialog>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ctx) = self.ui.before_context.clone() else { return };
        let params = dialog.read(cx).feature.params.clone();
        // A std button the user clicked runs the logic with it (clickedButton).
        let clicked = dialog.update(cx, |d, _| d.clicked_button.take()).unwrap_or_default();
        let first = self.ui.std_edit_old.is_none();
        let mut prev = self.ui.std_edit_old.replace(params.clone()).unwrap_or_default();
        if !first {
            for (k, default) in std::mem::take(&mut self.ui.std_remembered) {
                if prev.get(&k) == params.get(&k) {
                    prev.set(&k, default);
                }
            }
        }
        if prev == params && clicked.is_empty() {
            if self.ui.std_logic_first.take() == Some(true) {
                self.schedule_regen(window, cx);
            }
            return;
        }
        // A run still in flight is dropped for this one, which starts from that run's old values: the change it
        // hadn't answered yet counts (Remove then Through all picked at once: Remove's flip into the part was lost).
        let pending = self.ui.std_edit_run_old.take().filter(|_| self.ui.std_edit_task.is_some());
        let old = pending.unwrap_or(prev);
        self.ui.std_edit_run_old = Some(old.clone());
        let run = self.edit_logic_run(dialog, old, clicked, cx);
        let dialog = dialog.clone();
        self.drop_std_edit_run();
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.ui.std_edit_cancel = Some(cancel.clone());
        self.ui.std_edit_task = Some(cx.spawn_in(window, async move |this, cx| {
            let changes = cx.background_spawn(async move { run.changes(ctx, cancel) }).await;
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                if this.late_change_came(dialog.entity_id(), LateFrom::Logic, &params, &changes, cx) {
                    return;
                }
                // Done (a newer run would have dropped this one): the studio is idle again ([`Self::ui_busy`]).
                this.ui.std_edit_task = None;
                this.ui.std_edit_cancel = None;
                // The first run is in: a held preview runs now unless the changes below schedule their own.
                let held = this.ui.std_logic_first.take() == Some(true);
                if changes.is_empty() || dialog.read(cx).feature.params != params {
                    if held {
                        this.schedule_regen(window, cx);
                    }
                    return;
                }
                let mut next = params;
                for (k, v) in &changes {
                    next.set(k, v.clone());
                }
                this.ui.std_edit_old = Some(next);
                if let Some(e) = &mut this.edit {
                    e.history.absorb = true;
                }
                dialog.update(cx, |d, cx| {
                    for (k, v) in changes {
                        d.set_value_logic(&k, v, cx);
                    }
                });
            });
        }));
    }

    /// A run of std's editing logic for the feature `dialog` edits, its values changed from `old`.
    fn edit_logic_run(&self, dialog: &Entity<crate::feature_dialog::FeatureDialog>, old: ParamValues, clicked: String, cx: &App) -> EditLogicRun {
        let d = dialog.read(cx);
        let mut user_set: Vec<String> = d.user_set.iter().cloned().collect();
        let creating = self.edit.as_ref().is_some_and(|e| e.is_new);
        // An existing feature keeps its direction and operation: std's flips (New → Remove, toward an up-to entity) and
        // its New → Add only turn a feature being created (live 1957: an edited Extrude switched to Remove keeps its
        // arrow, a new one turns; hist25-branch-undo-per-workspace: Extrude 2's Depth 5 keeps New).
        if !creating {
            user_set.extend(["oppositeDirection", "secondDirectionOppositeDirection", "operationType"].map(String::from));
        }
        EditLogicRun { feature: d.feature.clone(), old, user_set, creating, clicked, units: self.doc.read(cx).session.doc.settings.units }
    }

    /// ✓ is about to store the open dialog's feature while std's editing logic hasn't answered for its values: that
    /// run, for [`Self::keep_late_change`]. One still waiting for the model before the feature computes that too.
    pub(super) fn take_edit_logic(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Task<()>> {
        let (dialog, index) = self.edit.as_ref().map(|e| (e.dialog.clone(), e.index))?;
        if !noshape_model::custom::std_feature::has_editing_logic(&dialog.read(cx).feature.type_id) {
            return None;
        }
        let params = dialog.read(cx).feature.params.clone();
        if self.ui.std_edit_old.as_ref() != Some(&params) {
            self.std_edit_logic(&dialog, window, cx);
        }
        if let Some(task) = self.ui.std_edit_task.take() {
            self.ui.std_edit_cancel = None;
            return Some(task);
        }
        if self.ui.std_edit_old.as_ref() == Some(&params) {
            return None;
        }
        let clicked = dialog.update(cx, |d, _| d.clicked_button.take()).unwrap_or_default();
        let run = self.edit_logic_run(&dialog, self.ui.std_edit_old.clone().unwrap_or_default(), clicked, cx);
        let before = self.model_before(index, Default::default(), cx)?;
        let of = dialog.entity_id();
        Some(cx.spawn(async move |this, cx| {
            let changes = cx.background_spawn(async move { before().map(|(_, ctx, _)| run.changes(ctx, Default::default())) }).await.unwrap_or_default();
            let _ = this.update(cx, |this: &mut Self, cx| this.late_change_came(of, LateFrom::Logic, &params, &changes, cx));
        }))
    }

    /// Onshape's deleteFaceEditLogic / replaceFaceEditLogic for a new
    /// feature, leaving fields the user set alone: Delete face of surface
    /// faces switches to Leave open (live L10); Replace face ticks Flip
    /// alignment when the replace-with face points against the replaced one
    /// (live L8).
    fn direct_edit_logic(&mut self, dialog: &Entity<crate::feature_dialog::FeatureDialog>, cx: &mut Context<Self>) {
        let (ty, params, user_set) = {
            let d = dialog.read(cx);
            (d.feature.type_id.clone(), d.feature.params.clone(), d.user_set.clone())
        };
        let ctx = self.ui.before_context.as_ref().or(self.context.as_ref());
        let mut changes: Vec<(&'static str, ParamValue)> = Vec::new();
        let mut decal_sized = None;
        match ty.as_str() {
            "deleteFace" if !user_set.contains("healType") => {
                let faces = params.query("deleteFaces");
                let surface = |r: &Reference| self.body_of(r).and_then(|b| ctx?.body(&b).map(|b| b.kind == noshape_model::display::BodyKind::Surface)).unwrap_or(false);
                if !faces.is_empty() && faces.iter().all(surface) && !params.is("healType", "VOID") {
                    changes.push(("healType", ParamValue::Enum("VOID".into())));
                }
            }
            // moveFaceEditingLogic: Translate moves along the first planar
            // face moved.
            "moveFace" if params.is("moveFaceType", "TRANSLATE") && !user_set.contains("direction") => {
                let planar = params.query("moveFaces").iter().find(|r| ctx.is_some_and(|c| noshape_model::regen::measure::resolve_shapes(c, r).first().is_some_and(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_)))))).cloned();
                if let Some(f) = planar
                    && params.query("direction").first() != Some(&f)
                {
                    changes.push(("direction", ParamValue::Query(vec![f])));
                }
            }
            // draftEditLogic (flipAlongPull): the first parting edge picked
            // drafts the steeper of its faces.
            "draft" if params.is("draftFeatureType", "PARTING_LINE") && params.is("partingLineSides", "ONE_SIDED") && params.query("partingEdges").len() == 1 && !user_set.contains("alongPull") => {
                let units = self.doc.read(cx).session.doc.settings.units;
                if let Some(c) = ctx
                    && let Some(want) = noshape_model::interaction::draft_switch_face(c, &params, &units)
                    && params.bool("alongPull") != want
                {
                    changes.push(("alongPull", ParamValue::Bool(want)));
                }
            }
            // surfaceOperationTypeEditLogic (live SF7: Fill on an open box's
            // edges knits into the box): Add when a picked edge is an open
            // edge of a surface, else New, until the user picks one.
            "fill" if !user_set.contains("surfaceOperationType") => {
                let joinable = |r: &Reference| -> bool {
                    let Reference::Edge(name) = r else { return false };
                    let Some(c) = ctx else { return false };
                    c.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Surface).any(|b| {
                        b.edges.iter().position(|e| **e == *name).is_some_and(|i| b.shape.edge_faces().is_ok_and(|ef| ef.get(i).is_some_and(|f| f.len() == 1)))
                    })
                };
                let any = params.array("edges").iter().any(|row| row.query("entities").iter().any(joinable));
                let want = if any { "ADD" } else { "NEW" };
                if !params.is("surfaceOperationType", want) {
                    changes.push(("surfaceOperationType", ParamValue::Enum(want.into())));
                }
            }
            // onDecalFeatureChange: once face and image are both set, the
            // width and height fit the face with the image's aspect.
            "decal" => {
                let id = dialog.read(cx).feature.id;
                let image = params.text("image").to_string();
                let ready = !image.is_empty() && !params.query("face").is_empty();
                let was = self.ui.decal_sized.as_ref().is_some_and(|(f, _)| *f == id);
                if ready && !was {
                    let bytes = {
                        let doc = &self.doc.read(cx).session.doc;
                        doc.tabs.iter().find(|t| t.id.to_string() == image).and_then(|t| match &t.content {
                            noshape_model::TabContent::File(f) => f.bytes(),
                            _ => None,
                        })
                    };
                    if let (Some(c), Some(bytes)) = (ctx, bytes)
                        && let Some((w, h)) = noshape_model::regen::features::importing::decal_default_size(c, &params, None, &bytes)
                    {
                        let units = self.doc.read(cx).session.doc.settings.units;
                        let q = |v: f64| ParamValue::Expr(noshape_units::ExprValue::from_quantity(noshape_units::Quantity::meters(v), &units));
                        changes.push(("width", q(w)));
                        changes.push(("height", q(h)));
                    }
                }
                if ready != was {
                    decal_sized = Some(ready.then_some((id, image)));
                }
            }
            // connectorEditLogic (live L37): the owner is the origin entity's
            // part, else the only part; attached to a picked face, else to
            // the owner. Only once an origin is picked: a new connector opens
            // with the owner empty and Attachment None (live 10-27, also with
            // one part).
            // Live mc232-face-twice: the owner taken out leaves no attachment.
            "mateConnector" if user_set.contains("ownerPart") && params.query("ownerPart").is_empty() && !user_set.contains("attachmentOption") && !params.is("attachmentOption", "NONE") => {
                changes.push(("attachmentOption", ParamValue::Enum("NONE".into())));
                changes.push(("attachTo", ParamValue::Query(Vec::new())));
            }
            "mateConnector" if !user_set.contains("ownerPart") && params.query("ownerPart").is_empty() && !params.query("originQuery").is_empty() => {
                let origin = params.query("originQuery").first().cloned();
                let parts: Vec<BodyId> = ctx.map(|c| c.bodies.iter().map(|b| b.id.clone()).collect()).unwrap_or_default();
                let owner = origin.as_ref().and_then(|r| self.body_of(r)).or_else(|| (parts.len() == 1).then(|| parts[0].clone()));
                if let Some(o) = owner {
                    changes.push(("ownerPart", ParamValue::Query(vec![Reference::Body(o)])));
                    if !user_set.contains("attachmentOption") {
                        // (A face's vertex or edge midpoint is stored on the face with the point as its secondary:
                        // attached to the owner, as live's "Vertex of Extrude 1", fc-1120 (7).)
                        match &origin {
                            Some(r @ Reference::Face(_)) if params.query("secondaryOriginQuery").is_empty() => {
                                changes.push(("attachmentOption", ParamValue::Enum("TO_SELECTION".into())));
                                changes.push(("attachTo", ParamValue::Query(vec![r.clone()])));
                            }
                            _ => changes.push(("attachmentOption", ParamValue::Enum("TO_OWNER".into()))),
                        }
                    }
                }
            }
            "replaceFace" if !user_set.contains("oppositeSense") => {
                let normal = |r: &Reference| ctx.and_then(|c| self.face_anchor(c, r)).map(|x| x.1).or_else(|| self.frame_of_ref(r).map(|f| f.normal));
                if let (Some(a), Some(b)) = (params.query("replaceFaces").first().and_then(normal), params.query("templateFace").first().and_then(normal)) {
                    let want = a.dot(b) < 0.0;
                    if params.bool("oppositeSense") != want {
                        changes.push(("oppositeSense", ParamValue::Bool(want)));
                    }
                }
            }
            _ => {}
        }
        if let Some(sized) = decal_sized {
            self.ui.decal_sized = sized;
        }
        if changes.is_empty() {
            return;
        }
        dialog.update(cx, |d, cx| {
            for (k, v) in changes {
                d.set_value_logic(k, v, cx);
            }
        });
    }

    /// A new Hole's Merge scope is the parts its holes reach
    /// (`FeatureState::touched`), and follows a deeper or shallower hole,
    /// until the user sets it (live L57: Blind 5 into the top of two stacked
    /// parts gives "Part 2", Depth 15 "Part 1, Part 2").
    pub(super) fn hole_scope_logic(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &self.edit else { return };
        if !e.is_new {
            return;
        }
        let dialog = e.dialog.clone();
        let id = dialog.read(cx).feature.id;
        let Some((touched, behind)) = self.display.feature_state(id).filter(|s| s.status != FeatureStatus::RolledBack).map(|s| (s.touched.clone(), s.touched_behind.clone())) else { return };
        let changes = {
            let d = dialog.read(cx);
            noshape_ops::studio::hole_scope_logic(&d.feature, &|k| d.user_set.contains(k), &touched, &behind)
        };
        if changes.is_empty() {
            return;
        }
        dialog.update(cx, |d, cx| {
            for (k, v) in changes {
                d.set_value_logic(k, v, cx);
            }
        });
    }

    /// Onshape's booleanStepEditLogic (booleanHeuristics.fs) for a new
    /// Extrude / Revolve / Sweep / Loft, from the parts its tool touches in
    /// the preview (`FeatureState::touched`): one part → Add into it; none
    /// or several → New with an empty scope. Nothing once the user set the
    /// scope or "Merge with all"; a user-picked operation keeps it and only
    /// an empty scope is filled (live: an Add over three parts starts with
    /// an empty scope and fails "No merge scope selected.", qa5 BOOL4; a
    /// Remove over Part 1 gets "Part 1", part-studio/234).
    pub(super) fn boolean_edit_logic(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &self.edit else { return };
        if !e.is_new {
            return;
        }
        let dialog = e.dialog.clone();
        let id = dialog.read(cx).feature.id;
        let Some(state) = self.display.feature_state(id).filter(|s| s.status != FeatureStatus::RolledBack) else { return };
        // Shared with the agent API: std booleanStepEditLogic, which leaves
        // the operation and scope alone when the tool can't be built.
        let changes = {
            let d = dialog.read(cx);
            noshape_ops::studio::boolean_choices(&d.feature, &|k| d.user_set.contains(k), state)
        };
        if changes.is_empty() {
            return;
        }
        dialog.update(cx, |d, cx| {
            for (k, v) in changes {
                d.set_value_logic(k, v, cx);
            }
        });
    }
}

/// Whether `r` is geometry feature `f` made (a face it created, or an edge / vertex touching one): the open feature's
/// own preview, which its dialog can't pick.
pub(super) fn made_by(r: &Reference, f: FeatureId) -> bool {
    use noshape_model::reference::TopoName;
    fn name(n: &TopoName, f: FeatureId) -> bool {
        match n {
            TopoName::Edge { faces, .. } => faces.iter().any(|x| name(x, f)),
            TopoName::Vertex { faces, .. } => faces.iter().any(|x| name(x, f)),
            TopoName::Boundary { face, .. } => name(face, f),
            n => n.creator() == Some(f),
        }
    }
    match r {
        Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => name(n, f),
        // A Mate connector's own glyph (live mc232-face-twice: the second click on its face goes to the face).
        Reference::MateConnector { feature, .. } => *feature == f,
        _ => false,
    }
}

/// A field of cylinders and cones only (Helix's face), which takes no edge itself.
fn cylinder_field(f: QueryFilter) -> bool {
    let other = QueryFilter::FACE | QueryFilter::PLANAR_FACE | QueryFilter::CURVED_FACE | QueryFilter::ANY_EDGE | QueryFilter::LINEAR_EDGE | QueryFilter::CIRCULAR_EDGE | QueryFilter::SOLID_EDGE | QueryFilter::BODY;
    f.intersects(QueryFilter::CYLINDRICAL_FACE) && !f.intersects(other)
}

/// Whether a face of this surface passes a field filter that takes no face of any kind ([`PartStudioView::face_fits`]).
pub(super) fn surface_fits(s: &noshape_kernel::Surface, filter: QueryFilter) -> bool {
    match s {
        noshape_kernel::Surface::Plane(_) => filter.intersects(QueryFilter::PLANAR_FACE),
        // (std's GeometryType.CYLINDER || GeometryType.CONE: Wrap's Target, Helix's "Conical or cylindrical face".)
        noshape_kernel::Surface::Cylinder { .. } | noshape_kernel::Surface::Cone { .. } => filter.intersects(QueryFilter(QueryFilter::CYLINDRICAL_FACE.0 | QueryFilter::CURVED_FACE.0)),
        _ => filter.intersects(QueryFilter::CURVED_FACE),
    }
}

/// Whether a box selection takes an entity of this kind (live behaviours
/// "nav2 selection" 5): never default planes, the Origin or mate connectors,
/// enclosed or crossed. Vertices and sketch regions only for a dialog field
/// (`box_select`).
pub(super) fn box_takes(k: PickKind) -> bool {
    !matches!(k, PickKind::Plane | PickKind::Origin | PickKind::Connector)
}

/// Add `x` to `list`, or take it out if it's there.
fn toggle<T: PartialEq>(list: &mut Vec<T>, x: T) {
    match list.iter().position(|y| *y == x) {
        Some(i) => {
            list.remove(i);
        }
        None => list.push(x),
    }
}

/// Whether a Select other entry (a face, edge, vertex or part along the ray) goes into a field of `filter`.
pub(super) fn select_other_fits(r: &Reference, filter: QueryFilter) -> bool {
    let kind = match r {
        Reference::Body(_) => return filter.intersects(QueryFilter::BODY),
        // A plane only where the field takes planes (live2 ev1214-ps-fillet-select-other-on-edge: Fillet's list has
        // no Front plane).
        Reference::Plane(_) | Reference::FeaturePlane(_) => PickKind::Plane,
        Reference::Edge(_) => PickKind::Edge,
        Reference::Vertex(_) => PickKind::Vertex,
        _ => PickKind::Face,
    };
    kind_matches(kind, r, filter)
}

/// What a box puts in the active dialog field: what the field accepts, and only edges when it takes edges (live
/// 10-27, part-studio.md 3.7: a box around a block in Fillet's Entities to fillet, which takes faces too, gives the
/// 12 edges and no face; Shell's and Extrude's face fields get the 6 faces), none of the faces it crosses when it
/// meets no edge (live fl221-two-edges-drag s20: a crossing box beside two picked edges adds nothing).
pub(super) fn box_field_picks(targets: &[PickTarget], filter: QueryFilter) -> Vec<&Reference> {
    let edges = filter.intersects(QueryFilter::EDGE);
    targets.iter().filter(|t| kind_matches(t.kind, &t.reference, filter) && !(edges && t.kind == PickKind::Face)).map(|t| &t.reference).collect()
}

/// The roll items of a feature row's menu, (Roll to here, Roll to end), for
/// row `i` with the rollback bar before row `rollback_at` (live "qa4 round 5
/// s2 rollback follow-up"): Roll to here unless the bar is right below the
/// feature, Roll to end while the bar isn't at the end.
pub(super) fn roll_items(i: usize, rollback_at: usize, n_features: usize) -> (bool, bool) {
    (rollback_at != i + 1, rollback_at < n_features)
}

/// A feature row clicked again within this is a double-click, anywhere on the row (live2 consts-1118, pinned 07:26: the
/// list's own rule, not the OS's 5 px: 150–370 ms opened the dialog up to the row's far end and on its icon; 420 ms
/// never did, nor a second click on another row).
pub(super) const ROW_DOUBLE_CLICK: std::time::Duration = std::time::Duration::from_millis(400);

/// Whether a click on a row clicked `since` ago is its double-click: within [`ROW_DOUBLE_CLICK`] by when the handlers
/// ran, or by the platform's own press times (`press`: the newest press's number and the time since the one before)
/// when the first click was the press just before (`first_press`): a busy UI thread handles the second click late.
pub(super) fn row_clicked_again(since: std::time::Duration, press: (u64, Option<std::time::Duration>), first_press: u64) -> bool {
    let pressed = press.1.filter(|_| press.0 > 0 && press.0 == first_press + 1);
    since <= ROW_DOUBLE_CLICK || pressed.is_some_and(|d| d <= ROW_DOUBLE_CLICK)
}

#[cfg(test)]
mod row_clicked_again_tests {
    use super::*;
    use std::prelude::v1::test;
    use std::time::Duration;

    /// qa ROW-DBLCLICK: presses 330 ms apart handled 450 ms apart (a busy UI thread) are a double-click; a press between
    /// them (elsewhere) or presses 420 ms apart are not; without press times the handlers' times decide.
    #[test]
    fn a_late_second_click_counts_by_its_press_time() {
        let ms = Duration::from_millis;
        assert!(row_clicked_again(ms(450), (8, Some(ms(330))), 7));
        assert!(!row_clicked_again(ms(450), (9, Some(ms(330))), 7));
        assert!(!row_clicked_again(ms(450), (8, Some(ms(420))), 7));
        assert!(row_clicked_again(ms(300), (0, None), 0));
        assert!(!row_clicked_again(ms(450), (0, None), 0));
    }
}

/// The feature list's drag autoscroll (live "psb (10-24 k)"): px/s for a
/// pointer at `y` over a list spanning `top..bottom` (window px), positive
/// scrolling down. Only the vertical distance counts, also with the pointer
/// beside the panel. Live's measured speeds (± 15 %), by the distance inside
/// the edge (negative = past it), mean of the top and bottom edges.
pub(super) fn list_autoscroll_speed(y: f32, top: f32, bottom: f32) -> f32 {
    const TABLE: [(f32, f32); 12] = [
        (-192.0, 600.0),
        (-40.0, 370.0),
        (-10.0, 210.0),
        (0.0, 206.0),
        (2.0, 205.0),
        (10.0, 202.0),
        (20.0, 193.0),
        (30.0, 191.0),
        (50.0, 175.0),
        (58.0, 150.0),
        (70.0, 33.0),
        (75.0, 0.0),
    ];
    let speed = |d: f32| -> f32 {
        if d >= TABLE[TABLE.len() - 1].0 {
            return 0.0;
        }
        if d <= TABLE[0].0 {
            // On past the farthest sample at the last segment's slope.
            let ((d0, v0), (d1, v1)) = (TABLE[0], TABLE[1]);
            return v0 + (d - d0) * (v1 - v0) / (d1 - d0);
        }
        let k = TABLE.windows(2).position(|w| d >= w[0].0 && d <= w[1].0).unwrap_or(0);
        let ((d0, v0), (d1, v1)) = (TABLE[k], TABLE[k + 1]);
        v0 + (d - d0) * (v1 - v0) / (d1 - d0)
    };
    if bottom - top <= 0.0 {
        return 0.0;
    }
    // The nearer edge decides (a list shorter than two zones: no overlap
    // issue, the closer edge wins).
    let (to_top, to_bottom) = (y - top, bottom - y);
    if to_bottom <= to_top { speed(to_bottom) } else { -speed(to_top) }
}

/// How the parts left out look at transparency slider position `t` (live
/// pixel samples, behaviours.md "Part Studio Isolate…"): under 10 % light
/// opaque ghosts (back edges hidden); from 10 % see-through, most opaque
/// there and fading linearly (≈ 166 → 248 grey on white by 90 %); hidden
/// from ~95 %.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum IsoLook {
    Ghost,
    SeeThrough(f32),
    Hidden,
}

pub(super) fn iso_look(t: f32) -> IsoLook {
    if t < 0.1 {
        IsoLook::Ghost
    } else if t >= 0.95 {
        IsoLook::Hidden
    } else {
        IsoLook::SeeThrough((0.66 - (t - 0.1) * 0.7625).max(0.03))
    }
}

/// Half the side of the square window around a part edge's midpoint in which the midpoint is the target ([`at_edge_midpoint`]).
/// Live, from the pointer's pixel centre: 8.57 px in and 9.56 px out (icons2 midpoint radius), 8.0 px in and 9.0 px out (live2
/// hm1225-edgemid-move, two takes).
const EDGE_MIDPOINT_WINDOW_PX: f64 = 8.75;
/// The same around a sketch line just left with a click ([`super::PartStudioView`]'s click).
pub(super) const MIDPOINT_WINDOW_PX: f64 = 9.0;
/// The same with a sketch tool that takes a part edge's midpoint ([`at_tool_midpoint`]).
const TOOL_MIDPOINT_WINDOW_PX: f64 = 9.0;
/// A shown sketch curve's midpoint takes only the pick square (live pick-matrix-1203 pk-ps-line-z0 / pk-ps-arc-z0: the
/// curve with its midpoint (-6.8, 8.1) and (4.0, -6.0) px off).
pub(super) const SKETCH_MIDPOINT_WINDOW_PX: f64 = 5.0;
/// How far from a part edge's selected midpoint, each way, the pointer off the part takes it ([`PartStudioView::midpoint_off_part`]).
const MIDPOINT_OFF_PART_PX: f64 = 7.0;

/// Whether sketch tool `t` picks a part edge's midpoint as a point.
pub(super) fn takes_edge_midpoints(t: crate::sketch_mode::Tool) -> bool {
    use crate::sketch_mode::{ConstraintTool, Tool};
    matches!(t, Tool::Dimension | Tool::Constraint(ConstraintTool::Coincident | ConstraintTool::Midpoint))
}

/// Whether `pointer` is in the midpoint window, `half` px each way, around the marker at `mid`.
pub(super) fn in_midpoint_window(mid: DVec2, pointer: DVec2, half: f64) -> bool {
    let d = (pointer - mid).abs();
    d.x <= half && d.y <= half
}

/// Whether the pointer at whole pixel `pointer` is on a part edge's midpoint drawn at `mid`.
pub(super) fn at_edge_midpoint(mid: DVec2, pointer: DVec2) -> bool {
    in_midpoint_window(mid, pointer + DVec2::new(0.5, 0.0), EDGE_MIDPOINT_WINDOW_PX)
}

/// [`at_edge_midpoint`] in an open sketch, with no tool or one that takes the midpoint. Live reaches further to the left and up than to the right
/// and down (live2 hm1224-edgemid2, hm1224-edgemidp, two takes each: beside 1082.5 the pixels 1073 to 1090 at most, beside
/// 519 the rows 510 to 527; with no tool 1073 too, not 1072: hm1224-edgecoin).
pub(super) fn at_tool_midpoint(mid: DVec2, pointer: DVec2) -> bool {
    in_midpoint_window(mid, pointer + DVec2::splat(0.75), TOOL_MIDPOINT_WINDOW_PX)
}

/// [`at_edge_midpoint`] with Use, once the edge is lit. Live2 hm1230-use-midmap, seven hover maps pixel by pixel: 8.96 px
/// from the pixel's centre in, 9.04 out, across and up or down each for itself.
pub(super) fn at_use_midpoint(mid: DVec2, pointer: DVec2) -> bool {
    in_midpoint_window(mid, pointer + DVec2::splat(0.5), TOOL_MIDPOINT_WINDOW_PX)
}

/// One hover update near an edge midpoint: (the midpoint is the target, an edge stays armed). `armed`: an edge's
/// midpoint marker already shows; `on_edge`: the pick under the pointer is an edge; `in_window`: the pointer is in
/// that edge's (or else the armed one's) midpoint window.
pub(super) fn midpoint_hover_step(armed: bool, on_edge: bool, in_window: bool) -> (bool, bool) {
    let snap = (armed || on_edge) && in_window;
    (snap, snap || on_edge)
}

/// A field takes an edge's midpoint (Onshape's implicit point): it takes
/// points, or mate connectors without taking edges. A Direction field takes
/// mate connectors (their Z axis) and edges: a click at an edge's midpoint
/// picks the edge (qa4 F11, live).
pub(super) fn field_takes_points(f: QueryFilter) -> bool {
    // (Live fr121-block-l s10: Frame's Selections take the edge under the pointer at its midpoint.)
    if f.intersects(QueryFilter::NO_EDGE_POINT) {
        return false;
    }
    // A parts field's points are point bodies and connectors, not an edge's midpoint (live hs363-transform-field: the
    // edge's middle lights Part 1).
    let parts = f.intersects(QueryFilter::BODY);
    f.intersects(QueryFilter(QueryFilter::VERTEX.0 | QueryFilter::SKETCH_POINT.0))
        || (!parts && f.intersects(QueryFilter::POINT_BODY))
        || (!parts && f.intersects(QueryFilter::MATE_CONNECTOR) && !f.intersects(QueryFilter(QueryFilter::ANY_EDGE.0 | QueryFilter::LINEAR_EDGE.0)))
}

#[cfg(test)]
mod midpoint_target_tests {
    use super::{SKETCH_MIDPOINT_WINDOW_PX, at_edge_midpoint, at_tool_midpoint, at_use_midpoint, in_midpoint_window, midpoint_hover_step};
    use glam::DVec2;

    #[test]
    fn the_midpoint_window_is_a_square_of_eight_pixels_each_way() {
        // The middle on a pixel's centre, as a corner clicked there (live hm1225-edgemid-move).
        let (pixel, m) = (DVec2::new(300.0, 200.0), DVec2::new(300.5, 200.0));
        for d in [(0.0, 0.0), (8.0, -8.0), (8.0, 8.0), (-8.0, 8.0), (8.0, 0.0), (0.0, -8.0)] {
            assert!(at_edge_midpoint(m, pixel + DVec2::from(d)), "{d:?}");
        }
        for d in [(9.0, 0.0), (-9.0, 0.0), (0.0, -9.0), (9.0, -9.0)] {
            assert!(!at_edge_midpoint(m, pixel + DVec2::from(d)), "{d:?}");
        }
        // The middle at 1128.93 (live icons2 midpoint radius): pixel 1137 the midpoint, 1138 the edge.
        let m = DVec2::new(1128.93, 200.0);
        assert!(at_edge_midpoint(m, DVec2::new(1137.0, 200.0)) && !at_edge_midpoint(m, DVec2::new(1138.0, 200.0)));
        assert!(in_midpoint_window(m, m + DVec2::new(5.0, -5.0), SKETCH_MIDPOINT_WINDOW_PX));
        assert!(!in_midpoint_window(m, m + DVec2::new(4.0, -6.0), SKETCH_MIDPOINT_WINDOW_PX));
    }

    /// Live2 hm1230-use-midmap; the last is skasm use-mid-1128 d's click.
    #[test]
    fn use_takes_an_edges_middle_in_a_square_of_nine_pixels_each_way() {
        let pixel = DVec2::new(300.0, 200.0);
        for (off, taken) in [((8.96, 0.0), true), ((0.0, -8.96), true), ((-8.96, 8.96), true), ((9.04, 0.0), false), ((0.0, 9.04), false), ((-9.04, 0.0), false), ((0.0, -9.04), false), ((7.9, -5.1), true)] {
            assert_eq!(at_use_midpoint(pixel + 0.5 - DVec2::from(off), pixel), taken, "{off:?}");
        }
    }

    /// Live2 hm1224-edgemid2 (two takes): Dimension and Coincident on a level edge with its middle at x 1082.5 and an upright
    /// one with its middle at y 519.
    #[test]
    fn a_sketch_tool_reaches_a_middle_further_from_the_left_and_above() {
        let level = |x: f64| at_tool_midpoint(DVec2::new(1082.5, 300.0), DVec2::new(x, 300.0));
        let upright = |y: f64| at_tool_midpoint(DVec2::new(300.0, 519.0), DVec2::new(300.0, y));
        assert_eq!([1072.0, 1073.0, 1076.0, 1091.0, 1093.0].map(level), [false, true, true, false, false]);
        assert_eq!([508.0, 509.0, 510.0, 527.0, 528.0, 530.0].map(upright), [false, false, true, true, false, false]);
    }

    #[test]
    fn hovering_near_an_edge_midpoint_targets_the_midpoint() {
        // On the edge out of the window: the edge (its marker shows).
        assert_eq!(midpoint_hover_step(false, true, false), (false, true));
        // On the edge in the window, from the first frame, however the pointer came (live mid-paths): the midpoint.
        assert_eq!(midpoint_hover_step(false, true, true), (true, true));
        assert_eq!(midpoint_hover_step(true, true, true), (true, true));
        // Over the adjacent face, still in the window: the midpoint.
        assert_eq!(midpoint_hover_step(true, false, true), (true, true));
        // Over a face in the window, never on the edge: the face.
        assert_eq!(midpoint_hover_step(false, false, true), (false, false));
        // Along the edge, out of the window: the edge, still armed.
        assert_eq!(midpoint_hover_step(true, true, false), (false, true));
        // Over a face out of the window: the face, disarmed.
        assert_eq!(midpoint_hover_step(true, false, false), (false, false));
    }
}

#[cfg(test)]
mod field_point_tests {
    use super::field_takes_points;
    use noshape_model::params::QueryFilter;

    #[test]
    fn face_fields_take_no_edges() {
        use crate::scene_builder::PickKind;
        use noshape_model::reference::Reference;
        let r = Reference::Origin;
        let km = super::super::kind_matches;
        assert!(!km(PickKind::Edge, &r, QueryFilter::ANY_FACE), "qa5 I2");
        assert!(!km(PickKind::SketchCurve, &r, QueryFilter::ANY_FACE));
        assert!(km(PickKind::Face, &r, QueryFilter::ANY_FACE));
        assert!(km(PickKind::Edge, &r, QueryFilter::AXIS) && km(PickKind::Edge, &r, QueryFilter::DIRECTION));
        assert!(km(PickKind::Face, &r, QueryFilter::AXIS), "a cylinder gives its axis");
        // REVOLVE-AXIS-VERTEX: a point is no axis, though AXIS takes mate connectors.
        let revolve_axis = QueryFilter(QueryFilter::AXIS.0 | QueryFilter::CIRCULAR_EDGE.0);
        assert!(!km(PickKind::Vertex, &r, revolve_axis) && !km(PickKind::SketchPoint, &r, revolve_axis) && !km(PickKind::Origin, &r, revolve_axis));
        assert!(km(PickKind::Connector, &r, revolve_axis));
        // Nor a plane (live mi228-vertex-plane s10: Mirror plane takes the face under a clicked vertex).
        assert!(!km(PickKind::Vertex, &r, QueryFilter::PLANE_LIKE) && !km(PickKind::Origin, &r, QueryFilter::PLANE_LIKE));
        assert!(km(PickKind::Connector, &r, QueryFilter::PLANE_LIKE) && km(PickKind::Face, &r, QueryFilter::PLANE_LIKE));
        assert!(km(PickKind::Vertex, &r, QueryFilter::PLANE_LIKE | QueryFilter::POINT_LIKE), "Plane's entities take points");
        assert!(km(PickKind::SketchCurve, &r, QueryFilter::ANY_EDGE));
        // Fillet / Chamfer take part edges only (a sketch line lying on a
        // part's edge isn't picked); sketch-only fields take no part edges.
        let fillet = QueryFilter::EDGE | QueryFilter::ANY_FACE;
        assert!(km(PickKind::Edge, &r, fillet) && !km(PickKind::SketchCurve, &r, fillet));
        assert!(km(PickKind::SketchCurve, &r, QueryFilter::SKETCH_EDGE) && !km(PickKind::Edge, &r, QueryFilter::SKETCH_EDGE));
        // HOLE-FACE (live): Hole locations take sketch points and explicit
        // mate connectors, not a face or a part vertex.
        let hole = QueryFilter::SKETCH_POINT | QueryFilter::MATE_CONNECTOR;
        assert!(!km(PickKind::Face, &r, hole) && !km(PickKind::Vertex, &r, hole));
        assert!(km(PickKind::SketchPoint, &r, hole) && km(PickKind::Connector, &r, hole));
        // A vertex field still takes part vertices.
        assert!(km(PickKind::Vertex, &r, QueryFilter::VERTEX | QueryFilter::MATE_CONNECTOR));
    }

    #[test]
    fn direction_fields_take_the_edge_not_its_midpoint() {
        assert!(!field_takes_points(QueryFilter::DIRECTION));
        assert!(!field_takes_points(QueryFilter::AXIS));
        assert!(field_takes_points(QueryFilter::POINT_LIKE));
        assert!(field_takes_points(QueryFilter::MATE_CONNECTOR));
        assert!(field_takes_points(QueryFilter::SKETCH_POINT | QueryFilter::MATE_CONNECTOR));
        assert!(!field_takes_points(QueryFilter::ANY_EDGE | QueryFilter::VERTEX | QueryFilter::NO_EDGE_POINT));
        assert!(!field_takes_points(QueryFilter::BODY | QueryFilter::WIRE_BODY | QueryFilter::POINT_BODY | QueryFilter::MATE_CONNECTOR), "Transform's parts");
    }
}

#[cfg(test)]
mod box_take_tests {
    use super::{PickKind, PickTarget, QueryFilter, Reference, box_field_picks, box_takes};
    #[test]
    fn a_box_into_an_edge_field_takes_edges_not_faces() {
        let t = |kind, i: u32| PickTarget { reference: Reference::SketchEntity { sketch: noshape_model::reference::FeatureId(1), entity: i }, kind, anchor: None };
        let targets = [t(PickKind::Face, 1), t(PickKind::Edge, 2), t(PickKind::Face, 3), t(PickKind::Edge, 4)];
        let fillet = noshape_model::features::get("fillet").and_then(|f| f.params.iter().find_map(|p| match p.kind {
            noshape_model::params::ParamKind::Query { filter, .. } => Some(filter),
            _ => None,
        }));
        let fillet = fillet.expect("Fillet's Entities to fillet");
        assert!(fillet.intersects(QueryFilter::ANY_FACE), "Fillet takes faces too");
        assert_eq!(box_field_picks(&targets, fillet), vec![&targets[1].reference, &targets[3].reference]);
        assert_eq!(box_field_picks(&targets, QueryFilter::ANY_FACE), vec![&targets[0].reference, &targets[2].reference]);
        assert!(box_field_picks(&[targets[0].clone(), targets[2].clone()], fillet).is_empty(), "faces alone: none into Fillet");
    }

    /// Live BOX-FILLET-FACES: Extrude's "Faces and sketch regions" takes the planar faces of a preselected tube,
    /// not its cylinders; Wrap's face field takes both.
    #[test]
    fn a_planar_face_field_takes_no_cylinder() {
        use noshape_kernel::{Plane, Surface};
        let extrude = QueryFilter::SKETCH_REGION | QueryFilter::PLANAR_FACE;
        let plane = Surface::Plane(Plane::xy());
        let cylinder = Surface::Cylinder { origin: glam::DVec3::ZERO, axis: glam::DVec3::Z, x_dir: glam::DVec3::X, radius: 0.01 };
        assert!(super::surface_fits(&plane, extrude));
        assert!(!super::surface_fits(&cylinder, extrude));
        assert!(super::surface_fits(&cylinder, QueryFilter::PLANAR_FACE | QueryFilter::CYLINDRICAL_FACE));
    }

    /// Live wr212-target-top: Wrap's Target (std: a cylinder or a cone) refuses the cylinder's flat top.
    #[test]
    fn a_cylinder_or_cone_field_takes_no_plane() {
        use noshape_kernel::{Plane, Surface};
        let target = QueryFilter::CYLINDRICAL_FACE;
        let cone = Surface::Cone { origin: glam::DVec3::ZERO, axis: glam::DVec3::Z, x_dir: glam::DVec3::X, ref_radius: 0.01, half_angle: 0.2, apex: glam::DVec3::new(0.0, 0.0, -0.05) };
        let cylinder = Surface::Cylinder { origin: glam::DVec3::ZERO, axis: glam::DVec3::Z, x_dir: glam::DVec3::X, radius: 0.01 };
        assert!(super::surface_fits(&cone, target));
        assert!(super::surface_fits(&cylinder, target));
        assert!(!super::surface_fits(&Surface::Plane(Plane::xy()), target));
    }

    /// Live mf57-top-face: Modify fillet's "Fillet faces to modify" (std: no planes) takes no plain top face, a fillet's
    /// cylinder yes.
    #[test]
    fn a_curved_face_field_takes_no_plane() {
        use noshape_kernel::{Plane, Surface};
        let cylinder = Surface::Cylinder { origin: glam::DVec3::ZERO, axis: glam::DVec3::Z, x_dir: glam::DVec3::X, radius: 0.01 };
        assert!(!super::surface_fits(&Surface::Plane(Plane::xy()), QueryFilter::CURVED_FACE));
        assert!(super::surface_fits(&cylinder, QueryFilter::CURVED_FACE));
    }

    /// PREVIEW-SELF-PICK: the open feature's own faces and the edges touching them aren't picked.
    #[test]
    fn a_feature_does_not_pick_its_own_geometry() {
        use noshape_model::reference::{FeatureId, Role, TopoName};
        use std::sync::Arc;
        let face = |f: u64| Arc::new(TopoName::Face { feature: FeatureId(f), role: Role::New(0) });
        let fillet = FeatureId(2);
        assert!(super::made_by(&Reference::Face((*face(2)).clone()), fillet));
        assert!(super::made_by(&Reference::Edge(TopoName::Edge { faces: [face(1), face(2)], ordinal: 0 }), fillet));
        assert!(!super::made_by(&Reference::Edge(TopoName::Edge { faces: [face(1), face(1)], ordinal: 0 }), fillet));
        assert!(!super::made_by(&Reference::Face((*face(1)).clone()), fillet));
    }

    #[test]
    fn select_other_in_a_fillet_lists_no_part() {
        use super::select_other_fits;
        let fillet = noshape_model::features::get("fillet").and_then(|f| f.params.iter().find_map(|p| match p.kind {
            noshape_model::params::ParamKind::Query { filter, .. } => Some(filter),
            _ => None,
        }));
        let fillet = fillet.expect("Fillet's Entities to fillet");
        assert!(!select_other_fits(&Reference::Body(noshape_model::BodyId { feature: noshape_model::reference::FeatureId(1), index: 0 }), fillet));
        assert!(select_other_fits(&Reference::Body(noshape_model::BodyId { feature: noshape_model::reference::FeatureId(1), index: 0 }), QueryFilter::BODY));
        // Nor a plane (live2 ev1214-ps-fillet-select-other-on-edge: Face, Edge, Face, Face; no Front plane), which a
        // plane field keeps.
        let front = Reference::Plane(noshape_model::reference::DatumPlane::Front);
        assert!(!select_other_fits(&front, fillet), "Fillet lists no plane");
        assert!(select_other_fits(&front, QueryFilter::PLANE), "a plane field lists it");
    }

    #[test]
    fn box_takes_no_planes_origin_or_connectors() {
        for k in [PickKind::Plane, PickKind::Origin, PickKind::Connector] {
            assert!(!box_takes(k), "{k:?}");
        }
        for k in [PickKind::Face, PickKind::Edge, PickKind::SketchCurve, PickKind::SketchPoint] {
            assert!(box_takes(k), "{k:?}");
        }
    }
}

#[cfg(test)]
mod roll_item_tests {
    use super::roll_items;
    #[test]
    fn roll_items_as_live() {
        // 30 features, the bar just under Extrude 1 (row 1).
        assert_eq!(roll_items(1, 2, 30), (false, true), "Extrude 1: Roll to end only");
        assert_eq!(roll_items(29, 2, 30), (true, true), "Chamfer 5, rolled back");
        assert_eq!(roll_items(20, 2, 30), (true, true), "Fillet 5, rolled back");
        // The bar at the end.
        assert_eq!(roll_items(29, 30, 30), (false, false), "the last feature: neither");
        assert_eq!(roll_items(10, 30, 30), (true, false), "a middle feature: Roll to here");
    }
}

#[cfg(test)]
mod autoscroll_tests {
    use super::list_autoscroll_speed as v;
    // Live's list: y 144..708.
    const T: f32 = 144.0;
    const B: f32 = 708.0;
    fn within(got: f32, want: f32) -> bool {
        (got - want).abs() <= 0.15 * want.abs()
    }
    #[test]
    fn autoscroll_speeds_as_live() {
        // Bottom edge: live px/s by the distance above (+) / below (−) it.
        for (d, want) in [(70.0, 33.0), (50.0, 172.0), (30.0, 191.0), (20.0, 192.0), (10.0, 201.0), (2.0, 204.0), (-10.0, 203.0), (-40.0, 385.0), (-192.0, 600.0), (58.0, 155.0)] {
            let got = v(B - d, T, B);
            assert!(within(got, want), "{d} above the bottom: {got} vs live {want}");
        }
        // Top edge (scrolling up).
        for (d, want) in [(50.0, -177.0), (20.0, -194.0), (10.0, -203.0), (2.0, -207.0), (-10.0, -219.0), (-40.0, -347.0), (56.0, -142.0)] {
            let got = v(T + d, T, B);
            assert!(within(got, want), "{d} below the top: {got} vs live {want}");
        }
        // No autoscroll mid-list or 100 px inside an edge.
        for y in [450.0, B - 100.0, B - 150.0, T + 100.0] {
            assert_eq!(v(y, T, B), 0.0, "y {y}");
        }
    }
}

/// Whether an edge's polyline has two ends (a closed edge's starts and ends
/// at its seam, within the polyline's float rounding).
fn has_ends(pl: &[glam::DVec3]) -> bool {
    let len: f64 = pl.windows(2).map(|w| w[0].distance(w[1])).sum();
    pl.len() >= 2 && pl[0].distance(pl[pl.len() - 1]) > len * 1e-4
}

#[cfg(test)]
mod edge_end_tests {
    use glam::DVec3;

    /// Live 1698: a circle (closed) has no midpoint; a line and an arc do.
    #[test]
    fn closed_edges_have_no_ends() {
        let circle: Vec<DVec3> = (0..=64).map(|i| {
            let a = i as f64 / 64.0 * std::f64::consts::TAU;
            // f32 rounding as in the display mesh.
            DVec3::new((9.0 * a.cos()) as f32 as f64, (9.0 * a.sin()) as f32 as f64, 10.0)
        }).collect();
        assert!(!super::has_ends(&circle));
        assert!(super::has_ends(&[DVec3::ZERO, DVec3::new(60.0, 0.0, 0.0)]));
        assert!(super::has_ends(&circle[..33]));
    }
}

/// Which list a remembered parameter is kept in: lengths and angles per the document's unit, the rest everywhere.
fn remembered_group(kind: &noshape_model::params::ParamKind, units: &noshape_units::UnitPrefs) -> String {
    use noshape_model::params::{NumKind, ParamKind};
    match kind {
        ParamKind::Num(n) if n.kind == NumKind::Length => length_group(units),
        ParamKind::Num(n) if n.kind == NumKind::Angle => format!("angle:{:?}", units.angle),
        _ => String::new(),
    }
}

/// Mass properties' Part tab job: (parts, the model's address, their densities, variance shown) → (the parts' mass
/// properties, their variance).
pub type PartsMassKey = (Vec<BodyId>, usize, Vec<Option<f64>>, bool);
pub type PartsMass = (Option<noshape_model::regen::measure::MassProperties>, Option<noshape_model::regen::measure::MassProperties>);
/// Its Face tab job: (faces, the model's address, variance shown).
pub type FaceMassKey = (Vec<Reference>, usize, bool);

/// Mass properties' Face tab for some faces: their surface properties when coplanar (and the first one's plane),
/// the total area and perimeter, the variance.
#[derive(Clone)]
pub struct FaceMass {
    pub any: bool,
    pub coplanar: bool,
    pub props: Vec<noshape_kernel::MassProperties>,
    pub first: Option<noshape_kernel::Plane>,
    pub area: f64,
    pub perimeter: f64,
    pub var: Option<noshape_model::regen::measure::FaceVariance>,
}

/// Live's Shift+click in the feature list and the Parts list (feel/featurelist.json): the rows from the anchor (the
/// last row clicked) to `clicked` join the selection, or leave it when `clicked` is already selected. Without an
/// anchor in `order`, only `clicked`.
pub(super) fn list_shift_click<T: Clone + PartialEq>(order: &[T], selected: &[T], anchor: Option<&T>, clicked: &T) -> Vec<T> {
    let (Some(i), Some(j)) = (anchor.and_then(|a| order.iter().position(|x| x == a)), order.iter().position(|x| x == clicked)) else {
        return if selected.contains(clicked) { selected.to_vec() } else { selected.iter().cloned().chain([clicked.clone()]).collect() };
    };
    let range = &order[i.min(j)..=i.max(j)];
    if selected.contains(clicked) {
        return selected.iter().filter(|x| !range.contains(x)).cloned().collect();
    }
    let mut out = selected.to_vec();
    out.extend(range.iter().filter(|x| !selected.contains(x)).cloned());
    out
}

/// A measurement under the pointer: its label, its X / Y / Z legs (a component row) rather than its line, and whether
/// the summary bar's value (else a Measure panel row).
#[derive(Clone, Debug, PartialEq)]
pub struct MeasureHover {
    pub label: String,
    pub legs: bool,
    pub bar: bool,
}

/// Sideways pointer movement per folder level of a feature drag's drop (live feel/featurelist.json: Math.floor(clientX
/// / 19)).
pub(super) const LIST_LEVEL_PX: f32 = 19.0;

/// Moved features go into `parent`, those of a folder moved along staying in it.
fn move_into(ps: &mut noshape_model::partstudio::PartStudio, moving: &[FeatureId], along: Option<u32>, parent: Option<u32>) {
    let inside = along.map(|f| ps.folder_features(f)).unwrap_or_default();
    for id in moving.iter().filter(|id| !inside.contains(id)) {
        if let Some(f) = ps.feature_mut(*id) {
            f.folder = parent;
        }
    }
    if let Some(f) = along.and_then(|f| ps.folder_mut(f)) {
        f.parent = parent;
    }
}

/// The folder a drop between two feature rows lands in (live feel/featurelist.json "folders"): the row's own folder
/// from its top half, the folder of the row above from its bottom half; `steps` sideways levels (negative: left) move
/// it out toward the folders the two rows share or into the deeper side's (a last child's bottom half 19 px left:
/// after the folder; the top half below a folder 19 px right: into it, after its last child).
pub(super) fn drop_folder(ps: &noshape_model::partstudio::PartStudio, moving: &[FeatureId], to: usize, after: bool, steps: i32) -> Option<u32> {
    let chain = |f: &noshape_model::partstudio::Feature| {
        let mut c = Vec::new();
        let mut at = f.folder;
        while let Some(id) = at {
            c.push(id);
            at = ps.folder(id).and_then(|fd| fd.parent);
        }
        c.reverse();
        c
    };
    let rest: Vec<&noshape_model::partstudio::Feature> = ps.features.iter().filter(|f| !moving.contains(&f.id)).collect();
    let row = ps.features.get(to)?;
    let at = rest.iter().position(|f| f.id == row.id);
    let (above, below) = match (at, after) {
        (Some(i), true) => (rest.get(i).map(|f| chain(f)), rest.get(i + 1).map(|f| chain(f))),
        (Some(i), false) => (i.checked_sub(1).and_then(|k| rest.get(k)).map(|f| chain(f)), rest.get(i).map(|f| chain(f))),
        (None, _) => (None, Some(chain(row))),
    };
    let (above, below) = (above.unwrap_or_default(), below.unwrap_or_default());
    let shared = above.iter().zip(&below).take_while(|(a, b)| a == b).count();
    let (near, far) = if after { (&above, &below) } else { (&below, &above) };
    let level = (near.len() as i32 + steps).clamp(shared as i32, near.len().max(far.len()) as i32) as usize;
    let side = if level <= near.len() { near } else { far };
    level.checked_sub(1).and_then(|l| side.get(l)).copied()
}

/// Whether a value refers to a #variable (anywhere in an array's items).
fn uses_variables(v: &ParamValue) -> bool {
    match v {
        ParamValue::Expr(e) => noshape_units::parse(&e.text).map_or(e.text.contains('#'), |x| !x.variables().is_empty()),
        ParamValue::Array(items) => items.iter().any(|it| it.0.values().any(uses_variables)),
        _ => false,
    }
}

/// Live: one length memory for metric documents, one for inch (foot, yard) ones.
/// Whether an older store's per-unit length group ("length:Inch") is an inch-system one.
fn legacy_imperial(unit: &str) -> bool {
    matches!(unit, "Inch" | "Foot" | "Yard")
}

fn length_group(units: &noshape_units::UnitPrefs) -> String {
    use noshape_units::LengthUnit as L;
    let imperial = matches!(units.length, L::Inch | L::Foot | L::Yard);
    format!("length:{}", if imperial { "imperial" } else { "metric" })
}

/// The sketch a region or curve of it stands for in a field that takes whole sketches only (std tag.fs: Tag's Sketch
/// profile is a FeatureList; live tg65-basic: the region clicked reads "Sketch 1").
fn sketch_for_field(r: &Reference, filter: QueryFilter) -> Option<Reference> {
    if !whole_sketch_field(filter) {
        return None;
    }
    match r {
        Reference::SketchRegion { sketch, .. } | Reference::SketchEntity { sketch, .. } => Some(Reference::Sketch(*sketch)),
        Reference::Face(n) if filter.intersects(QueryFilter::FEATURE) => n.creator().map(Reference::Feature),
        _ => None,
    }
}

/// A field taking whole sketches (or features) only, none of their parts: a click on geometry picks its feature
/// (live tg110-frame-face: a face of Extrude 1 puts "Extrude 1" in Tag's Sketch profile).
pub(super) fn whole_sketch_field(filter: QueryFilter) -> bool {
    filter.intersects(QueryFilter::SKETCH) && !filter.intersects(QueryFilter::SKETCH_REGION | QueryFilter::SKETCH_EDGE | QueryFilter::SKETCH_POINT)
}

/// A dialog's preview made with coarse meshes, to be meshed again as finely as the part (live draws a circle with 72
/// segments, also under an open dialog; a preview has 12). It runs on a Regenerator of its own, so nothing waits for it.
struct FinerPass {
    regen: noshape_model::regen::Regenerator,
    studio: noshape_model::partstudio::PartStudio,
    config: noshape_model::configuration::ConfigValues,
    units: noshape_units::UnitPrefs,
    opts: noshape_model::regen::RegenOptions,
}

impl FinerPass {
    /// The pass to follow `r`, which `held` just made, when any of its meshes is coarse.
    fn after(r: &noshape_model::regen::RegenResult, held: &noshape_model::regen::Regenerator, studio: noshape_model::partstudio::PartStudio, config: noshape_model::configuration::ConfigValues, units: noshape_units::UnitPrefs, opts: noshape_model::regen::RegenOptions) -> Option<Self> {
        let wanted = r.needs_refine && !r.cancelled;
        wanted.then(|| Self { regen: held.snapshot(), studio, config, units, opts: noshape_model::regen::RegenOptions { preview_meshes: false, ..opts } })
    }

    fn run(mut self) -> Option<StudioDisplay> {
        noshape_render::threads::lower_priority();
        let r = self.regen.regenerate(&self.studio, &self.config, &self.units, &self.opts);
        (!r.cancelled).then_some(r.display)
    }
}
