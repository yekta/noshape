//! "Edit default tolerances": a Variable Studio's rules, one for each type of size, beside how the panel will list them.

use super::PartStudioView;
use crate::os_menu::OsMenuItem;
use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
use crate::theme::p;
use crate::ui::user_text;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::display::FeatureStatus;
use noshape_model::document::{TabContent, TabId};
use noshape_model::tolerance_rules::{Deviation, PRECISIONS, Rule, RuleType, ToleranceRule, short_number};
use noshape_units::UnitPrefs;
use std::borrow::Cow;

const KINDS: [&str; 3] = ["Constant", "Precision", "Range"];

struct Field {
    input: Entity<QuantityInput>,
    _changed: Subscription,
}

struct Line {
    /// A Range's largest size.
    up_to: Option<Field>,
    upper: Field,
    lower: Field,
}

struct Row {
    id: usize,
    kind: RuleType,
    /// A custom class's name.
    name: Option<(Entity<InputState>, Subscription)>,
    /// Which of [`KINDS`]; a new row has none yet.
    choice: Option<usize>,
    /// Each kind's values, kept while another one is shown.
    lines: [Vec<Line>; 3],
}

pub struct ToleranceEditor {
    tab: TabId,
    rows: Vec<Row>,
    next: usize,
    had_rules: bool,
    /// Save was pressed while something was missing: the reasons show red.
    asked: bool,
}

impl Field {
    fn new(label: &'static str, kind: RuleType, value: f64, units: UnitPrefs, window: &mut Window, cx: &mut Context<PartStudioView>) -> Self {
        let (dim, number) = (kind.dim(), short_number(value / units.si_factor(kind.dim())));
        let unit = if kind.is_angle() { units.angle.symbol() } else { units.length.symbol() };
        let spec = QuantitySpec::quantity(dim).label(label).range(Some(0.), None);
        let input = cx.new(|cx| QuantityInput::new(format!("{number} {unit}"), spec, units, window, cx));
        let changed = cx.subscribe(&input, |_, _, ev: &QuantityEvent, cx| {
            if matches!(ev, QuantityEvent::Committed(_)) {
                cx.notify();
            }
        });
        Self { input, _changed: changed }
    }

    fn value(&self, cx: &App) -> Option<f64> {
        self.input.read(cx).value()
    }
}

impl Line {
    fn new(kind: RuleType, up_to: Option<f64>, d: Deviation, units: UnitPrefs, window: &mut Window, cx: &mut Context<PartStudioView>) -> Self {
        Self {
            up_to: up_to.map(|size| Field::new("Up to", kind, size, units, window, cx)),
            upper: Field::new("Upper tolerance", kind, d.upper, units, window, cx),
            lower: Field::new("Lower tolerance", kind, d.lower, units, window, cx),
        }
    }

    fn deviation(&self, cx: &App) -> Option<Deviation> {
        Some(Deviation { upper: self.upper.value(cx)?, lower: self.lower.value(cx)? })
    }

    fn range(&self, cx: &App) -> Option<(f64, Deviation)> {
        Some((self.up_to.as_ref()?.value(cx)?, self.deviation(cx)?))
    }
}

/// The values a kind starts with.
fn first_rule(choice: usize) -> Rule {
    match choice {
        0 => Rule::Constant(Deviation::default()),
        1 => Rule::Precision([Deviation::default(); 8]),
        _ => Rule::Range(vec![(0., Deviation::default()); 2]),
    }
}

