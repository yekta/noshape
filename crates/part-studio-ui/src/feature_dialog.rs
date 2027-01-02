//! Generic feature dialog rendered from a feature's parameter schema.
//!
//! Behaves like Onshape's feature dialogs: fields appear/disappear live from
//! visibility predicates, flip arrows sit at the end of the previous row,
//! the focused selection field receives viewport picks, Enter accepts,
//! Shift+Enter accepts and repeats, Esc cancels.

use crate::theme::with_alpha;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use crate::os_menu::OsContextMenuExt as _;
use gpui_kit::*;
use noshape_model::display::FeatureStatus;
use noshape_model::features::FeatureType;
use noshape_model::features::solid::keeps_whole_sketches;
use noshape_model::params::{Hints, ParamKind, ParamSpec, ParamValue, ParamValues, QueryFilter, fill_defaults};
use noshape_model::partstudio::{ConnectorOrigin, Feature};
use noshape_model::reference::{FeatureId, Reference};
use noshape_units::UnitPrefs;
use std::collections::HashMap;
use std::sync::Arc;

mod ui_state;
pub use ui_state::field_focus;

/// How wide the strip is that a drag of the dialog's edge takes hold of.
const DIALOG_GRIP: Pixels = px(3.);

#[derive(Clone, Debug)]
pub enum DialogEvent {
    /// The chip of a mate connector made inside the feature asks for its own editor (live 1851: "Click to edit").
    EditSubFeature(noshape_model::reference::FeatureId),
    /// A broken chip's Edit healthy moment (live 1993 (b)): the history's last moment where this selection held.
    EditHealthyMoment(Reference),
    /// The draft changed; regenerate the preview.
    Changed,
    Accept { repeat: bool },
    Cancel,
    /// A selection field gained focus (viewport picks go there).
    QueryFocused,
    /// The pointer is over a selection chip (Onshape highlights the entity).
    HoverRef(Option<Reference>),
    /// Preview slider: 0 = the model before the feature, 1 = after.
    PreviewOpacity(f32),
    /// Configure this parameter (configure mode click, right-click Configure).
    ConfigureParam(String),
    /// Right-click › Unconfigure.
    UnconfigureParam(String),
    /// The field's "Create selection" side button was clicked.
    CreateSelection(String),
    /// A reference parameter's "Import…": add the file as a tab and pick it.
    ImportReference { param: String, file: std::path::PathBuf },
    /// A reference panel's Create version…: this document (`None`) or another one.
    CreateVersion(Option<std::path::PathBuf>),
    /// Tab past the last control (`forward`) or Shift+Tab before the first
    /// one: the focus leaves the dialog (live: to the navbar / to <body>).
    LeaveFocus { forward: bool },
    /// Tab while the keyboard is on the page, not in the dialog (a press in the graphics, Esc out of a field): it
    /// walks the page's controls, not the dialog's (live ev1213-extrude-face-picked-tab-twice s9).
    TabFromPage,
    /// The "Create variable" popup's ✓ (live part-studio/153): a Variable
    /// feature (or, `configuration`, a configuration variable) named `name`.
    CreateVariable(NewVariable),
}

/// What the "Create variable" popup's ✓ creates.
#[derive(Clone, Debug)]
pub struct NewVariable {
    pub name: String,
    /// Feature: LENGTH, ANGLE, NUMBER, ANY; configuration: LENGTH, ANGLE,
    /// INTEGER, REAL, TEXT.
    pub kind: &'static str,
    pub value: String,
    pub description: String,
    /// A configuration variable instead of a Variable feature.
    pub configuration: bool,
    /// A configuration variable's (minimum, maximum).
    pub range: Option<(String, String)>,
}

/// The "Create variable" popup of a numeric field (live
/// dom/dialog-create-variable-popup.txt).
struct CreateVar {
    path: String,
    /// The name typed in the field (`#initial`), replaced by the final one.
    initial: String,
    configuration: bool,
    /// Feature tab: LENGTH, ANGLE, NUMBER, ANY.
    kind: usize,
    /// Configuration tab: LENGTH, ANGLE, INTEGER, REAL, TEXT.
    config_kind: usize,
    name: Entity<InputState>,
    /// Value (Feature) / Default (Configuration).
    value: Entity<InputState>,
    description: Entity<InputState>,
    min: Entity<InputState>,
    max: Entity<InputState>,
    /// Value's, Minimum's and Maximum's text as last taken over.
    applied: [String; 3],
    /// The field's applied text when the popup opened: what Esc in the field returns to after the popup closes.
    before: Option<String>,
    _typed: [gpui_kit::Subscription; 3],
}

/// Value's, Minimum's and Maximum's keys in the autofill list.
const CREATE_VAR_FIELDS: [&str; 3] = ["create-variable/value", "create-variable/minimum", "create-variable/maximum"];

const CREATE_VAR_KINDS: [(&str, &str); 4] = [("LENGTH", "Length"), ("ANGLE", "Angle"), ("NUMBER", "Number"), ("ANY", "Any")];
const CREATE_CONFIG_KINDS: [(&str, &str); 5] = [("LENGTH", "Length"), ("ANGLE", "Angle"), ("INTEGER", "Integer"), ("REAL", "Real"), ("TEXT", "Text")];

impl CreateVar {
    /// The name's error (bundle: `^[a-zA-Z_][a-zA-Z_0-9]*$`, no empty name).
    fn name_error(&self, cx: &App) -> Option<&'static str> {
        let n = self.name.read(cx).value().to_string();
        let n = n.trim().trim_start_matches('#');
        (!noshape_model::variable_table::is_identifier(n)).then_some("Variable name must be a letter followed by a string of letters or numbers.")
    }

    /// Quantity fields that don't evaluate (Value / Default, Minimum,
    /// Maximum): the bundle's quantity parameter errors, which disable save.
    fn value_errors(&self, units: &noshape_units::UnitPrefs, vars: &dyn noshape_units::VariableScope, cx: &App) -> [bool; 3] {
        let Some(dim) = self.dim() else { return [false; 3] };
        let bad = |st: &Entity<InputState>| noshape_units::evaluate_as(&st.read(cx).value(), dim, units, vars).is_err();
        if self.configuration { [bad(&self.value), bad(&self.min), bad(&self.max)] } else { [bad(&self.value), false, false] }
    }

    /// The quantity fields' dimension (none for Any and Text).
    fn dim(&self) -> Option<noshape_units::Dim> {
        let kind = if self.configuration { CREATE_CONFIG_KINDS[self.config_kind].0 } else { CREATE_VAR_KINDS[self.kind].0 };
        match kind {
            "LENGTH" => Some(noshape_units::Dim::LENGTH),
            "ANGLE" => Some(noshape_units::Dim::ANGLE),
            "NUMBER" | "INTEGER" | "REAL" => Some(noshape_units::Dim::UNITLESS),
            _ => None,
        }
    }

    /// What a quantity field shows unfocused instead of its text: its value in the document units, when that reads
    /// otherwise (live2 ev1214-session-variables s154: Value "#t * 4" reads "25.4 mm" once Depth is clicked under it).
    fn converted(&self, st: &Entity<InputState>, units: &noshape_units::UnitPrefs, vars: &dyn noshape_units::VariableScope, window: &Window, cx: &App) -> Option<String> {
        let st = st.read(cx);
        if st.focus_handle(cx).is_focused(window) {
            return None;
        }
        let text = st.value();
        let q = noshape_units::evaluate_as(&text, self.dim()?, units, vars).ok()?;
        let c = noshape_units::format_quantity(q, units).replace('°', " deg");
        (c.replace(' ', "") != text.trim().replace(' ', "")).then_some(c)
    }

    /// A configuration variable's range error and the fields it marks
    /// (default, minimum, maximum) (bundle `validateRange`; shared with the
    /// Configurations panel's "Variable input" dialog).
    fn range_error(&self, units: &noshape_units::UnitPrefs, cx: &App) -> Option<(&'static str, [bool; 3])> {
        if !self.configuration {
            return None;
        }
        let dim = match CREATE_CONFIG_KINDS[self.config_kind].0 {
            "LENGTH" => noshape_units::Dim::LENGTH,
            "ANGLE" => noshape_units::Dim::ANGLE,
            "TEXT" => return None,
            _ => noshape_units::Dim::UNITLESS,
        };
        let t = [&self.value, &self.min, &self.max].map(|st| st.read(cx).value().to_string());
        crate::input_dialog::range_error(Some(dim), [t[0].as_str(), t[1].as_str(), t[2].as_str()], units)
    }
}

pub type RefLabeler = Arc<dyn Fn(&Reference) -> String + Send + Sync>;

/// A Part Studio that can be used as a Derived source, with its parts.
#[derive(Clone, Debug)]
pub struct DerivedSource {
    pub tab: String,
    pub parts: Vec<(noshape_model::BodyId, String)>,
}

/// Live's title tooltip reason for a value of the wrong type ("#d = 0 mm
/// [Variable] did not regenerate properly: A parameter value is not valid.").
const VALUE_NOT_VALID: &str = "A parameter value is not valid.";
const VARIABLE_NOT_FOUND: &str = "Variable not found, is suppressed, or has not been set.";

pub struct FeatureDialog {
    pub feature: Feature,
    pub ty: &'static FeatureType,
    units: UnitPrefs,
    inputs: HashMap<String, Entity<InputState>>,
    /// The field [`Self::focus_field_selected`] focused, its focus event not yet handled.
    focused_selected: Option<String>,
    pub active_query: Option<String>,
    /// The query field the Create variable popup left inactive: its picks stay the selection (live
    /// var45-create-from-field s9: the face still selected, no field active).
    idle_query: Option<String>,
    /// The selection field under the pointer.
    hovered_query: Option<String>,
    /// The selection fields active so far, since the dialog opened.
    activated: std::collections::HashSet<String>,
    /// The filled field a click made active: its features' rows are drawn selected (`clicked_rows`). `true`: also once
    /// the pointer leaves it, the field having been active before.
    clicked_query: Option<(String, bool)>,
    /// The field a removal (a chip's ×, an entity toggled off) left without its auto-advance: refilled to its limit
    /// it keeps the focus until the user leaves it and clicks back in (live behaviours "psui (2026-10-31,
    /// PRIORITY) selection-field auto-advance", rule 6).
    pub advance_disarmed: Option<String>,
    /// Selection fields that held picks when the dialog opened (a reopened feature's): one toggled off in the graphics
    /// and refilled advances (live tg166-tag-reedit s42, bs208-reedit-swap s23).
    filled_at_open: std::collections::HashSet<String>,
    /// The title as an edit box (Shift+N in a sketch, live shortcuts-sk-1118): Enter or leaving it names the feature.
    title_edit: Option<(Entity<InputState>, Subscription)>,
    /// The field the open Create selection dialog fills (white with a blue
    /// border while it is open, live part-studio/395).
    pub cs_target: Option<String>,
    /// Each field's "Create selection" button where it was last drawn (window coordinates): the panel opens 64 px
    /// under its top (live 3096).
    pub cs_buttons: std::rc::Rc<std::cell::RefCell<HashMap<String, Bounds<Pixels>>>>,
    subs: Vec<Subscription>,
    parse_errors: HashMap<String, String>,
    /// A number field typed into but not yet passed on to the preview (it
    /// waits for the field's commit, `flush_typed`).
    typed_pending: bool,
    pub status: Option<(FeatureStatus, String)>,
    /// Parameters the regeneration error points at (Onshape paints those
    /// fields pink with the message as their tooltip).
    pub faulty: Vec<String>,
    /// The error refused the inputs before any operation ran: no entry drawn failing (live L19).
    pub invalid_input: bool,
    /// The inputs the error blames (the feature state's `error_refs`): their entries drawn red.
    pub blamed: Vec<Reference>,
    labeler: RefLabeler,
    collapsed_groups: std::collections::HashSet<String>,
    /// Where live's layout is in the parameter list, unrounded (see
    /// `live_h`); reset on each render.
    live_y: std::cell::Cell<f32>,
    /// Focus handles of the controls Tab reaches besides the text fields
    /// (checkboxes, tolerance buttons, help), by control key.
    tab_stops: HashMap<String, FocusHandle>,
    /// Tolerance options shown (`<param>__tolerance` keys); Onshape
    /// collapses them until the row's chevron is clicked.
    tol_open: std::collections::HashSet<String>,
    focus: FocusHandle,
    /// Sources offered by the Derived feature's Part Studio picker.
    pub derived_sources: Vec<DerivedSource>,
    /// Tabs reference parameters can pick (file tabs, Part Studios).
    pub ref_sources: Vec<crate::fs_reference::RefSource>,
    /// The open "Select …" panel of a reference parameter.
    pub ref_picker: Option<crate::fs_reference::RefPicker>,
    /// Its "Import…" was clicked (handled at the next render, which has a window).
    pub ref_import: Option<noshape_model::params::ReferenceKind>,
    /// The document name its "Current document" tab shows.
    pub ref_document_name: String,
    /// Pictures of Part Studios and parts in that panel (`tab`, `tab#part`).
    pub ref_thumbs: HashMap<String, Arc<RenderImage>>,
    /// This document's file (its versions) and the Part Studio being edited
    /// (not offered as a reference).
    pub ref_document_path: Option<std::path::PathBuf>,
    pub ref_except: String,
    /// Renders the panel's Part Studio pictures.
    pub ref_gpu: Option<crate::gpu::Gpu>,
    /// Preview the end of the history instead of rolling to this feature.
    pub show_final: bool,
    /// Resolved external source: key, label, parts, newer version.
    ext_info: Option<ExtInfo>,
    ext_task: Option<Task<()>>,
    /// Parameters the user changed in this session (automatic choices such
    /// as Extrude's Add/Remove direction leave them alone).
    pub user_set: std::collections::HashSet<String>,
    /// A std button (`Hints::BUTTON`) just clicked: the editing logic's
    /// `clickedButton`, taken by the next run.
    pub clicked_button: Option<String>,
    /// Variables visible to the feature (evaluated value hints and wheel
    /// nudging of expressions).
    pub variables: std::collections::BTreeMap<String, noshape_units::Quantity>,
    /// "Final" is offered only when later features exist (Onshape hides it
    /// for new features and for the last feature).
    pub final_available: bool,
    /// Help text shown under the title ("?").
    show_help: bool,
    /// Preview slider (before/after blend).
    preview: f32,
    /// Track bounds of the preview slider (last paint), for dragging.
    preview_track: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    /// Where the title was grabbed when dragging the dialog.
    drag_grab: Arc<parking_lot::Mutex<Point<Pixels>>>,
    /// Whether a reference is missing (its feature was deleted/suppressed, or it didn't resolve: [`Self::unresolved`]).
    pub missing: Arc<dyn Fn(&Reference) -> bool + Send + Sync>,
    /// Missing references whose feature is still there (the last regeneration couldn't resolve them): their chips read
    /// "Missing " and their label (live workflow 33: "Missing Edge of Extrude 1").
    pub unresolved: Vec<Reference>,
    /// References made by a feature after this one (it was moved above its input).
    pub later: Arc<dyn Fn(&Reference) -> bool + Send + Sync>,
    /// A feature's place in the feature list (a field of features lists them in that order).
    pub feature_order: Arc<dyn Fn(FeatureId) -> Option<usize> + Send + Sync>,
    /// The regions a sketch's list row picks (not those inside a hole): a field holding all of them shows one "Faces
    /// of Sketch 1" row.
    pub sketch_row_regions: Arc<dyn Fn(FeatureId) -> Vec<Reference> + Send + Sync>,
    /// A sketch's vertices as a point field takes them (all of them picked
    /// show as one "Vertices of Sketch 2" row, live Hole).
    pub sketch_vertices: Arc<dyn Fn(FeatureId) -> Vec<Reference> + Send + Sync>,
    /// Sketches whose vertices were picked as a whole (their list row; or
    /// all of them in a reopened feature): only these show as one
    /// "Vertices of Sketch N" row. Points clicked one by one keep a
    /// "Vertex of Sketch N" chip each (live qa5 P1-8).
    pub grouped_sketches: std::collections::HashSet<FeatureId>,
    /// Sketches whose list rows filled the field (or all of whose regions a reopened feature holds): only their regions
    /// show as one "Faces of Sketch 1" row, even when there is one region (live EXTRUDE-SKETCH-ROW-CHIP: the row stands
    /// for the whole sketch); regions clicked one by one keep a "Face of Sketch 1" chip each.
    pub whole_sketches: std::collections::HashSet<FeatureId>,
    /// Those of them stored as the sketch itself: picked in this dialog, or stored so before. (An older version's stay the
    /// regions it stored.)
    pub kept_whole: std::collections::HashSet<FeatureId>,
    /// Open `#` variable autofill list of a numeric field.
    completion: Option<crate::var_complete::VarCompletion>,
    /// The dialog takes the keyboard at its next render (see `set_value`).
    focus_dialog_pending: bool,
    /// An entry's selection field to make active once the editing logic shows it (`activate_entry_query`).
    entry_query_pending: Option<(&'static str, usize)>,
    /// Enter applied typed text: a dialog undo step even when the value is unchanged (live external-thread-new-edit-
    /// reedit, move-face-tool: "5" over "5 mm" turns Undo on).
    pub applied_typed: bool,
    /// Each number field's stored value when typing into it began, till its commit: its text typed again keeps it (its
    /// evaluation too) and applies no undo step (live2 ev1212-*-retyped-same: count 3 over 3, "25 mm" over "25 mm"; "25"
    /// over "25 mm" is one).
    typed_over: HashMap<String, ParamValue>,
    /// The field Esc just reverted: the blur that follows commits no retyped value (live vs418-angle-in-length-field s26).
    escape_reverted: Option<String>,
    /// When Enter last applied typed text: an Enter in the same instant is dropped (live2 feature-dialogs-1119: two
    /// Enters at once apply the value and leave the dialog open; from a 150 ms gap the second commits).
    enter_applied_at: Option<std::time::Instant>,
    /// The empty selection field the last edit brought up and activated: (it, the field active before, the control
    /// edited, whether the keyboard was outside). The editing logic filling it in undoes that (`set_value_logic`).
    auto_activated: Option<(String, Option<String>, String, bool)>,
    /// A select takes the keyboard back at the next render.
    focus_select_pending: Option<String>,
    /// Nothing keeps the keyboard at the next draw (a Hole type picked).
    blur_pending: bool,
    /// A pick filled the active field and moved on: the next field takes the keyboard at the next render (Onshape's
    /// autoAdvanceToNextControl focuses it; live ui-parity draft-on-side-face).
    focus_active_pending: bool,
    /// A pick filled the Sketch plane field, which let go: its list gives the keyboard back to the dialog at the next
    /// render, or keeping it would make it active again (live sh419-edit-plane-top-face s11: focus none).
    plane_let_go: bool,
    /// The field whose "Select mate connectors" button is on: its picks make mate connectors inside the feature
    /// (Onshape's subFeatures; live 1851).
    pub mc_mode: Option<String>,
    /// The keyboard left the dialog: a press in the graphics area, or Esc out of a field (live: the page has the
    /// keyboard then, the selection field stays active; `ui_focus`). A press in the dialog or a field's focus
    /// brings it back.
    pub keyboard_left: bool,
    /// The Sketch dialog's plane field reads focused: clicked, or emptied by an undo; never just opened (live
    /// ce438-sketch-plane-repick s1/s30, ud365-undo-in-sketch-after-ok-feature s11/s30). A pick ends it.
    pub plane_shows_focus: bool,
    /// Tab or Shift+Tab took the keyboard out of the dialog (live dialogs-1118: Esc then does nothing until a click
    /// on the graphics or the dialog).
    pub tabbed_out: bool,
    /// Tab went past the page's last button: the next Tab comes to the dialog's first control (live
    /// ev1214-hole-tab-walk-after-point-pick s49, after the browser's own controls).
    pub page_walked: bool,
    /// The field Enter just applied: the input's change event for the last typed key can arrive after the commit
    /// rewrote the text ("15" → "15 mm") and must not open a list for it.
    just_applied: Option<String>,
    /// The last press in the dialog came while a field held typed text not yet applied: a click on ✓ then only
    /// applies it (live ui-parity extrude-ok-button: the dialog stays open, a second ✓ closes it).
    press_applies_typed: bool,
    /// The change just made is no undo step (`take_no_undo_step`).
    no_undo_step: bool,
    /// The text an autofill insertion left in a field: its change event opens no list.
    quiet_text: Option<String>,
    /// The value an edited feature opens with the keyboard in (INITIAL_FOCUS_ON_EDIT on a number or text).
    edit_focus: Option<&'static str>,
    /// Open "Create variable" popup.
    create_var: Option<CreateVar>,
    /// A field outside the dialog that opened the Create variable popup (the
    /// sketch's dimension box): path, input, value kind.
    external_field: Option<(String, Entity<InputState>, Option<noshape_model::params::NumKind>)>,
    /// Field text when it was focused or last applied with Enter: Enter
    /// applies a changed value and Esc reverts it before they accept or
    /// cancel the dialog (Onshape).
    baselines: HashMap<String, String>,
    /// Edited by the user, or regenerated without an error once (live
    /// `isDirty`): ✓ stays disabled until then.
    dirty: bool,
    /// Each number field's last text that evaluated as its type: the title
    /// shows it while the field holds a value of the wrong type, and a
    /// second Enter puts it back (live ui-var/03, 09). An array entry's by its path.
    valid_texts: HashMap<String, String>,
    /// Each number field's last valid text a regeneration didn't blame: Esc in the field while its applied value is in
    /// error puts it back and keeps the dialog open (live rh439-rib-thickness-zero, -helix-pitch-zero: "2.5 mm").
    good_texts: HashMap<String, String>,
    /// Width after the user dragged the right edge (Onshape dialogs resize).
    pub width: Option<Pixels>,
    /// Selection lists in reorder mode (their "DONE" showing), by path.
    reordering: std::collections::HashSet<String>,
    /// `COLLAPSE_ARRAY_ITEMS` entries opened with their › ("array.index").
    open_items: std::collections::HashSet<String>,
    /// A box array's items folded by their ▾ (live 1722: "Point 0 (click to collapse)").
    closed_items: std::collections::HashSet<String>,
    /// A feature-list click is adding: the field's pick limit doesn't replace (live tg110-frame-face s10).
    list_pick: bool,
    /// While a pick is dragged in reorder mode: list path, the row it would
    /// land next to, after it.
    pick_drop: Option<(String, usize, bool)>,
    /// "Configure features" mode: clicking a parameter configures it; the
    /// header has only ✕ and an "Unsuppressed" checkbox ends the list
    /// (live psb 10-21 g).
    pub configure_mode: bool,
    /// An in-feature mate connector's own editor beside its feature's dialog (live 1851): only ✕, not renamed.
    pub nested: bool,
    /// A feature opened in a version (live ver46-version-keep-editing-view s43): its values and checkboxes disabled,
    /// no selection field active.
    pub read_only: bool,
    /// An edited Variable's name when the dialog opened, and its "Update all references" box (shown once the name
    /// changes, ticked; live skasm variables-1125 (1)).
    pub var_rename: Option<(String, bool)>,
    /// This feature's configured parameters (`__suppressed` included): a
    /// dotted amber outline and the tooltip "Configured" (live psb 10-21 g).
    pub configured: std::collections::HashSet<String>,
    /// The studio has a list or checkbox configuration input: parameters
    /// get Configure / Unconfigure on right-click.
    pub configurable_inputs: bool,
    /// Rows the owner adds under the parameters and a footer element left
    /// of `?` (the Sketch dialog's display options and diagnostics button).
    pub extra: Option<DialogExtra>,
    /// Onshape selects (End type, Hole type…) by field key, and what picking
    /// an item does (refreshed on every render).
    selects: HashMap<String, Entity<crate::os_select::OsSelect>>,
    select_actions: HashMap<String, SelectAction>,
    /// Values the model computed for read-only parameters (by path).
    computed: HashMap<String, String>,
    /// The unlabelled value boxes' paths in the order the last render built them (their script names `field:#n`).
    unlabelled_boxes: Vec<String>,
    /// The array items' value boxes (label, path) in the order the last render built them (their script order).
    item_boxes: Vec<(&'static str, String)>,
    /// The initial-focus text field got the keyboard once.
    initial_focus_done: bool,
}

type SelectAction = std::rc::Rc<dyn Fn(&mut FeatureDialog, SharedString, &mut Context<FeatureDialog>)>;

/// See [`FeatureDialog::extra`].
pub type DialogExtra = Arc<dyn Fn(&mut Window, &mut Context<FeatureDialog>) -> (Vec<AnyElement>, Option<AnyElement>)>;

/// One parameter row as `render_param` draws it: its spec, value path, the dialog's values, the spec drawn beside
/// it, the icon buttons after it and the array item it sits in.
struct ParamRow<'a> {
    s: &'static ParamSpec,
    path: &'a str,
    values: &'a ParamValues,
    companion: Option<&'static ParamSpec>,
    trailing: &'a [&'static ParamSpec],
    prefix: Option<(&'static str, usize)>,
}

#[derive(Clone)]
struct ExtInfo {
    key: String,
    parts: Vec<(noshape_model::BodyId, String)>,
    newer: Option<crate::derived::VersionChoice>,
}

impl EventEmitter<DialogEvent> for FeatureDialog {}

impl Focusable for FeatureDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// A dialog field writes a plain angle "3 deg", as a committed one (live ui-parity draft-on-side-face: the default
/// Draft angle focused reads "3 deg"); expressions stay as written.
fn dialog_angle_text(text: &str) -> String {
    match text.trim().strip_suffix('°').map(str::trim) {
        Some(num) if num.parse::<f64>().is_ok() => format!("{num} deg"),
        _ => text.to_string(),
    }
}

/// Path helpers: top-level params use their id; array items use "array.i.param".
/// An array entry's number field: its path, applied text, spec and place.
struct EntryNumber {
    path: String,
    applied: String,
    spec: noshape_model::params::NumSpec,
    arr: &'static str,
    k: usize,
    id: &'static str,
}

fn item_path(array: &str, i: usize, id: &str) -> String {
    format!("{array}.{i}.{id}")
}

impl FeatureDialog {
    /// Names chips anew (the model before the feature has arrived).
    pub fn set_labeler(&mut self, labeler: RefLabeler, cx: &mut Context<Self>) {
        self.labeler = labeler;
        cx.notify();
    }

