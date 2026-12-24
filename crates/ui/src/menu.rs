use crate::{State, bold, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, Div, ElementId, InteractiveElement as _, ParentElement as _, SharedString, Stateful, Styled as _, div, px};

/// The box a menu's items stand in.
pub fn menu() -> Div {
    let t = t();
    div()
        .flex()
        .flex_col()
        .p(px(t.space.xs))
        .rounded(px(t.radius.popup))
        .bg(paint(t.surface.raised))
        .border(px(t.size.border))
        .border_color(paint(t.border.subtle))
        .shadow(shadow(|s| &s.popup))
        .text_size(px(t.font.size.body))
        .text_color(paint(t.text.primary))
}

/// One command of a menu, with its icon and keys. `danger` marks one that deletes.
pub fn menu_item(id: impl Into<ElementId>, icon: Option<AnyElement>, name: impl Into<SharedString>, keys: &str, danger: bool, state: State) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.state.hover);
    line(t.space.sm)
        .id(id)
        .h(px(t.size.row))
        .px(px(t.space.sm))
        .rounded(px(t.radius.popup - t.space.xs))
        .when(danger, |d| d.text_color(paint(t.danger.text)))
        .when(matches!(state, State::Hover | State::Pressed | State::On), |d| d.bg(hover))
        .when(state == State::Idle, |d| d.cursor_pointer().hover(move |d| d.bg(hover)))
        .when(state == State::Disabled, |d| d.opacity(t.opacity.disabled))
        .child(div().flex().flex_none().items_center().justify_center().w(px(t.size.icon)).children(icon))
        .child(div().flex_1().whitespace_nowrap().pr(px(t.space.lg)).child(name.into()))
        .when(!keys.is_empty(), |d| d.child(shortcut(keys)))
}

pub fn menu_separator() -> Div {
    let t = t();
    div().flex_none().h(px(t.size.border)).mx(px(t.space.sm)).my(px(t.space.xs)).bg(paint(t.border.subtle))
}

/// A command's keys: `shift-f`, `ctrl+m`.
pub fn shortcut(keys: &str) -> Div {
    let t = t();
    line(t.space.xxs).flex_none().children(keys.split(['-', '+']).filter(|k| !k.is_empty()).map(|key| {
        let name = match key {
            "shift" => "⇧".into(),
            k if k.chars().count() == 1 => k.to_uppercase(),
            k => k[..1].to_uppercase() + &k[1..],
        };
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(t.size.icon))
            .min_w(px(t.size.icon))
            .px(px(t.space.xs))
            .rounded(px(t.radius.small))
            .bg(paint(t.state.pressed))
            .text_size(px(t.font.size.caption))
            .text_color(paint(t.text.secondary))
            .child(name)
    }))
}

/// A tooltip's box: the name, its keys and, once the pointer has rested, what it does.
pub fn tooltip(name: impl Into<SharedString>, keys: &str, description: Option<SharedString>) -> Div {
    let t = t();
    menu()
        .gap(px(t.space.xs))
        .px(px(t.space.sm))
        .bg(paint(t.surface.tooltip))
        .max_w(px(t.size.control * 9.))
        .text_size(px(t.font.size.label))
        .child(line(t.space.sm).child(div().when(description.is_some(), |d| d.font_weight(bold())).child(name.into())).when(!keys.is_empty(), |d| d.child(shortcut(keys))))
        .children(description.map(|text| div().text_color(paint(t.text.secondary)).child(text)))
}
