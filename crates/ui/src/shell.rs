use crate::{ground_fill, layers, line, paint, shadow, t};
use crate::Button;
use gpui_kit::component::button::{ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, App, Bounds, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement, Pixels, ScrollHandle, Stateful, Styled, canvas, div, fill, linear_color_stop, linear_gradient, point, px, size};
use noshape_theme::{NoticeTone, PanelStyle};
use std::cell::Cell;

/// Whether panels float over the 3D view, or are docked around it.
pub fn floating() -> bool {
    t().panel.style == PanelStyle::Floating
}

/// The bar of tools under the title bar.
pub fn toolbar_card() -> Div {
    let t = t();
    let bar = div().debug_selector(|| "toolbar-card".into()).flex().flex_none().items_center().joined().gap(px(t.space.xxs)).bg(paint(t.surface.panel)).overflow_hidden();
    if !floating() {
        return bar.h(px(t.shell.toolbar)).px(px(t.tool.room));
    }
    bar.w_full().h(px(t.size.toolbar)).px(px(t.tool.room)).rounded(px(t.tool.bar_radius)).shadow(shadow(|s| &s.panel))
}

thread_local! {
    static OVER_RAIL: Cell<bool> = const { Cell::new(false) };
    static PANEL_OPEN: Cell<bool> = const { Cell::new(false) };
    static PANEL_WIDTH: Cell<f32> = const { Cell::new(0.) };
}

/// Whether a [`side_panel`] is open, which the studio then stands beside instead of the [`rail`].
pub fn set_side_panel_open(open: bool) {
    PANEL_OPEN.with(|c| c.set(open && floating()));
}

fn side_panel_open() -> bool {
    PANEL_OPEN.with(Cell::get)
}

/// A panel opened by the [`rail`], `width` wide: a card that goes on from the rail's, as high as that is.
pub fn side_panel(panel: impl IntoElement, width: f32) -> Div {
    let t = t();
    let border = px(t.size.border);
    PANEL_WIDTH.with(|c| c.set(width));
    if !floating() {
        return div().w(px(width)).h_full().flex_none().border_r(border).border_color(paint(t.border.subtle)).child(panel);
    }
    let card = side_body(div()).w(px(width)).h_full().overflow_hidden().pl(border).shadow(shadow(|s| &s.panel));
    div().h_full().flex_none().mr(px(t.shell.gap)).pt(px(rail_top())).pb(px(page_end())).child(card.child(panel).child(crate::pane::card_side()))
}

/// The head of a [`side_panel`] drawn at `panel`. Classic's stands beside the toolbar and counts as part of it: none.
pub fn side_head(panel: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    floating().then(|| Bounds::new(point(panel.left(), panel.top() + px(rail_top())), size(panel.size.width, px(t().form.header.height))))
}

/// The ground of what stands in a [`side_panel`], round where the panel is.
pub fn side_body<E: Styled>(body: E) -> E {
    if floating() { body.bg(paint(t().surface.panel)).rounded_r(px(t().radius.panel)) } else { body }
}

/// The header of a [`side_panel`]: the card's edge is its only line, its name stands as far in as what the panel holds ([`crate::panel_side`]).
pub fn side_header<E: Styled>(header: E) -> E {
    if !floating() {
        return header;
    }
    let look = &t().form.header;
    header.border_t(px(0.)).border_b(px(0.)).h(px(look.height)).pl(crate::pane::line_side()).pr(px(look.right))
}

/// The footer of a [`side_panel`], of the card's own colour.
pub fn side_footer<E: Styled>(footer: E) -> E {
    if floating() { footer.border_t(px(0.)).border_b(px(0.)).bg(gpui_kit::transparent_black()) } else { footer }
}

