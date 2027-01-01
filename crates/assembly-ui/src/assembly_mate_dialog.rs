//! Mate dialog (Fastened … Width): mate type selector, two mate connector
//! fields filled by clicking geometry in the viewport, flip primary /
//! reorient secondary, offsets and limits. Emits `Changed` for live preview.

use crate::assets::icon_path;
use crate::os_ui as os;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use crate::os_menu::OsMenuItem;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::assembly::eval::{limit_keys, offset_axes};
use noshape_model::assembly::{InstanceId, Limits, Mate, MateConnectorRef, MateId, MateType, Placement};
use noshape_model::reference::Reference;
use noshape_ops::assembly::Visibility;
use noshape_units::ExprValue;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum MateDialogEvent {
    Changed,
    Accept,
    /// Shift+Enter / the heads-up checkmark: commit and start a new mate.
    AcceptAndNew,
    /// Solve: solve all mates including this one.
    Solve,
    /// Animate: preview the motion of the mate's degrees of freedom.
    Animate,
    /// The mate connector icon of a field: edit that mate connector.
    EditConnector(usize),
    /// The pointer came onto or left a connector chip ([`MateDialog::hovered_field`]).
    HoverField,
    /// "Select parameters to configure" mode: a parameter was clicked.
    ConfigureParam(&'static str),
    /// A checkbox was clicked: it keeps the keyboard focus (live asm-slider-limits).
    CheckboxFocused(&'static str),
    /// A chip's × leaves its box the keyboard (live asm371-chip-x-repick s8).
    FieldFocused,
    Cancel,
}

pub type ConnectorLabeler = Arc<dyn Fn(&MateConnectorRef) -> String>;

pub fn mate_icon(t: MateType) -> SharedString {
    icon_path(mate_icon_name(t))
}

/// The app icon of a mate type.
pub fn mate_icon_name(t: MateType) -> &'static str {
    match t {
        MateType::Fastened => "fastened",
        MateType::Revolute => "revolute",
        MateType::Slider => "slider",
        MateType::Planar => "planar",
        MateType::Cylindrical => "cylindrical",
        MateType::PinSlot => "pin-slot",
        MateType::Ball => "ball",
        MateType::Parallel => "parallel-mate",
        MateType::Tangent => "tangent-mate",
        MateType::Width => "width-mate",
    }
}

fn limit_label(key: &str) -> &'static str {
    match key {
        "rz" => "Z angle",
        "x" => "X distance",
        "y" => "Y distance",
        "cone" => "cone angle",
        _ => "Z distance",
    }
}

/// A limit box's name in its tooltip (live hm1222-matetips).
fn limit_tip(key: &str, max: bool) -> &'static str {
    match (key, max) {
        ("rz", false) => "Limit axial Z minimum angle",
        ("rz", true) => "Limit axial Z maximum angle",
        ("x", false) => "Limit X minimum distance",
        ("x", true) => "Limit X maximum distance",
        ("y", false) => "Limit Y minimum distance",
        ("y", true) => "Limit Y maximum distance",
        ("cone", _) => "Limit cone maximum angle",
        (_, false) => "Limit Z minimum distance",
        (_, true) => "Limit Z maximum distance",
    }
}

pub struct MateDialog {
    pub id: MateId,
    pub name: String,
    /// A new mate's default name per type (the assembly's next "<Type> n"): a type switch takes the new type's
    /// (live session-asm-1119: with Fastened 1 in place, the new "Fastened 2" switched to Revolute reads "Revolute 1").
    pub default_names: Vec<(MateType, String)>,
    pub mate_type: MateType,
    pub a: Option<MateConnectorRef>,
    pub b: Option<MateConnectorRef>,
    /// Width mates: second width connector (slot 2) and optional second tab connector (slot 3).
    pub c: Option<MateConnectorRef>,
    pub d: Option<MateConnectorRef>,
    /// Connector field receiving viewport picks (0 = a, 1 = b, 2 = c, 3 = d).
    pub active: Option<usize>,
    /// The field (its slots) a removal left without auto-advance: refilled, it keeps the focus until the user
    /// clicks another field and back (live auto-advance rule 6, as the Part Studio's dialogs).
    advance_disarmed: Option<Vec<usize>>,
    /// The connectors before each pick, and picks undone (live 1962: Undo
    /// in the open dialog takes the newest pick back out).
    picks_undo: Vec<PickState>,
    picks_redo: Vec<PickState>,
    /// An option was changed (a checkbox, a value, a flip): ✓ is on though the title is red (live
    /// asm-cylindrical-limits, asm-tangent-propagation). Picks don't count.
    pub touched: bool,
    /// Opposite direction or Reorient secondary axis pressed since the dialog opened.
    pub turned: bool,
    /// A mate being created (not a committed one reopened).
    pub is_new: bool,
    /// A limit typed in this session: only then are crossed limits flagged (pink, the title's "A parameter value is not
    /// valid."); a committed mate reopened keeps white fields (live errors-1123 mates, limits).
    limits_typed: bool,
    /// The connector chip under the pointer: its entity lights yellow-green (live2 asm-dialogs-1119 chip).
    pub hovered_field: Option<usize>,
    pub flip_primary: bool,
    /// Tangent: `Mate::starts_inside`.
    pub starts_inside: bool,
    /// The connector field the Mate connector panel is editing (its chip is
    /// bold, live 578).
    pub editing_field: Option<usize>,
    pub reorient: u8,
    pub suppressed: bool,
    /// Tangent mates: contact may move onto tangent-connected faces.
    pub tangent_propagation: bool,
    /// Axis of the rotation offset (0 = X, 1 = Y, 2 = Z).
    pub rotation_axis: u8,
    /// Mate indicator hidden (a new mate's is until it is shown).
    pub hidden: bool,
    /// Dynamic suppression expression (kept when editing).
    unsuppressed_if: Option<String>,
    /// The edited mate as saved.
    saved: Option<Box<Mate>>,
    /// Animate preview running.
    pub animating: bool,
    /// Configure assembly features mode (live 194–196): clicking a
    /// parameter configures it; the configured ones (listed) get a dotted
    /// amber frame and an "Unsuppressed" checkbox is shown.
    pub configuring: Option<Vec<String>>,
    use_offset: bool,
    use_limits: bool,
    offsets: [Entity<crate::quantity_field::QuantityInput>; 4],
    limits: HashMap<&'static str, (Entity<InputState>, Entity<InputState>)>,
    /// Each limit field's text as last applied (Enter or leaving it): an
    /// Enter that brings nothing new accepts the mate.
    limit_applied: HashMap<EntityId, String>,
    /// `limit_applied` as the dialog opened; None with Limits off then.
    limits_at_open: Option<HashMap<EntityId, String>>,
    /// Each offset's text as last committed (the Undo step's "before").
    offset_applied: [String; 4],
    /// The limit box with the keyboard (live asm-ball-limits-value-ok s7: the box, unlabelled).
    limit_focus: Option<Entity<InputState>>,
    labeler: ConnectorLabeler,
    /// The mate's regeneration error (the red title's tooltip).
    pub status: Option<String>,
    /// Why the mate is inactive (an instance suppressed): the black title's tooltip.
    pub inactive: Option<String>,
    /// Slots on an instance whose part is gone, with the instance's name
    /// (live E15: red chips; Tangent's read "Missing entity of <instance>").
    pub lost: HashMap<usize, String>,
    /// A picked instance's part is gone: ✓ disabled (live asm26-broken-suppress s41).
    pub instance_lost: bool,
    /// Slots whose connector can't resolve, with the instance's name (live mistakes-1125: red "Missing mate connector
    /// of <instance>"), and slots on a suppressed instance (grey).
    pub unresolved: HashMap<usize, String>,
    pub dimmed: Vec<usize>,
    units: noshape_units::UnitPrefs,
    variables: std::collections::BTreeMap<String, noshape_units::Quantity>,
    focus: FocusHandle,
    _subs: Vec<Subscription>,
    /// The mate type select (Onshape's os-select, live assembly/36).
    type_select: Entity<crate::os_select::OsSelect>,
}

impl EventEmitter<MateDialogEvent> for MateDialog {}

impl Focusable for MateDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// The dialog's connectors at one point of its pick history.
#[derive(Clone)]
struct PickState {
    slots: [Option<MateConnectorRef>; 4],
    active: Option<usize>,
    /// The checkboxes (tangent propagation, offset, limits): a toggle is an Undo step of the
    /// open dialog too (live asm-tangent-propagation).
    checks: [bool; 3],
    /// Opposite direction and the secondary axis's turn.
    flip: (bool, u8),
    /// The offsets' then the limits' texts as applied: a value committed is an Undo step too (live
    /// asm40-*-offset-edit-later: Enter on a new value turns Undo on in a reopened mate).
    values: Vec<String>,
    /// Where the instances stood, when the step is a drag of one with the dialog open.
    placed: Option<HashMap<InstanceId, Placement>>,
    /// What was hidden before and after, when the step hides or shows something beside the dialog.
    shown: Option<(Visibility, Visibility)>,
    hidden: bool,
}

/// A mate's error with both connectors on one instance (live).
pub const SAME_INSTANCE: &str = "Mate connectors are on same instance.";

/// What an unset limit field reads (live).
/// A limit field's tooltip while its minimum is above its maximum (live2 errors-1119 a5).
const CROSSED_LIMITS: &str = "Minimum mate limit should be smaller than maximum limit.";
const NO_LIMIT: [&str; 2] = ["No minimum", "No maximum"];

/// The unit kind of a mate limit: rotations (`rz`, the ball's `cone`) are
/// angles, translations lengths.
fn limit_dim(key: &str) -> noshape_units::Dim {
    if matches!(key, "rz" | "cone") { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH }
}

/// A limit field's text after a commit as Onshape's number field writes it
/// ("50" → "50 mm", "1+1" → "(1+1) mm"); None when it stays as it is (empty,
/// "No minimum", or already in that form).
fn commit_limit_text(text: &str, dim: noshape_units::Dim, units: &noshape_units::UnitPrefs, variables: &std::collections::BTreeMap<String, noshape_units::Quantity>) -> Option<String> {
    let t = text.trim();
    if t.is_empty() || NO_LIMIT.contains(&t) {
        return None;
    }
    let out = noshape_model::quantity_text::commit_text(t, dim, units, variables);
    (out != text).then_some(out)
}

/// Whether Enter in a limit field accepts the mate: its text is what was applied already (nothing typed). A typed value
/// is applied first and the dialog stays (live qa5 P2-A2), the same value typed again too ("10" over "10 mm": live
/// hm1227-asm-slidersign-sameway s74).
fn limit_enter_accepts(applied: Option<&str>, text: &str) -> bool {
    applied.is_some_and(|a| a.trim() == text.trim())
}

fn text_of(e: &Option<ExprValue>) -> String {
    e.as_ref().map(|e| e.text.clone()).unwrap_or_default()
}

