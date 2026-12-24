use gpui_kit::component::StyledExt as _;
use gpui_kit::*;
use noshape_ui::*;

pub struct Page {
    pub name: &'static str,
    /// Of its picture.
    #[cfg_attr(not(feature = "shots"), expect(dead_code))]
    pub height: f32,
    pub draw: fn() -> Vec<Div>,
}

pub const PAGES: [Page; 5] = [
    Page { name: "Buttons", height: 880., draw: buttons },
    Page { name: "Fields", height: 900., draw: fields },
    Page { name: "Lists", height: 760., draw: lists },
    Page { name: "Panels", height: 860., draw: panels },
    Page { name: "Empty and loading", height: 760., draw: waiting },
];

const STATES: [(&str, State); 5] = [("Idle", State::Idle), ("Hover", State::Hover), ("Pressed", State::Pressed), ("On", State::On), ("Disabled", State::Disabled)];

/// A named group of examples on a panel.
fn part(name: &'static str, examples: impl IntoIterator<Item = AnyElement>) -> Div {
    let title = div().text_size(px(t().font.size.label)).font_weight(medium()).text_color(paint(t().text.faint)).child(name);
    div().v_flex().gap(px(t().space.sm)).child(title).child(panel().p(px(t().space.lg)).gap(px(t().space.md)).children(examples))
}

/// One look in each state.
fn states(name: &'static str, draw: impl Fn(State) -> AnyElement) -> AnyElement {
    let label = |text: &'static str| div().text_size(px(t().font.size.caption)).text_color(paint(t().text.faint)).child(text);
    div()
        .h_flex()
        .gap(px(t().space.md))
        .child(div().w(px(t().size.control * 2.5)).flex_none().child(name))
        .children(STATES.map(|(state_name, state)| div().v_flex().flex_1().gap(px(t().space.xxs)).child(label(state_name)).child(div().flex().child(draw(state)))))
        .into_any_element()
}

fn id(name: &str, state: State) -> SharedString {
    format!("{}-{name}-{state:?}", t().name).into()
}

fn sample_icon(color: Hsla) -> AnyElement {
    glyph(Glyph::Search, t().size.icon, color).into_any_element()
}

fn ink() -> Hsla {
    paint(t().icon.primary)
}

fn buttons() -> Vec<Div> {
    let kinds = [("Primary", Kind::Primary), ("Secondary", Kind::Secondary), ("Cancel", Kind::Cancel), ("Ghost", Kind::Ghost), ("Danger", Kind::Danger)];
    let labelled = kinds.map(|(name, kind)| states(name, move |s| button(id(name, s), "Create", kind, s).into_any_element()));
    let icons = [
        states("OK", |s| icon_button(id("ok", s), glyph(Glyph::Check, t().size.icon_small, paint(t().action.text)), Kind::Primary, s).into_any_element()),
        states("Cancel", |s| icon_button(id("cancel", s), glyph(Glyph::Close, t().size.icon_small, ink()), Kind::Secondary, s).into_any_element()),
        states("Rail", |s| rail_button(id("rail", s), sample_icon(ink()), s == State::Idle, s).into_any_element()),
    ];
    let tools = [
        states("Tool", |s| tool_button(id("tool", s), sample_icon(ink()), None, s).into_any_element()),
        states("Named tool", |s| tool_button(id("named", s), sample_icon(ink()), Some("Sketch".into()), s).into_any_element()),
        states("Split tool", |s| tool_group(id("group", s), split_tool_button(id("split", s), sample_icon(ink()), s), tool_caret(id("caret", s), glyph(Glyph::ChevronDown, t().font.size.label, paint(t().text.secondary)), s)).into_any_element()),
    ];
    vec![part("Buttons", labelled), part("Icon buttons", icons), part("Tools", tools)]
}