/// A side panel's last row of small marks and keys: as far from the panel's edges as its corner's rounding asks for.
pub fn side_keys<E: Styled>(footer: E) -> E {
    if !floating() {
        return footer;
    }
    let (t, step) = (t(), &t().size.xs);
    let room = px(t.radius.panel - step.radius);
    footer.border_t(px(0.)).h(px(step.height) + room + px(t.space.sm)).pt(px(t.space.sm)).pb(room).px(room)
}

/// What a studio draws over its view, placed as in the view: cut off where the cards round the view begin and at the tabs, as
/// its picture shows up to there.
pub fn view_marks(marks: impl IntoElement) -> Div {
    let t = t();
    let (top, left, under) = if floating() { (px(t.shell.toolbar - t.size.toolbar), px(t.shell.gap), px(t.shell.side)) } else { (px(0.), px(0.), px(0.)) };
    let view = div().absolute().top(top).left(left).right_0().bottom(under).child(marks);
    div().absolute().top(-top).left(-left).right_0().bottom(-under).overflow_hidden().child(view)
}

/// The pane that takes a studio's list's place while versions are compared: a card of its own beside the [`side_panel`].
pub fn compare_pane<E: Styled>(pane: E) -> E {
    if !floating() {
        return pane;
    }
    pane.border_color(gpui_kit::transparent_black()).bg(paint(t().surface.panel)).rounded(px(t().radius.panel)).shadow(shadow(|s| &s.panel))
}

/// A studio's sheet under its toolbar, or a pane in its place: a card with the window's margin around it.
pub fn studio_sheet<E: Styled>(sheet: E) -> E {
    if !floating() {
        return sheet;
    }
    let t = t();
    let left = if side_panel_open() { 0. } else { t.shell.gap };
    sheet.ml(px(left)).mr(px(t.shell.side)).p(px(sheet_pad())).bg(paint(t.surface.panel)).rounded(px(t.radius.panel)).shadow(shadow(|s| &s.panel))
}

/// The room inside a [`studio_sheet`]'s edge.
pub fn sheet_pad() -> f32 {
    if floating() { t().space.xs } else { 0. }
}

/// What a [`studio_sheet`] keeps of the studio's width.
pub fn sheet_sides() -> f32 {
    if !floating() {
        return 0.;
    }
    let left = if side_panel_open() { 0. } else { t().shell.gap };
    left + t().shell.side + 2. * sheet_pad()
}

/// The [`studio_sheet`] of a code editor, which fills it from side to side: what it shows stands [`code_side`] in.
pub fn code_sheet<E: Styled>(sheet: E) -> E {
    if floating() { studio_sheet(sheet).p(px(0.)) } else { sheet }
}

/// From a [`code_sheet`]'s edge to its code.
pub fn code_side() -> Pixels {
    px(if floating() { t().space.xs } else { 0. })
}

/// A file or another page without a toolbar: on a [`studio_sheet`], `page` filling it.
pub fn file_sheet(page: AnyElement) -> AnyElement {
    if !floating() {
        return page;
    }
    let sheet = studio_sheet(div().flex().flex_col().flex_1().min_h_0()).child(page);
    div().size_full().flex().flex_col().bg(paint(t().surface.app)).child(sheet).into_any_element()
}

/// The room of a page's own [`toolbar_card`], where no studio gives it one.
pub fn page_toolbar(bar: impl IntoElement) -> AnyElement {
    if floating() { toolbar_slot(div()).child(bar).into_any_element() } else { bar.into_any_element() }
}

/// A viewer's own `bar`: on a card where a studio has its tools.
pub fn viewer_bar(bar: Div) -> AnyElement {
    if !floating() {
        return bar.into_any_element();
    }
    let t = t();
    let card = bar.w_full().h(px(t.size.toolbar)).px(px(t.space.sm)).rounded(px(t.radius.panel)).shadow(shadow(|s| &s.panel));
    page_toolbar(card.debug_selector(|| "viewer-bar".into()))
}

