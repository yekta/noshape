//! A configuration variable's or text's typed field: in a Configurations box (Part Studio and assembly) and in the Insert
//! dialog.

use std::collections::BTreeMap;

use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
use gpui_kit::base::input::input_frame;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::configuration::{ConfigInput, ConfigInputKind, ConfigValues, VariableKind};
use noshape_ops::config::{input_dim, typed_value, value_tip};
use noshape_units::{EmptyScope, UnitPrefs};

/// Whether an input's value is typed in the box (a list and a checkbox are picked).
pub fn is_typed(input: &ConfigInput) -> bool {
    matches!(input.kind, ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. })
}

/// How a number input is typed; `None`: a text.
pub fn number_spec(input: &ConfigInput, units: &UnitPrefs) -> Option<QuantitySpec> {
    let (ConfigInputKind::Variable { kind, min, max, .. }, dim) = (&input.kind, input_dim(input)?) else { return None };
    let limit = |e: &Option<noshape_units::ExprValue>| noshape_units::evaluate_as(&e.as_ref()?.text, dim, units, &EmptyScope).ok().map(|q| q.value);
    let spec = if *kind == VariableKind::Integer { QuantitySpec::count() } else { QuantitySpec::quantity(dim) };
    Some(spec.range(limit(min), limit(max)).no_invalid_tip())
}

enum Kind {
    Number(Entity<QuantityInput>),
    Text(Entity<InputState>),
}

struct Field {
    /// What it was made for: another range, kind or unit makes a new one.
    input: ConfigInput,
    units: UnitPrefs,
    kind: Kind,
    /// The value the model had when the field last followed it.
    value: String,
    _sub: Subscription,
}

/// The typed fields of a Configurations box, by input.
#[derive(Default)]
pub struct Fields(BTreeMap<String, Field>);

/// Takes a value typed for an input.
pub type Commit<T> = fn(&mut T, &str, String, &mut Context<T>);

impl Fields {
    /// Makes and updates the fields of `inputs` (a box draws without the window, so its view calls this first). `commit`
    /// hears of each value on Enter or when the field loses the keyboard; a refused one stays in its field, whatever the
    /// model's value does meanwhile, until Esc or another value (live errors-1118, hm1230-asm-cfgvarbox3).
    pub fn sync<T: 'static>(&mut self, inputs: &[ConfigInput], values: &ConfigValues, units: UnitPrefs, commit: Commit<T>, window: &mut Window, cx: &mut Context<T>) {
        self.0.retain(|id, f| f.units == units && inputs.iter().any(|i| &i.id == id && i.kind == f.input.kind));
        for input in inputs.iter().filter(|i| is_typed(i)) {
            let value = values.0.get(&input.id).cloned().unwrap_or_default();
            let field = self.0.entry(input.id.clone()).or_insert_with(|| Field::new(input, &value, units, commit, window, cx));
            field.input.name.clone_from(&input.name);
            field.follow(value, window, cx);
        }
    }

    /// One of them has the keyboard.
    pub fn focused(&self, window: &Window, cx: &App) -> bool {
        self.0.values().any(|f| f.focused(window, cx))
    }

    /// What `input`'s field shows.
    pub fn shown(&self, input: &str, cx: &App) -> Option<String> {
        Some(match &self.0.get(input)?.kind {
            Kind::Number(q) => q.read(cx).shown(cx),
            Kind::Text(st) => st.read(cx).value().to_string(),
        })
    }

    /// The input inside `input`'s field.
    pub fn state(&self, input: &str, cx: &App) -> Option<Entity<InputState>> {
        Some(match &self.0.get(input)?.kind {
            Kind::Number(q) => q.read(cx).state().clone(),
            Kind::Text(st) => st.clone(),
        })
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn render(&self, input: &str) -> Option<AnyElement> {
        let field = self.0.get(input)?;
        let (id, label) = (format!("cfgbox-val-{input}"), field.input.name.clone());
        let place = div().id(SharedString::from(id.clone())).debug_selector(|| id).map(|d| crate::ui_script::mark(d, || format!("field:{label}")));
        Some(match &field.kind {
            Kind::Number(q) => place.child(q.clone()).into_any_element(),
            Kind::Text(st) => {
                let text = Input::new(st).small().appearance(false).text_size(noshape_ui::text_step(14.));
                let frame = div().border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::input_box);
                place.child(input_frame(frame.child(text))).into_any_element()
            }
        })
    }
}

