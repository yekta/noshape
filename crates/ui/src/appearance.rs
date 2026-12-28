use crate::{floating, form_foot, form_height, form_tab, form_tabs, medium, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Stateful, Styled, div, px};
use noshape_theme::{AppearanceLook, Color, FieldStyle, TabStyle};

fn a() -> &'static AppearanceLook {
    &t().appearance
}

pub fn appearance_ground() -> Hsla {
    paint(a().ground)
}

/// What a see-through colour, and the colour square, lie on.
pub fn appearance_frame() -> Hsla {
    paint(a().frame)
}

/// A colour's corners.
pub fn appearance_corner() -> Pixels {
    px(a().swatch_radius)
}

/// One colour to choose, in its frame.
pub fn appearance_swatch(cell: Stateful<Div>, hex: u32, taken: Option<impl IntoElement>) -> Stateful<Div> {
    let a = a();
    let fill = div().size(px(16.)).flex().items_center().justify_center().bg(paint(swatch_colour(hex))).rounded((px(a.swatch_radius - 1.)).max(px(0.)));
    cell.size(px(18.)).p(px(1.)).bg(paint(a.frame)).child(fill.when_some(taken, |d, mark| d.shadow(vec![glow()]).child(mark)))
}

/// The colour the part gets. Classic dark shows some in a colour of its own, as it always has.
pub(crate) fn swatch_colour(hex: u32) -> Color {
    let map = if floating() { &[][..] } else { &t().bridge_hex.0[..] };
    Color::rgb(map.binary_search_by_key(&hex, |m| m.0).map_or(hex, |i| map[i].1))
}

fn glow() -> gpui_kit::BoxShadow {
    let spread = if a().swatch_radius > 0. { t().size.border } else { 0. };
    let blur = if a().swatch_radius > 0. { 0. } else { 1. };
    gpui_kit::BoxShadow { color: paint(a().taken), offset: gpui_kit::point(px(0.), px(0.)), blur_radius: px(blur), spread_radius: px(spread), inset: false }
}

/// Palette and Mixer.
pub fn appearance_tabs(tabs: [Stateful<Div>; 2]) -> Div {
    match t().form.tabs {
        TabStyle::Underlined => div().flex().items_center().h(px(26.)).flex_none().border_b_1().border_color(paint(a().tab_line)).children(tabs),
        TabStyle::Segmented => div().flex_none().px(px(5.)).child(form_tabs(tabs)),
    }
}

/// One of [`appearance_tabs`], `width` wide where they are underlined.
pub fn appearance_tab(tab: Stateful<Div>, taken: bool, width: f32, name: impl IntoElement) -> Stateful<Div> {
    if t().form.tabs == TabStyle::Segmented {
        return form_tab(tab, taken, name);
    }
    let on = paint(a().taken);
    tab.w(px(width))
        .h(px(26.))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .cursor_pointer()
        .text_color(if taken { on } else { paint(t().text.primary) })
        .when(taken, |d| d.font_weight(medium()).child(div().absolute().left_0().right_0().bottom_0().h(px(2.)).bg(on)))
        .child(name)
}

/// The box of a colour's number, 27 px of a row; [`appearance_input`] goes in it.
pub fn appearance_field(cell: Div, focused: bool) -> Div {
    let line = paint(if focused { a().edit } else { a().line });
    match t().field.style {
        FieldStyle::Underlined => cell.h(px(27.)).border_b_1().border_color(line),
        FieldStyle::Filled => {
            let step = &t().size.sm;
            cell.h(px(step.height)).rounded(px(step.radius)).border_1().border_color(line).bg(paint(t().surface.control))
        }
    }
}

/// The editor at the graphics area's bottom left, opened from the parts list. Classic: live's place over the list's edge.
pub fn appearance_place<E: Styled>(frame: E) -> E {
    if floating() { frame.left(px(t().form.left)).bottom_0() } else { frame.left(px(-5.)).bottom(px(2.)) }
}

/// The editor with `body` px under its header in Classic; else as high as its rows and foot.
pub fn appearance_tall<E: Styled>(frame: E, body: f32) -> E {
    if floating() { frame } else { frame.h(form_height(body)) }
}

const APPEARANCE_FOOT: f32 = 26.;

/// The editor's last row, its help at the end.
pub fn appearance_foot() -> Div {
    let foot = if floating() { form_foot(0.) } else { div().flex().items_center().flex_none().h(px(APPEARANCE_FOOT)).pr(px(4.)) };
    foot.justify_end()
}

