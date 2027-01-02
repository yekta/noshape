use crate::{floating, form_foot, form_height, form_tab, form_tabs, medium, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Stateful, StatefulInteractiveElement as _, Styled, div, px};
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

/// A colour mixer's square, which is as high as its strip, and the strip's width.
pub const MIXER: (f32, f32) = (152., 50.);

/// The side of `count` colours beside each other or of what stands around them, `own` in Classic, whose are 2 px smaller.
pub fn swatch_room(own: f32, count: u8) -> f32 {
    if floating() { own + 2. * f32::from(count) } else { own }
}

/// One colour to choose, in its frame.
pub fn appearance_swatch(cell: Stateful<Div>, hex: u32, taken: Option<impl IntoElement>) -> Stateful<Div> {
    let a = a();
    let side = swatch_room(18., 1);
    let ring = if floating() { 2. } else { 1. };
    let fill = div().size(px(side - 2. * ring)).flex().items_center().justify_center().bg(paint(swatch_colour(hex))).rounded((px(a.swatch_radius - ring)).max(px(0.)));
    let cell = cell.size(px(side)).p(px(ring)).bg(paint(a.frame));
    let line = paint(t().text.primary);
    let cell = if floating() { cell.rounded(px(a.swatch_radius)).hover(move |d| d.bg(line)) } else { cell };
    cell.child(fill.when_some(taken, |d, mark| d.shadow(vec![glow()]).child(mark)))
}