impl Row {
    fn new(id: usize, kind: RuleType, name: Option<&str>, window: &mut Window, cx: &mut Context<PartStudioView>) -> Self {
        let name = (kind == RuleType::Custom).then(|| {
            let state = cx.new(|cx| InputState::new(window, cx).default_value(name.unwrap_or_default().to_string()));
            let typed = cx.subscribe(&state, |_, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            });
            (state, typed)
        });
        Self { id, kind, name, choice: None, lines: Default::default() }
    }

    fn show(&mut self, rule: &Rule, units: UnitPrefs, window: &mut Window, cx: &mut Context<PartStudioView>) {
        let kind = self.kind;
        let (choice, values): (usize, Vec<(Option<f64>, Deviation)>) = match rule {
            Rule::Constant(d) => (0, vec![(None, *d)]),
            Rule::Precision(rows) => (1, rows.iter().map(|d| (None, *d)).collect()),
            Rule::Range(rows) => (2, rows.iter().map(|(up_to, d)| (Some(*up_to), *d)).collect()),
        };
        self.choice = Some(choice);
        self.lines[choice] = values.into_iter().map(|(up_to, d)| Line::new(kind, up_to, d, units, window, cx)).collect();
    }

    fn shown(&self) -> &[Line] {
        self.choice.map_or(&[], |c| &self.lines[c])
    }

    /// The rule as typed; None while a value is missing or wrong.
    fn rule(&self, cx: &App) -> Option<ToleranceRule> {
        let lines = self.shown();
        let rule = match self.choice? {
            0 => Rule::Constant(lines.first()?.deviation(cx)?),
            1 => Rule::Precision(lines.iter().map(|l| l.deviation(cx)).collect::<Option<Vec<_>>>()?.try_into().ok()?),
            _ => Rule::Range(lines.iter().map(|l| l.range(cx)).collect::<Option<Vec<_>>>().filter(|rows| !rows.is_empty())?),
        };
        let name = self.name.as_ref().map(|(state, _)| state.read(cx).value().trim().to_string()).filter(|name| !name.is_empty());
        Some(ToleranceRule { kind: self.kind, name, rule })
    }
}

impl ToleranceEditor {
    fn row(&mut self, id: usize) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.id == id)
    }

    /// Every rule; None while one isn't complete.
    fn rules(&self, cx: &App) -> Option<Vec<ToleranceRule>> {
        self.rows.iter().map(|r| r.rule(cx)).collect()
    }
}

