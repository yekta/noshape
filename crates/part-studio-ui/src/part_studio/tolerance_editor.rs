//! "Edit default tolerances": a Variable Studio's rules, one for each type of size, beside how the panel will list them.

use super::PartStudioView;
use crate::os_menu::OsMenuItem;
use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
use crate::ui::user_text;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::display::FeatureStatus;
use noshape_model::document::{TabContent, TabId};
use noshape_model::tolerance_rules::{Deviation, PRECISIONS, Rule, RuleType, Sizes, ToleranceClass, ToleranceRule, short_number, sorted};
use noshape_units::UnitPrefs;
use std::borrow::Cow;

const KINDS: [&str; 3] = ["Constant", "Precision", "Range"];

struct Field {
    input: Entity<QuantityInput>,
    _changed: Subscription,
}

struct Line {
    /// A Range's row: which sizes it holds for.
    sizes: Option<(Sizes, Field)>,
    /// One value for both ways; the lower one's field waits until it is off.
    symmetrical: bool,
    upper: Field,
    lower: Field,
}

/// The box with a custom class's name and id.
struct ClassBox {
    applied: ToleranceClass,
    open: bool,
    name: Entity<InputState>,
    id: Entity<InputState>,
    _typed: [Subscription; 2],
}

struct Row {
    id: usize,
    kind: RuleType,
    class: Option<ClassBox>,
    folded: bool,
    /// Which of [`KINDS`]; chosen once.
    choice: Option<usize>,
    lines: Vec<Line>,
}

pub struct ToleranceEditor {
    tab: TabId,
    rows: Vec<Row>,
    next: usize,
    had_rules: bool,
    scroll: ScrollHandle,
}

impl Field {
    fn new(label: &'static str, kind: RuleType, value: f64, least: Option<f64>, units: UnitPrefs, window: &mut Window, cx: &mut Context<PartStudioView>) -> Self {
        let spec = QuantitySpec::quantity(kind.dim()).label(label).range(least, None);
        let input = cx.new(|cx| QuantityInput::new(typed(kind, value, &units), spec, units, window, cx));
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

/// A value as a field holds it.
fn typed(kind: RuleType, value: f64, units: &UnitPrefs) -> String {
    let unit = if kind.is_angle() { units.angle.symbol() } else { units.length.symbol() };
    format!("{} {unit}", short_number(value / units.si_factor(kind.dim())))
}

impl Line {
    fn new(kind: RuleType, sizes: Option<Sizes>, d: Deviation, units: UnitPrefs, window: &mut Window, cx: &mut Context<PartStudioView>) -> Self {
        Self {
            sizes: sizes.map(|s| (s, Field::new(s.title(), kind, s.limit(), Some(0.), units, window, cx))),
            symmetrical: d.is_symmetrical(),
            upper: Field::new("Upper tolerance", kind, d.upper, None, units, window, cx),
            lower: Field::new("Lower tolerance", kind, d.lower, None, units, window, cx),
        }
    }

    fn deviation(&self, cx: &App) -> Option<Deviation> {
        let upper = self.upper.value(cx)?;
        if self.symmetrical { Some(Deviation::both(upper.abs())) } else { Some(Deviation { upper, lower: self.lower.value(cx)? }) }
    }

    fn range(&self, cx: &App) -> Option<(Sizes, Deviation)> {
        let (sizes, field) = self.sizes.as_ref()?;
        let limit = field.value(cx)?;
        let sizes = match sizes {
            Sizes::UpTo(_) => Sizes::UpTo(limit),
            Sizes::Over(_) => Sizes::Over(limit),
        };
        Some((sizes, self.deviation(cx)?))
    }

    fn fields(&self) -> impl Iterator<Item = &Field> {
        self.sizes.iter().map(|(_, f)| f).chain([&self.upper]).chain((!self.symmetrical).then_some(&self.lower))
    }
}

/// The values a kind starts with.
fn first_rule(choice: usize) -> Rule {
    match choice {
        0 => Rule::Constant(Deviation::default()),
        1 => Rule::Precision([Deviation::default(); 8]),
        _ => Rule::Range(vec![(Sizes::UpTo(0.), Deviation::default()); 2]),
    }
}

impl ClassBox {
    fn new(row: usize, applied: ToleranceClass, open: bool, window: &mut Window, cx: &mut Context<PartStudioView>) -> Self {
        let mut field = |text: &str| cx.new(|cx| InputState::new(window, cx).default_value(text.to_string()));
        let (name, id) = (field(&applied.name), field(&applied.id));
        let typed = [&name, &id].map(|state| {
            cx.subscribe_in(state, window, move |this, _, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => this.update_class(row, window, cx),
                _ => {}
            })
        });
        Self { applied, open, name, id, _typed: typed }
    }

    /// What is typed, when it differs from what counts.
    fn typed(&self, cx: &App) -> Option<ToleranceClass> {
        let text = |state: &Entity<InputState>| state.read(cx).value().trim().to_string();
        Some(ToleranceClass { name: text(&self.name), id: text(&self.id) }).filter(|typed| *typed != self.applied)
    }

    /// What Update would take.
    fn next(&self, cx: &App) -> Option<ToleranceClass> {
        self.typed(cx).filter(|typed| !typed.name.is_empty() && !typed.id.is_empty())
    }
}

impl Row {
    fn new(id: usize, kind: RuleType, class: Option<ToleranceClass>, window: &mut Window, cx: &mut Context<PartStudioView>) -> Self {
        let class = kind.is_custom().then(|| ClassBox::new(id, class.clone().unwrap_or_default(), class.is_none(), window, cx));
        Self { id, kind, class, folded: false, choice: None, lines: Vec::new() }
    }

