use crate::{StripPlace, choice_value, floating, form_tab, form_tabs, help_foot, input_box, medium, paint, t, text_inset};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::component::button::Button;
use gpui_kit::{AnyElement, Div, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Point, Stateful, Styled, div, px};
use noshape_theme::{MeasureLook, NumberFace, TabStyle};

fn m() -> &'static MeasureLook {
    &t().measure
}

/// The Measure panel's width.
pub fn measure_width() -> Pixels {
    px(m().width)
}

/// The Measure panel's width with its margin at the right of the graphics area.
pub fn measure_taken() -> Pixels {
    px(m().width + m().right)
}

/// A Measure panel at the bottom right of the graphics area, over the bar there. In the new look it never ends over the
/// `strip` at the area's right: it covers all of it or stands clear of it. `moved` is how far its title was dragged.
/// Nothing shows through it (live, part-studio/190), unlike a feature's dialog.
pub fn measure_low(panel: Stateful<Div>, strip: StripPlace, moved: Point<Pixels>) -> AnyElement {
    let panel = panel.bg(crate::role::surface_panel());
    let room = div().absolute().top_0().right(px(m().right)).bottom(px(m().bottom)).w(measure_width());
    if !floating() {
        return room.flex().flex_col().justify_end().child(panel.max_h_full()).into_any_element();
    }
    room.child(crate::standing::standing(panel, strip, moved.y)).into_any_element()
}

/// Room at a row's side, `own` where the rows aren't aligned with each other.
pub fn measure_side(own: f32) -> Pixels {
    px(if m().side > 0. { m().side } else { own })
}

/// Where a name or a note starts, [`text_inset`] further in than the fields; `own` in Classic.
pub fn measure_text_side(own: f32) -> Pixels {
    if floating() { measure_side(own) + text_inset() } else { measure_side(own) }
}

/// Around a setting that is on or off, `own` high in Classic where it isn't as high as its check box.
pub fn measure_toggle(row: Div, own: Option<f32>) -> Div {
    let row = row.px(px(m().side));
    if floating() { row } else { row.when_some(own, |d, own| d.h(px(own))) }
}