    /// Shift+N in a sketch: the title becomes an edit box with the name selected (live shortcuts-sk-1118).
    pub fn start_title_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let st = cx.new(|cx| InputState::new(window, cx).default_value(self.feature.name.clone()));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let v = st.read(cx).value().trim().to_string();
                if !v.is_empty() && v != this.feature.name {
                    this.feature.rename(&v);
                }
                // Enter leaves the keyboard with the dialog (its keys and the sketch's still work).
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    window.focus(&this.focus, cx);
                }
                this.title_edit = None;
                cx.notify();
            }
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.title_edit = Some((st, sub));
        cx.notify();
    }

    pub fn title_editing(&self) -> bool {
        self.title_edit.is_some()
    }

    pub fn new(feature: Feature, units: UnitPrefs, labeler: RefLabeler, cx: &mut Context<Self>) -> Self {
        let ty = feature.feature_type().expect("registered feature type");
        let mut feature = feature;
        fill_defaults(&ty.params, &mut feature.params, &units);
        let filled_at_open = ty.params.iter().filter(|s| matches!(s.kind, ParamKind::Query { .. }) && !feature.params.query(s.id).is_empty()).map(|s| s.id.to_string()).collect();
        // Live (dialogs/fillet-01): a group that is on by default starts folded
        // ("› ☑ Allow edge overflow").
        let collapsed_groups = ty
            .params
            .iter()
            .filter(|s| s.hints.has(Hints::GROUP_HEADER) && !s.hints.has(Hints::GROUP_LABEL) && !s.hints.has(Hints::GROUP_OPEN) && matches!(s.kind, ParamKind::Bool { default: true }) && feature.params.bool(s.id))
            .map(|s| s.id.to_string())
            .collect();
        let mut d = Self {
            feature,
            ty,
            units,
            inputs: HashMap::new(),
            focused_selected: None,
            selects: HashMap::new(),
            select_actions: HashMap::new(),
            computed: HashMap::new(),
            unlabelled_boxes: Vec::new(),
            item_boxes: Vec::new(),
            initial_focus_done: false,
            baselines: HashMap::new(),
            dirty: false,
            valid_texts: HashMap::new(),
            good_texts: HashMap::new(),
            width: None,
            reordering: std::collections::HashSet::new(),
            open_items: std::collections::HashSet::new(),
            closed_items: std::collections::HashSet::new(),
            list_pick: false,
            pick_drop: None,
            configure_mode: false,
            nested: false,
            read_only: false,
            var_rename: None,
            configured: Default::default(),
            configurable_inputs: false,
            active_query: None,
            idle_query: None,
            hovered_query: None,
            activated: Default::default(),
            clicked_query: None,
            advance_disarmed: None,
            filled_at_open,
            title_edit: None,
            cs_target: None,
            cs_buttons: Default::default(),
            subs: Vec::new(),
            parse_errors: HashMap::new(),
            typed_pending: false,
            status: None,
            faulty: Vec::new(),
            invalid_input: false,
            blamed: Vec::new(),
            labeler,
            collapsed_groups,
            live_y: Default::default(),
            tab_stops: HashMap::new(),
            tol_open: Default::default(),
            focus: cx.focus_handle(),
            derived_sources: Vec::new(),
            ref_sources: Vec::new(),
            ref_picker: None,
            ref_import: None,
            ref_document_name: String::new(),
            ref_thumbs: HashMap::new(),
            ref_document_path: None,
            ref_except: String::new(),
            ref_gpu: None,
            show_final: false,
            ext_info: None,
            ext_task: None,
            user_set: Default::default(),
            clicked_button: None,
            variables: Default::default(),
            final_available: true,
            show_help: false,
            preview: PREVIEW_REST,
            preview_track: Default::default(),
            drag_grab: Default::default(),
            missing: Arc::new(|_| false),
            unresolved: Vec::new(),
            later: Arc::new(|_| false),
            feature_order: Arc::new(|_| None),
            sketch_row_regions: Arc::new(|_| Vec::new()),
            sketch_vertices: Arc::new(|_| Vec::new()),
            grouped_sketches: Default::default(),
            whole_sketches: Default::default(),
            kept_whole: Default::default(),
            completion: None,
            just_applied: None,
            press_applies_typed: false,
            no_undo_step: false,
            quiet_text: None,
            edit_focus: None,
            focus_dialog_pending: false,
            entry_query_pending: None,
            applied_typed: false,
            typed_over: HashMap::new(),
            escape_reverted: None,
            enter_applied_at: None,
            auto_activated: None,
            focus_select_pending: None,
            blur_pending: false,
            focus_active_pending: false,
            plane_let_go: false,
            mc_mode: None,
            keyboard_left: false,
            plane_shows_focus: false,
            tabbed_out: false,
            page_walked: false,
            create_var: None,
            external_field: None,
            extra: None,
        };
        // A collapsing box's items open folded (live ec67-override s17: Edit curve reopened, its override folded).
        for s in d.ty.params.iter().filter(|s| s.hints.has(Hints::COLLAPSE_ARRAY_ITEMS) && !s.hints.has(Hints::DRIVEN_QUERY) && !s.hints.has(Hints::ALLOW_ARRAY_FOCUS)) {
            d.closed_items.extend((0..d.feature.params.array(s.id).len()).map(|k| format!("{}.{k}", s.id)));
        }
        d.active_query = d.opening_query();
        // A sketch opened on its plane lets the filled plane field go
        // (defocusFilledSketchPlaneQLV, live sketch/21: editing Sketch 1 the
        // field is white and sketch curves pre-highlight).
        if d.feature.type_id == "sketch" && d.active_query.as_deref().is_some_and(|q| !d.feature.params.query(q).is_empty()) {
            d.active_query = None;
        }
        d
    }

    /// First visible query parameter (initial selection focus).
    pub fn first_visible_query(&self) -> Option<String> {
        self.ty
            .params
            .iter()
            .filter(|s| s.is_visible(&self.feature.params))
            // Selection-driven arrays pick too (Loft's Profiles, live loft-01).
            .find(|s| matches!(s.kind, ParamKind::Query { .. }) || s.hints.has(Hints::DRIVEN_QUERY) || s.hints.has(Hints::ALLOW_ARRAY_FOCUS))
            .map(|s| s.id.to_string())
    }

    /// The field a dialog opens with: [`Self::first_visible_query`], else, with none shown, an array whose entries pick
    /// (live cut-list-new-edit-reedit: Select all frames on, reopened, the Overrides array has the keyboard; ticking it
    /// in the open dialog leaves the keyboard on the checkbox).
    fn opening_query(&self) -> Option<String> {
        // A shown array of picks marked INITIAL_FOCUS comes first (live ec67-override s17: Edit curve reopened with its
        // control points on, Control point indices).
        let marked = self.ty.params.iter().find(|s| s.hints.has(Hints::INITIAL_FOCUS) && s.hints.has(Hints::ALLOW_ARRAY_FOCUS) && s.is_visible(&self.feature.params));
        marked.map(|s| s.id.to_string()).or_else(|| self.first_visible_query()).or_else(|| {
            self.ty
                .params
                .iter()
                .filter(|s| s.is_visible(&self.feature.params))
                .find(|s| matches!(&s.kind, ParamKind::Array { item, .. } if item.iter().any(|i| matches!(i.kind, ParamKind::Query { .. }))))
                .map(|s| s.id.to_string())
        })
    }

    /// A new feature whose first selection field is a single pick the
    /// preselection already filled lets that field go, as a pick does (live
    /// sketch/01: Top selected, then Sketch — "Top plane" in an inactive
    /// field).
    pub fn release_prefilled_single_pick(&mut self) {
        let Some(id) = self.active_query.clone() else { return };
        // Onshape (`autoAdvanceToNextControl(e, true)` on opening): a first field the preselection filled to its
        // limit, whatever the limit, passes the focus on.
        let limit = self.ty.params.iter().find(|s| s.id == id).and_then(|s| match s.kind {
            ParamKind::Query { max_picks, .. } => max_picks,
            _ => None,
        });
        if limit.is_some_and(|n| self.feature.params.query(&id).len() >= n) {
            self.advance_query_focus(&id);
        }
    }

    /// Editing an existing feature: the first visible selection field marked
    /// INITIAL_FOCUS_ON_EDIT is the active one (uihint.gen.fs), else the
    /// first visible one as for a new feature.
    pub fn focus_for_edit(&mut self) {
        if self.feature.type_id == "assignVariable" {
            self.var_rename = Some((self.feature.params.text("name").to_string(), true));
        }
        let Some(s) = self.ty.params.iter().find(|s| s.is_visible(&self.feature.params) && s.hints.has(Hints::INITIAL_FOCUS_ON_EDIT)) else { return };
        match s.kind {
            ParamKind::Query { .. } => self.active_query = Some(s.id.to_string()),
            // A value marked so takes the keyboard, its text selected (live ui-parity variable-edit-focus: Value).
            ParamKind::Num(_) | ParamKind::Text { .. } => {
                self.edit_focus = Some(s.id);
                self.initial_focus_done = true;
            }
            _ => {}
        }
    }

    /// Onshape: when an edit hides the active selection field (Part pattern
    /// switched to Feature pattern, say), the first visible one becomes active
    /// so picks keep going somewhere.
    fn refocus_hidden_query(&mut self) {
        let Some(path) = self.active_query.as_deref() else { return };
        if path.contains('.') {
            return;
        }
        if !self.ty.params.iter().any(|s| s.id == path && s.is_visible(&self.feature.params)) {
            self.active_query = self.first_visible_query();
        }
    }

    pub fn active_filter(&self) -> Option<(String, QueryFilter, Option<usize>)> {
        let path = self.active_query.clone().filter(|_| !self.read_only)?;
        let spec = self.spec_for_path(&path)?;
        // With its mate connector button on, a field takes what a mate connector's origin takes.
        let mc = if self.mc_mode.as_deref() == Some(path.as_str()) { QueryFilter(QueryFilter::ANY_EDGE.0 | QueryFilter::POINT_LIKE.0 | QueryFilter::ANY_FACE.0) } else { QueryFilter(0) };
        match &spec.kind {
            ParamKind::Query { filter, max_picks } => Some((path, QueryFilter(filter.0 | mc.0), *max_picks)),
            // A driven array picks what its items' first query takes.
            ParamKind::Array { item, .. } if spec.hints.has(Hints::DRIVEN_QUERY) => item.iter().find_map(|i| match i.kind {
                ParamKind::Query { filter, .. } => Some((path.clone(), filter, None)),
                _ => None,
            }),
            _ => None,
        }
    }

    fn spec_for_path(&self, path: &str) -> Option<&'static ParamSpec> {
        let parts: Vec<&str> = path.split('.').collect();
        match parts.as_slice() {
            [id] => self.ty.params.iter().find(|s| s.id == *id),
            [arr, _, id] => {
                let a = self.ty.params.iter().find(|s| s.id == *arr)?;
                match &a.kind {
                    ParamKind::Array { item, .. } => item.iter().find(|s| s.id == *id),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn values_for_path_mut(&mut self, path: &str) -> Option<(&mut ParamValues, String)> {
        let parts: Vec<&str> = path.split('.').collect();
        match parts.as_slice() {
            [id] => Some((&mut self.feature.params, id.to_string())),
            [arr, i, id] => {
                let i: usize = i.parse().ok()?;
                match self.feature.params.0.get_mut(*arr) {
                    Some(ParamValue::Array(items)) => items.get_mut(i).map(|v| (v, id.to_string())),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub(crate) fn get_value(&self, path: &str) -> Option<&ParamValue> {
        let parts: Vec<&str> = path.split('.').collect();
        match parts.as_slice() {
            [id] => self.feature.params.get(id),
            [arr, i, id] => {
                let i: usize = i.parse().ok()?;
                match self.feature.params.get(arr) {
                    Some(ParamValue::Array(items)) => items.get(i).and_then(|v| v.get(id)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub fn set_value(&mut self, path: &str, v: ParamValue, cx: &mut Context<Self>) {
        // A click on the tab already selected sets nothing: the heuristics may still change it (live sw405-thin-mid).
        if !(matches!(v, ParamValue::Enum(_)) && self.get_value(path) == Some(&v)) {
            self.user_set.insert(path.to_string());
        }
        // Live (behaviours "psui (2026-10-27, P1) DIALOG-OK-STATE" rule 2): any edit makes the dialog dirty, a tab
        // click or a ticked box too (LOFT-PROFILES-PINK: ✓ stayed pale).
        self.dirty = true;
        let shown = self.visible_selection_fields();
        let active = self.active_query.clone();
        let left = self.keyboard_left;
        let item_shown = self.item_selection_fields(path);
        self.set_value_auto(path, v, cx);
        self.focus_new_empty_field(&shown);
        // Likewise in an array item: Fill's Continuity set to Tangency brings up its empty Adjacent faces, active and
        // focused (live fb55-fill-tangent s16); not while another entry's empty one is active (live fb55-fill-curvature
        // s13: the second edge's Curvature leaves the first's Adjacent faces active, the dropdown keeps the keyboard).
        let array = path.split_once('.').map(|(a, _)| format!("{a}."));
        let entry_waits = active.as_deref().is_some_and(|a| array.as_deref().is_some_and(|p| a.starts_with(p)) && self.selection_empty(a));
        if self.active_query == active
            && !entry_waits
            && let Some(next) = self.item_selection_fields(path).into_iter().find(|p| !item_shown.contains(p) && self.selection_empty(p))
        {
            self.active_query = Some(next);
        }
        self.auto_activated = self.active_query.clone().filter(|q| active.as_ref() != Some(q) && !shown.contains(&q.as_str())).map(|q| (q, active.clone(), path.to_string(), left));
        // A selection field the edit brought up and activated takes the keyboard from whatever control was clicked (live's
        // runtime since 11-21, retaken 11-27: Second direction › Direction, Variable fillet › Vertices, Feature pattern ›
        // Features to pattern, Feature mirror › Features to mirror; older takes kept it on a checkbox or a select).
        let before_gone = active.as_deref().is_none_or(|a| !self.visible_selection_fields().contains(&a));
        let tab = self.spec_for_path(path).is_some_and(|s| matches!(s.kind, ParamKind::Enum { .. }) && s.hints.has(Hints::HORIZONTAL_ENUM) && s.id != "bodyType");
        // From a tab, a field the edit swapped for its same-named twin isn't one it brought up; the keyboard stays off it.
        // From a dropdown or the Solid / Surface / Thin row the twin takes it (live delete-part-ignore-composite: Entities
        // to delete focused; loft-surface-edges-ok: Surface trades Profiles for the wire profiles' Profiles, focused).
        let label = |q: &Option<String>| q.as_deref().and_then(|q| self.spec_for_path(q)).map(|s| s.label);
        let twin = tab && active.is_some() && label(&active) == label(&self.active_query);
        // (A field shown before takes it too when the active one went away: live routing-curve-multiple-csv, CSV file
        // hides Vertices and Curve reference gets the keyboard.)
        // A folded group's field takes the activation, not the keyboard: Fillet's Width -> Radius brings up the empty
        // Edges to keep under "› ☑ Allow edge overflow", so no field reads active and the dropdown keeps the keyboard;
        // Radius -> Width hides it again and Entities to fillet takes both (live fv51-focus-g, -h s17 / s20).
        let folded = self.active_query.as_deref().is_some_and(|q| self.folded_away(q));
        if !twin && !folded && self.active_query != active && self.active_query.as_ref().is_some_and(|q| !shown.contains(&q.as_str()) || before_gone) {
            self.focus_dialog_pending = true;
            // (A tab that brings the field up doesn't leave the keyboard outside: live extrude-surface-tab.)
            self.keyboard_left = false;
        }
    }

    /// The selection fields (and selection-driven arrays) shown now, in
    /// dialog order.
    fn visible_selection_fields(&self) -> Vec<&'static str> {
        let params = &self.feature.params;
        self.ty
            .params
            .iter()
            .filter(|s| s.is_visible(params) && !s.hints.has(Hints::ALWAYS_HIDDEN))
            .filter(|s| matches!(s.kind, ParamKind::Query { .. }) || s.hints.has(Hints::DRIVEN_QUERY) || s.hints.has(Hints::ALLOW_ARRAY_FOCUS))
            .map(|s| s.id)
            .collect()
    }

    /// A field in a folded group (Fillet's Edges to keep under "› ☑ Allow edge overflow"): it is the one hidden with
    /// the folded headers off. It can be the active field, unseen, but isn't drawn to take the keyboard.
    fn folded_away(&self, id: &str) -> bool {
        if self.collapsed_groups.is_empty() {
            return false;
        }
        let mut off = self.feature.params.clone();
        for h in &self.collapsed_groups {
            off.set(h, ParamValue::Bool(false));
        }
        self.ty.params.iter().any(|s| s.id == id && !s.is_visible(&off))
    }

    /// The visible selection fields of the array item holding `path` ("edges.0.continuity"), as paths; none outside one.
    fn item_selection_fields(&self, path: &str) -> Vec<String> {
        let [arr, index, _] = path.split('.').collect::<Vec<_>>()[..] else { return Vec::new() };
        let Some(ParamKind::Array { item, .. }) = self.ty.params.iter().find(|s| s.id == arr).map(|s| &s.kind) else { return Vec::new() };
        let Some(vals) = index.parse::<usize>().ok().and_then(|i| self.feature.params.array(arr).get(i)) else { return Vec::new() };
        item_slice(item).iter().filter(|s| s.is_visible(vals) && !s.hints.has(Hints::ALWAYS_HIDDEN) && matches!(s.kind, ParamKind::Query { .. })).map(|s| format!("{arr}.{index}.{}", s.id)).collect()
    }

    /// The active field just took over from one the edit hid (`refocus_hidden_query`): it stays, filled or not (live
    /// tg219-switch-purpose s14: Tag back on Form, Part to add active with Part 1 in it).
    fn took_over_hidden(active: &str, shown_before: &[&'static str]) -> bool {
        !active.contains('.') && !shown_before.contains(&active)
    }

    pub(crate) fn selection_empty(&self, path: &str) -> bool {
        match self.get_value(path) {
            Some(ParamValue::Array(items)) => items.is_empty(),
            Some(ParamValue::Query(q)) => q.is_empty(),
            _ => true,
        }
    }

    /// Onshape (updateParameterVisibility / setNewQLVFocus): after an edit,
    /// the first newly shown selection field that is empty becomes the
    /// active one (ticking Extrude's Direction: live dialogs/extrude-23),
    /// unless the active field is itself empty or in error.
    fn focus_new_empty_field(&mut self, shown_before: &[&'static str]) {
        // FOCUS_ON_VISIBLE (live p1audit loft-guides / -path / -connections):
        // such a field takes the focus even from an empty active one.
        let eager = self.visible_selection_fields().into_iter().find(|id| !shown_before.contains(id) && self.ty.params.iter().any(|s| s.id == *id && s.hints.has(Hints::FOCUS_ON_VISIBLE)));
        if let Some(id) = eager {
            self.active_query = Some(id.to_string());
            return;
        }
        // An array focused (Cut list's Overrides) isn't a selection to fill: the new field takes over (live
        // cl69-reedit-pick s15: Select all frames unticked, Frames active); one picks fill is (Loft's Profiles keep it
        // when Add shows Merge scope: live loft-add-remove-intersect-tabs s3).
        let keep = self
            .active_query
            .as_deref()
            .filter(|a| self.spec_for_path(a).is_none_or(|s| !matches!(s.kind, ParamKind::Array { .. }) || s.hints.has(Hints::DRIVEN_QUERY)))
            .is_some_and(|a| self.selection_empty(a) || self.field_error(a).is_some() || Self::took_over_hidden(a, shown_before));
        if keep {
            return;
        }
        if let Some(id) = self.visible_selection_fields().into_iter().find(|id| !shown_before.contains(id) && self.selection_empty(id)) {
            self.active_query = Some(id.to_string());
        }
    }

    /// Set a value on the user's behalf (automatic defaults): the field is
    /// not marked as user-set.
    pub fn set_value_auto(&mut self, path: &str, v: ParamValue, cx: &mut Context<Self>) {
        if self.spec_for_path(path).is_some_and(|s| self.disabled(s)) {
            return;
        }
        if let Some((vals, id)) = self.values_for_path_mut(path) {
            vals.set(&id, v);
        }
        self.refocus_hidden_query();
        // Hole: switching units or style shows another Standard (each Units tab keeps its own last pick, live
        // hole-remembers-last); copy its values (the client's lookup table, also with std's holeEditLogic:
        // HOLE-SIZE-NO-DIAMETER).
        if self.feature.type_id == "hole" && matches!(path, "unitsSystem" | "styleV2") && noshape_model::features::hole_tables::sync_hole_standard(&mut self.feature.params) {
            self.inputs.clear();
        }
        cx.emit(DialogEvent::Changed);
        cx.notify();
    }

    /// [`Self::set_value_auto`] for a value an editing logic sets: a number
    /// field shows it too (its input is made again from the value; the Tab's
    /// Subtraction offset kept "0 mm" after std set 0.02 mm).
    pub fn set_value_logic(&mut self, path: &str, v: ParamValue, cx: &mut Context<Self>) {
        // Live (move-face-translate): a field the edit brought up that the logic fills isn't a new empty field: the
        // active one stays, the keyboard on the control edited.
        if let ParamValue::Query(q) = &v
            && !q.is_empty()
            && self.selection_empty(path)
            && let Some((_, before, control, left)) = self.auto_activated.take_if(|a| a.0 == path)
        {
            self.active_query = before;
            self.keyboard_left = left;
            if !std::mem::take(&mut self.focus_dialog_pending) {
                self.focus_select_pending = Some(control);
            }
        }
        if matches!(v, ParamValue::Expr(_)) {
            self.remake_input(path);
        }
        // An array the logic rewrote: its items' number fields it changed show
        // the new values (Routing curve's new point copies the active one).
        if let ParamValue::Array(items) = &v {
            let old = self.feature.params.array(path).to_vec();
            for (k, it) in items.iter().enumerate() {
                for (field, val) in it.0.iter() {
                    if matches!(val, ParamValue::Expr(_)) && old.get(k).and_then(|o| o.get(field)) != Some(val) {
                        self.remake_input(&format!("{path}.{k}.{field}"));
                    }
                }
            }
        }
        self.set_value_auto(path, v, cx);
    }

    /// The field at `path` is made again from its value: what was typed in the old one is over.
    fn remake_input(&mut self, path: &str) {
        self.inputs.remove(path);
        self.baselines.remove(path);
        self.typed_over.remove(path);
    }

    /// The text a field's input shows (a manipulator's drag tells typing from its own writes).
    pub fn shown_text(&self, path: &str, cx: &App) -> Option<String> {
        self.inputs.get(path).map(|st| st.read(cx).value().to_string())
    }

    /// Set a numeric field from outside (manipulator drag): updates the value
    /// and the visible input text.
    pub fn set_expr_text(&mut self, path: &str, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(st) = self.inputs.get(path).cloned() {
            st.update(cx, |s, cx| s.set_value(text.to_string(), window, cx));
            // Applied, not typed: the preview takes it (qa FEEL-EXTRUDE-DRAG-PREVIEW: a dragged arrow's value stayed
            // behind the field's last applied one).
            self.baselines.insert(path.to_string(), text.to_string());
        }
        self.parse_errors.remove(path);
        self.set_value(path, ParamValue::Expr(noshape_units::ExprValue::new(text)), cx);
    }

    /// A Text param drawn as a Select … panel's field (Derived's Part Studio, Form's, Frame's profile), not an input.
    pub(crate) fn picker_text(&self, id: &str) -> bool {
        matches!((self.ty.id, id), ("importDerived", "partStudio") | ("sheetMetalFormed", "formPartStudio") | ("frame", "profileSketch"))
    }

    /// A dialog without selection fields starts typing in its first text or
    /// number field (Onshape: the Variable dialog opens with Name focused).
    pub fn focus_first_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(id) = self.edit_focus.take() {
            let text = match self.feature.params.get(id) {
                Some(ParamValue::Expr(e)) => e.text.clone(),
                Some(ParamValue::Text(t)) => t.clone(),
                _ => String::new(),
            };
            let st = self.ensure_input(id, &text, window, cx);
            st.update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
            return true;
        }
        // An edited feature's INITIAL_FOCUS_ON_EDIT field (`focus_for_edit`)
        // takes the focus instead of the first list.
        if let Some(id) = self.active_query.clone()
            && self.ty.params.iter().any(|s| s.id == id && s.hints.has(Hints::INITIAL_FOCUS_ON_EDIT))
        {
            let h = self.tab_stop(&format!("q:{id}"), cx);
            window.focus(&h, cx);
            return true;
        }
        // An array of picks it opened active (`opening_query`) stays the active field, the first list not focused
        // (live ec67-override s17: Edit curve reopened on Control point indices, Curves inactive).
        if let Some(id) = self.active_query.as_deref()
            && self.ty.params.iter().any(|s| s.id == id && matches!(s.kind, ParamKind::Array { .. }) && s.hints.has(Hints::INITIAL_FOCUS))
        {
            return false;
        }
        let params = &self.feature.params;
        let mut first: Option<(&'static str, String)> = None;
        for s in self.ty.params.iter().filter(|s| s.is_visible(params) && !s.hints.has(Hints::ALWAYS_HIDDEN)) {
            match &s.kind {
                // Live (psb 10-19 h): a dialog opens with the focus on its
                // first selection list.
                ParamKind::Query { max_picks, .. } if first.is_none() => {
                    // A single pick the preselection filled has let go
                    // (`release_prefilled_single_pick`): it doesn't take the
                    // focus back, which would make it active again (live
                    // sketch/01: no field active).
                    if *max_picks == Some(1) && !params.query(s.id).is_empty() && self.active_query.as_deref() != Some(s.id) {
                        return false;
                    }
                    let h = self.tab_stop(&format!("q:{}", s.id), cx);
                    window.focus(&h, cx);
                    return true;
                }
                // A value above the first list takes the keyboard (live rc68-polyline: a Polyline's Bend radius on re-edit).
                ParamKind::Query { .. } => break,
                // A selection-driven array first keeps the focus as the active field (live constrained-surface-tool:
                // Vertices, not Tolerance).
                ParamKind::Array { .. } if first.is_none() && (s.hints.has(Hints::DRIVEN_QUERY) || s.hints.has(Hints::ALLOW_ARRAY_FOCUS)) => return false,
                // A Select … panel's field first: the dialog keeps the keyboard, an Esc cancels it (live
                // docs-import-feel-1118: Derived's panel opens on a click, not with the dialog).
                ParamKind::Text { .. } if first.is_none() && self.picker_text(s.id) => break,
                ParamKind::Text { .. } if first.is_none() => first = Some((s.id, params.text(s.id).to_string())),
                ParamKind::Num(_) if first.is_none() => first = Some((s.id, params.expr(s.id).map(|e| e.text.clone()).unwrap_or_default())),
                _ => {}
            }
        }
        let Some((id, text)) = first else { return false };
        let st = self.ensure_input(id, &text, window, cx);
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        true
    }

    /// Focus a field with its text selected (after a manipulator drag, as
    /// Onshape does).
    pub fn focus_field_selected(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(st) = self.inputs.get(path).cloned() {
            self.focused_selected = Some(path.to_string());
            st.update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
            cx.notify();
        }
    }

    /// Whether the field has the keyboard with less than its whole text selected: typed into (live2
    /// hm1220-manip-ext-typeheld: "7" typed while the arrow is held, the caret after it).
    pub fn field_typed_into(&self, path: &str, window: &Window, cx: &App) -> bool {
        self.inputs.get(path).is_some_and(|st| {
            let s = st.read(cx);
            s.focus_handle(cx).is_focused(window) && s.selected_range().len() < s.value().len()
        })
    }

    /// Add a picked reference to the active selection field. Returns false if
    /// no field is active.
    pub fn add_pick(&mut self, r: Reference, cx: &mut Context<Self>) -> bool {
        self.add_picks([r], cx)
    }

    /// The active field's features in the feature list's `order` (live mi54-feature-fillet s36: Fillet 1, then Extrude 1
    /// clicked, reads Extrude 1, Fillet 1).
    /// [`Self::add_picks`] from a feature-list click: a feature field takes it beside its pick, whatever its limit (live
    /// tg110-frame-face s10: Tag's Sketch profile, "Extrude 1" from a face, then Sketch 1's row: "Sketch 1", "Extrude 1").
    pub fn add_list_picks(&mut self, refs: impl IntoIterator<Item = Reference>, cx: &mut Context<Self>) -> bool {
        self.list_pick = true;
        let added = self.add_picks(refs, cx);
        self.list_pick = false;
        added
    }

    pub fn sort_active_features(&mut self, order: &[FeatureId]) {
        let Some((path, _, _)) = self.active_filter() else { return };
        let Some((vals, id)) = self.values_for_path_mut(&path) else { return };
        let Some(ParamValue::Query(q)) = vals.0.get_mut(&id) else { return };
        let at: Option<Vec<usize>> = q.iter().map(|r| match r {
            Reference::Feature(f) | Reference::Sketch(f) => Some(order.iter().position(|o| o == f).unwrap_or(usize::MAX)),
            _ => None,
        }).collect();
        let Some(at) = at else { return };
        let mut keyed: Vec<(usize, Reference)> = at.into_iter().zip(q.drain(..)).collect();
        keyed.sort_by_key(|(k, _)| *k);
        q.extend(keyed.into_iter().map(|(_, r)| r));
    }

    /// Whether the active field takes mate connector inference points: a Mate connector's Origin entity, or a
    /// field with its mate connector button on.
    pub fn takes_inference(&self) -> bool {
        let Some((path, filter, _)) = self.active_filter() else { return false };
        self.mc_mode.as_deref() == Some(path.as_str()) || filter == QueryFilter::MATE_CONNECTOR || (self.feature.type_id == "mateConnector" && path == "originQuery")
    }

    /// A hovered inference point picked into the active field ([`Self::takes_inference`]): a new in-feature mate
    /// connector there, or the Mate connector's origin (the same entity again with another point moves it there).
    pub fn pick_connector(&mut self, origin: ConnectorOrigin, cx: &mut Context<Self>) -> bool {
        let Some((path, filter, _)) = self.active_filter() else { return false };
        // A field taking only mate connectors makes one in the feature at the point (live tg216-form-mc s16: Tag's Form
        // origin mate connector, the block's corner clicked, reads "Mate connector").
        if self.mc_mode.as_deref() == Some(path.as_str()) || filter == QueryFilter::MATE_CONNECTOR {
            let Some(sub) = Feature::in_feature_connector(&origin, &self.units) else { return false };
            let r = Reference::MateConnector { feature: sub.id, index: 0 };
            self.feature.sub_features.push(sub);
            return self.add_picks([r], cx);
        }
        if path != "originQuery" || self.feature.type_id != "mateConnector" || origin.is_in(&self.feature.params) {
            return self.add_pick(origin.entity, cx);
        }
        let same_entity = self.feature.params.query("originQuery") == std::slice::from_ref(&origin.entity);
        let mut params = self.feature.params.clone();
        origin.apply(&mut params);
        if !same_entity {
            // The entity goes in through the field (its limit, the focus moving on).
            params.set("originQuery", ParamValue::Query(self.feature.params.query("originQuery").to_vec()));
            self.feature.params = params;
            return self.add_pick(origin.entity, cx);
        }
        self.feature.params = params;
        self.user_set.insert(path);
        self.changed(cx);
        cx.notify();
        true
    }

    /// Picks into the active selection field as one edit (a box selection, a list row's entities): each toggles
    /// off when already there; a field at its pick limit drops its oldest entry for the new one (Onshape's
    /// `processItemAdd`: a full list loses its first item). Then, the field holding its maximum, the focus moves on
    /// to the next selection field (`autoAdvanceToNextControl` on the confirmed edit: any limit, not only 1).
    /// Returns false if no field is active.
    pub fn add_picks(&mut self, refs: impl IntoIterator<Item = Reference>, cx: &mut Context<Self>) -> bool {
        self.auto_activated = None;
        self.clicked_query = None;
        self.plane_shows_focus = false;
        let Some((path, filter, max)) = self.active_filter() else { return false };
        // The field's mate connector button on, or a field taking only mate connectors: each pick (a face, an edge, a
        // vertex, an inference point) becomes a mate connector made inside the feature, the field naming it (live 1851:
        // chip "Mate connector"; tg216-form-mc s16).
        let mc_mode = self.mc_mode.as_deref() == Some(path.as_str()) || filter == QueryFilter::MATE_CONNECTOR;
        let units = self.units;
        let mut made = Vec::new();
        let refs: Vec<Reference> = refs
            .into_iter()
            .map(|r| match (&r, mc_mode) {
                (Reference::MateConnector { .. }, _) | (_, false) => r,
                _ => match Feature::in_feature_connector(&ConnectorOrigin::plain(r.clone()), &units) {
                    Some(sub) => {
                        let mc = Reference::MateConnector { feature: sub.id, index: 0 };
                        made.push(sub);
                        mc
                    }
                    None => r,
                },
            })
            .collect();
        self.feature.sub_features.extend(made);
        self.user_set.insert(path.clone());
        if let Some(spec) = self.spec_for_path(&path)
            && let ParamKind::Array { item, .. } = &spec.kind
        {
            let mut added = false;
            let mut removed = false;
            // A sketch's row is one profile of all its regions (live lf360-sketch-row s6: Loft's "Faces of Sketch 2").
            let row = matches!(refs.first(), Some(Reference::SketchRegion { sketch, .. }) if self.whole_sketches.contains(sketch) && (self.sketch_row_regions)(*sketch) == refs);
            let groups: Vec<Vec<Reference>> = if row { vec![refs] } else { refs.into_iter().map(|r| vec![r]).collect() };
            for g in groups {
                match self.toggle_driven_item(spec.id, item_slice(item), spec.max_picks, g) {
                    true => added = true,
                    false => removed = true,
                }
            }
            // Filled to its "MaxNumberOfPicks" (bsurf.fs: 2), the next field takes the selection (live2 11-15:
            // Boundary surface's second U pick makes V profiles active).
            // A removal made in the graphics doesn't hold the refill back (live bs208-reedit-swap s23: a reopened
            // Boundary surface's U profile clicked off, then another clicked on: V profiles active).
            let now = self.feature.params.array(spec.id).len();
            if removed && !self.keyboard_left {
                self.advance_disarmed = Some(path.clone());
            }
            if added && spec.max_picks.is_some_and(|n| now >= n) && self.advance_disarmed.as_deref() != Some(path.as_str()) {
                let was = self.active_query.clone();
                self.advance_query_focus(&path);
                // The next field takes the keyboard too (live fb55-bnd-lines s6: V profiles focused after the click);
                // with no next field nothing is focused (live ahc68-bnd-v s12: V profiles filled).
                if self.active_query != was {
                    self.keyboard_left = false;
                }
            }
            self.changed(cx);
            cx.notify();
            return true;
        }
        let order = self.feature_order.clone();
        let list_pick = self.list_pick;
        let Some((vals, id)) = self.values_for_path_mut(&path) else { return false };
        let q = vals.query_mut(&id);
        let was_empty = q.is_empty();
        let mut added = false;
        let mut removed = false;
        for r in refs {
            if let Some(pos) = q.iter().position(|x| *x == r) {
                // Clicking a selected entity again toggles it off (Onshape behavior).
                q.remove(pos);
                removed = true;
            } else {
                if let Some(n) = max
                    && n > 0
                    && q.len() >= n
                    && !list_pick
                {
                    q.remove(0);
                }
                q.push(r);
                added = true;
            }
        }
        // Features picked into a field read in feature list order, whatever the click order (live mi54-feature-fillet
        // s36: Fillet 1 then Extrude 1 into Features to mirror lists Extrude 1, Fillet 1).
        if q.iter().all(|r| matches!(r, Reference::Feature(_))) {
            q.sort_by_key(|r| if let Reference::Feature(f) = r { order(*f).unwrap_or(usize::MAX) } else { usize::MAX });
        }
        let full = max.is_some_and(|n| q.len() >= n);
        let filled = was_empty && !q.is_empty();
        if removed && !self.filled_at_open.contains(&path) {
            self.advance_disarmed = Some(path.clone());
        }
        // An empty field blamed by the last regeneration isn't red once it has a pick: live clears it at the pick, before
        // its preview (revolve-add-tab, plane-line-angle, move-face-rotate); the next regeneration says again.
        if filled {
            self.faulty.retain(|f| *f != path);
        }
        if added && full && self.advance_disarmed.as_deref() != Some(path.as_str()) {
            self.advance_query_focus(&path);
            self.focus_active_pending = self.active_query.as_deref().is_some_and(|q| q != path) && self.feature.type_id != "sketch";
        }
        // A filled Sketch plane lets its field go after any pick (defocusFilledSketchPlaneQLV; live
        // sh419-edit-plane-top-face s11: a click in the graphics, the field no longer active).
        if self.feature.type_id == "sketch" && path == "sketchPlane" && full && added {
            self.active_query = None;
            self.plane_let_go = true;
        }
        self.changed(cx);
        cx.notify();
        true
    }

    /// The active field when it is an array taking the feature's toggle
    /// points (`ALLOW_ARRAY_FOCUS`: pattern "Instances to skip").
    pub fn toggle_points_field(&self) -> Option<&'static str> {
        let path = self.active_query.as_deref()?;
        self.ty.params.iter().find(|s| s.id == path && s.hints.has(Hints::ALLOW_ARRAY_FOCUS) && s.is_visible(&self.feature.params)).map(|s| s.id)
    }

    /// A toggle point clicked (linearPatternPointChange): the item for
    /// `index` goes away if there is one, else a new item takes it.
    pub fn toggle_instance(&mut self, index: (i64, i64), cx: &mut Context<Self>) {
        let Some(arr) = self.toggle_points_field() else { return };
        let Some(ParamKind::Array { item, .. }) = self.ty.params.iter().find(|s| s.id == arr).map(|s| &s.kind) else { return };
        let item_specs = item_slice(item);
        let two = item_specs.iter().any(|p| p.id == "index1");
        let int = |it: &ParamValues, id: &str| it.expr(id).and_then(|e| e.text.trim().parse::<i64>().ok());
        let mut v = ParamValues::default();
        fill_defaults(item_specs, &mut v, &self.units);
        let entry = self.feature.params.0.entry(arr.to_string()).or_insert_with(|| ParamValue::Array(vec![]));
        let ParamValue::Array(items) = entry else { return };
        let at = items.iter().position(|it| if two { int(it, "index1") == Some(index.0) && int(it, "index2") == Some(index.1) } else { int(it, "index") == Some(index.0) });
        match at {
            Some(k) => {
                items.remove(k);
            }
            None => {
                if two {
                    v.set("index1", ParamValue::Expr(noshape_units::ExprValue::new(index.0.to_string())));
                    v.set("index2", ParamValue::Expr(noshape_units::ExprValue::new(index.1.to_string())));
                } else {
                    v.set("index", ParamValue::Expr(noshape_units::ExprValue::new(index.0.to_string())));
                }
                items.push(v);
            }
        }
        self.inputs.retain(|p, _| !p.starts_with(&format!("{arr}.")));
        self.changed(cx);
        cx.notify();
    }

    /// A pick in a driven array ("Vertices"): the item holding `r` goes
    /// away, otherwise a new item takes it, its "match last item" values
    /// copied from the previous item (Onshape).
    /// A pick into a driven array: the entry holding it removed (false), else a new entry (true); a full array loses
    /// its first entry for it (live ahc68-bnd-below: the open second profile then shows first).
    fn toggle_driven_item(&mut self, arr: &'static str, item_specs: &'static [ParamSpec], max: Option<usize>, rs: Vec<Reference>) -> bool {
        let Some(q) = item_specs.iter().find(|p| matches!(p.kind, ParamKind::Query { .. })) else { return false };
        let mut v = ParamValues::default();
        fill_defaults(item_specs, &mut v, &self.units);
        let entry = self.feature.params.0.entry(arr.to_string()).or_insert_with(|| ParamValue::Array(vec![]));
        let ParamValue::Array(items) = entry else { return false };
        let held = items.iter().position(|it| rs.first().is_some_and(|r| it.query(q.id).contains(r)));
        let gone = held.or_else(|| max.filter(|n| *n > 0 && items.len() >= *n).map(|_| 0));
        if let Some(k) = gone {
            items.remove(k);
            self.inputs.retain(|p, _| !p.starts_with(&format!("{arr}.")));
            self.shift_items(arr, k);
        }
        if held.is_some() {
            return false;
        }
        let ParamValue::Array(items) = self.feature.params.0.entry(arr.to_string()).or_insert_with(|| ParamValue::Array(vec![])) else { return false };
        if let Some(last) = items.last() {
            for spec in item_specs.iter().filter(|p| p.hints.has(Hints::MATCH_LAST_ARRAY_ITEM)) {
                if let Some(val) = last.get(spec.id) {
                    v.set(spec.id, val.clone());
                }
            }
        }
        v.set(q.id, ParamValue::Query(rs));
        items.push(v);
        true
    }

    /// Entry `k` of `arr` removed: the open and closed marks of the entries after it move up with them.
    fn shift_items(&mut self, arr: &str, k: usize) {
        let prefix = format!("{arr}.");
        for set in [&mut self.open_items, &mut self.closed_items] {
            *set = set
                .drain()
                .filter_map(|key| match key.strip_prefix(&prefix).and_then(|i| i.parse::<usize>().ok()) {
                    Some(i) if i == k => None,
                    Some(i) if i > k => Some(format!("{prefix}{}", i - 1)),
                    _ => Some(key),
                })
                .collect();
        }
    }

    /// Set or clear the tolerance of a top-level quantity (`key` =
    /// `<param>__tolerance`).
    fn set_tolerance(&mut self, key: &str, t: Option<Tolerance>, cx: &mut Context<Self>) {
        match t {
            Some(t) => self.feature.params.set(key, ParamValue::Text(t.encode())),
            None => {
                self.feature.params.0.shift_remove(key);
            }
        }
        self.inputs.retain(|k, _| !k.starts_with(key));
        self.user_set.insert(key.to_string());
        self.changed(cx);
        cx.notify();
    }

    /// Tolerance options under a tolerant quantity (live,
    /// dom/dialog-hole-tolerance*.txt, dialogs/hole-31–35): 20 px in, past a
    /// tree line ending in a short tick, a 148 px column of 28 px rows: the
    /// precision select ("Workspace precision"), the tolerance type select,
    /// then the type's values; the Fit types add 22 px Standard / Fit type /
    /// Hole class / Shaft class rows (labels 11 px, right-aligned in 60 px).
    fn render_tolerance(&mut self, key: &str, t: Tolerance, diameter: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        // The stored options (value inputs write straight into the params).
        fn stored(this: &FeatureDialog, key: &str) -> Tolerance {
            Tolerance::parse(this.get_value(key)).unwrap_or_default()
        }
        let mut col = v_flex().w(noshape_ui::text_width(148.)).flex_none();
        // Precision, then type: 148 px selects with their name as tooltip.
        let k = key.to_string();
        let items = Tolerance::PRECISIONS.iter().map(|(_, l)| (SharedString::from(*l), SharedString::from(*l))).collect();
        let prec = self.os_select(&format!("{key}#precision"), items, Tolerance::precision_label(t.precision), move |this, id, cx| {
            let mut nt = stored(this, &k);
            nt.precision = Tolerance::PRECISIONS.iter().find(|(_, l)| *l == &*id).and_then(|(v, _)| *v);
            this.set_tolerance(&k, Some(nt), cx);
        }, cx);
        let k = key.to_string();
        let items = Tolerance::kinds(diameter).iter().map(|l| (SharedString::from(*l), SharedString::from(*l))).collect();
        let kind = self.os_select(&format!("{key}#type"), items, &t.kind, move |this, id, cx| {
            let mut nt = stored(this, &k);
            nt.kind = id.to_string();
            if nt.is_fit() {
                nt.fit = Some(nt.fit_spec());
            }
            this.set_tolerance(&k, Some(nt), cx);
        }, cx);
        for (name, sel) in [("Precision", prec), ("Tolerance type", kind)] {
            col = col.child(div().id(SharedString::from(format!("{key}-{name}"))).h(noshape_ui::md(28.)).tooltip(crate::ui::tooltip(name)).child(sel));
        }
        // Values of Symmetrical / Deviation / Limits.
        for (slot, label) in t.value_labels() {
            let text = if slot == 0 { t.upper.clone() } else { t.lower.clone() };
            let ik = format!("{key}.{slot}");
            let st = match self.inputs.get(&ik) {
                Some(st) => st.clone(),
                None => {
                    let st = cx.new(|cx| InputState::new(window, cx).default_value(text));
                    let k = key.to_string();
                    let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, _, cx| {
                        if matches!(ev, InputEvent::Change) {
                            let mut nt = stored(this, &k);
                            let v = st.read(cx).value().to_string();
                            if slot == 0 {
                                nt.upper = v;
                            } else {
                                nt.lower = v;
                            }
                            this.feature.params.set(&k, ParamValue::Text(nt.encode()));
                            this.changed(cx);
                        }
                    });
                    self.subs.push(sub);
                    self.inputs.insert(ik.clone(), st.clone());
                    st
                }
            };
            col = col.child(
                h_flex()
                    .h(noshape_ui::md(28.))
                    .child(div().px(noshape_ui::spaced(5.)).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(label))
                    .child(div().flex_1().min_w_0().child(Input::new(&st).text_size(noshape_ui::text_step(13.33)).xsmall().map(noshape_ui::kit_field))),
            );
        }
        // Fit: Standard ▸ Fit type ▸ Hole class ▸ Shaft class.
        if t.is_fit() {
            let spec = t.fit_spec();
            let levels: [(&'static [&'static str], Vec<&'static str>, &str); 4] = [
                (&["Standard"], noshape_model::fits::STANDARDS.to_vec(), spec.standard.as_str()),
                (&["Fit type"], noshape_model::fits::FIT_TYPES.to_vec(), spec.fit_type.as_str()),
                (&["Hole", "class"], noshape_model::fits::hole_classes(&spec.standard, &spec.fit_type), spec.hole.as_str()),
                (&["Shaft", "class"], noshape_model::fits::shaft_classes(&spec.standard, &spec.fit_type, &spec.hole), spec.shaft.as_str()),
            ];
            for (level, (lines, options, current)) in levels.into_iter().enumerate() {
                let k = key.to_string();
                let items = options.iter().map(|o| (SharedString::from(*o), SharedString::from(*o))).collect();
                let sel = self.os_select(&format!("{key}#fit{level}"), items, current, move |this, id, cx| {
                    let mut nt = stored(this, &k);
                    let mut f = nt.fit_spec();
                    match level {
                        0 => f.standard = id.to_string(),
                        1 => f.fit_type = id.to_string(),
                        2 => f.hole = id.to_string(),
                        _ => f.shaft = id.to_string(),
                    }
                    nt.fit = Some(f.normalized());
                    this.set_tolerance(&k, Some(nt), cx);
                }, cx);
                sel.update(cx, |s, _| s.set_height(22.));
                // Live: the label cell is 11 px #333 at 50 % (line height 9.9 px,
                // "Hole class" on two lines), the select ≈ 88 px.
                let label = v_flex()
                    .w(noshape_ui::text_width(60.))
                    .flex_none()
                    .h_full()
                    .px(noshape_ui::spaced(5.))
                    .pb(noshape_ui::spaced(2.))
                    .justify_center()
                    .items_end()
                    .text_size(noshape_ui::text_step(11.))
                    .line_height(noshape_ui::text_line(9.9))
                    .text_color(noshape_ui::role::text_primary())
                    .opacity(noshape_ui::muted(0.5))
                    .children(lines.iter().map(|l| div().child(*l)));
                col = col.child(h_flex().h(noshape_ui::md(22.)).child(label).child(div().flex_1().min_w_0().child(sel)));
            }
        }
        // Live: div.quantity-tolerance-indent.node-indent-line-end (20 px): a
        // 1 px line down the middle ending in a tick toward the options.
        let indent = div()
            .w(noshape_ui::length::slot_sm())
            .flex_none()
            .relative()
            .child(div().absolute().left(noshape_ui::spaced(10.)).top_0().bottom_0().w(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle()))
            .child(noshape_ui::group_tick(div().absolute().left(noshape_ui::spaced(10.)).bottom_0().w(noshape_ui::spaced(5.)).h(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())));
        h_flex().w_full().items_stretch().child(indent).child(col).into_any_element()
    }

    /// Move pick `from` to position `to` within a selection field.
    pub fn move_pick(&mut self, path: &str, from: usize, to: usize, cx: &mut Context<Self>) {
        let Some((vals, id)) = self.values_for_path_mut(path) else { return };
        let q = vals.query_mut(&id);
        if from >= q.len() || to >= q.len() || from == to {
            return;
        }
        let r = q.remove(from);
        q.insert(to, r);
        self.user_set.insert(path.to_string());
        self.changed(cx);
        cx.notify();
    }

    /// Move item `from` of array `arr` to position `to` (a driven-query
    /// array's picks, e.g. Loft profiles).
    fn move_array_item(&mut self, arr: &str, from: usize, to: usize, cx: &mut Context<Self>) {
        let Some(ParamValue::Array(items)) = self.feature.params.0.get_mut(arr) else { return };
        if from >= items.len() || to >= items.len() || from == to {
            return;
        }
        let it = items.remove(from);
        items.insert(to, it);
        self.user_set.insert(arr.to_string());
        self.changed(cx);
        cx.notify();
    }

    /// The selection list's "Reorder items" button (live behaviours.md
    /// "Selection-list reorder mode": 20 x 24 ↑↓ at the right of the caption,
    /// for lists that may be ordered with 2+ entries), "DONE" ("Done
    /// reordering") while the mode is on. Only DONE ends the mode.
    fn reorder_button(&self, path: &str, cx: &mut Context<Self>) -> AnyElement {
        let on = self.reordering.contains(path);
        let p = path.to_string();
        div()
            .id(SharedString::from(format!("reorder-{path}")))
            .absolute()
            .top_0()
            .right(noshape_ui::spaced(2.))
            .h(noshape_ui::item_height(24.))
            .w(noshape_ui::text_width(if on { 29. } else { 20. }))
            .map(|d| noshape_ui::beside_name(d, if on { 24. } else { 20. }))
            .flex()
            .items_center()
            .justify_center()
            .map(|d| {
                if on {
                    return noshape_ui::word_button(d.child(div().text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::border_control()).child("DONE")));
                }
                noshape_ui::line_icon(d, crate::ui::glyph("reorder-items-button", 16., noshape_ui::role::text_quiet()))
            })
            .cursor_pointer()
            .tooltip(crate::ui::tooltip(if on { "Done reordering" } else { "Reorder items" }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                if !this.reordering.remove(&p) {
                    this.reordering.insert(p.clone());
                }
                cx.notify();
            }))
            .into_any_element()
    }

    /// A row's ≡ grip in reorder mode (live: 20 x 20, `ns-resize`, in place
    /// of the ×; three 1 px lines 3 px apart).
    fn reorder_grip(&self, path: &str, index: usize, label: &str, array: bool) -> AnyElement {
        let line = || div().w(noshape_ui::length::glyph_xs()).h(noshape_ui::hairline()).bg(noshape_ui::role::text_mark());
        let drag = PickDrag { path: path.to_string(), index, label: SharedString::from(label.to_string()), array, offset: Point::default() };
        v_flex()
            .id(SharedString::from(format!("grip-{path}-{index}")))
            .size(noshape_ui::xs(20.))
            .flex_none()
            .items_center()
            .justify_center()
            .gap(noshape_ui::between(2.))
            .cursor(CursorStyle::ResizeUpDown)
            .child(line())
            .child(line())
            .child(line())
            .on_drag(drag, |d, offset, _, cx| {
                let mut d = d.clone();
                d.offset = offset;
                cx.new(|_| d)
            })
            .into_any_element()
    }

    /// A row of a list in reorder mode as a place to drop a dragged row: the
    /// drop line goes after it when the dragged row is above, else before.
    fn reorder_target(&self, row: Stateful<Div>, path: &str, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let line = self.pick_drop.as_ref().filter(|(p, i, _)| p == path && *i == index).map(|(_, _, after)| *after);
        let (p1, p2) = (path.to_string(), path.to_string());
        row.relative()
            .when_some(line, |d, after| d.child(crate::ui::drop_line(after, 0.)))
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<PickDrag>, _, cx| {
                if !e.bounds.contains(&e.event.position) {
                    return;
                }
                let d = e.drag(cx);
                let drop = (d.path == p1 && d.index != index).then(|| (p1.clone(), index, index > d.index));
                if this.pick_drop != drop {
                    this.pick_drop = drop;
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(move |this, d: &PickDrag, _, cx| {
                this.pick_drop = None;
                if d.path != p2 {
                    return;
                }
                if d.array {
                    this.move_array_item(&p2, d.index, index, cx);
                } else {
                    this.move_pick(&p2, d.index, index, cx);
                }
            }))
    }

    /// A chip's ×: its entries (`indices`, ascending) out of the field `path`, which becomes the active one, even
    /// with another active (live auto-advance rule 6); refilled to its limit, it advances again (live
    /// feat19-followup-1129: Revolve axis → Merge scope, One vertex → Last face). The caller notifies the change.
    pub fn remove_picks(&mut self, path: &str, indices: &[usize]) {
        if self.read_only {
            return;
        }
        self.user_set.insert(path.to_string());
        if let Some((vals, id)) = self.values_for_path_mut(path) {
            let q = vals.query_mut(&id);
            for i in indices.iter().rev() {
                if *i < q.len() {
                    q.remove(*i);
                }
            }
        }
        self.active_query = Some(path.to_string());
        self.clicked_query = None;
        if self.advance_disarmed.as_deref() == Some(path) {
            self.advance_disarmed = None;
        }
    }

    /// After an entry's ×: the selection field of the entry now at `k` (else the last) is the active field, the
    /// keyboard with the dialog. One the editing logic shows only once it has run (Cut list's Frames of the override
    /// now first: live cl100-delete-row s20) becomes active when it shows.
    fn activate_entry_query(&mut self, arr: &'static str, k: usize, item: &[ParamSpec], window: &mut Window, cx: &mut Context<Self>) {
        self.entry_query_pending = None;
        let n = self.feature.params.array(arr).len();
        if n == 0 {
            return;
        }
        let k = k.min(n - 1);
        let v = self.entry_values(arr, k);
        let Some(q) = item.iter().find(|p| matches!(p.kind, ParamKind::Query { .. }) && p.is_visible(&v)) else {
            self.entry_query_pending = Some((arr, k));
            return;
        };
        self.user_focus_query(&item_path(arr, k, q.id));
        self.keyboard_left = false;
        window.focus(&self.focus, cx);
        cx.emit(DialogEvent::QueryFocused);
        cx.notify();
    }

    /// The user made `path` the active field (a click, Tab): coming to it from another field re-arms a disarmed
    /// field's auto-advance (live rule 6: ×, click elsewhere, click back, pick ⇒ advances).
    /// A selection field clicked in a test: active, its list focused.
    #[cfg(test)]
    pub fn click_query(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.user_focus_query(path);
        let h = self.tab_stop(&format!("q:{path}"), cx);
        window.focus(&h, cx);
    }

    pub fn user_focus_query(&mut self, path: &str) {
        self.entry_query_pending = None;
        if self.active_query.as_deref() != Some(path) {
            self.advance_disarmed = None;
            self.activated.extend(self.active_query.take());
            let again = !self.activated.insert(path.to_string());
            self.clicked_query = (self.hovered_query.as_deref() == Some(path)).then(|| (path.to_string(), again));
        }
        self.active_query = Some(path.to_string());
    }

    /// Whether the active field's features have their rows drawn selected: the field was clicked while it held them (live
    /// filled-field-row-1223: until the pointer leaves it, the first time the field is active; from then on until another
    /// field is, or a pick).
    pub fn clicked_rows(&self) -> bool {
        self.clicked_query.as_ref().is_some_and(|(p, _)| self.active_query.as_ref() == Some(p))
    }

    fn query_hovered(&mut self, path: &str, over: bool, cx: &mut Context<Self>) {
        if over {
            self.hovered_query = Some(path.to_string());
            return;
        }
        if self.hovered_query.as_deref() == Some(path) {
            self.hovered_query = None;
        }
        if self.clicked_query.as_ref().is_some_and(|(p, again)| p == path && !again) {
            self.clicked_query = None;
            cx.emit(DialogEvent::QueryFocused);
            cx.notify();
        }
    }

    fn advance_query_focus(&mut self, from: &str) {
        self.activated.insert(from.to_string());
        // Onshape (getNextFocusableParameter): the next visible selection
        // field, selection-driven array or ALLOW_ARRAY_FOCUS array, filled or
        // not, other fields skipped (live qa4 r5 s7: Extrude direction picked
        // → Merge scope "Part 1" active).
        let focusable = |s: &ParamSpec| matches!(s.kind, ParamKind::Query { .. }) || s.hints.has(Hints::DRIVEN_QUERY) || s.hints.has(Hints::ALLOW_ARRAY_FOCUS);
        // A field of an array item: the item's own next selection field (an
        // item's parameters are a list of their own).
        if let [arr, index, id] = from.split('.').collect::<Vec<_>>().as_slice() {
            let next = self.ty.params.iter().find(|s| s.id == *arr).and_then(|a| match &a.kind {
                ParamKind::Array { item, .. } => {
                    let item_vals = self.feature.params.array(arr).get(index.parse::<usize>().ok()?)?;
                    item.iter().filter(|s| s.is_visible(item_vals) && !s.hints.has(Hints::ALWAYS_HIDDEN)).skip_while(|s| s.id != *id).skip(1).find(|s| focusable(s)).map(|s| format!("{arr}.{index}.{}", s.id))
                }
                _ => None,
            });
            if let Some(next) = next {
                self.active_query = Some(next);
            }
            return;
        }
        let params = &self.feature.params;
        let next = self
            .ty
            .params
            .iter()
            .filter(|s| s.is_visible(params) && !s.hints.has(Hints::ALWAYS_HIDDEN))
            .skip_while(|s| s.id != from)
            .skip(1)
            .find(|s| focusable(s));
        match next {
            Some(s) => self.active_query = Some(s.id.to_string()),
            // Sketch lets its filled plane field go (defocusFilledSketchPlaneQLV;
            // live sketch/01: "Top plane" picked, the field no longer active).
            None if self.feature.type_id == "sketch" => self.active_query = None,
            // Elsewhere the focus stays where it is.
            None => {}
        }
    }

    /// A picked list's row: its template's text, else its pick; "No selections" without one (live errors-1123 loft
    /// guides-empty).
    fn entry_label(&self, arr: &ParamSpec, specs: &[ParamSpec], item: &ParamValues, index: usize) -> String {
        let label = match arr.item_template {
            Some(t) => self.item_label(t, item, specs, arr.id, index),
            None => specs
                .iter()
                .find_map(|p| match p.kind {
                    ParamKind::Query { filter, .. } => Some(self.picks_label(item, p.id, filter)),
                    _ => None,
                })
                .unwrap_or_default(),
        };
        if label.is_empty() { "No selections".to_string() } else { label }
    }

    /// An item's picks in its row's title: the pick's name, "2 selections" for more (live ahc68-bnd-u).
    /// A pick's chip text: the Origin is a vertex of the Origin feature in a dialog (live cs105-front-face s10).
    pub(crate) fn chip_name(&self, r: &Reference) -> String {
        match r {
            Reference::Origin => "Vertex of Origin".to_string(),
            r => (self.labeler)(r),
        }
    }

    fn picks_label(&self, item: &ParamValues, query: &str, filter: QueryFilter) -> String {
        match item.query(query) {
            [] => String::new(),
            // A whole sketch in a curve field, as its chip (live bs101-sketches s7: "[None] Edges of Sketch 2").
            [r @ Reference::Sketch(_)] if filter.intersects(QueryFilter::SKETCH_EDGE) && !filter.intersects(QueryFilter::SKETCH) => format!("Edges of {}", (self.labeler)(r)),
            // A sketch's row (live lf360-sketch-row s6: Loft's profile "Faces of Sketch 2", one region or more).
            picks @ [Reference::SketchRegion { sketch, .. }, ..] if self.whole_sketches.contains(sketch) && (self.sketch_row_regions)(*sketch) == picks => {
                format!("Faces of {}", (self.labeler)(&Reference::Sketch(*sketch)))
            }
            [r] => self.chip_name(r),
            picks => format!("{} selections", picks.len()),
        }
    }

    /// An array item's label from its template (FeatureScript "Item label
    /// template"): `#param` = the item's value of that parameter (a pick's
    /// name, an option's label, a value as typed), `#index` = its position.
    /// `arr`: the array's id; an empty text field reads the value the model
    /// computed for it (`{arr}.{index}.{param}`, Query variable's row label).
    fn item_label(&self, template: &str, item: &ParamValues, specs: &[ParamSpec], arr: &str, index: usize) -> String {
        let mut out = String::new();
        let mut rest = template;
        while let Some(at) = rest.find('#') {
            out.push_str(&rest[..at]);
            let tail = &rest[at + 1..];
            let end = tail.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(tail.len());
            let name = &tail[..end];
            let value = match (name, specs.iter().find(|p| p.id == name)) {
                ("index", None) => (index + 1).to_string(),
                // A hidden `index` std keeps at the row's 0-based position
                // (Routing curve's "Point 0").
                ("index", Some(spec)) if spec.hints.has(Hints::ALWAYS_HIDDEN) => index.to_string(),
                (_, Some(spec)) => match (&spec.kind, item.get(name)) {
                    // Nothing picked reads "No selections" (live fv51-variable-point-on-edge "[3 mm] No selections").
                    (ParamKind::Query { filter, .. }, _) => Some(self.picks_label(item, name, *filter)).filter(|l| !l.is_empty()).unwrap_or_else(|| "No selections".into()),
                    (ParamKind::Enum { options, default }, _) => options.iter().find(|(id, _)| item.is(name, id)).or_else(|| options.iter().find(|(id, _)| id == default)).map(|(_, l)| l.to_string()).unwrap_or_default(),
                    // The applied value too (live fv51-variable-point-on-edge s26: "[3 mm]" while 6 is typed, "[6 mm]" on Enter).
                    (_, Some(ParamValue::Expr(e))) => self.applied_text(&format!("{arr}.{index}.{name}"), &e.text),
                    // Nothing typed reads "?" (live cl100-empty-column "? = ?", tg110-pcb-plated "[?] Face of …").
                    // The applied text, not the one being typed (live cl100-col-frame s23: "? = ?" until Tab).
                    (ParamKind::Text { .. }, v) => match v.map(|v| match v { ParamValue::Text(t) => self.applied_text(&format!("{arr}.{index}.{name}"), t), _ => String::new() }) {
                        Some(t) if !t.is_empty() => t,
                        _ => self.computed.get(&format!("{arr}.{index}.{name}")).filter(|c| !c.is_empty()).cloned().unwrap_or_else(|| "?".into()),
                    },
                    (_, Some(ParamValue::Bool(b))) => b.to_string(),
                    _ => String::new(),
                },
                _ => format!("#{name}"),
            };
            out.push_str(&value);
            rest = &tail[end..];
        }
        out.push_str(rest);
        out.trim().to_string()
    }

    /// Show the model's values of read-only parameters.
    pub fn set_computed(&mut self, computed: HashMap<String, String>, cx: &mut Context<Self>) {
        if self.computed != computed {
            self.computed = computed;
            cx.notify();
        }
    }

    /// The Onshape select for `key` showing `items` with `current` chosen;
    /// `action` runs when an item is picked.
    fn os_select(&mut self, key: &str, items: Vec<(SharedString, SharedString)>, current: &str, action: impl Fn(&mut Self, SharedString, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> Entity<crate::os_select::OsSelect> {
        self.select_actions.insert(key.to_string(), std::rc::Rc::new(action));
        let sel = match self.selects.get(key) {
            Some(s) => s.clone(),
            None => {
                // Selects are Tab stops (live psb 10-19 h: the End type focusser).
                let s = cx.new(|cx| {
                    let mut s = crate::os_select::OsSelect::new(SharedString::from(format!("sel-{key}")));
                    s.focus_handle(cx);
                    s
                });
                let k = key.to_string();
                let sub = cx.subscribe(&s, move |this, _, ev: &crate::os_select::OsSelectEvent, cx| {
                    let crate::os_select::OsSelectEvent::Picked(id) = ev;
                    if let Some(f) = this.select_actions.get(&k).cloned() {
                        f(this, id.clone(), cx);
                    }
                });
                self.subs.push(sub);
                self.selects.insert(key.to_string(), s.clone());
                s
            }
        };
        let current = current.to_string();
        // The options as the feature specs have them in the UI language.
        let items = items.into_iter().map(|(id, l)| (id, SharedString::from(crate::i18n::spec(&l)))).collect();
        let tinted = noshape_ui::tinted();
        sel.update(cx, |s, _| {
            s.set_translated(true);
            s.set_tinted(tinted);
            s.set_items(items, current)
        });
        sel
    }

    #[cfg(test)]
    pub(crate) fn open_items_len(&self) -> usize {
        self.open_items.len()
    }

    /// Gives every list the dialog shows two items more, opened, and says how many lists that were.
    #[cfg(test)]
    pub(crate) fn fill_lists(&mut self, cx: &mut Context<Self>) -> usize {
        let lists: Vec<_> = self.ty.params.iter().filter(|s| s.is_visible(&self.feature.params)).filter_map(|s| match &s.kind {
            ParamKind::Array { item, .. } => Some((s.id, item)),
            _ => None,
        }).collect();
        for (id, specs) in &lists {
            let mut v = ParamValues::default();
            fill_defaults(specs, &mut v, &self.units);
            let mut all = self.feature.params.array(id).to_vec();
            self.open_items.extend((all.len()..all.len() + 2).map(|k| format!("{id}.{k}")));
            // The second with all its switches on.
            let mut on = v.clone();
            for s in specs.iter().filter(|s| matches!(s.kind, ParamKind::Bool { .. })) {
                on.set(s.id, ParamValue::Bool(true));
            }
            all.extend([v, on]);
            self.feature.params.set(id, ParamValue::Array(all));
        }
        if !lists.is_empty() {
            self.changed(cx);
            cx.notify();
        }
        lists.len()
    }

    /// The dropdown of parameter `path`.
    #[cfg(test)]
    pub(crate) fn select(&self, path: &str) -> Option<Entity<crate::os_select::OsSelect>> {
        self.selects.get(path).cloned()
    }

    pub fn selected_refs(&self) -> Vec<Reference> {
        let mut out = Vec::new();
        for s in &self.ty.params {
            if !s.is_visible(&self.feature.params) {
                continue;
            }
            match &s.kind {
                ParamKind::Query { .. } => out.extend(self.feature.params.query(s.id).iter().cloned()),
                ParamKind::Array { item, .. } => {
                    for it in self.feature.params.array(s.id) {
                        for is in item.iter() {
                            if matches!(is.kind, ParamKind::Query { .. }) {
                                out.extend(it.query(is.id).iter().cloned());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// The query field that takes picks: the active one, else the one picks go to while none is.
    pub fn active_field(&self) -> Option<&str> {
        self.active_query.as_deref().or(self.idle_query.as_deref())
    }

    /// Refs of the active field: the only picks the dialog highlights
    /// (live psui/m-03, m-04: Part 1 in Entities to mirror isn't outlined
    /// while Mirror plane is active). A selection-driven array (Loft's
    /// Profiles, Fillet's Vertices) gives every item's picks.
    pub fn active_refs(&self) -> Vec<Reference> {
        if self.read_only {
            return Vec::new();
        }
        match self.active_field().and_then(|p| self.get_value(p)) {
            Some(ParamValue::Query(q)) => q.clone(),
            Some(ParamValue::Array(items)) => items.iter().flat_map(|it| it.0.values()).filter_map(|v| if let ParamValue::Query(q) = v { Some(q.iter().cloned()) } else { None }).flatten().collect(),
            _ => Vec::new(),
        }
    }

    /// Mutable sketch payload of a Sketch feature draft.
    pub fn sketch_data_mut(&mut self) -> Option<&mut noshape_model::sketch_feature::SketchData> {
        match self.feature.params.0.get_mut("sketch") {
            Some(ParamValue::Sketch(d)) => Some(std::sync::Arc::make_mut(d)),
            _ => None,
        }
    }

    /// The draft's sketch, shared (no copy).
    pub fn sketch_data_shared(&self) -> Option<std::sync::Arc<noshape_model::sketch_feature::SketchData>> {
        match self.feature.params.get("sketch") {
            Some(ParamValue::Sketch(d)) => Some(d.clone()),
            _ => None,
        }
    }

    pub fn sketch_data(&self) -> Option<&noshape_model::sketch_feature::SketchData> {
        match self.feature.params.get("sketch") {
            Some(ParamValue::Sketch(d)) => Some(d),
            _ => None,
        }
    }

    /// Replace the whole draft (dialog-local undo/redo) and rebuild the
    /// value fields from it.
    /// An undo that emptied the Sketch dialog's plane gives that field the keyboard (live ud365-undo-in-sketch-after-ok-feature
    /// s30: focused, and two Escapes keep it); a redo that fills it again lets the field go: true then, the keyboard
    /// to go back to the page.
    pub fn focus_emptied_plane(&mut self, was_empty: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let path = "sketchPlane";
        if self.feature.type_id != "sketch" || was_empty == self.selection_empty(path) {
            return false;
        }
        // Redone back in, the plane lets the field go as when picked (live2 ev1212-sketch-line-first-click-then-l-again
        // s23: undo to the plane-less dialog, redo: the field inactive, nothing focused).
        if was_empty {
            self.active_query = None;
            self.plane_shows_focus = false;
            return true;
        }
        self.user_focus_query(path);
        self.keyboard_left = false;
        self.plane_shows_focus = true;
        window.focus(&self.tab_stop(&format!("q:{path}"), cx), cx);
        false
    }

    pub fn restore_draft(&mut self, feature: Feature, cx: &mut Context<Self>) {
        self.feature = feature;
        self.inputs.clear();
        self.parse_errors.clear();
        self.refocus_hidden_query();
        self.changed(cx);
        cx.notify();
    }

    /// A user edit: the preview re-runs and ✓ may enable (live
    /// `canSubmit`: the dialog is dirty and no value fails validation).
    /// Ctrl+M: the active field's "Select mate connectors" button on or off; false when that field takes none.
    pub fn toggle_mc_mode(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(path) = self.active_query.clone() else { return false };
        let takes = self.spec_for_path(&path).is_some_and(|s| matches!(s.kind, ParamKind::Query { filter, .. } if filter.intersects(QueryFilter::MATE_CONNECTOR) && !filter.intersects(QueryFilter::SOLID_BODY)) && !s.hints.has(Hints::NO_MATE_CONNECTOR_BUTTON));
        if !takes {
            return false;
        }
        self.mc_mode = if self.mc_mode.as_deref() == Some(path.as_str()) { None } else { Some(path) };
        cx.notify();
        true
    }

    /// A picked reference whose creator is gone, but not one of this feature's in-feature mate connectors (not in the
    /// saved studio while it is new).
    /// A field entry drawn as an error (live `ns-list-item-error`): its entity is gone, or the feature fails on it (live
    /// errors-1123: chamfer/fillet too big's edge, a shell's face, a thickened cylinder; feel/feedback.json
    /// "failedPreview": Fillet 100 mm's "Edge of Extrude 1"), or the error names the entry's own field (fl-joint2:
    /// Flange's "Edge of Flange 1"). An error that blames none of its inputs leaves them dark (draft face-parallel, a
    /// fillet too big on a picked face), as does an extrude's region drawn red at depth 0; and not when the inputs were
    /// refused before any operation (live L19: Thicken's two zero thicknesses).
    pub(crate) fn entry_failing(&self, path: &str, r: &Reference) -> bool {
        let error = matches!(self.status, Some((FeatureStatus::Error, _))) && !self.invalid_input && self.feature.type_id != "sketch";
        let blamed = self.blamed.contains(r) && !matches!(r, Reference::SketchRegion { .. });
        let failing = error && (blamed || self.faulty.iter().any(|f| f == path));
        failing || (self.ref_missing(r) && !self.missing_entity(path, r))
    }

    /// A face whose creator is gone in a field that takes planes: it reads "Missing Entity", drawn plain, its field ok
    /// (live ce438-sketch-plane-repick s26: Sketch plane on a deleted Extrude's face).
    pub(crate) fn missing_entity(&self, path: &str, r: &Reference) -> bool {
        let planes = self.spec_for_path(path).is_some_and(|s| matches!(&s.kind, ParamKind::Query { filter, .. } if filter.intersects(QueryFilter::PLANE)));
        planes && matches!(r, Reference::Face(_)) && self.ref_missing(r) && !self.unresolved.contains(r)
    }

    /// A query field at fault: named by the error, or holding an entry the failure blames (live msr391-torus s3,
    /// er391-fail-edit-fix s3: a fillet too big for its one edge).
    pub(crate) fn query_field_error(&self, id: &str, refs: &[Reference]) -> Option<String> {
        self.field_error(id).or_else(|| {
            let (FeatureStatus::Error, msg) = self.status.as_ref()? else { return None };
            let blamed = !self.invalid_input && self.feature.type_id != "sketch" && refs.iter().any(|r| self.blamed.contains(r) && !matches!(r, Reference::SketchRegion { .. }));
            blamed.then(|| msg.clone())
        })
    }

    pub(crate) fn ref_missing(&self, r: &Reference) -> bool {
        let own = matches!(r, Reference::MateConnector { feature, .. } if self.feature.sub_features.iter().any(|s| s.id == *feature));
        !own && (self.missing)(r)
    }

    /// The nested editor changed sub-feature `sub` (an in-feature mate connector): the feature previews with it.
    pub fn set_sub_feature(&mut self, sub: &Feature, cx: &mut Context<Self>) {
        let Some(s) = self.feature.sub_features.iter_mut().find(|s| s.id == sub.id) else { return };
        if s.params == sub.params {
            return;
        }
        s.params = sub.params.clone();
        self.changed(cx);
        cx.notify();
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.dirty = true;
        // A chip removed takes its in-feature mate connector with it.
        self.feature.drop_unused_sub_features();
        // The preview runs with every value, typed ones included: a commit
        // (Tab) that rewrote the text doesn't schedule a second run.
        self.typed_pending = false;
        cx.emit(DialogEvent::Changed);
    }

    /// Live: a regeneration without an error marks the dialog dirty too.
    pub fn note_regenerated(&mut self, ok: bool) {
        self.dirty |= ok;
    }

    /// Live `canSubmit` (woolsthorpe): ✓, Enter and Ctrl+Enter commit only a dirty dialog (an edit, or a
    /// regeneration without an error): a new Extrude with nothing picked stays open (EMPTY-COMMIT). The Sketch
    /// dialog has its own rules.
    pub fn can_submit(&self) -> bool {
        self.dirty || self.feature.type_id == "sketch"
    }

    pub fn set_status(&mut self, s: Option<(FeatureStatus, String)>, cx: &mut Context<Self>) {
        if self.status != s {
            self.status = s;
            cx.notify();
        }
    }

    pub fn set_faulty(&mut self, faulty: Vec<String>, invalid_input: bool, blamed: Vec<Reference>, cx: &mut Context<Self>) {
        for (path, text) in self.valid_texts.iter().filter(|(p, _)| !faulty.contains(p)) {
            self.good_texts.insert(path.clone(), text.clone());
        }
        if self.faulty != faulty || self.invalid_input != invalid_input || self.blamed != blamed {
            (self.faulty, self.invalid_input, self.blamed) = (faulty, invalid_input, blamed);
            cx.notify();
        }
    }

    /// The regeneration's error only asks for an input: every field it names is an empty selection (Revolve with no
    /// axis yet). Live2 feature-dialogs-1119 rv.png: the picked region then stays orange, not the failing red.
    pub fn only_missing_input(&self) -> bool {
        let empty_selection = |f: &String| match self.get_value(f) {
            Some(ParamValue::Query(q)) => q.is_empty(),
            Some(ParamValue::Array(items)) => items.is_empty(),
            _ => false,
        };
        !self.faulty.is_empty() && self.faulty.iter().all(empty_selection)
    }

    /// The error a field shows: the feature's error when the regeneration
    /// names this parameter.
    pub fn field_error(&self, id: &str) -> Option<String> {
        // Live (ui-parity sketch-circumscribed-polygon): a sketch's errors blame no field, but for an empty Sketch plane
        // since the runtime of 12-11 19:2x (live empty-query-1211).
        if self.feature.type_id == "sketch" {
            let empty_plane = id == "sketchPlane" && self.feature.params.query(id).is_empty();
            return empty_plane.then(|| noshape_model::regen::features::sketch::NO_SKETCH_PLANE.to_string());
        }
        let (FeatureStatus::Error | FeatureStatus::Warning, msg) = self.status.as_ref()? else { return None };
        // Onshape marks the fields its error or warning names (std's faultyParameters), and no other (live tag-tool,
        // finish-flex-pcb-model-tool: an error naming none marks none; tg110-form-add: Form origin's warning).
        self.faulty.iter().any(|f| f == id).then(|| msg.clone())
    }

    // ------------------------------------------------------------ inputs

    fn ensure_input(&mut self, path: &str, initial: &str, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(i) = self.inputs.get(path) {
            return i.clone();
        }
        let state = cx.new(|cx| InputState::new(window, cx).default_value(initial.to_string()));
        // A number field has no right-click menu (live dialog-number-rclick-menu, live2 11-15: neither Chrome's nor
        // Onshape's; the press only gives it the keyboard, so one Esc then cancels the dialog).
        if self.spec_for_path(path).is_some_and(|s| matches!(s.kind, ParamKind::Num(_))) {
            state.update(cx, |s, _| s.set_context_menu_enabled(false));
        }
        // The text before any typing (a field focused on opening is never drawn unfocused to record it).
        self.baselines.entry(path.to_string()).or_insert_with(|| initial.to_string());
        // The opening value is the first good one, unless the feature already fails on it.
        if self.field_error(path).is_none() {
            self.good_texts.entry(path.to_string()).or_insert_with(|| initial.to_string());
        }
        // A text field marked for initial focus (Variable's Name) takes the
        // keyboard when the dialog opens (live).
        if !self.initial_focus_done && self.spec_for_path(path).is_some_and(|s| matches!(s.kind, ParamKind::Text { .. }) && s.hints.has(Hints::INITIAL_FOCUS)) {
            self.initial_focus_done = true;
            state.update(cx, |s, cx| s.focus(window, cx));
        }
        let path_s = path.to_string();
        let sub = cx.subscribe_in(&state, window, move |this: &mut FeatureDialog, state, ev: &InputEvent, window, cx| match ev {
            // A box made again since (an arrow's or the editing logic's answer) loses the keyboard after its value
            // changed: its old text is no value any more.
            _ if this.inputs.get(&path_s) != Some(state) => {
                if matches!(ev, InputEvent::Blur) {
                    this.flush_typed(cx);
                }
            }
            InputEvent::Change => {
                let text = state.read(cx).value().to_string();
                // The text just applied (a typed key's change arriving after Enter's commit rewrote it to
                // "15 mm") is nothing being typed: no list (live ui-parity number-field-bare-number).
                let applied = (this.just_applied.take().is_some_and(|p| p == path_s) && this.baselines.get(&path_s).is_some_and(|b| *b == text))
                    || this.quiet_text.take().is_some_and(|t| t == text);
                // Number and text fields wait for their commit before the preview re-runs (live s2; as qa4's
                // 66563c00; a Variable's name: ui-parity new-variable-then-use-at-once).
                if this.spec_for_path(&path_s).is_some_and(|s| matches!(s.kind, ParamKind::Num(_) | ParamKind::Text { .. })) {
                    if this.set_text_value(&path_s, text) {
                        this.typed_pending = true;
                        cx.notify();
                    }
                } else {
                    this.on_text_changed(&path_s, text, cx);
                }
                // Number fields: units of the field's kind are offered too.
                let dim = this.spec_for_path(&path_s).and_then(|s| match &s.kind {
                    ParamKind::Num(n) if n.kind == noshape_model::params::NumKind::Integer => Some(noshape_units::Dim::UNITLESS),
                    ParamKind::Num(n) => Some(n.kind.dim()),
                    _ => None,
                });
                let was_open = this.completion.is_some();
                this.completion = dim.filter(|_| !applied).and_then(|d| crate::var_complete::VarCompletion::compute(&path_s, state.read(cx), &this.variables, Some(d)));
                // The list shows on the next frame (live), not with the next redraw for some other reason (a bare "#"
                // changes no value: it waited for the caret's blink, ~0.7 s, qa FEEL-HASH-LIST-DELAY).
                if was_open || this.completion.is_some() {
                    cx.notify();
                }
            }
            InputEvent::PressEnter { shift, .. } => {
                // Onshape: Enter in a changed field applies the value (the
                // text stays selected); the next Enter commits the feature.
                // Shift+Enter with typed text only applies it too (live ui-parity shortcut-plane-shift-enter).
                let now = cx.background_executor().now();
                let typed = state.read(cx).value().to_string();
                if this.apply_on_enter(&path_s, state, window, cx) {
                    let same = this.stored_retyped(&path_s, &typed);
                    // (A value that doesn't parse changes nothing: no undo step, live number-field-invalid.)
                    this.applied_typed = same.is_none() && !this.parse_errors.contains_key(&path_s);
                    if let Some(v) = same {
                        this.put_back(&path_s, v);
                    }
                    this.flush_typed(cx);
                    this.enter_applied_at = Some(now);
                } else if this.enter_applied_at.take().is_some_and(|t| now.saturating_duration_since(t) < std::time::Duration::from_millis(100)) {
                    // (The same instant as the applying Enter: dropped.)
                } else if *shift {
                    cx.emit(DialogEvent::Accept { repeat: true });
                } else if !this.refuse_invalid_enter(&path_s, state, window, cx) {
                    cx.emit(DialogEvent::Accept { repeat: false });
                }
            }
            // Onshape keeps the selection field active while a number field
            // has keyboard focus ("two fields are active"), so picks still
            // go to it.
            InputEvent::Focus => {
                this.keyboard_left = false;
                this.escape_reverted = None;
                // Clicked while its Create variable popup is open, the field takes the keyboard with the caret at the
                // start, nothing selected (live2 ww-variables-depth-expr-under-popup-ok s154, vf465-bad-expr s36).
                let selected = this.focused_selected.take().is_some_and(|p| p == path_s);
                if !selected && this.create_var.as_ref().is_some_and(|c| c.path == path_s) {
                    state.update(cx, |s, cx| s.set_selected_range(0..0, cx));
                }
                // A rounded real shows every digit focused (live hole-tapped-blind-ok s12: "1.89", clicked
                // "1.8897637795275588").
                if let Some(ParamValue::Expr(e)) = this.get_value(&path_s)
                    && blurred_real(&e.text).is_some_and(|short| short == state.read(cx).value().as_ref())
                {
                    let full = e.text.clone();
                    let all = state.read(cx).selected_range().len() == state.read(cx).value().len();
                    state.update(cx, |s, cx| {
                        s.set_value(full.clone(), window, cx);
                        if all {
                            s.select_all(window, cx);
                        }
                    });
                    this.baselines.insert(path_s.clone(), full);
                }
                cx.notify()
            }
            InputEvent::Blur => {
                this.completion = None;
                // The Create variable popup taking the keyboard from this field commits nothing: live keeps the
                // feature as it was while it is open (ui-parity extrude-depth-new-variable).
                if this.create_var.as_ref().is_none_or(|c| c.path != path_s) {
                    // Tab / click-away commits: the value gets its unit (live). Retyped, it is an undo step as Enter's
                    // (live ec73-side-face s9: Offset "0" over "0 mm"). Typing not applied yet counts too: the app can
                    // draw the field unfocused, its baseline the typed text, before this Blur arrives.
                    let reverted = this.escape_reverted.take().is_some_and(|p| p == path_s);
                    // A cleared field goes back to its value, which is then no change (live
                    // ev1212-extrude-edit-depth-cleared-then-escape s8: Depth back to 10 mm, the edit's undo off).
                    if state.read(cx).value().trim().is_empty()
                        && let Some(ParamValue::Expr(e)) = this.typed_over.get(&path_s)
                    {
                        let text = e.text.clone();
                        state.update(cx, |s, cx| s.set_value(text, window, cx));
                    }
                    let same = this.stored_retyped(&path_s, &state.read(cx).value());
                    let retyped = !reverted && same.is_none() && (this.typed_pending || this.baselines.get(&path_s).is_some_and(|b| *b != state.read(cx).value().as_ref()));
                    this.commit_number(&path_s, state, window, cx);
                    if let Some(v) = same {
                        this.put_back(&path_s, v);
                    }
                    this.applied_typed |= retyped && !this.parse_errors.contains_key(&path_s);
                    // Typed out of the field's range (Radius 0 mm, a count of 0) it is no undo step, as on Enter; a value
                    // in range the feature fails with ("too large") is one (live2 ev1212-*-edit-*-undo-redo: Fillet
                    // Radius 0 mm + Tab leaves Undo off, Shell's too-large Thickness turns it on).
                    let text = state.read(cx).value().to_string();
                    this.no_undo_step |= this.typed_pending && retyped && this.out_of_range(&path_s, &text);
                    this.baselines.insert(path_s.clone(), text);
                    this.flush_typed(cx);
                    if matches!(this.spec_for_path(&path_s).map(|s| &s.kind), Some(ParamKind::Num(n)) if n.kind == noshape_model::params::NumKind::Real)
                        && let Some(short) = blurred_real(&state.read(cx).value())
                    {
                        state.update(cx, |s, cx| s.set_value(short.clone(), window, cx));
                        this.baselines.insert(path_s.clone(), short);
                    }
                }
                cx.notify();
            }
        });
        self.subs.push(sub);
        self.inputs.insert(path.to_string(), state.clone());
        state
    }

    /// Enter in a field whose text changed since it was focused (or last
    /// applied) applies it: the text is selected and the dialog stays open.
    fn apply_on_enter(&mut self, path: &str, state: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let text = state.read(cx).value().to_string();
        if self.baselines.get(path).is_none_or(|b| *b == text) {
            return false;
        }
        // Live: "30" → "30 mm", "10+5" → "(10+5) mm", the text re-selected; a count the same
        // (behaviours "qa (2026-10-28) Linear pattern: Enter in Instance count / Distance is two-step, as Depth":
        // "3" + Enter keeps the dialog with "3" selected, the next Enter accepts).
        self.commit_number(path, state, window, cx);
        let text = state.read(cx).value().to_string();
        self.baselines.insert(path.to_string(), text);
        self.just_applied = Some(path.to_string());
        state.update(cx, |s, cx| s.select_all(window, cx));
        // A value that doesn't evaluate, or one out of its field's range, is no undo step (live ui-parity
        // number-field-invalid; live2 ev1212-fillet-edit-radius-zero-undo-redo).
        self.no_undo_step |= self.typed_pending && (self.value_errors().any(|(id, _)| id == path) || self.out_of_range(path, &state.read(cx).value()));
        cx.notify();
        true
    }

    /// Applies the focused field's typed text and takes the keyboard from it (live: a click on ✓ then).
    fn apply_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focused = self.inputs.iter().find(|(_, st)| st.read(cx).focus_handle(cx).is_focused(window)).map(|(p, st)| (p.clone(), st.clone()));
        if let Some((path, st)) = focused {
            self.commit_number(&path, &st, window, cx);
            self.flush_typed(cx);
        }
        window.focus(&self.focus, cx);
        // Live: no control has the keyboard afterwards (ui-parity extrude-ok-button).
        self.keyboard_left = true;
        cx.notify();
    }

    /// Enter inserted an autofill entry: the text only, as typed (live ui-parity extrude-depth-variable-enter-twice:
    /// nothing applied, Undo off; the next Enter applies it); no list opens for it.
    fn note_inserted(&mut self, state: &Entity<InputState>, cx: &mut Context<Self>) {
        self.quiet_text = Some(state.read(cx).value().to_string());
        cx.notify();
    }

    /// The last change is no step of the dialog's undo history (read once by the Part Studio).
    pub fn take_no_undo_step(&mut self) -> bool {
        std::mem::take(&mut self.no_undo_step)
    }

    /// One ↑ / ↓ / wheel step of a number field (`quantity_field::step_text`):
    /// only a plain value unchanged since its commit steps; the new value is
    /// committed and selected. False when it can't step.
    fn step_number(&mut self, path: &str, state: &Entity<InputState>, up: bool, mods: crate::quantity_field::StepMods, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.completion.as_ref().is_some_and(|c| c.key == path) {
            return false;
        }
        let Some(ParamKind::Num(n)) = self.spec_for_path(path).map(|s| s.kind.clone()) else { return false };
        let text = state.read(cx).value().to_string();
        if self.baselines.get(path).is_some_and(|b| *b != text) {
            return false;
        }
        let integer = n.kind == noshape_model::params::NumKind::Integer;
        let dim = if integer { noshape_units::Dim::UNITLESS } else { n.kind.dim() };
        let f = self.units.si_factor(dim);
        let stepping = crate::quantity_field::Stepping { dim, prefs: &self.units, scope: &self.variables, integer, range: (Some(n.min / f), Some(n.max / f)) };
        let Some(next) = crate::quantity_field::step_text(&text, up, mods, &stepping) else { return false };
        state.update(cx, |s, cx| {
            s.set_value(next.clone(), window, cx);
            s.select_all(window, cx);
        });
        self.baselines.insert(path.to_string(), next.clone());
        self.on_text_changed(path, next, cx);
        true
    }

    /// A number field's commit (Enter, Tab, blur): its text rewritten by
    /// Onshape's rules (`quantity_field::commit_text`). An empty field keeps
    /// its last text (live).
    fn commit_number(&mut self, path: &str, state: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ParamKind::Num(n)) = self.spec_for_path(path).map(|s| &s.kind) else { return };
        let dim = if n.kind == noshape_model::params::NumKind::Integer { noshape_units::Dim::UNITLESS } else { n.kind.dim() };
        let text = state.read(cx).value().to_string();
        // Out of the field's range it is kept as typed, a bare number given the field's unit (live DEPTH-RANGE: "600 m"
        // kept; feel/fields.json: "-5" in Draft angle -> "-5 deg", pink); `commit_text` leaves a unit as typed.
        let next = if text.trim().is_empty() { self.baselines.get(path).cloned().unwrap_or_default() } else { crate::quantity_field::commit_text(&text, dim, &self.units, &self.variables) };
        if next != text {
            state.update(cx, |s, cx| s.set_value(next.clone(), window, cx));
            self.on_text_changed(path, next, cx);
        }
    }

    /// A number field's text evaluating outside its parameter's range (live
    /// "qa (2026-10-26, P2) Extrude Depth out of range": above 500 m the
    /// field is pink and keeps the text as typed; 500 m itself is fine).
    fn out_of_range(&self, path: &str, text: &str) -> bool {
        let Some(ParamKind::Num(n)) = self.spec_for_path(path).map(|s| &s.kind) else { return false };
        let dim = if n.kind == noshape_model::params::NumKind::Integer { noshape_units::Dim::UNITLESS } else { n.kind.dim() };
        let slack = |v: f64| v.abs() * 1e-12 + 1e-15;
        noshape_units::evaluate_as(text, dim, &self.units, &self.variables).is_ok_and(|q| q.value < n.min - slack(n.min) || q.value > n.max + slack(n.max))
    }

    /// Insert autofill entry `index` (the selected one when `None`) into the
    /// field and close the list.
    fn accept_completion(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.completion.take() else { return };
        // "New variable…" opens the Create variable popup (live 153).
        if c.picks_new(index)
            && let Some(name) = c.new_variable.clone()
        {
            self.open_create_variable(c.key.clone(), name, window, cx);
            cx.notify();
            return;
        }
        let Some(state) = self.completed_input(&c.key) else { return };
        // An entry taken from the list is typed text until the field commits (live ui-parity
        // extrude-depth-variable-click-row: Undo stays off).
        if let Some(text) = c.accept(index, &state, window, cx)
            && self.set_text_value(&c.key, text)
        {
            self.typed_pending = true;
        }
        // Esc then returns the field to its committed text, the dialog open (live vf465-autocomplete s35).
        if let Some(base) = self.baselines.get(&c.key).cloned() {
            state.update(cx, |s, _| s.set_escape_text(base.into(), window));
        }
        cx.notify();
    }

    /// What an unfocused number field shows instead of its text: the value
    /// in the document units (an expression's result), when that differs.
    fn converted_text(&self, path: &str, n: noshape_model::params::NumSpec, text: &str) -> Option<String> {
        // An out-of-range value shows as typed (live DEPTH-RANGE: "1e6 mm").
        if self.completion.is_some() || self.out_of_range(path, text) {
            return None;
        }
        // A Hole's table-filled value the error blames shows the table's text (live mistake-hole-counterbore-diameter-5:
        // "1/4 in"; a typed one converts, as Fillet's Radius: live expr-in-error-1127).
        if self.feature.type_id == "hole" && !self.user_set.contains(path) && self.field_error(path).is_some() {
            return None;
        }
        let q = noshape_units::evaluate_as(text, n.kind.dim(), &self.units, &self.variables).ok()?;
        // Dialog fields write angles "3 deg" (live dialogs/draft-01, hole).
        let c = noshape_units::format_quantity(q, &self.units).replace('°', " deg");
        (c.replace(' ', "") != text.trim().replace(' ', "")).then_some(c)
    }

    /// A selection field's rows as shown: its picks, a sketch's regions or
    /// vertices picked whole as one "Faces of Sketch 1" / "Vertices of
    /// Sketch 1" row; each row's label, the picks it stands for, its reference.
    fn query_rows(&self, s: &ParamSpec, refs: &[Reference]) -> Vec<(String, Vec<usize>, Reference)> {
        // A sketch picked from its list row shows as one "Faces of Sketch 1" row (Onshape).
        let mut rows: Vec<(String, Vec<usize>, Reference)> = Vec::new();
        // A Mate connector's origin at a hovered face's vertex or edge midpoint reads as that vertex or edge (live
        // fc-1120 (7): "Vertex of Extrude 1"); it is stored on the face, the point its secondary. An edge's end reads as
        // the edge (live mate-connector-shift-lock-inference: "Edge of Extrude 1").
        let p = &self.feature.params;
        let point_of = (self.feature.type_id == "mateConnector" && s.id == "originQuery" && matches!(p.enum_("entityInferenceType"), "POINT" | "MID_POINT")).then(|| p.query("secondaryOriginQuery").first()).flatten();
        for (k, r) in refs.iter().enumerate() {
            if let Some(e) = point_of.filter(|_| matches!(r, Reference::Face(_))) {
                rows.push(((self.labeler)(e), vec![k], r.clone()));
                continue;
            }
            // A deleted sketch picked from its row reads as one "Missing Faces" chip; a region picked as a face keeps
            // "Missing Face" (live2 ev1214-probe-missing-sketch-chips).
            if let Reference::SketchRegion { sketch, .. } = r
                && self.whole_sketches.contains(sketch)
                && (self.sketch_row_regions)(*sketch).is_empty()
                && self.ref_missing(r)
            {
                let all: Vec<usize> = refs.iter().enumerate().filter(|(_, x)| matches!(x, Reference::SketchRegion { sketch: s2, .. } if s2 == sketch)).map(|(i, _)| i).collect();
                if all[0] == k {
                    rows.push(("Missing Faces".to_string(), all, Reference::Sketch(*sketch)));
                }
                continue;
            }
            if let Reference::SketchRegion { sketch, .. } = r {
                // Regions clicked besides the row's (a hole's inside) keep a chip each: live b33-reg-rect-in-rect-unpick-inner
                // reads "Faces of Sketch 2", "Face of Sketch 2".
                let row = (self.sketch_row_regions)(*sketch);
                let all: Vec<usize> = refs.iter().enumerate().filter(|(_, x)| row.contains(x)).map(|(i, _)| i).collect();
                if self.whole_sketches.contains(sketch) && !row.is_empty() && all.len() == row.len() && all.contains(&k) {
                    if all[0] == k {
                        rows.push((format!("Faces of {}", (self.labeler)(&Reference::Sketch(*sketch))), all, Reference::Sketch(*sketch)));
                    }
                    continue;
                }
            }
            if let Reference::SketchEntity { sketch, .. } = r {
                let vertices = (self.sketch_vertices)(*sketch);
                let all: Vec<usize> = refs.iter().enumerate().filter(|(_, x)| vertices.contains(x)).map(|(i, _)| i).collect();
                if groups_vertices(self.grouped_sketches.contains(sketch), vertices.len(), all.len()) && all.contains(&k) {
                    if all[0] == k {
                        rows.push((format!("Vertices of {}", (self.labeler)(&Reference::Sketch(*sketch))), all, Reference::Sketch(*sketch)));
                    }
                    continue;
                }
            }
            // A whole sketch in a curve field (its row clicked) reads
            // "Edges of Sketch 2" (live Rib: "Edges of Rib sketch").
            if let (Reference::Sketch(_), ParamKind::Query { filter, .. }) = (r, &s.kind)
                && filter.intersects(QueryFilter::SKETCH_EDGE)
                && !filter.intersects(QueryFilter::SKETCH)
            {
                rows.push((format!("Edges of {}", (self.labeler)(r)), vec![k], r.clone()));
                continue;
            }
            // A whole sketch whose regions are gone.
            if let Reference::Sketch(_) = r
                && keeps_whole_sketches(self.ty.id, s.id)
            {
                let label = if self.ref_missing(r) { "Missing Faces".to_string() } else { format!("Faces of {}", (self.labeler)(r)) };
                rows.push((label, vec![k], r.clone()));
                continue;
            }
            // An entity whose creating feature is gone reads by its kind (live 1993 (c): "Missing Edge").
            let missing = match r {
                // In a field that takes planes too, an Entity (live ce438-sketch-plane-repick: Sketch plane on a deleted
                // Extrude's face).
                _ if self.missing_entity(s.id, r) => Some("Missing Entity"),
                // (A region of a deleted sketch too: live feel/feedback.json "inDialog", Sketch 1 deleted under Extrude 1.)
                Reference::Face(_) | Reference::SketchRegion { .. } if self.ref_missing(r) => Some("Missing Face"),
                Reference::Edge(_) if self.ref_missing(r) => Some("Missing Edge"),
                Reference::Vertex(_) if self.ref_missing(r) => Some("Missing Vertex"),
                _ => None,
            };
            // Any pick the last regeneration couldn't resolve, a point on an edge too (live tr96-line s15: "Missing Edge
            // point").
            let label = match missing {
                _ if self.unresolved.contains(r) => format!("Missing {}", (self.labeler)(r)),
                Some(m) => m.to_string(),
                None => self.chip_name(r),
            };
            rows.push((label, vec![k], r.clone()));
        }
        rows
    }

    /// A top-level selection field's chips as shown.
    #[cfg(test)]
    pub fn chip_labels(&self, id: &str) -> Vec<String> {
        let Some(s) = self.ty.params.iter().find(|s| s.id == id) else { return Vec::new() };
        self.query_rows(s, self.feature.params.query(id)).into_iter().map(|(label, _, _)| label).collect()
    }

    /// Key handling while a field's autofill list is open: ↑/↓ move, Enter
    /// inserts, Esc closes. Capture listeners run before the input's own
    /// handling and stop the key there; with no list open for this field
    /// the key passes through untouched.
    fn completion_keys(&self, el: Stateful<Div>, path: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        use gpui_kit::component::input::{Enter, Escape, MoveDown, MoveUp};
        let open = |this: &Self, p: &str| this.completion.as_ref().is_some_and(|c| c.key == p);
        let (p1, p2, p3, p4, p5, p6) = (path.to_string(), path.to_string(), path.to_string(), path.to_string(), path.to_string(), path.to_string());
        let p7 = path.to_string();
        el.capture_action(cx.listener(move |this, _: &MoveUp, _, cx| {
            if open(this, &p1) {
                cx.stop_propagation();
                if let Some(c) = &mut this.completion {
                    c.move_selection(-1);
                }
                cx.notify();
            }
        }))
        .capture_action(cx.listener(move |this, _: &MoveDown, _, cx| {
            if open(this, &p2) {
                cx.stop_propagation();
                if let Some(c) = &mut this.completion {
                    c.move_selection(1);
                }
                cx.notify();
            }
        }))
        // Tab takes a highlighted variable as typed text, the caret staying in the field (live vf465-autocomplete s13);
        // otherwise (nothing highlighted, New variable…, a unit) it moves on (fields-gaps 11-16, vf465-bad-expr, cs62).
        .capture_action(cx.listener(move |this, _: &crate::actions::DialogTab, window, cx| {
            let text = this.completed_input(&p7).map(|s| s.read(cx).value().to_string()).unwrap_or_default();
            let takes = |c: &crate::var_complete::VarCompletion| {
                c.highlighted().is_some() && matches!(c.entries.get(c.selected), Some(crate::var_complete::Entry::Variable(_))) && c.changes(&text)
            };
            if open(this, &p7) && this.completion.as_ref().is_some_and(takes) {
                cx.stop_propagation();
                this.accept_completion(None, window, cx);
            }
        }))
        .capture_action(cx.listener(move |this, _: &Enter, window, cx| {
            if open(this, &p3) {
                cx.stop_propagation();
                let Some(state) = this.completed_input(&p3) else { return };
                let inserts = this.completion.as_ref().is_some_and(|c| !c.picks_new(None) && c.enter_inserts(&state.read(cx).value()));
                let creates = this.completion.as_ref().is_some_and(|c| c.picks_new(None));
                this.accept_completion(None, window, cx);
                if creates {
                    return;
                }
                // Live (11-02, VAR-AUTOCOMPLETE-ENTER): `#va` + Enter inserts `#var`, the cursor after it, and the
                // next Enter accepts the dialog; when the entry changes nothing (behaviours 7040, `7 mm`) the
                // same Enter commits the field, its text selected.
                if inserts {
                    this.note_inserted(&state, cx);
                } else if CREATE_VAR_FIELDS.contains(&p3.as_str()) {
                    this.apply_create_variable_field(window, cx);
                } else if this.apply_on_enter(&p3, &state, window, cx) {
                    this.flush_typed(cx);
                }
            }
        }))
        .capture_action(cx.listener(move |this, _: &Escape, _, cx| {
            if open(this, &p4) {
                cx.stop_propagation();
                this.completion = None;
                cx.notify();
            }
        }))
        // In a dialog field Esc is the dialog's Cancel ("FeatureDialog > Input"): with the list open it only closes
        // the list, the typed text and the focus stay (live 11-03, ui-parity extrude-depth-variable-escape).
        .capture_action(cx.listener(move |this, _: &crate::actions::Cancel, _, cx| {
            if open(this, &p6) {
                cx.stop_propagation();
                this.completion = None;
                cx.notify();
            }
        }))
        // Tab accepts too (live 152: "Tab/Enter"), applies the field and keeps the keyboard there, the list closed;
        // with nothing to insert it moves on (✓ after it commits, live behaviours "5 mm": "Tab, then ✓ commits").
        .capture_action(cx.listener(move |this, _: &crate::actions::DialogTab, window, cx| {
            // Nothing highlighted (a bare "#": only "New variable…"), or the highlighted row already typed ("1 mm"): the
            // list closes and Tab moves on, the text kept (live fields-gaps: "#" stays; cs62-tolerance: "1 mm" + Tab
            // focuses Optimize).
            let text = this.completed_input(&p5).map(|s| s.read(cx).value().to_string()).unwrap_or_default();
            if open(this, &p5) && this.completion.as_ref().is_some_and(|c| c.highlighted().is_none() || (!c.picks_new(None) && !c.changes(&text))) {
                this.completion = None;
                cx.notify();
                return;
            }
            if open(this, &p5) {
                cx.stop_propagation();
                let creates = this.completion.as_ref().is_some_and(|c| c.picks_new(None));
                this.accept_completion(None, window, cx);
                if creates {
                    return;
                }
                let Some(state) = this.completed_input(&p5) else { return };
                if this.baselines.get(&p5).is_some_and(|b| *b != state.read(cx).value().as_ref()) {
                    this.commit_number(&p5, &state, window, cx);
                    this.baselines.insert(p5.clone(), state.read(cx).value().to_string());
                    this.just_applied = Some(p5.clone());
                    this.flush_typed(cx);
                }
                this.quiet_text = Some(state.read(cx).value().to_string());
                cx.notify();
            }
        }))
    }

    /// The "Create variable" popup for field `path` (live 10-20 o, 577–579;
    /// bundle CreateVariable): Name `name`; Value / Default = the field's
    /// previous value, selected; the type tab matching the field;
    /// Configuration adds Minimum 0 and Maximum 100000 in the workspace
    /// unit.
    fn open_create_variable(&mut self, path: String, name: String, window: &mut Window, cx: &mut Context<Self>) {
        use noshape_model::params::NumKind;
        let kind = self.spec_for_path(&path).and_then(|s| if let ParamKind::Num(n) = &s.kind { Some(n.kind) } else { None }).or_else(|| self.external_field.as_ref().filter(|f| f.0 == path).and_then(|f| f.2));
        let (k, ck, unit) = match kind {
            Some(NumKind::Angle) => (1, 1, Some(self.units.angle.symbol())),
            Some(NumKind::Integer) => (2, 2, None),
            Some(NumKind::Real) => (2, 3, None),
            _ => (0, 0, Some(self.units.length.symbol())),
        };
        let fallback = noshape_model::params::default_expr(&noshape_model::params::NumSpec::length(25.0, 1.0), &self.units).text;
        // The field's previous value, or its last valid one when that doesn't evaluate as the field's type (live
        // vf465-bad-expr: "#nope" + Tab after "5 kg" in a Depth of 10 mm opens with Value "10 mm"); an expression of
        // variables is kept as typed (live2 ev1214-session-variables s148: "#t * 4").
        let dim = match kind { Some(NumKind::Integer) => noshape_units::Dim::UNITLESS, Some(k) => k.dim(), None => noshape_units::Dim::LENGTH };
        let evaluates = |t: &&String| noshape_units::evaluate_as(t, dim, &self.units, &self.variables).is_ok();
        let value_text = self.baselines.get(&path).filter(evaluates).or_else(|| self.valid_texts.get(&path).filter(evaluates)).cloned().unwrap_or(fallback);
        let bound = |n: &str| unit.map(|u| format!("{n} {u}")).unwrap_or_else(|| n.to_string());
        let (lo, hi) = (bound("0"), bound("100000"));
        let applied = [value_text.clone(), lo.clone(), hi.clone()];
        let initial = name.clone();
        let name = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let value = cx.new(|cx| InputState::new(window, cx).default_value(value_text));
        let description = cx.new(|cx| InputState::new(window, cx));
        let min = cx.new(|cx| InputState::new(window, cx).default_value(lo));
        let max = cx.new(|cx| InputState::new(window, cx).default_value(hi));
        value.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        let before = self.baselines.get(&path).cloned();
        let mut typed = |i: usize, st: &Entity<InputState>| cx.subscribe(st, move |this, st, ev: &InputEvent, cx| this.on_create_variable_typed(i, &st, ev, cx));
        let _typed = [typed(0, &value), typed(1, &min), typed(2, &max)];
        self.create_var = Some(CreateVar { path, initial, configuration: false, kind: k, config_kind: ck, name, value, description, min, max, applied, before, _typed });
    }

    /// Live hm1229-var-infield s106: "44 mm" typed in Value lists mm, max( and min( under it, as a feature's own field.
    fn on_create_variable_typed(&mut self, i: usize, st: &Entity<InputState>, ev: &InputEvent, cx: &mut Context<Self>) {
        let Some(c) = self.create_var.as_ref() else { return };
        let was_open = self.completion.is_some();
        match ev {
            InputEvent::Change => {
                let text = st.read(cx).value().to_string();
                let quiet = self.quiet_text.take().is_some_and(|t| t == text);
                self.completion = c.dim().filter(|_| !quiet).and_then(|d| crate::var_complete::VarCompletion::compute(CREATE_VAR_FIELDS[i], st.read(cx), &self.variables, Some(d)));
                if let Some(c) = &mut self.completion {
                    c.new_variable = None;
                }
            }
            InputEvent::Blur if self.completion.as_ref().is_some_and(|c| c.key == CREATE_VAR_FIELDS[i]) => self.completion = None,
            _ => return,
        }
        if was_open || self.completion.is_some() {
            cx.notify();
        }
    }

    /// Esc with the autofill list of a Create variable field open closes only the list.
    fn close_create_variable_list(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.completion.as_ref().is_some_and(|c| CREATE_VAR_FIELDS.contains(&c.key.as_str()));
        if open {
            self.completion = None;
            cx.notify();
        }
        open
    }

    /// The input the autofill list of `key` belongs to.
    fn completed_input(&self, key: &str) -> Option<Entity<InputState>> {
        match (CREATE_VAR_FIELDS.iter().position(|k| *k == key), &self.create_var) {
            (Some(i), Some(c)) => Some([&c.value, &c.min, &c.max][i].clone()),
            _ => self.inputs.get(key).cloned(),
        }
    }

    /// The text a number field shows (`None`: not drawn yet).
    #[cfg(test)]
    pub(crate) fn field_text(&self, path: &str, cx: &gpui_kit::App) -> Option<String> {
        self.inputs.get(path).map(|st| st.read(cx).value().to_string())
    }

    /// A number field's selected range (empty: the cursor).
    #[cfg(test)]
    pub(crate) fn field_selection(&self, path: &str, cx: &gpui_kit::App) -> Option<std::ops::Range<usize>> {
        self.inputs.get(path).map(|st| st.read(cx).selected_range())
    }

    /// A field's input: the dialog's own, or the outside one that opened
    /// the Create variable popup.
    pub(crate) fn field_state(&self, path: &str) -> Option<Entity<InputState>> {
        self.inputs.get(path).cloned().or_else(|| self.external_field.as_ref().filter(|f| f.0 == path).map(|f| f.1.clone()))
    }

    /// The Create variable popup for a field outside the dialog (the
    /// sketch's dimension box, live: an unknown `#w` + Enter opens it with
    /// the name prefilled and the field's previous value). The caller draws
    /// it ([`Self::external_create_variable_popup`]).
    pub fn open_external_create_variable(&mut self, f: ExternalField, window: &mut Window, cx: &mut Context<Self>) {
        self.external_field = Some((f.path.to_string(), f.state, f.kind));
        self.baselines.insert(f.path.to_string(), f.previous);
        self.open_create_variable(f.path.to_string(), f.name, window, cx);
        cx.notify();
    }

    /// Drop the Create variable popup of outside field `path` (its box was
    /// closed: a new box starts without it, qa5 F32).
    pub fn close_external_create_variable(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.create_var.as_ref().is_some_and(|c| c.path == path) {
            self.create_var = None;
        }
        if self.external_field.as_ref().is_some_and(|f| f.0 == path) {
            self.external_field = None;
        }
        cx.notify();
    }

    /// The open Create variable popup of outside field `path`, if any.
    pub fn external_create_variable_popup(&mut self, path: &str, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.create_var.as_ref().is_some_and(|c| c.path == path && self.external_field.as_ref().is_some_and(|f| f.0 == path)).then(|| self.render_create_variable(window, cx))
    }

    /// The "Create variable" popup (live part-studio/153, dom/dialog-create-
    /// variable-popup.txt): 220 px, right of the field and level with it;
    /// title + ✓ ✕; tabs Feature | Configuration and Length | Angle |
    /// Number | Any; Name, Value, Description.
    fn render_create_variable(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        // A field left with Tab or a click has its text taken over.
        if let Some(c) = &mut self.create_var {
            for (st, applied) in [&c.value, &c.min, &c.max].into_iter().zip(&mut c.applied) {
                let st = st.read(cx);
                if !st.focus_handle(cx).is_focused(window) && *applied != *st.value() {
                    *applied = st.value().to_string();
                }
            }
        }
        let Some(c) = &self.create_var else { return div().into_any_element() };
        let blue = noshape_ui::role::accent_fill();
        let tab = |id: SharedString, label: &'static str, on: bool, w: f32| {
            div()
                .id(id)
                .w(px(w))
                .h(noshape_ui::md(26.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(noshape_ui::text_step(12.))
                .when(on, |d| d.font_weight(noshape_ui::medium()).text_color(blue).border_b_2().border_color(blue))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::role::border_subtle()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
        };
        let target = h_flex()
            .map(|d| noshape_ui::tabs_at(d, 0.)).child(tab("cv-feature".into(), "Feature", !c.configuration, 95.).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(c) = &mut this.create_var {
                    c.configuration = false;
                }
                cx.notify();
            })))
            .child(tab("cv-config".into(), "Configuration", c.configuration, 125.).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(c) = &mut this.create_var {
                    c.configuration = true;
                }
                cx.notify();
            })));
        let mut kinds = h_flex();
        if c.configuration {
            for (i, (_, label)) in CREATE_CONFIG_KINDS.iter().enumerate() {
                kinds = kinds.child(tab(SharedString::from(format!("cv-ckind-{i}")), label, c.config_kind == i, 44.).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(c) = &mut this.create_var {
                        c.config_kind = i;
                    }
                    cx.notify();
                })));
            }
        } else {
            let widths = [60., 53., 65., 42.];
            for (i, (_, label)) in CREATE_VAR_KINDS.iter().enumerate() {
                kinds = kinds.child(tab(SharedString::from(format!("cv-kind-{i}")), label, c.kind == i, widths[i]).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(c) = &mut this.create_var {
                        c.kind = i;
                    }
                    cx.notify();
                })));
            }
        }
        let newer = noshape_ui::floating();
        // A field in error is outlined red with the reason as tooltip (the
        // bundle's parameter errors).
        let row = |label: &'static str, st: &Entity<InputState>, err: Option<&'static str>, cx: &mut Context<Self>| {
            let key = [&c.value, &c.min, &c.max].into_iter().position(|q| q == st).map(|i| CREATE_VAR_FIELDS[i]);
            let quantity = key.is_some();
            let converted = (quantity && err.is_none()).then(|| c.converted(st, &self.units, &self.variables, window, cx)).flatten();
            h_flex()
                .id(SharedString::from(format!("cv-row-{label}")))
                .h(px(noshape_ui::setting_row(26.)))
                .w(noshape_ui::row_width(194.))
                .child(div().flex_none().map(|d| if newer { d.w(noshape_ui::text_width(76.)).mr(noshape_ui::name_gap()) } else { d.px(noshape_ui::spaced(5.)) }).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(label))
                .child(gpui_kit::base::input::input_frame(
                    div()
                        .flex_1()
                        .min_w_0()
                        .border_b_1()
                        .border_color(if err.is_some() { noshape_ui::role::danger_outline() } else { noshape_ui::role::border_subtle() })
                        .when(err.is_some(), |d| d.bg(noshape_ui::role::danger_soft()))
                        .map(noshape_ui::setting_box)
                        .relative()
                        .child(div().when(converted.is_some(), |d| d.opacity(0.)).child(Input::new(st).small().appearance(false).text_size(noshape_ui::text_step(13.33)).when(newer, |i| i.px(noshape_ui::typed_side(0.)))))
                        .when_some(converted, |d, t| d.child(div().absolute().inset_0().when(newer, |d| d.px(px(noshape_ui::t().select.left))).flex().items_center().text_size(noshape_ui::text_step(13.33)).child(t)))
                        .when_some(self.completion.as_ref().filter(|l| key == Some(l.key.as_str())), |d, l| {
                            let view = cx.entity();
                            d.child(l.render_end(&self.variables, &self.units, move |i, window, cx| view.update(cx, |this, cx| this.accept_completion(Some(i), window, cx))))
                        }),
                ))
                .map(|d| match key {
                    Some(key) => self.completion_keys(d, key, cx),
                    None => d,
                })
                .when_some(err, |d, e| d.tooltip(crate::ui::tooltip(e)))
        };
        let name_err = c.name_error(cx);
        let range = c.range_error(&self.units, cx);
        let invalid = c.value_errors(&self.units, &self.variables, cx);
        let marked = |i: usize| if invalid[i] { Some("Enter a valid expression.") } else { range.and_then(|(e, m)| m[i].then_some(e)) };
        // Save is disabled while a field is in error (bundle `disableSave`),
        // pale like a feature dialog's ✓.
        let blocked = name_err.is_some() || range.is_some() || invalid.contains(&true);
        let text = c.configuration && CREATE_CONFIG_KINDS[c.config_kind].0 == "TEXT";
        let fields = if c.configuration {
            v_flex().child(row("Name", &c.name, name_err, cx)).child(row("Default", &c.value, marked(0), cx)).when(!text, |d| d.child(row("Minimum", &c.min, marked(1), cx)).child(row("Maximum", &c.max, marked(2), cx)))
        } else {
            v_flex().child(row("Name", &c.name, name_err, cx)).child(row("Value", &c.value, marked(0), cx)).child(row("Description", &c.description, None, cx))
        };
        let popup = v_flex()
            .id("create-variable")
            .debug_selector(|| "create-variable".into())
            .occlude()
            .bg(noshape_ui::role::surface_panel())
            .shadow(noshape_ui::menu_shadow())
            .map(noshape_ui::input_popup)
            .text_color(noshape_ui::role::text_primary())
            // Esc closes the popup only, the field's text selected (live vs45-errors s47: the Esc key's Cancel never
            // reaches the feature dialog).
            .capture_action(cx.listener(|this, _: &crate::actions::Cancel, window, cx| {
                cx.stop_propagation();
                if !this.close_create_variable_list(cx) {
                    this.cancel_create_variable(window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                cx.stop_propagation();
                if !this.close_create_variable_list(cx) {
                    this.cancel_create_variable(window, cx);
                }
            }))
            // Enter commits, Esc cancels (like a feature dialog).
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| match e.keystroke.key.as_str() {
                "enter" => {
                    cx.stop_propagation();
                    if !this.apply_create_variable_field(window, cx) {
                        this.commit_create_variable(window, cx);
                    }
                }
                "escape" => {
                    cx.stop_propagation();
                    if !this.close_create_variable_list(cx) {
                        this.cancel_create_variable(window, cx);
                    }
                }
                _ => {}
            }))
            .child(
                noshape_ui::narrow_header()
                    .child(noshape_ui::form_title(div()).child("Create variable"))
                    .child(div().id("cv-ok").map(|d| crate::ui_script::mark(d, || "button:cv-ok".into())).map(|d| noshape_ui::accept_box(d, blocked, false)).cursor_pointer().child(noshape_ui::accept_sign(crate::ui::glyph("check", 16., noshape_ui::role::text_on_accent()))).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.commit_create_variable(window, cx))))
                    .child(div().id("cv-cancel").map(|d| crate::ui_script::mark(d, || "button:cv-cancel".into())).map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., noshape_ui::role::text_refused()))).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.cancel_create_variable(window, cx)))),
            )
            .child(target)
            .child(kinds)
            .child(fields);
        // Beside the field: its top-left 4 px right of the field's right end, level with its top (live fields-gaps).
        div().absolute().top_0().right_0().size_0().child(deferred(anchored().offset(point(noshape_ui::menu_gap(4.), px(0.))).snap_to_window().child(popup)).with_priority(5)).into_any_element()
    }

    /// ✓: create the variable; the field then resolves.
    /// ✕ / Esc: back to the field with its text selected (bundle
    /// `focusControlAndSelectValue`).
    /// Esc outside the popup (nothing focused, or the dialog after its ✓ was clicked) closes an open Create variable
    /// popup only (live var45-undefined-selfref s14). False when none is open.
    pub(crate) fn escape_create_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.create_var.is_none() {
            return false;
        }
        self.cancel_create_variable(window, cx);
        true
    }

    fn cancel_create_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_create_variable_list(cx);
        let Some(c) = self.create_var.take() else { return };
        // Closed by ✓ or Esc, the popup leaves no query field active (live var45-create-from-field s9, vs45-errors s46).
        self.idle_query = self.active_query.take();
        // The field keeps the unknown variable as typed and applied, its feature failing on it (live vs45-errors s47:
        // Depth "#a" pink, the title red), its text selected.
        if let Some(st) = self.field_state(&c.path) {
            st.update(cx, |s, cx| s.focus(window, cx));
            if !self.apply_on_enter(&c.path, &st, window, cx) {
                st.update(cx, |s, cx| s.select_all(window, cx));
            }
            // A second Esc gives the field its text from before (live vs45-errors s48: "#a" back to "10 mm").
            if let Some(before) = c.before {
                st.update(cx, |s, _| s.set_escape_text(before.into(), window));
            }
            self.flush_typed(cx);
        }
        cx.notify();
    }

    /// Enter in a quantity field with new text takes the value over, selected, and the popup stays; the next Enter creates
    /// the variable (live hm1229-var-infield s107, s111).
    fn apply_create_variable_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(c) = &mut self.create_var else { return false };
        let Some(dim) = c.dim() else { return false };
        let focused = [&c.value, &c.min, &c.max].into_iter().position(|st| st.read(cx).focus_handle(cx).is_focused(window));
        let Some(i) = focused else { return false };
        let st = [&c.value, &c.min, &c.max][i].clone();
        let text = st.read(cx).value().to_string();
        if c.applied[i] == text || noshape_units::evaluate_as(&text, dim, &self.units, &self.variables).is_err() {
            return false;
        }
        let text = crate::quantity_field::commit_text(&text, dim, &self.units, &self.variables);
        c.applied[i] = text.clone();
        self.quiet_text = Some(text.clone());
        st.update(cx, |s, cx| {
            s.set_value(text, window, cx);
            s.select_all(window, cx);
        });
        cx.notify();
        true
    }

    fn commit_create_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(v) = self.take_create_variable(window, cx) {
            cx.emit(DialogEvent::CreateVariable(v));
        }
    }

    /// Closes the Create variable popup as its ✓ does, returning the variable to create.
    pub(crate) fn take_create_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<NewVariable> {
        // ✓ does nothing while a field is in error (bundle `disableSave`).
        if self.create_var.as_ref().is_some_and(|c| c.name_error(cx).is_some() || c.range_error(&self.units, cx).is_some() || c.value_errors(&self.units, &self.variables, cx).contains(&true)) {
            return None;
        }
        self.close_create_variable_list(cx);
        let c = self.create_var.take()?;
        self.idle_query = self.active_query.take();
        let name = c.name.read(cx).value().trim().trim_start_matches('#').to_string();
        let value = c.value.read(cx).value().to_string();
        let kind = if c.configuration { CREATE_CONFIG_KINDS[c.config_kind].0 } else { CREATE_VAR_KINDS[c.kind].0 };
        if let Some(dim) = match kind {
            "LENGTH" => Some(noshape_units::Dim::LENGTH),
            "ANGLE" => Some(noshape_units::Dim::ANGLE),
            "NUMBER" | "INTEGER" | "REAL" => Some(noshape_units::Dim::UNITLESS),
            _ => None,
        } && let Ok(q) = noshape_units::evaluate_as(&value, dim, &self.units, &self.variables)
        {
            self.variables.insert(name.clone(), q);
        }
        // Live (behaviours 4279 "Bare number: the unit is appended"; VAR-BARE-UNIT): "12" in a Length becomes
        // "12 mm", as any committed field.
        let value = match kind {
            "LENGTH" => crate::quantity_field::commit_text(&value, noshape_units::Dim::LENGTH, &self.units, &self.variables),
            "ANGLE" => crate::quantity_field::commit_text(&value, noshape_units::Dim::ANGLE, &self.units, &self.variables),
            _ => value,
        };
        let range = (c.configuration && kind != "TEXT").then(|| (c.min.read(cx).value().to_string(), c.max.read(cx).value().to_string()));
        // The field keeps `#name` (renamed when the popup's name changed) and
        // gets the focus back, the caret at its end (bundle `insertVariableName`; live var45-create-from-field s10).
        if let Some(st) = self.field_state(&c.path) {
            let text = st.read(cx).value().to_string();
            let text = noshape_model::variable_table::rename_in_expr(&text, &c.initial, &name);
            st.update(cx, |s, cx| {
                let end = text.len();
                s.set_value(text.clone(), window, cx);
                s.focus(window, cx);
                s.set_selected_range(end..end, cx);
            });
            self.on_text_changed(&c.path, text, cx);
        }
        let v = NewVariable { name, kind, value, description: c.description.read(cx).value().to_string(), configuration: c.configuration, range };
        self.changed(cx);
        cx.notify();
        Some(v)
    }

    fn on_text_changed(&mut self, path: &str, text: String, cx: &mut Context<Self>) {
        if self.set_text_value(path, text) {
            self.changed(cx);
            cx.notify();
        }
    }

    /// The preview re-runs for typed text only when the field commits (Tab,
    /// a click away, Enter): live s2 "Typing does not update the preview".
    fn flush_typed(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.typed_pending) {
            self.changed(cx);
        }
    }

    /// A shown number field whose value doesn't evaluate as its type (a
    /// wrong type, a bad expression, an unknown variable): its id and live's
    /// message for it.
    pub fn value_error(&self, _cx: &App) -> Option<(&'static str, String)> {
        self.value_errors().next()
    }

    fn value_errors(&self) -> impl Iterator<Item = (&'static str, String)> + '_ {
        self.eval_errors(|_, typed| typed.to_string())
    }

    /// Each shown number field's `text` that doesn't evaluate as its type,
    /// with live's message for it.
    fn eval_errors<'a>(&'a self, text: impl Fn(&str, &str) -> String + 'a) -> impl Iterator<Item = (&'static str, String)> + 'a {
        self.ty.params.iter().filter(|s| s.is_visible(&self.feature.params)).filter_map(move |s| {
            let ParamKind::Num(n) = &s.kind else { return None };
            let Some(ParamValue::Expr(e)) = self.feature.params.get(s.id) else { return None };
            let text = text(s.id, &e.text);
            if text.trim().is_empty() {
                return None;
            }
            match noshape_units::evaluate_as(&text, n.kind.dim(), &self.units, &self.variables) {
                Err(err) => Some((s.id, crate::quantity_field::eval_message(&err))),
                // Live (behaviours "psui (2026-10-27, P1) DIALOG-OK-STATE"): an integer out of range is a parameter
                // error too; a length or real out of range isn't (live 1722: ✓ stays enabled, `range_invalid`).
                Ok(_) if n.kind == noshape_model::params::NumKind::Integer && self.out_of_range(s.id, &text) => Some((s.id, self.range_message(s.id, &text))),
                Ok(_) => None,
            }
        })
    }

    /// The hover text of a value out of its field's range. Live: a count reads "Enter an integer value between 1 and
    /// 2500. Current value is 0."; another quantity "Enter a value between 0.0100 and 500000.  Current value is 0." (two
    /// spaces) in the field's units, only its bounds to 3 significant digits (errors-1123: flange, hem, shell, fillet,
    /// chamfer 0, draft 90; live/skasm/out-of-range-1123: "… Current value is 1000000000.").
    pub(crate) fn range_message(&self, path: &str, text: &str) -> String {
        let Some(ParamKind::Num(n)) = self.spec_for_path(path).map(|s| &s.kind) else { return crate::quantity_field::INVALID_TIP.to_string() };
        if n.kind != noshape_model::params::NumKind::Integer {
            let dim = n.kind.dim();
            let f = self.units.si_factor(dim);
            let v = noshape_units::evaluate_as(text, dim, &self.units, &self.variables).map(|q| q.value / f).unwrap_or(0.0);
            return format!("Enter a value between {} and {}.  Current value is {}.", noshape_units::bound_digits(n.min / f), noshape_units::bound_digits(n.max / f), noshape_units::format_number(v, 6));
        }
        let v = noshape_units::evaluate_as(text, noshape_units::Dim::UNITLESS, &self.units, &self.variables).map(|q| q.value).unwrap_or(0.0);
        let shown = if v.fract() == 0.0 { format!("{}", v as i64) } else { noshape_units::format_number(v, 3) };
        format!("Enter an integer value between {} and {}. Current value is {shown}.", n.min as i64, n.max as i64)
    }

    /// A number field's applied text: what Enter or leaving the field last
    /// committed. Live (ui-var2/02-07): the title, the row, the pink field
    /// and ✓ follow it, never the text being typed.
    fn applied_text(&self, id: &str, typed: &str) -> String {
        if self.inputs.contains_key(id) { self.baselines.get(id).cloned().unwrap_or_else(|| typed.to_string()) } else { typed.to_string() }
    }

    /// A shown number field whose applied value is out of its range: Enter commits nothing (live errors-1123: Hole
    /// depth 0, a flange length 0; the title keeps the last valid value). An array entry's names its array (live
    /// iso72-location-out s13: Location 1.5, ✓ off).
    pub fn range_error(&self) -> Option<&'static str> {
        let out = |path: &str, v: Option<&ParamValue>| {
            matches!(v, Some(ParamValue::Expr(e)) if { let t = self.applied_text(path, &e.text); !t.trim().is_empty() && self.out_of_range(path, &t) })
        };
        let entry_out = |arr: &'static str, item: &[ParamSpec]| {
            self.feature.params.array(arr).iter().enumerate().any(|(k, it)| {
                let v = self.entry_values(arr, k);
                item.iter().any(|p| matches!(p.kind, ParamKind::Num(_)) && p.is_visible(&v) && out(&item_path(arr, k, p.id), it.get(p.id)))
            })
        };
        let found = self.ty.params.iter().filter(|s| s.is_visible(&self.feature.params)).find(|s| match &s.kind {
            ParamKind::Num(_) => out(s.id, self.feature.params.get(s.id)),
            ParamKind::Array { item, .. } => entry_out(s.id, item),
            _ => false,
        });
        found.map(|s| s.id)
    }

    /// The title is red: an error, a warning drawn as one or a value not applied (its new row is red too: live
    /// mistake-hole-tapped-blind-5-inconsistent s8).
    pub fn title_red(&self) -> bool {
        self.applied_value_error().is_some() || self.title_status().as_ref().is_some_and(status_reads_red)
    }

    /// The status the title (and the feature's row while the dialog is open) shows: the regeneration's, or "A
    /// parameter value is not valid." for an applied value of the wrong type or out of range.
    pub fn title_status(&self) -> Option<(FeatureStatus, String)> {
        // A value out of range (live 1722, L55; errors-1123 count 0): the title appends " A parameter value is not
        // valid." to its message ("…properly:  A parameter value is not valid." with none).
        if self.range_error().is_some() {
            let base = self.status.as_ref().map(|s| s.1.clone()).filter(|m| m != VALUE_NOT_VALID).unwrap_or_default();
            return Some((FeatureStatus::Error, format!("{base} {VALUE_NOT_VALID}")));
        }
        if self.applied_value_error().is_some() {
            return Some((FeatureStatus::Error, VALUE_NOT_VALID.to_string()));
        }
        // An error naming value fields appends it too (live2 custom-feature-1118 b4: "…: Probe failure on purpose A
        // parameter value is not valid."; Revolute limits, Linear pattern distance); one naming only selection
        // fields doesn't (Hole's "No hole points selected.", live2 pattern-hole-1118 y), nor one naming a checkbox
        // (live errors-1123 lp-feat-off: Reapply features, "Could not create all instances…").
        // A list of selections counts as a selection field (live errors-1123 loft empty: "Select profiles in order from
        // start to finish." alone).
        let pick = |p: &ParamSpec| match &p.kind {
            ParamKind::Query { .. } | ParamKind::Bool { .. } => true,
            ParamKind::Array { item, .. } => item.iter().any(|i| matches!(i.kind, ParamKind::Query { .. })),
            _ => false,
        };
        if let Some((FeatureStatus::Error, msg)) = self.status.as_ref().filter(|s| self.faulty.iter().any(|f| !self.spec_for_path(f).is_some_and(pick)) && !s.1.ends_with(VALUE_NOT_VALID)) {
            return Some((FeatureStatus::Error, format!("{msg} {VALUE_NOT_VALID}")));
        }
        self.status.clone()
    }

    /// A committed number of the wrong type ("10 deg" for a depth): no undo step (live).
    pub fn has_invalid_value(&self) -> bool {
        self.eval_errors(|_, text| text.to_string()).next().is_some()
    }

    /// A menu item's click leaves the keyboard outside the dialog (live ui-parity dialog-query-rclick-clear-all: after
    /// Clear all nothing has the focus), once the closing menu has given it back.
    fn leave_keyboard_after_menu(view: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let view = view.clone();
        window.defer(cx, move |_, cx| {
            view.update(cx, |this, cx| {
                this.keyboard_left = true;
                cx.emit(DialogEvent::LeaveFocus { forward: false });
            })
        });
    }

    /// The dialog counts as edited (a new feature's preselection).
    pub(crate) fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Whether ✓ is disabled (live `canSubmit`): until the dialog is dirty (an edit, or a regeneration without an
    /// error), and while an applied value doesn't evaluate or is out of its range (live errors-1123 shell-zero-n-dlg).
    pub(crate) fn ok_blocked(&self) -> bool {
        self.applied_value_error().is_some() || self.range_error().is_some() || !self.dirty || self.number_field_failed()
    }

    /// Whether ✓ (or Enter) keeps the dialog open on the regeneration's status.
    pub(crate) fn accept_refused(&self) -> bool {
        self.status.as_ref().is_some_and(|(_, m)| ACCEPT_REFUSED.contains(&m.as_str()))
    }

    /// A number field the regeneration's error names (live hem-type-tear-drop: Total length too short, ✓ off; every
    /// recorded red number field has ✓ off).
    fn number_field_failed(&self) -> bool {
        self.faulty.iter().any(|f| self.spec_for_path(f).is_some_and(|s| matches!(s.kind, ParamKind::Num(_))) && self.field_error(f).is_some())
    }

    fn applied_value_error(&self) -> Option<(&'static str, String)> {
        self.eval_errors(|id, typed| self.applied_text(id, typed)).next()
    }

    /// The feature as its title shows it: each number field's applied
    /// value, or its last valid one while that is of the wrong type (live
    /// ui-var/03: "#d = 0 mm").
    fn shown_feature(&self) -> Feature {
        let mut f = self.feature.clone();
        // Typed text shows in the title and row once committed (live ui-parity new-variable-then-use-at-once: "#? =
        // 0 mm" while the name is typed).
        for s in self.ty.params.iter().filter(|s| matches!(s.kind, ParamKind::Text { .. })) {
            let Some(ParamValue::Text(t)) = self.feature.params.get(s.id) else { continue };
            let applied = self.applied_text(s.id, t);
            if applied != *t {
                f.params.set(s.id, ParamValue::Text(applied));
            }
        }
        for s in self.ty.params.iter().filter(|s| matches!(s.kind, ParamKind::Num(_))) {
            let Some(ParamValue::Expr(e)) = self.feature.params.get(s.id) else { continue };
            let applied = self.applied_text(s.id, &e.text);
            let text = if self.out_of_range(s.id, &applied) || self.eval_errors(|_, _| applied.clone()).any(|(id, _)| id == s.id) { self.valid_texts.get(s.id).cloned().unwrap_or(applied) } else { applied };
            if text != e.text {
                let mut e = e.clone();
                e.text = text;
                f.params.set(s.id, ParamValue::Expr(e));
            }
        }
        // An array entry's number out of its range previews its last valid value too (live iso72-location-out s13:
        // the curve stays at Location 0.5 while 1.5 is in the field).
        for EntryNumber { path, applied, arr, k, id, .. } in self.entry_numbers() {
            if !self.out_of_range(&path, &applied) {
                continue;
            }
            let Some(valid) = self.valid_texts.get(&path) else { continue };
            if let Some(ParamValue::Array(items)) = f.params.0.get_mut(arr)
                && let Some(ParamValue::Expr(e)) = items.get_mut(k).and_then(|it| it.0.get_mut(id))
            {
                e.text = valid.clone();
                e.cached = None;
            }
        }
        f
    }

    /// Each shown array entry's number field: its path, applied text and spec.
    fn entry_numbers(&self) -> Vec<EntryNumber> {
        let mut out = Vec::new();
        for s in self.ty.params.iter().filter(|s| s.is_visible(&self.feature.params)) {
            let ParamKind::Array { item, .. } = &s.kind else { continue };
            for (k, it) in self.feature.params.array(s.id).iter().enumerate() {
                let v = self.entry_values(s.id, k);
                for p in item.iter().filter(|p| p.is_visible(&v)) {
                    let (ParamKind::Num(n), Some(ParamValue::Expr(e))) = (&p.kind, it.get(p.id)) else { continue };
                    let path = item_path(s.id, k, p.id);
                    let applied = self.applied_text(&path, &e.text);
                    out.push(EntryNumber { path, applied, spec: *n, arr: s.id, k, id: p.id });
                }
            }
        }
        out
    }

    /// The feature as the list shows its row and the preview makes it while the dialog is open.
    pub fn row_feature(&self) -> Feature {
        self.with_whole_sketches(self.shown_feature())
    }

    /// The feature as ✓ stores it.
    pub fn stored_feature(&self) -> Feature {
        self.with_whole_sketches(self.feature.clone())
    }

    /// `f` with each sketch picked from its row as the sketch itself, where all its regions are still picked
    /// ([`keeps_whole_sketches`]). The dialog holds its regions.
    fn with_whole_sketches(&self, mut f: Feature) -> Feature {
        if f.params.is("domain", "FLAT") {
            return f;
        }
        for s in self.ty.params.iter().filter(|s| keeps_whole_sketches(self.ty.id, s.id)) {
            let mut refs = f.params.query(s.id).to_vec();
            for sketch in &self.kept_whole {
                let row = (self.sketch_row_regions)(*sketch);
                let Some(at) = refs.iter().position(|r| row.contains(r)).filter(|_| row.iter().all(|r| refs.contains(r))) else { continue };
                refs.retain(|r| !row.contains(r));
                refs.insert(at, Reference::Sketch(*sketch));
            }
            if refs != f.params.query(s.id) {
                f.params.set(s.id, ParamValue::Query(refs));
            }
        }
        f
    }

    /// The stored feature's whole sketches as the regions they have now.
    pub fn open_whole_sketches(&mut self) {
        let mut whole = std::collections::HashSet::new();
        for s in self.ty.params.iter().filter(|s| keeps_whole_sketches(self.ty.id, s.id)) {
            let mut refs: Vec<Reference> = Vec::new();
            for r in self.feature.params.query(s.id) {
                let row = match r {
                    Reference::Sketch(sketch) => (self.sketch_row_regions)(*sketch),
                    _ => Vec::new(),
                };
                if let (Reference::Sketch(sketch), false) = (r, row.is_empty()) {
                    whole.insert(*sketch);
                    refs.extend(row);
                } else {
                    refs.push(r.clone());
                }
            }
            if !whole.is_empty() {
                self.feature.params.set(s.id, ParamValue::Query(refs));
            }
        }
        self.kept_whole = whole;
    }

    /// The text Esc puts back in a number field whose applied value is in error (blamed by the regeneration, out of
    /// range or not evaluating): its last good one. None when the field is fine or has none.
    fn good_text_for_escape(&self, path: &str, state: &Entity<InputState>, cx: &App) -> Option<String> {
        let text = state.read(cx).value().to_string();
        let applied = self.baselines.get(path).is_none_or(|b| *b == text);
        let blamed = self.field_error(path).is_some() && matches!(self.status, Some((FeatureStatus::Error, _)));
        let invalid = blamed || self.out_of_range(path, &text) || self.value_errors().any(|(id, _)| id == path);
        self.good_texts.get(path).filter(|g| applied && invalid && **g != text).cloned()
    }

    /// A second Enter on a value of the wrong type keeps the dialog open
    /// and puts the field's last valid value back, still pink (live
    /// ui-var/09). False when `path` holds no such value.
    fn refuse_invalid_enter(&mut self, path: &str, state: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((id, _)) = self.value_errors().find(|(id, _)| *id == path) else { return false };
        let Some(text) = self.valid_texts.get(id).cloned() else { return true };
        state.update(cx, |s, cx| {
            s.set_value(text, window, cx);
            s.select_all(window, cx);
        });
        cx.notify();
        true
    }

    /// A field's text into the feature's value (no preview update); false
    /// when the field isn't a number, checkbox expression or text.
    /// The stored value `typed` (the field's text at its commit) types again, if so (see `typed_over`).
    fn stored_retyped(&mut self, path: &str, typed: &str) -> Option<ParamValue> {
        self.typed_over.remove(path).filter(|v| matches!(v, ParamValue::Expr(e) if e.text.trim() == typed.trim()))
    }

    /// `v` back in the field at `path`. A preview already run on the text it replaces (a cleared field's empty value,
    /// regenerated before the Blur arrives) runs again: its error would stay on the field (live
    /// ev1212-extrude-edit-depth-cleared-then-escape s8: Depth back to 10 mm, not pink).
    fn put_back(&mut self, path: &str, v: ParamValue) {
        let Some((vals, id)) = self.values_for_path_mut(path) else { return };
        let other = vals.get(&id) != Some(&v);
        let parses = matches!(&v, ParamValue::Expr(e) if noshape_units::parse(&e.text).is_ok());
        vals.set(&id, v);
        // The emptied box's own parse error goes with it (same take, s8-s11: ok).
        if parses {
            self.parse_errors.remove(path);
        }
        self.typed_pending |= other;
    }

    fn set_text_value(&mut self, path: &str, text: String) -> bool {
        let Some(spec) = self.spec_for_path(path) else { return false };
        self.user_set.insert(path.to_string());
        let v = match spec.kind {
            ParamKind::Num(_) | ParamKind::Bool { .. } => {
                match noshape_units::parse(&text) {
                    Ok(_) => {
                        self.parse_errors.remove(path);
                    }
                    Err(e) => {
                        self.parse_errors.insert(path.to_string(), e.to_string());
                    }
                }
                ParamValue::Expr(noshape_units::ExprValue::new(text))
            }
            ParamKind::Text { .. } => ParamValue::Text(text),
            _ => return false,
        };
        if let Some((vals, id)) = self.values_for_path_mut(path) {
            let old = vals.get(&id).filter(|o| matches!(o, ParamValue::Expr(_))).cloned();
            vals.set(&id, v);
            if let Some(old) = old {
                self.typed_over.entry(path.to_string()).or_insert(old);
            }
        }
        // A Hole size the user types is theirs, the schema's 5 mm too: off the Standard's it reads "Parameters have
        // been overridden" (as the ops' hole_standard).
        if self.feature.type_id == "hole" && noshape_model::features::hole_tables::HOLE_TABLE_DIMENSIONS.contains(&path) {
            self.feature.params.set(noshape_model::features::hole_tables::TABLE_SYNCED_PARAM, ParamValue::Bool(true));
        }
        true
    }

    // ------------------------------------------------------------ render helpers

    /// The pixel height of a row live lays out `h` px tall. Chrome keeps
    /// fractional rows (17.33 px label lines: 26.33 px empty selection
    /// fields, 27.33 px checkbox rows) and snaps each top to the pixel grid;
    /// gpui rounds an authored length first. Placing every fractional row
    /// from the running unrounded position gives live's 27/28 px steps
    /// (dom/dialog-extrude-new: checkbox rows at 254.3, 281.7, 309, 336.3,
    /// 363.7 → tops 254, 282, 309, 336, 364). Whole-pixel rows don't move the
    /// phase, so only fractional rows call this, in render order.
    /// Heights in Chrome's layout units (1/64 px): 17.33 px lines floor to
    /// 17.328125.
    fn live_h(&self, h: f32) -> f32 {
        let y = self.live_y.get();
        self.live_y.set(y + h);
        (y + h).round() - y.round()
    }

    /// Entry `i` of array `arr` with the feature's values around it (FeatureScript reads `definition.isAsymmetric`
    /// inside its item loops); the entry's win.
    fn entry_values(&self, arr: &str, i: usize) -> ParamValues {
        let mut v = self.feature.params.clone();
        v.0.shift_remove(arr);
        for (k, x) in self.feature.params.array(arr).get(i).map(|it| it.0.clone()).unwrap_or_default() {
            v.0.insert(k, x);
        }
        v
    }

    fn render_params(&mut self, specs: &'static [ParamSpec], prefix: Option<(&'static str, usize)>, more: Vec<AnyElement>, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let values: ParamValues = match prefix {
            None => self.feature.params.clone(),
            Some((arr, i)) => self.entry_values(arr, i),
        };
        // Items of a driven array show their driving (first) query in the array's field; their other queries stay
        // (Fill's Adjacent faces, live fl91-curvature-front s24). An opened COLLAPSE_ARRAY_ITEMS entry shows the
        // driving one again inside (live psui-loft-01: Loft's profile, "Faces and sketch regions").
        let driven = prefix.is_some_and(|(arr, _)| self.ty.params.iter().any(|p| p.id == arr && p.hints.has(Hints::DRIVEN_QUERY) && !p.hints.has(Hints::COLLAPSE_ARRAY_ITEMS)));
        let driver = driven.then(|| specs.iter().find(|p| matches!(p.kind, ParamKind::Query { .. })).map(|p| p.id)).flatten();
        // Rows with their group depth (indented once the next row is known).
        let mut rows: Vec<(AnyElement, usize, bool)> = Vec::new();
        let mut i = 0;
        // Open groups, outermost first: the header and whether it is expanded.
        // Groups nest (Sheet metal model's Selections holds Extrude's
        // Second end position group); a param belongs to a group while
        // turning the header off would hide it.
        let mut groups: Vec<(&'static str, bool)> = Vec::new();
        let (mut prev_query, mut prev_depth) = (false, 0);
        while i < specs.len() {
            let s = &specs[i];
            i += 1;
            if !s.is_visible(&values) || driver == Some(s.id) {
                continue;
            }
            let path = match prefix {
                None => s.id.to_string(),
                Some((arr, idx)) => item_path(arr, idx, s.id),
            };
            // Collapsed group: skip its params (those shown only while the
            // header is checked). The first param that doesn't depend on the
            // header ends the group (Extrude's Symmetric and Draft follow the
            // Starting offset group).
            let depends_on = |header: &str| {
                let mut off = values.clone();
                off.set(header, ParamValue::Bool(false));
                !s.is_visible(&off)
            };
            while groups.last().is_some_and(|g| !depends_on(g.0)) {
                groups.pop();
            }
            if groups.iter().any(|g| !g.1) {
                continue;
            }
            let depth = groups.len();
            // Gather trailing flip toggles that belong on this row.
            let mut trailing: Vec<&'static ParamSpec> = Vec::new();
            let mut companion: Option<&'static ParamSpec> = None;
            if s.hints.has(Hints::FIRST_IN_ROW) && s.hints.has(Hints::DISPLAY_SHORT) && i < specs.len() {
                let n = &specs[i];
                if n.hints.has(Hints::DISPLAY_SHORT) && n.is_visible(&values) {
                    companion = Some(n);
                    i += 1;
                }
            }
            while i < specs.len() {
                let n = &specs[i];
                let is_flip = n.hints.has(Hints::OPPOSITE_DIRECTION) || n.hints.has(Hints::OPPOSITE_DIRECTION_CIRCULAR);
                if is_flip && matches!(n.kind, ParamKind::Bool { .. }) {
                    if n.is_visible(&values) {
                        trailing.push(n);
                    }
                    i += 1;
                } else if !n.is_visible(&values) && specs[i + 1..].iter().find(|x| x.is_visible(&values)).is_some_and(|x| x.hints.has(Hints::OPPOSITE_DIRECTION) || x.hints.has(Hints::OPPOSITE_DIRECTION_CIRCULAR)) {
                    // A hidden param between a row and its flip (Plane: Angle
                    // between Offset distance and Opposite direction).
                    i += 1;
                } else {
                    break;
                }
            }
            let row = if s.hints.has(Hints::PRIMARY_AXIS) {
                // Live (dom/dialog-mate-connector.txt): Flip primary axis and
                // the next "Reorient secondary axis" are one row of 26 px icon
                // buttons.
                let next_axis = specs.get(i).filter(|n| n.hints.has(Hints::MATE_CONNECTOR_AXIS_TYPE) && n.is_visible(&values));
                if next_axis.is_some() {
                    i += 1;
                }
                Some(self.render_axis_buttons(s, &path, next_axis, &values, prefix, cx))
            } else {
                self.render_param(ParamRow { s, path: &path, values: &values, companion, trailing: &trailing, prefix }, window, cx)
            };
            // Configure features mode: a click on a top-level number,
            // checkbox, choice or selection configures it at once (live psb
            // 10-21 g: no outline before; the dialog stays open).
            let can_configure = prefix.is_none() && matches!(s.kind, ParamKind::Num(_) | ParamKind::Bool { .. } | ParamKind::Enum { .. } | ParamKind::Query { .. }) && !s.hints.has(Hints::UNCONFIGURABLE);
            let configurable = self.configure_mode && can_configure;
            let is_configured = prefix.is_none() && self.configured.contains(s.id);
            // Right-click (live): numbers and choices "Configure" /
            // "Unconfigure"; selections "Clear all" first (their pick rows
            // have it too); checkboxes keep "Convert to expression" (+
            // "Unconfigure"), in their own menu.
            let menu = !self.configure_mode && self.configurable_inputs && can_configure && !matches!(s.kind, ParamKind::Bool { .. });
            let row = row.map(|r| {
                let pid = s.id.to_string();
                let row_id = format!("row-{pid}");
                let mut el = div().id(SharedString::from(format!("cfg-{pid}"))).debug_selector(move || row_id).child(r);
                if is_configured {
                    // Live: no "Configured" tag on a checkbox row; a 2 px dotted outline round the row (live2
                    // config.json dialogMarker, configured-field.png: #fab601 dots 2 px apart).
                    el = el.relative().child(noshape_app_core::dotted::dotted_outline(noshape_ui::role::border_editing(), 2.));
                    if !matches!(s.kind, ParamKind::Bool { .. }) {
                        el = el.tooltip(crate::ui::tooltip("Configured"));
                    }
                }
                if configurable {
                    // Capture phase: the control under the click (a checkbox,
                    // a select) must not change its own value (qa5 C2).
                    let pid = pid.clone();
                    el = el.cursor_pointer().capture_any_mouse_down(cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                        if e.button == MouseButton::Left {
                            cx.stop_propagation();
                            cx.emit(DialogEvent::ConfigureParam(pid.clone()));
                        }
                    }));
                }
                if menu {
                    let view = cx.entity();
                    let query = matches!(s.kind, ParamKind::Query { .. });
                    let field_path = path.clone();
                    let path = path.clone();
                    let build = move |m: crate::os_menu::OsMenu, window: &mut Window, cx: &mut Context<crate::os_menu::OsMenu>| {
                        // The menu takes the press before the field's own handler: give the field the keyboard, its text
                        // all selected, before it opens (live config-depth-configure: "Depth", [0, 5]).
                        if !query && let Some(st) = view.read(cx).inputs.get(&field_path).cloned() {
                            st.update(cx, |s, cx| {
                                window.focus(&s.focus_handle(cx), cx);
                                s.select_all(window, cx);
                            });
                        }
                        let mut m = m;
                        if query {
                            let (v, p) = (view.clone(), path.clone());
                            m = m.item(crate::os_menu::OsMenuItem::new("Clear all").on_click(move |_, window, cx| {
                                v.update(cx, |this, cx| {
                                    this.set_value(&p, ParamValue::Query(Vec::new()), cx);
                                    cx.emit(DialogEvent::HoverRef(None));
                                });
                                Self::leave_keyboard_after_menu(&v, window, cx);
                            }));
                        }
                        configure_items(m, &view, &pid, is_configured)
                    };
                    // Over a number field the menu wins over the input's own
                    // Cut / Copy / Paste (live: none); pick rows keep theirs.
                    el = if query { el.os_context_menu(build) } else { el.os_context_menu_over_inputs(build) };
                }
                el.into_any_element()
            });
            if s.hints.has(Hints::GROUP_HEADER) {
                groups.push((s.id, values.bool(s.id) && !self.collapsed_groups.contains(&path)));
            }
            if let Some(row) = row {
                let is_query = matches!(s.kind, ParamKind::Query { .. }) || s.hints.has(Hints::DRIVEN_QUERY);
                if prev_query && !is_query {
                    // Live (`os-param-requires-margin`): 5 px under the last
                    // field, inside its group.
                    rows.extend(noshape_ui::form_selection_gap().map(|g| (g, prev_depth, false)));
                }
                (prev_query, prev_depth) = (is_query, depth);
                rows.push((row, depth, matches!(s.kind, ParamKind::Bool { .. }) && !s.hints.has(Hints::BUTTON)));
                if prefix.is_none() && s.id == "name"
                    && let Some(row) = self.render_update_references(window, cx)
                {
                    rows.push((row, depth, true));
                }
            }
        }
        // Live (dialogs/mirror, delete-part): a query field ending the
        // dialog keeps its 5 px bottom margin.
        if prev_query && prefix.is_none() {
            rows.extend(noshape_ui::form_selection_gap().map(|g| (g, prev_depth, false)));
        }
        rows.extend(more.into_iter().map(|row| (row, 0, true)));
        // Live (extrude-24, dom/dialog-fillet-partial `os-param-group-indent`):
        // each group level indents its params 20 px with a 1 px `#d7d7d7`
        // guide 8 px in, under the expander; on the group's last row the
        // guide ends in a 10 px foot (`node-indent-line-end`).
        let depths: Vec<usize> = rows.iter().map(|r| r.1).collect();
        let items: Vec<bool> = rows.iter().map(|r| r.2).collect();
        let gap = noshape_ui::t().form.gap;
        rows.into_iter()
            .enumerate()
            .map(|(k, (row, depth, item))| {
                let next = depths.get(k + 1).copied().unwrap_or(0);
                let row = (0..depth).rev().fold(row, |r, level| {
                    div()
                        .relative()
                        .pl(noshape_ui::spaced(20.))
                        .child(
                            div()
                                .debug_selector(move || format!("group-line-{k}-{level}"))
                                .absolute()
                                .left(noshape_ui::spaced(8.))
                                .top_0()
                                .bottom(px(if level < next { -gap } else { 0. }))
                                .w(noshape_ui::hairline())
                                .bg(noshape_ui::role::border_subtle()),
                        )
                        .when(level >= next, |d| d.child(noshape_ui::group_tick(div().absolute().left(noshape_ui::spaced(3.)).bottom_0().w(noshape_ui::spaced(10.)).h(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle()))))
                        .child(r)
                        .into_any_element()
                });
                if !item {
                    return row;
                }
                noshape_ui::form_item(row, gap, k > 0 && items[k - 1], items.get(k + 1).copied().unwrap_or(false))
            })
            .collect()
    }

    /// Mate connector's axis row: the primary axis flip (its arrow shows the
    /// current direction) and the secondary axis button, which steps
    /// through the options.
    fn render_axis_buttons(&mut self, flip: &'static ParamSpec, path: &str, axis: Option<&'static ParamSpec>, values: &ParamValues, prefix: Option<(&'static str, usize)>, cx: &mut Context<Self>) -> AnyElement {
        let on = values.bool(flip.id);
        let fpath = path.to_string();
        let button = |id: String, icon: &'static str, tip: &'static str, cx: &mut Context<Self>| {
            div()
                .id(SharedString::from(id))
                .size(noshape_ui::md(26.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .border_b_1()
                .border_color(gpui_kit::transparent_black())
                .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band()))))
                .map(|d| noshape_ui::pane_flip(d, false))
                // Live (dom dialog-*.txt): flip icons are 20 x 19 svgs, the sprite at 19 px.
                .child(crate::assets::icon(icon, 19., cx))
                .tooltip(crate::ui::tooltip(tip))
        };
        // Live: the flip toggle is a Tab stop (Space / Enter press it).
        let flip_focus = self.tab_stop(&format!("axisflip:{path}"), cx);
        // Live's runner finds it as "Opposite direction" by its icon (mc95-flip s12), and as the dialog's k-th flip.
        let marks = (format!("flip-icon:{path}"), format!("button:{}", crate::i18n::spec(flip.label)));
        let flip_btn = button(format!("axisflip-{path}"), if on { "flip-direction" } else { "flip-direction-opposite" }, flip.label, cx)
            .map(|d| crate::ui_script::mark(d, move || marks.1))
            .map(|d| crate::ui_script::mark_first(d, || "button:Opposite direction".to_string()))
            .map(|d| crate::ui_script::mark(d, move || marks.0))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            let cur = matches!(this.get_value(&fpath), Some(ParamValue::Bool(true)));
            this.set_value(&fpath, ParamValue::Bool(!cur), cx);
        }));
        let mut row = h_flex().ml(noshape_ui::spaced(-2.)).h(noshape_ui::md(28.)).items_end().child(Self::tab_stop_element(flip_btn, &flip_focus, Focus::Underline));
        if let Some(a) = axis {
            let apath = match prefix {
                None => a.id.to_string(),
                Some((arr, idx)) => item_path(arr, idx, a.id),
            };
            let options: Vec<&'static str> = match &a.kind {
                ParamKind::Enum { options, .. } => options.iter().map(|(id, _)| *id).collect(),
                _ => Vec::new(),
            };
            let cur = values.enum_(a.id).to_string();
            let turn_focus = self.tab_stop(&format!("axisturn:{path}"), cx);
            let turn = button(format!("axisturn-{path}"), "realign-mate-dialog", a.label, cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let at = options.iter().position(|o| *o == cur).unwrap_or(0);
                if let Some(next) = options.get((at + 1) % options.len().max(1)) {
                    this.set_value(&apath, ParamValue::Enum(next.to_string()), cx);
                }
            }));
            row = row.child(Self::tab_stop_element(turn, &turn_focus, Focus::Underline));
        }
        row.into_any_element()
    }

    /// A Tab stop for a dialog control. Onshape's Tab order (live
    /// behaviours.md "Keyboard, full Tab cycle"): faces list (focused on
    /// open) → End type select → flip → Depth → tolerance (±) → the
    /// checkboxes → Merge scope list → `?` help, then out of the dialog;
    /// the tab rows and ✓ / ✕ are skipped. Stops follow the paint (DOM) order.
    fn tab_stop(&mut self, key: &str, cx: &mut Context<Self>) -> FocusHandle {
        self.tab_stops.entry(key.to_string()).or_insert_with(|| cx.focus_handle().tab_stop(true)).clone()
    }

    /// A control's Tab stop (a click on it gives it the keyboard).
    #[cfg(test)]
    pub(crate) fn tab_stop_handle(&self, key: &str) -> Option<FocusHandle> {
        self.tab_stops.get(key).cloned()
    }

    /// The control with the keyboard: a Tab stop's key, or `in:<path>` for a text field.
    #[cfg(test)]
    pub(crate) fn focused_control(&self, window: &Window, cx: &App) -> Option<String> {
        let stop = self.tab_stops.iter().find(|(_, h)| h.is_focused(window)).map(|(k, _)| k.clone());
        let select = || self.selects.iter().find(|(_, s)| s.read(cx).has_focus(window)).map(|(p, _)| format!("sel:{p}"));
        stop.or_else(select).or_else(|| self.inputs.iter().find(|(_, st)| st.read(cx).focus_handle(cx).is_focused(window)).map(|(p, _)| format!("in:{p}")))
    }

    /// A text field's text and its selected part.
    #[cfg(test)]
    pub(crate) fn input_text(&self, path: &str, cx: &App) -> Option<(String, String)> {
        let st = self.inputs.get(path)?.read(cx);
        Some((st.value().to_string(), st.selected_value().to_string()))
    }

    /// Make `d` a Tab stop. Space activates it through `d`'s click handler
    /// (GPUI turns Space / Enter on the focused element into a keyboard
    /// click; a key handler of its own toggled a checkbox twice,
    /// SPACE-CHECKBOX). Focus looks (bundle CSS): icon buttons (`.os-param-icon-button:focus`)
    /// get a 2 px `#1651b0` bottom line (1 px border + 1 px inset shadow);
    /// checkboxes draw it on their box (`os_checkbox_focused`, so `Focus::Box`
    /// adds nothing here); the `?` link gets a ring.
    fn tab_stop_element(d: Stateful<Div>, h: &FocusHandle, look: Focus) -> Stateful<Div> {
        let blue: Hsla = noshape_ui::role::accent_fill().into();
        // Undo / Redo do nothing while a checkbox has the keyboard (live 1990 1.13: one just clicked); on a button they
        // step the dialog (live2 ev1212-extrude-edit-undo-in-dialog: Tab from Depth onto its tolerance button).
        let d = d.track_focus(h);
        let d = if matches!(look, Focus::Box) { d.on_action(|_: &crate::actions::Undo, _, cx| cx.stop_propagation()).on_action(|_: &crate::actions::Redo, _, cx| cx.stop_propagation()) } else { d };
        match look {
            Focus::Underline => noshape_ui::focus_ring(d, h, noshape_ui::shadow_underline(blue)),
            Focus::Ring => noshape_ui::focus_ring(d, h, noshape_ui::shadow_ring(blue, 1.5)),
            Focus::Box => d,
        }
    }

    /// The "Update all references" box's tick, when it shows (the edited Variable's name changed).
    pub(crate) fn update_references_shown(&self) -> Option<bool> {
        let (initial, on) = self.var_rename.as_ref()?;
        (self.feature.params.text("name").trim() != initial.trim()).then_some(*on)
    }

    /// The edited Variable's "Update all references" checkbox, under its Name once that changed (live skasm
    /// variables-1125 (1): ticked, the references follow; unticked they keep the old name).
    fn render_update_references(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let on = self.update_references_shown()?;
        let form = &noshape_ui::t().form;
        let focus = self.tab_stop("cb:name", cx);
        let cb = crate::ui::os_checkbox_focused(SharedString::from("var-update-refs"), div().flex_1().min_w_0().mr(noshape_ui::spaced(6.)).when(!noshape_ui::switches(), |d| d.truncate()).child("Update all references"), on, focus.is_focused(window))
            .when(!noshape_ui::switches(), |d| d.rounded(noshape_ui::corner(2.)))
            .debug_selector(|| "var-update-refs".into())
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                if let Some((_, on)) = &mut this.var_rename {
                    *on = !*on;
                }
                // The box takes the keyboard from the Name (live vd469-rename-used-noupdate s19: the box's input, read
                // with the Name's label).
                if let Some(h) = this.tab_stops.get("cb:name").cloned() {
                    window.focus(&h, cx);
                    this.keyboard_left = false;
                }
                cx.notify();
            }));
        let cb = crate::ui_script::mark(Self::tab_stop_element(cb, &focus, Focus::Box), || "checkbox:Update all references".into());
        Some(h_flex().w_full().ml(px(-form.bleed)).pr(px(form.toggle_end)).min_h(px(self.live_h(LIVE_CHECKBOX_ROW))).child(cb).into_any_element())
    }

    fn render_param(&mut self, row: ParamRow, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ParamRow { s, path, values, companion, trailing, prefix } = row;
        let form = &noshape_ui::t().form;
        // Onshape dialog field label: 13.33 px #666 (§3.9).
        let flips: Vec<AnyElement> = trailing
            .iter()
            .map(|f| {
                let fpath = match prefix {
                    None => f.id.to_string(),
                    Some((arr, idx)) => item_path(arr, idx, f.id),
                };
                let on = values.bool(f.id);
                let circular = f.hints.has(Hints::OPPOSITE_DIRECTION_CIRCULAR);
                // Live (dialogs/extrude-01, rib-01, draft-01): the button
                // shows the current direction (the arrow turns round), with
                // no pressed background. Unflipped, Onshape shows the art of
                // its *-opposite symbols (big arrow down-left; circular arrow
                // clockwise, dialogs/circular-pattern-01).
                let icon = match (circular, on) {
                    (true, false) => "flip-circular-opposite",
                    (true, true) => "flip-circular",
                    (false, false) => "flip-direction-opposite",
                    (false, true) => "flip-direction",
                };
                // A Tab stop like Onshape's `os-param-icon-button` (focused by a click or Tab: the 2 px blue bottom line;
                // Space does nothing, Enter commits the dialog: live flip-buttons-1124).
                let focus = self.tab_stop(&format!("flip:{fpath}"), cx);
                let p1 = fpath.clone();
                let toggle = move |this: &mut Self, path: &str, cx: &mut Context<Self>| {
                    let cur = matches!(this.get_value(path), Some(ParamValue::Bool(true)));
                    this.set_value(path, ParamValue::Bool(!cur), cx);
                };
                let el = div()
                    .id(SharedString::from(format!("flip-{fpath}")))
                    .debug_selector({
                        let sel = format!("flip-{fpath}");
                        move || sel
                    })
                    // A flip named "Opposite direction" takes the name only as the dialog's first flip: live's runner
                    // clicks the first (dr99-pl-flip s24: Draft's Switch face, not the angle's flip after it).
                    .map(|d| match f.label {
                        "Opposite direction" => crate::ui_script::mark_first(d, || "button:Opposite direction".to_string()),
                        l => crate::ui_script::mark(d, || format!("button:{}", crate::i18n::spec(l))),
                    })
                    // Live's runner finds a direction flip of its own name as "Opposite direction" too, the first one
                    // (fr58-angle-flip: Frame's Mirror across Y axis).
                    .map(|d| if circular || f.label == "Opposite direction" { d } else { crate::ui_script::mark_first(d, || "button:Opposite direction".to_string()) })
                    // Its k-th flip by `"index"` (mt64-flip2: Mutual trim's second Keep opposite side).
                    .map({
                        let fp = fpath.clone();
                        move |d| crate::ui_script::mark(d, || format!("flip-icon:{fp}"))
                    })
                    // Live flip-buttons-1124: hovered, a fill and a 1 px blue bottom line; the arrow cursor.
                    .map(|d| noshape_ui::side_button(d, false, true))
                    // Live (dom dialog-*.txt): flip icons are 20 x 19 svgs, the sprite at 19 px.
                    .child(crate::assets::icon(icon, 19., cx))
                    .tooltip(crate::ui::tooltip(f.label))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| toggle(this, &p1, cx)));
                Self::tab_stop_element(el, &focus, Focus::Underline).into_any_element()
            })
            .collect();

        let el: AnyElement = match &s.kind {
            ParamKind::Sketch => return None,
            // A checkbox converted to an expression (Onshape "Convert to
            // expression"): a text field; right-click > Convert to checkbox.
            ParamKind::Bool { .. } if matches!(values.get(s.id), Some(ParamValue::Expr(_))) => {
                let e = self.render_inline_value(s, path, values, window, cx)?;
                let view = cx.entity();
                let p2 = path.to_string();
                h_flex()
                    .id(SharedString::from(format!("bexpr-{path}")))
                    .gap(noshape_ui::after_name(7.))
                    .w_full()
                    .child(div().w(noshape_ui::text_width(96.)).flex_none().text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).child(crate::ui::spec_text(s.label)))
                    .child(div().flex_1().child(e))
                    // Over the input too: this menu, not the input's own Cut / Copy / Paste.
                    .os_context_menu_over_inputs(move |m, window, cx| {
                        // The field keeps the keyboard with its text all selected (the input's own press put the caret
                        // under the pointer; live dialog-checkbox-convert-back: [0, 5]).
                        if let Some(st) = view.read(cx).inputs.get(&p2).cloned() {
                            st.update(cx, |s, cx| {
                                window.focus(&s.focus_handle(cx), cx);
                                s.select_all(window, cx);
                            });
                        }
                        let v = view.clone();
                        let p = p2.clone();
                        m.item(crate::os_menu::OsMenuItem::new("Convert to checkbox").on_click(move |_, window, cx| {
                            v.update(cx, |this, cx| {
                                this.inputs.remove(&p);
                                this.parse_errors.remove(&p);
                                this.set_value(&p, ParamValue::Bool(false), cx);
                            });
                            // The text field is gone: the keyboard leaves the dialog (live: none).
                            Self::leave_keyboard_after_menu(&v, window, cx);
                        }))
                    })
                    .into_any_element()
            }
            // std `isButton` (Routing curve's Process, Reset triad): a click runs the editing logic with it. Live
            // routing-btns-1121: 29 px high, 3 px margins, radius 5.25, 14 px #666 on white, #aaa border; two
            // DISPLAY_SHORT ones (Previous / Next) share the row, 6 px apart.
            ParamKind::Bool { .. } if s.hints.has(Hints::BUTTON) => {
                let button = |spec: &'static ParamSpec, path: String, cx: &mut Context<Self>| {
                    let id = spec.id.to_string();
                    let sel = format!("btn-{path}");
                    div()
                        .id(SharedString::from(sel.clone()))
                        .debug_selector(move || sel)
                        .flex_1()
                        .h(noshape_ui::item_height(29.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(noshape_ui::corner(5.25))
                        .border_1()
                        .border_color(noshape_ui::role::border_control())
                        .bg(noshape_ui::role::surface_panel())
                        .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                        .cursor_pointer()
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(if noshape_ui::floating() { noshape_ui::role::text_primary() } else { noshape_ui::role::text_secondary() })
                        .map(noshape_ui::pane_button)
                        .child(crate::ui::spec_text(spec.label))
                        // Live's runner clicks a button by its text (rc68-curve-input: Process).
                        .map(|d| crate::ui_script::mark_first(d, || format!("button:{}", crate::i18n::spec(spec.label))))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(step) = [("previousPoint", -1), ("nextPoint", 1)].iter().find(|b| b.0 == id).map(|b| b.1) {
                                this.step_routing_point(step, cx);
                                return;
                            }
                            this.clicked_button = Some(id.clone());
                            this.dirty = true;
                            cx.emit(DialogEvent::Changed);
                            cx.notify();
                        }))
                };
                let second = companion.filter(|c| c.hints.has(Hints::BUTTON)).map(|c| {
                    let cpath = match prefix {
                        None => c.id.to_string(),
                        Some((arr, idx)) => item_path(arr, idx, c.id),
                    };
                    button(c, cpath, cx)
                });
                let first = button(s, path.to_string(), cx);
                h_flex().w_full().px(noshape_ui::inset(1.)).py(noshape_ui::inset(3.)).gap(noshape_ui::between(6.)).child(first).children(second).into_any_element()
            }
            ParamKind::Bool { .. } if s.hints.has(Hints::GROUP_LABEL) => {
                // A plain collapsible group title (live variable.fs "Axis
                // measurements"): chevron + 12 px #666 name; click folds.
                let on = values.bool(s.id);
                let path_s = path.to_string();
                // Live (dom/dialog-sheet-metal-model.txt): the group name is
                // 13.3 px #666 (padding 5 4); it turns red (#aa252d, error
                // expander) when a field inside it is in error.
                let error = self.ty.params.iter().any(|q| {
                    let (mut open, mut off) = (values.clone(), values.clone());
                    open.set(s.id, ParamValue::Bool(true));
                    off.set(s.id, ParamValue::Bool(false));
                    q.is_visible(&open) && !q.is_visible(&off) && self.field_error(q.id).is_some()
                });
                let color = if error { noshape_ui::role::text_invalid() } else { noshape_ui::role::text_secondary() };
                h_flex()
                    .id(SharedString::from(format!("grp-{path}")))
                    .map(|d| crate::ui_script::mark(d, || format!("group:{}", crate::i18n::spec(s.label))))
                    .w_full()
                    .ml(px(-form.bleed))
                    // Live: 17.33 px line + 5 px padding each side.
                    .min_h(noshape_ui::sm(self.live_h(LIVE_CHECKBOX_ROW)))
                    .when(noshape_ui::labels_above(), |d| d.flex_row_reverse().justify_end())
                    .map(noshape_ui::fold_row)
                    .cursor_pointer()
                    .child(div().w(noshape_ui::length::slot_sm()).flex_none().flex().justify_center().child(crate::ui::glyph(if on { "expander-down" } else { "expander-right" }, 14., if error { color.into() } else { crate::ui::fold_ink(noshape_ui::role::text_label()) })))
                    .child(div().when(!noshape_ui::labels_above(), |d| d.px(noshape_ui::spaced(2.) + px(form.bleed))).py(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(13.33)).line_height(noshape_ui::text_line(17.33)).text_color(color).child(crate::ui::spec_text(s.label)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, _| this.keyboard_left = true))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_value(&path_s, ParamValue::Bool(!on), cx)))
                    .into_any_element()
            }
            ParamKind::Bool { .. } => {
                let on = values.bool(s.id);
                let path_s = path.to_string();
                let header = s.hints.has(Hints::GROUP_HEADER);
                // Onshape: group headers are "› ☐ Direction" rows; the chevron
                // folds the group's parameters (indented 20 px below).
                let collapsed = self.collapsed_groups.contains(path);
                let path_c = path.to_string();
                // Onshape (os-param-group-expander is-error =
                // getIsAnyParameterInErrorState): a ticked group whose shown
                // fields include one in error (Direction ticked, nothing
                // picked: live dialogs/extrude-23, #bd3039) has a red chevron;
                // otherwise #666 when ticked (extrude-22), #d7d7d7 when not.
                let error = header && on && {
                    let mut off = values.clone();
                    off.set(s.id, ParamValue::Bool(false));
                    self.ty.params.iter().any(|q| q.is_visible(values) && !q.is_visible(&off) && self.field_error(q.id).is_some())
                };
                let chevron = header.then(|| {
                    div()
                        .id(SharedString::from(format!("chev-{path}")))
                        .w(noshape_ui::length::slot_sm())
                        .flex_none()
                        .flex()
                        .justify_center()
                        .cursor_pointer()
                        .map(|d| noshape_ui::row_fold(d, crate::ui::glyph(if on && !collapsed { "expander-down" } else { "expander-right" }, 14., if error { noshape_ui::role::form_error().into() } else if on { crate::ui::fold_ink(noshape_ui::role::text_secondary()) } else { crate::ui::fold_off_ink() })))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            if !this.collapsed_groups.remove(&path_c) {
                                this.collapsed_groups.insert(path_c.clone());
                            }
                            cx.notify();
                        }))
                });
                // Onshape: a 20 px expander column before group checkboxes; the
                // checkbox itself is inset 4 px.
                // Live (qa5 DER1, part-studio/400): the label clips 28 px
                // short of the dialog's right edge (174 px of text).
                // Where names stand above their fields, all of them start at the same place: the arrow follows the name.
                let (chevron, after_name) = if noshape_ui::labels_above() { (None, chevron) } else { (chevron, None) };
                let mut row = h_flex()
                    .w_full()
                    .ml(px(-form.bleed))
                    .pr(px(form.toggle_end))
                    // Live (dom/dialog-extrude-new): 27.33 px rows (17.33 px
                    // label line + 5 px padding each side).
                    .min_h(px(self.live_h(LIVE_CHECKBOX_ROW)))
                    .debug_selector(|| format!("cbr-{path}"))
                    .children(chevron)
                    .child({
                        let view = cx.entity();
                        let p2 = path.to_string();
                        // A group keeps its fold through unticking and ticking (live2
                        // ev1212-fillet-edit-edge-overflow-off-then-on s28: "› ☑ Allow edge overflow" folded again).
                        let toggle = move |this: &mut Self, cx: &mut Context<Self>| this.set_value(&path_s, ParamValue::Bool(!on), cx);
                        let focus = self.tab_stop(&format!("cb:{path}"), cx);
                        let bool_unconfigure = (prefix.is_none() && self.configured.contains(s.id)).then(|| s.id.to_string());
                        // Live (psb 10-20 l, part-studio/402): a long label stays
                        // on one line, clipped with an ellipsis ("Preserve active
                        // sheet meta…"); cut 26 px short of the dialog's
                        // right edge (p1dlg-checkbox-label-widths: 174 px from x 266).
                        let label = div().debug_selector({
                            let sel = format!("cbl-{path}");
                            move || sel
                        }).min_w_0().when(after_name.is_none(), |d| d.flex_1().mr(noshape_ui::spaced(6.))).when(!noshape_ui::switches(), |d| d.truncate()).child(crate::ui::spec_text(s.label));
                        let label = match after_name {
                            None => label.into_any_element(),
                            Some(arrow) => h_flex().w_full().child(label).child(arrow).into_any_element(),
                        };
                        let cb = crate::ui::os_checkbox_focused(SharedString::from(format!("cb-{path}")), label, on, focus.is_focused(window))
                            .when(!noshape_ui::switches(), |d| d.rounded(noshape_ui::corner(2.)))
                            .flex_shrink(1.)
                            .min_w_0()
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| toggle(this, cx)));
                        crate::ui::toggle_room(div())
                            .id(SharedString::from(format!("cbw-{path}")))
                            .map(|d| crate::ui_script::mark(d, || format!("checkbox:{}", crate::i18n::spec(s.label))))
                            // Its label as its tooltip, over the box and the label, at once (live tip296-delete-face:
                            // 60-85 ms, Extrude's Symmetric too).
                            .tooltip(crate::ui::tooltip(crate::i18n::spec(s.label)))
                            .tooltip_show_delay(crate::ui::tip_delay(crate::ui::LIVE_ROW_TIP))
                            .min_w_0()
                            .when(self.read_only, |d| d.opacity(noshape_ui::greyed(0.5)))
                            .child(Self::tab_stop_element(cb, &focus, Focus::Box))
                            // Right-click > Convert to expression (e.g. `#Length > 3`),
                            // and Unconfigure when configured (live psb 10-21 g).
                            // A right press doesn't focus the checkbox: the page keeps no field (live dialog-checkbox-rclick-convert,
                            // behaviours 2176 (4): activeElement is the body).
                            .capture_any_mouse_down({
                                let view = view.clone();
                                move |e, window, cx| {
                                    if e.button != MouseButton::Right {
                                        return;
                                    }
                                    window.prevent_default();
                                    let root = view.update(cx, |d, _| {
                                        d.keyboard_left = true;
                                        d.focus.clone()
                                    });
                                    window.focus(&root, cx);
                                }
                            })
                            .os_context_menu(move |m, _, _| {
                                let v = view.clone();
                                let p = p2.clone();
                                let m = m.item(crate::os_menu::OsMenuItem::new("Convert to expression").on_click(move |_, window, cx| {
                                    v.update(cx, |this, cx| {
                                        let text = if matches!(this.get_value(&p), Some(ParamValue::Bool(true))) { "true" } else { "false" };
                                        this.inputs.remove(&p);
                                        this.set_value(&p, ParamValue::Expr(noshape_units::ExprValue::new(text)), cx);
                                        // Focused before it is drawn: its Enter baseline here, so the first Enter
                                        // after typing applies the text and only the next commits (EXPR-ENTER-COMMITS).
                                        this.baselines.insert(p.clone(), text.to_string());
                                    });
                                    // The keyboard stays outside: the new field isn't focused (live ui-parity
                                    // dialog-checkbox-rclick-convert).
                                    Self::leave_keyboard_after_menu(&v, window, cx);
                                }));
                                match &bool_unconfigure {
                                    Some(pid) => configure_items(m, &view, pid, true),
                                    None => m,
                                }
                            })
                    });
                if let Some(c) = companion {
                    let cpath = match prefix {
                        None => c.id.to_string(),
                        Some((arr, idx)) => item_path(arr, idx, c.id),
                    };
                    if let Some(e) = self.render_inline_value(c, &cpath, values, window, cx) {
                        // Live (extrude-21 "Draft  3 deg ↻"): the value runs to
                        // the 194 px column like a quantity row; its flip sits
                        // in the 26 px right column.
                        row = row.pr(noshape_ui::spaced(if flips.is_empty() { 26. } else { 0. })).child(div().flex_1().child(e));
                    }
                }
                row.children(flips).into_any_element()
            }
            ParamKind::Enum { options, .. } => {
                let cur = values.enum_(s.id).to_string();
                if s.hints.has(Hints::HORIZONTAL_ENUM) {
                    // Onshape underline tabs (Solid / Surface / Thin, New / Add / ...).
                    let group = noshape_ui::form_tabs(options.iter().map(|(id, label)| {
                        let selected = cur == *id;
                        let path_s = path.to_string();
                        let id_s = id.to_string();
                        // Onshape's `flex: 1 0 auto`: each is its text plus an equal share of the slack; a row too wide
                        // wraps, a lone item too wide ellipsizes.
                        let tab = div()
                            .id(SharedString::from(format!("seg-{path}-{id}")))
                            .debug_selector(|| format!("tab:{path}:{id}"))
                            .map(|d| crate::ui_script::mark(d, || format!("tab:{}", crate::i18n::spec(label))));
                        noshape_ui::form_tab(tab, selected, crate::ui::spec_text(label))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                // A tab takes no keyboard focus (live: the page has it after a tab click, also from a
                                // selection field: mirror-part-remove-boss-block-ok), but the Solid / Surface / Thin row
                                // leaves it on the field (live's runtime since 11-21: loft-thin-ok, loft-surface-edges-ok,
                                // sweep-thin-edge-no-trim-ok, extrude-thin-top-face-ok); the one already selected takes
                                // it as any tab (live sw93-none and 4 more: Solid clicked on a new Sweep), and so does Loft's
                                // Thin after Surface (live loft-surface-thin-tabs s4 three times, lf360-tab-switch s13).
                                let same = matches!(this.get_value(&path_s), Some(ParamValue::Enum(cur)) if *cur == id_s);
                                let loft_thin = this.ty.id == "loft" && id_s == "THIN" && matches!(this.get_value(&path_s), Some(ParamValue::Enum(cur)) if cur == "SURFACE");
                                if path_s != "bodyType" || same || loft_thin {
                                    window.focus(&this.focus, cx);
                                    this.keyboard_left = true;
                                }
                                // The tab already selected changes nothing: the dialog stays clean, ✓ off (live
                                // wrap-surface-split-tabs).
                                if same {
                                    cx.notify();
                                    return;
                                }
                                this.set_value(&path_s, ParamValue::Enum(id_s.clone()), cx)
                            }))
                    }));
                    h_flex().mx(px(-form.bleed)).mb(px(form.bleed)).child(group).children(flips).into_any_element()
                } else {
                    let path_s = path.to_string();
                    let items = options.iter().map(|(id, l)| (SharedString::from(*id), SharedString::from(*l))).collect();
                    // Live: Tab skips the dropdowns (Shift+Tab from Depth lands on the flip button).
                    // The option already shown changes nothing: ✓ stays off (live tg166-frame-pick s4).
                    let dd = self.os_select(path, items, &cur, move |this, id, cx| {
                        if !matches!(this.get_value(&path_s), Some(ParamValue::Enum(c)) if c.as_str() == id.as_ref()) {
                            this.set_value(&path_s, ParamValue::Enum(id.to_string()), cx)
                        }
                    }, cx);
                    // Live (div.select-input tip=…): the select's tooltip is its label.
                    // Live (dom/dialog-hole.txt "Tip angle"): next to a 26 px icon
                    // the select sits 3 px down in a 31 px row.
                    let icon_row = s.hints.has(Hints::SHOW_LABEL) && param_icon(self.ty.id, s.id).is_some();
                    let cur_shown = options.iter().find(|(id, _)| *id == cur.as_str()).map(|(_, l)| crate::i18n::spec(l)).unwrap_or_default();
                    // Live's runner clicks a dropdown by its label too (fr58-corner-butt: "Default corner type" opens its list).
                    let field_name = format!("field:{}", crate::i18n::spec(s.label));
                    let dd = div().id(SharedString::from(format!("sel-{path}"))).map(|d| crate::ui_script::mark_first(d, || format!("dropdown:{cur_shown}"))).map(|d| crate::ui_script::mark_first(d, || field_name)).flex_1().min_w_0().when(icon_row && !noshape_ui::labels_above(), |d| d.mt(noshape_ui::spaced(3.))).tooltip(crate::ui::user_tooltip(crate::i18n::spec(s.label))).child(dd);
                    if noshape_ui::labels_above() {
                        let name = s.hints.has(Hints::SHOW_LABEL).then(|| crate::ui::spec_text(s.label).into_any_element());
                        return Some(noshape_ui::form_field(name, None, dd, flips).into_any_element());
                    }
                    // Live (dom/dialog-extrude-new.txt): the select fills the dialog's
                    // first 194 px column flush with its left edge (the body has 2 px
                    // padding); flips sit in the 26 px right column.
                    // Live: a 28 px row, the 26 px select on its top line.
                    let mut row = h_flex().mx(noshape_ui::spaced(-2.)).min_h(noshape_ui::text_line(if icon_row { 31. } else { 28. })).items_start().when(flips.is_empty(), |d| d.pr(noshape_ui::spaced(26.)));
                    // Live (dom/dialog-chamfer.txt): label and select wrap like
                    // inline boxes. When the label (12 px, 5 px padding) and
                    // the current value (14 px, 6 + 20 px padding) don't fit
                    // the 194 px column, the label takes its own row and the
                    // select the full width ("Chamfer type" / "Equal distance").
                    let cur_label = options.iter().find(|(id, _)| *id == cur.as_str()).map(|(_, l)| *l).unwrap_or("");
                    // The select is its value plus 22 px (padding, caret) and at
                    // least ~90 px (live: Loft's "End profile condition / None" and
                    // "Chamfer type / Equal distance" wrap; Hole's "Start plane /
                    // Start from part" and Helix's "Start condition / Start angle"
                    // don't).
                    let fits = 10.0 + crate::ui::text_width(window, &crate::i18n::spec(s.label), 12.0) + (22.0 + crate::ui::text_width(window, &crate::i18n::spec(cur_label), 14.0)).max(90.0) <= 194.0;
                    if s.hints.has(Hints::SHOW_LABEL) && param_icon(self.ty.id, s.id).is_none() && !fits {
                        return Some(
                            v_flex()
                                .w_full()
                                .child(div().mx(noshape_ui::spaced(-2.)).px(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(16.)).text_color(noshape_ui::role::text_secondary()).child(crate::ui::spec_text(s.label)))
                                // Live: label 23 px + the select's 25 px box (48; the
                                // 26 px select overflows it by 1).
                                .child(row.min_h(noshape_ui::md(25.)).h(noshape_ui::md(25.)).child(dd).children(flips))
                                .into_any_element(),
                        );
                    }
                    if s.hints.has(Hints::SHOW_LABEL) {
                        // Live: "Measurement ▾ Radius": the label 12 px #666 with 5 px
                        // padding, the select takes the rest of the column.
                        row = row.child(match param_icon(self.ty.id, s.id) {
                            Some(icon) => div().flex_none().child(crate::assets::icon(icon, 26., cx)).into_any_element(),
                            // Live: the label's baseline is the value's (label 7 px down).
                            None => div().px(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(7.)).max_w(noshape_ui::text_width(110.)).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).truncate().child(crate::ui::spec_text(s.label)).into_any_element(),
                        });
                    }
                    row.child(dd).children(flips).into_any_element()
                }
            }
            ParamKind::Text { .. } if s.id == "partStudio" && self.ty.id == "importDerived" => self.render_derived_picker(cx),
            // The Form's tool studio: the Select Part Studio panel, with the
            // form library (live psui/forms f-1, f-2).
            ParamKind::Text { .. } if s.id == "formPartStudio" && self.ty.id == "sheetMetalFormed" => {
                let value = self.feature.params.text("formPartStudio").to_string();
                self.render_reference_field("Form Part Studio", "formPartStudio", noshape_model::params::ReferenceKind::PartStudio, &value, cx)
            }
            // Frame's profile: the Select sketch panel, with the frame profile library (live D134).
            ParamKind::Text { .. } if s.id == "profileSketch" && self.ty.id == "frame" => {
                let value = self.feature.params.text("profileSketch").to_string();
                self.render_reference_field("Sketch profile", "profileSketch", noshape_model::params::ReferenceKind::PartStudio, &value, cx)
            }
            ParamKind::Num(_) | ParamKind::Text { .. } => {
                let e = self.render_inline_value(s, path, values, window, cx)?;
                // Tolerance options on tolerant quantities (Onshape ± icon).
                let tolerant = matches!(s.kind, ParamKind::Num(_)) && s.hints.has(Hints::CAN_BE_TOLERANT) && !path.contains('.');
                // Live (dom/dialog-hole.txt): a row with a 26 px icon for its
                // label is 29 px and its controls sit 1 px lower.
                let icon_dy = if param_icon(self.ty.id, s.id).is_some() { 1. } else { 0. };
                let tol_key = format!("{path}__tolerance");
                let tol = tolerant.then(|| Tolerance::parse(self.get_value(&tol_key))).flatten();
                let tol_focus = if tolerant { Some(self.tab_stop(&format!("tol:{path}"), cx)) } else { None };
                let on = tol.is_some();
                let press = move |this: &mut Self, key: &str, cx: &mut Context<Self>| {
                    let next = if on { None } else { Some(Tolerance::default()) };
                    this.tol_open.remove(key);
                    this.set_tolerance(key, next, cx);
                };
                let tol_btn = tolerant.then(|| {
                    let key = tol_key.clone();
                    // Onshape (live, dom/dialog-hole-tolerance.txt): a 20 px
                    // "Tolerance options" toggle 5 px after the field, pressed
                    // `#eaeaea`; turning it on enables the row's chevron (the
                    // options stay collapsed until it is clicked).
                    div()
                        .id(SharedString::from(format!("tolbtn-{path}")))
                        .cursor_pointer()
                        .map(|d| if noshape_ui::labels_above() {
                            noshape_ui::side_button(d, on, false)
                        } else {
                            // Live (extrude-01): the icon's ink 8 px under the row top, 5 px after the field and before the
                            // 26 px right column.
                            d.mt(noshape_ui::spaced(6.) + px(icon_dy)).ml(noshape_ui::spaced(5.)).mr(noshape_ui::spaced(4.)).size(noshape_ui::length::glyph_xl()).flex_none().rounded(px(noshape_ui::t().radius.control)).when(on, |d| d.bg(noshape_ui::role::surface_band())).when(!on, |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
                        })
                        .child(crate::assets::icon("tolerance", 20., cx))
                        .tooltip(crate::ui::tooltip("Tolerance options"))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| press(this, &key, cx)))
                });
                let tol_btn = tol_btn.zip(tol_focus).map(|(b, f)| Self::tab_stop_element(b, &f, Focus::Underline));
                // Onshape (live DOM): tolerant quantities start with a 20 px
                // expander: `›` `#d7d7d7` and inert without tolerances, `#666`
                // and clickable with them, `⌄` while the options show; the
                // label is 12 px `#666` with 5 px padding, the field fills the
                // rest of the first column.
                let tol_shown = tol.is_some() && self.tol_open.contains(&tol_key);
                let expander = tolerant.then(|| {
                    let enabled = tol.is_some();
                    let key = tol_key.clone();
                    let sign = crate::ui::glyph(if tol_shown { "expander-down" } else { "expander-right" }, 14., if enabled { crate::ui::fold_ink(noshape_ui::role::text_secondary()) } else { crate::ui::fold_off_ink() });
                    div()
                        .id(SharedString::from(format!("tolexp-{path}")))
                        .w(noshape_ui::length::slot_sm())
                        // Live (extrude-01): the › 1 px under the row's middle.
                        .when(!noshape_ui::labels_above(), |d| d.h(noshape_ui::text_line(26.)).pt(noshape_ui::hairline() + px(icon_dy)))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .map(|d| if enabled { noshape_ui::name_fold(d, sign) } else { d.child(sign) })
                        .when(enabled, |d| {
                            d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if !this.tol_open.remove(&key) {
                                    this.tol_open.insert(key.clone());
                                }
                                cx.notify();
                            }))
                        })
                });
                let diameter = s.hints.has(Hints::CAN_BE_TOLERANT_DIAMETER);
                // Live (dom/dialog-variable, dialog-thicken, dialog-extrude-new):
                // the row starts at the dialog edge (expander, then the label
                // with 5 px padding each side) and the field runs from the
                // label to 1 px past the 194 px column.
                let row = if noshape_ui::labels_above() {
                    let name = crate::ui::spec_text(s.label).into_any_element();
                    noshape_ui::form_field(Some(name), expander.map(IntoElement::into_any_element), e, tol_btn.map(IntoElement::into_any_element).into_iter().chain(flips).collect())
                } else {
                    h_flex()
                        .mr(noshape_ui::spaced(-1.))
                        .ml(noshape_ui::spaced(-2.))
                        .min_h(noshape_ui::text_line(26.) + px(icon_dy * 3.))
                        .items_start()
                        .children(expander)
                        // Live (dom/dialog-hole.txt): hole sizes show a 26 px icon
                        // instead of their label.
                        .child(match param_icon(self.ty.id, s.id) {
                            Some(icon) => div().flex_none().child(crate::assets::icon(icon, 26., cx)).into_any_element(),
                            None => div().pl(noshape_ui::spaced(5.)).pr(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(6.)).max_w(noshape_ui::text_width(125.)).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).truncate().child(crate::ui::spec_text(s.label)).into_any_element(),
                        })
                        // Live: the value's baseline 1 px under the label's, the
                        // underline on the row's bottom line.
                        // (Rows are 26 px like live: tolerance rows are set by
                        // their 26 px expander, the others by the field.)
                        .child(div().flex_1().min_w_0().pt(noshape_ui::spaced(4.) + px(icon_dy)).child(e))
                        .children(tol_btn)
                        // The first column is 194 px; flips sit in the 26 px right one.
                        .when(flips.is_empty(), |d| d.pr(noshape_ui::spaced(26.)))
                        .children(flips)
                };
                match tol {
                    Some(t) if tol_shown => v_flex().w_full().child(row).child(self.render_tolerance(&tol_key, t, diameter, window, cx)).into_any_element(),
                    _ => row.into_any_element(),
                }
            }
            ParamKind::Query { max_picks, filter } => {
                // Live (dom/dialog-*-pattern, mirror, transform): fields that
                // pick parts take existing mate connectors but have no button.
                let takes_mc = filter.intersects(QueryFilter::MATE_CONNECTOR) && !filter.intersects(QueryFilter::SOLID_BODY) && !s.hints.has(Hints::NO_MATE_CONNECTOR_BUTTON);
                let refs = values.query(s.id).to_vec();
                let cs_open = self.cs_target.as_deref() == Some(path);
                let active = !self.read_only && self.active_query.as_deref() == Some(path) && !cs_open;
                let takes_cs = s.hints.has(Hints::SHOW_CREATE_SELECTION);
                let path_s = path.to_string();
                let any_missing = refs.iter().any(|r| self.ref_missing(r));
                // Right-click on a pick: Configure (live psb 10-21 g) after
                // Clear all, with a configuration input.
                let pick_configure = (self.configurable_inputs && !self.configure_mode && prefix.is_none() && !s.hints.has(Hints::UNCONFIGURABLE)).then(|| (s.id.to_string(), self.configured.contains(s.id)));
                let rows = self.query_rows(s, &refs);
                // Lists that may be ordered (`ALLOW_QUERY_ORDER`) with 2+ rows get
                // the reorder button; in the mode × gives way to the grip.
                let can_reorder = s.hints.has(Hints::ALLOW_QUERY_ORDER) && rows.len() >= 2;
                if !can_reorder {
                    self.reordering.remove(path);
                }
                let reorder_on = can_reorder && self.reordering.contains(path);
                if !cx.has_active_drag() && self.pick_drop.is_some() {
                    self.pick_drop = None;
                }
                let above = noshape_ui::labels_above();
                let chips: Vec<AnyElement> = rows
                    .into_iter()
                    .enumerate()
                    .map(|(row, (label, indices, r))| {
                        let k = indices[0];
                        let single = indices.len() == 1;
                        let label_for_drag = label.clone();
                        // Missing references (deleted/suppressed creators) show red.
                        let missing = indices.iter().any(|i| self.entry_failing(&path_s, &refs[*i]));
                        // Made by a later feature: its name in light grey italic (live 1990 5.15, 90h-missing-chip).
                        let later = !missing && indices.iter().any(|i| (self.later)(&refs[*i]));
                        let p2 = path_s.clone();
                        let hover_ref = r.clone();
                        let tip = label.clone();
                        // Live2 ours-1118 (qa CHIP-X-TOOLTIP): the × says "Delete Edge of Extrude 1".
                        let x_tip = format!("Delete {label}");
                        // Onshape selection rows: 24 px plain text, the entity name as
                        // tooltip; every second row under a 35 % white overlay
                        // (woolsthorpe.css `.os-param-selection-list-entry:nth-of-type(2n)`;
                        // no hover background).
                        h_flex()
                            .id(SharedString::from(format!("chip-{path}-{row}")))
                            .debug_selector(|| format!("chip-{path}-{row}"))
                            // The ui-parity driver's `{"chip": row, "field": label}` (a right-click on a pick).
                            .map(|d| crate::ui_script::mark(d, || format!("chip:{}:{row}", crate::i18n::spec(s.label))))
                            .on_hover(cx.listener(move |_, h: &bool, _, cx| cx.emit(DialogEvent::HoverRef(h.then(|| hover_ref.clone())))))
                            // Chips name entities: user text in every language, the tooltip to the chip's right (live2
                            // ours-1118 c2, qa FEEL-CHIP-TOOLTIP-PLACE; it showed under the pointer, over the next chip).
                            .map(|d| crate::ui::with_user_side_tooltip(d, tip))
                            .map(|d| if above {
                                noshape_ui::pick_chip(d, reorder_on, missing, later)
                            } else {
                                d.w_full()
                                    .h(noshape_ui::text_line(24.))
                                    .pl(noshape_ui::spaced(6.))
                                    .pr(noshape_ui::spaced(4.))
                                    .when(row % 2 == 1, |d| d.bg(with_alpha(noshape_ui::role::surface_panel(), 0.35)))
                                    .text_size(noshape_ui::text_step(13.33))
                                    .text_color(if missing { noshape_ui::role::form_error() } else if later { noshape_ui::role::border_field() } else if active { noshape_ui::role::text_label() } else { noshape_ui::role::text_secondary() })
                            })
                            .when(later, |d| d.italic())
                            .child(div().min_w_0().when(!above || reorder_on, |d| d.flex_1()).truncate().child(crate::ui::entity_text(label)))
                            .when(reorder_on && single, |d| d.child(self.reorder_grip(path, k, &label_for_drag, false)))
                            // A mate connector made inside the feature: its icon opens its editor (live 1851).
                            .when_some(match &r { Reference::MateConnector { feature, .. } if self.feature.sub_features.iter().any(|s| s.id == *feature) => Some(*feature), _ => None }, |d, sub| d.child(
                                div()
                                    .id(SharedString::from(format!("chipmc-{path}-{row}")))
                                    .map(|d| crate::ui_script::mark(d, || format!("button:mc:{}:{row}", crate::i18n::spec(s.label))))
                                    .map(|d| {
                                        let sign = crate::assets::icon("mc-select", 14., cx);
                                        if noshape_ui::floating() { noshape_ui::pick_x(d, px(0.), sign) } else { d.w(noshape_ui::length::slot_sm()).h(noshape_ui::sm(24.)).flex().items_center().justify_center().child(sign) }
                                    })
                                    .cursor_pointer()
                                    .tooltip(crate::ui::tooltip("Mate connector (Click to edit)"))
                                    .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.emit(DialogEvent::EditSubFeature(sub)))),
                            ))
                            .when(!reorder_on, |d| d.child(
                                div()
                                    .id(SharedString::from(format!("chipx-{path}-{row}")))
                                    .debug_selector(|| format!("chipx-{path}-{row}"))
                                    .map(|d| crate::ui_script::mark(d, || format!("button:x:{}:{row}", crate::i18n::spec(s.label))))
                                    .tooltip(crate::ui::user_tooltip(x_tip))
                                    .map(|d| {
                                        if noshape_ui::floating() {
                                            return crate::os_ui::chip_x(d, px(0.));
                                        }
                                        d
                                            // Live (woolsthorpe.css .os-param-selection-list-entry-delete:
                                            // a 20 px cell, 5 px padding, 5 px in): the ink 12 px from
                                            // the field's border (extrude-03, sketch/01).
                                            .w(noshape_ui::length::slot_sm())
                                            .h(noshape_ui::sm(24.))
                                            .mr(noshape_ui::spaced(1.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            // Live (dialogs/extrude-13, fillet-02): the × is always shown.
                                            .group("field-x")
                                            .cursor_pointer()
                                            // Live (fillet-04, extrude-03): centred in a 24 px box
                                            // (ink 12–19 px in from the row's right end), 1 px
                                            // under the row's middle.
                                            .w(noshape_ui::length::slot_md())
                                            .pl(noshape_ui::spaced(2.))
                                            .flex()
                                            .justify_center()
                                            .relative()
                                            .top(noshape_ui::hairline())
                                            // Live (dialogs/extrude-03): Onshape's × glyph, 8 x 7 px ink, #666.
                                            .child(crate::ui::glyph("ui-clear", 8., noshape_ui::role::icon_faint()).group_hover("field-x", |s| s.text_color(noshape_ui::role::form_error())))
                                    })
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        cx.stop_propagation();
                                        cx.emit(DialogEvent::HoverRef(None));
                                        this.remove_picks(&p2, &indices);
                                        this.changed(cx);
                                        cx.notify();
                                    })),
                            ))
                            // Reorder mode: rows take dropped rows (by their grip).
                            .map(|d| if reorder_on && single { self.reorder_target(d, path, k, cx) } else { d })
                            .os_context_menu({
                                // Onshape: right-click a pick > Clear all (and
                                // Clear missing references when some are).
                                let view = cx.entity();
                                let p3 = path_s.clone();
                                let pick_configure = pick_configure.clone();
                                // A broken pick (its creator gone, or after this feature) has Edit healthy moment
                                // last (live 1990 5.15 / 1993 (c)).
                                let healthy_ref = (missing || later).then(|| r.clone());
                                move |menu, _, _| {
                                    let v2 = view.clone();
                                    let pb = p3.clone();
                                    let mut m = menu.item(crate::os_menu::OsMenuItem::new("Clear all").on_click(move |_, window, cx| {
                                        v2.update(cx, |this, cx| {
                                            this.set_value(&pb, ParamValue::Query(Vec::new()), cx);
                                            cx.emit(DialogEvent::HoverRef(None));
                                        });
                                        Self::leave_keyboard_after_menu(&v2, window, cx);
                                    }));
                                    if any_missing {
                                        let v = view.clone();
                                        let pc = p3.clone();
                                        // Like Clear all, it leaves the keyboard nowhere (live fillet-chip-clear-missing).
                                        m = m.item(crate::os_menu::OsMenuItem::new("Clear missing references").on_click(move |_, window, cx| {
                                            v.update(cx, |this, cx| {
                                                let missing = this.missing.clone();
                                                if let Some((vals, id)) = this.values_for_path_mut(&pc) {
                                                    vals.query_mut(&id).retain(|r| !missing(r));
                                                }
                                                this.user_set.insert(pc.clone());
                                                this.changed(cx);
                                                cx.notify();
                                            });
                                            Self::leave_keyboard_after_menu(&v, window, cx);
                                        }));
                                    }
                                    if let Some(hr) = healthy_ref.clone() {
                                        let v = view.clone();
                                        m = m.item(crate::os_menu::OsMenuItem::new("Edit healthy moment").on_click(move |_, window, cx| {
                                            let hr = hr.clone();
                                            v.update(cx, |_, cx| cx.emit(DialogEvent::EditHealthyMoment(hr)));
                                            // (Live fillet-chip-edit-healthy-moment: the keyboard nowhere after.)
                                            Self::leave_keyboard_after_menu(&v, window, cx);
                                        }));
                                    }
                                    match &pick_configure {
                                        Some((pid, on)) => configure_items(m, &view, pid, *on),
                                        None => m,
                                    }
                                }
                            })
                            .into_any_element()
                    })
                    .collect();
                // Onshape: the field label is the placeholder inside the box; once
                // entities are picked it shrinks to the top-left corner (§3.9).
                let empty = refs.is_empty();
                // Live (dialogs/*-error): a field the error points at is
                // pink with a red border; hovering it shows the message.
                let error = if active || cs_open { None } else { self.query_field_error(path, &refs) };
                // The active box stays blue, but its hover still says what is wrong (live errors-1123 */empty: "Select
                // face or sketch region to extrude.").
                let tip_error = if cs_open { None } else { self.query_field_error(path, &refs) };
                let caption = noshape_ui::form_label()
                    .when(!above, |d| {
                        d.px(noshape_ui::spaced(6.))
                        // Live (dom/dialog-extrude-new): the empty field is 26 px
                        // with its border (label 24 px), #555 while active, #666
                        // otherwise (dom/dialog-circular-pattern "Axis of pattern").
                        .when(empty, |d| d.pt(noshape_ui::spaced(7.)).pb(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(13.)).text_color(if active { noshape_ui::role::text_label() } else { noshape_ui::role::text_secondary() }))
                        .when(!empty, |d| d.pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(10.)).line_height(noshape_ui::text_line(9.)).text_color(noshape_ui::role::text_secondary()))
                    })
                    // Live empty-query-1211: an invalid field's label is red while it is active.
                    .when(active && tip_error.is_some(), |d| d.text_color(noshape_ui::role::danger_text()))
                    .truncate()
                    .child(crate::ui::spec_text(s.label));
                // Live (dom/dialog-fillet.txt): fields are 3 px in from the dialog
                // edges with 5 px above (`os-param-requires-margin`); the row
                // after the last field also starts 5 px below it (render_params).
                // Live (psb 10-19 h): selection lists are Tab stops, and
                // focusing one makes it the active field (it stays active when
                // the focus moves on).
                let q_focus = self.tab_stop(&format!("q:{path}"), cx);
                if q_focus.is_focused(window) && self.active_query.as_deref() != Some(path) {
                    self.user_focus_query(path);
                    cx.emit(DialogEvent::QueryFocused);
                    cx.notify();
                }
                let q_focus2 = q_focus.clone();
                h_flex()
                    .w_full()
                    .items_start()
                    .px(px(form.bleed / 2.))
                    .joined()
                    .gap(px(form.gap / 2.))
                    .pt(px(form.selection_gap))
                    .child(
                        div()
                            .id(SharedString::from(format!("q-{path}")))
                            .debug_selector(|| format!("q-{path}"))
                            .map(|d| crate::ui_script::mark(d, || self.script_entry_field_name(s, prefix)))
                            .track_focus(&q_focus)
                            .flex_1()
                            .min_w_0()
                            .when(!above, |d| {
                                // Live: empty = 13.33 px label line + 6/5 px padding + border.
                                // A filled field (its caption line) carries the same
                                // fraction (extrude-03: the rows after it step as
                                // after an empty one).
                                d.min_h(px({
                                        let h = self.live_h(LIVE_EMPTY_FIELD);
                                        if empty { h } else { 26. }
                                    }))
                                // Live (feel/mirror 33, 37): filled, a field with the mate connector button beside it is
                                // 1 px taller (43 px with its border; Entities to mirror beside nothing, 42).
                                    .when(!empty && takes_mc, |d| d.pb(noshape_ui::spaced(1.)))
                                    .max_h(noshape_ui::text_line(160.))
                                    .overflow_y_scroll()
                                    .rounded(noshape_ui::corner(2.))
                                    .border_1()
                                    .border_color(if error.is_some() { noshape_ui::role::form_error() } else if active || cs_open { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_subtle() })
                                    .bg(if active { noshape_ui::role::surface_query() } else if error.is_some() { noshape_ui::role::danger_soft() } else { noshape_ui::role::surface_panel() })
                            })
                            // A parameter with a description shows Onshape's
                            // expanding tooltip (live Derived › Locations: the
                            // label, then "Select or create mate connectors…").
                            .map(|d| match (&tip_error, s.description.is_empty()) {
                                (None, false) => {
                                    let anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
                                    let a2 = anchor.clone();
                                    d.child(canvas(move |b, _, _| a2.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full()).tooltip(crate::ui::rich_tooltip(s.label, s.description, anchor, crate::ui::TOOL_TIP_GAP))
                                }
                                // (Live err-tip-placement-1123: 2 px right of the box, level with it.)
                                (Some(m), _) => crate::ui::with_dialog_field_tooltip(d, m.clone(), -noshape_ui::hairline()),
                                (None, true) => d.tooltip(crate::ui::tooltip(s.label.to_string())),
                            })
                            .cursor_pointer()
                            .flex()
                            .flex_col()
                            .relative()
                            .child(caption)
                            .map(|d| {
                                if !above {
                                    return d.children(chips);
                                }
                                let picking = if error.is_some() { noshape_ui::Picking::Error } else if active || cs_open { noshape_ui::Picking::Active } else { noshape_ui::Picking::No };
                                d.group(noshape_ui::PICKS).gap(px(noshape_ui::label_gap())).child(noshape_ui::picks_box(SharedString::from(format!("picks-{path}")), picking, chips))
                            })
                            .when(can_reorder, |d| d.child(self.reorder_button(path, cx)))
                            .on_hover({
                                let path = path.to_string();
                                cx.listener(move |this, over: &bool, _, cx| this.query_hovered(&path, *over, cx))
                            })
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.user_focus_query(&path_s);
                                this.plane_shows_focus = true;
                                window.focus(&q_focus2, cx);
                                cx.emit(DialogEvent::QueryFocused);
                                cx.notify();
                            })),
                        // Right-click > Clear all lives on the pick rows (a
                        // field-level menu would open a second menu).
                    )
                    // Onshape: fields that accept a mate connector have a 26 px
                    // "Select mate connector" button at their right.
                    .when(takes_mc, |d| {
                        let p_mc = path.to_string();
                        // Live 1851: a toggle; on (`os-active`), its picks make mate connectors in the feature.
                        let on = self.mc_mode.as_deref() == Some(path);
                        d.child(
                            div()
                                .id(SharedString::from(format!("mc-{path}")))
                                .map(|d| noshape_ui::beside_picks(noshape_ui::side_button(d, on, false)))
                                .cursor_pointer()
                                .child(crate::assets::icon("mc-select", 20., cx))
                                .map(|d| crate::ui_script::mark(d, || format!("button:Select mate connector{} (ctrl+m)", if *max_picks == Some(1) { "" } else { "s" })))
                                // Live (dom/dialog-draft.txt, dialog-hole.txt).
                                .tooltip(crate::ui::tooltip(if *max_picks == Some(1) { "Select mate connector (ctrl+m)" } else { "Select mate connectors (ctrl+m)" }))
                                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                    this.mc_mode = if this.mc_mode.as_deref() == Some(p_mc.as_str()) { None } else { Some(p_mc.clone()) };
                                    this.active_query = Some(p_mc.clone());
                                    window.focus(&this.focus, cx);
                                    cx.emit(DialogEvent::QueryFocused);
                                    cx.notify();
                                })),
                        )
                    })
                    // Live (dom/delete-face-field-with-button.txt): a 26 px
                    // "Create selection" button (20 px icon, 3 px padding).
                    .when(takes_cs, |d| {
                        let p_cs = path.to_string();
                        d.child(crate::ui_script::mark(
                            div()
                                .id(SharedString::from(format!("cs-{path}")))
                                .map(|d| noshape_ui::beside_picks(noshape_ui::side_button(d, cs_open, true)))
                                .cursor_pointer()
                                .child(crate::assets::icon("create-selection", 20., cx))
                                .child({
                                    let (map, key) = (self.cs_buttons.clone(), path.to_string());
                                    canvas(move |b, _, _| map.borrow_mut().insert(key, b), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
                                })
                                .tooltip(crate::ui::tooltip("Create selection"))
                                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                    this.active_query = Some(p_cs.clone());
                                    window.focus(&this.focus, cx);
                                    cx.emit(DialogEvent::CreateSelection(p_cs.clone()));
                                    cx.notify();
                                })),
                            || "button:Create selection".to_string(),
                        ))
                    })
                    .children(flips)
                    .into_any_element()
            }
            ParamKind::Array { item, item_label } => {
                let items = values.array(s.id).len();
                let arr_id = s.id;
                let item_specs: &'static [ParamSpec] = item_slice(item);
                // A collapsed array's × stays with the array (the field's own click would open an entry).
                let x_path = s.hints.has(Hints::COLLAPSE_ARRAY_ITEMS).then(|| path.to_string());
                let remove = move |k: usize| {
                    let x_path = x_path.clone();
                    move |this: &mut Self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
                        if let Some(ParamValue::Array(a)) = this.feature.params.0.get_mut(arr_id)
                            && k < a.len()
                        {
                            a.remove(k);
                            this.shift_items(arr_id, k);
                        }
                        if let Some(p) = &x_path {
                            cx.stop_propagation();
                            this.active_query = Some(p.clone());
                            window.focus(&this.focus, cx);
                            cx.emit(DialogEvent::QueryFocused);
                        }
                        this.inputs.retain(|p, _| !p.starts_with(&format!("{arr_id}.")));
                        this.changed(cx);
                        cx.notify();
                    }
                };
                // ALLOW_ARRAY_FOCUS (live p1audit skip-04): the same field, its
                // items' values never shown, a CLEAR button in its header.
                let focus_only = s.hints.has(Hints::ALLOW_ARRAY_FOCUS);
                if s.hints.has(Hints::DRIVEN_QUERY) || focus_only {
                    // Live (dialogs/fillet-12): one selection field ("Vertices",
                    // active blue); each pick is a row "Vertex of Extrude 1 ×"
                    // and its item's values follow under it, indented.
                    let q = item_specs.iter().find(|p| matches!(p.kind, ParamKind::Query { .. }));
                    let active = !self.read_only && self.active_query.as_deref() == Some(path);
                    // An opened entry's own field active: the array's border
                    // stays blue around the white field (live psui-loft-01).
                    let inner_active = self.active_query.as_deref().is_some_and(|a| a.starts_with(&format!("{path}.")));
                    // Live (LOFT-PROFILES-PINK): the array the error points at is pink like a query field, unless active.
                    let error = !(active || inner_active) && self.field_error(arr_id).is_some();
                    // A Tab stop as a selection list (live bs101-magnitude s26: Tab from U profiles' Magnitude goes to V
                    // profiles); focused, it is the active field. Its title line holds it: a click on an entry inside
                    // mustn't take the field from the entry (Loft's › opens the entry's own field).
                    let arr_focus = self.tab_stop(&format!("q:{path}"), cx);
                    if arr_focus.is_focused(window) && self.active_query.as_deref() != Some(path) {
                        self.user_focus_query(path);
                        cx.emit(DialogEvent::QueryFocused);
                        cx.notify();
                    }
                    let mut field = v_flex()
                        .id(SharedString::from(format!("q-{path}")))
                        // qa UIS-FIELD-NOT-SHOWN (wf12 step 23): Loft's Guides named for scripts as a plain query field.
                        .map(|d| crate::ui_script::mark(d, || self.script_field_name(s)))
                        .flex_1()
                        .min_h({
                            // Also with picks: the rows below round from here on.
                            let empty = self.live_h(LIVE_EMPTY_FIELD);
                            if items == 0 { noshape_ui::md(empty) } else { noshape_ui::text_line(26.) }
                        })
                        .when(items == 0 && noshape_ui::floating(), |d| d.justify_center())
                        .map(|d| noshape_ui::answering(noshape_ui::group_box(d, active, active || inner_active, error), active))
                        .cursor_pointer()
                        .child(div().debug_selector(|| format!("qh-{path}")).track_focus(&arr_focus).px(noshape_ui::box_title_side(6., 0.)).when(items == 0, |d| d.pt(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(13.33))).when(items > 0, |d| d.pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(10.)).line_height(noshape_ui::text_line(9.))).text_color(noshape_ui::role::text_secondary()).child(crate::ui::spec_text(s.label)));
                    // Arrays may be reordered (live: unless PREVENT_ARRAY_REORDER)
                    // once they have 2+ items: the reorder button and mode.
                    let can_reorder = items >= 2 && !s.hints.has(Hints::PREVENT_ARRAY_REORDER);
                    if !can_reorder {
                        self.reordering.remove(arr_id);
                    }
                    let reorder_on = can_reorder && self.reordering.contains(arr_id);
                    // COLLAPSE_ARRAY_ITEMS (live psui-loft-00..03, Loft's Profiles
                    // and Guides): each entry has a › expander and nothing follows
                    // under the field; an opened entry shows its fields inside the
                    // field under its row (its query field then the active one);
                    // a 1 px rgba(0,0,0,0.2) divider between entries.
                    let collapse = s.hints.has(Hints::COLLAPSE_ARRAY_ITEMS);
                    // Without COLLAPSE_ARRAY_ITEMS each entry is an expandable row with its fields inside, open at first;
                    // a click on its title or chevron folds it (live2 11-14, Fill's Edges: feel/fill-rows.png).
                    let rows = !collapse && !focus_only;
                    for k in 0..items {
                        let label = values.array(arr_id).get(k).map_or_else(|| "No selections".to_string(), |it| self.entry_label(s, item_specs, it, k));
                        let item_key = format!("{arr_id}.{k}");
                        let open = if rows { !self.closed_items.contains(&item_key) } else { collapse && self.open_items.contains(&item_key) };
                        let toggle_key = item_key.clone();
                        let open_key = item_key.clone();
                        let expander = (collapse || rows).then(|| {
                            let q_id = q.map(|q| q.id);
                            div()
                                .id(SharedString::from(format!("dqe-{path}-{k}")))
                                .debug_selector(|| format!("dqe-{path}-{k}"))
                                .map(|d| noshape_ui::entry_fold(d, 20., noshape_ui::spaced(6.), crate::ui::fold_arrow(open, crate::ui::glyph(if open { "expander-down" } else { "expander-right" }, 14., noshape_ui::role::text_label()))))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if rows {
                                        if !this.closed_items.remove(&item_key) {
                                            this.closed_items.insert(item_key.clone());
                                        }
                                    } else if !this.open_items.remove(&item_key) {
                                        this.open_items.insert(item_key.clone());
                                        if let Some(q) = q_id {
                                            this.active_query = Some(item_path(arr_id, k, q));
                                        }
                                    }
                                    cx.notify();
                                }))
                        });
                        // Live (ahc68-bnd-below, -loft-below): 24 px entries 31 px apart, the first 10 px under the title.
                        if collapse {
                            if k > 0 {
                                field = field.child(div().h(noshape_ui::hairline()).bg(noshape_ui::rule(noshape_ui::role::part_studio_field_rule())));
                            }
                            field = field.child(div().h(noshape_ui::line_room(if k == 0 { 10. } else { 4. })));
                        }
                        let row = h_flex()
                            .id(SharedString::from(format!("dq-{path}-{k}")))
                            .h(noshape_ui::sm(24.))
                            .pl(noshape_ui::spaced(6.))
                            .pr(noshape_ui::spaced(4.))
                            .text_size(noshape_ui::text_step(13.33))
                            .text_color(if active { noshape_ui::role::text_label() } else { noshape_ui::role::text_secondary() })
                            .children(expander)
                            .child(
                                div()
                                    .id(SharedString::from(format!("dqt-{path}-{k}")))
                                    .debug_selector(|| format!("dqt-{path}-{k}"))
                                    // The ui-parity driver's `{"array_item": title}` (live's runner clicks an entry's title).
                                    .map(|d| crate::ui_script::mark_first(d, || format!("array_item:{label}")))
                                    .flex_1()
                                    .truncate()
                                    .child(label.clone())
                                    .when(rows, |d| {
                                        d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                            cx.stop_propagation();
                                            if !this.closed_items.remove(&toggle_key) {
                                                this.closed_items.insert(toggle_key.clone());
                                            }
                                            cx.notify();
                                        }))
                                    })
                                    // A collapsed entry's title opens it, the array active (live ahc68-bnd-below).
                                    .when(collapse, |d| {
                                        let (key, arr_path) = (open_key, path.to_string());
                                        d.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                            cx.stop_propagation();
                                            this.open_items.insert(key.clone());
                                            this.active_query = Some(arr_path.clone());
                                            window.focus(&this.focus, cx);
                                            cx.emit(DialogEvent::QueryFocused);
                                            cx.notify();
                                        }))
                                    }),
                            )
                            .when(reorder_on, |d| d.child(self.reorder_grip(arr_id, k, &label, true)))
                            .when(!reorder_on, |d| {
                                d.child(
                                    div()
                                        .id(SharedString::from(format!("dqx-{path}-{k}")))
                                        // `{"button": "x", "field": <the array>, "index": k}`, as a chip's × (live bs101-remove: U profiles).
                                        .map(|d| crate::ui_script::mark(d, || format!("button:x:{}:{k}", crate::i18n::spec(s.label))))
                                    .map(|d| {
                                        if noshape_ui::floating() {
                                            return crate::os_ui::chip_x(d, noshape_ui::spaced(4.));
                                        }
                                        d
                                            // Live (woolsthorpe.css .os-param-selection-list-entry-delete:
                                            // a 20 px cell, 5 px padding, 5 px in): the ink 12 px from
                                            // the field's border (extrude-03, sketch/01).
                                            .w(noshape_ui::length::slot_sm())
                                            .h(noshape_ui::sm(24.))
                                            .mr(noshape_ui::spaced(1.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                                .cursor_pointer()
                                                .group("field-x")
                                                // As a selection row's × (fillet-04).
                                                .w(noshape_ui::length::slot_md())
                                                .pl(noshape_ui::spaced(2.))
                                                .flex()
                                                .justify_center()
                                                .relative()
                                                .top(noshape_ui::hairline())
                                                // Live (dialogs/extrude-03): Onshape's × glyph, 8 x 7 px ink, #666.
                                                .child(crate::ui::glyph("ui-clear", 8., noshape_ui::role::icon_faint()).group_hover("field-x", |s| s.text_color(noshape_ui::role::form_error())))
                                    })
                                        .on_click(cx.listener(remove(k))),
                                )
                            });
                        field = field.child(if reorder_on { self.reorder_target(row, arr_id, k, cx) } else { row });
                        if focus_only {
                            continue;
                        }
                        if open {
                            let inner = noshape_ui::on_tint(error && !active, || self.render_params(item_specs, Some((arr_id, k)), Vec::new(), window, cx));
                            // Clicks inside stay with the entry's own fields.
                            field = field.child(v_flex().id(SharedString::from(format!("dqo-{path}-{k}"))).pl(noshape_ui::spaced(20.)).pr(noshape_ui::spaced(4.)).pb(if collapse { noshape_ui::inset(4.) } else { noshape_ui::spaced(4.) }).map(noshape_ui::item_settings).children(inner).on_click(|_, _, cx| cx.stop_propagation()));
                        }
                        if collapse {
                            field = field.child(div().h(noshape_ui::line_room(2.)));
                        }
                    }
                    let path_s = path.to_string();
                    // Live (os-param-array-clear-button): "CLEAR", 10.5 px
                    // semibold black at 50 %, a 34 x 24 button 5 px in from
                    // the header's right; "Clear all items".
                    let clear = (focus_only && items > 0).then(|| {
                        div()
                            .id(SharedString::from(format!("clr-{path}")))
                            .absolute()
                            .top_0()
                            .right(noshape_ui::spaced(4.))
                            .w(noshape_ui::text_width(34.))
                            .h(noshape_ui::item_height(24.))
                            .pt(noshape_ui::spaced(4.))
                            .flex()
                            .justify_center()
                            .text_size(noshape_ui::text_step(10.5))
                            .font_weight(noshape_ui::semibold())
                            .text_color(noshape_ui::role::part_studio_clear())
                            .map(noshape_ui::word_button)
                            .cursor_pointer()
                            .child("CLEAR")
                            .tooltip(crate::ui::tooltip("Clear all items"))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.feature.params.set(arr_id, ParamValue::Array(Vec::new()));
                                this.inputs.retain(|p, _| !p.starts_with(&format!("{arr_id}.")));
                                this.changed(cx);
                                cx.notify();
                            }))
                    });
                    let first_q = q.map(|q| q.id);
                    let field = field.relative().children(clear).when(can_reorder, |d| d.child(self.reorder_button(arr_id, cx))).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        // Collapsed entries (live ahc68-*): the first click opens the first entry, the array active;
                        // the next, the array active, makes the open entry's field active.
                        let open = (0..items).find(|k| this.open_items.contains(&format!("{arr_id}.{k}")));
                        this.active_query = Some(match (collapse, open, first_q) {
                            (true, None, _) if items > 0 => {
                                this.open_items.insert(format!("{arr_id}.0"));
                                path_s.clone()
                            }
                            (true, Some(k), Some(q)) if this.active_query.as_deref() == Some(path_s.as_str()) => item_path(arr_id, k, q),
                            _ => path_s.clone(),
                        });
                        window.focus(&this.focus, cx);
                        cx.emit(DialogEvent::QueryFocused);
                        cx.notify();
                    }));
                    let cs = s.hints.has(Hints::SHOW_CREATE_SELECTION).then(|| {
                        let p_cs = path.to_string();
                        div()
                            .id(SharedString::from(format!("cs-{path}")))
                            .size(noshape_ui::md(26.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .when(self.cs_target.as_deref() == Some(path), |d| d.bg(noshape_ui::role::surface_band()))
                            .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band()))))
                            .map(|d| noshape_ui::pane_flip(d, self.cs_target.as_deref() == Some(path)))
                            .child(crate::assets::icon("create-selection", 20., cx))
                            .tooltip(crate::ui::tooltip("Create selection"))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.active_query = Some(p_cs.clone());
                                window.focus(&this.focus, cx);
                                cx.emit(DialogEvent::CreateSelection(p_cs.clone()));
                                cx.notify();
                            }))
                    });
                    return Some(v_flex().w_full().child(h_flex().w_full().items_start().gap(noshape_ui::between(2.)).px(noshape_ui::inset(1.)).pt(noshape_ui::spaced(5.)).child(field).children(cs)).into_any_element());
                }
                // Live (dialogs/fillet-12): a bordered box captioned with the
                // array's name, its items, and a full-width "Add <item>" button.
                // Red with a pink fill while the feature's error blames it (live 1722: "Create at least two
                // non-coincident points.").
                let blamed = self.field_error(arr_id).is_some();
                let mut col = v_flex()
                    .mx(noshape_ui::inset(1.))
                    .mt(noshape_ui::spaced(5.))
                    .mb(noshape_ui::spaced(5.))
                    .gap(noshape_ui::between(4.))
                    .map(|d| noshape_ui::list_box(d, 4., blamed))
                    .child(
                        h_flex()
                            .justify_between()
                            .child(div().px(noshape_ui::box_title_side(2., 3.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_label()).child(crate::ui::spec_text(s.label)))
                            // CLEAR ("Clear all items") once it holds an item (live 1722: Routing curve's Points; ec67-override s10:
                            // Edit curve's Points overrides).
                            .when(items > 0, |d| {
                                d.child(
                                    div()
                                        .id(SharedString::from(format!("clear-{path}")))
                                        .debug_selector(|| format!("clear-{path}"))
                                        .px(noshape_ui::spaced(4.))
                                        .text_size(noshape_ui::text_step(11.))
                                        .font_weight(noshape_ui::bold())
                                        .text_color(noshape_ui::role::text_label())
                                        .map(noshape_ui::word_button)
                                        .cursor_pointer()
                                        .tooltip(crate::ui::tooltip("Clear all items"))
                                        .child("CLEAR")
                                        .map(|d| crate::ui_script::mark(d, || "button:CLEAR".to_string()))
                                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                            // CLEAR is a plain label: the press takes the keyboard out of the dialog (live
                                            // tg110-col-clear s16: no field focused, Sketch profile still active).
                                            let item = format!("{arr_id}.");
                                            this.keyboard_left = true;
                                            this.inputs.retain(|p, _| !p.starts_with(&item));
                                            this.set_value(arr_id, ParamValue::Array(Vec::new()), cx);
                                            cx.notify();
                                        })),
                                )
                            }),
                    );
                // Routing curve, Single mode (live 1722): only the active
                // point's row; a click on a point in the graphics switches it.
                for k in self.shown_items(arr_id, items) {
                    let key = format!("{arr_id}.{k}");
                    let closed = self.closed_items.contains(&key);
                    let inner = if closed { Vec::new() } else { noshape_ui::on_tint(blamed, || self.render_params(item_specs, Some((arr_id, k)), Vec::new(), window, cx)) };
                    let title = match (s.item_template, values.array(arr_id).get(k)) {
                        (Some(t), Some(it)) => self.item_label(t, it, item_specs, arr_id, k),
                        // No label template: the item's name alone (live iso72-two-curves: two "Curve" entries).
                        _ => capitalize(item_label),
                    };
                    col = col.child(
                        v_flex()
                            .relative()
                            .pl(noshape_ui::spaced(6.))
                            .border_l_1()
                            .border_color(noshape_ui::role::border_subtle())
                            .map(noshape_ui::item_settings)
                            .child(
                                h_flex()
                                    .justify_between()
                                    // ▾ / › folds the item (live 1722: "Point 0 (click to collapse)").
                                    .child(
                                        h_flex()
                                            .id(SharedString::from(format!("fold-{path}-{k}")))
                                            .gap(noshape_ui::between(4.))
                                            .when(noshape_ui::floating(), |d| d.flex_1().min_w_0())
                                            .map(noshape_ui::fold_row)
                                            .cursor_pointer()
                                            .tooltip(crate::ui::tooltip(format!("{title} (click to {})", if closed { "expand" } else { "collapse" })))
                                            .child(crate::ui::fold_arrow(!closed, crate::ui::glyph(if closed { "expander-right" } else { "expander-down" }, 10., noshape_ui::role::text_primary())))
                                            .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(title.clone()))
                                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                if !this.closed_items.remove(&key) {
                                                    this.closed_items.insert(key.clone());
                                                }
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("rm-{path}-{k}")))
                                            .debug_selector(|| format!("rm-{path}-{k}"))
                                            // `{"button": "x", "field": <the array>, "index": k}` (live cl100-delete-row: Overrides).
                                            .map(|d| crate::ui_script::mark(d, || format!("button:x:{}:{k}", crate::i18n::spec(s.label))))
                                            .cursor_pointer()
                                            .group("field-x")
                                            // Live (dialogs/extrude-03): Onshape's × glyph, 7 px ink, #666.
                                            .map(|d| if noshape_ui::floating() { crate::os_ui::row_x(d) } else { d.child(crate::ui::glyph("ui-clear", 9., noshape_ui::role::icon_faint()).group_hover("field-x", |s| s.text_color(noshape_ui::role::form_error()))) })
                                            // The entry taking its place has its selection field active (live cl100-delete-row s20: Frames).
                                            .on_click({
                                                let rm = remove(k);
                                                cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                                    rm(this, ev, window, cx);
                                                    this.activate_entry_query(arr_id, k, item_specs, window, cx);
                                                })
                                            }),
                                    ),
                            )
                            .children(inner),
                    );
                }
                // A button: a click leaves the keyboard on it (live iso72-equal-off s7, cl100 s10: focus "Position" /
                // "Overrides", the array's name).
                let add_focus = self.tab_stop(&format!("add:{path}"), cx);
                let collapse = s.hints.has(Hints::COLLAPSE_ARRAY_ITEMS);
                col = col.child(Self::tab_stop_element(
                    div()
                        .id(SharedString::from(format!("add-{path}")))
                        .debug_selector(|| format!("add-{path}"))
                        .map(|d| noshape_ui::on_tint(blamed, || noshape_ui::wide_button(d)))
                        .child(format!("Add {item_label}"))
                        .map(|d| crate::ui_script::mark(d, || format!("button:Add {item_label}")))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            let mut v = ParamValues::default();
                            fill_defaults(item_specs, &mut v, &this.units);
                            let arr = this.feature.params.0.entry(arr_id.to_string()).or_insert_with(|| ParamValue::Array(vec![]));
                            if let ParamValue::Array(a) = arr {
                                // "Match last item" values follow the previous item.
                                if let Some(last) = a.last() {
                                    for spec in item_specs.iter().filter(|p| p.hints.has(Hints::MATCH_LAST_ARRAY_ITEM)) {
                                        if let Some(val) = last.get(spec.id) {
                                            v.set(spec.id, val.clone());
                                        }
                                    }
                                }
                                // New items take focus on their first shown selection field; with none shown the active field
                                // stays (live iso72-one-curve s8: Add Curve keeps Select face, its Select point is off). A
                                // collapsing array's new item comes folded, its fields hidden (live ec67-override s10).
                                let shown = item_specs.iter().find(|p| matches!(p.kind, ParamKind::Query { .. }) && p.is_visible(&v)).map(|p| p.id);
                                a.push(v);
                                if collapse {
                                    this.closed_items.insert(format!("{arr_id}.{}", a.len() - 1));
                                } else if let Some(q) = shown {
                                    // The new active field takes the keyboard from the button (live
                                    // fv51-variable-point-on-edge s17: Add point on edge, focus "Edge").
                                    this.active_query = Some(item_path(arr_id, a.len() - 1, q));
                                    this.focus_dialog_pending = true;
                                    this.keyboard_left = false;
                                }
                            }
                            this.changed(cx);
                            cx.notify();
                        })),
                    &add_focus,
                    Focus::Box,
                ));
                col.into_any_element()
            }
            // Reference parameters (TableData, ImageData, PartStudioData, …):
            // the labelled field and its "Select …" panel (fs_reference.rs).
            ParamKind::Reference { kind } => {
                let chosen = values.text(s.id).to_string();
                self.render_reference_field(s.label, path, *kind, &chosen, cx)
            }
            ParamKind::Lookup { table } => {
                let cur = values.lookup(s.id).to_vec();
                let path_s = path.to_string();
                let table: &'static str = table;
                // Live (dialogs/hole-01): no header row; each level is a 22 px row
                // with its name right-aligned (12 px #999, dark too: dk-977) in an 88 px column and an
                // underline select ("Hole type ▾ Drilled", "Drill size ▾ 1/4"); the
                // first underline 27 px under the field above.
                let mut row = v_flex().w_full().gap(px(noshape_ui::level_gap()));
                let mut prefix_path: Vec<String> = Vec::new();
                let mut level = 0;
                loop {
                    let opts = noshape_model::features::hole_tables::table_levels(table, &prefix_path);
                    if opts.is_empty() || level > 6 {
                        break;
                    }
                    let name = noshape_model::features::hole_tables::table_level_name(table, &prefix_path).unwrap_or("");
                    let chosen = cur.get(level).cloned().or_else(|| noshape_model::features::hole_tables::table_level_default(table, &prefix_path)).unwrap_or_default();
                    let lvl = level;
                    let ps2 = path_s.clone();
                    let base_path = prefix_path.clone();
                    let was = chosen.clone();
                    let items = opts.iter().map(|o| (SharedString::from(o.0.to_string()), SharedString::from(o.1.to_string()))).collect();
                    let sel = self.os_select(
                        &format!("{path}#{level}"),
                        items,
                        &chosen,
                        move |this, id, cx| {
                            let mut np = base_path.clone();
                            np.truncate(lvl);
                            np.push(id.to_string());
                            // A table's level picked redraws it: nothing has the keyboard (live et52-iso-m10 s6: External
                            // thread's Standard; et112-size-list s15, -tpi-list s15: Size, Threads/inch; hole17 M5 → M6).
                            this.keyboard_left = true;
                            this.blur_pending = true;
                            // The level's own value picked again is no edit (Chrome fires no change): ✓ stays off and
                            // the deeper levels keep theirs (live ev1212-hole-countersink s10: Hole type Drilled again).
                            if *id != *was {
                                this.set_lookup(&ps2, np, cx);
                            }
                        },
                        cx,
                    );
                    sel.update(cx, |s, _| s.set_height(22.));
                    // Named by its level too: live's runner takes Hole's "Hole type" by its label
                    // (ev1212-hole-countersink s10).
                    let field = format!("field:{name}");
                    let control = crate::ui_script::mark(div().flex_1().min_w_0().child(sel), move || field);
                    row = row.child(noshape_ui::level_field(name, control));
                    prefix_path.push(chosen);
                    level += 1;
                }
                row.into_any_element()
            }
        };
        Some(el)
    }

    /// Part Studio picker and part checklist for Derived.
    fn render_derived_picker(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.feature.params.text("partStudio").to_string();
        let external = crate::derived::ExternalRef::parse(&current);
        if let Some(r) = &external {
            self.resolve_external(r.clone(), cx);
        }
        let ext_info = self.ext_info.clone().filter(|i| i.key == current);
        // Live (part-studio/403–418): the "Part Studio" field opens the
        // Select Part Studio panel (shared with FeatureScript references),
        // where the studio or one of its parts is picked and a configured
        // studio's inputs are set (Generate); none of it shows in the dialog.
        let value = self.derived_reference_value();
        let field = self.render_reference_field("Part Studio", "partStudio", noshape_model::params::ReferenceKind::PartStudio, &value, cx);
        let update = ext_info.as_ref().and_then(|i| i.newer.clone()).zip(external.clone()).map(|(newer, r)| {
            h_flex()
                .gap(noshape_ui::room(7.))
                .p(noshape_ui::room(5.25))
                .rounded(noshape_ui::corner(5.25))
                .bg(with_alpha(noshape_ui::role::info_fill(), 0.12))
                .map(noshape_ui::page_notice)
                .text_size(noshape_ui::text_step(10.5))
                .text_color(noshape_ui::role::info_fill())
                .child(div().flex_1().child(format!("Newer version available: {}", newer.label)))
                .child(Button::new("derived-update").label("Update").xsmall().map(noshape_ui::outlined_word).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let to = crate::derived::ExternalRef { microversion: newer.microversion, ..r.clone() };
                    this.set_value("partStudio", ParamValue::Text(to.key()), cx);
                })))
                .into_any_element()
        });
        // Live (qa5 DER1): 5 px under the field, as under a selection field.
        v_flex().w_full().pb(noshape_ui::spaced(5.)).child(field).children(update).into_any_element()
    }

    /// The Derived source as a reference value for the panel: `tab[#part,part]`,
    /// then the source configuration after a tab (`input=value;…`).
    pub fn derived_reference_value(&self) -> String {
        let studio = self.feature.params.text("partStudio").to_string();
        let parts: Vec<String> = self.feature.params.query("parts").iter().filter_map(|r| match r {
            Reference::Body(b) => Some(b.to_string()),
            _ => None,
        }).collect();
        let base = crate::fs_reference::parts_value(&studio, &parts);
        let cfg = noshape_model::regen::features::importing::derived_configuration(&self.feature.params);
        if cfg.0.is_empty() {
            return base;
        }
        let pairs: Vec<String> = cfg.0.iter().map(|(k, v)| format!("{k}={v}")).collect();
        format!("{base}\t{}", pairs.join(";"))
    }

    /// A pick in the Select Part Studio panel: the studio (all its parts) or one of its parts; another part of the
    /// studio whose parts are picked is added to them (live maker-io-1125: "Parts (2)").
    pub fn pick_derived_source(&mut self, value: &str, cx: &mut Context<Self>) {
        use noshape_model::regen::features::importing::DERIVED_CONFIG_PREFIX;
        let (base, cfg) = value.split_once('\t').unwrap_or((value, ""));
        let (key, picked) = crate::fs_reference::value_parts(base);
        let body = |p: &str| {
            let local = self.derived_sources.iter().find(|s| s.tab == key).and_then(|s| s.parts.iter().find(|(b, _)| b.to_string() == p).map(|(b, _)| b.clone()));
            local.or_else(|| self.ext_info.as_ref().filter(|i| i.key == key).and_then(|i| i.parts.iter().find(|(b, _)| b.to_string() == p).map(|(b, _)| b.clone())))
        };
        let same = !picked.is_empty() && self.feature.params.text("partStudio") == key;
        let mut bodies: Vec<Reference> = if same { self.feature.params.query("parts").to_vec() } else { Vec::new() };
        for b in picked.iter().filter_map(|p| body(p)).map(Reference::Body) {
            if !bodies.contains(&b) {
                bodies.push(b);
            }
        }
        self.feature.params.0.retain(|k, _| !k.starts_with(DERIVED_CONFIG_PREFIX));
        for kv in cfg.split(';').filter(|s| !s.is_empty()) {
            if let Some((k, v)) = kv.split_once('=') {
                self.feature.params.set(&format!("{DERIVED_CONFIG_PREFIX}{k}"), ParamValue::Text(v.to_string()));
            }
        }
        self.feature.params.set("parts", ParamValue::Query(bodies));
        // Clicking the selected studio again clears the field (live).
        let key = if key.is_empty() { String::new() } else { key };
        self.set_picked_text("partStudio", key, cx);
    }

    /// A reference picked in its panel: applied at once, as the field's input (left from before the picker drew it)
    /// isn't drawn to take it (live der46-derived-edit-source s10: the picked studio previews).
    pub fn set_picked_text(&mut self, path: &str, text: String, cx: &mut Context<Self>) {
        if self.inputs.contains_key(path) {
            self.baselines.insert(path.to_string(), text.clone());
        }
        self.set_value(path, ParamValue::Text(text), cx);
    }

    /// Load the label, parts and update status of an external source in the background.
    fn resolve_external(&mut self, r: crate::derived::ExternalRef, cx: &mut Context<Self>) {
        let key = r.key();
        if self.ext_info.as_ref().is_some_and(|i| i.key == key) || self.ext_task.is_some() {
            return;
        }
        self.ext_task = Some(cx.spawn(async move |this, cx| {
            let r2 = r.clone();
            let info = cx
                .background_spawn(async move {
                    let parts = crate::derived::external_context(&r2).map(|c| c.bodies.iter().map(|b| (b.id.clone(), b.name.clone())).collect()).unwrap_or_default();
                    let newer = crate::derived::newer_version(&r2);
                    ExtInfo { key: r2.key(), parts, newer }
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.ext_info = Some(info);
                this.ext_task = None;
                cx.notify();
            });
        }));
    }

    /// A value or checkbox shown disabled: a read-only output, or any of them in a version.
    fn disabled(&self, s: &ParamSpec) -> bool {
        s.hints.has(Hints::READ_ONLY) || self.read_only && matches!(s.kind, ParamKind::Num(_) | ParamKind::Bool { .. })
    }

    /// A read-only output's text: the value the model computed (an angle as the dialog writes angles, "80.406 deg").
    fn read_only_text(&self, s: &ParamSpec, path: &str, values: &ParamValues) -> String {
        let text = self.computed.get(path).cloned().or_else(|| values.expr(s.id).map(|e| e.text.clone())).unwrap_or_default();
        match &s.kind {
            ParamKind::Num(n) if n.kind == noshape_model::params::NumKind::Angle => dialog_angle_text(&text),
            _ => text,
        }
    }

    /// Input element for a numeric or text value.
    fn render_inline_value(&mut self, s: &ParamSpec, path: &str, values: &ParamValues, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Read-only outputs (Variable "Distance", "Along X"…): the value the
        // model computed, gray, not editable.
        if self.disabled(s) {
            let text = self.read_only_text(s, path, values);
            // (Clicked by its label all the same: live edit-curve-details-degree-points-spans, Degree.)
            let id = s.id;
            // No Tab stop, but Tab goes on from it after a press (live edit-curve-details-degree-points-spans s29).
            let from = self.tab_stops.entry(format!("ro:{path}")).or_insert_with(|| cx.focus_handle().tab_stop(false)).clone();
            return Some(crate::ui_script::mark(div(), || self.script_field_name(s)).id(SharedString::from(format!("ro-{path}"))).track_focus(&from).debug_selector(|| format!("ro-{id}")).w_full().h(noshape_ui::sm(26.)).flex().items_center().justify_end().pr(noshape_ui::spaced(4.)).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well())).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_faint()).child(text)
                // A press on it takes the keyboard from the dialog's field (live fields-helix-end-point-profiles-3 s5).
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, _| this.keyboard_left = true))
                .into_any_element());
        }
        let text = match (&s.kind, values.get(s.id)) {
            (ParamKind::Num(n), Some(ParamValue::Expr(e))) if n.kind == noshape_model::params::NumKind::Angle => dialog_angle_text(&e.text),
            (ParamKind::Num(n), Some(ParamValue::Expr(e))) if n.kind == noshape_model::params::NumKind::Real => blurred_real(&e.text).unwrap_or_else(|| e.text.clone()),
            (ParamKind::Num(_) | ParamKind::Bool { .. }, Some(ParamValue::Expr(e))) => e.text.clone(),
            (ParamKind::Text { .. }, Some(ParamValue::Text(t))) => t.clone(),
            (ParamKind::Num(_), _) | (ParamKind::Text { .. }, _) => String::new(),
            _ => return None,
        };
        let state = self.ensure_input(path, &text, window, cx);
        // Live (ui-var2/04, 07): the field shows the applied text's error,
        // not the typed one's: "10 d" being typed isn't pink yet, and an
        // applied bad value stays pink while the next one is typed.
        let editing = state.read(cx).focus_handle(cx).is_focused(window) && self.baselines.get(path).is_some_and(|b| *b != *state.read(cx).value());
        let err = if editing { self.baselines.get(path).and_then(|b| noshape_units::parse(b).err()).map(|e| e.to_string()) } else { self.parse_errors.get(path).cloned() };
        let num = match &s.kind {
            ParamKind::Num(n) => Some(*n),
            _ => None,
        };
        // Onshape: an accepted value displays converted to the document
        // units (and an expression its result); focusing shows the text.
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        // The text before editing started: Esc reverts to it (see `baselines`). The field the Create variable
        // popup belongs to isn't left: its typed `#name` isn't applied while the popup is open (live).
        if !focused && self.create_var.as_ref().is_none_or(|c| c.path != path) {
            self.baselines.insert(path.to_string(), text.clone());
        }
        let converted = num.filter(|_| !focused && err.is_none()).and_then(|n| self.converted_text(path, n, &text));
        let path_s = path.to_string();
        let st2 = state.clone();
        let st3 = state.clone();
        let create_var_popup = self.create_var.as_ref().is_some_and(|c| c.path == path).then(|| self.render_create_variable(window, cx));
        // Live (part-studio/155): a value that doesn't evaluate (bad syntax,
        // an unknown #variable) is pink with a red underline and the hover
        // tooltip "Enter a valid expression.". Live (ui-var/03): Enter
        // shows it in the still focused field; typing hides it again.
        let applied = self.baselines.get(path).cloned().unwrap_or_else(|| text.clone());
        let eval_err = num.filter(|_| !applied.trim().is_empty()).and_then(|n| noshape_units::evaluate_as(&applied, n.kind.dim(), &self.units, &self.variables).err());
        // Live (behaviours "qa (2026-10-28) feature dialogs: the failing parameter is marked red"): a parameter the
        // feature's error blames takes the same pink fill and red rule, focused or not; ✓ stays enabled.
        let blamed = if path == s.id { self.field_error(s.id) } else { None };
        let invalid = err.is_some() || eval_err.is_some() || (num.is_some() && self.out_of_range(path, &applied)) || blamed.is_some();
        // Live (ui (10-26 c)): the hover says why ("Cannot use angle as length.").
        let invalid_tip = match &eval_err {
            // Live vd469-delete-used-feature s25: a stored `#name` whose variable is gone.
            Some(noshape_units::ExprError::Eval(noshape_units::EvalError::UndefinedVariable(_))) if !focused => VARIABLE_NOT_FOUND.to_string(),
            Some(e) => crate::quantity_field::eval_message(e),
            None if num.is_some() && self.out_of_range(path, &applied) => self.range_message(path, &applied),
            None if err.is_none() && blamed.is_some() => blamed.clone().unwrap_or_default(),
            None => crate::quantity_field::INVALID_TIP.to_string(),
        };
        let field = v_flex().id(SharedString::from(format!("num-{path}")));
        // A right press gives the field the keyboard, its text all selected, as a browser's input (live
        // dialog-number-rclick-menu: "Depth", [0, 5]).
        let st_r = state.clone();
        let field = field.capture_any_mouse_down(move |e, window, cx| {
            if e.button != MouseButton::Right {
                return;
            }
            st_r.update(cx, |s, cx| {
                window.focus(&s.focus_handle(cx), cx);
                s.select_all(window, cx);
            });
        });
        let field = self.completion_keys(field, path, cx);
        // Enter in a changed field applies it; the next Enter commits.
        let (p_ent, st_ent) = (path.to_string(), state.clone());
        let field = field.capture_action(cx.listener(move |this, _: &crate::actions::Accept, window, cx| {
            if this.apply_on_enter(&p_ent, &st_ent, window, cx) {
                cx.stop_propagation();
            }
        }));
        // ↑ / ↓ step a plain, committed value and commit it (live); with the
        // autofill list open they move in the list (completion_keys first).
        let field = if num.is_some() {
            use gpui_kit::base::actions::{SelectDown, SelectUp};
            use gpui_kit::component::input::{MoveDown, MoveUp};
            let (p_up, st_up, p_dn, st_dn) = (path.to_string(), state.clone(), path.to_string(), state.clone());
            let (p_su, st_su, p_sd, st_sd, p_k, st_k) = (path.to_string(), state.clone(), path.to_string(), state.clone(), path.to_string(), state.clone());
            let shift = crate::quantity_field::StepMods { shift: true, ctrl: false };
            field
                // Shift+↑ / ↓ (the input's select-up / -down): ×10.
                .capture_action(cx.listener(move |this, _: &SelectUp, window, cx| {
                    if this.step_number(&p_su, &st_su, true, shift, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(move |this, _: &SelectDown, window, cx| {
                    if this.step_number(&p_sd, &st_sd, false, shift, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                // Ctrl+↑ / ↓ (no input binding): ×0.1. Alt+↑ / ↓ steps as a plain arrow (live feel/fields.json), not
                // the text field's own Alt move.
                .capture_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                    let k = &e.keystroke;
                    if k.key != "up" && k.key != "down" {
                        return;
                    }
                    let ctrl = crate::quantity_field::step_ctrl(&k.modifiers);
                    if ctrl == k.modifiers.alt {
                        return;
                    }
                    let mods = crate::quantity_field::StepMods { shift: k.modifiers.shift, ctrl };
                    if this.step_number(&p_k, &st_k, k.key == "up", mods, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(move |this, _: &MoveUp, window, cx| {
                    let mods = window.modifiers();
                    if this.step_number(&p_up, &st_up, true, crate::quantity_field::StepMods { shift: mods.shift, ctrl: mods.control || mods.platform }, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(move |this, _: &MoveDown, window, cx| {
                    let mods = window.modifiers();
                    if this.step_number(&p_dn, &st_dn, false, crate::quantity_field::StepMods { shift: mods.shift, ctrl: mods.control || mods.platform }, window, cx) {
                        cx.stop_propagation();
                    }
                }))
        } else {
            field
        };
        // An unlabelled box (a row drawn with an icon, a number beside a checkbox) is named by its order in the dialog,
        // as painted (live 1991; rc68-target-length: Target length 0, rc68-offset: the point's X before its Y and Z).
        let icon = param_icon(self.ty.id, s.id).is_some();
        let unlabelled = (icon || path == s.id && self.is_companion(s.id)).then(|| {
            self.unlabelled_boxes.push(path.to_string());
            self.unlabelled_boxes.len() - 1
        });
        // An array item's box counts the boxes above it with its label (live fv51-variable-two-vertices: the first
        // vertex's Radius is "Radius" #1, after the fillet's own).
        let item = (!icon && path != s.id).then(|| {
            let n = self.item_boxes.iter().filter(|(l, _)| *l == s.label).count();
            self.item_boxes.push((s.label, path.to_string()));
            n
        });
        // Esc in a changed field reverts it; the next Esc cancels the dialog.
        let (p_esc, st_esc) = (path.to_string(), state.clone());
        // (The kit's revert: the focus leaves the field too.)
        let field = field.capture_action(cx.listener(move |this, _: &crate::actions::Cancel, window, cx| {
            if let Some(good) = this.good_text_for_escape(&p_esc, &st_esc, cx) {
                st_esc.update(cx, |s, _| s.set_escape_text(good.into(), window));
            }
            if !st_esc.update(cx, |s, cx| s.revert_escape(window, cx)) {
                return;
            }
            cx.stop_propagation();
            this.keyboard_left = true;
            let base = st_esc.read(cx).value().to_string();
            this.baselines.insert(p_esc.clone(), base.clone());
            this.escape_reverted = Some(p_esc.clone());
            this.on_text_changed(&p_esc, base, cx);
            cx.notify();
        }));
        // A configured field says so (live cf469-configure-from-dialog s27: "Depth: 10 mm (Configured)").
        let configured = if self.configured.contains(path) { " (Configured)" } else { "" };
        // Its ± button holding the keyboard (Tab out of the box) counts as the field's (live mistake-fillet-too-big s18).
        let own_focus = focused || self.tab_stops.get(&format!("tol:{path}")).is_some_and(|h| h.is_focused(window));
        let text_tip = ((matches!(s.kind, ParamKind::Text { .. }) || (converted.is_none() && num.is_some())) && !invalid && !own_focus).then(|| format!("{}: {}", s.label, state.read(cx).value()).trim_end().to_string() + configured);
        Some(
            field
                .gap(noshape_ui::room(1.75))
                // Onshape underline field: no box, 1 px #d7d7d7 underline (blue on hover/focus),
                // invalid values get a pink fill and red underline (§3.9, §4.2).
                // The whole field box takes clicks and shows the I-beam.
                .child(gpui_kit::base::input::input_frame(
                    div()
                        .id(SharedString::from(format!("numf-{path}")))
                        .debug_selector(|| format!("numf-{path}"))
                        // Named as shown: a row drawn with an icon has no name, only its order; a box beside a checkbox
                        // answers to its label and its order.
                        .when(!icon && item.is_none(), |d| crate::ui_script::mark(d, || self.script_field_name(s)))
                        .when_some(item, |d, n| crate::ui_script::mark(d, || self.script_item_name(s.label, path, n)))
                        .when_some(unlabelled, |d, n| crate::ui_script::mark(d, || format!("field:#{n}")))
                        .map(|d| noshape_ui::value_box(d, focused, invalid))
                        // A gone `#name`'s tip is a page tooltip live's recorder reads (vd469-delete-used-feature s25), not
                        // the input's native title.
                        .map(|d| if invalid && invalid_tip == VARIABLE_NOT_FOUND {
                            crate::ui::with_dialog_field_tooltip(crate::quantity_field::invalid_field_tip(d, true, String::new()), invalid_tip, -noshape_ui::hairline())
                        } else {
                            crate::quantity_field::invalid_field_tip(d, invalid, invalid_tip)
                        })
                        // A text field: "Header:" while empty (live tg130-header-empty s14); a number as typed, "Depth: 25 mm" (tt409-dialog-field).
                        .when_some(text_tip, |d, t| d.tooltip(crate::ui::tooltip(t)))
                        // Live (dom/caret-inputs.json): `.os-param-number` / `.os-param-text` pad 3 px
                        // at the sides (numbers end 3 px from the right edge).
                        .child(div().when(converted.is_some(), |d| d.opacity(0.)).child(Input::new(&state).small().appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::spaced(3.)).when(num.is_some() && noshape_ui::numbers_at_end(), |i| i.text_align(TextAlign::Right))))
                        .when_some(converted, |d, c| {
                            // Live: hovering shows "Depth: 32.1 mm".
                            let tip = format!("{}: {c}", s.label);
                            d.child(
                                div()
                                    .id(SharedString::from(format!("numv-{path}")))
                                    .tooltip(crate::ui::tooltip(tip))
                                    .absolute()
                                    .inset_0()
                                    .px(noshape_ui::field_side(3.))
                                    .flex()
                                    .items_center()
                                    // Onshape right-aligns numbers.
                                    .when(noshape_ui::numbers_at_end(), |d| d.justify_end())
                                    .text_size(noshape_ui::text_step(13.33))
                                    .text_color(noshape_ui::role::text_primary())
                                    .cursor_text()
                                    .child(c)
                                    .on_mouse_down(MouseButton::Left, cx.listener(move |_, _: &MouseDownEvent, window, cx| {
                                        st3.update(cx, |s, cx| s.focus(window, cx));
                                        cx.notify();
                                    })),
                            )
                        }),
                ))
                .when_some(self.completion.as_ref().filter(|c| c.key == path), |d, c| {
                    let view = cx.entity();
                    d.child(c.render_end(&self.variables, &self.units, move |i, window, cx| view.update(cx, |this, cx| this.accept_completion(Some(i), window, cx))))
                })
                .children(create_var_popup)
                .when_some(num, |d, _| {
                    // The wheel steps a focused field like ↑ / ↓ (live: only
                    // while focused; unfocused it does nothing).
                    let p_wheel = path_s.clone();
                    d.on_scroll_wheel(cx.listener(move |this, e: &ScrollWheelEvent, window, cx| {
                        if !st2.read(cx).focus_handle(cx).is_focused(window) {
                            return;
                        }
                        let dy = crate::quantity_field::wheel_delta(e);
                        if dy.abs() < 1e-6 {
                            return;
                        }
                        cx.stop_propagation();
                        let mods = crate::quantity_field::StepMods { shift: e.modifiers.shift, ctrl: crate::quantity_field::step_ctrl(&e.modifiers) };
                        this.step_number(&p_wheel, &st2, dy > 0., mods, window, cx);
                    }))
                })
                .into_any_element(),
        )
    }

    /// Set a lookup path, its lower levels kept where the new branch has them.
    pub(crate) fn set_lookup(&mut self, path: &str, lp: Vec<String>, cx: &mut Context<Self>) {
        let table = match self.spec_for_path(path).map(|s| &s.kind) {
            Some(ParamKind::Lookup { table }) => Some(*table),
            _ => None,
        };
        let was = self.values_for_path_mut(path).map(|(v, id)| v.lookup(&id).to_vec()).unwrap_or_default();
        let full = match table {
            Some(t) => noshape_model::features::hole_tables::repicked_path(t, &lp, &was),
            None => lp,
        };
        self.set_value(path, ParamValue::Lookup(full), cx);
        if self.feature.type_id == "hole" {
            // Copy the size's values into the numeric fields and rebuild the inputs so they show them. Onshape's
            // client applies the lookup table itself; std's holeEditLogic only switches standards
            // (HOLE-SIZE-NO-DIAMETER: Drill size 3/8 left Ø6.35).
            noshape_model::features::hole_tables::apply_table_to_params(&mut self.feature.params);
            self.inputs.clear();
            self.changed(cx);
        }
    }
}


/// A real written with more than 3 decimals as its field shows it unfocused, rounded to 3 without trailing zeros (live
/// hole-tapped-blind-ok: Tap clearance "5.039", "1.89"); `None`: shown as written.
fn blurred_real(text: &str) -> Option<String> {
    let t = text.trim();
    let n: f64 = t.parse().ok()?;
    if t.split_once('.').is_none_or(|(_, d)| d.len() <= 3) {
        return None;
    }
    let short = format!("{n:.3}");
    let short = short.trim_end_matches('0').trim_end_matches('.');
    Some(if short == "-0" { "0".to_string() } else { short.to_string() })
}

/// A length parameter as its field shows it: converted to the workspace
/// units ("6.35 mm" for "0.25 in").
pub fn shown_length(f: &Feature, id: &str, units: &UnitPrefs, vars: &std::collections::BTreeMap<String, noshape_units::Quantity>) -> Option<String> {
    let e = f.params.expr(id)?;
    // (A Variable's angle and number values too: its row reads them evaluated.)
    let dim = match id {
        "angleValue" => noshape_units::Dim::ANGLE,
        "numberValue" => noshape_units::Dim::UNITLESS,
        _ => noshape_units::Dim::LENGTH,
    };
    let q = noshape_units::evaluate_as(&e.text, dim, units, vars).ok()?;
    let shown = noshape_units::format_quantity(q, units);
    // A name reads degrees as "deg" (live variable-type-angle: "#wall_thickness = 0 deg").
    Some(if dim == noshape_units::Dim::ANGLE { dialog_angle_text(&shown) } else { shown })
}

/// Feature schemas are static (registry), so array item specs live forever.
/// Parameters shown with an icon instead of their label (live Hole dialog).
fn param_icon(feature: &str, param: &str) -> Option<&'static str> {
    match (feature, param) {
        ("hole", "holeDiameterV3") => Some("hole-diameter"),
        ("hole", "holeDepthV3" | "holeDepthComputedV3") => Some("hole-depth"),
        // (A Custom tip angle's value sits under the select with its own "Tip angle" label: live hole-tip-angle-custom.)
        ("hole", "tipAngleStyle") => Some("hole-drill-angle"),
        // Counterbore, countersink and tap rows too (qa5 ADV4: text labels
        // truncated the values); our own drawings of Onshape's ideas.
        ("hole", "cBoreDiameterV3") => Some("hole-cbore-diameter"),
        ("hole", "cBoreDepthV3") => Some("hole-cbore-depth"),
        ("hole", "cSinkDiameterV3") => Some("hole-csink-diameter"),
        ("hole", "cSinkAngleV3") => Some("hole-csink-angle"),
        // Live (ADV4): the tap drill row shows the plain diameter icon.
        ("hole", "tapDrillDiameterV3") => Some("hole-diameter"),
        ("hole", "tapClearance") => Some("hole-tap-clearance"),
        ("hole", "tappedDepthV3") => Some("hole-tapped-depth"),
        // Live (part-studio/102, dom/dialog-copy-here.txt): Translate by
        // XYZ rows start with an axis icon instead of a label.
        // Live (mate-connector-realign-move): Move's translations sit beside the axis arrows, unlabelled.
        ("mateConnector", "translationX") => Some("xyz-along-x"),
        ("mateConnector", "translationY") => Some("xyz-along-y"),
        ("mateConnector", "translationZ") => Some("xyz-along-z"),
        ("transform", "dx") => Some("xyz-along-x"),
        ("transform", "dy") => Some("xyz-along-y"),
        ("transform", "dz") => Some("xyz-along-z"),
        // Live 1722: a Routing curve point's X / Y / Z offsets.
        ("routingCurve", "dx") => Some("xyz-along-x"),
        ("routingCurve", "dy") => Some("xyz-along-y"),
        ("routingCurve", "dz") => Some("xyz-along-z"),
        _ => None,
    }
}

impl FeatureDialog {
    /// The items of an array's box that show: all, except Routing curve's Single mode, only the active point
    /// (live 1722; a click on a point in the graphics switches it).
    /// Routing curve's Previous / Next (std 3132 `previousPoint` / `nextPoint`): the active point steps, wrapping round.
    fn step_routing_point(&mut self, step: i64, cx: &mut Context<Self>) {
        let count = self.feature.params.array("points").len() as i64;
        if count == 0 {
            return;
        }
        let at = self.feature.params.expr("pointIndex").and_then(|x| x.cached.map(|q| q.value).or_else(|| x.text.trim().parse().ok())).map_or(0, |v| v.max(0.0) as i64);
        let next = (at + step).rem_euclid(count);
        self.set_value("pointIndex", ParamValue::Expr(noshape_units::ExprValue::new(next.to_string())), cx);
    }

    pub(crate) fn shown_items(&self, arr: &str, items: usize) -> Vec<usize> {
        if self.feature.type_id == "routingCurve" && arr == "points" && self.feature.params.is("pointsEditType", "SINGLE") {
            if items == 0 {
                return Vec::new();
            }
            let at = self.feature.params.expr("pointIndex").and_then(|x| x.cached.map(|q| q.value).or_else(|| x.text.trim().parse().ok())).map_or(0, |v| (v.max(0.0) as usize).min(items - 1));
            return vec![at];
        }
        (0..items).collect()
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn item_slice(item: &Arc<Vec<ParamSpec>>) -> &'static [ParamSpec] {
    // SAFETY-free: the registry is a `LazyLock` static that is never dropped,
    // so the Arc it owns lives for the whole program. Leak a clone of the Arc
    // once per call site; the Vec itself is shared, not copied.
    let leaked: &'static Arc<Vec<ParamSpec>> = Box::leak(Box::new(item.clone()));
    leaked.as_slice()
}

impl Render for FeatureDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _t = noshape_render::perf::scope("fd.render");
        self.unlabelled_boxes.clear();
        self.item_boxes.clear();
        if std::mem::take(&mut self.focus_dialog_pending) {
            window.focus(&self.focus, cx);
        }
        if let Some(s) = self.focus_select_pending.take().and_then(|p| self.selects.get(&p).cloned()) {
            let h = s.update(cx, |s, cx| s.focus_handle(cx));
            window.focus(&h, cx);
        }
        if std::mem::take(&mut self.blur_pending) {
            window.blur(cx);
        }
        if let Some((arr, k)) = self.entry_query_pending
            && let Some(ParamKind::Array { item, .. }) = self.ty.params.iter().find(|p| p.id == arr).map(|p| p.kind.clone())
            && k < self.feature.params.array(arr).len()
            && item.iter().any(|p| matches!(p.kind, ParamKind::Query { .. }) && p.is_visible(&self.entry_values(arr, k)))
        {
            cx.defer_in(window, move |this, window, cx| this.activate_entry_query(arr, k, &item, window, cx));
        }
        if std::mem::take(&mut self.plane_let_go) && self.tab_stops.get("q:sketchPlane").is_some_and(|h| h.is_focused(window)) {
            window.focus(&self.focus, cx);
        }
        if std::mem::take(&mut self.focus_active_pending)
            && let Some(q) = self.active_query.clone()
        {
            let h = self.tab_stop(&format!("q:{q}"), cx);
            window.focus(&h, cx);
            self.keyboard_left = false;
        }
        let form = &noshape_ui::t().form;
        let help_focus = self.tab_stop("help", cx);
        let final_focus = self.tab_stop("final", cx);
        let params: &'static [ParamSpec] = self.ty.params.as_slice();
        self.live_y.set(0.);
        let (mut switches, footer_extra) = match self.extra.clone() {
            Some(f) => f(window, cx),
            None => (Vec::new(), None),
        };
        if self.configure_mode {
            // Live (psb 10-21 g): configure mode ends with ☑ "Unsuppressed",
            // so suppression can be configured too.
            let key = noshape_model::configuration::SUPPRESSED_PARAM;
            let mut el = div().id("cfg-unsuppressed").cursor_pointer().child(crate::ui::os_checkbox("cfg-unsuppressed-box", "Unsuppressed", !self.feature.suppressed)).capture_any_mouse_down(cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                if e.button == MouseButton::Left {
                    cx.stop_propagation();
                    cx.emit(DialogEvent::ConfigureParam(key.to_string()));
                }
            }));
            if self.configured.contains(key) {
                el = el.relative().child(noshape_app_core::dotted::dotted_outline(noshape_ui::role::border_editing(), 2.));
            }
            switches.push(el.into_any_element());
        }
        let rows = self.render_params(params, None, switches, window, cx);
        let footer_pad = if self.feature.type_id == "sketch" { 0. } else { self.live_h(24.5) - 24. };
        // The Sketch dialog has no preview slider (live).
        let sketch = self.feature.type_id == "sketch";
        // Onshape: the title turns red while the feature is invalid.
        // Live L27: a warning turns the title red too (has-regen-error).
        // Live (ui (10-26 c), VAR-INVALID): a value that doesn't evaluate as
        // its field's type turns the title red with "A parameter value is
        // not valid." and disables ✓ (Enter doesn't commit either).
        // Only applied values count: "10" on the way to "10 deg" doesn't.
        for spec in self.ty.params.iter() {
            if let Some(ParamValue::Expr(e)) = self.feature.params.get(spec.id)
                && let ParamKind::Num(n) = &spec.kind
                && let applied = self.applied_text(spec.id, &e.text)
                && noshape_units::evaluate_as(&applied, n.kind.dim(), &self.units, &self.variables).is_ok()
                && !self.out_of_range(spec.id, &applied)
            {
                self.valid_texts.insert(spec.id.to_string(), applied);
            }
        }
        for EntryNumber { path, applied, spec: n, .. } in self.entry_numbers() {
            if noshape_units::evaluate_as(&applied, n.kind.dim(), &self.units, &self.variables).is_ok() && !self.out_of_range(&path, &applied) {
                self.valid_texts.insert(path, applied);
            }
        }
        let status = self.title_status();
        let invalid = status.as_ref().is_some_and(status_reads_red);
        // Live (`canSubmit`, woolsthorpe): ✓ waits for the dialog to be
        // dirty (an edit, or a regeneration without an error) and for every
        // applied value to be valid; regeneration errors and empty
        // selections don't disable it (a new Loft with no profiles isn't
        // dirty yet, icons2; an Add with no merge scope is, qa5 BOOL4b).
        let blocked = self.ok_blocked();
        let title_color = if invalid { noshape_ui::role::danger_text() } else { noshape_ui::role::text_primary() };
        let shown = self.shown_feature();
        let name = noshape_model::interaction::display_name_computed(&shown, &|k| self.computed.get(k).cloned().or_else(|| shown_length(&shown, k, &self.units, &self.variables)));
        // Live (dom/dialog-hole.txt, dialog-variable.txt): a name built from
        // the parameters ("Ø 0.25 in ↧ 0.5 in", "#? = 0 in") is followed
        // by the feature type in brackets.
        let tip_name = if name == self.feature.name { crate::part_studio::typed_name(&self.feature) } else { format!("{name} [{}]", self.ty.name) };
        // The sketch's red title has no tooltip: the bubble asks for a plane.
        // A warning's title tip is just its name; the row carries the message (live sw405-thin-top).
        let title_tip: Option<String> = status.as_ref().filter(|_| invalid && !sketch).map(|s| match s.0 {
            FeatureStatus::Error => format!("{tip_name} did not regenerate properly: {}", s.1),
            _ => tip_name.clone(),
        });
        let ref_panel = self.render_reference_panel(window, cx);
        v_flex()
            .id("feature-dialog")
            .debug_selector(|| "feature-dialog".into())
            .map(|d| crate::ui_script::mark(d, || "dialog".into()))
            // Clicks on the dialog never reach the graphics area beneath.
            .occlude()
            .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                this.keyboard_left = false;
                // A number field's typed text only (live vd469-description s17: a typed Description closes on ✓).
                this.press_applies_typed = this.inputs.iter().any(|(p, st)| {
                    let st = st.read(cx);
                    st.focus_handle(cx).is_focused(window)
                        && matches!(this.spec_for_path(p).map(|s| &s.kind), Some(ParamKind::Num(_)))
                        && this.baselines.get(p).is_some_and(|b| *b != st.value().as_ref())
                });
            }))
            .key_context("FeatureDialog")
            .track_focus(&self.focus)
            .relative()
            .map(noshape_ui::form)
            // Live (behaviours "ui2 (10-24 09:10)"): one width in every language until the user drags the right edge
            // (remembered per type).
            .w(self.width.unwrap_or(px(form.width)))
            // Live registers feature dialogs with its panel layout manager:
            // moved panels snap to their edges too.
            .child(crate::ui::panel_probe("feature-dialog"))
            // With a Select … panel open, the first Enter closes only the panel (live docs-import-feel-1118: Derived).
            .on_action(cx.listener(|this, _: &crate::actions::Accept, _, cx| {
                if !this.close_reference_panel(cx) {
                    cx.emit(DialogEvent::Accept { repeat: false });
                }
            }))
            // Tab / Shift+Tab walk the controls in paint (DOM) order; past
            // either end the focus leaves the dialog (live psb 10-19 h).
            .on_action(cx.listener(|this, _: &crate::actions::DialogTab, window, cx| {
                if this.keyboard_left && this.feature.type_id != "sketch" && this.focus.is_focused(window) {
                    if !std::mem::take(&mut this.page_walked) {
                        cx.emit(DialogEvent::TabFromPage);
                        return;
                    }
                    this.keyboard_left = false;
                }
                window.focus_next(cx);
                if !this.focus.contains_focused(window, cx) {
                    cx.emit(DialogEvent::LeaveFocus { forward: true });
                }
            }))
            .on_action(cx.listener(|this, _: &crate::actions::DialogTabPrev, window, cx| {
                window.focus_prev(cx);
                if !this.focus.contains_focused(window, cx) {
                    cx.emit(DialogEvent::LeaveFocus { forward: false });
                }
            }))
            .on_action(cx.listener(|_, _: &crate::actions::AcceptAndRepeat, _, cx| cx.emit(DialogEvent::Accept { repeat: true })))
            // A: flip the primary axis of a mate connector being edited.
            .on_action(cx.listener(|this, _: &crate::actions::FlipPrimaryAxis, _, cx| {
                if this.ty.params.iter().any(|p| p.id == "flipPrimary") {
                    let cur = this.feature.params.bool("flipPrimary");
                    this.set_value("flipPrimary", ParamValue::Bool(!cur), cx);
                }
            }))
            // Q: turn a mate connector's secondary axis (+X → +Y → -X → -Y).
            .on_action(cx.listener(|this, _: &crate::actions::ReorientSecondaryAxis, _, cx| {
                if this.ty.params.iter().any(|p| p.id == "secondaryAxisType") {
                    let order = ["PLUS_X", "PLUS_Y", "MINUS_X", "MINUS_Y"];
                    let cur = match this.feature.params.get("secondaryAxisType") {
                        Some(ParamValue::Enum(e)) => order.iter().position(|o| o == e).unwrap_or(0),
                        _ => 0,
                    };
                    this.set_value("secondaryAxisType", ParamValue::Enum(order[(cur + 1) % 4].to_string()), cx);
                }
            }))
            // With a Select … panel open, the first Esc closes only the panel (live docs-import-feel-1118: Derived).
            .on_action(cx.listener(|this, _: &crate::actions::Cancel, window, cx| {
                if !this.escape_create_variable(window, cx) && !this.close_reference_panel(cx) {
                    cx.emit(DialogEvent::Cancel);
                }
            }))
            .child(
                noshape_ui::form_header()
                    .children(noshape_ui::floating().then(|| crate::assets::icon(&crate::part_studio::feature_icon(&self.feature.type_id), noshape_ui::t().size.icon, cx)))
                    .child(
                        div()
                            .id("dialog-title")
                            .debug_selector(|| "dialog-title".into())
                            // Drag the title to move the dialog (Onshape; its
                            // drag area shows `grab`, docs/parity/cursors.md).
                            .cursor(CursorStyle::OpenHand)
                            // A press on it takes the keyboard from the dialog (live dg393-collapse, -drag-header: focus none).
                            .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                                if this.title_edit.is_none() {
                                    this.press_drops_keyboard(window, cx);
                                }
                            }))
                            .on_drag(DialogMove(self.drag_grab.clone()), |d, offset, _, cx| {
                                *d.0.lock() = offset;
                                cx.new(|_| DialogMoveGhost)
                            })
                            .flex_1()
                            .min_w_0()
                            .text_color(title_color)
                            .truncate()
                            .map(|d| match &self.title_edit {
                                Some((st, _)) => d.child(div().debug_selector(|| "dialog-title-edit".into()).child(Input::new(st).small().map(noshape_ui::name_field))),
                                None => d.child(crate::ui::user_text(name)),
                            })
                            .when_some(title_tip, crate::ui::with_dialog_title_tooltip)
                            // Live (behaviours 2388): the title isn't editable; features are renamed in the list.
                    )
                    // Live (psb 10-21 g): a dialog in configure mode has only ✕.
                    .when(!self.configure_mode && !self.nested, |d| d.child(
                        noshape_ui::form_accept("dlg-ok", || crate::assets::icon("dialog-ok", 24., cx), blocked)
                            .debug_selector(|| "dialog-ok".into())
                            // Live: the ✓ / ✕ are not Tab stops.
                            .tab_stop(false)
                            .map(|b| crate::ui_script::mark(b, || "button:ok".into()))
                            // Live (dom/cursors.txt): ✓ and ✗ show the default arrow
                            // (`.ns-dialog-button-ok/-cancel`), enabled or not.
                            .cursor(CursorStyle::Arrow)
                            // Live (psb 10-21 e): ✓ and ✕ have no tooltip in
                            // any dialog (no title either).
                            // Onshape: the ✓ is disabled while the feature errors
                            // (Enter still commits it).
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                if std::mem::take(&mut this.press_applies_typed) {
                                    this.apply_typed(window, cx);
                                } else {
                                    // The click takes the keyboard, also when the dialog stays open (live
                                    // mistake-extrude-remove-flipped-out: a missing Remove, nothing focused) or the
                                    // ✓ is disabled (live mistake-var-unit-sum s11: a Variable's value in error).
                                    window.focus(&this.focus, cx);
                                    this.keyboard_left = true;
                                    // Under a Create variable popup the ✓ does nothing (live2 (ww)).
                                    if !blocked && this.create_var.is_none() {
                                        cx.emit(DialogEvent::Accept { repeat: false })
                                    }
                                }
                            })),
                    ))
                    .child(
                        noshape_ui::form_cancel("dlg-cancel", || crate::assets::icon("dialog-cancel", 24., cx))
                            .debug_selector(|| "dialog-cancel".into())
                            .tab_stop(false)
                            .map(|b| crate::ui_script::mark(b, || "button:cancel".into()))
                            .cursor(CursorStyle::Arrow)
                            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(DialogEvent::Cancel))),
                    ),
            )
            .child(noshape_ui::form_body("dialog-body").debug_selector(|| "dialog-body".into()).overflow_y_scroll().children(rows))
            // Live (`osc-resize-handle.osc-x`, dom/cursor-rows.json): a 3 px
            // handle inside the right edge resizes the width only; there is
            // no corner grip.
            .child(div().id("dialog-grip").absolute().top_0().bottom_0().right_0().w(DIALOG_GRIP).cursor(CursorStyle::ResizeLeftRight).on_drag(DialogResize, |d, _, _, cx| cx.new(|_| d.clone())))
            .child(
                // Footer (live): no band; a 112 px preview slider at the
                // left and the round ? help button at the right. Live
                // (dom/dialog-extrude-new): the frame ends 24.5 px under the
                // list (22 px slider row + 2.5): 20 px after our 4 px body
                // padding, its controls on the same line.
                noshape_ui::form_foot(if sketch { 0. } else { 2. })
                    .when(sketch, |d| d.min_h(noshape_ui::text_line(25.)))
                    .text_size(noshape_ui::text_step(13.33))
                    .text_color(noshape_ui::role::text_secondary())
                    // Preview slider: before (left) to after (right) the feature.
                    // Features without a preview (Sketch; FeatureScript
                    // NO_PREVIEW_PROVIDED: Variable) have no slider (live).
                    .when(!sketch && self.feature.type_id != "assignVariable" && !self.nested, |d| d.child(self.render_preview_slider(cx)))
                    // The nested mate connector editor previews in its feature: no Final, no slider.
                    .when(self.final_available && !self.nested, |d| d.child(self.render_final_button(&final_focus, cx)))
                    .child(div().flex_1())
                    .children(footer_extra)
                    // Live workflow 13 step 10 (qa CUSTOM-FEATURE-DIALOG-HELP): a custom feature's dialog has no help.
                    .when(!noshape_model::custom::is_custom(&self.feature.type_id), |d| d.child(
                        Self::tab_stop_element(div().id("dlg-help").debug_selector(|| "dlg-help".into()).map(|d| crate::ui_script::mark(d, || "button:?".into())), &help_focus, Focus::Ring)
                            .map(|d| {
                                if noshape_ui::floating() {
                                    return noshape_ui::quiet_box(noshape_ui::foot_icon(d, 0.));
                                }
                                // Live: a 12 px `#a0a0a0` disc, its centre 1 px above the slider track, 11 px from the
                                // frame's right edge (dialogs/*-01-open: disc x 449–461); in the Sketch dialog's 25 px
                                // footer 10 px down (dom/dialog-sketch-empty).
                                let down = noshape_ui::inset(if sketch { 1. } else { -2. });
                                d.size(noshape_ui::length::glyph_sm()).relative().top(down).rounded(noshape_ui::round()).flex().items_center().justify_center()
                            })
                            // Live: the help-button sprite (dom svg-icon-help-button),
                            // its "?" cut out.
                            .child(crate::ui::glyph("help-dot", if noshape_ui::floating() { noshape_ui::t().size.icon_small } else { 13.3 }, noshape_ui::paint(form.foot.help)))
                            .cursor_pointer()
                            .tooltip(crate::ui::tooltip(format!("{} help", self.ty.name)))
                            // Help: the feature's description (offline help).
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.show_help = !this.show_help;
                                // Live (ui-parity dialog-help-button): the link takes the keyboard.
                                let h = this.tab_stop("help", cx);
                                window.focus(&h, cx);
                                cx.notify();
                            })),
                    )),
            )
            // Live: the frame ends 24.5 px under the list's unrounded end
            // (one more pixel when that rounds up, e.g. Fillet).
            .when(footer_pad > 0., |d| d.child(div().flex_none().h(px(footer_pad))))
            .when(self.show_help && !self.ty.description.is_empty(), |d| {
                d.child(div().mx(noshape_ui::room(10.5)).mb(noshape_ui::room(7.)).p(noshape_ui::room(7.)).rounded(noshape_ui::corner(5.25)).map(noshape_ui::page_notice).bg(noshape_ui::role::surface_app()).text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).child(format!("{}: {}.", self.ty.name, self.ty.description)))
            })
            // Onshape shows regeneration errors as the red title (with the
            // message as its tooltip), not as an inline alert; warnings get the alert.
            // Warnings are a yellow bubble over the graphics (live L27).
            .when_some(status.filter(|s| !matches!(s.0, FeatureStatus::Ok | FeatureStatus::Error | FeatureStatus::Warning)), |d, (st, msg)| {
                let kind = match st {
                    FeatureStatus::Error => crate::ui::AlertKind::Error,
                    FeatureStatus::Warning => crate::ui::AlertKind::Warning,
                    _ => crate::ui::AlertKind::Info,
                };
                d.child(div().p(noshape_ui::spaced(4.)).child(crate::ui::alert(kind).text_size(noshape_ui::text_step(12.)).child(div().flex_1().min_w_0().whitespace_normal().child(msg))))
            })
            .children(ref_panel)
    }
}

