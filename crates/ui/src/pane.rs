//! Pieces of a studio's side panes that a screen lays out itself: laid over its own look, they leave Classic as it is.

use crate::{apart_across, floating, form_edge, group_box, side_button, key_fill, medium, menu_frame, modal, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{BoxShadow, Div, Hsla, InteractiveElement, IntoElement, ParentElement as _, Pixels, Stateful, Styled, div, hsla, point, px, relative, rgb};
use noshape_theme::{FieldStyle, TabStyle};

/// The row a pane's tabs stand in: Current document | Other documents.
pub fn page_tabs<E: Styled + InteractiveElement>(row: E) -> E {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return row;
    }
    let line = px(t.space.xxs);
    row.joined().w_auto().mx(px(t.space.sm)).my(px(t.space.xs)).p(line).gap_0().border_0().rounded(px(t.radius.control)).bg(paint(t.segment.track))
}

/// One of the tabs in [`page_tabs`].
pub fn pane_tab(tab: Stateful<Div>, on: bool) -> Stateful<Div> {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return tab;
    }
    let hover = paint(t.state.hover);
    apart_across(tab, 0.)
        .flex()
        .w_auto()
        .flex_1()
        .min_w_0()
        .h_full()
        .min_h(px(t.size.control_small))
        .items_center()
        .justify_center()
        .py_0()
        .px(px(t.space.xs))
        .border_0()
        .rounded(px(t.radius.control - t.space.xxs))
        .line_height(relative(t.font.line.normal))
        .font_weight(medium())
        .text_color(paint(if on { t.text.primary } else { t.text.secondary }))
        .when(on, |d| d.bg(paint(t.segment.thumb)).shadow(shadow(|s| &s.control)))
        .when(!on, |d| d.hover(move |d| d.bg(hover)))
}

/// A filter or switch of a pane, `on` while it holds.
pub fn page_toggle(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return cell;
    }
    cell.shadow(Vec::new()).border_color(gpui_kit::transparent_black()).when(on, |d| d.bg(paint(t.shell.rail_on)))
}

/// A toggle over a list (Search history, the tab manager). Classic's: 30x30, pressed in while `on` (live documents/118).
pub fn icon_toggle(id: &'static str, icon: impl IntoElement, on: bool) -> Stateful<Div> {
    let pressed = BoxShadow { color: hsla(0., 0., 0., 0.247), offset: point(px(0.), px(1.)), blur_radius: px(1.), spread_radius: px(0.), inset: true };
    let cell = div().id(id).size(crate::item_height(30.)).flex_none().flex().items_center().justify_center().rounded(px(t().radius.control)).cursor_pointer();
    let cell = cell.when(on, |d| d.bg(rgb(0xeaeaea)).shadow(vec![pressed]));
    page_toggle(cell, on).when(!on, |d| d.hover(|d| d.bg(rgb(0xeaeaea)))).child(icon)
}

/// One of a few pictures to choose from, `on` when chosen.
pub fn page_tile(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
    if !floating() {
        return cell;
    }
    let t = t();
    let cell = cell.rounded(px(t.radius.control)).border(px(t.size.border)).border_color(paint(if on { t.accent.fill } else { t.border.subtle }));
    if on { cell.bg(paint(t.state.selected)) } else { cell }
}

/// A button a screen outlines itself: themes with filled fields fill it instead, and keep only an outline that means
/// something (picking, an error).
pub fn pane_button<E: Styled>(mut button: E) -> E {
    let t = t();
    if t.field.style == FieldStyle::Underlined {
        return button;
    }
    let style = button.style();
    let line = style.border_color.filter(|line| line.s > 0.25);
    let plain = style.background.as_ref().and_then(|fill| fill.color().and_then(|fill| fill.as_solid())).is_none_or(|fill| fill.s < 0.25);
    let button = if plain { button.bg(paint(t.button.secondary)) } else { button };
    button.border_color(line.unwrap_or_else(gpui_kit::transparent_black))
}

/// A screen's own main button, whose colour under the pointer is `hover` in Classic, where it has one.
pub fn page_primary(button: Stateful<Div>, enabled: bool, hover: Option<Hsla>) -> Stateful<Div> {
    if !floating() {
        return button.when_some(hover, |d, fill| d.hover(move |d| d.bg(fill)));
    }
    let t = t();
    let (fill, text) = if enabled { (t.action.fill, t.action.text) } else { (t.button.off, t.button.off_text) };
    let hover = paint(t.action.hover);
    button.rounded(px(t.radius.control)).bg(paint(fill)).text_color(paint(text)).opacity(1.).when(enabled, |d| d.hover(move |d| d.bg(hover)))
}