impl Field {
    fn new<T: 'static>(input: &ConfigInput, value: &str, units: UnitPrefs, commit: Commit<T>, window: &mut Window, cx: &mut Context<T>) -> Self {
        let id = input.id.clone();
        let (kind, sub) = match number_spec(input, &units) {
            Some(spec) => {
                let q = cx.new(|cx| QuantityInput::new(value, spec.text_px(14.), units, window, cx));
                let sub = cx.subscribe(&q, move |this: &mut T, q, ev: &QuantityEvent, cx| {
                    let q = q.read(cx);
                    if matches!(ev, QuantityEvent::Committed(_)) && q.value().is_some() {
                        let text = q.text().to_string();
                        commit(this, &id, text, cx);
                    }
                    cx.notify();
                });
                (Kind::Number(q), sub)
            }
            None => {
                let st = cx.new(|cx| InputState::new(window, cx).default_value(value.to_string()));
                let sub = cx.subscribe_in(&st, window, move |this: &mut T, st, ev: &InputEvent, window, cx| {
                    if matches!(ev, InputEvent::PressEnter { .. }) {
                        st.update(cx, |s, cx| s.select_all(window, cx));
                    }
                    if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        let text = st.read(cx).value().to_string();
                        commit(this, &id, text, cx);
                    }
                });
                (Kind::Text(st), sub)
            }
        };
        Self { input: input.clone(), units, kind, value: value.to_string(), _sub: sub }
    }

    fn focused(&self, window: &Window, cx: &App) -> bool {
        let state = match &self.kind {
            Kind::Number(q) => q.read(cx).state(),
            Kind::Text(st) => st,
        };
        state.read(cx).focus_handle(cx).is_focused(window)
    }

    /// Shows the model's `value` where it changed (Undo, another view), unless a text is being typed or stands refused.
    fn follow(&mut self, value: String, window: &mut Window, cx: &mut App) {
        let before = std::mem::replace(&mut self.value, value);
        let (value, focused, changed) = (&self.value, self.focused(window, cx), before != self.value);
        match &self.kind {
            Kind::Number(q) => q.update(cx, |q, cx| {
                q.set_applied(value.clone());
                let typing = focused && q.state().read(cx).value() != q.text();
                if changed && !typing && q.value().is_some() && q.text() != value {
                    q.set_text(value.clone(), window, cx);
                    if focused {
                        q.state().update(cx, |s, cx| s.select_all(window, cx));
                    }
                }
                q.set_tip(Some(value_tip(&self.input, q.text(), &self.units).into()), cx);
            }),
            Kind::Text(st) => st.update(cx, |s, cx| {
                let typing = focused && s.value() != before.as_str();
                if changed && !typing && s.value() != value.as_str() {
                    s.set_value(value.clone(), window, cx);
                }
            }),
        }
    }
}

/// Whether `text`, as its field left it, is another value than the input has now.
pub fn is_new(input: &ConfigInput, now: &str, text: &str, units: &UnitPrefs) -> bool {
    typed_value(input, now, units) != text
}

#[cfg(test)]
mod tests {
    use super::{is_new, is_typed, number_spec, typed_value, value_tip};
    use noshape_model::configuration::{ConfigInput, ConfigInputKind, VariableKind};
    use noshape_units::{ExprValue, UnitPrefs};

    fn variable(kind: VariableKind, default: &str, max: &str) -> ConfigInput {
        let kind = ConfigInputKind::Variable { kind, default: ExprValue::new(default), min: Some(ExprValue::new("5")), max: Some(ExprValue::new(max)) };
        ConfigInput { id: "in1".into(), name: "Input".into(), kind, visible_when: None, excluded: false }
    }

    #[test]
    fn each_kind_of_input_takes_its_own_unit() {
        let units = UnitPrefs::default();
        let typed = |input: &ConfigInput, text: &str| typed_value(input, text, &units);
        let length = variable(VariableKind::Length, "10", "100 mm");
        assert_eq!(typed(&length, "2 in"), "2 in", "a unit typed stays");
        assert_eq!((typed(&length, "25"), typed(&length, "20+5")), ("25 mm".to_string(), "(20+5) mm".to_string()));
        assert_eq!(typed(&variable(VariableKind::Angle, "30 deg", "90 deg"), "45"), "45 deg");
        let count = variable(VariableKind::Integer, "3", "8");
        assert_eq!(typed(&count, "4"), "4", "a number takes no unit");
        assert!(number_spec(&count, &units).is_some_and(|s| s.integer && s.range == (Some(5.), Some(8.))), "whole numbers in its range");
        let text = ConfigInput { kind: ConfigInputKind::Text { default: "abc".into() }, ..count };
        assert!(is_typed(&text) && number_spec(&text, &units).is_none());
        assert_eq!((typed(&text, "25"), typed(&text, "")), ("25".to_string(), String::new()), "a text is kept as typed");
        assert!(!is_new(&length, "10", "10 mm", &units), "the same value with its unit is no change");
    }

    /// Live hm1230-asm-cfgvarbox3 (Height, 40 mm, 10 to 100).
    #[test]
    fn a_box_at_rest_says_its_default_or_its_range() {
        let units = UnitPrefs::default();
        let height = variable(VariableKind::Length, "40 mm", "100 mm");
        assert_eq!(value_tip(&height, "55 mm", &units), "Input: (Default: 40 mm)");
        assert_eq!(value_tip(&height, "500 mm", &units), "Enter a value between 5.00 and 100. Current value is 500.");
    }
}
