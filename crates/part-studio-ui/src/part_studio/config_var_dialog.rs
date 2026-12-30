//! Configurations › Add configuration input › Configuration variable: the
//! "Variable input" dialog, and a variable input's ⋯ › Edit definition…
//! ("Edit <name>") (live psb 10-20 s, psb/s-700–717). A 220 px feature-style
//! dialog left of the right panel: Name (required), type tabs Length | Angle
//! | Integer | Real | Text, Default / Minimum / Maximum (prefilled 1 / 0 /
//! 100000 in the workspace unit; Text has a Default only). Range errors mark
//! the fields pink with the reason as tooltip, turn the title red and disable
//! ✓. Enter commits; Esc does nothing; ✕ cancels.

use super::PartStudioView;
use crate::theme::p;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::configuration::{ConfigInput, ConfigInputKind, VariableKind};
use noshape_units::{Dim, ExprValue, UnitPrefs};

const KINDS: [(&str, VariableKind); 5] = [("Length", VariableKind::Length), ("Angle", VariableKind::Angle), ("Integer", VariableKind::Integer), ("Real", VariableKind::Real), ("Text", VariableKind::Text)];

pub struct VarInputDialog {
    /// Edit definition…: the input being edited (no Name, no type tabs).
    pub editing: Option<String>,
    /// The edited input's name ("Edit Wid").
    edit_name: String,
    kind: usize,
    pub(super) name: Entity<InputState>,
    default: Entity<InputState>,
    min: Entity<InputState>,
    max: Entity<InputState>,
    /// Add configuration input › Checkbox: the "Checkbox input" dialog, its Default (live2 session-studio-1119 shot 31:
    /// Name and a ticked Default, no type tabs or range).
    pub checkbox: Option<bool>,
    _subs: Vec<Subscription>,
}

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

impl VarInputDialog {
    /// The focused field and its label (the parity suite's focus).
    pub(crate) fn focused_field<'a>(&self, window: &Window, cx: &'a App) -> Option<(&'static str, &'a InputState)> {
        [("Name", &self.name), ("Default", &self.default), ("Minimum", &self.min), ("Maximum", &self.max)].into_iter().map(|(l, e)| (l, e.read(cx))).find(|(_, st)| st.focus_handle(cx).is_focused(window))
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
}