/// The list at a viewer's left: on a card between the [`rail`] and the pages.
pub fn viewer_list<E: Styled>(list: E) -> E {
    if !floating() {
        return list;
    }
    let t = t();
    let left = if side_panel_open() { 0. } else { t.shell.gap };
    list.ml(px(left)).border(px(0.)).bg(paint(t.surface.panel)).rounded(px(t.radius.panel)).shadow(shadow(|s| &s.panel))
}

/// The frame round a page in a [`viewer_list`]: one that isn't shown lights up with the pointer on the `group` of page and number.
pub fn viewer_page(frame: Div, group: &'static str, on: bool) -> Div {
    if !floating() {
        return frame;
    }
    let hover = paint(t().state.hover);
    frame.rounded(px(t().size.xs.radius)).when(!on, |d| d.group_hover(group, move |d| d.bg(hover)))
}

/// Whether the toolbar runs over the [`rail`] and its [`side_panel`] too, which then start below it.
pub fn set_toolbar_over_rail(over: bool) {
    OVER_RAIL.with(|c| c.set(over && floating()));
}

fn toolbar_over_rail() -> bool {
    OVER_RAIL.with(Cell::get)
}

/// Where the [`rail`] and its panels start.
fn rail_top() -> f32 {
    if toolbar_over_rail() { t().shell.toolbar } else { 0. }
}

/// The rail's column at the window's left, with the card it stands on. With `joined` a list goes on to its right.
pub fn rail_column(joined: bool) -> Div {
    let top = rail_top();
    div().relative().h_full().flex_none().pt(px(top)).children(rail_card(joined, top))
}

/// The room a [`toolbar_card`] keeps beside itself, where it doesn't run from edge to edge.
pub fn toolbar_sides() -> f32 {
    if floating() { 2. * t().shell.side } else { 0. }
}

/// The room of a [`toolbar_card`]'s view at the top of a studio.
pub fn toolbar_slot<E: Styled>(slot: E) -> E {
    let t = t();
    let slot = slot.flex_none().h(px(t.shell.toolbar));
    if !floating() {
        return slot.w_full();
    }
    let left = if toolbar_over_rail() {
        let panel = if side_panel_open() { PANEL_WIDTH.with(Cell::get) + t.shell.gap } else { 0. };
        t.shell.side - t.shell.rail - panel
    } else if side_panel_open() {
        0.
    } else {
        t.shell.gap
    };
    slot.mr(px(t.shell.side)).ml(px(left))
}

/// The room for the tools on a [`toolbar_card`], "Search tools…" included, in a window `window` wide.
pub fn toolbar_room(window: f32) -> f32 {
    let t = t();
    if !floating() {
        return window - t.shell.rail;
    }
    let left = if toolbar_over_rail() { 0. } else if side_panel_open() { t.shell.rail + PANEL_WIDTH.with(Cell::get) } else { t.shell.rail };
    let before = if toolbar_over_rail() { t.shell.side } else { t.shell.gap };
    window - left - before - t.shell.side - 2. * t.tool.room
}

/// What a set of tools takes beside the tools: the line before it and the room around that.
pub fn toolbar_set_gap() -> f32 {
    let tool = &t().tool;
    if floating() { tool.line_width + 2. * tool.line_margin + t().size.item_gap } else { 4. }
}

/// How wide the studio is in a window `window` wide: beside the [`rail`] and an open [`side_panel`].
pub fn studio_room(window: f32) -> f32 {
    let shell = &t().shell;
    let gap = if floating() { shell.gap } else { 0. };
    window - shell.rail - if side_panel_open() { PANEL_WIDTH.with(Cell::get) + gap } else { 0. }
}

/// How many tool sets, all collapsed to the widths in `shut`, stand whole beside the `fixed` part of a toolbar with
/// `room`: the rest are left out, never drawn half (Classic clips them).
pub fn toolbar_sets(fixed: f32, shut: impl Iterator<Item = f32>, room: f32) -> usize {
    if !floating() {
        return usize::MAX;
    }
    shut.scan(fixed, |used, set| {
        *used += set;
        Some(*used)
    })
    .take_while(|used| *used <= room)
    .count()
}

