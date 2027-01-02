use crate::{accept_box, cancel_box, fields_underlined, floating, form_header, input_box, layers, padded, paint, shadow, side_room, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, Div, FontWeight, InteractiveElement, IntoElement, ParentElement as _, Stateful, Styled, div, px, transparent_black};
use noshape_theme::Color;

/// The edge of a drawing's floating dialog, whose rows share the space between them.
pub fn drawing_card<E: Styled + InteractiveElement>(card: E) -> E {
    let card = card.shares_rows().shadow(layers(&t().drawing_dialog.shadow));
    if floating() { card.rounded(px(t().form.radius)) } else { card }
}

/// A [`drawing_card`] whose rows run to `space.xs` from its edges, as round as they are and that room.
pub fn drawing_list_card<E: Styled + InteractiveElement>(card: E) -> E {
    let card = drawing_card(card);
    let t = t();
    if floating() { card.rounded(px(t.size.md.radius + t.space.xs)) } else { card }
}

/// Its header: the name, then ✓ and ✕.
pub fn drawing_header() -> Div {
    if floating() {
        return form_header();
    }
    drawing_bar(28., 11.).border_b_1().border_color(paint(t().drawing_dialog.line))
}

/// A header without a line under it, `height` and `left` in Classic.
pub fn drawing_bar(height: f32, left: f32) -> Div {
    if floating() {
        return form_header();
    }
    div().row_break().flex().items_center().h(px(height)).pl(px(left))
}

/// How much higher a drawing's dialog is than with a header of `height` px.
pub fn drawing_bar_more(height: f32) -> f32 {
    if floating() { t().form.header.height - height } else { 0. }
}

/// The dialog's name in its header.
pub fn drawing_title(name: impl IntoElement) -> Div {
    let name = crate::form_title(div()).child(name);
    if floating() { name } else { name.text_size(px(t().drawing_dialog.text)).font_weight(FontWeight::MEDIUM) }
}

/// A drawing's dialog, `width` px where its settings have `own` px beside and under them: what the look adds makes it larger.
pub fn drawing_room<E: Styled>(card: E, width: f32, own: f32) -> E {
    let card = padded(card, width, own);
    if floating() { card.pb(px(side_room(own) - own)) } else { card }
}

/// ✓ of a view's or an annotation's dialog.
pub fn drawing_accept(cell: Stateful<Div>, blocked: bool) -> Stateful<Div> {
    accept_cell(cell, blocked, t().drawing_dialog.accept)
}

/// ✓ of a table's, a sheet's or a line style's dialog.
pub fn drawing_apply(cell: Stateful<Div>, blocked: bool) -> Stateful<Div> {
    accept_cell(cell, blocked, t().drawing_dialog.apply)
}

fn accept_cell(cell: Stateful<Div>, blocked: bool, fill: Color) -> Stateful<Div> {
    if floating() {
        return accept_box(cell, blocked, false);
    }
    sign_cell(cell).bg(paint(if blocked { t().drawing_dialog.accept_off } else { fill }))
}

pub fn drawing_cancel(cell: Stateful<Div>) -> Stateful<Div> {
    if floating() { cancel_box(cell, false) } else { sign_cell(cell) }
}

/// From the left of a drawing dialog's ✓ to the dialog's right side.
pub fn drawing_signs() -> f32 {
    let form = &t().form;
    if floating() { form.header.right + form.header.gap + 2. * form.action.size } else { 56. }
}

fn sign_cell(cell: Stateful<Div>) -> Stateful<Div> {
    cell.w(px(28.)).h(px(27.)).flex().items_center().justify_center()
}

/// The field of what is picked, with its name; a [`drawing_pick`] each follows.
pub fn drawing_picks(name: &'static str) -> Div {
    let look = &t().drawing_dialog.picks;
    div()
        .flex()
        .flex_col()
        .mx(px(4.))
        .my(px(3.))
        .px(px(6.))
        .py(px(4.))
        .rounded(px(look.radius))
        .border(px(t().size.border))
        .border_color(paint(look.line))
        .bg(paint(look.fill))
        .when(floating(), |d| d.min_h(px(t().size.md.height)).justify_center())
        .child(div().text_size(px(look.name)).text_color(paint(t().text.secondary)).child(name))
}