/// A mate connector's axis button, `on` while its axis is turned. A theme without fills underlines the hovered one.
pub(crate) fn axis_tool(id: &'static str, icon: AnyElement, tip: &'static str, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .map(|d| noshape_ui::field_tool(d, 26.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .border_b_1()
        .border_color(gpui_kit::transparent_white())
        .hover(|d| d.bg(noshape_ui::role::state_hover()).border_color(noshape_ui::hover_line(gpui_kit::transparent_white(), noshape_ui::role::accent_fill())))
        .when(on, |d| d.bg(noshape_ui::role::state_pressed()))
        .tooltip(crate::ui::tooltip(tip))
        .child(icon)
}

impl MateDialog {
    /// In "Select parameters to configure" mode a parameter row is a pick
    /// target (click: configure it); configured rows get a dashed amber
    /// dotted frame (live 195–196, live2 config.json).
    fn cfg_param(&self, param: &'static str, el: impl IntoElement, cx: &mut Context<Self>) -> AnyElement {
        let Some(list) = &self.configuring else { return el.into_any_element() };
        let on = list.iter().any(|p| p == param);
        div()
            .relative()
            .border_1()
            .border_color(gpui_kit::transparent_white())
            .child(el)
            // Live2 config.json (configured-field.png): 2 px #fab601 dots, 2 px apart.
            .when(on, |d| d.child(noshape_app_core::dotted::dotted_outline(noshape_ui::role::border_editing(), 2.)))
            .child(
                div()
                    .id(SharedString::from(format!("mate-cfg-{param}")))
                    .occlude()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .cursor_pointer()
                    .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.emit(MateDialogEvent::ConfigureParam(param)))),
            )
            .into_any_element()
    }

    /// `units` and `variables` (the assembly's): the offset fields evaluate
    /// with them (Onshape's number field, `quantity_field`).
    pub fn new(mate: Mate, is_new: bool, labeler: ConnectorLabeler, units: noshape_units::UnitPrefs, variables: std::collections::BTreeMap<String, noshape_units::Quantity>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Live (qa5 MT5, dom/qa5-asm-036): "0 mm", "No minimum" are the
        // fields' values in regular text (their placeholder is empty).
        let mk = |text: String, default: &str, window: &mut Window, cx: &mut Context<Self>| {
            let text = if text.trim().is_empty() { default.to_string() } else { text };
            cx.new(|cx| InputState::new(window, cx).default_value(text))
        };
        // Live ("Input behaviour outside feature dialogs", Fastened mate ›
        // Offset X): Onshape's number field: all selected on click, "5" →
        // "5 mm", "1+1" → "(1+1) mm", invalid pink, ↑ / ↓ ±1 mm, Esc reverts.
        use crate::quantity_field::{QuantityInput, QuantitySpec};
        let qty = |text: String, default: &str, dim: noshape_units::Dim, label: &'static str, window: &mut Window, cx: &mut Context<Self>| {
            let text = if text.trim().is_empty() { default.to_string() } else { text };
            let vars = variables.clone();
            cx.new(|cx| {
                let mut q = QuantityInput::new(text, QuantitySpec::quantity(dim).label(label), units, window, cx);
                q.set_variables(vars, cx);
                q
            })
        };
        let len = noshape_units::Dim::LENGTH;
        let offsets = [
            qty(text_of(&mate.offset_x), "0 mm", len, "Offset X distance", window, cx),
            qty(text_of(&mate.offset_y), "0 mm", len, "Offset Y distance", window, cx),
            qty(text_of(&mate.offset_z), "0 mm", len, "Offset Z distance", window, cx),
            qty(text_of(&mate.rotation), "0 deg", noshape_units::Dim::ANGLE, "Rotation angle", window, cx),
        ];
        let mut limits = HashMap::new();
        for key in ["rz", "x", "y", "z", "cone"] {
            let l = mate.limits.iter().find(|(k, _)| k == key).map(|(_, l)| l.clone());
            // Onshape's empty limit fields read "No minimum" / "No maximum" (the Ball's cone too, audit 1943 (4)).
            let lo = mk(l.as_ref().map(|l| text_of(&l.min)).unwrap_or_default(), "No minimum", window, cx);
            let hi = mk(l.as_ref().map(|l| text_of(&l.max)).unwrap_or_default(), "No maximum", window, cx);
            limits.insert(key, (lo, hi));
        }
        let limit_applied: HashMap<EntityId, String> = limits.values().flat_map(|(a, b)| [a, b]).map(|e| (e.entity_id(), e.read(cx).value().to_string())).collect();
        let offset_applied = offsets.each_ref().map(|q| q.read(cx).text().to_string());
        // A look change can put another row under a pointer at rest: the row that was there never says that it left.
        let mut subs = vec![cx.observe_global::<gpui_kit::component::Theme>(|this: &mut Self, cx| {
            if this.hovered_field.take().is_some() {
                cx.emit(MateDialogEvent::HoverField);
            }
        })];
        // A committed offset previews; Enter with nothing new to apply
        // accepts the mate (like a feature dialog).
        for (i, q) in offsets.iter().enumerate() {
            subs.push(cx.subscribe(q, move |this: &mut Self, q, ev: &crate::quantity_field::QuantityEvent, cx| match ev {
                crate::quantity_field::QuantityEvent::Committed(_) => {
                    let text = q.read(cx).text().to_string();
                    if this.offset_applied[i] != text {
                        this.note_change();
                        this.offset_applied[i] = text;
                    }
                    this.touched = true;
                    cx.emit(MateDialogEvent::Changed);
                }
                crate::quantity_field::QuantityEvent::Enter => cx.emit(MateDialogEvent::Accept),
                _ => {}
            }));
        }
        // A committed limit gets Onshape's unit like the offsets ("50" →
        // "50 mm", qa4 round 4 S2-a); "No minimum" stays as it is.
        let all: Vec<(Entity<InputState>, noshape_units::Dim)> = limits.iter().flat_map(|(k, (a, b))| [(a.clone(), limit_dim(k)), (b.clone(), limit_dim(k))]).collect();
        for (s, dim) in all {
            subs.push(cx.subscribe_in(&s, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| this.limit_event(st, dim, ev, window, cx)));
        }
        let type_select = cx.new(|_| crate::os_select::OsSelect::new("mate-type"));
        subs.push(cx.subscribe_in(&type_select, window, |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, _, cx| {
            let crate::os_select::OsSelectEvent::Picked(id) = ev;
            if let Some(mt) = MATE_TYPE_ORDER.iter().copied().find(|mt| mt.name() == id.as_ref()) {
                // Live asm-mate-type-switch: the type box keeps the keyboard (its unlabelled input).
                cx.emit(MateDialogEvent::CheckboxFocused(""));
                this.set_type(mt, cx);
            }
        }));
        let use_offset = [&mate.offset_x, &mate.offset_y, &mate.offset_z, &mate.rotation].iter().any(|e| e.as_ref().is_some_and(|e| !e.text.trim().is_empty()));
        let use_limits = !mate.limits.is_empty();
        // (A Tangent made with one entity reopens with its second field empty.)
        let (a, b) = if is_new { (None, None) } else { (Some(mate.a.clone()), (!mate.lacks_second_entity()).then_some(mate.b.clone())) };
        let (c, d) = if is_new { (None, None) } else { (mate.extra.first().cloned(), mate.extra.get(1).cloned()) };
        // Editing, the full field still takes picks (live asm-mate-edit-escape: "Mate connectors" active).
        let active = if a.is_none() { Some(0) } else if b.is_none() { Some(1) } else { Some(0) };
        Self {
            id: mate.id,
            name: mate.name.clone(),
            default_names: Vec::new(),
            mate_type: mate.mate_type,
            a,
            b,
            c,
            d,
            active,
            advance_disarmed: None,
            picks_undo: Vec::new(),
            touched: false,
            turned: false,
            is_new,
            limits_typed: false,
            hovered_field: None,
            picks_redo: Vec::new(),
            flip_primary: mate.flip_primary,
            starts_inside: mate.starts_inside,
            editing_field: None,
            reorient: mate.reorient_secondary,
            suppressed: mate.suppressed,
            tangent_propagation: mate.tangent_propagation,
            rotation_axis: mate.rotation_axis,
            hidden: mate.hidden,
            unsuppressed_if: mate.unsuppressed_if.clone(),
            saved: Some(Box::new(mate.clone())),
            animating: false,
            configuring: None,
            use_offset,
            use_limits,
            offsets,
            limits,
            limits_at_open: use_limits.then(|| limit_applied.clone()),
            limit_applied,
            offset_applied,
            limit_focus: None,
            labeler,
            status: None,
            lost: HashMap::new(),
            instance_lost: false,
            unresolved: HashMap::new(),
            dimmed: Vec::new(),
            inactive: None,
            units,
            variables,
            focus: cx.focus_handle(),
            _subs: subs,
            type_select,
        }
    }

    /// The mate type being edited (its toolbar button shows as active).
    pub fn mate_type(&self) -> MateType {
        self.mate_type
    }

    /// Limits is ticked.
    pub fn limits_on(&self) -> bool {
        self.use_limits
    }

    /// Limits was ticked, or one of its values changed, since the dialog opened.
    pub fn limits_changed(&self) -> bool {
        self.use_limits && self.limits_at_open.as_ref() != Some(&self.limit_applied)
    }

    pub fn awaiting_pick(&self) -> bool {
        self.active.is_some()
    }

    fn pick_state(&self) -> PickState {
        let limits = self.all_limit_boxes().into_iter().map(|e| self.limit_applied.get(&e.entity_id()).cloned().unwrap_or_default());
        PickState {
            slots: [self.a.clone(), self.b.clone(), self.c.clone(), self.d.clone()],
            active: self.active,
            checks: [self.tangent_propagation, self.use_offset, self.use_limits],
            flip: (self.flip_primary, self.reorient),
            values: self.offset_applied.iter().cloned().chain(limits).collect(),
            placed: None,
            shown: None,
            hidden: self.hidden,
        }
    }

    /// Every limit box, minimum then maximum, in a fixed order.
    fn all_limit_boxes(&self) -> Vec<Entity<InputState>> {
        ["rz", "x", "y", "z", "cone"].iter().filter_map(|k| self.limits.get(k)).flat_map(|(lo, hi)| [lo.clone(), hi.clone()]).collect()
    }

    /// Before a change of the open dialog: an Undo step.
    pub fn note_change(&mut self) {
        let before = self.pick_state();
        self.picks_undo.push(before);
        self.picks_redo.clear();
    }

    /// Before a checkbox toggles: an Undo step of the open dialog.
    fn note_toggle(&mut self) {
        self.note_change();
        self.touched = true;
    }

    /// A part was dragged from `from` with the dialog open: an Undo step (live hm1224-asm-dialogdrag s7,
    /// asm453-hud-commit-then-drag s16).
    pub fn note_drag(&mut self, from: HashMap<InstanceId, Placement>) {
        self.note_change();
        if let Some(step) = self.picks_undo.last_mut() {
            step.placed = Some(from);
        }
    }

    /// Something was hidden or shown beside the dialog: an Undo step (live hm0101-asm-hideothers).
    pub fn note_visibility(&mut self, before: Visibility, after: Visibility) {
        self.note_change();
        if let Some(step) = self.picks_undo.last_mut() {
            step.shown = Some((before, after));
        }
    }

    /// What the next Undo (or Redo) leaves hidden, when that step hid or showed something.
    pub fn visibility_step(&self, redo: bool) -> Option<Visibility> {
        let step = if redo { self.picks_redo.last() } else { self.picks_undo.last() }?;
        step.shown.clone().map(|(before, after)| if redo { after } else { before })
    }

    /// The placements the next Undo (or Redo) goes back to, when that step is a drag; `now` takes their place for the way back.
    pub fn swap_drag(&mut self, redo: bool, now: HashMap<InstanceId, Placement>) -> Option<HashMap<InstanceId, Placement>> {
        let step = if redo { self.picks_redo.last_mut() } else { self.picks_undo.last_mut() }?;
        step.placed.as_ref()?;
        step.placed.replace(now)
    }

    /// Undo (`redo` false) or redo a connector pick (live 1962: Ctrl+Z or the
    /// toolbar Undo in the open dialog removes the newest pick; the dialog
    /// stays). False when there is nothing to take back.
    pub fn undo_pick(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(state) = (if redo { self.picks_redo.pop() } else { self.picks_undo.pop() }) else { return false };
        let now = PickState { placed: state.placed.clone(), shown: state.shown.clone(), ..self.pick_state() };
        if redo { self.picks_undo.push(now) } else { self.picks_redo.push(now) }
        let [a, b, c, d] = state.slots;
        (self.a, self.b, self.c, self.d) = (a, b, c, d);
        self.active = state.active;
        [self.tangent_propagation, self.use_offset, self.use_limits] = state.checks;
        (self.flip_primary, self.reorient) = state.flip;
        self.hidden = state.hidden;
        let (offsets, limits) = state.values.split_at(4);
        for (q, t) in self.offsets.clone().iter().zip(offsets) {
            if q.read(cx).text() != t {
                q.update(cx, |q, cx| q.set_text(t.clone(), window, cx));
            }
        }
        self.offset_applied = std::array::from_fn(|i| offsets[i].clone());
        for (e, t) in self.all_limit_boxes().iter().zip(limits) {
            if e.read(cx).value() != t.as_str() {
                e.update(cx, |s, cx| s.set_value(t.clone(), window, cx));
            }
            self.limit_applied.insert(e.entity_id(), t.clone());
        }
        cx.emit(MateDialogEvent::Changed);
        cx.notify();
        true
    }

    /// The picks in the dialog's four connector slots.
    pub fn slots(&self) -> [Option<MateConnectorRef>; 4] {
        [self.a.clone(), self.b.clone(), self.c.clone(), self.d.clone()]
    }

    /// Drop the pick history: picks the dialog opened with are no Undo step (live snapmode-1118: Ctrl+Z in the Fastened
    /// a snap drop opened does nothing).
    pub fn forget_picks(&mut self) {
        self.picks_undo.clear();
        self.picks_redo.clear();
    }

    /// Whether Undo / Redo have a pick to act on.
    pub fn pick_history(&self) -> (bool, bool) {
        (!self.picks_undo.is_empty(), !self.picks_redo.is_empty())
    }

    /// Whether the flip button shows `flip-direction` (else `-opposite`):
    /// until both connectors are picked it points up-right (live qa5 MT1);
    /// then `-opposite` while the connectors' Z axes agree (live ui-parity
    /// asm-fastened-two-faces: two top faces, nothing turned). Both on one
    /// instance aligns nothing: as before the picks (live
    /// mistake-asm-fastened-same-instance). An edited mate keeps its icon
    /// when a connector is removed (live mistake-asm-mate-one-connector) or
    /// replaced by one on the other connector's instance (live2
    /// ev1214-asm-mate-edit-click-other-face s24).
    /// Tangent shows its flag alone.
    fn flip_icon_on(&self) -> bool {
        match self.mate_type {
            MateType::Tangent => self.flip_primary,
            _ => (self.is_new && (self.a.is_none() || self.b.is_none() || self.same_instance())) || !self.flip_primary,
        }
    }

    /// The dialog's fields as the ui-parity runner reads live's (top to
    /// bottom; a query box's items are its chips' text).
    pub fn ui_fields(&self, cx: &App) -> Vec<serde_json::Value> {
        use serde_json::json;
        let t = self.mate_type;
        let (ox, oy, oz, orot) = offset_axes(t);
        let full_row = !matches!(t, MateType::Tangent | MateType::Width);
        let boxes: &[(&str, &[usize])] = match t {
            MateType::Tangent => &[("Face, edge or vertex", &[0]), ("Face, edge or vertex", &[1])],
            MateType::Width => &[("Tab mate connector(s)", &[0, 3]), ("Width mate connectors", &[1, 2])],
            _ => &[("Mate connectors", &[0, 1])],
        };
        let mut fields = Vec::new();
        if full_row {
            fields.push(json!({ "label": null, "kind": "enum", "text": t.name(), "state": "ok" }));
        }
        for (label, slots) in boxes {
            // The chips as drawn ("Face of …", a lost one red "Missing entity of …", live errors-1123 mates); only the
            // chip turns red, the field stays "ok" (live asm26-broken-suppress s41).
            let items: Vec<String> = slots.iter().filter_map(|f| self.slot(*f).as_ref().map(|c| self.field_text(*f, c).to_string())).collect();
            let active = self.box_active(slots);
            fields.push(json!({ "label": label, "kind": "query", "items": items, "active": active, "state": "ok" }));
        }
        let check = |label: &str, on: bool| json!({ "label": label, "kind": "boolean", "checked": on, "state": "ok" });
        if t == MateType::Tangent {
            fields.push(check("Tangent propagation", self.tangent_propagation));
        }
        if ox || oy || oz || orot {
            fields.push(check("Offset", self.use_offset));
        }
        // Its offset boxes, unlabelled, then the rotation's axis and angle (live asm-fastened-offset).
        if self.use_offset {
            // (While typed in, its text as typed: live asm-fastened-offset's "10".)
            let number = |label: &str, st: &Entity<crate::quantity_field::QuantityInput>| {
                let q = st.read(cx);
                let text = if q.is_focused() { q.state().read(cx).value().to_string() } else { q.text().to_string() };
                json!({ "label": label, "kind": "number", "text": text, "focused": q.is_focused(), "state": "ok" })
            };
            for (on, st) in [(ox, &self.offsets[0]), (oy, &self.offsets[1]), (oz, &self.offsets[2])] {
                if on {
                    fields.push(number("", st));
                }
            }
            if orot {
                let axis = ["Rotate about X", "Rotate about Y", "Rotate about Z"][self.rotation_axis.min(2) as usize];
                fields.push(json!({ "label": null, "kind": "enum", "text": axis, "state": "ok" }));
                fields.push(number("Rotation angle", &self.offsets[3]));
            }
        }
        if !limit_keys(t).is_empty() {
            fields.push(check("Limits", self.use_limits));
        }
        // Its limit boxes, unlabelled, an empty one reading its placeholder (live asm-slider-limits).
        if self.use_limits {
            // Crossed limits are both pink (live pl134-limits-inverted s22).
            let crossed = self.crossed_limits();
            let number = |st: &Entity<InputState>, unset: &str, pink: bool| {
                let t = st.read(cx).value().to_string();
                json!({ "label": "", "kind": "number", "text": if t.trim().is_empty() { unset.to_string() } else { t }, "focused": self.limit_focus.as_ref() == Some(st), "state": if pink { "error" } else { "ok" } })
            };
            for key in limit_keys(t) {
                let (lo, hi) = &self.limits[key];
                let pink = crossed.contains(key);
                if *key != "cone" {
                    fields.push(number(lo, NO_LIMIT[0], pink));
                }
                fields.push(number(hi, NO_LIMIT[1], pink));
            }
        }
        // Live: the flip is read by its icon (README "toggle"); the help row after it.
        if t != MateType::Width {
            let flip_shown = self.flip_icon_on();
            fields.push(json!({ "label": "toggle", "kind": "toggle", "checked": flip_shown, "state": "ok" }));
        }
        // (Tangent and Width have no help row live reads: asm-tangent-open-escape, asm-width-open-escape.)
        if !matches!(t, MateType::Tangent | MateType::Width) {
            fields.push(json!({ "label": null, "kind": "other", "text": "", "state": "ok" }));
        }
        fields
    }

    /// Every connector field is filled. The last field keeps the focus once
    /// full (live R5), so this, not [`Self::awaiting_pick`], says both picks
    /// are in (the heads-up panel, the default flip).
    pub fn connectors_complete(&self) -> bool {
        self.query_fields().iter().flatten().all(|f| self.slot(*f).is_some())
    }

    /// Tangent mates pick bare faces / edges / vertices instead of mate connectors.
    pub fn picks_entities(&self) -> bool {
        self.mate_type == MateType::Tangent
    }

    fn slot(&self, i: usize) -> &Option<MateConnectorRef> {
        match i {
            0 => &self.a,
            1 => &self.b,
            2 => &self.c,
            _ => &self.d,
        }
    }

    fn slot_mut(&mut self, i: usize) -> &mut Option<MateConnectorRef> {
        match i {
            0 => &mut self.a,
            1 => &mut self.b,
            2 => &mut self.c,
            _ => &mut self.d,
        }
    }

    /// The connector in a field.
    pub fn field(&self, i: usize) -> Option<&MateConnectorRef> {
        self.slot(i).as_ref()
    }

    /// The part whose face a Tangent's active box holds: its row is filled (live asm41-tangent s4, asm-tangent-mate-pin-side
    /// s3); the mates that pick connectors fill none.
    pub fn tangent_part(&self) -> Option<InstanceId> {
        let picked = self.field(self.active.filter(|_| self.mate_type == MateType::Tangent)?)?;
        Some(picked.path.first().copied().unwrap_or(picked.instance))
    }

    /// Replace a filled field (after editing its mate connector).
    pub fn replace_field(&mut self, i: usize, c: MateConnectorRef, cx: &mut Context<Self>) {
        *self.slot_mut(i) = Some(c);
        cx.emit(MateDialogEvent::Changed);
        cx.notify();
    }

    /// Filled connectors (for previews).
    pub fn connectors(&self) -> Vec<&MateConnectorRef> {
        [&self.a, &self.b, &self.c, &self.d].into_iter().flatten().collect()
    }

    fn next_active(&self) -> Option<usize> {
        let required: &[usize] = if self.mate_type == MateType::Width { &[0, 1, 2] } else { &[0, 1] };
        required.iter().copied().find(|i| self.slot(*i).is_none())
    }

    /// The dialog's selection fields as their slots, in order (live behaviours "auto-advance" request 1650):
    /// Tangent's two "Face, edge or vertex" (≤1 each), Width's "Tab mate connector(s)" (≤2) then "Width mate
    /// connectors" (≤2), every other mate's one "Mate connectors" (≤2).
    fn query_fields(&self) -> Vec<Vec<usize>> {
        match self.mate_type {
            MateType::Tangent => vec![vec![0], vec![1]],
            MateType::Width => vec![vec![0, 3], vec![1, 2]],
            _ => vec![vec![0, 1]],
        }
    }

    /// The field `slot` is in.
    fn field_of(&self, slot: usize) -> Vec<usize> {
        self.query_fields().into_iter().find(|f| f.contains(&slot)).unwrap_or_else(|| vec![slot])
    }

    /// Where a field takes its next pick: its first empty slot, else (full) its first.
    fn entry_slot(&self, field: &[usize]) -> usize {
        field.iter().copied().find(|f| self.slot(*f).is_none()).unwrap_or(field[0])
    }

    /// The user clicked a field: it takes the next pick; coming from another field re-arms its auto-advance.
    fn user_focus_field(&mut self, field: &[usize]) {
        if !self.active.is_some_and(|a| field.contains(&a)) {
            self.advance_disarmed = None;
        }
        self.active = Some(self.entry_slot(field));
    }

    /// Fill the active connector field; returns true when accepted. As Onshape's query fields (live rules,
    /// request 1650): a field with room takes the pick in its next slot; a full one replaces (one slot) or drops
    /// its oldest (two: the second moves up, the new pick comes last). Full, the focus moves on to the next field,
    /// filled or not; the last field keeps it.
    pub fn set_connector(&mut self, c: MateConnectorRef, cx: &mut Context<Self>) -> bool {
        let Some(active) = self.active else { return false };
        let fields = self.query_fields();
        let field_slots = self.field_of(active);
        let full = field_slots.iter().all(|f| self.slot(*f).is_some());
        // The slot the pick lands in; a full field shifts first (FIFO).
        let field = if full { *field_slots.last().unwrap() } else { self.entry_slot(&field_slots) };
        let same = |o: &Option<MateConnectorRef>| o.as_ref().is_some_and(|o| o.instance == c.instance && o.path == c.path);
        if self.mate_type == MateType::Width {
            // Tab and width connectors must not share instances.
            let others: &[usize] = if field == 0 || field == 3 { &[1, 2] } else { &[0, 3] };
            if others.iter().any(|i| same(self.slot(*i))) {
                return false;
            }
        }
        // Live (behaviours "skasm (2026-11-04 00:22, P3)", superseding E1): a
        // second pick on the same instance goes in; the mate is flagged
        // "Mate connectors are on same instance." (`same_instance`). The same
        // connector again adds nothing (asm-cylindrical-pin-hole: two clicks
        // on one hole face leave one).
        if field_slots.iter().any(|f| self.slot(*f).as_ref() == Some(&c)) {
            return false;
        }
        let before = self.pick_state();
        self.picks_undo.push(before);
        self.picks_redo.clear();
        if full && field_slots.len() > 1 {
            for w in 0..field_slots.len() - 1 {
                let next = self.slot(field_slots[w + 1]).clone();
                *self.slot_mut(field_slots[w]) = next;
            }
        }
        *self.slot_mut(field) = Some(c);
        let now_full = field_slots.iter().all(|f| self.slot(*f).is_some());
        let at = fields.iter().position(|f| *f == field_slots).unwrap_or(0);
        self.active = if now_full && self.advance_disarmed.as_ref() != Some(&field_slots) {
            match fields.get(at + 1) {
                Some(next) => Some(self.entry_slot(next)),
                None => Some(self.entry_slot(&field_slots)),
            }
        } else {
            Some(self.entry_slot(&field_slots))
        };
        cx.emit(MateDialogEvent::Changed);
        cx.notify();
        true
    }

    fn expr(state: &Entity<InputState>, cx: &App) -> Option<ExprValue> {
        let t = state.read(cx).value().to_string();
        let unset = t.trim().is_empty() || NO_LIMIT.contains(&t.trim());
        (!unset).then(|| ExprValue::new(t))
    }

    /// Limit keys whose minimum is above the maximum (live E11: both inputs pink).
    pub(crate) fn crossed_limits(&self) -> Vec<&'static str> {
        if !self.use_limits || !self.limits_typed {
            return Vec::new();
        }
        limit_keys(self.mate_type)
            .iter()
            .copied()
            .filter(|key| {
                let dim = if matches!(*key, "rz" | "cone") { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
                let (lo, hi) = &self.limits[key];
                // As applied (Enter or leaving the box), not as typed (live pl134-limits-inverted s21).
                let v = |st: &Entity<InputState>| {
                    let t = self.limit_applied.get(&st.entity_id()).map(|t| t.trim()).filter(|t| !t.is_empty() && !NO_LIMIT.contains(t))?;
                    noshape_units::evaluate_as(t, dim, &self.units, &self.variables).ok().map(|q| q.value)
                };
                matches!((v(lo), v(hi)), (Some(a), Some(b)) if a > b)
            })
            .collect()
    }

    /// A Ball's cone angle outside 0–180°, in degrees (live errors-1123 mates: the field pink, "Error regenerating.").
    fn cone_out_of_range(&self, cx: &App) -> Option<f64> {
        if !self.use_limits || self.mate_type != MateType::Ball {
            return None;
        }
        let e = Self::expr(&self.limits["cone"].1, cx)?;
        let v = noshape_units::evaluate_as(&e.text, noshape_units::Dim::ANGLE, &self.units, &self.variables).ok()?.value.to_degrees();
        (!(0.0..=180.0).contains(&v)).then_some(v)
    }

    /// Live's title tooltip text: "<name> did not regenerate properly: <message>".
    /// Both connectors on one instance (not the origin): the mate can't be
    /// made (live: "Mate connectors are on same instance.").
    pub fn same_instance(&self) -> bool {
        if matches!(self.mate_type, MateType::Tangent | MateType::Width) {
            return false;
        }
        match (&self.a, &self.b) {
            (Some(a), Some(b)) => a.instance == b.instance && a.path == b.path && !a.is_origin(),
            _ => false,
        }
    }

    pub(crate) fn inactive_tip(&self) -> Option<String> {
        let why = self.inactive.as_deref()?;
        let mut c = why.chars();
        let first = c.next()?;
        Some(format!("{} is inactive: {}{}.", self.name, first.to_lowercase(), c.as_str()))
    }

    pub(crate) fn regen_error(&self, cx: &App) -> Option<String> {
        let incomplete = match self.mate_type {
            // Live: "Nothing selected." while empty, then "Tangent mate needs two entities.".
            MateType::Tangent if self.a.is_none() && self.b.is_none() => Some("Nothing selected."),
            MateType::Tangent if self.a.is_none() || self.b.is_none() => Some("Tangent mate needs two entities."),
            MateType::Width if self.a.is_none() || self.b.is_none() || self.c.is_none() => Some("Two width mate connectors are required."),
            MateType::Tangent | MateType::Width => None,
            _ if self.a.is_none() || self.b.is_none() => Some("Mate needs two mate connectors."),
            _ if self.same_instance() => Some(SAME_INSTANCE),
            _ => None,
        };
        let msg = incomplete.map(str::to_string).or_else(|| (!self.crossed_limits().is_empty()).then(|| format!("{CROSSED_LIMITS} A parameter value is not valid."))).or_else(|| self.cone_out_of_range(cx).map(|_| "Error regenerating. A parameter value is not valid.".to_string())).or_else(|| self.status.clone())?;
        Some(format!("{} did not regenerate properly: {msg}", self.name))
    }

    /// ✓ and Enter take the mate: both connectors set and no minimum limit above its maximum (live2 errors-1119 a5: ✓
    /// disabled while they cross).
    /// ✓ drawn pale. Live errors-1123 mates: pale on a mate that can't solve (connectors lost, between fixed
    /// instances, bad limits, inactive), green on one that only fights other mates ("not consistent": green while
    /// creating, pale reopened); a Tangent with one entity keeps it green.
    pub fn accept_pale(&self, cx: &App) -> bool {
        let invalid = self.to_mate(cx).is_none();
        let crossed = !self.crossed_limits().is_empty();
        let unsolvable = self.instance_lost
            || self.inactive.is_some()
            || self.cone_out_of_range(cx).is_some()
            || self.status.as_deref().is_some_and(|m| m != "Mate overdefines the assembly." && (m != "Mate is not consistent." || !self.is_new));
        let one_tangent = self.mate_type == MateType::Tangent && (self.a.is_some() || self.b.is_some());
        (invalid && !self.touched && !one_tangent) || crossed || unsolvable
    }

    pub fn can_accept(&self, cx: &App) -> bool {
        !self.instance_lost && self.to_committed_mate(cx).is_some() && self.crossed_limits().is_empty() && self.cone_out_of_range(cx).is_none()
    }

    /// The mate ✓ makes: [`Self::to_mate`], or a Tangent with one entity picked, made in error (live
    /// tangent-one-entity-1123: ✓ enabled after one pick, "Tangent mate needs two entities."), or an edited mate's
    /// connectors on one instance, made in error (live asm371-chip-x-repick: Fastened 1 red in the list).
    pub fn to_committed_mate(&self, cx: &App) -> Option<Mate> {
        if let Some(m) = self.to_mate(cx) {
            return Some(m);
        }
        if self.touched && self.same_instance() {
            return self.mate_with(self.a.clone()?, self.b.clone()?, cx);
        }
        let one = self.a.clone().or_else(|| self.b.clone()).filter(|_| self.mate_type == MateType::Tangent)?;
        self.mate_with(one.clone(), one, cx)
    }

    /// The mate as currently defined (None until both connectors are set).
    pub fn to_mate(&self, cx: &App) -> Option<Mate> {
        if self.same_instance() {
            return None;
        }
        self.mate_with(self.a.clone()?, self.b.clone()?, cx)
    }

    /// The mate as picked, also with both connectors on one instance.
    pub fn picked_mate(&self, cx: &App) -> Option<Mate> {
        self.mate_with(self.a.clone()?, self.b.clone()?, cx)
    }

    fn mate_with(&self, a: MateConnectorRef, b: MateConnectorRef, cx: &App) -> Option<Mate> {
        let extra = if self.mate_type == MateType::Width { std::iter::once(self.c.clone()?).chain(self.d.clone()).collect() } else { vec![] };
        let (ox, oy, oz, orot) = offset_axes(self.mate_type);
        let off = |i: usize, allowed: bool| {
            let t = self.offsets[i].read(cx).text();
            (self.use_offset && allowed && !t.trim().is_empty()).then(|| ExprValue::new(t.to_string()))
        };
        let mut limits = Vec::new();
        if self.use_limits {
            for key in limit_keys(self.mate_type) {
                let (lo, hi) = &self.limits[key];
                let (min, max) = (Self::expr(lo, cx), Self::expr(hi, cx));
                if min.is_some() || max.is_some() {
                    limits.push((key.to_string(), Limits { min, max }));
                }
            }
        }
        let mut m = Mate {
            id: self.id,
            name: self.name.clone(),
            mate_type: self.mate_type,
            a,
            b,
            offset_x: off(0, ox),
            offset_y: off(1, oy),
            offset_z: off(2, oz),
            rotation: off(3, orot),
            rotation_axis: self.rotation_axis,
            flip_primary: self.flip_primary,
            starts_inside: self.starts_inside,
            reorient_secondary: self.reorient,
            limits,
            suppressed: self.suppressed,
            extra,
            tangent_propagation: self.tangent_propagation,
            hidden: self.hidden,
            unsuppressed_if: self.unsuppressed_if.clone(),
            xy_on_second: true,
        };
        if let Some(saved) = &self.saved {
            m.keep_axes_of(saved);
        }
        Some(m)
    }

    /// The primary-axis alignment chosen when both connectors of a new mate
    /// are picked (`flip_primary`: true = the Z axes agree).
    /// A limit box's typing and commit. Live previews a limit on Enter (or leaving the box), not while it is typed
    /// (feel3-1118; behaviours "While typing (before Enter) there is no live solve").
    fn limit_event(&mut self, st: &Entity<InputState>, dim: noshape_units::Dim, ev: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            InputEvent::Focus => self.limit_focus = Some(st.clone()),
            InputEvent::Change => (self.touched, self.limits_typed) = (true, true),
            InputEvent::PressEnter { .. } | InputEvent::Blur => {
                if matches!(ev, InputEvent::Blur) && self.limit_focus.as_ref() == Some(st) {
                    self.limit_focus = None;
                }
                let text = st.read(cx).value().to_string();
                let rewritten = commit_limit_text(&text, dim, &self.units, &self.variables);
                let committed = rewritten.clone().unwrap_or_else(|| text.clone());
                if let Some(t) = rewritten {
                    st.update(cx, |s, cx| s.set_value(t, window, cx));
                }
                if self.limit_applied.get(&st.entity_id()).is_some_and(|a| *a != committed) {
                    self.note_change();
                }
                // Live (qa5 P2-A2, behaviours "qa5 (10-26 p6)" (2)): Enter
                // on a new value applies it and keeps the dialog (the
                // value selected); Enter with nothing new accepts.
                let applied = self.limit_applied.insert(st.entity_id(), committed.clone());
                if applied.as_deref() != Some(committed.as_str()) {
                    cx.emit(MateDialogEvent::Changed);
                }
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    if limit_enter_accepts(applied.as_deref(), &text) {
                        cx.emit(MateDialogEvent::Accept);
                    } else {
                        st.update(cx, |s, cx| s.select_all(window, cx));
                    }
                }
            }
        }
    }

    /// The box a Tab goes to: from a ticked checkbox (`checkbox`) Limits' first minimum or Offset's first shown offset;
    /// from a limit box the next shown one.
    pub fn tab_target(&self, checkbox: Option<&str>, window: &Window, cx: &App) -> Option<Entity<InputState>> {
        if self.use_limits {
            let boxes: Vec<&Entity<InputState>> = limit_keys(self.mate_type).iter().filter_map(|k| self.limits.get(k)).flat_map(|(lo, hi)| [lo, hi]).collect();
            if let Some(k) = boxes.iter().position(|b| b.read(cx).focus_handle(cx).is_focused(window)) {
                return boxes.get(k + 1).map(|b| (*b).clone());
            }
        }
        match checkbox? {
            "Limits" if self.use_limits => limit_keys(self.mate_type).first().and_then(|k| self.limits.get(k)).map(|(lo, _)| lo.clone()),
            "Offset" if self.use_offset => {
                let (ox, oy, oz, orot) = offset_axes(self.mate_type);
                let k = [ox, oy, oz, orot].iter().position(|on| *on)?;
                Some(self.offsets[k].read(cx).state().clone())
            }
            _ => None,
        }
    }

    /// Commits the focused limit box as its blur does, before a Tab moves on from it.
    pub fn commit_focused_limit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focused = self.limits.iter().flat_map(|(k, (lo, hi))| [(*k, lo.clone()), (*k, hi.clone())]).find(|(_, b)| b.read(cx).focus_handle(cx).is_focused(window));
        if let Some((key, b)) = focused {
            self.limit_event(&b, limit_dim(key), &InputEvent::Blur, window, cx);
        }
    }

    /// A limit key's minimum and maximum boxes.
    #[cfg(test)]
    pub fn limit_boxes(&self, key: &str) -> (Entity<InputState>, Entity<InputState>) {
        self.limits[key].clone()
    }

    /// Ticks Limits as its checkbox's click does.
    #[cfg(test)]
    pub fn tick_limits(&mut self, cx: &mut Context<Self>) {
        self.use_limits = true;
        cx.emit(MateDialogEvent::CheckboxFocused("Limits"));
        cx.emit(MateDialogEvent::Changed);
        cx.notify();
    }

    /// Ticks Limits and types `text` into a limit box, as a user does; `enter` then presses Enter.
    #[cfg(test)]
    pub fn type_limit(&mut self, key: &str, max: bool, text: &str, enter: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.use_limits = true;
        let (lo, hi) = self.limits[key].clone();
        let field = if max { hi } else { lo };
        let dim = limit_dim(key);
        field.update(cx, |s, cx| s.set_value(text.to_string(), window, cx));
        self.limit_event(&field, dim, &InputEvent::Change, window, cx);
        if enter {
            self.limit_event(&field, dim, &InputEvent::PressEnter { secondary: false, shift: false }, window, cx);
        }
    }

    /// A chip's ×: live rule 6 makes that field the active one, its refill not advancing. On an edited mate, or a new
    /// one that had all its connectors, it is an edit: ✓ stays enabled, the title red "Mate needs two mate connectors."
    /// (live qa/mistakes-1125, asm371-chip-x-repick s8).
    pub fn clear_slot(&mut self, field: usize, cx: &mut Context<Self>) {
        let was_complete = self.connectors_complete();
        // An Undo step too (live mistake-asm-mate-one-connector s8).
        let before = self.pick_state();
        self.picks_undo.push(before);
        self.picks_redo.clear();
        *self.slot_mut(field) = None;
        self.active = Some(field);
        self.advance_disarmed = Some(self.field_of(field));
        self.touched |= !self.is_new || was_complete;
        cx.emit(MateDialogEvent::Changed);
        cx.notify();
    }

    pub fn set_flip(&mut self, flip_primary: bool, cx: &mut Context<Self>) {
        if self.flip_primary != flip_primary {
            self.flip_primary = flip_primary;
            cx.emit(MateDialogEvent::Changed);
            cx.notify();
        }
    }

    pub fn set_starts_inside(&mut self, inside: bool, cx: &mut Context<Self>) {
        if self.starts_inside != inside {
            self.starts_inside = inside;
            cx.emit(MateDialogEvent::Changed);
            cx.notify();
        }
    }

    pub fn set_reorient(&mut self, reorient: u8, cx: &mut Context<Self>) {
        if self.reorient != reorient {
            self.reorient = reorient;
            cx.emit(MateDialogEvent::Changed);
            cx.notify();
        }
    }

    pub fn flip(&mut self, cx: &mut Context<Self>) {
        self.note_change();
        self.flip_primary = !self.flip_primary;
        self.turned = true;
        self.touched = true;
        cx.emit(MateDialogEvent::Changed);
        cx.notify();
    }

    /// Reorient the secondary axis by 90 degrees.
    pub fn reorient(&mut self, cx: &mut Context<Self>) {
        self.note_change();
        self.reorient = (self.reorient + 1) % 4;
        self.turned = true;
        self.touched = true;
        cx.emit(MateDialogEvent::Changed);
        cx.notify();
    }

    pub fn set_type(&mut self, t: MateType, cx: &mut Context<Self>) {
        if self.mate_type != t {
            // Keep custom names; rename default ones ("Fastened 1" -> "Revolute 1",
            // in the UI language: "Fest 1" -> "Drehen 1").
            let own = |d: &Self, t: MateType| d.default_names.iter().find(|(k, _)| *k == t).map(|(_, n)| n.clone());
            if own(self, self.mate_type).is_some_and(|n| n == self.name)
                && let Some(next) = own(self, t)
            {
                self.name = next;
            } else if let Some(rest) = self.name.strip_prefix(noshape_model::default_names::base(self.mate_type.name()).as_str()) {
                self.name = format!("{}{}", noshape_model::default_names::base(t.name()), rest);
            }
            self.mate_type = t;
            self.active = self.next_active();
            cx.emit(MateDialogEvent::Changed);
            cx.notify();
        }
    }

    /// The offset or limit box with the keyboard, if one has it (for the dialog's state).
    /// The focused offset box's label: live names only the rotation's (asm-planar-rotate-45-ok s7 "Rotation angle"; the
    /// distances unlabelled, asm-fastened-offset).
    pub fn focused_offset_label(&self, cx: &App) -> Option<&'static str> {
        self.offsets[3].read(cx).is_focused().then_some("Rotation angle")
    }

    pub fn focused_offset(&self, cx: &App) -> Option<Entity<InputState>> {
        self.offsets.iter().find(|o| o.read(cx).is_focused()).map(|o| o.read(cx).state().clone()).or_else(|| self.limit_focus.clone().filter(|_| self.use_limits))
    }

    /// A selection box over these slots looks active: one of them takes the next pick, or, all picked, the first box
    /// keeps its active look (live assembly/2220; after a type switch too: asm-mate-type-switch).
    fn box_active(&self, slots: &[usize]) -> bool {
        self.active.is_some_and(|a| slots.contains(&a)) || (self.active.is_none() && slots.contains(&0) && self.editing_field.is_none())
    }

    /// A pick's chip text: "Mate connector of Part 1 <1>"; a Tangent's entity "Face of Part 1 <1>", gone "Missing
    /// entity of Part 1 <1>" (live errors-1123 mates).
    pub fn field_text(&self, field: usize, c: &MateConnectorRef) -> SharedString {
        if self.mate_type == MateType::Tangent && let Some(inst) = self.lost.get(&field) {
            return format!("Missing entity of {inst}").into();
        }
        if let Some(inst) = self.unresolved.get(&field) {
            return format!("Missing mate connector of {inst}").into();
        }
        match &c.reference {
            Reference::Implicit { on, .. } if self.mate_type == MateType::Tangent => (self.labeler)(&MateConnectorRef { reference: (**on).clone(), ..c.clone() }).into(),
            _ => (self.labeler)(c).into(),
        }
    }

    /// One Onshape selection box over some connector slots: the filled
    /// slots are its rows; it is the active box while one of them takes the
    /// next pick.
    fn query_box(&self, id: &'static str, label: &'static str, fields: &[usize], cx: &mut Context<Self>) -> AnyElement {
        let active = self.box_active(fields);
        let mut rows = Vec::new();
        for &field in fields {
            let Some(c) = self.slot(field) else { continue };
            let lost = self.lost.get(&field);
            let unresolved = self.unresolved.contains_key(&field);
            let text = self.field_text(field, c);
            let text_del = text.clone();
            // Live (qa5 MT3): "Mate connector of Part 1 <3> (Click to edit)".
            let edit_tip = format!("{text} (Click to edit)");
            let bold = self.editing_field == Some(field);
            let row = rows.len();
            rows.push(
                os::query_row(SharedString::from(format!("mc-field-{field}")), text.clone())
                    .debug_selector(move || format!("mc-field-{field}"))
                    .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                        let now = if *on { Some(field) } else { this.hovered_field.filter(|f| *f != field) };
                        if now != this.hovered_field {
                            this.hovered_field = now;
                            cx.emit(MateDialogEvent::HoverField);
                        }
                    }))
                    .when(bold, |d| d.font_weight(noshape_ui::bold()))
                    .when(lost.is_some() || unresolved, |d| d.text_color(noshape_ui::role::danger_text()))
                    .when(self.dimmed.contains(&field), |d| d.text_color(noshape_ui::role::text_hint()))
                    .hover(|d| d.bg(noshape_ui::role::row_hover()))
                    // The connector glyph opens the connector for editing.
                    .when(self.mate_type != MateType::Tangent, |d| {
                        d.child(
                            div()
                                .id(SharedString::from(format!("mc-edit-{field}")))
                                .debug_selector(move || format!("mc-edit-{field}"))
                                .tooltip(crate::ui::tooltip(edit_tip))
                                // Live: `mate-connector-qlv-item`, 15 px.
                                .map(|d| noshape_ui::chip_icon(d, crate::assets::icon("mate-connector-qlv-item", 15., cx)))
                                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    cx.emit(MateDialogEvent::EditConnector(field));
                                })),
                        )
                    })
                    .map(|d| {
                        d.child(
                            div()
                                .id(SharedString::from(format!("mc-clear-{field}")))
                                .debug_selector(move || format!("mc-clear-{field}"))
                                // The runner's chip × by its box and row (live mistake-asm-mate-one-connector s8).
                                .map(|d| crate::ui_script::mark(d, || format!("button:x:{label}:{row}")))
                                .tooltip(crate::ui::tooltip(format!("Delete {text_del}")))
                                // Live: a 16.67 px "×" (#666), 5 px padding.
                                .map(crate::os_ui::query_x)
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.clear_slot(field, cx);
                                    cx.emit(MateDialogEvent::FieldFocused);
                                })),
                        )
                    })
                    // Live: the chip's tooltip ("Mate connector of Part 1 <2> (Click to edit)"; Tangent's faces: the label),
                    // right of the chip on its line (live2 asm-dialogs-1119 chip).
                    .map(|d| crate::assembly_flyout::with_row_tip(d, if self.mate_type == MateType::Tangent { text.to_string() } else { format!("{text} (Click to edit)") }))
                    .into_any_element(),
            );
        }
        let swap = fields == [0, 1] && self.a.is_some() && self.b.is_some() && self.mate_type != MateType::Tangent;
        let fields = fields.to_vec();
        let qbox = os::query_box(id, label, active, rows).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.user_focus_field(&fields);
            cx.notify();
        }));
        // Onshape's ⇅ in the box header swaps the two connectors (which one
        // flips / reorients and which frame the offset is measured in).
        div()
            .relative()
            .child(qbox)
            .when(swap, |d| {
                d.child(
                    div()
                        .id("mate-swap")
                        .debug_selector(|| "mate-swap".into())
                        .absolute()
                        .top(noshape_ui::hairline())
                        .right(noshape_ui::spaced(5.))
                        .map(|d| noshape_ui::line_icon(d, crate::assets::icon("reorder-items-button", if noshape_ui::floating() { f32::from(noshape_ui::glyph_step(16.)) } else { 20. }, cx)))
                        .cursor_pointer()
                        // Live: `os-param-query-list-reorder-button`, the 20 px
                        // reorder-items icon at opacity 0.5, "Reorder items".
                        .opacity(noshape_ui::muted(0.5))
                        .tooltip(crate::ui::tooltip("Reorder items"))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            std::mem::swap(&mut this.a, &mut this.b);
                            this.active = this.next_active();
                            cx.emit(MateDialogEvent::Changed);
                            cx.notify();
                        })),
                )
            })
            .into_any_element()
    }
}