    fn show(&mut self, rule: &Rule, units: UnitPrefs, window: &mut Window, cx: &mut Context<PartStudioView>) {
        let kind = self.kind;
        let (choice, values): (usize, Vec<(Option<Sizes>, Deviation)>) = match rule {
            Rule::Constant(d) => (0, vec![(None, *d)]),
            Rule::Precision(rows) => (1, rows.iter().map(|d| (None, *d)).collect()),
            Rule::Range(rows) => (2, rows.iter().map(|(sizes, d)| (Some(*sizes), *d)).collect()),
        };
        self.choice = Some(choice);
        self.lines = values.into_iter().map(|(sizes, d)| Line::new(kind, sizes, d, units, window, cx)).collect();
    }

    fn title(&self) -> Cow<'static, str> {
        self.class.as_ref().map_or(Cow::Borrowed(self.kind.title()), |c| Cow::Owned(c.applied.name.clone()))
    }

    /// The rule as typed; None while a value is missing or wrong.
    fn rule(&self, cx: &App) -> Option<ToleranceRule> {
        let rule = match self.choice? {
            0 => Rule::Constant(self.lines.first()?.deviation(cx)?),
            1 => Rule::Precision(self.lines.iter().map(|l| l.deviation(cx)).collect::<Option<Vec<_>>>()?.try_into().ok()?),
            _ => Rule::Range(self.lines.iter().map(|l| l.range(cx)).collect::<Option<Vec<_>>>().filter(|rows| !rows.is_empty())?),
        };
        Some(ToleranceRule { kind: self.kind, class: self.class.as_ref().map(|c| c.applied.clone()), rule })
    }
}

/// A type's own name in the user's language, a class's as it was typed.
fn title_text(title: Cow<'static, str>) -> AnyElement {
    match title {
        Cow::Borrowed(own) => own.into_any_element(),
        Cow::Owned(name) => user_text(name).into_any_element(),
    }
}

