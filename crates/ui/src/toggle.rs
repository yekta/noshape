use crate::{Glyph, State, floating, focus::ring_around, glyph, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Stateful, Styled, div, px};
use noshape_theme::BooleanStyle;

/// A setting that is on or off: a switch at the row's end or a checkbox at its start, as the theme says.
pub fn toggle(id: impl Into<ElementId>, label: impl IntoElement, on: bool, focused: bool, state: State) -> Stateful<Div> {
    // Half a point under the middle of an odd row, on a whole one.
    toggle_with(id, label, on, focused, state, false)
}

/// [`toggle`] of a dialog: a checkbox in the middle of its row.
pub fn modal_toggle(id: impl Into<ElementId>, label: impl IntoElement, on: bool) -> Stateful<Div> {
    toggle_with(id, label, on, false, State::Idle, true)
}

/// The label's colour under the pointer; Classic darkens a dialog's (`modal`), not a feature dialog's.
pub(crate) fn hover_ink(modal: bool) -> noshape_theme::Color {
    let t = t();
    if modal || t.boolean.style == BooleanStyle::Switch { t.text.primary } else { t.boolean.ink_hover }
}

fn toggle_with(id: impl Into<ElementId>, label: impl IntoElement, on: bool, focused: bool, state: State, modal: bool) -> Stateful<Div> {
    let t = t();
    let drop = if modal { 0. } else { t.size.border };
    let row = line(0.).min_h(px(t.size.row)).text_size(px(t.font.size.body));
    let row = match t.boolean.style {
        BooleanStyle::Switch => row.w_full().min_w_0().gap(px(t.space.sm)).text_color(paint(t.text.primary)).child(div().flex_1().min_w_0().truncate().child(label)).child(switch(on, focused, state)),
        BooleanStyle::Checkbox => row.flex_none().pl(px(t.space.xs)).when(!modal, |d| d.pr(px(t.space.xs))).gap(px(t.space.xs)).text_size(px(t.boolean.text)).text_color(paint(t.boolean.ink)).child(checkbox(on, focused, state).mt(px(drop))).child(label),
    };
    let hover = paint(hover_ink(modal));
    row.id(id).when(state == State::Idle, |d| d.hover(move |d| d.text_color(hover))).when(state == State::Disabled, |d| d.opacity(t.opacity.disabled)).when(state != State::Disabled, |d| d.cursor_pointer())
}

/// A [`toggle`] that stands in a line with other things: as wide as it is.
pub fn toggle_inline(row: Stateful<Div>) -> Stateful<Div> {
    match t().boolean.style {
        BooleanStyle::Switch => row.w_auto().flex_none().pl(px(t().space.xs)),
        BooleanStyle::Checkbox => row,
    }
}

/// Whether a setting that is on or off is a switch.
pub fn switches() -> bool {
    t().boolean.style == BooleanStyle::Switch
}

/// Gives a [`toggle`] beside other things the room it needs: a switch stands at the far end of its row.
pub fn toggle_room<E: Styled>(around: E) -> E {
    match t().boolean.style {
        BooleanStyle::Switch => around.flex_1(),
        BooleanStyle::Checkbox => around,
    }
}

/// A switch a screen draws itself: themes whose settings are switches use theirs.
pub fn page_switch(own: Div, on: bool) -> Div {
    if switches() { switch(on, false, State::Idle) } else { own }
}

/// Classic's ring around a mark, over its outline.
fn ring(corner: f32) -> Div {
    let t = t();
    let out = t.size.focus_ring;
    div().absolute().top(px(-out)).left(px(-out)).right(px(-out)).bottom(px(-out)).rounded(px(corner + out)).border(px(out)).border_color(paint(t.boolean.ring))
}

fn switch(on: bool, focused: bool, state: State) -> Div {
    let t = t();
    let height = t.size.xs.height;
    let knob = height - 2. * t.space.xxs;
    let (track, dot) = match (on, state) {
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
        .when(on, |d| d.justify_end())
        .w(px(height + knob))
        .h(px(height))
        .p(px(t.space.xxs))
        .rounded_full()
        .bg(paint(track))
        .child(div().size(px(knob)).rounded_full().bg(paint(dot)).shadow(shadow(|s| &s.control)))
        .map(|d| ring_around(d, focused))
}

fn checkbox(on: bool, focused: bool, state: State) -> Div {
    let t = t();
    let (taken, mark) = if floating() { (t.modal.check_on, t.action.text) } else { (t.accent.fill, t.text.on_accent) };
    let (fill, outline) = match (on, state) {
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
        .children(on.then(|| glyph(Glyph::Check, t.size.icon_small - 2. * t.size.border, paint(mark)).into_any_element()))
        .map(|d| if floating() { ring_around(d, focused) } else { d.when(focused, |d| d.child(ring(t.radius.small))) })
}
