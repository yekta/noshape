//! The number and text inputs of a configured row in the Insert dialog: what is typed there is applied by Generate, and
//! until then the row's parts are gone (live hm1228-asm-insert-cfgvar).

use super::*;
use crate::os_ui as os;
use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use noshape_model::configuration::{ConfigInput, ConfigInputKind, ConfigValues, VariableKind};

pub enum InsertField {
    Number(Entity<QuantityInput>),
    Text(Entity<InputState>),
}

impl InsertField {
    fn text(&self, cx: &App) -> String {
        match self {
            Self::Number(q) => q.read(cx).text().to_string(),
            Self::Text(st) => st.read(cx).value().to_string(),
        }
    }

    fn focused(&self, window: &Window, cx: &App) -> bool {
        match self {
            Self::Number(q) => q.read(cx).is_focused(),
            Self::Text(st) => st.read(cx).focus_handle(cx).is_focused(window),
        }
    }

    fn valid(&self, cx: &App) -> bool {
        match self {
            Self::Number(q) => q.read(cx).value().is_some(),
            Self::Text(_) => true,
        }
    }
}

struct TypedInput {
    id: String,
    field: InsertField,
    /// As last left: another text there is a change.
    left: String,
    _sub: Subscription,
}

/// A configured row's typed inputs.
#[derive(Default)]
pub struct InsertTyped {
    inputs: Vec<TypedInput>,
    /// Changed since the parts were last generated.
    pending: bool,
}

fn typed(kind: &ConfigInputKind) -> bool {
    matches!(kind, ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. })
}

impl AssemblyView {
    /// `studio`'s parts wait for Generate; a pressed one stays until it is let go.
    pub(super) fn insert_waits(&self, studio: TabId) -> bool {
        self.ui.insert_pressed != Some(studio) && self.ui.insert_typed.get(&studio).is_some_and(|t| t.pending)
    }