/// The row of the chosen colour, a gap below the swatches.
pub fn appearance_colour_row(row: Div) -> Div {
    if floating() { row.mt(px(4.)) } else { row }
}

/// The row of the colour's code, from the swatches' left edge to their right one.
pub fn appearance_code_row(row: Div) -> Div {
    if floating() { row.pl(px(3.)) } else { row }
}

/// After each field of [`appearance_code_row`] and the A slider's.
pub fn appearance_field_gap() -> Pixels {
    px(if floating() { 3. } else { 4. })
}

/// The code's own field in [`appearance_code_row`].
pub fn appearance_code_width(own: f32) -> f32 {
    if floating() { 66. } else { own }
}

/// The opacity's field, wide enough for "1.00" and its room.
pub fn appearance_alpha_width(own: f32) -> f32 {
    if floating() { 40. } else { own }
}

/// A field with its name before it: Classic's hang from the row's top, else both stand on its middle.
pub fn appearance_pair(row: Div) -> Div {
    if floating() { row.items_center() } else { row.items_start() }
}

/// The name in an [`appearance_pair`].
pub fn appearance_field_name() -> Div {
    let name = div().w(px(12.)).flex_none().pl(px(2.));
    appearance_label(if floating() { name } else { name.pt(px(6.)).h(px(21.)) })
}

/// The text typed into [`appearance_field`].
pub fn appearance_input<E: Styled>(input: E) -> E {
    let height = match t().field.style {
        FieldStyle::Underlined => 26.,
        FieldStyle::Filled => t().size.sm.height - 2. * t().size.border,
    };
    input.h(px(height)).text_size(px(a().text)).text_color(paint(a().ink)).pl(px(3.)).pr(px(2.))
}

/// What a field or a group of colours is called.
pub fn appearance_label<E: Styled>(name: E) -> E {
    name.text_size(px(12.)).line_height(px(16.)).text_color(paint(a().label))
}

/// The line under the setting with a list.
pub fn appearance_choice<E: Styled>(field: E) -> E {
    field.rounded(px(if t().field.style == FieldStyle::Filled { t().radius.control } else { 0. })).border_0().border_b_1().border_color(paint(a().line))
}

/// The slider's line and its knob.
pub fn appearance_track<E: Styled>(line: E) -> E {
    line.h(px(2.)).bg(paint(a().track))
}

pub fn appearance_knob<E: Styled>(knob: E) -> E {
    let shade = gpui_kit::BoxShadow { color: gpui_kit::hsla(0., 0., 0., 0.6), offset: gpui_kit::point(px(0.), px(0.)), blur_radius: px(3.), spread_radius: px(0.), inset: false };
    knob.size(px(11.)).rounded_full().bg(paint(a().knob)).border_1().border_color(paint(a().knob_line)).shadow(vec![shade])
}

/// The button that keeps a colour.
pub fn appearance_add() -> Div {
    let ink = appearance_add_ink();
    div().size(px(19.)).flex().items_center().justify_center().rounded(px(a().swatch_radius)).border_1().border_color(ink).text_size(px(14.)).text_color(ink)
}

/// The "+" of [`appearance_add`].
pub fn appearance_add_ink() -> Hsla {
    paint(a().add)
}

/// A picked face's name, and the sign that lets go of it.
pub fn appearance_pick() -> (Hsla, Hsla) {
    (paint(a().pick), paint(a().cross))
}

/// A line of the Appearances panel, `on` while its part is selected: a row like the lists', without Classic's grid.
pub fn swatch_row(row: Stateful<Div>, on: bool) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    let row = crate::list_item(row.border(px(0.)).h(px(t().size.control)).bg(gpui_kit::transparent_black()));
    if on { row.bg(paint(t().state.selected)) } else { row.hover(|d| d.bg(paint(t().row.hover))) }
}

/// A part of a [`swatch_row`]: the name, or what stands around the colour.
pub fn swatch_cell<E: Styled>(cell: E) -> E {
    if !floating() {
        return cell;
    }
    let t = t();
    cell.h_full().border(px(0.)).bg(gpui_kit::transparent_black()).px(px(t.space.sm)).py(px(t.space.xs)).text_size(px(t.font.size.body)).font_weight(gpui_kit::FontWeight::NORMAL)
}

/// How many faces a [`swatch_row`] colours.
pub fn swatch_count(count: Div) -> Div {
    if floating() { count.w_auto().flex_1().border_color(gpui_kit::transparent_black()).text_color(paint(t().text.secondary)) } else { count }
}
