use crate::{floating, apart_down, layers, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{BoxShadow, Div, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Stateful, StatefulInteractiveElement as _, Styled, div, point, px};
use noshape_theme::{Color, StartLook};

fn s() -> &'static StartLook {
    &t().start
}

/// The Documents page: the folders and documents of a place.
pub fn start_page(page: Div) -> Div {
    let s = s();
    let card = s.page_radius > 0.;
    page.bg(paint(s.page)).when(card, |d| d.rounded(px(s.page_radius)).border(px(t().size.border)).border_color(paint(s.page_line)).shadow(shadow(|s| &s.panel)).overflow_hidden())
}

/// The fill behind cells that stay in place while the others scroll.
pub fn start_cell_fill(on: bool) -> Color {
    let s = s();
    if on { s.table.on.over(s.page) } else { s.page }
}

/// The same under the pointer: in Classic a chosen row stays as it is.
pub fn start_cell_hover(on: bool) -> Color {
    let s = s();
    match (on, crate::floating()) {
        (true, true) => t().state.selected_hover.over(s.page),
        (true, false) => start_cell_fill(true),
        (false, _) => s.table.hover.over(s.page),
    }
}

pub fn start_side<E: Styled>(side: E) -> E {
    side.bg(paint(s().side)).border_r(px(t().size.border)).border_color(paint(s().side_line))
}

/// A place in the page's sidebar. `label` is one of the user's labels.
pub fn start_nav(row: Stateful<Div>, on: bool, label: bool) -> Stateful<Div> {
    let n = &s().nav;
    let hover = paint(n.hover);
    apart_down(row, 0.)
        .relative()
        .flex()
        .items_center()
        .mx(px(n.side))
        .h(px(if label { n.label_height } else { n.height }))
        .rounded(px(n.radius))
        .cursor_pointer()
        .text_size(px(if label { n.label_text } else { n.text }))
        .text_color(start_nav_ink(on))
        .when(on, |d| d.bg(paint(n.on)).font_weight(FontWeight(n.on_weight)))
        .when(on && n.mark > 0., |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(n.mark)).bg(paint(n.on_text))))
        .when(!on, |d| d.hover(move |d| d.bg(hover)))
}

pub fn start_nav_ink(on: bool) -> gpui_kit::Hsla {
    paint(if on { s().nav.on_text } else { t().text.primary })
}

/// The page's main button. `open` while its menu is: the pressed fill. Classic keeps the look, with its ring, while the
/// button has the focus.
pub fn start_create(button: Stateful<Div>, focus: &FocusHandle, open: bool, focused: bool) -> Stateful<Div> {
    let c = &s().create;
    let hover = paint(c.hover);
    let lit = open || (focused && !crate::floating());
    let pressed = if crate::floating() { paint(t().action.pressed) } else { hover };
    let fill = if lit { pressed } else { paint(c.fill) };
    button
        .flex()
        .items_center()
        .justify_center()
        .w(px(c.width))
        .h(px(c.height))
        .rounded(px(c.radius))
        .cursor_pointer()
        .text_color(paint(c.text))
        .bg(fill)
        .hover(move |d| d.bg(if lit { fill } else { hover }))
        .active(move |d| d.bg(pressed))
        .map(|d| match crate::floating() {
            true => crate::focus_ring(d, focus, |s| s),
            false => d.when(lit, |d| d.shadow(vec![BoxShadow { color: paint(c.ring), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(2.), inset: false }])),
        })
}

/// The new look's strip of buttons between the page's card and its `open` panel or the window's edge.
pub fn start_strip(buttons: Div, open: bool) -> Div {
    let gap = px(t().shell.gap);
    let strip = crate::strip(buttons).flex_none().when(open, |d| d.mr(gap));
    div().flex().flex_none().items_start().h_full().pl(gap).child(strip)
}

/// The search field's box; Classic's button stands at the right of it.
pub fn start_search(field: Div, focused: bool) -> Div {
    let f = &s().search;
    let (width, line) = if focused { (f.focus_line, f.focus) } else { (t().size.border, f.line) };
    let field = field.bg(paint(f.fill)).border(px(width)).border_color(paint(line));
    if crate::floating() { field.rounded(px(f.radius)) } else { field.rounded_l(px(f.radius)) }
}

/// The arrow at the end of the page's search that opens more to search by, to hold the sign, bare in Classic.
pub fn start_search_more(cell: Stateful<Div>, sign: impl IntoElement) -> Stateful<Div> {
    if !crate::floating() {
        return cell.child(sign);
    }
    let f = &s().search;
    crate::end_button(cell, f.height - 2. * t().size.border, t().radius.control, px(0.), sign)
}

pub fn start_search_go(button: Stateful<Div>) -> Stateful<Div> {
    let f = &s().search;
    let hover = paint(f.hover);
    button.border(px(t().size.border)).border_l_0().border_color(paint(f.line)).rounded_r(px(f.radius)).hover(move |d| d.bg(hover))
}