/// Statuses whose ✓ leaves the dialog open, ✓ still enabled (live mistake-hole-tapped-blind-5-inconsistent s9-10).
const ACCEPT_REFUSED: [&str; 1] = ["Depth, tapped depth, tap clearance, and pitch are inconsistent."];

/// A regeneration status that turns the title red: an error, or a warning with a message of its own (one that only
/// lost selections keeps it black: live feel/feedback.json "warnings").
pub(crate) fn status_reads_red(s: &(FeatureStatus, String)) -> bool {
    matches!(s.0, FeatureStatus::Error | FeatureStatus::Warning) && !crate::part_studio::only_missing_selections(s.0, &s.1)
}

/// How a Tab stop shows its focus ([`FeatureDialog::tab_stop_element`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    /// Icon buttons: a 2 px blue bottom line.
    Underline,
    /// Checkboxes: their box draws it.
    Box,
    /// The `?` help link.
    Ring,
}

/// Live row heights in Chrome layout units (1/64 px, see `live_h`): a
/// 17.33 px label line + 10 px padding; an empty selection field's 13.33 px
/// line + 11 px padding + 2 px border.
const LIVE_CHECKBOX_ROW: f32 = 27.328125;
const LIVE_EMPTY_FIELD: f32 = 26.328125;

/// Where Onshape's preview slider handle rests (live: 69% of the track).
/// From there to the right end the feature shows fully; to the left it fades.
pub const PREVIEW_REST: f32 = 0.7;

