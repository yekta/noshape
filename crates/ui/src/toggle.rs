use crate::{Glyph, State, apart_down, floating, focus::ring_around, glyph, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, SharedString, Stateful, StatefulInteractiveElement as _, Styled, div, px};
use noshape_theme::BooleanStyle;

/// A setting that is on or off: a switch at the row's end or a checkbox at its start, as the theme says.
pub fn toggle(id: impl Into<ElementId>, label: impl IntoElement, on: bool, focused: bool, state: State) -> Stateful<Div> {
    // Half a point under the middle of an odd row, on a whole one.
    toggle_with(id, label, Some(on), focused, state, false)
}

/// [`toggle`] of several things that don't agree on it: a dash instead of the knob or the check mark.
pub fn toggle_mixed(id: impl Into<ElementId>, label: impl IntoElement, focused: bool, state: State) -> Stateful<Div> {
    toggle_with(id, label, None, focused, state, false)
}

/// [`toggle`] of a dialog: a checkbox in the middle of its row.
pub fn modal_toggle(id: impl Into<ElementId>, label: impl IntoElement, on: bool) -> Stateful<Div> {
    toggle_with(id, label, Some(on), false, State::Idle, true)
}

/// The label's colour under the pointer; Classic darkens a dialog's (`modal`), not a feature dialog's.
pub(crate) fn hover_ink(modal: bool) -> noshape_theme::Color {
    let t = t();
    if modal || t.boolean.style == BooleanStyle::Switch { t.text.primary } else { t.boolean.ink_hover }
}

/// A setting's name: two lines of it make their row one of the rows of two lines.
fn name_lines(name: Div) -> Div {
    let font = &t().font;
    name.line_height(px((font.size.body * font.line.normal).round()))
}

/// `on` is `None` where several things don't agree.
fn toggle_with(id: impl Into<ElementId>, label: impl IntoElement, on: Option<bool>, focused: bool, state: State, modal: bool) -> Stateful<Div> {
    let t = t();
    let drop = if modal { 0. } else { t.size.border };
    let row = line(0.).min_h(px(t.size.row)).text_size(px(t.font.size.body));
    let row = match t.boolean.style {
        BooleanStyle::Switch => item(row).py(px(t.space.xxs + t.size.item_gap / 2.)).gap(crate::name_gap()).text_color(paint(t.text.primary)).child(name_lines(div().flex_1().min_w_0()).child(label)).child(switch(on, state)),
        BooleanStyle::Checkbox => row.flex_none().pl(px(t.space.xs)).when(!modal, |d| d.pr(px(t.space.xs))).gap(px(t.space.xs)).text_size(px(t.boolean.text)).text_color(paint(t.boolean.ink)).child(checkbox(on, focused, state).mt(px(drop))).child(label),
    };
    let row = if switches() { ring_around(row, focused) } else { row };
    let hover = paint(hover_ink(modal));
    row.id(id).row_control().when(state == State::Idle, |d| if switches() { lit(d) } else { d.hover(move |d| d.text_color(hover)) }).when(state == State::Disabled, |d| d.opacity(t.opacity.disabled)).when(state != State::Disabled, |d| d.cursor_pointer())
}

/// A setting one only reads: its name and its switch as in [`toggle`], with a line of the colour `mark` around them.
pub fn read_toggle(label: SharedString, on: bool, mark: Option<Hsla>) -> Div {
    let t = t();
    let name = name_lines(div().flex_1().min_w_0()).child(label.clone());
    item(line(0.))
        .relative()
        .debug_selector(move || format!("read-toggle-{label}"))
        .py(px(t.space.xxs + t.size.item_gap / 2.))
        .gap(crate::name_gap())
        .text_size(px(t.font.size.body))
        .text_color(paint(t.text.primary))
        .child(name)
        .child(switch(Some(on), State::Idle))
        .children(mark.map(|mark| div().absolute().inset_0().rounded(px(t.size.md.radius)).border(px(t.size.border)).border_color(mark)))
}

/// A row that is a button as a whole: it lights up from the place where buttons and fields start, its text stands
/// [`text_inset`](crate::text_inset) inside, what is at its end as far from that end as from above.
fn item<E: Styled>(row: E) -> E {
    let t = t();
    apart_down(row, 0.).w_full().min_w_0().min_h(px(t.size.row + t.size.item_gap)).pl(crate::text_inset()).pr(switch_inset()).rounded(px(t.size.md.radius))
}