/// A bar that says what is on show in the middle of a toolbar: on the [`toolbar_card`] itself.
pub fn toolbar_notice<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    bar.mt_0().border_0().rounded(px(0.)).bg(gpui_kit::transparent_black()).text_color(paint(t().text.primary))
}

/// The row of a studio's toolbar with a [`toolbar_notice`] over its tools.
pub fn notice_row(bar: impl IntoElement) -> Div {
    let t = t();
    let row = div().absolute().top_0().left_0().right_0().h(px(t.shell.toolbar)).flex().justify_center();
    if !floating() {
        return row.bg(paint(t.surface.panel)).child(bar);
    }
    row.child(toolbar_slot(div()).flex_1().min_w_0().child(toolbar_card().justify_center().shadow(Vec::new()).child(bar)))
}

/// The strip of buttons at the window's left, which open its panels.
pub fn rail() -> Div {
    let t = t();
    let rail = div().flex().flex_col().flex_1().min_h_0().joined();
    if floating() {
        // The card it stands on starts at the margin. A button it has no whole room for wraps out of sight,
        // and out of reach: two columns share the gap between them.
        let width = t.shell.rail - t.shell.side;
        let beside = (width - t.shell.rail_button) / 2.;
        return rail.flex_wrap().overflow_hidden().w(px(width)).px(px(beside)).gap_x(px(2. * beside)).ml(px(t.shell.side)).mb(px(t.shell.side)).pt(px(t.space.sm)).gap_y(px(t.size.item_gap));
    }
    let border = px(t.size.border);
    rail.w(px(t.shell.rail)).pt(px(t.space.xxs)).gap(px(t.space.xs)).bg(paint(t.shell.rail_fill)).border_color(paint(t.border.subtle)).border_r(border).border_t(border)
}

/// The card a floating [`rail`] stands on, down to where a page ends.
fn rail_card(joined: bool, top: f32) -> Option<Div> {
    let t = t();
    let radius = px(t.radius.panel);
    let card = div().absolute().top(px(top)).right_0().left(px(t.shell.side)).bottom(px(page_end())).bg(paint(t.shell.rail_fill)).rounded_l(radius).shadow(shadow(|s| &s.panel));
    floating().then(|| if joined { card } else { card.rounded_r(radius) })
}

/// A button of the [`rail`].
pub fn rail_cell(cell: Stateful<Div>) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.state.hover);
    let cell = cell.relative().flex().flex_none().items_center().justify_center().h(px(t.shell.rail_button)).cursor_pointer().hover(move |d| d.bg(hover));
    if floating() { cell.w(px(t.shell.rail_button)).mx_auto().rounded(px(t.radius.control)) } else { cell.w_full() }
}

/// The bar at the edge of the button whose panel is open, in themes that mark it so.
pub fn rail_mark(left: bool) -> Option<Div> {
    let bar = div().absolute().top_0().bottom_0().w(px(t().space.xs)).bg(paint(t().shell.rail_ink));
    (!floating()).then(|| if left { bar.left_0() } else { bar.right_0() })
}

/// The strip of buttons at the graphics area's right edge.
pub fn strip(strip: Div) -> Div {
    let t = t();
    let strip = strip.joined();
    if !floating() {
        return strip.pt(px(t.size.border)).mr(px(-t.size.border));
    }
    strip.mr(px(t.shell.side)).p(px(t.space.xs)).gap(px(t.space.xxs)).rounded(px(t.radius.md + t.space.xs)).bg(paint(t.surface.panel)).shadow(shadow(|s| &s.panel))
}

/// The width the [`strip`] takes, with its room to a panel.
pub fn strip_room() -> f32 {
    let t = t();
    if floating() { t.size.control + 2. * (t.space.xs + t.shell.side) } else { t.size.control + t.space.xs + t.size.border }
}