impl FeatureDialog {
    /// Onshape's preview slider (noUi, live): a 112 px, 2 px `#777` track
    /// and an 11 px white handle with a 1 px `#888` ring and a soft shadow.
    /// Live walk8 9a-9d (qa FEEL-DIALOG-FINAL-BUTTON): "Final" is a 49 x 22 secondary button after the slider, a 1 px
    /// #aaa border, #eaeaea while on or hovered, a 2 px #3e94ff ring while it has the keyboard.
    fn render_final_button(&self, focus: &FocusHandle, cx: &mut Context<Self>) -> AnyElement {
        let ring = noshape_ui::paint(noshape_ui::t().select.focus_ring);
        div()
            .id("dlg-final")
            .map(|d| {
                #[cfg(test)]
                let d = d.debug_selector(|| "dlg-final".into());
                d
            })
            .track_focus(focus)
            .map(|d| noshape_ui::foot_button(d, self.show_final))
            .map(|d| noshape_ui::focus_ring(d, focus, noshape_ui::shadow_ring(ring, 2.)))
            .child("Final")
            .cursor_pointer()
            .tooltip(crate::ui::tooltip("Preview Part Studio up to the rollback bar"))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.show_final = !this.show_final;
                this.changed(cx);
                cx.notify();
            }))
            .map(|d| crate::ui_script::mark(d, || "button:Final".into()))
            .into_any_element()
    }

    /// Left = the model before the feature, right = after it; grey and still while Final is on (live walk8 9c: track
    /// and knob rim #d7d7d7).
    /// A press on the dialog off its controls (title, preview slider): no control keeps the keyboard and the active
    /// selection field doesn't read focused (a page press in live).
    fn press_drops_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keyboard_left = true;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn render_preview_slider(&self, cx: &mut Context<Self>) -> AnyElement {
        const W: f32 = 112.;
        let track = self.preview_track.clone();
        let off = self.show_final;
        let set = move |this: &mut Self, x: Pixels, cx: &mut Context<Self>| {
            let b = this.preview_track.get();
            let v = (f32::from(x - b.left()) / f32::from(b.size.width).max(1.)).clamp(0., 1.);
            if (v - this.preview).abs() > f32::EPSILON {
                this.preview = v;
                cx.emit(DialogEvent::PreviewOpacity(v));
                cx.notify();
            }
        };
        div()
            .id("dlg-preview")
            .map(|d| {
                #[cfg(test)]
                let d = d.debug_selector(|| "dlg-preview".into());
                d
            })
            .relative()
            .w(px(W))
            .h(px(noshape_ui::slider_height()))
            .flex_none()
            .cursor_pointer()
            .children(noshape_ui::slider(self.preview, W, off))
            .child(canvas(move |b, _, _| track.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                // Live dg393-preview-slider s15: the press blurs the field it left (focus none).
                this.press_drops_keyboard(window, cx);
                if !this.show_final {
                    set(this, e.position.x, cx);
                }
            }))
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) && !cx.has_active_drag() && !this.show_final {
                    set(this, e.position.x, cx);
                }
            }))
            .into_any_element()
    }
}