/// One pick: its name and the ✕ that takes it out.
pub fn drawing_pick(name: impl IntoElement, remove: Stateful<Div>) -> Div {
    let remove = remove.h_full().flex().items_center().px(px(4.)).cursor_pointer().text_color(paint(t().text.secondary));
    div().flex().items_center().h(crate::sm(22.)).text_size(px(t().drawing_dialog.text)).child(div().flex_1().child(name)).child(crate::take_out(remove, px(0.)))
}

/// A setting's row under the picks.
pub fn drawing_setting() -> Div {
    let look = &t().drawing_dialog;
    div().flex().items_center().h(crate::sm(26.)).border_b(px(t().size.border)).border_color(paint(look.picks.rule)).text_size(px(look.text - 1.))
}

/// The frame around a tolerance's values. Themes with filled fields fill each value ([`tolerance_slot`]) instead.
pub fn tolerance_frame(frame: Div) -> Div {
    if fields_underlined() { frame } else { frame.p_0().border(px(0.)).bg(transparent_black()) }
}

/// One value of a tolerance, underlined by the screen or filled as other fields.
pub fn tolerance_slot(slot: Div, focused: bool) -> Div {
    if fields_underlined() {
        return slot;
    }
    let slot = if focused { slot.border_color(paint(t().border.focus)) } else { slot };
    input_box(slot).h_full().flex_1().flex().flex_col().justify_center()
}

/// The shown sheet's name over the drawing: a small card where the dialogs open, so that they cover it whole.
pub fn sheet_name<E: Styled>(chip: E) -> E {
    if !floating() {
        return chip;
    }
    let t = t();
    chip.top(px(t.space.xs)).left(px(t.shell.gap + t.space.xs)).px(px(t.space.sm)).rounded(px(t.size.xs.radius)).bg(paint(t.surface.panel)).shadow(shadow(|s| &s.panel))
}

/// The box with a dimension's fields that opens on the sheet: in the new look a card with a dialog's room round its
/// rows, the longest of them `row` px wide.
pub fn drawing_palette<E: Styled>(frame: E, row: f32) -> E {
    if !floating() {
        return frame;
    }
    let pad = t().form.pad;
    frame.w(px(row + 2. * pad)).px(px(pad)).pt(px(0.)).pb(px(pad)).border(px(0.))
}

/// A setting of a drawing table's dialog: its name, then its value or field. `names` is the room of the dialog's names;
/// `own` is Classic's row: its height, the room at its left and right, its name's width and text.
pub fn table_setting(name: &'static str, names: f32, own: [f32; 5], body: AnyElement) -> Div {
    let [height, left, right, width, text] = own;
    let row = div().flex().items_center();
    if !floating() {
        let name = div().w(px(width)).flex_none().whitespace_nowrap().text_size(px(text)).child(name);
        return row.h(px(height)).pl(px(left)).pr(px(right)).child(name).child(body);
    }
    let t = t();
    let name = div().ml(crate::text_inset()).mr(crate::name_gap()).min_w(px(names)).flex_none().whitespace_nowrap().text_size(px(t.font.size.label)).child(name);
    row.min_h(px(t.size.control)).px(px(t.form.pad)).child(name).child(div().flex_1().min_w_0().child(body))
}

/// A [`table_setting`] with a field: the fields stand apart.
pub fn table_field(name: &'static str, names: f32, own: [f32; 5], field: AnyElement) -> Div {
    table_setting(name, names, own, field).when(floating(), |row| row.mb(px(t().form.gap)))
}

/// A [`table_setting`] that can only be read: what it says starts where the fields' values do.
pub fn table_fact(name: &'static str, names: f32, own: [f32; 5], fact: AnyElement) -> Div {
    let fact = if floating() { div().pl(crate::value_side(0.)).child(fact).into_any_element() } else { fact };
    table_setting(name, names, own, fact)
}

/// The name of a setting in a small drawing panel, its size and colour the panel's own in Classic.
pub fn panel_setting_name<E: Styled>(name: E) -> E {
    let t = t();
    if floating() { name.text_size(px(t.font.size.label)).text_color(paint(t.text.primary)) } else { name }
}

/// The line over the four corners a table can be held by.
pub fn corner_title<E: Styled>(title: E) -> E {
    let t = t();
    if floating() { title.pt(px(t.space.xs)).h(px(t.size.sm.height)).text_size(px(t.font.size.label)) } else { title }
}

/// The value of a [`table_setting`], letters of `own` px in Classic; a long one ends in "…".
pub fn table_value(own: f32) -> Div {
    let value = div();
    if floating() { value.text_size(px(t().font.size.body)).min_w_0().truncate() } else { value.text_size(px(own)) }
}

