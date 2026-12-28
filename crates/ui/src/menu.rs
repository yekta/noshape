use crate::{State, apart, apart_down, around_items, floating, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, BoxShadow, Div, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement as _, Pixels, SharedString, Stateful, StyleRefinement, Styled, div, point, px};
use noshape_theme::KeyStyle;

/// The box a menu's items stand in.
pub fn menu() -> Div {
    let t = t();
    div()
        .flex()
        .flex_col()
        .joined()
        .p(px(t.space.xs))
        .when(floating(), |d| around_items(d, t.menu.inset))
        .rounded(px(t.radius.popup))
        .bg(paint(t.surface.raised))
        .border(px(t.size.border))
        .border_color(paint(t.border.subtle))
        .shadow(shadow(|s| &s.popup))
        .text_size(px(t.font.size.body))
        .text_color(paint(t.text.primary))
}

/// The width of a menu's column of icons.
const MENU_ICON: f32 = 16.;

/// The fill of the kit's menu item under the pointer or the keys; `own` in Classic.
pub fn menu_hover(own: Hsla) -> Hsla {
    if floating() { paint(t().state.hover) } else { own }
}

/// The app's menu for the UI library's popup menus.
pub fn popup_menu_look() -> gpui_kit::component::theme::MenuLook {
    let t = t();
    gpui_kit::component::theme::MenuLook {
        row: px(t.menu.row),
        row_radius: px(t.menu.corner),
        row_inset: apart(0.),
        radius: px(t.radius.popup),
        room: px(t.menu.inset),
        side: px(t.size.md.side),
        column: px(MENU_ICON + t.space.sm),
        line: paint(t.border.subtle),
        shadow: shadow(|s| &s.popup).into(),
    }
}

/// Where a menu's icons and its text start in a row, the icons `icon` px wide: one column of icons and one of text in
/// every menu. Without icons the text stands in theirs.
pub fn menu_columns(icon: f32, icons: bool) -> (f32, f32) {
    let (side, column) = (t().size.md.side, t().size.md.side + MENU_ICON + t().space.sm);
    (side + (MENU_ICON - icon) / 2., if icons { column } else { side })
}

/// How wide a right-click menu gets. A longer label goes on in a second line in Classic, as live's; the new look's rows are
/// all one line high, so its menus follow their labels further.
pub fn menu_widest() -> Pixels {
    if floating() { crate::length::panel() } else { crate::length::popup() }
}

/// The height a [`menu_frame`] adds to its rows, its lines included.
pub fn menu_frame_ends() -> f32 {
    2. * (t().menu.inset - f32::from(apart(0.)))
}

/// The box of a menu that lays its rows out itself.
pub fn menu_frame<E: Styled + InteractiveElement>(frame: E) -> E {
    let t = t();
    around_items(frame.joined(), t.menu.inset).rounded(px(t.radius.popup)).bg(paint(t.surface.raised)).border_color(paint(t.border.subtle)).shadow(shadow(|s| &s.popup))
}

/// The room between a menu and the window's edges, for its line and shadow.
pub fn window_room() -> Pixels {
    px(if floating() { t().space.xs } else { 0. })
}

pub fn menu_row_corner<E: Styled>(row: E) -> E {
    apart_down(row, 0.).rounded(px(t().menu.corner))
}

/// The line between a menu's groups; `margin` is the room a docked menu leaves above and below it.
pub fn menu_line(margin: f32) -> Div {
    match floating() {
        true => menu_separator(),
        false => div().h(px(t().size.border)).w_full().my(px(margin)).bg(paint(t().menu.separator)),
    }
}

/// The height a [`menu_line`] takes.
pub fn menu_line_height(margin: f32) -> f32 {
    t().size.border + 2. * if floating() { t().space.xs } else { margin }
}

/// A field that opens a list, outside the feature dialog. `flat` is one on a line.
pub fn select_box(field: Stateful<Div>, flat: bool) -> Stateful<Div> {
    let s = &t().select;
    let field = field.relative().w_full().flex().items_center().cursor_pointer().text_size(px(s.text));
    let (field, fill) = match flat && !floating() {
        false => (field.h(px(s.height)).pl(px(s.left)).pr(px(s.right)).rounded(px(s.radius)).border(px(t().size.border)).border_color(paint(s.line)).text_color(paint(t().text.primary)), s.fill),
        true => (field.h(px(s.flat.height)).px(px(s.flat.side)).rounded(px(s.flat.radius)).border_b(px(t().size.border)).border_color(paint(s.flat.line)).text_color(paint(s.flat.text)), s.flat.fill),
    };
    let hover = paint(s.hover.over(fill));
    field.bg(paint(fill)).when(s.hover.a > 0., |d| d.hover(move |d| d.bg(hover)))
}

