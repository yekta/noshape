//! Assembly tab panels and dialogs (child module of `assembly_view`):
//! assembly mate connector dialog, pattern / mirror / replicate dialog,
//! triad typed values, exploded views (step editor, playback), named
//! positions, per-instance configuration, replace instance, mode banners
//! and the extra list rows (origin, connectors, patterns).

use super::*;
use crate::os_ui as os;
use gpui_kit::component::input::InputEvent;
use noshape_model::configuration::ConfigInputKind;
use noshape_units::{Dim, EmptyScope, Quantity};

/// What a viewport click picks while a dialog field is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickMode {
    /// Implicit mate connector inference points (plus origin / assembly connectors).
    Inference,
    /// Bare faces, edges and vertices (tangent mates).
    Entity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternDialogKind {
    Linear,
    Circular,
    Mirror,
    PartPattern,
    Replicate,
}

impl PatternDialogKind {
    fn title(self) -> &'static str {
        match self {
            PatternDialogKind::Linear => "Linear pattern",
            PatternDialogKind::Circular => "Circular pattern",
            PatternDialogKind::Mirror => "Mirror",
            PatternDialogKind::PartPattern => "Part pattern",
            PatternDialogKind::Replicate => "Replicate",
        }
    }
    pub fn matched(self) -> bool {
        matches!(self, PatternDialogKind::PartPattern | PatternDialogKind::Replicate)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameTarget {
    Explode(usize),
    /// An explode step (view, step).
    ExplodeStep(usize, usize),
}


pub struct McSession {
    pub id: MateId,
    pub editing: bool,
    pub name: String,
    pub on: Option<MateConnectorRef>,
    /// The origin entity field receives viewport picks.
    pub active: bool,
    pub flip: bool,
    pub reorient: u8,
    pub rot_axis: u8,
    pub hidden: bool,
    /// X / Y / Z translation and rotation angle.
    pub inputs: [Entity<crate::quantity_field::QuantityInput>; 4],
    /// Opened from a mate dialog's connector field (the mate keeps it).
    pub for_mate: Option<usize>,
    /// Field receiving picks while `active`: 0 origin entity, 1 between
    /// entity, 2 primary axis entity, 3 secondary axis entity.
    pub slot: usize,
    /// The field a chip's × left without auto-advance until the user clicks another field and back (live
    /// auto-advance rule 6, request 1650).
    pub no_advance: Option<usize>,
    /// Origin type Between entities, and Realign.
    pub between: bool,
    pub realign: bool,
    /// Between entity, primary and secondary axis entities.
    pub extra: [Option<MateConnectorRef>; 3],
    /// Editing a mate dialog field's implicit connector: changes go into the
    /// mate's reference and it stays implicit (live 578–580; ✕ only).
    pub implicit: bool,
    /// Move checked (the X/Y/Z translation and rotation apply).
    pub moving: bool,
    /// Fields configured from the dialog (right-click Configure, live 2209): configured with the connector on ✓.
    pub cfg_pending: Vec<&'static str>,
    /// The picks before each viewport pick, and those Undo took back (live asm-mate-connector-on-face: Undo takes the
    /// pick, as a mate dialog's).
    pub picks_undo: Vec<McPicks>,
    pub picks_redo: Vec<McPicks>,
    /// A part was dragged with the dialog open.
    pub dragged: bool,
    /// An option was changed (the Origin type): ✓ is on with nothing picked yet (live
    /// asm-mate-connector-between-entities).
    pub touched: bool,
    /// A click in the graphics took the keyboard from the field (live: focus none after it, the field still active).
    pub picked: bool,
    /// Origin type and Rotation axis selects.
    origin_sel: Entity<crate::os_select::OsSelect>,
    axis_sel: Entity<crate::os_select::OsSelect>,
    _subs: Vec<Subscription>,
}

/// A Mate connector dialog's picks: the origin entity, the extra entities and the field taking picks.
#[derive(Clone)]
pub struct McPicks {
    on: Option<MateConnectorRef>,
    extra: [Option<MateConnectorRef>; 3],
    slot: usize,
    /// The Origin type: its pick is an Undo step of the open dialog too (live asm-mate-connector-between-entities).
    between: bool,
    /// Where the parts stood before a drag made with the dialog open.
    placed: Option<HashMap<InstanceId, Placement>>,
    /// What the step from here hid or showed beside the dialog, before and after.
    shown: Option<(Visibility, Visibility)>,
}

impl McSession {
    /// Something was hidden or shown beside the dialog: a step of it (live hm0101-asm-hidebeside2 s28).
    pub fn note_visibility(&mut self, before: Visibility, after: Visibility) {
        self.picks_undo.push(McPicks { shown: Some((before, after)), ..self.picks() });
        self.picks_redo.clear();
    }

    /// What the next Undo (or Redo) leaves hidden, when that step hid or showed something.
    pub fn visibility_step(&self, redo: bool) -> Option<Visibility> {
        let step = if redo { self.picks_redo.last() } else { self.picks_undo.last() }?;
        step.shown.clone().map(|(before, after)| if redo { after } else { before })
    }

    /// A part was dragged from `from` with the dialog open: the dialog's own Undo step, part of its ✓ (live
    /// hm1225-asm-mcdrag s10-s23, s114-s117).
    pub fn note_drag(&mut self, from: HashMap<InstanceId, Placement>) {
        self.picks_undo.push(McPicks { placed: Some(from), ..self.picks() });
        self.picks_redo.clear();
        self.dragged = true;
    }

    /// The placements the next Undo (or Redo) goes back to, when that step is a drag; `now` takes their place for the way back.
    pub fn swap_drag(&mut self, redo: bool, now: HashMap<InstanceId, Placement>) -> Option<HashMap<InstanceId, Placement>> {
        let step = if redo { self.picks_redo.last_mut() } else { self.picks_undo.last_mut() }?;
        step.placed.as_ref()?;
        step.placed.replace(now)
    }

    /// The dialog's own error before any evaluation: Between entities with the second entity still empty (live
    /// asm-mate-connector-between-faces-ok s5, title red, no field flagged).
    pub fn pending_error(&self) -> Option<&'static str> {
        (self.between && self.on.is_some() && self.extra[0].is_none()).then_some("Failed to resolve mate connector coordinate system.")
    }

    pub fn picks(&self) -> McPicks {
        McPicks { on: self.on.clone(), extra: self.extra.clone(), slot: self.slot, between: self.between, placed: None, shown: None }
    }

    /// Undo (`redo` false) or redo the newest pick. False when there is none.
    pub fn undo_pick(&mut self, redo: bool) -> bool {
        let Some(state) = (if redo { self.picks_redo.pop() } else { self.picks_undo.pop() }) else { return false };
        let now = McPicks { placed: state.placed, shown: state.shown, ..self.picks() };
        if redo { self.picks_undo.push(now) } else { self.picks_redo.push(now) }
        (self.on, self.extra, self.slot, self.between) = (state.on, state.extra, state.slot, state.between);
        true
    }

    /// The implicit connector reference with this session's flip, reorient
    /// and Move values.
    pub fn to_implicit(&self, cx: &App) -> Option<MateConnectorRef> {
        let mut r = self.on.clone()?;
        let expr = |i: usize| {
            let t = self.inputs[i].read(cx).text().to_string();
            (!t.trim().is_empty()).then(|| ExprValue::new(t))
        };
        r.flip = self.flip;
        r.rotate_quarters = self.reorient;
        let m = noshape_model::assembly::ConnectorMove { translation: [expr(0), expr(1), expr(2)], rotation_axis: self.rot_axis, rotation: expr(3), off: !self.moving };
        r.moved = (m.translation.iter().any(|t| t.is_some()) || m.rotation.is_some()).then(|| Box::new(m));
        Some(r)
    }

    pub fn to_connector(&self, cx: &App) -> Option<AsmMateConnector> {
        let on = self.on.clone()?;
        let expr = |i: usize| {
            let t = self.inputs[i].read(cx).text().to_string();
            (!t.trim().is_empty()).then(|| ExprValue::new(t))
        };
        let mut c = AsmMateConnector::new(self.id, self.name.clone(), on);
        c.flip_primary = self.flip;
        c.reorient = self.reorient;
        c.translation = [expr(0), expr(1), expr(2)];
        c.rotation_axis = self.rot_axis;
        c.rotation = expr(3);
        c.move_off = !self.moving;
        c.hidden = self.hidden;
        if self.between {
            c.between = self.extra[0].clone();
        }
        if self.realign {
            c.primary_axis = self.extra[1].clone();
            c.secondary_axis = self.extra[2].clone();
        }
        Some(c)
    }
}

/// A pattern dialog's checkboxes, flips and fields configured in it (its dialog-level undo; live
/// asm-pattern-field-configure: Configure is an Undo step of the open dialog).
#[derive(Clone, PartialEq)]
pub struct PatternToggles {
    pub second: bool,
    pub third: bool,
    pub opposite: [bool; 3],
    pub equal: [bool; 3],
    pub centered: [bool; 3],
    pub cfg_pending: Vec<&'static str>,
    /// The Instances and directions picked (a pick is a step of the open dialog: live asm-linear-pattern-commit).
    pub seeds: Vec<InstanceId>,
    pub axes: [Option<MateConnectorRef>; 3],
    /// Replicate's scope and its field (a scope pick is a step too: live asm-replicate-match-features).
    pub scope: (Option<noshape_model::assembly::ReplicateScope>, Vec<noshape_model::assembly::ScopeEntity>),
    /// The number fields' texts as last committed (Distance / Angle, Instance count, the second's, the third's): a
    /// value edit is a step of the open dialog too (live asm-circular-pattern-angle-count).
    pub values: [String; 6],
    /// What the step from here hid or showed beside the dialog, before and after.
    shown: Option<(Visibility, Visibility)>,
}

impl PatternSession {
    /// Something was hidden or shown beside the dialog: a step of it (live hm0101-asm-hidebeside2 s10).
    pub fn note_visibility(&mut self, before: Visibility, after: Visibility) {
        self.toggle_history.0.push(PatternToggles { shown: Some((before, after)), ..self.toggles() });
        self.toggle_history.1.clear();
    }

    /// What the next Undo (or Redo) leaves hidden, when that step hid or showed something.
    pub fn visibility_step(&self, redo: bool) -> Option<Visibility> {
        let step = if redo { self.toggle_history.1.last() } else { self.toggle_history.0.last() }?;
        step.shown.clone().map(|(before, after)| if redo { after } else { before })
    }

    fn toggles(&self) -> PatternToggles {
        PatternToggles {
            second: self.second,
            third: self.third,
            opposite: [self.opposite, self.opposite2, self.opposite3],
            equal: [self.equal, self.equal2, self.equal3],
            centered: [self.centered, self.centered2, self.centered3],
            cfg_pending: self.cfg_pending.clone(),
            seeds: self.seeds.clone(),
            axes: [self.axis.clone(), self.axis2.clone(), self.axis3.clone()],
            scope: (self.scope, self.scope_refs.clone()),
            values: self.values_seen.clone(),
            shown: None,
        }
    }

    /// The number fields, in [`PatternToggles::values`]' order.
    pub fn value_fields(&self) -> [&Entity<crate::quantity_field::QuantityInput>; 6] {
        [&self.distance, &self.count, &self.distance2, &self.count2, &self.distance3, &self.count3]
    }

    fn set_toggles(&mut self, t: PatternToggles) {
        (self.second, self.third) = (t.second, t.third);
        [self.opposite, self.opposite2, self.opposite3] = t.opposite;
        [self.equal, self.equal2, self.equal3] = t.equal;
        [self.centered, self.centered2, self.centered3] = t.centered;
        self.cfg_pending = t.cfg_pending;
        self.seeds = t.seeds;
        [self.axis, self.axis2, self.axis3] = t.axes;
        (self.scope, self.scope_refs) = t.scope;
        self.values_seen = t.values;
    }

    /// A ticked Second (`n` 1) or Third direction (2): its empty Direction takes the picks unless the active field is
    /// still empty (live workflows-1123 05 s10; asm-linear-pattern-third-direction kept the empty Instances active).
    pub fn activate_new_direction(&mut self, n: usize) {
        let filled = match self.active {
            None => !self.seeds.is_empty(),
            Some(0) => self.axis.is_some(),
            Some(1) => self.axis2.is_some(),
            Some(_) => self.axis3.is_some(),
        };
        let empty = if n == 1 { self.axis2.is_none() } else { self.axis3.is_none() };
        if filled && empty {
            self.active = Some(n);
        }
    }

    /// Before a toggle: remember the state for Undo (and enable ✓).
    pub fn note_toggle(&mut self) {
        let t = self.toggles();
        self.toggle_history.0.push(t);
        self.toggle_history.1.clear();
        self.touched = true;
    }

    /// Undo / redo a toggle; false when there is none.
    pub fn undo_toggle(&mut self, redo: bool) -> bool {
        let now = self.toggles();
        let (from, to) = if redo { (&mut self.toggle_history.1, &mut self.toggle_history.0) } else { (&mut self.toggle_history.0, &mut self.toggle_history.1) };
        let Some(t) = from.pop() else { return false };
        to.push(PatternToggles { shown: t.shown.clone(), ..now });
        self.set_toggles(t);
        true
    }
}

pub struct PatternSession {
    pub kind: PatternDialogKind,
    pub editing: Option<MateId>,
    pub name: String,
    pub seeds: Vec<InstanceId>,
    pub axis: Option<MateConnectorRef>,
    pub axis2: Option<MateConnectorRef>,
    pub axis3: Option<MateConnectorRef>,
    /// Connector field receiving picks (0 = direction / axis / plane, 1 = second direction, 2 = third).
    pub active: Option<usize>,
    /// Onshape's number fields (`quantity_field`): Distance (Angle for a
    /// circular pattern), Instance count, and the second direction's.
    pub distance: Entity<crate::quantity_field::QuantityInput>,
    pub count: Entity<crate::quantity_field::QuantityInput>,
    pub distance2: Entity<crate::quantity_field::QuantityInput>,
    pub count2: Entity<crate::quantity_field::QuantityInput>,
    pub distance3: Entity<crate::quantity_field::QuantityInput>,
    pub count3: Entity<crate::quantity_field::QuantityInput>,
    _field_subs: Vec<Subscription>,
    pub opposite: bool,
    pub opposite2: bool,
    pub opposite3: bool,
    pub equal: bool,
    /// Centered (linear and circular patterns).
    pub centered: bool,
    /// The second and third directions' Equal spacing and Centered (live 2204: every direction has them).
    pub equal2: bool,
    pub centered2: bool,
    pub equal3: bool,
    pub centered3: bool,
    pub second: bool,
    /// Third direction (shown with the second).
    pub third: bool,
    /// Fields configured from the dialog (its right-click Configure, live 2209): configured with the pattern on ✓.
    pub cfg_pending: Vec<&'static str>,
    /// A checkbox or toggle was changed (live enables ✓ then, complete or not).
    pub touched: bool,
    /// The dialog's own Undo / Redo while it is open (live: a toggled checkbox is undoable): toggles before each
    /// change, and the undone ones.
    pub toggle_history: (Vec<PatternToggles>, Vec<PatternToggles>),
    /// The number fields' texts at the last commit (see [`PatternToggles::values`]).
    pub values_seen: [String; 6],
    /// Seed mate (part pattern / replicate).
    pub mate: Option<MateId>,
    /// Replicate: the match scope (None: the default for the seed mate's
    /// entity) and "Parts to find match in" (help: Replicate 6–7).
    pub scope: Option<noshape_model::assembly::ReplicateScope>,
    pub scope_refs: Vec<noshape_model::assembly::ScopeEntity>,
    /// Faces in parts, edges on face, individual faces or edges: every target matched since the dialog opened, in order
    /// (their copies' numbers).
    pub matched: Vec<u32>,
    /// Matches found (part pattern / replicate) or why there are none.
    pub preview: Option<Result<usize, String>>,
    /// Mirror: live's Mirror strategy per instance (absent: Transform, Auto
    /// position) and whether its dialog is open.
    pub mirror_rows: HashMap<InstanceId, MirrorRow>,
    pub strategy_open: bool,
    /// A subassembly seed's own parts' rows (live2 audit-1119 m7), by seed: its "-Mirrored" assembly's Derived mirror
    /// strategy, written on ✓.
    pub mirror_children: HashMap<InstanceId, HashMap<InstanceId, MirrorRow>>,
    /// The subassembly rows shown expanded.
    pub mirror_expanded: Vec<InstanceId>,
}

/// The Mirror strategy table's columns (live dom/skb1430-mirror-strategy).
const STRATEGY_WIDTHS: [f32; 6] = [140., 80., 80., 160., 180., 140.];

/// The lines between the Mirror strategy table's cells.
fn strategy_line() -> Hsla {
    noshape_ui::rule(noshape_ui::role::border_control())
}

/// A Mirror strategy row's setter: applies a change to its [`MirrorRow`].
type SetRow = std::rc::Rc<dyn Fn(&mut AssemblyView, &dyn Fn(&mut MirrorRow))>;

/// One row of the Mirror strategy table to draw.
struct StrategyRowSpec {
    key: usize,
    name: String,
    studio: String,
    sub: bool,
    row: MirrorRow,
    indent: bool,
    /// A subassembly row's chevron: expanded or not (None: no chevron).
    open: Option<bool>,
    hover: Option<InstanceId>,
    set: SetRow,
    toggle: Option<ToggleRow>,
}

/// A subassembly row's chevron action.
type ToggleRow = std::rc::Rc<dyn Fn(&mut AssemblyView)>;

/// Whose Mirror strategy table: the Mirror dialog's (its seeds) or a "Derived mirror" node's (its source's parts).
#[derive(Clone, Copy, PartialEq)]
pub enum StrategyHost {
    Pattern,
    Node,
}

/// A "Derived mirror" node's dialog (live2 audit-1119 m10–m12): Assembly to mirror and its Mirror strategy per part.
pub struct DerivedMirrorDialog {
    pub node: InstanceId,
    pub source: TabId,
    pub rows: HashMap<InstanceId, MirrorRow>,
    pub strategy_open: bool,
}

/// One row of live's Mirror strategy table.
#[derive(Clone, Copy, Default)]
pub struct MirrorRow {
    /// Mirror action Derived (else Transform).
    pub derived: bool,
    pub placement: noshape_model::assembly::MirrorPlacement,
    /// Update has made the Derived instance's mirrored part.
    pub created: bool,
    /// The part's detected mirror symmetry (live's Symmetry column), once known.
    pub symmetric: Option<bool>,
}

/// What the triad's value box says: a distance (m) along an arrow, or an angle (rad) about a ring's axis.
fn manip_text(handle: ManipHandle, value: f64, units: &noshape_units::UnitPrefs) -> String {
    let q = if matches!(handle, ManipHandle::Ring(_)) { Quantity::radians(value) } else { Quantity::meters(value) };
    noshape_units::format_quantity(q, units).replace('°', " deg")
}

pub struct ManipValue {
    pub handle: ManipHandle,
    pub axis: DVec3,
    pub center: DVec3,
    pub ids: Vec<InstanceId>,
    pub start: HashMap<InstanceId, Placement>,
    /// How far the part went from `start`, along or about `axis` (m or rad; an angle never below zero).
    pub value: f64,
    pub explode: bool,
    /// Left with Esc: a click doesn't give it the keyboard back.
    pub left: bool,
    pub input: Entity<crate::quantity_field::QuantityInput>,
    _sub: Subscription,
}

/// What an instance from another document is made from, as Change configuration shows it.
#[derive(Clone)]
pub struct ConfiguredElsewhere {
    pub configured: OtherConfigured,
    pub document: String,
    /// The version's name, or "Main".
    pub version: String,
    /// The parts (a surface: true) and sketches in the instance's configuration, once read.
    pub parts: Vec<(String, bool)>,
    pub sketches: Vec<String>,
}

/// A row under the inputs of Change configuration or Edit Part Studio instance; `of`: the part whose picture it shows.
struct ConfigRow {
    name: String,
    /// "part", "surface-body" or "sketch": its icon.
    kind: &'static str,
    of: Option<(TabId, BodyId)>,
}

/// Generate, under a configured row's inputs: grey until something typed there waits for it.
pub(super) fn generate_button(id: SharedString, on: bool) -> Stateful<Div> {
    input_button(id, "Generate", 80., on)
}

/// A button under a configuration's inputs, off until they change something.
pub(super) fn input_button(id: SharedString, label: &'static str, width: f32, on: bool) -> Stateful<Div> {
    let name = id.clone();
    div()
        .id(id)
        .debug_selector(move || name.to_string())
        // Live: a white button.
        .bg(noshape_ui::role::surface_panel())
        .w(noshape_ui::text_width(width))
        .h(noshape_ui::item_height(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(noshape_ui::t().radius.small))
        .border_1()
        .border_color(noshape_ui::role::border_subtle())
        .map(noshape_ui::pane_button)
        .text_size(noshape_ui::text_step(13.33))
        .text_color(if on { noshape_ui::role::text_primary() } else { noshape_ui::role::text_faint() })
        .when(on, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover()))))
        .child(label)
        .map(|d| crate::ui_script::mark(d, move || format!("button:{label}")))
}

/// The bar of a dialog's type filters.
fn filter_bar() -> Div {
    h_flex().h(noshape_ui::lg(42.)).p(noshape_ui::spaced(6.)).joined().gap(noshape_ui::between(6.)).map(|d| noshape_ui::line_below(d, noshape_ui::role::border_subtle()))
}

/// A type filter's button (Parts, Sketches, Surfaces) in a dialog that inserts or edits instances.
pub(super) fn type_filter(id: &'static str, icon: &'static str, tip: &'static str, on: bool, cx: &App) -> Stateful<Div> {
    let button = div()
        .id(id)
        .debug_selector(move || id.into())
        .size(noshape_ui::item_height(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(noshape_ui::t().radius.control))
        .cursor_pointer()
        .when(on, |d| d.bg(noshape_ui::role::surface_band()).shadow(noshape_ui::sunken()))
        .map(|d| noshape_ui::page_toggle(d, on))
        .when(!on, |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
        .child(crate::assets::icon(&icon_path(icon), 20., cx))
        .tooltip(crate::ui::tooltip(tip));
    crate::ui_script::mark(button, || format!("button:{tip}"))
}

pub struct ConfigSession {
    pub instance: InstanceId,
    /// Configuration inputs of the instance's Part Studio.
    pub inputs: Vec<noshape_model::configuration::ConfigInput>,
    pub values: ConfigValues,
    pub other: Option<ConfiguredElsewhere>,
    /// Edit Part Studio instance: which kinds of bodies the whole Part Studio brings in (none: Change configuration).
    pub contents: Option<StudioContents>,
    pub texts: Vec<(String, Entity<InputState>)>,
    /// Generate is enabled once an input changed (live: greyed at first).
    pub generate: bool,
    /// The Part Studio row's caret closed: its inputs and parts hidden.
    pub collapsed: bool,
    /// The dialog (Tab leaves it past its last control).
    pub focus: FocusHandle,
    pub _subs: Vec<Subscription>,
    /// Tab stops (live: Configuration, List input 1, d, ?, then the navbar;
    /// Generate isn't one): the list selects by input id, the ? help link.
    pub select_focus: HashMap<String, FocusHandle>,
    pub help_focus: FocusHandle,
}

/// The Replace instance dialog (live assembly/833–836): the instances to
/// replace, the chosen replacement (source, name), Replace all instances,
/// and whether the replacement picker is open.
pub struct ReplaceSession {
    pub instances: Vec<InstanceId>,
    pub all: bool,
    pub replacement: Option<(InstanceSource, String)>,
    pub picking: bool,
    /// The result before the replacement was previewed (the old geometry
    /// that ✓ matches mate references against).
    pub before: Option<Arc<AssemblyResult>>,
}

/// A mate connector's row's flyout as a mate's: its first line, its rows (only the origin type while it regenerates with
/// Realign and Move unticked) and the note live's recorder reads, every row's label in it (live hm1224-asm-ctrlbox2 s43,
/// two takes: "Mate connector 1" / "On entity" / "Realign" / "Move"; E15, mistake-asm-mate-connector-realign-edge s11:
/// "Mate connector 2 has error: …" first).
pub(crate) fn connector_flyout(c: &AsmMateConnector, error: Option<String>) -> (String, Vec<crate::assembly_flyout::FlyRow>, String) {
    use crate::assembly_flyout::FlyRow;
    let failed = error.is_some();
    let mut head = error.map_or_else(|| c.name.clone(), |m| format!("{} has error: {m}", c.name));
    if c.suppressed {
        head.push_str(" (Suppressed)");
    }
    if c.hidden {
        head.push_str(" (Hidden)");
    }
    let placement = if c.between.is_some() { "Between entities" } else { "On entity" };
    let realigned = c.primary_axis.is_some() || c.secondary_axis.is_some();
    let moved = !c.move_off && (c.translation.iter().any(Option::is_some) || c.rotation.is_some());
    let mut rows = vec![FlyRow::Text(placement.into())];
    if failed || realigned || moved {
        rows.extend([FlyRow::Check("Realign".into(), realigned), FlyRow::Check("Move".into(), moved)]);
    }
    let note = format!("{head} {placement} Realign Move");
    (head, rows, note)
}

impl AssemblyView {
    // ------------------------------------------------------------ assembly mate connector dialog

    pub(super) fn open_mc(&mut self, existing: Option<AsmMateConnector>, window: &mut Window, cx: &mut Context<Self>) {
        let again = existing.clone();
        if self.wait_for_model(Box::new(move |this, window, cx| this.open_mc(again, window, cx)), cx) {
            return;
        }
        self.close_mate(window, cx);
        self.open_mc_inner(existing, None, window, cx);
    }

    /// Mate dialog: the mate connector icon of a field opens its mate
    /// connector for editing (an implicit one becomes an assembly mate
    /// connector on the same entity); the mate dialog stays open.
    pub(super) fn edit_dialog_connector(&mut self, field: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.mate.as_ref().and_then(|m| m.dialog.read(cx).field(field).cloned()) else { return };
        if c.is_origin() {
            return;
        }
        let existing = match c.connector {
            Some(id) => self.assembly(cx).and_then(|a| a.connector(id).cloned()),
            None => {
                // An implicit connector stays implicit: the panel edits the
                // mate's own reference (live 578–580).
                let mut on = c.clone();
                on.flip = false;
                on.rotate_quarters = 0;
                on.moved = None;
                self.open_mc_inner(None, Some(field), window, cx);
                let text = |e: &Option<ExprValue>| e.as_ref().map(|e| e.text.clone()).unwrap_or_default();
                if let Some(m) = &mut self.mc {
                    m.implicit = true;
                    m.name = "Mate connector".into();
                    m.on = Some(on);
                    // Live 578: the Origin entity field is active (blue), so a
                    // pick replaces the entity.
                    m.active = true;
                    m.slot = 0;
                    m.flip = c.flip;
                    m.reorient = c.rotate_quarters;
                    if let Some(mv) = c.moved.as_deref() {
                        m.moving = !mv.off;
                        m.rot_axis = mv.rotation_axis;
                        let vals = [text(&mv.translation[0]), text(&mv.translation[1]), text(&mv.translation[2]), text(&mv.rotation)];
                        for (st, v) in m.inputs.clone().iter().zip(vals) {
                            st.update(cx, |s, cx| s.set_text(v, window, cx));
                        }
                    }
                }
                self.schedule_eval(window, cx);
                return;
            }
        };
        if existing.is_some() {
            self.open_mc_inner(existing, Some(field), window, cx);
        } else {
            self.message = Some((false, "Mate connectors from Part Studios or subassemblies are edited where they were created.".into()));
            cx.notify();
        }
    }

    fn open_mc_inner(&mut self, existing: Option<AsmMateConnector>, for_mate: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.mc.take().is_some() && self.mate.is_none() {
            self.drop_visibility(cx);
        }
        let Some(asm) = self.assembly(cx) else { return };
        let (id, name, editing) = match &existing {
            Some(c) => (c.id, c.name.clone(), true),
            None => (MateId(asm.next_id()), asm.next_feature_name("Mate connector"), false),
        };
        let text = |e: &Option<ExprValue>| e.as_ref().map(|e| e.text.clone()).unwrap_or_default();
        let init = match &existing {
            Some(c) => [text(&c.translation[0]), text(&c.translation[1]), text(&c.translation[2]), text(&c.rotation)],
            None => Default::default(),
        };
        // Live (qa5 MT5): "0 mm" / "0 deg" are the Move fields' values in
        // regular text, not placeholders.
        // Live ("Input behaviour outside feature dialogs"): the Move fields
        // are Onshape's number field, as the Fastened mate's Offset X.
        use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
        let zeros = ["0 mm", "0 mm", "0 mm", "0 deg"];
        // The parameter names of mateConnector.fs (the hover "X translation: 5 mm").
        let labels = ["X translation", "Y translation", "Z translation", "Rotation angle"];
        let units = self.doc.read(cx).session.doc.settings.units;
        let variables = self.variable_scope(cx);
        let inputs: [Entity<QuantityInput>; 4] = std::array::from_fn(|i| {
            let t = if init[i].trim().is_empty() { zeros[i].to_string() } else { init[i].clone() };
            let dim = if i == 3 { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
            let vars = variables.clone();
            cx.new(|cx| {
                let mut q = QuantityInput::new(t, QuantitySpec::quantity(dim).label(labels[i]), units, window, cx);
                q.set_variables(vars, cx);
                q
            })
        });
        let mut subs = Vec::new();
        // A committed value previews; Enter with nothing new to apply
        // accepts the connector (like a feature dialog).
        for q in &inputs {
            subs.push(cx.subscribe_in(q, window, |this: &mut Self, _, ev: &QuantityEvent, window, cx| match ev {
                QuantityEvent::Committed(_) => this.schedule_eval(window, cx),
                QuantityEvent::Enter => this.accept_mc(window, cx),
                // Esc in a box closes the dialog, as the dialog's own Esc (live asm-mate-connector-move-offset).
                QuantityEvent::Escape => this.close_mc(window, cx),
                _ => {}
            }));
        }
        let active = existing.is_none();
        let origin_sel = cx.new(|_| crate::os_select::OsSelect::new("mcd-origin-type"));
        let axis_sel = cx.new(|_| crate::os_select::OsSelect::new("mcd-rot-axis"));
        subs.push(cx.subscribe_in(&origin_sel, window, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, window, cx| {
            let crate::os_select::OsSelectEvent::Picked(id) = ev;
            let between = id.as_ref() == "BETWEEN_ENTITIES";
            if let Some(m) = &mut this.mc {
                if m.between != between {
                    let before = m.picks();
                    m.picks_undo.push(before);
                    m.picks_redo.clear();
                }
                m.between = between;
                m.touched = true;
                // (Origin entity keeps the picks until it has one: live asm-mate-connector-between-entities.)
                if between && m.extra[0].is_none() && m.on.is_some() {
                    m.active = true;
                    m.slot = 1;
                }
            }
            // The type box keeps the keyboard (its unlabelled input).
            this.ui.checkbox_focus = Some("");
            this.update_capture(cx);
            this.schedule_eval(window, cx);
            cx.notify();
        }));
        subs.push(cx.subscribe_in(&axis_sel, window, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, window, cx| {
            let crate::os_select::OsSelectEvent::Picked(id) = ev;
            if let Some(m) = &mut this.mc {
                m.rot_axis = match id.as_ref() {
                    "ABOUT_X" => 0,
                    "ABOUT_Y" => 1,
                    _ => 2,
                };
            }
            // The axis box keeps the keyboard (live asm-mate-connector-rotate-x-45-ok s6: its unlabelled input).
            this.ui.checkbox_focus = Some("");
            this.schedule_eval(window, cx);
            cx.notify();
        }));
        let moving = existing.as_ref().is_some_and(|c| !c.move_off && (c.translation.iter().any(|t| t.is_some()) || c.rotation.is_some()));
        self.mc = Some(McSession {
            id,
            editing,
            name,
            on: existing.as_ref().map(|c| c.on.clone()),
            active,
            flip: existing.as_ref().is_some_and(|c| c.flip_primary),
            reorient: existing.as_ref().map(|c| c.reorient).unwrap_or(0),
            rot_axis: existing.as_ref().map(|c| c.rotation_axis).unwrap_or(2),
            hidden: existing.as_ref().is_some_and(|c| c.hidden),
            inputs,
            for_mate,
            slot: 0,
            no_advance: None,
            between: existing.as_ref().is_some_and(|c| c.between.is_some()),
            realign: existing.as_ref().is_some_and(|c| c.primary_axis.is_some() || c.secondary_axis.is_some()),
            extra: existing.as_ref().map(|c| [c.between.clone(), c.primary_axis.clone(), c.secondary_axis.clone()]).unwrap_or_default(),
            implicit: false,
            moving,
            cfg_pending: Vec::new(),
            picks_undo: Vec::new(),
            picks_redo: Vec::new(),
            dragged: false,
            touched: false,
            picked: false,
            origin_sel,
            axis_sel,
            _subs: subs,
        });
        self.insert_open = false;
        self.update_capture(cx);
        self.schedule_eval(window, cx);
        cx.notify();
    }

    /// Implicit connector edits go straight into the mate dialog's field.
    pub(super) fn sync_implicit_mc(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.mc.as_ref().filter(|s| s.implicit) else { return };
        let (Some(field), Some(r)) = (s.for_mate, s.to_implicit(cx)) else { return };
        let Some(d) = self.mate.as_ref().map(|m| m.dialog.clone()) else { return };
        if d.read(cx).field(field) != Some(&r) {
            d.update(cx, |d, cx| d.replace_field(field, r, cx));
        }
    }

    pub(super) fn close_mc(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_implicit_mc(cx);
        if self.mc.take().is_some() {
            if self.mate.is_none() {
                self.drop_visibility(cx);
            }
            self.infer = None;
            window.focus(&self.focus, cx);
            self.update_capture(cx);
            self.schedule_eval(window, cx);
            cx.notify();
        }
    }

    pub(super) fn accept_mc(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.mc.as_ref().is_some_and(|s| s.implicit) {
            self.close_mc(window, cx);
            return;
        }
        let Some(s) = &self.mc else { return };
        let Some(c) = s.to_connector(cx) else {
            self.message = Some((false, "Pick an origin entity (geometry, an inference point or the assembly origin).".into()));
            cx.notify();
            return;
        };
        let editing = s.editing;
        let for_mate = s.for_mate;
        let pending = s.cfg_pending.clone();
        let input = self.cfg_input(cx).map(|i| i.id);
        let values = self.ui.config_values.clone();
        self.mc = None;
        let desc = if editing { format!("Edit : {}", c.name) } else { format!("Insert : {}", c.name) };
        if let (Some(field), Some(d)) = (for_mate, self.mate.as_ref().map(|m| m.dialog.clone())) {
            // The mate now uses the (edited) assembly mate connector.
            let r = MateConnectorRef::assembly_connector(c.id, c.owner());
            d.update(cx, |d, cx| d.replace_field(field, r, cx));
        }
        if for_mate.is_none() {
            self.keep_visibility(cx);
        }
        self.edit(&desc, cx, |a| {
            // Mates that use the connector follow its owner.
            for m in &mut a.mates {
                for r in std::iter::once(&mut m.a).chain(std::iter::once(&mut m.b)).chain(m.extra.iter_mut()) {
                    if r.connector == Some(c.id) {
                        r.instance = c.on.instance;
                    }
                }
            }
            let id = c.id;
            let mut c = c;
            a.store_connector_edit(&mut c, &values);
            match a.connectors.iter().position(|x| x.id == c.id) {
                Some(i) => a.connectors[i] = c,
                None => a.connectors.push(c),
            }
            for p in pending.iter().filter(|_| input.is_some()) {
                noshape_ops::asm_config::configure(a, input.as_deref().unwrap_or_default(), noshape_model::assembly::config::ConfigTarget::Connector(id), p);
            }
        });
        self.infer = None;
        window.focus(&self.focus, cx);
        self.update_capture(cx);
        cx.notify();
    }

    /// The open mate connector dialog's field › Configure: the column comes with the connector on ✓; the toast now
    /// (live 2209: "Mate connector 1 X translation added to Configuration").
    fn configure_mc_field(&mut self, param: &'static str, cx: &mut Context<Self>) {
        let Some(input) = self.cfg_input(cx) else { return };
        let configured = self.mc.as_ref().is_some_and(|s| self.doc.read(cx).session.doc.tab(self.tab).is_some_and(|t| matches!(&t.content, TabContent::Assembly(a) if a.configuration.configured.iter().any(|c| c.target == noshape_model::assembly::config::ConfigTarget::Connector(s.id) && c.param == param))));
        let Some(s) = &mut self.mc else { return };
        if configured || s.cfg_pending.contains(&param) {
            return;
        }
        s.cfg_pending.push(param);
        let text = format!("{} {} added to {}", s.name, noshape_model::assembly::config::param_label(param), input.name);
        self.show_cfg_toast(text, false, cx);
        cx.notify();
    }

    pub(super) fn mc_at_instance_origin(&mut self, top: InstanceId, window: &mut Window, cx: &mut Context<Self>) {
        self.mc_at_occurrence_origin(vec![top], window, cx);
    }

    /// A mate connector at an occurrence's origin (a part inside a
    /// subassembly too).
    pub(super) fn mc_at_occurrence_origin(&mut self, path: Vec<InstanceId>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((&top, rest)) = path.split_first() else { return };
        self.open_mc(None, window, cx);
        if let Some(m) = &mut self.mc {
            // Live (asm-menu-connector-at-origin): the field shows the origin and still takes picks.
            m.on = Some(MateConnectorRef::on(top, rest.to_vec(), Reference::Origin));
        }
        self.update_capture(cx);
        self.schedule_eval(window, cx);
    }

    /// The Mate connector dialog, Onshape's 220 px feature dialog (live
    /// dom/dialog-mate-connector.txt, assembly-mate-chip-connector-dialog.txt;
    /// fields of the std `mateConnector` feature without the owner entity):
    /// Origin type ▾, Origin entity (+ Between entity), ☐ Realign (Primary /
    /// Secondary axis entity), ☐ Move (X / Y / Z translation, Rotation axis ▾,
    /// Rotation angle), then the flip / reorient icons and `?`. An implicit
    /// connector opened from a mate dialog chip has a close button only.
    pub(super) fn render_mc_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(s) = &self.mc else { return div().into_any_element() };
        let labeler = self.labeler(cx);
        // The field names the entity itself ("Face of Part 1 <3>", live 578).
        let entity = move |r: &MateConnectorRef| -> SharedString {
            if r.instance == InstanceId::ORIGIN && r.connector.is_none() {
                return "Origin".into();
            }
            let mut r = r.clone();
            if let Reference::Implicit { on, .. } = &r.reference {
                r.reference = (**on).clone();
            }
            labeler(&r).into()
        };
        // The connector's regeneration error (live E16: the title and only
        // the secondary axis chip turn red).
        let mc_error = s.pending_error().map(str::to_string).or_else(|| self.result.connectors.iter().find(|c| c.id == s.id).and_then(|c| c.message.clone()));
        let secondary_conflict = mc_error.as_deref().is_some_and(|m| m.contains("Secondary axis conflicts"));
        let field = |this: &Self, slot: usize, id: &'static str, label: &'static str, cx: &mut Context<Self>| -> AnyElement {
            let Some(s) = this.mc.as_ref() else { return div().into_any_element() };
            let value = if slot == 0 { s.on.as_ref() } else { s.extra[slot - 1].as_ref() };
            let active = s.active && s.slot == slot;
            let rows: Vec<AnyElement> = value
                .map(|v| {
                    let text = entity(v);
                    os::query_row(SharedString::from(format!("{id}-row")), text.clone())
                        .when(slot == 3 && secondary_conflict, |d| d.text_color(noshape_ui::role::danger_text()))
                        .child(
                            div()
                                .id(SharedString::from(format!("{id}-del")))
                                .map(crate::os_ui::query_x)
                                .cursor_pointer()
                                .tooltip(crate::ui::tooltip(format!("Delete {text}")))
                                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                    cx.stop_propagation();
                                    if let Some(m) = &mut this.mc {
                                        if slot == 0 {
                                            m.on = None;
                                        } else {
                                            m.extra[slot - 1] = None;
                                        }
                                        m.active = true;
                                        m.slot = slot;
                                        m.no_advance = Some(slot);
                                    }
                                    this.update_capture(cx);
                                    this.schedule_eval(window, cx);
                                    cx.notify();
                                })),
                        )
                        .into_any_element()
                })
                .into_iter()
                .collect();
            // Marked by its label for the UI script (live mistake-asm-mate-connector-realign-edge s6 clicks "Primary axis entity").
            crate::ui_script::mark(div().debug_selector(move || id.into()).px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))), move || format!("field:{label}"))
                .child(os::query_box(SharedString::from(id.to_string()), label, active, rows).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(m) = &mut this.mc {
                        if !(m.active && m.slot == slot) {
                            m.no_advance = None;
                        }
                        m.active = true;
                        m.slot = slot;
                        m.picked = false;
                    }
                    this.update_capture(cx);
                    this.refresh_scene(false, cx);
                    cx.notify();
                })))
                .into_any_element()
        };
        let (between, realign, moving, implicit) = (s.between, s.realign, s.moving, s.implicit);
        let origin = field(self, 0, "mcd-origin", "Origin entity", cx);
        let between_field = between.then(|| field(self, 1, "mcd-between", "Between entity", cx));
        let realign_fields = realign.then(|| [field(self, 2, "mcd-primary", "Primary axis entity", cx), field(self, 3, "mcd-secondary", "Secondary axis entity", cx)]);
        let Some(s) = &self.mc else { return div().into_any_element() };
        s.origin_sel.update(cx, |sel, _| sel.set_items(vec![("ON_ENTITY".into(), "On entity".into()), ("BETWEEN_ENTITIES".into(), "Between entities".into())], if between { "BETWEEN_ENTITIES" } else { "ON_ENTITY" }));
        let axis_id = ["ABOUT_X", "ABOUT_Y", "ABOUT_Z"][s.rot_axis.min(2) as usize];
        s.axis_sel.update(cx, |sel, _| sel.set_items(vec![("ABOUT_X".into(), "Rotate about X".into()), ("ABOUT_Y".into(), "Rotate about Y".into()), ("ABOUT_Z".into(), "Rotate about Z".into())], axis_id));
        let check = |id: &'static str, label: &'static str, on: bool, f: fn(&mut McSession, bool)| {
            os::param_checkbox(id, label, on).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                // The clicked checkbox keeps the keyboard (live asm-mate-connector-move-offset), unless it brought up a
                // box that takes the picks: that one has it (live mistake-asm-mate-connector-realign-edge s4).
                let took = this.mc.as_mut().is_some_and(|m| {
                    let before = (m.active, m.slot);
                    f(m, !on);
                    let moved = m.active && (m.active, m.slot) != before;
                    if moved {
                        m.picked = false;
                    }
                    moved
                });
                this.ui.checkbox_focus = (!took).then_some(label);
                this.update_capture(cx);
                this.schedule_eval(window, cx);
                cx.notify();
            }))
        };
        let value_row = |label: &'static str, st: &Entity<crate::quantity_field::QuantityInput>| crate::ui_script::mark(os::param_row_plain(label, st.clone()), move || format!("field:{label}"));
        let (flip, reorient) = (s.flip, s.reorient);
        // A configured assembly: each field's right-click menu is Configure (live 2209), not for a mate field's
        // implicit connector.
        let can_cfg = !implicit && self.cfg_input(cx).is_some();
        let view = cx.entity();
        let cfg = move |id: &'static str, el: AnyElement, param: &'static str, field: Option<Entity<InputState>>| -> AnyElement {
            if !can_cfg {
                return el;
            }
            let view = view.clone();
            div()
                .id(id)
                .child(el)
                .os_context_menu_over_field(field, move |menu, _, _| {
                    let v = view.clone();
                    menu.item(crate::os_menu::OsMenuItem::new("Configure").on_click(move |_, _, cx| v.update(cx, |this, cx| this.configure_mc_field(param, cx))))
                })
                .into_any_element()
        };
        use noshape_model::assembly::config::param as cp;
        let body = v_flex()
            .pb(noshape_ui::spaced(1.))
            .child(div().id("mcd-origin-type-tt").w(noshape_ui::row_width(194.)).h(noshape_ui::select_height(28.)).tooltip(crate::ui::tooltip("Origin type")).child(s.origin_sel.clone()))
            .child(origin)
            .children(between_field)
            .child(div().h(noshape_ui::spaced(5.)))
            .child(cfg(
                "mcd-cfg-realign",
                check("mcd-realign", "Realign", realign, |m, v| {
                    m.realign = v;
                    if v && m.extra[1].is_none() {
                        m.active = true;
                        m.slot = 2;
                    }
                })
                .into_any_element(),
                cp::REALIGN,
                None,
            ))
            .children(realign_fields.into_iter().flatten())
            .child(cfg("mcd-cfg-move", check("mcd-move", "Move", moving, |m, v| m.moving = v).when(!realign, |d| d.mt_0()).into_any_element(), cp::MOVE, None))
            .when(moving, |d| {
                // Live (qa5/asm-043, MT8): X↘ Y↗ Z↑ axis icons, as the
                // mate dialog's offsets.
                // (Each box unlabelled: the ui-parity runner finds it by its order, "field:#n", live asm-mate-connector-move-offset.)
                let axis_row = |icon: &'static str, st: &Entity<crate::quantity_field::QuantityInput>, n: usize, cx: &App| {
                    h_flex()
                        .w(noshape_ui::row_width(194.))
                        .h(noshape_ui::md(29.))
                        .child(div().size(noshape_ui::sm(26.)).flex_none().flex().items_center().justify_center().child(crate::assets::icon(icon, 26., cx)))
                        .child(crate::ui_script::mark(div().w(noshape_ui::text_width(168.)).flex_grow(1.).h(noshape_ui::md(26.)).child(st.clone()), move || format!("field:#{n}")))
                };
                d.child(cfg("mcd-cfg-x", axis_row("xyz-along-x", &s.inputs[0], 0, cx).into_any_element(), cp::TRANSLATION[0], Some(s.inputs[0].read(cx).state().clone())))
                    .child(cfg("mcd-cfg-y", axis_row("xyz-along-y", &s.inputs[1], 1, cx).into_any_element(), cp::TRANSLATION[1], Some(s.inputs[1].read(cx).state().clone())))
                    .child(cfg("mcd-cfg-z", axis_row("xyz-along-z", &s.inputs[2], 2, cx).into_any_element(), cp::TRANSLATION[2], Some(s.inputs[2].read(cx).state().clone())))
                    .child(cfg("mcd-cfg-axis", div().id("mcd-rot-axis-tt").w(noshape_ui::row_width(194.)).h(noshape_ui::select_height(28.)).tooltip(crate::ui::tooltip("Rotation axis")).child(s.axis_sel.clone()).into_any_element(), cp::ROTATION_AXIS, None))
                    .child(cfg("mcd-cfg-rot", value_row("Rotation angle", &s.inputs[3]).into_any_element(), cp::ROTATION, Some(s.inputs[3].read(cx).state().clone())))
            })
            .child(
                h_flex()
                    .h(noshape_ui::md(28.))
                    .child(cfg(
                        "mcd-cfg-flip",
                        crate::ui_script::mark(crate::assembly_mate_dialog::axis_tool("mcd-flip", crate::assets::icon("flip-direction-opposite", 20., cx), "Flip primary axis", flip)
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                if let Some(m) = &mut this.mc {
                                    m.flip = !m.flip;
                                }
                                // Clicked, the flip keeps the keyboard (live asm-mate-connector-flip-ok s4: an osc-svg-icon).
                                this.ui.checkbox_focus = Some("");
                                this.schedule_eval(window, cx);
                                cx.notify();
                            })), || "button:Opposite direction".into())
                            .into_any_element(),
                        cp::FLIP,
                        None,
                    ))
                    .child(cfg(
                        "mcd-cfg-reorient",
                        crate::ui_script::mark(crate::assembly_mate_dialog::axis_tool("mcd-reorient", crate::assets::icon("realign-mate-dialog", 20., cx), "Reorient secondary axis", !reorient.is_multiple_of(4))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                if let Some(m) = &mut this.mc {
                                    m.reorient = (m.reorient + 1) % 4;
                                }
                                this.schedule_eval(window, cx);
                                cx.notify();
                            })), || "button:Reorient secondary axis".into())
                            .into_any_element(),
                        cp::REORIENT,
                        None,
                    ))
                    .child(div().flex_1())
                    // Live (qa5/asm-043, MT8): no preview slider; the `?` on
                    // the flip row.
                    .child(div().mr(noshape_ui::inset(4.)).child(super::props::help_dot("Mate connectors"))),
            );
        let title = if implicit { "Mate connector".to_string() } else { s.name.clone() };
        let ok = s.on.is_some() || s.touched;
        let header = noshape_ui::narrow_header()
            .child(
                div()
                    .id("mcd-title")
                    .flex_1()
                    
                    
                    .truncate()
                    .when(mc_error.is_some(), |d| d.text_color(noshape_ui::role::danger_text()))
                    .when_some(mc_error.as_ref().map(|e| format!("{title} did not regenerate properly: {e}")), |d, t| d.tooltip(crate::ui::tooltip(t)))
                    .map(|d| if implicit { d.child(title) } else { d.child(crate::ui::user_text(title)) }),
            );
        let header = if implicit {
            // Live 578: a Bootstrap close button at opacity 0.5.
            header.child(
                div()
                    .id("mcd-close")
                    .size(noshape_ui::sm(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(noshape_ui::whole(0.5))
                    .cursor_pointer()
                    .map(noshape_ui::page_cancel_box)
                    .child(noshape_ui::cancel_sign(os::glyph(os::GLYPH_CLOSE, 20., noshape_ui::role::text_strong())))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_mc(window, cx))),
            )
        } else {
            header
                .child(
                    div()
                        .id("mcd-ok")
                        .map(|d| noshape_ui::accept_box(d, !ok, false))
                        .when(ok, |d| d.cursor_pointer())
                        .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.accept_mc(window, cx))),
                )
                .child(
                    div()
                        .id("mcd-cancel")
                        .map(|d| noshape_ui::cancel_box(d, true))
                        .cursor_pointer()
                        .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_mc(window, cx))),
                )
        };
        v_flex()
            .id("mc-dialog")
            .debug_selector(|| "mc-dialog".into())
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .child(header)
            .child(body)
            .into_any_element()
    }


    // ------------------------------------------------------------ list rows

    pub(super) fn origin_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let origin_picked = self.ui.ps_in_context == Some(behaviors::PsOrigin::Origin);
        let row = h_flex()
            .id("asm-origin-row")
            .debug_selector(|| "asm-origin-row".into())
            .map(|d| crate::ui_script::mark(d, || "instance:Origin".into()))
            // Live assembly/10: the Part Studio's origin row (dot icon x 73, name x 86).
            .h(px(crate::ui::row_h()))
            .pl(noshape_ui::tree_side(22., 1))
            .pr(noshape_ui::spaced(3.))
            .gap(noshape_ui::tree_gap(3.))
            .text_size(px(crate::ui::ROW_TEXT))
            .text_color(noshape_ui::role::text_primary())
            // Origin of new Part Studio's pick: the row selected (live in-context-*).
            .when(origin_picked || self.ui.origin_selected, |d| d.bg(noshape_ui::role::state_selected()))
            .when(!origin_picked && !self.ui.origin_selected && self.menu_on(&MenuRow::Origin), |d| d.bg(noshape_ui::role::row_hover()))
            .when(!origin_picked && !self.ui.origin_selected, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
            .map(noshape_ui::list_row)
            .child(crate::ui::tree_icon("origin", self.ui.origin_hidden, cx))
            .on_hover(cx.listener(|this, h: &bool, _, cx| {
                if this.ui.origin_row_hover != *h {
                    this.ui.origin_row_hover = *h;
                    this.refresh_scene(false, cx);
                }
            }))
            .child(div().flex_1().when(self.ui.origin_hidden, |d| d.text_color(noshape_ui::role::text_faint())).child(crate::ui::user_text("Origin")))
            .on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                if this.ui.ps_in_context.is_some() {
                    this.ui.ps_in_context = Some(behaviors::PsOrigin::Origin);
                    cx.notify();
                    return;
                }
                // Live (audit 1943 (4)): a mate dialog doesn't take the Origin row.
                if this.mate.is_none() && this.pick_mode(cx).is_some() {
                    this.deliver_connector(MateConnectorRef::origin(), window, cx);
                    this.refresh_scene(false, cx);
                    cx.notify();
                    return;
                }
                if this.mate.is_some() || this.pick_mode(cx).is_some() {
                    return;
                }
                // Selected as an instance row is (live asm-hover-matrix-1128 s6c/s6d: the row #b2ddf6, the origin lit).
                let additive = e.modifiers().shift || e.modifiers().secondary();
                if additive && this.ui.origin_selected {
                    this.ui.origin_selected = false;
                } else {
                    this.select_origin(!additive);
                }
                this.refresh_scene(false, cx);
                cx.notify();
            }))
            // Onshape's origin row menu: Create Part Studio in context…, Hide | Create empty subassembly.
            .os_context_menu({
                let view = cx.entity();
                let hidden = self.ui.origin_hidden;
                move |menu, window, cx| {
                    view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Origin, cx));
                    let entries = vec![
                        behaviors::MenuEntry::Item {
                            label: "Create Part Studio in context…".into(),
                            icon: Some("create-partstudio-incontext"),
                            disabled: false,
                            act: std::rc::Rc::new(|t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| t.open_ps_in_context(true, cx)),
                        },
                        behaviors::MenuEntry::Item {
                            label: if hidden { "Show".into() } else { "Hide".into() },
                            icon: Some(if hidden { "eye" } else { "eye-off" }),
                            disabled: false,
                            act: std::rc::Rc::new(move |t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| {
                                t.ui.origin_hidden = !hidden;
                                t.refresh_scene(false, cx);
                                cx.notify();
                            }),
                        },
                        behaviors::MenuEntry::Sep,
                        behaviors::MenuEntry::Item {
                            label: "Create empty subassembly".into(),
                            icon: None,
                            disabled: false,
                            act: std::rc::Rc::new(|t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| t.create_empty_subassembly(cx)),
                        },
                    ];
                    fill_menu(menu, entries, view.clone(), window, cx)
                }
            });
        if crate::os_menu::is_open(cx) {
            return row.into_any_element();
        }
        crate::assembly_flyout::with_row_tip(row, "Origin".into()).into_any_element()
    }

    pub(super) fn connector_row(&self, c: &AsmMateConnector, message: Option<String>, cx: &mut Context<Self>) -> AnyElement {
        let id = c.id;
        let owner = c.owner();
        let hidden = c.hidden;
        let selected = self.selected_mate == Some(id) || self.mate_dialog_connectors(cx).iter().any(|(c, _)| *c == id);
        let failed = message.is_some();
        let row = h_flex()
            .id(SharedString::from(format!("amc-{}", id.0)))
            .debug_selector({
                let name = c.name.clone();
                move || format!("amc-row {name}")
            })
            .h(noshape_ui::md(24.))
            .pl(noshape_ui::tree_side(7., 1))
            .pr(noshape_ui::room(7.))
            .joined()
            .gap(noshape_ui::tree_gap(7.))
            .map(|d| noshape_ui::apart_down(d, 0.))
            .rounded(noshape_ui::corner(3.5))
            .map(noshape_ui::row_scale)
            .text_size(noshape_ui::text_step(12.25))
            .map(pattern_row)
            .text_color(if c.suppressed || hidden { noshape_ui::role::text_faint() } else if failed { super::failing_ink() } else { noshape_ui::role::text_primary() })
            .when(selected, |d| d.bg(noshape_ui::role::state_selected()))
            .when(self.menu_on(&MenuRow::Mate(id)), |d| d.bg(noshape_ui::role::state_hover()))
            .hover(|d| d.bg(noshape_ui::role::state_hover()))
            .child(noshape_ui::tree_sign(div()).child(svg().path(icon_path("mate-connector-assembly")).size(noshape_ui::glyph_step(12.25)).text_color(if failed { super::failing_ink() } else { noshape_ui::role::text_secondary() })))
            .child(div().flex_1().truncate().child(crate::ui::user_text(c.name.clone())))
            .when(failed, |d| d.child(div().size(noshape_ui::dot(6.)).rounded(noshape_ui::round()).bg(super::failing_ink())))
            .when(!crate::os_menu::is_open(cx), |d| {
                let (head, rows, note) = connector_flyout(c, message);
                crate::assembly_flyout::with_mate_flyout(d, head, rows, note)
            })
            .child(
                crate::ui::row_eye(SharedString::from(format!("amc-eye-{}", id.0)), hidden, noshape_ui::room(7.), None, cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.edit(if hidden { "Show mate connector" } else { "Hide mate connector" }, cx, |a| {
                        if let Some(c) = a.connectors.iter_mut().find(|c| c.id == id) {
                            c.hidden = !hidden;
                        }
                    });
                })),
            )
            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                let new = if *h { Some(id) } else { None };
                if this.list_hover_mate != new {
                    this.list_hover_mate = new;
                    this.refresh_scene(false, cx);
                }
            }))
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                if this.ui.ps_in_context.is_some() {
                    // Origin of new Part Studio: this connector.
                    this.ui.ps_in_context = Some(behaviors::PsOrigin::Connector(id));
                    cx.notify();
                    return;
                }
                if this.pick_mode(cx).is_some() {
                    this.deliver_connector(MateConnectorRef::assembly_connector(id, owner), window, cx);
                    // A row picked into a mate dialog leaves its field the keyboard (live asm40-mc-front-face s15).
                    this.ui.mate_field_focus = this.mate.is_some();
                } else if ev.click_count() >= 2 {
                    this.edit_mate(id, window, cx);
                    return;
                } else {
                    this.selected_mate = if this.selected_mate == Some(id) { None } else { Some(id) };
                    this.select_only(Vec::new());
                }
                this.refresh_scene(false, cx);
                cx.notify();
            }));
        let view = cx.entity();
        row.os_context_menu(move |menu, window, cx| {
            view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Mate(id), cx));
            let entries = view.read(cx).connector_menu(id, cx);
            fill_menu(menu, entries, view.clone(), window, cx)
        })
        .into_any_element()
    }

    /// A new pattern's row while its dialog is open: listed at once (live
    /// "(6) Patterns": "The pattern rows appear in the list as soon as the
    /// dialog opens"), red with an error badge while the dialog can't make
    /// it yet (live qa5 A19: an empty Replicate, "Replicate 1"; qa5 P2-A7).
    pub(super) fn pending_pattern_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.pattern.as_ref().filter(|s| s.editing.is_none())?;
        // Live: the row tooltip is the dialog title's, "<name> did not
        // regenerate properly: <message>".
        // (A scope with no match too: live mistake-asm-replicate-no-other-hole s6.)
        // (A Replicate's "has error", open or not: live rp133-ok-empty s7.)
        let titled = |m: String| format!("{} {}: {m}", s.name, if s.kind == PatternDialogKind::Replicate { "has error" } else { "did not regenerate properly" });
        let err = match self.pattern_from_session(s, cx) {
            Err(e) => Some(self.pattern_regen_error(s, cx).map(titled).unwrap_or_else(|| e.to_string())),
            Ok(_) if s.kind.matched() && matches!(s.preview, Some(Err(_))) => self.pattern_regen_error(s, cx).map(titled),
            Ok(_) => None,
        };
        // (A Derived copy not created yet: red too, live 68.)
        let failing = err.is_some() || mirror_pending(s);
        let icon = match s.kind {
            PatternDialogKind::Linear | PatternDialogKind::PartPattern => "linear-pattern",
            PatternDialogKind::Circular => "circular-pattern",
            PatternDialogKind::Mirror => "mirror",
            PatternDialogKind::Replicate => "replicate",
        };
        // Live 62 / in-933: the row being made is bold, highlighted across the list, its icon badged while in error.
        Some(
            h_flex()
                .id("pat-pending")
                .w_full()
                .h(noshape_ui::md(24.))
                .pl(noshape_ui::tree_side(6., 0))
                .pr(noshape_ui::room(3.5))
                .gap(noshape_ui::tree_gap(5.25))
                .text_size(noshape_ui::text_step(12.25))
                .map(pattern_row)
                .font_weight(noshape_ui::edited_bold())
                .text_color(if failing { super::failing_ink() } else { noshape_ui::role::text_primary() })
                .bg(noshape_ui::role::state_selected())
                .child(noshape_ui::tree_fold(div().w(noshape_ui::spaced(12.))))
                .child(pattern_icon(icon, failing, cx))
                .child(div().flex_1().truncate().child(crate::ui::user_text(s.name.clone())))
                .when_some(err, crate::assembly_flyout::with_row_tip)
                .map(|row| {
                    let name = s.name.clone();
                    crate::ui_script::wrap(row.into_any_element(), move || format!("mate:{name}"))
                }),
        )
    }

    /// The picks of a Replicate's match scope it can't use: on its own seed or on one of its copies (live
    /// rp517-indiv-all-three, rp517-features-two), or on an instance that is gone.
    fn missing_scope_picks(&self, pat: &InstancePattern, cx: &App) -> usize {
        let PatternKind::Replicate { scope_refs, .. } = &pat.kind else { return 0 };
        let Some(asm) = self.assembly(cx) else { return 0 };
        let unusable = |id: InstanceId| pat.seeds.contains(&id) || pat.generated.iter().any(|g| g.instance == id) || asm.instance(id).is_none();
        scope_refs.iter().filter(|r| unusable(r.instance)).count()
    }

    /// A pattern's row; `expanded`: its caret open (its instances listed).
    pub(super) fn pattern_row(&self, pat: &InstancePattern, error: Option<String>, expanded: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = pat.id;
        let icon = match pat.kind {
            PatternKind::Linear { .. } | PatternKind::PartPattern { .. } => "linear-pattern",
            PatternKind::Circular { .. } => "circular-pattern",
            PatternKind::Mirror { .. } => "mirror",
            PatternKind::Replicate { .. } => "replicate",
        };
        // An open Group dialog's patterns are highlighted too (live 1681).
        let edited = self.pattern.as_ref().is_some_and(|p| p.editing == Some(id));
        let selected = edited || self.selected_mate == Some(id) || self.ui.range_patterns.contains(&id) || (self.ui.group.is_some() && self.ui.group_patterns.contains(&id));
        let suppressed = pat.suppressed;
        let related = !selected && self.assembly(cx).is_some_and(|a| self.pattern_related(id, a));
        let row = h_flex()
            .id(SharedString::from(format!("pat-{}", id.0)))
            .debug_selector({
                let name = pat.name.clone();
                move || format!("pattern-row {name}")
            })
            .w_full()
            .when(edited, |d| d.font_weight(noshape_ui::edited_bold()))
            .h(noshape_ui::md(24.))
            .pl(noshape_ui::tree_side(6., 0))
            .pr(noshape_ui::room(3.5))
            .joined()
            .gap(noshape_ui::tree_gap(5.25))
            .map(|d| noshape_ui::apart_down(d, 0.))
            .rounded(noshape_ui::corner(3.5))
            .map(noshape_ui::row_scale)
            .text_size(noshape_ui::text_step(12.25))
            .text_color(if suppressed { noshape_ui::role::text_faint() } else if error.is_some() { super::failing_ink() } else { noshape_ui::role::text_primary() })
            .when(selected, |d| d.bg(noshape_ui::role::state_selected()))
            .when(related, crate::assembly_view::related_row)
            .when(self.menu_on(&MenuRow::Mate(id)), |d| d.bg(noshape_ui::role::state_hover()))
            .hover(|d| d.bg(noshape_ui::role::state_hover()))
            .child(
                div()
                    .id(SharedString::from(format!("pat-exp-{}", id.0)))
                    .w(noshape_ui::length::slot_xs())
                    .map(noshape_ui::tree_fold)
                    .map({
                        let name = pat.name.clone();
                        move |d| crate::ui_script::mark(d, || format!("expander:{name}"))
                    })
                    .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(expanded, svg().path(icon_path(if expanded { "chevron-down" } else { "chevron-right" })).size(noshape_ui::glyph_step(10.5)).text_color(noshape_ui::role::text_faint()))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let k = vec![InstanceId(id.0)];
                        if !this.expanded.remove(&k) {
                            this.expanded.insert(k);
                        }
                        cx.stop_propagation();
                        cx.notify();
                    })),
            )
            .child(pattern_icon(icon, error.is_some() && !suppressed, cx))
            .child(crate::assembly_view::suppressed_text(div().flex_1().truncate(), suppressed).child(crate::ui::user_text(pat.name.clone())))
            // Live: "Replicate 1 has error: A target scope must be selected." (mistake-asm-replicate-features-nothing s9);
            // a healthy row its name (asm26-replicate-timed s14), with the picks it can't use (rp517-indiv-all-three s17).
            .map(|d| {
                let missing = self.missing_scope_picks(pat, cx);
                let healthy = || if missing == 0 { pat.name.clone() } else { format!("{}: {missing} missing selection(s).", pat.name) };
                crate::assembly_flyout::with_row_tip(d, error.map_or_else(healthy, |e| format!("{} has error: {e}", pat.name)))
            })
            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                let new = if *h { Some(id) } else { None };
                if this.list_hover_mate != new {
                    this.list_hover_mate = new;
                    this.refresh_scene(false, cx);
                }
            }))
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                if ev.click_count() >= 2 {
                    this.edit_mate(id, window, cx);
                    return;
                }
                // A click on a range-selected pattern row deselects it.
                if let Some(i) = this.ui.range_patterns.iter().position(|p| *p == id) {
                    this.ui.range_patterns.remove(i);
                } else {
                    this.selected_mate = if this.selected_mate == Some(id) { None } else { Some(id) };
                }
                this.refresh_scene(false, cx);
                cx.notify();
            }));
        // Live 1723: the pattern / mirror / replicate row's menu.
        let view = cx.entity();
        let row = row
            .os_context_menu(move |menu, window, cx| {
                view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Mate(id), cx));
                let entries = view.read(cx).pattern_menu(id, cx);
                fill_menu(menu, entries, view.clone(), window, cx)
            })
            .into_any_element();
        // Live's runner names a pattern row as a mate (qa UIS-MATE-PATTERN-ROW, workflows-1123 04 s13).
        let name = pat.name.clone();
        crate::ui_script::wrap(row, move || format!("mate:{name}"))
    }

    // ------------------------------------------------------------ patterns

    fn new_pattern_session(&self, kind: PatternDialogKind, window: &mut Window, cx: &mut Context<Self>) -> PatternSession {
        // Live ("qa5 assembly" 6): Distance 25 mm, Angle 360 deg, Instance
        // count 2.
        let (d, n) = noshape_ops::assembly::pattern_defaults(kind == PatternDialogKind::Circular);
        // Live ("Input behaviour outside feature dialogs", Assembly Linear
        // pattern › Instance count): all selected on click, "1+1" accepted,
        // "1 in" / "abc" invalid ("Enter a valid expression."), ↑ / ↓ ±1, Esc
        // reverts; a committed value updates the preview.
        use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
        let (units, vars) = (self.units(cx), self.variable_scope(cx));
        let mut subs = Vec::new();
        let mut mk = |t: &str, spec: QuantitySpec, window: &mut Window, cx: &mut Context<Self>| {
            let (t, vars) = (t.to_string(), vars.clone());
            let q = cx.new(|cx| {
                let mut q = QuantityInput::new(t, spec, units, window, cx);
                q.set_variables(vars, cx);
                q
            });
            // Live (qa5 P2-A1, behaviours "qa5 (10-25 p3)"): Enter on a
            // changed value applies it, the next Enter accepts the pattern.
            subs.push(cx.subscribe(&q, |this: &mut Self, _, ev: &QuantityEvent, cx| match ev {
                QuantityEvent::Committed(_) => {
                    // A value edit turns ✓ on with nothing picked yet and is an Undo step of the open dialog (live
                    // asm-circular-pattern-angle-count).
                    if let Some(s) = &mut this.pattern {
                        let now: [String; 6] = s.value_fields().map(|q| q.read(cx).text().to_string());
                        if now != s.values_seen {
                            s.note_toggle();
                            s.values_seen = now;
                        }
                    }
                    this.update_pattern_preview(cx);
                    cx.notify();
                }
                QuantityEvent::Enter => this.accept_pattern(cx),
                _ => {}
            }));
            q
        };
        let circular = kind == PatternDialogKind::Circular;
        let first = if circular { QuantitySpec::quantity(noshape_units::Dim::ANGLE).label("Angle") } else { QuantitySpec::quantity(noshape_units::Dim::LENGTH).label("Distance") };
        let count = || QuantitySpec::count().range(Some(1.), Some(2500.)).label("Instance count");
        let seeds: Vec<InstanceId> = self.assembly(cx).map(|a| self.selected.iter().copied().filter(|id| a.generated_by(*id).is_none()).collect()).unwrap_or_default();
        let name = self.assembly(cx).map(|a| a.next_feature_name(kind.title())).unwrap_or_default();
        PatternSession {
            kind,
            editing: None,
            name,
            seeds,
            axis: None,
            axis2: None,
            axis3: None,
            // Live: the dialog opens with Instances focused.
            active: None,
            distance: mk(d, first, window, cx),
            count: {
                let q = mk(n, count(), window, cx);
                let flip = self.pattern_flip_focus[0].clone();
                q.update(cx, |q, _| q.set_companion_focus(flip));
                q
            },
            // Live 2204: the further directions default as the first (distance and count).
            distance2: mk(noshape_ops::assembly::pattern_defaults(false).0, QuantitySpec::quantity(noshape_units::Dim::LENGTH).label("Distance"), window, cx),
            count2: {
                let q = mk("2", count(), window, cx);
                let flip = self.pattern_flip_focus[1].clone();
                q.update(cx, |q, _| q.set_companion_focus(flip));
                q
            },
            distance3: mk(noshape_ops::assembly::pattern_defaults(false).0, QuantitySpec::quantity(noshape_units::Dim::LENGTH).label("Distance"), window, cx),
            count3: {
                let q = mk("2", count(), window, cx);
                let flip = self.pattern_flip_focus[2].clone();
                q.update(cx, |q, _| q.set_companion_focus(flip));
                q
            },
            _field_subs: subs,
            opposite: false,
            opposite2: false,
            opposite3: false,
            equal: kind == PatternDialogKind::Circular,
            centered: false,
            equal2: false,
            centered2: false,
            equal3: false,
            centered3: false,
            second: false,
            third: false,
            cfg_pending: Vec::new(),
            touched: false,
            toggle_history: Default::default(),
            values_seen: Default::default(),
            mate: None,
            scope: None,
            scope_refs: Vec::new(),
            matched: Vec::new(),
            preview: None,
            mirror_rows: HashMap::new(),
            strategy_open: false,
            mirror_children: HashMap::new(),
            mirror_expanded: Vec::new(),
        }
    }

    /// A Replicate scope pick's part name: a pick on the preview's copy names the copy as it will be (live
    /// rp517-repick-removes s12: "Face of Part 2 <2>").
    pub(super) fn scope_entity_name(&self, r: &noshape_model::assembly::ScopeEntity, names: &HashMap<InstanceId, String>) -> String {
        if let Some(n) = names.get(&r.instance) {
            return n.clone();
        }
        let path: Vec<InstanceId> = std::iter::once(r.instance).chain(r.path.iter().copied()).collect();
        self.result.node(&path).map(|n| n.name.clone()).unwrap_or_default()
    }

    /// Replicate's match scope: the chosen one, else the first of the face
    /// or edge options by the seed mate's entity (help: Replicate 6).
    pub(super) fn replicate_scope(&self, s: &PatternSession, cx: &App) -> noshape_model::assembly::ReplicateScope {
        use noshape_model::assembly::ReplicateScope;
        s.scope.unwrap_or_else(|| if self.replicate_on_edge(s, cx) { ReplicateScope::EdgesOnFace } else { ReplicateScope::FacesInParts })
    }

    /// Whether the seed mate's target entity is an edge (edge scopes).
    fn replicate_on_edge(&self, s: &PatternSession, cx: &App) -> bool {
        match (self.assembly(cx), s.seeds.first(), s.mate) {
            (Some(a), Some(seed), Some(m)) => noshape_ops::assembly::default_replicate_scope(a, *seed, m) == noshape_model::assembly::ReplicateScope::EdgesOnFace,
            _ => false,
        }
    }

    pub(super) fn open_pattern(&mut self, kind: PatternDialogKind, window: &mut Window, cx: &mut Context<Self>) {
        if self.wait_for_model(Box::new(move |this, window, cx| this.open_pattern(kind, window, cx)), cx) {
            return;
        }
        self.close_mate(window, cx);
        self.insert_open = false;
        let mut s = self.new_pattern_session(kind, window, cx);
        if kind.matched() {
            s.mate = self.seed_mate(&s.seeds, cx);
        }
        s.values_seen = s.value_fields().map(|q| q.read(cx).text().to_string());
        self.pattern = Some(s);
        self.update_pattern_preview(cx);
        self.update_capture(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub(super) fn open_pattern_edit(&mut self, pat: InstancePattern, window: &mut Window, cx: &mut Context<Self>) {
        let again = pat.clone();
        if self.wait_for_model(Box::new(move |this, window, cx| this.open_pattern_edit(again, window, cx)), cx) {
            return;
        }
        let kind = match pat.kind {
            PatternKind::Linear { .. } => PatternDialogKind::Linear,
            PatternKind::Circular { .. } => PatternDialogKind::Circular,
            PatternKind::Mirror { .. } => PatternDialogKind::Mirror,
            PatternKind::PartPattern { .. } => PatternDialogKind::PartPattern,
            PatternKind::Replicate { .. } => PatternDialogKind::Replicate,
        };
        let mut s = self.new_pattern_session(kind, window, cx);
        s.editing = Some(pat.id);
        s.name = pat.name.clone();
        s.seeds = pat.seeds.clone();
        s.active = None;
        let set = |st: &Entity<crate::quantity_field::QuantityInput>, t: String, window: &mut Window, cx: &mut Context<Self>| st.update(cx, |q, cx| q.set_text(t, window, cx));
        match &pat.kind {
            PatternKind::Linear { direction, distance, count, opposite, equal_spacing, second, centered, third } => {
                s.axis = Some(direction.clone());
                set(&s.distance, distance.text.clone(), window, cx);
                set(&s.count, count.to_string(), window, cx);
                s.opposite = *opposite;
                s.equal = *equal_spacing;
                s.centered = *centered;
                if let Some(sd) = second {
                    s.second = true;
                    s.axis2 = Some(sd.direction.clone());
                    set(&s.distance2, sd.distance.text.clone(), window, cx);
                    set(&s.count2, sd.count.to_string(), window, cx);
                    s.opposite2 = sd.opposite;
                    s.equal2 = sd.equal_spacing;
                    s.centered2 = sd.centered;
                }
                if let Some(td) = third {
                    s.third = true;
                    s.axis3 = Some(td.direction.clone());
                    set(&s.distance3, td.distance.text.clone(), window, cx);
                    set(&s.count3, td.count.to_string(), window, cx);
                    s.opposite3 = td.opposite;
                    s.equal3 = td.equal_spacing;
                    s.centered3 = td.centered;
                }
            }
            PatternKind::Circular { axis, angle, count, opposite, equal_spacing, centered } => {
                s.axis = Some(axis.clone());
                set(&s.distance, angle.text.clone(), window, cx);
                set(&s.count, count.to_string(), window, cx);
                s.opposite = *opposite;
                s.equal = *equal_spacing;
                s.centered = *centered;
            }
            PatternKind::Mirror { plane, handed, derived, placement, .. } => {
                s.axis = Some(plane.clone());
                for id in &s.seeds {
                    let row = MirrorRow {
                        derived: *handed || derived.contains(id),
                        placement: placement.iter().find(|(i, _)| i == id).map(|(_, p)| *p).unwrap_or_default(),
                        created: true,
                        symmetric: None,
                    };
                    s.mirror_rows.insert(*id, row);
                }
            }
            PatternKind::PartPattern { mate } => s.mate = Some(*mate),
            PatternKind::Replicate { mate, all_instances, scope, scope_refs } => {
                s.mate = Some(*mate);
                s.second = *all_instances;
                s.scope = *scope;
                s.scope_refs = scope_refs.clone();
            }
        }
        // Live (behaviours "qa (2026-10-27, P2) ASM-PATTERN-EDIT-TAKES-SELECTION"):
        // an edit opens with its stored queries and ignores the selection,
        // which becomes the feature's own Instances while the dialog is open.
        self.select_only(s.seeds.clone());
        s.values_seen = s.value_fields().map(|q| q.read(cx).text().to_string());
        self.pattern = Some(s);
        self.update_pattern_preview(cx);
        self.update_capture(cx);
        cx.notify();
    }

    /// The seed's mate to match: its only mate, or the selected one.
    fn seed_mate(&self, seeds: &[InstanceId], cx: &App) -> Option<MateId> {
        noshape_ops::assembly::seed_mate(self.assembly(cx)?, *seeds.first()?, self.selected_mate)
    }

    pub(super) fn pattern_from_session(&self, s: &PatternSession, cx: &App) -> Result<InstancePattern, String> {
        let asm = self.assembly(cx).ok_or("No assembly")?;
        if s.seeds.is_empty() {
            return Err("Select the instances to pattern (seed)".into());
        }
        let text = |st: &Entity<crate::quantity_field::QuantityInput>| st.read(cx).text().to_string();
        // An invalid count is marked in its field (pink, "Enter a valid
        // expression."); the pattern waits for a valid one.
        let count = |st: &Entity<crate::quantity_field::QuantityInput>| st.read(cx).value().map(|v| v.round() as u32).ok_or("Instance count must be a whole number");
        let kind = match s.kind {
            PatternDialogKind::Linear => {
                let direction = s.axis.clone().ok_or("Select a direction (edge, face or mate connector)")?;
                // An empty extra direction is left out: the preview stays (live workflows-1123 05 s10).
                let second = if s.second && let Some(d2) = s.axis2.clone() {
                    Some(noshape_model::assembly::LinearDirection { direction: d2, distance: ExprValue::new(text(&s.distance2)), count: count(&s.count2)?, opposite: s.opposite2, equal_spacing: s.equal2, centered: s.centered2 })
                } else {
                    None
                };
                let third = if s.second && s.third && let Some(d3) = s.axis3.clone() {
                    Some(Box::new(noshape_model::assembly::LinearDirection { direction: d3, distance: ExprValue::new(text(&s.distance3)), count: count(&s.count3)?, opposite: s.opposite3, equal_spacing: s.equal3, centered: s.centered3 }))
                } else {
                    None
                };
                PatternKind::Linear { direction, distance: ExprValue::new(text(&s.distance)), count: count(&s.count)?, opposite: s.opposite, equal_spacing: s.equal, second, centered: s.centered, third }
            }
            PatternDialogKind::Circular => PatternKind::Circular { axis: s.axis.clone().ok_or("Select the axis of pattern")?, angle: ExprValue::new(text(&s.distance)), count: count(&s.count)?, opposite: s.opposite, equal_spacing: s.equal, centered: s.centered },
            PatternDialogKind::Mirror => {
                let rows: Vec<(InstanceId, MirrorRow)> = s.seeds.iter().map(|id| (*id, s.mirror_rows.get(id).copied().unwrap_or_default())).collect();
                let derived: Vec<InstanceId> = rows.iter().filter(|(_, r)| r.derived && r.created).map(|(id, _)| *id).collect();
                // The Derived seeds' Part Studios and their "-Mirrored" ones (made by Update).
                let mirrored_studios = noshape_ops::assembly::mirrored_studios(&self.doc.read(cx).session.doc, asm, &derived);
                PatternKind::Mirror {
                    plane: s.axis.clone().ok_or("Select the mirror plane (planar face or mate connector)")?,
                    handed: false,
                    derived,
                    placement: rows.iter().filter(|(_, r)| r.placement != noshape_model::assembly::MirrorPlacement::Auto).map(|(id, r)| (*id, r.placement)).collect(),
                    mirrored_studios,
                }
            }
            PatternDialogKind::PartPattern => PatternKind::PartPattern { mate: s.mate.ok_or("The seed needs exactly one mate to follow (or select the mate in the list)")? },
            // (No target scope yet: red, as its title (live asm-replicate-pick-mated-pin).)
            PatternDialogKind::Replicate if s.scope_refs.is_empty() => return Err("A target scope must be selected.".into()),
            PatternDialogKind::Replicate => PatternKind::Replicate {
                mate: s.mate.ok_or("The seed needs exactly one mate to match (or select the mate in the list)")?,
                all_instances: false,
                scope: Some(self.replicate_scope(s, cx)),
                scope_refs: s.scope_refs.clone(),
            },
        };
        let generated = s.editing.and_then(|id| asm.pattern(id)).map(|p| p.generated.clone()).unwrap_or_default();
        let id = s.editing.unwrap_or_else(|| MateId(asm.next_id()));
        // Replicate takes several seeds (the first matched, the others following it); a part pattern one.
        let seeds = if s.kind == PatternDialogKind::PartPattern { s.seeds[..1].to_vec() } else { s.seeds.clone() };
        Ok(InstancePattern { id, name: s.name.clone(), kind, seeds, generated, suppressed: false })
    }

    /// What is wrong with the mate a Replicate with a target scope matches: there is none, or both its parts are in Instances.
    pub(super) fn matched_mate_error(&self, s: &PatternSession, cx: &App) -> Option<&'static str> {
        if s.kind != PatternDialogKind::Replicate || s.scope_refs.is_empty() {
            return None;
        }
        let Some(mate) = s.mate else { return Some(analysis::MISSING_MATE) };
        self.assembly(cx).is_some_and(|a| analysis::mate_within_seeds(a, mate, &s.seeds)).then_some(analysis::INVALID_MATE)
    }

    /// Live's regeneration error of the open pattern dialog (E12 / E13), the
    /// text after "<name> did not regenerate properly: ".
    pub(super) fn pattern_regen_error(&self, s: &PatternSession, cx: &App) -> Option<String> {
        const BAD: &str = "A parameter value is not valid.";
        let value = |st: &Entity<crate::quantity_field::QuantityInput>| st.read(cx).value();
        match s.kind {
            PatternDialogKind::Replicate if s.scope_refs.is_empty() => return Some("A target scope must be selected.".into()),
            _ if let Some(e) = self.matched_mate_error(s, cx) => return Some(e.into()),
            _ if s.seeds.is_empty() => return Some("Select one or more instances.".into()),
            _ => {}
        }
        // A scope with no match (live mistake-asm-replicate-no-other-hole s6: "Selected target did not contain identical
        // geometry.").
        if let Some(Err(e)) = s.preview.as_ref().filter(|_| s.kind.matched()) {
            return Some(e.clone());
        }
        let counts: &[&Entity<crate::quantity_field::QuantityInput>] = match s.kind {
            PatternDialogKind::Linear if s.second && s.third => &[&s.count, &s.count2, &s.count3],
            PatternDialogKind::Linear if s.second => &[&s.count, &s.count2],
            PatternDialogKind::Linear | PatternDialogKind::Circular => &[&s.count],
            _ => &[],
        };
        // A count outside 1–2500 is pink; the message is empty (live: two spaces).
        if counts.iter().any(|c| value(c).is_none()) {
            return Some(format!(" {BAD}"));
        }
        let distances: &[&Entity<crate::quantity_field::QuantityInput>] = match s.kind {
            PatternDialogKind::Linear if s.second && s.third => &[&s.distance, &s.distance2, &s.distance3],
            PatternDialogKind::Linear if s.second => &[&s.distance, &s.distance2],
            PatternDialogKind::Linear | PatternDialogKind::Circular => &[&s.distance],
            _ => &[],
        };
        if distances.iter().any(|d| value(d).is_some_and(|v| v <= 0.0)) {
            let what = if s.kind == PatternDialogKind::Circular { "Circular pattern angle" } else { "Linear pattern distance" };
            return Some(format!("{what} must be positive. {BAD}"));
        }
        None
    }

    /// Matches for part pattern / replicate dialogs (shown before accepting).
    pub(super) fn update_pattern_preview(&mut self, cx: &mut Context<Self>) {
        if self.pattern.is_none() {
            return;
        }
        // The graphics preview the pattern (`effective`).
        self.ui.eval_requested = true;
        self.refresh_pattern_matches(cx);
    }

    /// The match count from the current result. A matched pattern's preview is evaluated with the last result's matches
    /// (`effective`): only a result that changes them asks for another evaluation (an open dialog re-evaluated 10 times
    /// a second).
    pub(super) fn refresh_pattern_matches(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &self.pattern else {
            self.ui.preview_targets = None;
            return;
        };
        if !s.kind.matched() {
            return;
        }
        let targets = match (self.pattern_from_session(s, cx), self.assembly(cx)) {
            (Ok(pat), Some(asm)) => analysis::matched_targets(&self.result, asm, &pat, &self.units(cx)),
            (Err(e), _) => Err(e),
            _ => Err("No assembly".into()),
        };
        let found = targets.as_ref().ok().cloned();
        if found != self.ui.preview_targets {
            self.ui.preview_targets = found;
            self.ui.eval_requested = true;
        }
        use noshape_model::assembly::ReplicateScope;
        // (Several picks for a plane scope aren't recorded yet.)
        let numbered = self.pattern.as_ref().is_some_and(|s| s.kind == PatternDialogKind::Replicate && self.replicate_scope(s, cx) != ReplicateScope::EdgesOnPlane);
        if let Some(s) = &mut self.pattern {
            for (code, _, _) in targets.iter().flatten().filter(|_| numbered) {
                if !s.matched.contains(code) {
                    s.matched.push(*code);
                }
            }
            s.preview = Some(targets.map(|t| t.len()));
        }
    }

    /// A Replicate with its seed and mate but no target scope: ✓ adds it in error (live mistake-asm-replicate-features-nothing,
    /// "A target scope must be selected.").
    pub(super) fn unscoped_replicate(&self, s: &PatternSession, cx: &App) -> Option<InstancePattern> {
        let asm = self.assembly(cx)?;
        let mate = s.mate.filter(|_| s.kind == PatternDialogKind::Replicate && s.scope_refs.is_empty() && !s.seeds.is_empty())?;
        let generated = s.editing.and_then(|id| asm.pattern(id)).map(|p| p.generated.clone()).unwrap_or_default();
        let kind = PatternKind::Replicate { mate, all_instances: false, scope: Some(self.replicate_scope(s, cx)), scope_refs: Vec::new() };
        Some(InstancePattern { id: s.editing.unwrap_or_else(|| MateId(asm.next_id())), name: s.name.clone(), kind, seeds: s.seeds.clone(), generated, suppressed: false })
    }

    pub(super) fn accept_pattern(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &self.pattern else { return };
        let pat = match self.pattern_from_session(s, cx) {
            Ok(p) => p,
            Err(e) => match self.unscoped_replicate(s, cx) {
                Some(p) => p,
                None => {
                    self.message = Some((false, e));
                    cx.notify();
                    return;
                }
            },
        };
        let matched = s.kind.matched();
        let targets = if matched {
            let Some(asm) = self.assembly(cx) else { return };
            match analysis::matched_targets(&self.result, asm, &pat, &self.units(cx)) {
                Ok(t) => Some(t),
                // A Replicate that matches nothing is added in error, its row red (live mistake-asm-replicate-no-other-hole).
                Err(_) if s.kind == PatternDialogKind::Replicate => Some(Vec::new()),
                Err(e) => {
                    self.message = Some((false, e));
                    cx.notify();
                    return;
                }
            }
        } else {
            None
        };
        let editing = s.editing.is_some();
        let pending = s.cfg_pending.clone();
        let children = s.mirror_children.clone();
        let numbers = s.matched.clone();
        let input = self.cfg_input(cx).map(|i| i.id);
        if self.pattern.take().is_some() {
            self.drop_visibility(cx);
        }
        // (Its picks are deselected with it: live asm-linear-pattern-commit.)
        self.clear_selection();
        let id = pat.id;
        let desc = noshape_ops::assembly::pattern_description(&pat.name, editing);
        // Live shows no message after accepting an assembly pattern (polled
        // 20 s; behaviours "qa5 (10-26 p6)" (1), qa5 P2-A8).
        let values = self.ui.config_values.clone();
        self.keep_visibility(cx);
        let _created = self.edit(&desc, cx, move |a| {
            let mut pat = pat;
            if editing {
                a.store_pattern_edit(&mut pat, &values);
            }
            let created = noshape_ops::assembly::commit_pattern(a, pat, targets);
            if !numbers.is_empty() {
                a.number_copies_as_matched(id, &created, &numbers);
            }
            for p in pending.iter().filter(|_| input.is_some()) {
                noshape_ops::asm_config::configure(a, input.as_deref().unwrap_or_default(), noshape_model::assembly::config::ConfigTarget::Pattern(id), p);
            }
            created
        });
        self.write_mirror_children(children, cx);
        // (Collapsed, as live leaves it: 70, asm-linear-pattern-commit.)
        self.update_capture(cx);
        cx.notify();
    }

    /// A Mirror's subassembly rows' own parts (live2 audit-1119 m7): each "-Mirrored" assembly's Derived mirror
    /// strategy as its rows (one edit, "Edit : Derived mirror").
    fn write_mirror_children(&mut self, children: HashMap<InstanceId, HashMap<InstanceId, MirrorRow>>, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx).cloned() else { return };
        let doc = &self.doc.read(cx).session.doc;
        let mut edits = Vec::new();
        for (seed, rows) in children.into_iter().filter(|(_, r)| !r.is_empty()) {
            let Some(InstanceSource::Assembly { assembly: sub_tab, .. }) = asm.instance(seed).map(|i| i.source.clone()) else { continue };
            let (Some(TabContent::Assembly(sub)), Some(mirrored)) = (doc.tab(sub_tab).map(|t| &t.content), doc.mirrored_assembly(sub_tab)) else { continue };
            let derived: Vec<InstanceId> = rows.iter().filter(|(_, r)| r.derived).map(|(id, _)| *id).collect();
            let placement: Vec<(InstanceId, noshape_model::assembly::MirrorPlacement)> = rows.iter().filter(|(_, r)| r.placement != Default::default()).map(|(id, r)| (*id, r.placement)).collect();
            let mirrored_studios = noshape_ops::assembly::mirrored_studios(doc, sub, &derived);
            edits.push((mirrored, InstanceSource::DerivedMirror { assembly: sub_tab, derived, placement, mirrored_studios }));
        }
        if edits.is_empty() {
            return;
        }
        self.doc.update(cx, |d, cx| {
            d.edit_document("Edit : Derived mirror", cx, |doc| {
                for (tab, source) in &edits {
                    if let Some(noshape_model::document::Tab { content: TabContent::Assembly(a), .. }) = doc.tab_mut(*tab)
                        && let Some(node) = a.instances.iter_mut().find(|i| matches!(i.source, InstanceSource::DerivedMirror { .. }))
                    {
                        node.source = source.clone();
                    }
                }
            })
        });
    }

    /// The open pattern dialog's field › Configure: the column comes with the pattern on ✓; the toast now (live 2209:
    /// "Linear pattern 1 Distance added to Configuration").
    fn configure_pattern_field(&mut self, param: &'static str, cx: &mut Context<Self>) {
        let Some(input) = self.cfg_input(cx) else { return };
        let Some(s) = &mut self.pattern else { return };
        let configured = s.editing.is_some_and(|id| self.doc.read(cx).session.doc.tab(self.tab).is_some_and(|t| matches!(&t.content, TabContent::Assembly(a) if a.configuration.configured.iter().any(|c| c.target == noshape_model::assembly::config::ConfigTarget::Pattern(id) && c.param == param))));
        if configured || s.cfg_pending.contains(&param) {
            return;
        }
        // An Undo step of the dialog, which doesn't count as an edit for ✓ (live: ✓ stays off with no instances).
        let t = s.toggles();
        s.toggle_history.0.push(t);
        s.toggle_history.1.clear();
        s.cfg_pending.push(param);
        let text = format!("{} {} added to {}", s.name, noshape_model::assembly::config::param_label(param), input.name);
        self.show_cfg_toast(text, false, cx);
        cx.notify();
    }

    /// Replicate / Assembly linear and circular pattern / Assembly mirror as
    /// Onshape feature dialogs (help replicate-dialog-01, linear- /
    /// circular-pattern-dialog-01, assembly-mirror-01; qa5 A6): 220 px,
    /// "<name>" (red until valid) ✓ ✕, the Instances query box (it takes the
    /// selection while active), Direction / Axis of pattern / Mirror plane
    /// with the mate connector button, the value rows with the opposite
    /// direction toggle, checkboxes, the help ? at the bottom right.
    pub(super) fn render_pattern_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // The active Instances box follows the selection.
        if let Some(s) = &self.pattern
            && s.active.is_none()
            && !self.selected.is_empty()
            && self.selected != s.seeds
        {
            let sel = self.selected.clone();
            let mate = self.seed_mate(&sel, cx);
            if let Some(s) = &mut self.pattern {
                // A pick: an Undo step that turns ✓ on (live asm-linear-pattern-commit, Direction still empty).
                s.note_toggle();
                s.seeds = sel;
                if s.kind.matched() {
                    s.mate = mate;
                }
            }
            self.update_pattern_preview(cx);
            // (Past this frame's eval check: the next frame starts it, not the next pointer move.)
            cx.notify();
        }
        let strategy = self.render_mirror_strategy(StrategyHost::Pattern, cx);
        let Some(s) = &self.pattern else { return div().into_any_element() };
        let kind = s.kind;
        let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        // Live (dom/dialog-asm-*-filled): a chip's tooltip is its label; its ×
        // ("Delete <label>") removes it.
        // (`connector`: a mate connector made on the pick shows its icon before the × , live 64.)
        // (`at`: its field and row, for the parity suite's click on the ×.)
        let chip = |id: SharedString, label: String, connector: bool, at: (&'static str, usize), cx: &mut Context<Self>, remove: Box<dyn Fn(&mut Self)>| -> AnyElement {
            os::query_row(id.clone(), label.clone())
                .tooltip(crate::ui::tooltip(label.clone()))
                .when(connector, |d| d.child(div().flex_none().opacity(noshape_ui::muted(0.6)).child(crate::assets::icon("mc-select", 16., cx))))
                .child(
                    div()
                        .id(SharedString::from(format!("{id}-x")))
                        .debug_selector({
                            let id = id.clone();
                            move || format!("{id}-x")
                        })
                        .map(|d| crate::ui_script::mark(d, || format!("button:x:{}:{}", at.0, at.1)))
                        .map(crate::os_ui::query_x)
                        .cursor_pointer()
                        .tooltip(crate::ui::tooltip(format!("Delete {label}")))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            remove(this);
                            this.update_capture(cx);
                            this.update_pattern_preview(cx);
                            this.refresh_scene(false, cx);
                            cx.notify();
                        })),
                )
                .into_any_element()
        };
        let seed_rows: Vec<AnyElement> = s
            .seeds
            .iter()
            .filter_map(|i| names.get(i).cloned().map(|n| (*i, n)))
            .enumerate()
            .map(|(k, (id, n))| {
                chip(
                    SharedString::from(format!("pat-seed-{k}")),
                    n,
                    false,
                    (if kind == PatternDialogKind::Mirror { "Instances to mirror" } else { "Instances" }, k),
                    cx,
                    Box::new(move |this: &mut Self| {
                        if let Some(p) = &mut this.pattern {
                            p.seeds.retain(|x| *x != id);
                        }
                        // The field follows the selection (above): the chip's
                        // instance is deselected too, or it would come back
                        // (qa4 CHIP-X-SELECTED).
                        this.selected.retain(|x| *x != id);
                    }),
                )
            })
            .collect();
        let instances_label = if kind == PatternDialogKind::Mirror { "Instances to mirror" } else { "Instances" };
        let seeds_tip = s.seeds.is_empty().then(|| SharedString::from("Select one or more instances."));
        let instances = os::query_box_tip("pat-instances", instances_label, seeds_tip, s.active.is_none(), seed_rows).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            if let Some(p) = &mut this.pattern {
                p.active = None;
            }
            this.ui.keyboard_away = false;
            this.update_capture(cx);
            cx.notify();
        }));
        let axis_box = |this: &Self, id: &'static str, value: &Option<MateConnectorRef>, label: &'static str, field: usize, cx: &mut Context<Self>| {
            let rows: Vec<AnyElement> = value
                .as_ref()
                .map(|c| {
                    // Live (dom/dialog-asm-{linear,circular}-pattern-filled,
                    // -mirror-filled): Direction / Axis name the picked
                    // entity ("Edge of Part 1 <2>", "Face of Part 2 <1>"); a
                    // mirror plane picked on geometry reads "Mate connector".
                    let made = matches!((&c.reference, c.connector), (noshape_model::reference::Reference::Implicit { .. }, None)) && label == "Mirror plane";
                    let text = match (&c.reference, c.connector) {
                        _ if made => "Mate connector".to_string(),
                        (noshape_model::reference::Reference::Implicit { on, .. }, None) => (this.labeler(cx))(&MateConnectorRef { reference: (**on).clone(), ..c.clone() }),
                        _ => (this.labeler(cx))(c),
                    };
                    vec![chip(
                        SharedString::from(format!("{id}-v")),
                        text,
                        made,
                        (label, 0),
                        cx,
                        Box::new(move |this: &mut Self| {
                            if let Some(p) = &mut this.pattern {
                                match field {
                                    0 => p.axis = None,
                                    1 => p.axis2 = None,
                                    _ => p.axis3 = None,
                                }
                                p.active = Some(field);
                            }
                        }),
                    )]
                })
                .unwrap_or_default();
            let active = this.pattern.as_ref().is_some_and(|p| p.active == Some(field));
            // Live 63: the first direction / plane, empty once Instances is filled, is red (as the recorder reads it).
            let missing = field == 0 && value.is_none() && !active && this.pattern.as_ref().is_some_and(|p| !p.seeds.is_empty());
            let picking = if missing { noshape_ui::Picking::Error } else if active { noshape_ui::Picking::Active } else { noshape_ui::Picking::No };
            let field_box = os::query_field(id, label, None, picking, rows);
            // Live: the field ends where the button starts, both top-aligned.
            noshape_ui::icon_beside(h_flex().items_start())
                .child(crate::ui_script::mark(div().flex_1().min_w_0(), move || field_mark(label, field)).child(field_box.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(p) = &mut this.pattern {
                        p.active = Some(field);
                    }
                    // A click on the field brings the keyboard back to it (live asm-linear-pattern-commit step 4).
                    this.ui.keyboard_away = false;
                    this.update_capture(cx);
                    this.refresh_scene(false, cx);
                    cx.notify();
                }))))
                // The query takes mate connectors: Onshape's 26 px "Select mate
                // connector" button, the 20 px mate-connector-button sprite
                // (live dom/dialog-asm-*-pattern-*, -mirror-*).
                .child(div().id(SharedString::from(format!("{id}-mc"))).map(|d| noshape_ui::field_button(d, 3.)).hover(|d| d.bg(noshape_ui::role::state_hover())).tooltip(crate::ui::tooltip("Select mate connector (ctrl+m)")).child(crate::assets::icon("mc-select", 20., cx)))
        };
        let regen_error = self.pattern_regen_error(s, cx);
        // Live E13: a bad count leaves the title black (the field is pink).
        let count_error = regen_error.as_deref().is_some_and(|e| e.starts_with(' '));
        let title_tip = regen_error.as_ref().map(|e| format!("{} did not regenerate properly: {e}", s.name));
        let valid = regen_error.is_none()
            && !mirror_pending(s)
            && !s.seeds.is_empty()
            && match kind {
                PatternDialogKind::Linear | PatternDialogKind::Circular | PatternDialogKind::Mirror => s.axis.is_some(),
                PatternDialogKind::PartPattern => s.mate.is_some(),
                PatternDialogKind::Replicate => s.mate.is_some() && !s.scope_refs.is_empty(),
            };
        // ✓ on once the dialog was changed, still red (live 63; the recorder's `ok`); an incomplete one says why.
        let ok_on = valid || (s.touched && !mirror_pending(s));
        let flip_focus = self.pattern_flip_focus.clone();
        let toggle = |id: &'static str, icon: &'static str, on: bool, cx: &mut Context<Self>, f: fn(&mut Self)| {
            let blue: Hsla = noshape_ui::role::accent_fill().into();
            let flip = ["pat-opp", "pat-opp2", "pat-opp3"].iter().position(|f| *f == id);
            // Live's runner names each flip by its tooltip, "Opposite direction" (the first drawn: asm-linear-pattern-opposite-ok).
            let el = div()
                .id(id)
                // Tabbed to from Instance count: a 2 px #1651b0 underline (live wf23 04 s9 / 05 s18), as Part Studio's flips.
                .when_some(flip, |d, n| d.track_focus(&flip_focus[n]))
                .flex_none()
                .map(|d| noshape_ui::field_button(d, 0.))
                .cursor_pointer()
                .when(on && !noshape_ui::floating(), |d| d.bg(noshape_ui::role::state_pressed()))
                .map(|d| noshape_ui::pane_flip(d, on))
                .when_some(flip, |d, n| noshape_ui::focus_ring(d, &flip_focus[n], noshape_ui::shadow_underline(blue)))
                // Live (dom/dialog-asm-*-pattern-*): 20 x 19 flip svgs in a 26 px cell.
                .child(crate::assets::icon(icon, 19., cx))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    f(this);
                    // Clicked, the flip keeps the keyboard (live asm-circular-pattern-flipped-ok s16: an osc-svg-icon).
                    if let Some(n) = flip {
                        this.ui.checkbox_focus = Some("");
                        window.focus(&this.pattern_flip_focus[n], cx);
                    }
                    this.update_pattern_preview(cx);
                    cx.notify();
                }));
            crate::ui_script::mark_first(el, || "button:Opposite direction".into())
        };
        let value_row = |label: &'static str, st: &Entity<crate::quantity_field::QuantityInput>, n: usize| crate::ui_script::mark(os::param_row_plain(label, st.clone()), move || field_mark(label, n));
        // A distance or angle of 0 (or less) is marked like a Part Studio's faulty field: pink, a red underline, no
        // hover (live parity-open-1120 ap1: os-invalid on Distance, the count stays plain).
        let length_row = |label: &'static str, st: &Entity<crate::quantity_field::QuantityInput>, n: usize, cx: &App| {
            let bad = st.read(cx).value().is_some_and(|v| v <= 0.0);
            let field = div().id(label).size_full().child(st.clone());
            let field = if bad { crate::quantity_field::invalid_field_tip(field.debug_selector(move || format!("pat-invalid {label}")), true, String::new()) } else { field };
            crate::ui_script::mark(os::param_row_plain(label, field), move || field_mark(label, n))
        };
        // A configured assembly: a field's right-click menu is one row, Configure (live 2209).
        let configurable = |this: &Self, id: &'static str, field: &Entity<crate::quantity_field::QuantityInput>, el: AnyElement, param: &'static str, cx: &mut Context<Self>| -> AnyElement {
            if this.cfg_input(cx).is_none() {
                return el;
            }
            let view = cx.entity();
            let input = field.read(cx).state().clone();
            let label = noshape_model::assembly::config::param_label(param);
            let held = input.clone();
            div()
                .id(id)
                .debug_selector(move || id.to_string())
                .child(el)
                .os_context_menu_over_field(Some(input), move |menu, _, cx| {
                    let v = view.clone();
                    v.update(cx, |this, _| this.ui.number_focus = Some((label, held.clone())));
                    menu.item(crate::os_menu::OsMenuItem::new("Configure").on_click(move |_, window, cx| {
                        v.update(cx, |this, cx| {
                            this.configure_pattern_field(param, cx);
                            // The keyboard goes to the page (live asm-pattern-field-configure: focus none).
                            this.ui.number_focus = None;
                            this.ui.keyboard_away = true;
                            window.focus(&this.focus, cx);
                        })
                    }))
                })
                .into_any_element()
        };
        // A linear pattern's second (n = 1) or third (n = 2) direction: Direction, Distance, Instance count with the
        // flip, Equal spacing, Centered (live 2204).
        let further = |this: &Self, s: &PatternSession, body: Div, n: usize, cx: &mut Context<Self>| -> Div {
            let (axis, distance, count, opposite, equal, centered) = if n == 1 { (&s.axis2, &s.distance2, &s.count2, s.opposite2, s.equal2, s.centered2) } else { (&s.axis3, &s.distance3, &s.count3, s.opposite3, s.equal3, s.centered3) };
            let flip: fn(&mut Self) = if n == 1 {
                |t| {
                    if let Some(p) = &mut t.pattern {
                        p.note_toggle();
                        p.opposite2 = !p.opposite2;
                    }
                }
            } else {
                |t| {
                    if let Some(p) = &mut t.pattern {
                        p.note_toggle();
                        p.opposite3 = !p.opposite3;
                    }
                }
            };
            let icon = if opposite { "flip-direction" } else { "flip-direction-opposite" };
            let ids: [&'static str; 4] = if n == 1 { ["pat-axis2", "pat-opp2", "pat-eq2", "pat-centered2"] } else { ["pat-axis3", "pat-opp3", "pat-eq3", "pat-centered3"] };
            // Tab from this direction's Instance count: the keyboard on its own flip (live wf23 05 s18).
            let count_row = div()
                .key_context("PatternCount")
                .on_action(cx.listener(move |this, _: &PatternCountTab, window, cx| {
                    this.ui.checkbox_focus = Some("");
                    window.focus(&this.pattern_flip_focus[n], cx);
                    cx.notify();
                }))
                .child(value_row("Instance count", count, n))
                .into_any_element();
            body.child(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(axis_box(this, ids[0], axis, "Direction", n, cx)))
                .child(div().h(noshape_ui::spaced(5.)))
                .child(if n == 1 { configurable(this, "pat-cfg-distance2", distance, length_row("Distance", distance, n, cx).into_any_element(), noshape_model::assembly::config::param::DISTANCE_2, cx) } else { length_row("Distance", distance, n, cx).into_any_element() })
                .child(noshape_ui::icon_beside(h_flex()).child(noshape_ui::beside_icon(div()).child(if n == 1 { configurable(this, "pat-cfg-count2", count, count_row, noshape_model::assembly::config::param::COUNT_2, cx) } else { count_row })).child(toggle(ids[1], icon, opposite, cx, flip)))
                .child(os::param_checkbox(ids[2], "Equal spacing", equal).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(p) = &mut this.pattern {
                        p.note_toggle();
                        let e = if n == 1 { &mut p.equal2 } else { &mut p.equal3 };
                        *e = !*e;
                    }
                    this.ui.checkbox_focus = Some("Equal spacing");
                    this.update_pattern_preview(cx);
                    cx.notify();
                })))
                .child(os::next_checkbox(ids[3], "Centered", centered).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(p) = &mut this.pattern {
                        p.note_toggle();
                        let c = if n == 1 { &mut p.centered2 } else { &mut p.centered3 };
                        *c = !*c;
                    }
                    this.ui.checkbox_focus = Some("Centered");
                    this.update_pattern_preview(cx);
                    cx.notify();
                })))
        };
        let mut body = v_flex().pb(noshape_ui::spaced(2.)).child(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(instances));
        let (opposite, equal, centered, second) = (s.opposite, s.equal, s.centered, s.second);
        match kind {
            PatternDialogKind::Linear | PatternDialogKind::Circular => {
                let circular = kind == PatternDialogKind::Circular;
                body = body.child(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(axis_box(self, "pat-axis", &s.axis, if circular { "Axis of pattern" } else { "Direction" }, 0, cx)));
                // Unflipped, Onshape shows the art of its *-opposite symbols
                // (live dark/dk-987), like the Part Studio dialogs.
                let flip = match (circular, opposite) {
                    (true, false) => "flip-circular-opposite",
                    (true, true) => "flip-circular",
                    (false, false) => "flip-direction-opposite",
                    (false, true) => "flip-direction",
                };
                let (pd, pc) = if circular { (noshape_model::assembly::config::param::ANGLE, "pat-cfg-angle") } else { (noshape_model::assembly::config::param::DISTANCE, "pat-cfg-distance") };
                // Tab from Instance count: the keyboard on the flip icon beside it (live asm-circular-pattern-angle-count).
                let count_row = div()
                    .key_context("PatternCount")
                    .on_action(cx.listener(|this, _: &PatternCountTab, window, cx| {
                        this.ui.checkbox_focus = Some("");
                        window.focus(&this.pattern_flip_focus[0], cx);
                        cx.notify();
                    }))
                    .child(value_row("Instance count", &s.count, 0))
                    .into_any_element();
                body = body
                    .child(div().h(noshape_ui::nudge(5.)))
                    .child(configurable(self, pc, &s.distance, length_row(if circular { "Angle" } else { "Distance" }, &s.distance, 0, cx).into_any_element(), pd, cx))
                    .child(noshape_ui::icon_beside(h_flex()).child(noshape_ui::beside_icon(div()).child(configurable(self, "pat-cfg-count", &s.count, count_row, noshape_model::assembly::config::param::COUNT, cx))).child(toggle("pat-opp", flip, opposite, cx, |this| {
                        if let Some(p) = &mut this.pattern {
                            p.note_toggle();
                        p.opposite = !p.opposite;
                        }
                    })))
                    .child(os::param_checkbox("pat-eq", "Equal spacing", equal).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(p) = &mut this.pattern {
                            p.note_toggle();
                            p.equal = !p.equal;
                        }
                        this.ui.checkbox_focus = Some("Equal spacing");
                        this.update_pattern_preview(cx);
                        cx.notify();
                    })))
                    .child(os::next_checkbox("pat-centered", "Centered", centered).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(p) = &mut this.pattern {
                            p.note_toggle();
                            p.centered = !p.centered;
                        }
                        this.ui.checkbox_focus = Some("Centered");
                        this.update_pattern_preview(cx);
                        cx.notify();
                    })));
                if !circular {
                    body = body.child(os::next_checkbox("pat-second", "Second direction", second).map(|d| crate::ui_script::mark(d, || "checkbox:Second direction".into())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(p) = &mut this.pattern {
                            p.note_toggle();
                            p.second = !p.second;
                            if p.second {
                                p.activate_new_direction(1);
                            }
                        }
                        // Its Direction box, made the active one, takes the keyboard (live asm-linear-pattern-two-directions-ok s16);
                        // else the checkbox keeps it (asm-linear-pattern-second-direction, nothing picked yet).
                        let took = this.pattern.as_ref().is_some_and(|p| p.active == Some(1));
                        this.ui.checkbox_focus = (!took).then_some("Second direction");
                        this.ui.keyboard_away &= !took;
                        this.update_capture(cx);
                        this.update_pattern_preview(cx);
                        cx.notify();
                    })));
                    if second {
                        body = further(self, s, body, 1, cx);
                        let third = s.third;
                        body = body.child(os::param_checkbox("pat-third", "Third direction", third).map(|d| crate::ui_script::mark(d, || "checkbox:Third direction".into())).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(p) = &mut this.pattern {
                                p.note_toggle();
                                p.third = !p.third;
                                if p.third {
                                    p.activate_new_direction(2);
                                }
                            }
                            // Its Direction box, made the active one, takes the keyboard (live asm-linear-pattern-two-directions-ok s16);
                            // else the checkbox keeps it (asm-linear-pattern-second-direction, nothing picked yet).
                            let took = this.pattern.as_ref().is_some_and(|p| p.active == Some(2));
                            this.ui.checkbox_focus = (!took).then_some("Third direction");
                            this.ui.keyboard_away &= !took;
                            this.update_capture(cx);
                            this.update_pattern_preview(cx);
                            cx.notify();
                        })));
                        if third {
                            body = further(self, s, body, 2, cx);
                        }
                    }
                }
            }
            PatternDialogKind::Mirror => {
                // Live (behaviours "skb (10-23 14:30)"): the reference
                // button opens the Mirror strategy dialog; red while a Derived
                // instance waits for Update, blue-bordered while it is open.
                let pending = mirror_pending(s);
                let open = s.strategy_open;
                body = body
                    .child(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(axis_box(self, "pat-axis", &s.axis, "Mirror plane", 0, cx)))
                    .child(
                        h_flex()
                            .id("mir-strategy")
                            .map(|d| crate::ui_script::mark(d, || "button:Mirror strategy…".into()))
                            .mx(noshape_ui::inset(3.))
                            .mt(noshape_ui::spaced(5.))
                            // Live dom/dialog-asm-mirror-filled: 27 px, 2 px padding,
                            // the 20 px mirror-button sprite, 14 px text 4 px after it.
                            .h(noshape_ui::md(27.))
                            .px(noshape_ui::spaced(2.))
                            .gap(noshape_ui::between(4.))
                            .border_1()
                            .border_color(if pending { noshape_ui::role::form_error() } else if open { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_subtle() })
                            .when(pending, |d| d.bg(noshape_ui::role::danger_soft()).text_color(noshape_ui::role::danger_text()))
                            .rounded(px(noshape_ui::t().radius.small))
                            .cursor_pointer()
                            .map(noshape_ui::pane_button)
                            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                            .tooltip(crate::ui::tooltip("Select how instances are mirrored."))
                            .child(crate::assets::icon("mirror", 20., cx))
                            .child(div().text_size(noshape_ui::text_step(14.)).child("Mirror strategy…"))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(p) = &mut this.pattern {
                                    p.strategy_open = !p.strategy_open;
                                }
                                cx.notify();
                            })),
                    );
            }
            PatternDialogKind::PartPattern | PatternDialogKind::Replicate => {
                let mate_rows: Vec<AnyElement> = s.mate.and_then(|m| self.assembly(cx).and_then(|a| a.mate(m).map(|x| x.name.clone()))).map(|n| vec![os::query_row("pat-mate-v", n).into_any_element()]).unwrap_or_default();
                // Live: once the target scope is set, a missing mate is this
                // field's error (its label's tooltip).
                let mate_tip = self.matched_mate_error(s, cx).map(SharedString::from);
                let mate_err = mate_tip.is_some();
                body = body.child(crate::ui_script::mark(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))), || "field:Mate to be matched".into()).child(os::query_field("pat-mate", "Mate to be matched", mate_tip, if mate_err { noshape_ui::Picking::Error } else { noshape_ui::Picking::No }, mate_rows)));
                if kind == PatternDialogKind::Replicate {
                    // Live ("qa5 assembly" 5, help: Replicate 6–7): the match
                    // scope, then "Parts to find match in" (red while empty).
                    use noshape_model::assembly::ReplicateScope;
                    let scope = self.replicate_scope(s, cx);
                    let options: &[ReplicateScope] = if self.replicate_on_edge(s, cx) { &ReplicateScope::EDGE } else { &ReplicateScope::FACE };
                    let items = options.iter().map(|o| (SharedString::from(o.label()), SharedString::from(o.label()))).collect();
                    self.replicate_select.update(cx, |sel, _| sel.set_items(items, scope.label()));
                    // Live: "Edge match scope" for an edge-based mate.
                    let scope_tip = if self.replicate_on_edge(s, cx) { "Edge match scope" } else { "Face match scope" };
                    body = body.child(div().id("rep-scope-field").pt(noshape_ui::spaced(6.)).tooltip(crate::ui::tooltip(scope_tip)).child(div().w(noshape_ui::row_width(194.)).h(noshape_ui::md(28.)).child(self.replicate_select.clone())));
                    let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
                    let parts_field = replicate_scope_field(scope);
                    let rows: Vec<AnyElement> = s
                        .scope_refs
                        .iter()
                        .enumerate()
                        .map(|(k, r)| {
                            let part = self.scope_entity_name(r, &names);
                            let label = match &r.entity {
                                None => part,
                                Some(Reference::Face(_)) => format!("Face of {part}"),
                                Some(Reference::Edge(_)) => format!("Edge of {part}"),
                                Some(_) => part,
                            };
                            // Live rp517-chip-x s11: its × takes the entity out, and the field has the keyboard.
                            let entity = r.clone();
                            chip(
                                SharedString::from(format!("rep-scope-{k}")),
                                label,
                                false,
                                (parts_field, k),
                                cx,
                                Box::new(move |this: &mut Self| {
                                    if let Some(p) = &mut this.pattern {
                                        p.scope_refs.retain(|x| *x != entity);
                                        p.active = Some(2);
                                    }
                                    this.ui.keyboard_away = false;
                                    this.ui.checkbox_focus = None;
                                }),
                            )
                        })
                        .collect();
                    let active = s.active == Some(2);
                    // Live (qa5 A19): empty, the field is red (label and border).
                    let scope_tip = s.scope_refs.is_empty().then(|| SharedString::from("A target scope must be selected."));
                    let picking = if s.scope_refs.is_empty() { noshape_ui::Picking::Error } else if active { noshape_ui::Picking::Active } else { noshape_ui::Picking::No };
                    body = body.child(crate::ui_script::mark(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))), move || format!("field:{parts_field}")).child(os::query_field("rep-parts", parts_field, scope_tip, picking, rows).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(p) = &mut this.pattern {
                            p.active = Some(2);
                        }
                        // The click brings the keyboard back to the field (live asm-replicate-parts-block-ok s5,
                        // rp133-delete-copy s11: from the scope box).
                        this.ui.keyboard_away = false;
                        this.ui.checkbox_focus = None;
                        this.update_capture(cx);
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }))));
                }
                // Live (qa5 pass 3, A14): no hint text in the dialog; an
                // incomplete pattern only greys the ✓ and reddens the fields.
            }
        }
        // The help ? 4 px from the dialog's bottom right (live
        // dom/dialog-asm-*): over the last row when that is a checkbox,
        // else under an os-help-button-row-spacer (22 px with our 2 px pb).
        let help_over_last = matches!(kind, PatternDialogKind::Circular) || (kind == PatternDialogKind::Linear && !s.second);
        // A press beside the fields takes the keyboard from the one that has it (live rp517-parts-pin s9).
        let beside = div().id("pat-beside").debug_selector(|| "pat-beside".into()).h(px(noshape_ui::line_row(20.))).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.ui.keyboard_away = true;
                cx.notify();
            }),
        );
        body = body.relative().when(!help_over_last || noshape_ui::floating(), |d| d.child(beside)).child(div().absolute().right(noshape_ui::inset(4.)).bottom(noshape_ui::last_room(4.)).child(crate::ui::help_mark("Assembly patterns", noshape_ui::role::icon_help())));
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            if this.pattern.take().is_some_and(|p| !p.cfg_pending.is_empty()) {
                // Its Configure goes with it, and the toast that said so (live asm-pattern-field-configure).
                this.ui.cfg_toast = None;
            }
            this.drop_visibility(cx);
            // Drop the preview.
            this.ui.eval_requested = true;
            this.update_capture(cx);
            this.refresh_scene(false, cx);
            cx.notify();
        };
        v_flex()
            .id("pattern-dialog")
            .map(|d| crate::ui_script::mark(d, || "dialog".into()))
            // Feature-dialog keys (qa4): Esc on a field cancels the dialog, also
            // an unedited one; Enter ✓; Tab walks the fields.
            .key_context("FeatureDialog")
            .on_action(cx.listener(|_, _: &crate::actions::DialogTab, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &crate::actions::DialogTabPrev, window, cx| window.focus_prev(cx)))
            .on_action(cx.listener(move |this, _: &crate::actions::Accept, _, cx| {
                if ok_on {
                    this.accept_pattern(cx);
                }
            }))
            .on_action(cx.listener(move |this, _: &crate::actions::Cancel, window, cx| {
                close(this, cx);
                window.focus(&this.focus, cx);
            }))
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::narrow_header()
                    .child(
                        div()
                            .id("pat-title")
                            .flex_1()
                            
                            
                            .text_color(if valid || count_error { noshape_ui::role::text_primary() } else { noshape_ui::role::danger_text() })
                            .truncate()
                            .child(crate::ui::user_text(s.name.clone()))
                            // Live: the name, or the regeneration error.
                            .map(|d| match title_tip {
                                Some(t) => d.tooltip(crate::ui::tooltip(t)),
                                None => d.tooltip(crate::ui::user_tooltip(s.name.clone())),
                            }),
                    )
                    .child(
                        div()
                            .id("pat-ok")
                            .map(|d| noshape_ui::accept_box(d, !ok_on, true))
                            .when(ok_on, |d| d.cursor_pointer())
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if ok_on {
                                    this.accept_pattern(cx);
                                }
                            })),
                    )
                    .child(
                        div()
                            .id("pat-cancel")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| close(this, cx))),
                    ),
            )
            .child(body)
            // Live: the Mirror strategy dialog lies over the feature dialog.
            .relative()
            .children(strategy)
            .into_any_element()
    }

    // ------------------------------------------------------------ snap mode

    pub(super) fn toggle_snap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Live keys-1118: only the toolbar button shows it (no message or banner), and a selection stays.
        if self.snap.take().is_none() {
            self.close_mate(window, cx);
            self.snap = Some(None);
        }
        self.infer = None;
        self.update_capture(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ typed manipulator values

    pub(super) fn open_manip_value(&mut self, d: &DragState, window: &mut Window, cx: &mut Context<Self>) {
        // Plane drags and manipulator moves have no single typed value.
        let Some(handle @ (ManipHandle::Axis(_) | ManipHandle::Ring(_))) = d.handle else { return };
        let units = self.units(cx);
        // A ring turned the negative way: the same angle about the other direction (live hm1224-asm-triaddrag s72).
        let (axis, value) = if matches!(handle, ManipHandle::Ring(_)) && d.value < 0.0 { (-d.plane_normal, -d.value) } else { (d.plane_normal, d.value) };
        let text = manip_text(handle, value, &units);
        // The drag goes on: its box follows, all selected.
        if let Some(mv) = &mut self.manip_value {
            (mv.axis, mv.value) = (axis, value);
            let input = mv.input.clone();
            // (A number typed while the handle is held stays in the box, the part following the pointer: live hm1224-asm-triad3.)
            let typed = input.read(cx).state().read(cx).value() != input.read(cx).text();
            if !typed && input.read(cx).text() != text {
                Self::fill_manip_box(&input, text, window, cx);
            }
            return;
        }
        use crate::quantity_field::{CommitVia, QuantityEvent, QuantityInput, QuantitySpec};
        // Live (behaviours "qa4 (10-23 a) (4)"): Onshape's canvas number box,
        // focused with the text selected; Enter / ↑ / ↓ move the part (from
        // where the drag started) and keep it open; a click on the canvas
        // discards the text.
        let spec = if matches!(handle, ManipHandle::Axis(_)) { QuantitySpec::quantity(Dim::LENGTH) } else { QuantitySpec::quantity(Dim::ANGLE).range(Some(0.0), Some(std::f64::consts::TAU)) };
        let input = cx.new(|cx| QuantityInput::new(text, spec.canvas(), units, window, cx));
        let sub = cx.subscribe_in(&input, window, |this: &mut Self, _, ev: &QuantityEvent, window, cx| {
            match ev {
                QuantityEvent::Committed(CommitVia::Enter | CommitVia::Step) => this.apply_manip_value(window, cx),
                // Esc: the text reverts to the last committed value and the
                // box blurs; it stays shown (live). With the handle still held the box goes.
                QuantityEvent::Escape => {
                    this.drop_dragged_box();
                    if let Some(mv) = &mut this.manip_value {
                        mv.left = true;
                    }
                    window.focus(&this.focus, cx);
                }
                _ => {}
            }
        });
        let state = input.read(cx).state().clone();
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.manip_value = Some(ManipValue { handle, axis, center: d.plane_point, ids: d.ids.clone(), start: d.start.clone(), value, explode: d.explode, left: false, input, _sub: sub });
        cx.notify();
    }

    fn fill_manip_box(input: &Entity<crate::quantity_field::QuantityInput>, text: String, window: &mut Window, cx: &mut Context<Self>) {
        input.update(cx, |i, cx| i.set_text(text, window, cx));
        let state = input.read(cx).state().clone();
        state.update(cx, |s, cx| s.select_all(window, cx));
    }

    /// The value box of the arrow or ring being dragged: there from the first move, focused, all selected (live
    /// hm1224-asm-triaddrag s8). A mate dialog keeps the keyboard, a fixed part has no box.
    pub(super) fn show_drag_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.mate.is_some() || self.ui.fixed_drag.is_some() {
            return;
        }
        let Some(d) = self.drag.take() else { return };
        if !d.explode && !d.no_box {
            self.open_manip_value(&d, window, cx);
        }
        self.drag = Some(d);
    }

    /// Esc while an arrow or ring is held: only its value box goes (live manip-feel-1118 m9). False when none is held
    /// or its box is gone already.
    pub(super) fn drop_dragged_box(&mut self) -> bool {
        let Some(d) = self.drag.as_mut().filter(|d| d.started && !d.explode && !d.no_box && matches!(d.handle, Some(ManipHandle::Axis(_) | ManipHandle::Ring(_)))) else { return false };
        d.no_box = true;
        self.manip_value = None;
        true
    }

    /// Where the drag of an arrow or a ring counts from: the last drag's start while its value box is open and the part is
    /// where the box says (live hm1224-asm-triaddrag s24: 5.4 mm, then 1.2 mm back reads 4.2 mm; -triad5: 55 deg, then
    /// back past the start reads 17.699 deg). An angle below zero turned against `axis`.
    pub(super) fn triad_drag_goes_on(&self, handle: ManipHandle, axis: DVec3, ids: &[InstanceId]) -> Option<(HashMap<InstanceId, Placement>, f64)> {
        let mv = self.manip_value.as_ref().filter(|mv| matches!(handle, ManipHandle::Axis(_) | ManipHandle::Ring(_)) && mv.handle == handle && mv.ids == ids && !mv.explode && !self.explode_edit)?;
        let there = Self::manip_targets_for(handle, mv.axis, mv.center, mv.value, &mv.start).iter().all(|(id, p)| {
            self.result.solved.placement(*id).is_some_and(|now| DVec3::from(now.translation).abs_diff_eq(DVec3::from(p.translation), 1e-9) && glam::DQuat::from_array(now.rotation).dot(glam::DQuat::from_array(p.rotation)).abs() > 1.0 - 1e-12)
        });
        there.then(|| (mv.start.clone(), if mv.axis.dot(axis) < 0.0 { -mv.value } else { mv.value }))
    }

    /// A click that changed nothing: the value box has the keyboard again, what was typed discarded. Not one left with Esc
    /// (live hm1224-asm-triad2 s32-s39).
    pub(super) fn refocus_manip_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mv) = self.manip_value.as_ref().filter(|mv| !mv.left) else { return };
        let (input, text) = (mv.input.clone(), manip_text(mv.handle, mv.value, &self.units(cx)));
        let state = input.read(cx).state().clone();
        state.update(cx, |s, cx| s.focus(window, cx));
        Self::fill_manip_box(&input, text, window, cx);
        cx.notify();
    }

    fn apply_manip_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The held handle says where the part goes: its value is back in the box (live hm1224-asm-triad3).
        if self.drag.is_some() {
            return self.refocus_manip_value(window, cx);
        }
        let Some(mv) = &self.manip_value else { return };
        // Invalid: the box is pink and nothing moves (live).
        let Some(v) = mv.input.read(cx).value() else { return };
        if mv.explode {
            // Edit the last explode step's distance / angle.
            let (handle, axis) = (mv.handle, mv.axis);
            if let Some(i) = self.explode {
                self.edit("Edit : Explode step", cx, |a| {
                    if let Some(step) = a.exploded_views.get_mut(i).and_then(|v| v.steps.last_mut()) {
                        match handle {
                            ManipHandle::Axis(_) => (step.translation, step.distance) = ((axis * v).into(), step.distance.map(|_| v)),
                            ManipHandle::Ring(_) => step.rotation_angle = v,
                            ManipHandle::Plane(_) | ManipHandle::Center => {}
                        }
                    }
                });
            }
        } else {
            let targets = Self::manip_targets_for(mv.handle, mv.axis, mv.center, v, &mv.start);
            let mut start: HashMap<InstanceId, Placement> = self.result.solved.placements.iter().cloned().collect();
            start.extend(mv.start.iter().map(|(k, p)| (*k, *p)));
            let solved = self.result.prepared.solve(&SolveOptions { targets, start: Some(start), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() });
            let name = self.assembly(cx).and_then(|a| mv.ids.first().and_then(|id| a.instance(*id)).map(|i| i.name.clone())).unwrap_or_default();
            let (handle, axis, input) = (mv.handle, mv.axis, mv.input.clone());
            let first = mv.ids.first().and_then(|id| mv.start.get(id).map(|p| (*id, *p)));
            self.apply_solved(solved, cx);
            self.edit(&format!("Move : {name}"), cx, |_| {});
            // Live (behaviours "skb (10-26) typed triad value"): the box then
            // shows how far the part went, selected: "23.457 mm" after typing
            // 23.456789 mm, "0 mm" when the mates block the direction.
            if let Some((id, p0)) = first
                && let Some(p) = self.result.solved.placement(id)
            {
                let went = match handle {
                    ManipHandle::Axis(_) => Some((DVec3::from(p.translation) - DVec3::from(p0.translation)).dot(axis)),
                    ManipHandle::Ring(_) => {
                        let d = glam::DQuat::from_array(p.rotation) * glam::DQuat::from_array(p0.rotation).inverse();
                        let d = if d.w < 0.0 { -d } else { d };
                        let turn = 2.0 * DVec3::new(d.x, d.y, d.z).dot(axis).atan2(d.w);
                        Some(if turn < -1e-9 { turn + std::f64::consts::TAU } else { turn.max(0.0) })
                    }
                    ManipHandle::Plane(_) | ManipHandle::Center => None,
                };
                if let Some(went) = went {
                    if let Some(mv) = &mut self.manip_value {
                        mv.value = went;
                    }
                    Self::fill_manip_box(&input, manip_text(handle, went, &self.units(cx)), window, cx);
                }
            }
        }
        // The box stays open, focused and selected (live).
        cx.notify();
    }

    /// The box's text during a triad arrow or ring drag: the dragged distance / angle.
    pub(super) fn manip_drag_text(&self, cx: &App) -> Option<String> {
        let d = self.drag.as_ref().filter(|d| d.started && !d.no_box && matches!(d.handle, Some(ManipHandle::Axis(_) | ManipHandle::Ring(_))))?;
        let value = if matches!(d.handle, Some(ManipHandle::Ring(_))) && !d.explode { d.value.abs() } else { d.value };
        Some(manip_text(d.handle?, value, &self.units(cx)))
    }

    pub(super) fn render_manip_value(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.manip_value.is_none()
            && let Some(text) = self.manip_drag_text(cx)
        {
            let d = self.drag.as_ref()?;
            let pos = self.manip_box_pos(d.handle?, d.plane_point, cx)?;
            return Some(
                div()
                    .absolute()
                    .left(px(pos.x as f32 + 8.))
                    .top(px(pos.y as f32 - noshape_ui::handle_half()))
                    .w(px(noshape_ui::handle_width()))
                    .h(px(noshape_ui::handle_half() * 2.))
                    .px(noshape_ui::field_side(3.))
                    .flex()
                    .items_center()
                    .justify_end()
                    .border_1()
                    .border_color(noshape_ui::role::accent_fill())
                    .when(noshape_ui::floating(), noshape_ui::handle_box)
                    .text_size(noshape_ui::text_step(13.33))
                    // Its text selected as live's (manip-feel-1118 m9: "3.8 mm" / "30 deg" highlighted mid-drag).
                    .child(div().bg(noshape_ui::role::accent_fill()).text_color(noshape_ui::on_accent(noshape_ui::role::surface_panel())).child(text))
                    .into_any_element(),
            );
        }
        // The box belongs to the triad (live assembly.md R6): it goes with it
        // (ASM-TRIAD-VALUE-STAYS: Esc / an empty click left it drawn).
        if self.manip_value.as_ref().is_some_and(|mv| !mv.explode) && self.triad.is_none() && self.manipulator(cx).is_none() {
            self.manip_value = None;
        }
        let mv = self.manip_value.as_ref()?;
        let pos = self.manip_box_pos(mv.handle, mv.center, cx)?;
        let input = mv.input.clone();
        // Live: a bare input, 75 x 26, no label, no buttons.
        Some(
            div()
                .id("manip-value")
                .occlude()
                .absolute()
                .left(px(pos.x as f32 + 8.))
                .top(px(pos.y as f32 - noshape_ui::handle_half()))
                .w(px(noshape_ui::handle_width()))
                .h(px(noshape_ui::handle_half() * 2.))
                .child(input.clone())
                // Tab commits and the focus stays in the box (live).
                .capture_key_down(cx.listener(move |_, e: &KeyDownEvent, window, cx| {
                    if e.keystroke.key == "tab" {
                        cx.stop_propagation();
                        // (The commit moves the part, as Enter does.)
                        input.update(cx, |q, cx| q.commit_now(window, cx));
                    }
                }))
                .into_any_element(),
        )
    }

    /// Live's "Mirror strategy" dialog (behaviours "skb (10-23 14:30)",
    /// dom/skb1430-mirror-strategy*.html): 781 px over the feature dialog,
    /// a table Instance | Source | Symmetry | Mirror action | Mirror
    /// reference | Placement type (columns 140 / 80 / 80 / 160 / 180 / 140,
    /// `#aaa` grid, header `#eaeaea`, read-only cells `#f5f5f5`, 33 px rows),
    /// then the status and Update.
    /// A "Derived mirror" node's Edit… (live2 audit-1119 m10): its dialog, rows from the node's strategy.
    pub(super) fn open_derived_mirror(&mut self, node: InstanceId, cx: &mut Context<Self>) {
        let Some(InstanceSource::DerivedMirror { assembly, derived, placement, .. }) = self.assembly(cx).and_then(|a| a.instance(node)).map(|i| i.source.clone()) else { return };
        let mut rows: HashMap<InstanceId, MirrorRow> = derived.iter().map(|id| (*id, MirrorRow { derived: true, created: true, ..Default::default() })).collect();
        for (id, p) in &placement {
            rows.entry(*id).or_default().placement = *p;
        }
        self.ui.derived_mirror = Some(DerivedMirrorDialog { node, source: assembly, rows, strategy_open: false });
        cx.notify();
    }

    /// ✓: the node's strategy as the dialog's rows (one edit, "Edit : Derived mirror").
    fn accept_derived_mirror(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.ui.derived_mirror.take() else { return };
        let Some((_, src)) = self.strategy_seeds_of(&d, cx) else { return };
        let derived: Vec<InstanceId> = d.rows.iter().filter(|(_, r)| r.derived).map(|(id, _)| *id).collect();
        let placement: Vec<(InstanceId, noshape_model::assembly::MirrorPlacement)> = d.rows.iter().filter(|(_, r)| r.placement != Default::default()).map(|(id, r)| (*id, r.placement)).collect();
        let mirrored_studios = noshape_ops::assembly::mirrored_studios(&self.doc.read(cx).session.doc, &src, &derived);
        let name = self.assembly(cx).and_then(|a| a.instance(d.node)).map(|i| i.name.clone()).unwrap_or_default();
        let (node, source) = (d.node, d.source);
        self.edit(&format!("Edit : {name}"), cx, move |a| {
            if let Some(n) = a.instance_mut(node) {
                n.source = InstanceSource::DerivedMirror { assembly: source, derived, placement, mirrored_studios };
            }
        });
        cx.notify();
    }

    fn strategy_seeds_of(&self, d: &DerivedMirrorDialog, cx: &App) -> Option<(Vec<InstanceId>, Assembly)> {
        let TabContent::Assembly(src) = &self.doc.read(cx).session.doc.tab(d.source)?.content else { return None };
        Some((src.instances.iter().filter(|i| matches!(i.source, InstanceSource::Part { .. })).map(|i| i.id).collect(), (**src).clone()))
    }

    /// The node's dialog (live2 m10): "Derived mirror", ✓ ✕, Assembly to mirror and Mirror strategy… (its table over
    /// the dialog, as the Mirror's).
    pub(super) fn render_derived_mirror_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ui.derived_mirror.as_ref()?;
        let doc = &self.doc.read(cx).session.doc;
        let source = doc.tab(d.source).map(|t| t.name.clone()).unwrap_or_default();
        let name = self.assembly(cx).and_then(|a| a.instance(d.node)).map(|i| i.name.clone()).unwrap_or_else(|| "Derived mirror".into());
        let (open, pending) = (d.strategy_open, d.rows.values().any(|r| r.derived && !r.created));
        let strategy = self.render_mirror_strategy(StrategyHost::Node, cx);
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.ui.derived_mirror = None;
            cx.notify();
        };
        Some(
            v_flex()
                .id("derived-mirror-dialog")
                .occlude()
                .key_context("FeatureDialog")
                .on_action(cx.listener(move |this, _: &crate::actions::Accept, _, cx| {
                    if !pending {
                        this.accept_derived_mirror(cx);
                    }
                }))
                .on_action(cx.listener(move |this, _: &crate::actions::Cancel, _, cx| close(this, cx)))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, 220.))
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).truncate().child(crate::ui::user_text(name)))
                        .child(
                            div()
                                .id("dm-ok")
                                .map(|d| noshape_ui::accept_box(d, pending, false))
                                .cursor_pointer()
                                .child(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)))
                                .debug_selector(|| "dm-ok".into())
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    if !pending {
                                        this.accept_derived_mirror(cx);
                                    }
                                })),
                        )
                        .child(div().id("dm-cancel").map(|d| noshape_ui::cancel_box(d, true)).cursor_pointer().child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| close(this, cx)))),
                )
                .child(
                    v_flex()
                        .py(noshape_ui::spaced(3.))
                        .px(noshape_ui::inset(3.))
                        .gap(noshape_ui::between(5.))
                        .child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Assembly to mirror"))
                        .child(h_flex().h(noshape_ui::md(27.)).px(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).border_1().border_color(noshape_ui::role::border_subtle()).rounded(px(noshape_ui::t().radius.small)).map(noshape_ui::choice_box).child(crate::assets::icon("tab-assembly", 16., cx)).child(div().text_size(noshape_ui::text_step(13.33)).truncate().child(source)))
                        .child(
                            h_flex()
                                .id("dm-strategy")
                                .debug_selector(|| "dm-strategy".into())
                                .h(noshape_ui::md(27.))
                                .px(noshape_ui::spaced(2.))
                                .gap(noshape_ui::between(4.))
                                .border_1()
                                .border_color(if pending { noshape_ui::role::form_error() } else if open { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_subtle() })
                                .when(pending, |d| d.bg(noshape_ui::role::danger_soft()).text_color(noshape_ui::role::danger_text()))
                                .rounded(px(noshape_ui::t().radius.small))
                                .cursor_pointer()
                                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                                .map(noshape_ui::pane_button)
                                .tooltip(crate::ui::tooltip("Select how instances are mirrored."))
                                .child(crate::assets::icon("mirror", 20., cx))
                                .child(div().text_size(noshape_ui::text_step(14.)).child("Mirror strategy…"))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    if let Some(d) = &mut this.ui.derived_mirror {
                                        d.strategy_open = !d.strategy_open;
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .relative()
                .children(strategy)
                .into_any_element(),
        )
    }

    /// One Mirror strategy row (live 65–67, m7): a subassembly's own parts indented under it, its chevron.
    fn strategy_row(&self, spec: StrategyRowSpec, cx: &mut Context<Self>) -> AnyElement {
        use noshape_model::assembly::MirrorPlacement;
        let StrategyRowSpec { key: k, name, studio, sub, row, indent, open, hover, set, toggle } = spec;
        let grid = strategy_line();
        let cell = |k: usize, readonly: bool| div().w(px(STRATEGY_WIDTHS[k])).h_full().flex_none().flex().items_center().px(noshape_ui::spaced(6.)).border_r_1().border_color(strategy_line()).when(readonly, |d| d.bg(noshape_ui::head_fill(noshape_ui::role::surface_quiet()))).when(!readonly, |d| d.bg(noshape_ui::role::surface_panel()));
        let view = cx.entity().downgrade();
        let action = os::select_field_flat(SharedString::from(format!("ms-act-{k}")), vec!["Transform".into(), "Derived".into()], Vec::new(), usize::MAX, usize::from(row.derived), {
            let (view, set) = (view.clone(), set.clone());
            move |i, _, cx| {
                if let Some(v) = view.upgrade() {
                    v.update(cx, |this, cx| {
                        set(this, &|r| {
                            r.derived = i == 1;
                            r.created = false;
                        });
                        cx.notify();
                    });
                }
            }
        });
        let reference: AnyElement = match (row.derived, row.created) {
            (true, false) => h_flex().gap(noshape_ui::between(4.)).child(crate::assets::icon("performance-info", 16., cx)).child("Create new instance").into_any_element(),
            (true, true) => h_flex().gap(noshape_ui::between(4.)).text_color(noshape_ui::role::accent_fill()).child(crate::assets::icon(if sub { "tab-assembly" } else { "tab-part-studio" }, 16., cx)).child(format!("{studio}-Mirrored")).into_any_element(),
            _ => div().into_any_element(),
        };
        let placement: AnyElement = if row.derived {
            div().h_full().flex().items_center().child(row.placement.label()).into_any_element()
        } else {
            os::select_field_flat(SharedString::from(format!("ms-pl-{k}")), MirrorPlacement::ALL.iter().map(|p| p.label().to_string()).collect(), Vec::new(), usize::MAX, MirrorPlacement::ALL.iter().position(|p| *p == row.placement).unwrap_or(0), move |i, _, cx| {
                if let Some(v) = view.upgrade() {
                    v.update(cx, |this, cx| {
                        set(this, &|r| r.placement = MirrorPlacement::ALL[i]);
                        cx.notify();
                    });
                }
            })
            .map(noshape_ui::cell_select)
            .into_any_element()
        };
        let chevron = open.map(|o| {
            div()
                .id(SharedString::from(format!("ms-chev-{k}")))
                .debug_selector(move || format!("ms-chev-{k}"))
                .cursor_pointer()
                .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(o, crate::assets::icon(if o { "chevron-down" } else { "chevron-right" }, 16., cx))))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(t) = &toggle {
                        t(this);
                    }
                    cx.notify();
                }))
        });
        h_flex()
            .id(SharedString::from(format!("ms-row-{k}")))
            .h(noshape_ui::ruled_row(35.))
            .border_b_1()
            .border_color(grid)
            .text_size(noshape_ui::text_step(13.33))
            // Live 66 / 67: the row's instance lights up in the graphics area while the pointer is on it.
            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                let Some(id) = hover else { return };
                let new = h.then_some(id);
                if this.ui.list_hover != new && (*h || this.ui.list_hover == Some(id)) {
                    this.ui.list_hover = new;
                    this.refresh_scene(false, cx);
                }
            }))
            .child(cell(0, true).justify_center().gap(noshape_ui::between(4.)).when(indent, |d| d.pl(noshape_ui::spaced(22.))).children(chevron).child(crate::assets::icon(if sub { "assembly" } else { "part" }, 20., cx)).child(div().truncate().child(name)))
            // Live: the source workspace ("Main").
            .child(cell(1, true).justify_center().gap(noshape_ui::between(4.)).child(crate::assets::icon("legend-workspace", 18., cx)).child(noshape_store::DEFAULT_BRANCH_NAME))
            // Live: the part's detected symmetry, "Symmetric" / "Non-symmetric" (behaviours "skb (10-23 15:30)" (2)).
            .child({
                let sym = row.symmetric.unwrap_or(true);
                cell(2, true)
                    .id(SharedString::from(format!("ms-sym-{k}")))
                    .justify_center()
                    .tooltip(crate::ui::tooltip(if sym { "Symmetric" } else { "Non-symmetric" }))
                    .child(crate::assets::icon(if sym { "mirror-symmetric" } else { "asymmetric" }, 20., cx))
            })
            // Live 66: the select fills its cell.
            .child(cell(3, false).px_0().child(div().size_full().child(noshape_ui::cell_select(action))))
            .child(cell(4, true).px(noshape_ui::field_side(6.)).child(reference))
            .child(cell(5, !row.derived).when(!row.derived, |d| d.bg(noshape_ui::sheet(noshape_ui::role::surface_panel())).px_0()).child(div().size_full().child(placement)))
            .into_any_element()
    }

    /// Whether `host`'s Mirror strategy table is open.
    fn strategy_open(&self, host: StrategyHost) -> bool {
        match host {
            StrategyHost::Pattern => self.pattern.as_ref().is_some_and(|p| p.kind == PatternDialogKind::Mirror && p.strategy_open),
            StrategyHost::Node => self.ui.derived_mirror.as_ref().is_some_and(|d| d.strategy_open),
        }
    }

    /// `host`'s table rows' instances and the assembly they are in: the Mirror's seeds, or the node's source's parts.
    fn strategy_seeds(&self, host: StrategyHost, cx: &App) -> Option<(Vec<InstanceId>, Assembly)> {
        match host {
            StrategyHost::Pattern => Some((self.pattern.as_ref()?.seeds.clone(), self.assembly(cx)?.clone())),
            StrategyHost::Node => self.strategy_seeds_of(self.ui.derived_mirror.as_ref()?, cx),
        }
    }

    fn strategy_rows(&self, host: StrategyHost) -> Option<&HashMap<InstanceId, MirrorRow>> {
        match host {
            StrategyHost::Pattern => self.pattern.as_ref().map(|p| &p.mirror_rows),
            StrategyHost::Node => self.ui.derived_mirror.as_ref().map(|d| &d.rows),
        }
    }

    fn strategy_rows_mut(&mut self, host: StrategyHost) -> Option<&mut HashMap<InstanceId, MirrorRow>> {
        match host {
            StrategyHost::Pattern => self.pattern.as_mut().map(|p| &mut p.mirror_rows),
            StrategyHost::Node => self.ui.derived_mirror.as_mut().map(|d| &mut d.rows),
        }
    }

    fn render_mirror_strategy(&mut self, host: StrategyHost, cx: &mut Context<Self>) -> Option<AnyElement> {
        // The Symmetry column: each listed part's mirror symmetry, detected
        // once (live: as soon as the instance is listed, no plane needed);
        // a new row's Mirror action follows it (Non-symmetric -> Derived).
        if let Some((seeds, asm)) = self.strategy_seeds(host, cx).filter(|_| self.strategy_open(host)) {
            let todo: Vec<InstanceId> = seeds.into_iter().filter(|id| self.strategy_rows(host).and_then(|r| r.get(id)).is_none_or(|r| r.symmetric.is_none())).collect();
            let found: Vec<(InstanceId, bool)> = match self.evaluator.try_lock().filter(|_| !todo.is_empty()) {
                Some(mut ev) => {
                    let doc = &self.doc.read(cx).session.doc;
                    todo.iter().filter_map(|id| ev.instance_symmetric(doc, &asm, *id).map(|s| (*id, s))).collect()
                }
                None => Vec::new(),
            };
            if let Some(rows) = self.strategy_rows_mut(host) {
                for (id, sym) in found {
                    let new = !rows.contains_key(&id);
                    let r = rows.entry(id).or_default();
                    r.symmetric = Some(sym);
                    if new && !sym {
                        r.derived = true;
                    }
                }
            }
        }
        if !self.strategy_open(host) {
            return None;
        }
        let (seeds, asm) = self.strategy_seeds(host, cx)?;
        let rows = self.strategy_rows(host)?.clone();
        let doc = &self.doc.read(cx).session.doc;
        let grid = strategy_line();
        const WIDTHS: [f32; 6] = STRATEGY_WIDTHS;
        // Live 65: a 34 px header and 35 px rows, the lines included.
        let header = h_flex().h(noshape_ui::md(34.)).bg(noshape_ui::table_head(noshape_ui::role::surface_band())).border_b_1().border_color(grid).children(
            ["Instance", "Source", "Symmetry", "Mirror action", "Mirror reference", "Placement type"]
                .iter()
                .enumerate()
                .map(|(k, t)| div().w(px(WIDTHS[k])).h_full().flex_none().flex().items_center().map(|d| if k < 3 { d.justify_center() } else { noshape_ui::column_title(d) }).border_r_1().border_color(strategy_line()).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold()).child(*t)),
        );
        let mut table = v_flex().border_l_1().border_color(strategy_line()).child(header);
        // The rows' data first (the document is borrowed), a subassembly's own parts under it when expanded (live m7).
        let tab_name = |tab: TabId| doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        let studio_of = |i: &noshape_model::assembly::Instance| match &i.source {
            InstanceSource::Part { studio: tab, .. } | InstanceSource::MirroredPart { studio: tab, .. } | InstanceSource::Assembly { assembly: tab, .. } => tab_name(*tab),
            _ => String::new(),
        };
        let mut specs = Vec::new();
        for id in &seeds {
            let Some(inst) = asm.instance(*id) else { continue };
            let seed = *id;
            let sub_tab = match inst.source {
                InstanceSource::Assembly { assembly, .. } if host == StrategyHost::Pattern => Some(assembly),
                _ => None,
            };
            let open = sub_tab.is_some() && self.pattern.as_ref().is_some_and(|p| p.mirror_expanded.contains(&seed));
            let set: SetRow = std::rc::Rc::new(move |this, f| {
                if let Some(rows) = this.strategy_rows_mut(host) {
                    f(rows.entry(seed).or_default());
                }
            });
            let toggle = sub_tab.map(|_| -> ToggleRow {
                std::rc::Rc::new(move |this| {
                    if let Some(p) = &mut this.pattern {
                        match p.mirror_expanded.iter().position(|x| *x == seed) {
                            Some(i) => _ = p.mirror_expanded.remove(i),
                            None => p.mirror_expanded.push(seed),
                        }
                    }
                })
            });
            specs.push(StrategyRowSpec { key: specs.len(), name: inst.name.clone(), studio: studio_of(inst), sub: sub_tab.is_some() || matches!(inst.source, InstanceSource::Assembly { .. }), row: rows.get(id).copied().unwrap_or_default(), indent: false, open: sub_tab.map(|_| open), hover: Some(seed), set, toggle });
            let Some(TabContent::Assembly(sub)) = sub_tab.filter(|_| open).and_then(|t| doc.tab(t)).map(|t| &t.content) else { continue };
            let children = self.pattern.as_ref().and_then(|p| p.mirror_children.get(&seed)).cloned().unwrap_or_default();
            for c in sub.instances.iter().filter(|i| matches!(i.source, InstanceSource::Part { .. })) {
                let cid = c.id;
                let set: SetRow = std::rc::Rc::new(move |this, f| {
                    if let Some(p) = &mut this.pattern {
                        f(p.mirror_children.entry(seed).or_default().entry(cid).or_default());
                    }
                });
                specs.push(StrategyRowSpec { key: specs.len(), name: c.name.clone(), studio: studio_of(c), sub: false, row: children.get(&cid).copied().unwrap_or_default(), indent: true, open: None, hover: None, set, toggle: None });
            }
        }
        for spec in specs {
            table = table.child(self.strategy_row(spec, cx));
        }
        let children_pending = self.pattern.as_ref().filter(|_| host == StrategyHost::Pattern).map_or(0, |p| p.mirror_children.values().flat_map(|m| m.values()).filter(|r| r.derived && !r.created).count());
        let pending = seeds.iter().filter(|id| rows.get(id).is_some_and(|r| r.derived && !r.created)).count() + children_pending;
        // Live: "1 instance needs to be created." (the plural form is
        // assumed: "2 instances need to be created.").
        let status: AnyElement = if pending > 0 {
            h_flex()
                .gap(noshape_ui::between(6.))
                .child(crate::assets::icon("performance-info", 16., cx))
                .child(if pending == 1 { "1 instance needs to be created.".to_string() } else { format!("{pending} instances need to be created.") })
                .into_any_element()
        } else {
            div().child("All instances are updated.").into_any_element()
        };
        Some(
            v_flex()
                .id("mirror-strategy")
                .occlude()
                .absolute()
                .top_0()
                .left_0()
                .w(noshape_ui::form_width(noshape_ui::text_width(781.) + px(noshape_ui::side_room(0.) * 2.), self.viewport.read(cx).size().x))
                // Solid: the feature dialog's ✓ / ✕ under it don't show through (live 65).
                .bg(Rgba { a: 1.0, ..noshape_ui::role::form_fill() })
                .map(noshape_ui::form_edge)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::form_header()
                        .child(noshape_ui::form_title(div()).child("Mirror strategy"))
                        .child(
                            div()
                                .id("ms-close")
                                // Live 65: a thin 11 px grey X, its centre 13 px in from the right.
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .map(|d| if noshape_ui::floating() { noshape_ui::cancel_box(d, false) } else { d.pr(noshape_ui::spaced(2.)) })
                                .child(noshape_ui::cancel_sign(crate::ui::glyph("panel-close", 22., noshape_ui::role::text_hint())))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    match host {
                                        StrategyHost::Pattern => {
                                            if let Some(p) = &mut this.pattern {
                                                p.strategy_open = false;
                                            }
                                        }
                                        StrategyHost::Node => {
                                            if let Some(d) = &mut this.ui.derived_mirror {
                                                d.strategy_open = false;
                                            }
                                        }
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .child(v_flex().map(|d| noshape_ui::pane_tables(d, 0.)).child(div().id("ms-table").when(noshape_ui::floating(), |d| d.overflow_x_scroll()).child(table)))
                .child(
                    h_flex()
                        .h(noshape_ui::xl(45.))
                        .px(px(noshape_ui::side_room(6.)))
                        .text_size(noshape_ui::text_step(13.33))
                        .child(div().ml(noshape_ui::text_inset()).flex_1().child(status))
                        .child(
                            div()
                                .id("ms-update")
                                .debug_selector(|| "ms-update".into())
                                .h(noshape_ui::item_height(34.))
                                .px(noshape_ui::spaced(12.))
                                .flex()
                                .items_center()
                                .rounded(noshape_ui::corner(4.))
                                .bg(noshape_ui::role::accent_fill())
                                .text_color(noshape_ui::on_accent(noshape_ui::role::surface_panel()))
                                .text_size(noshape_ui::text_step(14.))
                                .map(|d| noshape_ui::off_main(d, pending == 0, 0.42))
                                .when(pending > 0, |d| d.cursor_pointer())
                                .map(|d| noshape_ui::page_primary(d, pending > 0, None))
                                .child("Update")
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    // Live: Update makes (or reuses) each Derived part's "<Part Studio>-Mirrored" Part
                                    // Studio and each Derived subassembly's "<assembly>-Mirrored" assembly.
                                    let mut sources: Vec<TabId> = match (this.strategy_seeds(host, cx), this.strategy_rows(host)) {
                                        (Some((_, asm)), Some(rows)) => {
                                            let ids: Vec<InstanceId> = rows.iter().filter(|(_, r)| r.derived && !r.created).map(|(id, _)| *id).collect();
                                            noshape_ops::assembly::derived_seed_studios(&asm, &ids)
                                        }
                                        _ => Vec::new(),
                                    };
                                    // A subassembly's own Derived parts (live m7): their Part Studios' too.
                                    if let (Some(p), Some(asm)) = (this.pattern.as_ref().filter(|_| host == StrategyHost::Pattern), this.assembly(cx)) {
                                        let doc = &this.doc.read(cx).session.doc;
                                        for (seed, m) in &p.mirror_children {
                                            let Some(InstanceSource::Assembly { assembly, .. }) = asm.instance(*seed).map(|i| &i.source) else { continue };
                                            let Some(TabContent::Assembly(sub)) = doc.tab(*assembly).map(|t| &t.content) else { continue };
                                            let ids: Vec<InstanceId> = m.iter().filter(|(_, r)| r.derived && !r.created).map(|(id, _)| *id).collect();
                                            sources.extend(noshape_ops::assembly::derived_seed_studios(sub, &ids));
                                        }
                                    }
                                    let missing: Vec<TabId> = {
                                        let doc = &this.doc.read(cx).session.doc;
                                        sources.into_iter().filter(|s| doc.mirrored_tab(*s).is_none()).collect()
                                    };
                                    if !missing.is_empty() {
                                        this.doc.update(cx, |d, cx| {
                                            d.edit_document(noshape_ops::assembly::CREATE_MIRRORED_STUDIO, cx, |doc| {
                                                for s in &missing {
                                                    doc.ensure_mirrored_tab(*s);
                                                }
                                            })
                                        });
                                    }
                                    if let Some(rows) = this.strategy_rows_mut(host) {
                                        for r in rows.values_mut() {
                                            if r.derived {
                                                r.created = true;
                                            }
                                        }
                                    }
                                    if let Some(p) = this.pattern.as_mut().filter(|_| host == StrategyHost::Pattern) {
                                        for r in p.mirror_children.values_mut().flat_map(|m| m.values_mut()) {
                                            if r.derived {
                                                r.created = true;
                                            }
                                        }
                                    }
                                    if host == StrategyHost::Pattern {
                                        this.update_pattern_preview(cx);
                                    }
                                    cx.notify();
                                })),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Where the triad's value box sits: next to the dragged arrow's tip
    /// (the arrows are 1.6 triad sizes long), following the triad.
    fn manip_box_pos(&self, handle: ManipHandle, fallback: DVec3, cx: &App) -> Option<DVec2> {
        let tip = match (self.manipulator(cx), handle) {
            (Some(f), ManipHandle::Axis(k) | ManipHandle::Ring(k)) => f.origin + [f.x(), f.y(), f.z()][k] * self.manip_size(cx),
            (Some(f), _) => f.origin,
            (None, _) => fallback,
        };
        let vp = self.viewport.read(cx);
        let (pos, size) = (vp.project(tip)?, vp.page_size());
        Some(DVec2::new(pos.x.min(size.x - 90.0), pos.y.min(size.y - 30.0)))
    }

    /// Top banner for modes (snap, show mates, explode editing, placing).
    /// Editing an exploded view: the yellow "Editing Explode 1 [Done]"
    /// banner over a toolbar reduced to Undo / Redo (live 62).
    pub(super) fn explode_banner(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.explode_edit {
            return None;
        }
        let name = self.explode.and_then(|i| self.assembly(cx).and_then(|a| a.exploded_views.get(i).map(|v| v.name.clone()))).unwrap_or_default();
        Some(super::positions::yellow_banner(
            format!("Editing {name}"),
            // Done leaves explode mode (bundle `exitExplodeMode`): assembled again.
            cx.listener(|this, _: &ClickEvent, _, cx| {
                this.message = None;
                this.activate_explode(None, cx);
                cx.notify();
            }),
        ))
    }

    // ------------------------------------------------------------ rename helper

    fn start_rename(&mut self, target: RenameTarget, current: String, window: &mut Window, cx: &mut Context<Self>) {
        let st = cx.new(|cx| InputState::new(window, cx).default_value(current));
        st.update(cx, |s, cx| s.focus(window, cx));
        self.transient_sub = Some(cx.subscribe_in(&st, window, |this: &mut Self, _, ev: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                this.commit_rename(cx);
                window.focus(&this.focus, cx);
            }
        }));
        self.renaming = Some((target, st));
        cx.notify();
    }

    fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some((target, st)) = self.renaming.take() else { return };
        let name = st.read(cx).value().trim().to_string();
        if name.is_empty() {
            cx.notify();
            return;
        }
        match target {
            RenameTarget::Explode(i) => {
                self.edit(&format!("Rename : {name}"), cx, |a| {
                    if let Some(v) = a.exploded_views.get_mut(i) {
                        v.name = name;
                    }
                });
            }
            RenameTarget::ExplodeStep(i, k) => {
                self.edit(&format!("Rename : {name}"), cx, |a| {
                    if let Some(st) = a.exploded_views.get_mut(i).and_then(|v| v.steps.get_mut(k)) {
                        st.name = Some(name);
                    }
                });
            }
        }
        cx.notify();
    }

    fn rename_input(&self, target: RenameTarget, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (t, st) = self.renaming.as_ref()?;
        if *t != target {
            return None;
        }
        Some(
            h_flex()
                .flex_1()
                .gap(noshape_ui::room(3.5))
                .child(div().flex_1().child(Input::new(st).xsmall().map(noshape_ui::name_field)))
                .child(Button::new("rename-ok").icon(Icon::empty().path(icon_path("check"))).primary().xsmall().map(|b| noshape_ui::icon_square(b, 20., 20.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.commit_rename(cx))))
                .into_any_element(),
        )
    }

    // ------------------------------------------------------------ exploded views panel

    /// The docked 712 px Exploded views pane (bundle `explosionItemComponent`
    /// and the pane around it; live 181-strip-exploded-views, 62–64): with no
    /// view, [Add exploded view] over the zero state; else the tree of views
    /// (› expander, explode icon, name; the one in explode mode blue with a
    /// 5 px bar), their steps and the rollback bar, the "Build steps by
    /// dragging components" box (one view with at most one step) and the
    /// footer's [Add exploded view] + help. A click selects a row; a double
    /// click enters / leaves explode mode (a step: up to it, and edits it).
    pub(super) fn render_explode_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let views: Vec<ExplodedView> = self.assembly(cx).map(|a| a.exploded_views.clone()).unwrap_or_default();
        let blue = noshape_ui::role::accent_fill();
        let add_button = |id: &'static str, cx: &mut Context<Self>| {
            div()
                .id(id)
                .h(noshape_ui::md(26.))
                .px(noshape_ui::spaced(11.))
                .flex()
                .items_center()
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .text_size(noshape_ui::text_step(13.33))
                .text_color(noshape_ui::role::text_primary())
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                .map(noshape_ui::pane_button)
                .tooltip(crate::ui::tooltip("Add exploded view"))
                .child("Add exploded view")
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_exploded_view(cx)))
                .map(|d| crate::ui_script::mark(d, || "button:Add exploded view".into()))
        };
        let title = div().pt(noshape_ui::spaced(4.)).child(
            div()
                .h(noshape_ui::md(26.))
                .flex()
                .items_center()
                .justify_center()
                .border_b_1()
                .border_color(blue)
                .text_size(noshape_ui::text_step(13.33))
                .font_weight(noshape_ui::medium())
                .text_color(blue)
                .map(noshape_ui::tree_pane_name)
                .child("Exploded views"),
        );
        let mut pane = crate::ui::right_docked_resizable(v_flex().id("ex-pane").relative()).w_full().h_full().occlude().bg(noshape_ui::role::surface_panel()).text_color(noshape_ui::role::text_primary()).child(title);
        if views.is_empty() {
            // Zero state: the button, an illustration and the how-to.
            // Live 800: the button centred on a 33 px #eaeaea band (1 px #aaa
            // left and bottom) 2 px under the title, then the illustration.
            pane = pane.child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .child(h_flex().mt(noshape_ui::spaced(2.)).w_full().h(noshape_ui::md(34.)).justify_center().bg(noshape_ui::table_head(noshape_ui::role::surface_band())).border_l_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_control())).child(add_button("ex-add-top", cx)))
                    // Live assembly/800: the illustration is 148x149 px of ink at 1489,243.
                    .child(div().mt(px(noshape_ui::empty_top(92.))).child(crate::ui::empty_art("exploded-views-empty", crate::assets::icon("exploded-views-empty", 170., cx))))
                    .child(
                        noshape_ui::empty_text(
                            v_flex()
                                .mt(px(noshape_ui::empty_gap(9.)))
                                .w(noshape_ui::text_width(420.) + px(noshape_ui::side_room(8.)) * 2.)
                                .max_w_full()
                                .px(px(noshape_ui::side_room(8.)))
                                .items_center()
                                .text_size(noshape_ui::text_step(13.33))
                                .text_color(noshape_ui::role::text_secondary()),
                        )
                            .child(div().debug_selector(|| "empty-words".into()).text_center().child("Pull an assembly apart step by step to show how its parts fit together."))
                            .child(div().id("ex-learn").max_w_full().text_center().mt(noshape_ui::spaced(4.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_action()).underline().cursor_pointer().child("Learn more about exploded views.").on_click(|_, _, cx| noshape_app_core::help::open("Exploded views", cx))),
                    ),
            );
        } else {
            let mut tree = v_flex().id("ex-tree").flex_shrink_1().min_h_0().overflow_y_scroll().pt(noshape_ui::spaced(1.)).map(noshape_ui::pane_list);
            let sel = self.ui.explode_sel;
            for (i, v) in views.iter().enumerate() {
                let active = self.explode == Some(i);
                let open = active || self.ui.explode_open.contains(&i);
                let row_sel = sel == Some((i, None));
                let fails = v.steps.iter().any(|st| self.explode_step_error(st, cx).is_some());
                let name_el: AnyElement = match self.rename_input(RenameTarget::Explode(i), cx) {
                    Some(inp) => inp,
                    None => div().id(SharedString::from(format!("ex-name-{i}"))).when(fails, |d| d.tooltip(crate::ui::tooltip("One or more explode steps contains an error")))
                        .debug_selector(move || format!("ex-name-{i}{}", if fails && !active { " error" } else { "" })).flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.33)).text_color(if active { blue } else if fails { noshape_ui::role::form_error() } else { noshape_ui::role::text_primary() }).when(active, |d| d.font_weight(noshape_ui::medium())).child(crate::ui::user_text(v.name.clone())).into_any_element(),
                };
                let name = v.name.clone();
                tree = tree.child(
                    h_flex()
                        .id(SharedString::from(format!("ex-row-{i}")))
                        .debug_selector(move || format!("ex-row-{i}"))
                        .map(|d| crate::ui_script::mark(d, || format!("panel_row:{name}")))
                        .h(px(crate::ui::row_h()))
                        .border_l(noshape_ui::spaced(5.))
                        .border_color(if active && !noshape_ui::floating() { blue.into() } else { gpui_kit::transparent_black() })
                        // Live 819: the view in explode mode shows only blue text and the bar.
                        .when(if noshape_ui::floating() { row_sel || active } else { row_sel && !active }, |d| d.bg(noshape_ui::role::state_selected()))
                        .when(!row_sel && !active && self.menu_on(&MenuRow::Exploded(i)), |d| d.bg(noshape_ui::role::row_hover()))
                        .when(!row_sel && !active, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                        .map(noshape_ui::list_row)
                        .when(noshape_ui::floating(), |d| d.border_l(px(0.)).pl(noshape_ui::tree_side(0., 0)))
                        .child(
                            div()
                                .id(SharedString::from(format!("ex-exp-{i}")))
                                .w(noshape_ui::length::slot_sm())
                                .map(noshape_ui::tree_fold)
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 11., noshape_ui::role::text_primary()))))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if !this.ui.explode_open.remove(&i) {
                                        this.ui.explode_open.insert(i);
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(div().w(noshape_ui::spaced(23.)).flex_none().map(noshape_ui::tree_sign).mr(noshape_ui::tree_gap(0.)).opacity(noshape_ui::whole(0.8)).child(crate::assets::icon("explode", 17., cx)))
                        .child(name_el)
                        // Live2 asm-views.json rowClick: the row's name as its tooltip.
                        .tooltip(crate::ui::tooltip(name.clone()))
                        .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                            this.ui.explode_sel = Some((i, None));
                            if ev.click_count() >= 2 {
                                // Enter / leave explode mode for this view.
                                if this.explode == Some(i) {
                                    this.activate_explode(None, cx);
                                } else {
                                    this.activate_explode_and_fit(i, cx);
                                }
                            }
                            cx.notify();
                        }))
                        // Live 814, 1720: the view being edited: Collapse /
                        // Expand <view> | Rename | Show all explode lines | Hide
                        // all explode lines | ⊗ Delete; the others: Activate
                        // <view> (straight into editing) · Rename · Reset
                        // starting position | Duplicate | Delete.
                        .os_context_menu({
                            let view = cx.entity();
                            move |m, _, cx| {
                                view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Exploded(i), cx));
                                if !active {
                                    let (v0, v1, v2, v3, v4, n) = (view.clone(), view.clone(), view.clone(), view.clone(), view.clone(), name.clone());
                                    return m
                                        .item(crate::os_menu::OsMenuItem::new(format!("Activate {n}")).on_click(move |_, _, cx| {
                                            v0.update(cx, |this, cx| this.activate_explode_and_fit(i, cx))
                                        }))
                                        .item(crate::os_menu::OsMenuItem::new("Rename").on_click(move |_, window, cx| v1.update(cx, |this, cx| this.start_rename(RenameTarget::Explode(i), n.clone(), window, cx))))
                                        .item(crate::os_menu::OsMenuItem::new("Reset starting position").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.reset_explode_start(i, cx))))
                                        .separator()
                                        .item(crate::os_menu::OsMenuItem::new("Duplicate").on_click(move |_, _, cx| v3.update(cx, |this, cx| this.duplicate_exploded_view(i, cx))))
                                        .separator()
                                        .item(crate::os_menu::OsMenuItem::new("Delete").icon_name("remove-circle").on_click(move |_, _, cx| v4.update(cx, |this, cx| this.delete_exploded_view(i, cx))));
                                }
                                let (v0, v1, v2, v3, v4, n) = (view.clone(), view.clone(), view.clone(), view.clone(), view.clone(), name.clone());
                                let all_lines = move |v: Entity<AssemblyView>, on: bool| {
                                    move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                                        v.update(cx, |this, cx| {
                                            this.edit(if on { "Show all explode lines" } else { "Hide all explode lines" }, cx, |a| {
                                                if let Some(v) = a.exploded_views.get_mut(i) {
                                                    for st in &mut v.steps {
                                                        st.lines = on;
                                                    }
                                                }
                                            });
                                            this.reapply_display(cx);
                                        })
                                    }
                                };
                                m.item(crate::os_menu::OsMenuItem::new(format!("{} {}", if open { "Collapse" } else { "Expand" }, n)).on_click(move |_, _, cx| {
                                    v0.update(cx, |this, cx| {
                                        if !this.ui.explode_open.remove(&i) {
                                            this.ui.explode_open.insert(i);
                                        }
                                        cx.notify();
                                    })
                                }))
                                .item(crate::os_menu::OsMenuItem::new("Rename").on_click(move |_, window, cx| v1.update(cx, |this, cx| this.start_rename(RenameTarget::Explode(i), n.clone(), window, cx))))
                                .separator()
                                .item(crate::os_menu::OsMenuItem::new("Show all explode lines").on_click(all_lines(v3, true)))
                                .item(crate::os_menu::OsMenuItem::new("Hide all explode lines").on_click(all_lines(v4, false)))
                                .separator()
                                .item(crate::os_menu::OsMenuItem::new("Delete").icon_name("remove-circle").on_click(move |_, _, cx| v2.update(cx, |this, cx| this.delete_exploded_view(i, cx))))
                            }
                        }),
                );
                if !open {
                    continue;
                }
                // Steps, then the rollback bar after the steps in effect, on a
                // grey tree guide under the chevron (live 819).
                let mut steps = v_flex().relative();
                let n = v.steps.len();
                let upto = if active { self.explode_progress.map(|p| p.round() as usize).unwrap_or(n).min(n) } else { n };
                let bar = |id: SharedString, _: &mut Context<Self>| {
                    div()
                        .id(id)
                        .h(noshape_ui::md(26.))
                        // Live 801: a 7 px #b8b8b8 bar from 51 px in to 6 px
                        // short of the panel's right edge.
                        .pl(noshape_ui::list_room(51.))
                        .pr(noshape_ui::list_room(6.))
                        .flex()
                        .items_center()
                        .cursor_grab()
                        .tooltip(crate::ui::tooltip("Rollback bar"))
                        .child(noshape_ui::rollback_line(noshape_ui::role::rollback_line()))
                        .on_drag(ExplodeRollbackDrag { view: i, grab: Point::default() }, |d, grab, _, cx| cx.new(|_| ExplodeRollbackDrag { grab, ..d.clone() }))
                        .into_any_element()
                };
                for (k, st) in v.steps.iter().enumerate() {
                    if active && k == upto {
                        steps = steps.child(bar(SharedString::from(format!("ex-rb-{i}")), cx));
                    }
                    let rotation = st.rotation_axis.is_some();
                    let error = self.explode_step_error(st, cx);
                    let fails = error.is_some();
                    // The step whose dialog is open is selected too (live 805).
                    let step_sel = sel == Some((i, Some(k))) || self.step_edit.as_ref().is_some_and(|se| se.view == i && se.step == k);
                    let label: SharedString = st.display_name(k).into();
                    let rolled_back = active && k >= upto;
                    let accent = noshape_ui::role::accent_fill();
                    let ids = st.instances.clone();
                    let step_name = label.to_string();
                    let step_el: AnyElement = match self.rename_input(RenameTarget::ExplodeStep(i, k), cx) {
                        Some(inp) => inp,
                        // Live 821: rolled-back steps are italic grey.
                        None => div()
                            .id(SharedString::from(format!("ex-step-name-{i}-{k}")))
                            .when_some(error, |d, error| d.tooltip(crate::ui::tooltip(error)))
                            .debug_selector(move || format!("ex-step-name-{i}-{k}{}", if fails { " error" } else { "" }))
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(noshape_ui::text_step(13.33))
                            .when(fails, |d| d.text_color(noshape_ui::role::form_error()))
                            .when(rolled_back, |d| d.italic().text_color(noshape_ui::role::text_faint()))
                            .child(label.clone())
                            .into_any_element(),
                    };
                    let lit = ids.clone();
                    steps = steps.child(
                        h_flex()
                            .id(SharedString::from(format!("ex-step-{i}-{k}")))
                            .debug_selector(move || format!("ex-step-{i}-{k}"))
                            .map(|d| crate::ui_script::mark(d, || format!("feature:{label}")))
                            .h(px(crate::ui::row_h()))
                            .pl(noshape_ui::tree_side(5. + 20. + 15., 2))
                            .when(step_sel, |d| d.bg(noshape_ui::role::state_selected()))
                            .when(!step_sel && matches!(&self.ui.menu_row, Some(MenuRow::ExplodeStep(a, b, _)) if (*a, *b) == (i, k)), |d| d.bg(noshape_ui::role::row_hover()))
                            .when(!step_sel, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                            .map(noshape_ui::list_row)
                            .tooltip(crate::ui::tooltip(label.clone()))
                            .on_hover({
                                let ids = ids.clone();
                                cx.listener(move |this, h: &bool, _, cx| {
                                    let new = if *h { ids.clone() } else { Vec::new() };
                                    if this.ui.step_hover != new {
                                        this.ui.step_hover = new;
                                        this.refresh_scene(false, cx);
                                    }
                                })
                            })
                            .child(div().w(noshape_ui::spaced(23.)).flex_none().map(noshape_ui::tree_sign).mr(noshape_ui::tree_gap(0.)).child(crate::assets::icon(if rotation { "explode-step-rotation" } else { "explode-step-translation" }, 17., cx)))
                            .child(step_el)
                            // Live 812–813: a click selects the step (its
                            // instances get the triad); a double click edits it.
                            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                this.ui.explode_sel = Some((i, Some(k)));
                                this.selected = ids.clone();
                                if ev.click_count() >= 2 {
                                    if this.explode != Some(i) {
                                        this.explode_edit = true;
                                        this.activate_explode(Some(i), cx);
                                    }
                                    this.open_step_edit(k, false, window, cx);
                                }
                                this.refresh_scene(false, cx);
                                cx.notify();
                            }))
                            // Live 815: Edit… | Rename | ⊗ Delete.
                            .os_context_menu({
                                let (view, lit) = (cx.entity(), lit.clone());
                                move |m, _, cx| {
                                    view.update(cx, |v, cx| v.hold_menu_row(MenuRow::ExplodeStep(i, k, lit.clone()), cx));
                                    let (v1, v2, v3, n) = (view.clone(), view.clone(), view.clone(), step_name.clone());
                                    m.item(crate::os_menu::OsMenuItem::new("Edit…").on_click(move |_, window, cx| {
                                        v1.update(cx, |this, cx| {
                                            if this.explode != Some(i) {
                                                this.explode_edit = true;
                                                this.activate_explode(Some(i), cx);
                                            }
                                            this.open_step_edit(k, false, window, cx);
                                        })
                                    }))
                                    .item(crate::os_menu::OsMenuItem::new("Rename").on_click(move |_, window, cx| v2.update(cx, |this, cx| this.start_rename(RenameTarget::ExplodeStep(i, k), n.clone(), window, cx))))
                                    .separator()
                                    .item(crate::os_menu::OsMenuItem::new("Delete").icon_name("remove-circle").on_click(move |_, _, cx| {
                                        v3.update(cx, |this, cx| {
                                            if this.explode != Some(i) {
                                                this.activate_explode(Some(i), cx);
                                            }
                                            this.delete_explode_step(k, cx);
                                        })
                                    }))
                                }
                            })
                            .on_drag(ExplodeStepDrag { index: k, label }, |d, _, _, cx| cx.new(|_| d.clone()))
                            .map(|d| noshape_ui::drops_above::<ExplodeStepDrag, _>(d, format!("ex-step-{i}-{k}"), move |st| st.border_t_2().border_color(accent)))
                            .on_drop(cx.listener(move |this, d: &ExplodeStepDrag, _, cx| this.move_explode_step(d.index, k, cx)))

                    );
                }
                // The rollback bar only in explode mode (live 816: after Done
                // the view is plain).
                if active && upto >= n {
                    steps = steps.child(bar(SharedString::from(format!("ex-rb-{i}")), cx));
                }
                // Dragging the rollback bar (live 820): the drop slot is the
                // row boundary nearest the cursor, shown as a 2 px blue line
                // with a ring at its left; dropping there plays the steps above.
                let rows = n + usize::from(active);
                let bar_row = upto;
                let steps_above = move |b: usize| if active && bar_row < b { b - 1 } else { b };
                if let Some((_, b)) = self.ui.explode_rb_drop.filter(|(v, _)| *v == i) {
                    let y = b as f32 * crate::ui::row_h() - 1.;
                    steps = steps.child(
                        noshape_ui::drop_line(false, -y - 1., || div().absolute().top(px(y)).h(noshape_ui::strong_line()).bg(blue).child(div().absolute().left(noshape_ui::spaced(-4.)).top(noshape_ui::spaced(-4.)).size(noshape_ui::length::glyph_xs()).rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(blue).bg(noshape_ui::role::surface_drop()))),
                    );
                }
                let steps = steps
                    .on_drag_move::<ExplodeRollbackDrag>(cx.listener(move |this, e: &DragMoveEvent<ExplodeRollbackDrag>, _, cx| {
                        if e.drag(cx).view != i {
                            return;
                        }
                        let inside = e.bounds.contains(&e.event.position);
                        let slot = inside.then(|| (((e.event.position.y - e.bounds.top()) / px(crate::ui::row_h())).round().max(0.) as usize).min(rows));
                        let new = slot.map(|b| (i, b));
                        if this.ui.explode_rb_drop != new {
                            this.ui.explode_rb_drop = new;
                            cx.notify();
                        }
                    }))
                    .on_drop(cx.listener(move |this, d: &ExplodeRollbackDrag, _, cx| {
                        let slot = this.ui.explode_rb_drop.take();
                        if d.view != i {
                            return;
                        }
                        if let Some((_, b)) = slot {
                            if this.explode != Some(i) {
                                this.activate_explode(Some(i), cx);
                            }
                            this.set_explode_progress(steps_above(b) as f64, cx);
                        }
                        cx.notify();
                    }));
                // Live 801: a 1 px #d7d7d7 guide at x 16 down the view's rows
                // (also with no steps yet), ending in a 9 px tick.
                let has_rows = n > 0 || (active && upto >= n);
                tree = tree.child(steps.when(has_rows, |d| {
                    d.child(noshape_ui::list_guide(div().absolute().left(noshape_ui::spaced(16.)).top_0().bottom_0().w(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())))
                        .child(noshape_ui::list_guide(div().absolute().left(noshape_ui::spaced(12.)).bottom_0().w(noshape_ui::spaced(9.)).h(noshape_ui::hairline()).bg(noshape_ui::role::border_subtle())))
                }));
            }
            pane = pane.child(tree);
            // The how-to box: one view, gone after its first step (live 805).
            if views.len() == 1 && views[0].steps.is_empty() {
                pane = pane.child(
                    // Live 801: 20 px in, 5 px from the right, 9 px under the tree; the
                    // info tokens #def1fb / #b2ddf6; the text on one line.
                    div().ml(px(noshape_ui::side_room(20.))).mr(px(noshape_ui::side_room(5.))).mt(noshape_ui::spaced(9.)).mb(noshape_ui::spaced(14.)).pt(noshape_ui::spaced(15.)).px(noshape_ui::spaced(15.)).pb(px(noshape_ui::padded_side(31., 15.))).rounded(noshape_ui::corner(4.)).border_1().border_color(noshape_ui::role::accent_outline()).bg(noshape_ui::role::accent_soft()).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_action()).child(
                        v_flex()
                            .child(div().font_weight(noshape_ui::bold()).child("Build steps by dragging components"))
                            // Live 801: the body line at 12 px (one line in the panel).
                            .child(div().text_size(noshape_ui::text_step(12.)).child("Select parts in the view or in the list, then move or turn them with the triad.")),
                    ),
                );
            }
            // The list and the box sit at the top (live 63); the footer stays at the bottom.
            pane = pane.child(div().flex_1());
        }
        // Footer: [Add exploded view] (when views exist) and help.
        pane.child(
            h_flex()
                .h(noshape_ui::lg(40.))
                .flex_none()
                .border_t_1()
                .border_color(noshape_ui::role::border_subtle())
                .bg(noshape_ui::role::surface_quiet())
                .map(noshape_ui::page_foot)
                .child(div().flex_1())
                .when(!views.is_empty(), |d| d.child(add_button("ex-add", cx)))
                .child(h_flex().flex_1().justify_end().pr(px(noshape_ui::side_room(14.))).child(super::props::help_dot("Exploded views"))),
        )
        .into_any_element()
    }

    // ------------------------------------------------------------ configuration / replace

    /// The configuration inputs of what an instance is made from, and the values it has (none set: the default's).
    pub(super) fn source_configuration(&self, source: &InstanceSource, cx: &App) -> (Vec<noshape_model::configuration::ConfigInput>, ConfigValues) {
        use noshape_model::assembly::eval::ExternalStudios as _;
        let inputs = |doc: &Document, tab: TabId| match doc.tab(tab).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => ps.configuration.inputs.clone(),
            Some(TabContent::Assembly(a)) => a.configuration.inputs.clone(),
            _ => Vec::new(),
        };
        let own = &self.doc.read(cx).session.doc;
        match source {
            InstanceSource::Part { studio, config, .. } | InstanceSource::PartStudio { studio, config } | InstanceSource::MirroredPart { studio, config, .. } | InstanceSource::Sketch { studio, config, .. } => (inputs(own, *studio), config.clone()),
            InstanceSource::Assembly { assembly, config } => (inputs(own, *assembly), config.clone()),
            InstanceSource::External { key, config, .. } => (AppExternal.studio(key).map(|(d, t)| inputs(&d, t)).unwrap_or_default(), config.clone()),
            InstanceSource::Standard { .. } | InstanceSource::DerivedMirror { .. } => Default::default(),
        }
    }

    /// An instance's configuration inputs with their values, those at their default too, in their own order
    /// (live hm1227-asm-config-tip).
    pub(super) fn instance_configuration_shown(&self, id: InstanceId, cx: &App) -> Vec<crate::assembly_flyout::FlyRow> {
        use crate::assembly_flyout::FlyRow;
        let Some(inst) = self.assembly(cx).and_then(|a| a.instance(id)) else { return Vec::new() };
        let (inputs, values) = self.source_configuration(&inst.source, cx);
        let configuration = noshape_model::configuration::Configuration { inputs, configured: Vec::new() };
        let (shown, effective) = configuration.visibility(&values);
        let row = |inp: &noshape_model::configuration::ConfigInput| {
            let value = effective.0.get(&inp.id).cloned().unwrap_or_default();
            match &inp.kind {
                ConfigInputKind::Checkbox { .. } => FlyRow::Check(inp.name.clone(), value == "true"),
                ConfigInputKind::List { options, .. } => FlyRow::Value(inp.name.clone(), options.iter().find(|o| o.id == value).map(|o| o.name.clone()).unwrap_or_default()),
                ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. } => FlyRow::Value(inp.name.clone(), value),
            }
        };
        configuration.inputs.iter().zip(&shown).filter(|(_, v)| v.visible).map(|(inp, _)| row(inp)).collect()
    }

    pub(super) fn open_config(&mut self, top: InstanceId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_config_dialog(top, false, window, cx);
    }

    /// "Edit…" of a whole Part Studio's instance (live hm1227-asm-rigid-edit3): what of it comes in, and its configuration.
    pub(super) fn open_edit_part_studio(&mut self, top: InstanceId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_config_dialog(top, true, window, cx);
    }

    fn open_config_dialog(&mut self, top: InstanceId, whole_studio: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(inst) = self.assembly(cx).and_then(|a| a.instance(top).cloned()) else { return };
        if matches!(inst.source, InstanceSource::Standard { .. }) {
            self.edit_standard_instance(top, cx);
            return;
        }
        if self.own_standard_content(&inst).is_some() {
            self.edit_own_standard(top, cx);
            return;
        }
        let (inputs, values) = self.source_configuration(&inst.source, cx);
        let other = inst.source.external_key().and_then(|key| {
            let r = crate::derived::ExternalRef::parse(key)?;
            let tab = crate::derived::external_tab(key)?;
            let info = crate::derived::external_doc_info(&r.path).ok()?;
            let version = info.versions.iter().find(|v| v.microversion == r.microversion && v.label != "Current state").map_or_else(|| "Main".into(), |v| v.label.clone());
            let configured = OtherConfigured { slot: slot_of(key), tab: tab.id, name: tab.name, inputs: inputs.clone() };
            Some(ConfiguredElsewhere { configured, document: info.name, version, parts: Vec::new(), sketches: Vec::new() })
        });
        if inputs.is_empty() && !whole_studio {
            self.message = Some((false, format!("{} is not configured.", inst.name)));
            cx.notify();
            return;
        }
        let mut texts = Vec::new();
        for inp in &inputs {
            let default = match &inp.kind {
                ConfigInputKind::Variable { default, .. } => Some(default.text.clone()),
                ConfigInputKind::Text { default } => Some(default.clone()),
                _ => None,
            };
            if let Some(d) = default {
                let cur = values.0.get(&inp.id).cloned().unwrap_or(d);
                texts.push((inp.id.clone(), cx.new(|cx| InputState::new(window, cx).default_value(cur))));
            }
        }
        let select_focus: HashMap<String, FocusHandle> = inputs.iter().filter(|i| matches!(i.kind, ConfigInputKind::List { .. })).map(|i| (i.id.clone(), cx.focus_handle().tab_stop(true))).collect();
        // Live: a value is committed with the workspace unit ("25" → "25 mm")
        // when the field loses focus or on Enter, and makes Generate active.
        let mut subs = Vec::new();
        for (id, st) in &texts {
            let id = id.clone();
            subs.push(cx.subscribe_in(st, window, move |this: &mut Self, _, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    if let Some(s) = &mut this.config_panel {
                        s.generate = true;
                    }
                    cx.notify();
                }
                InputEvent::Blur | InputEvent::PressEnter { .. } => {
                    this.commit_config_text(&id, window, cx);
                    this.preview_part_studio(cx);
                }
                InputEvent::Focus => {}
            }));
        }
        if let (Some(_), Some(key)) = (&other, inst.source.external_key()) {
            self.load_changing_parts(top, key.to_string(), values.clone(), cx);
        }
        self.config_panel = Some(ConfigSession { instance: top, inputs, values, other, contents: whole_studio.then_some(inst.contents), texts, generate: false, collapsed: false, focus: cx.focus_handle(), _subs: subs, select_focus, help_focus: cx.focus_handle().tab_stop(true) });
        cx.notify();
    }

    /// Lists what another document's Part Studio has in `config`, under the open Change configuration's inputs.
    fn load_changing_parts(&mut self, top: InstanceId, key: String, config: ConfigValues, cx: &mut Context<Self>) {
        let evaluator = self.evaluator.clone();
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_spawn(async move {
                    let (_, r) = evaluator.lock().external_studio(&key, &config)?;
                    let parts = r.display.bodies.iter().filter(|b| matches!(b.kind, BodyKind::Solid | BodyKind::Surface) && !b.hidden).map(|b| (b.name.clone(), b.kind == BodyKind::Surface)).collect();
                    let sketches = r.context.sketches.iter().filter(|s| s.sketch.entities().any(|e| !e.construction)).map(|s| s.name.clone()).collect();
                    Some((parts, sketches))
                })
                .await;
            let Some((parts, sketches)) = read else { return };
            let _ = this.update(cx, |this: &mut Self, cx| {
                let Some(o) = this.config_panel.as_mut().filter(|s| s.instance == top).and_then(|s| s.other.as_mut()) else { return };
                (o.parts, o.sketches) = (parts, sketches);
                cx.notify();
            });
        })
        .detach();
    }

    /// Tab / Shift+Tab in the Change configuration dialog (as in feature
    /// dialogs, live psb 10-19 h): the next control in paint order; past
    /// either end the focus leaves the dialog.
    fn config_tab(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(focus) = self.config_panel.as_ref().map(|s| s.focus.clone()) else { return };
        if forward {
            window.focus_next(cx);
        } else {
            window.focus_prev(cx);
        }
        if !focus.contains_focused(window, cx) {
            if forward {
                window.dispatch_action(Box::new(crate::actions::FocusNavbar), cx);
            } else {
                window.focus(&self.focus, cx);
            }
        }
    }

    /// The text a variable input commits: a length or angle takes the
    /// workspace unit, numbers and text stay as typed.
    pub(super) fn config_commit_text(&self, id: &str, text: &str, cx: &App) -> String {
        use noshape_model::configuration::VariableKind;
        let Some(s) = &self.config_panel else { return text.to_string() };
        let dim = match s.inputs.iter().find(|i| i.id == id).map(|i| &i.kind) {
            Some(ConfigInputKind::Variable { kind: VariableKind::Length, .. }) => Dim::LENGTH,
            Some(ConfigInputKind::Variable { kind: VariableKind::Angle, .. }) => Dim::ANGLE,
            Some(ConfigInputKind::Variable { kind: VariableKind::Integer | VariableKind::Real, .. }) => Dim::UNITLESS,
            _ => return text.to_string(),
        };
        noshape_model::quantity_text::commit_text(text, dim, &self.units(cx), &EmptyScope)
    }

    fn commit_config_text(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(st) = self.config_panel.as_ref().and_then(|s| s.texts.iter().find(|(k, _)| k == id)).map(|(_, st)| st.clone()) else { return };
        let text = st.read(cx).value().to_string();
        let next = self.config_commit_text(id, &text, cx);
        if next != text {
            st.update(cx, |st, cx| st.set_value(next, window, cx));
        }
    }

    /// The open Edit Part Studio instance shows its result in the assembly (live hm1227-asm-rigid-edit4).
    pub(super) fn preview_part_studio(&mut self, cx: &mut Context<Self>) {
        self.ui.eval_requested |= self.config_panel.as_ref().is_some_and(|s| s.contents.is_some());
        cx.notify();
    }

    /// `asm` as the open Edit Part Studio instance leaves it; false when that changes nothing.
    pub(super) fn with_part_studio_edit(&self, asm: &mut Assembly, cx: &App) -> bool {
        let Some((s, contents)) = self.config_panel.as_ref().and_then(|s| Some((s, s.contents?))) else { return false };
        let Some(inst) = asm.instance(s.instance) else { return false };
        let configuration = noshape_model::configuration::Configuration { inputs: s.inputs.clone(), configured: Vec::new() };
        let (before, values) = (self.source_configuration(&inst.source, cx).1, self.config_panel_values(cx));
        let config = (configuration.visibility(&before).1 != configuration.visibility(&values).1).then_some(values);
        noshape_ops::assembly::edit_part_studio_instance(asm, s.instance, contents, config)
    }

    pub(super) fn apply_config(&mut self, cx: &mut Context<Self>) {
        if self.config_panel.as_ref().is_some_and(|s| s.contents.is_some()) {
            let edited = self.edited_part_studio(cx);
            self.config_panel = None;
            if let Some(edited) = edited {
                self.edit(noshape_ops::assembly::EDIT_PART_STUDIO_DESCRIPTION, cx, |a| *a = edited);
            }
            cx.notify();
            return;
        }
        let values = self.config_panel_values(cx);
        let Some(s) = self.config_panel.take() else { return };
        let name = self.assembly(cx).and_then(|a| a.instance(s.instance).map(|i| i.name.clone())).unwrap_or_default();
        let id = s.instance;
        self.edit(&noshape_ops::assembly::change_configuration_description(&name), cx, |a| {
            a.set_instance_config(id, values);
        });
        // Nothing stays selected, changed or not (live cfg29-asm-change-configuration, hm1227-asm-chgcfg-keep).
        self.clear_selection();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The assembly with the open Edit Part Studio instance's changes, if it makes any.
    fn edited_part_studio(&self, cx: &App) -> Option<Assembly> {
        let mut asm = self.assembly(cx)?.clone();
        self.with_part_studio_edit(&mut asm, cx).then_some(asm)
    }

    /// ✕ and Esc of Change configuration and of Edit Part Studio instance, whose changes Restore brings back (live
    /// hm1227-asm-rigid-edit3).
    pub(super) fn cancel_config(&mut self, cx: &mut Context<Self>) {
        let edited = self.edited_part_studio(cx);
        let Some(s) = self.config_panel.take() else { return };
        self.ui.eval_requested |= s.contents.is_some();
        if edited.is_some() {
            self.offer_restore(edited.map(|assembly| CancelledEdit { message: "Assembly instance editing has been cancelled.", step: noshape_ops::assembly::EDIT_PART_STUDIO_DESCRIPTION, assembly }), cx);
        }
        cx.notify();
    }

    /// An instance's configuration, as an Onshape feature dialog (qa5 C7;
    /// the Insert dialog's configuration rows): 220 px, the instance name ✓ ✕,
    /// a labelled select per list input, a checkbox per checkbox, a value
    /// row per variable; ✓ applies.
    /// The Change configuration dialog as live's recorder reads it (asm-menu-change-configuration): the document,
    /// the studio, each shown input's name and value, then the parts and sketches.
    pub(super) fn config_panel_text(&self, cx: &App) -> Option<Vec<String>> {
        let s = self.config_panel.as_ref()?;
        let entry = self.config_studio(s, cx);
        let mut text = match &s.other {
            Some(o) => vec![o.document.clone(), o.version.clone(), o.configured.name.clone()],
            None => vec![self.doc.read(cx).name(), entry.map(|e| e.name).unwrap_or_default()],
        };
        let (shown, effective) = noshape_model::configuration::Configuration { inputs: s.inputs.clone(), configured: Vec::new() }.visibility(&s.values);
        for (inp, vis) in s.inputs.iter().zip(&shown).filter(|(_, v)| v.visible) {
            text.push(inp.name.clone());
            match &inp.kind {
                ConfigInputKind::List { options, .. } => {
                    let cur = effective.0.get(&inp.id).cloned().unwrap_or_default();
                    let opts: Vec<_> = options.iter().filter(|o| vis.options.contains(&o.id)).collect();
                    text.push(opts.iter().find(|o| o.id == cur).or(opts.first()).map(|o| o.name.clone()).unwrap_or_default());
                }
                ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. } => {
                    if let Some((_, st)) = s.texts.iter().find(|(k, _)| *k == inp.id) {
                        text.push(st.read(cx).value().to_string());
                    }
                }
                _ => {}
            }
        }
        text.extend(self.config_panel_rows(s, cx).into_iter().map(|r| r.name));
        Some(text)
    }

    /// The Change configuration dialog's list with the keyboard, as live's recorder reads it: a value picked in it leaves
    /// it there (live cfg29-asm-change-configuration s34).
    pub fn config_list_focus(&self, window: &Window) -> Option<serde_json::Value> {
        let s = self.config_panel.as_ref()?;
        let input = s.inputs.iter().find(|i| s.select_focus.get(&i.id).is_some_and(|f| f.is_focused(window)))?;
        Some(serde_json::json!({ "kind": "field", "tag": "input", "label": input.name, "text": "", "selection": [0, 0], "all": false }))
    }

    /// The Part Studio or assembly of this document the open dialog's instance is made from.
    fn config_studio(&self, s: &ConfigSession, cx: &App) -> Option<CatalogStudio> {
        let studio = self.assembly(cx).and_then(|a| a.instance(s.instance)).and_then(|i| match &i.source {
            InstanceSource::Part { studio, .. } | InstanceSource::PartStudio { studio, .. } | InstanceSource::MirroredPart { studio, .. } | InstanceSource::Sketch { studio, .. } => Some(*studio),
            InstanceSource::Assembly { assembly, .. } => Some(*assembly),
            _ => None,
        })?;
        self.catalog.studios.iter().find(|c| c.tab == studio).cloned()
    }

    /// The parts, surfaces and sketches listed under the inputs: in Edit Part Studio instance only the kinds whose
    /// button is on, all of them with every button off (live hm1227-asm-rigid-edit3 off-Parts).
    fn config_panel_rows(&self, s: &ConfigSession, cx: &App) -> Vec<ConfigRow> {
        let sketch = |name: &String| ConfigRow { name: name.clone(), kind: "sketch", of: None };
        let mut rows: Vec<ConfigRow> = match &s.other {
            Some(o) => {
                let part = |(name, surface): &(String, bool)| ConfigRow { name: name.clone(), kind: if *surface { "surface-body" } else { "part" }, of: None };
                o.parts.iter().map(part).chain(o.sketches.iter().map(sketch)).collect()
            }
            None => {
                let Some(e) = self.config_studio(s, cx) else { return Vec::new() };
                let part = |p: &CatalogPart| ConfigRow { name: p.1.clone(), kind: if p.3 { "surface-body" } else { "part" }, of: Some((e.tab, p.0.clone())) };
                e.parts.iter().map(part).chain(e.sketches.iter().map(|(_, n)| sketch(n))).collect()
            }
        };
        let Some(c) = s.contents else { return rows };
        if c.parts || c.surfaces || c.sketches {
            rows.retain(|r| match r.kind {
                "part" => c.parts,
                "surface-body" => c.surfaces,
                _ => c.sketches,
            });
        }
        rows.sort_by_key(|r| ["part", "surface-body", "sketch"].iter().position(|k| *k == r.kind));
        rows
    }

    pub(super) fn render_config_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(s) = &self.config_panel else { return div().into_any_element() };
        let inputs = s.inputs.clone();
        // Read before `insert_config_button` borrows the view mutably.
        let focus = s.focus.clone();
        let help_focus = s.help_focus.clone();
        let select_focus = s.select_focus.clone();
        let name = self.assembly(cx).and_then(|a| a.instance(s.instance).map(|i| i.name.clone())).unwrap_or_default();
        let mut body = v_flex().gap(px(noshape_ui::row_gap(0.))).pt(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(4.));
        // Visibility conditions: hidden inputs and options don't show.
        let (shown, effective) = noshape_model::configuration::Configuration { inputs: inputs.clone(), configured: Vec::new() }.visibility(&s.values);
        let view = cx.entity();
        for (inp, vis) in inputs.iter().zip(&shown) {
            if !vis.visible {
                continue;
            }
            let id = inp.id.clone();
            match &inp.kind {
                ConfigInputKind::List { options, .. } => {
                    let cur = effective.0.get(&inp.id).cloned().unwrap_or_default();
                    let opts: Vec<_> = options.iter().filter(|o| vis.options.contains(&o.id)).cloned().collect();
                    let at = opts.iter().position(|o| o.id == cur).unwrap_or(0);
                    let (v, ids) = (view.clone(), opts.iter().map(|o| o.id.clone()).collect::<Vec<_>>());
                    let focus = select_focus.get(&inp.id).cloned().unwrap_or_else(|| cx.focus_handle());
                    let select = os::user_select_field_flat_focusable(SharedString::from(format!("cfg-{}", inp.id)), opts.iter().map(|o| o.name.clone()).collect(), at, &focus, move |i, _, cx| {
                        let (id, oid) = (id.clone(), ids.get(i).cloned().unwrap_or_default());
                        v.update(cx, |this, cx| {
                            if let Some(s) = &mut this.config_panel {
                                s.values.0.insert(id, oid);
                                s.generate = true;
                            }
                            this.preview_part_studio(cx);
                        })
                    });
                    if noshape_ui::floating() {
                        body = body.child(crate::ui_script::mark(os::config_row(inp.name.clone(), select), || format!("config_param:{}", inp.name)));
                        continue;
                    }
                    // Live 06 s22: the underline 27 px in from the dialog's right edge (the label gives way), 3 px above the row's middle.
                    body = body.child(h_flex().h(noshape_ui::md(30.)).px(noshape_ui::inset(5.)).gap(noshape_ui::between(6.)).child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(crate::ui::user_text(inp.name.clone()))).child(crate::ui_script::mark(div().flex_none().w(noshape_ui::text_width(153.)).mr(noshape_ui::inset(14.)).relative().top(noshape_ui::inset(-3.)).child(select), || format!("config_param:{}", inp.name))));
                }
                ConfigInputKind::Checkbox { .. } => {
                    let cur = effective.0.get(&inp.id).is_some_and(|v| v == "true");
                    body = body.child(os::checkbox(SharedString::from(format!("cfg-{}", inp.id)), inp.name.clone(), cur).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(s) = &mut this.config_panel {
                            s.values.0.insert(id.clone(), (!cur).to_string());
                            s.generate = true;
                        }
                        this.preview_part_studio(cx);
                    })));
                }
                ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. } => {
                    if let Some((_, st)) = s.texts.iter().find(|(k, _)| *k == inp.id) {
                        if noshape_ui::floating() {
                            body = body.child(os::config_typed(inp.name.clone(), st));
                            continue;
                        }
                        body = body.child(os::param_row(inp.name.clone(), crate::os_ui::input_h(Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::typed_side(3.)).text_right(), 25.)));
                    }
                }
            }
        }
        // Live (qa5/cf-052): the Insert dialog's layout, titled "Change
        // configuration": the document, the instance's Part Studio row
        // (thumbnail, configuration button), its inputs, a Generate button,
        // the Part Studio's parts, the ? footer.
        let _ = name;
        let entry = self.config_studio(s, cx);
        let rows = if s.collapsed { Vec::new() } else { self.config_panel_rows(s, cx) };
        let contents = s.contents;
        let generate_on = s.generate;
        let collapsed = s.collapsed;
        // Live (qa5 cf-052: a quantity input, Generate greyed; workflows-1123 06 s22: lists only, none): Generate is
        // for typed values, not for lists.
        let generate_shown = inputs.iter().zip(&shown).any(|(i, v)| v.visible && !matches!(i.kind, ConfigInputKind::List { .. }));
        let thumb_row = |id: SharedString, indent: f32, icon: &'static str, thumb: Option<Arc<RenderImage>>, label: String, faded: bool, cx: &App| {
            h_flex()
                .id(id)
                .flex_none()
                .h(noshape_ui::lg(40.))
                .pl(px(noshape_ui::side_room(4.) + indent))
                .child(div().w(noshape_ui::text_width(70.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(match thumb {
                    Some(img) => gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                    None => crate::assets::icon(&icon_path(icon), 28., cx).into_any_element(),
                }))
                .child(div().flex_1().min_w_0().pl(noshape_ui::spaced(4.)).truncate().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::light()).when(faded, |d| d.text_color(noshape_ui::role::text_faint())).child(label))
        };
        // Another document's: its name and the version (live2 hm1227-asm-insert-otherdoc-config).
        let other = s.other.clone();
        let (doc_name, version) = other.as_ref().map_or_else(|| (self.doc.read(cx).name(), None), |o| (o.document.clone(), Some(o.version.clone())));
        let mut list = v_flex().id("cfg-list").flex_1().min_h_0().overflow_y_scroll().child(
            h_flex()
                .h(noshape_ui::lg(40.))
                .px(px(noshape_ui::side_room(6.)))
                .child(
                    v_flex()
                        .ml(noshape_ui::text_inset())
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).line_height(noshape_ui::text_line(19.)).child(crate::ui::user_text(doc_name)))
                        .child(h_flex().gap(noshape_ui::room(3.5)).opacity(noshape_ui::muted(0.5)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(16.)).map(|d| match version {
                            Some(v) => d.child(crate::ui::user_text(v)),
                            None => d.child(crate::ui::glyph("branch", 10., noshape_ui::role::text_primary())).child(noshape_store::DEFAULT_BRANCH_NAME),
                        })),
                ),
        );
        let row = match &other {
            Some(o) => Some((o.configured.slot, o.configured.name.clone())),
            None => entry.as_ref().map(|e| (e.tab, e.name.clone())),
        };
        if let Some((slot, row_name)) = row {
            let cfg_button = self.insert_config_button(slot, true, cx);
            // Live 06 s22: a ▾ at its left (x 5-14 in the dialog) folds what is under it.
            let caret = div()
                .id("cfg-caret")
                .debug_selector(|| "cfg-caret".into())
                .absolute()
                .left(px(noshape_ui::side_room(3.)))
                .top(noshape_ui::spaced(13.))
                .cursor_pointer()
                .map(|d| noshape_ui::row_fold(d, crate::ui::glyph(if collapsed { "expander-right" } else { "expander-down" }, 14., noshape_ui::role::icon_faint())))
                .when(noshape_ui::floating(), |d| d.top_0().h(noshape_ui::lg(40.)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(s) = &mut this.config_panel {
                        s.collapsed = !s.collapsed;
                    }
                    cx.notify();
                }));
            list = list.child(
                thumb_row("cfg-studio".into(), 14., "part-studio", self.insert_thumb(slot, &ConfigValues::default(), None), row_name, true, cx)
                    .relative()
                    .child(caret)
                    .children(cfg_button)
                    .child(div().w(px(noshape_ui::side_room(4.)))),
            );
        }
        let generate = generate_shown.then(|| {
            div().pl(px(noshape_ui::side_room(4.) + 44.)).py(noshape_ui::spaced(4.)).child(generate_button("cfg-generate".into(), generate_on).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(s) = &mut this.config_panel {
                    s.generate = false;
                }
                this.preview_part_studio(cx);
            })))
        });
        if !collapsed {
            list = list.child(div().pl(px(noshape_ui::side_room(4.) + 36.)).pr(px(noshape_ui::side_room(8.))).child(body)).children(generate);
        }
        for (k, r) in rows.into_iter().enumerate() {
            let thumb = r.of.as_ref().and_then(|(tab, body)| self.insert_thumb(*tab, &ConfigValues::default(), Some(body)));
            list = list.child(thumb_row(SharedString::from(format!("cfg-row-{k}")), 40., r.kind, thumb, r.name, true, cx));
        }
        let title = if contents.is_some() { noshape_ops::assembly::EDIT_PART_STUDIO_DESCRIPTION } else { "Change configuration" };
        let filters = contents.map(|c| {
            let button = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, flip: fn(&mut StudioContents), cx: &mut Context<Self>| {
                type_filter(id, icon, tip, on, cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(c) = this.config_panel.as_mut().and_then(|s| s.contents.as_mut()) {
                        flip(c);
                    }
                    this.preview_part_studio(cx);
                }))
            };
            filter_bar()
                .child(button("cfg-f-parts", "part", "Parts", c.parts, |c| c.parts = !c.parts, cx))
                .child(button("cfg-f-sketch", "insert-sketches", "Sketches", c.sketches, |c| c.sketches = !c.sketches, cx))
                .child(button("cfg-f-surf", "surface-body", "Surfaces", c.surfaces, |c| c.surfaces = !c.surfaces, cx))
        });
        v_flex()
            .id("config-dialog")
            .debug_selector(|| "config-dialog".into())
            // Feature-dialog keys: Tab walks the fields (committing them) and
            // leaves the dialog for the navbar past the last one; Enter ✓, Esc ✕.
            .key_context("FeatureDialog")
            .track_focus(&focus)
            .on_action(cx.listener(|this, _: &crate::actions::DialogTab, window, cx| this.config_tab(true, window, cx)))
            .on_action(cx.listener(|this, _: &crate::actions::DialogTabPrev, window, cx| this.config_tab(false, window, cx)))
            .on_action(cx.listener(|this, _: &crate::actions::Accept, _, cx| this.apply_config(cx)))
            .on_action(cx.listener(|this, _: &crate::actions::Cancel, window, cx| {
                this.cancel_config(cx);
                window.focus(&this.focus, cx);
            }))
            .w(noshape_ui::length::pane())
            .h(noshape_ui::form_height(558.))
            .when(noshape_ui::floating(), |d| d.min_h_0())
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::form_header()
                    .child(noshape_ui::form_title(div()).truncate().child(title))
                    .child(
                        div()
                            .id("cfg-ok")
                            .map(|d| noshape_ui::accept_box(d, false, true))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_config(cx))),
                    )
                    .child(
                        div()
                            .id("cfg-close")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_config(cx))),
                    ),
            )
            .children(filters)
            .child(list)
            .child(h_flex().h(noshape_ui::md(26.)).flex_none().justify_end().px(px(noshape_ui::side_room(6.))).bg(noshape_ui::role::surface_panel()).border_t_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::page_foot).child(div().id("cfg-help").track_focus(&help_focus).map(|d| crate::ui::help_square(d.rounded(noshape_ui::round()), noshape_ui::length::glyph_md())).map(|d| noshape_ui::focus_ring(d, &help_focus, noshape_ui::shadow_ring(noshape_ui::role::accent_fill(), 1.5))).flex().items_center().justify_center().text_size(noshape_ui::text_step(10.)).font_weight(noshape_ui::bold()).child(crate::ui::glyph("help-dot", 15.6, noshape_ui::role::icon_help()))))
            .into_any_element()
    }

    pub(super) fn open_replace(&mut self, top: InstanceId, cx: &mut Context<Self>) {
        self.open_replace_with(vec![top], cx);
    }

    /// Open the Replace instance dialog with these instances (none: the
    /// field is simply empty and active; live 833).
    pub(super) fn open_replace_with(&mut self, instances: Vec<InstanceId>, cx: &mut Context<Self>) {
        self.select_only(instances.clone());
        self.replace_panel = Some(ReplaceSession { instances, all: false, replacement: None, picking: false, before: None });
        self.update_capture(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub(super) fn close_replace(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.replace_panel.take() {
            // The preview goes with the dialog.
            self.ui.eval_requested |= s.replacement.is_some();
            self.select_only(Vec::new());
            self.update_capture(cx);
            self.refresh_scene(false, cx);
            cx.notify();
        }
    }

    /// A click on an instance while the dialog is open adds or removes it.
    pub(super) fn toggle_replace_instance(&mut self, id: InstanceId, cx: &mut Context<Self>) {
        let Some(s) = &mut self.replace_panel else { return };
        match s.instances.iter().position(|x| *x == id) {
            Some(i) => {
                s.instances.remove(i);
            }
            None => s.instances.push(id),
        }
        self.selected = s.instances.clone();
        self.ui.eval_requested |= s.replacement.is_some();
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Whether the Replace instance dialog's component picker is open.
    pub(super) fn picking_replacement(&self) -> bool {
        self.replace_panel.as_ref().is_some_and(|s| s.picking)
    }

    /// A picker item clicked: it becomes the replacement and the picker
    /// closes (live 842). False when the picker isn't open (an insert).
    pub(super) fn pick_replacement(&mut self, source: InstanceSource, name: String, cx: &mut Context<Self>) -> bool {
        let current = self.result.clone();
        let Some(s) = self.replace_panel.as_mut().filter(|s| s.picking) else { return false };
        s.before.get_or_insert(current);
        s.replacement = Some((source, name));
        s.picking = false;
        self.ui.eval_requested = true;
        cx.notify();
        true
    }

    /// ✓: replace every instance to replace (and, with Replace all
    /// instances, the others of the same source) with the replacement.
    pub(super) fn accept_replace(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &self.replace_panel else { return };
        let Some((source, base)) = s.replacement.clone() else { return };
        if s.instances.is_empty() {
            return;
        }
        let (ids, all) = (s.instances.clone(), s.all);
        let before = s.before.clone().unwrap_or_else(|| self.result.clone());
        self.replace_panel = None;
        for id in ids {
            self.replace_with_matching(id, all, source.clone(), base.clone(), before.clone(), cx);
        }
        self.select_only(Vec::new());
        self.update_capture(cx);
        cx.notify();
    }

    /// The 220 px Replace instance dialog (live 833: title, ✓ ✕, Instances
    /// to replace (active), the replacement field with a part icon, ☐ Replace
    /// all instances, ?; 836: title and the empty replacement field red once
    /// an instance is picked). The replacement field opens the component list
    /// beside the dialog.
    pub(super) fn render_replace_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(s) = &self.replace_panel else { return div().into_any_element() };
        let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let (all, picking) = (s.all, s.picking);
        let missing = !s.instances.is_empty() && s.replacement.is_none();
        let red = noshape_ui::role::danger_fill();
        let entries: Vec<AnyElement> = s
            .instances
            .iter()
            .map(|id| {
                let id = *id;
                let n = names.get(&id).cloned().unwrap_or_default();
                crate::os_ui::query_row(SharedString::from(format!("rep-i-{}", id.0)), n.clone())
                    .child(
                        div()
                            .id(SharedString::from(format!("rep-x-{}", id.0)))
                            .map(crate::os_ui::query_x)
                            .cursor_pointer()
                            .tooltip(crate::ui::tooltip(format!("Delete {n}")))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.toggle_replace_instance(id, cx);
                            })),
                    )
                    .into_any_element()
            })
            .collect();
        let replacement = s.replacement.as_ref().map(|(_, n)| n.clone());
        let field = h_flex()
            .id("rep-component")
            .mx(noshape_ui::inset(3.))
            .h(noshape_ui::md(28.))
            .px(noshape_ui::spaced(5.))
            .gap(noshape_ui::between(4.))
            .rounded(px(noshape_ui::t().radius.small))
            .border_1()
            .border_color(if missing { red } else { noshape_ui::role::border_subtle() })
            .map(noshape_ui::choice_box)
            .when(missing, |d| d.bg(noshape_ui::wrong(noshape_ui::role::danger_soft())))
            .map(|d| noshape_ui::answering(d, s.picking))
            .cursor_pointer()
            .child(div().opacity(if replacement.is_some() { 1.0 } else { 0.4 }).child(crate::assets::icon("part", noshape_ui::field_sign(20.), cx)))
            .child(match replacement {
                Some(n) => div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_label()).child(n),
                None => div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.33)).text_color(if missing { red } else { noshape_ui::role::text_faint() }).child("Select replacement component…"),
            })
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(s) = &mut this.replace_panel {
                    s.picking = !s.picking;
                }
                cx.notify();
            }));
        let dialog = v_flex()
            .id("rep-dialog")
            .occlude()
            .child(crate::ui::panel_probe("asm-replace"))
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::narrow_header()
                    .child(crate::ui::panel_title("asm-replace", noshape_ui::form_title(div()).text_color(if missing { red } else { noshape_ui::role::text_primary() }).child("Replace instance")))
                    .child(
                        div()
                            .id("rep-ok")
                            .map(|d| noshape_ui::accept_box(d, false, false))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_replace(cx))),
                    )
                    .child(
                        div()
                            .id("rep-close")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_replace(cx))),
                    ),
            )
            .child(div().mx(noshape_ui::inset(3.)).mt(px(noshape_ui::row_gap(5.))).mb(px(noshape_ui::row_gap(4.))).child(crate::os_ui::query_box("rep-instances", "Instances to replace", !picking, entries)))
            .child(field)
            .child(crate::os_ui::checkbox("rep-all", "Replace all instances", all).mt(px(noshape_ui::row_gap(0.))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(s) = &mut this.replace_panel {
                    s.all = !s.all;
                    this.ui.eval_requested |= s.replacement.is_some();
                }
                // The clicked checkbox keeps the keyboard (live asm-replace-all-instances).
                this.ui.checkbox_focus = Some("Replace all instances");
                cx.notify();
            })))
            .child(noshape_ui::help_foot(4., true).child(super::props::help_dot("Replace instances")));
        if !picking {
            return dialog.into_any_element();
        }
        // Live 840–841: the "Select replacement component" panel (the Insert
        // dialog's tabs, list and filters) docked right of the dialog.
        let picker = self.render_insert_panel(cx);
        h_flex().items_start().gap(noshape_ui::between(1.)).child(dialog).child(picker).into_any_element()
    }
}

/// Manipulator context menu actions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TriadAction {
    MoveToOrigin,
    /// Align triad axis k with world +Z (`true`: anti-align, -Z).
    AlignZ(usize, bool),
    /// Rotate about triad axis k by an angle (radians).
    Rotate(usize, f64),
}

/// The exploded view's rollback bar being dragged (Onshape's
/// `ns-list-item-rollbackbar`): dropped after a step, the view plays up to it.
#[derive(Clone)]
pub struct ExplodeRollbackDrag {
    pub view: usize,
    /// Where the bar was grabbed (the ghost is drawn that far up-left of the
    /// cursor; padding by it centres the pill on the cursor).
    pub grab: Point<Pixels>,
}

impl Render for ExplodeRollbackDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Live 820: a 100 × 31 blue pill "Rollback bar" under the cursor.
        div().pl((self.grab.x - noshape_ui::spaced(50.)).max(px(0.))).pt((self.grab.y - noshape_ui::spaced(15.)).max(px(0.))).child(
        div()
            .w(noshape_ui::length::label_md())
            .h(noshape_ui::md(31.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(noshape_ui::round())
            .bg(noshape_ui::role::accent_fill())
            .text_size(noshape_ui::text_step(13.33))
            .font_weight(noshape_ui::semibold())
            .text_color(noshape_ui::on_accent(noshape_ui::role::text_on_accent()))
            .map(|d| noshape_ui::drag_pill(d, false))
            .child("Rollback bar"))
    }
}

/// Explode step being dragged in the panel (reorder).
#[derive(Clone)]
pub struct ExplodeStepDrag {
    pub index: usize,
    pub label: SharedString,
}

impl Render for ExplodeStepDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().px(noshape_ui::room(7.)).py(noshape_ui::room(3.5)).rounded(noshape_ui::corner(5.25)).bg(noshape_ui::role::surface_raised()).border_1().border_color(noshape_ui::role::accent_fill()).text_size(noshape_ui::text_step(12.25)).text_color(noshape_ui::role::text_primary()).map(|d| noshape_ui::drag_pill(d, false)).child(crate::ui::user_text(self.label.clone()))
    }
}

/// Möller–Trumbore ray / triangle intersection (ray parameter).
pub(super) fn ray_triangle(o: DVec3, d: DVec3, a: DVec3, b: DVec3, c: DVec3) -> Option<f64> {
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-18 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    (t > 0.0).then_some(t)
}

fn ray_hits_box(o: DVec3, d: DVec3, lo: DVec3, hi: DVec3) -> bool {
    let mut t0 = f64::NEG_INFINITY;
    let mut t1 = f64::INFINITY;
    for k in 0..3 {
        if d[k].abs() < 1e-15 {
            if o[k] < lo[k] || o[k] > hi[k] {
                return false;
            }
            continue;
        }
        let (a, b) = ((lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
    }
    t1 >= t0.max(0.0)
}

impl AssemblyView {
    // ------------------------------------------------------------ picking without the pick buffer

    /// Face under the cursor by ray casting the display meshes (used while a
    /// drag holds the pointer and the pick buffer is not updated), skipping
    /// the instances in `exclude`.
    pub(super) fn raycast(&self, position: DVec2, exclude: &[InstanceId], cx: &App) -> Option<AsmPickTarget> {
        self.raycast_hit(position, exclude, cx).map(|h| h.0)
    }

    /// [`Self::raycast`] with an unhidden edge within its reach on screen taken over the face (6 px, 5 over the
    /// background), as the pick buffer does: for a press that comes before the pointer's pick (live msa436-circle-edges
    /// s3, a hole's rim).
    pub(super) fn raycast_reach(&self, position: DVec2, cx: &App) -> Option<AsmPickTarget> {
        let face = self.raycast(position, &[], cx);
        let vp = self.viewport.read(cx);
        let reach = if face.is_some() { crate::viewport::EDGE_OVER_FACE_REACH } else { crate::viewport::PICK_RADIUS };
        // Whether nothing hides world point `e` (2 px of depth spare).
        let seen = |e: DVec3| {
            let Some(p) = vp.project(e) else { return false };
            let (o, d) = vp.ray(p);
            let t = (e - o).dot(d) / d.length_squared();
            let (o1, d1) = vp.ray(p + DVec2::X);
            let px = (o1 + d1 * t).distance(o + d * t);
            self.raycast_hit(p, &[], cx).is_none_or(|(_, h)| (h - o).dot(d) / d.length_squared() >= t - 2.0 * px / d.length())
        };
        let mut best: Option<(f64, AsmPickTarget)> = None;
        for (oi, occ) in self.result.occurrences.iter().enumerate() {
            if occ.hidden || !matches!(occ.kind, BodyKind::Solid | BodyKind::Surface) || self.isolate.as_ref().is_some_and(|s| !noshape_model::assembly::occurrence_in(s, &occ.path)) {
                continue;
            }
            for (line, r) in occ.mesh.edges.iter().zip(&occ.edge_refs) {
                for w in line.windows(2) {
                    let [a, b] = [w[0], w[1]].map(|q| occ.transform.transform_point3(DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64)));
                    let (Some(sa), Some(sb)) = (vp.project(a), vp.project(b)) else { continue };
                    let ab = sb - sa;
                    let s = if ab.length_squared() > 0.0 { ((position - sa).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                    let off = position.distance(sa + ab * s);
                    if off > reach || best.as_ref().is_some_and(|(o, _)| off >= *o) || !seen(a.lerp(b, s)) {
                        continue;
                    }
                    best = Some((off, AsmPickTarget { path: occ.path.clone(), reference: r.clone(), kind: PickKind::Edge, occ: oi, anchor: None }));
                }
            }
        }
        best.map(|(_, t)| t).or(face)
    }

    /// [`Self::raycast`] with the point hit.
    pub(super) fn raycast_hit(&self, position: DVec2, exclude: &[InstanceId], cx: &App) -> Option<(AsmPickTarget, DVec3)> {
        let (o, d) = self.viewport.read(cx).ray(position);
        let mut best: Option<(f64, AsmPickTarget)> = None;
        for (oi, occ) in self.result.occurrences.iter().enumerate() {
            if occ.hidden || exclude.contains(&occ.top()) || !matches!(occ.kind, BodyKind::Solid | BodyKind::Surface) {
                continue;
            }
            if self.isolate.as_ref().is_some_and(|s| !noshape_model::assembly::occurrence_in(s, &occ.path)) {
                continue;
            }
            if let Some((lo, hi)) = occ.world_bounds()
                && !ray_hits_box(o, d, lo - DVec3::splat(1e-6), hi + DVec3::splat(1e-6))
            {
                continue;
            }
            let inv = occ.transform.inverse();
            let (lo, ld) = (inv.transform_point3(o), inv.transform_vector3(d));
            let m = &occ.mesh;
            let pos = |i: u32| m.positions.get(i as usize).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).unwrap_or_default();
            for (fi, &(start, count)) in m.face_ranges.iter().enumerate() {
                let Some(tris) = m.indices.get(start as usize..(start + count) as usize) else { continue };
                for t in tris.as_chunks::<3>().0 {
                    if let Some(tt) = ray_triangle(lo, ld, pos(t[0]), pos(t[1]), pos(t[2]))
                        && best.as_ref().is_none_or(|(b, _)| tt < *b)
                        && let Some(r) = occ.face_refs.get(fi)
                    {
                        best = Some((tt, AsmPickTarget { path: occ.path.clone(), reference: r.clone(), kind: PickKind::Face, occ: oi, anchor: None }));
                    }
                }
            }
        }
        // (The occurrence's transform is rigid: the ray's parameter is the same in its frame.)
        best.map(|(t, b)| (b, o + d * t))
    }

    /// With no field to fill, an edge or a corner in reach from another part gives way to the part drawn at the pointer's
    /// own pixel (live2 hm1229-asm-pressedge: a quarter pixel inside a pin's outline the fixed block behind it is lit and
    /// pressed, 0.7 px inside the pin).
    pub(super) fn part_at_pixel(&self, t: AsmPickTarget, position: DVec2, cx: &App) -> AsmPickTarget {
        if !matches!(t.kind, PickKind::Edge | PickKind::Vertex) || self.pick_mode(cx).is_some() {
            return t;
        }
        let middle = self.viewport.read(cx).pixel_middle(position);
        self.raycast(middle, &[], cx).filter(|drawn| drawn.path != t.path).unwrap_or(t)
    }

    /// A face picked where another instance's face lies in the same plane, facing the same way (parts sitting flush
    /// inside each other): the pick goes to the instance a drag can move, a free one before a fixed one, then the
    /// later inserted (lead's ruling on qa MATE-GEAR-DRAG-TURNS-NOTHING: live z-fights there, and its press on
    /// workflow 25's flush Part 2 <2> took Part 2). The drawing is left as it is.
    pub(super) fn coplanar_tie(&self, t: AsmPickTarget, position: DVec2, cx: &App) -> AsmPickTarget {
        if t.kind != PickKind::Face {
            return t;
        }
        let Some(asm) = self.assembly(cx) else { return t };
        let (o, d) = self.viewport.read(cx).ray(position);
        // Where and how the ray meets a face of occurrence `oi`: (distance, world normal).
        let face_hit = |oi: usize, face: &Reference| -> Option<(f64, DVec3)> {
            let occ = self.result.occurrences.get(oi)?;
            let fi = occ.face_refs.iter().position(|r| r == face)?;
            let &(start, count) = occ.mesh.face_ranges.get(fi)?;
            let inv = occ.transform.inverse();
            let (lo, ld) = (inv.transform_point3(o), inv.transform_vector3(d));
            let m = &occ.mesh;
            let pos = |i: u32| m.positions.get(i as usize).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).unwrap_or_default();
            m.indices.get(start as usize..(start + count) as usize)?.as_chunks::<3>().0.iter().find_map(|tri| {
                let (a, b, c) = (pos(tri[0]), pos(tri[1]), pos(tri[2]));
                ray_triangle(lo, ld, a, b, c).map(|tt| (tt, occ.transform.transform_vector3((b - a).cross(c - a)).normalize_or_zero()))
            })
        };
        let Some((t0, n0)) = face_hit(t.occ, &t.reference) else { return t };
        let p0 = o + d * t0;
        let rank = |top: InstanceId| {
            let i = asm.instances.iter().position(|i| i.id == top);
            (i.is_some_and(|i| !asm.instances[i].fixed), i)
        };
        let mut best = (rank(t.path[0]), t);
        // Only occurrences of other instances whose box holds the point.
        for (oi, occ) in self.result.occurrences.iter().enumerate() {
            if occ.hidden || occ.top() == best.1.path[0] || !matches!(occ.kind, BodyKind::Solid | BodyKind::Surface) || rank(occ.top()) <= best.0 {
                continue;
            }
            if occ.world_bounds().is_none_or(|(lo, hi)| !(p0.cmpge(lo - DVec3::splat(1e-6)).all() && p0.cmple(hi + DVec3::splat(1e-6)).all())) {
                continue;
            }
            for r in &occ.face_refs {
                if let Some((tt, n)) = face_hit(oi, r)
                    && (tt - t0).abs() < 1e-7
                    && n.dot(n0) > 1.0 - 1e-6
                {
                    best = (rank(occ.top()), AsmPickTarget { path: occ.path.clone(), reference: r.clone(), kind: PickKind::Face, occ: oi, anchor: None });
                    break;
                }
            }
        }
        best.1
    }

    /// [`model_hit`] over this view's shown occurrences, for the viewport's press (`capture_probe`).
    pub(super) fn capture_probe(&self) -> std::rc::Rc<dyn Fn(DVec3, DVec3) -> bool> {
        let (result, isolate) = (self.result.clone(), self.isolate.clone());
        std::rc::Rc::new(move |o, d| model_hit(&result, isolate.as_ref(), o, d))
    }

    // ------------------------------------------------------------ triad manipulator

    /// The triad's centre ball dragged over a part (live triad-snap-1121): the face under the pointer, its inference
    /// points and the one nearest the pointer's spot on it in 3D, at any distance on screen. None over the background,
    /// and none while that point is under the pointer (within the ball's ring), where the ball follows the pointer.
    pub(super) fn triad_snap(&self, position: DVec2, cx: &App) -> Option<super::BallSnap> {
        let (hit, spot) = self.raycast_hit(position, &[], cx)?;
        let o = self.result.occurrences.get(hit.occ)?;
        let t = noshape_model::assembly::eval::matrix_frame(&o.transform);
        let marks: Vec<crate::scene_builder::InferenceMark> = inference_candidates(&o.context, Some(&o.body), &hit.reference, &self.units(cx))
            .iter()
            .map(|p| {
                let w = t.mul(&p.frame);
                crate::scene_builder::InferenceMark::new(w.origin, w.x(), w.z(), &p.reference).doubled(p.rim_centre_too)
            })
            .collect();
        let chosen = (0..marks.len()).min_by(|a, b| marks[*a].origin.distance(spot).total_cmp(&marks[*b].origin.distance(spot)))?;
        if self.viewport.read(cx).project(marks[chosen].origin).is_none_or(|s| s.distance(position) < super::BALL_RING_PX) {
            return None;
        }
        Some(super::BallSnap { path: o.path.clone(), entity: hit.reference, marks, chosen })
    }

    pub(super) fn triad_action(&mut self, action: TriadAction, cx: &mut Context<Self>) {
        let Some(f) = self.manipulator(cx) else { return };
        let ids = self.manip_targets(cx);
        let axes = [f.x(), f.y(), f.z()];
        let m = match action {
            TriadAction::MoveToOrigin => Frame::new(-f.origin, glam::DQuat::IDENTITY),
            // Live (asm-triad-align-with-z / -anti-align-with-z): the axis goes to ±Z and the next one to +X (X arrow:
            // X → Z, Y → X, Z → Y), not the shortest turn.
            TriadAction::AlignZ(k, anti) => {
                let (a, n) = (axes[k].normalize(), axes[(k + 1) % 3].normalize());
                let current = glam::DMat3::from_cols(a, n, a.cross(n));
                let z = if anti { DVec3::NEG_Z } else { DVec3::Z };
                let target = glam::DMat3::from_cols(z, DVec3::X, z.cross(DVec3::X));
                let r = glam::DQuat::from_mat3(&(target * current.transpose())).normalize();
                Frame::new(f.origin - r * f.origin, r)
            }
            // `k`: the ring right-clicked (it turns about ManipHandle::ring_axis).
            TriadAction::Rotate(k, a) => {
                let r = glam::DQuat::from_axis_angle(axes[ManipHandle::ring_axis(k)].normalize(), a);
                Frame::new(f.origin - r * f.origin, r)
            }
        };
        let start: HashMap<InstanceId, Placement> = ids.iter().filter_map(|id| self.result.solved.placement(*id).map(|p| (*id, p))).collect();
        if self.explode_edit {
            // In explode mode the action becomes an explode step.
            let step = match action {
                TriadAction::MoveToOrigin => ExplodeStep::translate(ids.clone(), m.origin.into()),
                TriadAction::AlignZ(..) | TriadAction::Rotate(..) => {
                    let (axis, angle) = m.rotation.to_axis_angle();
                    ExplodeStep::rotate(ids.clone(), axis.into(), angle, f.origin.into())
                }
            };
            self.push_explode_step(step, cx);
            self.reapply_display(cx);
            return;
        }
        let targets = Self::moved_placements(&m, &start);
        let all: HashMap<InstanceId, Placement> = self.result.solved.placements.iter().cloned().collect();
        let solved = self.result.prepared.solve(&SolveOptions { targets: targets.clone(), start: Some(all), nested_start: Some(self.result.solved.nested.clone()), ..Default::default() });
        // Mates that keep an instance from its target: nothing moves (live asm-triad-move-to-origin-mated, the pin on
        // its Revolute).
        let reached = |want: &Placement, got: &Placement| {
            let (a, b) = (placement_to_frame(want), placement_to_frame(got));
            a.origin.distance(b.origin) < 1e-7 && a.rotation.angle_between(b.rotation) < 1e-7
        };
        if targets.iter().any(|(id, want)| solved.placement(*id).is_none_or(|got| !reached(want, &got))) {
            self.message = Some((true, "Unable to apply transform. Instance(s) may be constrained.".into()));
            cx.notify();
            return;
        }
        let name = self.assembly(cx).and_then(|a| ids.first().and_then(|id| a.instance(*id)).map(|i| i.name.clone())).unwrap_or_default();
        let what = match action {
            TriadAction::MoveToOrigin => "Move to origin",
            TriadAction::AlignZ(..) => "Align with Z",
            _ => "Rotate",
        };
        self.apply_solved(solved, cx);
        self.edit(&format!("{what} : {name}"), cx, |_| {});
        cx.notify();
    }

    // ------------------------------------------------------------ snap mode drag

    /// Connector chosen by the current hover (inference point, origin or
    /// assembly connector), as a click would pick it.
    pub(super) fn connector_from_hover(&mut self, cx: &mut Context<Self>) -> Option<MateConnectorRef> {
        match self.hover_overlay {
            Some(OverlayPick::Origin) => return Some(MateConnectorRef::origin()),
            Some(OverlayPick::Connector(i)) => return self.overlay_connector_ref(i),
            _ => {}
        }
        let target = self.hover.clone()?;
        self.update_inference(cx);
        let (path, c) = self.infer.as_ref().zip(self.infer_choice).and_then(|(((path, _), _, c), i)| c.get(i).map(|x| (path.clone(), x.connector(path))))?;
        (path == target.path).then_some(c)
    }

    pub(super) fn start_snap_drag(&mut self, position: DVec2, cx: &mut Context<Self>) {
        let Some(t) = self.hover.clone() else { return };
        let top = t.path[0];
        if self.assembly(cx).and_then(|a| a.instance(top)).is_some_and(|i| i.fixed) {
            // Fixed instances do not move; a click still picks their connector.
            if let Some(c) = self.connector_from_hover(cx) {
                self.snap_drag = Some(SnapDrag { top, nested: None, press: position, started: false, sources: vec![c], source_ix: 0, face: None, target: None, start: Placement::default(), held: Default::default(), normal: DVec3::Z });
                self.snap_fixed = true;
            }
            return;
        }
        self.snap_fixed = false;
        let Some(first) = self.connector_from_hover(cx) else { return };
        let units = self.units(cx);
        let nested = self.dragged_alone(&t.path);
        // Sources: the picked point, then explicit mate connectors on the
        // instance (live 570: with none, Ctrl keeps the picked point).
        let mut sources = vec![first];
        for c in self.result.connectors.iter().filter(|c| c.owner == top && nested.is_none()) {
            sources.push(MateConnectorRef::assembly_connector(c.id, c.owner));
        }
        let mut seen = HashSet::new();
        for o in self.result.occurrences.iter().filter(|o| o.path.starts_with(nested.as_deref().unwrap_or(&[top]))) {
            if !seen.insert(o.path.clone()) {
                continue;
            }
            for c in &o.context.connectors {
                sources.push(MateConnectorRef::on(top, o.path[1..].to_vec(), c.reference.clone()));
            }
        }
        let mut uniq: Vec<MateConnectorRef> = Vec::new();
        for s in sources {
            if !uniq.contains(&s) && self.result.connector_world(&s, &units).is_some() {
                uniq.push(s);
            }
        }
        let Some(start) = self.dragged_placement(top, nested.as_deref()) else { return };
        let (o, d) = self.viewport.read(cx).ray(position);
        let Some(at) = self.result.connector_world(&uniq[0], &units) else { return };
        let grab = o + d * (at.origin - o).dot(d);
        let normal = self.viewport.read(cx).camera.forward();
        // With nothing to snap to, what its mates hold turns on them as without Snap mode, a locked subassembly as a
        // whole, but held at the connector's depth (live hm0101-asm-snapell4, -snapsub3, -snaplock).
        let mated = nested.is_some() || !self.result.prepared.moves_alone(&top);
        self.drag = mated.then(|| {
            let ids = if nested.is_some() { vec![top] } else { self.dragged_with(top, cx) };
            self.free_drag(position, top, grab, ids, nested.clone(), cx)
        });
        let face = self.pressed_face(&uniq[0], &start);
        self.snap_drag = Some(SnapDrag { top, nested, press: position, started: false, sources: uniq, source_ix: 0, face, target: None, start, held: (start, grab), normal });
    }

    /// The world placement of what a drag moves: the instance `top`, or its part `nested`.
    fn dragged_placement(&self, top: InstanceId, nested: Option<&[InstanceId]>) -> Option<Placement> {
        match nested {
            Some(k) => self.result.solved.nested_world(k).map(|f| noshape_model::assembly::eval::frame_to_placement(&f)),
            None => self.result.solved.placement(top),
        }
    }

    /// The hovered entity with its inference points, when `first` is one of them.
    fn pressed_face(&self, first: &MateConnectorRef, start: &Placement) -> Option<PressedFace> {
        let ((path, on), occ, cands) = self.infer.as_ref()?;
        let transform = self.result.occurrences.get(*occ)?.transform;
        let points: Vec<_> = cands.iter().map(|p| (p.reference.clone(), p.connector(path), transform.transform_point3(p.frame.origin))).collect();
        points.iter().any(|(_, c, _)| c == first).then(|| PressedFace { on: on.clone(), points, into_part: placement_to_frame(start).inverse() })
    }

    /// Live chooses the connector again as the drag starts: the pressed face's nearest the pointer by then, its centre
    /// with none in reach (hm0101-asm-snapell4, -snapsub3, -snapfree: as of the second move).
    fn choose_snap_source_again(&mut self, position: DVec2, cx: &App) {
        use noshape_model::assembly::inference::{OnScreen, choose};
        let Some(s) = &mut self.snap_drag else { return };
        let Some(face) = s.face.take() else { return };
        let vp = self.viewport.read(cx);
        let points = face.points.iter().map(|(r, _, at)| (r, vp.project(*at))).collect();
        let Some(i) = choose(&OnScreen { on: &face.on, points }, position, false) else { return };
        let (_, connector, at) = &face.points[i];
        s.sources.retain(|c| c != connector);
        s.sources.insert(0, connector.clone());
        let (o, d) = vp.ray(s.press);
        let grab = o + d * (*at - o).dot(d);
        s.held.1 = grab;
        let Some(drag) = &mut self.drag else { return };
        (drag.local, drag.plane_point, drag.grab0) = (face.into_part.transform_point(grab), grab, grab);
    }


    /// Target connector near the cursor on another instance: assembly mate
    /// connectors and the origin within a few pixels, else the nearest
    /// inference point of the face under the cursor.
    pub(super) fn snap_target(&self, position: DVec2, top: InstanceId, cx: &App) -> Option<MateConnectorRef> {
        let vp = self.viewport.read(cx);
        let near = |w: DVec3| vp.project(w).map(|s| s.distance(position)).filter(|d| *d < 16.0);
        let mut best: Option<(f64, MateConnectorRef)> = None;
        if let Some(d) = near(DVec3::ZERO) {
            best = Some((d, MateConnectorRef::origin()));
        }
        for c in self.result.connectors.iter().filter(|c| c.owner != top) {
            if let Some(f) = c.frame
                && let Some(d) = near(f.origin)
                && best.as_ref().is_none_or(|(b, _)| d < *b)
            {
                best = Some((d, MateConnectorRef::assembly_connector(c.id, c.owner)));
            }
        }
        if let Some((_, c)) = best {
            return Some(c);
        }
        let hit = self.raycast(position, &[top], cx)?;
        let o = self.result.occurrences.get(hit.occ)?;
        let units = self.units(cx);
        let t = noshape_model::assembly::eval::matrix_frame(&o.transform);
        let mut best: Option<(f64, MateConnectorRef)> = None;
        for p in inference_candidates(&o.context, Some(&o.body), &hit.reference, &units) {
            let w = t.mul(&p.frame).origin;
            if let Some(s) = vp.project(w) {
                let d = s.distance(position);
                if in_snap_reach(s, position) && best.as_ref().is_none_or(|(b, _)| d < *b) {
                    best = Some((d, p.connector(&hit.path)));
                }
            }
        }
        best.map(|(_, c)| c)
    }

    /// Placement of the dragged instance for the current source / target.
    fn snap_preview_placement(&self, position: DVec2, cx: &App) -> Option<Placement> {
        let s = self.snap_drag.as_ref()?;
        let units = self.units(cx);
        if let (Some(src), Some(dst)) = (s.sources.get(s.source_ix), &s.target) {
            // Source frame relative to the instance, from its start placement.
            let cur = self.dragged_placement(s.top, s.nested.as_deref())?;
            let src_now = self.result.connector_world(src, &units)?;
            let src_start = placement_to_frame(&s.start).mul(&placement_to_frame(&cur).inverse().mul(&src_now));
            let dst = self.result.connector_world(dst, &units)?;
            return Some(noshape_model::assembly::eval::snap_placement(&s.start, &src_start, &dst));
        }
        // No target: the instance follows the cursor in the camera plane.
        let (mut p, held) = s.held;
        let hit = self.ray_plane(position, held, s.normal, cx)?;
        p.translation = (DVec3::from(p.translation) + (hit - held)).into();
        Some(p)
    }

    pub(super) fn update_snap_drag(&mut self, position: DVec2, cx: &mut Context<Self>) {
        let fixed = self.snap_fixed;
        let Some(s) = &mut self.snap_drag else { return };
        if !s.started {
            if position.distance(s.press) <= 3.0 || fixed {
                if fixed && position.distance(s.press) > 3.0 {
                    self.ui.fixed_drag = Some(position);
                    cx.notify();
                }
                return;
            }
            // Live 569: no message while snap-dragging.
            s.started = true;
            if self.drag.is_some() {
                self.rebuild_scene(true, cx);
            }
        } else {
            self.choose_snap_source_again(position, cx);
        }
        self.pointer = position;
        let Some(top) = self.snap_drag.as_ref().map(|s| s.top) else { return };
        let target = self.raycast(position, &[top], cx).and_then(|_| self.snap_target(position, top, cx));
        let snapped = self.snap_drag.as_mut().is_some_and(|s| std::mem::replace(&mut s.target, target).is_some());
        if let Some(d) = &mut self.drag {
            if self.snap_drag.as_ref().is_some_and(|s| s.target.is_some()) {
                (d.pending, d.solved) = (None, None);
            } else {
                if snapped {
                    // Back on its mates: from where the drag began.
                    let mut solved = self.result.solved.clone();
                    solved.placements.iter_mut().for_each(|(id, p)| *p = d.origin.get(id).copied().unwrap_or(*p));
                    if let (Some(s), Some(k)) = (&self.snap_drag, &d.nested) {
                        place_nested(&mut solved, k, &s.start);
                    }
                    self.apply_solved(solved, cx);
                }
                return;
            }
        } else if snapped && self.snap_drag.as_ref().is_some_and(|s| s.target.is_none()) {
            self.hold_as_snapped(cx);
        }
        self.refresh_snap_preview(cx);
    }

    /// Off its target again a part without mates keeps the turn and the depth it snapped with, its connector at the pointer
    /// (live hm0101-asm-snapoff).
    fn hold_as_snapped(&mut self, cx: &App) {
        let units = self.units(cx);
        let Some(s) = &self.snap_drag else { return };
        let at = s.sources.get(s.source_ix).and_then(|c| self.result.connector_world(c, &units));
        let (Some(placement), Some(at)) = (self.dragged_placement(s.top, s.nested.as_deref()), at) else { return };
        if let Some(s) = &mut self.snap_drag {
            s.held = (placement, at.origin);
        }
    }

    pub(super) fn refresh_snap_preview(&mut self, cx: &mut Context<Self>) {
        let Some((top, nested)) = self.snap_drag.as_ref().map(|s| (s.top, s.nested.clone())) else { return };
        let Some(p) = self.snap_preview_placement(self.pointer, cx) else { return };
        let mut solved = self.result.solved.clone();
        if let Some(k) = nested {
            place_nested(&mut solved, &k, &p);
        } else {
            for (id, pl) in &mut solved.placements {
                if *id == top {
                    *pl = p;
                }
            }
        }
        self.apply_solved(solved, cx);
        self.rebuild_scene(true, cx);
        cx.notify();
    }

    /// Ctrl: next connector on the dragged instance.
    pub(super) fn cycle_snap_source(&mut self, cx: &mut Context<Self>) {
        if self.cycle_insert_source(cx) {
            return;
        }
        let Some(s) = &mut self.snap_drag else { return };
        if !s.started || s.sources.len() < 2 {
            return;
        }
        s.source_ix = (s.source_ix + 1) % s.sources.len();
        self.refresh_snap_preview(cx);
    }

    pub(super) fn finish_snap_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.snap_drag.take() else { return };
        if !s.started {
            // A click: the click-click snap flow.
            if let Some(c) = s.sources.first().cloned() {
                self.snap_pick(c, cx);
            }
            self.refresh_scene(false, cx);
            cx.notify();
            return;
        }
        // Live (snapmode-1118): the instance stays where it snapped (or, with no snap, where it followed the pointer)
        // and snap mode stays on. A snap opens an uncommitted "Fastened 1" between the two connectors; Esc closes it
        // with no mate, the instance staying put.
        self.snap = Some(None);
        self.message = None;
        let name = self.assembly(cx).and_then(|a| a.instance(s.top).map(|i| i.name.clone())).unwrap_or_default();
        self.edit(&format!("Move : {name}"), cx, |_| {});
        if let (Some(src), Some(dst)) = (s.sources.get(s.source_ix).cloned(), s.target) {
            self.start_mate_inner(MateType::Fastened, window, cx);
            self.deliver_connector(src, window, cx);
            self.deliver_connector(dst, window, cx);
            if let Some(m) = &mut self.mate {
                m.snapped = true;
                m.dialog.update(cx, |d, _| d.forget_picks());
            }
        }
        self.schedule_eval(window, cx);
        cx.notify();
    }

    // ------------------------------------------------------------ automatic pattern update

    /// Re-sync part patterns / replicates whose target geometry changed.
    pub(super) fn resync_patterns(&mut self, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        if !asm.patterns.iter().any(|p| matches!(p.kind, PatternKind::PartPattern { .. } | PatternKind::Replicate { .. })) {
            return;
        }
        let stale = analysis::stale_matched_patterns(&self.result, asm, &self.units(cx));
        if stale.is_empty() {
            return;
        }
        let names: Vec<String> = stale.iter().filter_map(|(id, _)| asm.pattern(*id).map(|p| p.name.clone())).collect();
        self.edit(&format!("Update : {}", names.join(", ")), cx, |a| {
            for (id, t) in stale {
                a.sync_matched_pattern(id, t);
            }
        });
        self.message = Some((false, format!("{} updated to the changed geometry.", names.join(", "))));
    }

    // ------------------------------------------------------------ explode steps

    pub(super) fn move_explode_step(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let Some(i) = self.explode else { return };
        if from == to {
            return;
        }
        self.edit("Reorder : Explode steps", cx, |a| {
            if let Some(v) = a.exploded_views.get_mut(i) {
                v.move_step(from, to);
            }
        });
        self.step_edit = None;
        self.explode_progress = None;
        self.reapply_display(cx);
    }

    /// Open the "Explode step" dialog for step `k` of the view in explode
    /// mode (`created`: just made by a drag, live 805; else Edit…, 813).
    pub(super) fn open_step_edit(&mut self, k: usize, created: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.explode else { return };
        let Some(step) = self.assembly(cx).and_then(|a| a.exploded_views.get(i).and_then(|v| v.steps.get(k).cloned())) else { return };
        let units = self.units(cx);
        let rotation = step.rotation_axis.is_some();
        let t = DVec3::from(step.translation) * step.length().signum();
        let base_dir = match step.rotation_axis {
            Some(a) => DVec3::from(a).normalize_or(DVec3::Z),
            None => t.normalize_or(DVec3::Z),
        };
        let base_dir = if step.specify && step.flip { -base_dir } else { base_dir };
        // Live writes angles as "55 deg" (805/810).
        let text = if rotation { noshape_units::format_quantity(Quantity::radians(step.rotation_angle), &units).replace('°', " deg") } else { noshape_units::format_quantity(Quantity::meters(step.length()), &units) };
        let (value, sub) = self.step_value_input(rotation, text, window, cx);
        self.select_only(step.instances.clone());
        self.step_edit = Some(StepEdit {
            view: i,
            step: k,
            created,
            named: !created,
            rotation,
            instances: step.instances.clone(),
            specify: step.specify,
            direction: step.direction.clone(),
            flip: step.flip,
            value,
            lines: step.lines,
            line_refs: step.line_refs.clone(),
            active: 0,
            focus: super::StepFocus::Field,
            base_dir,
            pivot: step.pivot,
            _sub: sub,
        });
        self.update_capture(cx);
        self.reapply_display(cx);
    }

    /// The Distance / Rotation angle field of the "Explode step" dialog:
    /// Onshape's number field (live "Input behaviour outside feature
    /// dialogs"); a commit previews, Enter with nothing new accepts.
    fn step_value_input(&self, rotation: bool, text: String, window: &mut Window, cx: &mut Context<Self>) -> (Entity<crate::quantity_field::QuantityInput>, Subscription) {
        use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
        let units = self.units(cx);
        let variables = self.variable_scope(cx);
        let spec = if rotation { QuantitySpec::quantity(Dim::ANGLE).label("Rotation angle") } else { QuantitySpec::quantity(Dim::LENGTH).label("Distance") };
        let value = cx.new(|cx| {
            let mut q = QuantityInput::new(text, spec, units, window, cx);
            q.set_variables(variables, cx);
            q
        });
        let sub = cx.subscribe_in(&value, window, |this: &mut Self, _, ev: &QuantityEvent, _, cx| match ev {
            QuantityEvent::Committed(_) => {
                if let Some(s) = &mut this.step_edit {
                    s.named = true;
                }
                this.reapply_display(cx);
            }
            QuantityEvent::Enter => this.accept_step_edit(cx),
            _ => {}
        });
        (value, sub)
    }

    /// Which way the open step's arrow points: along the move, on the picked edge as it is now.
    pub(super) fn step_arrow_dir(&self, cx: &App) -> Option<DVec3> {
        let step = self.step_from_edit(cx)?;
        match step.rotation_axis {
            Some(axis) => DVec3::from(axis).try_normalize(),
            None => DVec3::from(step.translation).try_normalize(),
        }
    }

    /// The step as the dialog defines it (None while a value doesn't parse).
    pub(super) fn step_from_edit(&self, cx: &App) -> Option<ExplodeStep> {
        let s = self.step_edit.as_ref()?;
        let stored = self.assembly(cx).and_then(|a| a.exploded_views.get(s.view).and_then(|v| v.steps.get(s.step).cloned()))?;
        let units = self.units(cx);
        let v = s.value.read(cx).value()?;
        // ☑ Specify direction / axis: the picked entity's Z (and, for a
        // rotation, its origin as the pivot).
        let picked = s.specify.then(|| s.direction.as_ref().and_then(|d| self.result.connector_world(d, &units))).flatten();
        let dir = picked.map(|f| f.z()).unwrap_or(s.base_dir);
        let dir = if s.specify && s.flip { -dir } else { dir };
        let mut step = if s.rotation {
            let pivot = picked.map(|f| f.origin.into()).or(s.pivot).unwrap_or_default();
            ExplodeStep::rotate(s.instances.clone(), dir.into(), v, pivot)
        } else {
            ExplodeStep::translate(s.instances.clone(), (dir * v).into())
        };
        if !s.rotation || picked.is_none() {
            step.pivot = if s.rotation { s.pivot } else { None };
        }
        step.name = stored.name;
        step.lines = s.lines;
        step.line_refs = s.line_refs.clone();
        step.specify = s.specify;
        step.direction = s.direction.clone().filter(|_| s.specify);
        step.flip = s.specify && s.flip;
        step.distance = (picked.is_some() && !s.rotation).then_some(v);
        Some(step)
    }

    /// ✓: store the step, with an empty Instances field too (live ex135-rotation s22).
    pub(super) fn accept_step_edit(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &self.step_edit else { return };
        let Some(step) = self.step_from_edit(cx) else { return };
        let (vi, k) = (s.view, s.step);
        // (Its instances selected again: live ex135-specify-direction s27.)
        self.selected = s.instances.clone();
        self.step_edit = None;
        self.edit("Edit : Explode step", cx, |a| {
            if let Some(slot) = a.exploded_views.get_mut(vi).and_then(|v| v.steps.get_mut(k)) {
                *slot = step;
            }
        });
        self.explode_progress = None;
        self.update_capture(cx);
        self.reapply_display(cx);
    }

    /// ✕ / Esc: a step just made by a drag is undone; an edit is dropped.
    pub(super) fn cancel_step_edit(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.step_edit.take() else { return };
        if s.created {
            self.delete_explode_step(s.step, cx);
        }
        self.update_capture(cx);
        self.reapply_display(cx);
    }

    /// A pick while the dialog is open: Instances toggles the instance; the
    /// direction / axis and explode-line fields take the entity.
    pub(super) fn step_edit_pick(&mut self, t: AsmPickTarget, cx: &mut Context<Self>) {
        let Some(s) = &mut self.step_edit else { return };
        let entity = MateConnectorRef::on(t.path[0], t.path[1..].to_vec(), t.reference.clone());
        s.named = true;
        match s.active {
            0 => {
                let top = t.path[0];
                match s.instances.iter().position(|x| *x == top) {
                    Some(i) => {
                        s.instances.remove(i);
                    }
                    None => s.instances.push(top),
                }
            }
            1 => {
                s.direction = Some(entity);
                // (Live ex135-specify-direction s17: on to the explode lines' field.)
                s.active = if s.lines { 2 } else { 0 };
                s.focus = super::StepFocus::Field;
            }
            _ => {
                if !s.line_refs.contains(&entity) {
                    s.line_refs.push(entity);
                }
            }
        }
        self.select_step_field();
        self.reapply_display(cx);
    }

    /// The instances selected with the step dialog open: those of its active field (live ex135-specify-direction s16-26:
    /// none while Direction or the explode lines' field takes picks).
    pub(super) fn select_step_field(&mut self) {
        if let Some(s) = &self.step_edit {
            self.selected = if s.active == 0 { s.instances.clone() } else { Vec::new() };
        }
    }

    /// Click on a step dialog field: it becomes the one picks go to.
    fn step_edit_activate(k: u8, cx: &mut Context<Self>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
            if let Some(s) = &mut this.step_edit {
                s.active = k;
                s.focus = super::StepFocus::Field;
            }
            this.select_step_field();
            this.reapply_display(cx);
            cx.notify();
        })
    }

    /// "Explode step" for a step just dragged, its name from the first change on (a value, a picked instance, a tick: live
    /// hm1227-explode-missing s31, ex135-rotation s16) or when editing one.
    pub(super) fn step_edit_title(&self, cx: &App) -> String {
        let Some(s) = &self.step_edit else { return String::new() };
        if !s.named {
            return "Explode step".into();
        }
        self.explode_view(cx).and_then(|v| v.steps.get(s.step).map(|st| st.display_name(s.step))).unwrap_or_default()
    }

    /// The 220 px "Explode step" dialog (live 805 / 810 / 813,
    /// dom/explode-step-dialog-edit.html).
    pub(super) fn render_step_edit(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(s) = &self.step_edit else { return div().into_any_element() };
        let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let title = self.step_edit_title(cx);
        let (rotation, specify, flipped, lines, active) = (s.rotation, s.specify, s.flip, s.lines, s.active);
        let invalid = s.instances.is_empty();
        let red = noshape_ui::role::danger_fill();
        let entity_name = |r: &MateConnectorRef| {
            let inst = names.get(&r.instance).cloned().unwrap_or_default();
            let kind = match r.reference {
                noshape_model::reference::Reference::Edge(_) => "Edge",
                noshape_model::reference::Reference::Vertex(_) => "Vertex",
                _ => "Face",
            };
            format!("{kind} of {inst}")
        };
        let remove_row = |id: SharedString, label: String, act: std::rc::Rc<dyn Fn(&mut StepEdit)>, cx: &mut Context<Self>| {
            crate::os_ui::query_row(id.clone(), label.clone())
                .child(
                    div()
                        .id(SharedString::from(format!("{id}-x")))
                        .map(crate::os_ui::query_x)
                        .cursor_pointer()
                        .tooltip(crate::ui::tooltip(format!("Delete {label}")))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            if let Some(s) = &mut this.step_edit {
                                act(s);
                                s.named = true;
                                this.selected = s.instances.clone();
                            }
                            this.reapply_display(cx);
                        })),
                )
                .into_any_element()
        };
        let inst_rows: Vec<AnyElement> = s
            .instances
            .clone()
            .into_iter()
            .map(|id| remove_row(SharedString::from(format!("se-i-{}", id.0)), names.get(&id).cloned().unwrap_or_default(), std::rc::Rc::new(move |s: &mut StepEdit| s.instances.retain(|x| *x != id)), cx))
            .collect();
        let dir_rows: Vec<AnyElement> = s.direction.clone().into_iter().map(|d| remove_row("se-dir".into(), entity_name(&d), std::rc::Rc::new(|s: &mut StepEdit| s.direction = None), cx)).collect();
        let line_rows: Vec<AnyElement> = s
            .line_refs
            .clone()
            .into_iter()
            .enumerate()
            .map(|(k, r)| remove_row(SharedString::from(format!("se-l-{k}")), entity_name(&r), std::rc::Rc::new(move |s: &mut StepEdit| {
                if k < s.line_refs.len() {
                    s.line_refs.remove(k);
                }
            }), cx))
            .collect();
        let value = s.value.clone();
        let view = cx.entity();
        let kind_select = div()
            .id("se-kind")
            .w(noshape_ui::row_width(194.))
            .h(noshape_ui::md(26.))
            .px(noshape_ui::spaced(6.))
            .flex()
            .items_center()
            .border_b_1()
            .border_color(noshape_ui::role::border_subtle())
            .map(noshape_ui::choice_box)
            .map(|d| noshape_ui::answering(d, false))
            .cursor_pointer()
            // Live (explode-step-dialog-edit).
            .tooltip(crate::ui::tooltip("Explode step type"))
            .child(h_flex().w_full().child(div().flex_1().text_size(noshape_ui::text_step(14.)).child(if rotation { "Rotation" } else { "Translation" })).child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary())))
            .os_dropdown_menu("se-kind-dd", true, move |mut menu, _, _| {
                for (label, rot) in [("Translation", false), ("Rotation", true)] {
                    let v = view.clone();
                    menu = menu.item(crate::os_menu::OsMenuItem::new(label).on_click(move |_, window, cx| {
                        v.update(cx, |this, cx| {
                            let zero = if rot { "0 deg" } else { "0 mm" };
                            if this.step_edit.as_ref().is_some_and(|s| s.rotation != rot) {
                                // The field's unit changes with the kind.
                                let (value, sub) = this.step_value_input(rot, zero.to_string(), window, cx);
                                if let Some(s) = &mut this.step_edit {
                                    s.rotation = rot;
                                    s.named = true;
                                    s.focus = super::StepFocus::Kind;
                                    s.value = value;
                                    s._sub = sub;
                                }
                            }
                            this.reapply_display(cx);
                        })
                    }));
                }
                menu
            });
        let mut body = v_flex()
            .child(crate::ui_script::mark(div().pt(noshape_ui::spaced(1.5)).pb(noshape_ui::inset(1.5)).child(kind_select), move || format!("dropdown:{}", if rotation { "Rotation" } else { "Translation" })))
            .child(div().mx(noshape_ui::inset(3.)).my(px(noshape_ui::row_gap(4.))).child(crate::os_ui::query_box("se-instances", "Instances", active == 0, inst_rows).on_click(Self::step_edit_activate(0, cx))))
            .child(crate::os_ui::param_checkbox("se-specify", if rotation { "Specify axis" } else { "Specify direction" }, specify).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(s) = &mut this.step_edit {
                    s.specify = !s.specify;
                    s.named = true;
                    s.active = if s.specify { 1 } else { 0 };
                    s.focus = super::StepFocus::Field;
                }
                this.select_step_field();
                this.reapply_display(cx);
            })));
        if specify {
            let flip = div()
                .id("se-flip")
                .flex_none()
                .size(noshape_ui::item_height(26.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
                .map(|d| noshape_ui::pane_flip(d, flipped))
                .tooltip(crate::ui::tooltip("Opposite direction"))
                .child(crate::assets::icon(if flipped { "flip-direction" } else { "flip-direction-opposite" }, 19., cx))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if let Some(s) = &mut this.step_edit {
                        s.flip = !s.flip;
                        s.named = true;
                        s.focus = super::StepFocus::Away;
                    }
                    this.ui.checkbox_focus = Some("");
                    this.reapply_display(cx);
                }));
            let query = crate::os_ui::query_box("se-direction", if rotation { "Axis" } else { "Direction" }, active == 1, dir_rows).on_click(Self::step_edit_activate(1, cx));
            body = body.child(h_flex().mx(noshape_ui::inset(3.)).my(px(noshape_ui::row_gap(4.))).child(div().flex_1().min_w_0().child(query)).child(crate::ui_script::mark_first(flip, || "button:Opposite direction".into())));
        }
        body = body
            .child({
                let label = if rotation { "Rotation angle" } else { "Distance" };
                crate::ui_script::mark(crate::os_ui::param_row_plain(label, value), move || format!("field:{label}"))
            })
            .child(crate::os_ui::param_checkbox("se-lines", "Explode lines", lines).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(s) = &mut this.step_edit {
                    s.lines = !s.lines;
                    s.named = true;
                    if !s.lines && s.active == 2 {
                        s.active = 0;
                    }
                    s.focus = super::StepFocus::Field;
                }
                this.select_step_field();
                this.reapply_display(cx);
            })));
        if lines {
            body = body.child(div().mx(noshape_ui::inset(3.)).my(px(noshape_ui::row_gap(4.))).child(crate::os_ui::query_box("se-line-refs", "Edges, vertices, or faces", active == 2, line_rows).on_click(Self::step_edit_activate(2, cx))));
        }
        v_flex()
            .id("se-dialog")
            .debug_selector(|| "explode-step-dialog".into())
            .occlude()
            // (A press beside its fields takes the keyboard off them: live ex135-two-instances s16.)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                if let Some(s) = &mut this.step_edit {
                    s.focus = super::StepFocus::Away;
                    cx.notify();
                }
            }))
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::narrow_header()
                    .child(noshape_ui::form_title(div()).text_color(if invalid { red } else { noshape_ui::role::text_primary() }).map(|d| if s.named { d.child(crate::ui::user_text(title)) } else { d.child(title) }))
                    .child(
                        div()
                            .id("se-ok")
                            .map(|d| noshape_ui::accept_box(d, false, false))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_step_edit(cx))),
                    )
                    .child(
                        div()
                            .id("se-cancel")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_step_edit(cx))),
                    ),
            )
            .child(body.pb(noshape_ui::spaced(2.)))
            .child(noshape_ui::help_foot(4., true).child(super::props::help_dot("Exploded views")))
            .into_any_element()
    }

    // ------------------------------------------------------------ replace with geometric matching

    /// Replace instances. Mates keep their references: on a replacement
    /// without the same geometry names they fail ("Mate cannot resolve mate
    /// connectors.", live qa5 MT9), they are not re-pointed elsewhere.
    pub(super) fn replace_with_matching(&mut self, id: InstanceId, all: bool, source: InstanceSource, base: String, _old: Arc<AssemblyResult>, cx: &mut Context<Self>) {
        self.edit(&format!("Replace instance : {base}"), cx, |a| {
            a.replace_instance(id, source, &base, all);
        });
        cx.notify();
    }
}

/// Insert › Other documents categories (live assembly/71).
/// How far from a face's point (corner, edge midpoint, centre) a snap-mode drag takes it (live snapmode-1118).
const SNAP_DRAG_REACH_PX: f64 = 51.0;

/// Live (snap-diag-1118, retaken): a dot of the face under the pointer takes the dragged connector within 51 px of it
/// in x and in y (over the top face: 45° up-left at (51, 51), straight up at 50).
pub(super) fn in_snap_reach(point: DVec2, pointer: DVec2) -> bool {
    let d = (point - pointer).abs();
    d.x.max(d.y) <= SNAP_DRAG_REACH_PX
}

/// Puts a subassembly's part at `world`.
fn place_nested(solved: &mut noshape_model::assembly::eval::Solved, path: &[InstanceId], world: &Placement) {
    let Some(holder) = solved.placement(path[0]) else { return };
    let within = placement_to_frame(&holder).inverse().mul(&placement_to_frame(world));
    solved.nested.insert(path.to_vec(), noshape_model::assembly::eval::frame_to_placement(&within));
}

const OTHER_SOURCES: [(&str, &str); 5] = [("Owned by me", "src-owned"), ("Recently opened", "src-recent"), ("Created by me", "src-created"), ("Shared with me", "src-shared"), ("Public", "src-public")];

/// A document opened in Insert › Other documents (live assembly/612–619):
/// its versions (named ones newest first, then Start), the one shown, and
/// that version's Part Studios and assemblies.
#[derive(Clone)]
pub struct OtherDoc {
    pub path: std::path::PathBuf,
    pub name: String,
    pub versions: Vec<crate::derived::VersionChoice>,
    /// Each version's mark in the Version graph (as the History panel's): 0 a dot, 1 a release ▲, 2 a release holding
    /// an obsoletion, 3 a release candidate △.
    pub marks: Vec<u8>,
    /// Microversions in the workspace since its last version.
    pub changes: usize,
    pub version: usize,
    /// The Version graph view replaces the list.
    pub graph: bool,
    /// (tab id, name, is an assembly) of the shown version.
    pub tabs: Vec<(String, String, bool)>,
    /// Its configured Part Studios.
    pub configured: Vec<OtherConfigured>,
    /// Parts of the open Part Studios (tab id, configuration → (body, name)).
    pub parts: HashMap<(String, ConfigValues), Vec<(BodyId, String)>>,
    /// Part Studios the user collapsed (live parity-open-1120 ob-pre-1: open, their parts listed, as it opens).
    pub collapsed: HashSet<String>,
    /// Its released parts and assemblies, newest release first, obsoleted revisions left out.
    pub released: Vec<noshape_drawing_ui::drawing_chooser::Released>,
    /// View released items (▲) replaces the tree (live parity-open-1120 ob).
    pub released_view: bool,
}

/// A configured Part Studio or Assembly of the opened document. Its choices are kept under `slot`, apart from those of a tab of the
/// current document with the same id (a copy, or a version of the current document itself).
#[derive(Clone)]
pub struct OtherConfigured {
    pub slot: TabId,
    pub tab: TabId,
    pub name: String,
    pub inputs: Vec<noshape_model::configuration::ConfigInput>,
}

impl OtherDoc {
    /// Read another document's versions, Onshape style: only versions can be
    /// inserted; the root microversion is the "Start" version.
    fn open(path: &std::path::Path) -> anyhow::Result<Self> {
        let store = noshape_store::Document::open_read_only(path)?;
        let graph = store.graph()?;
        let mut versions: Vec<crate::derived::VersionChoice> = graph.versions.iter().rev().map(|v| crate::derived::VersionChoice { label: v.name.clone(), microversion: v.microversion }).collect();
        if let Some(root) = graph.microversions.iter().find(|m| m.parents.is_empty()) {
            versions.push(crate::derived::VersionChoice { label: store.start_name(), microversion: root.id });
        }
        // Changes since the last version: steps back from the head to a
        // versioned microversion (or the start).
        let marks: HashSet<noshape_store::MicroversionId> = versions.iter().map(|v| v.microversion).collect();
        let parent: HashMap<noshape_store::MicroversionId, Option<noshape_store::MicroversionId>> = graph.microversions.iter().map(|m| (m.id, m.parents.first().copied())).collect();
        let mut at = Some(store.head(store.default_branch()?)?);
        let mut changes = 0;
        while let Some(mv) = at.filter(|mv| !marks.contains(mv)) {
            changes += 1;
            at = parent.get(&mv).copied().flatten();
        }
        let name = store.meta().map(|m| m.name).unwrap_or_else(|_| path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        let at = |s: &str| graph.versions.iter().find(|v| v.id.to_string() == s).map(|v| v.microversion).or_else(|| s.parse().ok());
        let log = store.get_meta(noshape_ops::release::META_KEY).ok().flatten().map(|b| noshape_model::release::ReleaseLog::from_json(&b)).unwrap_or_default();
        let released = noshape_drawing_ui::drawing_chooser::released_items(&log, &at);
        let mark = |id: &str| {
            let packages = log.at_version(id);
            if packages.iter().any(|p| p.kind == noshape_model::release::PackageKind::Obsoletion) {
                2
            } else if !packages.is_empty() {
                1
            } else if log.candidate_at_version(id) {
                3
            } else {
                0
            }
        };
        let mut marks: Vec<u8> = graph.versions.iter().rev().map(|v| mark(&v.id.to_string())).collect();
        marks.resize(versions.len(), 0);
        let mut d = OtherDoc { path: path.to_path_buf(), name, versions, marks, changes, version: 0, graph: false, tabs: Vec::new(), configured: Vec::new(), parts: HashMap::new(), collapsed: HashSet::new(), released, released_view: false };
        d.load_tabs();
        Ok(d)
    }

    fn load_tabs(&mut self) {
        self.parts.clear();
        self.collapsed.clear();
        let snapshot = self.versions.get(self.version).and_then(|v| crate::derived::external_snapshot(&self.path, v.microversion).ok());
        self.configured = snapshot
            .iter()
            .flat_map(|d| &d.tabs)
            .filter_map(|t| {
                let inputs = match &t.content {
                    noshape_model::TabContent::PartStudio(ps) => &ps.configuration.inputs,
                    noshape_model::TabContent::Assembly(a) => &a.configuration.inputs,
                    _ => return None,
                };
                (!inputs.is_empty()).then_some(())?;
                Some(OtherConfigured { slot: slot_of(&self.key(&t.id.to_string())?), tab: t.id, name: t.name.clone(), inputs: inputs.clone() })
            })
            .collect();
        self.tabs = snapshot
            .map(|d| {
                d.tabs
                    .iter()
                    .filter_map(|t| match &t.content {
                        noshape_model::TabContent::PartStudio(_) => Some((t.id.to_string(), t.name.clone(), false)),
                        noshape_model::TabContent::Assembly(_) => Some((t.id.to_string(), t.name.clone(), true)),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
    }

    fn key(&self, tab: &str) -> Option<String> {
        let v = self.versions.get(self.version)?;
        Some(crate::derived::ExternalRef { path: self.path.clone(), microversion: v.microversion, tab: tab.to_string() }.key())
    }

    /// Where the choices of a configured Part Studio are kept.
    fn slot(&self, tab: &str) -> Option<TabId> {
        self.configured.iter().find(|c| c.tab.to_string() == tab).map(|c| c.slot)
    }
}

pub(super) fn slot_of(key: &str) -> TabId {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    TabId(h.finish())
}

impl AssemblyView {
    // ------------------------------------------------------------ insert from another document

    /// Scan the local document library (background) for the Other
    /// documents lists; once per Insert session.
    /// Insert › Other documents' remembered sorts and location (loaded on first use).
    pub(super) fn insert_memory(&mut self) -> &mut noshape_ops::prefs::InsertMemory {
        self.ui.insert_memory.get_or_insert_with(noshape_ops::prefs::InsertMemory::load)
    }

    /// Change what Other documents remembers, saved when it changes.
    fn remember_insert(&mut self, change: impl FnOnce(&mut noshape_ops::prefs::InsertMemory)) {
        let m = self.insert_memory();
        let before = m.clone();
        change(m);
        if *m != before {
            m.save();
        }
    }

    /// A section's Sort menu (live insert-sort-1118): 183 px under its button, right-aligned to it, 27 px rows of
    /// 14 px `#555`, the current sort on `#b2ddf6` with a check. A pick re-sorts and is remembered.
    /// The current document's (live2 asm-dialogs-1119 q-ins-sort): 138 px, Name: A → Z (the default) and Z → A.
    fn render_insert_sort_menu(&self, ix: usize, memory: &noshape_ops::prefs::InsertMemory, cx: &mut Context<Self>) -> AnyElement {
        use noshape_ops::prefs::{DocumentSort, FolderSort};
        let b = self.ui.insert_sort_anchor[ix].get();
        let rows: Vec<(&'static str, bool)> = match ix {
            0 => FolderSort::ALL.iter().map(|s| (s.label(), *s == memory.folders)).collect(),
            1 => DocumentSort::ALL.iter().map(|s| (s.label(), *s == memory.documents)).collect(),
            _ => vec![("Name: A → Z", !memory.current_desc), ("Name: Z → A", memory.current_desc)],
        };
        let w = if ix == 2 { noshape_ui::text_width(138.) } else { noshape_ui::text_width(183.) };
        let mut list = v_flex()
            .id("ins-other-sort-menu")
            .occlude()
            .w(w)
            .py(noshape_ui::spaced(4.))
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_subtle())
            .rounded(px(noshape_ui::t().radius.control))
            .shadow(noshape_ui::popup_shadow(6., 12., 0.2))
            .map(noshape_ui::page_menu)
            .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.ui.insert_sort_menu = None;
                cx.notify();
            }));
        for (k, (label, on)) in rows.into_iter().enumerate() {
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("ins-other-sort-{ix}-{k}")))
                    .h(noshape_ui::md(27.))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(noshape_ui::role::text_label())
                    .cursor_pointer()
                    .when(on, |d| d.bg(noshape_ui::chosen(noshape_ui::role::accent_outline())))
                    .map(noshape_ui::menu_row)
                    .when(!on, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                    .child(div().w(noshape_ui::length::slot_lg()).flex_none().flex().justify_center().children(on.then(|| crate::assets::icon(&icon_path("menu-check"), 14., cx))))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.pick_insert_sort(ix, k);
                        this.insert_search_changed(cx);
                        cx.notify();
                    })),
            );
        }
        deferred(anchored().position(point(b.right() - w, b.bottom() + noshape_ui::menu_gap(1.))).child(list)).with_priority(1).into_any_element()
    }

    /// Row `k` of section `ix`'s Sort menu (0 Folders, 1 Documents): that sort, remembered; the menu closes.
    pub(super) fn pick_insert_sort(&mut self, ix: usize, k: usize) {
        use noshape_ops::prefs::{DocumentSort, FolderSort};
        self.remember_insert(|m| match ix {
            0 => m.folders = FolderSort::ALL.get(k).copied().unwrap_or_default(),
            1 => m.documents = DocumentSort::ALL.get(k).copied().unwrap_or_default(),
            _ => m.current_desc = k == 1,
        });
        self.ui.insert_sort_menu = None;
    }

    fn ensure_other_docs(&mut self, cx: &mut Context<Self>) {
        if self.ui.insert_other_docs.is_some() {
            return;
        }
        self.ui.insert_other_docs = Some(Vec::new());
        cx.spawn(async move |this, cx| {
            let (docs, versions) = cx
                .background_spawn(async {
                    let docs = crate::assembly_hooks::library_docs();
                    // Each document's latest version name (grey under the name).
                    let versions: HashMap<std::path::PathBuf, String> = docs.iter().filter_map(|d| OtherDoc::open(&d.path).ok().and_then(|o| o.versions.first().map(|v| (d.path.clone(), v.label.clone())))).collect();
                    (docs, versions)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.ui.insert_other_docs = Some(docs);
                this.ui.insert_other_versions = versions;
                cx.notify();
            });
        })
        .detach();
    }

    /// "Search or paste URL" › Enter / 🔍: a pasted document path opens that
    /// document, other text lists the documents whose name contains it.
    pub(super) fn search_other_documents(&mut self, text: String, cx: &mut Context<Self>) {
        let path = std::path::PathBuf::from(text.trim_start_matches("file://"));
        if path.extension().is_some_and(|e| e == crate::library::EXT) && path.exists() {
            self.pick_other_document(path, cx);
            return;
        }
        self.ensure_other_docs(cx);
        self.ui.insert_other_doc = None;
        self.ui.insert_other_query = (!text.is_empty()).then_some(text);
        cx.notify();
    }

    /// The Insert dialog's other document in a window of its own (Create version…).
    fn open_other_document(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        if let Err(e) = crate::assembly_hooks::open_document_window(path, self.gpu.clone(), cx) {
            self.message = Some((true, format!("{e:#}")));
            cx.notify();
        }
    }

    pub(super) fn pick_other_document(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        match OtherDoc::open(&path) {
            Ok(d) => self.ui.insert_other_doc = Some(d),
            Err(e) => self.message = Some((true, format!("Could not open {}: {e:#}", path.display()))),
        }
        cx.notify();
    }

    /// Back to the document filters (home) or one level up (‹).
    fn other_docs_back(&mut self, home: bool, window: &mut Window, cx: &mut Context<Self>) {
        // ‹ in a folder of Owned by me goes up one folder.
        if !home
            && self.ui.insert_other_doc.is_none()
            && let Some(dir) = self.ui.insert_other_dir.take()
        {
            let root = docs_root();
            self.ui.insert_other_dir = dir.parent().map(canon_dir).filter(|p| *p != root && p.starts_with(&root));
            cx.notify();
            return;
        }
        if home || self.ui.insert_other_doc.take().is_none() {
            self.ui.insert_other_dir = None;
            self.ui.insert_other_cat = None;
            self.ui.insert_other_query = None;
            self.ui.insert_other_doc = None;
            if let Some(st) = &self.ui.insert_url {
                st.update(cx, |s, cx| s.set_value("", window, cx));
            }
        }
        self.sync_other_placeholder(cx);
        cx.notify();
    }

    /// The search box reads 'Search in "<category>"' inside a category.
    fn sync_other_placeholder(&mut self, cx: &mut Context<Self>) {
        let ph = match self.ui.insert_other_cat {
            Some(c) if self.ui.insert_other_query.is_none() => format!("Search in \"{}\"", OTHER_SOURCES[c].0),
            _ => "Search or paste URL".to_string(),
        };
        self.ui.insert_url_ph = ph.into();
        cx.notify();
    }

    /// The Insert dialog's "Search Part Studios" / "Search assemblies" box;
    /// the placeholder is italic (live 320, 612).
    pub(super) fn insert_search_box(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let st = self.ui.insert_search.as_ref()?;
        // Live 841: the replacement picker's box reads "Search entities or features".
        let ph = if self.picking_replacement() {
            "Search entities or features"
        } else if self.ui.insert_tab == 0 {
            "Search Part Studios"
        } else {
            "Search assemblies"
        };
        // The current document's list and an opened other document's: the Sort button right of the box (28 px, no
        // tooltip; live2 asm-dialogs-1119, Onshape 1.223 rn-1222-1223 ins-other).
        let sort = (matches!(self.ui.insert_source, 0 | 1) && !self.picking_replacement()).then(|| {
            let open = self.ui.insert_sort_menu == Some(2);
            let probe = self.ui.insert_sort_anchor[2].clone();
            div()
                .id("ins-cur-sort")
                .debug_selector(|| "ins-cur-sort".into())
                .relative()
                .flex_none()
                .size(noshape_ui::item_height(28.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .cursor_pointer()
                .when(open, |d| d.bg(noshape_ui::role::accent_soft()).border_1().border_color(noshape_ui::role::border_related()))
                .when(!open, |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band()))))
                .map(|d| noshape_ui::page_toggle(d, open))
                .child(crate::assets::icon(&icon_path("tm-sort"), 20., cx))
                .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.ui.insert_sort_menu = if this.ui.insert_sort_menu == Some(2) { None } else { Some(2) };
                    cx.notify();
                }))
        });
        let menu = self.ui.insert_memory.as_ref().filter(|_| sort.is_some() && self.ui.insert_sort_menu == Some(2)).map(|m| self.render_insert_sort_menu(2, m, cx));
        crate::ui::ensure_placeholder(st, ph, cx);
        let clear = (!st.read(cx).value().is_empty()).then(|| insert_search_clear(cx));
        let field = if noshape_ui::floating() {
            crate::os_ui::search_field_with(st, clear, cx)
        } else {
            let input = crate::os_ui::input_h(Input::new(st), f32::from(noshape_ui::item_height(30.)));
            input.text_size(noshape_ui::text_step(12.)).pl(noshape_ui::spaced(5.)).map(noshape_ui::input_box).when_some(clear, |i, clear| i.suffix(clear)).into_any_element()
        };
        Some(
            h_flex()
                .pt(noshape_ui::spaced(6.))
                .px(px(noshape_ui::side_room(6.)))
                .pb(noshape_ui::spaced(6.))
                .gap(noshape_ui::between(6.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .child(crate::ui_script::mark(div().child(field), move || format!("field:{ph}"))),
                )
                .children(sort)
                .children(menu)
                .into_any_element(),
        )
    }

    /// Collapse or expand a Part Studio of the opened document.
    fn expand_other_studio(&mut self, tab: String, cx: &mut Context<Self>) {
        let Some(d) = &mut self.ui.insert_other_doc else { return };
        if !d.collapsed.remove(&tab) {
            d.collapsed.insert(tab);
        }
        cx.notify();
    }

    /// Read an open Part Studio's parts of the opened document in a configuration (background), once.
    fn load_other_parts(&mut self, tab: String, config: ConfigValues, cx: &mut Context<Self>) {
        let Some(d) = &mut self.ui.insert_other_doc else { return };
        let at = (tab, config);
        if d.parts.contains_key(&at) {
            return;
        }
        let Some(key) = d.key(&at.0) else { return };
        d.parts.insert(at.clone(), Vec::new());
        let config = at.1.clone();
        let evaluator = self.evaluator.clone();
        cx.spawn(async move |this, cx| {
            let parts: Vec<(BodyId, String)> = cx
                .background_spawn(async move { evaluator.lock().external_studio(&key, &config).map(|(_, r)| r.display.bodies.iter().filter(|b| matches!(b.kind, BodyKind::Solid | BodyKind::Surface) && !b.hidden).map(|b| (b.id.clone(), b.name.clone())).collect()).unwrap_or_default() })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if let Some(d) = &mut this.ui.insert_other_doc {
                    d.parts.insert(at, parts);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Insert › Other documents (live assembly/610–619): the search row, then
    /// the categories, a category's documents, search results, or the opened
    /// document (version header, Part Studios | Assemblies, its tree or the
    /// Version graph).
    pub(super) fn render_insert_other(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let blue = noshape_ui::role::accent_fill();
        // The last location, as remembered across closing the app (live insert-sort-1118: Other documents reopens where
        // it was after a reload), then kept as it changes.
        if self.ui.insert_memory.is_none() {
            let m = self.insert_memory().clone();
            if self.ui.insert_other_cat.is_none() && self.ui.insert_other_query.is_none() && self.ui.insert_other_doc.is_none() {
                self.ui.insert_other_cat = m.category.filter(|c| *c < OTHER_SOURCES.len());
                self.ui.insert_other_dir = m.folder.filter(|d| self.ui.insert_other_cat == Some(0) && d.is_dir());
                self.sync_other_placeholder(cx);
            }
        }
        let (at_cat, at_dir) = (self.ui.insert_other_cat, self.ui.insert_other_dir.clone());
        self.remember_insert(|m| {
            m.category = at_cat;
            m.folder = at_dir;
        });
        if (self.ui.insert_other_cat.is_some() || self.ui.insert_other_query.is_some()) && self.ui.insert_other_docs.is_none() {
            self.ensure_other_docs(cx);
        }
        let mut col = v_flex().flex_none();
        let searching = self.ui.insert_other_query.is_some();
        let has_text = self.ui.insert_url.as_ref().is_some_and(|s| !s.read(cx).value().trim().is_empty());
        let header_btn = |id: &'static str, icon: &'static str, tip: SharedString| {
            // Live 611: dark `#333` home and ‹ (back) glyphs.
            noshape_ui::icon_tool(div().id(id).size(noshape_ui::md(30.)).rounded(px(noshape_ui::t().radius.control)), true, false, [noshape_ui::role::surface_band(); 2]).tooltip(crate::ui::tooltip(tip)).child(crate::ui::glyph(icon, if icon == "ui-chevron-left" { 16. } else { 20. }, noshape_ui::role::text_primary()))
        };
        // The opened document: home · ‹ · name / ⑂ version, Create version…,
        // Version graph; Part Studios | Assemblies; search; tree.
        if let Some(d) = self.ui.insert_other_doc.clone() {
            let back_tip = self.ui.insert_other_query.as_ref().map(|q| format!("Results for \"{q}\"")).or_else(|| self.ui.insert_other_cat.map(|c| OTHER_SOURCES[c].0.to_string())).unwrap_or_else(|| "Go to document filters".into());
            let version = d.versions.get(d.version).map(|v| v.label.clone()).unwrap_or_default();
            let square = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, cx: &App| {
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .size(noshape_ui::item_height(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_control())
                    .cursor_pointer()
                    .when(on, |d| d.bg(noshape_ui::role::surface_band()))
                    .when(!on || !noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
                    .map(|d| noshape_ui::pane_switch(d, on))
                    .child(crate::assets::icon(&icon_path(icon), 20., cx))
                    .tooltip(crate::ui::tooltip(tip))
            };
            col = col.child(
                h_flex()
                    .h(noshape_ui::lg(40.))
                    .px(px(noshape_ui::side_room(5.)))
                    .joined().gap(noshape_ui::between(3.))
                    .map(|d| noshape_ui::document_row_over_line(d, noshape_ui::side_room(0.), noshape_ui::role::surface_well()))
                    .child(header_btn("ins-other-home", "home", "Go to document filters".into()).on_click(cx.listener(|this, _: &ClickEvent, w, cx| this.other_docs_back(true, w, cx))))
                    .child(header_btn("ins-other-back", "ui-chevron-left", back_tip.into()).on_click(cx.listener(|this, _: &ClickEvent, w, cx| this.other_docs_back(false, w, cx))))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).line_height(noshape_ui::text_line(19.)).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(d.name.clone())))
                            .child(h_flex().gap(noshape_ui::room(3.5)).opacity(noshape_ui::muted(0.5)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(16.)).child(crate::ui::glyph("branch", 10., noshape_ui::role::text_primary())).child(crate::ui::user_text(version))),
                    )
                    .child(square("ins-other-released", "legend-release", "View released items", d.released_view, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.ui.insert_other_doc {
                            d.released_view = !d.released_view;
                            d.graph = false;
                        }
                        cx.notify();
                    })))
                    .child(square("ins-other-create-version", "version", "Create version…", false, cx).on_click({
                        let path = d.path.clone();
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.open_other_document(path.clone(), cx))
                    }))
                    .child(square("ins-other-graph", "version-graph", "Version graph", d.graph, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.ui.insert_other_doc {
                            d.graph = !d.graph;
                            d.released_view = false;
                        }
                        cx.notify();
                    }))),
            );
            if d.graph {
                // Version graph: the legend's two rows (Workspace · Version, Release candidate · Release), then Main
                // (not selectable) and the versions, a release's on a solid ▲ (live 613, 618; parity-open-1120 ob-pre-2):
                // a 2 px line, the first version's dot over a root tick.
                let legend_row = |a: (&'static str, &'static str), b: (&'static str, &'static str), cx: &App| {
                    let item = |(icon, label): (&'static str, &'static str), cx: &App| h_flex().gap(noshape_ui::between(2.)).child(crate::assets::icon(&icon_path(icon), 16., cx)).child(label);
                    h_flex().h(noshape_ui::lg(40.)).pl(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_primary()).map(|d| noshape_ui::line_below(d, noshape_ui::role::surface_well())).child(item(a, cx)).child(item(b, cx))
                };
                col = col
                    .child(legend_row(("legend-workspace", "Workspace"), ("legend-version", "Version"), cx))
                    .child(legend_row(("legend-release-candidate-pin", "Release candidate"), ("legend-release-pin", "Release"), cx));
                let node = |hollow: bool, last: bool, root: bool, mark: u8| {
                    let dot = match mark {
                        // A candidate's △ white inside, over the line.
                        3 => div().relative().size(noshape_ui::length::glyph_md()).child(div().absolute().child(crate::ui::glyph("legend-release", 14., noshape_ui::role::surface_panel()))).child(div().absolute().child(crate::ui::glyph("legend-release-candidate", 14., blue))),
                        1 | 2 => div().child(crate::ui::glyph("legend-release", 14., blue)),
                        _ => div().size(noshape_ui::dot(if hollow { 14. } else { 10. })).rounded(noshape_ui::round()).border(noshape_ui::strong_line()).border_color(blue).bg(if hollow { noshape_ui::role::surface_panel() } else { blue }),
                    };
                    div()
                        .w(noshape_ui::text_width(140.))
                        .h_full()
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(div().absolute().left(noshape_ui::spaced(69.)).w(noshape_ui::strong_line()).top(noshape_ui::spaced(if hollow { 18. } else { 0. })).bottom(noshape_ui::spaced(if root { 11. } else if last { 18. } else { 0. })).bg(blue))
                        .when(root, |d| d.child(div().debug_selector(|| "ins-other-root".into()).absolute().left(noshape_ui::spaced(64.)).w(noshape_ui::spaced(12.)).top(noshape_ui::text_line(25.)).h(noshape_ui::strong_line()).bg(blue)))
                        .child(dot)
                };
                col = col.child(h_flex().h(noshape_ui::md(36.)).child(node(true, d.versions.is_empty(), false, 0)).child(div().flex_1().text_size(noshape_ui::text_step(13.33)).italic().text_color(noshape_ui::role::text_hint()).child(noshape_store::DEFAULT_BRANCH_NAME)));
                let n = d.versions.len();
                for (i, v) in d.versions.iter().enumerate() {
                    let on = i == d.version;
                    col = col.child(
                        h_flex()
                            .id(SharedString::from(format!("ins-other-v-{i}")))
                            .h(noshape_ui::md(36.))
                            .cursor_pointer()
                            .when(on, |r| r.bg(noshape_ui::chosen(noshape_ui::role::accent_outline())))
                            .map(noshape_ui::list_item)
                            .when(!on, |r| r.hover(|r| r.bg(noshape_ui::role::state_hover())))
                            .debug_selector(move || format!("ins-other-v-{i}"))
                            .child(node(false, i + 1 == n, i + 1 == n, d.marks.get(i).copied().unwrap_or(0)))
                            .child(div().flex_1().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(v.label.clone())))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(d) = &mut this.ui.insert_other_doc {
                                    d.version = i;
                                    d.graph = false;
                                    d.load_tabs();
                                }
                                cx.notify();
                            })),
                    );
                }
                return col.into_any_element();
            }
            let tab = self.ui.insert_tab;
            let dtab = |id: &'static str, label: &'static str, ix: u8, cx: &mut Context<Self>| {
                let on = tab == ix;
                div()
                    .id(id)
                    .w(noshape_ui::text_width(150.))
                    .h(noshape_ui::md(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(noshape_ui::text_step(12.))
                    .cursor_pointer()
                    .text_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_primary() })
                    .when(on, |d| d.font_weight(noshape_ui::medium()).border_b_2().border_color(noshape_ui::role::accent_fill()))
                    .map(|d| noshape_ui::pane_tab(d, on))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.ui.insert_tab = ix;
                        cx.notify();
                    }))
            };
            col = col.child(h_flex().h(noshape_ui::md(32.)).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well())).map(|d| noshape_ui::tabs_at(d, noshape_ui::side_room(0.))).child(dtab("ins-other-ps", "Part Studios", 0, cx)).child(dtab("ins-other-asm", "Assemblies", 1, cx)));
            if let Some(b) = self.insert_search_box(cx) {
                col = col.child(b);
            }
            if d.released_view {
                return self.render_other_released(col, &d, tab, cx);
            }
            // The Part Studios' type filters, "Insert entire Part Studio as rigid" at the right (live parity-open-1120
            // ob-pre-1: Parts on, Sketches; the Current document tab's toggles).
            let (fp, fk) = (self.ui.insert_filter.0, self.ui.insert_sketches);
            if tab == 0 {
                col = col.child(
                    filter_bar()
                        .child(type_filter("ins-other-f-parts", "part", "Parts", fp, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.insert_filter.0 = !this.ui.insert_filter.0;
                            cx.notify();
                        })))
                        .child(type_filter("ins-other-f-sketch", "insert-sketches", "Sketches", fk, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.insert_sketches = !this.ui.insert_sketches;
                            cx.notify();
                        })))
                        .child(div().flex_1())
                        .child(type_filter("ins-other-rigid", "insert-rigid", "Insert entire Part Studio as rigid", self.insert_rigid, cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.insert_rigid = !this.insert_rigid;
                            cx.notify();
                        }))),
                );
            }
            // (No other document's sketches are listed: Sketches alone shows the Part Studios only.)
            let show_parts = fp || !fk;
            // Unversioned work in the document (live 612).
            if d.changes > 0 {
                let path = d.path.clone();
                col = col.child(
                    v_flex()
                        .mx(noshape_ui::spaced(4.))
                        .mb(noshape_ui::spaced(4.))
                        .p(noshape_ui::spaced(4.))
                        .rounded(noshape_ui::corner(5.25))
                        .border_1()
                        .border_color(noshape_ui::role::accent_outline())
                        .bg(noshape_ui::role::accent_soft())
                        .map(noshape_ui::page_notice)
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(noshape_ui::role::text_action())
                        .child(div().px(noshape_ui::spaced(1.)).child(if d.changes == 1 { "1 change since the last version.".to_string() } else { format!("{} changes since the last version.", d.changes) }))
                        .child(
                            div()
                                .id("ins-other-create-link")
                                .pt(noshape_ui::spaced(24.))
                                .pb(noshape_ui::spaced(3.))
                                .flex()
                                .justify_center()
                                .font_weight(noshape_ui::semibold())
                                .underline()
                                .cursor_pointer()
                                .child(format!("Create a version in {}.", d.name))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.open_other_document(path.clone(), cx))),
                        ),
                );
            }
            let query = self.ui.insert_query.trim().to_lowercase();
            let desc = self.ui.insert_memory.as_ref().is_some_and(|m| m.current_desc);
            let tabs = sort_by_name(d.tabs.iter().filter(|t| t.2 == (tab == 1) && (query.is_empty() || t.1.to_lowercase().contains(&query))).cloned().collect(), |t| &t.1, desc);
            if tabs.is_empty() {
                col = col.child(div().pl(noshape_ui::spaced(10.)).h(noshape_ui::md(28.)).flex().items_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(if tab == 0 { "No Part Studios available." } else { "No Assemblies available." }));
            }
            // Pictures of the shown Part Studios and their parts (as the
            // Current document tab's), rendered in the background.
            for (t, _, is_asm) in &tabs {
                if let (false, Some(k)) = (*is_asm, d.key(t)) {
                    let config = d.slot(t).map(|s| self.insert_config_of(s)).unwrap_or_default();
                    self.request_external_thumbs(k, config.clone(), cx);
                    if !d.collapsed.contains(t) {
                        self.load_other_parts(t.clone(), config, cx);
                    }
                }
            }
            // (A row stays untinted while the pointer is on its configuration button, as in the current document.)
            let quiet = d.configured.iter().find(|c| self.ui.insert_cfg_btn_hover == Some(c.slot)).map(|c| (format!("ins-other-s-{}", c.tab), format!("ins-other-a-{}", c.tab)));
            let item_row = |id: SharedString, indent: f32, expander: Option<AnyElement>, icon: &'static str, thumb: Option<Arc<RenderImage>>, name: String, cx: &App| {
                let quiet = quiet.as_ref().is_some_and(|(s, a)| s == id.as_ref() || a == id.as_ref());
                let selector = format!("ins-other-row {name}");
                h_flex()
                    .id(id)
                    .debug_selector(move || selector)
                    .flex_none()
                    .h(noshape_ui::lg(40.))
                    .pl(noshape_ui::spaced(4. + indent))
                    .cursor_pointer()
                    .map(noshape_ui::list_item)
                    .when(!quiet, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                    .child(div().w(noshape_ui::spaced(14.)).h_full().flex_none().flex().items_center().children(expander))
                    .child(div().w(noshape_ui::text_width(70.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(match thumb {
                        Some(img) => gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                        None => crate::assets::icon(&icon_path(icon), 28., cx).into_any_element(),
                    }))
                    .child(div().flex_1().min_w_0().pl(noshape_ui::spaced(4.)).truncate().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::light()).child(crate::ui::user_text(name)))
            };
            for (t, name, is_asm) in tabs {
                let key = d.key(&t);
                if is_asm {
                    let (k2, n2) = (key.clone(), name.clone());
                    let slot = d.slot(&t);
                    let config = slot.map(|s| self.insert_config_of(s)).unwrap_or_default();
                    let cfg_button = slot.and_then(|s| self.insert_config_button(s, false, cx));
                    col = col.child(item_row(SharedString::from(format!("ins-other-a-{t}")), 0., None, "sub-assembly", None, name, cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(k) = k2.clone() {
                            this.insert_external_assembly(k, config.clone(), n2.clone(), cx);
                        }
                    })).children(cfg_button.map(|b| h_flex().flex_none().pr(noshape_ui::between(3.5)).child(b))));
                    if let Some(el) = slot.and_then(|s| self.render_insert_config(s, window, cx)) {
                        col = col.child(div().pl(noshape_ui::spaced(50.)).pr(noshape_ui::room(7.)).child(el));
                    }
                    continue;
                }
                let open = !d.collapsed.contains(&t);
                let t2 = t.clone();
                let expander = div()
                    .id(SharedString::from(format!("ins-other-x-{t}")))
                    .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 10., noshape_ui::role::text_primary()))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        this.expand_other_studio(t2.clone(), cx);
                    }))
                    .into_any_element();
                let (k2, n2) = (key.clone(), name.clone());
                let slot = d.slot(&t);
                let config = slot.map(|s| self.insert_config_of(s)).unwrap_or_default();
                let studio_thumb = key.as_deref().and_then(|k| self.external_thumb(k, &config, None));
                let cfg_button = slot.and_then(|s| self.insert_config_button(s, false, cx));
                let c2 = config.clone();
                col = col.child(item_row(SharedString::from(format!("ins-other-s-{t}")), 0., Some(expander), "part-studio", studio_thumb, name, cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(k) = k2.clone() {
                        this.insert_external(k, None, c2.clone(), n2.clone(), cx);
                    }
                })).children(cfg_button.map(|b| h_flex().flex_none().pr(noshape_ui::between(3.5)).child(b))));
                // (Live hm1227-asm-insert-otherdoc-config: as in the current document, above the parts.)
                if open && let Some(el) = slot.and_then(|s| self.render_insert_config(s, window, cx)) {
                    col = col.child(div().pl(noshape_ui::spaced(50.)).pr(noshape_ui::room(7.)).child(el));
                }
                if open && show_parts && !slot.is_some_and(|s| self.insert_waits(s)) {
                    for (i, (b, pname)) in d.parts.get(&(t.clone(), config.clone())).cloned().unwrap_or_default().into_iter().enumerate() {
                        let k3 = key.clone();
                        let n3 = pname.clone();
                        let part_thumb = key.as_deref().and_then(|k| self.external_thumb(k, &config, Some(&b)));
                        let c3 = config.clone();
                        let row = item_row(SharedString::from(format!("ins-other-p-{t}-{i}")), 14., None, "part", part_thumb, pname, cx);
                        col = col.child(Self::insert_part_row(row, slot, cx, move |this, cx| {
                            if let Some(k) = k3.clone() {
                                this.insert_external(k, Some(b.clone()), c3.clone(), n3.clone(), cx);
                            }
                        }));
                    }
                }
            }
            return col.into_any_element();
        }
        // The search row: funnel (blue while showing results), the field
        // and the 🔍 button.
        col = col.child(
            h_flex()
                .h(noshape_ui::lg(39.))
                .pt(noshape_ui::spaced(6.))
                .px(noshape_ui::spaced(6.))
                .child(div().id("ins-doc-filters").w(noshape_ui::text_width(32.)).h(noshape_ui::md(30.)).flex_none().flex().items_center().justify_center().child(crate::ui::glyph("filter", 20., if searching { blue } else { noshape_ui::role::text_secondary() })).tooltip(crate::ui::tooltip("Show advanced search options")))
                .child(
                    div()
                        .id("ins-doc-url")
                        .tooltip(crate::ui::tooltip("Type and press enter to search"))
                        .ml(noshape_ui::spaced(6.))
                        .flex_1()
                        .h(noshape_ui::item_height(30.))
                        .rounded_l(px(noshape_ui::t().radius.control))
                        .border_1()
                        .border_color(noshape_ui::role::border_field())
                        .map(noshape_ui::input_box)
                        .relative()
                        .children(self.ui.insert_url.clone().map(|st| crate::ui_script::mark(div().child(crate::os_ui::cleared(crate::ui::input_with_placeholder(&st, self.ui.insert_url_ph.clone(), cx).appearance(false).text_size(noshape_ui::text_step(13.33)).h(noshape_ui::item_height(28.)).pl(noshape_ui::typed_side(7.)))), || "field:Search or paste URL".to_string()))),
                )
                .child(
                    div()
                        .id("ins-other-search")
                        .w(noshape_ui::text_width(34.))
                        .h(noshape_ui::item_height(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_r(px(noshape_ui::t().radius.control))
                        .border_1()
                        .border_l_0()
                        .border_color(if has_text { noshape_ui::role::border_related() } else { noshape_ui::role::surface_band() })
                        .map(|d| noshape_ui::pane_push(d, true))
                        .cursor_pointer()
                        .child(crate::ui::glyph("search", 20., if has_text { blue } else { noshape_ui::role::border_field() }))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            let text = this.ui.insert_url.as_ref().map(|s| s.read(cx).value().trim().to_string()).unwrap_or_default();
                            this.search_other_documents(text, cx);
                            this.sync_other_placeholder(cx);
                        })),
                ),
        );
        let listing = self.ui.insert_other_query.clone().map(|q| (None, Some(q))).or_else(|| self.ui.insert_other_cat.map(|c| (Some(c), None)));
        let Some((cat, query)) = listing else {
            // Top level: the categories (32 px rows, 20 px icons).
            for (i, (label, icon)) in OTHER_SOURCES.iter().enumerate() {
                // (The runner's target: `list_row:<source>`, qa session-asm-1119.)
                col = col.child(crate::ui_script::mark(
                    h_flex()
                        .id(SharedString::from(format!("ins-other-cat-{i}")))
                        // Live 610: the list starts 9 px lower.
                        .when(i == 0, |d| d.mt(noshape_ui::spaced(9.)))
                        .h(noshape_ui::md(32.))
                        .pl(noshape_ui::spaced(16.))
                        .gap(noshape_ui::between(6.))
                        .cursor_pointer()
                        .text_size(noshape_ui::text_step(14.67))
                        .text_color(noshape_ui::role::text_primary())
                        .map(noshape_ui::list_item)
                        .hover(|d| d.bg(noshape_ui::role::state_hover()))
                        .child(crate::assets::icon(&icon_path(icon), 20., cx))
                        .child(div().truncate().child(label.to_string()))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ensure_other_docs(cx);
                            this.ui.insert_other_cat = Some(i);
                            this.sync_other_placeholder(cx);
                            cx.notify();
                        })),
                    move || format!("list_row:{label}"),
                ));
            }
            return col.into_any_element();
        };
        // A category: home · ‹ · its name (live 611).
        if let Some(c) = cat {
            col = col.child(
                h_flex()
                    .h(noshape_ui::md(36.))
                    .pl(noshape_ui::spaced(2.))
                    .joined()
                    .gap(noshape_ui::between(3.))
                    .map(|d| noshape_ui::line_below(d, noshape_ui::role::surface_well()))
                    .child(header_btn("ins-other-home", "home", "Go to document filters".into()).on_click(cx.listener(|this, _: &ClickEvent, w, cx| this.other_docs_back(true, w, cx))))
                    .child(header_btn("ins-other-back", "ui-chevron-left", "Filters".into()).on_click(cx.listener(|this, _: &ClickEvent, w, cx| this.other_docs_back(false, w, cx))))
                    .child(div().pl(noshape_ui::spaced(3.)).text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(match (&self.ui.insert_other_dir, c) {
                        (Some(dir), 0) => dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                        _ => OTHER_SOURCES[c].0.to_string(),
                    })),
            );
        }
        let me = self.doc.read(cx).session.path.clone();
        let loading = self.ui.insert_other_docs.as_ref().is_none_or(|d| d.is_empty()) && self.ui.insert_other_versions.is_empty();
        let mut docs: Vec<crate::library::DocEntry> = self.ui.insert_other_docs.clone().unwrap_or_default().into_iter().filter(|d| !d.trashed && !d.broken && d.path != me).collect();
        let q = query.as_ref().map(|q| q.to_lowercase());
        let memory = self.insert_memory().clone();
        match (cat, &q) {
            // Local documents are all the user's own; nothing is shared or public.
            (Some(3 | 4), _) => docs.clear(),
            (Some(1), _) => docs.retain(|d| d.recent_rank.is_some()),
            (_, Some(q)) => docs.retain(|d| d.name.to_lowercase().contains(q.as_str())),
            _ => {}
        }
        // A location's list (not search results) in live's sections, each with its Sort menu (live insert-sort-1118).
        if q.is_none() {
            sort_documents(&mut docs, memory.documents);
        } else {
            docs.sort_by_key(|d| std::cmp::Reverse(d.modified));
        }
        let menu = self.ui.insert_sort_menu;
        let closed = self.ui.insert_sections_closed;
        let section = |ix: usize, title: &'static str, icon: AnyElement, cx: &mut Context<Self>| {
            let probe = self.ui.insert_sort_anchor[ix].clone();
            h_flex()
                .h(noshape_ui::md(36.))
                .pl(noshape_ui::spaced(8.))
                .pr(noshape_ui::spaced(6.))
                .joined()
                .gap(noshape_ui::between(6.))
                .child(
                    div()
                        .id(SharedString::from(format!("ins-other-sec-{ix}")))
                        .cursor_pointer()
                        .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(!closed[ix], crate::ui::glyph(if closed[ix] { "chevron-right" } else { "chevron-down" }, 12., noshape_ui::role::text_primary()))))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.insert_sections_closed[ix] = !this.ui.insert_sections_closed[ix];
                            cx.notify();
                        })),
                )
                .child(icon)
                .child(div().flex_1().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(title))
                .child(
                    div()
                        .id(SharedString::from(format!("ins-other-sort-{ix}")))
                        .relative()
                        .size(noshape_ui::item_height(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(noshape_ui::t().radius.control))
                        .cursor_pointer()
                        .when(menu == Some(ix), |d| d.bg(noshape_ui::role::accent_soft()).border_1().border_color(noshape_ui::role::border_related()))
                        .when(menu != Some(ix), |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band()))))
                        .map(|d| noshape_ui::page_toggle(d, menu == Some(ix)))
                        .tooltip(crate::ui::tooltip("Sort"))
                        .child(crate::assets::icon(&icon_path("tm-sort"), 20., cx))
                        .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.insert_sort_menu = if this.ui.insert_sort_menu == Some(ix) { None } else { Some(ix) };
                            cx.notify();
                        })),
                )
        };
        // Owned by me (live 611; insert-sort-1118's company location): Folders (a click opens one), then the documents
        // at that level.
        if cat == Some(0) && q.is_none() {
            let root = docs_root();
            let outside: Vec<std::path::PathBuf> = crate::assembly_hooks::watched_folders().into_iter().map(|f| canon_dir(&f)).filter(|f| !f.starts_with(&root) && f.is_dir()).collect();
            let here = self.ui.insert_other_dir.clone();
            let mut dirs: Vec<std::path::PathBuf> = match &here {
                Some(dir) => crate::assembly_hooks::subfolders(dir),
                None => crate::assembly_hooks::subfolders(&root).into_iter().chain(outside.iter().cloned()).collect(),
            };
            sort_folders(&mut dirs, memory.folders);
            docs.retain(|d| {
                let f = canon_dir(d.folder());
                match &here {
                    Some(dir) => f == *dir,
                    // The top level: documents in the documents folder itself,
                    // and those outside every listed folder.
                    None => f == root || (!f.starts_with(&root) && !outside.iter().any(|o| f.starts_with(o))),
                }
            });
            col = col.child(section(0, "Folders", crate::ui::glyph("folder", 18., noshape_ui::role::text_primary()).into_any_element(), cx));
            if !closed[0] && dirs.is_empty() {
                // (Live: a grey folder picture over "No folders found.")
                col = col.child(v_flex().h(noshape_ui::text_line(150.)).items_center().justify_center().gap(noshape_ui::between(16.)).child(crate::ui::glyph("folder", 80., noshape_ui::role::border_divider())).child(noshape_ui::empty_line(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary())).child("No folders found.")));
            }
            for (i, dir) in dirs.into_iter().enumerate().filter(|_| !closed[0]) {
                let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                col = col.child(
                    h_flex()
                        .id(SharedString::from(format!("ins-other-dir-{i}")))
                        .h(noshape_ui::xl(52.))
                        .pl(noshape_ui::spaced(2.))
                        .cursor_pointer()
                        .map(noshape_ui::list_item)
                        .hover(|d| d.bg(noshape_ui::role::state_hover()))
                        .child(div().w(noshape_ui::text_width(74.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(crate::ui::glyph("folder", 28., noshape_ui::role::text_hint())))
                        .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(name)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.insert_other_dir = Some(dir.clone());
                            cx.notify();
                        })),
                );
            }
        }
        if q.is_none() {
            col = col.child(section(1, "Documents", crate::assets::icon(&icon_path("document"), 18., cx).into_any_element(), cx));
            if closed[1] {
                docs.clear();
            }
        }
        if let Some(ix) = menu.filter(|ix| q.is_none() && *ix < 2) {
            col = col.child(self.render_insert_sort_menu(ix, &memory, cx));
        }
        if docs.is_empty() && !loading && !(q.is_none() && closed[1]) {
            col = col.child(noshape_ui::empty_line(div().pl(noshape_ui::spaced(10.)).h(noshape_ui::md(28.)).flex().items_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary())).child("No documents found"));
        }
        for (i, d) in docs.into_iter().enumerate() {
            let path = d.path.clone();
            let thumb = match d.thumbnail.clone() {
                Some(img) => gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                None => crate::assets::icon(&icon_path("document"), 32., cx).into_any_element(),
            };
            // Search results: the matched text in blue (live 615).
            let name_el = match q.as_ref().and_then(|q| d.name.to_lowercase().find(q.as_str()).map(|at| (at, q.len()))) {
                Some((at, len)) if d.name.is_char_boundary(at) && d.name.is_char_boundary(at + len) => h_flex()
                    .child(crate::ui::user_text(d.name[..at].to_string()))
                    .child(div().text_color(blue).child(crate::ui::user_text(d.name[at..at + len].to_string())))
                    .child(crate::ui::user_text(d.name[at + len..].to_string()))
                    .into_any_element(),
                _ => div().child(crate::ui::user_text(d.name.clone())).into_any_element(),
            };
            let version = self.ui.insert_other_versions.get(&d.path).cloned();
            let row_name = d.name.clone();
            col = col.child(crate::ui_script::mark(
                h_flex()
                    .id(SharedString::from(format!("ins-other-doc-{i}")))
                    .h(noshape_ui::xl(52.))
                    .pl(noshape_ui::spaced(2.))
                    .cursor_pointer()
                    .map(noshape_ui::list_item)
                    .hover(|d| d.bg(noshape_ui::role::state_hover()))
                    .tooltip(crate::ui::tooltip(match &version {
                        Some(v) => format!("{} -- {v}", d.name),
                        None => d.name.clone(),
                    }))
                    .child(div().w(noshape_ui::text_width(74.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(thumb))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).line_height(noshape_ui::text_line(19.)).text_color(noshape_ui::role::text_primary()).child(name_el))
                            .children(version.map(|v| div().opacity(noshape_ui::muted(0.5)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(16.)).text_color(noshape_ui::role::text_primary()).child(v))),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.pick_other_document(path.clone(), cx))),
                move || format!("list_row:{row_name}"),
            ));
        }
        col.into_any_element()
    }

    /// Insert the parts (or the whole Part Studio, rigid) of an external Part Studio.
    /// View released items (live parity-open-1120 ob): the document's released parts (Part Studios tab) or assemblies,
    /// each "name [part number] (revision)" with the solid ▲ of a release, inserted at the version and in the configuration it
    /// was released in (live: a released configuration is a row of its own).
    fn render_other_released(&mut self, mut col: Div, d: &OtherDoc, tab: u8, cx: &mut Context<Self>) -> AnyElement {
        let query = self.ui.insert_query.trim().to_lowercase();
        let items: Vec<_> = d.released.iter().filter(|r| r.assembly == (tab == 1) && (query.is_empty() || r.name.to_lowercase().contains(&query))).cloned().collect();
        if items.is_empty() {
            col = col.child(div().pl(noshape_ui::spaced(10.)).h(noshape_ui::md(28.)).flex().items_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(if tab == 0 { "No Part Studios found." } else { "No Assemblies found." }));
        }
        for (i, r) in items.into_iter().enumerate() {
            let key = crate::derived::ExternalRef { path: d.path.clone(), microversion: r.microversion, tab: r.tab.to_string() }.key();
            if !r.assembly {
                self.request_external_thumbs(key.clone(), r.config.clone(), cx);
            }
            let thumb = if r.assembly { None } else { self.external_thumb(&key, &r.config, r.part.as_ref()) };
            let selector = format!("ins-other-released {}", r.name);
            col = col.child(
                h_flex()
                    .id(SharedString::from(format!("ins-other-r-{i}")))
                    .debug_selector(move || selector)
                    .flex_none()
                    .h(noshape_ui::lg(40.))
                    .pl(noshape_ui::spaced(4.))
                    .pr(noshape_ui::spaced(8.))
                    .gap(noshape_ui::between(4.))
                    .cursor_pointer()
                    .map(noshape_ui::list_item)
                    .hover(|d| d.bg(noshape_ui::role::row_hover()))
                    .child(div().w(noshape_ui::text_width(70.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(match thumb {
                        Some(img) => gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                        None => crate::assets::icon(&icon_path(if r.assembly { "sub-assembly" } else { "part" }), 28., cx).into_any_element(),
                    }))
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(noshape_ui::between(4.))
                            .text_size(noshape_ui::text_step(13.33))
                            .font_weight(noshape_ui::light())
                            .child(div().truncate().child(crate::ui::user_text(r.name.clone())))
                            .when(!r.part_number.is_empty(), |h| h.child(div().flex_none().px(noshape_ui::spaced(4.)).rounded(px(noshape_ui::t().radius.small)).bg(noshape_ui::role::assembly_number()).child(crate::ui::user_text(r.part_number.clone()))))
                            .when(!r.revision.is_empty(), |h| h.child(div().flex_none().text_color(noshape_ui::role::text_secondary()).child(format!("({})", r.revision)))),
                    )
                    .child(crate::assets::icon(&icon_path("legend-release"), 20., cx))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if r.assembly {
                            this.insert_external_assembly(key.clone(), r.config.clone(), r.name.clone(), cx);
                        } else {
                            this.insert_external(key.clone(), r.part.clone(), r.config.clone(), r.name.clone(), cx);
                        }
                    })),
            );
        }
        col.into_any_element()
    }

    pub(super) fn insert_external(&mut self, key: String, only: Option<BodyId>, config: ConfigValues, studio_name: String, cx: &mut Context<Self>) {
        self.insert_external_then(ExternalPick { key, only, config, studio_name, library_content: false }, |this, ids, cx| this.start_placing(ids, cx), cx);
    }

    /// [`Self::insert_external`], with what becomes of the instances.
    pub(super) fn insert_external_then(&mut self, pick: ExternalPick, then: impl FnOnce(&mut Self, Vec<InstanceId>, &mut Context<Self>) + 'static, cx: &mut Context<Self>) {
        let ExternalPick { key, only, config, studio_name, library_content } = pick;
        if self.pick_replacement(InstanceSource::External { key: key.clone(), body: only.clone(), config: config.clone() }, studio_name.clone(), cx) {
            return;
        }
        let evaluator = self.evaluator.clone();
        let rigid = self.insert_rigid && only.is_none();
        let (k2, c2, wanted) = (key.clone(), config.clone(), only.clone());
        cx.spawn(async move |this, cx| {
            let parts: Vec<(BodyId, String)> = cx
                .background_spawn(async move {
                    evaluator
                        .lock()
                        .external_studio(&k2, &c2)
                        .map(|(_, r)| r.display.bodies.iter().filter(|b| wanted.as_ref().map_or(matches!(b.kind, BodyKind::Solid | BodyKind::Surface), |w| *w == b.id)).map(|b| (b.id.clone(), b.name.clone())).collect())
                        .unwrap_or_default()
                })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if parts.is_empty() {
                    let gone = only.as_ref().map(|_| format!("The part isn't in {studio_name}'s configuration (or could not be read)."));
                    this.message = Some((true, gone.unwrap_or_else(|| "The other document's Part Studio has no parts (or could not be read).".into())));
                    cx.notify();
                    return;
                }
                let items: Vec<(Option<BodyId>, String)> = if rigid { vec![(None, studio_name.clone())] } else { parts.into_iter().map(|(b, n)| (Some(b), n)).collect() };
                this.gather_picked(cx);
                let ids = this.edit_insert(&format!("Insert : {studio_name} (other document)"), cx, |a| {
                    let mut ids = Vec::new();
                    for (body, name) in items {
                        let id = InstanceId(a.next_id());
                        let n = a.next_instance_name(&name);
                        a.instances.push(Instance { id, name: n, source: InstanceSource::External { key: key.clone(), body, config: config.clone() }, placement: Placement::default(), fixed: false, hidden: false, suppressed: false, lock: SubassemblyLock::Flexible, nested: Vec::new(), nested_deep: Vec::new(), best_tessellation: false, library_content, contents: Default::default(), reference_designator: None, unsuppressed_if: None });
                        ids.push(id);
                    }
                    ids
                });
                if let Some(ids) = ids {
                    then(this, ids, cx);
                }
            });
        })
        .detach();
    }

    /// Insert › Other documents › Assemblies: the other document's Assembly
    /// as one subassembly instance, pinned to the chosen version (it lists
    /// in the Reference manager like the other document's parts).
    fn insert_external_assembly(&mut self, key: String, config: ConfigValues, name: String, cx: &mut Context<Self>) {
        if self.pick_replacement(InstanceSource::External { key: key.clone(), body: None, config: config.clone() }, name.clone(), cx) {
            return;
        }
        self.gather_picked(cx);
        let id = self.edit_insert(&format!("Insert : {name} (other document)"), cx, |a| {
            let id = InstanceId(a.next_id());
            let n = a.next_instance_name(&name);
            a.instances.push(Instance::new(id, n, InstanceSource::External { key: key.clone(), body: None, config }, Placement::default()));
            id
        });
        if let Some(id) = id {
            self.start_placing(vec![id], cx);
        }
    }

    /// Look up (in the background) whether external references have newer versions.
    pub(super) fn check_external_updates(&mut self, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let keys: Vec<String> = asm.instances.iter().filter_map(|i| i.source.external_key().map(|k| k.to_string())).filter(|k| !self.ext_updates.contains_key(k) && !self.ext_checking.contains(k)).collect();
        let own = self.doc.read(cx).session.path.clone();
        for key in keys {
            self.ext_checking.insert(key.clone());
            let (k2, own) = (key.clone(), own.clone());
            cx.spawn(async move |this, cx| {
                let newer = cx.background_spawn(async move { crate::derived::ExternalRef::parse(&k2).and_then(|r| noshape_ops::nested_updates::newer(&r, &own)) }).await;
                let _ = this.update(cx, |this: &mut Self, cx| {
                    this.ext_checking.remove(&key);
                    this.ext_updates.insert(key, newer);
                    cx.notify();
                });
            })
            .detach();
        }
    }
}

/// What Insert takes from another document's Part Studio.
pub(super) struct ExternalPick {
    pub key: String,
    /// One part, or else all of them.
    pub only: Option<BodyId>,
    pub config: ConfigValues,
    pub studio_name: String,
    /// It is content of the user's own standard library.
    pub library_content: bool,
}

/// The documents folder (canonical): the top of Owned by me.
fn docs_root() -> std::path::PathBuf {
    canon_dir(&crate::file_dialogs::documents_dir())
}

fn canon_dir(p: &std::path::Path) -> std::path::PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

/// A pattern among the instances. Classic: lower than their rows, as live; elsewhere one of them.
fn pattern_row<E: Styled>(row: E) -> E {
    if noshape_ui::floating() { crate::ui::list_band(row).text_size(px(crate::ui::ROW_TEXT)) } else { row }
}

/// A Derived row of live's Mirror strategy still waiting for Update (the
/// dialog's Mirror strategy… and title are red until then).
/// A pattern row's icon, with the red "!" disc at its lower right while it is in error (live 62, in-933; as a mate's).
fn pattern_icon(icon: &'static str, error: bool, cx: &App) -> AnyElement {
    let (t, size) = (noshape_ui::t(), noshape_ui::glyph_step(12.25));
    let art = if error && noshape_ui::floating() {
        let cut = crate::ui::mark_cut(size.into(), t.size.xs.height, crate::ui::IconMark::Error);
        crate::assets::icon_cut(icon, size.into(), Some(t.text.secondary.hex()), cut, cx)
    } else {
        svg().path(icon_path(icon)).size(size).text_color(noshape_ui::role::text_secondary()).into_any_element()
    };
    div()
        .flex_none()
        .relative()
        .map(noshape_ui::tree_sign)
        .child(art)
        .when(error, |d| d.child(crate::ui::error_mark(0., cx)))
        .into_any_element()
}

/// Whether the ray (origin `o`, direction `d`, world) meets a shown solid or surface of `result` (within `isolate`).
fn model_hit(result: &AssemblyResult, isolate: Option<&noshape_model::assembly::OccurrenceSet>, o: DVec3, d: DVec3) -> bool {
    result.occurrences.iter().filter(|occ| !occ.hidden && matches!(occ.kind, BodyKind::Solid | BodyKind::Surface)).filter(|occ| isolate.is_none_or(|s| noshape_model::assembly::occurrence_in(s, &occ.path))).any(|occ| {
        if let Some((lo, hi)) = occ.world_bounds()
            && !ray_hits_box(o, d, lo - DVec3::splat(1e-6), hi + DVec3::splat(1e-6))
        {
            return false;
        }
        let inv = occ.transform.inverse();
        let (lo, ld) = (inv.transform_point3(o), inv.transform_vector3(d));
        let m = &occ.mesh;
        let pos = |i: u32| m.positions.get(i as usize).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).unwrap_or_default();
        m.indices.as_chunks::<3>().0.iter().any(|t| ray_triangle(lo, ld, pos(t[0]), pos(t[1]), pos(t[2])).is_some())
    })
}

pub(super) fn mirror_pending(s: &PatternSession) -> bool {
    s.kind == PatternDialogKind::Mirror && s.seeds.iter().any(|id| s.mirror_rows.get(id).is_some_and(|r| r.derived && !r.created))
}

/// Replicate's third field, named by its scope (live asm-replicate-match-features, -match-individual-faces).
pub(super) fn replicate_scope_field(scope: noshape_model::assembly::ReplicateScope) -> &'static str {
    use noshape_model::assembly::ReplicateScope;
    match scope {
        ReplicateScope::FacesInFeatures => "Features to find match in",
        ReplicateScope::IndividualFaces => "Individual faces to match",
        ReplicateScope::EdgesOnFace => "Faces to find match in",
        _ => "Parts to find match in",
    }
}

/// Other documents' Documents in `sort`'s order (names and authors case-insensitive; ties newest first).
pub(super) fn sort_documents(docs: &mut [crate::library::DocEntry], sort: noshape_ops::prefs::DocumentSort) {
    use noshape_ops::prefs::DocumentSort::*;
    docs.sort_by(|a, b| {
        let newest = b.modified.cmp(&a.modified);
        let (name, by) = (a.name.to_lowercase().cmp(&b.name.to_lowercase()), a.modified_by.to_lowercase().cmp(&b.modified_by.to_lowercase()));
        match sort {
            NameAsc => name.then(newest),
            NameDesc => name.reverse().then(newest),
            ModifiedNewest => newest,
            ModifiedOldest => newest.reverse(),
            ModifiedByAsc => by.then(newest),
            ModifiedByDesc => by.reverse().then(newest),
        }
    });
}

/// Other documents' Folders in `sort`'s order (Last modified: the newest first).
pub(super) fn sort_folders(dirs: &mut [std::path::PathBuf], sort: noshape_ops::prefs::FolderSort) {
    use noshape_ops::prefs::FolderSort::*;
    let name = |p: &std::path::PathBuf| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    match sort {
        NameAsc => dirs.sort_by_cached_key(name),
        NameDesc => dirs.sort_by_cached_key(|p| std::cmp::Reverse(name(p))),
        LastModified => dirs.sort_by_cached_key(|p| std::cmp::Reverse(std::fs::metadata(p).and_then(|m| m.modified()).ok())),
    }
}

/// Insert's search clear: a round grey ⊗ (live2 asm-dialogs-1119 ins-s), "Clear search".
fn insert_search_clear(cx: &mut Context<AssemblyView>) -> Stateful<Div> {
    let cell = div().id("ins-search-clear").flex_none().cursor_pointer();
    let cell = if noshape_ui::floating() {
        crate::os_ui::search_x(cell)
    } else {
        cell.size(noshape_ui::length::glyph_md()).rounded(noshape_ui::round()).bg(noshape_ui::role::assembly_clear()).flex().items_center().justify_center().child(crate::ui::glyph("ui-clear", 7., noshape_ui::role::surface_panel()))
    };
    cell
        .tooltip(crate::ui::tooltip("Clear search"))
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            if let Some(st) = this.ui.insert_search.clone() {
                st.update(cx, |s, cx| s.set_value("", window, cx));
            }
            this.ui.insert_query.clear();
            this.insert_search_changed(cx);
            cx.notify();
        }))
}

/// A pattern dialog field's scenario name: the first direction's by its label, the second's and third's with their
/// index (the runner's `{"field": "Direction", "index": 1}`; the labels repeat).
fn field_mark(label: &str, n: usize) -> String {
    if n == 0 { format!("field:{label}") } else { format!("field:{label}#{n}") }
}
