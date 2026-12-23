use crate::{layers, line, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, InteractiveElement as _, Stateful, Styled, div, px};
use noshape_theme::PanelStyle;

/// Whether panels float over the 3D view, or are docked around it.
pub fn floating() -> bool {
    t().panel.style == PanelStyle::Floating
}

/// The bar of tools under the title bar.
pub fn toolbar_card() -> Div {
    let t = t();
    let bar = div().flex().flex_none().items_center().gap(px(t.space.xxs)).bg(paint(t.surface.panel)).overflow_hidden();
    if !floating() {
        return bar.h(px(t.shell.toolbar)).px(px(t.space.xxs));
    }
    bar.h(px(t.size.toolbar)).px(px(t.space.sm)).rounded(px(t.radius.panel)).shadow(shadow(|s| &s.panel))
}

/// The room of a [`toolbar_card`]'s view at the top of a studio.
pub fn toolbar_slot<E: Styled>(slot: E) -> E {
    let t = t();
    let slot = slot.flex_none().h(px(t.shell.toolbar));
    if floating() { slot.mx(px(t.shell.side)) } else { slot.w_full() }
}

/// The strip of buttons at the window's left, which open its panels.
pub fn rail() -> Div {
    let t = t();
    let rail = div().flex().flex_col().flex_1().min_h_0().w(px(t.shell.rail));
    if floating() {
        return rail.pl(px(t.shell.side)).pt(px(t.space.sm)).gap(px(t.space.xxs));
    }
    let border = px(t.size.border);
    rail.pt(px(t.space.xxs)).gap(px(t.space.xs)).bg(paint(t.shell.rail_fill)).border_color(paint(t.border.subtle)).border_r(border).border_t(border)
}

/// The card a floating [`rail`] stands on, down to the tab bar. With `joined` a list goes on to its right.
pub fn rail_card(joined: bool) -> Option<Div> {
    let t = t();
    let radius = px(t.radius.panel);
    let card = div().absolute().top_0().right_0().left(px(t.shell.side)).bottom(px(t.shell.tabs)).bg(paint(t.shell.rail_fill)).rounded_l(radius).shadow(shadow(|s| &s.panel));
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
    if !floating() {
        return strip.pt(px(t.size.border)).mr(px(-t.size.border));
    }
    strip.mr(px(t.shell.side)).p(px(t.space.xs)).gap(px(t.space.xxs)).rounded(px(t.radius.panel)).bg(paint(t.surface.panel)).shadow(shadow(|s| &s.panel))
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

/// The Features or instance list beside the [`rail`].
pub fn list_panel() -> Div {
    let t = t();
    let list = div().flex().flex_col().size_full().bg(paint(t.surface.panel)).border_color(paint(t.border.subtle));
    if !floating() {
        let border = px(t.size.border);
        return list.border_r(border).border_t(border).border_b(border);
    }
    list.border_l(px(t.size.border)).px(px(t.space.sm)).py(px(t.space.sm)).rounded_r(px(t.radius.panel)).shadow(shadow(|s| &s.panel))
}

/// The document's tabs under the 3D view.
pub fn tab_bar() -> Div {
    let t = t();
    line(t.shell.tab.gap).relative().w_full().min_w_0().flex_none().h(px(t.shell.tabs)).bg(paint(t.shell.tabs_fill))
}

/// One of the document's tabs; `on` is the one shown.
pub fn document_tab<E: Styled + gpui_kit::ParentElement>(tab: E, on: bool) -> E {
    let t = t();
    let look = &t.shell.tab;
    let tab = tab.bg(paint(if on { look.on } else { look.fill })).text_color(paint(if on { look.on_text } else { look.text })).text_size(px(t.font.size.body)).shadow(layers(if on { &look.on_shadow } else { &look.shadow }));
    if floating() {
        return tab.h(px(look.height)).mt(px(look.top)).rounded(px(look.radius));
    }
    let tab = tab.h(px(if on { look.height + t.size.border } else { look.height })).rounded_b(px(look.radius));
    if on { tab.child(div().absolute().left_0().right_0().bottom_0().h(px(t.size.focus_ring)).bg(paint(look.on_line))) } else { tab }
}