/// The check on the colour `hex` in use, `own` in Classic: white or black, whichever stands out on it.
pub fn swatch_check(hex: u32, own: impl Into<Hsla>) -> Hsla {
    if !floating() {
        return own.into();
    }
    let (white, black, on) = (Color::rgb(0xffffff), Color::rgb(0), swatch_colour(hex));
    paint(if on.contrast(white) >= on.contrast(black) { white } else { black })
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
        TabStyle::Segmented => div().flex_none().px(px(5.)).pt(crate::line_room(0.)).child(form_tabs(tabs)),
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
            let step = &t().size.md;
            cell.relative().h(px(step.height)).rounded(px(step.radius)).border_1().border_color(line).bg(paint(t().surface.control))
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

/// No higher than the graphics area: in a low window its colours scroll ([`appearance_body`]).
pub fn appearance_fit<E: Styled>(frame: E) -> E {
    if floating() { frame.max_h(gpui_kit::relative(1.)) } else { frame }
}

/// The palette or the mixer, which gives way in a low window.
pub fn appearance_body(body: impl IntoElement) -> gpui_kit::AnyElement {
    if !floating() {
        return body.into_any_element();
    }
    div().id("ap-body").min_h_0().flex_shrink_1().overflow_y_scroll().child(body).into_any_element()
}

const APPEARANCE_FOOT: f32 = 26.;

/// The editor's last row, its help at the end.
pub fn appearance_foot() -> Div {
    let foot = if floating() { form_foot(0.) } else { div().flex().items_center().flex_none().h(px(APPEARANCE_FOOT)).pr(px(4.)) };
    foot.justify_end()
}

/// The chosen colour before its slider, `width` by `height` in Classic.
pub fn appearance_chosen(width: Pixels, height: Pixels) -> Div {
    let frame = div().bg(appearance_frame());
    if !floating() {
        return frame.w(width).h(height).rounded(appearance_corner());
    }
    let step = &t().size.md;
    frame.size(px(step.height)).rounded(px(step.radius)).border(px(t().size.border)).border_color(paint(t().border.control))
}

/// The corners of the colour that fills [`appearance_chosen`], inside its outline.
pub fn appearance_chosen_corner() -> Pixels {
    if floating() { px(t().size.md.radius - t().size.border) } else { appearance_corner() }
}

/// The row of the chosen colour, a gap below the swatches.
pub fn appearance_colour_row(row: Div) -> Div {
    if floating() { row.mt(px(4.)).px(px(5.)) } else { row }
}

/// The row of the colour's code, a gap below the chosen colour: its fields share the dialog's width.
pub fn appearance_code_row(row: Div) -> Div {
    if floating() { row.mt(px(4.)).px(px(5.)).justify_between() } else { row }
}

/// After each field of [`appearance_code_row`] and the A slider's.
pub fn appearance_field_gap() -> Pixels {
    px(if floating() { 0. } else { 4. })
}

/// The code's own field in [`appearance_code_row`].
pub fn appearance_code_width(own: f32) -> f32 {
    if floating() { 76. } else { own }
}

/// The opacity's field, wide enough for "1.00" and its room.
pub fn appearance_alpha_width(own: f32) -> f32 {
    if floating() { 50. } else { own }
}

/// The field of one of the three colours, wide enough for "255" and its room.
pub fn appearance_channel_width(own: f32) -> f32 {
    if floating() { 48. } else { own }
}

/// A field with its name before it: Classic's hang from the row's top, else both stand on its middle.
pub fn appearance_pair(row: Div) -> Div {
    if floating() { row.items_center() } else { row.items_start() }
}

/// An [`appearance_pair`]: the name before its field, or in it where fields are filled.
pub fn appearance_named(row: Div, name: &'static str, field: Div) -> Div {
    let row = appearance_pair(row);
    if !floating() {
        return row.child(appearance_label(div().w(px(12.)).flex_none().pl(px(2.)).pt(px(6.)).h(px(21.)).child(name))).child(field);
    }
    let sign = div().absolute().left(px(t().space.sm - t().size.border)).top_0().bottom_0().flex().items_center();
    row.child(field.child(appearance_label(sign.child(name)).text_color(paint(t().text.primary))))
}

/// How far in a value begins behind its name in the field.
const NAMED: f32 = 19.;

/// The text typed into [`appearance_field`].
pub fn appearance_input<E: Styled>(input: E) -> E {
    let (height, left) = match t().field.style {
        FieldStyle::Underlined => (26., 3.),
        FieldStyle::Filled => (t().size.md.height - 2. * t().size.border, NAMED),
    };
    input.h(px(height)).text_size(px(a().text)).text_color(paint(a().ink)).pl(px(left)).pr(px(2.))
}

/// What a field or a group of colours is called.
pub fn appearance_label<E: Styled>(name: E) -> E {
    name.text_size(px(12.)).line_height(px(16.)).text_color(paint(a().label))
}

/// The line under the setting with a list.
pub fn appearance_choice<E: Styled>(field: E) -> E {
    let line = paint(a().line);
    match t().field.style {
        FieldStyle::Underlined => field.rounded(px(0.)).border_0().border_b_1().border_color(line),
        FieldStyle::Filled => field.rounded(px(t().radius.control)).border_1().border_color(line),
    }
}

/// The slider's line, stronger while the pointer is on the slider, the `group`.
pub fn appearance_track(group: &'static str, line: Div) -> Div {
    let line = line.h(px(2.)).bg(paint(a().track));
    let lit = paint(t().text.secondary);
    if floating() { line.group_hover(group, move |d| d.bg(lit)) } else { line }
}

/// The slider's knob, its line stronger while the pointer is on the slider, the `group`.
pub fn appearance_knob(group: &'static str, knob: Div) -> Div {
    let shade = gpui_kit::BoxShadow { color: gpui_kit::hsla(0., 0., 0., 0.6), offset: gpui_kit::point(px(0.), px(0.)), blur_radius: px(3.), spread_radius: px(0.), inset: false };
    let knob = knob.size(px(11.)).rounded_full().bg(paint(a().knob)).border_1().border_color(paint(a().knob_line)).shadow(vec![shade]);
    let line = paint(t().text.primary);
    if floating() { knob.group_hover(group, move |d| d.border_color(line)) } else { knob }
}

/// The button that keeps a colour.
pub fn appearance_add() -> Div {
    let ink = appearance_add_ink();
    let (side, radius) = if floating() { (t().size.xs.height, t().size.xs.radius) } else { (19., a().swatch_radius) };
    div().size(px(side)).flex().items_center().justify_center().rounded(px(radius)).border_1().border_color(ink).text_size(px(14.)).text_color(ink)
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
    if on { crate::chosen_row(row, gpui_kit::transparent_black()) } else { row.hover(|d| d.bg(paint(t().row.hover))) }
}

/// A part of a [`swatch_row`]: the name, or what stands around the colour.
pub fn swatch_cell<E: Styled>(cell: E) -> E {
    if !floating() {
        return cell;
    }
    let t = t();
    cell.flex().items_center().h_full().border(px(0.)).bg(gpui_kit::transparent_black()).px(px(t.space.sm)).py(px(t.space.xs)).text_size(px(t.font.size.body)).font_weight(gpui_kit::FontWeight::NORMAL)
}

/// The colour in a [`swatch_cell`]: an xs box in the middle of the row.
pub fn swatch_bar(bar: Div) -> Div {
    if floating() { bar.h(px(t().size.xs.height)).rounded(px(t().size.xs.radius)) } else { bar }
}

/// How round the paint inside a [`swatch_bar`] is.
pub fn swatch_paint_corner(own: Pixels) -> Pixels {
    if floating() { px(t().size.xs.radius - t().size.border) } else { own }
}

/// How many faces a [`swatch_row`] colours.
pub fn swatch_count(count: Div) -> Div {
    if floating() { count.w_auto().flex_1().border_color(gpui_kit::transparent_black()).text_color(paint(t().text.secondary)) } else { count }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_stands_out_on_every_colour() {
        for theme in ["light", "dark", "classic-light", "classic-dark"] {
            noshape_theme::scoped(noshape_theme::shipped(theme).expect("a shipped theme"), || {
                let own = paint(t().text.primary);
                let steps = &[0u32, 51, 102, 153, 204, 255];
                for (r, g, b) in steps.iter().flat_map(|r| steps.iter().flat_map(move |g| steps.iter().map(move |b| (r, g, b)))) {
                    let hex = r << 16 | g << 8 | b;
                    let check = swatch_check(hex, own);
                    if !floating() {
                        assert_eq!(check, own, "{theme}");
                        continue;
                    }
                    let ink = [0xffffff, 0].into_iter().map(Color::rgb).find(|c| paint(*c) == check).expect("white or black");
                    let apart = ink.contrast(Color::rgb(hex));
                    assert!(apart >= 4.5, "{theme}: {apart:.1} on #{hex:06x}");
                }
            });
        }
    }
}