impl ToleranceEditor {
    fn row(&mut self, id: usize) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.id == id)
    }

    /// The rules to save; None while one isn't complete or there is nothing to save.
    fn rules(&self, cx: &App) -> Option<Vec<ToleranceRule>> {
        let rules = self.rows.iter().map(|r| r.rule(cx)).collect::<Option<Vec<_>>>()?;
        (self.had_rules || !rules.is_empty()).then(|| sorted(rules))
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
            .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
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
            let mut row = Row::new(id, rule.kind, rule.class.clone(), window, cx);
            row.show(&rule.rule, units, window, cx);
            rows.push(row);
        }
        self.close_default_tolerances_picker(cx);
        self.ui.insp.editor = Some(ToleranceEditor { tab, next: rows.len(), had_rules: !rows.is_empty(), scroll: ScrollHandle::new(), rows });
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
        if let Some(class) = &row.class {
            class.name.update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        }
        if let Some(e) = &mut self.ui.insp.editor {
            e.next += 1;
            let at = e.rows.partition_point(|r| r.kind <= kind);
            e.rows.insert(at, row);
            e.scroll.scroll_to_item(at);
        }
        cx.notify();
    }

    /// Gives a new type its rule; it keeps it until the type is taken out.
    pub(super) fn choose_rule(&mut self, id: usize, choice: usize, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(row) = self.ui.insp.editor.as_mut().and_then(|e| e.row(id)).filter(|r| r.choice.is_none()) else { return };
        row.show(&first_rule(choice), units, window, cx);
        if let Some(e) = &self.ui.insp.editor {
            e.rows.iter().position(|r| r.id == id).into_iter().for_each(|at| e.scroll.scroll_to_item(at));
        }
        cx.notify();
    }

    pub(super) fn add_range(&mut self, id: usize, sizes: Sizes, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(row) = self.ui.insp.editor.as_mut().and_then(|e| e.row(id)) else { return };
        let line = Line::new(row.kind, Some(sizes), Deviation::default(), units, window, cx);
        row.lines.push(line);
        cx.notify();
    }

    fn toggle_symmetrical(&mut self, id: usize, line: usize, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(row) = self.ui.insp.editor.as_mut().and_then(|e| e.row(id)) else { return };
        let kind = row.kind;
        let Some(l) = row.lines.get_mut(line) else { return };
        l.symmetrical = !l.symmetrical;
        let (now, upper, lower) = (l.symmetrical, l.upper.input.clone(), l.lower.input.clone());
        upper.update(cx, |f, cx| f.commit_now(window, cx));
        let Some(value) = upper.read(cx).value().map(f64::abs) else { return cx.notify() };
        let (field, value) = if now { (upper, value) } else { (lower, -value) };
        field.update(cx, |f, cx| f.set_text(typed(kind, value, &units), window, cx));
        cx.notify();
    }

    fn update_class(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(class) = self.ui.insp.editor.as_mut().and_then(|e| e.row(id)).and_then(|r| r.class.as_mut()) else { return };
        let Some(next) = class.next(cx) else { return };
        class.applied = next;
        class.open = false;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn reset_class(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(class) = self.ui.insp.editor.as_mut().and_then(|e| e.row(id)).and_then(|r| r.class.as_ref()) else { return };
        for (state, text) in [(&class.name, &class.applied.name), (&class.id, &class.applied.id)] {
            state.update(cx, |s, cx| s.set_value(text.clone(), window, cx));
        }
        cx.notify();
    }

    fn save_tolerances(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &self.ui.insp.editor else { return };
        // The text of a field that still has the keyboard counts too.
        let fields: Vec<_> = editor.rows.iter().flat_map(|r| &r.lines).flat_map(Line::fields).map(|f| f.input.clone()).collect();
        for field in fields {
            field.update(cx, |f, cx| f.commit_now(window, cx));
        }
        let Some(editor) = &self.ui.insp.editor else { return };
        let tab = editor.tab;
        let Some(rules) = editor.rules(cx) else { return cx.notify() };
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

    /// A small button of the editor with an icon.
    fn row_button(&self, name: String, icon: &'static str, tip: &'static str, cx: &App) -> Stateful<Div> {
        let button = div().id(SharedString::from(name.clone())).debug_selector(move || name).size(noshape_ui::sm(24.)).flex_none().flex().items_center().justify_center().cursor_pointer();
        button.map(noshape_ui::quiet_icon).child(crate::assets::icon(icon, 16., cx)).tooltip(crate::ui::tooltip(tip))
    }

    fn render_class_box(&self, id: usize, class: &ClassBox, cx: &mut Context<Self>) -> Div {
        let field = |name: &'static str, state: &Entity<InputState>| {
            let input = Input::new(state).appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::typed_side(3.));
            noshape_ui::form_field(Some(name.into_any_element()), None, noshape_ui::param_value(div().w_full()).child(crate::os_ui::input_h(input, 25.)), Vec::new())
        };
        let hint = "The value of the 'schemaClass' in the map passed to setDimensionedEntities in a custom feature";
        let small = |name: String, label: &'static str, off: bool| {
            let button = noshape_ui::outlined_word_off(Button::new(SharedString::from(name)).label(label), off);
            crate::ui_script::mark(button, || format!("button:{label}"))
        };
        let reset = small(format!("dtol-class-reset-{id}"), "Reset", class.typed(cx).is_none());
        let update = small(format!("dtol-class-update-{id}"), "Update", class.next(cx).is_none());
        v_flex()
            .debug_selector(move || format!("dtol-class-{id}"))
            .w_full()
            .gap(noshape_ui::between(8.))
            .child(field("Display name", &class.name))
            .child(field("Custom Feature Class ID", &class.id))
            .child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(hint))
            .child(
                h_flex()
                    .justify_end()
                    .gap(noshape_ui::between(8.))
                    .child(div().debug_selector(move || format!("dtol-class-reset-{id}")).child(reset.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.reset_class(id, window, cx)))))
                    .child(div().debug_selector(move || format!("dtol-class-update-{id}")).child(update.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.update_class(id, window, cx))))),
            )
    }

    fn render_rule_row(&self, row: &Row, units: &UnitPrefs, cx: &mut Context<Self>) -> AnyElement {
        let id = row.id;
        let text = |d: Div| d.text_size(noshape_ui::text_step(13.33));
        let x_cell = |name: String, size: Pixels| div().id(SharedString::from(name.clone())).debug_selector(move || name).size(size).flex_none().flex().items_center().justify_center().cursor_pointer().text_color(noshape_ui::role::text_secondary());
        let open = !row.folded;
        let own_arrow = crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 10., noshape_ui::role::text_secondary());
        let fold = h_flex()
            .id(SharedString::from(format!("dtol-fold-{id}")))
            .debug_selector(move || format!("dtol-fold-{id}"))
            .flex_1()
            .min_w_0()
            .h(noshape_ui::sm(24.))
            .pl(noshape_ui::text_inset())
            .gap(noshape_ui::between(4.))
            .map(|d| noshape_ui::fold_title(d, noshape_ui::text_inset()))
            .cursor_pointer()
            .child(crate::ui::fold_arrow(open, own_arrow))
            .child(text(div()).min_w_0().truncate().font_weight(noshape_ui::semibold()).child(title_text(row.title())))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(row) = this.ui.insp.editor.as_mut().and_then(|e| e.row(id)) {
                    row.folded = !row.folded;
                }
                cx.notify();
            }));
        let pencil = row.class.is_some().then(|| {
            self.row_button(format!("dtol-class-edit-{id}"), "edit-pencil", "Edit", cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(row) = this.ui.insp.editor.as_mut().and_then(|e| e.row(id)) {
                    row.folded = false;
                    row.class.iter_mut().for_each(|c| c.open = !c.open);
                }
                cx.notify();
            }))
        });
        let head = h_flex().joined().w_full().gap(noshape_ui::between(4.)).child(fold).children(pencil).child(noshape_ui::take_out(x_cell(format!("dtol-remove-{id}"), noshape_ui::sm(24.)), px(0.)).tooltip(crate::ui::tooltip("Remove tolerance type")).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            if let Some(e) = &mut this.ui.insp.editor {
                e.rows.retain(|r| r.id != id);
            }
            cx.notify();
        })));
        let frame = v_flex().debug_selector(move || format!("dtol-rule-{id}")).w_full().gap(noshape_ui::between(8.)).child(head);
        if row.folded {
            return frame.into_any_element();
        }
        let badge = |words: String| {
            let look = div().px(noshape_ui::spaced(6.)).py(noshape_ui::spaced(2.)).rounded(px(noshape_ui::t().radius.control)).text_size(noshape_ui::text_step(12.)).bg(noshape_ui::paint(noshape_ui::t().surface.control));
            noshape_ui::badge(look).child(user_text(words))
        };
        let unit = if row.kind.is_angle() { units.angle.name() } else { units.length.name() };
        let badges = h_flex()
            .flex_wrap()
            .gap(noshape_ui::between(4.))
            .child(badge(crate::i18n::template("Rule: __RuleType__", &[("RuleType", row.choice.map_or("Unset", |c| KINDS[c]))])))
            .child(badge(crate::i18n::template("Unit: __Unit__", &[("Unit", unit)])));
        let class = row.class.as_ref().filter(|c| c.open).map(|c| self.render_class_box(id, c, cx));
        let cell = |d: Div| d.w(noshape_ui::length::field_sm()).flex_none();
        let lower = |l: &Line| {
            if !l.symmetrical {
                return l.lower.input.clone().into_any_element();
            }
            let same = l.upper.value(cx).map(|v| typed(row.kind, v.abs(), units)).unwrap_or_default();
            let side = noshape_ui::field_side(3.);
            h_flex().w_full().h(noshape_ui::md(26.)).px(side).opacity(noshape_ui::t().opacity.disabled).map(noshape_ui::input_box).text_size(noshape_ui::text_step(13.33)).child(div().flex_1().min_w_0().truncate().when(!noshape_ui::floating(), |d| d.text_right()).child(user_text(same))).into_any_element()
        };
        let toggle = |i: usize, l: &Line| {
            let on = l.symmetrical;
            let name = format!("dtol-both-{id}-{i}");
            let button = div().id(SharedString::from(name.clone())).debug_selector(move || name).size(noshape_ui::md(26.)).flex_none().flex().items_center().justify_center().rounded(px(noshape_ui::t().radius.control)).cursor_pointer();
            noshape_ui::pane_toggle(button.when(on, |d| d.bg(noshape_ui::role::state_selected())), on)
                .child(text(div()).child(if on { "±" } else { "+/-" }))
                .tooltip(crate::ui::tooltip(if on { "Change to asymmetrical" } else { "Change to symmetrical" }))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.toggle_symmetrical(id, i, window, cx)))
        };
        let line = || h_flex().joined().w_full().gap(noshape_ui::between(8.));
        let spare = || div().size(noshape_ui::sm(24.)).flex_none();
        let table_head = |last: bool| {
            let name = |t: &'static str| cell(div()).child(div().ml(noshape_ui::text_inset()).child(t));
            let head = line().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary());
            head.child(div().flex_1()).child(name("Upper")).child(name("Lower")).when(last, |d| d.child(spare())).into_any_element()
        };
        let values: Vec<AnyElement> = match row.choice {
            None => {
                let title = match row.title() {
                    Cow::Borrowed(own) => crate::i18n::tr(own),
                    Cow::Owned(name) => name,
                };
                let note = crate::i18n::tr("Select a rule for __toleranceCategory__").replace("__toleranceCategory__", &title);
                let note = text(div()).debug_selector(move || format!("dtol-note-{id}")).ml(noshape_ui::text_inset()).text_color(noshape_ui::role::text_secondary()).child(user_text(note));
                let buttons = KINDS.iter().enumerate().map(|(i, name)| {
                    let button = crate::os_ui::secondary_button(SharedString::from(format!("dtol-kind-{id}-{i}")), *name, cx).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.choose_rule(id, i, window, cx)));
                    div().debug_selector(move || format!("dtol-kind-{id}-{i}")).child(button)
                });
                vec![note.into_any_element(), h_flex().flex_wrap().gap(noshape_ui::between(8.)).children(buttons).into_any_element()]
            }
            Some(0) => {
                let named = |name: &'static str, field: AnyElement| noshape_ui::form_field(Some(name.into_any_element()), None, field, Vec::new()).flex_1().min_w_0();
                let rows = row.lines.iter().enumerate();
                rows.map(|(i, l)| line().items_end().child(named("Upper tolerance", l.upper.input.clone().into_any_element())).child(toggle(i, l)).child(named("Lower tolerance", lower(l))).into_any_element()).collect()
            }
            Some(1) => {
                let rows = PRECISIONS.iter().zip(&row.lines).enumerate().map(|(i, (name, l))| {
                    let name = noshape_ui::name_beside(text(div()).flex_1(), noshape_ui::between(8.)).min_w_0().truncate().ml(noshape_ui::text_inset()).child(*name);
                    line().child(name).child(toggle(i, l)).child(cell(div()).child(l.upper.input.clone())).child(cell(div()).child(lower(l))).into_any_element()
                });
                std::iter::once(table_head(false)).chain(rows).collect()
            }
            Some(_) => {
                let single = row.lines.len() < 2;
                let rows = row.lines.iter().enumerate().map(|(i, l)| {
                    let remove = x_cell(format!("dtol-range-{id}-{i}"), noshape_ui::md(24.)).w(noshape_ui::sm(24.)).map(noshape_ui::quiet_box).map(|d| if noshape_ui::floating() { d.child(crate::ui::glyph("ui-clear", 8., noshape_ui::role::icon_faint())) } else { d.child("×") }).tooltip(crate::ui::tooltip("Remove")).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(row) = this.ui.insp.editor.as_mut().and_then(|e| e.row(id)).filter(|r| i < r.lines.len()) {
                            row.lines.remove(i);
                        }
                        cx.notify();
                    }));
                    let sizes = l.sizes.as_ref().map(|(sizes, field)| {
                        let name = noshape_ui::name_beside(text(div()).flex_1(), noshape_ui::between(8.)).min_w_0().truncate().ml(noshape_ui::text_inset()).child(sizes.title());
                        h_flex().flex_1().min_w_0().gap(noshape_ui::between(8.)).child(name).child(cell(div()).child(field.input.clone()))
                    });
                    let end = if single { spare().into_any_element() } else { remove.into_any_element() };
                    line().children(sizes).child(toggle(i, l)).child(cell(div()).child(l.upper.input.clone())).child(cell(div()).child(lower(l))).child(end).into_any_element()
                });
                let view = cx.entity();
                let add = Button::new(SharedString::from(format!("dtol-add-range-{id}"))).label("Add range").dropdown_caret(true).map(noshape_ui::outlined_pick);
                let add = crate::os_ui::choice_button(add, move |m, _, _| {
                    [Sizes::UpTo(0.), Sizes::Over(0.)].into_iter().fold(m, |m, sizes| {
                        let view = view.clone();
                        m.item(OsMenuItem::new(sizes.title()).on_click(move |_, window, cx| view.update(cx, |this, cx| this.add_range(id, sizes, window, cx))))
                    })
                });
                let add = crate::ui_script::mark(div().debug_selector(move || format!("dtol-add-range-{id}")).child(add), || "button:Add range".into());
                let add = h_flex().child(add).into_any_element();
                std::iter::once(table_head(true)).chain(rows).chain([add]).collect()
            }
        };
        frame.child(badges).children(class).children(values).into_any_element()
    }

    /// The complete rules as the panel will list them.
    fn render_rules_preview(&self, editor: &ToleranceEditor, cx: &App) -> Div {
        let units = self.doc.read(cx).session.doc.settings.units;
        let rules = editor.rows.iter().filter_map(|r| r.rule(cx));
        v_flex().gap(noshape_ui::between(12.)).text_size(noshape_ui::text_step(13.33)).children(rules.map(|r| {
            v_flex().gap(noshape_ui::between(4.)).child(div().font_weight(noshape_ui::semibold()).truncate().child(title_text(r.title()))).children(r.rule.rows(r.kind, &units).into_iter().map(|(size, value)| {
                h_flex().gap(noshape_ui::between(8.)).when(!size.is_empty(), |d| d.child(div().flex_1().min_w_0().truncate().child(size))).child(div().flex_none().child(value))
            }))
        }))
    }

    pub(super) fn render_tolerance_editor(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let editor = self.ui.insp.editor.as_ref()?;
        let view = cx.entity();
        let side = noshape_ui::side_room(10.);
        let units = self.doc.read(cx).session.doc.settings.units;
        let incomplete = editor.rules(cx).is_none();
        let rows: Vec<AnyElement> = editor.rows.iter().map(|r| self.render_rule_row(r, &units, cx)).collect();
        let taken: Vec<RuleType> = editor.rows.iter().map(|r| r.kind).collect();
        let empty = editor.rows.is_empty().then(|| div().debug_selector(|| "dtol-empty".into()).ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("No tolerances here yet. Add a tolerance type to begin."));
        let add = crate::os_ui::choice_button(Button::new("dtol-add").label("Add tolerance type").dropdown_caret(true).map(noshape_ui::outlined_pick), move |mut m, window, cx| {
            let item = |label: &'static str, kind: RuleType| {
                let view = view.clone();
                OsMenuItem::new(label).on_click(move |_, window, cx| view.update(cx, |this, cx| this.add_tolerance_type(kind, window, cx)))
            };
            for kind in RuleType::NAMED {
                m = m.item(item(kind.title(), kind).disabled(taken.contains(&kind)));
            }
            m.submenu("Custom class", window, cx, |m, _, _| m.item(item("With linear tolerance unit", RuleType::CustomLinear)).item(item("With angular tolerance unit", RuleType::CustomAngular)))
        });
        let line = noshape_ui::rule(noshape_ui::role::border_subtle());
        let last = rows.len().saturating_sub(1);
        let rules = v_flex()
            .id("dtol-rules")
            .debug_selector(|| "dtol-rules".into())
            .w(noshape_ui::length::panel_wide())
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&editor.scroll)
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
            .py(px(side))
            .px(px(side) + noshape_ui::text_inset())
            .gap(noshape_ui::between(12.))
            .border_l_1()
            .border_color(line)
            .child(
                div()
                    .debug_selector(|| "dtol-preview-name".into())
                    .when(noshape_ui::floating(), |d| d.h(noshape_ui::sm(24.)).flex_none().flex().items_center())
                    .text_size(noshape_ui::text_step(12.))
                    .text_color(noshape_ui::role::text_secondary())
                    .child("Preview"),
            )
            .child(self.render_rules_preview(editor, cx));
        let close = |this: &mut Self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
            this.close_tolerance_editor(window, cx);
        };
        // Beside a wide panel the graphics area is narrower than the editor: it keeps its width and stands over both.
        let (edge, top) = if noshape_ui::floating() { (px(noshape_ui::t().shell.gap), px(0.)) } else { (noshape_ui::spaced(8.), noshape_ui::spaced(4.)) };
        let tall = self.viewport.read(cx).view_bounds().size.height - top;
        let frame = v_flex().id("dtol-editor").debug_selector(|| "dtol-editor".into()).occlude().w(noshape_ui::length::panel_wide() + noshape_ui::length::popup()).max_w(window.viewport_size().width - 2. * edge).when(tall > px(0.), |d| d.max_h(tall)).text_color(noshape_ui::role::text_primary());
        let frame = if noshape_ui::floating() {
            frame.h(noshape_ui::form_height(500.)).bg(noshape_ui::form_fill()).map(noshape_ui::form_edge)
        } else {
            frame.shares_rows().h(noshape_ui::text_line(560.)).bg(noshape_ui::role::surface_panel()).shadow(noshape_ui::menu_shadow())
        };
        let editor = frame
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
                    .child(crate::ui_script::mark(div().child(add), || "button:Add tolerance type".into()))
                    .child(div().flex_1())
                    .child(crate::os_ui::cancel_button("dtol-cancel", "Cancel", cx).on_click(cx.listener(close)))
                    .child(div().debug_selector(|| "dtol-save".into()).child(crate::os_ui::dimmed(crate::os_ui::primary_button("dtol-save", "Save"), incomplete).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.save_tolerances(window, cx))))),
            );
        let placed = deferred(anchored().anchor(Anchor::TopRight).snap_to_window_with_margin(edge).child(noshape_ui::form_outline(editor))).with_priority(0);
        Some(div().absolute().top(top).right(edge).size_0().child(placed).into_any_element())
    }
}
