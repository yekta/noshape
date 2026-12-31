//! Company settings › Custom properties (help Plans/enterprise_settings:
//! "create new/custom properties for use in company-owned documents"): the
//! list of definitions (Name, Type, Applies to, State, Description), Create
//! custom property and a row's Edit / Delete, in a form above the list.
//! Active properties show at the bottom of the Properties dialogs of what
//! they apply to and in drawings' Insert property lists (drawing.md A15).

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_ops::custom_properties::{CustomKind, CustomProperty, CustomState, CustomTarget, custom_properties, set_custom_properties};

/// The Create / Edit form.
struct Form {
    /// The row edited (None: a new property).
    row: Option<usize>,
    name: Entity<InputState>,
    description: Entity<InputState>,
    /// Enum values, comma-separated.
    options: Entity<InputState>,
    default: Entity<InputState>,
    kind: usize,
    applies: Vec<CustomTarget>,
    state: CustomState,
    error: Option<String>,
}

const KINDS: [&str; 6] = ["String", "Integer", "Double", "Boolean", "Date", "Enum"];

pub struct CustomPropsView {
    list: Vec<CustomProperty>,
    form: Option<Form>,
}

impl CustomPropsView {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { list: custom_properties(), form: None }
    }

    #[cfg(test)]
    pub(crate) fn form_applies(&self) -> &[CustomTarget] {
        self.form.as_ref().map_or(&[], |f| &f.applies)
    }

    fn open_form(&mut self, row: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let p = row.and_then(|r| self.list.get(r)).cloned().unwrap_or_default();
        let input = |v: String, ph: &'static str, window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| InputState::new(window, cx).placeholder(ph).default_value(v));
        let options = match &p.kind {
            CustomKind::List(o) => o.join(", "),
            _ => String::new(),
        };
        let kind = KINDS.iter().position(|k| *k == p.kind.label()).unwrap_or(0);
        self.form = Some(Form {
            row,
            name: input(p.name.clone(), "Name", window, cx),
            description: input(p.description.clone(), "Description", window, cx),
            options: input(options, "Values, separated by commas", window, cx),
            default: input(p.default.clone(), "Default value", window, cx),
            kind,
            applies: p.applies.clone(),
            state: p.state,
            error: None,
        });
        cx.notify();
    }

    fn save_form(&mut self, cx: &mut Context<Self>) {
        let Some(f) = &mut self.form else { return };
        let t = |st: &Entity<InputState>| st.read(cx).value().trim().to_string();
        let name = t(&f.name);
        let kind = match f.kind {
            1 => CustomKind::Integer,
            2 => CustomKind::Number,
            3 => CustomKind::Boolean,
            4 => CustomKind::Date,
            5 => CustomKind::List(t(&f.options).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()),
            _ => CustomKind::Text,
        };
        let mut p = CustomProperty { name: name.clone(), description: t(&f.description), kind, applies: f.applies.clone(), state: f.state, default: String::new() };
        let err = if name.is_empty() {
            Some("Enter a name.".to_string())
        } else if self.list.iter().enumerate().any(|(i, q)| Some(i) != f.row && q.name.eq_ignore_ascii_case(&name)) {
            Some(format!("A property named \"{name}\" already exists."))
        } else if p.applies.is_empty() {
            Some("Choose what it applies to.".to_string())
        } else if matches!(&p.kind, CustomKind::List(o) if o.is_empty()) {
            Some("Enter its values.".to_string())
        } else {
            match p.check(&t(&f.default)) {
                Ok(d) => {
                    p.default = d;
                    None
                }
                Err(e) => Some(e),
            }
        };
        if let Some(e) = err {
            f.error = Some(e);
            cx.notify();
            return;
        }
        let created = f.row.is_none();
        match f.row {
            Some(r) if r < self.list.len() => self.list[r] = p,
            _ => self.list.push(p),
        }
        set_custom_properties(&self.list);
        self.form = None;
        crate::prefs_general::toast(if created { format!("Custom property {name} is created.") } else { format!("Custom property {name} is updated.") }, cx);
        cx.notify();
    }

    fn render_form(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.form.as_ref()?;
        let named = |name: Div, field: AnyElement| h_flex().gap(noshape_ui::after_name(10.)).child(name.w(noshape_ui::length::setting()).text_size(noshape_ui::text_step(14.))).child(div().w(px(noshape_ui::t().release.property)).child(field));
        let row = |label: &'static str, field: AnyElement| named(div().child(label), field);
        let field = |st: &Entity<InputState>| noshape_ui::page_input(Input::new(st).h(noshape_ui::item_height(30.)).text_size(noshape_ui::text_step(14.)), false).into_any_element();
        let kinds: Vec<String> = KINDS.iter().map(|s| s.to_string()).collect();
        let states: Vec<String> = CustomState::ALL.iter().map(|s| s.label().to_string()).collect();
        let state_at = CustomState::ALL.iter().position(|s| *s == f.state).unwrap_or(1);
        let view = cx.entity();
        let (v1, v2) = (view.clone(), view.clone());
        let below = noshape_ui::switches();
        let targets = if below { noshape_ui::switch_list(px(0.)) } else { h_flex().joined().gap(noshape_ui::room(14.)) };
        let applies = targets.children(CustomTarget::ALL.iter().map(|&t| {
            let on = f.applies.contains(&t);
            let line = h_flex()
                .id(SharedString::from(format!("cp-applies-{}", t.label())))
                .map(|d| crate::ui_script::mark(d, || format!("checkbox:{}", t.label())))
                .debug_selector(move || format!("cp-applies-{}", t.label()))
                .gap(noshape_ui::check_gap(6.))
                .cursor_pointer()
                .text_size(noshape_ui::text_step(14.))
                .map(noshape_ui::page_check)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(f) = &mut this.form {
                        if let Some(i) = f.applies.iter().position(|x| *x == t) {
                            f.applies.remove(i);
                        } else {
                            f.applies.push(t);
                        }
                    }
                    cx.notify();
                }));
            noshape_ui::page_setting(line, noshape_ui::page_switch(crate::preferences_window::PreferencesView::checkbox_box(on), on), t.label())
        }));
        Some(
            v_flex()
                .joined()
                .gap(noshape_ui::room(10.))
                .p(noshape_ui::room(15.))
                .mb(noshape_ui::room(15.))
                .border_1()
                .border_color(noshape_ui::role::release_nav_line())
                .rounded(noshape_ui::corner(4.))
                .map(noshape_ui::page_frame)
                .child(div().text_size(noshape_ui::name_size(16.)).font_weight(noshape_ui::medium()).child(if f.row.is_some() { "Edit custom property" } else { "Create custom property" }))
                .child(row("Name", field(&f.name)))
                .child(row("Description", field(&f.description)))
                .child(row(
                    "Type",
                    crate::os_ui::select_field("cp-kind", kinds, f.kind, move |i, _, cx| {
                        v1.update(cx, |this, cx| {
                            if let Some(f) = &mut this.form {
                                f.kind = i;
                            }
                            cx.notify();
                        })
                    })
                    .into_any_element(),
                ))
                .when(f.kind == 5, |e| e.child(row("Values", field(&f.options))))
                .child({
                    let name = div().child("Applies to").when(below, |d| d.flex().items_center().h(noshape_ui::switch_row_height()));
                    named(name, applies.into_any_element()).when(below, |d| d.items_start())
                })
                .child(row(
                    "State",
                    crate::os_ui::select_field("cp-state", states, state_at, move |i, _, cx| {
                        v2.update(cx, |this, cx| {
                            if let Some(f) = &mut this.form {
                                f.state = CustomState::ALL[i];
                            }
                            cx.notify();
                        })
                    })
                    .into_any_element(),
                ))
                .child(row("Default value", field(&f.default)))
                .children(f.error.clone().map(|e| noshape_ui::pane_error(div().text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_invalid())).child(e)))
                .child(
                    h_flex()
                        .joined()
                        .gap(noshape_ui::room(8.))
                        .child(button("cp-save", if f.row.is_some() { "Save" } else { "Create" }, true).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_form(cx))))
                        .child(button("cp-cancel", "Cancel", false).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.form = None;
                            cx.notify();
                        }))),
                )
                .text_color(noshape_ui::role::text_primary())
                .into_any_element(),
        )
    }
}

