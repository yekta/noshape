//! Drawing editor: Onshape's Weld symbol dialog (live drawing/140–159),
//! laid out like the symbol: Flip symbol (ISO: + Flip identification line)
//! and the Joint spacer (ANSI), Stagger (Left / Right radios) and
//! Symmetric; the other side's rows above the reference line (Groove, Root
//! opening, Finishing (ANSI), Contour, then the joint row: size, second
//! size, joint ▾, length, pitch) and the arrow side's mirrored below it; a
//! live preview of the symbol on the line, the Reference text area at the
//! tail, the field-weld flags and All around at the arrow end. Select the
//! joint (an edge or vertex), click to place; the dialog stays open until ✓.
//! The standard is the drawing's or Drawing properties › Annotations › Weld
//! symbols › Standard.

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::weld::{FINISHES, JointSpacer, WeldContour, WeldFlag, WeldJoint, WeldSide, WeldSpec};
use noshape_model::drawing::{AnnotationKind, ViewId};

/// Text boxes of one side, in [`WeldDlg::inputs`] order.
const SIDE_FIELDS: usize = 6;
const SIZE: usize = 0;
const DEPTH: usize = 1;
const LENGTH: usize = 2;
const PITCH: usize = 3;
const ROOT: usize = 4;
const GROOVE: usize = 5;

/// Dialog geometry (px, from the live dialog): width, the label column's
/// right edge, the joint row's left edge, box size and row pitch.
const WIDTH: f32 = 537.;
const LABEL_RIGHT: f32 = 250.;
const ROW_LEFT: f32 = 152.;
const BOX: f32 = 50.;
const ROW: f32 = 35.;
/// Half the room between All around and the flag beside it in the new look.
const HALF_TO_FLAG: f32 = 5.5;
/// Between the switches at the left and what stands beside them, and between the fields of a row.
fn field_gap() -> f32 {
    if noshape_ui::floating() { noshape_ui::t().space.sm } else { 2. }
}

/// Where the joint's row begins; in the new look every name of the right column too.
fn row_left() -> f32 {
    if noshape_ui::floating() { ROW_LEFT + field_gap() } else { ROW_LEFT }
}

/// Where the joint's picker stands in its row of fields; in the new look every single field stands under it.
fn picker_left() -> f32 {
    row_left() + 2. * (BOX + field_gap())
}

/// A row of fields, with room between it and the next.
fn row_height() -> Pixels {
    if noshape_ui::floating() { px(noshape_ui::t().size.control + noshape_ui::t().space.xs) } else { noshape_ui::md(ROW) }
}

/// The first of two settings in a line that begins `inset` px in: the second stands at [`row_left`].
fn first(setting: Div, inset: f32, own: f32) -> Div {
    if !noshape_ui::floating() {
        return setting.w(noshape_ui::text_width(own));
    }
    setting.w(px(ROW_LEFT) - noshape_ui::spaced(inset)).mr(px(field_gap()))
}

/// How far the switches under the leader's picture stand below its arrow in the new look.
fn under_arrow() -> Pixels {
    if noshape_ui::floating() { px(noshape_ui::t().space.lg) } else { px(0.) }
}

/// How wide the row of five fields is.
fn five_fields() -> f32 {
    5. * BOX + 4. * field_gap()
}

/// A setting as wide as its place: its switch stands at the end of it.
fn as_wide(id: &'static str) -> crate::drawing_chrome::DrCheckbox {
    let check = crate::drawing_chrome::DrCheckbox::new(id);
    if noshape_ui::floating() { check } else { check.inline() }
}

/// A switch of the right column: its row ends where the row of five fields does.
fn among_fields(switch: Div) -> Div {
    if noshape_ui::floating() { switch.w(px(five_fields())) } else { switch }
}

/// The name before a field of the right column, on the line of the switches' names.
fn field_name(name: Div) -> Div {
    name.w(px(picker_left() - row_left())).pl(noshape_ui::text_inset()).pr(noshape_ui::spaced(8.))
}

/// Weld dialog state.
pub struct WeldDlg {
    pub spec: WeldSpec,
    /// The symbol being edited (or placed by this dialog: `placed`).
    pub edit: Option<u64>,
    pub placed: bool,
    /// The joint the arrow points at (view, point; sheet when no view).
    pub target: Option<(Option<ViewId>, [f64; 2])>,
    /// Text boxes: the arrow side's [`SIDE_FIELDS`], then the other side's.
    inputs: Vec<Entity<InputState>>,
    reference: Entity<TextareaState>,
}