/// A main button's fill, its fill under the pointer and its text while there is nothing for it to do; `own` in Classic.
pub fn primary_at_rest(own: [Hsla; 3]) -> [Hsla; 3] {
    let look = &t().button;
    if floating() { [look.off, look.off, look.off_text].map(paint) } else { own }
}

/// [`page_primary`] where the click takes something away or turns it down.
pub fn page_danger(button: Stateful<Div>, enabled: bool) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let t = t();
    let (fill, hover) = (t.danger.fill, paint(t.button.danger_hover.over(t.danger.fill)));
    let fill = if enabled { fill } else { fill.with_alpha(t.opacity.disabled).over(t.surface.panel) };
    let text = if enabled { t.text.on_accent } else { t.button.danger_off_text };
    button.rounded(px(t.radius.control)).bg(paint(fill)).text_color(paint(text)).opacity(1.).when(enabled, |d| d.hover(move |d| d.bg(hover)))
}

/// An option of a list drawn as the system's own select: under the pointer, and where it is the chosen one (`on`), in
/// `fill` and `text` in Classic.
pub fn page_option(option: Stateful<Div>, on: bool, fill: impl Into<Hsla>, text: impl Into<Hsla>) -> Stateful<Div> {
    let (fill, text) = (fill.into(), text.into());
    if !floating() {
        return option.when(on, |d| d.bg(fill).text_color(text)).hover(move |d| d.bg(fill).text_color(text));
    }
    let t = t();
    let hover = paint(t.state.hover);
    option.when(on, |d| d.bg(paint(t.state.selected)).text_color(paint(t.text.selected))).when(!on, |d| d.hover(move |d| d.bg(hover)))
}

/// A tool of a bar a screen draws itself, `on` while what it opens is there; `own` is either fill in Classic.
pub fn pane_tool(cell: Stateful<Div>, on: bool, own: impl Into<Hsla>) -> Stateful<Div> {
    let own = own.into();
    let [lit, hover] = if floating() { [t().shell.rail_on, t().state.hover].map(paint) } else { [own; 2] };
    apart_across(cell, 0.).when(on, |d| d.bg(lit)).when(!on || !floating(), |d| d.hover(move |d| d.bg(hover)))
}

/// The settings of a small panel under its header, as far apart as a dialog's.
pub fn pane_form<E: Styled>(body: E) -> E {
    let look = &t().form;
    if floating() { body.p(px(0.)).px(px(look.pad)).pb(px(look.bottom)).gap(px(look.gap)) } else { body }
}

/// The text of a small panel's settings, `own` in Classic.
pub fn pane_text(own: f32) -> Pixels {
    px(if floating() { t().font.size.body } else { own })
}

/// The height of a small panel's row that holds a field, `own` in Classic.
pub fn pane_row(own: f32) -> Pixels {
    px(if floating() { t().size.control } else { own })
}

/// A selection field a panel draws itself, `active` while it takes the next pick.
pub fn pane_picks<E: Styled>(field: E, active: bool) -> E {
    if floating() { group_box(field, active, active, false) } else { field }
}

/// The small switch beside a panel's field, such as Opposite direction.
pub fn pane_flip(button: Stateful<Div>, on: bool) -> Stateful<Div> {
    if floating() { side_button(button, on, false) } else { button }
}

/// A line of a list a screen draws itself, chosen (`on`) or under the pointer (`free` while nothing else fills it), in
/// `own`'s two fills in Classic. Rounded fills need no line between them.
pub fn pane_line(line: Stateful<Div>, on: bool, free: bool, own: [impl Into<Hsla>; 2]) -> Stateful<Div> {
    let own = own.map(Into::into);
    let [chosen, hover] = if floating() { [t().state.selected, t().row.hover].map(paint) } else { own };
    let line = if floating() { line.border_color(gpui_kit::transparent_black()) } else { line };
    crate::list_item(line).when(on, |d| d.bg(chosen)).when(free && !on, |d| d.hover(move |d| d.bg(hover)))
}

/// The button beside [`page_primary`].
pub fn page_second(button: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let t = t();
    let hover = paint(t.button.secondary_hover.over(t.button.secondary));
    button.rounded(px(t.radius.control)).bg(paint(t.button.secondary)).text_color(paint(t.text.primary)).hover(move |d| d.bg(hover))
}

/// Text on the accent colour, `own` in Classic.
pub fn on_accent(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().text.on_accent) } else { own.into() }
}