/// A [`select_box`] that fills a table's cell: the cell's lines are its own.
pub fn cell_select(field: Stateful<Div>) -> Stateful<Div> {
    let field = field.size_full();
    if floating() { field.rounded(px(0.)).border_color(gpui_kit::transparent_black()) } else { field }
}

/// The keyboard's ring around a [`select_box`].
pub fn select_focus(style: StyleRefinement) -> StyleRefinement {
    let s = &t().select;
    style.border_color(paint(s.focus)).shadow(vec![BoxShadow { color: paint(s.focus_ring), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(1.), inset: false }])
}

/// One command of a menu, with its icon and keys. `danger` marks one that deletes. Without an icon its name stands in
/// the icon's place: in a menu where others have one, give it an empty one.
pub fn menu_item(id: impl Into<ElementId>, icon: Option<AnyElement>, name: impl Into<SharedString>, keys: &str, danger: bool, state: State) -> Stateful<Div> {
    let t = t();
    let (name, hover) = (name.into(), paint(t.menu.hover));
    let (left, text) = menu_columns(MENU_ICON, icon.is_some());
    menu_row_box(div().id(id), text, t.size.md.side)
        .h(px(t.menu.row))
        .text_size(px(t.menu.text))
        .when(danger, |d| d.text_color(paint(t.danger.text)))
        .when(matches!(state, State::Hover | State::Pressed | State::On), |d| d.bg(hover))
        .when(state == State::Idle, |d| d.cursor_pointer().hover(move |d| d.bg(hover)))
        .when(state == State::Disabled, |d| d.opacity(t.opacity.disabled))
        .children(icon.map(|icon| menu_row_icon(icon, MENU_ICON, left, t.menu.row)))
        .child(div().debug_selector(|| format!("name:{name}")).flex_1().whitespace_nowrap().pr(px(t.space.lg)).child(name))
        .when(!keys.is_empty(), |d| d.child(shortcut(keys)))
}

/// The box of a menu's row, whoever fills it: its corners, its text `text` px in and `side` px free at its right.
pub fn menu_row_box<E: Styled>(row: E, text: f32, side: f32) -> E {
    menu_row_corner(row).relative().flex().items_center().w_full().pl(px(text)).pr(px(side))
}

/// A menu row's icon, `size` px wide, `left` px in and in the middle of a row `row` px high.
pub fn menu_row_icon(icon: impl IntoElement, size: f32, left: f32, row: f32) -> Div {
    div().absolute().left(px(left)).top(px((row - size) / 2.)).size(px(size)).flex().items_center().justify_center().child(icon)
}

pub fn menu_separator() -> Div {
    let t = t();
    div().flex_none().h(px(t.size.border)).mx(px(t.size.md.side)).my(px(t.space.xs)).bg(paint(t.border.subtle))
}

/// A command's keys: `shift-f`, `ctrl+m`.
pub fn shortcut(keys: &str) -> Div {
    let t = t();
    let outlined = t.keys.style == KeyStyle::Outlined;
    let keys = keys.split(['-', '+']).filter(|k| !k.is_empty()).map(key_cap);
    line(if outlined { 0. } else { t.space.xxs }).flex_none().h(px(t.keys.line)).items_end().children(keys)
}

/// One key of a command's keys.
fn key_cap(key: &str) -> Div {
    let t = t();
    let name = match key {
        k if t.keys.style == KeyStyle::Outlined => k.to_lowercase(),
        k => k.chars().take(1).flat_map(char::to_uppercase).chain(k.chars().skip(1)).collect(),
    };
    let key = div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(t.keys.height))
        .min_w(px(t.keys.min_width))
        .rounded(px(t.radius.xs))
        .text_size(px(t.font.size.caption));
    let key = match t.keys.style {
        KeyStyle::Outlined => key.px(px(t.space.xxs)).border(px(t.size.border)).border_color(paint(t.border.control)).text_color(paint(t.text.primary)),
        KeyStyle::Filled => key.flex_none().px(px(t.space.xs)).bg(paint(t.state.pressed)).text_color(paint(t.text.secondary)),
    };
    key.child(name)
}

/// The keys at the end of a right-click menu's row; Classic's have a box of their own there.
pub fn menu_keys(keys: &[SharedString]) -> Div {
    let t = t();
    let classic = |k: &SharedString| {
        div().px(px(3.)).h(px(18.)).flex().items_center().rounded(px(t.radius.small)).border_1().border_color(paint(t.menu.key_line)).text_size(px(12.)).text_color(paint(t.text.primary)).child(k.clone())
    };
    line(t.space.xxs).flex_none().children(keys.iter().map(|k| if floating() { key_cap(k) } else { classic(k) }))
}

/// The fill of a key drawn by its caller, in themes that fill keys.
pub fn key_fill<E: Styled>(key: E) -> E {
    let t = t();
    key.flex_none().rounded(px(t.radius.xs)).bg(paint(t.state.pressed))
}