/// How far before the end of its row a switch ends.
pub fn switch_inset() -> Pixels {
    let size = &t().size;
    px((size.row - size.xs.height) / 2.)
}

/// How wide the name in a [`toggle`]'s row of `row` px may be before the switch at its end.
pub fn toggle_name_width(row: f32) -> f32 {
    let t = t();
    let switch = 2. * (t.size.xs.height - t.space.xxs);
    row - f32::from(crate::text_inset() + crate::name_gap() + switch_inset()) - switch
}

/// Lights an [`item`] up under the pointer and while it is pressed, as a button; Classic's rows don't.
pub fn lit(row: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    let (hover, pressed) = (paint(t().state.hover), paint(t().state.pressed));
    row.hover(move |d| d.bg(hover)).active(move |d| d.bg(pressed))
}

/// A checkbox and its label, clickable as a whole, lit as a button and reaching [`text_inset`](crate::text_inset) further
/// out on both sides than what is in it; Classic keeps the row as it came.
pub fn check_item(row: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    let out = crate::text_inset();
    lit(row.px(out).mx(-out).rounded(px(t().size.md.radius)))
}

/// [`check_item`] between a card's fields: as wide as they are, its box in line with their texts.
pub fn check_field(row: Stateful<Div>) -> Stateful<Div> {
    if floating() { lit(row.px(crate::text_inset()).rounded(px(t().size.md.radius))) } else { row }
}

/// The row that folds a group of settings: an [`item`] like the switches around it.
pub fn fold_row(row: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    lit(item(row))
}

/// Lights up a title that folds what is under it and takes the click as a whole: its fill begins [`text_inset`](crate::text_inset)
/// before what the title starts with, which stands `room` inside the row, and ends as far from the row's other end.
pub fn fold_title(row: Stateful<Div>, room: impl Into<Pixels>) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    lit(row.min_h(px(t().size.xs.height)).rounded(px(t().size.md.radius)).shape_inset(room.into() - crate::text_inset(), crate::apart(0.)))
}

/// Lights up the name of a table's column that sorts the table: the whole cell takes the click.
pub fn sort_name(cell: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return cell;
    }
    let (hover, pressed) = (paint(t().state.hover), paint(t().state.pressed));
    let fill = div().id("sort-name-lit").absolute().top_0().bottom_0().left(crate::apart(0.)).right(crate::apart(0.)).rounded(px(t().size.md.radius));
    cell.relative().group("sort-name").child(fill.group_hover("sort-name", move |d| d.bg(hover)).group_active("sort-name", move |d| d.bg(pressed)))
}

/// A [`toggle`] without a label, in a cell of a table: no wider than its switch.
pub fn toggle_alone(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    let (row, side) = (line(0.).flex_none().min_h(px(t().size.row)), switch_inset());
    let row = if floating() { row.px(side).mx(-side).rounded(px(t().size.md.radius)) } else { row };
    lit(row.child(switch(Some(on), State::Idle)).id(id).cursor_pointer())
}

/// A [`toggle`] that stands in a line with other things: as wide as it is.
pub fn toggle_inline(row: Stateful<Div>) -> Stateful<Div> {
    match t().boolean.style {
        BooleanStyle::Switch => row.w_auto().flex_none(),
        BooleanStyle::Checkbox => row,
    }
}

/// A [`toggle`] as wide as its row with `field`, a value of the same setting, before its switch.
pub fn toggle_with_field(row: impl IntoElement, field: impl IntoElement) -> Div {
    let t = t();
    let switch = switch_inset() + px(2. * (t.size.xs.height - t.space.xxs) + t.space.sm);
    div().relative().w_full().child(row).child(line(t.space.sm).absolute().top_0().bottom_0().right(switch).child(div().occlude().child(field)))
}

/// A row that takes the click with a [`toggle_alone`] at its end.
pub fn ends_with_switch<E: Styled>(row: E) -> E {
    if switches() { row.pr(switch_inset()) } else { row }
}