/// A colour to choose or to change, `hex` as the drawing or the part gets it: Classic dark shows some in a colour of
/// its own. An outline stays only where it means something (the chosen colour's).
pub fn page_swatch<E: Styled>(mut swatch: E, hex: u32) -> E {
    if !floating() {
        return swatch;
    }
    let t = t();
    let line = swatch.style().border_color.filter(|line| line.s > 0.25);
    let edge = line.unwrap_or_else(|| paint(t.border.subtle));
    swatch.bg(paint(noshape_theme::Color::rgb(hex))).rounded(px(t.radius.small)).border(px(t.size.border)).border_color(edge)
}

/// A menu or list of choices with a screen's own box: its lines are [`crate::list_item`]s.
pub fn page_menu<E: Styled + InteractiveElement>(frame: E) -> E {
    if floating() { menu_frame(frame).px_0().border(px(t().size.border)) } else { frame }
}

/// A box over a screen that isn't a list: a calendar, a filter panel, a preview.
pub fn page_card<E: Styled>(frame: E) -> E {
    if !floating() {
        return frame;
    }
    let t = t();
    frame.rounded(px(t.radius.popup)).border(px(t.size.border)).border_color(paint(t.border.subtle)).shadow(shadow(|s| &s.popup))
}

/// A list or table a dialog frames itself.
pub fn page_frame<E: Styled>(frame: E) -> E {
    if !floating() {
        return frame;
    }
    let t = t();
    frame.rounded(px(t.radius.control)).border(px(t.size.border)).border_color(paint(t.border.subtle))
}

/// The row of a few [`page_tile`]s, which stand apart instead of in one frame.
pub fn page_tiles(row: Div) -> Div {
    if floating() { row.border(px(0.)).gap(px(t().space.sm)) } else { row }
}

/// A bar that hangs from the top of the graphics area and says what is on show.
pub fn page_banner<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    let t = t();
    page_card(bar).border_t_0().rounded_t(px(0.)).bg(paint(t.surface.panel)).text_color(paint(t.text.primary))
}

/// A small dialog over the graphics area.
pub fn page_dialog<E: Styled>(frame: E) -> E {
    if floating() { form_edge(frame) } else { frame }
}

/// A dialog in the middle of the window.
pub fn page_modal<E: Styled>(frame: E) -> E {
    if floating() { modal(frame).shadow(shadow(|s| &s.dialog)) } else { frame }
}

/// A coloured note in a screen: the soft fill says enough, so themes with filled fields drop its outline.
pub fn page_notice<E: Styled>(mut note: E) -> E {
    let t = t();
    if t.field.style == FieldStyle::Underlined {
        return note;
    }
    if note.style().padding.left.is_none() { note.px(px(t.space.sm)) } else { note }.rounded(px(t.radius.control)).border_color(gpui_kit::transparent_black())
}

/// What went wrong, in a line of a list or form.
pub fn pane_error<E: Styled>(line: E) -> E {
    if !floating() {
        return line;
    }
    let t = t();
    line.px(px(t.space.sm)).py(px(t.space.xs)).rounded(px(t.radius.control)).bg(paint(t.danger.soft)).text_size(px(t.font.size.body)).text_color(paint(t.danger.text))
}

/// A key named in a screen's text.
pub fn key_chip<E: Styled>(key: E) -> E {
    if floating() { key_fill(key).border_color(gpui_kit::transparent_black()) } else { key }
}

/// The bar over a pane's table or section: its name and its buttons.
pub fn pane_head<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    let line = px(t().size.border);
    bar.bg(gpui_kit::transparent_black()).border(px(0.)).border_b(line).border_color(paint(t().border.subtle))
}

/// A pane's name standing alone: no underline, as there is no other tab beside it.
pub fn page_title<E: Styled>(title: E) -> E {
    if floating() { title.border_color(gpui_kit::transparent_black()) } else { title }
}

/// The bar of buttons at a pane's bottom.
pub fn page_foot<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    let line = px(t().size.border);
    bar.bg(gpui_kit::transparent_black()).border(px(0.)).border_t(line).border_color(paint(t().border.subtle))
}

/// A page's own ✓ button in the colours of a dialog's.
pub fn page_accept(button: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let look = &t().form.action;
    let hover = paint(look.accept_hover);
    button.rounded(px(look.radius)).bg(paint(look.accept)).hover(move |d| d.bg(hover))
}

/// The mark on [`page_accept`].
pub fn accept_ink(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().form.action.accept_mark) } else { own.into() }
}

/// The room between a [`pane_side`] and the window's edge.
pub fn pane_margin() -> f32 {
    if floating() { t().shell.side } else { 0. }
}