/// A studio's own [`strip`], of `cells` buttons centred on the work area, beside a side panel `right` wide.
pub fn edge_strip(strip: Div, cells: usize, right: f32) -> Div {
    if !floating() {
        return strip;
    }
    let t = t();
    let (pad, gap, n) = (t.space.xs, t.space.xxs, cells as f32);
    let height = n * t.size.control + (n - 1.) * gap + 2. * pad;
    let clear = if right > 0. { right + 2. * t.shell.side } else { t.shell.side };
    strip.joined().mt(px(-height / 2.)).right(px(clear)).p(px(pad)).gap(px(gap)).rounded(px(t.size.md.radius + pad)).bg(paint(t.surface.panel)).shadow(shadow(|s| &s.panel))
}

/// A button of an [`edge_strip`] that has its own size, line and hover.
pub fn edge_cell<E: Styled>(cell: E, on: bool) -> E {
    if !floating() {
        return cell;
    }
    let t = t();
    let fill = if on { paint(t.shell.rail_on) } else { gpui_kit::transparent_black() };
    cell.size(px(t.size.control)).mt_0().border_0().rounded(px(t.radius.control)).bg(fill)
}

/// A button of the [`strip`]: `any` of its panels is open, `on` this one's.
pub fn strip_cell(cell: Stateful<Div>, any: bool, on: bool) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.state.hover);
    let cell = cell.relative().flex().items_center().justify_center().cursor_pointer().hover(move |d| d.bg(hover));
    if floating() {
        return cell.size(px(t.size.control)).rounded(px(t.radius.control)).when(on, |d| d.bg(paint(t.shell.rail_on)));
    }
    let border = t.size.border;
    cell.w(px(t.size.control + t.space.xs + border))
        .h(px(t.size.control + t.space.sm - 2. * border))
        .mt(px(-border))
        .bg(paint(if any && !on { t.shell.strip_other } else { t.surface.panel }))
        .border(px(border))
        .border_color(paint(t.shell.strip_line))
        .when(on, |d| d.border_r_0())
}

/// The [`strip_cell`] that only closes what is open (the Repair panel's wrench).
pub fn strip_close(cell: Stateful<Div>) -> Stateful<Div> {
    strip_cell(cell, true, true).border_color(paint(t().border.control))
}

/// The button at the graphics area's left edge that hides or shows the list. `None` in the floating look: its is on the [`rail`].
pub fn list_toggle(cell: Stateful<Div>, icon: impl FnOnce() -> AnyElement) -> Option<Stateful<Div>> {
    let t = t();
    let (hover, border) = (paint(t.shell.list_toggle_hover), px(t.size.border));
    let cell = cell.w(px(33.)).h(px(34.)).flex().items_center().justify_center().cursor_pointer().bg(paint(t.surface.panel)).hover(move |d| d.bg(hover));
    (!floating()).then(|| cell.ml(-border).border(border).border_color(paint(t.shell.list_toggle_line)).child(icon()))
}

/// Over the end of a list that goes on below: what is cut there fades into the panel. `None` where lists are simply cut.
pub fn more_below(scroll: &ScrollHandle) -> Option<AnyElement> {
    let (scroll, t) = (scroll.clone(), t());
    let panel = paint(t.surface.panel);
    let fade = canvas(|_, _, _| {}, move |bounds, _, window, _| {
        if scroll.max_offset().y + scroll.offset().y > px(1.) {
            window.paint_quad(fill(bounds, linear_gradient(180., linear_color_stop(panel.opacity(0.), 0.), linear_color_stop(panel, 1.))));
        }
    });
    floating().then(|| fade.absolute().left_0().right_0().bottom_0().h(px(t.shell.more_height)).into_any_element())
}

