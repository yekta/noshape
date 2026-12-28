use crate::{floating, form_tab, form_tabs, medium, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, FontWeight, Hsla, IntoElement, ParentElement, Pixels, Stateful, Styled, div, px};
use noshape_theme::{MeasureLook, NumberFace, TabStyle};

fn m() -> &'static MeasureLook {
    &t().measure
}

/// The Measure panel's width.
pub fn measure_width() -> Pixels {
    px(m().width)
}

/// The Measure panel's place in the graphics area until it is moved.
pub fn measure_place<E: Styled>(panel: E) -> E {
    panel.absolute().bottom(px(m().bottom)).right(px(m().right))
}

/// Room at a row's side, `own` where the rows aren't aligned with each other.
pub fn measure_side(own: f32) -> Pixels {
    px(if m().side > 0. { m().side } else { own })
}

/// Around a setting that is on or off.
pub fn measure_toggle(row: Div) -> Div {
    row.px(px(m().side))
}

/// A row's height, `own` in Classic.
pub fn measure_tall(own: f32) -> Pixels {
    px(if m().row > 0. { m().row } else { own })
}

/// What a result or a setting is called.
pub fn measure_name<E: Styled>(name: E) -> E {
    name.text_size(px(m().name)).text_color(paint(m().name_ink))
}

/// A result on its line, at its row's end.
pub fn measure_result<E: Styled>(cell: E) -> E {
    let m = m();
    cell.h(px(m.cell)).flex().items_center().justify_end().border_b(px(t().size.border)).border_color(paint(m.line)).text_size(measure_text())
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

/// The row of a [`measure_number`] that is picked.
pub fn measure_picked_row() -> Hsla {
    paint(m().picked_row)
}

/// The letter of an axis, and its arrow's colour.
pub fn measure_axis(axis: usize) -> (Div, Hsla) {
    let m = m();
    let (letter, color) = [("X", m.x), ("Y", m.y), ("Z", m.z)][axis];
    (div().text_size(px(m.axis)).text_color(paint(m.axis_ink)).child(letter), paint(color))
}

/// Mass and section properties' tabs.
pub fn measure_tabs(tabs: [Stateful<Div>; 2]) -> Div {
    match t().form.tabs {
        TabStyle::Underlined => div().flex().w_full().children(tabs),
        TabStyle::Segmented => div().px(measure_side(0.)).pb(px(t().space.xs)).child(form_tabs(tabs)),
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
pub fn measure_foot<E: Styled + ParentElement>(band: E) -> E {
    crate::line_above(band, paint(m().line)).bg(paint(m().foot))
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

/// The field's name, small once something is picked.
pub fn measure_picks_name(empty: bool) -> Div {
    let look = &m().picks;
    let (height, text) = match empty {
        true => (measure_empty(), look.name_empty),
        false if floating() => (t().size.control_small, look.name_empty),
        false => (16., look.name),
    };
    div().px(px(6.)).flex().items_center().h(px(height)).pt(px(2.)).text_size(px(text)).text_color(paint(look.ink))
}

/// A pick's row, the `n`th.
pub fn measure_pick<E: Styled>(row: E, n: usize) -> E {
    let look = &m().picks;
    let row = row.flex().items_center().h(px(m().cell)).pl(px(6.)).pr(px(5.)).text_size(px(look.text)).text_color(paint(look.ink));
    if n % 2 == 1 { row.bg(paint(look.stripe)) } else { row }
}

/// The box of a setting with a list, around [`measure_choice`].
pub fn measure_select<E: Styled>(button: E) -> E {
    let look = &m().select;
    button.w_full().h(px(m().cell)).pl(px(4.)).pr(px(7.)).rounded(px(look.radius)).border_b(px(t().size.border)).border_color(paint(look.line))
}

pub fn measure_select_fill() -> Hsla {
    paint(m().select.fill)
}

/// What is chosen, and the arrow at the end.
pub fn measure_choice(value: impl IntoElement, arrow: impl FnOnce(Hsla) -> gpui_kit::AnyElement) -> Div {
    let look = &m().select;
    div().flex().items_center().w_full().child(div().flex_1().text_size(px(look.text)).text_color(paint(look.ink)).child(value)).child(arrow(paint(look.arrow)))
}