/// A line of the page's tables.
pub fn start_row(row: Stateful<Div>, on: bool) -> Stateful<Div> {
    let r = &s().table;
    let hover = paint(start_cell_hover(on));
    row.cursor_pointer()
        .text_size(px(r.text))
        .text_color(paint(t().text.primary))
        .border_b(px(t().size.border))
        .border_color(paint(r.line))
        .when(on, |d| d.bg(paint(r.on)))
        .hover(move |d| d.bg(hover))
}

pub fn start_head<E: Styled>(head: E) -> E {
    // The line lies under the cells, which are a step high.
    let head = if crate::floating() { head.h(px(t().size.md.height + t().size.border)) } else { head };
    head.border_b(px(t().size.border)).border_color(paint(s().table.head_line))
}

pub fn start_head_cell<E: Styled>(cell: E) -> E {
    let r = &s().table;
    cell.text_size(px(r.head_text)).font_weight(FontWeight(r.head_weight)).text_color(paint(r.head_ink))
}

pub fn start_head_divider() -> Div {
    let r = &s().table;
    div().w(px(r.divider_width)).h(px(22.)).flex_none().bg(paint(r.divider))
}

/// In the new look it is the header of every card of the page, the same height and text.
pub fn start_title<E: Styled>(title: E) -> E {
    if crate::floating() {
        let l = &s().panel;
        return title.h(px(l.title_height)).px(px(l.title_side)).flex_none().text_size(px(t().font.size.title)).font_weight(crate::bold()).text_color(paint(t().text.primary));
    }
    title.text_size(px(s().title)).font_weight(FontWeight(s().title_weight)).text_color(paint(t().text.primary))
}

/// Where the groups' headings start: under the page's title, `own` in Classic.
pub fn caption_side(own: f32) -> gpui_kit::Pixels {
    px(if crate::floating() { s().panel.title_side } else { own })
}

/// The heading of a group of the page: Folders, Last opened by me.
pub fn start_caption<E: Styled>(caption: E) -> E {
    caption.text_size(px(s().caption)).font_weight(FontWeight(t().font.weight.medium)).text_color(paint(t().text.primary))
}

/// A folder's tile, or a document's with its picture.
pub fn start_tile(tile: Stateful<Div>, folder: bool, on: bool, hovered: bool) -> Stateful<Div> {
    let (l, r) = (&s().tile, &s().table);
    let hover = paint(start_cell_hover(on));
    let tile = tile.group(START_TILE).rounded(px(if folder { l.folder_radius } else { l.radius })).border(px(t().size.border)).cursor_pointer().text_size(px(r.text)).text_color(paint(t().text.primary));
    match (on, folder) {
        (true, _) => tile.bg(paint(r.on)).border_color(paint(r.on)).when(crate::floating(), |d| d.hover(move |d| d.bg(hover))),
        (_, false) => tile.bg(paint(l.fill)).border_color(paint(l.line)).hover(move |d| d.bg(hover)),
        (_, true) if hovered => tile.bg(paint(l.fill)).border_color(paint(l.line)).shadow(layers(&l.shadow)),
        (_, true) => tile.bg(paint(l.folder)).border_color(paint(l.line)),
    }
}

/// What a folder's tile offers at its right end under the pointer.
pub fn start_tile_tools(tools: Div) -> Div {
    if crate::floating() { tools.px(px(t().space.xxs)).rounded(px(t().radius.control)).bg(paint(t().surface.panel)) } else { tools }
}

/// The group a document's tile is, for [`start_picture`].
pub const START_TILE: &str = "start-tile";

/// From a document's tile's edge to its picture, the tile's line included; `own` in Classic, without the line.
pub fn start_tile_room(own: f32) -> gpui_kit::Pixels {
    px(if crate::floating() { t().space.sm - t().size.border } else { own })
}

/// Behind a document's picture. In the new look it takes the page's colour on a hovered or picked tile or row, which have
/// one of their own: `group` is that one's, `on` that it's picked. Its corners run beside the tile's, the room of
/// [`start_tile_room`] apart.
pub fn start_picture(picture: Div, group: &'static str, on: bool) -> Div {
    let floating = crate::floating();
    let lit = paint(s().tile.fill);
    picture
        .rounded(px(s().tile.radius - if floating { t().space.sm } else { 0. }))
        .bg(if floating && on { lit } else { paint(s().tile.picture) })
        .when(floating, |d| d.group_hover(group, move |d| d.bg(lit)))
}

/// The buttons that change how the folders show.
pub fn start_switch(button: Stateful<Div>, on: bool) -> Stateful<Div> {
    let w = &s().switch;
    let hover = paint(w.hover);
    button.flex().items_center().justify_center().rounded(px(w.radius)).cursor_pointer().when(on, |d| d.bg(paint(w.on))).when(!on, |d| d.hover(move |d| d.bg(hover)))
}