/// Measure and its neighbours at the graphics area's bottom right.
pub fn corner_tools(bar: Stateful<Div>) -> Stateful<Div> {
    let t = t();
    let bar = bar.absolute().bottom_0().flex().items_center().joined();
    if floating() {
        return bar.right(px(t.shell.side)).p(px(t.space.xs)).gap(px(t.space.xxs)).rounded(px(t.radius.md + t.space.xs)).bg(paint(t.surface.panel)).shadow(shadow(|s| &s.panel));
    }
    bar.right_0().h(px(30.)).px(px(5.)).gap(px(5.)).bg(paint(t.surface.panel).opacity(0.75))
}

/// The [`corner_tools`] of a view with a single button there.
pub fn corner_tool(cell: Stateful<Div>) -> Stateful<Div> {
    if floating() { corner_tools(cell) } else { cell.absolute().right_0().bottom_0() }
}

/// A [`corner_tool`] or its [`corner_shade`] beside an open panel `panel` px wide, over which Classic draws it.
pub fn beside_panel<E: Styled>(corner: E, panel: f32) -> E {
    // The panel stands off the window's edge too.
    if floating() && panel > 0. { corner.right(px(panel + 2. * t().shell.side)) } else { corner }
}

/// The shadow of the [`corner_tool`] of a view that clips it, for under that view: what falls below the view shows.
pub fn corner_shade() -> Option<Div> {
    let t = t();
    let side = px(t.size.md.height + 2. * t.space.xs);
    floating().then(|| div().absolute().bottom_0().right(px(t.shell.side)).size(side).rounded(px(t.radius.panel)).shadow(shadow(|s| &s.panel)))
}

/// The measured values that lead the [`corner_tools`].
pub fn corner_values(values: Div) -> Div {
    if !floating() {
        return values;
    }
    values.pl(px(t().space.sm)).pr(crate::form::name_gap())
}

/// Measured values standing by themselves left of the [`corner_tools`].
pub fn corner_values_alone(values: Div) -> Div {
    if !floating() {
        return values;
    }
    let t = t();
    values.h(px(t.size.md.height + 2. * t.space.xs)).right(px(t.shell.side + 3. * t.size.md.height + 2. * (t.space.xxs + t.space.xs) + t.space.sm)).px(px(t.space.md)).rounded(px(t.radius.md + t.space.xs)).bg(paint(t.surface.panel)).shadow(shadow(|s| &s.panel))
}

/// The Features or instance list beside the [`rail`].
pub fn list_panel() -> Div {
    let t = t();
    let list = div().flex().flex_col().joined().size_full().bg(paint(t.surface.panel)).border_color(paint(t.border.subtle));
    if !floating() {
        let border = px(t.size.border);
        return list.border_r(border).border_t(border).border_b(border);
    }
    let side = t.shell.list_side;
    let list = beside_rail(list.px(px(side)).py(px(t.space.sm)));
    if side_panel_open() { list } else { list.pl(px(side + t.size.border)) }
}

/// The card of a list that goes on from the [`rail`]'s, or stands free beside a [`side_panel`].
pub fn beside_rail<E: Styled + ParentElement>(list: E) -> E {
    if !floating() {
        return list;
    }
    let radius = px(t().radius.panel);
    let list = list.bg(paint(t().surface.panel)).border_r(px(0.)).rounded_r(radius).shadow(shadow(|s| &s.panel));
    if side_panel_open() { list.rounded_l(radius) } else { list.child(crate::pane::card_side()) }
}

/// Where a line of a list with the room of a [`list_panel`] starts in its row, `own` from the list's edge.
pub fn list_indent(own: f32) -> gpui_kit::Pixels {
    px(own - t().shell.list_side)
}

/// A group of fields at the top of the [`list_panel`], with room between them and around the line that ends it.
pub fn list_group(group: Div) -> Div {
    let t = t();
    if floating() { group.gap(px(t.space.xs)).pb(px(t.space.sm)).mb(px(t.space.sm)) } else { group }
}

/// What a row of the [`list_panel`] keeps free at its end; in a list with room of its own, nothing.
pub fn list_end() -> f32 {
    if floating() { 0. } else { 5. }
}