impl PartStudioView {
    /// Open the dialog: a new variable (`editing` None) or Edit definition…
    pub(super) fn open_variable_input(&mut self, editing: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let existing = editing.as_ref().and_then(|id| self.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| &i.id == id).cloned()));
        let (kind, values, edit_name) = match &existing {
            Some(ConfigInput { name, kind: ConfigInputKind::Variable { kind, default, min, max }, .. }) => {
                let k = KINDS.iter().position(|(_, v)| v == kind).unwrap_or(0);
                let pre = prefill(*kind, &units);
                (k, [default.text.clone(), min.as_ref().map(|m| m.text.clone()).unwrap_or_else(|| pre[1].clone()), max.as_ref().map(|m| m.text.clone()).unwrap_or_else(|| pre[2].clone())], name.clone())
            }
            Some(_) => return,
            None => (0, prefill(VariableKind::Length, &units), String::new()),
        };
        let field = |v: String, window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| InputState::new(window, cx).default_value(v));
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
        let [d, lo, hi] = values;
        let (default, min, max) = (field(d, window, cx), field(lo, window, cx), field(hi, window, cx));
        let subs = [&name, &default, &min, &max]
            .into_iter()
            .map(|st| {
                cx.subscribe_in(st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
                    InputEvent::Change => cx.notify(),
                    // Leaving a value field writes a plain number in the workspace unit (live: "25" + Tab -> "25 mm").
                    InputEvent::Blur => {
                        let Some(d) = &this.ui.var_input else { return };
                        if *st == d.name {
                            return;
                        }
                        let units = this.doc.read(cx).session.doc.settings.units;
                        let text = st.read(cx).value().trim().to_string();
                        if let Some(u) = kind_unit(KINDS[d.kind].1, &units).filter(|_| text.parse::<f64>().is_ok()) {
                            st.update(cx, |s, cx| s.set_value(format!("{text} {u}"), window, cx));
                            cx.notify();
                        }
                    }
                    _ => {}
                })
            })
            .collect();
        // A new one types its name; Edit definition… focuses nothing (live config-variable-edit-definition).
        if editing.is_none() {
            name.update(cx, |s, cx| s.focus(window, cx));
        }
        self.ui.var_input = Some(VarInputDialog { editing, edit_name, kind, name, default, min, max, checkbox: None, _subs: subs });
        cx.notify();
    }

    /// Add configuration input › Checkbox: the "Checkbox input" dialog, its Name focused and Default ticked.
    pub(super) fn open_checkbox_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_variable_input(None, window, cx);
        if let Some(d) = &mut self.ui.var_input {
            d.checkbox = Some(true);
        }
    }

    /// ✓ / Enter.
    fn commit_variable_input(&mut self, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(d) = &self.ui.var_input else { return };
        if !d.errors(&units, cx).1 {
            return;
        }
        let Some(d) = self.ui.var_input.take() else { return };
        if let Some(default) = d.checkbox {
            let name = d.name.read(cx).value().trim().to_string();
            self.edit_config(noshape_ops::config::ADD_INPUT, cx, |ps| {
                noshape_ops::config::add_checkbox_input(ps, &name, default);
            });
            self.config_dirty(cx);
            cx.notify();
            return;
        }
        let kind = KINDS[d.kind].1;
        let [dv, lo, hi] = d.texts(cx);
        let range = (kind != VariableKind::Text).then(|| (ExprValue::new(lo), ExprValue::new(hi)));
        let default = ExprValue::new(dv);
        match d.editing {
            Some(id) => self.edit_config(noshape_ops::config::EDIT_VARIABLE_INPUT, cx, |ps| noshape_ops::config::edit_variable_input(ps, &id, default, range)),
            None => {
                let name = d.name.read(cx).value().trim().to_string();
                // The dialog's own description (not the Create variable dialog's).
                self.edit_config(noshape_ops::config::ADD_INPUT, cx, |ps| {
                    noshape_ops::config::push_variable_input(ps, name, kind, default, range);
                });
            }
        }
        self.config_dirty(cx);
        cx.notify();
    }

    pub(super) fn render_variable_input(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let units = self.doc.read(cx).session.doc.settings.units;
        let d = self.ui.var_input.as_ref()?;
        let pal = p();
        let (errs, ok) = d.errors(&units, cx);
        let blue = noshape_ui::role::accent_fill();
        let checkbox = d.checkbox;
        let title = match &d.editing {
            Some(_) => format!("Edit {}", d.edit_name),
            None if checkbox.is_some() => "Checkbox input".to_string(),
            None => "Variable input".to_string(),
        };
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
                .when(!on, |d| d.text_color(pal.text).border_b_1().border_color(noshape_ui::role::border_subtle()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .when(noshape_ui::floating(), |d| d.flex_auto())
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    let units = this.doc.read(cx).session.doc.settings.units;
                    let Some(d) = &mut this.ui.var_input else { return };
                    if d.kind == i {
                        return;
                    }
                    // Each type starts from its own values (live 702).
                    d.kind = i;
                    let pre = prefill(KINDS[i].1, &units);
                    for (st, v) in [d.default.clone(), d.min.clone(), d.max.clone()].into_iter().zip(pre) {
                        st.update(cx, |s, cx| s.set_value(v, window, cx));
                    }
                    cx.notify();
                }))
        };
        // A field: pink with a red underline and the reason as tooltip.
        let row = |id: &'static str, label: &'static str, st: &Entity<InputState>, err: Option<&'static str>| {
            h_flex()
                .id(id)
                .map(|d| crate::ui_script::mark(d, move || format!("field:{label}")))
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
        let text = KINDS[d.kind].1 == VariableKind::Text;
        let mut kinds = h_flex();
        if d.editing.is_none() && checkbox.is_none() {
            kinds = noshape_ui::tabs_at(kinds, 0.);
            for (i, (label, _)) in KINDS.iter().enumerate() {
                kinds = kinds.child(tab(i, label, d.kind == i, cx));
            }
        }
        let d = self.ui.var_input.as_ref()?;
        let name_missing = d.editing.is_none() && d.name.read(cx).value().trim().is_empty();
        // The parity suite's state, as live's recorder reads the dialog (ui-parity vs-cfg-variable-dialog).
        crate::ui_script::note_dialog(|| {
            let value = |st: &Entity<InputState>| st.read(cx).value().to_string();
            let num = if text { "string" } else { "number" };
            let mut fields = Vec::new();
            if d.editing.is_none() {
                fields.push(serde_json::json!({ "label": "Name", "kind": "string", "text": value(&d.name) }));
            }
            if let Some(on) = checkbox {
                fields.push(serde_json::json!({ "label": "Default", "kind": "boolean", "checked": on }));
                return serde_json::json!({ "title": title, "kind": "feature", "tabs": [], "fields": fields, "error": null, "ok": if ok { "enabled" } else { "disabled" }, "titleState": if ok { "ok" } else { "error" } });
            }
            fields.push(serde_json::json!({ "label": "Default", "kind": num, "text": value(&d.default) }));
            if !text {
                fields.push(serde_json::json!({ "label": "Minimum", "kind": "number", "text": value(&d.min) }));
                fields.push(serde_json::json!({ "label": "Maximum", "kind": "number", "text": value(&d.max) }));
            }
            let tabs: Vec<serde_json::Value> = if d.editing.is_none() { KINDS.iter().enumerate().map(|(i, (l, _))| serde_json::json!({ "label": l, "selected": i == d.kind })).collect() } else { Vec::new() };
            serde_json::json!({ "title": title, "kind": "feature", "tabs": tabs, "fields": fields, "error": null, "ok": if ok { "enabled" } else { "disabled" }, "titleState": if ok { "ok" } else { "error" } })
        });
        Some(
            v_flex()
                .id("variable-input")
                .occlude()
                .absolute()
                .top(noshape_ui::spaced(3.))
                .right(px(0.))
                .map(noshape_ui::beside_pane)
                .bg(noshape_ui::role::surface_panel())
                .shadow(noshape_ui::menu_shadow())
                .map(noshape_ui::input_popup)
                .text_color(pal.text)
                // Enter commits; Esc leaves the dialog open (live).
                // Esc closes it, also from its fields (live ui-parity config-variable-edit-definition).
                .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                    cx.stop_propagation();
                    this.ui.var_input = None;
                    window.focus(&this.focus, cx);
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| match e.keystroke.key.as_str() {
                    "enter" => {
                        cx.stop_propagation();
                        this.commit_variable_input(cx);
                    }
                    "escape" => {
                        cx.stop_propagation();
                        this.ui.var_input = None;
                        window.focus(&this.focus, cx);
                        cx.notify();
                    }
                    _ => {}
                }))
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).when(!ok, |d| d.text_color(noshape_ui::role::text_invalid())).child(title))
                        .child(div().id("vi-ok").map(|d| crate::ui_script::mark(d, || "button:ok".into())).map(|d| noshape_ui::accept_box(d, !ok, false)).when(ok || !noshape_ui::floating(), |d| d.cursor_pointer()).child(noshape_ui::accept_sign(crate::ui::glyph("check", 16., noshape_ui::role::text_on_accent()))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.commit_variable_input(cx))))
                        .child(div().id("vi-cancel").map(|d| crate::ui_script::mark(d, || "button:cancel".into())).map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., noshape_ui::role::text_refused()))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.var_input = None;
                            cx.notify();
                        }))),
                )
                .when(d.editing.is_none(), |c| c.child(row("vi-name", "Name", &d.name, name_missing.then_some(""))))
                .child(kinds)
                .when_some(checkbox, |c, on| {
                    if noshape_ui::switches() {
                        return c.child(div().px(noshape_ui::inset(5.)).child(crate::ui::os_checkbox("vi-checkbox-default", "Default", on).on_click(cx.listener(move |this, _: &gpui_kit::ClickEvent, _, cx| {
                            if let Some(d) = &mut this.ui.var_input {
                                d.checkbox = Some(!on);
                            }
                            cx.notify();
                        }))));
                    }
                    c.child(div().h(px(noshape_ui::setting_row(28.))).px(noshape_ui::inset(5.)).flex().items_center().child(gpui_kit::component::checkbox::Checkbox::new("vi-checkbox-default").label("Default").checked(on).on_click(cx.listener(|this, v: &bool, _, cx| {
                        if let Some(d) = &mut this.ui.var_input {
                            d.checkbox = Some(*v);
                        }
                        cx.notify();
                    }))))
                })
                .when(checkbox.is_none(), |c| c.child(row("vi-default", "Default", &d.default, errs[0])))
                .when(checkbox.is_none() && !text, |c| c.child(row("vi-min", "Minimum", &d.min, errs[1])).child(row("vi-max", "Maximum", &d.max, errs[2])))
                .into_any_element(),
        )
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