/// A [`toggle_alone`] as a setting's field: at the end of its row, in line with every other switch.
pub fn at_row_end(check: Stateful<Div>) -> AnyElement {
    if !switches() {
        return check.into_any_element();
    }
    ends_with_switch(div()).w_full().flex().justify_end().child(check).into_any_element()
}

/// A column of [`toggle`]s right under each other: one height a row in every dialog, `own` between them in Classic.
pub fn switch_list(own: Pixels) -> Div {
    div().shares_rows().flex().flex_col().w_full().gap(if floating() { px(0.) } else { own })
}

/// The height of a row around a [`toggle`], `own` in Classic: a name of two lines makes the new look's higher.
pub fn switch_row<E: Styled>(row: E, own: f32) -> E {
    if floating() { row.min_h(crate::md(own)) } else { row.h(crate::md(own)) }
}

/// Whether a setting that is on or off is a switch.
pub fn switches() -> bool {
    t().boolean.style == BooleanStyle::Switch
}

/// How tall the row of a switch with its name is.
pub fn switch_row_height() -> Pixels {
    px(t().size.row + t().size.item_gap)
}

/// Gives a [`toggle`] beside other things the room it needs: a switch stands at the far end of its row.
pub fn toggle_room<E: Styled>(around: E) -> E {
    match t().boolean.style {
        BooleanStyle::Switch => around.flex_1().min_w_0(),
        BooleanStyle::Checkbox => around,
    }
}

/// A switch a screen draws itself: themes whose settings are switches use theirs.
pub fn page_switch(own: Div, on: bool) -> Div {
    if switches() { switch(Some(on), State::Idle) } else { own }
}

/// Classic's ring around a mark, over its outline.
fn ring(corner: f32) -> Div {
    let t = t();
    let out = t.size.focus_ring;
    div().absolute().top(px(-out)).left(px(-out)).right(px(-out)).bottom(px(-out)).rounded(px(corner + out)).border(px(out)).border_color(paint(t.boolean.ring))
}

/// What stands for a knob or a check mark where several things don't agree.
fn dash(wide: f32, ink: noshape_theme::Color) -> Div {
    div().flex_none().w(px(wide)).h(px(t().size.border_strong)).rounded_full().bg(paint(ink))
}

fn switch(on: Option<bool>, state: State) -> Div {
    let t = t();
    let height = t.size.xs.height;
    let knob = height - 2. * t.space.xxs;
    let (track, dot) = match (on != Some(false), state) {
        (true, State::Hover | State::Pressed) => (t.action.hover, t.action.text),
        (true, _) => (t.action.fill, t.action.text),
        (false, State::Hover | State::Pressed) => (t.text.faint, t.surface.panel),
        (false, _) => (t.border.control, t.surface.panel),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .relative()
        .map(|d| match on {
            Some(true) => d.justify_end(),
            Some(false) => d,
            None => d.justify_center(),
        })
        .w(px(height + knob))
        .h(px(height))
        .p(px(t.space.xxs))
        .rounded_full()
        .bg(paint(track))
        .child(if on.is_none() { dash(knob, dot) } else { div().size(px(knob)).rounded_full().bg(paint(dot)).shadow(shadow(|s| &s.control)) })
}

fn checkbox(on: Option<bool>, focused: bool, state: State) -> Div {
    let t = t();
    let (taken, mark) = if floating() { (t.modal.check_on, t.action.text) } else { (t.accent.fill, t.text.on_accent) };
    let (fill, outline) = match (on != Some(false), state) {
        (true, _) => (taken, taken),
        (false, State::Hover | State::Pressed) => (t.surface.panel, t.text.primary),
        (false, _) if focused => (t.surface.panel, t.accent.fill),
        (false, _) => (t.surface.panel, t.boolean.line),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .relative()
        .size(px(t.size.icon_small))
        .rounded(px(t.boolean.radius))
        .border(px(t.size.border))
        .border_color(paint(outline))
        .bg(paint(fill))
        .children(match on {
            Some(true) => Some(glyph(Glyph::Check, t.size.icon_small - 2. * t.size.border, paint(mark)).into_any_element()),
            Some(false) => None,
            None => Some(dash(t.size.icon_small / 2., mark).into_any_element()),
        })
        .map(|d| if floating() { ring_around(d, focused) } else { d.when(focused, |d| d.child(ring(t.radius.small))) })
}