impl Render for MateDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.mate_type;
        // Mate type: Onshape's select (live assembly/36): open, the list
        // hangs under the emptied field, plain rows, the current type blue.
        let types: Vec<MateType> = if MATE_TYPE_ORDER.contains(&t) { MATE_TYPE_ORDER.to_vec() } else { vec![t] };
        // The type names as the assembly feature specs have them in the UI
        // language (live German "Fest", where the tooltip says "Feste Verknüpfung").
        self.type_select.update(cx, |sel, _| {
            sel.set_translated(true);
            sel.set_items(types.iter().map(|mt| (SharedString::from(mt.name()), SharedString::from(crate::i18n::spec(mt.name())))).collect(), t.name())
        });
        let type_field = div().id("mate-type-field").debug_selector(|| "mate-type-field".into()).w(noshape_ui::row_width(194.)).tooltip(crate::ui::tooltip("Mate type")).child(self.type_select.clone());
        let (ox, oy, oz, orot) = offset_axes(t);
        let has_offset = ox || oy || oz || orot;
        let lkeys = limit_keys(t);
        let mut offset_rows = v_flex();
        if self.use_offset {
            // Live (dom/dialog-mate-fastened-offset.txt): per axis a 26 px
            // "along X/Y/Z" icon and a 168 px quantity field; then the
            // "Rotate about X ▾" select (tooltip "Rotation axis") and the
            // "Rotation angle" row (12 px #666 label, 108 px field).
            // (Each box unlabelled: the ui-parity runner finds it by its order, "field:#n".)
            let axis_row = |icon: &'static str, st: &Entity<crate::quantity_field::QuantityInput>, n: usize, cx: &App| {
                h_flex()
                    .w(noshape_ui::row_width(194.))
                    .h(noshape_ui::md(29.))
                    .child(div().size(noshape_ui::sm(26.)).flex_none().flex().items_center().justify_center().child(crate::assets::icon(icon, 26., cx)))
                    .child(crate::ui_script::mark(div().w(noshape_ui::text_width(168.)).flex_grow(1.).h(noshape_ui::md(26.)).child(st.clone()), move || format!("field:#{n}")))
            };
            let mut n = 0;
            if ox {
                offset_rows = offset_rows.child(self.cfg_param(noshape_model::assembly::config::param::OFFSET_X, axis_row("xyz-along-x", &self.offsets[0], n, cx), cx));
                n += 1;
            }
            if oy {
                offset_rows = offset_rows.child(self.cfg_param(noshape_model::assembly::config::param::OFFSET_Y, axis_row("xyz-along-y", &self.offsets[1], n, cx), cx));
                n += 1;
            }
            if oz {
                offset_rows = offset_rows.child(self.cfg_param(noshape_model::assembly::config::param::OFFSET_Z, axis_row("xyz-along-z", &self.offsets[2], n, cx), cx));
            }
            if orot {
                let ax = self.rotation_axis;
                let label = ["Rotate about X", "Rotate about Y", "Rotate about Z"][ax.min(2) as usize];
                let view = cx.entity();
                let select = div()
                    .id("mate-rot-axis")
                    .w(noshape_ui::row_width(194.))
                    .h(noshape_ui::md(26.))
                    .pl(noshape_ui::spaced(6.))
                    .pr(noshape_ui::spaced(6.))
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(noshape_ui::role::border_subtle())
                    .map(noshape_ui::choice_box)
                    .cursor_pointer()
                    .tooltip(crate::ui::tooltip("Rotation axis"))
                    .child(h_flex().w_full().child(div().flex_1().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(label)).child(os::glyph(os::GLYPH_CARET, 8., noshape_ui::role::text_primary())))
                    .os_dropdown_menu("mate-rot-axis-dd", true, move |mut menu, _, _| {
                        for (k, l) in ["Rotate about X", "Rotate about Y", "Rotate about Z"].into_iter().enumerate() {
                            let v = view.clone();
                            menu = menu.item(OsMenuItem::new(l).on_click(move |_, _, cx| {
                                v.update(cx, |this, cx| {
                                    this.rotation_axis = k as u8;
                                    // The dropdown keeps the keyboard (live asm-fastened-rotate-z-90-ok s7: its unlabelled input).
                                    cx.emit(MateDialogEvent::CheckboxFocused(""));
                                    cx.emit(MateDialogEvent::Changed);
                                    cx.notify();
                                })
                            }));
                        }
                        menu
                    });
                let angle = h_flex()
                    .w(noshape_ui::row_width(194.))
                    .h(noshape_ui::md(26.))
                    .child(div().w(noshape_ui::text_width(86.)).flex_none().h_full().pl(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Rotation angle"))
                    .child(crate::ui_script::mark(div().w(noshape_ui::text_width(108.)).flex_grow(1.).h(noshape_ui::md(26.)).child(self.offsets[3].clone()), || "field:Rotation angle".into()));
                // The runner names the unlabelled select by the axis it shows (live asm-fastened-rotate-z-90-ok).
                offset_rows = offset_rows.child(crate::ui_script::mark(div().py(noshape_ui::spaced(1.5)).child(select), move || format!("dropdown:{label}"))).child(self.cfg_param(noshape_model::assembly::config::param::ROTATION, angle, cx));
            }
        }
        let mut limit_rows = v_flex();
        if self.use_limits {
            // Onshape (dom/dialog-mate-revolute-limits): per limit one 26 px
            // icon (axis letter + min / max glyph in the axis colour: X red,
            // Y green, Z blue), the right-aligned field ("No minimum" /
            // "No maximum") right after it.
            let crossed = self.crossed_limits();
            let cone = self.cone_out_of_range(cx);
            let limit_field = |key: &'static str, max: bool, st: &Entity<InputState>, cx: &App| {
                let pink = crossed.contains(&key) || (key == "cone" && cone.is_some());
                let end = if max { "Maximum" } else { "Minimum" };
                // Live errors-1123 mates: a cone out of range gives its range; else "<name>: <value>" (hm1222-matetips).
                let tip = match (key, cone) {
                    _ if crossed.contains(&key) => CROSSED_LIMITS.to_string(),
                    ("cone", Some(v)) => format!("Enter a value between 0 and 180. Current value is {}.", (v * 1e6).round() / 1e6),
                    _ => format!("{}: {}", limit_tip(key, max), st.read(cx).text()),
                };
                let icon = match (key, max) {
                    ("cone", _) => "mate-limit-cone",
                    ("rz", false) => "mate-limit-z-rot-min",
                    ("rz", true) => "mate-limit-z-rot-max",
                    ("x", false) => "mate-limit-x-lin-min",
                    ("x", true) => "mate-limit-x-lin-max",
                    ("y", false) => "mate-limit-y-lin-min",
                    ("y", true) => "mate-limit-y-lin-max",
                    (_, false) => "mate-limit-z-lin-min",
                    (_, true) => "mate-limit-z-lin-max",
                };
                let target = format!("field:{end} {}", limit_label(key));
                crate::ui_script::mark(h_flex()
                    .id(SharedString::from(format!("mate-limit-{key}-{max}")))
                    // Live: a 194 x 29 row, the field ends 26 px before the dialog's edge.
                    .w(noshape_ui::row_width(194.))
                    .h(noshape_ui::md(29.))
                    // Crossed, the field's tooltip is the error (live2 errors-1119 a5).
                    .tooltip(crate::ui::tooltip(tip))
                    .child(crate::assets::icon(&icon_path(icon), 26., cx))
                    .child(gpui_kit::base::input::input_frame(
                        div()
                            .flex_1()
                            .border_b_1()
                            .border_color(noshape_ui::role::border_subtle())
                            // Live E11: min above max turns both pink (#f9ebec, 2 px #bd3039).
                            .when(pink, |d| d.bg(noshape_ui::role::danger_soft()).border_b_2().border_color(noshape_ui::role::danger_fill()))
                            .map(noshape_ui::input_box)
                            .child(crate::os_ui::input_h(Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::typed_side(3.)).when(noshape_ui::numbers_at_end(), |i| i.text_right()), 25.)),
                    )), move || target)
            };
            // Unlabelled too: the runner's "field:#n" after the offset boxes (live asm-planar-limits-z-ok: #4 is Z's minimum).
            let mut n = if self.use_offset { [ox, oy, oz].into_iter().filter(|on| *on).count() } else { 0 };
            let indexed = |el, n: &mut usize| {
                let i = *n;
                *n += 1;
                crate::ui_script::mark(el, move || format!("field:#{i}"))
            };
            for key in lkeys {
                let (lo, hi) = &self.limits[key];
                if *key != "cone" {
                    limit_rows = limit_rows.child(indexed(limit_field(key, false, lo, cx), &mut n));
                }
                // Ball: a single maximum angle from the Z axis.
                limit_rows = limit_rows.child(indexed(limit_field(key, true, hi, cx), &mut n));
            }
        }
        let regen_error = self.regen_error(cx);
        let invalid = self.to_mate(cx).is_none();
        let pale = self.accept_pale(cx);
        let query_boxes = match t {
            // Live (dom/dialog-mate-tangent-*): one "Face, edge or vertex" field per entity.
            MateType::Tangent => vec![self.query_box("mate-q-ent-a", "Face, edge or vertex", &[0], cx), self.query_box("mate-q-ent-b", "Face, edge or vertex", &[1], cx)],
            MateType::Width => vec![self.query_box("mate-q-tab", "Tab mate connector(s)", &[0, 3], cx), self.query_box("mate-q-width", "Width mate connectors", &[1, 2], cx)],
            _ => vec![self.query_box("mate-q-mc", "Mate connectors", &[0, 1], cx)],
        };
        // Live (dom/dialog-mate-*): the flip is a boolean icon parameter
        // shown by its icon, never pressed (`flip_icon_on`).
        let flip_shown = self.flip_icon_on();
        let full_row = !matches!(t, MateType::Tangent | MateType::Width);
        let (flip_icon, reorient_icon) = (crate::assets::icon(flip_icon_name(flip_shown), 20., cx), crate::assets::icon("realign-mate-dialog", 20., cx));
        v_flex()
            .id("mate-dialog")
            .debug_selector(|| "mate-dialog".into())
            .key_context("FeatureDialog")
            .track_focus(&self.focus)
            // Onshape feature dialog frame (§3.9): white at 95%, no border or
            // radius, shadow 0 5 10 rgba(0,0,0,.2).
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .on_action(cx.listener(|_, _: &crate::actions::Accept, _, cx| cx.emit(MateDialogEvent::Accept)))
            .on_action(cx.listener(|_, _: &crate::actions::Cancel, _, cx| cx.emit(MateDialogEvent::Cancel)))
            .on_action(cx.listener(|this, _: &crate::actions::FlipPrimaryAxis, _, cx| this.flip(cx)))
            .on_action(cx.listener(|_, _: &crate::actions::AcceptAndRepeat, _, cx| cx.emit(MateDialogEvent::AcceptAndNew)))
            .child(
                noshape_ui::narrow_header()
                    .child(
                        div()
                            .id("mate-title")
                            .debug_selector(|| "mate-title".into())
                            .flex_1()
                            
                            
                            .text_color(if regen_error.is_some() { noshape_ui::role::danger_text() } else { noshape_ui::role::text_primary() })
                            .truncate()
                            .child(crate::ui::user_text(self.name.clone()))
                            // Live: the title's tooltip is the name, the regeneration error, or why it is inactive
                            // (errors-1123 mates: "Fastened 1 is inactive: one or more instances is suppressed.").
                            .tooltip(crate::ui::tooltip(regen_error.or_else(|| self.inactive_tip()).unwrap_or_else(|| self.name.clone()))),
                    )
                    // Configure mode: only ✕ (live 194).
                    .when(self.configuring.is_none(), |d| d.child(
                        div()
                            .id("mate-ok")
                            .map(|d| noshape_ui::accept_box(d, pale, !invalid))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(MateDialogEvent::Accept))),
                    ))
                    .child(
                        div()
                            .id("mate-cancel")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(MateDialogEvent::Cancel))),
                    ),
            )
            .child(
                // Live (dom/assembly-revolute-dialog-both.txt): the select flush
                // at the top-left (28 px row), each query box 3 px in and 5 px
                // below, 5 px before the 27 px checkbox rows (no gaps).
                v_flex()
                    .pb(noshape_ui::spaced(2.))
                    // Live dom/dialog-mate-tangent-*, -width-*: no mate type select.
                    .when(full_row, |d| d.child(div().h(noshape_ui::select_height(28.)).when(noshape_ui::floating(), |d| d.mb(px(noshape_ui::t().space.xxs))).child(type_field)))
                    .children(query_boxes.into_iter().map(|q| div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(q)))
                    .child(div().h(noshape_ui::spaced(5.)))
                    .when(t == MateType::Tangent, |d| {
                        d.child(os::param_checkbox("mate-tangent-prop", "Tangent propagation", self.tangent_propagation).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.note_toggle();
                            this.tangent_propagation = !this.tangent_propagation;
                            cx.emit(MateDialogEvent::CheckboxFocused("Tangent propagation"));
                            cx.emit(MateDialogEvent::Changed);
                            cx.notify();
                        })))
                    })
                    .when(has_offset, |d| {
                        let offset = os::param_checkbox("mate-offset", "Offset", self.use_offset).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.note_toggle();
                            this.use_offset = !this.use_offset;
                            cx.emit(MateDialogEvent::CheckboxFocused("Offset"));
                            cx.emit(MateDialogEvent::Changed);
                            cx.notify();
                        }));
                        d.child(self.cfg_param(noshape_model::assembly::config::param::OFFSET, offset, cx)).when(self.use_offset, |d| d.child(offset_rows))
                    })
                    .when(!lkeys.is_empty(), |d| {
                        let follows = has_offset && !self.use_offset;
                        d.child(os::next_checkbox("mate-limits", "Limits", self.use_limits).when(!follows, |d| d.mt(px(noshape_ui::row_gap(0.)))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.note_toggle();
                            this.use_limits = !this.use_limits;
                            cx.emit(MateDialogEvent::CheckboxFocused("Limits"));
                            cx.emit(MateDialogEvent::Changed);
                            cx.notify();
                        })))
                        .when(self.use_limits, |d| d.child(limit_rows))
                    })
                    // Onshape's bottom row: flip primary axis, reorient secondary
                    // axis, animate, Solve; the help ? at the right. Live
                    // dom/dialog-mate-tangent-*: Tangent has only the flip (26 px
                    // row); dialog-mate-width-*: Width has no tools, only the help
                    // row (os-help-button-row-spacer, 22 px).
                    .child(
                        h_flex()
                            .mt(px(noshape_ui::row_gap(0.)))
                            .h(noshape_ui::md(match t { MateType::Width => 22., MateType::Tangent => 26., _ => 30. }))
                            .px(noshape_ui::inset(3.))
                            .joined()
                            .gap(noshape_ui::between(4.))
                            .when(t != MateType::Width, |d| {
                                d.child(crate::ui_script::mark(
                                    axis_tool("mate-flip", flip_icon, "Flip primary axis (a)", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        // Live asm-revolute-flip-primary: the clicked icon keeps the focus.
                                        cx.emit(MateDialogEvent::CheckboxFocused(""));
                                        this.flip(cx)
                                    })),
                                    || "button:Opposite direction".into(),
                                ))
                            })
                            .when(full_row, |d| d.child(crate::ui_script::mark(axis_tool("mate-reorient", reorient_icon, "Reorient secondary axis", !self.reorient.is_multiple_of(4)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.reorient(cx))), || "button:Reorient secondary axis".into())))
                            // Animate: preview the mate's motion (mates with degrees of freedom).
                            .when(full_row, |d| {
                                let can = !noshape_model::assembly::eval::mate_dofs(t).is_empty();
                                d.child(
                                    div()
                                        .id("mate-animate")
                                        .debug_selector(|| "mate-animate".into())
                                        .map(|d| noshape_ui::field_tool(d, 26.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(|d| d.bg(noshape_ui::role::state_hover()))
                                        .when(self.animating, |d| d.bg(noshape_ui::role::state_pressed()))
                                        // Live: `ns-mate-play`, the play-dialog icon.
                                        .tooltip(crate::ui::tooltip("Animate mate degree of freedom"))
                                        .child(crate::assets::icon("play-dialog", 20., cx))
                                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                            if !can {
                                                return;
                                            }
                                            this.animating = !this.animating;
                                            cx.emit(MateDialogEvent::Animate);
                                            cx.notify();
                                        })),
                                )
                            })
                            .when(full_row, |d| d.child(
                                // Live dom dialog-mate-fastened-filled: 52 x 21, 1 px
                                // `#aaa`, radius 3.5, 12.25 px.
                                div()
                                    .id("mate-solve")
                                    .debug_selector(|| "mate-solve".into())
                                    .h(noshape_ui::md(21.))
                                    .px(noshape_ui::spaced(10.))
                                    .flex()
                                    .items_center()
                                    .bg(noshape_ui::role::surface_panel())
                                    .border_1()
                                    .border_color(noshape_ui::role::border_control())
                                    .rounded(noshape_ui::corner(3.5))
                                    .text_size(noshape_ui::text_step(12.25))
                                    .text_color(noshape_ui::role::text_primary())
                                    .cursor_pointer()
                                    .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_strip())))
                                    .map(noshape_ui::pane_button)
                                    .child("Solve")
                                    .tooltip(crate::ui::tooltip("Solve full assembly"))
                                    .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(MateDialogEvent::Solve))),
                            ))
                            .child(div().flex_1())
                            .child(
                                crate::ui::help_mark_or(
                                    "Mates",
                                    div()
                                        .size(noshape_ui::length::glyph_md())
                                        .when(t == MateType::Tangent, |d| d.mt(noshape_ui::spaced(4.)))
                                        .mr(noshape_ui::inset(4.))
                                        .rounded(noshape_ui::round())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(crate::ui::glyph("help-dot", 15.6, noshape_ui::role::icon_help())),
                                ),
                            ),
                    )
                    // Configure mode: the mate's suppression as a checkbox (live 195).
                    .when(self.configuring.is_some(), |d| {
                        let unsup = os::param_checkbox("mate-unsuppressed", "Unsuppressed", !self.suppressed);
                        d.child(self.cfg_param(noshape_model::assembly::config::param::UNSUPPRESSED, unsup, cx))
                    }),
            )
    }
}

