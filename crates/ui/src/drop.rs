use crate::{floating, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, ParentElement, Styled, div, px};

/// The item a drag would go into: the picked item's fill, its own line (if it has one) in the focus colour. Nothing in it
/// moves. Classic draws `classic`.
pub fn drop_into<E: Styled>(item: E, classic: impl FnOnce(E) -> E) -> E {
    if !floating() {
        return classic(item);
    }
    item.bg(paint(t().state.selected)).border_color(paint(t().border.focus))
}

/// The line between two rows where a drag would put its item, 2 px from a small open circle, its middle `out` px outside
/// the row's upper (`after`: lower) edge. Classic draws `classic`.
pub fn drop_line(after: bool, out: f32, classic: impl FnOnce() -> Div) -> Div {
    if !floating() {
        return classic();
    }
    let blue = paint(t().border.focus);
    let at = px(-RING / 2. - out);
    let line = div().absolute().left(px(RING - 1.)).right_0().top(px(RING / 2. - 1.)).h(px(2.)).rounded_full().bg(blue);
    let ring = div().absolute().left_0().top_0().size(px(RING)).rounded_full().border_2().border_color(blue).bg(paint(t().surface.panel));
    div().absolute().left_0().right_0().h(px(RING)).map(|d| if after { d.bottom(at) } else { d.top(at) }).child(line).child(ring)
}

/// The pill with a dragged item's name that follows the pointer, called last on the caller's own (the place is its); `see_through`
/// where what lies under it must show. Classic keeps the caller's.
pub fn drag_pill<E: Styled>(pill: E, see_through: bool) -> E {
    if !floating() {
        return pill;
    }
    let t = t();
    let blue = paint(t.accent.fill);
    pill.h(px(t.size.control_small))
        .px(px(t.space.sm))
        .py_0()
        .flex()
        .items_center()
        .rounded_full()
        .border_0()
        .shadow_none()
        .bg(if see_through { blue.opacity(t.opacity.muted) } else { blue })
        .text_size(px(t.font.size.body))
        .font_weight(crate::bold())
        .text_color(paint(t.text.on_accent))
}

const RING: f32 = 8.;