    /// A part's row. Pressed straight after typing it leaves the field, and the click still takes the part, as it was
    /// last generated (live hm1228-asm-insert-cfgvar).
    pub(super) fn insert_part_row(row: Stateful<Div>, studio: Option<TabId>, cx: &mut Context<Self>, take: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> Stateful<Div> {
        row.on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, _, _| this.ui.insert_pressed = studio))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| {
                if this.ui.insert_pressed.take().is_some() {
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.ui.insert_pressed = None;
                take(this, cx);
                cx.notify();
            }))
    }

    /// A press beside a typed input leaves it: the dialog's layer has no focus of its own to take it.
    pub(super) fn insert_pressed_beside(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typing = self.ui.insert_typed.values().flat_map(|t| &t.inputs).any(|i| i.field.focused(window, cx));
        if typing && !window.default_prevented() {
            window.focus(&self.focus, cx);
        }
    }

    /// The values typed for `studio`, applied or not.
    pub(super) fn insert_typed_values(&self, studio: TabId, cx: &App) -> ConfigValues {
        let inputs = self.ui.insert_typed.get(&studio).into_iter().flat_map(|t| &t.inputs);
        ConfigValues(inputs.map(|i| (i.id.clone(), i.field.text(cx))).collect())
    }

    /// The field of `inp`, made when it first shows, holding `value`.
    pub(super) fn insert_field(&mut self, studio: TabId, inp: &ConfigInput, value: &str, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let made = self.ui.insert_typed.get(&studio).is_some_and(|t| t.inputs.iter().any(|i| i.id == inp.id));
        if !made {
            let input = self.new_insert_field(studio, inp, value, window, cx);
            self.ui.insert_typed.entry(studio).or_default().inputs.push(input);
        }
        let Some(input) = self.ui.insert_typed.get(&studio).and_then(|t| t.inputs.iter().find(|i| i.id == inp.id)) else { return div().into_any_element() };
        let id = inp.id.clone();
        let field = div().flex_1().min_w_0().debug_selector(move || format!("ins-field {id}"));
        match &input.field {
            InsertField::Number(q) => field.child(q.clone()).into_any_element(),
            InsertField::Text(st) => {
                let text = Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::typed_side(3.));
                let on = input.field.focused(window, cx);
                let value = div().id(SharedString::from(format!("ins-text-{studio}-{}", inp.id))).w_full().h(noshape_ui::md(26.));
                field.child(noshape_ui::value_box(value.child(os::input_h(text, 25.)), on, false)).into_any_element()
            }
        }
    }

    fn new_insert_field(&self, studio: TabId, inp: &ConfigInput, value: &str, window: &mut Window, cx: &mut Context<Self>) -> TypedInput {
        let id = inp.id.clone();
        let (field, sub) = match self.insert_number_spec(inp, cx) {
            Some(spec) => {
                let units = self.units(cx);
                let q = cx.new(|cx| QuantityInput::new(value, spec, units, window, cx));
                let sub = cx.subscribe(&q, move |this: &mut Self, _, ev: &QuantityEvent, cx| {
                    if let QuantityEvent::Committed(_) = ev {
                        this.insert_field_left(studio, &id, cx);
                    }
                });
                (InsertField::Number(q), sub)
            }
            None => {
                let st = cx.new(|cx| InputState::new(window, cx).default_value(value.to_string()));
                let sub = cx.subscribe(&st, move |this: &mut Self, _, ev: &InputEvent, cx| {
                    if let InputEvent::Blur | InputEvent::PressEnter { .. } = ev {
                        this.insert_field_left(studio, &id, cx);
                    }
                    cx.notify();
                });
                (InsertField::Text(st), sub)
            }
        };
        TypedInput { id: inp.id.clone(), left: field.text(cx), field, _sub: sub }
    }

    /// How a number input is typed; `None`: a text.
    fn insert_number_spec(&self, inp: &ConfigInput, cx: &App) -> Option<QuantitySpec> {
        let ConfigInputKind::Variable { kind, min, max, .. } = &inp.kind else { return None };
        let dim = noshape_ops::config::kind_dim(*kind)?;
        let units = self.units(cx);
        let limit = |e: &Option<noshape_units::ExprValue>| noshape_units::evaluate_as(&e.as_ref()?.text, dim, &units, &noshape_units::EmptyScope).ok().map(|q| q.value);
        let spec = if *kind == VariableKind::Integer { QuantitySpec::count() } else { QuantitySpec::quantity(dim) };
        Some(spec.range(limit(min), limit(max)).no_invalid_tip().tall())
    }

    fn insert_field_left(&mut self, studio: TabId, id: &str, cx: &mut Context<Self>) {
        let Some(t) = self.ui.insert_typed.get_mut(&studio) else { return };
        let Some(input) = t.inputs.iter_mut().find(|i| i.id == id) else { return };
        let text = input.field.text(cx);
        if text != input.left {
            input.left = text;
            t.pending = true;
        }
        cx.notify();
    }

    /// The row's Generate button, under its inputs; `None` without a typed one.
    pub(super) fn insert_generate(&self, studio: TabId, shown: &[&ConfigInput], cx: &mut Context<Self>) -> Option<AnyElement> {
        if !shown.iter().any(|i| typed(&i.kind)) {
            return None;
        }
        let on = self.ui.insert_typed.get(&studio).is_some_and(|t| t.pending && t.inputs.iter().all(|i| i.field.valid(cx)));
        let button = generate_button(SharedString::from(format!("ins-generate-{studio}")), on);
        let button = button.when(on, |d| d.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.generate_insert(studio, window, cx))));
        Some(div().py(noshape_ui::spaced(4.)).child(button).into_any_element())
    }

    /// Generate: the parts of the typed values, each number shown in the workspace's unit ("1 in": 25.4 mm).
    pub(super) fn generate_insert(&mut self, studio: TabId, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.units(cx);
        let inputs = self.insert_config_inputs(studio, cx);
        let Some(t) = self.ui.insert_typed.get_mut(&studio) else { return };
        t.pending = false;
        let values = self.ui.insert_config.entry(studio).or_default();
        for i in &mut t.inputs {
            if let InsertField::Number(q) = &i.field
                && let Some(ConfigInputKind::Variable { kind, .. }) = inputs.iter().find(|x| x.id == i.id).map(|x| &x.kind)
                && let Some(dim) = noshape_ops::config::kind_dim(*kind)
                && let Some(value) = q.read(cx).value()
            {
                let text = noshape_units::format_quantity_exact(noshape_units::Quantity { value, dim }, &units);
                q.update(cx, |q, cx| q.set_text(text, window, cx));
            }
            i.left = i.field.text(cx);
            values.0.insert(i.id.clone(), i.left.clone());
        }
        cx.notify();
    }
}
