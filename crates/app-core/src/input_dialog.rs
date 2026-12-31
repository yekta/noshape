//! A configuration's "Variable input" and "Checkbox input" dialogs (Configurations › Add configuration input), and a
//! variable input's ⋯ › Edit definition… ("Edit <name>"), in Part Studios and assemblies (live psb 10-20 s,
//! psb/s-700–717, hm1230-asm-cfgvarbox4). A 220 px feature-style dialog left of the right panel: Name (required), type
//! tabs Length | Angle | Integer | Real | Text, Default / Minimum / Maximum (prefilled 1 / 0 / 100000 in the workspace
//! unit; Text has a Default only). Range errors mark the fields pink with the reason as tooltip, turn the title red and
//! disable ✓. Enter commits, Esc and ✕ cancel.

use crate::doc_model::DocModel;
use gpui_kit::component::input::{IndentInline, Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::configuration::{ConfigInput, ConfigInputKind, VariableKind};
use noshape_units::{Dim, ExprValue, UnitPrefs};

const KINDS: [(&str, VariableKind); 5] = [("Length", VariableKind::Length), ("Angle", VariableKind::Angle), ("Integer", VariableKind::Integer), ("Real", VariableKind::Real), ("Text", VariableKind::Text)];

/// What the dialog is opened for.
pub enum InputDialogFor {
    Variable,
    Checkbox,
    /// Edit definition… of this input: no Name, no type tabs.
    Edit(Box<ConfigInput>),
}

pub enum InputDialogEvent {
    Add { name: String, kind: ConfigInputKind },
    Edit { input: String, default: ExprValue, range: Option<(ExprValue, ExprValue)> },
    Cancel,
}

pub struct InputDialog {
    doc: Entity<DocModel>,
    /// The input being edited, and its name.
    editing: Option<(String, String)>,
    kind: usize,
    pub name: Entity<InputState>,
    default: Entity<InputState>,
    min: Entity<InputState>,
    max: Entity<InputState>,
    /// The "Checkbox input" dialog's Default (live2 session-studio-1119 shot 31).
    pub checkbox: Option<bool>,
    /// The keyboard is here once Tab has left the last field.
    focus: FocusHandle,
    /// The field with the keyboard, as last drawn.
    focused: Option<&'static str>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<InputDialogEvent> for InputDialog {}

/// The dimension of a configuration variable type (`None` for Text).
pub use noshape_ops::config::kind_dim;

/// Default / Minimum / Maximum of a new variable of `kind` (live 702).
fn prefill(kind: VariableKind, units: &UnitPrefs) -> [String; 3] {
    let unit = kind_unit(kind, units);
    let v = |n: &str| unit.as_deref().map(|u| format!("{n} {u}")).unwrap_or_else(|| n.to_string());
    if kind == VariableKind::Text { [String::new(), String::new(), String::new()] } else { [v("1"), v("0"), v("100000")] }
}

/// The workspace unit a variable type's values are written in (`None` for unitless types).
fn kind_unit(kind: VariableKind, units: &UnitPrefs) -> Option<String> {
    match kind {
        VariableKind::Length => Some(units.length.symbol().to_string()),
        VariableKind::Angle => Some(units.angle.symbol().to_string()),
        _ => None,
    }
}

/// Fields that don't evaluate (Default, Minimum, Maximum).
pub fn invalid_values(dim: Option<Dim>, values: [&str; 3], units: &UnitPrefs, vars: &dyn noshape_units::VariableScope) -> [bool; 3] {
    let Some(dim) = dim else { return [false; 3] };
    values.map(|v| noshape_units::evaluate_as(v, dim, units, vars).is_err())
}

/// The range error and the fields it marks (Default, Minimum, Maximum)
/// (bundle `validateRange`; live 703–707).
pub fn range_error(dim: Option<Dim>, values: [&str; 3], units: &UnitPrefs) -> Option<(&'static str, [bool; 3])> {
    let dim = dim?;
    let val = |t: &str| noshape_units::evaluate_as(t, dim, units, &noshape_units::EmptyScope).ok().map(|q| q.value);
    let unit_of = |t: &str| t.split_whitespace().nth(1).map(str::to_string);
    let [d, lo, hi] = values;
    let (Some(dv), Some(lv), Some(hv)) = (val(d), val(lo), val(hi)) else { return None };
    // A plain number is in the workspace unit (live config-variable-input-change: "25" with "0 mm" keeps ✓ on).
    let stated: Vec<String> = [d, lo, hi].into_iter().filter_map(unit_of).collect();
    if stated.windows(2).any(|w| w[0] != w[1]) {
        Some(("The default value, minimum, and maximum must all be in the same units.", [true, true, true]))
    } else if lv > dv {
        Some(("The default value must be greater or equal to the minimum.", [true, true, false]))
    } else if hv < dv {
        Some(("The default value must be less than or equal to the maximum.", [true, false, true]))
    } else if lv >= hv {
        Some(("The minimum must be less than the maximum.", [false, true, true]))
    } else {
        None
    }
}

impl InputDialog {
    pub fn new(doc: Entity<DocModel>, what: InputDialogFor, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let units = doc.read(cx).session.doc.settings.units;
        let checkbox = matches!(what, InputDialogFor::Checkbox).then_some(true);
        let input = if let InputDialogFor::Edit(input) = what { Some(*input) } else { None };
        let (kind, values, editing) = match input {
            Some(ConfigInput { id, name, kind: ConfigInputKind::Variable { kind, default, min, max }, .. }) => {
                let [_, lo, hi] = prefill(kind, &units);
                (KINDS.iter().position(|(_, v)| *v == kind).unwrap_or(0), [default.text, min.map_or(lo, |m| m.text), max.map_or(hi, |m| m.text)], Some((id, name)))
            }
            _ => (0, prefill(VariableKind::Length, &units), None),
        };
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
        let [default, min, max] = values.map(|v| cx.new(|cx| InputState::new(window, cx).default_value(v)));
        let subs = [&name, &default, &min, &max].into_iter().map(|st| cx.subscribe_in(st, window, Self::field_event)).collect();
        // A new one types its name; Edit definition… focuses nothing (live config-variable-edit-definition).
        if editing.is_none() {
            name.update(cx, |s, cx| s.focus(window, cx));
        }
        Self { doc, editing, kind, name, default, min, max, checkbox, focus: cx.focus_handle(), focused: None, _subs: subs }
    }

    fn field_event(&mut self, st: &Entity<InputState>, ev: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            InputEvent::Change => cx.notify(),
            // Leaving a value field writes a plain number in the workspace unit (live: "25" + Tab -> "25 mm").
            InputEvent::Blur if *st != self.name => {
                let units = self.units(cx);
                let text = st.read(cx).value().trim().to_string();
                if let Some(u) = kind_unit(KINDS[self.kind].1, &units).filter(|_| text.parse::<f64>().is_ok()) {
                    st.update(cx, |s, cx| s.set_value(format!("{text} {u}"), window, cx));
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    fn units(&self, cx: &App) -> UnitPrefs {
        self.doc.read(cx).session.doc.settings.units
    }

    fn fields(&self) -> [(&'static str, &Entity<InputState>); 4] {
        [("Name", &self.name), ("Default", &self.default), ("Minimum", &self.min), ("Maximum", &self.max)]
    }

    /// The field with the keyboard and its label, as the parity suite's focus.
    pub fn focused_field<'a>(&self, cx: &'a App) -> Option<(&'static str, &'a InputState)> {
        self.fields().into_iter().find(|(l, _)| self.focused == Some(l)).map(|(l, st)| (l, st.read(cx)))
    }

    fn texts(&self, cx: &App) -> [String; 3] {
        [&self.default, &self.min, &self.max].map(|s| s.read(cx).value().to_string())
    }

    /// Per field: the error tooltip, if any; and whether ✓ is allowed.
    fn errors(&self, units: &UnitPrefs, cx: &App) -> ([Option<&'static str>; 3], bool) {
        let kind = KINDS[self.kind].1;
        let dim = kind_dim(kind);
        let t = self.texts(cx);
        let values = [t[0].as_str(), t[1].as_str(), t[2].as_str()];
        let invalid = invalid_values(dim, values, units, &noshape_units::EmptyScope);
        let range = range_error(dim, values, units);
        let errs = [0, 1, 2].map(|i| if invalid[i] { Some("Enter a valid expression.") } else { range.and_then(|(e, m)| m[i].then_some(e)) });
        let named = self.editing.is_some() || !self.name.read(cx).value().trim().is_empty();
        if self.checkbox.is_some() {
            return ([None; 3], named);
        }
        (errs, named && errs.iter().all(Option::is_none))
    }

    /// ✓ / Enter.
    fn accept(&mut self, cx: &mut Context<Self>) {
        if !self.errors(&self.units(cx), cx).1 {
            return;
        }
        let name = self.name.read(cx).value().trim().to_string();
        if let Some(default) = self.checkbox {
            return cx.emit(InputDialogEvent::Add { name, kind: ConfigInputKind::Checkbox { default } });
        }
        let kind = KINDS[self.kind].1;
        let [default, lo, hi] = self.texts(cx).map(ExprValue::new);
        let range = (kind != VariableKind::Text).then_some((lo, hi));
        cx.emit(match &self.editing {
            Some((input, _)) => InputDialogEvent::Edit { input: input.clone(), default, range },
            None => {
                let (min, max) = range.unzip();
                InputDialogEvent::Add { name, kind: ConfigInputKind::Variable { kind, default, min, max } }
            }
        });
    }

    fn pick_kind(&mut self, kind: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.kind == kind {
            return;
        }
        // Each type starts from its own values (live 702).
        self.kind = kind;
        let pre = prefill(KINDS[kind].1, &self.units(cx));
        for (st, v) in [&self.default, &self.min, &self.max].into_iter().zip(pre) {
            st.update(cx, |s, cx| s.set_value(v, window, cx));
        }
        cx.notify();
    }

    /// The parity suite's state, as live's recorder reads the dialog (ui-parity vs-cfg-variable-dialog).
    pub fn ui_state(&self, cx: &App) -> serde_json::Value {
        let ok = self.errors(&self.units(cx), cx).1;
        let text = KINDS[self.kind].1 == VariableKind::Text;
        let (new, checkbox) = (self.editing.is_none(), self.checkbox);
        let mut fields = Vec::new();
        for (label, st) in self.fields() {
            let kind = match label {
                "Name" if !new => continue,
                "Name" => "string",
                _ if checkbox.is_some() => continue,
                "Minimum" | "Maximum" if text => continue,
                _ if text => "string",
                _ => "number",
            };
            fields.push(serde_json::json!({ "label": label, "kind": kind, "text": st.read(cx).value().to_string() }));
        }
        if let Some(on) = checkbox {
            fields.push(serde_json::json!({ "label": "Default", "kind": "boolean", "checked": on }));
        }
        let tabs: Vec<serde_json::Value> = if new && checkbox.is_none() { KINDS.iter().enumerate().map(|(i, (l, _))| serde_json::json!({ "label": l, "selected": i == self.kind })).collect() } else { Vec::new() };
        serde_json::json!({ "title": self.title(), "kind": "feature", "tabs": tabs, "fields": fields, "error": null, "ok": if ok { "enabled" } else { "disabled" }, "titleState": if ok { "ok" } else { "error" } })
    }

    fn title(&self) -> String {
        match &self.editing {
            Some((_, name)) => format!("Edit {name}"),
            None if self.checkbox.is_some() => "Checkbox input".to_string(),
            None => "Variable input".to_string(),
        }
    }
}

impl Render for InputDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.fields().into_iter().find(|(_, st)| st.read(cx).focus_handle(cx).is_focused(window)).map(|(l, _)| l);
        self.focused = focused;
        let units = self.units(cx);
        let (errs, ok) = self.errors(&units, cx);
        let blue = noshape_ui::role::accent_fill();
        let checkbox = self.checkbox;
        let tab = |i: usize, label: &'static str, on: bool, cx: &mut Context<Self>| {
            div()
                .id(SharedString::from(format!("vi-kind-{i}")))
                .map(|d| crate::ui_script::mark(d, move || format!("tab:{label}")))
                .flex_1()
                .h(noshape_ui::md(26.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(noshape_ui::text_step(12.))
                .when(on, |d| d.font_weight(noshape_ui::medium()).text_color(blue).border_b_2().border_color(blue))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::role::border_subtle()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .when(noshape_ui::floating(), |d| d.flex_auto())
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_kind(i, window, cx)))
        };
        // A field: pink with a red underline and the reason as tooltip.
        let text = KINDS[self.kind].1 == VariableKind::Text;
        let last = if checkbox.is_some() { "Name" } else if text { "Default" } else { "Maximum" };
        let focus = self.focus.clone();
        let row = |id: &'static str, label: &'static str, st: &Entity<InputState>, err: Option<&'static str>| {
            let focus = focus.clone();
            h_flex()
                .id(id)
                .map(|d| crate::ui_script::mark(d, move || format!("field:{label}")))
                // Tab from the last field leaves none with the keyboard (live hm1230-asm-cfgvarbox3 s33).
                .when(label == last, |d| {
                    d.capture_action(move |_: &IndentInline, window, cx| {
                        window.focus(&focus, cx);
                        cx.stop_propagation();
                    })
                })
                .h(px(noshape_ui::setting_row(28.)))
                .px(noshape_ui::inset(5.))
                .child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::text_width(64.)).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(label))
                .child(gpui_kit::base::input::input_frame(
                    div()
                        .flex_1()
                        .min_w_0()
                        .border_b_1()
                        .border_color(if err.is_some() { noshape_ui::role::danger_fill() } else { noshape_ui::role::border_subtle() })
                        .when(err.is_some(), |d| d.bg(noshape_ui::role::danger_soft()))
                        .map(noshape_ui::setting_box)
                        .child(Input::new(st).small().appearance(false).text_size(noshape_ui::text_step(13.33))),
                ))
                // An empty message: the error look without a tooltip.
                .when_some(err.filter(|e| !e.is_empty()), |d, e| d.tooltip(crate::ui::tooltip(e)))
        };
        let mut kinds = h_flex();
        if self.editing.is_none() && checkbox.is_none() {
            kinds = noshape_ui::tabs_at(kinds, 0.);
            for (i, (label, _)) in KINDS.iter().enumerate() {
                kinds = kinds.child(tab(i, label, self.kind == i, cx));
            }
        }
        let name_missing = self.editing.is_none() && self.name.read(cx).value().trim().is_empty();
        crate::ui_script::note_dialog(|| self.ui_state(cx));
        v_flex()
            .id("variable-input")
            .track_focus(&self.focus)
            .occlude()
            .absolute()
            .top(noshape_ui::spaced(3.))
            .right(px(0.))
            .map(noshape_ui::beside_pane)
            .bg(noshape_ui::role::surface_panel())
            .shadow(noshape_ui::menu_shadow())
            .map(noshape_ui::input_popup)
            .text_color(noshape_ui::role::text_primary())
            // Esc closes it, also from its fields (live ui-parity config-variable-edit-definition).
            .capture_action(cx.listener(|_, _: &gpui_kit::component::input::Escape, _, cx| {
                cx.stop_propagation();
                cx.emit(InputDialogEvent::Cancel);
            }))
            .on_action(cx.listener(|_, _: &crate::actions::Cancel, _, cx| cx.emit(InputDialogEvent::Cancel)))
            .on_action(cx.listener(|this, _: &crate::actions::Accept, _, cx| this.accept(cx)))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| match e.keystroke.key.as_str() {
                "enter" => {
                    cx.stop_propagation();
                    this.accept(cx);
                }
                "escape" => {
                    cx.stop_propagation();
                    cx.emit(InputDialogEvent::Cancel);
                }
                _ => {}
            }))
            .child(
                noshape_ui::narrow_header()
                    .child(noshape_ui::form_title(div()).when(!ok, |d| d.text_color(noshape_ui::role::text_invalid())).child(self.title()))
                    .child(div().id("vi-ok").map(|d| crate::ui_script::mark(d, || "button:ok".into())).map(|d| noshape_ui::accept_box(d, !ok, false)).when(ok || !noshape_ui::floating(), |d| d.cursor_pointer()).child(noshape_ui::accept_sign(crate::ui::glyph("check", 16., noshape_ui::role::text_on_accent()))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept(cx))))
                    .child(div().id("vi-cancel").map(|d| crate::ui_script::mark(d, || "button:cancel".into())).map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., noshape_ui::role::text_refused()))).on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(InputDialogEvent::Cancel)))),
            )
            .when(self.editing.is_none(), |c| c.child(row("vi-name", "Name", &self.name, name_missing.then_some(""))))
            .child(kinds)
            .when_some(checkbox, |c, on| {
                if noshape_ui::switches() {
                    return c.child(div().px(noshape_ui::inset(5.)).child(crate::ui::os_checkbox("vi-checkbox-default", "Default", on).on_click(cx.listener(move |this, _: &gpui_kit::ClickEvent, _, cx| {
                        this.checkbox = Some(!on);
                        cx.notify();
                    }))));
                }
                c.child(div().h(px(noshape_ui::setting_row(28.))).px(noshape_ui::inset(5.)).flex().items_center().child(gpui_kit::component::checkbox::Checkbox::new("vi-checkbox-default").label("Default").checked(on).on_click(cx.listener(|this, v: &bool, _, cx| {
                    this.checkbox = Some(*v);
                    cx.notify();
                }))))
            })
            .when(checkbox.is_none(), |c| c.child(row("vi-default", "Default", &self.default, errs[0])))
            .when(checkbox.is_none() && !text, |c| c.child(row("vi-min", "Minimum", &self.min, errs[1])).child(row("vi-max", "Maximum", &self.max, errs[2])))
    }
}

#[cfg(test)]
mod tests {
    use super::range_error;
    use noshape_units::{Dim, UnitPrefs};

    /// Live config-variable-input-change s9: a plain Default ("25") with "0 mm" / "100000 mm" keeps ✓ on; a stated
    /// other unit doesn't (live 703).
    #[test]
    fn a_plain_number_is_in_the_workspace_unit() {
        let units = UnitPrefs::default();
        assert_eq!(range_error(Some(Dim::LENGTH), ["25", "0 mm", "100000 mm"], &units), None);
        assert!(range_error(Some(Dim::LENGTH), ["25 in", "0 mm", "100000 mm"], &units).is_some_and(|(e, _)| e.contains("same units")));
    }
}
