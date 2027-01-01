//! Part Studio tab: toolbar, feature list (with rollback bar), parts list,
//! 3D viewport with selection, and feature dialogs with live preview.

mod analysis;
mod repair_view;
mod appearance;
mod behaviors;
// What an agent's call asks of this view (live mode).
#[path = "../agent_window/studio.rs"]
mod agent_window;
mod create_selection;
mod hole_callout;
mod triad;
mod material_data;
mod material_panel;
mod where_used;
mod config_panel;
mod custom_features;
mod custom_tables;
pub mod input_propagation;
mod config_ids;
mod config_var_dialog;
mod annotations_ui;
mod scope;
mod default_tolerances;
mod tolerance_editor;
mod pending;
mod perf_script;
mod fab_panel;
mod flat_view;
mod sheet_metal_panel;
mod feature_ops;
mod manipulators;
mod menus;
mod box_select;
mod section;
mod section_manip;
mod sketch;
pub mod shortcut_cmds;
mod analysis_tools;
pub use noshape_scene::environment_maps;
pub mod reflection;
mod thickness;
mod flatten_tool;
mod draft_tool;
pub mod export;
mod flat_export;
pub mod cached_open;
mod display_cache;
mod connector_look;
mod inference;
mod healthy;
mod plane_handles;
mod shown_dims;
pub mod toolbar_prefs;
pub mod view_cube;
mod table_keys;
mod value_ink;
mod view_tools;
mod ui_script;
mod in_context;
pub use in_context::PartStudioEvent;

use crate::actions::*;
use crate::sketch_mode::SketchEditor;
use crate::assets::{has_icon, icon_path};
use crate::doc_model::{DocEvent, DocModel};
use crate::feature_dialog::{DialogEvent, FeatureDialog, RefLabeler};
use crate::gpu::Gpu;
use crate::scene_builder::{self, BuiltScene, GpuCache, PickKind, SceneOptions};
use noshape_scene::sketch_split::SplitFor;
use crate::viewport::{Viewport, ViewportEvent};
use gpui_kit::component::{Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use crate::os_menu::OsContextMenuExt as _;
use gpui_kit::*;
use crate::ui::TipExt as _;
use noshape_model::display::{FeatureStatus, StudioDisplay};
use noshape_model::document::TabId;
use noshape_model::features::{self, FeatureType};
use noshape_model::params::{Hints, ParamKind, ParamValue, ParamValues, QueryFilter};
use noshape_model::partstudio::{Feature, PartStudio};
use noshape_model::reference::{BodyId, DatumPlane, FeatureId, Reference, TopoName};
use noshape_model::regen::{RegenOptions, Regenerator};
use noshape_model::sketch_feature::SketchData;
use noshape_ops::studio::Visibility;
use noshape_render::StandardView;
use parking_lot::Mutex;
use std::sync::Arc;
use std::time::Duration;

/// Toolbar layout: groups of feature ids; the first id of an inner list is
/// the face button, the rest live in its dropdown.
/// The Part Studio toolbar as live (dom/toolbar-partstudio.txt,
/// dropdowns-partstudio.json): groups between separators, each a list of
/// buttons; a button with several tools is a split tool with a dropdown.
const TOOLBAR: &[&[&[&str]]] = &[
    &[&["sketch"]],
    &[&["extrude"], &["revolve"], &["sweep"], &["loft"], &["thicken", "enclose"]],
    &[&["fillet", "faceBlend"], &["chamfer"], &["draft", "bodyDraft"], &["rib"], &["shell"], &["hole"], &["externalThread"]],
    &[&["linearPattern", "circularPattern", "curvePattern"], &["mirror"]],
    &[&["booleanBodies"], &["splitPart"], &["transform", "wrap", "decal"], &["deleteBodies"]],
    &[&["modifyFillet"], &["deleteFace"], &["moveFace"], &["replaceFace"]],
    &[
        &["cPlane"],
        &["offsetSurface", "boundarySurface", "fill", "extendSurface", "ruledSurface", "mutualTrim", "constrainedSurface"],
        &["helix", "fitSpline", "projectCurves", "bridgingCurve", "compositeCurve", "intersectionCurve", "trimCurve", "isocline", "offsetCurveOnFace", "isoparametricCurve", "editCurve", "routingCurve"],
        &["mateConnector"],
        &["importDerived"],
        &["assignVariable", "queryVariable"],
        &["compositePart"],
        &["tag"],
    ],
    &[&["frame"], &["frameTrim"], &["gusset"], &["endcap"], &["cutlist"]],
    &[&["sheetMetalStart", "sheetMetalFlange", "sheetMetalHem", "sheetMetalTab", "sheetMetalBend", "sheetMetalJog", "sheetMetalFormed", "sheetMetalLoft", "sheetMetalMakeJoint", "sheetMetalCorner", "sheetMetalBendRelief", "sheetMetalCornerBreak", "sheetMetalEnd", "pcbStart", "pcbEnd"]],
];

/// Customize toolbar's tool sets: the toolbar groups, then ⊞ "Add custom
/// features" (live 341: it has a sled and is listed as a tool).
/// How long a regeneration waits for a Regenerator held by work no one wants any more (an aborted run still in a
/// kernel step) before it starts on a fresh one.
const LOCK_GRACE: Duration = Duration::from_millis(300);

/// The last finished run's per-feature results and display meshes ([`Regenerator::snapshot`]), shared: what a fresh
/// Regenerator starts from (only the features after the edit regenerate: cf-straight-spline, an edit after a cancel
/// 17.4 s on a blank one, 8-17 ms on this).
pub(super) type RegenSeed = Arc<Mutex<Option<Regenerator>>>;

/// The Regenerator a regeneration runs on: `regen` once it is free. One aborted while waiting doesn't run (`None`).
/// Unless `waits` (an earlier run whose features it uses still computes), past [`LOCK_GRACE`] it doesn't wait for
/// work no one wants any more that still holds `regen` (an aborted run in a kernel step): it gets a fresh one, from
/// `seed`.
pub(super) fn regenerator_for(regen: &Arc<Mutex<Regenerator>>, waits: bool, cancel: Option<&noshape_model::regen::RegenCancel>, seed: &RegenSeed) -> Option<Arc<Mutex<Regenerator>>> {
    let start = std::time::Instant::now();
    loop {
        if regen.try_lock_for(Duration::from_millis(20)).is_some() {
            return Some(regen.clone());
        }
        if cancel.is_some_and(|c| c.aborted()) {
            return None;
        }
        if !waits && start.elapsed() >= LOCK_GRACE {
            let fresh = seed.lock().as_ref().map(Regenerator::snapshot).unwrap_or_default();
            return Some(Arc::new(Mutex::new(fresh)));
        }
    }
}

const TOOLSETS: usize = TOOLBAR.len() + 1;
const ADD_CUSTOM_SET: usize = TOOLBAR.len();
static ADD_CUSTOM: [&str; 1] = ["addCustomFeatures"];

/// A narrow window (live part-studio/220-221, dom/toolbar-narrow-900*.txt):
/// a collapsed group is one split tool, its face the tool last used from it
/// (else its first), every tool of the group in its dropdown.
/// `toolbar_faces` keys of the collapsed groups (apart from the full ones).
const COLLAPSED_KEY: [&str; 9] = ["~0", "~1", "~2", "~3", "~4", "~5", "~6", "~7", "~8"];

/// A message's bubble: info / warning / error colours, `Ok` (`flash_success`) Onshape's green ✓ toast.
fn bubble_kind(st: &FeatureStatus) -> crate::os_ui::BubbleKind {
    match st {
        FeatureStatus::Error => crate::os_ui::BubbleKind::Error,
        FeatureStatus::Warning => crate::os_ui::BubbleKind::Warning,
        FeatureStatus::Ok => crate::os_ui::BubbleKind::Success,
        _ => crate::os_ui::BubbleKind::Info,
    }
}

/// Every tool of toolbar group `gi`, in order (a collapsed group's dropdown).
fn collapsed_group(gi: usize) -> &'static [&'static str] {
    static LISTS: std::sync::OnceLock<Vec<Vec<&'static str>>> = std::sync::OnceLock::new();
    LISTS.get_or_init(|| TOOLBAR.iter().map(|g| g.iter().flat_map(|items| items.iter().copied()).collect()).collect())[gi].as_slice()
}

/// Icon file for a feature type id.
pub fn feature_icon(type_id: &str) -> SharedString {
    if noshape_model::custom::is_custom(type_id) {
        return icon_path(features::get(type_id).map(|t| t.icon).unwrap_or("custom-feature"));
    }
    let name = match type_id {
        "cPlane" => "plane",
        // Live (behaviours "icons2 (10-23) feature-list row icons"): these
        // have no icon of their own; the client shows its fallback, the red
        // warning triangle, whatever the feature's status.
        "cPoint" | "copyPart" | "sheetMetalRip" | "sheetMetalUnfold" | "sheetMetalRefold" => "feature-studio-error",
        "assignVariable" => "variable",
        "queryVariable" => "query-variable",
        "booleanBodies" => "boolean",
        "splitPart" => "split",
        "deleteBodies" => "delete-part",
        "projectCurves" => "projected-curve",
        "offsetCurveOnFace" => "offset-curve",
        "isoparametricCurve" => "isoparametric",
        "extendSurface" => "move-boundary",
        "sheetMetalStart" => "sheet-metal",
        "sheetMetalFlange" => "flange",
        "sheetMetalHem" => "hem",
        "sheetMetalTab" => "tab",
        "sheetMetalBendRelief" => "bend-relief",
        "sheetMetalCornerBreak" => "corner-break",
        "sheetMetalCorner" => "corner-relief",
        "sheetMetalJoint" => "joint",
        "sheetMetalMakeJoint" => "sheet-metal-make-joint",
        "sheetMetalJog" => "jog",
        "sheetMetalFormed" => "form",
        "pcbStart" => "pcb-start",
        "pcbEnd" => "pcb-end",
        "endcap" => "end-cap",
        "cutlist" => "cut-list",
        "importDerived" => "derived",
        "importForeign" => "import-foreign",
        "externalThread" => "external-thread",
        "faceBlend" => "face-blend",
        "modifyFillet" => "modify-fillet",
        "bodyDraft" => "body-draft",
        other => {
            // camelCase -> kebab-case
            let mut s = String::new();
            for (i, ch) in other.chars().enumerate() {
                if ch.is_uppercase() && i > 0 {
                    s.push('-');
                }
                s.push(ch.to_ascii_lowercase());
            }
            // A type without an icon: the client's fallback (live), not a part.
            return icon_path(if has_icon(&s) { &s } else { "feature-studio-error" });
        }
    };
    icon_path(name)
}

/// A menu entry's action on the Part Studio view.
/// Live's feature list hover debounce (feel/featurelist.json "geometry_highlight").
const LIST_HOVER_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(100);
/// How long the pointer stays off a held feature row (dropped, double-clicked) before its tooltip may show again.
const ROW_TIP_RELEASE: std::time::Duration = std::time::Duration::from_millis(250);

type ViewAction = Box<dyn Fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)>;

/// The last finished regeneration of the committed document (no dialog
/// open), with what it was computed from (`PartStudioView::last_done`).
#[derive(Clone)]
struct ShownResult {
    studio: Arc<PartStudio>,
    upto: Option<usize>,
    config: noshape_model::configuration::ConfigValues,
    display: Arc<StudioDisplay>,
    context: Option<Arc<noshape_model::regen::context::Context>>,
    /// A full regeneration (no rollback, no sketch edited): its document
    /// variables.
    full: Option<std::collections::BTreeMap<String, noshape_units::Quantity>>,
}

thread_local! {
    /// The Part Studio views, by document and tab ([`committed_context`]).
    static OPEN_VIEWS: std::cell::RefCell<std::collections::HashMap<(EntityId, TabId), WeakEntity<PartStudioView>>> = Default::default();
}

/// The regenerated Part Studio `tab` of `doc` shows, when it is current in
/// configuration `config` (a drawing of it uses that instead of
/// regenerating the studio again).
pub fn committed_context(doc: &Entity<DocModel>, tab: TabId, config: &noshape_model::configuration::ConfigValues, cx: &App) -> Option<Arc<noshape_model::regen::context::Context>> {
    let view = OPEN_VIEWS.with(|m| m.borrow().get(&(doc.entity_id(), tab)).and_then(|v| v.upgrade()))?;
    let d = &doc.read(cx).session.doc;
    let Some(noshape_model::TabContent::PartStudio(studio)) = d.tab(tab).map(|t| &t.content) else { return None };
    view.read(cx).committed_context(studio, &noshape_model::variables::element_variables(d, tab), config)
}

/// Tag's Part to add (Form).
const TAG_PART: &str = "positivePart";

struct EditSession {
    dialog: Entity<FeatureDialog>,
    /// Index the feature occupies (new features are inserted at the rollback bar).
    index: usize,
    is_new: bool,
    _sub: Subscription,
    /// Dialog-local undo (Onshape: Ctrl+Z inside an open dialog or sketch
    /// undoes the last change to the draft, not the document's last edit).
    history: DraftHistory,
    /// The document's newest undo step when the dialog opened: a document edit made since (a field's Configure)
    /// is in the dialog's Undo too (live ui-parity config-depth-configure).
    doc_undo_at_open: Option<noshape_store::MicroversionId>,
    /// An edited Tag's Part to add as opened, till it changes: only then does that part light its creator
    /// (live tg166-tag-reedit).
    tag_part_at_open: Option<ParamValue>,
    /// The edited feature as the document has it, and the configuration it is shown in.
    stored: Option<(Feature, noshape_model::configuration::ConfigValues)>,
    /// The sketch's model was reached (its plane picked) in this session: the plane's pick undone, the state still
    /// lists an empty sketch (live ud365-undo-in-sketch-after-ok-feature s30).
    sketch_reached: bool,
}

/// An edit of the document among a draft's steps.
struct DocStep {
    at: usize,
    /// Planes and sketches the dialog hid or showed, before and after: not in the document's own history.
    shown: Option<(SketchShows, SketchShows)>,
}

/// What an open sketch or feature dialog hid or showed, at one time.
#[derive(Clone)]
struct SketchShows {
    stored: Option<Visibility>,
    /// The sketch itself is hidden here ([`crate::sketch_mode::SketchEditor::hidden_here`]).
    sketch_hidden: bool,
    /// The feature's own sketches hidden here ([`behaviors::UiState::edit_hidden`]).
    used_hidden: Vec<FeatureId>,
}

/// What Undo or Redo takes from beside the draft.
enum DocEdit {
    Committed,
    Shown(SketchShows),
}

/// Snapshots of the draft feature while its dialog is open.
pub struct DraftHistory {
    undo: Vec<Feature>,
    redo: Vec<Feature>,
    /// The draft as the dialog opened, its sketch solved with today's values.
    opened: Feature,
    /// Reopened with Restore: its changes are still unsaved.
    restored: bool,
    /// The draft as of the last checkpoint.
    last: Feature,
    /// A viewport gesture is in progress: its steps become one undo entry.
    dragging: bool,
    /// The next change is editing logic following the last step (live: part of it, not a step of its own).
    absorb: bool,
    /// Edits of the document made among the steps (planes hidden in a sketch): how many steps were before each, and
    /// for those undone how many were left to redo.
    doc_steps: Vec<DocStep>,
    doc_undone: Vec<DocStep>,
    /// The document was edited beside the draft: all it has to redo is from this dialog.
    doc_edited: bool,
    /// Such an edit is being undone or redone: the document's reload keeps the dialog.
    reloading: bool,
}

impl DraftHistory {
    const LIMIT: usize = 200;

    pub fn new(f: &Feature) -> Self {
        Self { undo: Vec::new(), redo: Vec::new(), opened: f.clone(), restored: false, last: f.clone(), dragging: false, absorb: false, doc_steps: Vec::new(), doc_undone: Vec::new(), doc_edited: false, reloading: false }
    }

    /// `f` as the state the history starts from (not a step: a spline from before handle arms given them on entry).
    pub fn rebase(&mut self, f: &Feature) {
        if self.undo.is_empty() {
            self.opened = f.clone();
            self.last = f.clone();
        }
    }

    /// Variables of the stored feature were renamed, `was` before and `now` after: every state's untouched values follow.
    fn take_renames(&mut self, was: &Feature, now: &Feature) {
        for f in [&mut self.opened, &mut self.last].into_iter().chain(&mut self.undo).chain(&mut self.redo) {
            noshape_model::variable_table::take_renames(f, was, now);
        }
    }

    /// The draft's sketch went from `was` to `now` by no step of the user's: `take` (what changed it) on the recorded
    /// states too, so the next step holds only what the user did.
    pub fn take_solve(&mut self, was: &Arc<SketchData>, now: &Arc<SketchData>, take: impl Fn(&mut SketchData) -> bool) {
        let opened = self.undo.is_empty().then_some(&mut self.opened);
        for f in opened.into_iter().chain([&mut self.last]) {
            let Some(ParamValue::Sketch(d)) = f.params.0.get_mut("sketch") else { continue };
            if Arc::ptr_eq(d, was) || **d == **was {
                *d = now.clone();
            } else {
                take(Arc::make_mut(d));
            }
        }
    }

    /// A step of its own for `current` though nothing changed (Enter applying a retyped value).
    pub fn step_unchanged(&mut self, current: &Feature) {
        if *current != self.last {
            return;
        }
        self.push_step(current.clone());
    }

    /// `prev` as the newest step to undo.
    fn push_step(&mut self, prev: Feature) {
        self.undo.push(prev);
        if self.undo.len() > Self::LIMIT {
            self.undo.remove(0);
            self.doc_steps.iter_mut().for_each(|s| s.at = s.at.saturating_sub(1));
        }
        self.redo.clear();
        self.doc_undone.clear();
    }

    /// The document was edited beside the draft: a step in its place among the draft's (live2 hm1226-ptvert2 s42, s64:
    /// the planes hidden with P in a sketch turn Redo off, and the next Undo shows them again, the sketch untouched).
    pub fn doc_step(&mut self, current: &Feature) {
        self.doc_edited = true;
        self.push_doc_step(current, None);
    }

    /// Planes or sketches the dialog hid or showed: a step as [`Self::doc_step`], of the dialog alone.
    fn visibility_step(&mut self, current: &Feature, before: SketchShows, after: SketchShows) {
        self.push_doc_step(current, Some((before, after)));
    }

    fn push_doc_step(&mut self, current: &Feature, shown: Option<(SketchShows, SketchShows)>) {
        self.checkpoint(current);
        self.doc_steps.push(DocStep { at: self.undo.len(), shown });
        self.redo.clear();
        self.doc_undone.clear();
    }

    /// The next Undo (or Redo) when it is an edit beside the draft; it counts as done.
    fn take_doc_step(&mut self, redo: bool, current: &Feature) -> Option<DocEdit> {
        if !redo && !self.doc_steps.is_empty() {
            self.checkpoint(current);
        }
        let (from, to, left, other) = match redo {
            true => (&mut self.doc_undone, &mut self.doc_steps, self.redo.len(), self.undo.len()),
            false => (&mut self.doc_steps, &mut self.doc_undone, self.undo.len(), self.redo.len()),
        };
        let mut step = from.pop_if(|s| s.at == left)?;
        let edit = match &step.shown {
            Some((before, after)) => DocEdit::Shown(if redo { after } else { before }.clone()),
            None => DocEdit::Committed,
        };
        step.at = other;
        to.push(step);
        Some(edit)
    }

    /// The last step becomes two: the first undo takes it back and Undo stays on, the second changes nothing (live
    /// mc-undo2-1207: a Mate connector pick its editing logic completes).
    pub fn double_last_step(&mut self) {
        if let Some(prev) = self.undo.last().cloned() {
            self.undo.push(prev);
        }
    }

    /// Record `current` if it differs from the last checkpoint.
    pub fn checkpoint(&mut self, current: &Feature) -> bool {
        if *current == self.last {
            return false;
        }
        if std::mem::take(&mut self.absorb) {
            self.last = current.clone();
            return false;
        }
        // A sketch's hidden stand-ins (the Origin's point, made when a first
        // click snaps to it) aren't a step: nothing shows (live: Undo stays
        // off after a line's first click on the origin).
        // Nor does undoing the next step keep one: it would snap as a point of the sketch (live2 hm1218-snapprio s2505).
        // One that goes again (Escape after that click) isn't a step either: Undo takes back the step before (live
        // ev1211-tile-over-line-line-tool-undo-redo s36).
        if only_hidden_differs(&self.last, current) {
            if new_hidden(&self.last, current).is_empty() {
                self.last = current.clone();
            }
            return false;
        }
        // A constraint glyph tile dropped somewhere else isn't a step either (live sk-hover-combined-1201 4).
        if only_glyphs_moved(&self.last, current) {
            self.last = current.clone();
            return false;
        }
        let prev = std::mem::replace(&mut self.last, current.clone());
        self.push_step(prev);
        true
    }

    /// The draft to restore for Undo (`current` is the live draft).
    pub fn undo(&mut self, current: &Feature) -> Option<Feature> {
        // Unrecorded changes (e.g. mid-drag) are undone first.
        self.checkpoint(current);
        let prev = self.undo.pop()?;
        let undone = std::mem::replace(&mut self.last, prev.clone());
        self.redo.push(with_glyphs_of(undone, &prev));
        Some(prev)
    }

    /// Undo of the recorded steps only: a refused value isn't one (live ev1212-fillet-edit-radius-zero-undo-redo s68:
    /// Radius 0 mm stays, in error, and Redo stays off).
    pub fn undo_recorded(&mut self) -> Option<Feature> {
        let prev = self.undo.pop()?;
        let undone = std::mem::replace(&mut self.last, prev.clone());
        self.redo.push(with_glyphs_of(undone, &prev));
        Some(prev)
    }

    pub fn redo(&mut self) -> Option<Feature> {
        let next = self.redo.pop()?;
        self.undo.push(std::mem::replace(&mut self.last, next.clone()));
        Some(next)
    }

    /// (Undo, Redo) would do something; a held drag turns Undo on only at its release (live
    /// sk37-fillet-free-rect-then-drag s49).
    pub fn can(&self) -> (bool, bool) {
        (!self.undo.is_empty() || !self.doc_steps.is_empty(), !self.redo.is_empty() || !self.doc_undone.is_empty())
    }
}

/// `f` with its sketch's constraint tiles where `prev` has them: Undo puts a tile moved since back in its place, and Redo
/// leaves it there (live2 hm1223-tiledrag).
fn with_glyphs_of(mut f: Feature, prev: &Feature) -> Feature {
    if let (Some(ParamValue::Sketch(x)), Some(ParamValue::Sketch(p))) = (f.params.get("sketch"), prev.params.get("sketch"))
        && x.glyph_offsets != p.glyph_offsets
    {
        let mut d = (**x).clone();
        d.glyph_offsets = p.glyph_offsets.clone();
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(d)));
    }
    f
}

/// Whether `b` is `a` with only constraint tiles moved.
fn only_glyphs_moved(a: &Feature, b: &Feature) -> bool {
    let (Some(ParamValue::Sketch(x)), Some(ParamValue::Sketch(y))) = (a.params.get("sketch"), b.params.get("sketch")) else { return false };
    if x.glyph_offsets == y.glyph_offsets {
        return false;
    }
    let mut d = (**y).clone();
    d.glyph_offsets = x.glyph_offsets.clone();
    let mut g = b.clone();
    g.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(d)));
    g == *a
}

/// The reference-only entities of `b`'s sketch that `a`'s doesn't have.
fn new_hidden(a: &Feature, b: &Feature) -> Vec<u32> {
    let (Some(ParamValue::Sketch(x)), Some(ParamValue::Sketch(y))) = (a.params.get("sketch"), b.params.get("sketch")) else { return Vec::new() };
    y.sketch.entities().filter(|e| e.reference_only && x.sketch.entity(e.id).is_none()).map(|e| e.id.0).collect()
}

/// Whether `a` and `b` differ only in reference-only sketch entities, added or gone.
fn only_hidden_differs(a: &Feature, b: &Feature) -> bool {
    let (Some(ParamValue::Sketch(x)), Some(ParamValue::Sketch(y))) = (a.params.get("sketch"), b.params.get("sketch")) else { return false };
    let shown = |d: &noshape_model::sketch_feature::SketchData| d.sketch.entities().filter(|e| !e.reference_only).cloned().collect::<Vec<_>>();
    let rest = |f: &Feature| {
        let mut g = f.clone();
        g.params.set("sketch", ParamValue::Bool(false));
        g
    };
    // (A stand-in's model reference comes with it: live sk34-origin-distance-then-width s24, the Dimension tool's pick of
    // the Origin.)
    let hidden = [new_hidden(a, b), new_hidden(b, a)].concat();
    let data = |d: &noshape_model::sketch_feature::SketchData| {
        let mut v = serde_json::to_value(d).unwrap_or_default();
        if let Some(o) = v.as_object_mut() {
            o.remove("sketch");
            if let Some(refs) = o.get_mut("external_refs").and_then(|r| r.as_object_mut()) {
                refs.retain(|k, _| !hidden.iter().any(|h| h.to_string() == *k));
            }
        }
        v
    };
    shown(x) == shown(y)
        && x.sketch.constraints().eq(y.sketch.constraints())
        && data(x) == data(y)
        && rest(a) == rest(b)
}

/// Measurements of a selection (the readout, the Measure panel and its lines): computed off the UI thread
/// (`selection_measurement`); `results` is `None` until they arrive. Dropping it drops the task (a new selection's
/// replaces it; a stale result is ignored).
pub(super) struct MeasureCache {
    pub(super) selection: Vec<Reference>,
    pub(super) origin_point: bool,
    pub(super) results: Option<Vec<(String, noshape_model::regen::measure::Measurement)>>,
    _task: Task<()>,
}

/// What a new folder from the "Folder name" popup wraps: features (Add
/// selection to folder…, the header's New folder) or a folder (its row's
/// Add selection to folder…, live ui 10-25 b (2)). The same popup titled
/// "Rename" renames a part from its Appearances row (live 1717).
enum FolderTarget {
    Features(Vec<FeatureId>),
    Folder(u32),
    Part(noshape_model::BodyId),
    /// A face / feature appearance's row in the Appearance panel (live 2292: the same "Rename" popup).
    Appearance(usize),
}

pub struct PartStudioView {
    pub tab: TabId,
    doc: Entity<DocModel>,
    gpu: Gpu,
    /// Versions and history › Compare graphics.
    compare_gfx: crate::compare_graphics::CompareGraphics,
    /// Compare just opened: its zoom to fit is due, refitted while the viewport's size (the size fitted at) settles.
    compare_fit: Option<glam::DVec2>,
    /// The camera from before Compare opened: back to it when Compare ends (qa HIST-COMPARE-EXIT-CAMERA).
    before_compare: Option<noshape_render::Camera>,
    /// Versions and history › View in repair: the Repair panel's graphics while it is open.
    repair_view: Option<Entity<repair_view::RepairView>>,
    pub viewport: Entity<Viewport>,
    display: Arc<StudioDisplay>,
    /// A failed blend's picks that fail alone, asked for by its open dialog ([`noshape_model::regen::blame`]): the
    /// feature, the display it was asked under and the picks (none when the cap ran out). Off regeneration.
    blend_blame: Option<(FeatureId, Arc<StudioDisplay>, Vec<Reference>)>,
    blend_blame_task: Option<(FeatureId, Arc<StudioDisplay>, Task<()>)>,
    built: Option<BuiltScene>,
    /// While a feature dialog previews: the model before the feature, the
    /// preview blend's base (`preview_mix_base`).
    built_base: Option<BuiltScene>,
    /// The scene builder's GPU caches: also used by background builds (`apply_display_async`).
    cache: Arc<parking_lot::Mutex<GpuCache>>,
    /// Bumped by every applied display: a background scene build for an older one is dropped.
    display_seq: u64,
    /// Bumped by every scene build started: a background build's scene only lands if none started since (its
    /// display's other steps still run).
    scene_gen: u64,
    /// Bumped whenever `built` is replaced (keys what is derived from it: `no_pick`).
    built_seq: u64,
    /// For `built_seq` and the active field's pick kinds: the overlay pick ids it can't take (they leave the pick pass).
    no_pick: Option<(u64, Vec<PickKind>, Arc<[u32]>)>,
    pub selection: Vec<Reference>,
    hover: Option<Reference>,
    opts: SceneOptions,
    edit: Option<EditSession>,
    selected_features: Vec<FeatureId>,
    regen: Arc<Mutex<Regenerator>>,
    /// See [`RegenSeed`].
    regen_seed: RegenSeed,
    regen_seq: u64,
    regen_task: Option<Task<()>>,
    /// The running regenerations (model regen::runs: a newer request
    /// aborts or supersedes each).
    regen_runs: noshape_model::regen::runs::Runs,
    /// The last finished result of the committed document: cancelling a
    /// dialog shows it again at once, without waiting for the preview's (or an
    /// earlier, still running) regeneration to stop (user P1, 10-31 / 11-01).
    last_done: Option<ShownResult>,
    /// Each variable's value as its row last read it evaluated, by its value parameter.
    good_variable_texts: std::collections::HashMap<FeatureId, (String, String)>,
    /// A regeneration whose result isn't shown yet, its overlay timer and
    /// spinner.
    pending: Option<pending::Pending>,
    pending_timer: Option<Task<()>>,
    pending_spinner: Option<Entity<pending::Spinner>>,
    /// Custom features shown in the toolbar (for its width).
    focus: FocusHandle,
    /// Cached parts of the window (toolbar, viewport overlay, lists): see `cached_slice`.
    slices: Option<PsSlices>,
    /// What the list's rows last showed for the filter ([`Self::filter_key`]),
    /// so a keystroke that keeps it re-renders only the head.
    filter_rows: (FilterMatches, Vec<bool>),
    /// What the list reads from the model every frame, kept between frames
    /// (see `ListCache`).
    list_cache: std::cell::RefCell<ListCache>,
    /// The inks of the texts over the view (`value_ink.rs`), and the wait for it to stand still.
    value_inks: std::cell::RefCell<value_ink::ValueInks>,
    value_inks_wait: Option<Task<()>>,
    /// What the feature rows read from the list as a whole, set when the
    /// list renders.
    row_ctx: RowCtx,
    /// Feature rows drawn as cached views, by their state's key (`feature_row_cached`).
    /// Toolbar buttons keyed by what they show (`tool_button_cached`).
    tool_cache: std::collections::HashMap<&'static str, ((bool, bool), CachedView)>,
    row_cache: std::collections::HashMap<FeatureId, (u64, Entity<crate::cached_slice::Slice<PartStudioView>>)>,
    /// Part rows the same way (`part_row_cached`).
    part_row_cache: std::collections::HashMap<BodyId, (u64, Entity<crate::cached_slice::Slice<PartStudioView>>)>,
    fitted_once: bool,
    message: Option<(FeatureStatus, String)>,
    /// Notices `message` showed before the newest, still open (live: toasts stack).
    toasts: crate::toasts::ToastQueue<FeatureStatus>,
    /// A sketch cancelled with ✕: its draft and whether it was new,
    /// for the toast's Restore link (live sketch/68), with the toast text.
    canceled_edit: Option<(Feature, bool, String)>,
    sketch: Option<SketchEditor>,
    /// Sketch dialog options toggled before the sketch plane is picked (the
    /// editor opens with them).
    sketch_pending_options: Option<crate::sketch_mode::SketchOptions>,
    context: Option<Arc<noshape_model::regen::context::Context>>,
    context_menu: Option<(Point<Pixels>, Entity<crate::os_menu::OsMenu>, Subscription)>,
    /// A right panel's row pressed (a configuration's, a variable's), or the Assembly contexts selector: what live's
    /// focusable rows hold (the ui-parity recorder's "other").
    pub(super) panel_row_focus: FocusHandle,
    pub(super) context_select_focus: FocusHandle,
    measure_cache: Option<MeasureCache>,
    show_mass: bool,
    right_panel: Option<config_panel::RightPanel>,
    right_fit: crate::ui::RightFit,
    panel_inputs: std::collections::HashMap<String, (Entity<gpui_kit::component::input::InputState>, String)>,
    /// Panel cells whose value must pass a check before it commits.
    panel_checks: std::collections::HashMap<String, fn(&str) -> bool>,
    panel_subs: Vec<Subscription>,
    /// Panel cell that had the keyboard focus at the last render, and the
    /// commit actions of all cells: a cell is committed when the focus
    /// leaves it (GPUI does not deliver blur events for these inputs).
    panel_focused: Option<String>,
    panel_commits: std::collections::HashMap<String, config_panel::CellCommit>,
    config_values: noshape_model::configuration::ConfigValues,
    needs_regen: bool,
    palette: Option<(Entity<gpui_kit::component::input::InputState>, Subscription)>,
    palette_query: String,
    /// The Shift+/ Keyboard shortcuts sheet (app-core's, shared by the studios).
    shortcut_sheet: Option<(Entity<crate::shortcut_sheet::ShortcutSheet>, Subscription)>,
    renaming: Option<(FeatureId, Entity<gpui_kit::component::input::InputState>, Subscription)>,
    dim_input: Option<(noshape_sketch::ConstraintId, Entity<gpui_kit::component::input::InputState>, Subscription)>,
    manip_drag: Option<manipulators::ManipDrag>,
    folder_renaming: Option<(u32, Entity<gpui_kit::component::input::InputState>, Subscription)>,
    /// The "Folder name" popup: its input and what the new folder wraps.
    folder_prompt: Option<(Entity<gpui_kit::component::input::InputState>, FolderTarget, Subscription)>,
    named_views: Option<(Entity<gpui_kit::component::input::InputState>, Subscription)>,
    /// ☰ › Print…: the Print setup panel and its frame (app-core print_setup).
    print: Option<crate::print_setup::PrintPanel>,
    /// The Named views dialog's "Select a view" list and the view picked in it.
    named_view_picked: Option<String>,
    /// The typed name is used: the dialog's red "Name is already in use" until the field is cleared.
    named_view_taken: bool,
    flat_cache: Option<fab_panel::FlatCache>,
    flat_task: Option<(usize, Task<()>)>,
    /// The Sheet metal table and flat view panel's graphics area.
    flat_view: Option<Entity<flat_view::FlatView>>,
    /// The viewport sketch mode works in while it handles another view's event or draws there (the flat view's,
    /// live 2468), else the main one: see [`Self::vp`].
    active_vp: Option<Entity<Viewport>>,
    /// Onshape interaction state (hide/isolate, select other, S toolbar...).
    ui: behaviors::UiState,
    /// `NOSHAPE_PERF_SCRIPT` (benchmarks).
    perf_script: Option<perf_script::Script>,
    /// When the last regeneration was asked for: a burst (typing) waits a little to coalesce (`schedule_regen`).
    last_regen_request: Option<std::time::Instant>,
    /// Since when one background regeneration or another runs.
    regen_busy_since: Option<std::time::Instant>,
    _subs: Vec<Subscription>,
}

impl Focusable for PartStudioView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl PartStudioView {
    /// Parts or surfaces to export: its tab menu's Export… needs one (live 2409); a surface-only studio exports, a
    /// sketch-only one has "no supported geometry" (live mistakes-1125).
    pub fn has_export_geometry(&self) -> bool {
        self.display.bodies.iter().any(|b| matches!(part_section(b), "parts" | "surfaces" | "composites"))
    }

    /// The 3D viewport (smoke test).
    pub fn viewport_entity(&self) -> Entity<Viewport> {
        self.viewport.clone()
    }

    pub fn new(doc: Entity<DocModel>, tab: TabId, gpu: Gpu, window: &mut Window, cx: &mut Context<Self>) -> Self {
        OPEN_VIEWS.with(|m| m.borrow_mut().insert((doc.entity_id(), tab), cx.entity().downgrade()));
        let view = cx.entity().downgrade();
        let viewport = cx.new(|cx| {
            let mut vp = Viewport::new(gpu.clone(), window, cx);
            // What a box takes is worked out here (box_select.rs): it selects at the release.
            vp.box_by_pick = false;
            vp.long_press_cancels = Some(std::time::Duration::from_millis(520));
            vp.label_yields = Some(std::rc::Rc::new(move |id, at, clicks, vp, cx| view.upgrade().is_some_and(|v| v.read(cx).dim_label_yields(id, at, clicks, vp, cx))));
            vp
        });
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&viewport, window, |this, vp, ev, window, cx| {
            this.on_viewport_event(vp, ev, window, cx);
            this.push_tool_cursor(cx);
        }));
        subs.push(cx.subscribe_in(&doc, window, |this: &mut Self, _, ev: &DocEvent, window, cx| {
            // Any document change may change what the list's caches hold.
            *this.list_cache.get_mut() = ListCache::default();
            match ev {
                DocEvent::TabChanged(t) if *t == this.tab => {
                    if this.edited_is_gone(cx) {
                        this.cancel_edit(window, cx);
                        this.canceled_edit = None;
                        this.message = None;
                    }
                    this.place_edit(cx);
                    this.take_stored_renames(cx);
                    this.drop_gone_selection(cx);
                    this.schedule_regen(window, cx)
                }
                DocEvent::TabChanged(t) => {
                    // Variable Studio edits affect every Part Studio.
                    let doc = &this.doc.read(cx).session.doc;
                    let is_vars = matches!(doc.tab(*t).map(|t| &t.content), Some(noshape_model::TabContent::VariableStudio(_)));
                    // A changed Part Studio may be the source of our Derived features.
                    let is_source = matches!(doc.tab(*t).map(|t| &t.content), Some(noshape_model::TabContent::PartStudio(_)))
                        && this.studio(cx).is_some_and(|s| s.features.iter().any(|f| noshape_model::features::importing::is_derived(&f.type_id) && f.params.text("partStudio") == t.to_string()));
                    // A Feature Studio defining custom features used here.
                    let prefix = noshape_model::custom::type_id(*t, "");
                    let is_fs = matches!(doc.tab(*t).map(|t| &t.content), Some(noshape_model::TabContent::FeatureStudio(_)));
                    let uses_fs = is_fs && this.studio(cx).is_some_and(|s| s.features.iter().any(|f| f.type_id.starts_with(&prefix)));
                    this.take_stored_renames(cx);
                    if is_vars && this.reevaluate_draft_dimensions(cx) {
                        this.refresh_scene(true, cx);
                    }
                    if is_vars || is_source || uses_fs {
                        this.schedule_regen(window, cx);
                    } else if is_fs {
                        cx.notify(); // toolbar lists the studio's features
                    }
                }
                // A deleted Variable Studio takes its variables at once (live vi214-tab-delete-confirm s22: Extrude 1
                // fails right after the Delete tabs box).
                DocEvent::TabsChanged if noshape_model::variables::element_variables(&this.doc.read(cx).session.doc, this.tab) != this.ui.regen_vars => {
                    this.take_stored_renames(cx);
                    this.schedule_regen(window, cx)
                }
                DocEvent::Reloaded => {
                    if !this.edit.as_mut().is_some_and(|e| std::mem::take(&mut e.history.reloading)) {
                        // Closed by the document's own Undo from elsewhere, not by ✗: its Redo stays.
                        if let Some(e) = &mut this.edit {
                            e.history.doc_edited = false;
                        }
                        this.cancel_edit(window, cx);
                    }
                    this.place_edit(cx);
                    this.take_stored_renames(cx);
                    this.store_undone_changes(cx);
                    this.drop_gone_selection(cx);
                    this.schedule_regen(window, cx)
                }
                DocEvent::ComingRedone => this.store_undone_changes(cx),
                DocEvent::ConfigShown { tab, values } if *tab == this.tab => this.show_config(values.clone(), cx),
                // Live: Workspace units ✓ keeps an open sketch or feature dialog;
                // its unitless sketch dimensions keep their size like the stored
                // ones (`pin_sketch_units`).
                DocEvent::UnitsChanged { old } => {
                    this.pin_draft_units(old, cx);
                    this.schedule_regen(window, cx)
                }
                DocEvent::Error(msg) => crate::toasts::notice(this, Self::toast_parts, (FeatureStatus::Error, msg.clone()), cx),
                DocEvent::Info(msg) => crate::toasts::notice(this, Self::toast_parts, (FeatureStatus::Info, msg.clone()), cx),
                DocEvent::NoticeOver(msg) => {
                    // The same notice again gets its whole time.
                    if this.ui.message_timed.as_ref().is_some_and(|t| t.1 == *msg) {
                        this.ui.message_timed = None;
                    }
                    crate::toasts::over(this, Self::toast_parts, msg, cx)
                }
                _ => {}
            }
        }));
        // What a Derived feature already regenerated of this studio (its source) isn't regenerated again.
        let regen = doc.read(cx).studio_cache.lock().get(&tab.to_string()).map(Regenerator::snapshot).unwrap_or_default();
        let mut this = Self {
            tab,
            doc,
            gpu,
            compare_gfx: Default::default(),
            compare_fit: None,
            before_compare: None,
            repair_view: None,
            viewport,
            display: Arc::new(StudioDisplay::defaults()),
            blend_blame: None,
            blend_blame_task: None,
            built: None,
            built_base: None,
            cache: Default::default(),
            display_seq: 0,
            scene_gen: 0,
            built_seq: 0,
            no_pick: None,
            selection: Vec::new(),
            hover: None,
            opts: SceneOptions { show_planes: true, show_sketches: true, show_origin: true, ..Default::default() },
            edit: None,
            selected_features: Vec::new(),
            regen: Arc::new(Mutex::new(regen)),
            regen_seed: Default::default(),
            regen_seq: 0,
            regen_task: None,
            regen_runs: Default::default(),
            last_done: None,
            good_variable_texts: Default::default(),
            pending: None,
            pending_timer: None,
            pending_spinner: None,
            focus: cx.focus_handle(),
            slices: None,
            filter_rows: (None, Vec::new()),
            list_cache: Default::default(),
            value_inks: Default::default(),
            value_inks_wait: None,
            row_ctx: RowCtx::default(),
            tool_cache: Default::default(),
            row_cache: Default::default(),
            part_row_cache: Default::default(),
            fitted_once: false,
            message: None,
            toasts: Default::default(),
            canceled_edit: None,
            sketch: None,
            sketch_pending_options: None,
            context: None,
            context_menu: None,
            panel_row_focus: cx.focus_handle(),
            context_select_focus: cx.focus_handle(),
            measure_cache: None,
            show_mass: false,
            right_panel: None,
            right_fit: Default::default(),
            panel_inputs: Default::default(),
            panel_checks: Default::default(),
            panel_subs: Vec::new(),
            panel_focused: None,
            panel_commits: Default::default(),
            config_values: Default::default(),
            needs_regen: false,
            palette: None,
            palette_query: String::new(),
            shortcut_sheet: None,
            renaming: None,
            dim_input: None,
            manip_drag: None,
            folder_renaming: None,
            folder_prompt: None,
            named_views: None,
            print: None,
            named_view_picked: None,
            named_view_taken: false,
            flat_cache: None,
            flat_task: None,
            flat_view: None,
            active_vp: None,
            ui: behaviors::UiState::new(cx),
            perf_script: perf_script::from_env(),
            last_regen_request: None,
            regen_busy_since: None,
            _subs: subs,
        };
        // Graphics preferences apply live (camera and render options dialog).
        this._subs.push(cx.observe_global::<crate::graphics_prefs::GraphicsGlobal>(|this, cx| this.apply_graphics_prefs(cx)));
        let weak = cx.weak_entity();
        this._subs.push(cx.intercept_keystrokes(move |e, window, cx| {
            let Some(view) = weak.upgrade() else { return };
            // A shortcut closes the graphics menu, then does its work.
            if view.read(cx).context_menu.as_ref().is_some_and(|(_, menu, _)| menu.focus_handle(cx).contains_focused(window, cx) && menu.read(cx).closed_by_key(&e.keystroke)) {
                view.update(cx, |this, cx| this.close_context_menu_in(window, cx));
                crate::os_menu::send_again(&e.keystroke, window, cx);
                return;
            }
            if view.update(cx, |this, cx| this.table_cell_key(&e.keystroke, window, cx)) {
                cx.stop_propagation();
            }
        }));
        this.apply_graphics_prefs(cx);
        // The document thumbnail draws this view's display while it is open.
        let path = this.doc.read(cx).session.path.clone();
        cx.on_release(move |this: &mut Self, cx: &mut App| crate::start_thumbnail::view_closed(&path, this.tab, cx)).detach();
        this.schedule_regen(window, cx);
        this
    }

    /// Apply the Graphics preferences: field of view, shading, line widths
    /// and colors, construction line pattern.
    pub fn apply_graphics_prefs(&mut self, cx: &mut Context<Self>) {
        let g = crate::graphics_prefs::get(cx);
        self.opts.graphics = g;
        self.viewport.update(cx, |vp, cx| {
            let s = crate::graphics_prefs::lin3(g.specular);
            vp.style.specular = [s[0], s[1], s[2], g.shininess];
            vp.style.construction_dash = g.construction;
            vp.style.ambient_occlusion = g.ambient_occlusion;
            vp.camera.fov_y = (g.fov_deg as f64).to_radians();
            cx.notify();
        });
        self.rebuild_scene(cx);
    }

    /// Whether the Parts list shows part properties: this studio's own
    /// setting (its Parts header menu) or else Preferences'.
    fn show_part_props(&self, cx: &App) -> bool {
        self.studio(cx).and_then(|s| s.parts_list_properties).unwrap_or(self.ui.show_part_props)
    }

    fn studio<'a>(&self, cx: &'a App) -> Option<&'a PartStudio> {
        self.doc.read(cx).studio(self.tab)
    }

    // ------------------------------------------------------------ regeneration

    /// Where a variable made now goes: right above the feature being edited, else the rollback bar.
    fn new_variable_place(&self) -> Option<usize> {
        self.edit.as_ref().map(|e| e.index)
    }

    /// The edited feature's place after the list changed under its dialog: its own row's, or a new one's, the
    /// rollback bar.
    fn place_edit(&mut self, cx: &App) {
        let Some(e) = &self.edit else { return };
        let id = e.dialog.read(cx).feature.id;
        let is_new = e.is_new;
        let Some(at) = self.studio(cx).and_then(|ps| if is_new { Some(ps.rollback_index()) } else { ps.index_of(id) }) else { return };
        if let Some(e) = &mut self.edit {
            e.index = at;
        }
    }

    /// The edited feature as the document has it, with the shown configuration's values.
    fn stored_feature(&self, id: FeatureId, cx: &App) -> Option<(Feature, noshape_model::configuration::ConfigValues)> {
        let ps = self.studio(cx)?;
        let values = self.current_config(ps);
        Some((ps.configuration.for_editing(ps.feature(id)?, &values), values))
    }

    /// A variable renamed beside an open dialog or sketch (or that undone) renames it in the stored feature only: what
    /// the draft has as stored follows, what was typed in it keeps the old name (live hm1229-var-renopened).
    fn take_stored_renames(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_ref().filter(|e| e.stored.is_some()) else { return };
        let dialog = e.dialog.clone();
        let Some(now) = self.stored_feature(dialog.read(cx).feature.id, cx) else { return };
        let Some(e) = &mut self.edit else { return };
        let changed = |was: &Feature| was.params != now.0.params || was.suppression_expr != now.0.suppression_expr;
        let Some(was) = e.stored.replace(now.clone()).filter(|was| was.1 == now.1 && changed(&was.0)) else { return };
        e.history.take_renames(&was.0, &now.0);
        if let Some(old) = &mut self.ui.std_edit_old {
            noshape_model::variable_table::take_param_renames(old, &was.0.params, &now.0.params, "", &mut Vec::new());
        }
        dialog.update(cx, |d, cx| {
            if let Some((name, _)) = &mut d.var_rename {
                *name = now.0.params.text("name").to_string();
            }
            let mut draft = d.feature.clone();
            let taken = noshape_model::variable_table::take_renames(&mut draft, &was.0, &now.0);
            if !taken.is_empty() {
                d.take_renamed(draft, &taken, cx);
            }
        });
    }

    /// Whether the edited feature was deleted under its dialog (its own row, in the Variable table).
    fn edited_is_gone(&self, cx: &App) -> bool {
        self.edit.as_ref().filter(|e| !e.is_new).is_some_and(|e| self.studio(cx).is_some_and(|ps| ps.index_of(e.dialog.read(cx).feature.id).is_none()))
    }

    /// Studio to evaluate: the document's, with the feature being edited
    /// applied as a draft (live preview).
    fn effective_studio(&self, cx: &App) -> Option<(PartStudio, Option<usize>)> {
        let mut ps = self.studio(cx)?.clone();
        let mut upto = None;
        if let Some(e) = &self.edit {
            // As the title shows it: a value of the wrong type previews its last valid one (live keeps the
            // part while "abc" is in Depth, ui-parity number-field-invalid).
            let draft = e.dialog.read(cx).row_feature();
            if e.is_new {
                let at = e.index.min(ps.features.len());
                ps.features.insert(at, draft);
            } else if let Some(slot) = ps.features.get_mut(e.index) {
                // Configured parameters preview through the active configuration.
                let mut draft = draft;
                ps.configuration.store_edit(slot, &mut draft, &self.config_values);
                *slot = draft;
            }
            // Its own parts show while it is open, hidden or not (live hm0101-parteye-open).
            let id = e.dialog.read(cx).feature.id;
            for (_, p) in ps.part_properties.iter_mut().filter(|(b, _)| b.feature == id && self.sketch.is_none()) {
                p.hidden = false;
            }
            // While editing, show the model rolled to just after this feature
            // (or the finished model with "Final").
            if !e.dialog.read(cx).show_final {
                upto = Some(e.index + 1);
            }
        }
        Some((ps, upto))
    }

    /// Whether regeneration is paused (the workspace's rail drops Create
    /// version… meanwhile).
    pub fn regen_paused(&self) -> bool {
        self.ui.regen_paused.is_some()
    }

    /// A feature dialog or sketch is open.
    pub fn dialog_open(&self) -> bool {
        self.edit.is_some() || self.sketch.is_some()
    }

    #[track_caller]
    pub fn schedule_regen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let caller = std::panic::Location::caller();
        // The opened studio: its cached display while this first regeneration runs, and the loading state if
        // neither is in after a moment.
        self.load_cached_display(window, cx);
        if !self.ui.loaded && self.ui.loading_timer.is_none() {
            let wait = noshape_app_core::display_cache::LOADING_DELAY.saturating_sub(self.ui.opened_at.elapsed());
            self.ui.loading_timer = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            }));
        }
        self.perf_script_note("regen scheduled");
        // A new feature's preview waits for std's editing logic's first run (std_edit_logic runs it then).
        if self.edit.is_some()
            && let Some(held) = &mut self.ui.std_logic_first
        {
            // Pending all the same (the working overlay on a slow model; an earlier run's late result isn't shown).
            *held = true;
            self.regen_seq += 1;
            self.begin_pending(self.regen_seq, window, cx);
            return;
        }
        // Paused regeneration (Onshape): edits wait until "Regenerate".
        if self.ui.regen_paused.is_some() && !std::mem::take(&mut self.ui.force_regen) {
            // Nothing starts: an "Opening…" waiting for this run goes. The
            // scene drops a closed dialog's look (and preview base) over the
            // last model.
            self.pending.take_if(|p| p.seq == 0);
            self.rebuild_scene(cx);
            cx.notify();
            return;
        }
        let Some((studio, upto)) = self.effective_studio(cx) else { return };
        let path = self.doc.read(cx).session.path.clone();
        crate::start_thumbnail::regen_started(&path, self.tab, cx);
        let units = self.doc.read(cx).session.doc.settings.units;
        let config = self.current_config(&studio);
        let doc_vars = noshape_model::variables::element_variables(&self.doc.read(cx).session.doc, self.tab);
        self.ui.regen_vars = doc_vars.clone();
        let derived: Arc<dyn noshape_model::regen::derived::DerivedProvider> = self.doc.read(cx).derived_provider();
        let derived2 = derived.clone();
        let custom: Arc<dyn noshape_model::custom::CustomFeatureProvider> = self.doc.read(cx).custom_features_lazy();
        let custom2 = custom.clone();
        let regen = self.regen.clone();
        let regen2 = self.regen.clone();
        let (seed, seed2) = (self.regen_seed.clone(), self.regen_seed.clone());
        self.regen_seq += 1;
        let seq = self.regen_seq;
        if noshape_render::perf::enabled() {
            log::info!(target: "perf", "schedule_regen #{seq} from {caller} (upto {upto:?}, {} features)", studio.features.len());
        }
        let editing_sketch = self.sketch.as_ref().map(|s| s.feature).or_else(|| self.editing_sketch_id(cx));
        // A new feature's dialog picks its Boolean from the parts its tool touches (the others skip that probe).
        let touch_probe = self.edit.as_ref().filter(|e| e.is_new).map(|e| e.dialog.read(cx).feature.id);
        let full = (upto.is_none() && editing_sketch.is_none()).then(|| doc_vars.clone());
        // The studio's head as the document thumbnail draws it.
        let head = upto.is_none() && editing_sketch.is_none() && config == studio.configuration.defaults();
        let shown_vars = doc_vars.clone();
        // The newest request wins (pending.rs): the running one is aborted, or
        // finishes its features into the cache when this one only extends it.
        let studio = Arc::new(studio);
        let cancel = noshape_model::regen::RegenCancel::default();
        if self.regen_runs.running() == 0 {
            self.regen_busy_since = Some(cx.background_executor().now());
        }
        self.regen_runs.start(noshape_model::regen::runs::Run { cancel: cancel.clone(), studio: studio.clone(), upto, config: config.clone(), doc_vars: doc_vars.clone(), editing_sketch });
        // Whether a run this one needs (it extends its features) still holds the Regenerator: wait for it then.
        let waits = self.regen_runs.newest_waits_for_another();
        self.begin_pending(seq, window, cx);
        let cancel2 = cancel.clone();
        // View in high quality (Shift+R, kept for the session once used):
        // the Very fine level, refined to view by view.
        let deflection = RegenOptions::default().relative_deflection * if self.ui.high_quality_seen { 0.25 } else { 1.0 };
        // Coalesce bursts of edits (typing in a field): wait a little only when another request came just now. A
        // lone one (a commit, undo, redo) starts at once: the timer fired ~180 ms late on a busy machine, and macOS
        // coalesces a background window's timers, which made undo 200–360 ms on the perf runners (COMMIT-LATENCY).
        // On the executor's clock (a test's own, which only its waits move).
        let now = cx.background_executor().now();
        let burst = self.last_regen_request.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(100));
        self.last_regen_request = Some(now);
        let asked = std::time::Instant::now();
        // macOS App Nap throttles an app that isn't in front: a long regeneration keeps its pace when the user
        // switches away (the activity lasts until it's shown). It wasn't COMMIT-LATENCY's late first poll.
        let awake = cx.background_executor().prevent_app_nap("Regenerating the Part Studio");
        // Spawned here, not from the UI task below: that one is first polled only once the UI thread is free (106 ms
        // after the open asked on the macOS runners, behind the window's first frames).
        let executor = cx.background_executor().clone();
        let work = cx.background_spawn(async move {
            noshape_render::threads::lower_priority();
            if burst {
                executor.timer(Duration::from_millis(12)).await;
            }
            let opts = RegenOptions { upto, editing_sketch, document_variables: doc_vars.clone(), preview_meshes: true, relative_deflection: deflection, derived: Some(derived), custom_features: Some(custom), cancel: Some(cancel), touch_probe, store: noshape_app_core::result_store::store(), ..Default::default() };
            // Where a slow round trip waits (COMMIT-LATENCY): the background thread starting, the regenerator's lock.
            let started = asked.elapsed();
            // `NOSHAPE_PERF`: when the opened document's first regeneration starts (document open's split).
            if noshape_render::perf::enabled() {
                static FIRST: std::sync::Once = std::sync::Once::new();
                FIRST.call_once(|| noshape_render::perf::milestone("open: first regen started"));
            }
            // Work no one wants any more (a cancelled preview in a kernel step that doesn't stop at once) may
            // hold the Regenerator: past a short grace this run doesn't wait for it, it starts on a fresh one
            // (user P1 11-05: the spinner went on after Esc until the cancelled preview's step ended).
            let Some(target) = regenerator_for(&regen, waits, opts.cancel.as_ref(), &seed) else {
                return (noshape_model::regen::RegenResult { cancelled: true, ..Default::default() }, studio, config, units, upto, editing_sketch, doc_vars, regen);
            };
            let mut held = target.lock();
            if noshape_render::perf::enabled() {
                log::info!(target: "perf", "regen #{seq}: started {:.1} ms after asked, lock {:.1} ms{}", started.as_secs_f64() * 1e3, (asked.elapsed() - started).as_secs_f64() * 1e3, if Arc::ptr_eq(&target, &regen) { "" } else { " (a fresh Regenerator)" });
            }
            let r = held.regenerate(&studio, &config, &units, &opts);
            if !r.cancelled {
                *seed.lock() = Some(held.snapshot());
            }
            drop(held);
            // Kept across sessions: what this run evaluated, and the whole result (its context and states: the
            // meshes are made again on reading, so a preview's are as good as a refined run's).
            if let Some(store) = opts.store.clone() {
                noshape_app_core::result_store::keep(store, &r);
            }
            (r, studio, config, units, upto, editing_sketch, doc_vars, target)
        });
        self.regen_task = Some(cx.spawn_in(window, async move |this, cx| {
            let _awake = awake;
            let (result, studio, config, units, upto, editing_sketch, doc_vars, target) = work.await;
            // A fresh Regenerator: this view's from now on, and the refine pass's.
            let fresh = (!Arc::ptr_eq(&target, &regen2)).then_some(target);
            if let Some(f) = &fresh {
                let _ = this.update(cx, |this: &mut Self, _| {
                    if Arc::ptr_eq(&this.regen, &regen2) {
                        this.regen = f.clone();
                    }
                });
            }
            let regen2 = fresh.unwrap_or(regen2);
            // A newer request took over.
            if result.cancelled {
                if noshape_render::perf::enabled() {
                    log::info!(target: "perf", "regen #{seq} cancelled (preview pass)");
                }
                return;
            }
            let refine = result.needs_refine;
            let done_config = config.clone();
            let done_studio = studio.clone();
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                if seq != this.regen_seq {
                    return;
                }
                if let Some(p) = &mut this.pending {
                    p.opening = None;
                }
                if !refine {
                    this.end_pending(seq, cx);
                }
                this.perf_script_note(if refine { "preview result in" } else { "result in" });
                this.context = Some(result.context.clone());
                this.take_solved_draft(Some(&studio), cx);
                this.update_conflicts(cx);
                // The profile inspector follows a slow sketch's edits too (`regen_sync`).
                this.update_profile_issues(cx);
                scene_builder::log_regen_perf(if refine { "preview" } else { "full" }, &result.display, &studio);
                this.note_open_display(!refine, result.display.regen_ms);
                let display = Arc::new(result.display);
                // The coarse display the cache keeps beside the full one (cached_open.rs: shown first on a reopen).
                this.ui.preview_for_cache = refine.then(|| (seq, display.clone()));
                if !refine {
                    let made = head.then(|| (studio.clone(), shown_vars.clone(), display.clone()));
                    crate::start_thumbnail::regen_done(&path, this.tab, made, cx);
                }
                // A dialog's preview, and the opened studio's first displays (NIST's full scene: ~300 ms): their
                // scenes are built off the UI thread.
                if this.edit.is_some() || !this.ui.first_full_shown {
                    this.apply_display_async(display, window, cx);
                } else {
                    this.apply_display(display, window, cx);
                }
                if !refine {
                    this.ui.first_full_shown = true;
                }
                this.note_real_display(!refine, window, cx);
                this.note_variable_texts(cx);
                this.note_done(done_studio, upto, done_config, full.clone(), cx);
                this.perf_script_note("display applied");
                if !refine {
                    this.perf_script_step(cx);
                }
                // Remove / Intersect: the see-through tool body follows.
                this.schedule_tool_preview(window, cx);
            });
            // Progressive meshing: refine preview meshes in the background.
            if refine {
                let regen2 = regen2;
                let fine = cx
                    .background_spawn(async move {
                        noshape_render::threads::lower_priority();
                        let opts = RegenOptions { upto, editing_sketch, document_variables: doc_vars, preview_meshes: false, relative_deflection: deflection, derived: Some(derived2), custom_features: Some(custom2), cancel: Some(cancel2), touch_probe, store: noshape_app_core::result_store::store(), ..Default::default() };
                        let Some(target) = regenerator_for(&regen2, true, opts.cancel.as_ref(), &seed2) else {
                            return (noshape_model::regen::RegenResult { cancelled: true, ..Default::default() }, studio, config);
                        };
                        let mut held = target.lock();
                        let r = held.regenerate(&studio, &config, &units, &opts);
                        if !r.cancelled {
                            *seed2.lock() = Some(held.snapshot());
                        }
                        drop(held);
                        (r, studio, config)
                    })
                    .await;
                let (fine, studio, config) = fine;
                if fine.cancelled {
                    return;
                }
                let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                    if seq != this.regen_seq {
                        return;
                    }
                    this.end_pending(seq, cx);
                    this.context = Some(fine.context.clone());
                    this.update_conflicts(cx);
                    scene_builder::log_regen_perf("refine", &fine.display, &studio);
                    this.note_open_display(true, fine.display.regen_ms);
                    let display = Arc::new(fine.display);
                    crate::start_thumbnail::regen_done(&path, this.tab, head.then(|| (studio.clone(), shown_vars, display.clone())), cx);
                    if this.edit.is_some() || !this.ui.first_full_shown {
                        this.apply_display_async(display, window, cx);
                    } else {
                        this.apply_display(display, window, cx);
                    }
                    this.ui.first_full_shown = true;
                    this.note_real_display(true, window, cx);
                    this.note_variable_texts(cx);
                    this.note_done(studio, upto, config, full, cx);
                    this.perf_script_step(cx);
                });
            }
        }));
        cx.notify();
    }

    /// A result just shown: with no dialog open it is the committed
    /// document's, what a later cancel goes back to (`last_done`).
    fn note_done(&mut self, studio: Arc<PartStudio>, upto: Option<usize>, config: noshape_model::configuration::ConfigValues, full: Option<std::collections::BTreeMap<String, noshape_units::Quantity>>, cx: &mut Context<Self>) {
        if self.edit.is_none() {
            if let Some(context) = &self.context {
                self.doc.update(cx, |d, _| d.session.note_part_colours(self.tab, context));
            }
            self.last_done = Some(ShownResult { studio, upto, config, display: self.display.clone(), context: self.context.clone(), full });
        }
    }

    /// The regenerated studio this tab shows, when it is the whole studio as
    /// the document has it now (`studio`, its document variables `vars`; no
    /// regeneration pending: the view regenerates on every change that
    /// reaches it) in configuration `config`: a drawing of the Part Studio
    /// shows it instead of regenerating it again.
    pub fn committed_context(&self, studio: &PartStudio, vars: &std::collections::BTreeMap<String, noshape_units::Quantity>, config: &noshape_model::configuration::ConfigValues) -> Option<Arc<noshape_model::regen::context::Context>> {
        let d = self.last_done.as_ref()?;
        if self.pending.is_some() || self.edit.is_some() || d.full.as_ref() != Some(vars) || *d.studio != *studio {
            return None;
        }
        let mut values = d.studio.configuration.defaults();
        for (k, v) in &config.0 {
            if values.0.contains_key(k) {
                values.0.insert(k.clone(), v.clone());
            }
        }
        (d.config == values).then(|| d.context.clone()).flatten()
    }

    /// Configuration values to evaluate: defaults overridden by the user's choice.
    /// The blend blame computed for this display ([`Self::blend_blame`]), if any.
    fn blend_blame_shown(&self, id: FeatureId) -> Vec<Reference> {
        self.blend_blame.as_ref().filter(|(f, d, _)| *f == id && Arc::ptr_eq(d, &self.display)).map(|b| b.2.clone()).unwrap_or_default()
    }

    /// The picks of the open dialog's failed Fillet or Chamfer that fail alone (live errors-1123: their entries red):
    /// computed once per regeneration result, off the UI thread, each pick rerun on the last run's cache, at most
    /// `ui.blame_cap` (10 s); none until then. Regeneration itself never pays for it (P0 11-26: c2-impeller-loft 52 s).
    fn blend_blame(&mut self, id: FeatureId, cx: &mut Context<Self>) -> Vec<Reference> {
        let cap = self.ui.blame_cap;
        // (An error with no message is an input still missing, no pick's fault: live fv51-variable-point-on-edge s17, a point
        // added with no Edge, Entities to fillet stays black; nor one naming another field: fv51-partial-offset s30, a Start
        // offset past the edge's end reds only Start offset. Nor a chamfer too wide for a face: regeneration blames the
        // picks too wide for their own faces, live fp1212-chamfer-blame, one beside a fillet's face reds none.)
        let failed_blend = self.display.feature_state(id).is_some_and(|s| {
            s.status == FeatureStatus::Error
                && s.message.as_deref().is_some_and(|m| !m.is_empty() && m != "Distance of chamfer on face too large.")
                && (s.faulty.is_empty() || s.faulty.iter().any(|f| f == "entities"))
        });
        if !failed_blend {
            return Vec::new();
        }
        if self.blend_blame.as_ref().is_some_and(|(f, d, _)| *f == id && Arc::ptr_eq(d, &self.display)) {
            return self.blend_blame_shown(id);
        }
        if self.blend_blame_task.as_ref().is_some_and(|(f, d, _)| *f == id && Arc::ptr_eq(d, &self.display)) {
            return Vec::new();
        }
        let Some((studio, _)) = self.effective_studio(cx) else { return Vec::new() };
        let units = self.doc.read(cx).session.doc.settings.units;
        let config = self.current_config(&studio);
        let doc_vars = noshape_model::variables::element_variables(&self.doc.read(cx).session.doc, self.tab);
        let derived: Arc<dyn noshape_model::regen::derived::DerivedProvider> = self.doc.read(cx).derived_provider();
        let custom: Arc<dyn noshape_model::custom::CustomFeatureProvider> = self.doc.read(cx).custom_features_lazy();
        let mut reg = self.regen_seed.lock().as_ref().map(Regenerator::snapshot).unwrap_or_default();
        let display = self.display.clone();
        let work = cx.background_spawn(async move {
            noshape_render::threads::lower_priority();
            let opts = RegenOptions { document_variables: doc_vars, preview_meshes: true, derived: Some(derived), custom_features: Some(custom), ..Default::default() };
            noshape_model::regen::blame::failing_alone(&mut reg, &studio, &config, &units, &opts, id, cap)
        });
        let task = cx.spawn(async move |this, cx| {
            let refs = work.await.unwrap_or_default();
            let _ = this.update(cx, |this, cx| {
                let Some((f, d, _)) = this.blend_blame_task.take() else { return };
                let current = Arc::ptr_eq(&d, &this.display);
                this.blend_blame = Some((f, d, refs.clone()));
                if !current {
                    return;
                }
                if let Some(e) = this.edit.as_ref().filter(|e| e.dialog.read(cx).feature.id == f) {
                    e.dialog.update(cx, |d, cx| {
                        let (faulty, invalid_input) = (d.faulty.clone(), d.invalid_input);
                        d.set_faulty(faulty, invalid_input, refs, cx);
                    });
                }
                this.rebuild_scene(cx);
                cx.notify();
            });
        });
        self.blend_blame_task = Some((id, display, task));
        Vec::new()
    }

    /// The Variable table's rows: the active ones in the shown configuration, an open dialog's draft applied.
    pub(super) fn variable_rows(&self, cx: &App) -> Vec<noshape_model::variable_table::VarRow> {
        let Some(studio) = self.studio(cx) else { return Vec::new() };
        let rows = noshape_model::variable_table::active_rows_in(studio, &self.current_config(studio));
        match &self.edit {
            // (Its applied values: typed text shows after Enter, live var29-variable-table-edit s33.)
            Some(e) => noshape_model::variable_table::with_draft(rows, &e.history.last),
            None => rows,
        }
    }

    pub(super) fn current_config(&self, studio: &PartStudio) -> noshape_model::configuration::ConfigValues {
        let mut v = studio.configuration.defaults();
        for (k, val) in &self.config_values.0 {
            if v.0.contains_key(k) {
                v.0.insert(k.clone(), val.clone());
            }
        }
        v
    }

    /// The feature's computed parameter values, formatted in the document's
    /// units ("12.7 mm", "Multiple").
    /// The name a feature shows in the list, and in the chips that name it:
    /// a Hole's callout, a Variable's "#name = value" (see [`listed_name`]).
    fn shown_feature_name(&self, f: &Feature, cx: &App) -> String {
        // Live (HOLE-TABLE-BUTTON): a suppressed Hole's row reads "Hole"; its callout name returns with it.
        if f.type_id == "hole" && !f.custom_name && (f.suppressed || self.display.feature_state(f.id).is_some_and(|s| s.status == FeatureStatus::Suppressed)) {
            return "Hole".into();
        }
        // The feature being edited reads its dialog's values once a field is committed (live: "#w = 15 mm" after Enter,
        // before ✓; ui-parity variable-new-edit-reedit).
        // Any other one reads the active configuration's values ("#w = 80 mm" under L; live cfg29-sml-variable-per-row s43).
        let own = self.edit.as_ref().filter(|e| e.dialog.read(cx).feature.id == f.id);
        let shown = match own {
            Some(e) => (!f.custom_name).then(|| e.dialog.read(cx).row_feature()),
            None if matches!(f.type_id.as_str(), "assignVariable" | "hole" | "routingCurve" | "queryVariable") => self.configured_feature(f, cx),
            None => None,
        };
        let f = shown.as_ref().unwrap_or(f);
        // Below the feature being edited nothing has regenerated: a Variable reads its value as typed (live2
        // ev1214-session-variables s166: with #w open, "#t = 0.25 in", "#h = #w/2 + 3 mm").
        if f.type_id == "assignVariable" && self.below_edited(f.id, cx) {
            return noshape_model::interaction::display_name_computed(f, &|_| None);
        }
        listed_name(f, &self.computed_values(f.id, cx), &self.doc.read(cx).session.doc.settings.units, &self.display.variables, self.good_variable_texts.get(&f.id))
    }

    /// A variable whose value stops evaluating keeps the last one that did in its row (live hm1229-var-insketch s129).
    fn note_variable_texts(&mut self, cx: &App) {
        let Some(studio) = self.studio(cx) else { return };
        let units = self.doc.read(cx).session.doc.settings.units;
        let draft = self.edit.as_ref().map(|e| e.dialog.read(cx).row_feature());
        let listed = studio.features.iter().filter(|f| draft.as_ref().is_none_or(|d| d.id != f.id)).map(|f| self.configured_feature(f, cx).unwrap_or_else(|| f.clone()));
        let texts: Vec<_> = listed
            .chain(draft.clone())
            .filter(|f| f.type_id == "assignVariable")
            .filter_map(|f| {
                let k = noshape_model::interaction::variable_value_param(&f)?;
                Some((f.id, (k.to_string(), crate::feature_dialog::shown_length(&f, k, &units, &self.display.variables)?)))
            })
            .collect();
        self.good_variable_texts.extend(texts);
    }

    /// Whether `id` comes after the feature open in its dialog (an existing one).
    fn below_edited(&self, id: FeatureId, cx: &App) -> bool {
        let Some(edited) = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id) else { return false };
        let Some(studio) = self.studio(cx) else { return false };
        let at = |f: FeatureId| studio.features.iter().position(|x| x.id == f);
        matches!((at(edited), at(id)), (Some(e), Some(i)) if i > e)
    }

    /// A row's text as the parity suite reads it: a custom feature's initials box first (live 2361: "uF uip Feature 1").
    pub(super) fn script_feature_name(&self, f: &Feature, cx: &App) -> String {
        let shown = self.shown_feature_name(f, cx);
        match features::get(&f.type_id).filter(|_| noshape_model::custom::is_custom(&f.type_id)) {
            Some(t) => format!("{} {shown}", crate::ui::feature_initials(t.name)),
            None => shown,
        }
    }

    pub(super) fn computed_values(&self, id: FeatureId, cx: &App) -> Vec<(String, String)> {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(st) = self.display.feature_state(id) else { return Vec::new() };
        st.computed
            .iter()
            .map(|(k, v)| {
                let text = match v {
                    noshape_model::display::ComputedValue::Length(m) => noshape_units::format_quantity(noshape_units::Quantity::new(*m, noshape_units::Dim::LENGTH), &units),
                    noshape_model::display::ComputedValue::Text(t) => t.clone(),
                };
                (k.clone(), text)
            })
            .collect()
    }

    /// Read-only values of the open dialog that the model measures (a
    /// Measured variable's Distance, Along X/Y/Z, Along custom).
    fn update_dialog_outputs(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &self.edit else { return };
        let dialog = e.dialog.clone();
        let computed = {
            let d = dialog.read(cx);
            let p = &d.feature.params;
            if d.feature.type_id != "assignVariable" || !p.is("mode", "MEASURED") || !p.is("measurementMode", "DISTANCE") {
                // Values the feature computed (a Hole's Up to next depth).
                let out = self.computed_values(d.feature.id, cx).into_iter().collect();
                dialog.update(cx, |d, cx| d.set_computed(out, cx));
                return;
            }
            let refs = p.query("entityCouple").to_vec();
            let units = self.doc.read(cx).session.doc.settings.units;
            let fmt = |v: f64| noshape_units::format_quantity(noshape_units::Quantity::new(v, noshape_units::Dim::LENGTH), &units);
            // The regenerated preview's values too: the title reads
            // "#d = 95.635 mm" (`measuredValue`).
            let mut out: std::collections::HashMap<String, String> = self.computed_values(d.feature.id, cx).into_iter().collect();
            let measured = match (refs.as_slice(), &self.context) {
                ([a, b], Some(ctx)) => noshape_model::regen::measure::entity_distance(ctx, a, b, p.is("minmax", "MAXIMUM"), p.bool("extendEntities")),
                _ => None,
            };
            if let Some(m) = measured {
                out.insert("distance".to_string(), fmt(m.distance));
                out.insert("xOffset".to_string(), fmt(m.delta.x.abs()));
                out.insert("yOffset".to_string(), fmt(m.delta.y.abs()));
                out.insert("zOffset".to_string(), fmt(m.delta.z.abs()));
                if let Some(dir) = p.query("customDirection").first().and_then(|r| self.linear_edge_direction(r)) {
                    out.insert("customOffset".to_string(), fmt(m.delta.dot(dir).abs()));
                }
            }
            out
        };
        dialog.update(cx, |d, cx| d.set_computed(computed, cx));
    }

    fn apply_display(&mut self, display: Arc<StudioDisplay>, window: &mut Window, cx: &mut Context<Self>) {
        let _t = noshape_render::perf::scope("ps.apply_display");
        let (geometry_changed, job) = self.apply_display_begin(display, window, cx);
        let scene = job.build(&self.cache, self.gpu.uploader());
        self.apply_display_end(geometry_changed, Some(scene), cx);
        self.ui.loaded = true;
    }

    /// The opening studio's loading message (live2 feedback.json documentLoad, behaviours "speed: psui open a
    /// document"): "Loading studio data…" until a result is in, "Loading graphics…" while its scene builds; none once a
    /// display (cached or real) is drawn, nor in the first moment of a quick open.
    pub(super) fn loading_message(&self) -> Option<&'static str> {
        if self.ui.loaded || self.ui.opened_at.elapsed() < noshape_app_core::display_cache::LOADING_DELAY {
            return None;
        }
        Some(if self.ui.scene_task.is_some() { "Loading graphics…" } else { "Loading studio data…" })
    }

    /// [`Self::apply_display`] with the scene built on a background thread (a dialog's preview and close: ~30 ms each
    /// on a big studio): the rest follows when it lands, unless a newer display was applied meanwhile.
    fn apply_display_async(&mut self, display: Arc<StudioDisplay>, window: &mut Window, cx: &mut Context<Self>) {
        let _t = noshape_render::perf::scope("ps.apply_display");
        let (geometry_changed, job) = self.apply_display_begin(display, window, cx);
        let (seq, generation) = (self.display_seq, self.scene_gen);
        let (cache, up) = (self.cache.clone(), self.gpu.uploader().clone());
        let build = cx.background_spawn(async move { job.build(&cache, &up) });
        self.ui.scene_task = Some(cx.spawn_in(window, async move |this, cx| {
            let scene = build.await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.ui.scene_task = None;
                if this.display_seq != seq {
                    return;
                }
                this.apply_display_end(geometry_changed, (this.scene_gen == generation).then_some(scene), cx);
                this.ui.loaded = true;
                cx.notify();
            });
        }));
    }

    /// What [`Self::apply_display`] does before building the scene; returns whether the geometry changed and the
    /// build to run.
    fn apply_display_begin(&mut self, display: Arc<StudioDisplay>, window: &mut Window, cx: &mut Context<Self>) -> (bool, SceneJob) {
        // The face → edge tables a selection's highlight reads, built off the UI thread now (`prewarm_face_edges`).
        if !Arc::ptr_eq(&self.display, &display) {
            let warm = display.clone();
            cx.background_spawn(async move { noshape_scene::builder::prewarm_face_edges(&warm) }).detach();
        }
        self.display_seq += 1;
        self.scene_gen += 1;
        if let Some(studio) = self.doc.read(cx).studio(self.tab) {
            self.ui.feature_names.extend(studio.features.iter().map(|f| (f.id, f.name.clone())));
        }
        let geometry_changed = !Arc::ptr_eq(&self.display, &display);
        // A shown center of mass follows its part (gone with it).
        if geometry_changed && let Some((b, _)) = self.ui.com.take() {
            self.toggle_center_of_mass(&b, cx);
        }
        // A different set of parts (a derived studio's parts arriving after
        // its source regenerated, qa5 TAB1): redraw the whole window once.
        // The cached workspace kept painting the old parts list and strip
        // ("Parts (0)") although this view was notified.
        let parts_changed = self.display.bodies.len() != display.bodies.len() || self.display.bodies.iter().zip(&display.bodies).any(|(a, b)| a.id != b.id || a.name != b.name);
        drop_off_thread(std::mem::replace(&mut self.display, display), cx);
        if parts_changed {
            window.refresh();
        }
        // Measurements follow the new geometry (qa5 RD1: a stale readout).
        if geometry_changed {
            self.measure_cache = None;
        }
        self.update_dialog_outputs(cx);
        // The open dialog's variables follow the regeneration (VAR-AUTOCOMPLETE-ENTER: a dialog opened before the
        // one defining `#wall_thickness` finished offered only "New variable…").
        if let Some(e) = &self.edit {
            let vars = self.scope_variables(Some(e.index), cx);
            e.dialog.update(cx, |d, _| d.variables = vars);
        }
        // Before building: the scene draws the edited sketch in its editing
        // colors only once `opts.editing_sketch` is set (otherwise an
        // existing sketch opened for editing showed gray until the next edit).
        self.sync_sketch_editor(cx);
        // The edited sketch's handle arms this display draws: the overlay draws the others (a spline from before
        // arms is given them on entry, before a regeneration has them: drawn nowhere, user P0 11-08).
        let id = self.sketch.as_ref().map(|ed| ed.feature);
        let arms = id.map(|id| self.display.sketches.iter().filter(|sk| sk.feature == id).flat_map(|sk| sk.curves.iter().filter(|c| c.handle).map(|c| noshape_sketch::EntityId(c.entity))).collect());
        if let Some(ed) = &mut self.sketch {
            ed.scene_arms = arms;
        }
        // Arms given on entry: regenerated, so the scene draws and picks them.
        if std::mem::take(&mut self.ui.regen_for_arms) {
            self.schedule_regen(window, cx);
        }
        self.ui.measure_lines = None;
        self.opts.vertex_colors = self.vertex_colors(cx);
        (self.ui.transform_ghost, self.ui.transform_ghost_edges) = self.transform_ghost(cx);
        self.ui.deleted_ghost = self.deleted_ghost(cx);
        self.note_edit_sketches_out(cx);
        let shown = self.display_for_scene();
        let opts = self.scene_options(cx);
        let base = self.preview_base_job(&opts, cx);
        (geometry_changed, SceneJob { shown, opts, base })
    }

    /// Show a newly built scene (and the preview blend's base); the replaced ones are freed off the UI thread (~4 % of
    /// a dialog's open and close there, cf-straight-spline).
    fn set_built(&mut self, built: BuiltScene, base: Option<BuiltScene>, cx: &mut Context<Self>) {
        self.built_seq += 1;
        drop_off_thread((self.built.replace(built), std::mem::replace(&mut self.built_base, base)), cx);
        // Its pick ids are new: their priorities go to the viewport with the next `sync_pick_filter` (a rebuild for
        // view options kept the old table, so new ids picked as planes).
        self.ui.pick_filter = None;
        // (Once what this is part of is through: it may build again.)
        let view = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = view.update(cx, |this, cx| this.split_sketches(cx));
        });
    }

    /// What [`Self::apply_display`] does once the scene is built (`None`: a newer build replaced it meanwhile).
    fn apply_display_end(&mut self, geometry_changed: bool, scene: Option<(BuiltScene, Option<BuiltScene>)>, cx: &mut Context<Self>) {
        let _t = noshape_render::perf::scope("ps.apply_display_end");
        if let Some((built, base)) = scene {
            self.set_built(built, base, cx);
        }
        // (The new scene's pick priorities: `refresh_scene` below gives them to the viewport, `sync_pick_filter`.)
        self.ui.pick_filter = None;
        // Thickness analysis follows every edit.
        if geometry_changed && self.ui.thickness.as_ref().is_some_and(|t| !t.parts.is_empty()) {
            self.recompute_thickness(cx);
        }
        // Interference detection doesn't: its Refresh row appears (live psb 10-19 i).
        if geometry_changed
            && let Some(t) = self.ui.analysis_tool.as_mut().filter(|t| t.kind == analysis_tools::ToolKind::Interference && t.result.is_some())
        {
            t.stale = true;
        }
        // Right-drag rotates about the geometry under the cursor.
        let disp = self.display.clone();
        let pivot: Arc<dyn Fn(glam::DVec3, glam::DVec3) -> Option<glam::DVec3> + Send + Sync> = Arc::new(move |o, d| {
            noshape_model::interaction::entities_along_ray(&disp, o, d, 0.0, &|_| false, 1).first().map(|h| o + d.normalize() * h.depth)
        });
        let old_pivot = self.viewport.update(cx, |vp, _| vp.orbit_pivot_fn.replace(pivot));
        // (It holds the replaced display: often its last reference.)
        drop_off_thread(old_pivot, cx);
        // The notices panel lists the open dialog's feature too (a new one isn't in the document yet).
        noshape_model::custom::run::set_draft(self.tab, self.edit.as_ref().map(|e| e.dialog.read(cx).row_feature()));
        // A failed blend's blame its regeneration left out, asked for now (off the UI thread).
        let edited = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
        let lazy_blame = edited.filter(|id| self.display.feature_state(*id).is_some_and(|s| s.error_refs.is_empty())).map(|id| self.blend_blame(id, cx)).unwrap_or_default();
        // Update dialog status from the edited feature's state.
        if let Some(e) = &self.edit {
            let id = e.dialog.read(cx).feature.id;
            let st = self.display.feature_state(id).and_then(|s| match s.status {
                FeatureStatus::Error | FeatureStatus::Warning | FeatureStatus::Info => Some((s.status, s.message.clone().unwrap_or_else(|| "Feature failed".into()))),
                _ => None,
            });
            // Live (qa5 DER6): a second Derived of the same source and
            // configuration only fails once accepted; its dialog stays black
            // with ✓ enabled.
            let st = st.filter(|(_, m)| !m.starts_with("Creating multiple Derived features from the same source"));
            let (faulty, invalid_input, blamed) = self.display.feature_state(id).map(|s| (s.faulty.clone(), s.invalid_input, s.error_refs.clone())).unwrap_or_default();
            let blamed = if blamed.is_empty() { lazy_blame } else { blamed };
            // Live (sketch/00-sketch-dialog-empty.png): a sketch without a
            // plane asks for one in a blue bubble over the graphics.
            let no_plane = e.dialog.read(cx).feature.type_id == "sketch" && st.as_ref().is_some_and(|(k, m)| *k == FeatureStatus::Error && m == noshape_model::regen::features::sketch::NO_SKETCH_PLANE);
            // Live (qa5 BOOL1): a feature's info ("Boolean resulted in no
            // geometry change…") is a blue bubble at the top centre of the
            // graphics while the dialog is open; the dialog shows nothing.
            // A warning (live L27, Fill) is a yellow bubble there, with the
            // title red; one that only lost selections shows none (live feel/feedback.json "warnings").
            // A few errors are a bubble too (live cv50-intersection-miss, cv50-isocline-angle-0-90).
            let bubble = st.as_ref().filter(|(k, m)| (matches!(k, FeatureStatus::Info | FeatureStatus::Warning) && !only_missing_selections(*k, m)) || (*k == FeatureStatus::Error && ERROR_BUBBLES.contains(&m.as_str()))).cloned();
            let info = bubble.as_ref().map(|(_, m)| m.clone());
            let st = st.filter(|(k, _)| *k != FeatureStatus::Info);
            self.ui.plane_prompt = no_plane;
            if let Some(b) = &bubble {
                self.message = Some(b.clone());
            } else if self.message.as_ref().is_some_and(|(_, m)| self.ui.dialog_info.as_ref() == Some(m)) {
                self.message = None;
            }
            self.ui.dialog_info = info;
            // An existing feature's dialog takes ✓ once regenerated, failing or not (live: 50 of 50 edits opened enabled,
            // ui-parity fillet-chip-edit-healthy-moment); a new one only without an error (EMPTY-COMMIT).
            let regen_ok = !e.is_new || self.display.feature_state(id).is_some_and(|s| matches!(s.status, FeatureStatus::Ok | FeatureStatus::Info | FeatureStatus::Warning));
            e.dialog.update(cx, |d, cx| {
                d.note_regenerated(regen_ok);
                d.set_status(st, cx);
                d.set_faulty(faulty, invalid_input, blamed, cx);
            });
        } else if let Some(m) = self.ui.dialog_info.take()
            && self.message.as_ref().is_some_and(|(_, x)| *x == m)
        {
            // Live (qa5 BOOL1): no bubble or toast once the dialog closes.
            self.message = None;
        }
        // A new Extrude / Revolve / Sweep / Loft: operation and merge scope
        // from what the previewed tool touches (unless std's editing logic
        // decides them, `std_edit_logic`).
        let std_logic = self.edit.as_ref().is_some_and(|e| noshape_model::custom::std_feature::has_editing_logic(&e.dialog.read(cx).feature.type_id));
        if !std_logic {
            self.boolean_edit_logic(cx);
        }
        self.hole_scope_logic(cx);
        self.orient_for_sketch(cx);
        self.refresh_scene(true, cx);
        if !self.fitted_once {
            self.fitted_once = true;
            // Onshape opens a Part Studio at Trimetric, orthographic, fitted to
            // its parts and the default planes' box even when those are hidden
            // (live "Zoom to fit (perf 10-23 22:40)" (3)).
            let bounds = self.load_fit_bounds();
            self.viewport.update(cx, |vp, cx| {
                vp.camera.rotation = noshape_render::Camera::rotation_for(noshape_render::StandardView::Trimetric);
                if let Some((lo, hi)) = bounds {
                    let size = vp.size();
                    crate::viewport::fit_camera_to_box(&mut vp.camera, lo, hi, size, 0.0);
                }
                vp.jump_camera();
                vp.request_redraw(cx);
            });
        }
        cx.notify();
    }

    /// The outline of the parts the open feature removes (its active field's parts the preview no longer has), from
    /// the model before it: cached, and computed in the background (the scene refreshes when it's in).
    fn removed_outline(&mut self, cx: &mut Context<Self>) -> Option<noshape_render::Instance> {
        let (Some(e), Some(before)) = (&self.edit, self.ui.preview_before.clone()) else {
            self.ui.removed_outline = None;
            return None;
        };
        let faces: Vec<Reference> = e.dialog.read(cx).active_refs().iter().filter_map(|r| match r {
            Reference::Body(b) if self.display.body(b).is_none() => before.body(b).map(|d| d.face_refs.clone()),
            _ => None,
        }).flatten().collect();
        if faces.is_empty() {
            self.ui.removed_outline = None;
            return None;
        }
        let key = (Arc::as_ptr(&before) as usize, faces);
        if let Some((k, outline)) = &self.ui.removed_outline
            && *k == key
        {
            return outline.clone();
        }
        self.ui.removed_outline = Some((key.clone(), None));
        let work = cx.background_spawn({
            let faces = key.1.clone();
            async move { scene_builder::silhouette_data(&before, &faces, 2.0) }
        });
        cx.spawn(async move |this, cx| {
            let data = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.ui.removed_outline.as_ref().is_some_and(|(k, _)| *k == key) {
                    let outline = data.map(|d| scene_builder::silhouette_instance(&d, crate::theme::view().edge.removed.hex(), this.gpu.uploader()));
                    this.ui.removed_outline = Some((key, outline));
                    this.refresh_scene(false, cx);
                }
            });
        })
        .detach();
        None
    }

    /// Rebuild highlight state and push the scene to the viewport.
    /// Scene options with the view state that isn't kept in `opts`: zebra
    /// stripes (which can hide the edges).
    fn scene_options(&mut self, cx: &App) -> SceneOptions {
        let mut o = self.opts.clone();
        o.sketch_view = Some(self.sketch_view(cx));
        o.replaced_meshes = self.thickness_meshes(cx);
        o.preview_bodies = self.preview_body_ids();
        o.preview_lit = self.preview_keeps_part_look();
        // The preview blend's model with the feature (`preview_mix_base`).
        if self.preview_mix_base(cx).is_some() {
            o.body_layer = noshape_render::scene::compare::TARGET;
        }
        o.display_only = self.ui.transform_ghost.clone();
        o.no_silhouettes = self.cutting_tool_ids();
        o.through_sketches = self.dblclick_through_sketches();
        o.shown_for_now = self.sketches_shown_for_now();
        o.lit_through = self.lit_feature_row().filter(|f| self.sketch.is_none() && self.display.sketches.iter().any(|s| s.hidden && s.feature == *f));
        // Isolate (live ui/iso-901): the planes fade to faint outlines; Make transparent below 10 %: solid
        // washed-out ghosts.
        // Show dimensions: the parts' shadowed faces come up a little (live).
        o.dims_shown = self.ui.shown_dims.is_some();
        if let Some(iso) = &self.ui.isolate {
            if !iso.select_transparent {
                o.pick_through_bodies = self.isolation_transparent().into_iter().collect();
            }
            o.faint_planes = iso.mode == behaviors::IsolateMode::Isolate;
            if iso.mode == behaviors::IsolateMode::Isolate && iso.show_internal {
                let through = self.isolation_transparent();
                o.front_bodies = self.display.bodies.iter().map(|b| b.id.clone()).filter(|b| !through.contains(b)).collect();
                o.faint_through_bodies = through.into_iter().collect();
            }
            if iso.mode == behaviors::IsolateMode::Transparent && matches!(behaviors::iso_look(iso.opacity), behaviors::IsoLook::Ghost) {
                o.ghost_bodies = self.isolation_transparent().into_iter().collect();
                o.ghost_mix = Some(scene_builder::MAKE_TRANSPARENT_GHOST);
            }
        }
        // Interference detection: the parts see-through around the red overlaps.
        if self.ui.analysis_tool.as_ref().is_some_and(|t| t.kind == analysis_tools::ToolKind::Interference && t.result.as_ref().is_some_and(|r| !r.interferences.is_empty())) {
            o.transparent_bodies = true;
            o.neutral_bodies = true;
        }
        let zebra = self.active_zebra();
        o.zebra = zebra.map(|z| noshape_render::Zebra { stripes: z.stripes, flip: z.flip });
        o.reflection = self.scene_reflection(cx);
        let hide_edges = zebra.is_some_and(|z| !z.show_edges) || self.active_reflection().is_some_and(|r| !r.show_edges);
        if hide_edges && o.display_mode == scene_builder::DisplayMode::ShadedWithEdges {
            o.display_mode = scene_builder::DisplayMode::Shaded;
        }
        o
    }

    /// The model before the edited feature while its dialog previews
    /// (live previewBlend: both models drawn, mixed at the preview slider's
    /// value). Not for sketches (no preview slider), nor while a Remove /
    /// Intersect tool (or a failing Add's) or a Transform's ghosts show
    /// (drawn directly).
    fn preview_mix_base(&self, cx: &App) -> Option<Arc<StudioDisplay>> {
        let e = self.edit.as_ref()?;
        if self.sketch.is_some() || e.dialog.read(cx).feature.type_id == "sketch" || !self.ui.transform_ghost.is_empty() || (self.ui.preview_tool.is_some() && !self.preview_tool_blended()) {
            return None;
        }
        self.ui.preview_before.clone()
    }

    /// The tool preview is an Add's that regenerates: blended like any
    /// preview (`display_for_scene_inner`).
    pub(super) fn preview_tool_blended(&self) -> bool {
        self.ui.preview_tool_adds && !self.tool_missed() && !self.ui.preview_tool.as_ref().is_some_and(|(_, fid)| self.display.features.iter().any(|f| f.id == *fid && f.status == noshape_model::display::FeatureStatus::Error))
    }

    /// What [`Self::built_base`] is built from, with the view options of the scene.
    fn preview_base_job(&self, opts: &SceneOptions, cx: &App) -> Option<(Arc<StudioDisplay>, SceneOptions)> {
        let base = self.preview_mix_base(cx)?;
        let o = SceneOptions { show_planes: false, show_sketches: false, show_origin: false, body_layer: noshape_render::scene::compare::BASE, preview_bodies: Vec::new(), display_only: Vec::new(), ..opts.clone() };
        Some((base, o))
    }

    /// Rebuild the scene for changed view options (same display).
    pub(super) fn rebuild_scene(&mut self, cx: &mut Context<Self>) {
        if self.built.is_none() {
            return;
        }
        self.opts.vertex_colors = self.vertex_colors(cx);
        (self.ui.transform_ghost, self.ui.transform_ghost_edges) = self.transform_ghost(cx);
        self.ui.deleted_ghost = self.deleted_ghost(cx);
        let shown = self.display_for_scene();
        let opts = self.scene_options(cx);
        let base = self.preview_base_job(&opts, cx);
        self.scene_gen += 1;
        let (built, base) = SceneJob { shown, opts, base }.build(&self.cache, self.gpu.uploader());
        self.set_built(built, base, cx);
        self.refresh_scene(true, cx);
        cx.notify();
    }

    /// The view the sketches are drawn for (`SceneOptions::sketch_view`).
    fn sketch_view(&self, cx: &App) -> (noshape_render::Camera, glam::DVec2) {
        let v = self.viewport.read(cx);
        (v.camera, v.size())
    }

    /// Zoomed in or moved to where the sketches' curves are split too coarsely, or an edit left them so: the scene built
    /// again for the view, off the UI thread (they are split ahead of the zoom, so what shows meanwhile is still smooth).
    fn split_sketches(&mut self, cx: &mut Context<Self>) {
        let (camera, size) = self.sketch_view(cx);
        if self.ui.split_task.is_some() || !self.built.as_ref().is_some_and(|b| b.sketches_too_coarse(&camera, size)) {
            return;
        }
        // (However a drag ends, or if its release never comes, its last step is split.)
        if self.sketch.as_ref().is_some_and(|ed| ed.geometry_dragging()) {
            return self.split_sketches_once_paused(cx);
        }
        self.split_sketches_now(cx);
    }

    fn split_sketches_now(&mut self, cx: &mut Context<Self>) {
        let split_for = if self.viewport.read(cx).view_moves() { SplitFor::Moving } else { SplitFor::Still };
        let opts = SceneOptions { split_for, ..self.scene_options(cx) };
        let job = SceneJob { shown: self.display_for_scene(), base: self.preview_base_job(&opts, cx), opts };
        let of = (self.display_seq, self.scene_gen, self.built_seq);
        let (cache, up) = (self.cache.clone(), self.gpu.uploader().clone());
        let build = cx.background_spawn(async move { job.build(&cache, &up) });
        self.ui.split_task = Some(cx.spawn(async move |this, cx| {
            let (built, base) = build.await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.ui.split_task = None;
                if (this.display_seq, this.scene_gen, this.built_seq) == of {
                    this.set_built(built, base, cx);
                    this.refresh_scene(true, cx);
                    cx.notify();
                } else {
                    this.split_sketches_once_paused(cx);
                }
            });
        }));
    }

    /// The sketches split once no scene was built for a moment: a drag's steps come faster than a split.
    fn split_sketches_once_paused(&mut self, cx: &mut Context<Self>) {
        const PAUSE: Duration = Duration::from_millis(150);
        if self.ui.split_wait.is_some() {
            return;
        }
        self.ui.split_wait = Some(cx.spawn(async move |this, cx| {
            let mut last = None;
            loop {
                let paused = this.update(cx, |this, cx| {
                    let paused = last.replace(this.built_seq) == Some(this.built_seq);
                    if paused {
                        this.ui.split_wait = None;
                        let (camera, size) = this.sketch_view(cx);
                        if this.ui.split_task.is_none() && this.built.as_ref().is_some_and(|b| b.sketches_too_coarse(&camera, size)) {
                            this.split_sketches_now(cx);
                        }
                    }
                    paused
                });
                if paused.unwrap_or(true) {
                    break;
                }
                cx.background_executor().timer(PAUSE).await;
            }
        }));
    }

    fn refresh_scene(&mut self, geometry_changed: bool, cx: &mut Context<Self>) {
        let _t = noshape_render::perf::scope("ps.refresh_scene");
        if self.built.is_none() {
            return;
        }
        // A face double-clicked shows its feature's sketch until the next click, a hidden sketch's row hovered shows
        // it: the scene's display then changes, so it is built again (which refreshes it).
        self.note_edit_sketches_out(cx);
        let (shown, through) = (self.sketches_drawn_for_now(), self.dblclick_through_sketches());
        if shown != self.ui.dblclick_drawn || through != self.ui.dblclick_through_drawn {
            (self.ui.dblclick_drawn, self.ui.dblclick_through_drawn) = (shown, through);
            return self.rebuild_scene(cx);
        }
        let (mut selection, mut accent) = match &self.edit {
            Some(e) => {
                let d = e.dialog.read(cx);
                // A feature picked in a field (Features to pattern) shows its
                // geometry (live part-studio/2022–2023: the seed wall outlined).
                let with_geometry = |refs: Vec<Reference>| -> Vec<Reference> {
                    let mut out = Vec::new();
                    for r in refs {
                        if let Reference::Feature(f) = r {
                            out.extend(self.feature_geometry(f));
                        }
                        out.push(r);
                    }
                    out
                };
                // Only the active field's picks are highlighted (live
                // psui/m-03, lp-03); the other fields' stay unlit.
                (with_geometry(d.active_refs()), Vec::new())
            }
            None => {
                let _t = noshape_render::perf::scope("ps.highlighted_selection");
                (self.highlighted_selection(), Vec::new())
            }
        };
        // Hovering a feature or part in the list lights up all of its
        // geometry; a single hovered entity uses the hover highlight.
        let hovered = self.highlighted_hover(cx);
        // Trim (live, qa5 sketch tools): only the piece that would go is
        // highlighted (the sketch overlay draws it), not the whole curve.
        let trimming = self.sketch.as_ref().is_some_and(|s| s.tool == crate::sketch_mode::Tool::Trim);
        let hovered: Vec<Reference> = hovered.into_iter().filter(|r| !(trimming && matches!(r, Reference::SketchEntity { .. }))).collect();
        // A pattern instance point under the cursor hides the geometry hover
        // (live p1audit skip-03: the edge under the hovered point stays unlit).
        // A manipulator handle under the cursor hides the geometry hover too (live qa4-r5-s9-5b–e: on a Section view
        // handle only the handle lights, not the face or plane under it).
        let on_handle = self.ui.manip_hover.is_some() || self.ui.triad_hover.is_some() || self.ui.section_hover.is_some() || self.ui.section_hover_other.is_some();
        let hovered = if self.ui.toggle_hover.is_some() || on_handle { Vec::new() } else { hovered };
        let single_hover = if hovered.len() == 1 && self.lit_feature_row().is_none() && self.ui.var_hover.is_none() && self.ui.ct.hover.is_none() && !on_handle { hovered.first().cloned() } else { None };
        // Live (sketch/08-09): while a drawing tool is active, regions under
        // the cursor don't light up.
        let drawing = self.sketch.as_ref().is_some_and(|s| s.tool.draws());
        let single_hover = single_hover.filter(|r| !(drawing && matches!(r, Reference::SketchRegion { .. }))).map(|r| self.letter_as_text(r));
        // A drawing tool's acquired point stays lit as hovered (live line-linger-1124).
        let single_hover = single_hover.or_else(|| {
            let ed = self.sketch.as_ref().filter(|_| drawing && hovered.is_empty())?;
            ed.acquired.map(|e| Reference::SketchEntity { sketch: ed.feature, entity: e.0 })
        });
        if single_hover.is_none() {
            accent.extend(hovered);
        }
        accent.extend(self.ui.appearance_hover.iter().cloned());
        let sm_lit = self.sm_hover_refs();
        accent.extend(sm_lit.iter().cloned());
        // A face of the flat selected in the flat view lights the part's face it shows (live 2468).
        selection.extend(self.flat_cross_selection(cx));
        let cs = self.cs_preview();
        if let Some((seeds, _)) = &cs {
            selection.extend(seeds.iter().cloned());
        }
        let mut extra = self.sketch_overlay(&mut selection, &mut accent, cx);
        extra.extend(self.extrude_end_cap(cx));
        // The manipulator's glyph follows the camera: the renderer builds it
        // for every frame (camera_geometry.rs).
        let mut manip: Vec<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>> = self.manipulator_geometry(cx).into_iter().map(|g| g as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>).collect();
        // A selected plane's resize rings (plane_handles.rs).
        manip.extend(self.plane_ring_geometry().map(|g| g as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>));
        // Mate connector glyphs and their owner parts (connector_look.rs).
        let (mc_glyphs, mc_owners) = self.connector_overlays(&selection, cx);
        manip.extend(mc_glyphs.map(|g| g as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>));
        manip.extend(self.inference_marks().filter(|_| self.inference_applies(cx)).map(|g| g as std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>));
        extra.extend(mc_owners);
        // While the pointer rests on a connector its owner part's faces show the owner look, a selected one's fill plain,
        // selected again once the pointer leaves (live hover-matrix b3/ps-mc-otherhover-r).
        if let Some(r @ Reference::MateConnector { .. }) = &single_hover
            && let Some(owner) = self.connector_owner(r, cx)
            && let Some(b) = self.display.body(&owner)
        {
            selection.retain(|s| !b.face_refs.contains(s));
        }
        self.viewport.update(cx, |vp, cx| vp.set_camera_geometry(manip, cx));
        let changed = self.changed_picks(&selection);
        let fillet = self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.type_id == "fillet");
        extra.extend(self.consumed_picks_overlay(&selection, &accent, &changed, fillet));
        selection.retain(|r| !changed.contains(r));
        extra.extend(self.measure_overlay());
        if !on_handle {
            extra.extend(self.midpoint_overlay(cx));
            extra.extend(self.vertex_band_piece(&selection, cx));
        }
        extra.extend(self.shown_dims_overlay(cx));
        extra.extend(self.hole_callout_overlay(cx));
        extra.extend(self.analysis_tool_overlay());
        extra.extend(self.isocurve_overlay(cx));
        extra.extend(self.context_overlay());
        extra.extend(self.context_ref_overlay(&selection, cx));
        self.sync_manipulator(cx);
        self.sync_pick_filter(cx);
        let removed_outline = self.removed_outline(cx);
        let built = self.built.as_ref().expect("built");
        // Live (behaviours "URGENT (10-22)"): a failing feature's inputs are
        // drawn red while its dialog is open.
        let failing = self.edit.as_ref().is_some_and(|e| {
            let d = e.dialog.read(cx);
            matches!(d.status, Some((noshape_model::display::FeatureStatus::Error, _))) && !d.only_missing_input() && !d.invalid_input
        });
        // A failed Feature pattern shows the instances it couldn't make, and
        // its inputs keep the usual selection colors (the user's live shot
        // 2026-10-23: the seed wall orange, the instances red).
        // (An Add pattern that changes nothing, an info, shows its instances so too: live lp-dist0.)
        let failed_state = self.edit.as_ref().and_then(|e| self.display.feature_state(e.dialog.read(cx).feature.id)).filter(|s| failing || s.status == noshape_model::display::FeatureStatus::Info);
        let error_mesh = failed_state.and_then(|s| s.error_mesh.clone());
        // A failed Fillet's attempted round (magenta) keeps its picks orange (live errors-1123).
        let attempt = failed_state.is_some_and(|s| s.debug.colored.iter().any(|c| matches!(c, noshape_model::display::ColoredDebug::Solid(..))));
        if let Some(m) = &error_mesh {
            extra.extend(scene_builder::error_geometry(m, true, self.gpu.uploader()));
        }
        // Its parts of the result (a failed Shell's part) highlighted in place (live feedback-gaps 5).
        let error_parts = failed_state.map(|s| s.error_parts.clone()).unwrap_or_default();
        // Only the inputs its error blames go red, the rest stay orange (live errors-1123); none where it draws what it
        // couldn't make.
        let blamed: Vec<Reference> = failed_state.filter(|_| failing && error_mesh.is_none() && !attempt).map(|s| if s.error_refs.is_empty() { self.blend_blame_shown(s.id) } else { s.error_refs.clone() }).unwrap_or_default();
        for b in self.display.bodies.iter().filter(|b| !b.hidden && error_parts.contains(&b.id)) {
            extra.extend(scene_builder::error_geometry(&b.mesh, false, self.gpu.uploader()));
        }
        // Debug geometry of the open feature (Helix profiles, FeatureScript debug()).
        if let Some(st) = self.edit.as_ref().and_then(|e| self.display.feature_state(e.dialog.read(cx).feature.id))
            && (!st.debug.lines.is_empty() || !st.debug.points.is_empty() || !st.debug.colored.is_empty())
        {
            extra.extend(scene_builder::debug_geometry(&st.debug, self.gpu.uploader()));
        }
        use noshape_scene::view_look::point_ring as ring;
        // Live (p1audit skip-02..04): the instance points on top, 12 px
        // white discs ringed #606a72, the hovered one #134e96, a skipped
        // one #a2b9df; the seed's a 4 px white dot.
        if let Some(pts) = self.toggle_points(cx).filter(|p| !p.is_empty()) {
            use noshape_render::{LineSegment, PointSprite};
            let seed = if noshape_scene::view_look::new_look() { crate::theme::view().origin.rgb8() } else { [255; 4] };
            let sprites = pts
                .iter()
                .map(|t| {
                    let (color, size, style) = if t.seed {
                        (seed, 4.0, LineSegment::ON_TOP)
                    } else if self.ui.toggle_hover == Some(t.index) {
                        (ring(true, false, [0x13, 0x4e, 0x96, 255]), TOGGLE_POINT_PX, LineSegment::ON_TOP | PointSprite::HOLLOW | PointSprite::THICK)
                    } else if t.selected {
                        (ring(false, true, [0xa2, 0xb9, 0xdf, 255]), TOGGLE_POINT_PX, LineSegment::ON_TOP | PointSprite::HOLLOW | PointSprite::THICK)
                    } else {
                        (ring(false, false, [0x60, 0x6a, 0x72, 255]), TOGGLE_POINT_PX, LineSegment::ON_TOP | PointSprite::HOLLOW | PointSprite::THICK)
                    };
                    PointSprite { position: glam::DVec3::from_array(t.pos).as_vec3().into(), color, pick_id: 0, size, style, _pad: 0 }
                })
                .collect();
            let up = self.gpu.uploader();
            extra.push(noshape_render::Instance::new(noshape_render::Drawable::Points(up.upload_points(&noshape_render::PointData { points: sprites }))).per_primitive_color().unpickable().ignore_clip().layer(22));
        }
        // Routing curve Multiple's points (live2 routing-multi p1-*): 16 px rings with a white centre, grey
        // rgb(96,106,114), selected light blue rgb(162,185,223), under the pointer dark blue rgb(19,78,150).
        if self.current_manip(cx).and_then(|m| m.triad()).is_some_and(|t| t.multi) {
            use noshape_render::{LineSegment, PointSprite};
            let selected = self.routing_selected(cx);
            let sprites = self
                .routing_points(cx)
                .into_iter()
                .map(|(k, p)| {
                    let color = if self.ui.routing_point_hover == Some(k) {
                        ring(true, false, [0x13, 0x4e, 0x96, 255])
                    } else if selected.contains(&k) {
                        ring(false, true, [0xa2, 0xb9, 0xdf, 255])
                    } else {
                        ring(false, false, [0x60, 0x6a, 0x72, 255])
                    };
                    PointSprite { position: p.as_vec3().into(), color, pick_id: 0, size: ROUTING_POINT_PX, style: LineSegment::ON_TOP | PointSprite::HOLLOW | PointSprite::THICK, _pad: 0 }
                })
                .collect();
            let up = self.gpu.uploader();
            extra.push(noshape_render::Instance::new(noshape_render::Drawable::Points(up.upload_points(&noshape_render::PointData { points: sprites }))).per_primitive_color().unpickable().ignore_clip().layer(22));
        }
        // A FeatureScript points manipulator (live 1709, Frame's alignment points): 7 px white dots ringed grey, the
        // chosen one ringed light blue, the hovered one blue.
        let std_points = self.std_points(cx).and_then(|(_, m)| match m {
            noshape_model::display::FeatureManipulator::Points { points, index } => Some((points, index.into_iter().collect())),
            noshape_model::display::FeatureManipulator::TogglePoints { points, selected } => Some((points, selected)),
            _ => None,
        });
        if let Some((points, chosen)) = std_points {
            use noshape_render::{LineSegment, PointSprite};
            let style = LineSegment::ON_TOP | PointSprite::HOLLOW | PointSprite::THICK;
            let sprites = points
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let color = if self.ui.std_point_hover == Some(i) {
                        ring(true, false, [0x13, 0x4e, 0x96, 255])
                    } else if chosen.contains(&i) {
                        ring(false, true, [0x8c, 0xb8, 0xf0, 255])
                    } else {
                        ring(false, false, [0x8a, 0x8a, 0x8a, 255])
                    };
                    PointSprite { position: p.as_vec3().into(), color, pick_id: 0, size: STD_POINT_PX, style, _pad: 0 }
                })
                .collect();
            let up = self.gpu.uploader();
            extra.push(noshape_render::Instance::new(noshape_render::Drawable::Points(up.upload_points(&noshape_render::PointData { points: sprites }))).per_primitive_color().unpickable().ignore_clip().layer(22));
        }
        crate::nav_trace::highlights("part_studio", &selection, single_hover.as_ref());
        // Planes picked in the graphics stop dragging their rings once
        // deselected (a later pick from the list doesn't drag, live).
        let sel = &self.selection;
        self.ui.picked_in_graphics.retain(|r| sel.contains(r));
        // A plane being resized: its highlight follows the drag.
        let shown = self.with_plane_drag(self.display.clone());
        let extra_len = extra.len();
        let text_hover = self.hovered_text_glyphs(&selection, cx);
        let mapped: Vec<BodyId> = self.ui.thickness.iter().flat_map(|t| t.results.keys().cloned()).collect();
        let mut scene = scene_builder::with_highlights(built, &shown, &selection, single_hover.as_ref(), &accent, extra, scene_builder::Highlighting { errors: &blamed, dialog: self.edit.is_some(), untinted_parts: self.edit.is_some() || self.ui.appearance_edit.as_ref().is_some_and(|e| matches!(e.target, appearance::EditTarget::Parts(_))), untinted_faces: self.ui.appearance_edit.as_ref().is_some_and(|e| matches!(e.target, appearance::EditTarget::Faces(..) | appearance::EditTarget::Feature(..) | appearance::EditTarget::Features(_))), mapped: &mapped, regions_outlined: self.tool_failed(), curves_hovered: self.sketch.is_none() && self.lit_feature_row().is_some_and(|f| self.display.sketches.iter().any(|s| s.feature == f)), faces_hovered: !sm_lit.is_empty(), hovered_too: &text_hover, editing_sketch: self.opts.editing_sketch, vertex_marked: self.vertex_marked(cx), sketch_view: Some(self.sketch_view(cx)) }, self.gpu.uploader());
        if let Some(slot) = self.ui.cap_hover.and_then(|k| scene.clip_hovered.get_mut(k)) {
            *slot = true;
        }
        // A mate connector's mark on the Origin covers its glyph (live mc-infer-1122 r6 ps-frontc, qa
        // FEEL-MC-PS-ORIGIN-CORNER-MARKER): the glyph is drawn over everything, so it goes.
        if self.origin_marked(cx) {
            let none = self.gpu.uploader().upload_points(&noshape_render::PointData::default());
            for &i in &built.origin_glyphs {
                if let Some(inst) = scene.instances.get_mut(i) {
                    inst.drawable = noshape_render::Drawable::Points(none.clone());
                }
            }
        }
        self.ghost_outline_only(&mut scene, built, &selection);
        // A face hovered under a preview lights its edges of the model before the feature: the edges the preview made
        // (a Fillet's tangent lines) stay plain (live hover-matrix-recheck-1123 cell 4: the dark tangent line 3 px over
        // the picked strip, no #FFC685 along it; the face's other edges lit).
        if self.edit.is_some()
            && matches!(single_hover, Some(Reference::Face(_)))
            && let Some(before) = &self.ui.preview_before
        {
            use noshape_render::state::{HOVER, OUTLINE, SELECTED};
            for (id, st) in scene.states.iter_mut().enumerate() {
                if *st & OUTLINE == 0 || *st & SELECTED != 0 {
                    continue;
                }
                let Some(t) = built.picks.get(id as u32).filter(|t| t.kind == PickKind::Edge) else { continue };
                if !before.bodies.iter().any(|b| b.edge_refs.contains(&t.reference)) {
                    *st &= !(HOVER | OUTLINE);
                }
            }
        }
        // The curves a sketch tool's snap relates to light as hovered (live hover-matrix-1121 sk/inference-on-line-at),
        // what a dragged point would land on, and a hovered, selected or edited dimension's curves.
        if let Some(ed) = &self.sketch
            && let Some(data) = self.sketch_data(cx)
        {
            for e in ed.inference_lit(&data.sketch).into_iter().chain(ed.drop_lit()).chain(ed.dimension_lit(&data)) {
                for &id in built.picks.ids_for(&sketch::linked_model_ref(&data, e).unwrap_or(Reference::SketchEntity { sketch: ed.feature, entity: e.0 })) {
                    scene.add_flag(id, noshape_render::state::HOVER);
                }
            }
            // A woken model vertex keeps its hover look while the pointer keeps to its levels, as an acquired sketch
            // point (live hms1215-line-h).
            if let Some((r, _)) = ed.woken_points.first().filter(|(_, q)| ed.tool.draws() && ed.keeps_level_of(*q)) {
                for &id in built.picks.ids_for(r) {
                    scene.add_flag(id, noshape_render::state::HOVER);
                }
            }
            if ed.inference_lights_origin(&data.sketch) {
                for &id in built.picks.ids_for(&Reference::Origin) {
                    scene.add_flag(id, noshape_render::state::HOVER);
                }
            }
        }
        // with_highlights' overlays, then the extra ones (see the preview's POST tags).
        let (highlights_end, extra_end) = (scene.instances.len() - extra_len, scene.instances.len());
        // A selected Decal row tints its image like a selected face (live).
        for (i, _, f) in &built.decals {
            if self.selected_features.contains(f)
                && let Some(inst) = scene.instances.get_mut(*i)
            {
                inst.decal_selected = true;
            }
        }
        // Overlays the active field can't take (a shown sketch line on a
        // part edge for Fillet's edges) leave the pick pass, so what lies
        // under them is picked. Faces keep hiding what's behind them.
        if let Some(kinds) = self.pick_kinds(cx) {
            // Per scene and field: a scan of every pick target (~3 % of a dialog's open on cf-straight-spline).
            let ids = match &self.no_pick {
                Some((seq, k, ids)) if *seq == self.built_seq && *k == kinds => ids.clone(),
                _ => {
                    let overlay = |k: PickKind| matches!(k, PickKind::SketchCurve | PickKind::SketchPoint | PickKind::SketchRegion | PickKind::Edge | PickKind::Vertex);
                    let ids: Arc<[u32]> = built.picks.ids_where(|t| overlay(t.kind) && !kinds.contains(&t.kind)).collect();
                    self.no_pick = Some((self.built_seq, kinds, ids.clone()));
                    ids
                }
            };
            for &id in ids.iter() {
                scene.add_flag(id, noshape_render::scene::state::NO_PICK);
            }
        }
        // Live (selection/10): a feature hovered in the list outlines its
        // part's silhouette in the hover orange, on the outline itself; its
        // faces keep their shading and its inner edges stay black.
        // (Not a selected row's: no change, live hover-list-1122 p14.)
        if let Some(f) = self.row_hovered_feature(cx).filter(|f| !self.selected_features.contains(f) && !self.selection.contains(&Reference::Feature(*f))) {
            let mut faces = Vec::new();
            for g in self.feature_geometry(f) {
                let face = matches!(g, Reference::Face(_));
                if !face && !matches!(g, Reference::Edge(_)) {
                    continue;
                }
                for &id in built.picks.ids_for(&g) {
                    if let Some(s) = scene.states.get_mut(id as usize) {
                        *s &= !noshape_render::state::ACCENT;
                    }
                }
                if face {
                    faces.push(g);
                }
            }
            scene.instances.extend(scene_builder::hover_silhouette(&self.display, &faces, self.gpu.uploader()));
        }
        // Over Thickness analysis's colours a picked feature lights as its hovered row does (live hm1228-thickness-picked t2).
        if self.edit.is_none() {
            let picked = self.selection.iter().filter_map(|r| if let Reference::Feature(f) = r { Some(*f) } else { None });
            let mapped: Vec<Reference> = self.selected_features.iter().copied().chain(picked).flat_map(|f| self.mapped_faces(f)).collect();
            scene.instances.extend(scene_builder::selected_silhouette(&self.display, &mapped, self.gpu.uploader()));
        }
        // A failed Feature pattern's seed keeps its shading with a light selection tint, outlined orange, its hidden edges
        // dashed (live #717560 end face, #ffa90a edges); its other inputs (the Direction) keep the selection's orange
        // (live workflow 07; the red lines in "lp wall over" 2258 were its ghosts' and a REST-made query's).
        if error_mesh.is_some()
            && let Some(e) = &self.edit
        {
            let d = e.dialog.read(cx);
            for f in d.active_refs().into_iter().chain(d.selected_refs()).filter_map(|r| if let Reference::Feature(f) = r { Some(f) } else { None }) {
                let faces: Vec<Reference> = self.feature_geometry(f).into_iter().filter(|g| matches!(g, Reference::Face(_))).collect();
                for g in &faces {
                    for &id in built.picks.ids_for(g) {
                        if let Some(s) = scene.states.get_mut(id as usize) {
                            *s = (*s & !(noshape_render::state::SELECTED | noshape_render::state::ACCENT)) | noshape_render::state::TINT;
                        }
                    }
                }
                scene.instances.extend(scene_builder::hidden_edges_dashed(&self.display, &faces, self.gpu.uploader()));
            }
        }
        // Parts picked in a dialog field: outlined, not filled (live part-studio/440).
        if self.edit.is_some() {
            for r in selection.iter().chain(&accent) {
                if let Reference::Body(b) = r {
                    for f in self.body_geometry(b) {
                        for &id in built.picks.ids_for(&f) {
                            scene.add_flag(id, noshape_render::state::OUTLINE);
                        }
                    }
                }
            }
        }
        // Interference detection's parts: outlined like dialog field picks
        // (live analysis/81–82; with results every part is).
        if let Some(t) = self.ui.analysis_tool.as_ref().filter(|t| t.kind == analysis_tools::ToolKind::Interference) {
            for r in &t.selection {
                if let Reference::Body(b) = r {
                    for f in self.body_geometry(b) {
                        for &id in built.picks.ids_for(&f) {
                            scene.add_flag(id, noshape_render::state::OUTLINE);
                        }
                    }
                }
            }
        }
        // Create selection's result: faces see-through yellow-green (drawn
        // apart, live part-studio/387), edges in the query highlight.
        let found: Vec<Reference> = cs.iter().flat_map(|(_, found)| found.iter().cloned()).collect();
        let (found_faces, found_other): (Vec<Reference>, Vec<Reference>) = found.into_iter().partition(|r| matches!(r, Reference::Face(_)));
        for r in &found_other {
            for &id in built.picks.ids_for(r) {
                scene.add_flag(id, noshape_render::state::QUERY);
            }
        }
        if !found_faces.is_empty() {
            for r in &found_faces {
                for &id in built.picks.ids_for(r) {
                    scene.add_flag(id, noshape_render::state::HIDDEN);
                }
            }
            scene.instances.extend(scene_builder::query_faces(&self.display, &found_faces, self.gpu.uploader()));
        }
        if let Some(q) = &self.ui.query_hover {
            // A region is drawn from the sketch, not by its pick state.
            scene.instances.extend(scene_builder::query_region(&self.display, q, self.gpu.uploader()));
            let refs = match q {
                Reference::Body(b) => self.body_geometry(b),
                Reference::Sketch(f) | Reference::Feature(f) => self.feature_geometry(*f),
                r => vec![r.clone()],
            };
            for r in &refs {
                for &id in built.picks.ids_for(r) {
                    scene.add_flag(id, noshape_render::state::QUERY);
                }
            }
        }
        // (F and the view keys frame the same box with a feature dialog open: live ec123 / gu126 F, en106 / USER-FLOW-1
        // Shift+1-7, the view's centre where it is without one.)
        let fit_bounds = self.with_dimension_labels(self.zoom_fit_bounds(), cx);
        // The selection-count cursor: sketch entities, regions and model picks while sketching (a selected glyph is the
        // sketch's own: live skasm/hm-sk-1122 c3b a region gives 1, sk-hover-combined-1201 6 a glyph default),
        // otherwise the Part Studio selection (not a dialog's picks).
        // With a feature dialog open, the dialog's picks (live dom/cursors-count:
        // a new Extrude with 0 / 1 / 2 faces shows default / 1 / 2, Fillet with
        // 3 edges 3).
        let count = match (&self.sketch, &self.edit) {
            (Some(ed), _) => ed.selection.len() + ed.selected_regions.len() + ed.model_selection.len(),
            (None, None) => self.selection.len(),
            (None, Some(e)) => count_picks(&e.dialog.read(cx).feature.params),
        };
        // A feature preview (live previewBlend): the model before the feature
        // under the one with it, mixed at the preview slider's value.
        if let Some(base) = &self.built_base {
            // Live: the highlights (a picked region's outline and tint) show
            // whole over the mix, also where the new body covers them
            // (psui-prv-05a/b: the region's tint reads the same at 0 and 1).
            // with_highlights' own overlays come before the extra ones; of
            // those only the end cap (extrude_end_cap) is a highlight.
            // A part the feature removes (Delete part's Entities to delete):
            // its silhouette from the model before it, on top at any slider
            // position (live 10-27: (255,192,76), 2 px, no inner edges).
            if let Some(mut s) = removed_outline {
                s.compare = noshape_render::scene::compare::POST;
                scene.instances.push(s);
            }
            for (k, inst) in scene.instances.iter_mut().enumerate().take(extra_end).skip(built.static_instances) {
                let fill = matches!(inst.drawable, noshape_render::Drawable::Mesh(_)) && inst.layer == scene_builder::HIGHLIGHT_FILL_LAYER;
                if inst.compare != noshape_render::scene::compare::POST_ONLY && ((k < highlights_end && (fill || (matches!(inst.drawable, noshape_render::Drawable::Lines(_)) && inst.layer == scene_builder::HIGHLIGHT_LINES_LAYER))) || (k >= highlights_end && fill)) {
                    inst.compare = noshape_render::scene::compare::POST;
                }
            }
            scene.instances.extend(base.scene.instances[..base.static_instances].iter().cloned().map(|mut i| {
                i.pickable = false;
                // Past any highlight state.
                i.pick_base = 1 << 30;
                i
            }));
            // Live flange-handle-1120 (qa psui5): a picked edge stays bright orange where the preview's new walls cover
            // it: the model's edge lines holding one drawn again, only their lit lines, over the mix. A hovered edge or
            // face boundary too (live hover-matrix b3/dlg-*-hover: the plain #ffc685 band in a Fillet field).
            // Always, whatever is lit now: a hover changes only the states, not these instances (the shader keeps the lit lines).
            // After the model before the feature, whose edges at rest would cover a lit face's 2 px boundary in its frame.
            let again: Vec<noshape_render::Instance> = scene.instances[..built.static_instances]
                .iter()
                .filter(|i| i.pickable && !i.pick_only && !i.back_silhouette && matches!(i.drawable, noshape_render::Drawable::Lines(_)))
                .map(|i| {
                    let mut i = i.clone().unpickable().selected_only();
                    i.compare = noshape_render::scene::compare::POST;
                    i
                })
                .collect();
            scene.instances.extend(again);
            scene.preview_mix = Some(self.ui.preview_opacity);
        }
        // Versions and history › Compare: both sides (crate::compare_graphics).
        let (mode, up) = (self.opts.display_mode, self.gpu.uploader());
        let owner = crate::compare_graphics::Owner::<Self> { get: |this: &mut Self| &mut this.compare_gfx, then: |this, cx| this.refresh_scene(false, cx) };
        let statics = built.static_instances;
        // (The parts' picks only: Compare shows no planes, origin or sketches.)
        let part_pick = |i: &noshape_render::Instance| built.picks.get(i.pick_base).is_some_and(|t| matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex));
        match self.compare_gfx.scene(&self.doc, self.tab, mode, up, owner, cx) {
            // Live (ver-compare-hover-part, fc-1120): a face is picked and selected in Compare as outside it when the base
            // is the open model: its picks ride along undrawn, its highlights drawn over both sides.
            Some(mut compare) if self.compare_base_is_open(cx) => {
                compare.instances.extend(scene.instances.into_iter().enumerate().filter(|(k, i)| *k >= statics || (i.pickable && part_pick(i))).map(|(k, mut i)| {
                    i.pick_only |= k < statics;
                    i
                }));
                scene = compare;
            }
            Some(compare) => scene = compare,
            None if crate::part_studio_hooks::compare_blend(&self.doc, cx).is_none() => self.compare_gfx.clear(),
            None => {}
        }
        let (tool_cursor, overlay_cursor) = (self.viewport_tool_cursor(), self.viewport_overlay_cursor());
        let scene = Arc::new(scene);
        self.show_flat_sketch_scene(&scene, cx);
        self.viewport.update(cx, |vp, cx| {
            vp.fit_bounds = fit_bounds;
            vp.selection_count = count;
            (vp.tool_cursor, vp.overlay_cursor) = (tool_cursor, overlay_cursor);
            vp.set_scene(scene, geometry_changed, cx)
        });
    }

    /// Comparing with the open model as the base (its Part Studio as it is here).
    fn compare_base_is_open(&self, cx: &App) -> bool {
        use noshape_model::TabContent::PartStudio;
        let Some((base, ..)) = crate::part_studio_hooks::compare_documents(&self.doc, cx) else { return false };
        let open = &self.doc.read(cx).session.doc;
        matches!((base.tab(self.tab).map(|t| &t.content), open.tab(self.tab).map(|t| &t.content)), (Some(PartStudio(a)), Some(PartStudio(b))) if a == b)
    }

    // ------------------------------------------------------------ labels

    fn labeler(&self, cx: &App) -> RefLabeler {
        // Chips name a feature as its row does (live: a Hole's chip is its
        // callout "Ø 6.35 mm ↧ 12 mm", behaviours "qa5 (10-25 p1)" (3)).
        let mut names: Vec<(FeatureId, String)> = self.studio(cx).map(|s| s.features.iter().map(|f| (f.id, self.shown_feature_name(f, cx))).collect()).unwrap_or_default();
        // A feature being created is named too (Select other in a new sketch: "Edge of Sketch 1").
        if let Some(e) = &self.edit {
            let f = &e.dialog.read(cx).feature;
            if !names.iter().any(|(i, _)| *i == f.id) {
                names.push((f.id, self.shown_feature_name(f, cx)));
            }
        }
        // A part the edited feature consumes (Delete part) is named as it was
        // before the feature (live part-studio/577, qa5 DEL1: "Part 1").
        let before = self.ui.preview_before.as_ref().map(|d| d.bodies.as_slice()).unwrap_or_default();
        // So is every other part while it is edited (live dp120-reedit-add s17: "Part 9", now Part 8 in the list).
        let (first, then) = if self.edit.is_some() { (before, self.display.bodies.as_slice()) } else { (self.display.bodies.as_slice(), before) };
        let bodies: Vec<(noshape_model::BodyId, String)> = first.iter().chain(then).map(|b| (b.id.clone(), b.name.clone())).collect();
        let entity_kinds = sketch_entity_kinds(self.studio(cx), &self.display);
        let renamed: Vec<(Reference, String)> = self.studio(cx).map(|s| s.default_names.clone()).unwrap_or_default();
        // Assembly context geometry reads "Face of Context 1" (live 504).
        let contexts: Vec<(u32, String)> = self.studio(cx).map(|s| s.contexts.iter().map(|c| (c.id, c.name.clone())).collect()).unwrap_or_default();
        // Derived parts keep their source's face names (so references follow
        // the source); their faces and edges read "… of Derived 1" (live,
        // qa5 DER4).
        let derived_ids: Vec<FeatureId> = self.studio(cx).map(|s| s.features.iter().filter(|f| f.type_id == "importDerived").map(|f| f.id).collect()).unwrap_or_default();
        // A face Move face moved keeps its creator's name (live rv565-more-set-block s21: "Face of Extrude 1").
        let moves: std::collections::HashSet<FeatureId> = self.studio(cx).map(|s| s.features.iter().filter(|f| f.type_id == "moveFace").map(|f| f.id).collect()).unwrap_or_default();
        let derived: Vec<(FeatureId, Vec<Reference>)> = self
            .display
            .bodies
            .iter()
            .filter(|b| derived_ids.contains(&b.id.feature))
            .map(|b| (b.id.feature, b.face_refs.iter().chain(&b.edge_refs).cloned().collect()))
            .collect();
        // …also when the entity is gone from the shown model (a fillet's
        // edge while that fillet is edited): the source feature that created
        // it belongs to a Derived feature's source studio.
        let derived_sources: Vec<(FeatureId, std::collections::HashSet<FeatureId>)> = self
            .studio(cx)
            .map(|s| {
                let doc = &self.doc.read(cx).session.doc;
                s.features
                    .iter()
                    .filter(|f| f.type_id == "importDerived")
                    .filter_map(|f| {
                        let key = f.params.text("partStudio").trim().to_string();
                        match doc.tabs.iter().find(|t| t.id.to_string() == key).map(|t| &t.content) {
                            Some(noshape_model::document::TabContent::PartStudio(src)) => Some((f.id, src.features.iter().map(|g| g.id).collect())),
                            _ => None,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        // A sheet metal part's faces, edges and vertices read the feature that made their definition entity as it is
        // now; while a feature is edited, as it is before that feature (live: Bend 1's face reads "Face of Sheet metal
        // model 1" on re-edit).
        let edited_from = self.ui.before_context.as_ref().filter(|_| self.edit.is_some());
        let sm_owners: std::collections::HashMap<Reference, FeatureId> = self.context.iter().chain(edited_from).flat_map(|c| c.sheet_metal.values().flat_map(|d| d.label_owners.iter().cloned())).collect();
        // An edge a Boolean's union made reads that Boolean (live ev1212-bool-union-then-chamfer-undo-redo s136: "Edge of
        // Boolean 1", not the latest of its faces' features).
        let edge_owners: std::collections::HashMap<Reference, FeatureId> = self.context.iter().chain(edited_from).flat_map(|c| c.edge_owners.iter().cloned()).collect();
        Arc::new(move |r: &Reference| {
            let owner = |id: Option<FeatureId>| match id {
                Some(i) if names.iter().any(|(x, _)| *x == i) || noshape_model::in_context::context_of(i).is_some() => Some(i),
                _ => derived
                    .iter()
                    .find(|(_, refs)| refs.contains(r))
                    .map(|(f, _)| *f)
                    .or_else(|| id.and_then(|i| derived_sources.iter().find(|(_, src)| src.contains(&i)).map(|(f, _)| *f)))
                    .or(id),
            };
            let fname = |id: FeatureId| match noshape_model::in_context::context_of(id) {
                Some(c) => contexts.iter().find(|(i, _)| *i == c).map(|(_, n)| n.clone()).unwrap_or_else(|| "context".into()),
                None => names.iter().find(|(i, _)| *i == id).map(|(_, n)| n.clone()).unwrap_or_else(|| "deleted feature".into()),
            };
            if let Some((_, n)) = renamed.iter().find(|(x, _)| x == r) {
                return n.clone();
            }
            if let Some(f) = sm_owners.get(r).and_then(|f| owner(Some(*f))) {
                let kind = match r {
                    Reference::Face(_) => "Face",
                    Reference::Edge(_) => "Edge",
                    _ => "Vertex",
                };
                return format!("{kind} of {}", fname(f));
            }
            match r {
                Reference::Origin => "Origin".into(),
                Reference::Plane(DatumPlane::Top) => "Top plane".into(),
                Reference::Plane(DatumPlane::Front) => "Front plane".into(),
                Reference::Plane(DatumPlane::Right) => "Right plane".into(),
                Reference::Face(n) => match noshape_model::sheetmetal::flat_face_of(n) {
                    // A face of a sheet metal flat: its model's (live 2468: "Face of SM Front").
                    Some((part, _)) => format!("Face of {}", fname(part.feature)),
                    None => {
                        let mut root = n.root();
                        while let TopoName::Face { feature, role: noshape_model::reference::Role::Offset(was) } = root
                            && moves.contains(feature)
                        {
                            root = was.root();
                        }
                        format!("Face of {}", owner(root.creator()).map(fname).unwrap_or_else(|| "part".into()))
                    }
                },
                Reference::Edge(n) => format!(
                    "Edge of {}",
                    owner(edge_owners.get(r).copied().or_else(|| noshape_ops::studio::edge_creator_by(n, |f| names.iter().position(|(i, _)| *i == f)))).map(fname).unwrap_or_else(|| "part".into())
                ),
                // A vertex reads "Vertex of <feature>", named by the latest
                // feature among its faces' creators (live "qa5 sm" (7): the
                // inner bend corner of two flanges is "Vertex of Flange 1").
                Reference::Vertex(TopoName::Vertex { faces, .. }) => {
                    let latest = faces.iter().filter_map(|f| owner(f.creator())).max_by_key(|id| names.iter().position(|(i, _)| i == id));
                    latest.map(|id| format!("Vertex of {}", fname(id))).unwrap_or_else(|| "Vertex".into())
                }
                // A curve's end reads its feature (live tc114-extend-100 s25: "Vertex of Composite curve 1").
                Reference::Vertex(n @ TopoName::Wire { .. }) => owner(n.creator()).map(|id| format!("Vertex of {}", fname(id))).unwrap_or_else(|| "Vertex".into()),
                Reference::Vertex(_) | Reference::MeshPoint { .. } => "Vertex".into(),
                // One gone from the model reads its feature (live ms463-extrude-remove-scope-part-gone s36: Extrude 1
                // suppressed, "Part of Extrude 1").
                Reference::Body(b) => match bodies.iter().find(|(i, _)| i == b) {
                    Some((_, n)) => n.clone(),
                    None if names.iter().any(|(i, _)| *i == b.feature) => format!("Part of {}", fname(b.feature)),
                    None => "Part".into(),
                },
                // Live (qa5 P1-12, behaviours 208 / 2693): a sketch curve is
                // "Edge of Sketch N", a sketch point "Vertex of Sketch N".
                Reference::SketchEntity { sketch, entity } => match entity_kinds.get(&(*sketch, *entity)).copied() {
                    Some("point") => format!("Vertex of {}", fname(*sketch)),
                    _ => format!("Edge of {}", fname(*sketch)),
                },
                Reference::SketchRegion { sketch, .. } => format!("Face of {}", fname(*sketch)),
                Reference::SketchRegionEdge { sketch, end: None, .. } => format!("Edge of {}", fname(*sketch)),
                Reference::SketchRegionEdge { sketch, .. } | Reference::SketchCurveEnd { sketch, .. } => format!("Vertex of {}", fname(*sketch)),
                Reference::Sketch(s) | Reference::SketchBody { sketch: s, .. } => fname(*s),
                Reference::FeaturePlane(f) => fname(*f),
                // One made inside a feature (no feature of the list): "Mate connector" (live 1851's chip).
                Reference::MateConnector { feature, .. } if !names.iter().any(|(i, _)| i == feature) => "Mate connector".into(),
                Reference::MateConnector { feature, .. } => fname(*feature),
                // A FeatureScript feature's plane: its row under the feature (live 11-02 "Plane 1").
                Reference::ConstructionPlane { index, .. } => format!("Plane {}", index + 1),
                Reference::Feature(f) => fname(*f),
                Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint } if matches!(**on, Reference::Edge(_)) => "Edge point".into(),
                Reference::Implicit { .. } => "Mate connector".into(),
                Reference::QueryVariable(name) => format!("#{name}"),
            }
        })
    }

    // ------------------------------------------------------------ viewport events

    /// The hover the viewport's pick found (`id`; sketch mode holds it to live's reach first).
    pub(super) fn apply_hover_pick(&mut self, id: Option<u32>, vp: &Entity<Viewport>, window: &mut Window, cx: &mut Context<Self>) {
        // Live: with a dialog field active, what it doesn't take isn't
        // highlighted; on a plane's resize ring nothing is.
        let id = id.filter(|_| self.ui.plane_ring_hover.is_none());
        // A box being drawn lights nothing, whatever pick comes back meanwhile (live; main red 18:4x on a loaded host),
        // but the plane hovered at its press (live box-hover-1122).
        let id = id.filter(|&i| !vp.read(cx).box_drag() || vp.read(cx).box_plane() == Some(i));
        // Versions and history › Compare lights nothing under the pointer (live fc-1120 (10)).
        let id = id.filter(|_| crate::part_studio_hooks::compare_blend(&self.doc, cx).is_none());
        let id = self.section_field_pick(id, cx);
        // The open feature's end cap is its depth arrow's: nothing under it lights (live hover-combined-1125 6-new-PF), but
        // a held face just past its edge does, as a click there takes it (live hd579-extrude-field-measure s25).
        let pos = vp.read(cx).pointer_position();
        let on_cap = self.over_preview_end_cap(pos, cx);
        let cap_near = on_cap.then(|| self.before_held_face_under(pos, cx).is_none().then(|| self.before_held_face_near(pos, cx)).flatten()).flatten().and_then(|t| self.built.as_ref()?.picks.ids_for(&t.reference).first().copied());
        let id = id.filter(|_| !on_cap);
        let id = match id {
            Some(i) if self.built.as_ref().and_then(|b| b.picks.get(i)).is_some_and(|t| self.preview_hides(&t.reference, vp.read(cx).pointer_position(), cx)) => self.before_face_under(vp.read(cx).pointer_position(), true, cx).and_then(|t| self.built.as_ref()?.picks.ids_for(&t.reference).first().copied()),
            id => id,
        };
        let id = match id {
            // (A region the dialog holds lights nothing new: live hover-combined-1125 6-remove-CF, the pocket floor.)
            _ if on_cap => cap_near,
            i if vp.read(cx).pointer_inside() && i.is_none_or(|i| self.built.as_ref().and_then(|b| b.picks.get(i)).is_some_and(|t| t.kind == PickKind::Face && !self.is_own_sketch_plane(&t.reference, cx))) => match self.preview_region_under(vp.read(cx).pointer_position(), cx) {
                Some(t) if self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).selected_refs().contains(&t.reference)) => None,
                Some(t) => self.built.as_ref().and_then(|b| b.picks.ids_for(&t.reference).first().copied()).or(i).or_else(|| self.before_face_under(vp.read(cx).pointer_position(), true, cx).and_then(|t| self.built.as_ref()?.picks.ids_for(&t.reference).first().copied())),
                None => i,
            },
            i => i,
        };
        // Held after a dialog's Enter until the pointer moves.
        let id = id.filter(|_| self.ui.hover_held_at.is_none());
        let gpu = id;
        let id = self.shown_sketch_hover_id(id, cx);
        self.ui.shown_sketch_gpu_hover = self.sketch.is_none().then_some((gpu, id));
        self.ui.hover_raw = id.and_then(|id| self.built.as_ref()?.picks.get(id).cloned());
        let cap = id.and_then(noshape_render::section_cap_of_pick).filter(|_| !self.ui.section.is_empty());
        let left = id.is_none() && !vp.read(cx).pointer_inside();
        let cap_changed = !left && cap != self.ui.cap_hover;
        if cap_changed {
            self.ui.cap_hover = cap;
        }
        // (A move's hover can come before its PointerMove.)
        if self.inference_applies(cx) && !self.triad_ball_dragged() {
            self.ui.pointer = Some(vp.read(cx).pointer_position());
        }
        let shift = window.modifiers().shift;
        if self.rehover(cx) | self.update_inference(shift, window, cx) | cap_changed {
            self.refresh_scene(false, cx);
        }
    }

    /// While a feature previews the pointer lights what the model before it has there (live walk6-2, qa
    /// FEEL-PREVIEW-HOVER-LIT): not a face, edge or vertex the preview made (live PREVIEW-SELF-PICK: a Fillet's tangent
    /// edges), nor a face it changed where that face wasn't, nor (nothing new) a changed face the dialog holds (walk6-3:
    /// Shell's removed face).
    fn preview_hides(&self, r: &Reference, position: glam::DVec2, cx: &App) -> bool {
        let (Some(e), Some(before)) = (&self.edit, &self.ui.preview_before) else { return false };
        let dialog = e.dialog.read(cx);
        if behaviors::made_by(r, dialog.feature.id) {
            return true;
        }
        if !matches!(r, Reference::Face(_)) {
            return false;
        }
        let (o, d) = self.viewport.read(cx).ray(position);
        // A face the preview uncovered: the model before it has another in front there (live ms463-extrude-remove-scope
        // s33: Part 1's top under Part 2, which the Remove's preview cuts away, picks Part 2).
        let depths = face_depths(before, Some(r), o, d);
        if let Some(t) = depths.iter().copied().reduce(f64::min) && face_depths(before, None, o, d).iter().any(|n| n + 5e-5 < t) {
            return true;
        }
        if self.changed_picks(std::slice::from_ref(r)).is_empty() {
            return false;
        }
        if dialog.selected_refs().contains(r) {
            return true;
        }
        depths.is_empty()
    }

    /// A click whose pick is the open feature's own preview (or nothing) where a changed face the dialog holds was:
    /// that face, so the click takes it out of the field (live walk6-3: Shell's removed face clicked again, qa
    /// FEEL-SHELL-RECLICK-REMOVED-FACE).
    fn held_face_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let e = self.edit.as_ref()?;
        let held: Vec<Reference> = e.dialog.read(cx).selected_refs().into_iter().filter(|r| matches!(r, Reference::Face(_))).collect();
        let changed = self.changed_picks(&held);
        let (o, d) = self.viewport.read(cx).ray(position);
        // (Not where the preview has a face there or in front, under whatever name: a Bend's face re-clicked stays in its
        // field, also where the Bend lifts it, live wf11 step 14 with a Flange before it, qa BEND-FACE-RECLICK-EMPTIES.)
        let before = self.ui.preview_before.as_ref()?;
        let now = face_depths(&self.display, None, o, d);
        let r = changed.into_iter().find(|r| face_depths(before, Some(r), o, d).iter().any(|t| !now.iter().any(|n| *n < t + 5e-5)))?;
        Some(scene_builder::PickTarget { reference: r, kind: PickKind::Face, anchor: None })
    }

    /// Where the pointer is on the open feature's own preview, with a field that takes vertices: the model before it's
    /// visible vertex within the pick's reach (live fillet-variable-two-vertices-ok s7: the block's corner, rounded away
    /// by the preview, picked into Vertices).
    fn before_vertex_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let dialog = self.edit.as_ref()?.dialog.read(cx);
        let (_, filter, _) = dialog.active_filter()?;
        if !filter.intersects(noshape_model::params::QueryFilter::VERTEX) {
            return None;
        }
        let before = self.ui.preview_before.as_ref()?;
        let vp = self.viewport.read(cx);
        let mut nearest: Option<(f64, &Reference, glam::DVec3)> = None;
        for b in before.bodies.iter().filter(|b| !b.hidden) {
            for (r, p) in b.vertex_refs.iter().zip(&b.mesh.vertices) {
                let p = glam::DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
                let Some(at) = vp.project(p) else { continue };
                let dist = at.distance(position);
                if dist <= 5.0 && nearest.is_none_or(|(n, _, _)| dist < n) {
                    nearest = Some((dist, r, p));
                }
            }
        }
        let (_, r, p) = nearest?;
        // (Not one a face of that model hides.)
        let (o, d) = vp.ray(vp.project(p)?);
        let t = (p - o).dot(d) / d.length_squared();
        if face_depths(before, None, o, d).iter().any(|f| *f < t - 1e-5) {
            return None;
        }
        // (A held one too: the click takes it out, live cs62-reclick s15.)
        if behaviors::made_by(r, dialog.feature.id) {
            return None;
        }
        Some(scene_builder::PickTarget { reference: r.clone(), kind: PickKind::Vertex, anchor: Some(p) })
    }

    /// As `before_vertex_under`, for a field that takes edges: the model before it's visible edge within the pick's reach
    /// (live cc87-loop s12: the loop's fourth edge, under Composite curve's preview of the other three, added).
    fn before_edge_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let dialog = self.edit.as_ref()?.dialog.read(cx);
        let (_, filter, _) = dialog.active_filter()?;
        use noshape_model::params::QueryFilter as Q;
        if !filter.intersects(Q(Q::EDGE.0 | Q::LINEAR_EDGE.0 | Q::CIRCULAR_EDGE.0)) {
            return None;
        }
        let before = self.ui.preview_before.as_ref()?;
        let vp = self.viewport.read(cx);
        // (Not one a face of that model hides: the nearest shown one, a hidden edge drawn on the same pixels passed over.)
        let shown = |p: glam::DVec3| {
            let Some((o, d)) = vp.project(p).map(|at| vp.ray(at)) else { return false };
            let t = (p - o).dot(d) / d.length_squared();
            // (Absolute: an orthographic ray starts a thousand view distances back, live fl91-face-click s6: the block's
            // hidden bottom edge under its top face's centre.)
            !face_depths(before, None, o, d).iter().any(|f| *f < t - 1e-5)
        };
        let mut nearest: Option<(f64, &Reference, glam::DVec3)> = None;
        for b in before.bodies.iter().filter(|b| !b.hidden) {
            for (r, pl) in b.edge_refs.iter().zip(&b.mesh.edges) {
                // (A held one too: clicked again it comes out, live cp227-axis-twice, fe459-click-again s10.)
                if behaviors::made_by(r, dialog.feature.id) {
                    continue;
                }
                let pts: Vec<glam::DVec3> = pl.iter().map(|p| glam::DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))).collect();
                for w in pts.windows(2) {
                    let (Some(a), Some(c)) = (vp.project(w[0]), vp.project(w[1])) else { continue };
                    let s = c - a;
                    let u = ((position - a).dot(s) / s.length_squared().max(1e-12)).clamp(0.0, 1.0);
                    let dist = (a + s * u).distance(position);
                    let p = w[0].lerp(w[1], u);
                    if dist <= 5.0 && nearest.is_none_or(|(n, _, _)| dist < n) && shown(p) {
                        nearest = Some((dist, r, p));
                    }
                }
            }
        }
        let (_, r, p) = nearest?;
        Some(scene_builder::PickTarget { reference: r.clone(), kind: PickKind::Edge, anchor: Some(p) })
    }

    /// A sketch's curve under the pointer on the open feature's own preview, for a field that takes it (live
    /// lf115-path-sections s18: Loft's Path takes Sketch 4's line through the loft's preview), or holds it, shown or not
    /// (live bs208-reedit-swap s19: a reopened Boundary surface's U profile clicked on its preview's edge unpicks it).
    fn before_sketch_curve_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let dialog = self.edit.as_ref()?.dialog.read(cx);
        let (_, filter, _) = dialog.active_filter()?;
        let vp = self.viewport.read(cx);
        let p3 = |p: &[f32; 3]| glam::DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
        let mut nearest: Option<(f64, Reference, glam::DVec3)> = None;
        let held = dialog.selected_refs();
        for sk in self.display.sketches.iter().filter(|s| !s.on_flat && s.feature != dialog.feature.id) {
            for c in sk.curves.iter().filter(|c| !c.handle && !c.external) {
                let r = Reference::SketchEntity { sketch: sk.feature, entity: c.entity };
                if (sk.hidden && !held.contains(&r)) || !kind_matches(PickKind::SketchCurve, &r, filter) {
                    continue;
                }
                for w in c.points.windows(2) {
                    let (a3, b3) = (p3(&w[0]), p3(&w[1]));
                    let (Some(a), Some(b)) = (vp.project(a3), vp.project(b3)) else { continue };
                    let s = b - a;
                    let u = ((position - a).dot(s) / s.length_squared().max(1e-12)).clamp(0.0, 1.0);
                    let dist = (a + s * u).distance(position);
                    if dist <= 5.0 && nearest.as_ref().is_none_or(|(n, _, _)| dist < *n) {
                        nearest = Some((dist, r.clone(), a3.lerp(b3, u)));
                    }
                }
            }
        }
        let (_, r, p) = nearest?;
        // (Not one a face of the model before the feature hides.)
        if let Some(before) = self.ui.preview_before.as_ref() {
            let (o, d) = vp.ray(vp.project(p)?);
            let t = (p - o).dot(d) / d.length_squared();
            if face_depths(before, None, o, d).iter().any(|f| *f < t - 1e-5) {
                return None;
            }
        }
        Some(scene_builder::PickTarget { reference: r, kind: PickKind::SketchCurve, anchor: Some(p) })
    }

    /// `before_edge_under` or `before_sketch_curve_under`: the nearer to the pointer, the one in front where they cross under
    /// it (live ahc68-bnd-v s28: a held sketch line in front of the block's edge comes out).
    fn before_line_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let (edge, curve) = (self.before_edge_under(position, cx), self.before_sketch_curve_under(position, cx));
        let (Some(e), Some(c)) = (&edge, &curve) else { return edge.or(curve) };
        let vp = self.viewport.read(cx);
        let (o, d) = vp.ray(position);
        let place = |t: &scene_builder::PickTarget| t.anchor.and_then(|p| Some((vp.project(p)?.distance(position), (p - o).dot(d))));
        let (Some((edge_px, edge_depth)), Some((curve_px, curve_depth))) = (place(e), place(c)) else { return edge };
        let curve_first = if (edge_px - curve_px).abs() < 1.0 { curve_depth < edge_depth - 1e-5 * d.length() } else { curve_px < edge_px };
        if curve_first { curve } else { edge }
    }

    /// The sketch line the active field holds that `before_line_under` takes before the edge there.
    fn held_line_before_edge(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let held = self.edit.as_ref()?.dialog.read(cx).active_refs();
        if !held.iter().any(|r| matches!(r, Reference::SketchEntity { .. })) {
            return None;
        }
        self.before_line_under(position, cx).filter(|t| t.kind == PickKind::SketchCurve && held.contains(&t.reference))
    }

    /// A shown plane under the pointer on the open feature's own preview where the model before it has no face (live
    /// mi54-face-mirror s22: Right plane clicked through a Mirror's preview face unpicks it; a Fillet's band over its
    /// part takes the part's faces, not Front plane in front of them).
    fn before_plane_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        if self.edit.is_none() || !self.opts.show_planes {
            return None;
        }
        let (o, d) = self.viewport.read(cx).ray(position);
        let mut model = false;
        if let Some(before) = self.ui.preview_before.as_ref() {
            face_hits(before, None, o, d, |_, _| model = true);
        }
        if model {
            return None;
        }
        self.plane_on_ray(o, d)
    }

    /// The nearest shown plane's square the ray meets.
    fn plane_on_ray(&self, o: glam::DVec3, d: glam::DVec3) -> Option<scene_builder::PickTarget> {
        let (_, plane) = self.display.planes.iter().filter(|p| !p.hidden).filter_map(|p| {
            let f = &p.frame;
            let along = d.dot(f.normal);
            if along.abs() < 1e-12 {
                return None;
            }
            let t = (f.origin - o).dot(f.normal) / along;
            let at = o + d * t - f.origin;
            let inside = (at.dot(f.x) - p.center.x).abs() <= p.half_width && (at.dot(f.y) - p.center.y).abs() <= p.half_height;
            (t > 0.0 && inside).then_some((t, p))
        }).min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some(scene_builder::PickTarget { reference: plane.reference.clone(), kind: PickKind::Plane, anchor: Some(plane.frame.origin) })
    }

    /// Where the pointer is on the open feature's own preview: the face the model before it has there, nearest first
    /// (live 10-27 PREVIEW-SELF-PICK: a Fillet's band hovers and picks the original top or front face), unless the
    /// dialog holds it already (live walk6-2: nothing new lights on the picked face inside an Extrude's preview).
    /// For a `hover`, a region not drawn (a reopened feature's own sketch) gives way to the face it lies on (live
    /// hover-combined-1125 6-new-TFb: lit as the face).
    /// The model before the open feature's nearest face at `position`, when the dialog holds it.
    fn before_held_face_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let held = self.edit.as_ref()?.dialog.read(cx).selected_refs();
        let (o, d) = self.viewport.read(cx).ray(position);
        let mut nearest: Option<(f64, &Reference)> = None;
        face_hits(self.ui.preview_before.as_ref()?, None, o, d, |r, t| {
            if nearest.is_none_or(|(n, _)| t < n) {
                nearest = Some((t, r));
            }
        });
        let reference = nearest.map(|(_, r)| r.clone()).filter(|r| held.contains(r))?;
        Some(scene_builder::PickTarget { reference, kind: PickKind::Face, anchor: None })
    }

    /// [`Self::before_held_face_under`] within the pick's 5 px square, nearest first (live hd579-extrude s23).
    fn before_held_face_near(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let mut offsets: Vec<glam::DVec2> = (-5..=5).flat_map(|x| (-5..=5).map(move |y| glam::DVec2::new(f64::from(x), f64::from(y)))).collect();
        offsets.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        offsets.into_iter().find_map(|d| self.before_held_face_under(position + d, cx))
    }

    fn before_face_under(&self, position: glam::DVec2, hover: bool, cx: &App) -> Option<scene_builder::PickTarget> {
        let dialog = self.edit.as_ref()?.dialog.read(cx);
        let before = self.ui.preview_before.as_ref()?;
        let (o, d) = self.viewport.read(cx).ray(position);
        let mut nearest: Option<(f64, &Reference)> = None;
        face_hits(before, None, o, d, |r, t| {
            if nearest.is_none_or(|(n, _)| t < n) {
                nearest = Some((t, r));
            }
        });
        // (A shown sketch's region on or in front of that face wins, as without a preview: qa FLOW-REGION-UNDER-FACE-PICK,
        // the rim's region clicked after the opening's.)
        let region = self.opts.show_sketches.then(|| nearest_region_hit(&self.display, &self.sketches_pickable_now(), o, d)).flatten().filter(|(t, _)| nearest.is_none_or(|(n, _)| *t <= n + 5e-5));
        let drawn = |r: &Reference| dialog.selected_refs().contains(r) || self.built.as_ref().is_some_and(|b| !b.picks.ids_for(r).is_empty());
        let (reference, kind) = match region {
            Some((_, r)) if !hover || drawn(&r) => (r, PickKind::SketchRegion),
            _ => (nearest.map(|(_, r)| r.clone())?, PickKind::Face),
        };
        // (A held face is still the way to its part in a field that takes parts: live mc232-face-twice, the
        // connector's face clicked again takes Part 1 out of Select owner entity.)
        let takes_faces = dialog.active_filter().is_none_or(|(_, f, _)| f.intersects(noshape_model::params::QueryFilter::FACE));
        if behaviors::made_by(&reference, dialog.feature.id) || (takes_faces && dialog.selected_refs().contains(&reference)) {
            return None;
        }
        Some(scene_builder::PickTarget { reference, kind, anchor: None })
    }

    /// Under a feature's preview, the shown sketch region at the pointer when no face of the model before the feature is
    /// in front of it: it wins over an empty pick (the preview covers it) or a face only within the pick's reach (qa
    /// FLOW-REGION-UNDER-FACE-PICK: the ring beside the box, live "Face of Sketch 2").
    fn preview_region_under(&self, position: glam::DVec2, cx: &App) -> Option<scene_builder::PickTarget> {
        let e = self.edit.as_ref()?;
        let before = self.ui.preview_before.as_ref()?;
        if !self.opts.show_sketches || self.active_field_filter(cx).is_some_and(|f| !f.intersects(noshape_model::params::QueryFilter::SKETCH_REGION)) {
            return None;
        }
        let (o, d) = self.viewport.read(cx).ray(position);
        let (t, reference) = nearest_region_hit(&self.display, &self.sketches_pickable_now(), o, d)?;
        let mut hidden = false;
        face_hits(before, None, o, d, |_, n| hidden |= n + 5e-5 < t);
        if hidden || behaviors::made_by(&reference, e.dialog.read(cx).feature.id) {
            return None;
        }
        Some(scene_builder::PickTarget { reference, kind: PickKind::SketchRegion, anchor: None })
    }

    fn over_preview_end_cap(&self, position: glam::DVec2, cx: &App) -> bool {
        let (Some(e), Some(_)) = (&self.edit, &self.ui.preview_before) else { return false };
        let f = e.dialog.read(cx).feature.id;
        let (o, d) = self.viewport.read(cx).ray(position);
        let mut nearest: Option<(f64, &Reference)> = None;
        face_hits(&self.display, None, o, d, |r, t| {
            if nearest.is_none_or(|(n, _)| t < n) {
                nearest = Some((t, r));
            }
        });
        let cap = |n: &noshape_model::reference::TopoName| matches!(n, noshape_model::reference::TopoName::Face { feature, role: noshape_model::reference::Role::CapEnd(_) } if *feature == f);
        matches!(nearest, Some((_, Reference::Face(n))) if cap(n))
    }

    fn on_viewport_event(&mut self, vp: &Entity<Viewport>, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let ViewportEvent::ClickCount(n) = ev {
            self.ui.click_count = *n;
            return;
        }
        if matches!(ev, ViewportEvent::HoverMoved(_)) {
            return;
        }
        // Clicking the graphics area takes the keyboard focus from any text
        // field (a panel cell, which then commits, the feature-list filter, a
        // dialog value), so shortcuts like F or Shift+E don't type into it and
        // its caret stops blinking (each blink redrew the window), like
        // Onshape. An open feature dialog takes it (Enter, Esc, Tab stay its
        // own, as the assembly's mate dialog). Sketch mode does this itself
        // (pressed dimension labels keep their field).
        // (Not a press on Transform's triad or another manipulator: the focus stays where it was, live's dropdown keeps
        // its blue underline, manip-feel-1122 tr-release-focus; qa FEEL-TRIAD-RELEASE-FOCUS; a chamfer's or a mate
        // connector's handle dragged and released, live ch224-angle-drag s21, mc232-drag-x s15.)
        // A plain click on a handle (no drag) does take it, at the release (live walk6-4c fillet-arrow-click).
        let on_triad = matches!(ev, ViewportEvent::ToolDown { position, .. } if self.current_triad(cx).is_some_and(|t| self.triad_handle_at(&t, *position, cx).is_some()));
        let on_manip = matches!(ev, ViewportEvent::ToolDown { position, .. } if !on_triad && self.sketch.is_none() && self.edit.is_some() && self.viewport.read(cx).manipulator_index_at(*position).is_some())
            // The Section view's arrow pressed for a drag keeps Section planes' keyboard (live sec386-arrow-drag s11); a
            // plain click on it takes it (sec386-arrow-click s9).
            || matches!(ev, ViewportEvent::ToolDown { position, .. } if self.ui.section_dialog.is_some() && self.section_manip().is_some_and(|s| self.section_handle_at(&s, *position, cx).is_some()));
        let manip_click = matches!(ev, ViewportEvent::ToolUp { .. }) && self.sketch.is_none() && self.manip_drag.is_some() && self.ui.arrow_press.is_some() && self.current_triad(cx).is_none();
        let press = (!on_triad && !on_manip && matches!(ev, ViewportEvent::Click { .. } | ViewportEvent::ContextMenu { .. } | ViewportEvent::ToolDown { .. } | ViewportEvent::BoxSelect { .. })) || manip_click;
        if matches!(ev, ViewportEvent::Click { .. }) {
            noshape_render::perf::arm_frame_milestone(noshape_render::perf::CLICK_DRAWN);
        }
        let target = match &self.edit {
            Some(e) => e.dialog.read(cx).focus_handle(cx),
            None => self.focus.clone(),
        };
        let in_panel = self.panel_focused.is_some() || self.ui.cfg_fields.focused(window, cx);
        let focused_before = window.focused(cx).filter(|_| !in_panel);
        // A press in the graphics leaves the Variable table's cell (live vt469-value-commit-keys s35: nothing lit).
        if press {
            self.ui.pvar_cell = None;
        }
        if press && (in_panel || (self.sketch.is_none() && !target.is_focused(window))) {
            window.focus(&target, cx);
            cx.notify();
        }
        // A press-drag-release gesture (a sketch click that adds a line,
        // a drag, a manipulator drag) is one dialog-undo step.
        self.begin_gesture(ev, cx);
        // A box leaves the dialog's field its keyboard, picks or none (live ev1214-ps-fillet-box-select-*, gd457-extrude-drag s11).
        let before_box = matches!(ev, ViewportEvent::BoxSelect { .. }).then(|| {
            let d = self.edit.as_ref().map(|e| e.dialog.read(cx));
            (self.selection.clone(), d.map(|d| (d.keyboard_left, d.tabbed_out, focused_before.clone())))
        });
        if press && let Some(e) = &self.edit {
            e.dialog.update(cx, |d, _| {
                d.keyboard_left = true;
                d.tabbed_out = false;
                d.page_walked = false;
            });
        }
        if press && let Some(sd) = &mut self.ui.section_dialog {
            sd.keyboard_left = true;
        }
        if press && let Some(a) = &mut self.ui.appearance_edit {
            a.faces_left = Some(appearance::FacesLeft::Graphics);
        }
        // Mass properties: a press in the graphics takes the keyboard from its field (live mp410-face-tab s9).
        if press && self.show_mass {
            self.ui.mass_keyboard_left = true;
        }
        self.dispatch_viewport_event(vp, ev, window, cx);
        if let Some((sel, dialog)) = &before_box {
            self.ui.click_off = self.sketch.is_none() && dialog.is_none() && *sel != self.selection && self.long_press_on_something(vp.read(cx));
        }
        // Nor the focus: a dialog's toggle or field keeps it (live cp227-drag-on s32, lp226-type-then-drag s32).
        if let Some((_, Some((left, tabbed, focused)))) = before_box
            && let Some(e) = &self.edit
        {
            e.dialog.update(cx, |d, _| (d.keyboard_left, d.tabbed_out) = (left, tabbed));
            if let Some(f) = focused {
                window.focus(&f, cx);
            }
        }
        // Parts picked in the graphics leave "Parts to measure" without the keyboard; only a list click gives it
        // (live mp410-pick-graphics s7, mass-properties-add-part s4).
        if self.show_mass && matches!(ev, ViewportEvent::Click { .. } | ViewportEvent::BoxSelect { .. }) {
            self.ui.mass_graphics_selection = self.selection.clone();
        }
        if matches!(ev, ViewportEvent::Click { .. } | ViewportEvent::BoxSelect { .. }) {
            self.appearance_takes_picks(cx);
        }
        if matches!(ev, ViewportEvent::ToolUp { .. }) {
            self.end_gesture(cx);
        }
    }

    /// A press on the view starts a step of the draft's own history. (Pressed while a slow sketch solves, it starts when
    /// the press is taken.)
    fn begin_gesture(&mut self, ev: &ViewportEvent, cx: &mut Context<Self>) {
        if self.sketch_solving() || !matches!(ev, ViewportEvent::ToolDown { .. } | ViewportEvent::ToolDrag { .. }) {
            return;
        }
        if matches!(ev, ViewportEvent::ToolDown { .. }) {
            self.draft_checkpoint(cx);
        }
        if let Some(e) = &mut self.edit {
            e.history.dragging = true;
        }
    }

    /// The release ends the step; a slow sketch's when its last solve is in, so one Undo takes the whole drag back (qa
    /// SKETCH-DRAG-UNDO-FALLS-SHORT-UNDER-LOAD).
    fn end_gesture(&mut self, cx: &mut Context<Self>) {
        if self.ui.drag_release.is_some() {
            return;
        }
        if let Some(e) = &mut self.edit {
            e.history.dragging = false;
        }
        self.draft_checkpoint(cx);
    }

    /// The edited feature's FeatureScript points manipulator (std's `pointsManipulator` or `togglePointsManipulator`):
    /// its index among the feature's manipulators and itself. Patterns and Routing curve draw their toggled points
    /// themselves.
    fn std_points(&self, cx: &App) -> Option<(usize, noshape_model::display::FeatureManipulator)> {
        use noshape_model::display::FeatureManipulator as M;
        let own = matches!(self.edit.as_ref()?.dialog.read(cx).feature.type_id.as_str(), "routingCurve" | "linearPattern" | "circularPattern" | "curvePattern");
        let n = self.feature_manipulators(cx).len();
        (0..n).filter_map(|i| Some((i, self.std_manipulator(i, cx)?.1))).find(|(_, m)| match m {
            M::Points { .. } => true,
            M::TogglePoints { .. } => !own,
            _ => false,
        })
    }

    /// The points manipulator's point under `p` (viewport px); of two on one spot the later (live ec499-delete-chip: a
    /// circle's last control point, not its first).
    fn std_point_at(&self, p: glam::DVec2, cx: &App) -> Option<usize> {
        let (noshape_model::display::FeatureManipulator::Points { points, .. } | noshape_model::display::FeatureManipulator::TogglePoints { points, .. }) = self.std_points(cx)?.1 else { return None };
        let vp = self.viewport.read(cx);
        points.iter().enumerate().filter_map(|(i, q)| Some((i, vp.project(*q)?.distance(p)))).filter(|(_, d)| *d <= f64::from(STD_POINT_PX) / 2.0 + 3.0).min_by(|a, b| (a.1 * 1e3).round().total_cmp(&(b.1 * 1e3).round()).then(b.0.cmp(&a.0))).map(|(i, _)| i)
    }

    /// A points manipulator's point lights under the pointer; a click chooses it (std's change function runs).
    fn std_points_event(&mut self, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        use noshape_model::display::FeatureManipulator as M;
        let Some((mi, manip)) = self.std_points(cx) else {
            if self.ui.std_point_hover.take().is_some() {
                self.refresh_scene(false, cx);
            }
            return false;
        };
        match ev {
            ViewportEvent::PointerMove { position, .. } => {
                let h = self.std_point_at(*position, cx);
                if h != self.ui.std_point_hover {
                    self.ui.std_point_hover = h;
                    self.refresh_scene(false, cx);
                }
                false
            }
            ViewportEvent::Click { position, .. } => {
                let Some(i) = self.std_point_at(*position, cx) else { return false };
                let moved = match manip {
                    M::Points { index, .. } if index == Some(i) => return true,
                    M::Points { points, .. } => M::Points { points, index: Some(i) },
                    M::TogglePoints { points, mut selected } => {
                        match selected.iter().position(|s| *s == i) {
                            Some(at) => drop(selected.remove(at)),
                            None => selected.push(i),
                        }
                        M::TogglePoints { points, selected }
                    }
                    _ => return false,
                };
                // Derived's base mate connector is ours to set (std's change function rebuilds the source studio):
                // its index and the name the derived copy of it carries.
                if let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone())
                    && dialog.read(cx).feature.type_id == "importDerived"
                {
                    let fid = dialog.read(cx).feature.id;
                    let name = self.display.connectors.iter().find(|c| matches!(c.reference, Reference::MateConnector { feature, index } if feature == fid && index as usize == i)).map(|c| c.name.clone()).unwrap_or_default();
                    dialog.update(cx, |d, cx| {
                        d.set_value_logic("mateConnectorIndex", ParamValue::Expr(noshape_units::ExprValue::new(i.to_string())), cx);
                        d.set_value_logic("mateConnectorId", ParamValue::Text(name), cx);
                    });
                    return true;
                }
                self.std_manip_change(mi, moved, cx);
                self.std_manip_end(None, window, cx);
                true
            }
            _ => false,
        }
    }

    /// The edited pattern's instance points while its "Instances to skip"
    /// field is active (FeatureScript `TOGGLE_POINTS`).
    fn toggle_points(&self, cx: &App) -> Option<&[noshape_model::display::TogglePoint]> {
        let d = self.edit.as_ref()?.dialog.read(cx);
        d.toggle_points_field()?;
        Some(&self.display.feature_state(d.feature.id)?.toggle_points)
    }

    /// The instance point under `p` (viewport px), the seed's excepted.
    fn toggle_point_at(&self, p: glam::DVec2, cx: &App) -> Option<(i64, i64)> {
        let vp = self.viewport.read(cx);
        self.toggle_points(cx)?
            .iter()
            .filter(|t| !t.seed)
            .filter_map(|t| Some((t.index, vp.project(glam::DVec3::from_array(t.pos))?.distance(p))))
            .filter(|(_, d)| *d <= f64::from(TOGGLE_POINT_PX) / 2.0 + 1.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Live (p1audit skip-02..04): with "Instances to skip" active, a point
    /// under the pointer turns blue and a click skips or keeps its instance.
    fn toggle_points_event(&mut self, ev: &ViewportEvent, cx: &mut Context<Self>) -> bool {
        if self.toggle_points(cx).is_none() {
            if self.ui.toggle_hover.take().is_some() {
                self.refresh_scene(false, cx);
            }
            return false;
        }
        match ev {
            ViewportEvent::PointerMove { position, .. } => {
                let h = self.toggle_point_at(*position, cx);
                if h != self.ui.toggle_hover {
                    self.ui.toggle_hover = h;
                    self.refresh_scene(false, cx);
                }
                false
            }
            ViewportEvent::Click { position, .. } => {
                let Some(i) = self.toggle_point_at(*position, cx) else { return false };
                if let Some(e) = &self.edit {
                    e.dialog.update(cx, |d, cx| d.toggle_instance(i, cx));
                }
                true
            }
            _ => false,
        }
    }

    /// Onshape: with a feature dialog open, clicking a feature in the list
    /// feeds the active selection field: feature fields (feature pattern)
    /// take the feature, region fields take every region of a sketch, so a
    /// sketch drawn on a part face can be extruded without picking regions
    /// in the viewport. Returns false when the click is a plain selection.
    fn pick_feature_into_dialog(&mut self, id: FeatureId, cx: &mut Context<Self>) -> bool {
        let Some(e) = &self.edit else { return false };
        let dialog = e.dialog.clone();
        let Some((_, filter, _)) = dialog.read(cx).active_filter() else { return false };
        if dialog.read(cx).feature.id == id {
            return false;
        }
        let sketch = self.display.sketches.iter().find(|s| s.feature == id);
        let refs: Vec<Reference> = if filter.intersects(QueryFilter::FEATURE) {
            vec![Reference::Feature(id)]
        } else if sketch.is_some() && filter.intersects(QueryFilter::SKETCH_REGION) && filter.intersects(QueryFilter::EDGE) && filter.intersects(QueryFilter::SKETCH_EDGE) && !filter.intersects(QueryFilter::SKETCH_POINT) {
            // A field of any edges takes a sketch row as its curves, regions or not (live sw405-thin-region: Sweep's
            // thin wall reads "Edges of Sketch 1").
            vec![Reference::Sketch(id)]
        } else if let Some(sk) = sketch.filter(|_| filter.intersects(QueryFilter::SKETCH_REGION)) {
            dialog.update(cx, |d, _| {
                d.whole_sketches.insert(id);
                // Kept with the feature: reopened, a row-picked sketch still reads "Faces of Sketch N", one region or
                // many (live b32-ext-add-scope-pick s73; regions clicked one by one: "Face of", used22-upstream-depth).
                let ids = d.whole_sketches.clone();
                keep_grouped_sketches(d, &ids);
            });
            sketch_row_regions(sk)
        } else if sketch.is_some() && filter.intersects(QueryFilter::SKETCH) {
            vec![Reference::Sketch(id)]
        } else if let Some(sk) = sketch.filter(|_| filter.intersects(QueryFilter::SKETCH_POINT)) {
            // Hole locations: every point of the sketch (Onshape), shown as
            // one "Vertices of Sketch N" row (qa5 P1-8).
            dialog.update(cx, |d, _| {
                d.grouped_sketches.insert(id);
                // Kept with a Hole, so reopening it groups only these (qa5 P1-8 caveat).
                let ids = d.grouped_sketches.clone();
                keep_grouped_sketches(d, &ids);
            });
            sketch_points(sk)
        } else if sketch.is_some() && filter.intersects(QueryFilter::SKETCH_EDGE) {
            // Curve fields (Rib's Sketch profiles, Sweep's path): the whole
            // sketch, shown as "Edges of Sketch 2" (live "Edges of Rib sketch").
            vec![Reference::Sketch(id)]
        } else if let Some(pl) = self.display.planes.iter().find(|p| p.reference == Reference::FeaturePlane(id)).filter(|_| filter.intersects(QueryFilter::PLANE)) {
            // A Plane feature's row fills a plane field (Sketch plane, Mirror
            // plane), like the default planes' rows (qa5 ADV1).
            vec![pl.reference.clone()]
        } else {
            Vec::new()
        };
        if refs.is_empty() {
            return false;
        }
        // Add the missing ones; if all are already picked, toggle them off.
        let current = dialog.read(cx).selected_refs();
        let missing: Vec<Reference> = refs.iter().filter(|r| !current.contains(r)).cloned().collect();
        let toggle = if missing.is_empty() { refs } else { missing };
        let order: Vec<FeatureId> = self.studio(cx).map(|s| s.features.iter().map(|f| f.id).collect()).unwrap_or_default();
        dialog.update(cx, |d, cx| {
            if filter.intersects(QueryFilter::FEATURE) {
                d.add_list_picks(toggle, cx);
                d.sort_active_features(&order);
            } else {
                d.add_picks(toggle, cx);
            }
        });
        self.refresh_scene(false, cx);
        true
    }

    /// Onshape's green ✓ toast (live: "Size copied.", "Matching parameters
    /// successfully configured."), fading like [`Self::flash_info`].
    pub(super) fn flash_success(&mut self, text: String, cx: &mut Context<Self>) {
        self.flash(FeatureStatus::Ok, text, cx);
    }

    /// Show a transient info bubble that fades after a few seconds (errors
    /// and warnings stay until dismissed).
    pub(super) fn flash_info(&mut self, text: String, cx: &mut Context<Self>) {
        self.flash(FeatureStatus::Info, text, cx);
    }

    fn flash(&mut self, status: FeatureStatus, text: String, cx: &mut Context<Self>) {
        // Onshape's auto-dismissed message bubbles last 5000 ms.
        self.flash_for(status, text, Duration::from_secs(5), cx);
    }

    /// [`Self::flash`] for `time`.
    pub(super) fn flash_for(&mut self, status: FeatureStatus, text: String, time: Duration, cx: &mut Context<Self>) {
        let shown = (status, text);
        self.message = Some(shown.clone());
        self.ui.flashed = Some(shown.clone());
        self.ui.flash_seq += 1;
        let seq = self.ui.flash_seq;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(time).await;
            let _ = this.update(cx, |this, cx| {
                if this.ui.flash_seq == seq && this.message.as_ref() == Some(&shown) {
                    this.message = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Record the open dialog's draft for dialog-local undo. (A sketch still solving is recorded once the solve is in.)
    fn draft_checkpoint(&mut self, cx: &mut Context<Self>) {
        let solving = self.sketch_solving();
        let Some(e) = &mut self.edit else { return };
        if e.tag_part_at_open.is_some() && e.dialog.read(cx).feature.params.0.get(TAG_PART) != e.tag_part_at_open.as_ref() {
            e.tag_part_at_open = None;
        }
        // A part kept through another purpose is as one the Tag opened with (live tg219-switch-purpose s14: back on Form,
        // Part 1 lights Extrude 1 too).
        let f = &e.dialog.read(cx).feature;
        if f.type_id == "tag" && !f.params.is("tagPurpose", "FORM") {
            e.tag_part_at_open = f.params.0.get(TAG_PART).cloned();
        }
        if e.history.dragging || solving {
            return;
        }
        let dialog = e.dialog.clone();
        // A number of the wrong type ("10 deg" for a depth) isn't a step: Undo stays off (live
        // mistake-var-unit-angle-in-depth s6), nor one out of its range (live fv51-curvature-magnitude s24: Magnitude 2).
        if dialog.read(cx).has_invalid_value() || dialog.read(cx).range_error().is_some() {
            return;
        }
        e.history.checkpoint(&dialog.read(cx).feature);
    }

    /// (Undo, Redo) of the open dialog's (or sketch's) own history.
    pub(super) fn draft_history_state(&self) -> (bool, bool) {
        self.edit.as_ref().map_or((false, false), |e| e.history.can())
    }

    /// The document was edited while the dialog is open (its Configure): Undo there undoes that. (Read in the sketch
    /// toolbar's every render: the undo stack's top first, `can_undo` walks the stack's changes.)
    pub(super) fn doc_edited_in_dialog(&self, cx: &App) -> bool {
        let Some(e) = &self.edit else { return false };
        let d = self.doc.read(cx);
        d.session.undo_tops().0 != e.doc_undo_at_open && d.can_undo() && d.session.can_undo_since(e.doc_undo_at_open)
    }

    /// (Undo, Redo) as the toolbar shows them: off while the Dynamic suppression panel is open (live
    /// feature-menu-edit-expression); in a dialog its own history (live hist25-dlg-undo-button-state: an edit dialog with
    /// no change has both off).
    pub(super) fn undo_redo_state(&self, cx: &App) -> (bool, bool) {
        if self.ui.dyn_suppression.is_some() {
            return (false, false);
        }
        // The Appearance dialog: its own change, as a feature dialog's (live fa113-alpha-half: off as it opens). A part's
        // popup previews until Enter: Undo and Redo stay the document's (live ap467-part-rows s6, s14).
        if let Some(a) = self.ui.appearance_edit.as_ref().filter(|a| !matches!(a.target, appearance::EditTarget::Parts(_))) {
            return (a.undoable(), false);
        }
        if self.edit.is_some() {
            let (undo, redo) = self.draft_history_state();
            return (undo || self.doc_edited_in_dialog(cx), redo);
        }
        let d = self.doc.read(cx);
        (d.can_undo(), d.can_redo())
    }

    /// The toolbar's Undo / Redo; with a dialog or panel open they dispatch the actions, which its history takes. A press
    /// on them takes the keyboard from the dialog's field, enabled or not (live hist25-dlg-undo-button-state s18).
    fn toolbar_undo_redo(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.ui.dyn_suppression.is_some() || self.edit.is_some() {
            let buttons = crate::ui::undo_redo_actions(self.undo_redo_state(cx), cx);
            return div()
                .flex_none()
                .debug_selector(|| "tb-undo-redo".into())
                .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    let Some(e) = &this.edit else { return };
                    e.dialog.update(cx, |d, cx| {
                        d.keyboard_left = true;
                        cx.notify();
                    });
                    window.focus(&this.focus, cx);
                }))
                .child(buttons)
                .into_any_element();
        }
        crate::ui::undo_redo(&self.doc, cx)
    }

    /// Ctrl+Z / Ctrl+Y while a feature dialog (or sketch) is open.
    fn draft_undo(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.end_sketch_solve(window, cx);
        let beside = self.edit.as_mut().and_then(|e| e.history.take_doc_step(redo, &e.dialog.read(cx).feature));
        if let Some(DocEdit::Shown(v)) = &beside {
            if let Some(stored) = &v.stored {
                self.doc.update(cx, |d, cx| {
                    d.session.put_drafted_visibility(self.tab, stored);
                    cx.emit(DocEvent::TabChanged(self.tab));
                });
            }
            self.show_drafted(v, cx);
            cx.notify();
            return;
        }
        if beside.is_some()
            && let Some(e) = &mut self.edit
        {
            let tops = self.doc.read(cx).session.undo_tops();
            self.doc.update(cx, |d, cx| if redo { d.redo(cx) } else { d.undo(cx) });
            e.history.reloading = self.doc.read(cx).session.undo_tops() != tops;
            cx.notify();
            return;
        }
        // Nothing of the draft's own to undo, but a Configure since the dialog opened: that comes off.
        if !redo && !self.draft_history_state().0 && self.doc_edited_in_dialog(cx) {
            self.doc.update(cx, |d, cx| d.undo(cx));
            if let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) {
                let (configured, _) = self.configured_of(dialog.read(cx).feature.id, cx);
                dialog.update(cx, |d, cx| {
                    d.configured = configured;
                    cx.notify();
                });
            }
            return;
        }
        let Some(e) = &mut self.edit else { return };
        e.history.dragging = false;
        let dialog = e.dialog.clone();
        // (A value the dialog refuses, out of its range or of the wrong type, isn't a step: Undo takes back the step
        // before it, if any.)
        let refused = dialog.read(cx).has_invalid_value() || dialog.read(cx).range_error().is_some();
        let restored = if redo {
            e.history.redo()
        } else if refused {
            e.history.undo_recorded()
        } else {
            e.history.undo(&dialog.read(cx).feature)
        };
        let Some(f) = restored else { return };
        let refilled = dialog.update(cx, |d, cx| {
            let was_empty = d.selection_empty("sketchPlane");
            d.restore_draft(f, cx);
            d.focus_emptied_plane(was_empty, window, cx)
        });
        if refilled {
            window.focus(&self.focus, cx);
        }
        let restored = self.sketch_data(cx);
        let lit = self.sketch.as_ref().and_then(|ed| ed.hover);
        if self.message.as_ref().is_some_and(|(_, m)| m == crate::sketch_mode::NOTHING_DELETED) {
            self.message = None;
        }
        if let Some(ed) = &mut self.sketch {
            use crate::sketch_mode::Tool;
            // What is still there stays selected (live sk28-offset-loop-typed s41/s44: 3 selected, 2, then 1).
            let kept: Vec<_> = ed.selection.iter().copied().filter(|e| ed.tool == Tool::Select && restored.as_ref().is_some_and(|d| d.sketch.entity(*e).is_some())).collect();
            // The tool ends, its in-progress clicks and picks with it (live sketch-undo-in-line-tool s7, mirror-undo-midway s21).
            ed.set_tool(Tool::Select);
            // A fillet's or chamfer's refusal, kept past the tool, goes (live sk28-fillet-line-circle s31).
            ed.message = ed.message.take().filter(|m| m != crate::sketch_mode::FILLET_REFUSED && m != crate::sketch_mode::CHAMFER_REFUSED);
            ed.selection = kept;
            ed.remeasure();
            ed.selected_constraints.clear();
            ed.dim_edit = None;
            ed.hover_constraint = None;
            self.dim_input = None;
            self.hold_hover_after_key(lit, cx);
            self.regen_sync(window, cx);
        }
        cx.notify();
    }

    fn dispatch_viewport_event(&mut self, vp: &Entity<Viewport>, ev: &ViewportEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Dragging a datum box (live psb/r-921).
        match ev {
            ViewportEvent::ToolDown { position, .. } if self.annotation_drag_start(*position, cx) => return,
            ViewportEvent::ToolDrag { position } if self.annotation_drag_move(*position, cx) => return,
            ViewportEvent::ToolUp { .. } if self.annotation_drag_end(cx) => return,
            // Dragging a selected plane's corner ring (plane_handles.rs).
            ViewportEvent::ToolDown { position, .. } if self.sketch.is_none() && self.plane_drag_start(*position, cx) => return,
            ViewportEvent::ToolDrag { position } if self.plane_drag_move(*position, window, cx) => return,
            ViewportEvent::ToolUp { .. } if self.plane_drag_end(window, cx) => return,
            _ => {}
        }
        if matches!(ev, ViewportEvent::CameraChanged) && !vp.read(cx).zoom_window {
            self.end_zoom_window_prompt(cx);
        }
        // The Repair panel's graphics follow the camera while synchronized (without re-rendering the studio).
        if matches!(ev, ViewportEvent::CameraChanged)
            && let Some(view) = self.repair_view.clone()
        {
            let (doc, tab, camera) = (self.doc.clone(), self.tab, vp.read(cx).camera);
            view.update(cx, |v, cx| v.update(&doc, tab, camera, cx));
        }
        // A view change moves a shown sketch's points under the resting pointer: what their reach lit is held to it
        // again (qa STALE-SKETCH-HOVER: a centre point's disc stayed after Shift+7; the GPU's pick there unchanged).
        if matches!(ev, ViewportEvent::CameraChanged)
            && self.sketch.is_none()
            && let Some((gpu, resolved)) = self.ui.shown_sketch_gpu_hover
            && self.shown_sketch_hover_id(gpu, cx) != resolved
        {
            self.apply_hover_pick(gpu, vp, window, cx);
        }
        if matches!(ev, ViewportEvent::CameraChanged) {
            self.split_sketches(cx);
            self.choose_value_inks_once_still(cx);
        }
        // Screen-sized geometry built here follows the zoom: resize it when
        // the scale changes, without re-rendering (perf; the manipulators'
        // glyphs are built by the renderer per frame).
        if matches!(ev, ViewportEvent::CameraChanged) && self.sketch.is_none() {
            let wpp = {
                let v = vp.read(cx);
                v.camera.world_per_pixel(v.size().y.max(1.0))
            };
            if (wpp - self.ui.sized_for_wpp).abs() > wpp * 1e-6 {
                self.ui.sized_for_wpp = wpp;
                if self.edit.is_some() {
                    self.refresh_scene(false, cx);
                    self.sync_manipulator(cx);
                }
            }
        }
        match ev {
            ViewportEvent::PointerMove { position, modifiers } => {
                if self.ui.pointer != Some(*position) {
                    self.ui.pointer_before = self.ui.pointer;
                }
                self.ui.pointer = Some(*position);
                if self.ui.hover_held_at.is_some_and(|h| h.distance(*position) > 0.5) {
                    self.ui.hover_held_at = None;
                    vp.update(cx, |v, _| v.say_hover_again());
                }
                if self.update_inference(modifiers.shift, window, cx) {
                    self.refresh_scene(false, cx);
                }
                self.select_other_pointer(*position, cx);
                // The GPU's pick stands while the pointer moves along or off a sketch line: held to the reach again.
                // (Not while a box is drawn: it lights nothing.)
                if self.sketch.is_none()
                    && !vp.read(cx).box_drag()
                    && let Some((gpu, resolved)) = self.ui.shown_sketch_gpu_hover
                    && self.shown_sketch_hover_id(gpu, cx) != resolved
                {
                    self.apply_hover_pick(gpu, vp, window, cx);
                } else if self.edit.is_some()
                    && self.ui.preview_before.is_some()
                    && !vp.read(cx).box_drag()
                    && let Some((gpu, _)) = self.ui.shown_sketch_gpu_hover
                {
                    // Under a preview the pick looks through it to the model before it: also where the GPU's pick
                    // stands (live hover-combined-1125 6-new-TFb: across the preview's side onto the face behind).
                    self.apply_hover_pick(gpu, vp, window, cx);
                } else if self.sketch.is_none() && !vp.read(cx).box_drag() && self.faces_only_field(cx) && self.rehover(cx) {
                    // Across an edge the GPU's pick can stand while the face at the pointer changes.
                    self.refresh_scene(false, cx);
                }
                // A plane's resize ring under the pointer: darker, nothing
                // pre-highlighted (live).
                if self.plane_ring_pointer(*position, cx) {
                    if self.ui.plane_ring_hover.is_some() {
                        self.ui.hover_pick = None;
                        self.update_hover(cx);
                    }
                    self.refresh_scene(false, cx);
                }
                // Near a hovered edge's midpoint the midpoint becomes (or
                // stops being) the target without a new pick (not while
                // Select other is open; in a sketch only with no tool or one that takes middles on).
                if self.sketch.as_ref().is_none_or(|s| s.tool == crate::sketch_mode::Tool::Select || behaviors::takes_edge_midpoints(s.tool)) && self.ui.select_other.is_none() && self.hover.is_some() && (self.ui.midpoint_armed.is_some() || self.ui.hover_pick.as_ref().is_some_and(|t| matches!(t.kind, PickKind::Edge | PickKind::SketchCurve) || (matches!(t.kind, PickKind::Vertex | PickKind::Origin) && self.sketch.as_ref().is_some_and(|s| s.tool == crate::sketch_mode::Tool::Dimension)))) && self.update_hover(cx) {
                    self.refresh_scene(false, cx);
                }
                // (The pick may stand while the kept edge goes out of reach: the viewport says it only once.)
                if self.follow_use_middle(cx)
                    && let Some((gpu, _)) = self.ui.sketch_gpu_hover
                {
                    self.sketch_hover(gpu, vp, window, cx);
                }
                // Hovering a manipulator arrow outlines it (Onshape).
                let on_manip = vp.read(cx).manipulator_index_at(*position).filter(|_| !self.manip_hover_silent(cx));
                if on_manip != self.ui.manip_hover {
                    self.ui.manip_hover = on_manip;
                    self.refresh_scene(false, cx);
                }
                // The section manipulator outlines the handle under the cursor.
                let sh = match self.current_manip(cx) {
                    Some(manipulators::Manip::Section(s)) => self.section_handle_at(&s, *position, cx),
                    _ => None,
                };
                let other = match self.current_manip(cx) {
                    Some(manipulators::Manip::Section(_)) if sh.is_none() => self.section_other_at(*position, cx),
                    _ => None,
                };
                if sh != self.ui.section_hover || other != self.ui.section_hover_other {
                    self.ui.section_hover = sh;
                    self.ui.section_hover_other = other;
                    self.refresh_scene(false, cx);
                }
                // The translate triad outlines the handle under the cursor.
                if let Some(t) = self.current_manip(cx).and_then(|m| m.triad()) {
                    let h = self.triad_handle_at(&t, *position, cx);
                    // Routing curve Multiple: a point's ring turns dark blue under the pointer.
                    let point = if t.multi && h.is_none() { self.routing_point_at(*position, cx) } else { None };
                    if h != self.ui.triad_hover || point != self.ui.routing_point_hover {
                        self.ui.triad_hover = h;
                        self.ui.routing_point_hover = point;
                        self.refresh_scene(false, cx);
                    }
                }
            }
            ViewportEvent::Click { position, .. } | ViewportEvent::ToolDown { position, .. } => {
                self.ui.pointer = Some(*position);
                self.ui.midpoint_band &= self.ui.measure_pinned;
                // Select other takes the click (its entry or closing).
                if self.ui.select_other.is_some() {
                    self.select_other_click(*position, cx);
                    return;
                }
                // A click elsewhere closes the S toolbar.
                if self.ui.mini_toolbar.take().is_some() | self.ui.selected_folder.take().is_some() | self.ui.fresh_folder.take().is_some() {
                    cx.notify();
                }
            }
            _ => {}
        }
        // The Create selection dialog takes the picks while it is open,
        // also in sketch mode.
        if let (ViewportEvent::Click { pick, .. }, true) = (ev, self.ui.create_selection.is_some()) {
            if let Some(t) = pick.and_then(|id| self.built.as_ref()?.picks.get(id).cloned()) {
                self.cs_pick(&t.reference, t.kind, cx);
            }
            return;
        }
        // Section view over a sketch: its picks, not the sketch's.
        if self.sketch.is_some() && self.ui.section_dialog.is_some() {
            if let ViewportEvent::Click { pick, .. } = ev
                && let Some(t) = self.section_field_pick(*pick, cx).and_then(|id| self.built.as_ref()?.picks.get(id).cloned())
            {
                self.section_pick(&t.reference, window, cx);
            }
            if !matches!(ev, ViewportEvent::Hover(_)) {
                return;
            }
        }
        // The Sketch plane field shown active takes a plane or a face, never the sketch's own entities (live
        // sh419-edit-plane-top-face s11: Front plane under the pointer).
        // (In sketch mode the left button comes as ToolDown / ToolUp: the release picks, the sketch sees none of it.)
        if self.sketch.is_some() && self.plane_field_shown(cx) && matches!(ev, ViewportEvent::Click { .. } | ViewportEvent::Hover(_) | ViewportEvent::ToolDown { .. } | ViewportEvent::ToolDrag { .. } | ViewportEvent::ToolUp { .. } | ViewportEvent::PointerMove { .. }) {
            let id = self.viewport.read(cx).pick_at_pointer_without(&|i| !self.built.as_ref().and_then(|b| b.picks.get(i)).is_some_and(|t| matches!(t.kind, PickKind::Plane | PickKind::Face))).flatten();
            // (Planes the sketch hides from the pick buffer: the nearest square on the pointer's ray.)
            let target = id.and_then(|i| self.built.as_ref()?.picks.get(i).cloned()).or_else(|| {
                let (o, d) = self.viewport.read(cx).ray(self.viewport.read(cx).pointer_position());
                self.plane_on_ray(o, d)
            });
            match ev {
                ViewportEvent::Hover(_) => {
                    let id = target.as_ref().and_then(|t| self.built.as_ref()?.picks.ids_for(&t.reference).first().copied());
                    self.apply_hover_pick(id, vp, window, cx);
                }
                ViewportEvent::Click { .. } | ViewportEvent::ToolUp { .. } => {
                    if let Some(t) = target {
                        self.pick(t, cx);
                    }
                }
                _ => {}
            }
            return;
        }
        if self.sketch.is_some() && self.ui.section_dialog.is_none() && self.sketch_viewport_event(vp, ev, window, cx) {
            return;
        }
        if self.sketch.is_none() && self.toggle_points_event(ev, cx) {
            return;
        }
        if self.sketch.is_none() && self.std_points_event(ev, window, cx) {
            return;
        }
        if self.sketch.is_none() && self.manipulator_event(ev, window, cx) {
            return;
        }
        match ev {
            // Picking under the pointer is off while Select other is open.
            ViewportEvent::Hover(_) if self.ui.select_other.is_some() => {}
            ViewportEvent::Hover(id) => self.apply_hover_pick(*id, vp, window, cx),
            // Shown dimensions: a click elsewhere hides them (Onshape).
            ViewportEvent::Click { .. } if self.ui.shown_dims.is_some() => {
                self.hide_dimensions(window, cx);
            }
            // An analysis tool's dialog takes the picks.
            ViewportEvent::Click { pick, .. } if self.ui.analysis_tool.is_some() && self.edit.is_none() => {
                if let Some(t) = pick.and_then(|id| self.built.as_ref()?.picks.get(id).cloned()) {
                    self.analysis_pick(&t.reference, cx);
                }
            }
            // The Datum dialog places the symbol on the clicked face.
            ViewportEvent::Click { position, .. } if self.ui.datum_edit.is_some() => {
                self.datum_pick(*position, cx);
            }
            // Mass properties' reference field takes a picked mate connector.
            ViewportEvent::Click { pick, .. } if self.show_mass && self.ui.mass_ref_active => {
                if let Some(t) = pick.and_then(|id| self.built.as_ref()?.picks.get(id).cloned()).filter(|t| t.kind == PickKind::Connector) {
                    self.ui.mass_reference = Some(t.reference);
                    cx.notify();
                }
            }
            // Section view dialog: picks fill its fields.
            ViewportEvent::Click { pick, .. } if self.ui.section_dialog.is_some() => {
                if let Some(t) = self.section_field_pick(*pick, cx).and_then(|id| self.built.as_ref()?.picks.get(id).cloned()) {
                    self.section_pick(&t.reference, window, cx);
                }
            }
            // Live2 hm1225-boxout-ps (two takes alike): as in a sketch.
            ViewportEvent::Click { .. } if std::mem::take(&mut self.ui.click_off) && self.edit.is_none() => {}
            ViewportEvent::Click { pick, position, modifiers } => {
                if self.ui.measure_pinned {
                    self.ui.measure_keyboard_left = true;
                }
                // What lights is what a click takes: the shown sketches' reach.
                let pick = self.shown_sketch_hover_id(*pick, cx);
                // A sketch hidden again since the frame picked from (a double-clicked face's, the first click of an
                // edge's double-click changed the selection) isn't taken (live ed465-dblclick-graphics s12: none selected).
                let pickable = self.sketches_pickable_now();
                let gone = |i: u32| {
                    self.sketch.is_none()
                        && self.built.as_ref().and_then(|b| b.picks.get(i)).is_some_and(|t| {
                            matches!(t.reference, Reference::SketchEntity { .. } | Reference::SketchRegion { .. } | Reference::SketchRegionEdge { .. } | Reference::SketchCurveEnd { .. })
                                && t.reference.depends_on().is_some_and(|f| !pickable.contains(&f) && self.display.sketches.iter().any(|s| s.hidden && s.feature == f))
                        })
                };
                let pick = match pick {
                    Some(i) if gone(i) => self.viewport.read(cx).pick_at_pointer_without(&gone).flatten(),
                    p => p,
                };
                // What the active field refuses gives way to the nearest it takes, as the hover shows; not the shown
                // Origin's corner (Merge scope refuses a part's vertex there: the Origin is clicked, not what lies past it).
                let origin_corner = |i: u32| self.edit.is_some() && self.built.as_ref().and_then(|b| b.picks.get(i)).is_some_and(|t| self.origin_under(t, *position, cx));
                let pick = match pick {
                    Some(i) if self.field_refuses(i, cx) && !origin_corner(i) => self.viewport.read(cx).pick_at_pointer_without(&|i| self.field_refuses(i, cx)).flatten(),
                    p => p,
                };
                let target = pick.and_then(|id| self.built.as_ref()?.picks.get(id).cloned());
                // Alt+click (or isolate without "Select transparent
                // geometry") picks through transparent parts.
                let target = match target {
                    Some(t) if matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex) => self.pick_through_transparent(t, *position, modifiers.alt, cx),
                    other => other,
                };
                let target = target.map(|t| if modifiers.alt { t } else { self.face_field_exact(t, *position, cx) });
                // A corner the field refuses gives way to the edge through it that the hover lit, on the Origin too (live2
                // hm1220-userflow1 s116-s120: Fillet in Bottom view, a click on each of three corners adds an edge).
                let corner_edge = target.as_ref().and_then(|t| self.edge_for_refused_corner(t, cx));
                let target = corner_edge.clone().or(target);
                // In a dialog a part's corner at the origin is the shown Origin's (live cs105-front-face s9: "Vertex of
                // Origin"; ut460-vertex s32: Merge scope takes nothing).
                let target = match target {
                    Some(t) if corner_edge.is_none() && self.edit.is_some() && self.origin_under(&t, *position, cx) => {
                        Some(scene_builder::PickTarget { reference: Reference::Origin, kind: PickKind::Origin, anchor: Some(glam::DVec3::ZERO) })
                    }
                    t => t,
                };
                // A click picks the hovered midpoint target (update_hover:
                // only once its edge is hovered, with a field that takes
                // points).
                let target = match &self.hover {
                    Some(r @ Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint }) if self.sketch.is_none() => {
                        Some(scene_builder::PickTarget { reference: r.clone(), kind: PickKind::Vertex, anchor: self.edge_midpoint(on) })
                    }
                    _ => target,
                };
                // A double click's second press after a curve the face's double click drew through the part: that curve
                // again (live ed465-dblclick-graphics s12: on then off; picked, it is drawn in place, behind the edge there).
                let target = match (&self.ui.last_click, &self.ui.dblclick_related) {
                    (Some((prev @ Reference::SketchEntity { sketch, .. }, t)), Some((lit, _)))
                        if lit.contains(sketch)
                            && target.as_ref().is_some_and(|x| x.reference != *prev)
                            && (self.ui.click_count >= 2 || self.viewport.read(cx).now().duration_since(*t) < Duration::from_millis(450)) =>
                    {
                        Some(scene_builder::PickTarget { reference: prev.clone(), kind: PickKind::SketchCurve, anchor: None })
                    }
                    _ => target,
                };
                let target = match target {
                    t if t.as_ref().is_none_or(|t| t.kind == PickKind::Face) => self.preview_region_under(*position, cx).or(t),
                    t => t,
                };
                let own = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
                // (A face the preview changed, not held, where it wasn't: the model before it's, as lit; live
                // df144-pick-twice s11, a Delete face's healed corner clicked takes the fillet face out.)
                let hidden = target.as_ref().is_some_and(|t| t.kind == PickKind::Face && !self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).selected_refs().contains(&t.reference)) && self.preview_hides(&t.reference, *position, cx));
                // (The preview's own edge clicked over a held face: that face comes out, live feat19-fillet-pick-flow s17, the
                // top face between its 12 mm rounds.)
                // (Or its own side face just past a held face's edge: that face, within the pick's reach, live hd579-extrude s23
                // by a New Extrude's 1 mm side; the end cap is its depth arrow's only over the face, not past its edge: live
                // hd579-extrude-field-measure s25, Part 2's back top edge under the cap.)
                let on_cap = || self.over_preview_end_cap(*position, cx) && self.before_held_face_under(*position, cx).is_some();
                let own_pick = target.as_ref().is_some_and(|t| matches!(t.kind, PickKind::Edge | PickKind::Face) && own.is_some_and(|f| behaviors::made_by(&t.reference, f))) && !on_cap();
                let target = match target {
                    Some(t) if !own.is_some_and(|f| behaviors::made_by(&t.reference, f)) && !hidden => Some(t),
                    t => hidden.then(|| self.before_held_face_under(*position, cx)).flatten().or_else(|| self.held_face_under(*position, cx)).or_else(|| self.before_vertex_under(*position, cx)).or_else(|| self.before_line_under(*position, cx)).or_else(|| own_pick.then(|| self.before_held_face_near(*position, cx)).flatten()).or_else(|| self.before_plane_under(*position, cx)).or_else(|| self.before_face_under(*position, false, cx)).or(t),
                };
                // (A sketch line the active field holds, in front of or nearer than the edge: it comes out, live ahc68-bnd-v s28.)
                let target = match target {
                    Some(t) if t.kind == PickKind::Edge => self.held_line_before_edge(*position, cx).or(Some(t)),
                    t => t,
                };
                // A double click's second press after its first took a selected sketch line out at its middle takes nothing,
                // neither the line again nor the face under it, and the line's sketch lights as a face's double click lights
                // it, drawn through the part (live2 dc574-dblmid-sel s28-s33: the row related, the line blue).
                let line_out = |prev: &Reference| {
                    matches!(prev, Reference::SketchEntity { .. })
                        && !self.selection.contains(prev)
                        && self.edge_midpoint(prev).and_then(|m| self.viewport.read(cx).project(m)).is_some_and(|m| behaviors::in_midpoint_window(m, *position, behaviors::MIDPOINT_WINDOW_PX))
                };
                if self.sketch.is_none() && self.ui.click_count >= 2 && self.ui.last_click.as_ref().is_some_and(|(prev, _)| line_out(prev)) {
                    self.ui.click_count = 0;
                    if let Some((Reference::SketchEntity { sketch, .. }, _)) = self.ui.last_click.take() {
                        self.ui.dblclick_related = Some((std::collections::HashSet::from([sketch]), self.selection.clone()));
                    }
                    self.refresh_scene(false, cx);
                    cx.notify();
                    return;
                }
                let (now, os_double) = (self.viewport.read(cx).now(), std::mem::take(&mut self.ui.click_count) >= 2);
                self.ui.clicked_still_hovered = target.as_ref().map(|t| t.reference.clone());
                let dbl = target.as_ref().is_some_and(|t| self.edit.is_none() && self.is_double_click(&t.reference, now, os_double));
                // A face double-clicked keeps its feature and sketch lit until an empty click (live2 11-17 sel-feel 2);
                // an edge double-clicked after it (select, deselect) leaves them lit (live ed465-dblclick-graphics s12).
                if !dbl && target.is_none() {
                    self.ui.dblclick_related = None;
                    self.ui.last_click = None;
                }
                let compared = crate::part_studio_hooks::compare_blend(&self.doc, cx).is_some().then(|| target.as_ref().map(|t| t.reference.clone()));
                match target {
                    // Live ("psui (10-27, interaction 5.x)"): Mass and section
                    // properties on its Part tab takes the whole part on a
                    // face / edge / vertex click (the part shaded amber, its
                    // row selected); the Face tab takes faces.
                    Some(t) if self.show_mass && !self.ui.mass_faces && self.edit.is_none() && !self.ui.mass_ref_active && matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex) && self.owning_body(&t.reference).is_some() => {
                        if let Some(b) = self.owning_body(&t.reference) {
                            self.pick_body(b, cx);
                        }
                    }
                    // A part face double-clicked ends with nothing selected, an edge selected with it too (live2 B574
                    // (a) / (b); B577: the first press leaves the edge, the second clears it); the face's feature and its
                    // sketch stay lit in the list (live 1957 (4), behaviours 4644); a face of a feature made from no
                    // sketch lights nothing (live sel27-dbl-face-fillet-sides: a fillet face). A vertex as a face (live
                    // dc577 (a) / (b): selected or not, nothing selected after, both rows lit). An edge as a face, but on
                    // its midpoint it lights nothing and puts out what a face lit (live2 edge-dbl-1211: 3 midpoints, 4 not).
                    // An edge's midpoint double-clicked: two clicks (on then off, a selected one off then on), and what a
                    // face's double click lit goes out (live dc574 (c) s21, (d) s30).
                    Some(t) if dbl && matches!(t.reference, Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. }) && !self.show_mass && self.sketch.is_none() => {
                        self.ui.dblclick_related = None;
                        self.pick(t, cx);
                    }
                    Some(t) if dbl && matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex) && !self.show_mass && self.sketch.is_none() => {
                        let made = self.creating_feature(&t.reference, cx);
                        let sketch = made.and_then(|f| self.studio(cx).and_then(|s| s.feature(f).and_then(|g| noshape_model::interaction::source_sketch(&s.features, g))));
                        // An edge's second press toggles it as a click (live2 B574 (c) / (d): on then off, a selected one off
                        // then on).
                        let edge = t.kind == PickKind::Edge;
                        let mid = edge && self.edge_midpoint(&t.reference).and_then(|m| self.viewport.read(cx).project(m)).is_some_and(|m| behaviors::at_edge_midpoint(m, *position));
                        if edge {
                            self.pick(t, cx);
                        } else {
                            self.selection.clear();
                        }
                        self.ui.dblclick_related = sketch.filter(|_| !mid).map(|sk| (made.into_iter().chain([sk]).collect(), self.selection.clone()));
                        self.refresh_scene(false, cx);
                        cx.notify();
                    }
                    // A vertex double-clicked ends deselected, selected before or not (live2 B577).
                    Some(t) if dbl && t.kind == PickKind::Vertex && !self.show_mass && self.sketch.is_none() => {
                        if self.selection.contains(&t.reference) {
                            self.pick(t, cx);
                        }
                    }
                    Some(t) => {
                        // Only planes picked here drag their rings, and only an Origin picked here measures (live).
                        if matches!(t.kind, PickKind::Plane | PickKind::Origin) && !self.ui.picked_in_graphics.contains(&t.reference) {
                            self.ui.picked_in_graphics.push(t.reference.clone());
                        }
                        self.pick(t, cx)
                    }
                    // Clicking empty space clears the selection, but never a
                    // dialog's chips (live qa5 pass 7: neither a feature
                    // dialog's fields nor Mass properties' "Parts to measure"
                    // or Measure's entities, which show the selection).
                    // Shift+click on empty space keeps it (live "nav2 selection" (3)). A vertex goes too (live2
                    // cm1216-vertex s30; ev1213-selected-vertex-empty-click-twice clicked on its Point readout's strip).
                    None if self.edit.is_none() && !self.show_mass && !self.ui.measure_pinned && !modifiers.shift => {
                        self.selection.clear();
                        self.selected_features.clear();
                        self.refresh_scene(false, cx);
                    }
                    None => {}
                }
                if self.edit.is_none() {
                    self.sm_follow_pick(cx);
                }
                // Compare: a part's entity clicked selects its feature's row in the panel, deselected with it (live
                // fc-1120 (10)).
                if let Some(r) = compared {
                    let made = r.filter(|r| self.selection.contains(r)).and_then(|r| self.creating_feature(&r, cx));
                    crate::part_studio_hooks::compare_select(&self.doc, made, cx);
                }
                // The readout's measurement starts with the click, not at the next frame (`ui_busy` then waits for it).
                if (self.edit.is_none() || self.sketch_model_readout()) && !self.model_picks().is_empty() {
                    let _ = self.selection_readout(cx);
                }
                cx.notify();
            }
            ViewportEvent::BoxSelect { modifiers, crossing, rect, .. } => {
                // Ctrl+drag deselects (Onshape). The box reaches behind what
                // is in front (box_select.rs).
                let ids = self.box_ids(*rect, *crossing, cx);
                self.box_select(&ids, *crossing, modifiers.control || modifiers.platform, cx);
            }
            ViewportEvent::ContextMenu { pick, position } => {
                // A datum symbol under the pointer has its own menu.
                if let Some(id) = self.ui.pointer.and_then(|p| self.annotation_at(p, cx)) {
                    self.open_annotation_menu(id, *position, window, cx);
                    return;
                }
                let target = pick.and_then(|id| self.built.as_ref()?.picks.get(id).cloned());
                // The pointer rested on an edge's midpoint: the menu is the point's (live 1954: a vertex's rows). A shown
                // sketch line's stays the line's, at its midpoint (live ctx-menus-1117 sketch2-line-graphics).
                let target = match (&self.hover, target) {
                    (Some(r @ Reference::Implicit { on, .. }), Some(t)) if **on == t.reference && !matches!(**on, Reference::SketchEntity { .. }) => {
                        Some(scene_builder::PickTarget { reference: r.clone(), kind: PickKind::Vertex, anchor: self.edge_midpoint(on) })
                    }
                    (_, t) => t,
                };
                // Under a dialog's preview, the shown sketch region as a click takes it (live
                // ev1213-extrude-region-picked-mod-click-it s31: the picked region's menu, Hide other sketches…).
                let target = match target {
                    t if t.as_ref().is_none_or(|t| t.kind == PickKind::Face) => {
                        let o = self.viewport.read(cx).origin();
                        let at = glam::DVec2::new(f64::from(f32::from(position.x - o.x)), f64::from(f32::from(position.y - o.y)));
                        self.preview_region_under(at, cx).or(t)
                    }
                    t => t,
                };
                // Empty space with a part's face, edge or vertex selected: the selection's menu (live cm375-empty-face-sel).
                let target = target.or_else(|| {
                    if self.edit.is_some() || self.sketch.is_some() {
                        return None;
                    }
                    // (A face, edge or vertex before a point: live cm1216-empty s40, a face and a midpoint give the face's rows.)
                    let r = self.selection.iter().rev().find(|r| matches!(r, Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_))).or(self.selection.last())?;
                    let kind = match r {
                        Reference::Face(_) => PickKind::Face,
                        Reference::Edge(_) => PickKind::Edge,
                        Reference::Vertex(_) | Reference::Implicit { .. } => PickKind::Vertex,
                        _ => return None,
                    };
                    Some(scene_builder::PickTarget { reference: r.clone(), kind, anchor: None })
                });
                self.open_context_menu(target, *position, window, cx);
            }
            _ => {}
        }
        let _ = window;
    }

    // ------------------------------------------------------------ editing

    /// A tool's shortcut. Live (ui 10-21 20:00): with a new dialog of the same
    /// tool already open it changes nothing; another open dialog is accepted and replaced.
    fn shortcut_feature(&mut self, type_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.as_ref().is_some_and(|e| e.is_new && e.dialog.read(cx).feature.type_id == type_id) {
            return;
        }
        self.start_feature(type_id, window, cx);
    }

    pub fn start_feature(&mut self, type_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        // A dialog needs the real model: on the cached display it opens once that is in.
        let ty = type_id.to_string();
        if self.defer_until_regenerated(Box::new(move |this, w, cx| this.start_feature(&ty, w, cx)), cx) {
            return;
        }
        // Live 10-27: the open tool's button or shortcut again leaves its
        // dialog as it is.
        if self.sketch.is_none() && self.edit.as_ref().is_some_and(|e| e.is_new && e.dialog.read(cx).feature.type_id == type_id) {
            return;
        }
        // Starting Extrude/Revolve from an open sketch finishes the sketch and
        // preselects all of its regions (Onshape behavior).
        // Live (sketch-used-ctrl-multiselect s84): Extrude… with sketch curves selected takes those curves, as a surface.
        let mut sketch_curves = false;
        // A new sketch with no plane yet goes, quietly: no canceled note, no undo step (live tm460-dialog-open s37,
        // Shift+E: Sketch 2 gone).
        let planeless = self.edit.as_ref().is_some_and(|e| e.is_new && e.dialog.read(cx).feature.type_id == "sketch" && e.dialog.read(cx).selection_empty("sketchPlane"));
        if planeless && type_id != "sketch" {
            self.cancel_edit(window, cx);
            self.canceled_edit = None;
            self.message = None;
        } else if self.sketch.is_some() && type_id != "sketch" {
            // (Revolve… too: live sketch-used-edge-menu-hide-revolve s19, a used edge right-clicked, Surface on the edge.)
            let curves = if matches!(type_id, "extrude" | "revolve") { self.selected_sketch_curves(cx) } else { Vec::new() };
            let regions = self.finish_sketch(window, cx);
            sketch_curves = !curves.is_empty();
            self.selection = if sketch_curves { curves } else { regions };
        } else if self.edit.is_some() {
            // Live (ui-parity new-extrude-then-other-tool): the open feature is kept as with ✓.
            self.accept_open_dialog(window, cx);
        }
        // Live 10-27 (SECTION-DIALOG-STACK): an open Section view dialog
        // closes as with ✓, the section staying on.
        self.end_section_dialog(true, window, cx);
        // A feature's dialog closes the Measure panel (live2 hover-dialog-1209: Fillet, Extrude).
        if type_id != "sketch" {
            self.ui.measure_pinned = false;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(studio) = self.studio(cx) else { return };
        let Some(mut feature) = studio.new_feature(type_id, &units) else { return };
        if let Some(t) = features::get(type_id) {
            self.ui.recent_tools.retain(|x| *x != t.id);
            self.ui.recent_tools.insert(0, t.id);
            self.ui.recent_tools.truncate(8);
        }
        let index = studio.rollback_index();
        let units = self.doc.read(cx).session.doc.settings.units;
        let defaults = feature.params.clone();
        self.apply_remembered(&mut feature, &units);
        self.ui.std_remembered = defaults.0.into_iter().filter(|(k, v)| feature.params.get(k) != Some(v)).collect();
        // Preselection fills the first compatible selection field (Onshape behavior).
        let mut preselected = false;
        if let Some(ty) = features::get(type_id) {
            // Features selected in the list preselect too (a selected
            // sketch fills Extrude's regions field, Onshape behavior).
            let filters: Vec<QueryFilter> = ty.params.iter().filter_map(|p| match p.kind {
                ParamKind::Query { filter, .. } => Some(filter),
                _ => None,
            }).collect();
            // Curves of a closed sketch still selected do too, a construction one as well (live sh419-construction-region
            // s27: Surface, "Sketch curves to extrude" focused).
            let curves_selected = !self.selection.is_empty()
                && self.selection.iter().all(|r| matches!(r, Reference::SketchEntity { sketch, entity } if self.display.sketches.iter().any(|s| s.feature == *sketch && s.curves.iter().any(|c| c.entity == *entity))));
            if (sketch_curves || (type_id == "extrude" && curves_selected)) && feature.params.is("bodyType", "SOLID") {
                feature.params.set("bodyType", ParamValue::Enum("SURFACE".into()));
            }
            let mut sel = self.selection.clone();
            // A sketch selected in the list isn't a new sketch's plane (live tx199-bold-stored s38: Sketch plane empty).
            sel.extend(self.feature_preselection(&filters).into_iter().filter(|r| type_id != "sketch" || !matches!(r, Reference::SketchRegion { .. })));
            // A Tag opening on Form takes none of it, the selection cleared (live tg219-presel-part: Part to add empty).
            // So does a Mate connector (live mc232-preselect s3: Origin entity empty and red, nothing selected).
            if type_id == "mateConnector" || (type_id == "tag" && feature.params.is("tagPurpose", "FORM")) {
                sel.clear();
                self.selection.clear();
            }
            preselected = !sel.is_empty();
            if !sel.is_empty() {
                // helixEditLogic (live L34): the tab follows the preselection.
                if type_id == "helix"
                    && let Some(t) = self.helix_type_for(&sel)
                {
                    feature.params.set("axisType", ParamValue::Enum(t.into()));
                }
                // Where std's editing logic runs, the preselection goes to its
                // hidden `initEntities` / `preselectedEntities`, which the logic sorts into the
                // fields (3D fit spline: Edges; Sheet metal model: the part).
                let std_init = noshape_model::custom::std_feature::has_editing_logic(type_id);
                let mut parts: Vec<Reference> = Vec::new();
                for b in sel.iter().filter(|r| !matches!(r, Reference::Body(_))).filter_map(|r| self.owning_body(r)).map(Reference::Body) {
                    if !parts.contains(&b) {
                        parts.push(b);
                    }
                }
                preselect(ty, &mut feature, &sel, &parts, self.built.as_ref(), &|r, f| self.face_fits(r, f) && self.body_type_fits(r, f), std_init);
                // A flat sketch's region preselected: the flat's Extrude (live q-flat-ops-1119).
                if type_id == "extrude"
                    && let Some(ctx) = self.context.as_ref()
                    && let Some(d) = noshape_model::regen::features::extrude::domain_logic(ctx, &feature.params)
                {
                    feature.params.set("domain", ParamValue::Enum(d.into()));
                }
                // Plane: the type follows the preselection (Onshape's cPlaneLogic).
                if type_id == "cPlane"
                    && let Some(ctx) = self.context.as_ref()
                {
                    noshape_model::regen::features::cplane::cplane_logic(ctx, &mut feature.params);
                }
            }
        }
        // Sketches picked as list rows stand for the whole sketch in the new dialog (EXTRUDE-SKETCH-ROW-CHIP).
        self.ui.row_sketches = self.selected_features.iter().copied().filter(|id| self.display.sketches.iter().any(|s| s.feature == *id)).collect();
        self.selection.clear();
        self.selected_features.clear();
        self.ui.select_other = None;
        self.ui.mini_toolbar = None;
        // A preselection is an edit: ✓ is enabled from the start, even with a field missing (live ui-parity
        // face-menu-revolve, delete-face-tool, replace-face-tool; a driven array's entries, cs62-preselect).
        fn picks(v: &ParamValue) -> bool {
            match v {
                ParamValue::Query(q) => !q.is_empty(),
                ParamValue::Array(items) => items.iter().any(|i| i.0.values().any(picks)),
                _ => false,
            }
        }
        let preselected = preselected && feature.params.0.values().any(picks);
        self.open_dialog(feature, index, true, window, cx);
        if preselected && let Some(e) = &self.edit {
            e.dialog.update(cx, |d, _| d.mark_dirty());
        }
    }

    pub fn edit_feature(&mut self, id: FeatureId, window: &mut Window, cx: &mut Context<Self>) {
        if self.defer_until_regenerated(Box::new(move |this, w, cx| this.edit_feature(id, w, cx)), cx) {
            return;
        }
        // An edit leaves the Variable table's cell (live vt469-rename-used s20: its users no longer lit).
        self.ui.pvar_cell = None;
        // Live (ui-parity new-variable-enter-then-dblclick-other): the open feature is kept as with ✓, an open sketch
        // too (var45-ps-use-edit s54: Extrude 1 double-clicked in Sketch 1).
        if self.sketch.as_ref().is_some_and(|s| s.feature != id) {
            self.finish_sketch(window, cx);
        }
        if self.edit.is_some() {
            self.accept_open_dialog(window, cx);
        }
        let Some(studio) = self.studio(cx) else { return };
        let Some(index) = studio.index_of(id) else { return };
        // Configured parameters show the active configuration's values.
        let feature = studio.configuration.for_editing(&studio.features[index], &self.config_values);
        if feature.feature_type().is_none() {
            self.message = Some((FeatureStatus::Error, format!("\"{}\" can't be edited: its feature type is not defined (was its Feature Studio deleted?)", feature.name)));
            cx.notify();
            return;
        }
        // Live: a slow model shows "Opening <feature>…" under the spinner.
        self.pending_opening(feature.name.clone(), cx);
        self.open_dialog(feature, index, false, window, cx);
    }

    /// Tabs a FeatureScript reference parameter can pick (files, other
    /// Part Studios with their parts) and the document name.
    fn set_reference_sources(&self, dialog: &Entity<FeatureDialog>, cx: &mut Context<Self>) {
        use noshape_model::regen::derived::DerivedProvider as _;
        let provider = self.doc.read(cx).derived_provider();
        let doc = self.doc.read(cx).session.doc.clone();
        let name = self.doc.read(cx).name();
        // Parts as the source names them now (qa5 DER9: a part renamed
        // "Block" there reads "Block" here too).
        let renamed = |id: &str, mut v: Vec<(noshape_model::BodyId, String)>| {
            if let Some(noshape_model::document::TabContent::PartStudio(ps)) = doc.tabs.iter().find(|t| t.id.to_string() == id).map(|t| &t.content) {
                for (b, n) in v.iter_mut() {
                    if let Some(name) = ps.part_properties.get(b).and_then(|p| p.name.clone()) {
                        *n = name;
                    }
                }
            }
            v
        };
        let sources = crate::fs_reference::sources(&doc, &self.tab.to_string(), |id| provider.context(id).map(|c| renamed(id, crate::fs_reference::parts_and_sketches(&c))).unwrap_or_default());
        let studios: Vec<TabId> = doc.tabs.iter().filter(|t| t.id != self.tab && matches!(t.content, noshape_model::document::TabContent::PartStudio(_))).map(|t| t.id).collect();
        let wants_pictures = matches!(dialog.read(cx).ty.id, "importDerived" | "frame") || dialog.read(cx).ty.params.iter().any(|s| matches!(s.kind, noshape_model::params::ParamKind::Reference { kind: noshape_model::params::ReferenceKind::PartStudio }));
        let (path, except, gpu_for_dialog) = (self.doc.read(cx).session.path.clone(), self.tab.to_string(), self.gpu.clone());
        dialog.update(cx, |d, cx| {
            d.ref_sources = sources;
            d.ref_document_name = name;
            d.ref_document_path = Some(path);
            d.ref_except = except;
            d.ref_gpu = Some(gpu_for_dialog);
            cx.notify();
        });
        // The Form's library forms' pictures (live f-3), in the background.
        if dialog.read(cx).ty.id == "sheetMetalFormed" {
            let (gpu, dialog) = (self.gpu.clone(), dialog.downgrade());
            cx.spawn(async move |_, cx| {
                let pictures = cx.background_spawn(crate::fs_reference::render_library_thumbnails(gpu)).await;
                let _ = dialog.update(cx, |d, cx| {
                    d.ref_thumbs.extend(pictures);
                    cx.notify();
                });
            })
            .detach();
        }
        // Pictures of the other Part Studios and their parts, in the background.
        if wants_pictures && !studios.is_empty() {
            let (gpu, dialog) = (self.gpu.clone(), dialog.downgrade());
            cx.spawn(async move |_, cx| {
                let pictures = cx.background_spawn(crate::fs_reference::render_thumbnails(gpu, doc, studios, |t| t.to_string())).await;
                let _ = dialog.update(cx, |d, cx| {
                    d.ref_thumbs.extend(pictures);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// The name and content of a file picked with Import…; a bubble says why one can't be read.
    pub(super) fn read_import(&mut self, file: &std::path::Path, cx: &mut Context<Self>) -> Option<(String, Vec<u8>)> {
        let name = file.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        match std::fs::read(file) {
            Ok(bytes) => Some((name, bytes)),
            Err(e) => {
                self.flash(FeatureStatus::Error, format!("Could not read {name}: {e}"), cx);
                None
            }
        }
    }

    /// A reference parameter's "Import…": the file becomes a tab (Onshape
    /// uploads it into the document) and the parameter points at it.
    fn import_reference_file(&mut self, param: String, file: std::path::PathBuf, cx: &mut Context<Self>) {
        let Some((name, bytes)) = self.read_import(&file, cx) else { return };
        let tab = noshape_model::file_tab::FileTab::new(&name, &bytes, noshape_model::file_tab::now());
        let mut added = None;
        self.doc.update(cx, |d, cx| d.edit_document(&format!("Import {name}"), cx, |d| added = Some(noshape_ops::import::add_file_tab(d, tab, None, None))));
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        self.set_reference_sources(&dialog, cx);
        if let Some(id) = added {
            dialog.update(cx, |d, cx| d.set_value(&param, noshape_model::params::ParamValue::Text(id.to_string()), cx));
        }
    }

    fn open_dialog(&mut self, feature: Feature, index: usize, is_new: bool, window: &mut Window, cx: &mut Context<Self>) {
        let feature_id = feature.id;
        self.ui.sub_dialog = None;
        // The edited row shows as being edited, not selected.
        self.selected_features.clear();
        let units = self.doc.read(cx).session.doc.settings.units;
        let labeler = self.labeler(cx);
        let is_derived = feature.type_id == "importDerived";
        let read_only = self.doc.read(cx).session.viewing.is_some();
        let dialog = cx.new(|cx| {
            let mut d = FeatureDialog::new(feature, units, labeler, cx);
            d.read_only = read_only;
            if is_new {
                d.release_prefilled_single_pick();
            } else {
                d.focus_for_edit();
            }
            d
        });
        if is_derived {
            let provider = self.doc.read(cx).derived_provider();
            let doc = self.doc.read(cx).session.doc.clone();
            let me = self.tab.to_string();
            let sources: Vec<crate::feature_dialog::DerivedSource> = crate::derived::DocStudios::sources(&doc)
                .into_iter()
                .filter(|(id, _)| *id != me)
                .map(|(id, _)| {
                    use noshape_model::regen::derived::DerivedProvider as _;
                    // Parts and sketches (a sketch alone can be derived, live "psb (10-26 a)" D3).
                    let parts = provider.context(&id).map(|c| crate::fs_reference::parts_and_sketches(&c)).unwrap_or_default();
                    crate::feature_dialog::DerivedSource { tab: id, parts }
                })
                .collect();
            dialog.update(cx, |d, _| d.derived_sources = sources);
        }
        // Derived's Part Studio field names its studio from these too (qa5
        // DOC3: a pasted part opened with the empty "Select Part Studio…").
        // The Form's Form Part Studio too (its library's pictures), and Frame's Select sketch (the other studios'
        // sketches, FRAME-PROFILE-OTHER-STUDIO).
        if is_derived || matches!(dialog.read(cx).ty.id, "sheetMetalFormed" | "frame") || dialog.read(cx).ty.params.iter().any(|s| matches!(s.kind, noshape_model::params::ParamKind::Reference { .. })) {
            self.set_reference_sources(&dialog, cx);
        }
        let sub = cx.subscribe_in(&dialog, window, |this: &mut Self, emitter, ev: &DialogEvent, window, cx| match ev {
            DialogEvent::Changed => {
                if let Some(e) = &mut this.edit
                    && e.dialog.update(cx, |d, _| d.take_no_undo_step())
                {
                    e.history.absorb = true;
                }
                // What the editing logic changes at once belongs to the same step.
                let connector_before = this.edit.as_ref().map(|e| e.dialog.read(cx).feature.clone()).filter(|f| f.type_id == "mateConnector");
                this.auto_operation(window, cx);
                let retyped = this.edit.as_ref().is_some_and(|e| e.dialog.update(cx, |d, _| std::mem::take(&mut d.applied_typed)));
                let stepped = this.edit.as_ref().map(|e| e.history.undo.len());
                this.draft_checkpoint(cx);
                // Live mc-undo2-1207: a Mate connector pick its editing logic completes is two undo steps.
                if let Some(before) = connector_before
                    && let Some(e) = &mut this.edit
                    && e.history.undo.len() > stepped.unwrap_or(usize::MAX)
                    && e.dialog.read(cx).feature.params != before.params
                {
                    e.history.double_last_step();
                }
                if retyped
                    && let Some(e) = &mut this.edit
                    && stepped == Some(e.history.undo.len())
                {
                    let f = e.dialog.read(cx).feature.clone();
                    e.history.step_unchanged(&f);
                }
                this.schedule_regen(window, cx);
                this.refresh_scene(false, cx);
            }
            DialogEvent::Accept { repeat } => this.accept_edit(*repeat, window, cx),
            DialogEvent::EditSubFeature(sub) => this.open_sub_editor(*sub, window, cx),
            DialogEvent::EditHealthyMoment(pick) => {
                let feature = emitter.read(cx).feature.id;
                this.edit_healthy_moment(feature, pick.clone(), cx);
            }
            // Live (behaviours "psui (10-27, PANEL-BLEED)"): an analysis panel
            // opened over the dialog closes on the first Esc, the dialog on
            // the second.
            DialogEvent::Cancel => {
                if !this.close_analysis_tool(cx) {
                    this.cancel_edit(window, cx);
                }
            }
            DialogEvent::QueryFocused => {
                // Live (mirror-face-create-selection): clicking another field closes Create selection.
                let active = emitter.read(cx).active_query.clone();
                if this.ui.create_selection.as_ref().is_some_and(|c| matches!(&c.target, create_selection::CsTarget::Field(f) if active.as_ref() != Some(f))) {
                    this.close_create_selection(cx);
                }
                this.refresh_scene(false, cx)
            }
            // Live (psb 10-19 h): Tab past the dialog's last control goes to
            // the navbar; Shift+Tab before its first one to <body> (here the
            // Part Studio itself, so shortcuts keep working).
            DialogEvent::LeaveFocus { forward } => {
                // Only Tab past the dialog's end leaves Esc dead (live dialogs-1118 batch 3); the keyboard back on the
                // page after a field's menu item or Shift+Tab, Esc cancels (qa dialog-query-rclick-clear-all,
                // fillet-chip-clear-missing: one Esc closes the dialog).
                if *forward && let Some(e) = &this.edit {
                    e.dialog.update(cx, |d, _| d.tabbed_out = true);
                }
                if *forward {
                    window.dispatch_action(Box::new(crate::actions::FocusNavbar), cx);
                } else {
                    window.focus(&this.focus, cx);
                }
            }
            // Live ev1213-extrude-face-picked-tab-twice s9, ev1214-hole-tab-walk-after-point-pick s29: from the page
            // (<body>) the first Tab lands on the bottom-right Mass properties button, the next leaves it, one more enters
            // the dialog.
            DialogEvent::TabFromPage => {
                let stops = this.eval_stops(cx);
                if let Some(last) = stops.last() {
                    window.focus(last, cx);
                }
            }
            DialogEvent::CreateSelection(field) => this.open_create_selection_for_field(field.clone(), cx),
            DialogEvent::CreateVariable(v) => this.create_variable_from_field(v, cx),
            DialogEvent::ImportReference { param, file } => this.import_reference_file(param.clone(), file.clone(), cx),
            // Create version…: this document's dialog, or another document opened in its window.
            DialogEvent::CreateVersion(None) => crate::part_studio_hooks::create_version(this.doc.clone(), window, cx),
            DialogEvent::CreateVersion(Some(path)) => {
                this.open_linked_document(path.clone(), cx);
            }
            DialogEvent::PreviewOpacity(v) => {
                this.ui.preview_opacity = *v;
                this.schedule_preview_before(window, cx);
                let d = this.display.clone();
                this.apply_display(d, window, cx);
            }
            DialogEvent::ConfigureParam(param) => this.configure_dialog_param(param, true, cx),
            DialogEvent::UnconfigureParam(param) => this.configure_dialog_param(param, false, cx),
            // Hovering a selection row lights its entity yellow-green (Onshape).
            DialogEvent::HoverRef(r) => {
                if this.ui.query_hover != *r {
                    this.ui.query_hover = r.clone();
                    this.refresh_scene(false, cx);
                }
            }
        });
        // Variables for evaluated-value hints; "Final" only when later
        // features exist (Onshape).
        // Only variables that exist where this feature evaluates (Onshape),
        // configuration variables included.
        let vars = self.scope_variables(Some(index), cx);
        let later = self.studio(cx).is_some_and(|s| !is_new && index + 1 < s.features.len());
        // A reference whose creating feature is gone (deleted or suppressed) is missing: a red "Missing Edge" chip with
        // Clear missing references (live 1993 (c); retaken fillet-chip-clear-missing e4ff71a8). So is one the last
        // regeneration couldn't resolve, its edge consumed by a feature dragged above (live workflow 33, qa
        // FEAT-MISSING-REF-CHIP: "Missing Edge of Extrude 1").
        // (Only when the feature failed: a warning's lost selection keeps its plain label, greyed. One a later feature
        // makes stays grey italic: live 1990 5.15.)
        let later_refs: Arc<dyn Fn(&Reference) -> bool + Send + Sync> = match self.studio(cx).filter(|_| !is_new) {
            Some(s) => {
                Arc::new(later_reference(s, index))
            }
            None => Arc::new(|_: &Reference| false),
        };
        let order: std::collections::HashMap<FeatureId, usize> = self.studio(cx).map(|s| s.features.iter().enumerate().map(|(i, f)| (f.id, i)).collect()).unwrap_or_default();
        let feature_order: Arc<dyn Fn(FeatureId) -> Option<usize> + Send + Sync> = Arc::new(move |f| order.get(&f).copied());
        let mut unresolved: Vec<Reference> = self.display.feature_state(feature_id).filter(|s| s.status == FeatureStatus::Error).map(|s| s.missing_refs.clone()).unwrap_or_default();
        unresolved.retain(|r| !later_refs(r));
        let missing: Arc<dyn Fn(&Reference) -> bool + Send + Sync> = match self.studio(cx) {
            Some(s) => {
                let gone = noshape_ops::studio::missing_reference(&self.doc.read(cx).session.doc, s);
                unresolved.retain(|r| !gone(r));
                let unresolved = unresolved.clone();
                Arc::new(move |r: &Reference| unresolved.contains(r) || gone(r))
            }
            None => {
                let unresolved = unresolved.clone();
                Arc::new(move |r: &Reference| unresolved.contains(r))
            }
        };
        let (configured, configurable_inputs) = self.configured_of(feature_id, cx);
        let row_regions: std::collections::HashMap<FeatureId, Vec<Reference>> = self.display.sketches.iter().map(|s| (s.feature, sketch_row_regions(s))).collect();
        let vertex_sets: std::collections::HashMap<FeatureId, Vec<Reference>> = self.display.sketches.iter().map(|s| (s.feature, sketch_points(s))).collect();
        let studio_view = cx.entity().downgrade();
        let row_sketches = std::mem::take(&mut self.ui.row_sketches);
        // Options ticked in an earlier, cancelled sketch dialog don't carry over.
        self.sketch_pending_options = None;
        dialog.update(cx, |d, cx| {
            if d.feature.type_id == "sketch" {
                d.extra = Some(Self::sketch_dialog_extra(studio_view));
            }
            d.missing = missing;
            d.unresolved = unresolved;
            d.later = later_refs;
            d.feature_order = feature_order;
            d.configured = configured;
            d.configurable_inputs = configurable_inputs;
            let row_regions_open = row_regions.clone();
            d.sketch_row_regions = Arc::new(move |id| row_regions.get(&id).cloned().unwrap_or_default());
            // A reopened feature holding all of a sketch's vertices shows
            // them as "Vertices of Sketch N", as picked from its row.
            let picked = d.selected_refs();
            let grouped = noshape_model::features::solid::GROUPED_SKETCHES_PARAM;
            d.grouped_sketches = if d.ty.params.iter().any(|s| s.id == grouped) {
                // A Hole records which sketches were picked whole; points clicked one by one stay single chips.
                d.feature.params.text(grouped).split_whitespace().filter_map(|t| t.parse().ok()).map(FeatureId).collect()
            } else {
                vertex_sets.iter().filter(|(_, v)| v.len() >= 2 && v.iter().all(|r| picked.contains(r))).map(|(id, _)| *id).collect()
            };
            d.sketch_vertices = Arc::new(move |id| vertex_sets.get(&id).cloned().unwrap_or_default());
            // A reopened feature shows the sketches picked from their rows as "Faces of Sketch N"; regions clicked one by
            // one keep a chip each, all of them too (live fo77r). Features not recording them group a whole sketch.
            d.whole_sketches = if is_new {
                if !row_sketches.is_empty() {
                    keep_grouped_sketches(d, &row_sketches);
                }
                row_sketches
            } else {
                let mut picked_regions: std::collections::HashMap<FeatureId, usize> = std::collections::HashMap::new();
                for r in &picked {
                    if let Reference::SketchRegion { sketch, .. } = r
                        && row_regions_open.get(sketch).is_some_and(|row| row.contains(r))
                    {
                        *picked_regions.entry(*sketch).or_default() += 1;
                    }
                }
                let records = d.ty.params.iter().any(|s| s.id == grouped);
                let kept: Vec<FeatureId> = if records { d.feature.params.text(grouped).split_whitespace().filter_map(|t| t.parse().ok()).map(FeatureId).collect() } else { Vec::new() };
                let mut whole: std::collections::HashSet<FeatureId> = picked_regions.into_iter().filter(|(id, n)| (if records { kept.contains(id) } else { *n >= 2 }) && row_regions_open.get(id).map(Vec::len) == Some(*n)).map(|(id, _)| id).collect();
                // A deleted sketch picked from its row stays whole: its regions read as one "Missing Faces" chip (live2
                // ev1214-probe-missing-sketch-chips: two circles or one alike).
                whole.extend(kept.iter().copied().filter(|id| !row_regions_open.contains_key(id) && picked.iter().any(|r| matches!(r, Reference::SketchRegion { sketch, .. } if sketch == id))));
                whole
            };
            d.width = crate::part_studio_hooks::feature_dialog_width(&d.feature.type_id).map(|w| px(w as f32));
            d.variables = vars;
            d.final_available = later;
            window.focus(&d.focus_handle(cx), cx);
            d.focus_first_field(window, cx);
        });
        self.ui.edit_sketches = if is_new {
            Vec::new()
        } else {
            let mut ids: Vec<FeatureId> = dialog.read(cx).selected_refs().iter().filter_map(|r| match r {
                Reference::SketchRegion { sketch, .. } | Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => Some(*sketch),
                _ => None,
            }).collect();
            ids.sort();
            ids.dedup();
            ids
        };
        self.ui.edit_hidden.clear();
        let history = DraftHistory::new(&dialog.read(cx).feature);
        self.ui.orient_pending = self.ui.orient_on_edit && dialog.read(cx).feature.type_id == "sketch";
        self.ui.preview_opacity = crate::feature_dialog::PREVIEW_REST;
        // Paused regeneration previews nothing (live 10-27).
        self.ui.preview_tone = self.ui.regen_paused.is_none() && matches!(dialog.read(cx).feature.type_id.as_str(), "extrude" | "revolve" | "sweep" | "loft");
        drop_off_thread((self.ui.preview_before.take(), self.ui.before_context.take()), cx);
        // A new feature's first change runs std's editing logic with an
        // empty old definition; an edited one starts from its values.
        self.ui.std_edit_old = (!is_new).then(|| dialog.read(cx).feature.params.clone());
        self.ui.std_logic_first = (is_new && noshape_model::custom::std_feature::has_editing_logic(&dialog.read(cx).feature.type_id)).then_some(false);
        let doc_undo_at_open = self.doc.read(cx).session.undo_tops().0;
        let tag_part_at_open = (!is_new).then(|| dialog.read(cx).feature.params.0.get(TAG_PART).cloned()).flatten();
        let stored = (!is_new).then(|| self.stored_feature(dialog.read(cx).feature.id, cx)).flatten();
        self.edit = Some(EditSession { dialog, index, is_new, _sub: sub, history, doc_undo_at_open, tag_part_at_open, stored, sketch_reached: false });
        // Live ("Panels vs feature dialogs"): opening a feature dialog closes
        // the tool panels (Mass and section properties, Named views) for good;
        // Isolate stays, under the dialog.
        if self.show_mass {
            self.set_show_mass(false, cx);
        }
        self.named_views = None;
        self.auto_operation(window, cx);
        // The defaults the editing logic fills in on opening aren't a step (live: Undo off).
        if let Some(e) = &mut self.edit {
            e.history = DraftHistory::new(&e.dialog.read(cx).feature);
        }
        self.schedule_regen(window, cx);
        self.schedule_preview_before(window, cx);
        cx.notify();
    }

    /// Accepts the open feature dialog or sketch, if any (a document-level
    /// panel such as Workspace units takes its place).
    pub fn accept_open_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A Create variable popup left open commits first, its variable above the feature (live2 (ww): a feature row
        // double-clicked after Extrude's ✓ did nothing).
        if let Some(d) = self.edit.as_ref().map(|e| e.dialog.clone())
            && let Some(v) = d.update(cx, |d, cx| d.take_create_variable(window, cx))
        {
            self.create_variable_from_field(&v, cx);
        }
        if self.edit.is_some() {
            self.accept_edit(false, window, cx);
        }
        // One that can't be submitted yet (nothing picked) has nothing to keep.
        if self.edit.is_some() {
            self.cancel_edit(window, cx);
        }
    }

    fn accept_edit(&mut self, repeat: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.end_sketch_solve(window, cx);
        // Live (ui (10-26 c), VAR-INVALID): a value of the wrong type keeps
        // the dialog open; nothing is created. Nor does one out of range (live errors-1123: Hole depth 0).
        if self.edit.as_ref().is_some_and(|e| { let d = e.dialog.read(cx); d.value_error(cx).is_some() || d.range_error().is_some() }) {
            return;
        }
        // Live (EMPTY-COMMIT): nor does one that isn't dirty yet (a new Extrude with nothing picked).
        if self.sketch.is_none() && self.edit.as_ref().is_some_and(|e| { let d = e.dialog.read(cx); !d.can_submit() || d.accept_refused() }) {
            return;
        }
        // A Remove or Intersect whose tool misses every part commits, its note gone (live feat19-followup-1129: the block,
        // Hole through all and blind; remove-ok-1127 had kept the dialog open).
        self.close_create_selection_of_dialog(cx);
        // Onshape (live): a feature with an error can be committed (Enter;
        // the ✓ button is disabled); the model falls back to the state
        // before it and the row shows the error.
        if let Some(ed) = &self.sketch {
            ed.save_options_if_changed();
        }
        // A Transform still pending applies (live tf203-origin-coincident: the dragged line stored moved).
        if self.sketch.as_ref().is_some_and(|ed| ed.tool == crate::sketch_mode::Tool::Transform) {
            let _ = self.with_sketch(cx, |ed, d| ed.apply_pattern(d));
        }
        // The sketch's selected entities stay selected after ✓, as its entities (live used22-box-window and -crossing),
        // but not the Transform tool's (live sk39-transform-free-rect s41: leaving Transform always deselects).
        // What was picked beside them stays too (live ev1213-face-sketch-no-tool-select-model-edge s20: a part's edge).
        let mut kept: Vec<Reference> = Vec::new();
        if let Some(ed) = self.sketch.as_ref().filter(|ed| ed.tool != crate::sketch_mode::Tool::Transform) {
            kept.extend(ed.selection.iter().map(|e| Reference::SketchEntity { sketch: ed.feature, entity: e.0 }));
            kept.extend(ed.model_selection.iter().cloned());
            if !kept.is_empty() {
                let beside: Vec<Reference> = self.selection.iter().filter(|r| !kept.contains(r)).cloned().collect();
                kept.extend(beside);
            }
        }
        let text_area = self.sketch_text_area(cx);
        let was_sketch = self.sketch.is_some();
        let hidden_here = self.sketch_hidden_here();
        self.leave_sketch(cx);
        if !kept.is_empty() {
            self.ui.closed_text_area = text_area.map(|a| (kept.clone(), a));
            self.selection = kept;
        }
        self.end_sketch_orient();
        let logic = self.take_edit_logic(window, cx);
        let Some(e) = self.edit.take() else { return };
        self.ui.std_logic_first = None;
        self.ui.sub_dialog = None;
        self.clear_context_note();
        self.ui.configure_note = None;
        // Nothing stays selected after a feature is accepted (Onshape).
        self.selected_features.clear();
        self.ui.query_hover = None;
        // Nothing under the still pointer lights until it moves (live workflows-1123 03 steps 12-14).
        if let Some(p) = self.ui.pointer.filter(|_| self.viewport.read(cx).pointer_inside()) {
            self.ui.hover_held_at = Some(p);
            (self.hover, self.ui.hover_pick, self.ui.hover_raw, self.ui.midpoint_armed) = (None, None, None, None);
        }
        self.sync_manipulator(cx);
        let mut feature = e.dialog.read(cx).feature.clone();
        // Hidden or shown in its own dialog it stays so (live2 sketch-used-edge-menu-hide-revolve s19,
        // hm1231-hideopen-show s85).
        feature.hidden = hidden_here || self.studio(cx).and_then(|s| s.feature(feature.id)).is_some_and(|f| f.hidden);
        // An edited Variable renamed with "Update all references" ticked: `#old` becomes `#new` everywhere (live skasm
        // variables-1125 (1)).
        let renamed = e.dialog.read(cx).var_rename.clone().filter(|(old, on)| *on && old.trim() != feature.params.text("name").trim()).map(|(old, _)| (old, feature.params.text("name").to_string()));
        let type_id = feature.type_id.clone();
        let name = feature.name.clone();
        let (index, is_new) = (e.index, e.is_new);
        let touched = !is_new && !e.history.undo.is_empty();
        let units = self.doc.read(cx).session.doc.settings.units;
        self.remember_values(&feature, &units);
        let config_values = self.config_values.clone();
        let (accepted, undo_before) = (feature.clone(), manipulators::undo_mark(&self.doc.read(cx).session));
        self.doc.update(cx, |doc, cx| {
            let desc = if is_new { noshape_ops::studio::insert_description(&name) } else { noshape_ops::studio::edit_description(&name) };
            // A sketch closed with ✓ is an undo step even with no change (live behaviours: "Closing a sketch with OK and
            // no change still enables undo"; tm460-sketch-edit).
            // So is an edit the dialog changed anything in, though changed back (live2 ev1212 pattern edits: count 3→5→3,
            // a flip twice, Symmetric on then off); a retyped stored text is no change, nor is ✓ or Escape alone.
            let undo = if was_sketch || touched { noshape_ops::session::Undo::EvenUnchanged } else { noshape_ops::session::Undo::Yes };
            doc.session.keep_drafted_visibility(self.tab);
            doc.edit_studio_as(self.tab, &desc, undo, cx, |ps| {
                if is_new {
                    noshape_ops::studio::insert_feature(ps, feature, index);
                } else {
                    if let Some((old, new)) = &renamed {
                        noshape_model::variable_table::rename_refs(ps, old.trim().trim_start_matches('#'), new.trim().trim_start_matches('#'));
                    }
                    noshape_ops::studio::edit_feature(ps, index, feature, &config_values);
                }
            });
        });
        self.keep_late_change(e.dialog.entity_id(), accepted, config_values, undo_before, logic, cx);
        // The feature may be the first on a context's geometry (its regeneration can reuse the dialog's preview).
        self.note_new_contexts(cx);
        window.focus(&self.focus, cx);
        if repeat {
            self.start_feature(&type_id, window, cx);
        }
        cx.notify();
    }

    fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_create_selection_of_dialog(cx);
        // A field configured while the dialog was open goes with it (live2 config.json: the dialog must be committed; Esc
        // takes the configured column away again): the Configure / Unconfigure steps since the dialog opened are undone.
        // (Not in Configure features mode: its dialog has only ✕, and each click there configures for good, as the
        // assembly's mate dialog in its mode, live behaviours 1295.)
        if let Some(at_open) = self.edit.as_ref().filter(|e| !e.dialog.read(cx).configure_mode).map(|e| e.doc_undo_at_open) {
            let configure_step = |s: &str| [noshape_ops::config::CONFIGURE_PARAMETER, noshape_ops::config::UNCONFIGURE_PARAMETER].iter().any(|n| s.ends_with(n));
            for _ in 0..32 {
                let d = self.doc.read(cx);
                if d.session.undo_tops().0 == at_open || !d.can_undo() || !d.session.last_redone().is_some_and(configure_step) {
                    break;
                }
                self.doc.update(cx, |d, cx| d.undo(cx));
            }
        }
        // Live Onshape: cancelling a sketch shows "Sketch N has been
        // canceled. Restore" (sketch/68); Restore reopens the draft. Not for
        // an existing sketch left unchanged: nothing is lost (live ui-parity
        // edit-earlier-feature-final), nor for one only solved anew as it opened, its variable changed since (live2
        // hm1223-userflow6 s312).
        let changed = self.edit.as_ref().is_some_and(|e| e.is_new || e.history.restored || e.history.opened != e.dialog.read(cx).feature);
        if self.sketch.is_some()
            && changed
            && let Some(e) = &self.edit
        {
            let feature = e.dialog.read(cx).feature.clone();
            let text = format!("{} has been canceled.", feature.name);
            self.canceled_edit = Some((feature, e.is_new, text.clone()));
            // Live vw395-orient-normal: still there at 28 s, gone at 31; Escape leaves it.
            self.flash_for(FeatureStatus::Info, text, Duration::from_secs(30), cx);
            self.ui.flashed = None;
        }
        self.leave_sketch(cx);
        self.end_sketch_orient();
        self.ui.query_hover = None;
        self.ui.sub_dialog = None;
        self.clear_context_note();
        if let Some(n) = self.ui.configure_note.take()
            && self.message.as_ref().is_some_and(|(_, m)| *m == n)
        {
            self.message = None;
        }
        if let Some(history) = self.edit.take().map(|e| e.history) {
            // Planes hidden in the sketch go with it (live hm1229-var-insketch-cancel).
            self.doc.update(cx, |d, _| d.session.drop_drafted_visibility(self.tab));
            // What was undone in the dialog can't be redone after it; each such edit leaves a step that changes nothing
            // (live hm1229-var-undocancel).
            if history.doc_edited {
                self.doc.update(cx, |d, cx| {
                    d.session.forget_redo_of_tab(self.tab);
                    for _ in history.doc_undone.iter().filter(|s| s.shown.is_none()) {
                        let _ = d.session.commit_step(&[self.tab], "Cancel");
                    }
                    cx.notify();
                });
            }
            // The dialog's own background work goes with it: nothing it delivers late is applied, and std's editing
            // logic doesn't start a held preview (user P1 11-05: the spinner kept on after Esc).
            self.drop_std_edit_run();
            self.ui.std_logic_first = None;
            self.ui.std_edit_old = None;
            self.ui.std_remembered.clear();
            self.ui.std_edit_run_old = None;
            self.ui.preview_task = None;
            self.ui.preview_cancel.abort();
            self.ui.preview_tool_task = None;
            self.ui.preview_tool_cancel.abort();
            drop_off_thread(self.ui.preview_tool.take(), cx);
            self.sync_manipulator(cx);
            window.focus(&self.focus, cx);
            if !self.restore_last_done(window, cx) {
                self.schedule_regen(window, cx);
            }
            cx.notify();
        }
    }

    /// A cancelled dialog: the last finished result of the committed
    /// document, at once (user P1: the spinner went on until the cancelled
    /// preview's regeneration stopped). The running regenerations are aborted
    /// and their late results dropped (`regen_seq`): the preview's, and an
    /// earlier one still running when the dialog opened. That earlier edit's
    /// document then regenerates afresh behind the shown result. False with
    /// no finished result yet, or while regeneration is paused.
    fn restore_last_done(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(b) = self.last_done.clone() else { return false };
        if self.ui.regen_paused.is_some() {
            return false;
        }
        let current = self.effective_studio(cx).map(|(studio, upto)| {
            let config = self.current_config(&studio);
            (studio, upto, config)
        });
        self.regen_seq += 1;
        self.regen_runs.abort_all();
        self.regen_task = None;
        self.pending = None;
        self.pending_timer = None;
        self.context = b.context;
        // Closing a dialog: the committed model's scene is built off the UI thread.
        self.apply_display_async(b.display, window, cx);
        // Whether the document changed since that result: a deep compare of the studios (~8 % of a dialog's open and
        // close on the UI thread, cf-straight-spline) done in the background; a regeneration follows if it did and
        // nothing newer started meanwhile.
        let (seq, shown) = (self.regen_seq, b.studio.clone());
        let same = cx.background_spawn(async move { current.is_some_and(|(studio, upto, config)| upto == b.upto && config == b.config && studio == *shown) });
        self.ui.restore_check = Some(cx.spawn_in(window, async move |this, cx| {
            let same = same.await;
            let _ = this.update_in(cx, |this: &mut Self, window, cx| {
                this.ui.restore_check = None;
                if !same && this.regen_seq == seq {
                    this.schedule_regen(window, cx);
                }
            });
        }));
        true
    }

    /// How long the timed message has left: a notice with a link stays its time from the last input too.
    fn notice_left(&self, cx: &App) -> Option<Duration> {
        let (until, stays) = self.ui.message_until?;
        let until = match (stays, self.doc.read(cx).notice_input) {
            (Some(s), Some(t)) => until.max(t + s),
            _ => until,
        };
        Some(until.saturating_duration_since(cx.background_executor().now()))
    }

    /// Restore link of the "has been canceled" toast: reopen the draft.
    fn restore_canceled_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((feature, is_new, _)) = self.canceled_edit.take() else { return };
        self.message = None;
        if self.edit.is_some() {
            self.cancel_edit(window, cx);
            self.message = None;
            self.canceled_edit = None;
        }
        let Some(studio) = self.studio(cx) else { return };
        let index = if is_new { studio.rollback_index() } else {
            match studio.index_of(feature.id) {
                Some(i) => i,
                None => return,
            }
        };
        self.open_dialog(feature, index, is_new, window, cx);
        if let Some(e) = &mut self.edit {
            e.history.restored = true;
        }
        cx.notify();
    }

    fn delete_features(&mut self, ids: Vec<FeatureId>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        let desc = self.studio(cx).map(|s| noshape_ops::studio::delete_description(s, &ids)).unwrap_or_else(|| noshape_ops::studio::delete_description(&Default::default(), &ids));
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, &desc, cx, |ps| noshape_ops::studio::delete_features(ps, &ids));
        });
        self.selected_features.clear();
    }

    /// A change that took features away (Undo of Paste sketch) drops what was selected on them (live
    /// cp47-copy-paste-sketch s19: the pasted lines' selection goes with the undo). An open dialog's or sketch's own feature
    /// may not be in the studio yet, so its picks stay.
    fn drop_gone_selection(&mut self, cx: &mut Context<Self>) {
        if self.edit.is_some() || self.sketch.is_some() {
            return;
        }
        let Some(ids) = self.studio(cx).map(|s| s.features.iter().map(|f| f.id).collect::<std::collections::HashSet<_>>()) else { return };
        let gone = |f: FeatureId| !ids.contains(&f);
        let before = (self.selection.len(), self.selected_features.len());
        self.selection.retain(|r| !r.depends_on().is_some_and(gone));
        self.selected_features.retain(|f| !gone(*f));
        if before != (self.selection.len(), self.selected_features.len()) {
            cx.notify();
        }
    }

    /// Suppress or unsuppress, deselecting the rows (live fl-suppress-two-selected s4, s11; fl-folder-suppress-folder s10).
    /// Suppress keeps other sketches' entities; Unsuppress keeps the selected geometry (live used22-break-open s68,
    /// used22-box-failed s59-s60: Sketch 3's 4 lines stay selected).
    pub(super) fn set_suppressed(&mut self, ids: Vec<FeatureId>, suppressed: bool, cx: &mut Context<Self>) {
        let desc = self.studio(cx).map(|s| noshape_ops::studio::suppress_description(s, &ids, suppressed)).unwrap_or_default();
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, &desc, cx, |ps| noshape_ops::studio::set_suppressed(ps, &ids, suppressed));
        });
        if suppressed {
            self.selection.retain(|r| matches!(r, Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } if !ids.contains(sketch)));
        }
        self.selected_features.clear();
        self.ui.selected_folder = None;
        self.ui.fresh_folder = None;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Feature-list autoscroll while a row or the rollback bar is dragged
    /// (live "psb (10-24 k)"): the speed for the pointer's height, kept while
    /// the pointer rests; one frame loop scrolls until the drag ends or the
    /// pointer leaves the edge zones, stopping at the list's ends.
    fn list_autoscroll(&mut self, y: Pixels, list: Bounds<Pixels>, cx: &mut Context<Self>) {
        self.ui.list_autoscroll = behaviors::list_autoscroll_speed(f32::from(y), f32::from(list.top()), f32::from(list.bottom()));
        if self.ui.list_autoscroll == 0.0 || self.ui.list_autoscrolling {
            return;
        }
        self.ui.list_autoscrolling = true;
        cx.spawn(async move |this, cx| {
            let mut last = std::time::Instant::now();
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let now = std::time::Instant::now();
                let dt = (now - last).as_secs_f32();
                last = now;
                let go = this.update(cx, |this, cx| {
                    let v = this.ui.list_autoscroll;
                    if v == 0.0 || !cx.has_active_drag() {
                        this.ui.list_autoscroll = 0.0;
                        this.ui.list_autoscrolling = false;
                        return false;
                    }
                    let s = &this.ui.list_scroll;
                    let mut o = s.offset();
                    let max = f32::from(s.max_offset().y).max(0.0);
                    let y = (f32::from(o.y) - v * dt).clamp(-max, 0.0);
                    if y != f32::from(o.y) {
                        o.y = px(y);
                        s.set_offset(o);
                        cx.notify();
                    }
                    true
                });
                if !matches!(go, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// A feature row's hover fill beyond gpui's own hover: under its open context menu, and under a dragged rollback
    /// bar (live cov-1120 R8: gpui's hover sleeps during a drag).
    fn row_hover_filled(&self, id: noshape_model::reference::FeatureId, cx: &App) -> bool {
        self.ui.list_menu == Some(id) || (cx.has_active_drag() && self.ui.rollback_drop_row == Some(id))
    }

    /// The rollback bar released at `index`: the roll happens now, one undo step (live hist25-rb-held-mid); with a
    /// dialog open nothing rolls (live hist25-rb-dialog-open).
    fn drop_rollback(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.ui.rollback_held.set(false);
        if self.edit.is_some() {
            return;
        }
        self.set_rollback(index, cx);
    }

    fn set_rollback(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.ui.rollback_folder_top = None;
        // A selected folder the bar leaves wholly below it is deselected (live2 ev1212-fl-folder-rollback-above-folder-undo-redo
        // s15); one the bar goes into stays (live fl-folder-rollback-into-folder s11).
        if let (Some(folder), Some(at)) = (self.ui.selected_folder, index)
            && self.studio(cx).is_some_and(|s| {
                let ids = s.folder_features(folder);
                !ids.is_empty() && ids.iter().all(|id| s.index_of(*id).is_some_and(|i| i >= at))
            })
        {
            self.ui.selected_folder = None;
        }
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, noshape_ops::studio::ROLLBACK_DESCRIPTION, cx, |ps| noshape_ops::studio::set_rollback(ps, index));
        });
    }

    // ------------------------------------------------------------ actions

    fn view(&mut self, v: StandardView, cx: &mut Context<Self>) {
        self.push_camera_history(cx);
        self.viewport.update(cx, |vp, cx| vp.animate_to_view(v, cx));
    }

    fn on_delete(&mut self, _: &DeleteSelection, window: &mut Window, cx: &mut Context<Self>) {
        if self.sketch.is_some() {
            self.sketch_delete(window, cx);
            return;
        }
        if self.edit.is_some() {
            return;
        }
        let ids = std::mem::take(&mut self.selected_features);
        if !ids.is_empty() {
            self.delete_features(ids, cx);
            return;
        }
        // Live (behaviours "Delete key", ui 10-22 a): selected parts open the
        // Delete part dialog with them prefilled; selected faces or edges
        // delete the features that made them, at once (Ctrl+Z restores).
        if self.selection.iter().any(|r| matches!(r, Reference::Body(_))) {
            self.selection.retain(|r| matches!(r, Reference::Body(_)));
            self.start_feature("deleteBodies", window, cx);
            return;
        }
        let mut creators: Vec<FeatureId> = Vec::new();
        for r in self.selection.iter().filter(|r| matches!(r, Reference::Face(_) | Reference::Edge(_))) {
            if let Some(f) = self.creating_feature(r, cx).filter(|f| !creators.contains(f)) {
                creators.push(f);
            }
        }
        if !creators.is_empty() {
            self.selection.clear();
            self.delete_features(creators, cx);
            self.refresh_scene(false, cx);
            cx.notify();
        }
    }

    fn on_clear_selection(&mut self, _: &ClearSelection, _: &mut Window, cx: &mut Context<Self>) {
        // With a dialog open, Space belongs to the focused control (it
        // toggles a checkbox, Onshape); the selection lives in the fields.
        if let Some(d) = self.edit.as_ref().filter(|_| self.sketch.is_none()).map(|e| e.dialog.clone()) {
            // The keyboard out of the dialog, it clears the active field, which takes the keyboard back (live
            // sel27-clear-in-dialog s10: an edge picked, an empty click, Space).
            if d.read(cx).keyboard_left && !d.read(cx).active_refs().is_empty() {
                self.clear_selection_from_menu(cx);
                d.update(cx, |d, _| d.keyboard_left = false);
                return;
            }
            cx.propagate();
            return;
        }
        self.selection.clear();
        self.selected_features.clear();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    fn view_normal(&mut self, cx: &mut Context<Self>) {
        // Onshape: normal to the first selected planar face / plane / sketch
        // entity; in a sketch with nothing usable selected, normal to the
        // sketch plane. Only outside a sketch does the hovered entity count
        // (otherwise N in a Top sketch could turn to whatever plane happened
        // to be under the cursor, leaving the sketch plane edge-on).
        // A face also gives its centre: live centres the view on it (nav-feel-1122 key-n).
        let frame_of = |this: &Self, r: &Reference| -> Option<(noshape_model::display::PlaneFrame, Option<glam::DVec3>)> {
            match r {
                Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => this.display.planes.iter().find(|p| &p.reference == r).map(|p| (p.frame, None)),
                Reference::SketchRegion { sketch, .. } | Reference::SketchEntity { sketch, .. } => this.display.sketches.iter().find(|s| s.feature == *sketch).map(|s| (s.frame, None)),
                Reference::Face(n) => this.context.as_ref()?.bodies.iter().find_map(|b| {
                    let fi = *b.find_faces(n).first()?;
                    let face = b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi).ok()?;
                    // A cylinder's face looks down its axis (live appearance-maker-plate-r8-face offers View normal to).
                    let (origin, normal, x) = match face.face_plane().ok()? {
                        Some(pl) => (pl.origin, pl.unit_normal(), pl.unit_x()),
                        None => match face.face_surface().ok()? {
                            noshape_kernel::Surface::Cylinder { origin, axis, x_dir, .. } => (origin, axis.normalize(), x_dir.normalize()),
                            _ => return None,
                        },
                    };
                    Some((noshape_model::display::PlaneFrame { origin, x, y: normal.cross(x), normal }, face.centroid().ok()))
                }),
                _ => None,
            }
        };
        let frame = self
            .selection
            .iter()
            .find_map(|r| frame_of(self, r))
            .or_else(|| {
                // A sketch on a face: centred on the face's box (live maker-*, sketch-used-*: N pans the target to the
                // middle of the face's outline, x 30.045 on a spline face 60.09 mm wide).
                let plane = self.edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.query("sketchPlane").first().cloned());
                let centre = match plane {
                    Some(Reference::Face(n)) => self.context.as_ref().and_then(|c| {
                        c.bodies.iter().find_map(|b| b.shape.sub_shape(noshape_kernel::ShapeType::Face, *b.find_faces(&n).first()?).ok()?.bounding_box(true).ok())
                    }),
                    _ => None,
                };
                // On a plane, centred on the sketch's own outline, parts aside (live pi176-int-* s52: a line from x -9.95
                // to 30.06 at z 10 -> target (10.053, 0, 10); qa NORMAL-TO-RECENTRE, 129 takes).
                let centre = centre.map(|b| b.center()).or_else(|| self.sketch_outline_centre(cx));
                self.sketch.as_ref().map(|s| (s.frame, centre))
            })
            .or_else(|| self.hover.as_ref().and_then(|r| frame_of(self, r)));
        if let Some((f, centre)) = frame {
            self.push_camera_history(cx);
            let cur = self.viewport.read(cx).camera.forward();
            let fwd = noshape_scene::camera_ops::normal_forward(cur, f.normal);
            self.viewport.update(cx, |vp, cx| vp.animate_to_direction_centred(fwd, f.y, centre, cx));
        }
    }

    /// A face reference's surface.
    fn face_surface(&self, r: &Reference) -> Option<noshape_kernel::Surface> {
        let Reference::Face(n) = r else { return None };
        self.context.as_ref()?.bodies.iter().find_map(|b| b.find_faces(n).first().and_then(|fi| b.shape.sub_shape(noshape_kernel::ShapeType::Face, *fi).ok()).and_then(|f| f.face_surface().ok()))
    }

    /// Whether a face reference lies on a cylinder (live's face menu offers View normal to and Section view… there).
    pub(super) fn cylinder_face(&self, r: &Reference) -> bool {
        matches!(self.face_surface(r), Some(noshape_kernel::Surface::Cylinder { .. }))
    }

    /// Whether a face's menu offers Section view… through its axis: a cylinder, or a cone not a Chamfer's (live
    /// msr391-loft-noguides: a Loft's cone has it, without View normal to; msr391-cone: a Chamfer's has neither).
    pub(super) fn axial_section_face(&self, r: &Reference, cx: &App) -> bool {
        match self.face_surface(r) {
            Some(noshape_kernel::Surface::Cylinder { .. }) => true,
            Some(noshape_kernel::Surface::Cone { .. }) => {
                let Reference::Face(n) = r else { return false };
                !n.creator().and_then(|id| self.studio(cx)?.feature(id)).is_some_and(|f| f.type_id == "chamfer")
            }
            _ => false,
        }
    }

    /// "View normal to section plane" (live ui-com/03: the face menu while
    /// a section view is on): normal to the first section plane.
    pub(super) fn view_normal_to_section(&mut self, cx: &mut Context<Self>) {
        let Some(pl) = self.ui.section.first() else { return };
        let n = if pl.flipped { -pl.normal } else { pl.normal };
        let up = n.any_orthonormal_vector();
        self.push_camera_history(cx);
        let cur = self.viewport.read(cx).camera.forward();
        let fwd = noshape_scene::camera_ops::normal_forward(cur, n);
        self.viewport.update(cx, |vp, cx| vp.animate_to_direction(fwd, up, cx));
    }

    // ------------------------------------------------------------ render pieces

    /// Live's toolbar fit (client `Toolbar` component, woolsthorpe
    /// @14754280; docs/handoff/theme-layout.md "Toolbar collapse"): the
    /// longest run of tool sets from the left that fits stays expanded, every
    /// later one collapses into one split tool (no priorities, no
    /// hysteresis). Widths are Onshape's CSS, not ours, so the breakpoints
    /// are live's: a tool 34 px (32 + 1 px margins), a split tool 52, the
    /// "Sketch" label tool 85, 4 px per tool set (separator + margins); a
    /// collapsed set 56 (38 for a single tool); Undo / Redo 70, "Search
    /// tools…" 173, 7 px at the end; room = the window minus the 40 px rail
    /// column. Returns the index in `order` from which sets collapse, and from
    /// which they are left out.
    fn toolbar_collapse_from(order: &[usize], removed: &[String], custom: usize, linked: bool, add_split: bool, search_hidden: bool, viewport_w: f32) -> (usize, usize) {
        let is_removed = |id: &str| removed.iter().any(|r| r == id);
        let (gap, split) = (noshape_ui::toolbar_set_gap(), 34. + crate::ui::tool_caret_w());
        let widths: Vec<(f32, f32)> = order
            .iter()
            .map(|&gi| {
                if gi == ADD_CUSTOM_SET {
                    // ⊞ is a split tool once custom features are added to it.
                    let w = if is_removed(ADD_CUSTOM[0]) { 0. } else if add_split { gap + split } else { gap + 34. } + if custom > 0 { gap + split } else { 0. } + if linked && noshape_ui::floating() { gap + split } else { 0. };
                    return (w, w);
                }
                let items: Vec<Vec<&str>> = TOOLBAR[gi].iter().map(|it| it.iter().copied().filter(|id| !is_removed(id)).collect::<Vec<_>>()).filter(|v| !v.is_empty()).collect();
                if items.is_empty() {
                    return (0., 0.);
                }
                let expanded = gap + items.iter().map(|it| if it[0] == "sketch" { 85. } else if it.len() > 1 { split } else { 34. }).sum::<f32>();
                let tools: usize = items.iter().map(Vec::len).sum();
                // The first set never collapses (the new look counts it so).
                let shut = if gi == 0 && noshape_ui::floating() { expanded } else { gap + if tools > 1 { split } else { 34. } };
                (expanded, shut)
            })
            .collect();
        let fixed = 70. + if search_hidden { 0. } else { crate::ui::search_tools_w() } + 7.;
        let room = noshape_ui::toolbar_room(viewport_w);
        let collapse_from = (0..=widths.len())
            .rev()
            .find(|&k| fixed + widths[..k].iter().map(|w| w.0).sum::<f32>() + widths[k..].iter().map(|w| w.1).sum::<f32>() <= room)
            .unwrap_or(0);
        (collapse_from, noshape_ui::toolbar_sets(fixed, widths.iter().map(|w| w.1), room))
    }

    fn render_toolbar(&mut self, viewport_w: f32, cx: &mut Context<Self>) -> AnyElement {
        // Live (navigation/301): a version replaces the toolbar with its
        // view-only bar.
        if let Some(version) = self.doc.read(cx).session.viewing_version() {
            return self.render_version_bar(format!("Versions are view only. Viewing {version}."), None, cx);
        }
        // A history change: "History changes are view only. Viewing …" with Restore to Main (live history-feel-1117).
        if let Some(change) = self.doc.read(cx).session.viewing_change() {
            return self.render_version_bar(format!("History changes are view only. Viewing {change}"), Some(change), cx);
        }
        // Live 10-27: paused regeneration leaves only Undo / Redo, with the
        // banner centred over the bar.
        if self.ui.regen_paused.is_some() {
            return crate::ui::toolbar()
                .id("part-studio-toolbar")
                .w_full()
                .relative()
                .child(h_flex().flex_none().joined().gap(noshape_ui::between(2.)).child(self.toolbar_undo_redo(cx)))
                .child(div().absolute().top_0().left_0().right_0().flex().justify_center().when(noshape_ui::floating(), |d| d.bottom_0().items_center()).child(self.render_paused_banner(cx)))
                .into_any_element();
        }
        // Onshape toolbar (§3.2): undo/redo first, 2 px group separators,
        // "Search tools…" at the right end.
        // Live: "Search tools…" follows the last tool (it is not pinned to
        // the right edge).
        // Tool sets collapse from the right as the window narrows
        // (`toolbar_collapse_from`); narrower still, the last are left out (Classic clips them).
        let mut bar = h_flex().debug_selector(|| "tb-tools".into()).h_full().flex_none().relative().joined().gap(noshape_ui::between(2.)).child(self.toolbar_undo_redo(cx)).child(crate::ui::tool_separator());
        let customizing = self.ui.tb_custom.is_some();
        let hidden = self.ui.toolbar.hide_search;
        // Customize toolbar… edits a draft: the toolbar shows it.
        let (order, removed) = match &self.ui.tb_custom {
            Some(c) => (c.order.clone(), c.removed.clone()),
            None => (crate::toolbar_customize::full_order(&self.ui.toolbar.group_order, TOOLSETS), self.ui.toolbar.removed.clone()),
        };
        let is_removed = |id: &str| removed.iter().any(|r| r == id);
        // Compiled already, else none yet (the background compile redraws when done).
        let custom = self.doc.read(cx).custom_features_if_compiled().map(|s| s.feature_types()).unwrap_or_default();
        let mut linked = self.linked_custom_tools(cx);
        let (collapse_from, left_out_from) = if customizing { (usize::MAX, usize::MAX) } else { Self::toolbar_collapse_from(&order, &removed, custom.len(), linked.is_some(), !self.ui.toolbar.custom_features.is_empty(), hidden, viewport_w) };
        fn field(v: &mut PartStudioView) -> Option<&mut crate::toolbar_customize::Customize> {
            v.ui.tb_custom.as_mut()
        }
        let mut first = true;
        let mut custom_shown = false;
        for (pos, gi) in order.into_iter().enumerate() {
            if pos >= left_out_from {
                custom_shown = true;
                break;
            }
            let collapsed = pos >= collapse_from;
            // ⊞ "Add custom features" is a set of its own (live 341); the
            // document's custom features follow it, after a separator (live
            // part-studio/495: ⊞ at x 1637, the {cube} ▾ at 1675).
            if gi == ADD_CUSTOM_SET {
                if !is_removed(ADD_CUSTOM[0]) {
                    let btn = self.add_custom_features_button(cx);
                    let el = if customizing {
                        let t = crate::toolbar_customize::tool(btn, &ADD_CUSTOM, crate::assets::icon_path("add-custom-features"), cx);
                        crate::toolbar_customize::toolset(gi, t, true, field, cx)
                    } else {
                        btn
                    };
                    bar = bar.child(crate::ui::tool_separator()).child(el);
                    first = false;
                }
                // Live's toolbar: Linked custom features in this Part Studio, then Custom features in this workspace.
                if let Some(linked) = linked.take() {
                    bar = bar.child(crate::ui::tool_separator()).child(linked);
                }
                if !custom.is_empty() {
                    bar = bar.child(crate::ui::tool_separator()).child(self.custom_tools(custom.clone(), cx));
                }
                custom_shown = true;
                continue;
            }
            let group = TOOLBAR[gi];
            if collapsed && gi > 0 {
                let items = collapsed_group(gi);
                let live: Vec<&'static str> = items.iter().copied().filter(|id| !is_removed(id)).collect();
                let Some(rep) = live.first().and_then(|id| features::get(id)) else { continue };
                let key = COLLAPSED_KEY[gi];
                let face = self.ui.toolbar_faces.get(key).and_then(|id| features::get(id)).unwrap_or(rep);
                if !first {
                    bar = bar.child(crate::ui::tool_separator());
                }
                bar = bar.child(self.tool_button(face, items, key, cx));
                first = false;
                continue;
            }
            let mut buttons: Vec<AnyElement> = Vec::new();
            for items in group.iter() {
                let Some(primary) = items.iter().find(|id| !is_removed(id)).and_then(|id| features::get(id)) else { continue };
                // Onshape: the tool last picked from a dropdown becomes the
                // group's face for the rest of the session.
                let key = items[0];
                let face = self.ui.toolbar_faces.get(key).and_then(|id| features::get(id)).unwrap_or(primary);
                let btn = self.tool_button(face, items, key, cx);
                // Customize: the tool drags with its whole dropdown (live 345).
                buttons.push(if customizing { crate::toolbar_customize::tool(btn, items, feature_icon(face.id), cx) } else { btn });
            }
            if buttons.is_empty() {
                continue;
            }
            if !first {
                bar = bar.child(crate::ui::tool_separator());
            }
            first = false;
            bar = if customizing {
                bar.child(crate::toolbar_customize::toolset(gi, h_flex().joined().gap(noshape_ui::between(2.)).children(buttons), true, field, cx))
            } else {
                bar.children(buttons)
            };
        }
        // ⊞ removed: the custom features still end the toolbar.
        if !custom_shown {
            if let Some(linked) = linked.take() {
                bar = bar.child(crate::ui::tool_separator()).child(linked);
            }
            if !custom.is_empty() {
                bar = bar.child(crate::ui::tool_separator()).child(self.custom_tools(custom, cx));
            }
        }
        let view = cx.entity();
        crate::ui::toolbar()
            .id("part-studio-toolbar")
            // The slice's width, not the tools': they are clipped (and the
            // fit measures this row).
            .w_full()
            .min_w_0()
            .relative()
            // Right-click the toolbar (live 331z): Customize toolbar… · Hide /
            // Show "Search tools".
            .os_context_menu(move |m, _, _| {
                let (v1, v2) = (view.clone(), view.clone());
                m.list_no_icons()
                    .item(crate::os_menu::OsMenuItem::new("Customize toolbar…").on_click(move |_, window, cx| v1.update(cx, |this, cx| this.start_toolbar_customize(window, cx))))
                    .item(crate::os_menu::OsMenuItem::new(if hidden { "Show \"Search tools\"" } else { "Hide \"Search tools\"" }).on_click(move |_, _, cx| {
                        v2.update(cx, |this, cx| {
                            this.ui.toolbar.hide_search = !this.ui.toolbar.hide_search;
                            this.ui.toolbar.save();
                            cx.notify();
                        })
                    }))
            })
            .child(h_flex().debug_selector(|| "tb-tools-room".into()).h_full().flex_initial().min_w_0().overflow_hidden().child(bar))
            .when(!hidden, |d| {
                d.children(crate::ui::search_tools_line()).child(
                    crate::ui::search_tools_toggle("tb-search", self.palette.is_some())
                        .debug_selector(|| "tb-search".into())
                        .flex_none()
                        .relative()
                        .ml(crate::ui::search_tools_margin())
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_palette(window, cx))),
                )
            })
            .children(self.render_configure_banner(cx))
            .into_any_element()
    }

    /// Configure features mode (live psb 10-21 g): the toolbar greys out
    /// under a white veil and a yellow bar centred over it reads "Select
    /// sketches or features to configure" (with a feature open: "Select
    /// parameters to configure") with [Done].
    fn render_configure_banner(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.ui.configure_pick.is_none() {
            return Vec::new();
        }
        let text = if self.edit.is_some() { "Select parameters to configure" } else { "Select sketches or features to configure" };
        let veil = div().id("cfg-mode-veil").absolute().top_0().left_0().size_full().bg(noshape_ui::role::surface_veil()).occlude();
        let done = div()
            .id("cfg-mode-done")
            .h(noshape_ui::text_line(22.))
            .w(noshape_ui::text_width(52.))
            .flex()
            .items_center()
            .justify_center()
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .rounded(noshape_ui::corner(3.5))
            .cursor_pointer()
            .text_size(noshape_ui::text_step(13.))
            .text_color(noshape_ui::role::text_primary())
            .map(|d| noshape_ui::pane_push(d, true))
            .child("Done")
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                // Done leaves the mode and closes the feature dialog.
                this.ui.configure_pick = None;
                this.cancel_edit(window, cx);
                cx.notify();
            }));
        let bar = h_flex()
            .h(noshape_ui::md(28.))
            .w(noshape_ui::text_width(352.))
            .pt(noshape_ui::spaced(3.))
            .pr(noshape_ui::spaced(3.))
            .pl(noshape_ui::spaced(10.))
            .bg(noshape_ui::role::border_editing())
            .text_size(noshape_ui::text_step(13.))
            .text_color(noshape_ui::role::text_primary())
            .map(noshape_ui::page_banner)
            .child(div().flex_1().child(text))
            .child(done);
        vec![veil.into_any_element(), div().absolute().top_0().left_0().size_full().flex().justify_center().child(bar).into_any_element()]
    }

    fn start_toolbar_customize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (order, removed) = (self.ui.toolbar.group_order.clone(), self.ui.toolbar.removed.clone());
        self.ui.tb_custom = Some(crate::toolbar_customize::Customize::new(TOOLSETS, &order, &removed, window, cx));
        cx.notify();
    }

    /// Customize toolbar's "Tools" panel, under the toolbar at the left.
    fn render_toolbar_customize_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        static TOOLS: std::sync::OnceLock<Vec<crate::toolbar_customize::PanelTool>> = std::sync::OnceLock::new();
        let tools = TOOLS.get_or_init(|| {
            let mut out: Vec<crate::toolbar_customize::PanelTool> = Vec::new();
            for group in TOOLBAR {
                for items in group.iter() {
                    for id in items.iter() {
                        let Some(t) = features::get(id) else { continue };
                        out.push(crate::toolbar_customize::PanelTool { ids: std::slice::from_ref(id), label: t.name.into(), icon: feature_icon(id) });
                    }
                }
            }
            out.push(crate::toolbar_customize::PanelTool { ids: &ADD_CUSTOM, label: "Add custom features".into(), icon: crate::assets::icon_path("add-custom-features") });
            out
        });
        let panel = crate::toolbar_customize::panel(
            self,
            tools,
            |v: &mut Self| v.ui.tb_custom.as_mut(),
            |v: &mut Self, saved, cx| {
                if let Some((order, removed)) = saved {
                    v.ui.toolbar.group_order = order;
                    v.ui.toolbar.removed = removed;
                    v.ui.toolbar.save();
                }
                v.ui.tb_custom = None;
                cx.notify();
            },
            window,
            cx,
        )?;
        // Live (dom): x 40 (the studio's left edge), 10 px under the toolbar
        // (the sleds hang there).
        Some(div().absolute().top(px(crate::ui::toolbar_h() + 10.)).left_0().child(panel).into_any_element())
    }

    fn tool_button(&mut self, ty: &'static FeatureType, group: &'static [&'static str], key: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let main = self.tool_button_cached(ty, group, cx);
        if group.len() <= 1 {
            return main;
        }
        self.tool_button_group(ty, group, key, main, cx)
    }

    /// A fixed-size tool button as a cached view keyed by what it shows (its dialog open, highlighted by tool
    /// search): a dialog's open redrew the whole toolbar for one button's fill (~6-10 ms of the open's frame on
    /// cf-straight-spline). Sketch's (text, its width varies) and the ui-parity driver's are drawn inline.
    fn tool_button_cached(&mut self, ty: &'static FeatureType, group: &'static [&'static str], cx: &mut Context<Self>) -> AnyElement {
        let id = ty.id;
        if id == "sketch" || crate::ui_script::active() || crate::cached_slice::perf_skip("toolcache") {
            return self.tool_button_main(ty, group, cx);
        }
        let active = self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.type_id == id);
        let found = self.palette_found_tool(cx).is_some_and(|f| f == id || group.contains(&f));
        let key = (active, found);
        let button = match self.tool_cache.get(id) {
            Some((k, e)) if *k == key => e.clone(),
            _ => {
                let me = cx.entity();
                let e = crate::cached_slice::Slice::unobserved(&me, move |this: &mut Self, _, cx| this.tool_button_main(ty, group, cx), cx);
                // The shortcut in its tooltip follows a customization (the document's settings notify).
                crate::cached_slice::Slice::observing(&e, &self.doc, cx);
                self.tool_cache.insert(id, (key, e.clone()));
                e
            }
        };
        button.cached(StyleRefinement::default().w(px(crate::ui::TOOL_CELL)).h(px(crate::ui::TOOL_CELL)).flex_none()).into_any_element()
    }

    fn tool_button_main(&mut self, ty: &'static FeatureType, group: &'static [&'static str], cx: &mut Context<Self>) -> AnyElement {
        let tooltip: SharedString = tool_tooltip(ty).into();
        let id = ty.id;
        // Onshape: a tool whose dialog is open shows the "running" fill.
        let active = self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.type_id == id);
        let icon_name = feature_icon(id);
        let main = if id == "sketch" {
            crate::ui::text_tool_button(SharedString::from(format!("tb-{id}")), &icon_name, "Sketch", active, cx)
        } else if group.len() > 1 {
            crate::ui::split_tool_button(SharedString::from(format!("tb-{id}")), &icon_name, active, cx)
        } else {
            crate::ui::tool_button(SharedString::from(format!("tb-{id}")), &icon_name, active, cx)
        };
        // Tool search with "Highlight tool in toolbar": the selected result's button turns yellow (a tool inside the
        // group's dropdown lights the ⌄ alone: `tool_button_group`).
        let found = self.palette_found_tool(cx).is_some_and(|f| f == id);
        let main = main.when(found, crate::ui::search_highlight);
        // The active tool clicked again keeps its dialog (`start_feature`).
        let main = main.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.start_feature(id, window, cx)));
        let main = crate::ui::with_bar_tooltip(SharedString::from(format!("tt-{id}")), tooltip, crate::tool_text::description(id).unwrap_or(ty.description), main);
        crate::ui_script::wrap(main, || format!("tool:{}", ty.name))
    }

    /// A split tool: `main` and the caret with its menu of the group's tools.
    fn tool_button_group(&mut self, ty: &'static FeatureType, group: &'static [&'static str], key: &'static str, main: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let id = ty.id;
        let view = cx.entity();
        // Tool search's highlighted tool in this dropdown, not on its face: the ⌄ lit alone (live Face blend).
        let in_menu = self.palette_found_tool(cx).is_some_and(|f| f != id && group.contains(&f));
        crate::ui::tool_group(
            SharedString::from(format!("tg-{id}")),
            main,
            crate::os_ui::tool_menu(
                crate::ui::tool_caret(SharedString::from(format!("tbm-{id}")), cx)
                    .when(in_menu, crate::ui::search_highlight)
                    .on_hover(move |on, _, cx| {
                        if *on {
                            crate::ui::start_tip_clock(&tool_tooltip(ty).into(), cx);
                        }
                    }),
                true,
                move |mut menu, _, _| {
                    // Onshape: the dropdown lists every tool of the group
                    // (the face included), 180 px wide, with shortcut chips; under the group's left edge, not
                    // the caret's (live feel/chrome.json "toolbar_dropdowns").
                    for other in group.iter() {
                        let Some(t) = features::get(other) else { continue };
                        let v = view.clone();
                        let oid: &'static str = t.id;
                        menu = menu.item(crate::ui::tool_item(t.name, &feature_icon(oid), t.shortcut).on_click(move |_, window, cx| {
                            v.update(cx, |this, cx| {
                                this.ui.toolbar_faces.insert(key, oid);
                                this.start_feature(oid, window, cx)
                            });
                        }));
                    }
                    menu
                },
            )
            .map(|c| crate::ui_script::wrap(c.into_any_element(), || format!("caret:{}", ty.name))),
        )
        .into_any_element()
    }

    /// Viewing a version (live navigation/301, dom/version-view-only-bar.txt):
    /// the toolbar row holds only a white 32 px bar at the top centre,
    /// rounded at the bottom: "Versions are view only. Viewing V1." (14 px /
    /// 600, #333), an outline [⊞ Custom features], a small blue [Return to
    /// Main] and (?).
    /// A viewed change (`change`, its description): [Restore to Main] [Return to Main] after the text, no Custom
    /// features or (?).
    fn render_version_bar(&mut self, text: String, change: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        let (branch, viewing) = {
            let s = &self.doc.read(cx).session;
            (s.store.branch(s.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into()), s.viewing)
        };
        let names: Vec<&'static str> = self.doc.read(cx).custom_features().feature_types().iter().map(|t| t.name).collect();
        let has_custom = !names.is_empty();
        let custom_btn = div()
            .id("vb-custom-features")
            .map(|d| crate::ui_script::mark(d, || "button:Add custom features in this version to your toolbar".into()))
            .h(noshape_ui::item_height(26.))
            .px(noshape_ui::spaced(8.))
            .flex()
            .items_center()
            .gap(noshape_ui::between(4.))
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .bg(noshape_ui::role::surface_panel())
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::row_hover())))
            .text_size(noshape_ui::text_step(13.))
            .map(noshape_ui::pane_button)
            .child(crate::assets::icon("add-custom-features", 18., cx))
            .child("Custom features")
            // The version's custom features (adding them to the toolbar from a
            // version needs Onshape's Select Feature Studio dialog; listed only).
            .on_click(move |e: &ClickEvent, window, cx| {
                let names = names.clone();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                    for n in &names {
                        m = m.item(crate::os_menu::OsMenuItem::new(*n).disabled(true));
                    }
                    m
                });
                crate::os_menu::open(e.position(), menu, window, cx);
            });
        // Only with custom features to add (live2 2405 (e): none in the version, no button at all).
        let custom_btn = (has_custom && change.is_none()).then(|| crate::ui::with_tooltip("tt-vb-custom", "Add custom features in this version to your toolbar.", custom_btn));
        let restore = change.zip(viewing).map(|(name, to)| {
            let doc = self.doc.clone();
            div()
                .id("vb-restore")
                .map(|d| crate::ui_script::mark(d, || format!("button:Restore to {branch}")))
                .h(noshape_ui::item_height(24.))
                .px(noshape_ui::spaced(8.))
                .flex()
                .items_center()
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::row_hover())))
                .text_size(noshape_ui::text_step(12.))
                .map(noshape_ui::pane_button)
                .child(format!("Restore to {branch}"))
                .on_click(move |_, _, cx| doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Ui(noshape_ops::UiRequest::Restore { to, name: name.clone() }))))
        });
        let is_version = restore.is_none();
        let extras = custom_btn.into_iter().chain(restore.map(IntoElement::into_any_element)).collect();
        crate::version_bar::render("part-studio-version-bar", &self.doc, text, extras, is_version, cx)
    }

    /// The workspace's custom features: one {cube} ▾ dropdown after ⊞ (live
    /// part-studio/495; behaviours.md: "Custom features in this workspace"),
    /// 52 px like a split tool.
    fn custom_tools(&mut self, custom: Vec<&'static FeatureType>, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let button: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let b2 = button.clone();
        h_flex()
            .flex_none()
            .child(
                crate::ui::tool_button("tb-custom-features", "custom-feature", false, cx)
                    .w(px(crate::ui::TOOL_CELL + crate::ui::tool_caret_w()))
                    .child(crate::ui::menu_arrow("tool-caret", 10., noshape_ui::role::text_primary()))
                    .child(canvas(move |b, _, _| b2.set(b), |_, _, _, _| {}).absolute().size_full())
                    .tooltip("Custom features in this workspace")
                    .map(|d| crate::ui_script::mark(d, || "button:Custom features in this workspace".into()))
                    // Live (part-studio/1251–1252, qa5 FS4): no heading; each entry has its initials icon ("Qc") and
                    // the name, with the name as a side tooltip that expands with "Feature from current workspace";
                    // 178 px at least, under the button.
                    .on_click(move |_: &ClickEvent, window, cx| {
                        let v = view.clone();
                        let b = button.get();
                        let custom = custom.clone();
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                            let mut m = m.dropdown().min_width(178.);
                            for t in &custom {
                                let (id, name): (&'static str, &'static str) = (t.id, t.name);
                                let v = v.clone();
                                m = m.item(crate::os_menu::OsMenuItem::new(name).user().initials(name).on_click(move |_, window, cx| v.update(cx, |this, cx| this.start_feature(id, window, cx)))).side_tip(name, "Feature from current workspace");
                            }
                            m
                        });
                        crate::os_menu::open_under(b, 4., false, menu, window, cx);
                    }),
            )
            .into_any_element()
    }

    /// The feature list's rows in order (folders, features, the rollback bar, …) as drawn, and the rollback
    /// index they show (editing rolls the model to just after the edited feature).
    fn list_items(&self, studio: &noshape_model::partstudio::PartStudio, cx: &App) -> (Vec<ListItem>, usize) {
        let n_features = studio.features.len();
        // The bar stays where it is while a feature is edited (live ui-parity feature-row-dblclick-sketch).
        let bar_at = studio.rollback_index();
        // Editing a feature rolls the model to just after it: the rows
        // below show rolled back (Onshape), unless "Final" is on.
        let rollback = match &self.edit {
            // (Paused regeneration: the list stays as it is, live 10-27.)
            Some(e) if !e.is_new && !e.dialog.read(cx).show_final && self.ui.regen_paused.is_none() => bar_at.min(e.index + 1),
            _ => bar_at,
        };
        let filtered = self.filtered(cx);
        let editing_id = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
        let editing_new_at = self.edit.as_ref().filter(|e| e.is_new).map(|e| e.index);
        // The Folder name popup sits beside the first selected feature, or
        // the rollback bar (live 586, 589).
        let prompt_anchor = self.folder_prompt.as_ref().and_then(|(_, t, _)| match t {
            FolderTarget::Features(ids) => Some(ids.first().copied()),
            FolderTarget::Folder(_) | FolderTarget::Part(_) | FolderTarget::Appearance(_) => None,
        });
        // Wrapping a folder: the popup sits under the folder's row.
        let prompt_folder = self.folder_prompt.as_ref().and_then(|(_, t, _)| match t {
            FolderTarget::Folder(f) => Some(*f),
            FolderTarget::Features(_) | FolderTarget::Part(_) | FolderTarget::Appearance(_) => None,
        });
        let mut items: Vec<ListItem> = Vec::new();
        let mut open_folder: Vec<u32> = Vec::new();
        if filtered.is_none() {
            items.extend(studio.empty_folders_after(None).into_iter().map(|fd| ListItem::Folder(0., fd.clone())));
        }
        // Filtered (live part-studio/564): each run of hidden features is
        // one "..." row and the rollback bar keeps its place.
        let mut in_hidden_run = false;
        // The bar at a folder's top (its Roll to here): drawn under the
        // folder's row when that folder opens at the rollback feature.
        let mut bar_in_folder = self.ui.rollback_folder_top.filter(|&(_, at)| at == bar_at && filtered.is_none()).map(|(fid, _)| fid);
        for (i, f) in studio.features.iter().enumerate() {
            if editing_new_at == Some(i) {
                items.push(ListItem::Placeholder);
            }
            // Not at the folder's first row, or under a closed folder: the bar
            // stays where it was.
            if i == bar_at
                && bar_in_folder.is_some_and(|fid| {
                    let chain = studio.folder_chain(f.folder);
                    !chain.contains(&fid) || open_folder.contains(&fid) || chain.iter().take_while(|c| **c != fid).chain(std::iter::once(&fid)).any(|c| studio.folder(*c).is_none_or(|fd| self.folder_collapsed(fd)))
                })
            {
                bar_in_folder = None;
            }
            if i == bar_at && bar_in_folder.is_none() {
                in_hidden_run = false;
                // Between two children of an open folder the bar is one of its rows,
                // indented like them (live ROLLBACK-BAR-IN-FOLDER: x 64–235).
                let chain = studio.folder_chain(f.folder);
                let depth = open_folder.iter().zip(&chain).take_while(|(a, b)| a == b).count();
                let open = chain[..depth].iter().all(|c| studio.folder(*c).is_some_and(|fd| !self.folder_collapsed(fd)));
                items.push(ListItem::Rollback(i, if open && filtered.is_none() { folder_indent(depth) } else { 0. }));
            }
            if filtered.as_ref().is_some_and(|set| !set.contains(&f.id)) {
                if !std::mem::replace(&mut in_hidden_run, true) {
                    items.push(ListItem::Ellipsis);
                }
                continue;
            }
            in_hidden_run = false;
            // Nested folders: emit headers for folders newly entered, indent
            // by depth, and hide rows under a collapsed ancestor.
            let chain = studio.folder_chain(f.folder);
            let common = open_folder.iter().zip(&chain).take_while(|(a, b)| a == b).count();
            for (depth, fid) in chain.iter().enumerate().skip(common) {
                let ancestors_open = chain[..depth].iter().all(|a| studio.folder(*a).is_some_and(|fd| !self.folder_collapsed(fd)));
                if let (Some(fd), true) = (studio.folder(*fid), ancestors_open || filtered.is_some()) {
                    items.push(ListItem::Folder(folder_indent(depth), fd.clone()));
                    if prompt_folder == Some(fd.id) {
                        items.push(ListItem::Prompt);
                    }
                    if i == bar_at && bar_in_folder == Some(fd.id) {
                        items.push(ListItem::Rollback(i, folder_indent(depth + 1)));
                        bar_in_folder = None;
                    }
                }
            }
            open_folder = chain.clone();
            let collapsed = chain.iter().any(|c| studio.folder(*c).is_some_and(|fd| self.folder_collapsed(fd)));
            if collapsed && editing_id != Some(f.id) && filtered.is_none() {
                continue;
            }
            items.push(ListItem::Feature(folder_indent(chain.len()), f.id));
            // Live (qa5 derived, part-studio/1582): an open Derived row lists
            // the sketches it brought in.
            if self.ui.derived_open.contains(&f.id) {
                // Live (ui 10-22 b): one row per location's copy ("Sketch 1" twice).
                for (k, (_, sk)) in self.display.derived_sketches.iter().filter(|(d, _)| *d == f.id).enumerate() {
                    items.push(ListItem::DerivedSketch(folder_indent(chain.len()), *sk, k));
                }
                // Live 11-02: a FeatureScript feature's planes ("Plane 1", "Plane 2").
                for pl in self.display.planes.iter().filter(|p| matches!(p.reference, Reference::ConstructionPlane { feature, .. } if feature == f.id)) {
                    items.push(ListItem::ConstructionPlane(folder_indent(chain.len()), pl.reference.clone()));
                }
            }
            if prompt_anchor == Some(Some(f.id)) {
                items.push(ListItem::Prompt);
            }
            if filtered.is_none() {
                items.extend(studio.empty_folders_after(Some(f.id)).into_iter().map(|fd| ListItem::Folder(0., fd.clone())));
            }
        }
        if editing_new_at.is_some_and(|i| i >= n_features) {
            items.push(ListItem::Placeholder);
        }
        if bar_at >= n_features {
            items.push(ListItem::Rollback(n_features, 0.));
        }
        if prompt_anchor == Some(None) {
            items.push(ListItem::Prompt);
        }
        (items, rollback)
    }

    /// The features list's rows, in their own cached slice (see `PsSlices`);
    /// the head is `render_feature_list_head`.
    /// Look again (off the UI thread) for features from another document's version that has a newer one, when the
    /// list's linked features changed.
    fn refresh_outdated_linked(&mut self, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        let linked: Vec<(FeatureId, String)> = studio.features.iter().filter(|f| noshape_ops::workspace_update::linked_feature(&f.type_id).is_some()).map(|f| (f.id, f.type_id.clone())).collect();
        if linked == self.ui.linked_read {
            return;
        }
        self.ui.linked_read = linked;
        if self.ui.linked_read.is_empty() {
            self.ui.linked_task = None;
            self.ui.outdated_linked.clear();
            return;
        }
        let ps = studio.clone();
        self.ui.linked_task = Some(cx.spawn(async move |this, cx| {
            let outdated = cx.background_spawn(async move { noshape_ops::workspace_update::outdated_features(&ps) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.ui.outdated_linked != outdated {
                    this.ui.outdated_linked = outdated;
                    cx.notify();
                }
            });
        }));
    }

    fn render_feature_list(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        self.refresh_outdated_linked(cx);
        // The model is only borrowed (not cloned): walk it into what the rows
        // are, then build them.
        let Some(studio) = self.studio(cx) else { return div().into_any_element() };
        let (items, rollback) = self.list_items(studio, cx);
        let filtered = self.filtered(cx);
        let hidden_defaults = studio.hidden_defaults.clone();
        let editing_id = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
        let (appearances, first_config_input) = match self.studio(cx) {
            Some(s) => (
                s.appearances
                    .iter()
                    .filter_map(|a| match a.target {
                        noshape_model::partstudio::AppearanceTarget::Feature(id) => Some(id),
                        _ => None,
                    })
                    .collect(),
                s.configuration.inputs.first().map(|i| i.id.clone()),
            ),
            None => Default::default(),
        };
        let d = &self.display;
        self.row_ctx = RowCtx {
            rollback,
            editing_id,
            related: self.related_features(cx),
            picked: self.picked_features(cx),
            // A Derived's bodies keep their source's face names: it makes the
            // bodies it creates (live qa5 DER14: "Add appearance to feature…"); a curve's wire none (live ec116-suppress,
            // tc114-suppress: no appearance row).
            makes_faces: d.bodies.iter().flat_map(|b| b.face_refs.iter().filter_map(|r| r.depends_on()).chain((b.kind != noshape_model::display::BodyKind::Wire).then_some(b.id.feature))).collect(),
            sketches: d.sketches.iter().map(|s| s.feature).collect(),
            planes: d.planes.iter().filter_map(|p| match p.reference {
                Reference::FeaturePlane(id) | Reference::ConstructionPlane { feature: id, .. } => Some(id),
                _ => None,
            }).collect(),
            appearances,
            first_config_input,
            pending: self.pending_regen(cx),
        };
        // Rows of features no longer in the studio leave the row cache.
        if let Some(st) = self.studio(cx) {
            let ids: std::collections::HashSet<FeatureId> = st.features.iter().map(|f| f.id).collect();
            self.row_cache.retain(|id, _| ids.contains(id));
        }
        self.filter_rows = self.filter_key(cx);
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut dg_rows: Vec<AnyElement> = Vec::new();
        // Default geometry. Filtered, the rows the query keeps stay and each
        // run of the others is one "..." row (live 10-27: ":hidden" lists
        // Top, Front and Right).
        let dg_ellipsis = || div().h(px(crate::ui::row_h())).flex_none().pl(noshape_ui::tree_side(23., 1)).flex().items_center().text_size(px(crate::ui::ROW_TEXT)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child("...").into_any_element();
        let mut dg_gap = false;
        for (label, r) in DEFAULT_GEOMETRY {
            let hidden = hidden_defaults.contains(&r);
            if filtered.is_some() && !self.default_row_kept(&r, hidden, cx) {
                if !std::mem::replace(&mut dg_gap, true) {
                    dg_rows.push(dg_ellipsis());
                }
                continue;
            }
            dg_gap = false;
            let selected = self.selection.contains(&r) || self.sketch.as_ref().is_some_and(|ed| ed.model_selection.contains(&r));
            // Grey when hidden only: Isolate leaves the lists as they are (live2 ps-feel2-1118 b1, b3).
            let dimmed = hidden;
            let r2 = r.clone();
            let r3 = r.clone();
            let icon = if label == "Origin" { "origin" } else { "plane" };
            let view = cx.entity();
            let name = self.default_name(&r, cx);
            let renaming = self.ui.dg_renaming.as_ref().filter(|(x, ..)| *x == r).map(|(_, st, _)| st.clone());
            // Under the dragged rollback bar the row lights with its eye (gpui's hover sleeps during a drag), and after the
            // drop it shows no tooltip until the pointer leaves it (live sel-gestures-1122 bar-over-top-held,
            // bar-released-over-top; qa FEEL-ROLLBACK-CLAMP-HOVER).
            let bar_over = self.ui.rollback_drop_dg.as_ref() == Some(&r);
            let lit = bar_over && cx.has_active_drag();
            let row = crate::ui::tree_row(SharedString::from(format!("dg-{label}")), selected);
            let row = if cx.has_active_drag() || bar_over { row } else { crate::ui::with_list_row_tooltip(row, name.clone()) };
            let r4 = r.clone();
            // The parity suite clicks a default row by its name ({"feature": "Top"}).
            dg_rows.push(crate::ui_script::wrap_row(
                // Live (part-studio/16): the hover band spans the list (x 40
                // to 239); the indent is inside the row.
                row
                    .when((lit || self.ui.menu_ref.as_ref() == Some(&r)) && !selected, |d| d.bg(noshape_ui::role::row_hover()))
                    .mr(px(noshape_ui::list_end()))
                    .pl(noshape_ui::tree_side(23., 1))
                    // Live: the eye's center 19 px from the row's end.
                    .pr(noshape_ui::spaced(11.))
                    .group("dg-row")
                    // Onshape: hidden default geometry is listed in gray, and
                    // so is all of it while parts are isolated (qa5 KB3).
                    .when(dimmed, |d| d.text_color(noshape_ui::role::text_faint()))
                    .child(crate::ui::tree_icon(icon, dimmed, cx))
                    .child(match renaming {
                        Some(st) => div().flex_1().child(gpui_kit::component::input::Input::new(&st).xsmall().map(noshape_ui::name_field)).into_any_element(),
                        None => div().flex_1().truncate().child(crate::ui::user_text(name)).into_any_element(),
                    })
                    // The eye shows / hides the item (it had no click handler).
                    .child({
                        let (v_eye, r_eye) = (view.clone(), r.clone());
                        let eye = div()
                            .id(SharedString::from(format!("dg-eye-{label}")))
                            .map(|d| noshape_ui::row_end(d, px(0.), noshape_ui::spaced(11.), crate::assets::icon(if hidden { "eye-off" } else { "eye" }, noshape_ui::eye_size(16.).into(), cx)))
                            .cursor_pointer()
                            .on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                v_eye.update(cx, |this, cx| this.set_visibility(std::slice::from_ref(&r_eye), !hidden, cx));
                            });
                        // Hidden or not, only while the row is hovered (live2 feature-dialogs-1119: hidden default
                        // planes are grey rows with no icon).
                        if lit { eye } else { crate::ui::hover_reveal(eye, "dg-row") }
                    })
                    .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<RollbackDrag>, _, cx| {
                        if !e.bounds.contains(&e.event.position) || this.ui.rollback_drop_dg.as_ref() == Some(&r4) {
                            return;
                        }
                        this.ui.rollback_tip_off = true;
                        this.ui.rollback_drop_dg = Some(r4.clone());
                        this.ui.rollback_drop_row = None;
                        this.ui.list_hover = None;
                        this.hover = Some(r4.clone());
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }))
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        if !*h && this.ui.rollback_drop_dg.as_ref() == Some(&r2) {
                            this.ui.rollback_drop_dg = None;
                            cx.notify();
                        }
                        this.hover_from_row(&r2, *h, cx);
                    }))
                    .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                        // A double-click's second click leaves the row as the first left it (live list-1118: a
                        // default plane double-clicked stays selected; a part's row toggles twice).
                        if ev.click_count() >= 2 {
                            return;
                        }
                        // The section view dialog takes planes from the list too, the row taking the keyboard from its
                        // field (live section-view-front s2, -two-planes: no field focused after).
                        if let Some(sd) = &mut this.ui.section_dialog {
                            sd.keyboard_left = true;
                            this.section_pick(&r3, window, cx);
                            return;
                        }
                        // So does an open analysis tool (Draft analysis's Mold
                        // split direction, qa5 ADV1).
                        if this.edit.is_none() && this.ui.analysis_tool.is_some() && this.analysis_pick(&r3, cx) {
                            return;
                        }
                        // Shift with no feature row as anchor takes the list from its top (live mi54-preselect s3).
                        if ev.modifiers().shift && this.edit.is_none() && this.sketch.is_none() && this.ui.anchor.is_none() {
                            this.select_defaults_through(&r3, cx);
                            return;
                        }
                        let t = this.list_target(&r3);
                        let takes = this.field_takes(&t, cx);
                        this.pick(t, cx);
                        // As a part row: a field that refuses the row loses the keyboard (live mt102-plane s18: Top
                        // into Second set of surfaces), one that takes it gets it back.
                        if let (Some(e), Some(takes)) = (&this.edit, takes) {
                            e.dialog.update(cx, |d, _| d.keyboard_left = !takes);
                        }
                    }))
                    .os_context_menu(move |menu, _, cx| {
                        view.update(cx, |this, cx| this.hold_menu_row(r.clone(), cx));
                        let selected = view.read(cx).selection.contains(&r);
                        default_geometry_menu(Self::escape_closes_dialog(menu, &view), &view, r.clone(), hidden, selected, cx)
                    })
                    .into_any_element(),
                move || format!("feature:{label}"),
            ));
            if let Some(last) = dg_rows.pop() {
                dg_rows.push(test_named(last, move || format!("feature:{label}")));
            }
        }
        let dg_count = dg_rows.len();
        // The cached display standing in: "Regenerating…" above everything (cached_open.rs).
        rows.extend(self.render_regenerating_row());
        if !dg_rows.is_empty() {
            // Onshape: a collapsible "Default geometry" folder; children are
            // indented 22 px under a 1 px guide line.
            let open = !self.ui.default_geometry_collapsed;
            let related = self.default_geometry_related();
            rows.push(
                crate::ui::tree_row("dg-folder", false)
                    .mr(px(noshape_ui::list_end()))
                    .when(related, |d| crate::ui::related_line(d.bg(noshape_ui::role::state_related())))
                    .child(crate::ui::caret(open))
                    .child("Default geometry")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.ui.default_geometry_collapsed = !this.ui.default_geometry_collapsed;
                        cx.notify();
                    }))
                    // Live (qa4 round 5 s2 rollback follow-up (3)): the bar
                    // dropped over the group lands at the top slot.
                    .when(!open, |d| self.rollback_line(d, true, |l| l, cx).drag_over::<RollbackDrag>(|s, _, _, _| noshape_ui::drop_edge(s, |s| s.border_b_2().border_color(noshape_ui::role::accent_fill()))))
                    .on_drop(cx.listener(|this, _: &RollbackDrag, _, cx| this.drop_rollback(Some(0), cx)))
                    .on_drop(cx.listener(|this, d: &FeatureDrag, _, cx| this.drop_on_default_geometry(d, cx)))
                    .into_any_element(),
            );
            if open {
                rows.push(
                    v_flex()
                        .relative()
                        .id("dg-rows")
                        // The rollback bar released over Origin, a plane or the header lands at the top (live2 rb-followup
                        // 11-18, expanded or collapsed).
                        .children(dg_rows)
                        .group("dg-rows")
                        .drag_over::<RollbackDrag>(|s, _, _, _| noshape_ui::drop_edge(s, |s| s.border_b_2().border_color(noshape_ui::role::accent_fill())))
                        .on_drop(cx.listener(|this, _: &RollbackDrag, _, cx| this.drop_rollback(Some(0), cx)))
                        .on_drop(cx.listener(|this, d: &FeatureDrag, _, cx| this.drop_on_default_geometry(d, cx)))
                        // The clamped line keeps the hollow dot at its left end (qa FEEL-ROLLBACK-CLAMP-HOVER, live x~47).
                        .when(cx.has_active_drag() && !noshape_ui::floating(), |d| d.child(rollback_drop_dot(noshape_ui::role::accent_fill()).bottom(noshape_ui::spaced(-2.)).group_drag_over::<RollbackDrag>("dg-rows", |s| s.visible())))
                        .map(|d| self.rollback_line(d, true, |l| l.at_edge(), cx))
                        // Live: the line ends in a 9 px tick; drawn over the rows.
                        .child(noshape_ui::list_guide(div().absolute().left(noshape_ui::spaced(9.)).top(noshape_ui::spaced(2.)).bottom(noshape_ui::hairline()).w(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())))
                        .child(noshape_ui::list_guide(div().absolute().left(noshape_ui::spaced(5.)).bottom(noshape_ui::hairline()).w(noshape_ui::spaced(9.)).h(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())))
                        .into_any_element(),
                );
            }
        }

        let ellipsis = || div().h(px(crate::ui::row_h())).flex_none().pl(noshape_ui::tree_title(5.)).flex().items_center().text_size(px(crate::ui::ROW_TEXT)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child("...").into_any_element();
        // Live (qa4 r5 s8 (6), ui 10-25 c): rows in a folder are indented
        // 19 px per level, with a 1 px #d7d7d7 guide under each enclosing
        // folder's chevron (9 px in from its row).
        // The last row of a folder ends its innermost guide in a 9 px tick (live ROLLBACK-BAR-IN-FOLDER: x 45–53).
        let indent = |indent: f32, last: bool, row: AnyElement| {
            if indent <= 0. {
                return row;
            }
            let levels = (indent / folder_indent(1)).round() as usize;
            let guides = (0..levels).map(|k| noshape_ui::list_guide(div().absolute().top_0().bottom_0().left(noshape_ui::spaced(9.) + px(folder_indent(k))).w(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())));
            let tick = last.then(|| noshape_ui::list_guide(div().absolute().bottom_0().left(noshape_ui::spaced(5.) + px(folder_indent(levels - 1))).w(noshape_ui::spaced(9.)).h(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())));
            div().relative().pl(px(indent)).child(row).children(guides).children(tick).into_any_element()
        };
        // Whether each item is the last of its folder: the next row (feature, folder, bar or "...") sits less deep.
        let depth_of = |item: &ListItem| match item {
            ListItem::Feature(x, _) | ListItem::Folder(x, _) | ListItem::DerivedSketch(x, ..) | ListItem::ConstructionPlane(x, _) | ListItem::Rollback(_, x) => Some(*x),
            ListItem::Ellipsis => Some(0.),
            ListItem::Placeholder | ListItem::Prompt => None,
        };
        let lasts: Vec<bool> = (0..items.len())
            .map(|i| {
                let Some(d) = depth_of(&items[i]).filter(|d| *d > 0.) else { return false };
                // A folder row's own children (deeper) don't end it.
                let next = items[i + 1..].iter().find_map(depth_of);
                next.is_none_or(|n| n < d)
            })
            .collect();
        // Rows out of the list's view (with 2 rows to spare) are left out,
        // each run of them replaced by one empty block of their height: a
        // filter key that brings back every feature builds and lays out only
        // what shows (qa4). Feature, folder and "..." rows are all row_h()
        // tall; the others are always drawn and only estimated here. A scroll
        // notifies this slice, which then draws the rows that came into view.
        let row_h = crate::ui::row_h();
        let spare = 2. * row_h;
        let known_h = self.ui.list_scroll.bounds().size.height;
        let shown = {
            let top = -f32::from(self.ui.list_scroll.offset().y) - spare;
            (known_h > px(0.)).then(|| (top, top + f32::from(known_h) + 2. * spare))
        };
        // The "Default geometry" row and its open rows come first.
        let mut y = if dg_count == 0 { 0. } else { row_h * (1 + if self.ui.default_geometry_collapsed { 0 } else { dg_count }) as f32 };
        let mut skipped = 0usize;
        for (item, last) in items.into_iter().zip(lasts) {
            let h = match &item {
                ListItem::Rollback(..) => 13.,
                ListItem::Prompt => 60.,
                _ => row_h,
            };
            let off_view = matches!(item, ListItem::Ellipsis | ListItem::Folder(..) | ListItem::Feature(..) | ListItem::DerivedSketch(..) | ListItem::ConstructionPlane(..)) && shown.is_some_and(|(top, bottom)| y + h < top || y > bottom);
            y += h;
            if off_view {
                skipped += 1;
                continue;
            }
            let run = std::mem::take(&mut skipped);
            if run > 0 {
                rows.push(div().h(px(row_h * run as f32)).flex_none().into_any_element());
            }
            // A row's place in the list, for its side tooltip.
            let slot = (rows.len(), item_indent(&item));
            rows.push(match item {
                ListItem::Placeholder => self.render_editing_placeholder(slot, cx),
                // Inside a folder: indented under its guide like the children (live ROLLBACK-BAR-IN-FOLDER).
                ListItem::Rollback(i, x) => indent(x, last, self.render_rollback_bar(i, window, cx)),
                ListItem::Ellipsis => ellipsis(),
                ListItem::Folder(x, fd) => {
                    // The parity suite clicks a folder by its name, or as its state lists it with its count ("New folder (2)").
                    let row = crate::ui_script::wrap_row(test_named(self.render_folder_row(&fd, slot, cx), || format!("folder:{}", fd.name)), || format!("feature:{}", fd.name));
                    let row = crate::ui_script::wrap_row(row, || format!("feature:{} ({})", fd.name, self.studio(cx).map_or(0, |s| s.folder_count(fd.id))));
                    indent(x, last, row)
                }
                ListItem::Feature(x, id) => indent(x, last, self.feature_row_cached(id, slot, cx)),
                ListItem::DerivedSketch(x, id, k) => indent(x, last, self.render_derived_sketch_row(id, k, cx)),
                ListItem::ConstructionPlane(x, r) => indent(x, last, self.render_construction_plane_row(r, cx)),
                ListItem::Prompt => self.render_folder_prompt(cx),
            });
        }
        if skipped > 0 {
            rows.push(div().h(px(row_h * skipped as f32)).flex_none().into_any_element());
        }
        let list = v_flex()
            .id("feature-list")
            .joined()
            .debug_selector(|| "feature-list".into())
            .key_context("FeatureList")
            .track_focus(&self.ui.list_focus)
            .track_scroll(&self.ui.list_scroll)
            .size_full()
            .overflow_y_scroll()
            // Off the list, a dropped-on row's hold goes too.
            .on_hover(cx.listener(|this, h: &bool, _, _| {
                if !*h {
                    this.ui.row_tip_target_held = None;
                }
            }))
            // Autoscroll (live: the bar and rows alike, also with the pointer
            // beside the panel; only its height counts).
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<RollbackDrag>, _, cx| this.list_autoscroll(e.event.position.y, e.bounds, cx)))
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<FeatureDrag>, _, cx| this.list_autoscroll(e.event.position.y, e.bounds, cx)))
            .children(rows)
            .child(
            // Space below the last feature: dropping the rollback bar
            // here rolls it to the end (otherwise it could only be
            // dragged up, and back down to above the last feature).
            div()
                .id("feature-list-end")
                .flex_1()
                .min_h(noshape_ui::item_height(32.))
                .map(|d| self.rollback_line(d, false, |l| l.at_edge(), cx))
                .drag_over::<RollbackDrag>(|s, _, _, _| noshape_ui::drop_edge(s, |s| s.border_t_2().border_color(noshape_ui::role::accent_fill())))
                .on_drop(cx.listener(|this, _: &RollbackDrag, _, cx| this.drop_rollback(None, cx)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    // Clicking empty list space keeps the selection (live 1990 6.29); a new folder's highlight goes.
                    if this.ui.fresh_folder.take().is_some() {
                        cx.notify();
                    }
                })),
        )
        .into_any_element();
        // The rows were picked for the height of the last frame: a list that grew past them is drawn again.
        let this = cx.entity_id();
        let grown = gpui_kit::canvas(
            move |b, _, cx| {
                if known_h > px(0.) && b.size.height > known_h + px(spare) {
                    cx.defer(move |cx| cx.notify(this));
                }
            },
            |_, _, _, _| {},
        );
        div().relative().size_full().child(list).child(grown.absolute().size_full()).children(noshape_ui::more_below(&self.ui.list_scroll)).into_any_element()
    }

    /// The parts list under the features, in its own cached slice (see
    /// `PsSlices`).
    fn render_parts_list(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let display = self.display.clone();
        // Rows of parts no longer shown leave the row cache.
        self.part_row_cache.retain(|id, _| display.body(id).is_some());
        // Parts list.
        // Parts list sections by body kind (Onshape: Parts, Surfaces, Curves).
        // Composite parts have their own list (Help PartStudio__composite_part:
        // "the composite part in the Composite parts list"); an open one's
        // members stay in Parts.
        let sections: Vec<(&'static str, &'static str, Vec<AnyElement>, Vec<BodyId>)> = [("Parts", "parts"), ("Composite parts", "composites"), ("Surfaces", "surfaces"), ("Curves", "curves")]
            .into_iter()
            .map(|(title, key)| {
                let of_kind = |b: &noshape_model::display::BodyDisplay| part_section(b) == key;
                let bodies: Vec<&noshape_model::display::BodyDisplay> = display.bodies.iter().filter(|b| of_kind(b)).collect();
                // Filtered (live 10-27): the parts the query drops are one
                // "…" row per run (live ui-parity feature-filter: U+2026, the
                // feature list's is three dots); the title keeps counting them all.
                let mut rows: Vec<AnyElement> = Vec::new();
                let mut gap = false;
                for b in &bodies {
                    if noshape_model::interaction::filter_row(&self.ui.filter_query, &b.name, b.hidden) == Some(false) {
                        if !std::mem::replace(&mut gap, true) {
                            rows.push(div().h(px(crate::ui::row_h())).flex_none().pl(noshape_ui::tree_side(23., 1)).flex().items_center().text_size(px(crate::ui::ROW_TEXT)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child("…").into_any_element());
                        }
                        continue;
                    }
                    gap = false;
                    rows.push(crate::ui_script::wrap_row(test_named(self.part_row_cached(b, cx), || format!("part:{}", b.name)), || format!("part:{}", b.name)));
                }
                (title, key, rows, bodies.iter().map(|b| b.id.clone()).collect())
            })
            .filter(|(key, _, rows, _)| *key == "Parts" || !rows.is_empty())
            .collect();
        let mut col = v_flex().size_full().id("parts-area").joined().overflow_y_scroll();
        let show_props = self.show_part_props(cx);
        for (title, key, rows, ids) in sections {
            let collapsed = self.ui.collapsed_sections.contains(key);
            let n = ids.len();
            let all_hidden = !ids.is_empty() && ids.iter().all(|b| self.display.body(b).is_some_and(|d| d.hidden));
            let view = cx.entity();
            let ids2 = ids.clone();
            col = col
                .child(
                    crate::ui::tree_row(SharedString::from(format!("{key}-folder")), false)
                        .debug_selector(move || format!("section:{key}"))
                        // Scripts find it by its text, as a list row (live pl47-hide-show-isolate s47: "Parts (2)").
                        .map(|d| crate::ui_script::mark(d, move || format!("feature:{title} ({n})")))
                        .group("section-head")
                        .child(crate::ui::caret(!collapsed))
                        .child(div().flex_1().child(format!("{title} ({n})")))
                        // Eye on hover: hide or show every item of the section.
                        .child(
                            div()
                                .id(SharedString::from(format!("{key}-eye")))
                                .map(|d| {
                                    let sign = svg().path(icon_path(if all_hidden { "eye-off" } else { "eye" })).size(noshape_ui::eye_size(12.25)).text_color(noshape_ui::role::text_faint());
                                    noshape_ui::row_end(d, px(0.), noshape_ui::spaced(3.), sign)
                                })
                                .opacity(0.)
                                .group_hover("section-head", |d| d.opacity(1.))
                                .cursor_pointer()
                                .tooltip(crate::ui::tooltip(if all_hidden { format!("Show all {}", title.to_lowercase()) } else { format!("Hide all {}", title.to_lowercase()) }))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    let t: Vec<Reference> = ids.iter().cloned().map(Reference::Body).collect();
                                    this.set_visibility(&t, !all_hidden, cx);
                                })),
                        )
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if !this.ui.collapsed_sections.remove(key) {
                                this.ui.collapsed_sections.insert(key);
                            }
                            cx.notify();
                        }))
                        .os_context_menu(move |m, _, _| {
                            let (v1, v2) = (view.clone(), view.clone());
                            let ids = ids2.clone();
                            // Live ("psui (2026-10-28, P1) part-studio 7.7"): the Parts header's menu is this one item,
                            // an override for this Part Studio; Preferences › Display parts list properties stays the
                            // default (not changed here).
                            let m = m.item(crate::os_menu::OsMenuItem::new(if show_props { "Hide parts list properties" } else { "Show parts list properties" }).on_click(move |_, _, cx| {
                                v1.update(cx, |this, cx| {
                                    // Saved with the document, not an undo step.
                                    let (on, tab) = (!show_props, this.tab);
                                    this.doc.update(cx, |d, cx| {
                                        d.edit_document_not_undoable(if on { "Show parts list properties" } else { "Hide parts list properties" }, cx, |doc| {
                                            if let Some(noshape_model::TabContent::PartStudio(ps)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                                                ps.parts_list_properties = Some(on);
                                            }
                                        })
                                    });
                                    cx.notify();
                                })
                            }));
                            if key == "parts" {
                                return m;
                            }
                            m.item(crate::os_menu::OsMenuItem::new(format!("Hide all {}", title.to_lowercase())).on_click(move |_, _, cx| {
                                let t: Vec<Reference> = ids.iter().cloned().map(Reference::Body).collect();
                                v2.update(cx, |this, cx| this.set_visibility(&t, true, cx))
                            }))
                        }),
                )
                .when(!collapsed, |d| d.child(v_flex().joined().pb(noshape_ui::spaced(4.)).children(rows)));
        }
        col.into_any_element()
    }

    /// The head of the features list: configurations, contexts, the filter
    /// box and the "Features (N)" row. Rendered with the studio, outside the
    /// list's cached slices, so the filter box's keystrokes and caret blinks
    /// leave the rows cached.
    fn render_feature_list_head(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let editing_id = self.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
        let Some(studio) = self.studio(cx) else { return Vec::new() };
        let filtered = self.filtered(cx);
        // A new feature whose dialog is open counts at once (live
        // sketch/501: "Features (5)" while Sketch 1 is being made).
        let n_features = listed_feature_count(studio.features.len(), self.edit.as_ref().is_some_and(|e| e.is_new));
        let failed = |id: noshape_model::FeatureId| self.display.feature_state(id).is_some_and(|s| s.shown_status() == FeatureStatus::Error);
        // The open dialog counts when it can't regenerate (a new feature
        // isn't in the list yet).
        let errors = studio.features.iter().filter(|f| failed(f.id)).count()
            + usize::from(self.edit_invalid(cx) && !editing_id.is_some_and(|id| studio.features.iter().any(|f| f.id == id && failed(f.id))));
        let dialog_open = self.edit.is_some();
        let folder_fits = self.studio(cx).is_none_or(|s| s.new_folder_fits(&self.selected_features));
        let paused = self.ui.regen_paused.is_some();
        let viewing_version = self.doc.read(cx).session.viewing_version().is_some();
        let filter_input = self.ui.filter.as_ref().map(|(st, _)| st.clone());
        // Filtered, the kept Default geometry rows count too.
        let filtered_count = filtered.as_ref().map(|f| f.len() + DEFAULT_GEOMETRY.iter().filter(|(_, r)| self.default_row_kept(r, studio.hidden_defaults.contains(r), cx)).count());
        // Live 10-27: the error icon goes while a filter is on.
        let errors = if filtered.is_some() { 0 } else { errors };
        let config_box = self.render_config_box(cx);
        let contexts_section = self.render_contexts_section(cx);

        // Onshape (live): a 30 px filter row (funnel, then the "Filter by
        // name or type" box), then the 30 px "Features (N)" row with the
        // new-folder, pause-regeneration and regeneration-timer buttons.
        let header_btn = |id: &'static str, icon: &'static str, on: bool, cx: &App| {
            div()
                .id(id)
                .w(noshape_ui::text_width(30.))
                .h(noshape_ui::md(26.))
                .rounded(px(noshape_ui::t().radius.control))
                .map(|d| noshape_ui::icon_tool(d, true, on, [noshape_ui::role::state_pressed(), noshape_ui::role::state_hover()]))
                .child(crate::assets::icon(icon, 20., cx))
        };
        let mut head: Vec<AnyElement> = config_box.into_iter().chain(contexts_section).collect();
        head.extend(filter_input.map(|st| {
            noshape_ui::search_row(div())
                // Live: the funnel is a button (`os-button os-clear`): pointer.
                // Filtering: a filled blue funnel (live 564).
                .child(div().flex_none().when(!noshape_ui::floating(), |d| d.cursor_pointer()).child(crate::assets::icon(if filtered_count.is_some() { "filter-active" } else { "filter" }, 20., cx)))
                // Live (part-studio/00): a 30 px box, 1 px #aaa, radius 3; the
                // placeholder italic gray.
                .child({
                    let empty = st.read(cx).value().is_empty();
                    // The whole box takes clicks and shows the I-beam.
                    gpui_kit::base::input::input_frame(
                        noshape_ui::search_input(crate::ui_script::mark(div(), || "field:Filter by name or type".into()))
                            // The input draws its italic placeholder itself, so the caret
                            // starts on it. Live (dom/caret-inputs.json): border 1 + padding 5,
                            // the caret 6 px from the box's outer edge (1 + 1 + 4 here).
                            .child(gpui_kit::component::input::Input::new(&st).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::search_text(noshape_ui::spaced(4.))))
                            // A grey ⊗ clears the filter (live 564).
                            .when(!empty, |d| {
                                d.child(
                                    div()
                                        .id("filter-clear")
                                        .map(|d| crate::ui_script::mark(d, || "button:Clear search".into()))
                                        .flex_none()
                                        .cursor_pointer()
                                        .map(|d| {
                                            if noshape_ui::floating() {
                                                let t = noshape_ui::t();
                                                return crate::os_ui::field_x(d, 0., t.search.right + t.size.border);
                                            }
                                            d.size(noshape_ui::length::glyph_lg()).mr(noshape_ui::spaced(4.)).rounded(noshape_ui::round()).bg(noshape_ui::role::border_divider()).flex().items_center().justify_center().child(crate::ui::glyph("ui-clear", 7., noshape_ui::role::text_on_accent()))
                                        })
                                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                            this.set_filter("", window, cx);
                                            // Live (ui-parity feature-filter-clear): the box loses the keyboard.
                                            window.focus(&this.focus, cx);
                                        })),
                                )
                            }),
                    )
                })
                .into_any_element()
        }));
        head.push(
            h_flex()
                .h(noshape_ui::md(30.))
                .mb(noshape_ui::apart(0.))
                .flex_none()
                .joined()
                .gap(noshape_ui::toggle_gap(0.))
                .pl(noshape_ui::tree_title(4.))
                .pr(noshape_ui::tree_title_end(15.))
                // Live (part-studio/94, 570): with failed features a red
                // icon comes first (click: show only them) and the title
                // truncates to "Features …".
                .when(errors > 0, |d| {
                    d.child(
                        // Live 10-27: a 27 × 30 button at the row's start, the
                        // 17 px icon 5 px in, "N feature(s) failed to
                        // regenerate"; a click filters ":errors ".
                        div()
                            .id("feature-errors")
                            .debug_selector(|| "feature-errors".into())
                            .size(noshape_ui::glyph_step(17.))
                            .ml(noshape_ui::spaced(1.))
                            .mr(noshape_ui::spaced(9.))
                            .flex_none()
                            // Its middle and the title in the rows' columns.
                            .map(|d| noshape_ui::quiet_sign(d, noshape_ui::glyph_step(17.), -noshape_ui::t().space.xxs, noshape_ui::t().space.xs + noshape_ui::t().space.xxs))
                            .cursor_pointer()
                            .child(crate::assets::icon("regen-error", f32::from(noshape_ui::glyph_step(17.)), cx))
                            .tip(crate::i18n::template("__errorCount__ feature(s) failed to regenerate", &[("errorCount", &errors.to_string())]), crate::ui::TipSide::Right)
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                let next = if this.ui.filter_query.trim() == ":errors" { "" } else { ":errors " };
                                this.set_filter(next, window, cx);
                            })),
                    )
                })
                // (Chrome keeps the space before the ellipsis.)
                // Filtered: "Features (k of N)", truncating (live 564).
                // With the error icon the title no longer fits the default
                // panel width: live shows "Features …" (Chrome keeps the space
                // before its ellipsis; part-studio/94, 570). A wider panel
                // shows it whole (qa4 F16), a narrower one truncates.
                .child({
                    let title = match &filtered_count {
                        // (Other languages: the translated title, truncated where it
                        // meets the icons, live "フィーチ…".)
                        _ if errors > 0 && !noshape_ui::floating() && crate::ui::left_panel_w(self.tab) < crate::ui::left_panel_min_w() + 10. && crate::i18n::current() == crate::i18n::DEFAULT => "Features …".to_string(),
                        Some(k) => format!("Features ({k} of {n_features})"),
                        None => format!("Features ({n_features})"),
                    };
                    let named = format!("features-title {title}");
                    noshape_ui::name_beside(div().debug_selector(move || named), px(noshape_ui::t().space.xs)).min_w_0().truncate().text_size(px(crate::ui::ROW_TEXT)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(title)
                })
                .child(div().flex_1())
                // Live (navigation/301): a version keeps only the timer.
                // Live 10-27: paused regeneration removes New folder.
                .when(!viewing_version && !paused, |d| d.child(
                    // Live (570): new folder and pause are disabled while a
                    // feature dialog is open.
                    header_btn("new-folder-btn", "new-folder", false, cx)
                        .debug_selector(|| "button:New folder".into())
                        .when(dialog_open, |d| d.opacity(noshape_ui::faded(0.4)).cursor_default())
                        // Live2 (11-14): a fifth folder level is refused, the button at 0.5, no message.
                        .when(!dialog_open && !folder_fits, |d| d.opacity(noshape_ui::faded(0.5)).cursor_default())
                        // Live (585–590): "New folder", always enabled; the
                        // "Folder name" popup comes first.
                        .tooltip(crate::ui::tooltip("New folder"))
                        .map(|d| crate::ui_script::mark(d, || "button:New folder".into()))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            // Live (feel/featurelist.json): with only default geometry selected nothing happens.
                            let only_default = this.selected_features.is_empty() && !this.selection.is_empty() && this.selection.iter().all(|r| matches!(r, Reference::Origin | Reference::Plane(_)));
                            let fits = this.studio(cx).is_none_or(|s| s.new_folder_fits(&this.selected_features));
                            if this.edit.is_some() || only_default || !fits {
                                return;
                            }
                            let ids = this.selected_features.clone();
                            this.open_folder_prompt(ids, window, cx)
                        })),
                ))
                // Paused, the banner's buttons leave the mode; the button
                // stays at 0.5 (live 10-27).
                .when(!viewing_version, |d| d.child(
                    header_btn("pause-regen-btn", "pause-regen", false, cx)
                        .when(dialog_open || paused, |d| d.opacity(noshape_ui::faded(if paused { 0.5 } else { 0.4 })).cursor_default())
                        .when(!paused, |d| d.tooltip(crate::ui::tooltip("Enter paused regeneration mode")))
                        .on_click(cx.listener(|this, _: &ClickEvent, w, cx| {
                            if this.edit.is_none() && this.ui.regen_paused.is_none() {
                                this.toggle_pause_regen(w, cx)
                            }
                        })),
                ))
                .child(
                    header_btn("regen-times-btn", "regen-timer", self.ui.show_regen_times, cx)
                        .tooltip(crate::ui::tooltip("Show regeneration times"))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.show_regen_times = !this.ui.show_regen_times;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        head
    }

    /// One feature's row. (Not a cached view of its own: gpui re-renders
    /// every cached view nested in one being re-rendered, here the list's.)
    /// `slot`: its child index in the list and its indent (see `render_feature_row`).
    /// A feature row as a cached view while its state stays (a row click re-rendered and laid out every row:
    /// ~18 ms of a frame with the parts list on cf-straight-spline); a row whose look follows something else
    /// ([`Self::feature_row_key`] `None`) is drawn inline.
    fn feature_row_cached(&mut self, id: FeatureId, slot: (usize, f32), cx: &mut Context<Self>) -> AnyElement {
        let Some(key) = self.feature_row_key(id, slot, cx) else {
            self.row_cache.remove(&id);
            return self.render_feature_row_view(id, slot, cx);
        };
        let row = match self.row_cache.get(&id) {
            Some((k, e)) if *k == key => e.clone(),
            _ => {
                let me = cx.entity();
                let e = crate::cached_slice::Slice::unobserved(&me, move |this: &mut Self, _, cx| {
                    let _t = noshape_render::perf::scope("ps.row_feature");
                    div().size_full().debug_selector(|| format!("feature-row-{id:?}")).child(this.render_feature_row_view(id, slot, cx)).into_any_element()
                }, cx);
                // A document edit (a parameter its tooltip reads) redraws it too.
                crate::cached_slice::Slice::observing(&e, &self.doc, cx);
                self.row_cache.insert(id, (key, e.clone()));
                e
            }
        };
        // Its own size: a cached view's content doesn't hold it open, so in a list taller than its panel the rows shrank
        // to nothing, drawn over each other.
        row.cached(StyleRefinement::default().w_full().h(px(crate::ui::row_h())).flex_none()).into_any_element()
    }

    /// What a feature row shows, as a number; `None` when it follows state outside it (the edited or renamed row,
    /// an open row menu, a drag, the ui-parity driver's marks).
    fn feature_row_key(&self, id: FeatureId, slot: (usize, f32), cx: &App) -> Option<u64> {
        use std::hash::{Hash, Hasher};
        if crate::ui_script::active() || crate::cached_slice::perf_skip("rowcache") || cx.has_active_drag() || self.ui.feature_drop.get().is_some() || self.ui.list_menu.is_some() || self.row_ctx.editing_id == Some(id) || self.renaming.as_ref().is_some_and(|r| r.0 == id) {
            return None;
        }
        let s = self.studio(cx)?;
        let i = s.features.iter().position(|f| f.id == id)?;
        let f = &s.features[i];
        let mut h = std::hash::DefaultHasher::new();
        (i, slot.0, slot.1.to_bits(), self.ui.row_tip_target_held.as_ref().is_some_and(|(t, _)| *t == id)).hash(&mut h);
        // What the row shows of the regenerated display (not the display itself: a dialog's preview regenerates
        // without changing most rows).
        if let Some(st) = self.display.feature_state(id) {
            (format!("{:?}", st.status), &st.message, st.underdefined, st.missing).hash(&mut h);
        }
        self.display.derived_sketches.iter().filter(|(d, _)| *d == id).count().hash(&mut h);
        self.display.planes.iter().filter(|p| p.reference.depends_on() == Some(id)).count().hash(&mut h);
        let rc = &self.row_ctx;
        (rc.makes_faces.contains(&id), rc.sketches.contains(&id), rc.planes.contains(&id), rc.appearances.contains(&id)).hash(&mut h);
        if f.type_id == "sketch" {
            format!("{:?}", self.sketch_swatch(id, cx)).hash(&mut h);
        }
        (f.name.as_str(), f.type_id.as_str(), f.suppressed, self.feature_hidden(f, cx), f.suppression_expr.is_some(), self.shown_feature_name(f, cx)).hash(&mut h);
        if s.configuration.configured.iter().any(|c| c.feature == id) {
            format!("{:?}", self.current_config(s)).hash(&mut h);
        }
        // The selection's size only shows on a selected row (its drag pill's "2 items").
        let selected = self.selected_features.contains(&id) || self.row_ctx.picked.contains(&id);
        (i >= self.row_ctx.rollback, self.rolled_to(id, cx), selected, selected.then_some(self.selected_features.len())).hash(&mut h);
        (self.row_ctx.related.contains(&id), self.row_ctx.pending.contains(&id), self.ui.derived_open.contains(&id), self.ui.outdated_linked.contains(&id)).hash(&mut h);
        // The open dialog shows in a row only through these two (the edited row itself is drawn inline).
        self.edit_uses(id, cx).hash(&mut h);
        Some(h.finish())
    }

    fn render_feature_row_view(&mut self, id: FeatureId, slot: (usize, f32), cx: &mut Context<Self>) -> AnyElement {
        let Some((i, f)) = self.studio(cx).and_then(|s| s.features.iter().position(|f| f.id == id).map(|i| (i, s.features[i].clone()))) else {
            return div().into_any_element();
        };
        let (rolled_back, editing) = (i >= self.row_ctx.rollback, self.row_ctx.editing_id == Some(id));
        let row = test_named(self.render_feature_row(i, &f, rolled_back, editing, slot, cx), || format!("feature:{}", f.name));
        if !crate::ui_script::active() {
            return row;
        }
        // The parity suite clicks a row by its name or by what it shows ("#w = 2 mm", "uF uip Feature 1").
        let (shown, listed) = (self.shown_feature_name(&f, cx), self.script_feature_name(&f, cx));
        let row = crate::ui_script::wrap_row(crate::ui_script::wrap_row(row, || format!("feature:{}", f.name)), || format!("feature:{shown}"));
        if listed == shown {
            return row;
        }
        crate::ui_script::wrap_row(row, || format!("feature:{listed}"))
    }

    /// A row of the parts list: click selects (or feeds a dialog's part
    /// field), hover highlights the part, the eye hides or shows it, and the
    /// context menu has Onshape's part commands.
    /// A part row's (selected, related): a part picked in the open dialog's active field is selected in the list too
    /// (live part-studio/440; not while another field is active, psui/m-03); related (live 10-27
    /// `related-highlight`) is the part of a selected face, edge or vertex, or one a selected feature made.
    fn part_row_flags(&self, b: &noshape_model::display::BodyDisplay, cx: &App) -> (bool, bool) {
        let r = Reference::Body(b.id.clone());
        let selected = match &self.edit {
            Some(e) => e.dialog.read(cx).active_refs().contains(&r),
            None => self.selection.contains(&r),
        };
        // In a dialog, the part a field's face or edge belongs to (live workflow 21, qa PARTS-ROW-OF-PICK: Helix's face); not
        // a sheet metal part's, whose picks live resolves to the Sheet metal model (workflows-1123 01-03, qa
        // PARTS-ROW-OF-PICK-SHEET-METAL).
        let sheet_metal = || self.context.iter().chain(self.ui.before_context.as_ref()).any(|c| c.sheet_metal.contains_key(&b.id));
        let related = !selected
            && match &self.edit {
                Some(e) => e.dialog.read(cx).active_refs().iter().any(|s| !matches!(s, Reference::Body(_)) && self.body_of_input(s).as_ref() == Some(&b.id)) && !sheet_metal(),
                None => self.selection.iter().any(|s| !matches!(s, Reference::Body(_)) && self.body_of(s).as_ref() == Some(&b.id)) || self.selected_features.contains(&b.id.feature),
            };
        (selected, related)
    }

    /// The part a dialog field's face, edge or vertex is on, also when the preview consumed it (a filleted edge): then
    /// the part holding a face next to it.
    fn body_of_input(&self, r: &Reference) -> Option<BodyId> {
        self.body_of(r).or_else(|| {
            let faces: &[Arc<TopoName>] = match r {
                Reference::Edge(TopoName::Edge { faces, .. }) => faces,
                Reference::Vertex(TopoName::Vertex { faces, .. }) => faces,
                _ => return None,
            };
            faces.iter().find_map(|f| self.body_of(&Reference::Face((**f).clone())))
        })
    }

    /// A part the open dialog's feature makes (its preview's): its row's name bold (live workflow 21 step 14, the Revolve
    /// preview's new Part 1).
    fn part_row_new(&self, b: &noshape_model::display::BodyDisplay, cx: &App) -> bool {
        self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.id == b.id.feature)
    }

    /// The parts the open dialog's feature makes have no eye, the others keep theirs (live hm0101-parteye-open, -other).
    fn part_row_eye(&self, b: &noshape_model::display::BodyDisplay, cx: &App) -> bool {
        !self.part_row_new(b, cx)
    }

    /// A part row as a cached view while its state stays (as [`Self::feature_row_cached`]).
    fn part_row_cached(&mut self, b: &noshape_model::display::BodyDisplay, cx: &mut Context<Self>) -> AnyElement {
        let Some(key) = self.part_row_key(b, cx) else {
            self.part_row_cache.remove(&b.id);
            return self.render_part_row(b, cx);
        };
        let id = b.id.clone();
        let row = match self.part_row_cache.get(&id) {
            Some((k, e)) if *k == key => e.clone(),
            _ => {
                let me = cx.entity();
                let id2 = id.clone();
                let e = crate::cached_slice::Slice::unobserved(
                    &me,
                    move |this: &mut Self, _, cx| {
                        let _t = noshape_render::perf::scope("ps.row_part");
                        let d = this.display.clone();
                        // Full width: a cached view's content is laid out on its own, and sized to itself otherwise
                        // (the hover ended at the eye, the eye after the name).
                        let row = match d.body(&id2) {
                            Some(b) => this.render_part_row(b, cx),
                            None => div().into_any_element(),
                        };
                        let key = id2.clone();
                        div().size_full().debug_selector(move || format!("part-row-{key}")).child(row).into_any_element()
                    },
                    cx,
                );
                crate::cached_slice::Slice::observing(&e, &self.doc, cx);
                self.part_row_cache.insert(id, (key, e.clone()));
                e
            }
        };
        row.cached(StyleRefinement::default().w_full().h(px(crate::ui::row_h())).flex_none()).into_any_element()
    }

    /// What a part row shows, as a number; `None` while it is renamed, dragged over or marked for the ui-parity driver.
    fn part_row_key(&self, b: &noshape_model::display::BodyDisplay, cx: &App) -> Option<u64> {
        use std::hash::{Hash, Hasher};
        if crate::ui_script::active() || crate::cached_slice::perf_skip("rowcache") || cx.has_active_drag() || self.ui.part_renaming.as_ref().is_some_and(|(x, ..)| *x == b.id) {
            return None;
        }
        let mut h = std::hash::DefaultHasher::new();
        // What the row shows of its body (not the display itself: a dialog's preview regenerates without changing it).
        (&b.id, &b.name, b.hidden, format!("{:?}", b.kind), b.composite.is_some(), b.is_mesh, self.display.bodies.len() > 1).hash(&mut h);
        (self.part_row_flags(b, cx), self.part_row_new(b, cx), self.part_row_eye(b, cx), self.show_part_props(cx)).hash(&mut h);
        let props = self.studio(cx).and_then(|s| s.part_properties.get(&b.id)).map(|p| format!("{p:?}"));
        props.hash(&mut h);
        if let Some(pn) = self.studio(cx).and_then(|s| s.part_properties.get(&b.id)).and_then(|p| p.part_number.clone()).filter(|p| !p.is_empty()) {
            crate::part_studio_hooks::release_log(self.doc.read(cx)).revisions(&pn).len().hash(&mut h);
        }
        Some(h.finish())
    }

    fn render_part_row(&self, b: &noshape_model::display::BodyDisplay, cx: &mut Context<Self>) -> AnyElement {
        let show_props = self.show_part_props(cx);
        let r = Reference::Body(b.id.clone());
        let (selected, related) = self.part_row_flags(b, cx);
        let new = self.part_row_new(b, cx);
        let hidden = b.hidden;
        let (id1, id2, id3) = (b.id.clone(), b.id.clone(), b.id.clone());
        let r_hover = r.clone();
        let view = cx.entity();
        let part_name = b.name.clone();
        let several_parts = self.display.bodies.len() > 1;
        // Live 1714: a composite part's, a surface's or a curve's row has no
        // Copy <name> and no Hide other / all parts; a curve's no Export….
        let solid_part = b.kind == noshape_model::display::BodyKind::Solid && b.composite.is_none();
        let curve = b.kind == noshape_model::display::BodyKind::Wire;
        // Release…: the part's number and whether it has released revisions.
        // Its own part number, else the one it was released with (the workspace's part keeps none after a release:
        // its menu still has Revision history…, live2 feel/release/part-menu-after-release.png).
        let log = crate::part_studio_hooks::release_log(self.doc.read(cx));
        let part_number = self.studio(cx).and_then(|s| s.part_properties.get(&b.id)).and_then(|p| p.part_number.clone()).filter(|p| !p.is_empty()).or_else(|| log.part_number_released(self.tab, Some(&b.id)));
        // A configured Part Studio (a List input): its parts' menus have Release all configurations… (live release-gaps-1118).
        let configured = self.studio(cx).is_some_and(|s| s.configuration.inputs.iter().any(|i| matches!(i.kind, noshape_model::configuration::ConfigInputKind::List { .. })));
        let part_icon = match b.kind {
            _ if b.composite.is_some() => "composite-part",
            // Onshape's svg-icon-part-mesh (live G27).
            _ if b.is_mesh => "part-mesh",
            noshape_model::display::BodyKind::Surface => "surface-body",
            noshape_model::display::BodyKind::Wire => "wire-body",
            _ => "part",
        };
        let renaming = self.ui.part_renaming.as_ref().is_some_and(|(x, ..)| *x == b.id);
        // Its eye hidden while its menu is open (live2 nav-feel-1119).
        let menu_open = self.ui.menu_ref.as_ref() == Some(&r_hover);
        // Live (selection/09, part-studio/450): the band spans the list with
        // the content indented 18 px, 24 px tall, 5 px short of the edge; the rows 26 px apart (live DOM, qa wf23b 17
        // s11). The clicked row keeps its tooltip (qa wf23b 17 s11).
        // While renaming the row is white with no hover fill: `tree_row` gets
        // `selected` so it sets no hover style (a second `.hover` panics, CRASH1).
        // The name's tooltip right of the row, centred on it, as a feature row's (live list-1119 4; it showed under
        // the pointer); a composite adds "(open|closed) (N parts)" (live dom/partslist-composite-open.txt).
        let tip = match &b.composite {
            Some(c) => format!("{} {}", b.name, crate::i18n::tr_filled(&if c.closed { format!("(closed) ({} parts)", c.members.len()) } else { format!("(open) ({} parts)", c.members.len()) })),
            None => b.name.clone(),
        };
        // A part with a material adds it in angle brackets (live2 pp467-material-where s12: "Part 1 <ABS>").
        let tip = match self.studio(cx).and_then(|s| s.part_properties.get(&b.id)).and_then(|p| p.material.as_deref()) {
            Some(m) => format!("{tip} <{m}>"),
            None => tip,
        };
        // A hidden part's adds "(Hidden)", as a feature row's (live2 ev1214-session-feature-list-parts s24: "Part 2 (Hidden)").
        let tip = if hidden { format!("{tip} (Hidden)") } else { tip };
        crate::ui::with_list_row_tooltip(crate::ui::tree_row(SharedString::from(format!("part-{}", b.id)), selected || renaming), tip)
            .debug_selector({
                let name = b.name.clone();
                move || format!("part-band:{name}")
            })
            .pl(noshape_ui::tree_side(23., 1))
            .mr(px(noshape_ui::list_end()))
            .group("part-row")
            // Live `related-highlight`: #ECF0F4 with a 1 px #90CEF1 line under it.
            .when(related, |d| crate::ui::related_line(d.bg(noshape_ui::role::state_related())))
            .when(menu_open && !selected, |d| d.bg(noshape_ui::role::row_hover()))
            .when(renaming, |d| d.bg(noshape_ui::sheet(noshape_ui::role::surface_panel())))
            .when(hidden, |d| d.text_color(noshape_ui::role::text_faint()))
            .child(crate::ui::tree_icon(part_icon, hidden, cx))
            .child(match self.ui.part_renaming.as_ref().filter(|(x, ..)| *x == b.id).map(|(_, st, _)| st.clone()) {
                // Live: a white input with a 1 px rgb(22,81,176) border, 13.33 px.
                Some(st) => div()
                    .flex_1()
                    .h(noshape_ui::sm(24.))
                    .mr(noshape_ui::spaced(-3.))
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(noshape_ui::role::accent_fill())
                    .bg(noshape_ui::role::surface_panel())
                    .map(noshape_ui::rename_box)
                    // A press anywhere else blurs the input, which commits (live2 parts-list-1118: "Bar", then a click away).
                    .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        if this.ui.part_renaming.is_some() {
                            this.commit_part_rename(cx);
                            let fh = this.focus.clone();
                            window.focus(&fh, cx);
                        }
                    }))
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                        if ev.keystroke.key == "escape" {
                            this.ui.part_renaming = None;
                            cx.stop_propagation();
                            cx.notify();
                        }
                    }))
                    .child(gpui_kit::component::input::Input::new(&st).appearance(false).xsmall().text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::field_side(4.)))
                    .into_any_element(),
                None => div()
                    .id(SharedString::from(format!("part-name-{}", b.id)))
                    .relative()
                    // With the properties shown the name is as wide as its text and the pills follow it (live
                    // "psui (2026-10-28, P1) part-studio 7.7").
                    .when(!show_props, |d| d.flex_1())
                    .when(show_props, |d| d.min_w_0().flex_shrink(1.))
                    .truncate()
                    .when(new, |d| d.font_weight(noshape_ui::bold()))
                    .child(crate::ui::user_text(b.name.clone()))
                    .into_any_element(),
            })
            // Parts list properties (live "psui (2026-10-28, P1) part-studio 7.7"): after the name, the part
            // number in a #d7d7d7 pill (if set; 20 px high as the state's, live rn-1222-1223 pl2.json), the state in a #eeeeee pill (always, "In progress" by default) and
            // the revision in parentheses (if set), each ellipsised on its own; the eye stays at the right end.
            .when(show_props, |d| {
                let props = self.studio(cx).and_then(|s| s.part_properties.get(&b.id)).cloned().unwrap_or_default();
                let pill = |text: String, fill: Rgba, right: f32| {
                    div().ml(noshape_ui::spaced(4.)).h(noshape_ui::xs(20.)).pl(noshape_ui::spaced(4.)).pr(noshape_ui::spaced(right)).min_w_0().flex_shrink(1.).flex().items_center().rounded(noshape_ui::corner(3.)).bg(fill).text_color(noshape_ui::role::text_primary()).map(noshape_ui::tag).child(div().truncate().child(crate::ui::user_text(text)))
                };
                d.when_some(props.part_number.filter(|t| !t.is_empty()), |d, t| d.child(pill(t, noshape_ui::role::row_number(), 4.)))
                    .child(pill(props.meta.state.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| "In progress".into()), noshape_ui::role::surface_well(), 3.).debug_selector({
                        let id = b.id.clone();
                        move || format!("part-state-{id}")
                    }))
                    .when_some(props.revision.filter(|t| !t.is_empty()), |d, t| d.child(div().ml(noshape_ui::spaced(4.)).min_w_0().flex_shrink(1.).truncate().text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(format!("({t})")))))
                    .child(div().flex_1())
            })
            .when(!menu_open && self.part_row_eye(b, cx), |row| row.child(
                div()
                    .id(SharedString::from(format!("part-eye-{}", b.id)))
                    .debug_selector({
                        let id = b.id.clone();
                        move || format!("part-eye-{id}")
                    })
                    .map(|d| crate::ui_script::mark(d, || format!("button:eye-part:{}", b.name)))
                    .map(|d| noshape_ui::row_end(d, noshape_ui::spaced(9.), noshape_ui::spaced(3.), crate::assets::icon(if hidden { "eye-off" } else { "eye" }, noshape_ui::eye_size(16.).into(), cx)))
                    .when(renaming, |d| d.hidden())
                    .when(!hidden, |d| crate::ui::hover_reveal(d, "part-row"))
                    .cursor_pointer()
                    .tooltip(crate::ui::tooltip(format!("{} {}", if hidden { "Show" } else { "Hide" }, b.name)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.set_part_hidden(&id3, !hidden, cx);
                    })),
            ))
            // A key doesn't end the hover (a browser keeps :hover while typing: live parts-row-dblclick-rename-escape's Y
            // hides the part under the pointer after B, o, d); the pointer leaving the row does.
            .hover_listener_mode(gpui_kit::HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                this.hover_from_row(&r_hover, *h, cx);
            }))
            // Live (ui-parity parts-row-dblclick, feel/featurelist.json): a double-click is two clicks, no rename (only the
            // menu's Rename renames). Shift takes the range from the last part clicked; without one it does nothing.
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                // The list has the keyboard, as after a feature row's click (live parts-row-dblclick-rename-escape:
                // Y then hides the part under the pointer).
                if this.edit.is_none() {
                    window.focus(&this.ui.list_focus, cx);
                }
                // Section view open: the row goes into Items when that field is active, and is ignored with Section
                // planes active (live section-view-exclude-part / -include-tab-part: nothing selected).
                if let Some(items_active) = this.ui.section_dialog.as_ref().map(|d| d.items_active) {
                    if items_active {
                        this.section_pick(&Reference::Body(id1.clone()), window, cx);
                    }
                    return;
                }
                // Shift with no part clicked before selects nothing (with a feature last clicked, or none: live).
                let shift = ev.modifiers().shift && this.edit.is_none();
                if shift && this.ui.part_anchor.is_none() {
                    return;
                }
                if shift && this.ui.part_anchor.is_some() {
                    this.select_part_range(&id1, cx);
                } else {
                    this.ui.part_anchor = Some(id1.clone());
                    this.ui.anchor = None;
                    let takes = this.edit.as_ref().and_then(|e| e.dialog.read(cx).active_filter()).map(|(_, f, _)| this.takes_body(&id1, f));
                    this.pick_body(id1.clone(), cx);
                    // Live (ui-parity boolean-subtract): a part picked from the list into a dialog gives the keyboard
                    // back to its active selection field (a list row takes no focus, unlike the graphics); a field
                    // that refuses parts is left without it (live cs105-feature-list s14: Vertices).
                    if let (Some(e), Some(takes)) = (&this.edit, takes) {
                        e.dialog.update(cx, |d, _| d.keyboard_left = !takes);
                    }
                }
            }))
            .os_context_menu(move |menu, _, cx| {
                let menu = Self::escape_closes_dialog(menu, &view);
                let b = id2.clone();
                view.update(cx, |this, cx| this.hold_menu_row(Reference::Body(b.clone()), cx));
                let item = |label: &str, f: ViewAction| {
                    let v = view.clone();
                    crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, w, cx| v.update(cx, |this, cx| f(this, w, cx)))
                };
                // Live (qa4 r4 s5, feel/featurelist.json): several parts selected (the right-clicked one counts) get the
                // parts menu; a part with features or sketches selected gets its own menu without Copy <part>; a face,
                // edge or vertex selected keeps Copy <part> and Where used… (live part-menu-edit-material).
                // Live everyday-1125: with a material, "Edit material…" and "Show center of mass" (after Hide).
                let (has_material, com_shown) = {
                    let this = view.read(cx);
                    (this.studio(cx).and_then(|s| s.part_properties.get(&b)).is_some_and(|p| p.material.is_some()), this.ui.com.as_ref().is_some_and(|(c, _)| *c == b))
                };
                let (parts, others, row_with_more) = {
                    let this = view.read(cx);
                    let mut parts: Vec<BodyId> = this.selection.iter().filter_map(|r| if let Reference::Body(x) = r { Some(x.clone()) } else { None }).collect();
                    if !parts.contains(&b) {
                        parts.push(b.clone());
                    }
                    // The row selected with a face of it: no Copy Part 1 (live cm1216-part-row s40; a face alone keeps it).
                    let row_with_more = this.selection.contains(&Reference::Body(b.clone())) && this.selection.len() > 1;
                    (parts, !this.selected_features.is_empty() || this.selection.iter().any(|r| !matches!(r, Reference::Body(_) | Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_))), row_with_more)
                };
                if parts.len() > 1 {
                    let left_out = view.read(cx).display.bodies.len() > parts.len();
                    return several_parts_menu(menu, &view, parts, left_out);
                }
                // A feature dialog open (live hm1230-hideopen-ex1): Where used… and Zoom to selection alone.
                if view.read(cx).edit.is_some() && view.read(cx).sketch.is_none() {
                    let (used, zoomed) = (b.clone(), b);
                    return menu
                        .item(item("Where used…", Box::new(move |this, _, cx| this.open_where_used(used.clone(), cx))).icon_name("menu-where-used"))
                        .item(item("Zoom to selection", Box::new(move |this, _, cx| this.zoom_to(vec![Reference::Body(zoomed.clone())], cx))));
                }
                // Commands apply to every selected part when the row is selected.
                let targets = move |this: &PartStudioView, b: &BodyId| -> Vec<BodyId> {
                    let sel: Vec<BodyId> = this.selection.iter().filter_map(|r| match r {
                        Reference::Body(x) => Some(x.clone()),
                        _ => None,
                    }).collect();
                    if sel.contains(b) { sel } else { vec![b.clone()] }
                };
                // Onshape (live) parts list menu order.
                let (b1, b2, b3, b4, b5, b7, b8, b9) = (b.clone(), b.clone(), b.clone(), b.clone(), b.clone(), b.clone(), b.clone(), b.clone());
                let (b10, b11, b12) = (b.clone(), b.clone(), b.clone());
                let mut m = menu
                    .item(item("Rename", Box::new(move |this, w, cx| this.start_part_rename(b1.clone(), w, cx))))
                    .item(item("Properties…", Box::new(move |this, w, cx| this.open_part_meta(b2.clone(), w, cx))))
                    .item({
                        let open: ViewAction = Box::new(move |this, w, cx| {
                            let t = targets(this, &b3);
                            this.open_material_panel(t, w, cx);
                        });
                        if has_material { item("Edit material…", open) } else { item("Assign material…", open) }
                    })
                    .item(item("Edit appearance…", Box::new(move |this, w, cx| {
                        let t = targets(this, &b4);
                        // Live (ui-parity parts-row-edit-appearance): the parts edited are selected.
                        this.selection = t.iter().cloned().map(Reference::Body).collect();
                        this.edit_appearance(appearance::EditTarget::Parts(t), w, cx);
                    })))
                    .separator()
                    .item(item("Copy here…", Box::new({
                        let b = b.clone();
                        move |this, w, cx| {
                            let t = targets(this, &b);
                            this.copy_here(t, w, cx);
                        }
                    })))
                    // Copy Part N (live: right after Copy here…).
                    .when(solid_part && !others && !row_with_more, |m| m.item(item(&format!("Copy {part_name}"), Box::new({
                        let b = b.clone();
                        move |this, _, cx| this.copy_part(b.clone(), cx)
                    })).icon_name("menu-copy")))
                    .separator()
                    .item(item(&format!("Create Drawing of {part_name}…"), Box::new(move |this, w, cx| {
                        let source = Some(noshape_model::drawing::create::DrawingSource { tab: this.tab, part: Some(b10.clone()), config: Default::default(), sketch: None, flat: false });
                        let name = this.display.body(&b10).map(|d| d.name.clone());
                        crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name }, w, cx);
                    })).icon_name("menu-create-drawing"))
                    .when(!curve, |m| m.item(item("Export…", Box::new(move |this, w, cx| {
                        let t = targets(this, &b12);
                        this.open_export_dialog(t, w, cx);
                    }))))
                    // Live (Professional, part-menu-release-workflows-off): Where used… after Export…, for one part.
                    .when(!others, |m| m.item(item("Where used…", Box::new({
                        let b = b.clone();
                        move |this, _, cx| this.open_where_used(b.clone(), cx)
                    })).icon_name("menu-where-used")))
                    // Live: Release… after Export… (the selected parts); none with managed workflows off.
                    .when(noshape_ops::release_settings::managed_workflows(), |m| m.item(item("Release…", Box::new({
                        let b = b.clone();
                        move |this, w, cx| {
                            let t = targets(this, &b);
                            let names: Vec<String> = t.iter().map(|id| this.display.body(id).map(|d| d.name.clone()).unwrap_or_default()).collect();
                            let items = crate::part_studio_hooks::release_part_items(this.doc.read(cx), this.tab, &t, &names, &this.config_values);
                            crate::part_studio_hooks::open_release_candidate(this.doc.clone(), items, w, cx);
                        }
                    }))))
                    // Live (release-gaps-1118): right after Release…, one part, a configured Part Studio: the same dialog with
                    // one row per configuration.
                    .when(noshape_ops::release_settings::managed_workflows() && !others && configured, |m| m.item(item("Release all configurations…", Box::new({
                        let id = b.clone();
                        let name = part_name.clone();
                        move |this, w, cx| {
                            let items = noshape_ops::release::all_configuration_items(&this.doc.read(cx).session, this.tab, &id, &name);
                            crate::part_studio_hooks::open_release_candidate(this.doc.clone(), items, w, cx);
                        }
                    }))));
                // Live (Professional, rel-rc-dialog): a part's menu has Revision history… after Release… whenever
                // managed workflows are on, released or not.
                if !others && noshape_ops::release_settings::managed_workflows() {
                    let pn = part_number.clone().unwrap_or_default();
                    m = m.item(item("Revision history…", Box::new(move |this, w, cx| crate::part_studio_hooks::open_revision_history(this.doc.clone(), pn.clone(), w, cx))));
                }
                m = m
                    .separator()
                    .item(item(if hidden { "Show" } else { "Hide" }, Box::new(move |this, _, cx| {
                        let t: Vec<Reference> = targets(this, &b5).into_iter().map(Reference::Body).collect();
                        this.set_visibility(&t, !hidden, cx);
                    })).icon_name(if hidden { "eye" } else { "eye-off" }));
                // Live (live2 view-tools-1118): a hidden part's menu has Show all parts after Show instead.
                if hidden {
                    m = m.item(item("Show all parts", Box::new(|this, _, cx| this.show_all_parts(cx))));
                }
                // Live (qa5 MENU1, part-studio/1624): with several parts,
                // Hide other parts and Hide all parts follow.
                if several_parts && solid_part && !hidden {
                    let keep = b.clone();
                    m = m
                        .item(item(&crate::i18n::template("Hide other __label__", &[("label", "parts")]), Box::new(move |this, _, cx| {
                            let keep = targets(this, &keep);
                            let others: Vec<Reference> = this.display.bodies.iter().filter(|d| !keep.contains(&d.id)).map(|d| Reference::Body(d.id.clone())).collect();
                            this.set_visibility(&others, true, cx);
                        })))
                        .item(item(&crate::i18n::template("Hide all __label__", &[("label", "parts")]), Box::new(|this, _, cx| {
                            let all: Vec<Reference> = this.display.bodies.iter().map(|d| Reference::Body(d.id.clone())).collect();
                            this.set_visibility(&all, true, cx);
                        })));
                }
                if has_material {
                    let bm = b.clone();
                    m = m.item(item(if com_shown { "Hide center of mass" } else { "Show center of mass" }, Box::new(move |this, _, cx| this.toggle_center_of_mass(&bm, cx))).icon_name("com-indicator"));
                }
                m = m
                    .item(item("Isolate…", Box::new(move |this, w, cx| {
                        this.selection = targets(this, &b7).into_iter().map(Reference::Body).collect();
                        this.hover = None;
                        this.isolate(behaviors::IsolateMode::Isolate, w, cx);
                    })))
                    .item(item("Make transparent…", Box::new(move |this, w, cx| {
                        this.selection = targets(this, &b8).into_iter().map(Reference::Body).collect();
                        this.hover = None;
                        this.isolate(behaviors::IsolateMode::Transparent, w, cx);
                    })))
                    .separator()
                    // (The right-clicked part zoomed to, the selection as it was: live zoom-to-selection-feature-part-high-quality s8.)
                    .item(item("Zoom to selection", Box::new(move |this, _, cx| {
                        let t = targets(this, &b9).into_iter().map(Reference::Body).collect();
                        this.zoom_to(t, cx);
                    })));
                m.separator().item(item("Delete…", Box::new(move |this, w, cx| {
                    // Live (qa5 DEL2, part-studio/1627): the "Delete part 1"
                    // dialog with the parts prefilled; ✓ commits.
                    this.selection = targets(this, &b11).into_iter().map(Reference::Body).collect();
                    this.start_feature("deleteBodies", w, cx);
                })).icon_name("menu-delete"))
            })
            .into_any_element()
    }

    /// The header's New folder: the "Folder name" popup, "New folder"
    /// selected (live 586).
    fn open_folder_prompt(&mut self, ids: Vec<FeatureId>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_folder_prompt_for(FolderTarget::Features(ids), window, cx);
    }

    fn open_folder_prompt_for(&mut self, target: FolderTarget, window: &mut Window, cx: &mut Context<Self>) {
        let name = match &target {
            FolderTarget::Part(b) => self.display.body(b).map(|b| b.name.clone()).unwrap_or_default(),
            FolderTarget::Appearance(i) => self.studio(cx).and_then(|s| noshape_ops::appearance::face_appearance_name(&s.appearances, *i)).unwrap_or_default(),
            _ => noshape_ops::studio::NEW_FOLDER_NAME.to_string(),
        };
        let st = cx.new(|cx| gpui_kit::component::input::InputState::new(window, cx).default_value(name));
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, _, ev: &gpui_kit::component::input::InputEvent, window, cx| {
            if matches!(ev, gpui_kit::component::input::InputEvent::PressEnter { .. }) {
                this.commit_folder_prompt(window, cx);
            }
        });
        self.folder_prompt = Some((st, target, sub));
        cx.notify();
    }

    /// ✓ / Enter: an empty folder at the rollback bar, or the selection wrapped.
    fn commit_folder_prompt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((st, target, _)) = self.folder_prompt.take() else { return };
        let name = st.read(cx).value().to_string();
        if let FolderTarget::Appearance(i) = &target {
            let (i, text) = (*i, name.trim().to_string());
            let old = self.studio(cx).and_then(|s| noshape_ops::appearance::face_appearance_name(&s.appearances, i));
            if !text.is_empty() && old.as_deref() != Some(text.as_str()) {
                self.doc.update(cx, |doc, cx| {
                    doc.edit_studio(self.tab, noshape_ops::appearance::RENAME_APPEARANCE, cx, |ps| {
                        if let Some(a) = ps.appearances.get_mut(i) {
                            a.name = Some(text.clone());
                        }
                    });
                });
            }
            let fh = self.focus.clone();
            window.focus(&fh, cx);
            cx.notify();
            return;
        }
        if let FolderTarget::Part(b) = &target {
            let text = name.trim();
            if !text.is_empty() && self.display.body(b).is_some_and(|x| x.name != text) {
                let pieces = &self.display.pieces;
                self.doc.update(cx, |doc, cx| {
                    doc.edit_studio(self.tab, &noshape_ops::studio::rename_part_description(text), cx, |ps| noshape_ops::studio::rename_part(ps, b, text, pieces));
                });
            }
            let fh = self.focus.clone();
            window.focus(&fh, cx);
            cx.notify();
            return;
        }
        let made = self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, noshape_ops::studio::ADD_FOLDER_DESCRIPTION, cx, |ps| match &target {
                FolderTarget::Features(ids) => Some(noshape_ops::studio::add_folder(ps, ids, &name)),
                FolderTarget::Folder(f) => {
                    let name = name.trim();
                    ps.wrap_folder(*f, if name.is_empty() { noshape_ops::studio::NEW_FOLDER_NAME } else { name }.to_string())
                }
                FolderTarget::Part(_) | FolderTarget::Appearance(_) => None,
            })
        });
        // Live selects the new folder alone, whatever its name (folder-default-1128, fl-folder-menu s6); an empty
        // folder holds nothing selected: no highlight (live feature-list-new-folder-empty).
        let empty = matches!(&target, FolderTarget::Features(ids) if ids.is_empty());
        let features = matches!(&target, FolderTarget::Features(_));
        self.ui.selected_folder = None;
        self.ui.fresh_folder = made.flatten().filter(|_| !empty);
        if let Some(id) = self.ui.fresh_folder.filter(|_| features) {
            self.ui.fresh_folder = None;
            self.ui.selected_folder = Some(id);
            self.selection.clear();
            self.selected_features.clear();
            self.refresh_scene(false, cx);
        }
        let fh = self.focus.clone();
        window.focus(&fh, cx);
        cx.notify();
    }

    /// The 220 px "Folder name" ✓ ✕ popup right of the list, level with the
    /// row above it (live 586, 589).
    fn render_folder_prompt(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(popup) = self.name_prompt(cx) else { return div().into_any_element() };
        // A zero-height box under the anchor row; the popup rises beside it.
        div().relative().w_full().h_0().child(div().absolute().left_full().top(px(-crate::ui::row_h())).size_0().child(deferred(anchored().snap_to_window().child(popup)).with_priority(5))).into_any_element()
    }

    /// The popup itself: "Folder name", or "Rename" for a part.
    fn name_prompt(&mut self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let (st, target, _) = self.folder_prompt.as_ref()?;
        let title = if matches!(target, FolderTarget::Part(_) | FolderTarget::Appearance(_)) { "Rename" } else { "Folder name" };
        let popup = v_flex()
            .id("folder-prompt")
            .occlude()
            .bg(noshape_ui::role::surface_panel())
            .shadow(noshape_ui::menu_shadow())
            .map(|d| noshape_ui::narrow_popup(d, 220.))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                if e.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.folder_prompt = None;
                    let fh = this.focus.clone();
                    window.focus(&fh, cx);
                    cx.notify();
                }
            }))
            .child(
                noshape_ui::narrow_header()
                    .child(noshape_ui::form_title(div()).text_color(noshape_ui::role::text_primary()).child(title))
                    .child(div().id("folder-ok").map(|d| noshape_ui::accept_box(d, false, false)).cursor_pointer().child(noshape_ui::accept_sign(crate::ui::glyph("check", 16., noshape_ui::role::text_on_accent()))).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.commit_folder_prompt(window, cx))))
                    .child(div().id("folder-cancel").map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., noshape_ui::role::text_refused()))).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.folder_prompt = None;
                        let fh = this.focus.clone();
                        window.focus(&fh, cx);
                        cx.notify();
                    }))),
            )
            .child(div().my(noshape_ui::spaced(6.)).mx(noshape_ui::inset(6.)).border_1().border_color(noshape_ui::role::accent_fill()).map(noshape_ui::input_box).map(|d| crate::ui_script::mark(d, move || format!("field:{title}"))).child(gpui_kit::component::input::Input::new(st).small().appearance(false).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_strong()).pl(noshape_ui::spaced(6.))));
        Some(popup)
    }

    /// A sketch listed under its Derived row (live part-studio/1582): the
    /// sketch icon and name, 12 px in; a click selects the sketch.
    fn render_derived_sketch_row(&self, id: FeatureId, copy: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(sk) = self.display.sketches.iter().find(|s| s.feature == id) else { return div().h(px(crate::ui::row_h())).into_any_element() };
        let r = Reference::Sketch(id);
        let selected = self.selection.contains(&r);
        crate::ui::tree_row(SharedString::from(format!("dsk-{id}-{copy}")), selected)
            // Live 1582: the sketch icon at x 66, the name at 86.
            .pl(noshape_ui::tree_side(23., 1))
            .mr(px(noshape_ui::list_end()))
            .pr(noshape_ui::spaced(11.))
            .child(div().flex_none().child(crate::ui::tree_icon(&feature_icon("sketch"), sk.hidden, cx)))
            .child(div().flex_1().truncate().child(crate::ui::user_text(sk.name.clone())))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.selection = vec![r.clone()];
                this.refresh_scene(false, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    /// A FeatureScript feature's plane under its open row (live 11-02): grey, the plane icon and "Plane n"; the
    /// eye on hover hides or shows it alone; its menu is a plane's (New sketch…, Size to Part Studio | Hide /
    /// Show | Hide other planes, Hide all planes | Section view… | Zoom to selection, View normal to).
    fn render_construction_plane_row(&self, r: Reference, cx: &mut Context<Self>) -> AnyElement {
        let Some(pl) = self.display.planes.iter().find(|p| p.reference == r) else { return div().h(px(crate::ui::row_h())).into_any_element() };
        // Live 11-02: the eye, tooltip and menu follow the plane's own state ("Plane 1 (Hidden)"), the grey its
        // being drawn (not while its feature is hidden).
        let dimmed = pl.hidden;
        let hidden = self.studio(cx).is_some_and(|s| s.hidden_defaults.contains(&r));
        let selected = self.selection.contains(&r);
        let name = pl.name.clone();
        let tip = if hidden { format!("{name} (Hidden)") } else { name.clone() };
        // Its eye's own, as a part's (live2 ev1214-timing-view-tooltip-hover-dialog s129: "Hide Top").
        let eye_tip = format!("{} {name}", if hidden { "Show" } else { "Hide" });
        let key = noshape_ops::refs::to_id(&r);
        let view = cx.entity();
        let (r_hover, r_click, r_eye) = (r.clone(), r.clone(), r.clone());
        // tree_row's, but grey under the pointer too (live 11-02: no blue hover band on these rows).
        let row = h_flex()
            .id(SharedString::from(format!("cpl-{key}")))
            .h(px(crate::ui::row_h()))
            .flex_none()
            .gap(noshape_ui::between(3.))
            .text_size(px(crate::ui::ROW_TEXT))
            .text_color(noshape_ui::role::text_primary())
            .bg(if selected { noshape_ui::role::state_selected() } else { noshape_ui::role::row_plane() });
        crate::ui::with_list_row_tooltip(row, tip)
            .pl(noshape_ui::tree_side(23., 1))
            .mr(px(noshape_ui::list_end()))
            .pr(noshape_ui::spaced(11.))
            .group("cpl-row")
            .when(dimmed, |d| d.text_color(noshape_ui::role::text_faint()))
            .child(div().flex_none().child(crate::ui::tree_icon("plane", dimmed, cx)))
            .child(div().flex_1().truncate().child(crate::ui::user_text(name)))
            .child({
                let v = view.clone();
                let eye = div()
                    .id(SharedString::from(format!("cpl-eye-{key}")))
                    .map(|d| noshape_ui::row_end(d, px(0.), noshape_ui::spaced(11.), crate::assets::icon(if hidden { "eye-off" } else { "eye" }, noshape_ui::eye_size(16.).into(), cx)))
                    .cursor_pointer()
                    .tooltip(crate::ui::tooltip(eye_tip))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        v.update(cx, |this, cx| this.set_visibility(std::slice::from_ref(&r_eye), !hidden, cx));
                    });
                if hidden { eye } else { crate::ui::hover_reveal(eye, "cpl-row") }
            })
            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                this.hover_from_row(&r_hover, *h, cx);
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let t = this.list_target(&r_click);
                this.pick(t, cx);
            }))
            .os_context_menu(move |menu, _, cx| {
                view.update(cx, |this, cx| this.hold_menu_row(r.clone(), cx));
                let (v1, v2, v3, v4, v5, v6, v7, v8) = (view.clone(), view.clone(), view.clone(), view.clone(), view.clone(), view.clone(), view.clone(), view.clone());
                let (r1, r2, r3, r4, r5, r6, r7) = (r.clone(), r.clone(), r.clone(), r.clone(), r.clone(), r.clone(), r.clone());
                let m = Self::escape_closes_dialog(menu, &view)
                    .item(crate::os_menu::OsMenuItem::new("New sketch…").icon_name("sketch").on_click(move |_, w, cx| {
                        v1.update(cx, |this, cx| {
                            this.selection = vec![r1.clone()];
                            this.start_feature("sketch", w, cx);
                        })
                    }))
                    .item(crate::os_menu::OsMenuItem::new("Size to Part Studio").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.size_plane_to_studio(r2.clone(), cx))))
                    .separator()
                    .item(crate::os_menu::OsMenuItem::new(if hidden { "Show" } else { "Hide" }).icon_name(if hidden { "eye" } else { "eye-off" }).on_click(move |_, _, cx| v3.update(cx, |this, cx| this.set_visibility(std::slice::from_ref(&r3), !hidden, cx))));
                let m = if hidden {
                    m.item(crate::os_menu::OsMenuItem::new("Show all planes").on_click(move |_, _, cx| v4.update(cx, |this, cx| this.show_all_planes(cx))))
                } else {
                    m.item(crate::os_menu::OsMenuItem::new("Hide other planes").on_click(move |_, _, cx| v4.update(cx, |this, cx| this.hide_planes(Some(&r4), cx))))
                        .item(crate::os_menu::OsMenuItem::new("Hide all planes").on_click(move |_, _, cx| v5.update(cx, |this, cx| this.hide_planes(None, cx))))
                };
                m.separator()
                    .item(crate::os_menu::OsMenuItem::new("Section view…").icon_name("menu-section-view").on_click(move |_, w, cx| v6.update(cx, |this, cx| this.section_through(r5.clone(), w, cx))))
                    .separator()
                    .item(crate::os_menu::OsMenuItem::new("Zoom to selection").on_click(move |_, _, cx| {
                        v7.update(cx, |this, cx| {
                            this.selection = vec![r6.clone()];
                            this.zoom_to_selection(cx);
                        })
                    }))
                    .item(crate::os_menu::OsMenuItem::new("View normal to").on_click(move |_, _, cx| {
                        v8.update(cx, |this, cx| {
                            this.selection = vec![r7.clone()];
                            this.view_normal(cx);
                        })
                    }))
            })
            .into_any_element()
    }

    /// Where a list row is on screen, for its side tooltip: painted at the
    /// list's scroll offset; an indented row sits in a wrapper as wide as
    /// the list, inset by the indent and its 5 px right margin.
    fn row_anchor(&self, (ix, indent): (usize, f32)) -> impl Fn() -> Bounds<Pixels> + 'static {
        let scroll = self.ui.list_scroll.clone();
        move || {
            let b = scroll.bounds_for_item(ix).unwrap_or_default();
            let b = Bounds::new(b.origin + scroll.offset(), b.size);
            if indent > 0. { Bounds::new(point(b.left() + px(indent), b.top()), size(b.size.width - px(indent + 5.), b.size.height)) } else { b }
        }
    }

    /// The dialog in which the feature or sketch `id` is open.
    fn dialog_of_row(&self, id: FeatureId, cx: &App) -> Option<Entity<FeatureDialog>> {
        self.edit.as_ref().map(|e| &e.dialog).filter(|d| d.read(cx).feature.id == id).cloned()
    }

    /// The Escape that closes a right-click menu closes the open feature's dialog with it (live hm0101-hidenew s109,
    /// hm1231-hideopen-show s158; 2d3c16c1fe in the view); an open sketch stays (hm1231-hideopen-menus s81).
    pub(super) fn escape_closes_dialog(menu: crate::os_menu::OsMenu, view: &Entity<Self>) -> crate::os_menu::OsMenu {
        let v = view.clone();
        menu.after_escape(move |w, cx| {
            v.update(cx, |this, cx| {
                if this.edit.is_some() && this.sketch.is_none() {
                    this.cancel_edit(w, cx);
                }
            })
        })
    }

    /// The feature list's menu for several selected features (`clicked`: the row right-clicked). Live (request 1675):
    /// what the selection holds decides the menu: sketches add their hide items and Section view…, each kind its own
    /// appearance item. On a new folder holding them (`folder`; live ui-parity folder-rclick-menu) it has no Add
    /// selection to folder…, and the folder's Expand / Collapse follow Clear selection.
    fn selection_feature_menu(view: &Entity<Self>, clicked: FeatureId, targets: Vec<FeatureId>, folder: Option<u32>, menu: crate::os_menu::OsMenu, window: &mut Window, cx: &mut Context<crate::os_menu::OsMenu>) -> crate::os_menu::OsMenu {
        // Delete with the menu open deletes the selection (live ms416-delete-key-two: Extrude 1, not the ctrl-clicked row).
        let v = view.clone();
        let menu = menu.on_delete_key(move |w, cx| v.update(cx, |this, cx| this.on_delete(&DeleteSelection, w, cx)));
        let item = |label: &str, f: ViewAction| {
            let v = view.clone();
            crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, w, cx| v.update(cx, |this, cx| f(this, w, cx)))
        };
        let (manually_suppressed, suppressed, has_expr) = {
            let this = view.read(cx);
            let f = this.studio(cx).and_then(|s| s.feature(clicked)).cloned();
            let status = this.display.feature_state(clicked).map(|s| s.status);
            let manual = f.as_ref().is_some_and(|f| f.suppressed);
            (manual, manual || status == Some(FeatureStatus::Suppressed), f.as_ref().is_some_and(|f| f.suppression_expr.is_some()))
        };
        // A suppressed sketch is a sketch too (live fl-suppress-two-selected s9: its hide items and Section view…), and
        // suppressed features take no appearance item.
        let (sketches, others, inactive): (Vec<FeatureId>, Vec<FeatureId>, Vec<FeatureId>) = {
            let this = view.read(cx);
            let studio = this.studio(cx);
            let (sketches, others) = targets.iter().copied().partition(|f| this.display.sketches.iter().any(|s| s.feature == *f) || studio.and_then(|s| s.feature(*f)).is_some_and(|x| x.type_id == "sketch"));
            let inactive = targets.iter().copied().filter(|f| studio.and_then(|s| s.feature(*f)).is_some_and(|x| x.suppressed) || this.display.feature_state(*f).is_some_and(|s| s.status == FeatureStatus::Suppressed)).collect();
            (sketches, others, inactive)
        };
        // (A folder's row counts as selected when the folder is: live list-1119 p6, a selected new folder's menu starts
        // with the hide items; ui-parity folder-rclick-menu's folder wasn't selected and had none.)
        let clicked_selected = match folder {
            Some(id) => view.read(cx).ui.selected_folder == Some(id),
            None => view.read(cx).selected_features.contains(&clicked),
        };
        let (sketches_shown, other_sketches, other_hidden, planes) = {
            let this = view.read(cx);
            // A hidden sketch selected before the menu is drawn, as a shown one (live fl364-row-ctrl-two); one only
            // Ctrl+clicked isn't (ms416-ctrl-toggle s17: Show all sketches).
            let drawn = sketches.iter().any(|f| this.selected_features.contains(f));
            // A suppressed sketch not hidden counts as shown (live2 hm1220-flist-multisel s41: Hide other / all sketches).
            let suppressed_shown = this.studio(cx).is_some_and(|st| {
                st.features.iter().any(|f| sketches.contains(&f.id) && f.suppressed && !this.feature_hidden(f, cx))
            });
            (
                suppressed_shown || this.display.sketches.iter().any(|s| sketches.contains(&s.feature) && !s.hidden),
                drawn && this.display.sketches.iter().any(|s| !sketches.contains(&s.feature)),
                this.display.sketches.iter().any(|s| !sketches.contains(&s.feature) && s.hidden),
                others.iter().any(|f| this.display.planes.iter().any(|p| p.reference == Reference::FeaturePlane(*f))),
            )
        };
        let t = targets.clone();
        let section = item("Section view…", Box::new(move |this, w, cx| {
            let refs: Vec<Reference> = t
                .iter()
                .map(|&f| {
                    if this.display.sketches.iter().any(|s| s.feature == f) {
                        Reference::Sketch(f)
                    } else if this.display.planes.iter().any(|p| p.reference == Reference::FeaturePlane(f)) {
                        Reference::FeaturePlane(f)
                    } else {
                        Reference::Feature(f)
                    }
                })
                .collect();
            this.section_through_all(&refs, w, cx);
        }))
        .icon_name("menu-section-view");
        let mut m = menu;
        if folder.is_none() {
            let t = targets.clone();
            // The row the menu came from is selected while the name prompt is open (live
            // ev1212-fl-menu-add-selection-to-folder-undo-redo s4: Extrude 2 selected, the prompt's field focused).
            m = m
                .item(item(
                    "Add selection to folder…",
                    Box::new(move |this, window, cx| {
                        if !t.is_empty() && this.selected_features != t {
                            this.selected_features = t.clone();
                            this.refresh_scene(false, cx);
                        }
                        // A selected folder goes in with them, and what lies between (live2
                        // ev1212-fl-folder-second-folder-undo-redo s18-25: F2 (3)).
                        let mut t = t.clone();
                        if let Some(f) = this.ui.selected_folder {
                            for x in this.folder_features(f, cx) {
                                if !t.contains(&x) {
                                    t.push(x);
                                }
                            }
                        }
                        this.open_folder_prompt(t, window, cx)
                    }),
                ))
                .separator();
        }
        if !sketches.is_empty() && others.is_empty() {
            // Sketches alone: Hide them, or Show them and Show all sketches (live feel/featurelist.json "two_sketches").
            let refs: Vec<Reference> = sketches.iter().map(|f| Reference::Feature(*f)).collect();
            m = m.item(item(if sketches_shown { "Hide" } else { "Show" }, Box::new(move |this, _, cx| this.set_visibility(&refs, sketches_shown, cx))));
            // (Only with a hidden sketch besides them: live ms416-related-sketches, both sketches: Show alone.)
            if !sketches_shown && other_hidden {
                m = m.item(item("Show all sketches", Box::new(|this, _, cx| this.show_all_sketches(cx))));
            }
        } else if let Some(&keep) = sketches.first().filter(|_| sketches_shown || (folder.is_some() && clicked_selected) || other_sketches) {
            // Sketches with other features: Hide other / all sketches; for hidden sketches only when the studio has
            // other sketches, hidden too (live fl364-row-ctrl-two: Sketch 2 of three; not cp415-feature-menu-two, its
            // only sketch hidden, both rows selected), or on a selected folder's row (live list-1119 p6).
            m = m.item(item("Hide other sketches", Box::new(move |this, _, cx| this.hide_sketches(Some(keep), cx)))).item(item("Hide all sketches", Box::new(|this, _, cx| this.hide_sketches(None, cx))));
        } else if !sketches.is_empty() && !sketches_shown && other_hidden {
            m = m.item(item("Show all sketches", Box::new(|this, _, cx| this.show_all_sketches(cx))));
        }
        if !sketches.is_empty() || planes {
            m = m.item(section);
        }
        // Unsuppress on a feature its expression suppresses drops the expression (live assembly/142).
        let t = targets.clone();
        m = m.item(if has_expr && suppressed {
            item("Unsuppress", Box::new(move |this, _, cx| this.clear_dynamic_suppression(clicked, cx)))
        } else {
            item(if manually_suppressed { "Unsuppress" } else { "Suppress" }, Box::new(move |this, _, cx| this.set_suppressed(t.clone(), !manually_suppressed, cx)))
        });
        let vd = view.clone();
        m = if has_expr {
            let (v1, v2) = (vd.clone(), vd);
            m.submenu("Edit dynamic suppression", window, cx, move |sm, _, _| {
                sm.item(crate::os_menu::OsMenuItem::new("Edit expression…").on_click(move |_, w, cx| v1.update(cx, |this, cx| this.edit_dynamic_suppression(clicked, w, cx))))
                    .item(crate::os_menu::OsMenuItem::new("Remove expression").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.remove_dynamic_suppression(clicked, cx))))
            })
        } else {
            m.submenu("Dynamic suppression", window, cx, move |sm, _, _| {
                sm.item(crate::os_menu::OsMenuItem::new("Add expression…").on_click(move |_, w, cx| vd.update(cx, |this, cx| this.edit_dynamic_suppression(clicked, w, cx))))
            })
        };
        m = m.separator().item(item("Clear selection", Box::new(|this, _, cx| {
            this.selection.clear();
            this.selected_features.clear();
            this.refresh_scene(false, cx);
            cx.notify();
        })));
        if let Some(fid) = folder {
            let (ve, vc) = (view.clone(), view.clone());
            m = m.separator().submenu("Expand", window, cx, move |sm, _, _| {
                let (v1, v2) = (ve.clone(), ve.clone());
                sm.item(crate::os_menu::OsMenuItem::new("Expand selected").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.set_folder_collapsed(fid, false, cx))))
                    .item(crate::os_menu::OsMenuItem::new("Expand all").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.set_all_folders_collapsed(false, cx))))
            });
            m = m.submenu("Collapse", window, cx, move |sm, _, _| {
                let (v1, v2) = (vc.clone(), vc.clone());
                sm.item(crate::os_menu::OsMenuItem::new("Collapse selected").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.set_folder_collapsed(fid, true, cx))))
                    .item(crate::os_menu::OsMenuItem::new("Collapse all").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.set_all_folders_collapsed(true, cx))))
            });
        }
        m = m.separator();
        let (sketches, others): (Vec<FeatureId>, Vec<FeatureId>) = (sketches.iter().copied().filter(|f| !inactive.contains(f)).collect(), others.iter().copied().filter(|f| !inactive.contains(f)).collect());
        let rows = {
            let this = view.read(cx);
            let faces = if others.is_empty() { Vec::new() } else { this.selected_faces() };
            this.selection_appearance_rows(&sketches, &others, &faces, cx)
        };
        for (label, target, swatch) in rows {
            let row = item(&label, Box::new(move |this, w, cx| this.edit_appearance(target.clone(), w, cx)));
            m = m.item(appearance::menu_row(row, &label, swatch));
        }
        let t = targets;
        m.separator().item(item("Delete", Box::new(move |this, _, cx| this.delete_features(t.clone(), cx))).icon_name("menu-delete"))
    }

    /// Open linked document: that document in its own window, or why it can't be opened.
    fn open_linked_document(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        if let Err(e) = crate::part_studio_hooks::open_document_window(path, self.gpu.clone(), cx) {
            self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Error(format!("{e:#}"))));
        }
    }

    /// Open linked document on a Frame: its profile's library document in its own window.
    fn open_library_document(&mut self, link: LibraryLink, cx: &mut Context<Self>) {
        let gpu = self.gpu.clone();
        let path = cx.background_spawn(async move {
            match link {
                LibraryLink::Document(path) => Ok(path),
                LibraryLink::BuiltIn(value) => built_in_profile_document(&value),
            }
        });
        cx.spawn(async move |this, cx| {
            let path = path.await;
            let _ = this.update(cx, |this, cx| {
                if let Err(e) = path.and_then(|p| crate::part_studio_hooks::open_document_window(p, gpu, cx)) {
                    this.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Error(format!("{e:#}"))));
                }
            });
        })
        .detach();
    }

    /// The new look's drop line on `row` while the rollback bar is dragged over it; `at` says how it lies there.
    fn rollback_line<R: ParentElement>(&self, row: R, after: bool, at: impl FnOnce(noshape_ui::ListDropLine) -> noshape_ui::ListDropLine, cx: &App) -> R {
        if !noshape_ui::floating() || !cx.has_active_drag() || !self.ui.rollback_held.get() || self.ui.feature_drop_x.get().is_some() {
            return row;
        }
        row.child(at(noshape_ui::list_drop_line(after)).under_pointer())
    }

    /// A folder row (live ui 10-25 b): a click selects it, only the chevron
    /// opens or closes it, a double-click does nothing; its menu is Rename |
    /// Add selection to folder… | Suppress, Dynamic suppression ▸ | Roll to
    /// here | Expand ▸, Collapse ▸ | Delete, Unpack folder.
    fn render_folder_row(&self, fd: &noshape_model::partstudio::Folder, slot: (usize, f32), cx: &mut Context<Self>) -> AnyElement {
        let id = fd.id;
        let collapsed = self.folder_collapsed(fd);
        let selected = self.ui.selected_folder == Some(id);
        let fresh = self.ui.fresh_folder == Some(id) && !selected;
        // Selected (a new one still holding its features too), it goes along with a dragged feature: nothing drops
        // in it (live feel/featurelist.json invalid spots; psui/folder-drop-1203: Sketch 3 onto a just-named Block).
        let dragged_along = selected || (self.ui.fresh_folder == Some(id) && !self.selected_features.is_empty());
        let suppressed = self.folder_suppressed(id, cx);
        let rolled_back = !suppressed && self.folder_rolled_back(id, self.row_ctx.rollback, cx);
        let has_expr = self.folder_has_expr(id, cx);
        // Live (ui 10-25 b (4), 10-25 c): the hover tooltip is the plain name,
        // "(Suppressed)" after it while everything inside is.
        let tip = if suppressed { format!("{} (Suppressed)", fd.name) } else { fd.name.clone() };
        // Roll to here is offered unless the bar already sits right after
        // the folder's last feature (live qa4 r5 s2: Roll to here on the
        // rolled-back last feature brings the bar back to the end).
        let is_last = self.studio(cx).is_some_and(|s| s.folder_features(id).iter().filter_map(|l| s.index_of(*l)).max().is_some_and(|i| i + 1 == s.rollback_index()));
        let at_end = self.studio(cx).is_some_and(|s| s.rollback_index() >= s.features.len());
        // The bar at this folder's top after its own Roll to here (the same
        // index as a bar right above the folder, which keeps Roll to here).
        let at_top = self.ui.rollback_folder_top.is_some_and(|(f, at)| f == id && self.studio(cx).is_some_and(|s| s.rollback_index() == at));
        let drag = self.folder_drag(id, cx);
        let row = crate::ui::tree_row(SharedString::from(format!("folder-{id}")), selected)
            .relative()
            .mr(px(noshape_ui::list_end()))
            // Live `related-highlight`: #ECF0F4 with a 1 px #90CEF1 line under it.
            .when(fresh, |d| crate::ui::related_line(d.bg(noshape_ui::role::state_related())))
            .when(self.ui.menu_folder == Some(id) && !selected, |d| d.bg(noshape_ui::role::row_hover()))
            .child(
                div()
                    .id(SharedString::from(format!("folder-chev-{id}")))
                    .flex_none()
                    .when(noshape_ui::floating(), |d| d.h_full().flex().items_center())
                    .child(crate::ui::caret(!collapsed))
                    .map(|d| crate::ui_script::mark(d, || format!("expander:{}", fd.name)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.toggle_folder(id, cx);
                    })),
            )
            // Elsewhere its arrow is its sign, as Default geometry's: its name stands under the features'.
            .when(!noshape_ui::floating(), |d| d.child(crate::ui::tree_icon("folder", suppressed || rolled_back, cx)))
            .child(match self.folder_renaming.as_ref().filter(|(fid, _, _)| *fid == id) {
                Some((_, st, _)) => div().flex_1().child(gpui_kit::component::input::Input::new(st).xsmall().map(noshape_ui::name_field).text_size(noshape_ui::text_step(13.33)).map(|i| noshape_ui::name_room(i, 3.))).into_any_element(),
                // Live 587, 590: "New folder (0)" — the name and its feature count;
                // a suppressed folder grey, italic and struck through (2d).
                // Live (ui 10-25 c): the name 20 px after the folder glyph.
                None => div()
                    .flex_1()
                    .when(!noshape_ui::floating(), |d| d.ml(noshape_ui::spaced(-2.)))
                    .truncate()
                    .when(suppressed, |d| d.italic().line_through().text_color(noshape_ui::role::text_faint()))
                    .when(rolled_back, |d| d.italic().text_color(noshape_ui::role::text_rolled_back()))
                    .child(crate::ui::user_text(format!("{} ({})", fd.name, self.studio(cx).map(|s| s.folder_count(id)).unwrap_or(0))))
                    .into_any_element(),
            })
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.select_folder(id, cx)))
            .when_some(drag, |row, d| {
                let (slot, xs) = (self.ui.feature_drop.clone(), self.ui.feature_drop_x.clone());
                row.drag_threshold(ROW_DRAG_PX).on_drag(d, move |d, grab, window, cx| {
                    let x = f32::from(window.mouse_position().x);
                    slot.set(None);
                    xs.set(Some((x, x)));
                    cx.new(|_| FeatureDragPill(grab, d.name.clone()))
                })
            })
            // Dropping features on it puts them in as its first children (live
            // qa4 r5 s8 (6)); the row lights up under the dragged feature.
            // Live (feel/featurelist.json): a collapsed folder's middle third drops inside (at its end), its top and
            // bottom thirds before and after it; an expanded folder's top half before it, its bottom half inside (first).
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<FeatureDrag>, _, cx| {
                if !e.bounds.contains(&e.event.position) {
                    return;
                }
                let f = f32::from(e.event.position.y - e.bounds.top()) / f32::from(e.bounds.size.height).max(1.);
                let zone = if collapsed { (f * 3.).floor().clamp(0., 2.) as u8 } else if f < 0.5 { 0 } else { 1 };
                let d = e.drag(cx);
                let refused = zone == 1 && d.refused.contains(&id);
                let line = ((refused || zone != 1) && !(dragged_along && d.folder.is_none())).then_some((id, zone == 2, refused));
                if this.ui.folder_line.replace(line) != line {
                    cx.notify();
                }
                // Over a folder row its own line shows, not a feature row's last one.
                if this.ui.feature_drop.take().is_some() {
                    cx.notify();
                }
                if this.ui.folder_drop.get() != Some((id, zone)) {
                    this.ui.folder_drop.set(Some((id, zone)));
                    cx.notify();
                }
            }))
            .drag_over::<FeatureDrag>({
                let drop = self.ui.folder_drop.clone();
                move |s, d: &FeatureDrag, _, _| match drop.get() {
                    _ if dragged_along && d.folder.is_none() => s,
                    // A folder that can't go in: a red line on the row's top edge, no box (live2 11-14).
                    Some((f, 1)) if f == id && d.refused.contains(&id) => noshape_ui::drop_edge(s, |s| s.border_t_2().border_color(noshape_ui::role::row_refused())),
                    Some((f, 0)) if f == id => noshape_ui::drop_edge(s, |s| s.border_t_2().border_color(noshape_ui::role::accent_fill())),
                    Some((f, 2)) if f == id => noshape_ui::drop_edge(s, |s| s.border_b_2().border_color(noshape_ui::role::accent_fill())),
                    _ => noshape_ui::drop_into(s, |s| s.bg(noshape_ui::role::row_drop()).border_1().border_color(noshape_ui::role::accent_fill())),
                }
            })
            .when_some(self.ui.folder_line.get().filter(|(f, ..)| *f == id && cx.has_active_drag() && noshape_ui::floating() && self.ui.feature_drop_x.get().is_some()), |d, (_, after, refused)| {
                d.child(noshape_ui::list_drop_line(after).refused(refused).under_pointer())
            })
            .map(|d| self.rollback_line(d, self.ui.folder_drop.get() == Some((id, 2)), |l| l, cx))
            // The rollback bar dropped on a folder row: its top half before the folder (live2
            // ev1212-fl-folder-rollback-above-folder-undo-redo s15: the bar below Sketch 2, F1 rolled back); a collapsed
            // folder's bottom half after its last feature, an expanded one's inside at its top (as a feature's drop).
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<RollbackDrag>, _, cx| {
                if !e.bounds.contains(&e.event.position) {
                    return;
                }
                let zone = if e.event.position.y >= e.bounds.center().y { 2 } else { 0 };
                if this.ui.feature_drop.take().is_some() {
                    cx.notify();
                }
                if this.ui.folder_drop.get() != Some((id, zone)) {
                    this.ui.folder_drop.set(Some((id, zone)));
                    cx.notify();
                }
            }))
            .drag_over::<RollbackDrag>({
                let drop = self.ui.folder_drop.clone();
                move |s, _, _, _| noshape_ui::drop_edge(s, |s| if drop.get() == Some((id, 2)) { s.border_b_2().border_color(noshape_ui::role::accent_fill()) } else { s.border_t_2().border_color(noshape_ui::role::accent_fill()) })
            })
            .on_drop(cx.listener(move |this, _: &RollbackDrag, _, cx| {
                let below = this.ui.folder_drop.take().is_some_and(|(f, z)| f == id && z == 2);
                let Some(s) = this.studio(cx) else { return };
                let at: Vec<usize> = s.folder_features(id).iter().filter_map(|f| s.index_of(*f)).collect();
                let (Some(first), Some(last)) = (at.iter().min().copied(), at.iter().max().copied()) else { return };
                this.drop_rollback(Some(if below && collapsed { last + 1 } else { first }), cx)
            }))
            .on_drop(cx.listener(move |this, d: &FeatureDrag, _, cx| {
                let zone = this.ui.folder_drop.take().filter(|(f, _)| *f == id).map(|(_, z)| z).unwrap_or(1);
                if let Some(f) = d.folder {
                    return this.drop_folder_on_folder(f, id, zone, cx);
                }
                if dragged_along {
                    return cx.notify();
                }
                match zone {
                    0 => this.drop_beside_folder(d.id, id, false, cx),
                    2 => this.drop_beside_folder(d.id, id, true, cx),
                    _ => this.drop_into_folder(d.id, id, collapsed, cx),
                }
            }));
        // Beside the row, as a feature row's (live ui 10-25 b (4)).
        let row = crate::ui::with_lazy_side_tooltip(row, self.row_anchor(slot), move |_| SharedString::from(tip.clone()));
        let view = cx.entity();
        row.os_context_menu_offset(crate::os_menu::MENU_AT_ROW, move |menu, window, cx| {
            let menu = Self::escape_closes_dialog(menu, &view);
            view.update(cx, |this, cx| {
                this.ui.menu_folder = Some(id);
                cx.notify();
            });
            // A new folder still holding its selected features: the selection's menu (live ui-parity
            // folder-rclick-menu), the selection kept.
            let held = {
                let this = view.read(cx);
                (this.ui.fresh_folder == Some(id)).then(|| this.selected_features.clone()).filter(|f| !f.is_empty())
            };
            if let Some(ids) = held {
                let clicked = ids[0];
                return Self::selection_feature_menu(&view, clicked, ids, Some(id), menu, window, cx);
            }
            // Live 1714: a folder row already selected offers Clear selection. A right-click leaves the selection
            // as it is (live fl-folder-suppress-folder s13).
            let was_selected = view.read(cx).ui.selected_folder == Some(id);
            let item = |label: &str, f: ViewAction| {
                let v = view.clone();
                crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, w, cx| v.update(cx, |this, cx| f(this, w, cx)))
            };
            let (ve, vc, vd) = (view.clone(), view.clone(), view.clone());
            let mut m = menu
                .item(item("Rename", Box::new(move |this, w, cx| this.start_folder_rename(id, w, cx))))
                .separator()
                .item(item("Add selection to folder…", Box::new(move |this, w, cx| this.open_folder_prompt_for(FolderTarget::Folder(id), w, cx))))
                .separator();
            m = m.item(item(if suppressed { "Unsuppress" } else { "Suppress" }, Box::new(move |this, _, cx| this.suppress_folder(id, !suppressed, cx))));
            // Live (ui 10-25 c (2)): with expressions on its features the folder
            // offers "Edit dynamic suppression ▸ Remove expression" only.
            m = if has_expr {
                m.submenu("Edit dynamic suppression", window, cx, move |sm, _, _| {
                    let v = vd.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Remove expression").on_click(move |_, _, cx| v.update(cx, |this, cx| this.clear_folder_dynamic_suppression(id, cx))))
                })
            } else {
                m.submenu("Dynamic suppression", window, cx, move |sm, _, _| {
                    let v = vd.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Add expression…").on_click(move |_, w, cx| v.update(cx, |this, cx| this.edit_folder_dynamic_suppression(id, w, cx))))
                })
            };
            if was_selected {
                m = m.separator().item(item("Clear selection", Box::new(|this, _, cx| {
                    this.ui.selected_folder = None;
                    this.selection.clear();
                    this.selected_features.clear();
                    this.refresh_scene(false, cx);
                    cx.notify();
                })));
            }
            // Live ("psui (2026-10-28, P3) FOLDER-MENU-ROLL-TO-HERE"): Roll to here unless the bar is right after
            // the folder or at its top; Roll to end unless it is at the end.
            if !(is_last || at_top) || !at_end {
                m = m.separator();
            }
            if !(is_last || at_top) {
                m = m.item(item("Roll to here", Box::new(move |this, _, cx| this.roll_to_folder(id, cx))));
            }
            if !at_end {
                m = m.item(item("Roll to end", Box::new(move |this, _, cx| this.set_rollback(None, cx))));
            }
            m = m.separator();
            m = m.submenu("Expand", window, cx, move |sm, _, _| {
                let (v1, v2) = (ve.clone(), ve.clone());
                sm.item(crate::os_menu::OsMenuItem::new("Expand selected").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.set_folder_collapsed(id, false, cx))))
                    .item(crate::os_menu::OsMenuItem::new("Expand all").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.set_all_folders_collapsed(false, cx))))
            });
            m = m.submenu("Collapse", window, cx, move |sm, _, _| {
                let (v1, v2) = (vc.clone(), vc.clone());
                sm.item(crate::os_menu::OsMenuItem::new("Collapse selected").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.set_folder_collapsed(id, true, cx))))
                    .item(crate::os_menu::OsMenuItem::new("Collapse all").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.set_all_folders_collapsed(true, cx))))
            });
            m.separator()
                .item(item("Delete", Box::new(move |this, _, cx| this.delete_folder(id, cx))).icon_name("menu-delete"))
                .item(item("Unpack folder", Box::new(move |this, _, cx| this.dissolve_folder(id, cx))))
        })
        .into_any_element()
    }

    /// A click on a folder row selects it alone (live ui 10-25 b (4)); on the folder selected alone, deselects it.
    fn select_folder(&mut self, id: u32, cx: &mut Context<Self>) {
        // A new folder still holding its features: selected with them, so its menu stays the selection's (live
        // list-1119 p6: with Hide other / all sketches first, Clear selection; no Rename).
        if self.ui.fresh_folder == Some(id) && !self.selected_features.is_empty() {
            if self.ui.selected_folder != Some(id) {
                self.ui.selected_folder = Some(id);
                cx.notify();
                return;
            }
            // Its row clicked, it is taken off with them (live fl47-folders s17: Boss just named, count 0).
            self.selected_features.clear();
        }
        self.ui.fresh_folder = None;
        // Selected alone, a click takes it off as a feature row's (live fl47-folders s17: Boss, count 0).
        if self.ui.selected_folder == Some(id) && self.selected_features.is_empty() {
            self.ui.selected_folder = None;
            self.refresh_scene(false, cx);
            cx.notify();
            return;
        }
        if self.ui.selected_folder != Some(id) || !self.selected_features.is_empty() {
            self.ui.selected_folder = Some(id);
            self.selected_features.clear();
            self.refresh_scene(false, cx);
            cx.notify();
        }
    }

    /// The top of Onshape's cursor stack over the graphics area
    /// (docs/parity/cursors.md): `move` over a dimension value, the sketch
    /// tools' crosshair (the pattern tools keep the arrow), else none (the
    /// selection cursor shows).
    /// The number on the selection-count cursor (also shown over the navbar).
    /// Another tab's Switch to Part Studio on one of this studio's parts (an assembly instance): that part selected.
    pub fn select_part(&mut self, body: noshape_model::reference::BodyId, cx: &mut Context<Self>) {
        self.selection = vec![Reference::Body(body)];
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub fn selection_cursor_count(&self, cx: &App) -> usize {
        self.viewport.read(cx).selection_count
    }

    /// Sketch hover changes don't rebuild the scene; hand the viewport its
    /// tool cursor after every viewport event (it applies it on render).
    fn push_tool_cursor(&self, cx: &mut Context<Self>) {
        let (tool_cursor, overlay_cursor) = (self.viewport_tool_cursor(), self.viewport_overlay_cursor());
        let pick_on_move = self.sketch_tool_active();
        self.viewport.update(cx, |vp, cx| {
            vp.pick_on_move = pick_on_move;
            if (vp.tool_cursor, vp.overlay_cursor) != (tool_cursor, overlay_cursor) {
                (vp.tool_cursor, vp.overlay_cursor) = (tool_cursor, overlay_cursor);
                cx.notify();
            }
        });
    }

    /// Live picks on every move while a sketch tool is active (`alwaysPreHighlightOnMouseMove`, live2 hover-time-1118);
    /// with no tool it waits for a fast sweep to pause, as elsewhere.
    fn sketch_tool_active(&self) -> bool {
        self.sketch.as_ref().is_some_and(|ed| ed.tool != crate::sketch_mode::Tool::Select)
    }

    /// Cursors of overlays over the graphics area: a sketch dimension value
    /// is draggable (CSS `move`, also while dragged); a constraint glyph keeps
    /// the tool's cursor (live behaviours "cursors"); an analysis legend's
    /// color map shows the crosshair.
    fn viewport_overlay_cursor(&self) -> Option<crate::cursor::AppCursor> {
        use crate::cursor::AppCursor;
        let glyph = |c: noshape_sketch::ConstraintId| self.ui.glyph_boxes.iter().any(|g| g.0 == c);
        if self.sketch.as_ref().is_some_and(|ed| ed.label_dragging() || ed.hover_constraint.is_some_and(|c| !glyph(c))) {
            return Some(AppCursor::Move);
        }
        let map = |b: Option<&thickness::BarUi>| b.is_some_and(|b| b.map_hover);
        (map(self.ui.thickness.as_ref().map(|t| &t.bar)) || map(self.ui.curvature_map.as_ref().map(|c| &c.bar))).then_some(AppCursor::Crosshair)
    }

    fn viewport_tool_cursor(&self) -> Option<crate::cursor::AppCursor> {
        use crate::cursor::AppCursor;
        use crate::sketch_mode::Tool;
        let ed = self.sketch.as_ref()?;
        if ed.box_dragging() && ed.box_remove {
            return Some(AppCursor::RemoveSelection);
        }
        // Pattern, transform and offset: once the operation can be created and
        // nothing is pre-highlighted, the "click to accept" cursor (Onshape's
        // showConfirmationCursor; not while a dimension box is open).
        let complete = match ed.tool {
            Tool::LinearPattern | Tool::CircularPattern | Tool::Transform => !ed.selection.is_empty(),
            Tool::Offset => ed.offset_pending.is_some(),
            _ => false,
        };
        if complete && ed.hover.is_none() && ed.hover_region.is_none() && ed.dim_edit.is_none() {
            return Some(AppCursor::Confirmation);
        }
        match ed.tool {
            Tool::Select | Tool::LinearPattern | Tool::CircularPattern | Tool::Transform => None,
            _ => Some(AppCursor::Crosshair),
        }
    }

    /// The open feature dialog can't regenerate (live: its row turns red and
    /// the Features header shows the error icon until it can).
    /// Feature `id` is the sketch right above a rollback bar the user moved up: live shows it, hidden or not
    /// (behaviours request 1844; `regen::display` draws it).
    fn rolled_to(&self, id: FeatureId, cx: &App) -> bool {
        if self.edit.is_some() && self.ui.edit_hidden.contains(&id) {
            return false;
        }
        // Editing a feature rolls the model back to it: the sketch right above it shows (live
        // fillet-chip-edit-healthy-moment: Sketch 1 above the edited Fillet 1, its Extrude 1 rolled back).
        if let Some(e) = self.edit.as_ref().filter(|e| !e.is_new) {
            return e.index > 0 && self.studio(cx).and_then(|s| s.features.get(e.index - 1)).is_some_and(|f| f.id == id && f.type_id == "sketch");
        }
        // Also while a feature added at the bar is open (live ui-parity rollback-then-add-feature).
        self.studio(cx).and_then(|s| s.rolled_to_sketch()) == Some(id)
    }

    /// The existing feature being edited uses feature `id` (its sketch, a plane): rolled back to before it, the
    /// model doesn't consume such a hidden sketch and live shows it (ui-parity extrude-surface-tab); a new
    /// feature's picks leave it hidden (extrude-new-sketch-row-selected). A sketch it held when opened stays shown
    /// after a pick drops it (bs146-reedit-escape s19: Sketch 2).
    fn edit_uses(&self, id: FeatureId, cx: &App) -> bool {
        let Some(e) = self.edit.as_ref().filter(|e| !e.is_new && !self.ui.edit_hidden.contains(&id)) else { return false };
        // A Tag's sketches stay hidden while it is edited (live tg166-tag-reedit s32, tg219-frame-reedit-escape s17).
        let f = &e.dialog.read(cx).feature;
        if f.type_id == "tag" {
            return false;
        }
        if self.ui.edit_sketches.contains(&id) {
            return true;
        }
        params_use(&f.params, id)
    }

    /// Sketch `id`, hidden, is shown for the open dialog ([`Self::edit_uses`], [`Self::rolled_to`]).
    fn shown_by_edit(&self, id: FeatureId, cx: &App) -> bool {
        self.edit.is_some() && (self.edit_uses(id, cx) || self.rolled_to(id, cx))
    }

    fn edit_invalid(&self, cx: &App) -> bool {
        self.edit.as_ref().is_some_and(|e| {
            matches!(e.dialog.read(cx).title_status().map(|s| s.0), Some(FeatureStatus::Error))
        })
    }

    /// The open dialog's title is red, and so is its new feature's row.
    fn edit_title_red(&self, cx: &App) -> bool {
        self.edit.as_ref().is_some_and(|e| e.dialog.read(cx).title_red())
    }

    /// The new feature's row name while its dialog is open (live: a new Hole's row reads "Ø 6.35 mm ↧ 12 mm").
    fn placeholder_name(&self, cx: &App) -> String {
        self.edit
            .as_ref()
            .map(|e| {
                let f = e.dialog.read(cx).row_feature();
                let units = self.doc.read(cx).session.doc.settings.units;
                listed_name(&f, &self.computed_values(f.id, cx), &units, &self.display.variables, self.good_variable_texts.get(&f.id))
            })
            .unwrap_or_default()
    }

    fn render_editing_placeholder(&self, slot: (usize, f32), cx: &App) -> AnyElement {
        let name = self.placeholder_name(cx);
        let icon = self.edit.as_ref().map(|e| feature_icon(&e.dialog.read(cx).feature.type_id)).unwrap_or_else(|| icon_path("part"));
        // Hovered, its error as a feature row's (live: a new feature failing in its dialog, the custom knurl):
        // "<name> did not regenerate properly: <message>", else its name.
        let dialog = self.edit.as_ref().map(|e| e.dialog.clone());
        let type_name = self.edit.as_ref().map(|e| e.dialog.read(cx).ty.name).unwrap_or_default();
        let head = if needs_type_tag(&name, type_name) { format!("{name} [{type_name}]") } else { name.clone() };
        let listed = name.clone();
        // A new sketch's row has the badge and tooltip from its first free line on (live2 hm1221-userflow4 s16).
        let underdefined = self.edit.as_ref().is_some_and(|e| self.display.feature_state(e.dialog.read(cx).feature.id).is_some_and(|s| s.underdefined));
        let row = crate::ui::tree_row("editing-placeholder", true)
            .debug_selector(|| "feature:new".into())
            .mr(px(noshape_ui::list_end()))
            .bg(noshape_ui::role::state_selected())
            .when(self.edit.as_ref().is_some_and(|e| self.row_ctx.related.contains(&e.dialog.read(cx).feature.id)), crate::ui::related_line)
            .font_weight(crate::ui::edited_weight())
            .when(self.edit_title_red(cx), |d| d.text_color(noshape_ui::role::danger_text()))
            // A custom feature's new row shows its initials box, red while it fails (live wf23 12 s3, 13 s10/11).
            .child(match self.edit.as_ref().filter(|e| noshape_model::custom::is_custom(&e.dialog.read(cx).feature.type_id)).map(|_| type_name) {
                Some(t) => crate::ui::initials_row_icon(t, self.edit_invalid(cx), true).debug_selector(|| "feature-new-initials".into()).into_any_element(),
                None => div().relative().flex_none().child(crate::ui::marked_tree_icon(&icon, false, underdefined.then_some(crate::ui::IconMark::Open), cx)).when(underdefined, |d| d.child(underdefined_badge(cx))).into_any_element(),
            })
            .child(div().flex_1().truncate().child(crate::ui::user_text(name)));
        let row = crate::ui::with_lazy_side_tooltip(row, self.row_anchor(slot), move |cx| {
            match dialog.as_ref().and_then(|d| d.read(cx).title_status()) {
                Some((FeatureStatus::Error | FeatureStatus::Warning, m)) => format!("{head} did not regenerate properly: {m}").into(),
                _ if underdefined => format!("{head} is not fully defined").into(),
                _ => head.clone().into(),
            }
        })
        .into_any_element();
        // The parity suite hovers it by its name (mistake-extrude-open-sketch s17: the failing Extrude 1's row).
        crate::ui_script::wrap_row(row, move || format!("feature:{listed}"))
    }

    fn render_rollback_bar(&self, index: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        // Light blue once a click gave it the keyboard, until the selection
        // changes; selecting a row leaves it gray (live 31, 32).
        let focused = self.ui.list_focus.is_focused(window) && self.ui.rollback_keyboard.as_ref() == Some(&self.selected_features);
        // Live (live2 rb-followup 11-18): grey, light blue-grey only while hovered; its menu is "Roll to end" while
        // rolled back, none at the end.
        let rolled_back = self.studio(cx).is_some_and(|s| s.rollback_index() < s.features.len());
        let view = cx.entity();
        let bar = div()
            .id(SharedString::from(format!("rollback-{index}")))
            .debug_selector(|| "rollback".into())
            .h(px(crate::ui::row_h()))
            // Live (menus/rmb-ps-rollback-bar): x 45-234, `#c8d9e2` on hover,
            // tooltip "Rollback bar".
            .pl(noshape_ui::list_room(5.))
            .pr(noshape_ui::list_room(10.))
            .flex()
            .flex_none()
            .items_center()
            // Live (dom/cursors.txt): the default arrow, also while dragging.
            .when(!self.ui.rollback_tip_off, |d| d.tip("Rollback bar", crate::ui::TipSide::Below))
            // Its name for the parity suite while the tip is off too (uip rollback-bar-drag: the second drag found no bar).
            .when(self.ui.rollback_tip_off, |d| crate::ui_script::mark(d, || "button:Rollback bar".into()))
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if !*hovered && this.ui.rollback_tip_off {
                    this.ui.rollback_tip_off = false;
                    cx.notify();
                }
                let now = if *hovered { Some(index) } else { this.ui.rollback_hovered.filter(|&i| i != index) };
                if this.ui.rollback_hovered != now {
                    this.ui.rollback_hovered = now;
                    cx.notify();
                }
            }))
            .child(noshape_ui::rollback_line(rollback_bar_colour(focused, self.ui.rollback_hovered == Some(index), noshape_ui::role::rollback_line())))
            // Live (ps-feel2-1118): the drag starts past 6 px (no drop line at 6, one at 9).
            .drag_threshold(ROLLBACK_DRAG_PX)
            .on_drag(RollbackDrag, {
                let (slot, xs, held) = (self.ui.feature_drop.clone(), self.ui.feature_drop_x.clone(), self.ui.rollback_held.clone());
                let view = cx.entity().downgrade();
                move |_, grab, _, cx| {
                    slot.set(None);
                    xs.set(None);
                    held.set(true);
                    cx.new(|_| RollbackDragPill(grab, view.clone()))
                }
            })
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                // Selecting the bar lets ↑/↓ step it (Onshape).
                window.focus(&this.ui.list_focus, cx);
                this.ui.rollback_keyboard = Some(this.selected_features.clone());
                cx.notify();
            }));
        if !rolled_back {
            return bar.into_any_element();
        }
        bar.os_context_menu_offset(crate::os_menu::MENU_AT_ROW, move |menu, _, _| {
            let v = view.clone();
            menu.item(crate::os_menu::OsMenuItem::new("Roll to end".to_string()).on_click(move |_, _, cx| v.update(cx, |this, cx| this.set_rollback(None, cx))))
        })
        .into_any_element()
    }

    /// `slot`: the row's child index in the list and its indent: its
    /// tooltip asks the list's scroll handle where the row is when it opens
    /// (rather than each row recording its bounds as it paints).
    /// The selections a row's ⚠ counts: none when a feature it uses is suppressed (live list-1119 p6: Extrude 2 failing
    /// with Extrude 1 suppressed is a red name on its own icon, no triangle).
    pub(super) fn missing_selections(&self, f: &Feature, state: Option<&noshape_model::display::FeatureState>, cx: &App) -> usize {
        let missing = state.map_or(0, |s| s.missing);
        if missing == 0 {
            return 0;
        }
        let Some(ps) = self.studio(cx) else { return missing };
        let Some(at) = ps.features.iter().position(|g| g.id == f.id) else { return missing };
        let suppressed = |d: FeatureId| ps.feature(d).is_some_and(|g| g.suppressed) || self.display.feature_state(d).is_some_and(|s| s.status == FeatureStatus::Suppressed);
        if noshape_model::interaction::feature_dependencies(&ps.features, at).into_iter().any(suppressed) { 0 } else { missing }
    }

    /// The edited sketch was hidden in this edit (Hide all sketches): its row reads hidden, not black (live2
    /// sketch-used-edge-menu-hide-revolve s12).
    pub(super) fn sketch_hidden_here(&self) -> bool {
        self.sketch.as_ref().is_some_and(|e| e.hidden_here)
    }

    /// Feature `id` is below the reopened one, rolled back with it.
    fn below_the_edit(&self, id: FeatureId, cx: &App) -> bool {
        let Some(e) = self.edit.as_ref().filter(|e| !e.is_new) else { return false };
        self.studio(cx).is_some_and(|s| s.features.iter().skip(e.index + 1).any(|f| f.id == id))
    }

    /// Whether a feature reads hidden: a sketch that follows its consumers as the shown configuration has them (live
    /// cfg46-pin-switch s24), else its own state.
    pub(super) fn feature_hidden(&self, f: &Feature, cx: &App) -> bool {
        // (Hidden or shown by hand since, it follows them no longer.)
        let follows = |id: FeatureId| self.studio(cx).is_some_and(|s| s.auto_hidden.contains(&id));
        // Below the open feature its users are rolled back: shown (live hm0101-sk1menu).
        if f.hidden && self.below_the_edit(f.id, cx) && follows(f.id) {
            return false;
        }
        self.display.configured_sketch_hidden.iter().find(|(s, _)| *s == f.id && follows(*s)).map_or(f.hidden, |(_, h)| *h)
    }

    /// A sketch whose plane is gone, drawn nowhere: its row doesn't read hidden (live ce438-two-level-cascade). One in
    /// error for its constraints does (live hm1223-userflow6 s222, ue470-delete-right-redraw).
    pub(super) fn sketch_lost_plane(&self, f: &Feature) -> bool {
        f.type_id == "sketch" && self.display.feature_state(f.id).is_some_and(|s| s.status == FeatureStatus::Error && s.missing > 0)
    }

    /// The feature as its row shows it, where that isn't the stored one.
    fn row_shown_feature(&self, f: &Feature, cx: &App) -> Option<Feature> {
        // The feature being edited shows its draft's name (live: a Hole's
        // row reads "Ø 6.35 mm ↧ 12 mm" while its dialog is open).
        // (Only the edited row builds it: ~2 ms a row on cf-spur-gear's Spur Gear, every row re-drawn as a dialog opens.)
        if let Some(e) = self.edit.as_ref().filter(|e| e.dialog.read(cx).feature.id == f.id) {
            return Some(e.dialog.read(cx).row_feature());
        }
        self.configured_feature(f, cx)
    }

    /// The feature with the active configuration's values, where one of its parameters is configured.
    fn configured_feature(&self, f: &Feature, cx: &App) -> Option<Feature> {
        self.studio(cx).filter(|s| s.configuration.configured.iter().any(|c| c.feature == f.id)).map(|s| s.configuration.for_editing(f, &self.current_config(s)))
    }

    /// A feature row's tooltip, read anew while it is open: one that opened over a row just dropped follows the
    /// regeneration to its error (live ev1212-fl-reorder-above-input-tooltip-dwell-stay s6).
    fn row_tip_text(&self, id: FeatureId, cx: &App) -> Option<SharedString> {
        let studio = self.studio(cx)?;
        let i = studio.features.iter().position(|f| f.id == id)?;
        let f = &studio.features[i];
        let (rolled_back, editing) = (i >= self.row_ctx.rollback, self.row_ctx.editing_id == Some(id));
        let shown = self.row_shown_feature(f, cx);
        let f = shown.as_ref().unwrap_or(f);
        let name = self.shown_feature_name(f, cx);
        let state = self.display.feature_state(id);
        let underdefined = !rolled_back && state.is_some_and(|s| s.underdefined);
        // Live (ui 10-22 d, behaviours "Feature-row hover tooltips"): the
        // row tooltip reads `<name>[ [Type]][ (Hidden)][ is not fully
        // defined | did not regenerate properly: <msg>]`, or `<head> <-
        // <inputs>`. The [Type] tag shows unless the name contains the
        // type's name, case-insensitively (as `typed_name`: "MC to hide
        // [Mate connector]", a Hole's callout "… [Hole]"). Infos stay out
        // of it (qa5 BOOL1: the graphics bubble).
        fn typed(name: &str, type_name: &str) -> String {
            if needs_type_tag(name, type_name) { format!("{name} [{type_name}]") } else { name.to_string() }
        }
        // A hidden feature's error reads "<name> did not regenerate properly: <msg> (Hidden)" (live
        // overdefined-downstream-1125), its name alone "<name> (Hidden)".
        // A sketch that lost its plane isn't (live ce438-two-level-cascade s35).
        let lost_plane = self.sketch_lost_plane(f);
        let hidden = if self.feature_hidden(f, cx) && !lost_plane { format!(" {}", crate::i18n::tr("(Hidden)")) } else { String::new() };
        // A Variable's description follows its name (live vd469-description: "#d = 5 mm depth of pocket [Variable]").
        let described = match f.params.text("description").trim() {
            d if f.type_id == "assignVariable" && !d.is_empty() => format!("{name} {d}"),
            _ => name.to_string(),
        };
        let named = typed(&described, f.feature_type().map(|t| t.name).unwrap_or(""));
        let head = format!("{named}{hidden}");
        let missing_text = |n: usize| crate::i18n::tr_filled(&noshape_model::regen::missing_text(n));
        // A lost selection's line under the error, unless it is the error itself.
        let failed = |m: &str, missing: usize| {
            let first = crate::i18n::tr_filled(&format!("{named} did not regenerate properly: {m}"));
            if missing > 0 && m != noshape_model::regen::missing_text(missing) { format!("{first}{hidden}\n{}", missing_text(missing)) } else { format!("{first}{hidden}") }
        };
        // While its dialog is open, the dialog's error (live errors-1123 count 0: the message, not the bare name, one
        // space after "properly:" where the title's has two).
        let dialog_msg = self.edit.as_ref().filter(|_| editing).and_then(|e| e.dialog.read(cx).title_status()).filter(|s| s.0 == FeatureStatus::Error);
        // A rolled-back row reads its name alone (live er391-rollback-above s20, fs-ps-custom-feature-error s11).
        let regen_msg = state.filter(|_| !rolled_back).and_then(|s| {
            // OK with lost picks beside ones that resolve: the name, then "1 missing selection" (live
            // missing-sel-1210, feel/feedback.json "warnings").
            let Some(m) = s.message.clone() else {
                return (s.status == FeatureStatus::Ok && s.missing > 0).then(|| format!("{head}\n{}", missing_text(s.missing)));
            };
            match s.status {
                // Live: unresolved selections add a second line ("1 missing selection").
                FeatureStatus::Error => Some(failed(&m, s.missing)),
                // A warning that only lost selections: the name, then "1 missing selection" (live feel/feedback.json
                // "warnings"); one with its own message reads as an error's (live L27).
                FeatureStatus::Warning if only_missing_selections(s.status, &m) => Some(format!("{head}\n{}", crate::i18n::tr_filled(&m))),
                FeatureStatus::Warning => Some(failed(&m, s.missing)),
                FeatureStatus::Info => None,
                _ => Some(m),
            }
        });
        // Its lost selections still add their line (live ms463-extrude-remove-scope-part-gone s44).
        let lost = state.map_or(0, |s| s.missing);
        let msg = dialog_msg
            .map(|(_, m)| failed(m.trim_start(), lost))
            .or(regen_msg);
        // A sketch lists no inputs; an under-defined one says so.
        let sketch_tip = (f.type_id == "sketch").then(|| format!("{head}{}", if underdefined { " is not fully defined" } else { "" }));
        // Live (qa4 r5 s8 (3), ui 10-25 c): a suppressed row reads "Extrude 1
        // (Suppressed)", one its expression suppresses "Fillet 3 (Suppressed
        // with expression)".
        let suppressed_tip = (f.suppressed || state.is_some_and(|s| s.status == FeatureStatus::Suppressed))
            .then(|| format!("{head} ({})", if f.suppression_expr.is_some() { "Suppressed with expression" } else { "Suppressed" }));
        // Live (ui 10-22 b): a Derived reads "Derived 1 <- <source studio>".
        let derived_source = (f.type_id == "importDerived")
            .then(|| {
                let key = f.params.text("partStudio").trim().to_string();
                self.doc.read(cx).session.doc.tabs.iter().find(|t| t.id.to_string() == key).map(|t| t.name.clone())
            })
            .flatten();
        // A Tag names no inputs (live tg130-form-parts s19: "Tag 1" with Sketch 1 its flat view's sketch).
        // A rolled-back row names itself alone (live ev1212-fl-hover-rolled-back-row-tooltip).
        let no_parents = f.type_id == "tag" || rolled_back;
        if let Some(t) = suppressed_tip.or(msg).or(sketch_tip) {
            return Some(t.into());
        }
        let parents: Vec<String> = if let Some(src) = derived_source {
            vec![src]
        } else if no_parents {
            Vec::new()
        } else {
            // Live lists only the sketches a feature uses ("Extrude 1 <- Sketch 1", "[Hole] <- Sketch 2", "<- Path
            // [Sketch]"); parts picked in a Boolean or a merge scope aren't named (qa5 BOOL1b, behaviours B4; Fillet /
            // Chamfer / Shell: the name alone). In live's order (feature_parents).
            noshape_model::interaction::feature_parents(&studio.features, i).into_iter().filter_map(|p| studio.feature(p).filter(|g| g.type_id == "sketch").map(typed_name)).collect()
        };
        Some(if parents.is_empty() { head.into() } else { format!("{head} <- {}", parents.join(", ")).into() })
    }

    fn render_feature_row(&self, i: usize, f: &Feature, rolled_back: bool, editing: bool, slot: (usize, f32), cx: &mut Context<Self>) -> AnyElement {
        let related = self.row_ctx.related.contains(&f.id);
        let shown = self.row_shown_feature(f, cx);
        let f = shown.as_ref().unwrap_or(f);
        let name = self.shown_feature_name(f, cx);
        let state = self.display.feature_state(f.id);
        let status = if editing && self.edit_invalid(cx) { FeatureStatus::Error } else { state.map(|s| s.shown_status()).unwrap_or(FeatureStatus::Ok) };
        let selected = self.selected_features.contains(&f.id) || self.row_ctx.picked.contains(&f.id);
        // Onshape (§3.4): rolled back = italic #ccc, suppressed = #999 struck
        // through, error = #aa252d; everything else (sketches included) #333.
        // Suppressed directly, or by a configuration / expression (the
        // regenerated state says so).
        let suppressed = f.suppressed || (!rolled_back && status == FeatureStatus::Suppressed);
        // Only the rollback bar's rows open nothing; those below a feature being edited do (live var45-ps-use-edit s54:
        // Extrude 1 double-clicked in Sketch 1).
        let inactive = self.studio(cx).is_some_and(|s| i >= s.rollback_index()) || suppressed;
        // Hidden features (a sketch consumed by a feature) read gray too (live part-studio/92),
        // unless they fail: a failing hidden sketch is red (qa5 P1-7, behaviours 6432 / 6491).
        let failing = matches!(status, FeatureStatus::Error | FeatureStatus::Warning);
        // Live 1714: a failed (red) feature's menu has no Zoom to selection.
        let errored = status == FeatureStatus::Error;
        let color = if rolled_back {
            noshape_ui::role::text_rolled_back()
        // Live (ui-parity 11-03): while a feature is edited, the hidden sketch its active field picked reads black.
        } else if suppressed || (self.feature_hidden(f, cx) && !failing && !((editing && !self.sketch_hidden_here()) || self.edit_uses(f.id, cx) || self.rolled_to(f.id, cx))) {
            noshape_ui::role::text_faint()
        } else {
            // Live L27: a warning's row is red like an error's, unless it only lost selections.
            if row_reads_red(status, state.and_then(|s| s.message.as_deref())) { noshape_ui::role::danger_text() } else { crate::ui::row_ink(selected || editing) }
        };
        let underdefined = !rolled_back && state.is_some_and(|s| s.underdefined);
        let id = f.id;
        let (name_tip, name_anchor): (SharedString, _) = (typed_name(f).into(), self.row_anchor(slot));
        // Onshape (live part-studio/16, 90, 95): hovering a row shows its
        // error, else what it depends on ("Extrude 1 <- Sketch 1"), else its
        // name, in a box beside the row. Worked out when it opens (the
        // dependencies scan the features above).
        let view = cx.entity().downgrade();
        let fallback = name_tip.clone();
        let tip = move |cx: &App| view.upgrade().and_then(|v| v.read(cx).row_tip_text(id, cx)).unwrap_or_else(|| fallback.clone());
        let manually_suppressed = f.suppressed;
        let hidden = self.feature_hidden(f, cx);
        // Sketches, planes and mate connectors can be hidden from the list.
        let rc = &self.row_ctx;
        // So is a FeatureScript feature that left planes (live 11-02: an eye on its row).
        // (A Form Tag's row too: live tg216-delete s17, Hide after Add selection to folder…; a Frame Tag's not, tg110-suppress s17.)
        let form_tag = f.type_id == "tag" && f.params.is("tagPurpose", "FORM");
        let hideable = form_tag || matches!(f.type_id.as_str(), "sketch" | "cPlane" | "mateConnector") || rc.sketches.contains(&id) || rc.planes.contains(&id);
        let first_config_input = rc.first_config_input.clone();
        let dyn_expr = f.suppression_expr.clone();
        let makes_faces = self.makes_own_faces(f);
        let has_appearance = rc.appearances.contains(&id);
        let is_sketch = rc.sketches.contains(&id);
        let sketch_feature = f.type_id == "sketch";
        // A sketch that failed, drawn nowhere (live ce438-sketch-plane-menu: its plane's Extrude deleted): Show
        // dimensions, Section view… and its appearance as a sketch's, but no Hide.
        let failed_sketch = sketch_feature && !is_sketch && errored;
        let swatch = self.sketch_swatch(id, cx);
        let has_plane = is_sketch || rc.planes.contains(&id);
        let plane_feature = f.type_id == "cPlane";
        // Live (qa5 derived, 1580–1582): a Derived feature that brought sketches has a ▸ before its icon; it lists them.
        let fold = (self.display.derived_sketches.iter().any(|(d, _)| *d == f.id) || self.display.planes.iter().any(|p| matches!(p.reference, Reference::ConstructionPlane { feature, .. } if feature == f.id))).then(|| {
        let open = self.ui.derived_open.contains(&f.id);
        let fid = f.id;
            div()
                .id(SharedString::from(format!("feat-exp-{fid}")))
                .flex_none()
                // Live 1582: caret ink at x 44, icon at 66.
                .w(noshape_ui::spaced(17.))
                .map(noshape_ui::tree_fold)
                .map(|d| noshape_ui::row_fold(d, crate::ui::caret(open)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    if !this.ui.derived_open.remove(&fid) {
                        this.ui.derived_open.insert(fid);
                    }
                    cx.notify();
                }))
        });
        let row = crate::ui::tree_row(SharedString::from(format!("feat-{}", f.id)), selected || editing)
            // Live (part-studio/495): the icon's ink starts at x 46, the name at 67.
            .pl(noshape_ui::tree_side(4., 0))
            .mr(px(noshape_ui::list_end()))
            .pr(noshape_ui::spaced(11.))
            .when(self.row_hover_filled(id, cx) && !(selected || editing), |d| d.bg(noshape_ui::role::row_hover()))
            .group("feature-row")
            .relative()
            // Rollback drop line (live part-studio/30): a small hollow blue
            // circle at its left end, shown while the bar is dragged over
            // (only built during a drag: its start redraws every row).
            .when(cx.has_active_drag() && !noshape_ui::floating(), |d| d.child(rollback_drop_dot(noshape_ui::role::accent_fill()).top(noshape_ui::spaced(-2.) + crate::ui::band_edge()).group_drag_over::<RollbackDrag>("feature-row", |s| s.visible())))
            .map(|d| self.rollback_line(d, self.ui.feature_drop.get() == Some((i, true)), |l| l, cx))
            // The same dot on a feature drag's line, top or bottom edge (F33).
            .when(cx.has_active_drag() && !noshape_ui::floating(), |d| {
                let after = self.ui.feature_drop.get() == Some((i, true));
                d.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .when(after, |d| d.bottom(noshape_ui::spaced(-3.) + crate::ui::band_edge()))
                        .when(!after, |d| d.top(noshape_ui::spaced(-2.) + crate::ui::band_edge()))
                        .size(noshape_ui::dot(6.))
                        .rounded(noshape_ui::round())
                        .border(noshape_ui::strong_line())
                        .border_color(noshape_ui::role::accent_fill())
                        // Live featurelist-gaps: rgb(202, 216, 237) inside the ring.
                        .bg(noshape_ui::role::surface_drop())
                        .when(self.ui.feature_drop_x.get().is_none() || self.ui.feature_drop.get().is_none_or(|(r, _)| r != i), |d| d.invisible()),
                )
            })
            .text_color(color)
            // Onshape (part-studio/31, 92): rolled back and suppressed rows are italic.
            .when(rolled_back || suppressed, |d| d.italic())
            .when(related && !selected && !editing, |d| d.bg(noshape_ui::role::state_related()))
            .when(related, crate::ui::related_line)
            .when(editing, |d| d.font_weight(crate::ui::edited_weight()))
            // Live 10-27 (`pending-regen`): edited while regeneration is paused.
            .when(self.row_ctx.pending.contains(&f.id), |d| d.font_weight(noshape_ui::bold()).italic())
            .children(fold)
            .child(
                div()
                    .relative()
                    .flex_none()
                    .debug_selector({
                        let name = f.name.clone();
                        move || format!("feature-icon:{name}")
                    })
                    // A custom feature's row shows its initials box (live qa5 FS4, custom-feature-row-icon-1123).
                    .child(match features::get(&f.type_id).filter(|_| noshape_model::custom::is_custom(&f.type_id)) {
                        Some(t) => crate::ui::initials_row_icon(t.name, status == FeatureStatus::Error && !rolled_back, selected || editing).when(rolled_back || suppressed || hidden, |d| d.opacity(noshape_ui::faded(0.5))),
                        None => crate::ui::marked_tree_icon(&feature_icon(&f.type_id), rolled_back || suppressed || hidden, underdefined.then_some(crate::ui::IconMark::Open), cx),
                    })
                    // Onshape list badges: under-defined sketch (12 px blue circle,
                    // undimmed, 8 px in from the icon's top-left). An error only turns
                    // the name red (part-studio/94).
                    // Missing selections / warnings: Onshape's 12 px yellow triangle
                    // badge on the icon's bottom right (live 2071, 2458 Refold),
                    // also on a failed feature that lost a selection (qa5 P1-18).
                    .when(warning_badge(status, self.missing_selections(f, state, cx), rolled_back), |d| d.child(crate::ui::warning_mark(cx)))
                    .when(underdefined, |d| d.child(underdefined_badge(cx))),
            )
            .child(match self.renaming.as_ref().filter(|(rid, _, _)| *rid == f.id) {
                // Live (qa4 r5 s8 (5)): Esc cancels; Enter or a click elsewhere
                // commits (dropping the subscription keeps the blur from it).
                // Live featurelist-feel D1 (qa FEEL-RENAME-INPUT-LOOK): a square 24 px box, a 1 px #1651B0 border, from 5 px
                // before the name to the list's right edge (over the row's right padding).
                Some((_, st, _)) => div()
                    .flex_1()
                    .h(noshape_ui::sm(24.))
                    .ml(noshape_ui::spaced(-5.))
                    .mr(noshape_ui::spaced(-16.))
                    .border_1()
                    .border_color(noshape_ui::role::accent_fill())
                    .bg(noshape_ui::role::surface_panel())
                    .map(noshape_ui::rename_box)
                    .flex()
                    .items_center()
                    .map(|d| {
                        #[cfg(test)]
                        let d = d.debug_selector(|| "rename-box".into());
                        d
                    })
                    // A press anywhere else (the graphics too, which keeps the keyboard where it was) blurs the input,
                    // which commits (live2 featurelist-feel 4: "Bar", then a click elsewhere).
                    .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        if this.renaming.is_some() {
                            let fh = this.focus.clone();
                            window.focus(&fh, cx);
                        }
                    }))
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                        if ev.keystroke.key == "escape" {
                            this.renaming = None;
                            cx.stop_propagation();
                            let fh = this.focus.clone();
                            window.focus(&fh, cx);
                            cx.notify();
                        }
                    }))
                    .child(gpui_kit::component::input::Input::new(st).appearance(false).xsmall().text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::field_side(4.)))
                    .into_any_element(),
                // Live (psb 10-21 p): a Hole's row shows its whole callout,
                // both parts ("Ø 6.6 mm ↧ 10 mm | ⌴Ø 11 mm ↧ 6.5 mm"), cut by
                // the ellipsis at the list's width.
                None => div().flex_1().truncate().when(suppressed, |d| d.line_through()).child(crate::ui::user_text(name.clone())).into_any_element(),
            })
            // In-context arrow (features referencing an Assembly context).
            .children(self.context_arrow(f, cx))
            // A feature from another document's version with a newer one: the blue update indicator, which opens the
            // Reference manager (live2 custom-feature-1118 e2 / e4).
            .when(self.ui.outdated_linked.contains(&id), |d| {
                let doc = self.doc.clone();
                d.child(
                    div()
                        .id(SharedString::from(format!("feat-update-{id}")))
                        .debug_selector(move || format!("feat-update-{id:?}"))
                        .map(|d| crate::ui_script::mark(d, || "button:Change version of linked document".into()))
                        .flex_none()
                        .map(|d| noshape_ui::row_end(d, px(0.), px(0.), crate::assets::icon("inserted-version-update", 16., cx)))
                        .cursor_pointer()
                        .tooltip(crate::ui::tooltip("Change version of linked document"))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Ui(noshape_ops::UiRequest::ReferenceManager)));
                        }),
                )
            })
            // Onshape's expression glyph on features with dynamic suppression,
            // suppressed or not (live ui 10-25 c: a grey #888 italic "fx" at the
            // row's right, tooltip "Dynamic suppression: {#s == 0}").
            .when_some(dyn_expr.clone().map(|e| format!("Dynamic suppression: {{{e}}}")), |d, e| {
                d.child(
                    div()
                        .id(SharedString::from(format!("feat-dyn-{id}")))
                        .flex_none()
                        .text_size(noshape_ui::text_step(13.))
                        .italic()
                        .text_color(noshape_ui::role::text_quiet())
                        .cursor_pointer()
                        .map(|d| noshape_ui::row_end(d, px(0.), px(0.), "fx"))
                        .tooltip(crate::ui::tooltip(e))
                        .on_click(cx.listener(move |this, _: &ClickEvent, w, cx| {
                            cx.stop_propagation();
                            this.edit_dynamic_suppression(id, w, cx);
                        })),
                )
            })
            // (None below the open sketch or feature: live hm1230-hideopen-sk2, -ex2, a click there hides nothing.)
            .when(hideable && !failed_sketch && !(rolled_back && self.edit.is_some()), |d| {
                d.child(
                    div()
                        .id(SharedString::from(format!("feat-eye-{}", f.id)))
                        .map(|d| noshape_ui::row_end(d, px(0.), noshape_ui::spaced(11.), crate::assets::icon(if hidden { "eye-off" } else { "eye" }, noshape_ui::eye_size(16.).into(), cx)))
                        .debug_selector({
                            let id = f.id;
                            move || format!("feat-eye-{id:?}")
                        })
                        .map(|d| crate::ui_script::mark(d, || format!("button:eye:{}", f.name)))
                        // Hidden or not, the eye shows only while the row is hovered (live errors-1118 list.png: a
                        // hidden sketch's row has no icon at rest).
                        .map(|d| crate::ui::hover_reveal(d, "feature-row"))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            this.set_visibility(&[Reference::Feature(id)], !hidden, cx);
                        })),
                )
            })

            .on_mouse_move(cx.listener(move |this, _: &MouseMoveEvent, _, cx| {
                if this.ui.row_tip_target_held.as_ref().is_some_and(|(t, moved)| *t != id && !moved.contains(&id)) {
                    this.ui.row_tip_target_held = None;
                    cx.notify();
                }
            }))
            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                // Hovering a feature highlights its geometry 100 ms later, and leaving clears it 100 ms later (live
                // feel/featurelist.json: featureHoverIn / Out debounced): sweeping across rows doesn't flash the model.
                // Leaving a row only counts while it is the one hovered (going row to row the next row's enter may
                // come first).
                let new = if *h { Some(id) } else { None };
                if !*h && this.ui.row_tip_target_held.as_ref().is_some_and(|(t, _)| *t == id) {
                    this.ui.row_tip_target_held = None;
                }
                if !*h && this.ui.rollback_drop_row == Some(id) {
                    this.ui.rollback_drop_row = None;
                    cx.notify();
                }
                // Let go once the pointer has stayed off it a moment: one passing over a row boundary and back keeps it
                // (entering another row lets it go too: the held row's leave can be lost while its dialog opens)
                // (live fl47-reorder-above-input s18: Sketch 2 dropped under the pointer, still no tooltip).
                if this.ui.row_tip_held == Some(id) && *h {
                    this.ui.row_tip_release = None;
                } else if this.ui.row_tip_held.is_some_and(|r| (r == id) != *h) {
                    if this.ui.row_name_tip.take().is_some() {
                        cx.notify();
                    }
                    this.ui.row_tip_release = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(ROW_TIP_RELEASE).await;
                        let _ = this.update(cx, |this, cx| {
                            this.ui.row_tip_held = None;
                            this.ui.row_name_tip = None;
                            this.ui.row_tip_release = None;
                            cx.notify();
                        });
                    }));
                }
                let coming = this.ui.list_hover_next.as_ref().map(|(n, _)| *n).unwrap_or(this.ui.list_hover);
                if coming == new || (!*h && coming != Some(id)) {
                    return;
                }
                let task = cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(LIST_HOVER_DEBOUNCE).await;
                    let _ = this.update(cx, |this, cx| {
                        this.ui.list_hover_next = None;
                        if this.ui.list_hover != new {
                            this.ui.list_hover = new;
                            this.refresh_scene(false, cx);
                        }
                    });
                });
                this.ui.list_hover_next = Some((new, task));
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                // A double-click drops the row's tooltip till the pointer leaves (live row-tip-dblclick-1124: a shown
                // one goes as the dialog opens); a quick one, before it showed, gets the name-only tip once the dialog
                // is open. A single click keeps it coming (live workflow 07, a click in Features to pattern).
                if ev.click_count >= 2 {
                    this.ui.row_tip_held = Some(id);
                    this.ui.row_name_tip = (this.ui.row_early_press == Some(id)).then(|| (id, crate::ui::row_name_tip(name_tip.clone(), name_anchor(), cx)));
                    cx.notify();
                    return;
                }
                this.ui.row_early_press = (!window.tooltip_shown()).then_some(id);
            }))
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                // A click that closed a right-click menu does nothing else (live ui-parity feature-row-mod-click-toggle),
                // a Ctrl+click neither (live ms416-ctrl-toggle s12: Extrude 1 stays selected, no menu).
                if crate::os_menu::click_closed_menu(ev, cx) || matches!(ev, ClickEvent::Mouse(m) if crate::os_menu::ctrl_press_closed_menu(m.down.position, cx)) {
                    return;
                }
                // Configure features: the clicked feature opens with its
                // configurable parameters outlined.
                if this.ui.configure_pick.is_some() {
                    this.edit_feature(id, window, cx);
                    if let Some(e) = &this.edit {
                        e.dialog.update(cx, |d, cx| {
                            d.configure_mode = true;
                            cx.notify();
                        });
                    }
                    return;
                }
                let now = cx.background_executor().now();
                let press = crate::viewport::platform_last_press();
                let again = this.ui.row_last_click.is_some_and(|(r, t, p)| r == id && behaviors::row_clicked_again(now.saturating_duration_since(t), press, p));
                this.ui.row_last_click = (!again).then_some((id, now, press.0));
                // A rolled-back or suppressed feature opens nothing: the first click's selection stays (live
                // fl-rollback-dblclick-rolled-back-feature s3, fl-suppress-then-edit-suppressed s5).
                if ev.click_count() >= 2 || again {
                    if !inactive {
                        this.edit_feature(id, window, cx);
                    }
                    return;
                }
                // A Plane feature's row feeds the section view dialog and an
                // open analysis tool like the default planes' rows (qa5 ADV1).
                let plane = this.display.planes.iter().find(|p| p.reference == Reference::FeaturePlane(id)).map(|p| p.reference.clone());
                if let Some(r) = &plane {
                    if this.ui.section_dialog.is_some() {
                        this.section_pick(r, window, cx);
                        return;
                    }
                    if this.edit.is_none() && this.ui.analysis_tool.is_some() && this.analysis_pick(r, cx) {
                        return;
                    }
                }
                // Taken, the row gives the keyboard back to the field, as a part row (live pc104-ts-sketch1 s10).
                if this.pick_feature_into_dialog(id, cx) {
                    if let Some(e) = &this.edit {
                        e.dialog.update(cx, |d, _| d.keyboard_left = false);
                    }
                    return;
                }
                // A dialog field that can't take it: nothing is picked, and the field loses the keyboard (live
                // mirror-face-pick-feature-in-list, mirror-part-entities-mate-connector: nothing focused after).
                if this.active_field_filter(cx).is_some() {
                    if let Some(e) = &this.edit {
                        e.dialog.update(cx, |d, _| d.keyboard_left = true);
                    }
                    window.focus(&this.ui.list_focus, cx);
                    cx.notify();
                    return;
                }
                // While sketching a row the sketch can't take selects nothing (live2 sketch-entry-1118: Extrude 1
                // clicked, nothing happens).
                if this.sketch.is_some() {
                    return;
                }
                // The Appearance dialog's "Faces or features" field keeps the keyboard (live ap467-feature-colour s5; the
                // list took it at the press).
                let faces_field = this.ui.appearance_edit.as_ref().is_some_and(|e| e.faces_left.is_none());
                this.click_feature(id, ev.modifiers().shift, cx);
                this.appearance_takes_picks(cx);
                window.focus(if faces_field { &this.focus } else { &this.ui.list_focus }, cx);
            }))
            // Live (feel/featurelist.json): the bar drops before a row from its top half, after it from its bottom half.
            // The row under it lights as hovered, its geometry too (live cov-1120 R8, m1-bar-drag.png; gpui's hover
            // sleeps during a drag).
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<RollbackDrag>, _, cx| {
                if !e.bounds.contains(&e.event.position) {
                    return;
                }
                let slot = Some((i, e.event.position.y >= e.bounds.center().y));
                // (No "Rollback bar" tooltip on the dropped bar until the pointer leaves it: qa FEEL-ROLLBACK-DROP-ROW.)
                this.ui.rollback_tip_off = true;
                this.ui.rollback_drop_row = Some(id);
                // Off a default geometry row: its light goes.
                if this.ui.rollback_drop_dg.take().is_some() {
                    this.hover = None;
                    this.refresh_scene(false, cx);
                }
                if this.ui.feature_drop.get() != slot || this.ui.list_hover != Some(id) {
                    this.ui.feature_drop.set(slot);
                    this.ui.list_hover = Some(id);
                    cx.notify();
                }
            }))
            .drag_over::<RollbackDrag>({
                let drop = self.ui.feature_drop.clone();
                move |s, _, _, _| {
                    noshape_ui::drop_edge(s, |s| {
                        let s = s.border_color(noshape_ui::role::accent_fill());
                        if drop.get() == Some((i, true)) { s.border_b_2() } else { s.border_t_2() }
                    })
                }
            })
            // At the slot the last move picked, not the row under the pointer now: a list autoscrolled under a still
            // pointer drops at its line (live2 fl-autoscroll-1118: live picks the slot only on a move).
            .on_drop(cx.listener(move |this, _: &RollbackDrag, _, cx| {
                let (r, after) = this.ui.feature_drop.take().unwrap_or((i, false));
                // The bar landing on the row's far side moves the row from under the pointer: its tooltip comes on
                // the next hover (live er391-rollback-above s20).
                if this.studio(cx).map(|s| s.rollback.unwrap_or(s.features.len())).is_some_and(|b| (b > r) != after) {
                    this.ui.rollback_drop_row = None;
                }
                this.drop_rollback(Some(r + after as usize), cx)
            }))
            // Live (F33): a blue pill with the feature's name, "2 items" for several (the selection and the pressed row).
            .drag_threshold(ROW_DRAG_PX)
            .on_drag(
                FeatureDrag {
                    id,
                    name: match self.selected_features.len() + usize::from(!selected) + usize::from(self.dragged_folder(cx).is_some()) {
                        n if n > 1 => format!("{n} items").into(),
                        _ => name.clone().into(),
                    },
                    folder: None,
                    refused: Default::default(),
                },
                {
                    let (slot, xs) = (self.ui.feature_drop.clone(), self.ui.feature_drop_x.clone());
                    move |d, grab, window, cx| {
                        let x = f32::from(window.mouse_position().x);
                        slot.set(None);
                        xs.set(Some((x, x)));
                        cx.new(|_| FeatureDragPill(grab, d.name.clone()))
                    }
                },
            )
            // Live (F33): the half of the hovered row the cursor is in picks
            // the slot, whichever way the drag goes: the upper half lands
            // before the row (line on its top edge), the lower half after it
            // (line on its bottom edge); the row gets the hover fill.
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<FeatureDrag>, _, cx| {
                if !e.bounds.contains(&e.event.position) {
                    return;
                }
                let x = f32::from(e.event.position.x);
                this.ui.feature_drop_scroll = f32::from(this.ui.list_scroll.offset().y);
                let slot = Some((i, e.event.position.y >= e.bounds.center().y));
                let x0 = this.ui.feature_drop_x.get().filter(|_| this.ui.feature_drop.get() == slot).map_or(x, |(x0, _)| x0);
                this.ui.feature_drop_x.set(Some((x0, x)));
                if this.ui.feature_drop.get() != slot {
                    this.ui.feature_drop.set(slot);
                    cx.notify();
                }
            }))
            .drag_over::<FeatureDrag>(|s, _, _, _| s.bg(noshape_ui::role::row_drop()))
            // The drop line stays at its last spot while the pointer is off the list (live featurelist.json
            // drag_ghost_outside_list), so it follows the drop slot rather than the row under the pointer.
            .when(cx.has_active_drag() && self.ui.feature_drop_x.get().is_some() && self.ui.feature_drop.get().is_some_and(|(r, _)| r == i), |d| {
                let after = self.ui.feature_drop.get() == Some((i, true));
                if noshape_ui::floating() {
                    return d.child(noshape_ui::list_drop_line(after));
                }
                let d = d.border_color(noshape_ui::role::accent_fill());
                if after { d.border_b_2() } else { d.border_t_2() }
            })
            .on_drop(cx.listener(move |this, d: &FeatureDrag, _, cx| {
                let (r, after) = this.ui.feature_drop.take().unwrap_or((i, false));
                if let Some(f) = d.folder {
                    return this.drop_folder_at(f, r, after, cx);
                }
                this.drop_features(d.id, r, after, cx);
            }));
        // No row tooltips while a row is dragged: one scheduled over a row the
        // drag passed showed after the drop over the moved row, naming the
        // other (REORDER-MISSING-MSG's stale tooltip).
        let row = if cx.has_active_drag() || self.ui.rollback_drop_row == Some(id) || self.ui.row_tip_held == Some(id) || self.ui.row_tip_target_held.as_ref().is_some_and(|(t, _)| *t == id) { row } else { crate::ui::with_lazy_side_tooltip(row, self.row_anchor(slot), tip) };
        let name_tip = self.ui.row_name_tip.as_ref().filter(|(r, _)| *r == id && self.edit.is_some()).map(|(_, v)| v.clone());
        let row = row.when_some(name_tip, |d, v| d.child(deferred(v).with_priority(1)));
        let view = cx.entity();
        // Roll to here unless the bar already sits right after this
        // feature, Roll to end while it isn't at the end (live qa4 r5 s2,
        // ROLL-LAST; `behaviors::roll_items`).
        let (here, to_end) = self.studio(cx).map(|s| behaviors::roll_items(i, s.rollback_index(), s.features.len())).unwrap_or((false, false));
        let below_open = rolled_back && self.edit.is_some() && self.studio(cx).is_some_and(|s| i < s.rollback_index());
        // A Tag names its sketch but builds nothing of it: no Edit Sketch, Show dimensions nor Zoom to selection (live
        // tg110-suppress s17).
        let tag = f.type_id == "tag";
        // Only its sketches above it (live ev1212-fl-reorder-error-then-suppress-error-row s5: Sketch 2 dragged below
        // Extrude 2, Extrude 2's menu has no Edit Sketch 2… nor Show dimensions), and not suppressed (live
        // ev1212-fl-suppress-sketch-then-delete-its-extrude s7: Sketch 3 suppressed, Extrude 3's menu has neither).
        let above = |s: &noshape_model::partstudio::PartStudio, sid: FeatureId| {
            let suppressed = s.feature(sid).is_some_and(|g| g.suppressed) || self.display.feature_state(sid).is_some_and(|x| x.status == FeatureStatus::Suppressed);
            !suppressed && s.index_of(sid).zip(s.index_of(f.id)).is_some_and(|(a, b)| a < b)
        };
        let source_sketch = self.studio(cx).filter(|_| !tag).and_then(|s| {
            noshape_model::interaction::used_sketches(&s.features, f).into_iter().find(|sid| above(s, *sid)).and_then(|sid| s.feature(sid).map(|g| (sid, typed_name(g))))
        });
        let used_sketches: Vec<(FeatureId, String)> = self.studio(cx).filter(|_| !tag).map(|s| edit_sketches(&s.features, f).into_iter().filter(|(sid, _)| above(s, *sid)).collect()).unwrap_or_default();
        let linked_doc = noshape_ops::workspace_update::linked_feature(&f.type_id).map(|(x, _)| x.path);
        let linked_outdated = self.ui.outdated_linked.contains(&id);
        let library_link = library_link(f);
        let feature_name = f.name.clone();
        // A Variable's row has no Rename nor Zoom to selection (live var-delete-used-variable s11), a Delete part's no Zoom
        // to selection (live dp59-suppress s8).
        let variable = f.type_id == "assignVariable";
        // Nor a Cut list's, which has no appearance either (live cl218-delete s15).
        let cut_list = f.type_id == "cutlist";
        // Nor a New solid feature whose parts a later Boolean consumed: it lights no geometry (live
        // ev1213-subtract-consumed-extrude2-row-hover-and-menu; an Add extrude merged into Part 1 keeps the row).
        let consumed = !makes_faces
            && !errored
            && matches!(f.type_id.as_str(), "extrude" | "revolve" | "sweep" | "loft")
            && matches!(f.params.enum_("operationType"), "NEW" | "")
            && self.display.feature_state(id).is_none_or(|x| matches!(x.status, FeatureStatus::Ok | FeatureStatus::Info | FeatureStatus::Warning));
        // Nor a Mate connector's (live hm1227-rowmenu-ps t1 and t2 s88).
        let no_zoom = variable || tag || cut_list || consumed || matches!(f.type_id.as_str(), "deleteBodies" | "mateConnector");
        // A Derived feature's source studio ("Switch to qa5 src", live "qa5
        // derived" (6)).
        let derived_source: Option<(TabId, String)> = (f.type_id == "importDerived")
            .then(|| {
                let key = f.params.text("partStudio").trim().to_string();
                self.doc.read(cx).session.doc.tabs.iter().find(|t| t.id.to_string() == key).map(|t| (t.id, t.name.clone()))
            })
            .flatten();
        row.os_context_menu_ctrl_click_offset(crate::os_menu::MENU_AT_ROW, move |menu, window, cx| {
            // The open feature's own row has no menu, a sketch's neither (live hm0101-rowown; a new one's row has
            // none anyway); the press takes the keyboard from a feature's fields (hm0101-rowesc s83).
            if let Some(dialog) = view.read(cx).dialog_of_row(id, cx) {
                if view.read(cx).sketch.is_none() {
                    dialog.update(cx, |d, cx| d.apply_typed(window, cx));
                }
                return menu;
            }
            let menu = Self::escape_closes_dialog(menu, &view);
            view.update(cx, |this, cx| {
                // A right press on a row takes the keyboard out of a panel's field (live feature-menu-configure-suppression:
                // the page's body); a dialog keeps its own.
                if this.edit.is_none() && !this.focus.is_focused(window) {
                    window.focus(&this.focus, cx);
                }
                // (The open menu lights the row from here: the pointer's leave can be lost behind the menu.)
                this.ui.list_hover_next = None;
                let hovered = this.ui.list_hover.take().is_some();
                let dark = crate::os_menu::beside_a_menu(cx);
                if hovered || this.ui.list_menu != Some(id) || this.ui.menu_dark != dark {
                    this.ui.list_menu = Some(id);
                    this.ui.menu_dark = dark;
                    this.refresh_scene(false, cx);
                    cx.notify();
                }
            });
            // Onshape's feature context menu (live capture order); commands act
            // on every selected feature when the clicked one is selected.
            // A pick leaves nothing selected behind the menu, a dismissed sketch row's menu does (live rollback-menus 11-21:
            // Sketch 1's menu after its own Roll to here has no Section view…).
            let item = |label: &str, f: ViewAction| {
                let v = view.clone();
                crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, w, cx| {
                    v.update(cx, |this, cx| {
                        this.ui.list_menu = None;
                        this.ui.menu_left = None;
                        f(this, w, cx);
                        this.refresh_scene(false, cx);
                    })
                })
            };
            // Live (ui-parity feature-row-rclick-other-selected): right-clicking a row outside the selection
            // keeps the selection and the menu acts on it and the row.
            let targets = move |this: &PartStudioView| {
                let mut t = this.selected_features.clone();
                if !t.contains(&id) {
                    t.push(id);
                }
                t
            };
            // A selected folder the row isn't in makes it a selection's menu too (live2 ev1212-fl-folder-second-folder-undo-redo
            // s15: F1 selected, Extrude 1's row: Add selection to folder…, Suppress, Dynamic suppression, Clear selection,
            // Add appearance to feature…, Delete).
            let other_folder = view.read(cx).ui.selected_folder.is_some_and(|f| !view.read(cx).folder_features(f, cx).contains(&id));
            let multi = targets(view.read(cx)).len() > 1 || other_folder;
            // Live (assembly/142): once an expression is set the row offers
            // "Unsuppress" (drops the expression) and "Edit dynamic
            // suppression" in place of Suppress and the submenu.
            let has_expr = dyn_expr.is_some();
            // Unsuppress on a feature its expression suppresses drops the
            // expression (live assembly/142); otherwise Suppress / Unsuppress.
            let suppress = if has_expr && suppressed {
                item("Unsuppress", Box::new(move |this, _, cx| this.clear_dynamic_suppression(id, cx)))
            } else {
                item(if manually_suppressed { "Unsuppress" } else { "Suppress" }, Box::new(move |this, _, cx| {
                    let t = targets(this);
                    this.set_suppressed(t, !manually_suppressed, cx);
                }))
            };
            // Dynamic suppression ▸ Add expression… ("Unsuppressed if").
            let vd = view.clone();
            let dynamic = move |m: crate::os_menu::OsMenu, window: &mut Window, cx: &mut Context<crate::os_menu::OsMenu>| {
                // Live (ui 10-25 c (2)): Edit dynamic suppression ▸ Edit
                // expression…, Remove expression.
                if has_expr {
                    let (v1, v2) = (vd.clone(), vd.clone());
                    return m.submenu("Edit dynamic suppression", window, cx, move |sm, _, _| {
                        sm.item(crate::os_menu::OsMenuItem::new("Edit expression…").on_click(move |_, w, cx| v1.update(cx, |this, cx| this.edit_dynamic_suppression(id, w, cx))))
                            .item(crate::os_menu::OsMenuItem::new("Remove expression").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.remove_dynamic_suppression(id, cx))))
                    });
                }
                m.submenu("Dynamic suppression", window, cx, move |sm, _, _| {
                    let v1 = vd.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Add expression…").on_click(move |_, w, cx| v1.update(cx, |this, cx| this.edit_dynamic_suppression(id, w, cx))))
                })
            };
            // Faces selected in the graphics count with the row (live cm375-row-face-sel: the top face and Extrude 1's
            // row, "Add appearance to 2 selections…").
            let faces_selected = view.read(cx).selected_faces();
            let with_faces = if faces_selected.is_empty() { Vec::new() } else { view.read(cx).selection_appearance_rows(&[], &[id], &faces_selected, cx) };
            let appearance = |m: crate::os_menu::OsMenu| {
                if is_sketch || failed_sketch {
                    m.item(item("Edit sketch appearance…", Box::new(move |this, w, cx| this.edit_appearance(appearance::EditTarget::Feature(id, None), w, cx))).swatch(swatch))
                } else if makes_faces && !with_faces.is_empty() {
                    with_faces.iter().cloned().fold(m, |m, (label, target, swatch)| {
                        let row = item(&label, Box::new(move |this, w, cx| this.edit_appearance(target.clone(), w, cx)));
                        m.item(appearance::menu_row(row, &label, swatch))
                    })
                } else if makes_faces {
                    // Live (menus/rmb-ps-featurelist-fillet): with its icon, as Delete.
                    m.item(item(if has_appearance { "Edit feature appearance…" } else { "Add appearance to feature…" }, Box::new(move |this, w, cx| this.edit_appearance(appearance::EditTarget::Feature(id, None), w, cx))).icon_name("add-appearance"))
                } else {
                    m
                }
            };
            let delete = item("Delete", Box::new(move |this, _, cx| {
                let t = targets(this);
                this.delete_features(t, cx);
            }))
            .icon_name("menu-delete");
            let folder = item("Add selection to folder…", Box::new(move |this, window, cx| {
                let t = targets(this);
                // The clicked row joins the selection while the name prompt is open (live2
                // ev1212-fl-menu-add-selection-to-folder-undo-redo s4-7: Extrude 2 selected, count 1).
                if !this.selected_features.contains(&id) {
                    this.selected_features = t.clone();
                    this.ui.anchor = Some(id);
                    this.refresh_scene(false, cx);
                }
                // A selected folder goes in with them, and what lies between (live2
                // ev1212-fl-folder-second-folder-undo-redo s18-25: F1 selected, Extrude 1's row: F2 (3)).
                let mut t = t;
                if let Some(f) = this.ui.selected_folder {
                    for x in this.folder_features(f, cx) {
                        if !t.contains(&x) {
                            t.push(x);
                        }
                    }
                }
                this.open_folder_prompt(t, window, cx);
            }));
            // Live (feel/featurelist.json "feature_and_plane_on_feature"): with a default plane selected too, the
            // planes' items, Clear selection and the feature's appearance; no Delete.
            let planes: Vec<Reference> = view.read(cx).selection.iter().filter(|r| matches!(r, Reference::Plane(_))).cloned().collect();
            if !planes.is_empty() {
                let (p1, p2, p3) = (planes.clone(), planes.clone(), planes);
                let m = menu
                    .item(item("Size to Part Studio", Box::new(move |this, _, cx| {
                        for r in &p1 {
                            this.size_plane_to_studio(r.clone(), cx);
                        }
                    })))
                    .separator()
                    .item(item("Hide other planes", Box::new(move |this, _, cx| this.hide_planes(p2.first(), cx))))
                    .item(item("Hide all planes", Box::new(|this, _, cx| this.hide_planes(None, cx))))
                    .item(item("Section view…", Box::new(move |this, w, cx| this.section_through_all(&p3, w, cx))).icon_name("menu-section-view"))
                    .separator()
                    .item(item("Clear selection", Box::new(|this, _, cx| {
                        this.selection.clear();
                        this.selected_features.clear();
                        this.refresh_scene(false, cx);
                        cx.notify();
                    })))
                    .separator();
                return appearance(m);
            }
            if multi {
                return Self::selection_feature_menu(&view, id, targets(view.read(cx)), None, menu, window, cx);
            }
            // Roll to here unless the bar is right after the feature; Roll to
            // end while the bar isn't at the end (live qa4 r5 s2 rollback
            // follow-up).
            let rolls = move |m: crate::os_menu::OsMenu| {
                let mut m = m;
                if here || to_end {
                    m = m.separator();
                }
                if here {
                    m = m.item(item("Roll to here", Box::new(move |this, _, cx| this.set_rollback(Some(i + 1), cx))));
                }
                if to_end {
                    m = m.item(item("Roll to end", Box::new(move |this, _, cx| this.set_rollback(None, cx))));
                }
                m
            };
            // Live (behaviours "psui (11-20 19:11)"): a sketch row right-clicked, its menu closed, leaves the sketch
            // selected unshown; the other rows' menus offer Section view… after Add selection to folder….
            let section_left = view.read(cx).ui.menu_left.filter(|&s| s != id && !is_sketch && !sketch_feature);
            // A face selected in the graphics: Section view… through it (live cm375-row-face-sel).
            let faces: Vec<Reference> = view.read(cx).selection.iter().filter(|r| matches!(r, Reference::Face(_))).cloned().collect();
            let section = move |m: crate::os_menu::OsMenu| match section_left {
                Some(sid) => m.item(item("Section view…", Box::new(move |this, w, cx| this.section_through_all(&[Reference::Sketch(sid)], w, cx))).icon_name("menu-section-view")),
                None if !faces.is_empty() => {
                    let faces = faces.clone();
                    m.item(item("Section view…", Box::new(move |this, w, cx| this.section_through_all(&faces, w, cx))).icon_name("menu-section-view"))
                }
                None => m,
            };
            // Live 27043, rollback-menus (11-21): a sketch's row offers Hide other / all sketches when the Part Studio has
            // other sketches.
            let other_sketches = sketch_feature && view.read(cx).studio(cx).is_some_and(|s| s.features.iter().any(|g| g.id != id && g.type_id == "sketch"));
            let hide_sketches = move |m: crate::os_menu::OsMenu| {
                m.item(item("Hide other sketches", Box::new(move |this, _, cx| this.hide_sketches(Some(id), cx)))).item(item("Hide all sketches", Box::new(|this, _, cx| this.hide_sketches(None, cx))))
            };
            // Live feature-menu-configure-suppression: Dynamic suppression, then Configure suppression; rollto-menus
            // (11-20): a feature whose suppression is configured offers Unconfigure suppression instead.
            let suppression_configured = view.read(cx).studio(cx).is_some_and(|s| s.configuration.configured.iter().any(|c| c.feature == id && c.param == noshape_model::configuration::SUPPRESSED_PARAM));
            let configure_name = feature_name.clone();
            let configure_input = first_config_input.clone();
            // With a Checkbox input first, live names it (config-checkbox-suppression: "Configure suppression with Thick").
            let configure_with = view.read(cx).studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| Some(&i.id) == configure_input.as_ref()).cloned())
                .filter(|i| matches!(i.kind, noshape_model::configuration::ConfigInputKind::Checkbox { .. }))
                .map(|i| format!("Configure suppression with {}", i.name));
            // With two inputs or more, a submenu of them (live cfg45-list-checkbox s32-s34: Size, Pin).
            let all_inputs: Vec<(String, String)> = view.read(cx).studio(cx).map(|s| s.configuration.inputs.iter().map(|i| (i.id.clone(), i.name.clone())).collect()).unwrap_or_default();
            let configure = move |m: crate::os_menu::OsMenu, window: &mut Window, cx: &mut Context<crate::os_menu::OsMenu>| {
                if suppression_configured {
                    return m.item(item("Unconfigure suppression", Box::new(move |this, _, cx| {
                        this.edit_config(noshape_ops::config::UNCONFIGURE_PARAMETER, cx, |ps| {
                            noshape_ops::config::unconfigure_parameter(ps, id, noshape_model::configuration::SUPPRESSED_PARAM);
                        });
                    })));
                }
                let Some(first) = configure_input.clone() else { return m };
                // Configure suppression adds the feature to the configuration table.
                let action = |input: String| -> ViewAction {
                    let name = configure_name.clone();
                    Box::new(move |this, _, cx| {
                        this.add_configured(id, noshape_model::configuration::SUPPRESSED_PARAM, &input, cx);
                        this.right_panel = Some(config_panel::RightPanel::Configurations);
                        // Live feature-menu-configure-suppression: "Extrude 1 suppression configured in Configuration".
                        let input_name = this.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input).map(|i| i.name.clone())).unwrap_or_else(|| input.clone());
                        this.message = Some((FeatureStatus::Info, format!("{name} suppression configured in {input_name}")));
                        cx.notify();
                    })
                };
                if all_inputs.len() > 1 {
                    let items: Vec<crate::os_menu::OsMenuItem> = all_inputs.iter().map(|(input, name)| item(name, action(input.clone()))).collect();
                    return m.submenu("Configure suppression", window, cx, move |sm, _, _| items.into_iter().fold(sm.unread(), |sm, i| sm.item(i)));
                }
                m.item(match &configure_with {
                    None => item("Configure suppression", action(first)),
                    Some(label) => item(label, action(first)),
                })
            };
            // Below the open sketch or feature: no folder, rolls or Delete, and a hidden sketch has no Show (live
            // hm1230-hideopen-sk1, -ex1, hm1231-hideopen-menus).
            if below_open {
                let sketching = view.read(cx).sketch.is_some();
                let mut m = menu.when(!variable, |m| m.item(item("Rename", Box::new(move |this, w, cx| this.start_rename(id, w, cx)))).separator());
                if sketch_feature {
                    if hidden {
                        m = m.item(item("Show all sketches", Box::new(|this, _, cx| this.show_all_sketches(cx))));
                    } else if other_sketches {
                        m = hide_sketches(m);
                    }
                    if sketching {
                        m = m.item(item("Section view…", Box::new(move |this, w, cx| this.section_through_all(&[Reference::Sketch(id)], w, cx))).icon_name("menu-section-view"));
                    }
                    m = m.separator();
                }
                m = configure(dynamic(m.item(suppress), window, cx), window, cx);
                let picked = view.read(cx).selected_in_dialog(cx);
                if !sketching && !picked.is_empty() {
                    m = m
                        .separator()
                        .item(item("Zoom to selection", Box::new(move |this, _, cx| this.zoom_to(picked.clone(), cx))))
                        .item(item("Clear selection", Box::new(|this, _, cx| this.clear_selection_from_menu(cx))));
                }
                return m;
            }
            // A suppressed feature, by hand or by its expression, and a rolled
            // back one (live qa4 r5 s8 (3), ui 10-25 c (2), s2 rollback
            // follow-up): Rename | Add selection to folder… | Suppress or
            // Unsuppress, (Edit) dynamic suppression ▸ | Roll to here, Roll to
            // end | Delete (Add comment is collaboration, cloud). Rolled back
            // (live rollback-menus 11-21): Section view… or a sketch's Hide
            // other / all sketches after the folder, Configure suppression
            // after Dynamic suppression.
            // A Variable feature has no Rename (live hm1218-vars: a rolled-back one's menu starts Add selection to folder…).
            if suppressed || rolled_back {
                let mut m = menu.when(!variable, |m| m.item(item("Rename", Box::new(move |this, w, cx| this.start_rename(id, w, cx)))).separator()).item(folder);
                if rolled_back {
                    m = section(m);
                    if other_sketches {
                        m = hide_sketches(m);
                    }
                } else if sketch_feature && !hidden {
                    // A suppressed sketch shows (live fl-suppress-used-sketch s5): Hide other / all sketches, Section view….
                    if other_sketches {
                        m = hide_sketches(m);
                    }
                    m = m.item(item("Section view…", Box::new(move |this, w, cx| this.section_through_all(&[Reference::Sketch(id)], w, cx))).icon_name("menu-section-view"));
                }
                m = dynamic(m.separator().item(suppress), window, cx);
                if rolled_back {
                    m = configure(m, window, cx);
                }
                // A sketch entity selected behind a suppressed row (live used22-break-open s66): Zoom to selection,
                // Clear selection, and its sketch's Edit sketch appearance… after the rolls.
                let behind = suppressed.then(|| view.read(cx).selection.iter().find_map(|r| match r { Reference::SketchEntity { sketch, .. } => Some(*sketch), _ => None })).flatten();
                // Anything else selected: Clear selection alone (live2 hm1220-flist-rbdbl s42, the rolled-back row selected).
                let selected = !view.read(cx).selection.is_empty() || !view.read(cx).selected_features.is_empty();
                if behind.is_some() || selected {
                    m = m.separator();
                    if behind.is_some() {
                        m = m.item(item("Zoom to selection", Box::new(|this, _, cx| this.zoom_to_selection(cx))));
                    }
                    m = m
                        .item(item("Clear selection", Box::new(|this, _, cx| {
                            this.selection.clear();
                            this.selected_features.clear();
                            this.refresh_scene(false, cx);
                            cx.notify();
                        })));
                }
                let mut m = rolls(m);
                if let Some(s) = behind {
                    m = m.separator().item(item("Edit sketch appearance…", Box::new(move |this, w, cx| this.edit_appearance(appearance::EditTarget::Feature(s, None), w, cx))));
                }
                return m.separator().item(delete);
            }
            let rename = item("Rename", Box::new(move |this, w, cx| this.start_rename(id, w, cx)));
            let mut m = menu.when(!variable, |m| m.item(rename).separator()).item(item("Edit…", Box::new(move |this, w, cx| this.edit_feature(id, w, cx))));
            // Live 1714 / 1717: a failed feature adds Edit healthy moment of
            // <feature>…, which opens its normal edit dialog.
            if errored {
                m = m.item(item(&format!("Edit healthy moment of {feature_name}…"), Box::new(move |this, w, cx| this.edit_feature(id, w, cx))));
            }
            // Live2 custom-feature-1118: a feature from another document's version offers Update linked document… (the
            // Reference manager, with a newer version) and Open linked document.
            if let Some(path) = linked_doc.clone() {
                if linked_outdated {
                    let doc = view.read(cx).doc.clone();
                    m = m.item(item("Update linked document…", Box::new(move |_, _, cx| doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Ui(noshape_ops::UiRequest::ReferenceManager))))));
                }
                m = m.item(item("Open linked document", Box::new(move |this, _, cx| this.open_linked_document(path.clone(), cx))));
            }
            if used_sketches.len() > 1 {
                m = edit_sketches_submenu(m, used_sketches.clone(), view.clone(), |this, _, cx| {
                    this.ui.list_menu = None;
                    this.ui.menu_left = None;
                    this.refresh_scene(false, cx);
                }, window, cx);
            } else if let Some((sid, sname)) = source_sketch.clone() {
                // Live (de-sc-4): „Sketch 1 [Skizze]“ bearbeiten …, the sketch's
                // type in brackets unless its name contains it (in the UI
                // language; English "Edit Sketch 1…", "Edit Boss sketch 1…",
                // MENU-SKETCH-TAG).
                let sketch_type = crate::i18n::type_name("Sketch");
                let shown = if needs_type_tag(&sname, &sketch_type) { format!("{sname} [{sketch_type}]") } else { sname.clone() };
                m = m.item(item(&format!("Edit {shown}…"), Box::new(move |this, w, cx| this.edit_feature(sid, w, cx))));
            }
            if is_sketch {
                m = m.item(item("Copy sketch", Box::new(move |this, _, cx| this.copy_sketch(id, cx))));
                // Only with something to paste (live ui-parity sketch-row-menu-paste-into-sketch: after Copy sketch).
                if PartStudioView::clipboard_has_sketch(cx) || PartStudioView::clipboard_has_sketch_entities(cx) {
                    m = m.item(item("Paste into sketch", Box::new(move |this, _, cx| this.paste_into_sketch(id, cx))));
                }
            }
            if is_sketch || failed_sketch || source_sketch.is_some() {
                m = m.item(item("Show dimensions", Box::new(move |this, w, cx| {
                    if let Some(sk) = this.dimensions_sketch(id, cx) {
                        this.show_dimensions(sk, (sk != id).then_some(id), w, cx);
                    }
                })));
            }
            m = m.separator().item(folder);
            // A Plane feature's row has the default planes' items too (live hm1227-rowmenu-plane s18, s46).
            let plane = Reference::FeaturePlane(id);
            let is_plane = plane_feature && view.read(cx).display.planes.iter().any(|p| p.reference == plane);
            // A Mate connector's row: New sketch… on it, and Section view… through it after Hide (live hm1227-rowmenu-ps s88).
            let connector = view.read(cx).display.connectors.iter().map(|c| c.reference.clone()).find(|r| matches!(r, Reference::MateConnector { feature, .. } if *feature == id));
            if let Some(r) = connector.clone() {
                m = m.separator().item(
                    item("New sketch…", Box::new(move |this, w, cx| {
                        this.selection = vec![r.clone()];
                        this.selected_features.clear();
                        this.start_feature("sketch", w, cx);
                    }))
                    .icon_name("sketch"),
                );
            } else if is_plane {
                m = m.separator();
                if PartStudioView::clipboard_has_sketch(cx) {
                    let r = plane.clone();
                    m = m.item(item("Paste sketch", Box::new(move |this, _, cx| this.paste_sketch_onto(r.clone(), cx))));
                }
                let start = |label: &str, icon: &'static str, tool: &'static str| {
                    let r = plane.clone();
                    item(label, Box::new(move |this, w, cx| {
                        this.selection = vec![r.clone()];
                        this.selected_features.clear();
                        this.start_feature(tool, w, cx);
                    })).icon_name(icon)
                };
                let r = plane.clone();
                m = m
                    .item(start("New sketch…", "sketch", "sketch"))
                    .item(start("Offset plane…", "plane", "cPlane"))
                    .item(item("Size to Part Studio", Box::new(move |this, _, cx| this.size_plane_to_studio(r.clone(), cx))));
            } else {
                m = section(m);
            }
            if hideable {
                m = m.separator();
                if !failed_sketch {
                    m = m.item(item(if hidden { "Show" } else { "Hide" }, Box::new(move |this, _, cx| {
                        let t: Vec<Reference> = targets(this).into_iter().map(Reference::Feature).collect();
                        this.set_visibility(&t, !hidden, cx);
                    })).icon_name(if hidden { "eye" } else { "eye-off" }));
                }
                if !hidden && other_sketches {
                    m = hide_sketches(m);
                }
                // Live 1714, ui-parity sketch-rows-hide-other-sketches: a hidden sketch's row offers Show all
                // sketches when there are other sketches, shown or not (one sketch alone: Show only).
                let others_hidden = is_sketch && hidden && view.read(cx).display.sketches.iter().any(|s| s.feature != id);
                if others_hidden {
                    m = m.item(item("Show all sketches", Box::new(|this, _, cx| this.show_all_sketches(cx))));
                }
            }
            if is_plane {
                let (keep, through) = (plane.clone(), plane);
                m = if hidden {
                    m.item(item("Show all planes", Box::new(|this, _, cx| this.show_all_planes(cx))))
                } else {
                    m.item(item("Hide other planes", Box::new(move |this, _, cx| this.hide_planes(Some(&keep), cx))))
                        .item(item("Hide all planes", Box::new(|this, _, cx| this.hide_planes(None, cx))))
                };
                m = m.separator().item(item("Section view…", Box::new(move |this, w, cx| this.section_through(through.clone(), w, cx))).icon_name("menu-section-view"));
            }
            if let Some(r) = connector {
                m = m.separator().item(item("Section view…", Box::new(move |this, w, cx| this.section_through(r.clone(), w, cx))).icon_name("menu-section-view"));
            }
            if is_sketch {
                // Live order: Create Drawing of Sketch N…, Export as DXF/DWG… (a sketch view; asb).
                let sk_name = feature_name.clone();
                m = m.separator().item(item(&format!("Create Drawing of {sk_name}…"), Box::new(move |this, w, cx| crate::drawing_create::request_create_drawing_of_sketch(this.tab, id, &sk_name, w, cx))).icon_name("menu-create-drawing"));
                m = m.item(item("Export as DXF/DWG…", Box::new(move |this, w, cx| this.open_cad_export(flat_export::CadSource::Sketch(id), w, cx))));
            }
            m = m.separator();
            // Live 1714 (secmenu-rerecord-1121: on a plain right-click too): Section view… through the sketch, before Suppress;
            // none on the sketch right above a rolled-back bar (live rollback-menus 11-21).
            let at_bar = view.read(cx).studio(cx).and_then(|s| s.rolled_to_sketch()) == Some(id);
            if (is_sketch || failed_sketch) && !at_bar {
                m = m.item(item("Section view…", Box::new(move |this, w, cx| this.section_through_all(&[Reference::Sketch(id)], w, cx))).icon_name("menu-section-view"));
            }
            m = dynamic(m.item(suppress), window, cx);
            m = configure(m, window, cx);
            // A profile from a library (live hm1222-framemenu, -framemenu2): Update linked document… opens the Reference
            // manager, Open linked document the profile's library document.
            if let Some(link) = library_link.clone() {
                let doc = view.read(cx).doc.clone();
                m = m.item(item("Update linked document…", Box::new(move |_, _, cx| doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::Ui(noshape_ops::UiRequest::ReferenceManager))))));
                m = m.item(item("Open linked document", Box::new(move |this, _, cx| this.open_library_document(link.clone(), cx))));
            }
            if let Some((tab, name)) = derived_source.clone() {
                m = m.separator().item(item(&format!("Switch to {name}"), Box::new(move |_, _, cx| cx.emit(PartStudioEvent::ActivateTab(tab)))).icon_name("part-studio"));
            }
            // (The selection as it was after: live zoom-to-selection-feature-part-high-quality s3.)
            m = m.separator().when(!errored && !no_zoom, |m| m.item(item("Zoom to selection", Box::new(move |this, _, cx| {
                if this.selected_features.contains(&id) {
                    this.zoom_to_selection(cx);
                    return;
                }
                let prev = (std::mem::take(&mut this.selection), std::mem::replace(&mut this.selected_features, vec![id]));
                this.zoom_to_selection(cx);
                (this.selection, this.selected_features) = prev;
            }))));
            if has_plane {
                m = m.item(item("View normal to", Box::new(move |this, _, cx| {
                    let r = if is_sketch {
                        this.display.sketches.iter().find(|s| s.feature == id).and_then(|s| s.curves.first().map(|c| Reference::SketchEntity { sketch: id, entity: c.entity })).unwrap_or(Reference::FeaturePlane(id))
                    } else {
                        Reference::FeaturePlane(id)
                    };
                    let prev = std::mem::replace(&mut this.selection, vec![r]);
                    this.view_normal(cx);
                    this.selection = prev;
                })));
            }
            // Live (ui-parity feature-menu-add-to-folder): with something selected, Clear selection.
            let something_selected = { let v = view.read(cx); !v.selection.is_empty() || !v.selected_features.is_empty() };
            if something_selected {
                m = m.item(item("Clear selection", Box::new(|this, _, cx| {
                    this.selection.clear();
                    this.selected_features.clear();
                    this.refresh_scene(false, cx);
                    cx.notify();
                })));
            }
            m = m.separator().item(item("Show dependencies…", Box::new(move |this, _, cx| {
                this.ui.dependencies = Some(id);
                cx.notify();
            })));
            m = rolls(m);
            // Live (tg216-delete s18): a Form Tag's row has Expand and Collapse after Show dependencies….
            if form_tag {
                let (ve, vc) = (view.clone(), view.clone());
                m = m.separator().submenu("Expand", window, cx, move |sm, _, _| {
                    let v = ve.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Expand all").on_click(move |_, _, cx| v.update(cx, |this, cx| this.set_all_folders_collapsed(false, cx))))
                });
                m = m.submenu("Collapse", window, cx, move |sm, _, _| {
                    let v = vc.clone();
                    sm.item(crate::os_menu::OsMenuItem::new("Collapse all").on_click(move |_, _, cx| v.update(cx, |this, cx| this.set_all_folders_collapsed(true, cx))))
                });
            }
            if is_sketch || failed_sketch || (makes_faces && !cut_list) {
                m = appearance(m.separator());
            }
            m.separator().item(delete)
        })
        .into_any_element()
    }

    /// What the feature dialog covers: plane names and the graphics
    /// preferences dialog.
    fn render_viewport_underlay(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        // Plane names are drawn by the scene (scene_builder: in the plane,
        // hidden by parts in front, live selection/02); in-plane text the
        // parts don't hide goes here.
        let mut fills = Vec::new();
        // Inspection datums: black, the selected one in the selection
        // color.
        let sel = Rgba::from(Hsla::from(noshape_ui::role::accent_fill()));
        let ink = if noshape_scene::view_look::new_look() { crate::theme::rgba(crate::theme::view().dimension.callout) } else { Rgba::default() };
        for (contours, selected) in self.annotation_contours(cx) {
            let color = if selected { [sel.r, sel.g, sel.b, 1.0] } else { [ink.r, ink.g, ink.b, 1.0] };
            fills.push(noshape_render::overlay::WorldFill { contours: std::sync::Arc::new(contours), color });
        }
        // Shown dimensions' labels, in their sketch plane.
        fills.extend(self.shown_dims_fills(cx));
        // An open sketch's dimension labels in an oblique view.
        fills.extend(self.sketch_dimension_fills(cx));
        // The sketch's name, in its plane.
        let name = self.sketch_name_contours(cx);
        if let Some(at) = value_ink::middle(&name) {
            let c = crate::theme::rgba(self.text_ink(value_ink::Value::Name, at, crate::theme::view().sketch.name, cx));
            fills.push(noshape_render::overlay::WorldFill { contours: std::sync::Arc::new(name), color: [c.r, c.g, c.b, c.a] });
        }
        // The boxes keep their screen size: their drag handles follow the camera (so does Move face's ring at its
        // least on-screen radius).
        if self.studio(cx).is_some_and(|s| !s.annotations.is_empty()) || self.manip_follows_camera(cx) {
            self.sync_manipulator(cx);
        }
        self.viewport.update(cx, |vp, cx| vp.set_plane_labels(fills, cx));
        // Graphics preferences (Camera and render options), in the dialog place.
        if let Some((d, _)) = &self.ui.graphics_dialog {
            out.push(noshape_ui::form_placed(div().absolute(), 0., 3.).child(d.clone()).into_any_element());
        }
        out
    }

    /// The feature dialog. It sits between the two overlay slices rather
    /// than in one, so a keystroke or caret blink in its fields leaves them
    /// cached.
    fn render_dialog_layer(&self) -> Option<AnyElement> {
        let e = self.edit.as_ref()?;
        // Live (dom/dialog-sketch-text, sk-tool-insert-image): the Text and
        // Insert dialogs take the sketch dialog's place while open.
        if self.sketch.as_ref().is_some_and(|s| s.text_dialog_open()) || self.insert_dialog_open() {
            return None;
        }
        // Moved dialogs keep their place (Onshape lets you drag them).
        let (left, top) = { let p = behaviors::feature_dialog_pos(); (p.x, p.y) };
        // Onshape: at the viewport's left edge, 3 px under the toolbar.
        let size = self.ui.dialog_size.clone();
        // Live (shortcuts-sk-1118): a Section view dialog over a sketch greys the sketch dialog.
        let greyed = self.sketch.is_some() && self.ui.section_dialog.is_some();
        let d = div()
            .child(e.dialog.clone())
            .when(greyed, |d| d.opacity(noshape_ui::greyed(0.4)).child(div().id("dialog-greyed").absolute().inset_0().occlude()))
            .child(canvas(move |b, _, _| size.set(b.size), |_, _, _, _| {}).absolute().inset_0());
        // An in-feature mate connector's editor sits right of it, level with it (live 1851: 467 vs the Hole's 246).
        let nested = self.ui.sub_dialog.as_ref().map(|(n, _)| noshape_ui::form_held(div().child(n.clone()), left + px(noshape_ui::t().form.width + noshape_ui::t().size.border), top));
        Some(noshape_ui::form_layer().child(noshape_ui::form_held(d, left, top)).children(nested).into_any_element())
    }

    /// What is drawn over the feature dialog.
    fn render_viewport_overlay(&mut self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        // View cube / quick views.
        out.push(self.render_view_controls(cx));
        if let Some(nv) = self.render_named_views(cx) {
            out.push(crate::ui::moved_panel(nv, self.ui.panels.get("ps-named-views")));
        }
        if let Some(state) = &self.print {
            out.push(crate::print_setup::frame(&state.setup, &self.viewport, cx));
            let panel = crate::print_setup::panel(state, &cx.entity(), Self::on_print_action);
            out.push(noshape_ui::form_placed(div().absolute(), 0., 3.).child(panel).into_any_element());
        }
        // Message toast: the next waiting notice once the slot is empty (live dx/toast-stack-1125).
        self.toasts.pump(&mut self.message);
        let mut top = None;
        // The tool-miss toast belongs to the open Remove / Intersect dialog.
        if let Some((st, msg)) = self.message.clone().filter(|(_, m)| self.edit.is_some() || m != behaviors::NO_INTERSECTION) {
            // Info messages close by themselves after 5 s however they were
            // set (live: message bubbles auto-dismiss after 5000 ms; qa5 C5 /
            // SM10); errors and warnings stay until closed, and so does the open
            // dialog's own info for as long as it reports it (live
            // plane-line-angle: 12 s, through an edit and its regeneration).
            let key = (st, msg.clone());
            // (Zoom to window's prompt stays while the mode is armed: live vw388-zoom-window, 3 s on and still there.)
            let dialogs = msg == behaviors::ZOOM_WINDOW_PROMPT || self.ui.dialog_info.as_ref() == Some(&msg) || crate::doc_model::notice_stays_until_closed(&msg);
            if st == FeatureStatus::Info && !dialogs && self.ui.message_timed.as_ref() != Some(&key) {
                self.ui.message_timed = Some(key.clone());
                // A notice with a link stays as long as it says (live 2351: Merge ≈ 35 s; ws-1118: Deleted workspace ≈ 30 s).
                let link = self.doc.read(cx).notice_link(&msg).map(|l| l.stays);
                // A canceled sketch's Restore stays about 30 s too (live vw395-orient-normal: 25 s on, gone by 32 s).
                let restore = self.canceled_edit.as_ref().is_some_and(|c| c.2 == msg);
                let stays = link.unwrap_or(Duration::from_secs(if restore { 30 } else { 5 }));
                self.ui.message_until = Some((cx.background_executor().now() + stays, link));
                cx.spawn(async move |this, cx| {
                    // Each input in the window pushes a linked notice's close back (`DocModel::notice_input`).
                    while let Some(left) = this.update(cx, |this, cx| this.notice_left(cx)).ok().flatten().filter(|d| !d.is_zero()) {
                        cx.background_executor().timer(left).await;
                    }
                    let _ = this.update(cx, |this, cx| {
                        if this.message.as_ref() == Some(&key) {
                            this.message = None;
                            this.doc.update(cx, |d, cx| d.end_notice(&key.1, cx));
                            cx.notify();
                        }
                        if this.ui.message_timed.as_ref() == Some(&key) {
                            this.ui.message_timed = None;
                            this.ui.message_until = None;
                        }
                    });
                })
                .detach();
            }
            // Onshape alert: top-center of the viewport, info/warn/error colors (§4.9).
            let kind = bubble_kind(&st);
            // Onshape's message bubble (os_ui; live dom/toast-*.txt), with the
            // "Restore" link after a canceled edit.
            let view = cx.entity();
            let close = {
                let view = view.clone();
                move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                    view.update(cx, |this, cx| {
                        this.message = None;
                        this.canceled_edit = None;
                        cx.notify();
                    })
                }
            };
            let bubble = if self.canceled_edit.as_ref().is_some_and(|c| c.2 == msg) {
                crate::os_ui::message_bubble_with_link("toast", kind, msg, "Restore", move |_, window, cx| view.update(cx, |this, cx| this.restore_canceled_edit(window, cx)), close, cx)
            } else {
                crate::doc_model::notice_bubble("toast", kind, msg.to_string(), &self.doc, close, cx)
            };
            top = Some(bubble.into_any_element());
        }
        // Live (document/01; behaviours "F19", configure toast: 814,85
        // and 769,85 at 1920): at y 85 of the window, centered on the
        // window, not the graphics area, and over a right panel (qa5 C5).
        // The Sketch dialog's prompt stays until a plane is picked, with a notice such as a canceled sketch's Restore still
        // there (live hm1224-lowlevel s193-197, hm1225-lowgrid: both at once).
        let prompt = self.sketch_plane_prompt().then(|| {
            let view = cx.entity();
            let close = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| {
                    this.ui.plane_prompt = false;
                    cx.notify();
                })
            };
            crate::os_ui::message_bubble("plane-prompt", bubble_kind(&FeatureStatus::Info), NO_SKETCH_PLANE_BUBBLE, close, cx).into_any_element()
        });
        let prompt = prompt.or_else(|| {
            let (whole, text) = self.interference_message()?;
            let close = cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(r) = this.ui.analysis_tool.as_mut().and_then(|t| t.result.as_mut()) {
                    r.interference_message = None;
                }
                cx.notify();
            });
            let kind = if whole { FeatureStatus::Error } else { FeatureStatus::Warning };
            Some(crate::os_ui::message_bubble("interference-message", bubble_kind(&kind), text, close, cx).into_any_element())
        });
        if let Some(toasts) = crate::toasts::column_with_prompt(top, prompt) {
            let w = window.viewport_size().width;
            out.push(
                deferred(anchored().position_mode(gpui_kit::AnchoredPositionMode::Window).position(point(px(0.), px(noshape_ui::t().shell.notice))).child(div().w(w).flex().justify_center().child(toasts)))
                    // Over modal dialogs (drawn at 10 + their layer; live workflows-1123 19 s8: the Merge toast over them), under menus (100).
                    .with_priority(50)
                    .into_any_element(),
            );
        }
        out
    }

    /// The open Interference detection's bubble when not every pair could be computed (whether none could, the text).
    fn interference_message(&self) -> Option<(bool, &'static str)> {
        self.ui.analysis_tool.as_ref()?.result.as_ref()?.interference_message
    }

    /// Whether the open Sketch dialog asks for a plane in its bubble.
    fn sketch_plane_prompt(&self) -> bool {
        self.ui.plane_prompt && self.edit.is_some()
    }

    fn toast_parts(&mut self) -> (&mut crate::toasts::ToastQueue<FeatureStatus>, &mut Option<(FeatureStatus, String)>) {
        (&mut self.toasts, &mut self.message)
    }

    /// Onshape's split toggle at the viewport's left edge, vertically
    /// centered: a 33x34 white button with a 1 px `#aaa` border that
    /// collapses or restores the Features and parts list.
    fn render_list_toggle(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let cell = div().id("list-toggle").debug_selector(|| "list-toggle".into()).occlude();
        // Live (part-studio/00): the glyph sits 2.5 px right of center.
        let toggle = noshape_ui::list_toggle(cell, || div().ml(noshape_ui::spaced(5.)).child(crate::assets::icon("treelist", 20., cx)).into_any_element())?;
        let toggle = toggle.tooltip(crate::ui::tooltip(self.list_tip())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_list(cx)));
        // Live: centered 8 px above the viewport's middle, like the right strip.
        Some(div().absolute().top_0().bottom(noshape_ui::spaced(16.)).left_0().flex().items_center().child(toggle).into_any_element())
    }

    fn render_view_controls(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Onshape: the view cube sits 14 px below the viewport's top and 15 px
        // from its right (live part-studio/53, pixel-matched); view and render
        // options live in its dropdown menu (§3.7).
        let cube = self.render_view_cube(cx);
        div().absolute().top(noshape_ui::spaced(14.)).right(noshape_ui::spaced(15.)).child(cube).into_any_element()
    }
}

/// A scene build for [`PartStudioView::apply_display`]: the shown model and, while a dialog previews, the blend's base.
struct SceneJob {
    shown: Arc<StudioDisplay>,
    opts: SceneOptions,
    base: Option<(Arc<StudioDisplay>, SceneOptions)>,
}

impl SceneJob {
    fn build(self, cache: &parking_lot::Mutex<GpuCache>, up: &noshape_render::renderer::Uploader) -> (BuiltScene, Option<BuiltScene>) {
        let mut cache = cache.lock();
        let mut built = scene_builder::build(&self.shown, &self.opts, &mut cache, up);
        if let Some((d, _)) = &self.base {
            scene_builder::add_consumed_edge_picks(&mut built, d, up);
        }
        let base = self.base.map(|(d, o)| scene_builder::build(&d, &o, &mut cache, up));
        (built, base)
    }
}

/// A part of the Part Studio drawn as a cached view of its own.
type CachedView = Entity<crate::cached_slice::Slice<PartStudioView>>;

/// The Sketch dialog's bubble while it has no plane (live sketch/00-sketch-dialog-empty.png).
const NO_SKETCH_PLANE_BUBBLE: &str = "Select a sketch plane";

/// The feature errors live also shows in the message bar while the dialog is open.
const ERROR_BUBBLES: [&str; 5] = [
    "No intersections found with current selections.",
    // Live pc61-ctf-miss s15: Curve to face missing its targets.
    "No projections found with current selections.",
    // Live iso72-point s10: a Select point with nothing picked, no other curve.
    "Select point to create isoparametric curve.",
    "The given faces do not have isoclines for the given direction and angle.",
    "Depth, tapped depth, tap clearance, and pitch are inconsistent.",
];

/// The separator between the feature and parts lists being dragged.
#[derive(Clone)]
struct SeparatorDrag;

impl Render for SeparatorDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// The rollback drop line's hollow dot at its left end (live part-studio/30), hidden until its row is dragged over.
fn rollback_drop_dot(accent: gpui_kit::Rgba) -> gpui_kit::Div {
    div().absolute().left(px(0.)).size(noshape_ui::dot(6.)).rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(accent).bg(noshape_ui::role::surface_panel()).invisible()
}

#[derive(Clone)]
struct RollbackDrag;

/// The rollback bar's drag preview; `0` is where the bar was grabbed (the
/// preview is drawn at the pointer minus it).
struct RollbackDragPill(Point<Pixels>, WeakEntity<PartStudioView>);

impl Render for RollbackDragPill {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Live (featurelist-1125): a 101 x 31 dark-blue pill, 14 px/500 white, its corner at the pointer + (10, 6).
        // (Margins on a drag preview's root are ignored; offset a child.)
        // (Over Default geometry the line is under the whole block: the new look's pill is above the pointer there.)
        let above = noshape_ui::floating() && self.1.upgrade().is_some_and(|v| v.read(cx).ui.rollback_drop_dg.is_some());
        let y = noshape_ui::pill_below(6.);
        div().child(drag_pill(self.0 + point(PILL_BESIDE, if above { -y - px(noshape_ui::t().size.control_small) } else { y })).child("Rollback bar"))
    }
}

#[derive(Clone)]
struct FeatureDrag {
    id: FeatureId,
    name: SharedString,
    /// A folder row dragged (its features go with it), and the folders it can't go into (itself, its own, past four
    /// levels: live2's red line).
    folder: Option<u32>,
    refused: std::rc::Rc<Vec<u32>>,
}

/// A feature drag's badge: the "Rollback bar" pill with the feature's name.
struct FeatureDragPill(Point<Pixels>, SharedString);

impl Render for FeatureDragPill {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Live (featurelist-1125): the rollback bar's pill with the name, at the pointer + (10, 5).
        div().child(drag_pill(self.0 + point(PILL_BESIDE, noshape_ui::pill_below(5.))).child(crate::ui::user_text(self.1.clone())))
    }
}

fn drag_pill(at: Point<Pixels>) -> gpui_kit::Div {
    div()
        .relative()
        .left(at.x)
        .top(at.y)
        .px(noshape_ui::spaced(10.))
        .py(noshape_ui::spaced(5.))
        .rounded(noshape_ui::round())
        .bg(noshape_ui::role::accent_fill())
        .text_size(noshape_ui::text_step(14.))
        .line_height(noshape_ui::text_line(21.))
        .font_weight(noshape_ui::medium())
        .text_color(noshape_ui::on_accent(noshape_ui::role::text_on_accent()))
        .map(|d| noshape_ui::drag_pill(d, false))
}

// The feature that made an edge or vertex (shared with the agent API).
use noshape_ops::studio::edge_creator;

/// The sketches picked whole from their rows, kept in a feature that records them (Hole, Extrude) as space-separated ids.
fn keep_grouped_sketches(d: &mut crate::feature_dialog::FeatureDialog, ids: &std::collections::HashSet<FeatureId>) {
    let param = noshape_model::features::solid::GROUPED_SKETCHES_PARAM;
    if !d.ty.params.iter().any(|s| s.id == param) {
        return;
    }
    let mut ids: Vec<u64> = ids.iter().map(|f| f.0).collect();
    ids.sort_unstable();
    let text = ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
    d.feature.params.set(param, ParamValue::Text(text));
}

/// Whether a picked target fits a query filter.
/// The regions a sketch's list row picks into a region field: not those inside a hole (live b33-reg-rect-in-rect-both).
fn sketch_row_regions(sk: &noshape_model::display::SketchDisplay) -> Vec<Reference> {
    sk.regions.iter().filter(|r| !r.imprinted && !r.inner).map(|r| Reference::SketchRegion { sketch: sk.feature, key: r.key.clone() }).collect()
}

/// The points a sketch offers a point field (Hole locations): its sketch
/// points, else every vertex (curve ends and centers).
pub(super) fn sketch_points(sk: &noshape_model::display::SketchDisplay) -> Vec<Reference> {
    // Projected points (the origin an inference referenced) aren't the
    // sketch's vertices (qa4 F10: live places one hole per drawn point).
    let own = || sk.points.iter().filter(|p| !p.external);
    let standalone: Vec<Reference> = own().filter(|p| p.standalone).map(|p| Reference::SketchEntity { sketch: sk.feature, entity: p.entity }).collect();
    if !standalone.is_empty() {
        return standalone;
    }
    own().filter(|p| !p.handle).map(|p| Reference::SketchEntity { sketch: sk.feature, entity: p.entity }).collect()
}

/// The model-edge filter bits (edges, part-only edges, linear / circular
/// edges). A sketch curve needs SKETCH_EDGE: fields the std marks
/// `SketchObject.NO` (Fillet, Chamfer: SOLID_EDGE) don't take one (qa5 SEL1).
const MODEL_EDGES: QueryFilter = QueryFilter(QueryFilter::EDGE.0 | QueryFilter::SOLID_EDGE.0 | QueryFilter::LINEAR_EDGE.0 | QueryFilter::CIRCULAR_EDGE.0);

pub fn kind_matches(kind: PickKind, r: &Reference, f: QueryFilter) -> bool {
    // A parts field that also takes mate connectors or point bodies
    // (Transform, Pattern, Mirror entities) takes a clicked face, edge or
    // vertex as its part, not as an implicit mate connector (Onshape:
    // part-studio/445 reads "Part 1").
    let part_geometry = matches!(kind, PickKind::Face | PickKind::Edge | PickKind::Vertex) && f.intersects(QueryFilter::BODY);
    let f = if part_geometry { QueryFilter(f.0 & !(QueryFilter::MATE_CONNECTOR.0 | QueryFilter::POINT_BODY.0)) } else { f };
    // A field of sketch points or mate connectors (Hole locations) takes
    // explicit mate connectors only: a face or a part vertex is neither
    // highlighted nor added (live "qa4 round 5 s1 follow-up 2" (1)).
    let point_field = matches!(kind, PickKind::Face | PickKind::Vertex | PickKind::Origin) && f.intersects(QueryFilter::SKETCH_POINT);
    let f = if point_field { QueryFilter(f.0 & !QueryFilter::MATE_CONNECTOR.0) } else { f };
    // An axis field (lines, cylinders, mate connectors: Revolve's axis) takes
    // no point as an implicit mate connector (REVOLVE-AXIS-VERTEX; revolve.fs).
    let axis_field = f.intersects(QueryFilter(QueryFilter::LINEAR_EDGE.0 | QueryFilter::CYLINDRICAL_FACE.0));
    // Nor a plane field (planes, planar faces, mate connectors: Mirror plane): a vertex click takes the face under it
    // (live mi228-vertex-plane s10).
    let plane_field = f.intersects(QueryFilter(QueryFilter::PLANAR_FACE.0 | QueryFilter::PLANE.0));
    let f = if (axis_field || plane_field) && matches!(kind, PickKind::Vertex | PickKind::SketchPoint | PickKind::Origin) { QueryFilter(f.0 & !QueryFilter::MATE_CONNECTOR.0) } else { f };
    let want = |q: QueryFilter| f.intersects(q);
    match kind {
        PickKind::Face => want(QueryFilter::ANY_FACE) || want(QueryFilter::CURVED_FACE) || want(QueryFilter::PLANE_LIKE),
        // Edge bits only: AXIS also holds cylindrical faces (their axis), so
        // a face field would take edges (qa5 I2: a hole wall in Move face).
        PickKind::Edge => want(MODEL_EDGES),
        // A part vertex isn't a sketch point (Hole locations take neither it nor a face).
        PickKind::Vertex => want(QueryFilter(QueryFilter::POINT_LIKE.0 & !QueryFilter::SKETCH_POINT.0)),
        PickKind::Plane => want(QueryFilter::PLANE),
        // Nor is the origin (live hole452-box-corner-vertex-ok s8: Hole locations take nothing from it).
        PickKind::Origin => want(QueryFilter(QueryFilter::POINT_LIKE.0 & !QueryFilter::SKETCH_POINT.0)),
        PickKind::SketchCurve => want(QueryFilter::SKETCH_EDGE),
        PickKind::SketchPoint => want(QueryFilter::SKETCH_POINT) || want(QueryFilter::POINT_LIKE),
        PickKind::SketchRegion => want(QueryFilter::SKETCH_REGION),
        PickKind::Connector => want(QueryFilter::MATE_CONNECTOR),
    }
    .then_some(())
    .is_some()
        && !matches!(r, Reference::Body(_) if !want(QueryFilter::BODY))
}

impl PartStudioView {
    /// The Helix tab for a preselection: a line, linear edge or mate
    /// connector → Axis; a circle or arc → Circle; a face → Cylinder/Cone.
    fn helix_type_for(&self, sel: &[Reference]) -> Option<&'static str> {
        use noshape_sketch::Curve2;
        let ctx = self.context.as_ref()?;
        let sketch_kind = |c: &Curve2| match c {
            Curve2::Line { .. } => Some("AXIS"),
            Curve2::Circle { .. } | Curve2::Arc { .. } => Some("CIRCLE"),
            _ => None,
        };
        sel.iter().find_map(|r| match r {
            Reference::Face(_) => Some("SURFACE"),
            Reference::MateConnector { .. } => Some("AXIS"),
            Reference::Edge(_) => match noshape_model::regen::measure::resolve_shapes(ctx, r).into_iter().next()?.edge_curve().ok()? {
                noshape_kernel::Curve::Line { .. } => Some("AXIS"),
                noshape_kernel::Curve::Circle { .. } => Some("CIRCLE"),
                _ => None,
            },
            Reference::SketchEntity { sketch, entity } => sketch_kind(&ctx.sketch(*sketch)?.sketch.curve(noshape_sketch::EntityId(*entity))?),
            Reference::Sketch(sketch) => {
                let sk = &ctx.sketch(*sketch)?.sketch;
                sk.entities().filter(|e| !e.construction).find_map(|e| sk.curve(e.id).and_then(|c| sketch_kind(&c)))
            }
            _ => None,
        })
    }
}

/// Fill the first compatible query parameter(s) with preselected references.
/// `parts`: the selected entities' parts, which a field that takes no entity itself takes before a later field does
/// (live feat20-linear-preselect: a face, Linear pattern's Entities to pattern reads Part 1 and Direction stays empty;
/// drag16-ps-transform-*: Transform's Entities to transform or copy).
/// `std_init`: a hidden `initEntities` / `preselectedEntities` / `preselection` takes them
/// (std's editing logic reads it).
fn preselect(ty: &FeatureType, feature: &mut Feature, selection: &[Reference], parts: &[Reference], built: Option<&BuiltScene>, fits: &dyn Fn(&Reference, QueryFilter) -> bool, std_init: bool) {
    let takes = |r: &Reference, filter: QueryFilter| {
        // A preselected Origin is no part's mate connector (live mi54-preselect: Part mirror keeps Part 1 only).
        if *r == Reference::Origin && filter.intersects(QueryFilter::BODY) {
            return false;
        }
        let kind = built.and_then(|b| b.picks.ids_for(r).first().and_then(|id| b.picks.get(*id)).map(|t| t.kind));
        match kind {
            // Live (behaviours "psui (2026-10-27, P1) BOX-FILLET-FACES"): a field keeps the preselected
            // entities its filter accepts, faces by their surface too (Extrude: the planar ones only).
            Some(k) => kind_matches(k, r, filter) && fits(r, filter),
            None => match r {
                // A curve's wire body too (live tc66-preselect s15: a composite curve's edge, Trim curve's Curves to adjust
                // reads "Curve 1"); `fits` checks the body's type.
                Reference::Body(_) => filter.intersects(QueryFilter(QueryFilter::BODY.0 | QueryFilter::WIRE_BODY.0)) && fits(r, filter),
                Reference::Sketch(_) => filter.intersects(QueryFilter::SKETCH),
                Reference::Feature(_) => filter.intersects(QueryFilter::FEATURE),
                Reference::SketchRegion { .. } => filter.intersects(QueryFilter::SKETCH_REGION),
                Reference::SketchEntity { .. } => filter.intersects(QueryFilter::SKETCH_EDGE),
                Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => filter.intersects(QueryFilter::PLANE),
                // A face of a sheet metal flat (the flat view's New sketch…, live 2468): planar, in no scene.
                Reference::Face(n) if noshape_model::sheetmetal::flat_face_of(n).is_some() => filter.intersects(QueryFilter::FACE) || filter.intersects(QueryFilter::PLANE),
                _ => false,
            },
        }
    };
    for s in &ty.params {
        if !s.is_visible(&feature.params) && !(std_init && matches!(s.id, "initEntities" | "preselectedEntities" | "preselection")) {
            continue;
        }
        // A driven array of one entity each (Constrained surface's Vertices) takes an entry per entity (live
        // cs62-preselect); the dialog fills the entries' other values. So does the array of profiles a dialog opens on,
        // a chip each (live lf360-preselect s5: Loft's Profiles "Face of Sketch 1"). One of groups (Frame trim's Frame
        // groups) takes none (live ft63-preselect).
        let one_each = s.hints.has(Hints::COLLAPSE_ARRAY_ITEMS) && s.hints.has(Hints::INITIAL_FOCUS);
        if let ParamKind::Array { item, .. } = &s.kind
            && s.hints.has(Hints::DRIVEN_QUERY)
            && let Some((q, filter)) = item.iter().find_map(|p| match p.kind {
                ParamKind::Query { filter, max_picks: Some(1) } => Some((p.id, filter)),
                ParamKind::Query { filter, max_picks: None } if one_each => Some((p.id, filter)),
                _ => None,
            })
        {
            let items: Vec<ParamValues> = selection
                .iter()
                .filter(|r| takes(r, filter))
                .map(|r| {
                    let mut v = ParamValues::default();
                    v.set(q, ParamValue::Query(vec![r.clone()]));
                    v
                })
                .collect();
            if !items.is_empty() {
                feature.params.set(s.id, ParamValue::Array(items));
                return;
            }
            continue;
        }
        if let ParamKind::Query { filter, max_picks } = s.kind {
            let mut fits: Vec<Reference> = selection.iter().filter(|r| takes(r, filter)).cloned().collect();
            // A merge scope takes no part through a picked vertex, edge or face: Hole's stays empty on a part vertex,
            // whose locations take nothing, so ✓ stays off (live2 ev1213-vertex-preselected-open-hole-hover-set s4).
            if fits.is_empty() && !matches!(s.id, "scope" | "booleanScope") {
                fits = parts.iter().filter(|r| takes(r, filter)).cloned().collect();
            }
            if !fits.is_empty() {
                let q = feature.params.query_mut(s.id);
                q.extend(fits.into_iter().take(max_picks.unwrap_or(usize::MAX)));
                return;
            }
            // Sweep's path never fills from a preselection: what its profiles don't take drops (live2 hm1217-sweep-pre).
            if ty.id == "sweep" {
                return;
            }
        }
    }
}


/// A label laid out for [`in_plane_contours`]: its width (in ascender
/// units) and glyph outlines.
pub(super) struct PlaneText {
    pub width: f64,
    pub polylines: Vec<Vec<glam::DVec2>>,
}

/// [`PlaneText`] of `text`, laid out once: the plane and sketch names are
/// drawn every frame (a keystroke anywhere re-renders the Part Studio), and
/// laying out the font outlines each time was a measurable part of a frame.
/// Text drawn *in a plane* like Onshape's plane and sketch names: glyph
/// outlines laid out from the corner `top_left` (inside, along `x`, with
/// `y` up) with ascender height `asc`, as contours in world space (drawn
/// into the 3D frame).
fn in_plane_contours(text: &str, top_left: glam::DVec3, x: glam::DVec3, y: glam::DVec3, asc: f64, out: &mut Vec<Vec<glam::DVec3>>) {
    let layout = plane_text(text);
    let base = top_left + x * (0.25 * asc) - y * (1.3 * asc);
    out.extend(layout.polylines.iter().filter(|c| c.len() >= 3).map(|c| c.iter().map(|q| base + x * (q.x * asc) + y * (q.y * asc)).collect()));
}

pub(super) fn plane_text(text: &str) -> std::rc::Rc<PlaneText> {
    thread_local! {
        /// Classic's and the new look's.
        static CACHE: std::cell::RefCell<[std::collections::HashMap<String, std::rc::Rc<PlaneText>>; 2]> = Default::default();
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let c = &mut c[usize::from(noshape_scene::view_look::new_look())];
        if let Some(t) = c.get(text) {
            return t.clone();
        }
        // Names are few; renames could grow it without bound.
        if c.len() > 512 {
            c.clear();
        }
        let layout = noshape_scene::view_look::label(text);
        let t = std::rc::Rc::new(PlaneText { width: layout.width, polylines: layout.polylines(6) });
        c.insert(text.to_string(), t.clone());
        t
    })
}

/// A feature list level's indent (live qa4 r5 s8 (6): 19 px).
fn folder_indent(levels: usize) -> f32 {
    noshape_ui::tree_level(19. * levels as f32, levels)
}

/// How far beside the pointer a dragged row's name stands.
const PILL_BESIDE: Pixels = px(10.);

/// The Section view dialog's corner from the feature dialogs'.
const SECTION_FROM_DIALOG: Point<Pixels> = Point { x: px(150.), y: px(100.) };

/// How high the strip is that a drag of the line above the Parts list takes hold of.
const PARTS_GRIP: Pixels = px(5.);
/// The Measure panel's place.
const MEASURE: &str = "ps-measure";

/// A list item's indent (feature and folder rows in folders).
fn item_indent(item: &ListItem) -> f32 {
    match item {
        ListItem::Feature(x, _) | ListItem::Folder(x, _) => *x,
        _ => 0.,
    }
}

/// What the features list shows, in order (`render_feature_list`).
enum ListItem {
    Placeholder,
    /// Before which feature, indent (inside an open folder).
    Rollback(usize, f32),
    Ellipsis,
    /// Indent, folder.
    Folder(f32, noshape_model::partstudio::Folder),
    /// Indent, feature.
    Feature(f32, FeatureId),
    /// Indent, a sketch a Derived feature brought in (its source id).
    /// Indent, sketch, which location's copy.
    DerivedSketch(f32, FeatureId, usize),
    /// Indent, a FeatureScript feature's plane (`Reference::ConstructionPlane`).
    ConstructionPlane(f32, Reference),
    Prompt,
}

/// What a feature row reads from the list as a whole.
#[derive(Default)]
struct RowCtx {
    rollback: usize,
    editing_id: Option<FeatureId>,
    related: std::collections::HashSet<FeatureId>,
    /// Rows selected by the open dialog's pick that no longer resolves (`picked_features`).
    picked: std::collections::HashSet<FeatureId>,
    /// Gathered once per list instead of per row (each was a scan of the
    /// display or the model): features whose faces are in a part, sketches,
    /// features with a plane, features with an appearance.
    makes_faces: std::collections::HashSet<FeatureId>,
    sketches: std::collections::HashSet<FeatureId>,
    planes: std::collections::HashSet<FeatureId>,
    appearances: std::collections::HashSet<FeatureId>,
    first_config_input: Option<String>,
    /// Edited while regeneration is paused (`pending_regen`).
    pending: std::collections::HashSet<FeatureId>,
}

/// Model results the features list and its head read every frame, kept
/// until the document changes (any `DocEvent`): the filter's matches (also
/// keyed by the query and the display: a weak pointer, so a new display
/// never reuses the address of the one this was worked out for) and the
/// contexts the features reference.
#[derive(Default)]
struct ListCache {
    filter: Option<(String, std::sync::Weak<StudioDisplay>, FilterMatches)>,
    contexts: Option<std::rc::Rc<Vec<u32>>>,
}

/// The features a filter matches (None: no filter).
type FilterMatches = Option<std::rc::Rc<std::collections::HashSet<FeatureId>>>;

/// The Part Studio's cached slices (see `crate::cached_slice`): a keystroke
/// or a caret blink in a field re-renders the studio but reuses these.
#[derive(Clone)]
struct PsSlices {
    toolbar: Entity<crate::cached_slice::Slice<PartStudioView>>,
    /// Under the feature dialog.
    underlay: Entity<crate::cached_slice::Slice<PartStudioView>>,
    /// Over it.
    overlay: Entity<crate::cached_slice::Slice<PartStudioView>>,
    /// The features list's rows (the filter notifies it when the query
    /// changes).
    features: Entity<crate::cached_slice::Slice<PartStudioView>>,
    parts: Entity<crate::cached_slice::Slice<PartStudioView>>,
}

impl PartStudioView {
    fn slices(&mut self, cx: &mut Context<Self>) -> PsSlices {
        if let Some(s) = &self.slices {
            return s.clone();
        }
        use crate::cached_slice::Slice;
        let me = cx.entity();
        let toolbar = Slice::new(&me, |this, window, cx| {
            let _t = noshape_render::perf::scope("ps.slice_toolbar");
            let viewport_w = f32::from(window.viewport_size().width);
            // A new sketch's dialog shows the (disabled) sketch toolbar before
            // its plane is picked (live sketch/00).
            let sketch_dialog = this.edit.as_ref().is_some_and(|e| e.dialog.read(cx).feature.type_id == "sketch");
            if this.sketch.is_some() || sketch_dialog { this.render_sketch_toolbar(viewport_w, cx) } else { this.render_toolbar(viewport_w, cx) }
        }, cx);
        let underlay = Slice::new(&me, |this, window, cx| {
            let _t = noshape_render::perf::scope("ps.slice_underlay");
            this.render_underlay_slice(window, cx)
        }, cx);
        let overlay = Slice::new(&me, |this, window, cx| {
            let _t = noshape_render::perf::scope("ps.slice_overlay");
            this.render_overlay_slice(window, cx)
        }, cx);
        let features = Slice::new(&me, |this, window, cx| {
            let _t = noshape_render::perf::scope("ps.slice_features");
            this.render_feature_list(window, cx)
        }, cx);
        let parts = Slice::new(&me, |this, _, cx| {
            let _t = noshape_render::perf::scope("ps.slice_parts");
            this.render_parts_list(cx)
        }, cx);
        // Labels, the view cube and manipulators follow the camera (the
        // lists don't: orbiting rebuilt every row each frame); all read the
        // document (undo state, features) besides the studio.
        for s in [&underlay, &overlay] {
            Slice::observing(s, &self.viewport, cx);
        }
        for s in [&underlay, &overlay, &features, &parts] {
            Slice::observing(s, &self.doc, cx);
        }
        Slice::observing(&toolbar, &self.doc, cx);
        // The toolbar re-renders when what it shows changes, not on every notify (a row click: ~20 ms of layout on
        // cf-straight-spline). In a sketch or customizing the toolbar every notify counts.
        Slice::keyed(&toolbar, |this: &PartStudioView, cx: &App| {
            use std::hash::{Hash, Hasher};
            static ALWAYS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            if this.sketch.is_some() || this.ui.tb_custom.is_some() {
                return ALWAYS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) | (1 << 63);
            }
            let mut h = std::hash::DefaultHasher::new();
            this.edit.as_ref().map(|e| e.dialog.read(cx).feature.type_id.clone()).hash(&mut h);
            this.ui.regen_paused.is_some().hash(&mut h);
            format!("{:?}", this.ui.toolbar).hash(&mut h);
            let mut faces: Vec<_> = this.ui.toolbar_faces.iter().collect();
            faces.sort();
            faces.hash(&mut h);
            this.ui.configure_pick.hash(&mut h);
            this.palette.is_some().hash(&mut h);
            this.palette_found_tool(cx).hash(&mut h);
            h.finish() & !(1 << 63)
        }, cx);
        let s = PsSlices { toolbar, underlay, overlay, features, parts };
        self.slices = Some(s.clone());
        s
    }

    /// The features the list's filter matches (None: no filter). The list
    /// head, the rows and the filter box's change handler all ask, each
    /// frame: worked out once per query, display and document state.
    fn filtered(&self, cx: &App) -> FilterMatches {
        let mut c = self.list_cache.borrow_mut();
        if let Some((q, d, set)) = &c.filter
            && *q == self.ui.filter_query
            && std::ptr::eq(d.as_ptr(), Arc::as_ptr(&self.display))
        {
            return set.clone();
        }
        let set = self.studio(cx).and_then(|s| noshape_model::interaction::filter_features(s, &self.display, &self.ui.filter_query)).map(std::rc::Rc::new);
        c.filter = Some((self.ui.filter_query.clone(), Arc::downgrade(&self.display), set.clone()));
        set
    }

    /// The "Default geometry" folder row is related while one of its items is selected (live2 11-17 sel-feel 2 and
    /// 5: a default plane picked in the viewport or the list selects its row, the folder related).
    pub(super) fn default_geometry_related(&self) -> bool {
        DEFAULT_GEOMETRY.iter().any(|(_, r)| self.selection.contains(r))
    }

    /// Whether the list's filter keeps a Default geometry row.
    fn default_row_kept(&self, r: &Reference, hidden: bool, cx: &App) -> bool {
        noshape_model::interaction::filter_row(&self.ui.filter_query, &self.default_name(r, cx), hidden) != Some(false)
    }

    /// The assembly contexts the features reference (a walk over every
    /// feature's parameters), once per document state.
    pub(super) fn referenced_contexts(&self, cx: &App) -> std::rc::Rc<Vec<u32>> {
        let mut c = self.list_cache.borrow_mut();
        c.contexts.get_or_insert_with(|| std::rc::Rc::new(self.studio(cx).map(|s| noshape_model::in_context::referenced_contexts(&s.features)).unwrap_or_default())).clone()
    }

    /// The filter query changed: of the cached slices only the features
    /// and parts lists' rows show it, and only which rows it keeps (the head
    /// re-renders with the filter box anyway).
    fn filter_rows_changed(&mut self, cx: &mut Context<Self>) {
        if self.filter_key(cx) != self.filter_rows
            && let Some(s) = &self.slices
        {
            s.features.update(cx, |_, cx| cx.notify());
            s.parts.update(cx, |_, cx| cx.notify());
        }
    }

    /// What the filter shows: the matching features, then whether it keeps
    /// each Default geometry row and each part.
    fn filter_key(&self, cx: &App) -> (FilterMatches, Vec<bool>) {
        let q = &self.ui.filter_query;
        let defaults = DEFAULT_GEOMETRY.iter().map(|(_, r)| self.default_row_kept(r, self.studio(cx).is_some_and(|s| s.hidden_defaults.contains(r)), cx));
        let parts = self.display.bodies.iter().map(|b| noshape_model::interaction::filter_row(q, &b.name, b.hidden) != Some(false));
        (self.filtered(cx), defaults.chain(parts).collect())
    }

    /// What is drawn over the graphics area under the feature dialog (live:
    /// the dialog hides sketch names and the list toggle).
    fn render_underlay_slice(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mut underlay = Vec::from_iter(self.render_list_toggle(cx));
        // (A sketch on the flat has them over the flat view: live 2468.)
        if self.flat_sketch_vp(cx).is_none() {
            underlay.extend(self.render_sketch_labels(window, cx));
        }
        underlay.extend(self.render_viewport_underlay(cx));
        // Live ("Panels vs feature dialogs"): Isolate stays open under a
        // feature dialog that opens in the same top-left spot.
        underlay.extend(self.render_isolate_panel(cx));
        div().size_full().relative().children(underlay).into_any_element()
    }

    /// Whether a panel stands right of the graphics area.
    fn beside_graphics(&self, cx: &App) -> bool {
        self.right_panel.is_some() || self.ui.show_code.is_some() || crate::repair_mode::is_open(&self.doc, cx)
    }

    /// What is drawn over the graphics area and the feature dialog.
    fn render_overlay_slice(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mut overlay = {
            let _t = noshape_render::perf::scope("ps.ov_viewport");
            self.render_viewport_overlay(window, cx)
        };
        // Live (part-studio/00, 77): the strip is centered 8 px above the
        // viewport's middle (4 or 5 buttons alike).
        overlay.push(div().absolute().top_0().bottom(noshape_ui::spaced(16.)).right_0().flex().items_center().child(self.render_panel_toggles(cx)).into_any_element());
        // Live (sketch/01, part-studio/230, 234): also while a sketch or a
        // feature dialog is open.
        overlay.push(self.render_evaluation_tools(cx));
        // Live (part-studio/82): the Measure panel covers those buttons. (Mass properties is drawn over the list: render.)
        if !self.show_mass && !self.beside_graphics(cx) {
            overlay.extend(self.render_measure_panel(window, cx));
        }
        overlay.extend(self.render_context_menu(window, cx));
        overlay.extend(self.render_flat_select_other(cx));
        // Live (10-27, 11-18 section-1118): the Section view dialog opens at (396, 179), 150 px right of and 100 px below
        // the feature dialogs' spot, not docked there.
        let section_at = behaviors::feature_dialog_pos() + SECTION_FROM_DIALOG;
        overlay.extend(self.render_section_panel(cx).map(|e| div().absolute().left(section_at.x).top(section_at.y).size_full().debug_selector(|| "section-dialog-place".into()).child(crate::ui::moved_panel(e, self.ui.panels.get("ps-section"))).into_any_element()));
        // Value boxes at model points are drawn in the 3D frame
        // (NOSHAPE_GPUI_LABELS: as GPUI elements, for comparing).
        // The offset box takes a typed value (its click target / field).
        overlay.extend(self.section_value_field(cx));
        overlay.extend(self.triad_value_box(cx));
        overlay.extend(self.render_center_of_mass(cx));
        if crate::overlay_labels::gpui_labels() {
            overlay.extend(self.render_section_value(cx).filter(|_| self.ui.section_offset_edit.is_none()));
        } else {
            let _t = noshape_render::perf::scope("ps.ov_labels");
            let mut labels: Vec<_> = self.section_value_label(window, cx).into_iter().collect();
            labels.extend(self.analysis_labels(window, cx));
            labels.extend(self.sketch_dimension_overlay(window, cx));
            self.viewport.update(cx, |vp, cx| vp.set_overlay_labels(labels, cx));
            // A sketch on the flat: its dimension labels in the flat view too (live 2468).
            if let Some(fvp) = self.flat_sketch_vp(cx) {
                self.active_vp = Some(fvp.clone());
                let flat_labels = self.sketch_dimension_overlay(window, cx);
                self.active_vp = None;
                fvp.update(cx, |vp, cx| vp.set_overlay_labels(flat_labels, cx));
            }
        }
        overlay.extend(self.render_palette(window, cx));
        overlay.extend(self.shortcut_sheet.as_ref().map(|(s, _)| s.clone().into_any_element()));
        overlay.extend(self.render_create_selection(cx));
        overlay.extend(self.render_material_panel(cx).map(|e| crate::ui::moved_panel(e, self.ui.panels.get("ps-material"))));
        overlay.extend(self.render_where_used(cx));
        overlay.extend(self.ui.var_input.as_ref().map(|(d, _)| d.clone().into_any_element()));
        overlay.extend(self.render_datum_dialog(cx));
        overlay.extend(self.render_default_tolerances_picker(cx));
        overlay.extend(self.render_tolerance_editor(window, cx));
        overlay.extend(self.render_dynamic_suppression(cx));
        overlay.extend(self.render_insert_go(cx));
        overlay.extend(self.render_regen_panels(cx));
        overlay.extend(self.render_analysis_panel(cx));
        overlay.extend(self.render_dependencies(cx));
        overlay.extend(self.render_shown_dims(cx));
        overlay.extend(self.render_analysis_tool(cx));
        overlay.extend(self.render_color_bar(thickness::Bar::Thickness, cx));
        if matches!(self.ui.analysis, Some(analysis::Analysis::Curvature)) {
            overlay.extend(self.render_color_bar(thickness::Bar::Curvature, cx));
        }
        overlay.extend(self.render_color_bar(thickness::Bar::Deviation, cx));
        overlay.extend(self.render_draft_legend());
        overlay.extend(self.render_draft_hover(cx));
        overlay.extend(self.render_thickness_progress());
        overlay.extend(self.render_select_other(cx));
        overlay.extend(self.render_mini_toolbar(cx));
        overlay.extend(self.render_context_banner(cx));
        overlay.extend(self.render_hide_show_panel(window, cx));
        div().size_full().relative().children(overlay).into_any_element()
    }
}

impl Render for PartStudioView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _t = noshape_render::perf::scope("ps.render");
        let list = (!self.ui.list_collapsed).then_some(self.tab);
        let open = self.right_panel_open();
        crate::ui::fit_right_panel(&mut self.right_fit, open, list, noshape_ui::pane_margin(), true, window);
        // The Repair panel's graphics, following the main camera while synchronized.
        if crate::repair_mode::is_open(&self.doc, cx) {
            let gpu = self.gpu.clone();
            let view = self.repair_view.get_or_insert_with(|| cx.new(|cx| repair_view::RepairView::new(gpu, window, cx))).clone();
            let (doc, tab, camera) = (self.doc.clone(), self.tab, self.viewport.read(cx).camera);
            view.update(cx, |v, cx| v.update(&doc, tab, camera, cx));
        } else {
            self.repair_view = None;
        }
        // The Repair panel's graphics stand at its right side.
        let right = self.repair_view.is_none();
        self.viewport.update(cx, |v, _| v.draw_on_at(Edges { right, ..Edges::all(true) }));
        // What GPUI still draws that follows the camera (perf: otherwise camera
        // moves are only presented): the sketch's boxes, glyphs and counts
        // (not its dimension labels at rest or its name), shown dimensions,
        // analysis and section labels, inspection datums (sized by the
        // projected pixel, built in the underlay).
        let follows = (self.sketch.is_some() && self.ui.sketch_follows_camera) || self.ui.shown_dims.is_some() || ((self.ui.analysis_tool.is_some() || self.ui.section_dialog.is_some()) && crate::overlay_labels::gpui_labels()) || self.studio(cx).is_some_and(|s| !s.annotations.is_empty());
        self.viewport.update(cx, |vp, _| vp.set_ui_follows_camera(follows));
        let comparing = self.compare_gfx.comparing();
        if self.compare_gfx.changed(&self.doc, cx) {
            if !comparing && self.compare_gfx.comparing() {
                self.compare_fit = Some(glam::DVec2::ZERO);
                self.before_compare = Some(self.viewport.read(cx).camera);
            } else if comparing && !self.compare_gfx.comparing() && let Some(cam) = self.before_compare.take() {
                self.compare_fit = None;
                self.viewport.update(cx, |vp, cx| vp.animate_to(cam, cx));
            }
            self.refresh_scene(false, cx);
        }
        self.fit_compare(cx);
        self.ensure_filter_input(window, cx);
        self.sync_cfg_fields(window, cx);
        // A feature row's context menu closed: drop its highlight.
        if let Some(id) = self.ui.list_menu
            && !crate::os_menu::is_open(cx)
        {
            // Any sketch row, also one rolled back (live rollback-menus 11-21: Extrude 2's Section view… after Sketch 2's).
            self.ui.menu_left = self.studio(cx).and_then(|s| s.features.iter().find(|f| f.id == id)).filter(|f| f.type_id == "sketch").map(|f| f.id);
            self.ui.list_menu = None;
            self.refresh_scene(false, cx);
        }
        if !crate::os_menu::is_open(cx) {
            self.ui.menu_folder = None;
            if self.ui.menu_ref.take().is_some() | std::mem::take(&mut self.ui.menu_dark) {
                self.refresh_scene(false, cx);
            }
        }
        let slices = self.slices(cx);
        let list_head = self.render_feature_list_head(cx);
        if self.needs_regen {
            self.needs_regen = false;
            self.schedule_regen(window, cx);
        }
        let right = self.render_right_panel(window, cx);
        let tb_panel = self.render_toolbar_customize_panel(window, cx);
        // Mass properties: beside the list as every feature dialog; in Classic over the list's right part (live
        // measure-mass-1118: x 214, the graphics at 246), so outside the graphics area, which clips.
        let list_w = if self.ui.list_collapsed { 0.0 } else { crate::ui::left_panel_w(self.tab) };
        let mass: Vec<AnyElement> = if self.show_mass { self.render_measure_panel(window, cx) } else { Vec::new() };
        let mass = mass.into_iter().map(|e| {
            let layer = div().absolute().top_0();
            let layer = if noshape_ui::floating() { layer.left(px(list_w)).right_0().bottom_0() } else { layer.left(px((list_w - 32.0).max(0.0))).size_0() };
            layer.child(e).into_any_element()
        });
        // Live (hm1230-measps): opened for the first time beside a right panel Measure stands at the splitter, and keeps
        // that place over the panel.
        let measure = if !self.show_mass && self.beside_graphics(cx) { self.render_measure_panel(window, cx) } else { Vec::new() };
        let (measure_first, measure) = if self.ui.panels.is_placed(MEASURE) { (Vec::new(), measure) } else { (measure, Vec::new()) };
        let appearance_editor = self.render_appearance_editor(window, cx).map(|e| crate::ui::moved_panel(e, self.ui.panels.get("ps-appearance")));
        let in_sketch = self.sketch.is_some();
        let root = v_flex()
            .size_full()
            .relative()
            .key_context(if in_sketch { "PartStudio Sketch" } else { "PartStudio" })
            .track_focus(&self.focus)
            .capture_any_mouse_down(cx.listener(|this, e: &MouseDownEvent, window, cx| {
                this.ui.panel_check_focus = None;
                if e.button == MouseButton::Left {
                    this.ui.menu_left = None;
                    // A click that closes a row's menu leaves nothing selected behind it.
                    if this.ui.list_menu.take().is_some() {
                        this.refresh_scene(false, cx);
                    }
                }
                // Keep keyboard shortcuts working after clicking the viewport or lists,
                // without stealing focus from an input that just took it.
                // (The tool search closes itself on clicks outside it.)
                if this.palette.is_none() && !this.focus.contains_focused(window, cx) {
                    window.focus(&this.focus, cx);
                }
            }))
            .on_action(cx.listener(Self::on_delete))
            // Live (behaviours "qa (2026-10-28) SKETCH-ENTER-NO-PLANE"): while a
            // new sketch's plane is empty, Enter and Esc do nothing; only the
            // dialog's ✕ (or a plane, then ✓) leaves it.
            .capture_action(cx.listener(|this, _: &crate::actions::Accept, _, cx| {
                if this.sketch_without_plane(cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &Cancel, _, cx| {
                if this.sketch_without_plane(cx) {
                    cx.stop_propagation();
                }
            }))
            // Shift+Tab on <body> stays there (live psb 10-19 h); from the
            // bottom-right buttons it walks back; elsewhere it moves back as usual.
            .on_action(cx.listener(|this, _: &crate::actions::StudioTabPrev, window, cx| {
                if !this.focus.is_focused(window) && !this.eval_tab(false, window, cx) {
                    window.focus_prev(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &crate::actions::StudioTab, window, cx| {
                if !this.eval_tab(true, window, cx) {
                    cx.propagate();
                }
            }))
            // Live (CTRL-C-PART): Ctrl+C copies a selected part like its menu's "Copy Part 1". Selected feature rows
            // copy nothing and Ctrl+V pastes no features (live 11-03, psui's probe: Onshape handles neither key there
            // and has no feature paste; ui-parity feature-row-copy-paste).
            .on_action(cx.listener(|this, _: &Copy, _, cx| {
                // A measured value just clicked (its text selected): the text.
                if let Some((sel, text)) = this.ui.measure_text.take()
                    && sel == this.selection
                {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text.clone()));
                    this.ui.measure_text = Some((sel, text));
                    return;
                }
                if this.sketch.is_none()
                    && let Some(b) = behaviors::part_to_copy(&this.selection, |r| this.body_of(r))
                {
                    this.copy_part(b, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Paste, _, cx| {
                if this.sketch.is_none() && this.edit.is_none() {
                    this.paste_part(cx);
                }
            }))
            .on_action(cx.listener(Self::on_clear_selection))
            .on_action(cx.listener(|this, _: &Undo, window, cx| {
                // The Dynamic suppression panel has no history of its own: Undo is off while it is open (live
                // feature-menu-edit-expression).
                if this.ui.dyn_suppression.is_some() {
                    return;
                }
                if this.edit.is_some() {
                    // In the table's cell the keys do nothing to the edit (live hm1229-var-insketch-cancel).
                    if this.pvar_cell_selected(window) {
                        return;
                    }
                    this.draft_undo(false, window, cx);
                    // Live (sketch-mirror-undo-midway): undo inside Mirror takes the last copy back and ends the tool.
                    if let Some(ed) = this.sketch.as_mut().filter(|ed| ed.tool == crate::sketch_mode::Tool::Mirror) {
                        ed.set_tool(crate::sketch_mode::Tool::Select);
                    }
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &Redo, window, cx| {
                if this.ui.dyn_suppression.is_some() {
                    return;
                }
                if this.edit.is_some() {
                    if this.pvar_cell_selected(window) {
                        return;
                    }
                    this.draft_undo(true, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            // Esc also drops a toast that hides by itself (live sketch-dim-menu-unconfigure: gone 3.8 s after it showed,
            // at the Esc), whatever else it does.
            // Esc while the rollback bar is held ends the drag: the release rolls nothing (live hist25-rb-escape-held).
            .capture_action(cx.listener(|this, _: &Cancel, window, cx| {
                if !this.ui.rollback_held.replace(false) || !cx.stop_active_drag(window) {
                    return;
                }
                this.ui.feature_drop.set(None);
                this.ui.rollback_drop_row = None;
                cx.stop_propagation();
                cx.notify();
            }))
            .capture_action(cx.listener(|this, _: &Cancel, _, cx| {
                if this.viewport.update(cx, |v, cx| v.cancel_box(cx)) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &Cancel, _, cx| {
                if let Some(f) = this.ui.flashed.take()
                    && this.message.as_ref() == Some(&f)
                {
                    this.message = None;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &Cancel, window, cx| {
                // Esc closes transient UI first (S toolbar, Select other,
                // zoom to window, dependencies), then the tool or dialog,
                // then isolate / make transparent; never the selection.
                if this.print.take().is_some() {
                    window.focus(&this.focus, cx);
                    cx.notify();
                    return;
                }
                if this.shortcut_sheet.is_some() {
                    this.toggle_shortcut_sheet(window, cx);
                    return;
                }
                // An open context menu goes alone: a glyph's stays selected, hovered or not (live2 hm1216-gsel).
                if this.context_menu.is_some() {
                    this.close_context_menu_in(window, cx);
                    // (It ends an isolate or make transparent too, live 10-27.)
                    if this.ui.isolate.is_some() {
                        this.exit_isolate(window, cx);
                    }
                    return;
                }
                // A feature dialog's Create variable popup, before the dialog itself.
                if let Some(d) = this.edit.as_ref().map(|e| e.dialog.clone())
                    && d.update(cx, |d, cx| d.escape_create_variable(window, cx))
                {
                    return;
                }
                // The configuration variable dialog, opened by Edit definition… with no field focused (live).
                if this.ui.var_input.take().is_some() {
                    cx.notify();
                    return;
                }
                if this.close_tolerance_editor(window, cx) {
                    return;
                }
                if this.ui.insp.picker {
                    this.close_default_tolerances_picker(cx);
                    return;
                }
                if this.close_insert_go(cx) {
                    return;
                }
                // An active Inspection panel tool ends.
                if this.ui.inspection_tool.take().is_some() {
                    this.ui.datum_edit = None;
                    this.redraw_annotations(cx);
                    return;
                }
                // (Shown dimensions stay: live2 showdims-esc-1210, an empty click hides them.)
                if this.ui.section_dialog.is_some() {
                    this.close_section_dialog(false, window, cx);
                    return;
                }
                // Live (behaviours request 1663 (a)): one Esc cancels every
                // appearance editor, even typing in its hex field.
                if this.ui.appearance_edit.is_some() {
                    this.cancel_appearance(cx);
                    window.focus(&this.focus, cx);
                    return;
                }
                if this.ui.env_picker.take().is_some() {
                    cx.notify();
                    return;
                }
                if this.close_analysis_tool(cx) {
                    return;
                }
                if this.ui.create_selection.is_some() {
                    this.close_create_selection(cx);
                    return;
                }
                // The Variable field's list, the Library select's list first, then the panel (live material-library-dropdown).
                if this.ui.material_panel.is_some() && this.close_material_completion(cx) {
                    return;
                }
                if let Some(m) = &mut this.ui.material_panel
                    && m.close_library_list()
                {
                    cx.notify();
                    return;
                }
                if this.ui.material_panel.take().is_some() {
                    // The S toolbar typing opened goes with it (live pl383-material-search s15).
                    this.ui.mini_toolbar = None;
                    cx.notify();
                    return;
                }
                // With a feature's dialog open, the Escape that closes the S toolbar closes the dialog too (live
                // ks585-s-toolbar-pointer, Fillet).
                let toolbar = this.ui.mini_toolbar.take().is_some();
                if toolbar && this.edit.is_some() && this.sketch.is_none() {
                    cx.notify();
                } else if toolbar || this.ui.select_other.take().is_some() || this.ui.dependencies.take().is_some() || this.ui.plane_dependencies.take().is_some() || this.ui.configure_pick.take().is_some() {
                    this.hover = None;
                    this.refresh_scene(false, cx);
                    cx.notify();
                    return;
                }
                // A sketch tool goes before Zoom to window, which stays armed with its prompt (qa
                // EV1212-SKETCH-ESCAPE-AFTER-KEYS-CANCELS-SKETCH, ev1212-sketch-tool-keys-sequence-2 s47: Use dropped).
                let tool_on = this.sketch.as_ref().is_some_and(|ed| ed.tool != crate::sketch_mode::Tool::Select);
                if this.viewport.read(cx).zoom_window && !tool_on {
                    this.viewport.update(cx, |vp, cx| {
                        vp.zoom_window = false;
                        cx.notify();
                    });
                    this.end_zoom_window_prompt(cx);
                    return;
                }
                if this.sketch.is_some() {
                    if this.waits_for_solve(|v, window, cx| v.canvas_escape(window, cx)) {
                        return;
                    }
                    this.canvas_escape(window, cx);
                    return;
                }
                if let Some(e) = &this.edit {
                    // Live (dialogs-1118): once Tab has taken the keyboard out of the dialog, Esc leaves it open.
                    let out = e.dialog.read(cx).tabbed_out && !e.dialog.read(cx).focus_handle(cx).contains_focused(window, cx);
                    if !out {
                        // The Configurations list keeps the keyboard it had (live cf137-switch-dialog-open s29).
                        let list = this.ui.cfg_selects.values().map(|(s, _)| s.clone()).find(|s| s.read(cx).has_focus(window));
                        this.cancel_edit(window, cx);
                        if let Some(s) = list {
                            let h = s.update(cx, |s, cx| s.focus_handle(cx));
                            window.focus(&h, cx);
                        }
                    }
                } else if this.close_tool_panel(window, cx) {
                } else {
                    // Live ("nav2 selection" (4)): Esc never clears the
                    // selection in the graphics (Space does).
                    this.exit_isolate(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Accept, window, cx| {
                if this.accept_view_tool(cx) || this.sm_enter_edits(cx) {
                    return;
                }
                if this.ui.section_dialog.is_some() {
                    this.close_section_dialog(true, window, cx);
                } else if this.ui.select_other.is_some() {
                    this.choose_select_other(None, cx);
                } else if this.sketch.is_some() {
                    cx.propagate();
                } else if let Some(e) = &this.edit {
                    // A Select … panel open: the first Enter closes it, the dialog stays (live docs-import-feel-1118).
                    if !e.dialog.clone().update(cx, |d, cx| d.close_reference_panel(cx)) {
                        this.accept_edit(false, window, cx);
                    }
                }
                // Enter on a selected feature row opens nothing (live 11-03, behaviours request 1839).
            }))
            .on_action(cx.listener(|this, _: &AcceptAndRepeat, window, cx| {
                if this.edit.is_some() && this.sketch.is_none() {
                    this.accept_edit(true, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &HideSelected, _, cx| this.hide_hovered_or_selected(cx)))
            .on_action(cx.listener(|this, _: &ShowAll, _, cx| this.show_hidden(cx)))
            .on_action(cx.listener(|this, _: &IsolateSelected, window, cx| this.isolate(behaviors::IsolateMode::Isolate, window, cx)))
            .on_action(cx.listener(|this, _: &TransparentSelected, window, cx| this.isolate(behaviors::IsolateMode::Transparent, window, cx)))
            .on_action(cx.listener(|this, _: &HideConstruction, window, cx| this.hide_construction(window, cx)))
            .on_action(cx.listener(|this, _: &ZoomWindow, _, cx| this.toggle_zoom_window(cx)))
            .on_action(cx.listener(|this, _: &ShortcutToolbar, window, cx| this.shortcut_toolbar_key(window, cx)))
            .on_action(cx.listener(|this, _: &SelectOther, _, cx| this.select_other(false, cx)))
            .on_action(cx.listener(|this, _: &SelectOtherPrevious, _, cx| this.select_other(true, cx)))
            .on_action(cx.listener(|this, _: &MeasureTool, _, cx| {
                // In a feature's dialog `[` opens nothing (live2 hover-dialog-1209).
                if this.edit.is_some() && this.sketch.is_none() {
                    return;
                }
                // Live (measure-mass-1118): over the Mass properties panel `[` closes it and opens Measure empty, the
                // measured parts deselected.
                if this.show_mass {
                    this.set_show_mass(false, cx);
                    this.ui.measure_pinned = true;
                    this.selection.clear();
                    this.selected_features.clear();
                    this.refresh_scene(false, cx);
                } else {
                    this.ui.measure_pinned = !this.ui.measure_pinned;
                }
                this.ui.measure_keyboard_left = false;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &MateConnectorTool, window, cx| {
                // In a dialog whose active field takes mate connectors, Ctrl+M toggles that field's button (its
                // tooltip: "Select mate connectors (ctrl+m)"); elsewhere it starts a Mate connector.
                if let Some(d) = this.edit.as_ref().map(|e| e.dialog.clone())
                    && d.update(cx, |d, cx| d.toggle_mc_mode(cx))
                {
                    return;
                }
                this.start_feature("mateConnector", window, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleMateConnectors, _, cx| this.toggle_mate_connectors(cx)))
            // Onshape: Shift+C Curve/surface analysis, Shift+D Dihedral analysis.
            .on_action(cx.listener(|this, _: &CurveSurfaceAnalysis, window, cx| {
                this.ui.analysis_by_key = true;
                this.toggle_analysis_tool(analysis_tools::ToolKind::CurveSurface, window, cx);
            }))
            .on_action(cx.listener(|this, _: &DihedralAnalysis, window, cx| this.toggle_analysis_tool(analysis_tools::ToolKind::Dihedral, window, cx)))
            .on_action(cx.listener(|this, _: &ViewHighQuality, window, cx| this.toggle_high_quality(window, cx)))
            .on_action(cx.listener(|this, _: &PanLeft, _, cx| this.pan_by(-150.0, 0.0, cx)))
            .on_action(cx.listener(|this, _: &PanRight, _, cx| this.pan_by(150.0, 0.0, cx)))
            .on_action(cx.listener(|this, _: &PanUp, _, cx| this.pan_by(0.0, -150.0, cx)))
            .on_action(cx.listener(|this, _: &PanDown, _, cx| this.pan_by(0.0, 150.0, cx)))
            .on_action(cx.listener(|this, _: &NewSketch, window, cx| {
                // Live (pl383-material-search): with the Material dialog open Shift+S opens the shortcut toolbar.
                if this.ui.material_panel.is_some() {
                    this.shortcut_toolbar_key(window, cx);
                } else {
                    this.start_feature("sketch", window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SearchTools, window, cx| this.open_palette(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleShortcutHelp, window, cx| this.toggle_shortcut_sheet(window, cx)))
            .on_action(cx.listener(|this, _: &SectionView, window, cx| this.toggle_section(window, cx)))
            .on_action(cx.listener(|this, _: &NamedViews, window, cx| this.open_named_views(window, cx)))
            .on_action(cx.listener(|this, _: &RenameSelected, window, cx| {
                if let Some(id) = this.selected_features.first().copied() {
                    this.start_rename(id, window, cx);
                } else if let [Reference::Body(b)] = this.selection.as_slice() {
                    // Shift+N on a selected part renames it (qa5 KB1).
                    let b = b.clone();
                    this.start_part_rename(b, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Extrude, window, cx| this.shortcut_feature("extrude", window, cx)))
            .on_action(cx.listener(|this, _: &Revolve, window, cx| this.shortcut_feature("revolve", window, cx)))
            .on_action(cx.listener(|this, _: &Fillet, window, cx| this.shortcut_feature("fillet", window, cx)))
            .on_action(cx.listener(|this, _: &ViewFront, _, cx| this.view(StandardView::Front, cx)))
            .on_action(cx.listener(|this, _: &ViewBack, _, cx| this.view(StandardView::Back, cx)))
            .on_action(cx.listener(|this, _: &ViewLeft, _, cx| this.view(StandardView::Left, cx)))
            .on_action(cx.listener(|this, _: &ViewRight, _, cx| this.view(StandardView::Right, cx)))
            .on_action(cx.listener(|this, _: &ViewTop, _, cx| this.view(StandardView::Top, cx)))
            .on_action(cx.listener(|this, _: &ViewBottom, _, cx| this.view(StandardView::Bottom, cx)))
            .on_action(cx.listener(|this, _: &ViewIsometric, _, cx| this.view(StandardView::Isometric, cx)))
            .on_action(cx.listener(|this, _: &ViewNormal, _, cx| this.view_normal(cx)))
            .on_action(cx.listener(|this, _: &ZoomToFit, _, cx| this.zoom_fit(cx)))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.viewport.update(cx, |vp, cx| vp.zoom_step(true, cx))))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.viewport.update(cx, |vp, cx| vp.zoom_step(false, cx))))
            .on_action(cx.listener(|this, _: &TogglePlanes, _, cx| this.toggle_default_planes(cx)))
            .on_action(cx.listener(|this, _: &ToggleSketches, _, cx| this.toggle_sketches(cx)))
            .on_action(cx.listener(|this, _: &ToggleProjection, _, cx| {
                this.viewport.update(cx, |vp, cx| {
                    let p = match vp.camera.projection {
                        noshape_render::Projection::Orthographic => noshape_render::Projection::Perspective,
                        noshape_render::Projection::Perspective => noshape_render::Projection::Orthographic,
                    };
                    vp.set_projection(p, cx);
                })
            }))
            .on_action(cx.listener(|this, a: &RotateLeft, _, cx| this.rotate_by(a, -15.0, 0.0, cx)))
            .on_action(cx.listener(|this, a: &RotateRight, _, cx| this.rotate_by(a, 15.0, 0.0, cx)))
            // Select other takes ↑ / ↓ first (Onshape listenToFirst KEYDOWN).
            .on_action(cx.listener(|this, a: &RotateUp, _, cx| if this.ui.select_other.is_some() { this.select_other_step(true, cx) } else { this.rotate_by(a, 0.0, -15.0, cx) }))
            .on_action(cx.listener(|this, a: &RotateDown, _, cx| if this.ui.select_other.is_some() { this.select_other_step(false, cx) } else { this.rotate_by(a, 0.0, 15.0, cx) }))
            .on_action(cx.listener(|this, a: &RotateLeftFine, _, cx| this.rotate_by(a, -5.0, 0.0, cx)))
            .on_action(cx.listener(|this, a: &RotateRightFine, _, cx| this.rotate_by(a, 5.0, 0.0, cx)))
            .on_action(cx.listener(|this, a: &RotateUpFine, _, cx| this.rotate_by(a, 0.0, -5.0, cx)))
            .on_action(cx.listener(|this, a: &RotateDownFine, _, cx| this.rotate_by(a, 0.0, 5.0, cx)))
            .on_action(cx.listener(|this, a: &RotateLeft90, _, cx| this.rotate_by(a, -90.0, 0.0, cx)))
            .on_action(cx.listener(|this, a: &RotateRight90, _, cx| this.rotate_by(a, 90.0, 0.0, cx)))
            .on_action(cx.listener(|this, a: &RotateUp90, _, cx| this.rotate_by(a, 0.0, -90.0, cx)))
            .on_action(cx.listener(|this, a: &RotateDown90, _, cx| this.rotate_by(a, 0.0, 90.0, cx)))
            // ↑ / ↓ step the bar once a click on it gave it the keyboard (live: not after a row click).
            .on_action(cx.listener(|this, _: &RollbackUp, _, cx| {
                if this.ui.rollback_keyboard.as_ref() != Some(&this.selected_features) {
                    // (The view's: it turns.)
                    cx.propagate();
                    return;
                }
                let r = this.studio(cx).map(|s| s.rollback_index()).unwrap_or(0);
                if r > 0 {
                    this.set_rollback(Some(r - 1), cx);
                }
            }))
            .on_action(cx.listener(|this, _: &RollbackDown, _, cx| {
                if this.ui.rollback_keyboard.as_ref() != Some(&this.selected_features) {
                    // (The view's: it turns.)
                    cx.propagate();
                    return;
                }
                let (r, n) = this.studio(cx).map(|s| (s.rollback_index(), s.features.len())).unwrap_or((0, 0));
                if r < n {
                    this.set_rollback(if r + 1 >= n { None } else { Some(r + 1) }, cx);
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
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::PanelMove>, _, cx| {
                        if e.drag(cx).moves(MEASURE) {
                            this.ui.panels.drag(e, cx);
                            cx.notify();
                        }
                    }))
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::LeftSplitDrag>, _, cx| {
                        let beside = this.right_panel_open();
                        if crate::ui::drag_left_panel(e, this.tab, beside) {
                            cx.notify();
                        }
                    }))
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::RightSplitDrag>, window, cx| {
                        let list = (!this.ui.list_collapsed).then_some(this.tab);
                        crate::ui::drag_right_panel(e, crate::ui::RightPane::Model, noshape_ui::pane_margin(), list, window, cx);
                    }))
                    // Compare mode (compare_mode.rs, live ui2/953): the compare
                    // panel takes the Features and parts list's place.
                    .child(if let Some(panel) = crate::part_studio_hooks::compare_panel(&self.doc, self.tab, cx) {
                        panel
                    } else if self.ui.list_collapsed {
                        // Collapsed Features and parts list: Onshape collapses it
                        // to nothing; the toggle tab at the viewport's left edge reopens it.
                        div().into_any_element()
                    } else {
                        div()
                            .id("list-panel")
                            .w(px(crate::ui::left_panel_w(self.tab)))
                            .h_full()
                            .flex_none()
                            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<SeparatorDrag>, _, cx| {
                                let panel = f32::from(e.bounds.size.height).max(1.0);
                                // Live 10-27 (part-studio.md 6.26): each list goes down to its 30 px header row; the
                                // parts list's upper limit is the Features header (it shrinks to fit, below).
                                let h = f32::from(e.bounds.bottom() - e.event.position.y).clamp(30.0, panel.max(30.0));
                                let share = h / panel;
                                if this.ui.parts_height.is_none_or(|p| (share - p).abs() * panel > 0.5) {
                                    this.ui.parts_height = Some(share);
                                    cx.notify();
                                }
                            }))
                            .child(
                                noshape_ui::list_panel()
                                    .children(noshape_app_core::picture_area::covers_view())
                                    .children(list_head)
                                    .child(slices.features.clone().cached(StyleRefinement::default().w_full().flex_1().min_h_0()))
                                    // Drag the separator to share space between features and parts.
                                    // Live (part-studio/00): a 1 px #d7d7d7 line over the list's
                                    // 200 px (5 px short of the panel border), the "Parts (N)" row
                                    // right under it; the drag target is 5 px around it.
                                    .child(
                                        noshape_ui::list_split(div().mr(px(noshape_ui::list_end())).flex_none(), noshape_ui::role::border_subtle()).child(
                                            div()
                                                .id("parts-separator")
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .top(noshape_ui::spaced(-2.))
                                                .h(PARTS_GRIP)
                                                // Live: `div.os-splitter` is row-resize.
                                                .cursor(CursorStyle::ResizeRow)
                                                .on_drag(SeparatorDrag, |_, _, _, cx| cx.new(|_| SeparatorDrag)),
                                        ),
                                    )
                                    // Live (part-studio/00, 220): the parts take the lower 35% of the
                                    // panel until the separator is dragged. A share of the panel, so
                                    // both sections keep room when the panel gets shorter (the
                                    // FeatureScript notices panel under the tab bar).
                                    .child(slices.parts.clone().cached(StyleRefinement::default().w_full().h(relative(self.ui.parts_height.unwrap_or(0.35))).min_h(noshape_ui::text_line(30.)).flex_shrink_1())),
                            )
                            .into_any_element()
                    })
                    .child(
                        div()
                            .id("viewport-area")
                            .debug_selector(|| "viewport-area".into())
                            .map(crate::ui::graphics_share)
                            .h_full()
                            .relative()
                            // The new look clips the marks alone: a dialog's shadow runs out over the strip beside it.
                            .when(!noshape_ui::floating(), |d| d.overflow_hidden())
                            .bg(noshape_ui::ground_fill(noshape_ui::role::surface_app()))
                            // Resizing the dialog by its right edge (width only, min 220).
                            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::feature_dialog::DialogResize>, _, cx| {
                                let origin = behaviors::feature_dialog_pos();
                                let p = e.event.position - e.bounds.origin - origin;
                                let width = p.x.max(px(noshape_ui::t().form.width)).round();
                                let changed = this.ui.dialog_width != Some(width);
                                this.ui.dialog_width = Some(width);
                                if let Some(ed) = &this.edit {
                                    ed.dialog.update(cx, |d, cx| {
                                        d.width = Some(width);
                                        // Live writes the width as the edge moves, per feature type.
                                        if changed {
                                            crate::part_studio_hooks::set_feature_dialog_width(&d.feature.type_id, f32::from(width) as u32);
                                        }
                                        cx.notify();
                                    });
                                }
                                cx.notify();
                            }))
                            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<create_selection::CsMove>, _, cx| this.cs_drag(e, cx)))
                            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::PanelMove>, _, cx| {
                                if !e.drag(cx).moves(MEASURE) {
                                    this.ui.panels.drag(e, cx);
                                    cx.notify();
                                }
                            }))
                            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::feature_dialog::DialogMove>, _, cx| {
                                let grab = *e.drag(cx).0.lock();
                                let p = e.event.position - e.bounds.origin - grab;
                                behaviors::set_feature_dialog_pos(behaviors::place_feature_dialog(point(p.x, p.y), this.ui.dialog_size.get(), e.bounds.size));
                                cx.notify();
                            }))
                            .on_drop(cx.listener(|_, _: &crate::feature_dialog::DialogMove, _, cx| behaviors::save_feature_dialog_pos(cx)))
                            // The rollback bar released over the graphics drops at the last line it showed (live2
                            // hm1220-flist-rbesc heldcanvas: after Fillet 1); none shown, it stays.
                            .on_drop(cx.listener(|this, _: &RollbackDrag, _, cx| match this.ui.feature_drop.take() {
                                Some((r, after)) => {
                                    this.ui.rollback_drop_row = None;
                                    this.drop_rollback(Some(r + after as usize), cx);
                                }
                                None => this.ui.rollback_held.set(false),
                            }))
                            .child(self.viewport.clone())
                            // Under the dialogs and the list toggle, as live.
                            .when(!self.ui.list_collapsed, |d| d.child(crate::ui::left_splitter()))
                            .when(self.right_panel_open(), |d| d.child(crate::ui::right_splitter_outside()))
                            .map(|d| {
                                let marks = slices.underlay.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full());
                                if noshape_ui::floating() { d.child(noshape_ui::view_marks(marks)) } else { d.child(marks) }
                            })
                            .children(self.render_dialog_layer())
                            // Text fields stay out of the cached slices (qa4). Over the view cube and the right strip
                            // (live appearance-1123 q1-panel-swatch-dblclick-dialog), under any popup.
                            .children(appearance_editor.map(|e| deferred(e).with_priority(0)))
                            .child(slices.overlay.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full()))
                            .children(measure_first.into_iter().flat_map(|e| [e, crate::ui::PanelOffsets::placing(MEASURE).into_any_element()]))
                            // Slow regeneration: the working overlay (pending.rs).
                            // Opening: the loading state alone (live shows no working spinner under it).
                            .children(if self.loading_message().is_some() { None } else { self.render_pending_overlay(cx) })
                            .children(self.loading_message().map(noshape_app_core::display_cache::loading_overlay))
                            // Compare mode: the Main ○—— V3 blend slider, top centre (live 953).
                            .children(crate::part_studio_hooks::compare_slider(&self.doc, cx).map(|slider| div().absolute().top(noshape_ui::spaced(4.)).left_0().right_0().flex().justify_center().map(noshape_ui::whole_or_none).child(slider)))
                            // Add custom features, right-aligned under the toolbar (live 2213).
                            .children(self.render_add_custom_features()),
                    )
                    // Versions and history › View in repair (repair_mode.rs, live
                    // rp-906): the 567 px Repair panel right of the graphics, its view-only graphics (repair_view.rs).
                    .children(crate::part_studio_hooks::repair_panel(&self.doc, self.repair_view.clone().map(|v| v.into_any_element()), cx))
                    .children(right)
                    .children(measure.into_iter().map(|e| div().absolute().top_0().left_0().size_full().child(e)))
                    .children(mass),
            )
            .children(tb_panel);
        self.with_sketch_actions(root, cx)
    }
}

impl PartStudioView {
    /// ☰ › Print… (live studios 2349): the Print setup panel beside the feature list, its frame over the graphics.
    pub fn open_print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.print = Some(crate::print_setup::PrintPanel::open(window, cx));
        cx.notify();
    }

    fn on_print_action(&mut self, a: crate::print_setup::Action, window: &mut Window, cx: &mut Context<Self>) {
        use crate::print_setup::Action;
        let name = self.studio_name(cx);
        let Some(state) = &mut self.print else { return };
        match a {
            Action::Print | Action::Download => {
                let setup = state.setup.clone();
                let source = crate::print_setup::source(self, &self.viewport.clone(), Self::rebuild_scene, cx);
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

    /// The FeatureScript notices panel's "Result:" line for this Part Studio.
    /// Live (qa5 FS5): "Regeneration complete" also when features fail (their
    /// errors are the notices above it); a regeneration here always completes.
    pub fn regen_result(&self) -> String {
        "Result: Regeneration complete".to_string()
    }

    /// Performance panel › Tab performance and Tab graphics.
    pub fn tab_perf(&self, cx: &App) -> TabPerf {
        let mut features: Vec<(String, usize)> = Vec::new();
        for f in self.studio(cx).map(|s| s.features.as_slice()).unwrap_or_default() {
            let name = noshape_model::features::get(&f.type_id).map(|t| t.name.to_string()).unwrap_or_else(|| f.type_id.clone());
            match features.iter_mut().find(|(n, _)| *n == name) {
                Some((_, c)) => *c += 1,
                None => features.push((name, 1)),
            }
        }
        let d = &self.display;
        let sum = |f: fn(&noshape_model::display::BodyDisplay) -> usize| d.bodies.iter().map(f).sum::<usize>();
        let sketch: usize = d.sketches.iter().map(|s| s.curves.len() + s.points.len()).sum();
        // (Faces: pieces shown as one face share its reference.)
        let primitives = [("Faces", sum(|b| b.face_refs.iter().collect::<std::collections::HashSet<_>>().len())), ("Edges", sum(|b| b.mesh.edges.iter().filter(|p| !p.is_empty()).count())), ("Vertices", sum(|b| b.vertex_refs.len())), ("Sketch entities", sketch), ("Planes", d.planes.len())];
        // Live: one total, the feature times' sum (the Regeneration times dialog's footer), not this run's wall time
        // (a regeneration from the cache took 46 ms where the features read 314; PERF-TOTAL-MISMATCH).
        let regen_ms = d.features.iter().map(|f| f.time_ms).sum();
        TabPerf { regen_ms, features, primitives: primitives.into_iter().map(|(k, n)| (k.to_string(), n)).collect() }
    }

    /// Performance panel › the stopwatch: the feature list's regeneration times.
    pub fn show_regen_times(&mut self, cx: &mut Context<Self>) {
        self.ui.show_regen_times = true;
        cx.notify();
    }

    pub fn studio_name(&self, cx: &App) -> String {
        self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_else(|| "Part Studio".into())
    }

    /// Arrow keys / view cube arrows: Onshape's 250 ms rotation steps about
    /// the camera's own axes (`navigation::rotate_step_axis`).
    fn rotate_by<A>(&mut self, _a: &A, dx_deg: f64, dy_deg: f64, cx: &mut Context<Self>) {
        let (dir, deg) = crate::navigation::step_from_degrees(dx_deg, dy_deg);
        self.viewport.update(cx, |vp, cx| vp.rotate_step(dir, deg, cx));
    }
}

/// What a sketch entity is, for selection labels ("Vertex of Sketch 1"): from the
/// sketch definitions, falling back to the displayed sketches.
fn sketch_entity_kinds(studio: Option<&PartStudio>, display: &StudioDisplay) -> std::collections::HashMap<(FeatureId, u32), &'static str> {
    use noshape_sketch::EntityKind;
    let mut kinds = std::collections::HashMap::new();
    for sk in &display.sketches {
        kinds.extend(sk.points.iter().map(|p| ((sk.feature, p.entity), "point")));
        kinds.extend(sk.curves.iter().map(|c| ((sk.feature, c.entity), "curve")));
    }
    for f in studio.map(|s| s.features.as_slice()).unwrap_or_default() {
        let Some(noshape_model::ParamValue::Sketch(data)) = f.params.get("sketch") else { continue };
        for e in data.sketch.entities() {
            let kind = match e.kind() {
                EntityKind::Point => "point",
                EntityKind::Line => "line",
                EntityKind::Circle => "circle",
                EntityKind::Arc => "arc",
                EntityKind::Ellipse => "ellipse",
                EntityKind::EllipticalArc => "elliptical arc",
                EntityKind::BSpline | EntityKind::FitSpline => "spline",
                EntityKind::Conic => "conic",
            };
            kinds.insert((f.id, e.id.0), kind);
        }
    }
    kinds
}

/// Entities picked in a feature's query parameters (array items included).
fn count_picks(p: &noshape_model::params::ParamValues) -> usize {
    p.0.values()
        .map(|v| match v {
            noshape_model::params::ParamValue::Query(q) => q.len(),
            noshape_model::params::ParamValue::Array(items) => items.iter().map(count_picks).sum(),
            _ => 0,
        })
        .sum()
}

/// A warning that only lost selections ("1 missing selection"): live keeps its row and its dialog's title black, the
/// icon's overlay only (feel/feedback.json "warnings"); a warning with a message of its own reads red (live L27).
/// A failing feature's row name in the error colour ([`only_missing_selections`] keeps it black).
pub(crate) fn row_reads_red(status: FeatureStatus, message: Option<&str>) -> bool {
    matches!(status, FeatureStatus::Error | FeatureStatus::Warning) && !message.is_some_and(|m| only_missing_selections(status, m))
}

pub(crate) fn only_missing_selections(status: FeatureStatus, message: &str) -> bool {
    status == FeatureStatus::Warning && message.split_once(' ').and_then(|(n, _)| n.parse::<usize>().ok()).is_some_and(|n| n > 0 && message == noshape_model::regen::missing_text(n))
}

/// A feature's name as Onshape shows it in tooltips and menus: with its
/// type in brackets unless the name contains the type, case-insensitively
/// (the bundle: `-1 === (" " + name.toLowerCase() + " ").indexOf(type
/// .toLowerCase())`), the type as named in the UI language. Live: "Mount
/// [Extrude]", "<- Path [Sketch]", but "<- Boss sketch 2" (qa4 r5 s8);
/// German "Sketch 1 [Skizze]"; default names ("Draft 1") stay as they are.
/// The sketches a feature's "Edit sketches ▸" lists, in live's order (es233): its references' order, a loft's
/// reversed (Sketch 1's then Sketch 2's profile: "Edit Sketch 2…", "Edit Sketch 1…"; with Sketch 3's guides: 3, 2, 1).
pub fn edit_sketches(features: &[noshape_model::partstudio::Feature], f: &noshape_model::partstudio::Feature) -> Vec<(FeatureId, String)> {
    let mut out: Vec<(FeatureId, String)> = noshape_model::interaction::used_sketches(features, f).into_iter().filter_map(|sid| features.iter().find(|g| g.id == sid).map(|g| (sid, typed_name(g)))).collect();
    if f.type_id == "loft" {
        out.reverse();
    }
    out
}

/// "Edit sketches ▸" (a feature on several sketches, live bs146-suppress s16, es233): one "Edit Sketch N…" per sketch,
/// each opening that sketch; `close` closes the menu it hangs from.
pub(crate) fn edit_sketches_submenu(m: crate::os_menu::OsMenu, sketches: Vec<(FeatureId, String)>, view: Entity<PartStudioView>, close: fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>), window: &mut Window, cx: &mut Context<crate::os_menu::OsMenu>) -> crate::os_menu::OsMenu {
    m.submenu("Edit sketches", window, cx, move |mut sm, _, _| {
        for (sid, sname) in sketches {
            let v = view.clone();
            sm = sm.item(crate::os_menu::OsMenuItem::new(format!("Edit {sname}…")).on_click(move |_, w, cx| v.update(cx, |this, cx| {
                close(this, w, cx);
                this.edit_feature(sid, w, cx);
            })));
        }
        sm
    })
}

pub fn typed_name(f: &noshape_model::partstudio::Feature) -> String {
    match f.feature_type().map(|t| crate::i18n::type_name(t.name)) {
        Some(t) if needs_type_tag(&f.name, &t) => format!("{} [{t}]", f.name),
        _ => f.name.clone(),
    }
}

/// Whether a name gets its feature type in brackets (see [`typed_name`]).
/// Whether any of a feature's fields, its lists' items too, holds geometry of feature `id`.
fn params_use(values: &noshape_model::params::ParamValues, id: FeatureId) -> bool {
    values.0.values().any(|v| match v {
        ParamValue::Query(q) => q.iter().any(|r| r.depends_on() == Some(id)),
        ParamValue::Array(items) => items.iter().any(|it| params_use(it, id)),
        _ => false,
    })
}

/// The library a Frame takes its profile from.
#[derive(Clone)]
enum LibraryLink {
    /// A document of the user's frame profiles library.
    Document(std::path::PathBuf),
    /// A built-in profile, by its `profileSketch`.
    BuiltIn(String),
}

fn library_link(f: &Feature) -> Option<LibraryLink> {
    if f.type_id != "frame" {
        return None;
    }
    let value = f.params.text("profileSketch");
    let base = value.split_once('\t').map_or(value, |(b, _)| b);
    if base.starts_with(noshape_model::regen::features::frame_library::PREFIX) {
        return Some(LibraryLink::BuiltIn(value.to_string()));
    }
    let lib = noshape_ops::forms_library::last(noshape_ops::forms_library::Kind::Frames)?;
    lib.find(base).map(|(doc, _)| LibraryLink::Document(doc.path.clone()))
}

/// A built-in profile's document in the app's own folder, written the first time it is opened.
fn built_in_profile_document(value: &str) -> anyhow::Result<std::path::PathBuf> {
    let (ty, name, mut doc) = noshape_model::regen::features::frame_library::library_document(value).ok_or_else(|| anyhow::anyhow!("The frame profile isn't in the library."))?.map_err(anyhow::Error::msg)?;
    let dir = noshape_app_core::paths::config_dir().join("Frame profiles").join(ty);
    let path = dir.join(format!("{name}.noshape"));
    if !path.exists() {
        std::fs::create_dir_all(&dir)?;
        doc.settings.units = noshape_app_core::user_units::new_document().settings.units;
        noshape_ops::session::Session::create(&path, doc)?;
    }
    Ok(path)
}

fn needs_type_tag(name: &str, type_name: &str) -> bool {
    !type_name.is_empty() && !format!(" {} ", name.to_lowercase()).contains(&type_name.to_lowercase())
}

/// The active tab's numbers for the Performance panel (Part Studios only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabPerf {
    pub regen_ms: f32,
    /// Feature type name and count.
    pub features: Vec<(String, usize)>,
    /// Kind of drawn primitive and count.
    pub primitives: Vec<(String, usize)>,
}

#[cfg(test)]
mod type_tag_tests {
    use super::needs_type_tag;
    use std::prelude::v1::test;

    #[test]
    fn the_type_tag_shows_unless_the_name_contains_the_type() {
        // Live: "Boss 2 [Extrude] <- Boss sketch 2" (qa4 r5 s8), "<- Path [Sketch]",
        // "Move L5 rotate no axis [Move face]", "Sketch 1".
        assert!(needs_type_tag("Boss 2", "Extrude"));
        assert!(!needs_type_tag("Boss sketch 2", "Sketch"));
        assert!(needs_type_tag("Path", "Sketch"));
        assert!(needs_type_tag("Move L5 rotate no axis", "Move face"));
        assert!(!needs_type_tag("Sketch 1", "Sketch"));
        assert!(!needs_type_tag("Draft 1", ""));
    }
}

/// A feature's listed name with the dialog's shown values: computed ones
/// first, else lengths in the workspace units ("Ø 6.35 mm ↧ 12 mm" for a
/// Drilled 1/4 hole in a mm document). `good`: a red Variable's value parameter and its last good text.
fn listed_name(f: &Feature, computed: &[(String, String)], units: &noshape_units::UnitPrefs, vars: &std::collections::BTreeMap<String, noshape_units::Quantity>, good: Option<&(String, String)>) -> String {
    noshape_model::interaction::display_name_computed(f, &|k| computed.iter().find(|(c, _)| c == k).map(|(_, v)| v.clone()).or_else(|| crate::feature_dialog::shown_length(f, k, units, vars)).or_else(|| good.filter(|g| g.0 == k).map(|g| g.1.clone())))
}

#[cfg(test)]
mod listed_name_tests {
    use super::listed_name;
    use noshape_model::partstudio::PartStudio;

    /// qa5 P1-9: the name chips use for a Hole is its callout, as its row's
    /// (live: Feature pattern › "Ø 6.35 mm ↧ 12 mm", not "Hole 1").
    #[::core::prelude::v1::test]
    fn a_hole_is_named_by_its_callout() {
        let units = noshape_units::UnitPrefs::default();
        let mut f = PartStudio::new().new_feature("hole", &units).unwrap();
        f.name = "Hole 1".into();
        let name = listed_name(&f, &[], &units, &Default::default(), None);
        assert!(name.starts_with("Ø 6.35 mm"), "{name}");
        assert_ne!(name, "Hole 1");
    }

    /// Live parity-open-1120 vl3 (VARIABLE-ROW-LABEL-VALUE): a Variable's row shows its value evaluated in the
    /// document's units, 3 decimals without trailing zeros ("#w = 30 mm" for #h * 3, h = 10 mm), not the expression.
    #[::core::prelude::v1::test]
    fn a_variable_row_shows_its_evaluated_value() {
        use noshape_model::params::ParamValue;
        let units = noshape_units::UnitPrefs::default();
        let vars = std::collections::BTreeMap::from([("h".to_string(), noshape_units::Quantity::new(0.01, noshape_units::Dim::LENGTH))]);
        let mut f = PartStudio::new().new_feature("assignVariable", &units).unwrap();
        f.params.set("name", ParamValue::Text("w".into()));
        let mut row = |value: &str| {
            f.params.set("lengthValue", ParamValue::Expr(noshape_units::ExprValue::new(value)));
            listed_name(&f, &[], &units, &vars, Some(&("lengthValue".into(), "8 mm".into())))
        };
        assert_eq!(row("#h * 3"), "#w = 30 mm");
        assert_eq!(row("#h / 3"), "#w = 3.333 mm");
        assert_eq!(row("#h / 4"), "#w = 2.5 mm");
        assert_eq!(row("#nope * 2"), "#w = 8 mm", "what doesn't evaluate keeps the last good value (live hm1229-var-insketch s129)");
        assert_eq!(listed_name(&f, &[], &units, &vars, None), "#w = #nope * 2", "as typed when there was none");
    }
}

/// The "−" on an under-defined sketch's row icon.
fn underdefined_badge(cx: &App) -> Div {
    crate::ui::underdefined_mark((9.5, 8.), cx).debug_selector(|| "underdefined-badge".into())
}

/// Whether a feature row gets the yellow ⚠ badge on its icon: a warning, or
/// any unresolved selection, also on a failed (red) feature (live qa5/p7
/// "Chamfer 1", behaviours 8292: "Rows with an unresolved selection get a ⚠
/// warning-triangle icon on the row (in addition to the red text)").
fn warning_badge(status: FeatureStatus, missing: usize, rolled_back: bool) -> bool {
    !rolled_back && (status == FeatureStatus::Warning || missing > 0)
}

#[cfg(test)]
mod warning_badge_tests {
    use super::{warning_badge, FeatureStatus};

    /// qa5 P1-18: a feature that fails on a missing selection keeps the
    /// badge; a plain error (red name only, part-studio/94) doesn't.
    #[::core::prelude::v1::test]
    fn missing_selection_rows_get_the_warning_badge() {
        assert!(warning_badge(FeatureStatus::Error, 1, false));
        assert!(warning_badge(FeatureStatus::Warning, 0, false));
        assert!(!warning_badge(FeatureStatus::Error, 0, false));
        assert!(!warning_badge(FeatureStatus::Ok, 0, false));
        assert!(!warning_badge(FeatureStatus::Error, 1, true));
    }
}

/// The Default geometry rows, in list order.
const DEFAULT_GEOMETRY: [(&str, Reference); 4] = [
    ("Origin", Reference::Origin),
    ("Top", Reference::Plane(DatumPlane::Top)),
    ("Front", Reference::Plane(DatumPlane::Front)),
    ("Right", Reference::Plane(DatumPlane::Right)),
];

/// The "Features (N)" count: the four default geometry rows, the features,
/// and a new feature whose dialog is open (live sketch/501, qa5 P1-1).
fn listed_feature_count(features: usize, new_dialog_open: bool) -> usize {
    features + 4 + usize::from(new_dialog_open)
}

#[cfg(test)]
mod feature_count_tests {
    use super::listed_feature_count;
    use std::prelude::v1::test;

    /// Live sketch/501: a new Part Studio with Sketch 1's dialog open reads
    /// "Features (5)"; the new feature counts before it is accepted.
    #[test]
    fn features_header_counts_the_new_feature() {
        assert_eq!(listed_feature_count(0, false), 4);
        assert_eq!(listed_feature_count(0, true), 5);
        assert_eq!(listed_feature_count(7, true), 12);
    }
}

#[cfg(test)]
mod default_row_tests {
    use super::*;
    use std::prelude::v1::test;

    /// qa5 SEL1: a sketch curve goes only into fields that take sketch
    /// curves (fillet.fs / chamfer.fs say `SketchObject.NO`); a model edge
    /// only into fields that take model edges.
    #[test]
    fn sketch_curves_and_model_edges_pick_into_their_own_fields() {
        let r = Reference::SketchEntity { sketch: FeatureId(1), entity: 0 };
        let field = |ty: &str, id: &str| match noshape_model::features::get(ty).and_then(|t| t.params.iter().find(|p| p.id == id)).map(|p| &p.kind) {
            Some(noshape_model::params::ParamKind::Query { filter, .. }) => *filter,
            _ => panic!("{ty}.{id} is not a query field"),
        };
        for (ty, id) in [("fillet", "entities"), ("chamfer", "entities")] {
            assert!(!kind_matches(PickKind::SketchCurve, &r, field(ty, id)), "{ty}.{id} takes a sketch curve");
            assert!(kind_matches(PickKind::Edge, &r, field(ty, id)), "{ty}.{id} refuses a model edge");
        }
        assert!(kind_matches(PickKind::SketchCurve, &r, field("helix", "edge")));
        assert!(!kind_matches(PickKind::Edge, &r, QueryFilter::SKETCH_EDGE));
    }

    /// Live hole452-box-corner-vertex-ok s8: Hole's sketch points field takes nothing from the origin (nor a part
    /// vertex); a field of vertices or mate connectors still does.
    #[test]
    fn the_origin_is_no_sketch_point() {
        let field = |ty: &str, id: &str| match noshape_model::features::get(ty).and_then(|t| t.params.iter().find(|p| p.id == id)).map(|p| &p.kind) {
            Some(noshape_model::params::ParamKind::Query { filter, .. }) => *filter,
            _ => panic!("{ty}.{id} is not a query field"),
        };
        assert!(!kind_matches(PickKind::Origin, &Reference::Origin, field("hole", "locations")));
        assert!(kind_matches(PickKind::Origin, &Reference::Origin, QueryFilter::VERTEX | QueryFilter::SKETCH_POINT));
        assert!(kind_matches(PickKind::Origin, &Reference::Origin, QueryFilter::MATE_CONNECTOR));
    }
}

/// The Parts list section a body is listed in: "parts", "composites", "surfaces" or "curves".
pub(super) fn part_section(b: &noshape_model::display::BodyDisplay) -> &'static str {
    match b.kind {
        _ if b.composite.is_some() => "composites",
        noshape_model::display::BodyKind::Solid => "parts",
        noshape_model::display::BodyKind::Surface => "surfaces",
        // Construction points are in no section (live: the UI and REST parts lists leave them out).
        noshape_model::display::BodyKind::Point => "points",
        _ => "curves",
    }
}

/// A pattern instance point's diameter (live p1audit skip-02: 12 px, a
/// 3 px ring).
const TOGGLE_POINT_PX: f32 = 12.0;

/// Routing curve Multiple's point ring (live2 routing-multi: Ø16 px, a 3.5 px ring round a Ø7 white centre).
const ROUTING_POINT_PX: f32 = 16.0;

/// A FeatureScript points manipulator's dot (live 1709: Frame's alignment points, ≈7 px with a grey ring).
const STD_POINT_PX: f32 = 7.0;

/// Which references of the feature at `at` a feature after it makes (the feature was moved above its input).
fn later_reference(ps: &noshape_model::partstudio::PartStudio, at: usize) -> impl Fn(&Reference) -> bool + Send + Sync + 'static {
    let order: std::collections::HashMap<FeatureId, usize> = ps.features.iter().enumerate().map(|(i, f)| (f.id, i)).collect();
    move |r: &Reference| {
        let creator = match r {
            Reference::Edge(n) | Reference::Vertex(n) => noshape_ops::studio::edge_creator_by(n, |f| order.get(&f).copied()),
            r => r.depends_on(),
        };
        creator.and_then(|f| order.get(&f)).is_some_and(|i| *i > at)
    }
}

/// Frees `x` off the UI thread: a replaced model display drops its names there for 1-5 ms (cf-straight-spline, ~8 % of
/// the UI thread while dialogs open and close).
pub(super) fn drop_off_thread<T: Send + 'static>(x: T, cx: &App) {
    cx.background_spawn(async move { drop(x) }).detach();
}

/// A default plane's or the Origin's menu: its feature list row's, and a default plane's in the graphics (live
/// ui-parity plane-graphics-rclick-menu). `selected`: whether it is selected, from the caller (the graphics menu is
/// built while the view is being updated: reading it here crashed).
pub(super) fn default_geometry_menu(menu: crate::os_menu::OsMenu, view: &Entity<PartStudioView>, r: Reference, hidden: bool, selected: bool, cx: &App) -> crate::os_menu::OsMenu {
    // Onshape (live): plane rows: Rename | New sketch…,
    // Offset plane…, Size to Part Studio | Hide, Hide other
    // planes, Hide all planes | Section view… | Zoom to selection, View
    // normal to | Show dependencies…; the origin: Rename |
    // Hide | Show dependencies….
    let is_plane = matches!(r, Reference::Plane(_));
    // Live (behaviours "6.28 Default planes can't be deleted", PLANE-MENU-SELECTED): a selected
    // plane's menu adds Clear selection.
    let (v1, v2, v3, v4) = (view.clone(), view.clone(), view.clone(), view.clone());
    let (r1, r2, r3, r4) = (r.clone(), r.clone(), r.clone(), r.clone());
    let (vn, rn) = (view.clone(), r.clone());
    let mut m = menu.item(crate::os_menu::OsMenuItem::new("Rename").on_click(move |_, w, cx| vn.update(cx, |this, cx| this.start_default_rename(rn.clone(), w, cx)))).separator();
    if is_plane {
        let (vs, rs) = (view.clone(), r.clone());
        // Live: Paste sketch comes first in the group.
        if PartStudioView::clipboard_has_sketch(cx) {
            let (vp, rp) = (view.clone(), r.clone());
            m = m.item(crate::os_menu::OsMenuItem::new("Paste sketch").on_click(move |_, _, cx| vp.update(cx, |this, cx| this.paste_sketch_onto(rp.clone(), cx))));
        }
        m = m
            .item(crate::os_menu::OsMenuItem::new("New sketch…").icon_name("sketch").on_click(move |_, w, cx| {
                v1.update(cx, |this, cx| {
                    this.selection = vec![r1.clone()];
                    this.start_feature("sketch", w, cx);
                })
            }))
            .item(crate::os_menu::OsMenuItem::new("Offset plane…").icon_name("plane").on_click(move |_, w, cx| {
                v4.update(cx, |this, cx| {
                    this.selection = vec![r4.clone()];
                    this.start_feature("cPlane", w, cx);
                })
            }))
            .item(crate::os_menu::OsMenuItem::new("Size to Part Studio").on_click(move |_, _, cx| vs.update(cx, |this, cx| this.size_plane_to_studio(rs.clone(), cx))));
        m = m.separator();
    }
    m = m.item(crate::os_menu::OsMenuItem::new(if hidden { "Show" } else { "Hide" }).icon_name(if hidden { "eye" } else { "eye-off" }).on_click(move |_, _, cx| v2.update(cx, |this, cx| this.set_visibility(std::slice::from_ref(&r2), !hidden, cx))));
    if is_plane {
        let (vo, ro, va) = (view.clone(), r.clone(), view.clone());
        let (vz, rz) = (view.clone(), r.clone());
        // Live: a hidden plane offers Show all planes instead of Hide other / Hide all.
        m = if hidden {
            m.item(crate::os_menu::OsMenuItem::new("Show all planes").on_click(move |_, _, cx| va.update(cx, |this, cx| this.show_all_planes(cx))))
        } else {
            m.item(crate::os_menu::OsMenuItem::new("Hide other planes").on_click(move |_, _, cx| vo.update(cx, |this, cx| this.hide_planes(Some(&ro), cx))))
                .item(crate::os_menu::OsMenuItem::new("Hide all planes").on_click(move |_, _, cx| va.update(cx, |this, cx| this.hide_planes(None, cx))))
        };
        // Live (ui-parity plane-row-rclick-menu): selected or not, in its own group (ctx-menus-1117 row-top-plane).
        let (vx, rx) = (view.clone(), r.clone());
        m = m.separator().item(crate::os_menu::OsMenuItem::new("Section view…").icon_name("menu-section-view").on_click(move |_, w, cx| vx.update(cx, |this, cx| this.section_through(rx.clone(), w, cx))));
        m = m
            .separator()
            .item(crate::os_menu::OsMenuItem::new("Zoom to selection").on_click(move |_, _, cx| {
                vz.update(cx, |this, cx| {
                    this.selection = vec![rz.clone()];
                    this.zoom_to_selection(cx);
                })
            }))
            .item(crate::os_menu::OsMenuItem::new("View normal to").on_click(move |_, _, cx| {
                v3.update(cx, |this, cx| {
                    this.selection = vec![r3.clone()];
                    this.view_normal(cx);
                })
            }));
        if selected {
            let vc = view.clone();
            m = m.item(crate::os_menu::OsMenuItem::new("Clear selection").on_click(move |_, _, cx| {
                vc.update(cx, |this, cx| {
                    this.selection.clear();
                    this.selected_features.clear();
                    this.refresh_scene(false, cx);
                    cx.notify();
                })
            }));
        }
    }
    let (vd, rd) = (view.clone(), r.clone());
    m = m.separator().item(crate::os_menu::OsMenuItem::new("Show dependencies…").on_click(move |_, _, cx| {
        vd.update(cx, |this, cx| {
            this.ui.dependencies = None;
            this.ui.plane_dependencies = Some(rd.clone());
            cx.notify();
        })
    }));
    m
}

/// A list row named for tests (`VisualTestContext::debug_bounds`, the feel matrices); the app's own layout is
/// untouched.
fn test_named(el: AnyElement, name: impl FnOnce() -> String) -> AnyElement {
    #[cfg(test)]
    {
        div().debug_selector(name).child(el).into_any_element()
    }
    #[cfg(not(test))]
    {
        let _ = name;
        el
    }
}

/// The Parts list menu for several selected parts (live qa4 r4 s5 (2) / (3), menus/rmb-ps-partslist-{2,3}-parts.png):
/// counts in the labels, Boolean and Copy N items; Hide other / all parts only while some part is left out.
fn several_parts_menu(menu: crate::os_menu::OsMenu, view: &Entity<PartStudioView>, parts: Vec<BodyId>, others_left: bool) -> crate::os_menu::OsMenu {
    let n = parts.len();
    let item = |label: String, f: ViewAction| {
        let v = view.clone();
        crate::os_menu::OsMenuItem::new(label).on_click(move |_, w, cx| v.update(cx, |this, cx| f(this, w, cx)))
    };
    let refs: Vec<Reference> = parts.iter().cloned().map(Reference::Body).collect();
    let all = |f: fn(&mut PartStudioView, Vec<BodyId>, &mut Window, &mut Context<PartStudioView>)| {
        let parts = parts.clone();
        Box::new(move |this: &mut PartStudioView, w: &mut Window, cx: &mut Context<PartStudioView>| f(this, parts.clone(), w, cx)) as ViewAction
    };
    let selecting = |f: fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)| {
        let refs = refs.clone();
        Box::new(move |this: &mut PartStudioView, w: &mut Window, cx: &mut Context<PartStudioView>| {
            this.selection = refs.clone();
            this.hover = None;
            f(this, w, cx)
        }) as ViewAction
    };
    menu.item(item("Properties…".into(), all(|this, t, w, cx| this.open_parts_meta(t, w, cx))))
        .item(item(format!("Assign material for {n} parts…"), all(|this, t, w, cx| this.open_material_panel(t, w, cx))))
        .item(item(format!("Edit appearance for {n} parts…"), all(|this, t, w, cx| {
            this.selection = t.iter().cloned().map(Reference::Body).collect();
            this.edit_appearance(appearance::EditTarget::Parts(t), w, cx)
        })))
        .item(item(format!("Check interference for {n} parts…"), selecting(|this, w, cx| this.toggle_analysis_tool(analysis_tools::ToolKind::Interference, w, cx))))
        .separator()
        .item(item("Boolean".into(), selecting(|this, w, cx| this.start_feature("booleanBodies", w, cx))))
        .separator()
        .item(item(format!("Copy {n} items"), all(|this, t, _, cx| this.copy_parts(&t, cx))).icon_name("menu-copy"))
        .separator()
        .item(item("Hide".into(), all(|this, t, _, cx| this.set_visibility(&t.into_iter().map(Reference::Body).collect::<Vec<_>>(), true, cx))).icon_name("eye-off"))
        .when(others_left, |m| {
            m.item(item(crate::i18n::template("Hide other __label__", &[("label", "parts")]), all(|this, keep, _, cx| {
                let others: Vec<Reference> = this.display.bodies.iter().filter(|d| !keep.contains(&d.id)).map(|d| Reference::Body(d.id.clone())).collect();
                this.set_visibility(&others, true, cx);
            })))
            .item(item(crate::i18n::template("Hide all __label__", &[("label", "parts")]), Box::new(|this, _, cx| {
                let all: Vec<Reference> = this.display.bodies.iter().map(|d| Reference::Body(d.id.clone())).collect();
                this.set_visibility(&all, true, cx);
            })))
        })
        .item(item("Isolate…".into(), selecting(|this, w, cx| this.isolate(behaviors::IsolateMode::Isolate, w, cx))))
        .item(item("Make transparent…".into(), selecting(|this, w, cx| this.isolate(behaviors::IsolateMode::Transparent, w, cx))))
        .separator()
        .item(item("Export…".into(), all(|this, t, w, cx| this.open_export_dialog(t, w, cx))))
        .when(noshape_ops::release_settings::managed_workflows(), |m| {
            m.item(item("Release…".into(), all(|this, t, w, cx| {
                let names: Vec<String> = t.iter().map(|id| this.display.body(id).map(|d| d.name.clone()).unwrap_or_default()).collect();
                let items = crate::part_studio_hooks::release_part_items(this.doc.read(cx), this.tab, &t, &names, &this.config_values);
                crate::part_studio_hooks::open_release_candidate(this.doc.clone(), items, w, cx);
            })))
        })
        .separator()
        .item(item("Delete".into(), selecting(|this, w, cx| this.start_feature("deleteBodies", w, cx))).icon_name("menu-delete"))
}

/// A toolbar tool's tooltip title. Onshape: "Extrude (shift+e)", "Mate connector (ctrl+m)"; the Sketch button "Create
/// new sketch (shift+s)" (live keys-1118, the same under every OS).
/// The rollback bar's colour (live rb-followup 11-18): light blue-grey while hovered, light blue once a click or ↑/↓ gave
/// it the keyboard, else grey.
pub(super) fn rollback_bar_colour(focused: bool, hovered: bool, grey: gpui_kit::Rgba) -> gpui_kit::Rgba {
    match (hovered, focused) {
        (true, _) => crate::theme::rgba(noshape_ui::t().rollback.hover),
        (false, true) => crate::theme::rgba(noshape_ui::t().rollback.focus),
        (false, false) => grey,
    }
}

fn tool_tooltip(ty: &FeatureType) -> String {
    let name = if ty.id == "sketch" { "Create new sketch" } else { ty.name };
    match ty.shortcut {
        Some(s) => format!("{name} ({})", s.replace('-', "+").to_lowercase()),
        None => name.to_string(),
    }
}

#[cfg(test)]
mod tool_tooltip_tests {
    use super::{features, tool_tooltip};
    use std::prelude::v1::test;

    /// Live keys-1118 (the same under a Mac, Linux and Windows user agent): the Sketch button's tooltip names the
    /// action; the others their tool.
    #[test]
    fn toolbar_tooltips_read_as_live() {
        let tip = |id: &str| tool_tooltip(features::get(id).unwrap());
        assert_eq!((tip("sketch"), tip("extrude")), ("Create new sketch (shift+s)".to_string(), "Extrude (shift+e)".to_string()));
    }
}

/// How far the rollback bar's press moves before it drags (live ps-feel2-1118: no drop line at 6 px, one at 9).
const ROLLBACK_DRAG_PX: f32 = 7.5;

/// How far a feature or folder row's press moves before it drags (live list-1119: the ghost and drop line from 6 px
/// straight, not 5; from 7.1 diagonally, not 5.7; GPUI's default started past 2).
const ROW_DRAG_PX: f32 = 5.8;

/// Where along the ray from `o` along `d` it meets face `r` (any face with `None`) as `display` draws it.
fn face_depths(display: &noshape_model::display::StudioDisplay, r: Option<&Reference>, o: glam::DVec3, d: glam::DVec3) -> Vec<f64> {
    let mut depths = Vec::new();
    face_hits(display, r, o, d, |_, t| depths.push(t));
    depths
}

/// Where the ray from `o` along `d` meets triangle `a b c`, if it does in front of `o`.
fn ray_triangle_depth(o: glam::DVec3, d: glam::DVec3, a: glam::DVec3, b: glam::DVec3, c: glam::DVec3) -> Option<f64> {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-18 {
        return None;
    }
    let t = o - a;
    let u = t.dot(p) / det;
    let q = t.cross(e1);
    let w = d.dot(q) / det;
    let depth = e2.dot(q) / det;
    (u >= 0.0 && w >= 0.0 && u + w <= 1.0 && depth > 0.0).then_some(depth)
}

/// The nearest shown sketch region the ray from `o` along `d` meets in `display`, and its depth.
fn nearest_region_hit(display: &noshape_model::display::StudioDisplay, shown: &[FeatureId], o: glam::DVec3, d: glam::DVec3) -> Option<(f64, Reference)> {
    let mut nearest: Option<(f64, Reference)> = None;
    for sk in display.sketches.iter().filter(|s| (!s.hidden || shown.contains(&s.feature)) && !s.on_flat) {
        for r in &sk.regions {
            let p = |i: u32| r.positions.get(i as usize).map(|p| glam::Vec3::from(*p).as_dvec3());
            for t in r.indices.as_chunks::<3>().0 {
                let (Some(a), Some(b), Some(c)) = (p(t[0]), p(t[1]), p(t[2])) else { continue };
                let Some(depth) = ray_triangle_depth(o, d, a, b, c) else { continue };
                if nearest.as_ref().is_none_or(|(n, _)| depth < *n) {
                    nearest = Some((depth, Reference::SketchRegion { sketch: sk.feature, key: r.key.clone() }));
                }
            }
        }
    }
    nearest
}

/// Each place the ray from `o` along `d` meets face `r` (any face with `None`) as `display` draws it: the face and the
/// depth.
fn face_hits<'a>(display: &'a noshape_model::display::StudioDisplay, r: Option<&Reference>, o: glam::DVec3, d: glam::DVec3, mut found: impl FnMut(&'a Reference, f64)) {
    let hit = |a, b, c| ray_triangle_depth(o, d, a, b, c);
    // (A body or a face whose box the ray misses is skipped: a heavy part's triangles only where the pointer is.)
    let misses = |(lo, hi): (glam::DVec3, glam::DVec3)| {
        let (lo, hi) = (lo - glam::DVec3::splat(1e-6), hi + glam::DVec3::splat(1e-6));
        let (mut near, mut far) = (f64::NEG_INFINITY, f64::INFINITY);
        for k in 0..3 {
            if d[k].abs() < 1e-18 {
                if o[k] < lo[k] || o[k] > hi[k] {
                    return true;
                }
                continue;
            }
            let (a, b) = ((lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
        near > far || far < 0.0
    };
    for b in display.bodies.iter().filter(|b| !b.hidden && !b.bounds.is_some_and(misses)) {
        let p = |i: u32| b.mesh.positions.get(i as usize).map(|p| glam::Vec3::from(*p).as_dvec3());
        let boxes = b.mesh.face_boxes();
        for (fi, f) in b.face_refs.iter().enumerate() {
            if boxes.get(fi).is_none_or(|&at| misses(at)) || r.is_some_and(|r| r != f) {
                continue;
            }
            let Some(idx) = b.mesh.face_ranges.get(fi).and_then(|&(first, n)| b.mesh.indices.get(first as usize..(first + n) as usize)) else { continue };
            for t in idx.as_chunks::<3>().0 {
                if let (Some(a), Some(b), Some(c)) = (p(t[0]), p(t[1]), p(t[2]))
                    && let Some(depth) = hit(a, b, c)
                {
                    found(f, depth);
                }
            }
        }
    }
}