/// The settings with a list, name and list beside each other: the lists start under each other, after the longest name.
pub fn measure_settings(settings: Vec<(&'static str, AnyElement)>) -> Div {
    let gap = px(t().space.xs);
    let name = |name| measure_name(div()).child(name);
    if !floating() {
        let row = |(label, list)| {
            div().flex().items_center().h(px(26.)).px(px(5.)).gap(px(4.)).child(name(label)).child(div().flex_1().mt(px(2.)).child(list))
        };
        return div().flex().flex_col().children(settings.into_iter().map(row));
    }
    let row = || div().flex().items_center().h(px(m().row));
    let (names, lists): (Vec<_>, Vec<_>) = settings.into_iter().unzip();
    div()
        .flex()
        .px(measure_side(0.))
        .gap(px(t().space.sm))
        .child(div().flex().flex_col().flex_none().gap(gap).pl(text_inset()).children(names.into_iter().map(|label| row().child(name(label)))))
        .child(div().flex().flex_col().flex_1().min_w_0().gap(gap).children(lists.into_iter().map(|list| row().child(div().flex_1().min_w_0().child(list)))))
}

/// A result: its name and its value, `picked` once the value is clicked to be copied. One of an axis (`below`) stands
/// under its measurement.
pub fn measure_row(below: bool, picked: bool) -> Div {
    let further = if below { crate::room(16.) } else { px(0.) };
    let row = measure_name(div().flex().items_center()).min_h(measure_tall(26.)).gap(crate::spaced(4.)).when(picked, |d| d.bg(paint(m().picked_row)));
    if !floating() {
        return row.pl(px(4.) + further).pr(px(9.));
    }
    row.mx(measure_side(0.)).pl(text_inset() + further).pr(px(t().space.xxs)).rounded(px(t().size.md.radius))
}

/// A row's height, `own` in Classic.
pub fn measure_tall(own: f32) -> Pixels {
    px(if m().row > 0. { m().row } else { own })
}

/// What a result or a setting is called.
pub fn measure_name<E: Styled>(name: E) -> E {
    name.text_size(px(m().name)).text_color(paint(m().name_ink))
}

/// [`measure_name`] of a row with a [`measure_switch`].
pub fn measure_name_beside<E: Styled>(name: E) -> E {
    let name = measure_name(name);
    if floating() { crate::name_beside(name, px(0.)) } else { name }
}

/// A row of a name, a switch and the `value` it frees: the switch stands at the row's end, a checkbox before the value.
pub fn measure_switch(row: Div, switch: impl IntoElement, value: Option<AnyElement>) -> Div {
    if !crate::switches() {
        return row.child(switch).children(value);
    }
    row.pr(px(m().side)).child(value.unwrap_or_else(|| div().flex_1().into_any_element())).child(switch)
}

/// A result on its line, at its row's end.
pub fn measure_result<E: Styled + FluentBuilder>(cell: E) -> E {
    let m = m();
    cell.h(px(m.cell)).when(floating(), |d| d.pr(text_inset())).flex().items_center().justify_end().border_b(px(t().size.border)).border_color(paint(m.line)).text_size(measure_text())
}

/// Around the input typed over a [`measure_result`].
pub fn measure_input<E: Styled>(cell: E) -> E {
    cell.h(px(m().cell)).border_b(px(t().size.border)).border_color(paint(m().edit))
}

/// The size of a [`measure_result`]'s text, for the input typed over it.
pub fn measure_text() -> Pixels {
    px(m().text)
}

/// A measured number apart from its unit; `picked` once clicked to be copied.
pub fn measure_number(number: impl IntoElement, picked: bool) -> Div {
    let m = m();
    div()
        .ml(px(3.))
        .when(m.number_face == NumberFace::Mono, |d| d.font_family(t().font.mono[0].as_str()))
        .text_size(px(m.number))
        .font_weight(FontWeight(m.number_weight))
        .when(!floating(), |d| d.mb(px(2.)).border_b(px(t().size.border)).border_color(paint(m.number_line)))
        .when(picked, |d| d.bg(paint(m.picked)).text_color(paint(m.picked_ink)))
        .child(number)
}

/// The letter of an axis, and its arrow's colour.
pub fn measure_axis(axis: usize) -> (Div, Hsla) {
    let m = m();
    let (letter, color) = [("X", m.x), ("Y", m.y), ("Z", m.z)][axis];
    (div().text_size(px(m.axis)).text_color(paint(m.axis_ink)).child(letter), paint(color))
}

/// The room between a [`measure_axis`]'s letter and its arrow, as between a tool's icon and its name.
pub fn measure_axis_gap(own: f32) -> Pixels {
    if floating() { px(crate::icon_gap(0.)) } else { crate::spaced(own) }
}

/// The button at a result's end, under the header's cross.
pub fn measure_button(button: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let step = &t().size.sm;
    let hover = paint(t().state.hover);
    button.flex().flex_none().items_center().justify_center().size(px(step.height)).rounded(px(step.radius)).hover(move |d| d.bg(hover))
}

/// Mass and section properties' tabs.
pub fn measure_tabs(tabs: [Stateful<Div>; 2]) -> Div {
    match t().form.tabs {
        TabStyle::Underlined => div().flex().w_full().children(tabs),
        TabStyle::Segmented => div().px(measure_side(0.)).pt(crate::line_room(0.)).pb(px(t().space.xs)).child(form_tabs(tabs)),
    }
}

/// One of [`measure_tabs`].
pub fn measure_tab(tab: Stateful<Div>, taken: bool, name: impl IntoElement) -> Stateful<Div> {
    let t = t();
    if t.form.tabs == TabStyle::Segmented {
        return form_tab(tab, taken, name);
    }
    let (ink, line, thick) = if taken { (t.accent.text, t.accent.fill, t.size.focus_ring) } else { (t.text.primary, t.border.subtle, t.size.border) };
    tab.flex_1()
        .h(px(t.size.row))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(t.font.size.label))
        .cursor_pointer()
        .text_color(paint(ink))
        .when(taken, |d| d.font_weight(medium()))
        .border_b(px(thick))
        .border_color(paint(line))
        .child(name)
}