/// Onshape's order in the mate type select (live behaviours: Slider,
/// Cylindrical, Revolute, Pin slot, Planar, Ball, Fastened, Parallel);
/// Tangent and Width are separate tools.
const MATE_TYPE_ORDER: [MateType; 8] = [MateType::Slider, MateType::Cylindrical, MateType::Revolute, MateType::PinSlot, MateType::Planar, MateType::Ball, MateType::Fastened, MateType::Parallel];

/// The Flip primary axis icon: `on` = `flip-direction`, else `-opposite`
/// (see `MateDialog::flip_icon_on`).
pub fn flip_icon_name(on: bool) -> &'static str {
    if on { "flip-direction" } else { "flip-direction-opposite" }
}

#[cfg(test)]
mod limit_text_tests {
    use super::*;

    /// Interaction-feel "Type order": the type select lists live's eight in live's order.
    #[::core::prelude::v1::test]
    fn the_type_select_lists_lives_order() {
        assert_eq!(MATE_TYPE_ORDER.map(|t| t.name()), ["Slider", "Cylindrical", "Revolute", "Pin slot", "Planar", "Ball", "Fastened", "Parallel"]);
    }

    #[::core::prelude::v1::test]
    fn limits_commit_with_units_like_onshape() {
        // qa4 round 4 S2-a: "50" → "50 mm" (offsets do the same); rotations
        // in degrees; "No minimum" and empty stay.
        let units = noshape_units::UnitPrefs::default();
        let vars = std::collections::BTreeMap::new();
        assert_eq!(commit_limit_text("50", limit_dim("z"), &units, &vars).as_deref(), Some("50 mm"));
        assert_eq!(commit_limit_text("90", limit_dim("rz"), &units, &vars).as_deref(), Some("90 deg"));
        assert_eq!(commit_limit_text("No minimum", limit_dim("z"), &units, &vars), None);
        assert_eq!(commit_limit_text("", limit_dim("x"), &units, &vars), None);
        assert_eq!(commit_limit_text("50 mm", limit_dim("x"), &units, &vars), None);
    }
}