pub fn start_switch_line() -> Div {
    div().w(px(t().size.border)).h(px(22.)).mx(px(4.)).bg(paint(s().switch.line))
}

/// The line under the folders. In the new look it stops short of [`start_split_button`], which stands on its middle.
pub fn start_split_line() -> Div {
    let line = || div().h(px(s().split_line)).bg(paint(s().split));
    let row = div().absolute().left_0().right_0();
    if !crate::floating() {
        return row.child(line()).top(px(4.));
    }
    let room = SPLIT_BUTTON.0 + 2. * (t().space.xs + t().space.xxs);
    row.top_0().h(px(SPLIT_BUTTON.1)).flex().items_center().child(line().flex_1()).child(div().w(px(room)).flex_none()).child(line().flex_1())
}

/// The new look's button on the line: an odd height, so that the line meets its middle.
const SPLIT_BUTTON: (f32, f32) = (26., 15.);
const SPLIT_GROUP: &str = "start-split";

/// Opens and closes the folders: `target` takes the click, `arrow` shows on it.
pub fn start_split_button(target: Stateful<Div>, arrow: impl IntoElement) -> Stateful<Div> {
    let target = target.w(px(26.)).h(px(16.)).flex().justify_center().cursor_pointer();
    if !crate::floating() {
        return target.items_center().rounded(px(8.)).bg(paint(t().surface.panel)).shadow_sm().child(arrow);
    }
    let (w, h) = SPLIT_BUTTON;
    let hover = paint(t().state.hover.over(t().surface.raised));
    let button = div().w(px(w)).h(px(h)).flex().items_center().justify_center().rounded(px(h / 2.)).bg(paint(t().surface.raised));
    let button = button.border(px(t().size.border)).border_color(paint(t().border.subtle)).group_hover(SPLIT_GROUP, move |d| d.bg(hover));
    target.h(px(t().size.xs.height)).group(SPLIT_GROUP).child(button.child(arrow))
}

/// The panel beside the page, and the band with its title.
pub fn start_panel(panel: Div) -> Div {
    let s = s();
    let (line, card) = (px(t().size.border), s.page_radius > 0.);
    if card { panel.rounded(px(s.page_radius)).border(line).border_color(paint(s.page_line)).bg(paint(s.page)).shadow(shadow(|s| &s.panel)).overflow_hidden() } else { panel.border_l(line).border_color(paint(s.side_line)) }
}

pub fn start_panel_title(band: Div) -> Div {
    if crate::floating() {
        return start_title(band).pl(px(s().panel.title_side) + crate::text_inset());
    }
    let l = &s().panel;
    band.h(px(l.title_height)).px(px(l.title_side)).flex_none().border_b(px(t().size.border)).border_color(paint(l.title_line))
}

/// From the panel's edge to the boxes and lines it holds, whose texts stand under the first letter of its title; `own` in Classic.
pub fn start_panel_side(own: f32) -> f32 {
    if crate::floating() { s().panel.title_side } else { own }
}

/// What the panel's margins take of its column.
pub fn start_panel_margins() -> f32 {
    if s().page_radius > 0. { t().shell.side } else { 0. }
}

/// Holds a document's picture in the panel; `empty` where there is none.
pub fn start_preview(room: Div, empty: bool) -> Div {
    if crate::floating() && empty { start_picture(room, "", false).rounded(px(t().radius.control)).mb(px(t().space.md)) } else { room }
}

/// Around a list in the panel.
pub fn start_panel_box(list: Div) -> Div {
    if crate::floating() { list.mt(px(t().space.sm)) } else { list.mt(px(14.)).rounded(px(2.)).border(px(t().size.border)).border_color(paint(s().panel.box_line)) }
}

/// What the panel is about.
pub fn start_panel_name<E: Styled>(name: E) -> E {
    let l = &s().panel;
    name.text_size(px(l.name)).font_weight(FontWeight(l.name_weight)).text_color(paint(t().text.primary))
}

/// The icon before that name: the document's drawing starts under the panel's title.
pub fn start_panel_icon<E: Styled>(icon: E) -> E {
    if floating() { icon.ml(-px(t().space.xxs)) } else { icon }
}

pub fn start_panel_section<E: Styled>(section: E) -> E {
    section.mb(px(s().panel.gap)).border_t(px(t().size.border)).border_color(paint(s().panel.line))
}

pub fn start_panel_heading<E: Styled>(heading: E) -> E {
    let l = &s().panel;
    crate::bare_text(heading).line_height(px(l.heading_line)).text_size(px(l.heading)).font_weight(FontWeight(l.heading_weight)).text_color(paint(l.heading_ink))
}

pub fn start_panel_value<E: Styled>(value: E) -> E {
    let l = &s().panel;
    crate::bare_text(value).line_height(px(20.)).text_size(px(l.value)).font_weight(FontWeight(l.value_weight)).text_color(paint(t().text.primary))
}
