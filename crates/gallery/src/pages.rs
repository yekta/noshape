use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_ui::*;

pub struct Page {
    pub name: &'static str,
    /// Of its picture.
    #[cfg_attr(not(feature = "shots"), expect(dead_code))]
    pub height: f32,
    pub draw: fn() -> Vec<Div>,
}

pub const PAGES: [Page; 9] = [
    Page { name: "Buttons", height: 1060., draw: buttons },
    Page { name: "Fields", height: 900., draw: fields },
    Page { name: "Lists", height: 760., draw: lists },
    Page { name: "Menus", height: 900., draw: menus },
    Page { name: "Panels", height: 940., draw: panels },
    Page { name: "Dialogs", height: 560., draw: dialogs },
    Page { name: "Details", height: 900., draw: details },
    Page { name: "Loading", height: 760., draw: waiting },
    Page { name: "Neighbours", height: 1720., draw: neighbours },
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
    vec![part("Buttons", labelled), part("Icon buttons", icons), part("Tools", tools), part("Buttons a screen draws itself", [screen_buttons()])]
}

/// Buttons whose size and click area are the screen's own; the pointer shows the rest of their states.
fn screen_buttons() -> AnyElement {
    let box_of = |name: &'static str| div().id(name).h(px(t().size.control)).px(px(t().space.md)).flex().items_center();
    let bare = [transparent_black(); 2];
    let icon = |name: &'static str, can, on| icon_tool(div().id(name).h(px(t().size.control)), can, on, bare).child(sample_icon(ink()));
    div()
        .h_flex()
        .items_center()
        .gap(px(t().space.md))
        .child(page_primary(box_of("own-main"), true, None).child("Create"))
        .child(page_primary(box_of("own-off"), false, None).child("Create"))
        .child(pane_push(box_of("own-second"), true).child("Choose…"))
        .child(page_danger(box_of("own-danger"), true).child("Delete"))
        .children([icon("own-icon", true, false), icon("own-icon-on", true, true)])
        .into_any_element()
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
        .map(|(on, s)| toggle(id(if on { "on" } else { "off" }, s), format!("{} {s:?}", if on { "On" } else { "Off" }), on, false, s).into_any_element())
        .into_iter()
        .chain([toggle_mixed(named("mixed"), "Mixed", false, State::Idle).into_any_element()]);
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

/// Every kind of menu: their rows, icons and names stand in the same places.
fn menus() -> Vec<Div> {
    let wide = || menu().w(px(240.));
    let small = || glyph(Glyph::Search, t().size.icon_small, ink()).into_any_element();
    let tick = |on: bool| if on { glyph(Glyph::Check, t().size.icon_small, ink()).into_any_element() } else { div().into_any_element() };
    let command = |name: &'static str, icon: Option<AnyElement>, keys: &str, state| menu_item(id(name, state), icon, name, keys, false, state).into_any_element();
    let right_click = wide().children([
        command("Edit…", Some(small()), "", State::Idle),
        command("Rename", Some(small()), "shift-n", State::Hover),
        command("Add comment", Some(div().into_any_element()), "", State::Idle),
        menu_separator().into_any_element(),
        command("Paste", Some(small()), "ctrl+v", State::Disabled),
        menu_item(id("remove", State::Idle), Some(small()), "Delete…", "delete", true, State::Idle).into_any_element(),
    ]);
    let plain = wide().children([
        command("Zoom to fit", None, "f", State::Idle),
        command("Isolate…", None, "", State::Hover),
        menu_separator().into_any_element(),
        command("Hide", None, "y", State::Idle),
    ]);
    let ticked = wide().children([("Shaded", true), ("Shaded without edges", false), ("Translucent", false)].map(|(name, on)| command(name, Some(tick(on)), "", if on { State::On } else { State::Idle })));
    let tools = wide().children([("Extrude", "shift-e"), ("Revolve", ""), ("Sweep", "")].map(|(name, keys)| command(name, Some(sample_icon(ink())), keys, State::Idle)));
    let choices = || ["Blind", "Up to next", "Up to face", "Through all"].into_iter().enumerate();
    let options = dropdown_list().w(px(240.)).children(choices().map(|(i, name)| dropdown_row(div().id(("end", i)), i == 0).child(name)));
    let opened = div().v_flex().items_start().gap(menu_gap(0.)).child(button("create", "Create", Kind::Primary, State::Idle)).child(wide().children([
        command("Document…", Some(small()), "", State::Idle),
        command("Folder…", Some(small()), "", State::Idle),
        command("Import files…", Some(small()), "", State::Idle),
    ]));
    let field = div().v_flex().gap(menu_gap(0.)).child(dropdown_field(id("end-type", State::On), "Blind", true, false)).child(options);
    let pair = |a: Div, b: Div| div().h_flex().items_start().gap(px(t().space.lg)).child(a.flex_1()).child(b.flex_1());
    vec![
        pair(part("Right-click menu", [right_click.into_any_element()]), part("Without icons", [plain.into_any_element()])),
        pair(part("Menu of tools", [tools.into_any_element()]), part("With a tick", [ticked.into_any_element()])),
        pair(part("Button with its menu", [opened.into_any_element()]), part("Field with its list", [field.into_any_element()])),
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
    let note = note_box(div().bg(paint(t().accent.soft))).child("These settings apply to every part of the studio, and to the parts you add later.");
    let left = div().flex().flex_col().gap(px(t().space.md)).flex_1().child(panel().p(px(t().space.sm)).child(feature_list())).child(dimension()).children(messages()).child(note);
    vec![bar, div().h_flex().items_start().gap(px(t().space.md)).child(left).child(extrude.flex_1())]
}

/// A dialog that lays itself out from the shared parts, as most screens' do, and one in the middle of the window.
fn dialogs() -> Vec<Div> {
    let named = |name: &str| SharedString::from(format!("{}-parts-{name}", t().name));
    let caret = |up| component::Icon::empty().data(if up { ARROW_UP } else { ARROW_DOWN }).size(px(arrow_size())).text_color(paint(t().text.secondary));
    let check = |on: bool, name: &'static str| div().h_flex().gap(check_gap(8.)).child(check_box(on, || glyph(Glyph::Check, t().size.icon_small, check_ink(ink())).into_any_element())).child(name);
    let setting = |name: &'static str, value: Div| div().h_flex().h(px(setting_row(26.))).gap(px(t().space.sm)).child(div().w(px(90.)).flex_none().child(name)).child(value.flex_1());
    let typed = |value: &'static str| setting_box(div().h_flex().px(typed_side(0.))).child(value);
    let number = div()
        .relative()
        .child(typed("1.5 mm").pr(field_arrows_room()))
        .child(field_arrows([true, false].map(|up| field_arrow(div().id(named(if up { "up" } else { "down" })), caret(up)))));
    let header = |name: &'static str, blocked: bool| {
        let nothing = || div().into_any_element();
        form_header()
            .child(div().flex_1().child(name))
            .child(form_accept(named(&format!("{name}-ok")), nothing, blocked))
            .child(form_cancel(named(&format!("{name}-cancel")), nothing))
    };
    let own = form(div().id(named("form")).v_flex().w(length::pane())).child(header("Create variable", false)).child(form_body(named("body")).children([
        setting("Name", typed("width")).into_any_element(),
        setting("Value", number).into_any_element(),
        check(true, "Show in the feature list").into_any_element(),
        check(false, "Hidden").into_any_element(),
    ]));
    let blocked = form(div().id(named("blocked")).v_flex().w(length::pane())).child(header("Variable", true)).child(form_body(named("rest")).child(setting("Name", typed(""))));
    let push = |name: &'static str| div().id(named(name)).h(px(t().size.control)).px(px(t().space.md)).flex().items_center();
    let middle = modal(div().v_flex().w(modal_width(360.)).border(px(t().size.border)))
        .child(modal_header().child(modal_title(false).child("Rename version")).child(div().flex_1()).child(modal_close(div().id(named("close"))).child(glyph(Glyph::Close, t().size.icon_small, paint(t().text.secondary)))))
        .child(modal_body().child(div().v_flex().gap(px(t().space.xs)).child(modal_name().child("Name")).child(field(false, false).child(field_text("V2", false)))))
        .child(modal_footer().child(pane_push(push("not"), true).child("Cancel")).child(page_primary(push("yes"), true, None).child("Rename")));
    vec![div().h_flex().items_start().gap(px(t().space.lg)).child(own).child(blocked), div().h_flex().child(middle)]
}

/// The small parts: words, keys and marks that stand in the lines of a panel, a page or a table.
fn details() -> Vec<Div> {
    let named = |name: &str| SharedString::from(format!("{}-details-{name}", t().name));
    let flow = || div().h_flex().flex_wrap().gap(px(t().space.md));
    let marked = |on: bool, name: &'static str| page_check(div().id(named(name)).h_flex()).child(page_radio(on, div)).child(name);
    let radios = flow().child(marked(true, "Follow the system")).child(marked(false, "Light")).child(marked(false, "Dark"));
    let switch = flow().child(page_switch(div(), true)).child(page_switch(div(), false));
    let sliders = flow().children([(0., false), (0.6, false), (1., false), (0.6, true)].map(|(at, still)| div().group(SLIDER).relative().mx(px(t().space.sm)).w(px(110.)).h(px(slider_height())).children(slider(at, 110., still))));
    let words = flow().child(page_badge(div()).child("In progress")).child(div().h_flex().gap(px(t().space.xs)).child("Parts").child(count(4)));
    let keys = flow().children(["shift-e", "ctrl-m", "f"].map(shortcut)).child(page_key(div().flex().items_center().justify_center(), true, false).child("S")).child(page_key(div().flex().items_center().justify_center(), false, true).child("W"));
    let colours = flow().children([0xd9534f, 0xf0ad4e, 0x5cb85c, 0x4a90d9, 0xffffff, 0x222222].map(|hex| page_swatch(div().size(px(t().size.xs.height)), hex)));
    let tabs = |under: bool| {
        ["Existing", "Import", "Link"].into_iter().enumerate().map(move |(i, name)| {
            let tab = div().id(SharedString::from(format!("{}-details-tab-{under}-{i}", t().name)));
            if under { page_tab(tab, i == 0) } else { pane_tab(tab, i == 0) }.child(name)
        })
    };
    let filled = page_tabs(div().h_flex()).children(tabs(false));
    let underlined = div().h_flex().h(px(t().size.control)).gap(px(t().space.lg)).children(tabs(true));
    let cells = |values: [&'static str; 3]| values.map(|value| div().flex_1().px(px(t().space.sm)).child(value));
    let table = div()
        .v_flex()
        .child(table_names(div().h_flex().h(px(t().size.control)).bg(table_head(gpui_kit::transparent_black()))).font_weight(medium()).children(cells(["Item", "Quantity", "Part number"])))
        .children([["1", "2", "PRT-0001"], ["2", "8", "PRT-0002"], ["3", "1", "ASM-0001"]].into_iter().enumerate().map(|(i, values)| table_row(div().h_flex().h(px(t().size.control)), i == 0).children(cells(values))));
    let tips = flow()
        .items_start()
        .child(tip().child(tip_title(true).child("Extrude")))
        .child(tip().child(tip_title(false).child("Extrude")).child(tip_body().child("Adds depth to a sketch region or a planar face.")));
    let dragged = flow().child(drag_pill(div(), false).child("Sketch 2")).child(drag_pill(div(), true).child("Sketch 2"));
    let warning = page_warning(div().id(named("warning")).border(px(t().size.border)).p(px(t().space.md))).child("This template belongs to another document.");
    let pair = |left: Div, right: Div| div().h_flex().items_start().gap(px(t().space.lg)).child(left.flex_1()).child(right.flex_1());
    vec![
        pair(part("Choices", [radios.into_any_element(), switch.into_any_element(), sliders.into_any_element()]), part("Words and keys", [words.into_any_element(), keys.into_any_element()])),
        pair(part("Tabs", [filled.into_any_element(), underlined.into_any_element()]), part("Colours, a dragged item", [colours.into_any_element(), dragged.into_any_element()])),
        part("Table", [table.into_any_element()]),
        part("Tooltips", [tips.into_any_element()]),
        part("A warning on a page", [warning.into_any_element()]),
    ]
}

const TRIO: [&str; 3] = ["Hovered", "Selected", "Idle"];

/// Three of a kind, the first as under the pointer (`hover` where the component leaves that to the mouse), the second taken.
fn trio(cell: impl Fn(usize, Stateful<Div>) -> Stateful<Div>, hover: Option<Hsla>) -> Vec<Stateful<Div>> {
    let fill = |i: usize| hover.filter(|_| i == 0);
    (0..3).map(|i| cell(i, div().id(("trio", i))).when_some(fill(i), |d, fill| d.bg(fill))).collect()
}

/// Hover shapes never touch: 2 px stay between a hovered item and a selected one, though their hit areas meet.
fn neighbours() -> Vec<Div> {
    const LOOKS: [State; 3] = [State::Hover, State::On, State::Idle];
    let hover = Some(paint(t().state.hover));
    let icon = || sample_icon(ink());
    let list = || div().v_flex().joined().w(px(220.));
    let rows = list().children((0..3).map(|i| row(TRIO[i], 0, LOOKS[i]).child(TRIO[i])));
    let made = list().children(trio(|i, d| list_item(d.h(px(28.)).px(px(12.)).flex().items_center().child(TRIO[i])).when(i == 1, |d| chosen_row(d, paint(t().state.selected))), hover));
    let menu = menu().w(px(220.)).children((0..3).map(|i| menu_item(TRIO[i], None, TRIO[i], "", false, LOOKS[i])));
    let options = dropdown_list().w(px(220.)).children(trio(|i, d| dropdown_row(d, i == 1).child(TRIO[i]), hover));
    let places = div().v_flex().joined().w(px(220.)).children(trio(|i, d| start_nav(d, i == 1, false).px(px(12.)).child(TRIO[i]), hover));
    let tools = line_of((0..3).map(|i| tool_button(TRIO[i], icon(), None, LOOKS[i]).into_any_element()));
    let tabs = form_tabs(trio(|i, d| form_tab(d, i == 1, TRIO[i]), hover)).w(px(300.));
    let choices = segment_track().children(trio(|i, d| segment(d, i == 1).child(TRIO[i]), hover));
    let chips = picks_box("near-chips", Picking::Active, trio(|i, d| pick_chip(d, false, false, false).pr(px(8.)).child(TRIO[i]), hover).into_iter().map(|d| d.into_any_element()).collect());
    let documents = tab_bar().w(px(420.)).children(trio(|i, d| document_tab(d.w(px(120.)).flex().items_center().justify_center(), i == 1).child(TRIO[i]), hover));
    let cards = div().flex().gap(px(12.)).children((0..3).map(|i| start_tile(div().id(("card", i)).w(px(120.)).h(px(72.)).p(px(10.)), true, i == 1, i == 0).child(TRIO[i])));
    let buttons = div().flex().gap(px(24.)).h(px(130.)).child(rail().ml_0().flex_none().children(trio(|i, d| rail_cell(d).when(i == 1, |d| d.bg(paint(t().shell.rail_on))).child(sample_icon(if i == 1 { paint(t().shell.rail_ink) } else { ink() })), hover))).child(strip(div().v_flex()).children(trio(|i, d| strip_cell(d, true, i == 1).child(icon()), hover)));
    vec![
        part("List rows", [rows.into_any_element()]),
        part("Rows of a list made by hand", [made.into_any_element()]),
        part("Menu", [menu.into_any_element()]),
        part("Dropdown", [options.into_any_element()]),
        part("Sidebar of the Documents page", [places.into_any_element()]),
        part("Toolbar", [tools]),
        part("Rail and right strip", [buttons.into_any_element()]),
        part("Tabs of a dialog, choices, picks", [tabs.into_any_element(), choices.into_any_element(), chips.into_any_element()]),
        part("Document tabs", [documents.into_any_element()]),
        part("Cards", [cards.into_any_element()]),
    ]
}

/// Tools as they stand in the toolbar.
fn line_of(tools: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    toolbar_card().children(tools).into_any_element()
}

fn dimension() -> Div {
    let named = |name: &str| SharedString::from(format!("{}-dimension-{name}", t().name));
    let side = |name: &str| div().id(named(name));
    let sign = || div().size(px(t().size.icon_small));
    let row = dimension_row(false, div)
        .child(dimension_field(side("field"), true, false).justify_end().px(field_side(4.)).child("36 mm"))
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