/// A selection row dragged by its grip in reorder mode.
#[derive(Clone)]
struct PickDrag {
    path: String,
    index: usize,
    label: SharedString,
    /// A driven-query array's item (else a pick in a query).
    array: bool,
    offset: Point<Pixels>,
}

impl Render for PickDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Live ui/966: the same pill as the Configurations headers.
        crate::ui::name_pill(self.label.clone(), self.offset)
    }
}

/// The dialog's resize grip being dragged.
#[derive(Clone)]
pub struct DialogResize;

impl Render for DialogResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// The dialog being moved by its title; holds the grab offset.
#[derive(Clone)]
pub struct DialogMove(pub Arc<parking_lot::Mutex<Point<Pixels>>>);

struct DialogMoveGhost;

impl Render for DialogMoveGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Tolerance options of a tolerant quantity, stored as `<param>__tolerance`
/// text (the model reads them for hole callouts and fits).
pub use noshape_model::fits::Tolerance;

/// A field outside the dialog asking for the Create variable popup
/// ([`FeatureDialog::open_external_create_variable`]).
pub struct ExternalField {
    /// The field's path in the dialog (any unique key).
    pub path: &'static str,
    pub state: Entity<InputState>,
    /// The variable's kind (the popup's Length / Angle / Number tab).
    pub kind: Option<noshape_model::params::NumKind>,
    /// The popup's Value: the field's previous value.
    pub previous: String,
    /// The name typed after `#`.
    pub name: String,
}