type SetSpec = std::rc::Rc<dyn Fn(&mut WeldSpec)>;

/// A checkbox / radio handler changing the dialog's spec.
fn weld_set(f: SetSpec, cx: &mut Context<DrawingEditor>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    cx.listener(move |this: &mut DrawingEditor, _: &bool, _, cx| {
        if let Some(d) = &mut this.weld_dlg {
            f(&mut d.spec);
        }
        cx.notify();
    })
}

/// Icon of a joint (`below`: the arrow side's, mirrored).
fn joint_icon(j: WeldJoint, below: bool) -> Option<String> {
    let slug = match j {
        WeldJoint::None => return None,
        WeldJoint::SquareGroove => "square-groove",
        WeldJoint::VGroove => "v-groove",
        WeldJoint::UGroove => "u-groove",
        WeldJoint::JGroove => "j-groove",
        WeldJoint::BevelGroove => "bevel-groove",
        WeldJoint::BevelButtBroadRoot => "bevel-butt-broad-root",
        WeldJoint::VFlareGroove => "v-flare-groove",
        WeldJoint::BevelFlareGroove => "bevel-flare-groove",
        WeldJoint::Bead => "bead",
        WeldJoint::Fillet => "fillet",
        WeldJoint::PlugSlot => "plug-slot",
        WeldJoint::Seam => "seam",
        WeldJoint::Spot => "spot",
        WeldJoint::SeamCentered => return Some("weld-seam-centered".into()),
        WeldJoint::SpotCentered => return Some("weld-spot-centered".into()),
    };
    Some(format!("weld-{slug}{}", if below { "-below" } else { "" }))
}

/// The dropdown list's version of a glyph icon (upright, centred).
fn menu_icon(icon: Option<String>) -> Option<String> {
    icon.map(|i| i.replacen("weld-", "weld-menu-", 1))
}

/// The joint picker box's icon: Onshape shows the upright list icon on both
/// sides (never the mirrored reference-line glyph); spot and seam use a
/// smaller circle than their full-cell list icons.
fn picker_icon(j: WeldJoint) -> Option<String> {
    match j {
        WeldJoint::Spot => Some("weld-picker-spot".into()),
        WeldJoint::Seam => Some("weld-picker-seam".into()),
        _ => menu_icon(joint_icon(j, false)),
    }
}

fn spacer_icon(s: JointSpacer) -> Option<&'static str> {
    Some(match s {
        JointSpacer::None => return None,
        JointSpacer::DoubleV => "weld-double-v",
        JointSpacer::DoubleBevel => "weld-double-bevel",
        JointSpacer::DoubleU => "weld-double-u",
        JointSpacer::DoubleJ => "weld-double-j",
        JointSpacer::DoubleFlareV => "weld-double-flare-v",
        JointSpacer::DoubleFlareBevel => "weld-double-flare-bevel",
    })
}

