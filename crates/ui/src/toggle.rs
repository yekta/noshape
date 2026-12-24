use crate::{Glyph, State, glyph, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, ElementId, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, div, px};
use noshape_theme::BooleanStyle;

/// A setting that is on or off: a switch at the row's end or a checkbox at its start, as the theme says. A click
/// gives it the keyboard.
pub fn toggle(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, state: State) -> Stateful<Div> {
    let t = t();
    let label = div().flex_1().min_w_0().truncate().child(label.into());
    let row = line(t.space.sm).w_full().min_h(px(t.size.row)).text_size(px(t.font.size.body)).text_color(paint(t.text.primary));
    let row = match t.boolean.style {
        BooleanStyle::Switch => row.px(px(t.space.xxs)).child(label).child(switch(on, state)),
        BooleanStyle::Checkbox => row.child(checkbox(on, state)).child(label),
    };
    row.id(id).focusable().when(state == State::Disabled, |d| d.opacity(t.opacity.disabled)).when(state != State::Disabled, |d| d.cursor_pointer())
}

fn switch(on: bool, state: State) -> Div {
    let t = t();
    let height = t.size.icon;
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
        .when(on, |d| d.justify_end())
        .w(px(height + knob))
        .h(px(height))
        .p(px(t.space.xxs))
        .rounded_full()
        .bg(paint(track))
        .child(div().size(px(knob)).rounded_full().bg(paint(dot)).shadow(shadow(|s| &s.control)))
}

fn checkbox(on: bool, state: State) -> Div {
    let t = t();
    let (fill, outline) = match (on, state) {
        (true, _) => (t.accent.fill, t.accent.fill),
        (false, State::Hover | State::Pressed) => (t.surface.panel, t.text.primary),
        (false, _) => (t.surface.panel, t.border.control),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(t.size.icon_small))
        .rounded(px(t.radius.small))
        .border(px(t.size.border))
        .border_color(paint(outline))
        .bg(paint(fill))
        .children(on.then(|| glyph(Glyph::Check, t.size.icon_small - t.space.xs, paint(t.text.on_accent)).into_any_element()))
}