/// A parameter's Configure / Unconfigure context-menu item (live psb 10-21 g).
fn configure_items(m: crate::os_menu::OsMenu, view: &Entity<FeatureDialog>, param: &str, configured: bool) -> crate::os_menu::OsMenu {
    let (v, p) = (view.clone(), param.to_string());
    m.item(crate::os_menu::OsMenuItem::new(if configured { "Unconfigure" } else { "Configure" }).on_click(move |_, window, cx| {
        v.update(cx, |_, cx| cx.emit(if configured { DialogEvent::UnconfigureParam(p.clone()) } else { DialogEvent::ConfigureParam(p.clone()) }));
        // Both leave the keyboard to the page (live config-depth-configure, cf137-unconfigure s30).
        FeatureDialog::leave_keyboard_after_menu(&v, window, cx);
    }))
}

/// Whether a sketch's picked vertices show as one "Vertices of Sketch N"
/// row: the sketch was picked as a whole (its row) and every vertex is
/// still there, its only one too (live2 hm1225-holecall-topface s95).
/// Points clicked one by one stay separate chips (live qa5
/// (10-25 p1) (2): two clicks give two "Vertex of Sketch 1" chips).
fn groups_vertices(picked_as_whole: bool, vertices: usize, picked: usize) -> bool {
    picked_as_whole && picked == vertices
}