fn button(id: &'static str, label: &'static str, primary: bool) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .map(|d| crate::ui_script::mark(d, || format!("tool:{label}")))
        .px(noshape_ui::room(12.))
        .py(noshape_ui::room(6.))
        .rounded(noshape_ui::corner(4.))
        .text_size(noshape_ui::text_step(14.))
        .cursor_pointer()
        .map(noshape_ui::button_size)
        .when(primary, |d| d.bg(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::surface_panel()).map(|d| noshape_ui::page_primary(d, true, None)))
        .when(!primary, |d| d.border_1().border_color(noshape_ui::role::border_field()).map(|d| noshape_ui::pane_push(d, true)).text_color(noshape_ui::role::text_primary()))
        .child(label)
}

/// The room for a row's "Edit" and "Delete".
const ACTIONS_W: f32 = 90.;

/// A column of the table: in the new look the long ones give way in a narrow window, so the last ones stay inside.
fn column(cell: gpui_kit::Div, width: f32) -> gpui_kit::Div {
    if noshape_ui::floating() && width >= 200. { cell.flex_initial().min_w_0() } else { cell.flex_none() }
}

impl Render for CustomPropsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let head = |t: &'static str, w: f32| div().w(px(w)).map(|d| column(d, w)).child(t);
        let mut table = v_flex().child(
            h_flex().h(noshape_ui::item_height(32.)).px(noshape_ui::room(8.)).gap(noshape_ui::room(8.)).border_b_1().border_color(noshape_ui::role::text_primary()).text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::semibold()).map(noshape_ui::page_head).child(head("Name", 200.)).child(head("Type", 90.)).child(head("Applies to", 200.)).child(head("State", 80.)).child(head("Description", 260.)).when(noshape_ui::floating(), |d| d.child(div().w(px(ACTIONS_W)).flex_none())),
        );
        if self.list.is_empty() {
            table = table.child(noshape_ui::empty_line(div().p(noshape_ui::room(10.)).when(noshape_ui::floating(), |d| d.px(px(noshape_ui::t().space.sm))).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_secondary())).child("No custom properties. Create one to add it to Properties dialogs."));
        }
        for (i, q) in self.list.iter().enumerate() {
            let cell = |s: String, w: f32| div().w(px(w)).map(|d| column(d, w)).truncate().text_size(noshape_ui::text_step(14.)).child(s);
            table = table.child(
                h_flex()
                    .id(("cp-row", i))
                    .h(noshape_ui::item_height(32.))
                    .px(noshape_ui::room(8.))
                    .joined()
                    .gap(noshape_ui::room(8.))
                    .border_b_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::surface_well()))
                    .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::release_row_hover())))
                    .child(cell(q.name.clone(), 200.))
                    .child(cell(q.kind.label().into(), 90.))
                    .child(cell(q.applies.iter().map(|t| t.label()).collect::<Vec<_>>().join(", "), 200.))
                    .child(cell(q.state.label().into(), 80.))
                    .child(cell(q.description.clone(), 260.))
                    .map(|row| {
                        let edit = div().id(("cp-edit", i)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::accent_fill()).cursor_pointer().child("Edit").on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_form(Some(i), window, cx)));
                        let delete = div().id(("cp-delete", i)).pl(noshape_ui::room(10.)).text_size(noshape_ui::text_step(13.)).text_color(if noshape_ui::floating() { noshape_ui::paint(noshape_ui::t().danger.text) } else { noshape_ui::role::text_invalid().into() }).cursor_pointer().child("Delete").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if i < this.list.len() {
                                this.list.remove(i);
                                set_custom_properties(&this.list);
                                this.form = None;
                            }
                            cx.notify();
                        }));
                        if noshape_ui::floating() { row.child(h_flex().joined().gap(noshape_ui::room(8.)).w(px(ACTIONS_W)).flex_none().child(edit).child(delete)) } else { row.child(edit).child(delete) }
                    }),
            );
        }
        v_flex()
            .gap(noshape_ui::room(12.))
            .child(
                h_flex()
                    .h(noshape_ui::item_height(32.))
                    .gap(noshape_ui::room(12.))
                    .border_b_1()
                    .border_color(noshape_ui::role::text_primary())
                    .map(noshape_ui::page_section)
                    .child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).map(noshape_ui::page_section_name).child("Custom properties"))
                    .child(div().flex_1())
                    .when(self.form.is_none(), |e| e.child(button("cp-create", "Create custom property", true).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_form(None, window, cx))))),
            )
            .children(self.render_form(cx))
            .child(table)
    }
}