/// The band under the results, with the help.
pub fn measure_foot(own: f32) -> Div {
    let band = help_foot(own, false);
    if floating() { band } else { crate::line_above(band, paint(m().line)).bg(paint(m().foot)) }
}

/// The field of what is measured, `active` while it takes the next pick.
pub fn measure_picks(active: bool) -> Div {
    let look = &m().picks;
    div()
        .flex()
        .flex_col()
        .py(px(picks_end()))
        .mx(measure_side(3.))
        .my(px(2.))
        .rounded(px(look.radius))
        .border(px(t().size.border))
        .border_color(paint(if active { look.active } else { look.line }))
        .bg(paint(if active { look.fill } else { look.rest }))
}

/// Over and under what the field lists, as in every other selection field.
fn picks_end() -> f32 {
    if floating() { t().space.xxs - t().size.border } else { 0. }
}

/// The empty field's height inside its line.
fn measure_empty() -> f32 {
    if m().row > 0. { m().row - 2. * (t().size.border + picks_end()) } else { 25. }
}

/// Before the text in the field, as in the lists under it.
fn picks_text() -> f32 {
    if floating() { t().select.left } else { 6. }
}

/// The field's name, small once something is picked.
pub fn measure_picks_name(empty: bool) -> Div {
    let look = &m().picks;
    let (height, text) = match empty {
        true => (measure_empty(), look.name_empty),
        false if floating() => (t().size.control_small, look.name_empty),
        false => (16., look.name),
    };
    div().px(px(picks_text())).flex().items_center().h(px(height)).pt(px(2.)).text_size(px(text)).text_color(paint(look.ink))
}

/// A pick's row, the `n`th.
pub fn measure_pick<E: Styled>(row: E, n: usize) -> E {
    let look = &m().picks;
    let row = row.flex().items_center().h(px(m().cell)).pl(px(picks_text())).pr(px(5.)).text_size(px(look.text)).text_color(paint(look.ink));
    if n % 2 == 1 { row.bg(paint(look.stripe)) } else { row }
}

/// The box of a setting with a list, around [`measure_choice`].
pub fn measure_select(button: Button) -> Button {
    let look = &m().select;
    if floating() {
        return input_box(choice_value(button).h(px(t().size.control))).w_full().bg(paint(look.fill));
    }
    button.w_full().h(px(m().cell)).pl(px(4.)).pr(px(7.)).rounded(px(look.radius)).border_b(px(t().size.border)).border_color(paint(look.line))
}

pub fn measure_select_fill() -> Hsla {
    paint(m().select.fill)
}

/// What is chosen in the list `name`, and the arrow at the end.
pub fn measure_choice(name: &'static str, value: impl IntoElement, arrow: impl FnOnce(Hsla) -> gpui_kit::AnyElement) -> Div {
    let look = &m().select;
    let value = div().flex_1().text_size(px(look.text)).text_color(paint(look.ink)).child(value).debug_selector(move || format!("{name}-value"));
    let arrow = arrow(paint(look.arrow));
    let row = div().flex().items_center().w_full();
    if !floating() {
        return row.child(value).child(arrow);
    }
    let arrow = div().flex_none().child(arrow).debug_selector(move || format!("{name}-arrow"));
    row.gap(px(t().space.xs)).child(value.min_w_0().truncate()).child(arrow)
}