#[cfg(test)]
mod limit_enter_tests {
    use super::{limit_enter_accepts, limit_tip};

    /// Live hm1222-matetips: every limit box named by its axis, end and measure.
    #[::core::prelude::v1::test]
    fn limit_boxes_are_named_as_live() {
        for (key, min, max) in [
            ("x", "Limit X minimum distance", "Limit X maximum distance"),
            ("y", "Limit Y minimum distance", "Limit Y maximum distance"),
            ("z", "Limit Z minimum distance", "Limit Z maximum distance"),
            ("rz", "Limit axial Z minimum angle", "Limit axial Z maximum angle"),
        ] {
            assert_eq!((limit_tip(key, false), limit_tip(key, true)), (min, max));
        }
        assert_eq!(limit_tip("cone", true), "Limit cone maximum angle");
    }

    /// Live (qa5 10-26 p6 (2)): Z max "No maximum" → `5` + Enter applies
    /// "5 mm" and keeps the dialog; the second Enter accepts.
    #[::core::prelude::v1::test]
    fn enter_on_a_new_limit_applies_then_accepts() {
        assert!(!limit_enter_accepts(Some(""), "5 mm"));
        assert!(limit_enter_accepts(Some("5 mm"), "5 mm"));
        // Nothing typed: Enter accepts at once.
        assert!(limit_enter_accepts(Some(""), ""));
    }
}