#[cfg(test)]
mod vertex_group_tests {
    use super::groups_vertices;

    #[::core::prelude::v1::test]
    fn only_a_sketch_picked_whole_shows_as_vertices_of() {
        // Two points clicked one by one: two chips (qa5 P1-8).
        assert!(!groups_vertices(false, 2, 2));
        // The sketch's row: one "Vertices of Sketch 3" row.
        assert!(groups_vertices(true, 2, 2));
        // One of them removed again: single chips.
        assert!(!groups_vertices(true, 2, 1));
        // A sketch of one point reads the same from its row, and as a single chip when the point was clicked.
        assert!(groups_vertices(true, 1, 1));
        assert!(!groups_vertices(false, 1, 1));
    }
}

#[cfg(test)]
mod angle_text_tests {
    use super::dialog_angle_text;

    #[::core::prelude::v1::test]
    fn a_plain_angle_reads_deg_and_expressions_stay() {
        assert_eq!(dialog_angle_text("3°"), "3 deg");
        assert_eq!(dialog_angle_text("2.5 °"), "2.5 deg");
        assert_eq!(dialog_angle_text("5 deg"), "5 deg");
        assert_eq!(dialog_angle_text("#a + 1°"), "#a + 1°");
    }

    /// Live variable-type-angle: a Variable switched to Angle is named "#wall_thickness = 0 deg" (was "0°").
    #[::core::prelude::v1::test]
    fn an_angle_variables_name_reads_deg() {
        use super::{Feature, FeatureId, ParamValue, ParamValues};
        let mut params = ParamValues::default();
        params.set("name", ParamValue::Text("wall_thickness".into()));
        params.set("variableType", ParamValue::Enum("ANGLE".into()));
        params.set("angleValue", ParamValue::Expr(noshape_units::ExprValue::new("30 deg")));
        let f = Feature { id: FeatureId(1), type_id: "assignVariable".into(), name: "Variable 1".into(), suppressed: false, params, folder: None, custom_name: false, hidden: false, suppression_expr: None, sub_features: Vec::new(), first_name: None };
        let units = super::UnitPrefs::default();
        let name = noshape_model::interaction::display_name_computed(&f, &|k| super::shown_length(&f, k, &units, &Default::default()));
        assert_eq!(name, "#wall_thickness = 30 deg");
    }
}