impl PartStudioView {
    /// The pencil after "Default tolerances", for a Variable Studio of this document.
    pub(super) fn edit_tolerances_button(&self, tab: TabId, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.doc.read(cx).session.read_only() {
            return None;
        }
        let button = div().id("dtol-edit").debug_selector(|| "dtol-edit".into()).size(noshape_ui::md(26.)).flex().items_center().justify_center().rounded(px(noshape_ui::t().radius.control)).cursor_pointer();
        let button = button
            .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(p().row_hover)))
            .map(noshape_ui::quiet_icon)
            .map(|d| crate::ui_script::mark(d, || "button:Edit default tolerances".into()))
            .child(crate::assets::icon("edit-pencil", 16., cx))
            .tooltip(crate::ui::tooltip("Edit default tolerances"))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_tolerance_editor(tab, window, cx)));
        Some(button.into_any_element())
    }

    fn saved_tolerances(&self, tab: TabId, cx: &App) -> Option<Vec<ToleranceRule>> {
        match &self.doc.read(cx).session.doc.tab(tab)?.content {
            TabContent::VariableStudio(vs) => Some(vs.tolerances.clone()),
            _ => None,
        }
    }

    pub(super) fn open_tolerance_editor(&mut self, tab: TabId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = self.saved_tolerances(tab, cx) else {
            return self.flash(FeatureStatus::Error, "The Variable Studio with these tolerances was deleted".into(), cx);
        };
        let units = self.doc.read(cx).session.doc.settings.units;
        let mut rows = Vec::new();
        for (id, rule) in saved.iter().enumerate() {
            let mut row = Row::new(id, rule.kind, rule.name.as_deref(), window, cx);
            row.show(&rule.rule, units, window, cx);
            rows.push(row);
        }
        self.close_default_tolerances_picker(cx);
        self.ui.insp.editor = Some(ToleranceEditor { tab, next: rows.len(), had_rules: !rows.is_empty(), rows, asked: false });
        cx.notify();
    }

    /// Closes the editor without saving; false when it isn't open.
    pub(super) fn close_tolerance_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.ui.insp.editor.take().is_none() {
            return false;
        }
        window.focus(&self.focus, cx);
        cx.notify();
        true
    }

    pub(super) fn add_tolerance_type(&mut self, kind: RuleType, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.ui.insp.editor.as_ref().map(|e| e.next) else { return };
        let row = Row::new(id, kind, None, window, cx);
        if let Some(e) = &mut self.ui.insp.editor {
            e.next += 1;
            e.rows.push(row);
        }
        cx.notify();
    }

    pub(super) fn choose_rule(&mut self, id: usize, choice: usize, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(row) = self.ui.insp.editor.as_mut().and_then(|e| e.row(id)) else { return };
        if row.lines[choice].is_empty() {
            row.show(&first_rule(choice), units, window, cx);
        }
        row.choice = Some(choice);
        cx.notify();
    }

    fn add_range(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(row) = self.ui.insp.editor.as_mut().and_then(|e| e.row(id)) else { return };
        let line = Line::new(row.kind, Some(0.), Deviation::default(), units, window, cx);
        row.lines[2].push(line);
        cx.notify();
    }

    fn save_tolerances(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &self.ui.insp.editor else { return };
        // The text of a field that still has the keyboard counts too.
        let fields: Vec<_> = editor.rows.iter().flat_map(Row::shown).flat_map(|l| l.up_to.iter().chain([&l.upper, &l.lower])).map(|f| f.input.clone()).collect();
        for field in fields {
            field.update(cx, |f, cx| f.commit_now(window, cx));
        }
        let Some(editor) = &mut self.ui.insp.editor else { return };
        let tab = editor.tab;
        let Some(rules) = editor.rules(cx).filter(|rules| editor.had_rules || !rules.is_empty()) else {
            editor.asked = true;
            return cx.notify();
        };
        if self.saved_tolerances(tab, cx).as_ref() == Some(&rules) {
            self.close_tolerance_editor(window, cx);
            return;
        }
        let origin = self.tab;
        let saved = self.doc.update(cx, |doc, cx| {
            doc.edit_tab_in(tab, origin, "Edit default tolerances", cx, |content| match content {
                TabContent::VariableStudio(vs) => {
                    vs.tolerances = rules;
                    true
                }
                _ => false,
            })
        });
        if saved != Some(true) {
            return self.flash(FeatureStatus::Error, "The Variable Studio with these tolerances was deleted".into(), cx);
        }
        self.close_tolerance_editor(window, cx);
    }

    fn render_rule_row(&self, row: &Row, asked: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = row.id;
        let title = row.kind.title();
        let text = |d: Div| d.text_size(noshape_ui::text_step(13.33));
        let take_out = |name: String, tip: &'static str| {
            let cell = div().id(SharedString::from(name.clone())).debug_selector(move || name).size(noshape_ui::sm(24.)).flex_none().flex().items_center().justify_center().cursor_pointer().text_color(noshape_ui::role::text_secondary());
            noshape_ui::take_out(cell, px(0.)).tooltip(crate::ui::tooltip(tip))
        };
        let head = h_flex()
            .gap(noshape_ui::between(6.))
            .child(noshape_ui::name_beside(text(div()).flex_1(), noshape_ui::between(6.)).min_w_0().truncate().ml(noshape_ui::text_inset()).font_weight(noshape_ui::semibold()).child(title))
            .child(take_out(format!("dtol-remove-{id}"), "Remove").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(e) = &mut this.ui.insp.editor {
                    e.rows.retain(|r| r.id != id);
                }
                cx.notify();
            })));
        let tabs = noshape_ui::kind_tabs(h_flex().text_size(noshape_ui::text_step(12.)), 28.).mx(px(0.)).mt(px(0.)).children(KINDS.iter().enumerate().map(|(i, name)| {
            let on = row.choice == Some(i);
            let cell = div()
                .id(SharedString::from(format!("dtol-kind-{id}-{i}")))
                .debug_selector(move || format!("dtol-kind-{id}-{i}"))
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .border_b_2()
                .border_color(if on { p().accent } else { transparent_black() })
                .text_color(if on { p().accent } else { p().text });
            noshape_ui::tall_tab(noshape_ui::pane_tab(cell, on)).child(*name).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.choose_rule(id, i, window, cx)))
        }));
        let note = |line: String| {
            let line = text(div()).debug_selector(move || format!("dtol-note-{id}")).child(line);
            if asked { noshape_ui::pane_error(line.text_color(noshape_ui::role::text_invalid())) } else { line.ml(noshape_ui::text_inset()).text_color(noshape_ui::role::text_secondary()) }
        };
        let cell = |f: &Field| div().w(noshape_ui::length::field_sm()).flex_none().child(f.input.clone());
        let named = |name: &'static str, field: AnyElement| noshape_ui::form_field(Some(name.into_any_element()), None, field, Vec::new());
        let half = |name: &'static str, f: &Field| named(name, f.input.clone().into_any_element()).flex_1().min_w_0();
        let line = || h_flex().w_full().gap(noshape_ui::between(8.));
        let table_head = |first: &'static str, last: bool| {
            let name = |t: &'static str| div().w(noshape_ui::length::field_sm()).flex_none().child(div().ml(noshape_ui::text_inset()).child(t));
            let head = line().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary());
            head.child(div().flex_1().min_w_0().child(div().ml(noshape_ui::text_inset()).child(first))).child(name("Upper")).child(name("Lower")).when(last, |d| d.child(div().size(noshape_ui::sm(24.)).flex_none()))
        };
        let lines = row.shown();
        let values: Vec<AnyElement> = match row.choice {
            None => vec![note(format!("Select a rule for {title}")).into_any_element()],
            Some(0) => lines
                .iter()
                .map(|l| line().child(half("Upper tolerance", &l.upper)).child(half("Lower tolerance", &l.lower)).into_any_element())
                .collect(),
            Some(1) => std::iter::once(table_head("Precision", false))
                .chain(PRECISIONS.iter().zip(lines).map(|(name, l)| line().child(noshape_ui::name_beside(text(div()).flex_1(), noshape_ui::between(8.)).min_w_0().truncate().ml(noshape_ui::text_inset()).child(*name)).child(cell(&l.upper)).child(cell(&l.lower))))
                .map(IntoElement::into_any_element)
                .collect(),
            Some(_) => {
                let single = lines.len() < 2;
                let ranges = lines.iter().enumerate().map(|(i, l)| {
                    let remove = take_out(format!("dtol-range-{id}-{i}"), "Remove").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(row) = this.ui.insp.editor.as_mut().and_then(|e| e.row(id)).filter(|r| i < r.lines[2].len()) {
                            row.lines[2].remove(i);
                        }
                        cx.notify();
                    }));
                    let up_to = div().flex_1().min_w_0().children(l.up_to.as_ref().map(|f| f.input.clone()));
                    line().child(up_to).child(cell(&l.upper)).child(cell(&l.lower)).child(if single { div().size(noshape_ui::sm(24.)).flex_none().into_any_element() } else { remove.into_any_element() })
                });
                let mut all: Vec<AnyElement> = std::iter::once(table_head("Up to", true)).chain(ranges).map(IntoElement::into_any_element).collect();
                let add = crate::os_ui::secondary_button(SharedString::from(format!("dtol-add-range-{id}")), "Add range", cx).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.add_range(id, window, cx)));
                all.push(h_flex().child(div().debug_selector(move || format!("dtol-add-range-{id}")).child(add)).into_any_element());
                all
            }
        };
        v_flex()
            .debug_selector(move || format!("dtol-rule-{id}"))
            .w_full()
            .gap(noshape_ui::between(8.))
            .child(head)
            .children(row.name.as_ref().map(|(state, _)| {
                let input = Input::new(state).appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::typed_side(3.));
                named("Class name", noshape_ui::param_value(div().w_full()).child(crate::os_ui::input_h(input, 25.)).into_any_element())
            }))
            .child(tabs)
            .children(values)
            .into_any_element()
    }

    /// The complete rules as the panel will list them.
    fn render_rules_preview(&self, editor: &ToleranceEditor, cx: &App) -> Div {
        let units = self.doc.read(cx).session.doc.settings.units;
        let rules = editor.rows.iter().filter_map(|r| r.rule(cx));
        v_flex().gap(noshape_ui::between(12.)).text_size(noshape_ui::text_step(13.33)).children(rules.map(|r| {
            let title = match r.title() {
                Cow::Borrowed(own) => own.into_any_element(),
                Cow::Owned(name) => user_text(name).into_any_element(),
            };
            v_flex().gap(noshape_ui::between(4.)).child(div().font_weight(noshape_ui::semibold()).truncate().child(title)).children(r.rule.rows(r.kind, &units).into_iter().map(|(size, value)| {
                h_flex().gap(noshape_ui::between(8.)).when(!size.is_empty(), |d| d.child(div().flex_1().min_w_0().truncate().child(size))).child(div().flex_none().child(value))
            }))
        }))
    }

    pub(super) fn render_tolerance_editor(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let editor = self.ui.insp.editor.as_ref()?;
        let view = cx.entity();
        let side = noshape_ui::side_room(10.);
        let rows: Vec<AnyElement> = editor.rows.iter().map(|r| self.render_rule_row(r, editor.asked, cx)).collect();
        let taken: Vec<RuleType> = editor.rows.iter().map(|r| r.kind).filter(|k| *k != RuleType::Custom).collect();
        let empty = editor.rows.is_empty().then(|| {
            let line = div().debug_selector(|| "dtol-empty".into()).text_size(noshape_ui::text_step(13.33)).child("No tolerances here yet. Add a tolerance type to begin.");
            if editor.asked { noshape_ui::pane_error(line.text_color(noshape_ui::role::text_invalid())) } else { line.text_color(noshape_ui::role::text_secondary()) }
        });
        let add = crate::os_ui::choice_button(Button::new("dtol-add").label("Add tolerance type").dropdown_caret(true).map(noshape_ui::outlined_word), move |mut m, _, _| {
            for kind in RuleType::ALL {
                let view = view.clone();
                m = m.item(OsMenuItem::new(kind.title()).disabled(taken.contains(&kind)).on_click(move |_, window, cx| view.update(cx, |this, cx| this.add_tolerance_type(kind, window, cx))));
            }
            m
        });
        let line = noshape_ui::rule(noshape_ui::role::border_subtle());
        let last = rows.len().saturating_sub(1);
        let rules = v_flex()
            .id("dtol-rules")
            .w(noshape_ui::length::panel())
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .p(px(side))
            .gap(noshape_ui::between(12.))
            .children(empty)
            .children(rows.into_iter().enumerate().map(|(i, row)| div().w_full().when(i < last, |d| d.pb(noshape_ui::between(12.)).border_b_1().border_color(line)).child(row)));
        let preview = v_flex()
            .id("dtol-preview")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .p(px(side))
            .gap(noshape_ui::between(12.))
            .border_l_1()
            .border_color(line)
            .child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Preview"))
            .child(self.render_rules_preview(editor, cx));
        let close = |this: &mut Self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
            this.close_tolerance_editor(window, cx);
        };
        let frame = v_flex().id("dtol-editor").debug_selector(|| "dtol-editor".into()).occlude().absolute().w(noshape_ui::length::finder()).max_w_full().max_h_full().text_color(noshape_ui::role::text_primary());
        let frame = if noshape_ui::floating() {
            frame.map(noshape_ui::beside_pane).h(noshape_ui::form_height(500.)).bg(noshape_ui::form_fill()).map(noshape_ui::form_edge)
        } else {
            frame.top(noshape_ui::spaced(4.)).right(noshape_ui::spaced(8.)).h(noshape_ui::text_line(560.)).bg(noshape_ui::role::surface_panel()).shadow(noshape_ui::menu_shadow())
        };
        Some(
            frame
                .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                    cx.stop_propagation();
                    this.close_tolerance_editor(window, cx);
                }))
                .child(
                    noshape_ui::form_header()
                        .child(div().flex_1().child("Edit default tolerances"))
                        .child(div().id("dtol-editor-close").map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 12., noshape_ui::role::text_secondary()))).on_click(cx.listener(close))),
                )
                .child(h_flex().flex_1().min_h_0().w_full().items_start().child(rules).child(preview))
                .child(
                    noshape_ui::form_foot(8.)
                        .child(add)
                        .child(div().flex_1())
                        .child(crate::os_ui::cancel_button("dtol-cancel", "Cancel", cx).on_click(cx.listener(close)))
                        .child(div().debug_selector(|| "dtol-save".into()).child(crate::os_ui::primary_button("dtol-save", "Save").on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.save_tolerances(window, cx))))),
                )
                .into_any_element(),
        )
    }
}