#[cfg(test)]
mod advance_tests {
    use super::{ConnectorLabeler, MateDialog};
    use gpui_kit::{App, AppContext as _, Bounds, Point, TestAppContext, Window, WindowBounds, WindowOptions, px, size};
    use noshape_model::assembly::{InstanceId, Mate, MateConnectorRef, MateId, MateType};
    use noshape_model::reference::{DatumPlane, Reference};

    fn connector(i: u64) -> MateConnectorRef {
        MateConnectorRef { instance: InstanceId(i), path: Vec::new(), reference: Reference::Plane(DatumPlane::Top), flip: false, rotate_quarters: 0, connector: None, align: None, moved: None }
    }

    fn dialog(cx: &mut TestAppContext, t: MateType) -> gpui_kit::Entity<MateDialog> {
        cx.update(gpui_kit::init);
        let mate = Mate::new(MateId(1), format!("{} 1", t.name()), t, connector(1), connector(2));
        let mut dialog = None;
        cx.update(|cx| {
            let bounds = Bounds { origin: Point::default(), size: size(px(800.), px(600.)) };
            gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
                let labeler: ConnectorLabeler = std::sync::Arc::new(|c: &MateConnectorRef| format!("{:?}", c.instance));
                let d = cx.new(|cx| MateDialog::new(mate, true, labeler, noshape_units::UnitPrefs::default(), Default::default(), window, cx));
                dialog = Some(d.clone());
                d
            })
            .unwrap();
        });
        dialog.unwrap()
    }

    fn in_window<R>(cx: &mut TestAppContext, f: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        cx.update(|cx| {
            let w = cx.windows()[0];
            w.update(cx, |_, window, cx| f(window, cx)).unwrap()
        })
    }

    fn set(cx: &mut TestAppContext, d: &gpui_kit::Entity<MateDialog>, i: u64) -> bool {
        cx.update(|cx| d.update(cx, |d, cx| d.set_connector(connector(i), cx)))
    }

    fn state(cx: &mut TestAppContext, d: &gpui_kit::Entity<MateDialog>) -> (Option<usize>, Option<u64>, Option<u64>) {
        cx.update(|cx| {
            let d = d.read(cx);
            (d.active, d.a.as_ref().map(|c| c.instance.0), d.b.as_ref().map(|c| c.instance.0))
        })
    }

    /// Auto-advance in mates (live behaviours "psui (2026-10-31, PRIORITY) selection-field auto-advance", request
    /// 1650): Tangent's first "Face, edge or vertex" (≤1) passes the focus to the second; the second, the last field,
    /// keeps it and a new pick replaces its entity.
    #[gpui::test]
    fn tangent_mate_first_entity_advances_and_the_second_keeps_the_focus(cx: &mut TestAppContext) {
        let d = dialog(cx, MateType::Tangent);
        assert_eq!(state(cx, &d).0, Some(0));
        assert!(set(cx, &d, 1));
        assert_eq!(state(cx, &d), (Some(1), Some(1), None), "first field full: on to the second");
        assert!(set(cx, &d, 2));
        assert_eq!(state(cx, &d), (Some(1), Some(1), Some(2)), "the last field keeps the focus");
        assert!(set(cx, &d, 3));
        assert_eq!(state(cx, &d), (Some(1), Some(1), Some(3)), "a new pick replaces");
    }

    /// Live (behaviours "skasm (2026-11-04 01:43, P2)", 1962): Undo takes the newest pick back out, newest first;
    /// Redo puts it back.
    #[gpui::test]
    fn undo_takes_the_newest_pick_back(cx: &mut TestAppContext) {
        let d = dialog(cx, MateType::Fastened);
        let history = |cx: &mut TestAppContext| cx.update(|cx| d.read(cx).pick_history());
        let undo = |cx: &mut TestAppContext, redo: bool| in_window(cx, |window, cx| d.update(cx, |d, cx| d.undo_pick(redo, window, cx)));
        assert_eq!(history(cx), (false, false));
        assert!(set(cx, &d, 1));
        assert!(set(cx, &d, 2));
        assert_eq!(history(cx), (true, false));
        assert!(undo(cx, false));
        assert_eq!(state(cx, &d).1.zip(Some(state(cx, &d).2)), Some((1, None)), "the last pick out");
        assert_eq!(history(cx), (true, true));
        assert!(undo(cx, false));
        assert_eq!((state(cx, &d).1, state(cx, &d).2), (None, None));
        assert_eq!(history(cx), (false, true));
        assert!(!undo(cx, false), "nothing left");
        assert!(undo(cx, true));
        assert_eq!(state(cx, &d).1, Some(1), "Redo puts it back");
    }

    /// Live asm40-fastened-flip-edit-later, asm40-slider-offset-edit-later: Opposite direction and a value applied are
    /// Undo steps of the open dialog too, and Undo puts the value back.
    #[gpui::test]
    fn a_flip_and_a_value_applied_are_undo_steps(cx: &mut TestAppContext) {
        let d = dialog(cx, MateType::Slider);
        let history = |cx: &mut TestAppContext| cx.update(|cx| d.read(cx).pick_history());
        let undo = |cx: &mut TestAppContext| in_window(cx, |window, cx| d.update(cx, |d, cx| d.undo_pick(false, window, cx)));
        cx.update(|cx| d.update(cx, |d, cx| d.flip(cx)));
        assert_eq!(history(cx), (true, false), "the flip is a step");
        let flipped = cx.update(|cx| d.read(cx).flip_primary);
        assert!(undo(cx));
        assert_eq!(cx.update(|cx| d.read(cx).flip_primary), !flipped, "Undo flips back");
        cx.update(|cx| d.update(cx, |d, cx| d.tick_limits(cx)));
        let max = |cx: &mut TestAppContext| cx.update(|cx| d.read(cx).limits["z"].1.read(cx).value().to_string());
        let before = max(cx);
        in_window(cx, |window, cx| d.update(cx, |d, cx| d.type_limit("z", true, "30", true, window, cx)));
        assert_eq!(max(cx), "30 mm");
        assert!(undo(cx));
        assert_eq!(max(cx), before, "Undo puts the value back");
        assert!(cx.update(|cx| d.read(cx).use_limits), "the tick stays");
    }

    /// Enter in a limit box: a value typed again as it was ("30" over "30 mm") is applied and stays selected, the dialog
    /// open (live hm1227-asm-slidersign-sameway s74); Enter with nothing typed accepts (qa5 P2-A2).
    #[gpui::test]
    fn enter_on_the_same_limit_typed_again_keeps_the_dialog(cx: &mut TestAppContext) {
        let d = dialog(cx, MateType::Slider);
        let accepted = std::rc::Rc::new(std::cell::Cell::new(0));
        let count = accepted.clone();
        cx.update(|cx| cx.subscribe(&d, move |_, ev, _| if matches!(ev, super::MateDialogEvent::Accept) { count.set(count.get() + 1) }).detach());
        cx.update(|cx| d.update(cx, |d, cx| d.tick_limits(cx)));
        let typed = |cx: &mut TestAppContext, text: &str| in_window(cx, |window, cx| d.update(cx, |d, cx| d.type_limit("z", true, text, true, window, cx)));
        typed(cx, "30");
        assert_eq!(accepted.get(), 0, "a new value is applied, the dialog stays");
        typed(cx, "30");
        let (value, selected) = cx.update(|cx| {
            let field = d.read(cx).limits["z"].1.read(cx);
            (field.value().to_string(), field.selected_range())
        });
        assert_eq!((accepted.get(), value.as_str(), selected), (0, "30 mm", 0..5), "the same value typed again: the dialog stays, the value selected");
        in_window(cx, |window, cx| d.update(cx, |d, cx| {
            let field = d.limits["z"].1.clone();
            d.limit_event(&field, super::limit_dim("z"), &super::InputEvent::PressEnter { secondary: false, shift: false }, window, cx);
        }));
        assert_eq!(accepted.get(), 1, "Enter with nothing typed accepts");
    }

    /// Live (behaviours "skasm (2026-11-04 00:22, P3)" (a)): a second pick on the same instance goes in, and the
    /// mate can't be made: "Mate connectors are on same instance."; the same connector again adds nothing
    /// (asm-cylindrical-pin-hole: two clicks on one hole face leave one chip).
    #[gpui::test]
    fn two_picks_on_one_instance_are_taken_and_flagged(cx: &mut TestAppContext) {
        let d = dialog(cx, MateType::Fastened);
        assert!(set(cx, &d, 1));
        assert!(!set(cx, &d, 1), "the same connector again is not taken");
        assert_eq!(state(cx, &d).2, None);
        let side = MateConnectorRef { reference: Reference::Plane(DatumPlane::Front), ..connector(1) };
        assert!(cx.update(|cx| d.update(cx, |d, cx| d.set_connector(side, cx))), "another face of the same instance goes in");
        assert_eq!(state(cx, &d).1.zip(state(cx, &d).2), Some((1, 1)));
        cx.update(|cx| {
            let d = d.read(cx);
            assert!(d.same_instance() && d.to_mate(cx).is_none(), "✓ stays disabled");
            assert!(d.regen_error(cx).is_some_and(|e| e.ends_with(super::SAME_INSTANCE)));
        });
    }

    /// Fastened's one "Mate connectors" field (≤2) takes two and keeps the focus (no field after it); a third pick
    /// drops the oldest (FIFO).
    #[gpui::test]
    fn mate_connectors_keep_the_focus_full_and_drop_the_oldest(cx: &mut TestAppContext) {
        let d = dialog(cx, MateType::Fastened);
        assert!(set(cx, &d, 1));
        assert!(!cx.update(|cx| d.read(cx).connectors_complete()));
        assert!(set(cx, &d, 2));
        assert_eq!(state(cx, &d), (Some(0), Some(1), Some(2)));
        // Still taking picks, but both are in: the mate's heads-up panel shows (live 2220).
        assert!(cx.update(|cx| { let d = d.read(cx); d.awaiting_pick() && d.connectors_complete() }));
        assert!(set(cx, &d, 3));
        assert_eq!(state(cx, &d), (Some(0), Some(2), Some(3)), "the oldest went");
    }
}