impl DrawingEditor {
    fn new_weld_dlg(&mut self, spec: WeldSpec, edit: Option<u64>, window: &mut Window, cx: &mut Context<Self>) -> WeldDlg {
        let vals = |s: &WeldSide| [s.size.clone(), s.depth.clone(), s.length.clone(), s.pitch.clone(), s.root.clone(), s.groove.clone()];
        let inputs = vals(&spec.arrow).into_iter().chain(vals(&spec.other)).map(|v| cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(v))).collect();
        let reference = cx.new(|cx| TextareaState::new(window, cx).rows(3).default_value(spec.reference.clone().unwrap_or_default()));
        WeldDlg { spec, edit, placed: false, target: None, inputs, reference }
    }

    /// Create / drop the dialog with the Weld symbol tool (called from render).
    pub fn sync_weld_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Weld);
        let placing = self.weld_dlg.as_ref().is_some_and(|d| d.edit.is_none());
        if active && self.weld_dlg.is_none() {
            self.weld_dlg = Some(self.new_weld_dlg(WeldSpec::default(), None, window, cx));
        } else if !active && placing {
            self.weld_dlg = None;
        }
    }

    /// Edit… on a weld symbol.
    pub fn open_weld_edit(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(spec) = self.current_sheet().annotations.iter().find(|a| a.id == id).and_then(|a| match &a.kind {
            AnnotationKind::Weld { spec, .. } => Some((**spec).clone()),
            _ => None,
        }) else {
            return;
        };
        self.tool = Tool::Select;
        self.weld_dlg = Some(self.new_weld_dlg(spec, Some(id), window, cx));
        cx.notify();
    }

    /// The spec with the typed texts.
    fn weld_spec(&self, cx: &App) -> Option<WeldSpec> {
        let d = self.weld_dlg.as_ref()?;
        let v = |i: usize| d.inputs[i].read(cx).value().trim().to_string();
        let mut s = d.spec.clone();
        for (k, side) in [&mut s.arrow, &mut s.other].into_iter().enumerate() {
            let o = k * SIDE_FIELDS;
            side.size = v(o + SIZE);
            side.depth = v(o + DEPTH);
            side.length = v(o + LENGTH);
            side.pitch = v(o + PITCH);
            side.root = v(o + ROOT);
            side.groove = v(o + GROOVE);
        }
        let r = d.reference.read(cx).value().to_string();
        s.reference = (s.reference.is_some() || !r.trim().is_empty()).then_some(r);
        Some(s)
    }

    /// Weld tool clicks: the joint, then the symbol's place (the dialog
    /// stays open on the placed symbol until ✓). True when used.
    pub fn weld_click(&mut self, cx: &mut Context<Self>) -> bool {
        if !matches!(self.tool, Tool::Weld) {
            return false;
        }
        let c = self.cursor;
        let target = self.weld_dlg.as_ref().and_then(|d| d.target);
        match target {
            None => {
                let t = self.pk().weld_target(c);
                if let Some(d) = &mut self.weld_dlg {
                    d.target = Some(t);
                }
            }
            Some((view, target)) => {
                let Some(spec) = self.weld_spec(cx) else { return true };
                let id = self.current_sheet().next_annotation_id();
                self.edit_sheet("Weld symbol", cx, |s| s.annotations.push(noshape_scene::drawing_tools::weld(id, view, target, spec, c)));
                if let Some(d) = &mut self.weld_dlg {
                    d.edit = Some(id);
                    d.placed = true;
                }
                self.tool = Tool::Select;
                self.selection = vec![Sel::Annotation(id)];
            }
        }
        cx.notify();
        true
    }

    /// The leader preview while placing.
    pub fn weld_overlay(&self, overlay: &mut crate::drawing_scene::Overlay) {
        let Some((view, t)) = self.weld_dlg.as_ref().and_then(|d| d.target) else { return };
        let t = match view.and_then(|v| self.placement(v)) {
            Some(pl) => pl.to_sheet(t),
            None => t,
        };
        let c = self.cursor;
        let k = if c[0] >= t[0] { 1.0 } else { -1.0 };
        overlay.lines.push((vec![t, c, [c[0] + 26.0 * k, c[1]]], true));
    }

    /// ✓ applies the dialog to the symbol; ✕ drops a symbol this dialog
    /// placed (an edited one keeps its old settings).
    pub fn close_weld_dlg(&mut self, ok: bool, cx: &mut Context<Self>) {
        let spec = self.weld_spec(cx);
        let Some(d) = self.weld_dlg.take() else { return };
        match (ok, d.edit, spec) {
            (true, Some(id), Some(spec)) => self.edit_sheet("Edit weld symbol", cx, |s| {
                if let Some(AnnotationKind::Weld { spec: sp, .. }) = s.annotations.iter_mut().find(|a| a.id == id).map(|a| &mut a.kind) {
                    **sp = spec;
                }
            }),
            (false, Some(id), _) if d.placed => {
                self.edit_sheet("Weld symbol", cx, |s| s.annotations.retain(|a| a.id != id));
                self.selection.clear();
            }
            _ => {}
        }
        self.tool = Tool::Select;
        cx.notify();
    }

    pub fn render_weld_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.weld_dlg.as_ref()?;
        let s = d.spec.clone();
        let inputs = d.inputs.clone();
        let reference = d.reference.clone();
        let can_accept = d.edit.is_some();
        let iso = !self.drawing.weld_ansi();
        let ed = cx.entity();
        let set = weld_set;
        let ink = noshape_ui::role::text_primary();
        let check = |id: &'static str, label: &'static str, on: bool, enabled: bool, f: fn(&mut WeldSpec), cx: &mut Context<Self>| {
            div().when(!enabled, |d| d.opacity(noshape_ui::greyed(0.45))).child(as_wide(id).label(label).checked(on).when(enabled, |c| c.on_click(set(std::rc::Rc::new(f), cx))))
        };
        // One of Stagger's two sides; the new look's mark stands before its name, as a checkbox's does.
        let side = |id: &'static str, name: &'static str, on: bool, f: fn(&mut WeldSpec), cx: &mut Context<Self>| {
            let pick = set(std::rc::Rc::new(f), cx);
            if !noshape_ui::floating() {
                return v_flex().items_center().child(Radio::new(id).checked(on).on_click(pick)).child(name).into_any_element();
            }
            h_flex()
                .id(id)
                .h(noshape_ui::sm(20.))
                .gap(noshape_ui::check_gap(9.))
                .cursor_pointer()
                .map(noshape_ui::check_item)
                .child(noshape_ui::page_radio(on, div))
                .child(name)
                .on_click(move |_, w, cx| pick(&true, w, cx))
                .into_any_element()
        };
        // A 50 × 30 dropdown showing an icon (joints, spacers) or a name.
        let dropdown = |id: SharedString, icon: Option<String>, label: String, items: Vec<(Option<String>, String, bool, SetSpec)>| {
            let ed = ed.clone();
            let btn = Button::new(id.clone()).ghost().xsmall().w(px(BOX)).h(noshape_ui::item_height(30.)).dropdown_caret(true).border_1().border_color(noshape_ui::role::border_field()).rounded(px(noshape_ui::t().radius.control)).map(noshape_ui::choice_value).map(noshape_ui::input_box);
            let btn = match icon {
                // Live (icons2, weld-joint-*-raw): the icon 10 px from the box's
                // left and the caret at +34 (10 px in from both sides).
                Some(i) => btn.px(if noshape_ui::floating() { px(noshape_ui::t().space.xs) } else { noshape_ui::spaced(10.) }).child(crate::ui::glyph(&i, 20., ink)),
                None => btn.label(label),
            };
            btn.os_dropdown_menu(SharedString::from(format!("{id}-dd")), false, move |mut m, _, _| {
                for (icon, l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    // Glyph lists (joints, spacers): glyph + name, no check.
                    let any_icon = items.iter().any(|i| i.0.is_some());
                    let mut item = crate::os_menu::OsMenuItem::new(l.clone()).checked(*on && !any_icon);
                    if let Some(i) = icon {
                        item = item.icon_name(i);
                    }
                    m = m.item(item.on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(d) = &mut t.weld_dlg {
                                f(&mut d.spec);
                            }
                            cx.notify();
                        })
                    }));
                }
                m
            })
        };
        let boxed = |i: usize| div().w(px(BOX)).h(noshape_ui::md(30.)).child(Input::new(&inputs[i]).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).small().map(noshape_ui::kit_field));
        // A labelled row: the label right-aligned before the control.
        let row = |l: &'static str, body: AnyElement| {
            let name = div().text_size(noshape_ui::text_step(12.)).child(l);
            let name = if noshape_ui::floating() { field_name(name).ml(px(row_left())) } else { name.w(px(LABEL_RIGHT)).pr(noshape_ui::spaced(8.)).flex().justify_end() };
            h_flex().h(row_height()).child(name).child(body).into_any_element()
        };
        let no_spacer = s.spacer == JointSpacer::None;
        // One side's rows; `other`: above the line (listed outermost first).
        let side_rows = |other: bool| -> Vec<AnyElement> {
            // Symmetric: only the other side's rows.
            if !other && s.symmetric {
                return vec![];
            }
            let side = if other { &s.other } else { &s.arrow };
            let o = if other { SIDE_FIELDS } else { 0 };
            let (joint, picker_on) = match s.spacer {
                JointSpacer::None => (side.joint, true),
                sp => (sp.joint(), false),
            };
            let choices: &[WeldJoint] = if other { &WeldJoint::OTHER_SIDE } else { &WeldJoint::ALL };
            let joints: Vec<(Option<String>, String, bool, SetSpec)> = choices
                .iter()
                .map(|&j| (menu_icon(joint_icon(j, false)), j.name().to_string(), j == side.joint, std::rc::Rc::new(move |s: &mut WeldSpec| if other { s.other.joint = j } else { s.arrow.joint = j }) as SetSpec))
                .collect();
            let id = if other { "weld-joint-o" } else { "weld-joint-a" };
            let picker = if picker_on {
                // Live (dom psb-r-weld-symbol-dialog): "Upper weld type" / "Lower weld type".
                div().id(SharedString::from(format!("{id}-tip"))).tooltip(crate::ui::tooltip(if other { "Upper weld type" } else { "Lower weld type" })).child(dropdown(id.into(), picker_icon(side.joint), String::new(), joints)).into_any_element()
            } else {
                div().w(px(BOX)).h(noshape_ui::md(30.)).flex().items_center().justify_center().children(picker_icon(joint).map(|i| crate::ui::glyph(&i, 20., noshape_ui::role::text_hint()))).into_any_element()
            };
            if joint == WeldJoint::None {
                return vec![h_flex().h(row_height()).pl(px(picker_left())).child(picker).into_any_element()];
            }
            let main = h_flex().joined().h(row_height()).pl(px(row_left())).gap(px(field_gap())).child(boxed(o + SIZE)).child(boxed(o + DEPTH)).child(picker).child(boxed(o + LENGTH)).child(boxed(o + PITCH)).into_any_element();
            let contours: Vec<(Option<String>, String, bool, SetSpec)> = WeldContour::ALL.iter().map(|&c| (None, c.name().to_string(), c == side.contour, std::rc::Rc::new(move |s: &mut WeldSpec| if other { s.other.contour = c } else { s.arrow.contour = c }) as SetSpec)).collect();
            let finishes: Vec<(Option<String>, String, bool, SetSpec)> = FINISHES.iter().map(|&(f, n)| (None, n.to_string(), side.finish == f, std::rc::Rc::new(move |s: &mut WeldSpec| if other { s.other.finish = f.into() } else { s.arrow.finish = f.into() }) as SetSpec)).collect();
            let c_label = if side.contour == WeldContour::None { String::new() } else { side.contour.name().to_string() };
            let mut rows = vec![main, row("Contour", dropdown(if other { "weld-contour-o" } else { "weld-contour-a" }.into(), None, c_label, contours).into_any_element())];
            // ISO has no Finishing row.
            if !iso {
                rows.push(row("Finishing", dropdown(if other { "weld-finish-o" } else { "weld-finish-a" }.into(), None, side.finish.clone(), finishes).into_any_element()));
            }
            rows.push(row("Root opening", boxed(o + ROOT).into_any_element()));
            rows.push(row("Groove", boxed(o + GROOVE).into_any_element()));
            if other {
                rows.reverse();
            }
            rows
        };
        // Stagger and Symmetric need joints on both sides.
        let both = !no_spacer || (s.arrow.joint != WeldJoint::None && s.other.joint != WeldJoint::None);
        let spacers: Vec<(Option<String>, String, bool, SetSpec)> = JointSpacer::ALL.iter().map(|&j| (menu_icon(spacer_icon(j).map(str::to_string)), j.name().to_string(), j == s.spacer, std::rc::Rc::new(move |s: &mut WeldSpec| s.spacer = j) as SetSpec)).collect();
        let flag = |id: &'static str, f: WeldFlag, cx: &mut Context<Self>| {
            let on = s.flag == f;
            div()
                .id(id)
                .size(noshape_ui::md(22.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .rounded(px(noshape_ui::t().radius.small))
                .map(noshape_ui::quiet_box)
                .when(on, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                .tooltip(crate::ui::tooltip(if f == WeldFlag::Up { "Upper flag symbol" } else { "Lower flag symbol" }))
                .child(crate::ui::glyph(if f == WeldFlag::Up { "weld-flag-up" } else { "weld-flag-down" }, 16., ink))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.weld_dlg {
                        d.spec.flag = if d.spec.flag == f { WeldFlag::None } else { f };
                    }
                    cx.notify();
                }))
        };
        // The symbol preview: the reference line (x 153–405), the leader
        // with its arrow, and the chosen joints' glyphs at x ≈ 270.
        let (up_joint, down_joint) = {
            let (a, o) = match s.spacer {
                JointSpacer::None if s.symmetric => (s.other.joint, s.other.joint),
                JointSpacer::None => (s.arrow.joint, s.other.joint),
                sp => (sp.joint(), sp.joint()),
            };
            if s.flip && !s.symmetric { (a, o) } else { (o, a) }
        };
        let st = if s.stagger { if s.stagger_right { 6. } else { -6. } } else { 0. };
        let glyph_at = |icon: Option<String>, x: f32| div().absolute().left(px(x - 24.)).top(noshape_ui::spaced(18.)).children(icon.map(|i| crate::ui::glyph(&i, 48., ink)));
        // Beside the flags there is no room for a switch and its name: it stands under Symmetric, on Reference's line.
        let reference_switch = as_wide("weld-ref").label("Reference").checked(s.reference.is_some()).on_click(set(std::rc::Rc::new(|s: &mut WeldSpec| s.reference = if s.reference.is_some() { None } else { Some(String::new()) }), cx));
        let all_around = check("weld-all", "All around", s.all_around, true, |s| s.all_around = !s.all_around, cx);
        let below = noshape_ui::spaced(66.) + under_arrow();
        let switches = if noshape_ui::floating() {
            // On one line, which reaches halfway to the flag.
            let line = h_flex().joined().absolute().left(noshape_ui::spaced(6.)).top(below).pr(px(HALF_TO_FLAG));
            vec![line.child(first(div().joined(), 6., 0.).child(reference_switch)).child(among_fields(div().joined()).child(all_around))]
        } else {
            let reference = div().absolute().left(noshape_ui::spaced(11.)).top(below).child(reference_switch);
            vec![reference, div().absolute().left(noshape_ui::spaced(451.)).top(noshape_ui::spaced(34.)).child(all_around)]
        };
        let to_flag = px(if noshape_ui::floating() { HALF_TO_FLAG } else { 0. });
        let middle = div()
            .relative()
            .w(px(WIDTH))
            .h(noshape_ui::spaced(66.) + under_arrow() + if noshape_ui::floating() { noshape_ui::switch_row_height() } else { noshape_ui::text_line(18.) })
            .child(noshape_ui::tab_leaves(div()).absolute().left(noshape_ui::spaced(if noshape_ui::floating() { 6. } else { 11. })).top(px(0.)).w(noshape_ui::length::field_md()).h(noshape_ui::text_line(60.) + under_arrow()).child(Textarea::new(&reference).w(noshape_ui::length::field_md()).h(noshape_ui::text_line(60.) + under_arrow())))
            .children(switches)
            .child(div().absolute().left(noshape_ui::spaced(153.)).top(noshape_ui::spaced(42.)).w(noshape_ui::text_width(252.)).h(noshape_ui::hairline()).bg(ink))
            .when(iso && !s.symmetric, |m| m.child(div().absolute().left(noshape_ui::spaced(153.)).top(noshape_ui::spaced(if s.flip_id_line { 38. } else { 46. })).w(noshape_ui::text_width(252.)).h(noshape_ui::hairline()).border_t_1().border_dashed().border_color(ink)))
            .child(div().debug_selector(|| "weld-arrow".into()).absolute().left(noshape_ui::spaced(405.)).top(noshape_ui::spaced(42.)).child(crate::ui::glyph("weld-arrow", 40., ink)))
            .child(glyph_at(joint_icon(up_joint, false), 270. + st))
            .child(glyph_at(joint_icon(down_joint, true), 270. - st))
            .child(div().absolute().left(noshape_ui::spaced(453.)).top(noshape_ui::spaced(9.)).child(flag("weld-flag-up", WeldFlag::Up, cx)))
            .child(div().joined().absolute().left(noshape_ui::spaced(453.) - to_flag).pl(to_flag).top(noshape_ui::spaced(60.)).child(flag("weld-flag-down", WeldFlag::Down, cx)));
        let upper = side_rows(true);
        let lower = side_rows(false);
        let flip_ok = !s.symmetric;
        crate::ui_script::note_dialog(|| {
            // A side with a joint reads its rows' captions where they show (live2 drw-weld-panel-lists: V groove below
            // the line adds Contour, Finishing, Root opening, Groove after All around).
            let captions = |other: bool| -> Vec<&str> {
                let joint = if s.spacer == JointSpacer::None { if other { s.other.joint } else { s.arrow.joint } } else { s.spacer.joint() };
                if joint == WeldJoint::None || (!other && s.symmetric) {
                    return vec![];
                }
                let mut c: Vec<&str> = ["Contour", "Finishing", "Root opening", "Groove"].into_iter().filter(|c| !iso || *c != "Finishing").collect();
                if other {
                    c.reverse();
                }
                c
            };
            let mut text = vec!["Weld symbol", "Flip symbol", if iso { "Flip identification line" } else { "Joint spacer" }, "Stagger", "Symmetric"];
            if s.stagger {
                text.extend(["Left", "Right"]);
            }
            text.extend(captions(true));
            text.extend(["Reference", "All around"]);
            text.extend(captions(false));
            serde_json::json!({ "kind": "drawing-panel", "title": "Weld symbol", "text": text })
        });
        let settings = v_flex().shares_rows()
            .pb(noshape_ui::spaced(8.))
            .child(
                noshape_ui::switch_row(h_flex().joined(), 30.)
                    .pl(noshape_ui::spaced(6.))
                    .child(first(div(), 6., 145.).child(check("weld-flip", "Flip symbol", s.flip, flip_ok, |s| s.flip = !s.flip, cx)))
                    .when(iso, |r| r.child(among_fields(div()).child(check("weld-flip-id", "Flip identification line", s.flip_id_line, !s.symmetric, |s| s.flip_id_line = !s.flip_id_line, cx))))
                    .when(!iso, |r| r.child(div().map(|d| if noshape_ui::floating() { field_name(d) } else { d.pr(noshape_ui::spaced(6.)) }).child("Joint spacer")).child(dropdown("weld-spacer".into(), spacer_icon(s.spacer).map(str::to_string), String::new(), spacers))),
            )
            .child(
                noshape_ui::switch_row(h_flex().joined(), 30.)
                    .pl(noshape_ui::spaced(6.))
                    .child(first(div(), 6., 149.).child(check("weld-stagger", "Stagger", s.stagger, both, |s| s.stagger = !s.stagger, cx)))
                    .child(among_fields(div()).when(!noshape_ui::floating(), |d| d.pt(noshape_ui::spaced(6.))).child(check("weld-sym", "Symmetric", s.symmetric, both && !(!iso && !no_spacer), |s| s.symmetric = !s.symmetric, cx))),
            )
            .when(s.stagger, |v| {
                v.child(
                    h_flex()
                        .joined()
                        .h(noshape_ui::lg(44.))
                        .when(noshape_ui::floating(), |d| d.flex_none())
                        .px(noshape_ui::spaced(if noshape_ui::floating() { 6. } else { 20. }))
                        .child(div().when(noshape_ui::floating(), |d| first(d, 6., 0.).pl(noshape_ui::text_inset())).child(side("weld-stagger-l", "Left", !s.stagger_right, |s| s.stagger_right = false, cx)))
                        .when(!noshape_ui::floating(), |d| d.child(div().flex_1()))
                        .child(div().pl(noshape_ui::text_inset()).child(side("weld-stagger-r", "Right", s.stagger_right, |s| s.stagger_right = true, cx))),
                )
            })
            .children(upper)
            .child(middle)
            .children(lower);
        let left = px(self.dialog_left());
        let card = v_flex()
            .id("dr-weld-dlg")
            .absolute()
            .top(px(DIALOG_TOP))
            .left(px(0.))
            .map(|d| noshape_ui::drawing_room(d, WIDTH, 6.))
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::drawing_card)
            .text_color(ink)
            .text_size(noshape_ui::text_step(12.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(Self::pointer_off_sheet))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                noshape_ui::padded_header(noshape_ui::drawing_header(), 6.)
                    .child(noshape_ui::drawing_title("Weld symbol"))
                    .child(div().id("weld-ok").map(|d| noshape_ui::drawing_accept(d, !can_accept)).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).when(can_accept, |d| d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_weld_dlg(true, cx)))))
                    .child(div().id("weld-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_weld_dlg(false, cx)))),
            )
            .child(if noshape_ui::floating() { div().id("weld-settings").min_h_0().overflow_y_scroll().child(settings.flex_none()).into_any_element() } else { settings.into_any_element() });
        Some(noshape_ui::picker_held(card, left).into_any_element())
    }
}