fn fields() -> Vec<Div> {
    let close = || glyph(Glyph::Close, t().size.icon_small, paint(t().text.selected));
    let named = |name: &str| SharedString::from(format!("{}-{name}", t().name));
    let chips = |n: usize| (0..n).map(|i| chip(named(&format!("chip-{i}")), ["Face of Sketch 2", "Edge of Extrude 1", "Face of Fillet 1"][i], close()).into_any_element()).collect();
    let text = [
        labelled("Name", field(false, false).child(field_text("Filter by name or type", true))),
        labelled("Depth", field(false, false).child(field_text("12 mm", false))),
        labelled("Depth, with the keyboard", field(true, false).child(field_text("12 mm", false))),
        labelled("Depth, not a length", field(false, true).child(field_text("12 kg", false))),
    ];
    let picks = [
        labelled("Faces and sketch regions", selection_field(named("none"), "Pick faces or sketch regions", false, false, vec![])),
        labelled("Active", selection_field(named("one"), "", true, false, chips(1))),
        labelled("Several", selection_field(named("many"), "", true, false, chips(3))),
        labelled("Missing", selection_field(named("missing"), "Pick a face", false, true, vec![])),
        labelled("End type", dropdown_field(named("end"), "Blind", false, false)),
        labelled("End type, open", dropdown_field(named("end-open"), "Up to next", true, false)),
    ];
    let taken = |name: &str, options: &[&'static str], i| segmented(named(name), options.iter().map(|o| SharedString::from(*o)).collect::<Vec<_>>(), i, |_, _, _| {});
    let choices = [taken("body", &["Solid", "Surface", "Thin"], 0).into_any_element(), taken("result", &["New", "Add", "Remove", "Intersect"], 1).into_any_element()];
    let toggles = [(false, State::Idle), (true, State::Idle), (false, State::Hover), (true, State::Hover), (false, State::Disabled), (true, State::Disabled)]
        .map(|(on, s)| toggle(id(if on { "on" } else { "off" }, s), format!("{} {s:?}", if on { "On" } else { "Off" }), on, false, s).into_any_element());
    vec![
        div().h_flex().items_start().gap(px(t().space.lg)).child(part("Fields", text.map(IntoElement::into_any_element)).flex_1()).child(part("Selections and lists", picks.map(IntoElement::into_any_element)).flex_1()),
        div().h_flex().items_start().gap(px(t().space.lg)).child(part("Choices", choices).flex_1()).child(part("Settings", toggles).flex_1()),
    ]
}

fn feature(name: &'static str, depth: usize, state: State) -> AnyElement {
    let color = match state {
        State::On => paint(t().text.selected),
        State::Disabled => paint(t().icon.secondary),
        _ => ink(),
    };
    row(id(name, state), depth, state).child(sample_icon(color)).child(div().truncate().child(name)).into_any_element()
}

fn feature_list() -> Div {
    div().v_flex().children([
        section_header(id("features", State::Idle), "Features", Some(12), None, vec![]).into_any_element(),
        section_header(id("default", State::Idle), "Default geometry", None, Some(true), vec![]).into_any_element(),
        feature("Origin", 1, State::Idle),
        feature("Top", 1, State::Idle),
        feature("Sketch 1, hidden", 0, State::Disabled),
        feature("Extrude 1", 0, State::Idle),
        feature("Fillet 1, hovered", 0, State::Hover),
        feature("Extrude 2, edited", 0, State::On),
        divider().my(px(t().space.xs)).into_any_element(),
        section_header(id("parts", State::Idle), "Parts", Some(1), Some(false), vec![]).into_any_element(),
    ])
}

fn lists() -> Vec<Div> {
    let item = |name: &'static str, keys: &str, danger: bool, state: State| menu_item(id(name, state), Some(glyph(Glyph::Search, t().size.icon_small, ink()).into_any_element()), name, keys, danger, state).into_any_element();
    let menu = menu().children([
        item("Edit…", "", false, State::Idle),
        item("Rename", "shift-n", false, State::Hover),
        item("Suppress", "", false, State::Idle),
        item("Paste", "ctrl+v", false, State::Disabled),
        menu_separator().into_any_element(),
        item("Delete…", "delete", true, State::Idle),
    ]);
    let tips = div().v_flex().items_start().gap(px(t().space.md)).child(tooltip("Extrude", "shift-e", None)).child(tooltip(
        "Extrude",
        "shift-e",
        Some("Add depth to a sketch region, face or curve, as a new part or on the parts it meets.".into()),
    ));
    vec![
        part("List", [feature_list().into_any_element()]),
        div().h_flex().items_start().gap(px(t().space.lg)).child(menu.flex_1()).child(div().flex_1().child(tips)),
    ]
}

fn waiting() -> Vec<Div> {
    let look = &t().progress;
    let sizes = div().h_flex().items_center().gap(px(t().space.xl)).child(spinner(look.small)).child(view_spinner()).child(loading("Loading studio data…"));
    let bars = div().h_flex().gap(px(t().space.xl)).children([0., 0.35, 1.].map(progress_bar));
    let art = glyph(Glyph::Search, t().empty.art_size, paint(t().empty.art_ink));
    vec![
        part("Loading", [sizes.into_any_element(), bars.into_any_element()]),
        part("Empty", [empty_page(art, "No documents with this label.").py(px(t().space.xl)).into_any_element(), empty_line(div()).child("No tables available.").into_any_element()]),
    ]
}

fn panels() -> Vec<Div> {
    let tool = |name: &'static str| tool_button(id(name, State::Idle), sample_icon(ink()), None, State::Idle).into_any_element();
    let bar = toolbar().children([
        tool("undo"),
        tool("redo"),
        toolbar_separator().into_any_element(),
        tool_button(id("sketch", State::Idle), sample_icon(ink()), Some("Sketch".into()), State::On).into_any_element(),
        toolbar_separator().into_any_element(),
        tool("extrude"),
        tool("revolve"),
        tool("sweep"),
    ]);
    let close = glyph(Glyph::Close, t().size.icon_small, paint(t().text.selected));
    let named = |name: &str| SharedString::from(format!("{}-dialog-{name}", t().name));
    let choice = |name: &str, options: [&'static str; 3], i| segmented(named(name), options.map(SharedString::from), i, |_, _, _| {});
    let extrude = dialog(dialog_header(&named("extrude"), sample_icon(ink()), "Extrude 2", true)).children([
        choice("body", ["Solid", "Surface", "Thin"], 0).into_any_element(),
        choice("result", ["New", "Add", "Remove"], 1).into_any_element(),
        labelled("Faces and sketch regions", selection_field(named("faces"), "", true, false, vec![chip(named("face"), "Face of Sketch 2", close).into_any_element()])).into_any_element(),
        labelled("End type", dropdown_field(named("end"), "Blind", false, false)).into_any_element(),
        labelled("Depth", field(false, false).child(field_text("12 mm", false))).into_any_element(),
        toggle(named("draft"), "Draft", false, false, State::Idle).into_any_element(),
        toggle(named("merge"), "Merge with all", true, true, State::Idle).into_any_element(),
    ]);
    let left = div().flex().flex_col().gap(px(t().space.md)).flex_1().child(panel().p(px(t().space.sm)).child(feature_list())).child(dimension()).children(messages());
    vec![bar, div().h_flex().items_start().gap(px(t().space.md)).child(left).child(extrude.flex_1())]
}

fn dimension() -> Div {
    let named = |name: &str| SharedString::from(format!("{}-dimension-{name}", t().name));
    let side = |name: &str| div().id(named(name));
    let sign = || div().size(px(t().size.icon_small));
    let row = dimension_row(false, div)
        .child(dimension_field(side("field"), true, false).justify_end().px(px(t().space.sm)).child("36 mm"))
        .child(dimension_tool(side("tolerance"), true).child(sample_icon(ink())))
        .child(div().flex_1())
        .child(dimension_accept(side("ok"), false, sign()))
        .child(dimension_cancel(side("cancel"), sign()));
    dimension_box(div(), false).child(dimension_grip(side("grip"))).child(row)
}

fn messages() -> [Div; 2] {
    let look = &t().notice;
    let card = |tone, icon, text: &'static str| notice(div().h_flex().gap(px(t().space.sm)).px(px(t().space.md)).py(px(t().space.xs)), tone).child(sample_icon(paint(icon))).child(text);
    [card(&look.info, t().icon.accent, "Extrude 2 was updated."), card(&look.danger, t().icon.danger, "Select at least one face or sketch region.")]
}