/// The room beside a bar of the [`list_panel`], `own` in Classic: in the new look everything in it that is as wide as
/// the list begins and ends where the rows' fills do.
pub fn list_room(own: f32) -> gpui_kit::Pixels {
    if floating() { px(0.) } else { px(own) }
}

/// The line between two lists of the [`list_panel`], as wide as their rows.
pub fn list_split(bar: Div, own: impl Into<gpui_kit::Hsla>) -> Div {
    bar.relative().h(crate::hairline()).bg(if floating() { paint(t().border.subtle) } else { own.into() })
}

/// From the window's lower edge to where a page and its cards end: the window's margin above the strip of tabs.
pub fn page_end() -> f32 {
    t().shell.tabs + t().shell.side
}

/// The document's tabs under the 3D view: on the window's ground, which the view's picture ends at.
pub fn tab_bar() -> Div {
    let t = t();
    line(t.shell.tab.gap).joined().relative().w_full().min_w_0().flex_none().h(px(t.shell.tabs)).bg(ground_fill(paint(t.shell.tabs_fill)))
}

/// A button beside the document's tabs: a click lands on the bar's whole height, its fill is as tall and round as they
/// are; `open` while what it opens shows. Classic keeps the
/// screen's own cell.
pub fn tab_bar_button(cell: Button, open: bool, cx: &App) -> Button {
    if !floating() {
        return cell;
    }
    let (t, tab) = (t(), &t().shell.tab);
    let pressed = paint(t.state.pressed);
    let fill = if open { pressed } else { gpui_kit::transparent_black() };
    let look = ButtonCustomVariant::new(cx).color(fill).hover(if open { pressed } else { paint(tab.cell_hover) }).active(pressed).shadow(false);
    tab_cell(cell.custom(look).w(px(tab.height + 2. * f32::from(crate::apart(0.)))).h(px(t.shell.tabs)))
}

/// [`tab_bar_button`] under the [`rail`], in line with its buttons and as wide as its card: the next button starts there.
pub fn rail_foot_button(cell: Button, open: bool, cx: &App) -> Button {
    if !floating() {
        return cell;
    }
    let shell = &t().shell;
    let wide = shell.rail - shell.side;
    let beside = px((wide - shell.tab.height) / 2.);
    let below = px((shell.tabs - shell.tab.height) / 2.);
    tab_bar_button(cell, open, cx).ml(px(shell.side)).w(px(wide)).shape_inset(beside, below)
}

/// One of the document's tabs; `on` is the one shown.
pub fn document_tab(tab: Stateful<Div>, on: bool) -> Stateful<Div> {
    let t = t();
    let look = &t.shell.tab;
    let tab = tab.bg(paint(if on { look.on } else { look.fill })).text_color(paint(if on { look.on_text } else { look.text })).text_size(px(t.font.size.body)).shadow(layers(if on { &look.on_shadow } else { &look.shadow }));
    if floating() {
        let hover = paint(look.cell_hover);
        return tab.h(px(look.height)).self_start().mt(px(look.top)).rounded(px(look.radius)).when(!on, |d| d.hover(move |d| d.bg(hover)));
    }
    let tab = tab.h(px(if on { look.height + t.size.border } else { look.height })).rounded_b(px(look.radius));
    if on { tab.child(div().absolute().left_0().right_0().bottom_0().h(px(t.size.focus_ring)).bg(paint(look.on_line))) } else { tab }
}

/// A button beside the document's tabs: its fill is as high and as round as theirs.
pub fn tab_cell<E: Styled>(cell: E) -> E {
    let look = &t().shell;
    if floating() { cell.shape_inset(crate::apart(0.), px((look.tabs - look.tab.height) / 2.)).rounded(px(look.tab.radius)) } else { cell }
}

