use crate::{State, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, SharedString, Stateful, Styled, div, px};
use noshape_theme::KeyStyle;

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

/// The box of a menu that lays its rows out itself.
pub fn menu_frame<E: Styled>(frame: E) -> E {
    let t = t();
    frame.p(px(t.menu.inset)).rounded(px(t.radius.popup)).bg(paint(t.surface.raised)).border_color(paint(t.border.subtle)).shadow(shadow(|s| &s.popup))
}

pub fn menu_row_corner<E: Styled>(row: E) -> E {
    row.rounded(px(t().menu.corner))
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

/// What a row of the toolbar's menus holds: the tool's icon, its name and its keys.
pub fn tool_menu_row(icon: impl IntoElement, name: impl Into<SharedString>, keys: Option<&str>) -> Div {
    let t = t();
    line(t.space.xs)
        .relative()
        .w_full()
        .py(px(t.space.xs + t.space.xxs))
        // (The library's menu item adds the last pixel.)
        .pl(px(t.space.xs + t.size.border))
        .child(div().flex().flex_none().child(icon))
        .child(div().flex_1().mr(px(t.space.xs)).text_size(px(t.font.size.body)).text_color(paint(t.text.primary)).child(name.into()))
        .children(keys.map(shortcut))
}

/// A command's keys: `shift-f`, `ctrl+m`.
pub fn shortcut(keys: &str) -> Div {
    let t = t();
    let outlined = t.keys.style == KeyStyle::Outlined;
    let keys = keys.split(['-', '+']).filter(|k| !k.is_empty()).map(|key| {
        let name = match key {
            k if outlined => k.to_lowercase(),
            k if k.chars().count() == 1 => k.to_uppercase(),
            k => k[..1].to_uppercase() + &k[1..],
        };
        let key = div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(t.keys.height))
            .min_w(px(t.keys.min_width))
            .rounded(px(t.radius.small))
            .text_size(px(t.font.size.caption));
        let key = match t.keys.style {
            KeyStyle::Outlined => key.px(px(t.space.xxs)).border(px(t.size.border)).border_color(paint(t.border.control)).text_color(paint(t.text.primary)),
            KeyStyle::Filled => key.px(px(t.space.xs)).bg(paint(t.state.pressed)).text_color(paint(t.text.secondary)),
        };
        key.child(name)
    });
    line(if outlined { 0. } else { t.space.xxs }).flex_none().h(px(t.keys.line)).items_end().children(keys)
}

/// The fill of a key drawn by its caller, in themes that fill keys.
pub fn key_fill<E: Styled>(key: E) -> E {
    let t = t();
    key.rounded(px(t.radius.small)).bg(paint(t.state.pressed))
}