/// A document tab that follows the pointer along the bar.
pub fn tab_ghost(ghost: Div) -> Div {
    if !floating() {
        return ghost;
    }
    let t = t();
    let look = &t.shell.tab;
    ghost.h(px(look.height)).mt(px(look.top)).rounded(px(look.radius)).bg(paint(look.on)).text_color(paint(look.on_text)).shadow(shadow(|s| &s.popup))
}

/// The app's name in the bar at the top.
pub fn brand() -> Div {
    div().text_size(px(t().shell.brand)).text_color(paint(t().shell.brand_ink))
}

/// The document's name beside it.
pub fn document_name<E: Styled>(name: E) -> E {
    name.text_size(px(t().shell.name)).font_weight(FontWeight(t().shell.name_weight))
}

/// The workspace or version shown, after the document's name.
pub fn workspace_name<E: Styled>(name: E) -> E {
    let t = t();
    let name = name.flex_none().text_color(paint(t.text.faint));
    if !floating() {
        return name.mt(px(6.)).text_size(px(16.));
    }
    crate::badge(name).bg(paint(t.state.hover)).font_weight(FontWeight(t.font.weight.medium))
}

/// A message's room: as high as a large item, its ✕ as far from three edges as its corner asks for.
pub fn message<E: Styled>(card: E) -> E {
    if !floating() {
        return card;
    }
    let (t, room) = (t(), message_room());
    card.min_w_0().min_h(px(t.size.lg.height)).pl(px(t.size.lg.side)).pr(px(t.size.sm.height + room) + crate::form::name_gap())
}

/// The column of the messages over a view: as wide as the view, so that a long one wraps inside its margins.
pub fn message_column<E: Styled>(column: E) -> E {
    if floating() { column.w_full().min_w_0().px(px(t().shell.side)) } else { column }
}

/// A row for one thing over a view: what is wider than the view wraps out of sight, never over the panel beside it.
pub fn whole_or_none(row: Div) -> Div {
    if floating() { row.h(px(t().size.xl.height)).flex_wrap().overflow_hidden().child(div().h_full()) } else { row }
}

/// A message's place in the [`message_column`].
pub fn message_place(place: Div) -> Div {
    if floating() { place.flex().max_w_full().min_w_0() } else { place }
}

/// The ✕ of a [`message`].
pub fn message_close(cell: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return cell;
    }
    let (t, room) = (t(), message_room());
    let hover = paint(t.state.hover);
    cell.size(px(t.size.sm.height)).bottom_auto().top(px(room)).right(px(room)).justify_center().rounded(px(t.size.sm.radius)).text_size(px(t.size.sm.icon)).hover(move |d| d.bg(hover))
}

/// The room between a message's edge and its ✕, inside the message's line.
fn message_room() -> f32 {
    let t = t();
    (t.size.lg.height - t.size.sm.height) / 2. - t.size.border
}

/// The colours, corners and shadow of a message.
pub fn notice<E: Styled>(card: E, tone: &NoticeTone) -> E {
    let look = &t().notice;
    toned(card, tone).rounded(px(look.radius)).shadow(layers(&look.shadow))
}

/// What a running tool waits for, e.g. a mirror line.
pub fn notice_prompt<E: Styled>(card: E) -> E {
    let look = &t().notice;
    toned(card, &look.prompt).rounded(px(look.prompt_radius)).shadow(layers(&look.prompt_shadow))
}

fn toned<E: Styled>(card: E, tone: &NoticeTone) -> E {
    card.bg(paint(tone.fill)).border(px(t().size.border)).border_color(paint(tone.line)).text_color(paint(tone.text))
}

/// A group of the toolbar while it is customized: raised so that its handle fits into the toolbar's card.
pub fn custom_group<E: Styled>(group: E) -> E {
    if floating() { group.top(px(-5.)).rounded_t(px(t().radius.control)) } else { group }
}

/// The handle under a [`custom_group`].
pub fn custom_handle<E: Styled>(handle: E) -> E {
    if floating() { handle.rounded_b(px(t().radius.control)) } else { handle }
}
