//! Pieces of a studio's side panes that a screen lays out itself: laid over its own look, they leave Classic as it is.

use crate::split::{Whole, held, whole};
use crate::{apart_across, apart_down, button_scale, floating, form_edge, group_box, side_button, key_fill, medium, menu_frame, modal, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{BoxShadow, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful, Styled, div, hsla, point, px, relative, rgb};
use noshape_theme::{FieldStyle, TabStyle};

/// The row a pane's tabs stand in: Current document | Other documents.
pub fn page_tabs<E: Styled + InteractiveElement>(row: E) -> E {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return row;
    }
    let line = px(t.space.xxs);
    row.joined().w_auto().mx(px(t.space.sm)).my(px(t.space.xs)).py(line).px(line - crate::apart(0.)).gap_0().border_0().rounded(px(t.radius.control)).bg(paint(t.segment.track))
}

/// [`page_tabs`] whose names take two lines, `own` high in Classic.
pub fn tall_tabs<E: Styled + InteractiveElement>(row: E, own: f32) -> E {
    let row = page_tabs(row.h(crate::lg(own)));
    if floating() { row.rounded(px(t().size.lg.radius)) } else { row }
}

/// One of [`tall_tabs`], a [`pane_tab`] already.
pub fn tall_tab<E: Styled>(tab: E) -> E {
    if floating() { tab.rounded(px(t().size.lg.radius - t().space.xxs)) } else { tab }
}

/// The top of a pane, `own` high in Classic: it grows with the [`page_tabs`] in it, so what follows keeps off them.
pub fn pane_top<E: Styled>(top: E, own: f32) -> E {
    if floating() { top.min_h(px(own)) } else { top.h(px(own)) }
}

/// [`page_tabs`] in a dialog whose settings start `side` from its rows' ends.
pub fn tabs_at<E: Styled + InteractiveElement>(row: E, side: f32) -> E {
    let row = page_tabs(row);
    if floating() { row.mx(px(side)) } else { row }
}

/// [`tabs_at`] in a wide dialog, only as wide as `width`.
pub fn tabs_of<E: Styled + InteractiveElement>(row: E, side: f32, width: f32) -> E {
    if floating() { tabs_at(row, side).w(px(width)) } else { row }
}

/// A [`pane_tab`] among settings, as wide as its text.
pub fn pane_choice(tab: Stateful<Div>, on: bool) -> Stateful<Div> {
    if floating() { pane_tab(tab, on).mr_0().flex_none().px(px(t().space.md)) } else { tab }
}

/// The row of [`pane_choice`]s that Classic sets apart, as wide as they are.
pub fn choices(row: Div) -> Div {
    if floating() { row.joined().w_auto().mt(px(t().space.sm)).p(px(t().space.xxs)).gap_0().border_0().rounded(px(t().radius.control)).bg(paint(t().segment.track)) } else { row }
}

/// The size of a letter that stands for a style: B, I.
pub fn letter_size(own: f32) -> Pixels {
    px(if floating() { t().font.size.title } else { own })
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
    button_scale(cell).shadow(Vec::new()).border_color(gpui_kit::transparent_black()).when(on, |d| d.bg(paint(t.shell.rail_on)))
}

/// A toggle over a list (Search history, the tab manager). Classic's: 30x30, pressed in while `on` (live documents/118).
pub fn icon_toggle(id: &'static str, icon: impl IntoElement, on: bool) -> Stateful<Div> {
    let pressed = BoxShadow { color: hsla(0., 0., 0., 0.247), offset: point(px(0.), px(1.)), blur_radius: px(1.), spread_radius: px(0.), inset: true };
    let cell = div().id(id).size(crate::item_height(30.)).flex_none().flex().items_center().justify_center().rounded(px(t().radius.control)).cursor_pointer();
    let cell = cell.when(on, |d| d.bg(rgb(0xeaeaea)).shadow(vec![pressed]));
    page_toggle(cell, on).when(!on, |d| d.hover(|d| d.bg(rgb(0xeaeaea)))).child(icon)
}

/// The letter or picture on a button that Classic draws in `own`: the colour of the text beside it.
pub fn tool_ink(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().text.primary) } else { own.into() }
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
    button_scale(button).border_color(line.unwrap_or_else(gpui_kit::transparent_black))
}

/// A [`pane_button`] that stays pressed in while `on`.
pub fn pane_switch<E: Styled>(button: E, on: bool) -> E {
    let button = pane_button(button);
    if on && floating() { button.bg(paint(t().shell.rail_on)) } else { button }
}

/// The handle of a folded panel at the left edge of the work area: a card whose left side is the edge.
pub fn edge_handle<E: Styled>(handle: E) -> E {
    if !floating() {
        return handle;
    }
    let t = t();
    let corner = px(t.radius.control);
    handle.border_0().rounded_tr(corner).rounded_br(corner).bg(paint(t.surface.panel)).shadow(shadow(|s| &s.panel))
}

/// A screen's own main button, whose colour under the pointer is `hover` in Classic, where it has one.
pub fn page_primary(button: Stateful<Div>, enabled: bool, hover: Option<Hsla>) -> Stateful<Div> {
    if !floating() {
        return button.when_some(hover, |d, fill| d.hover(move |d| d.bg(fill)));
    }
    let t = t();
    let (fill, text) = if enabled { (t.action.fill, t.action.text) } else { (t.button.off, t.button.off_text) };
    let hover = paint(t.action.hover);
    button_scale(button.rounded(px(t.radius.control))).bg(paint(fill)).text_color(paint(text)).opacity(1.).when(enabled, |d| d.hover(move |d| d.bg(hover)))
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
    button_scale(button.rounded(px(t.radius.control))).bg(paint(fill)).text_color(paint(text)).opacity(1.).when(enabled, |d| d.hover(move |d| d.bg(hover)))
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

/// A pick listed in a [`pane_picks`].
pub fn pane_pick<E: Styled>(pick: E) -> E {
    if !floating() {
        return pick;
    }
    let t = t();
    pick.px(px(t.space.sm)).rounded(px(t.radius.small)).bg(paint(t.accent.soft)).text_color(paint(t.text.selected))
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
    crate::list_item(crate::row_scale(line)).when(on, |d| d.bg(chosen)).when(free && !on, |d| d.hover(move |d| d.bg(hover)))
}

/// A split button a screen draws itself, around its two [`pane_half`]s.
pub fn pane_split<E: Styled>(frame: E) -> E {
    let frame = pane_button(frame);
    if floating() { frame.border_0().rounded(px(t().radius.control)) } else { frame }
}

/// The name (`first`) or the arrow of a [`pane_split`], `own` under the pointer in Classic: its fill ends round where the
/// button does. While the menu is open the name is a half step lighter than the arrow.
pub fn pane_half(half: Stateful<Div>, first: bool, own: impl Into<Hsla>) -> Stateful<Div> {
    if !floating() {
        let own = own.into();
        return half.hover(move |d| d.bg(own));
    }
    let t = t();
    let (hover, end) = (paint(t.button.secondary_hover.over(t.button.secondary)), px(t.radius.control));
    let half = if first { half.rounded_l(end) } else { half.rounded_r(end) };
    let place = Whole::default();
    let open = if first { t.state.hover } else { t.button.secondary_hover };
    half.relative().child(whole(&place)).child(held(first, open, end, &place)).hover(move |d| d.bg(hover))
}

/// The button beside [`page_primary`].
pub fn page_second(button: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return button;
    }
    let t = t();
    let hover = paint(t.button.secondary_hover.over(t.button.secondary));
    button_scale(button.rounded(px(t.radius.control))).bg(paint(t.button.secondary)).text_color(paint(t.text.primary)).hover(move |d| d.bg(hover))
}

/// Text on the accent colour, `own` in Classic.
pub fn on_accent(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().text.on_accent) } else { own.into() }
}

/// The fill of a list's row, laid into it as an element of its own.
pub fn row_fill(place: Div) -> Div {
    apart_down(place.left_0().right_0().top_0().bottom_0().rounded(px(t().row.radius)), 0.)
}

/// The mark at the start of a table's row that is in use, `own` wide in Classic's `color`.
pub fn row_in_use(own: f32, color: impl Into<Hsla>) -> Div {
    let bar = div().absolute().left_0();
    if !floating() {
        return bar.top_0().bottom_0().w(px(own)).bg(color.into());
    }
    let t = t();
    bar.top(px(t.space.xs)).bottom(px(t.space.xs)).w(px(t.space.xxs + t.size.border)).rounded_full().bg(paint(t.accent.fill))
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

/// A push button that is an item of a [`page_menu`].
pub fn menu_button(button: crate::Button) -> crate::Button {
    if !floating() {
        return button;
    }
    let t = t();
    button.w_auto().h(px(t.menu.row)).mx(px(t.menu.inset - t.size.border)).rounded(px(t.menu.corner)).text_size(px(t.menu.text))
}

/// A box over a screen with text or a picture in it: a preview, a help text.
pub fn page_card<E: Styled>(frame: E) -> E {
    if !floating() {
        return frame;
    }
    let t = t();
    frame.rounded(px(t.radius.control)).border(px(t.size.border)).border_color(paint(t.border.subtle)).shadow(shadow(|s| &s.popup))
}

/// A [`page_card`] whose buttons, fields or rows stand close to its corners: a calendar, a small bar of tools.
pub fn page_popover<E: Styled>(frame: E) -> E {
    if floating() { page_card(frame).rounded(px(t().radius.popup)) } else { frame }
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
    page_popover(bar).border_t_0().rounded_t(px(0.)).bg(paint(t.surface.panel)).text_color(paint(t.text.primary))
}

/// A bar of its own colour, `own` px high in Classic, that ends with [`md`](crate::md) buttons: their height and the
/// room around them.
pub fn button_bar<E: Styled>(bar: E, own: f32) -> E {
    if !floating() {
        return bar.h(px(own));
    }
    let (step, room) = (&t().size.md, t().space.xs);
    bar.h(px(step.height + 2. * room)).rounded(px(step.radius + room)).pr(px(room))
}

/// The bar that takes the toolbar's place while something is edited: on the toolbar's card, without a line of its own.
pub fn toolbar_banner<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    let t = t();
    bar.pt(px(0.)).items_center().bg(paint(t.surface.panel)).text_color(paint(t.text.primary))
}

/// Where a [`toolbar_banner`] stands in its toolbar.
pub fn toolbar_middle<E: Styled>(place: E) -> E {
    if floating() { place.bottom_0().items_center() } else { place }
}

/// A small dialog over the graphics area.
pub fn page_dialog<E: Styled>(frame: E) -> E {
    if floating() { form_edge(frame) } else { frame }
}

/// A small card beside the feature list whose settings Classic sets flush with its edge, at a height of its own.
pub fn page_flyout<E: Styled>(card: E) -> E {
    let card = form_edge(card);
    if floating() { card.h_auto().pb(px(t().space.sm)) } else { card }
}

/// The settings of a [`page_flyout`], one under the other.
pub fn flyout_body(body: Div) -> Div {
    let form = &t().form;
    if floating() { body.px(px(form.pad)).gap(px(form.gap)) } else { body }
}

/// A setting of a [`flyout_body`]; Classic makes it `own` px wide.
pub fn flyout_row(row: Div, own: f32) -> Div {
    if floating() { row.w_full() } else { row.w(px(own)) }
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
    if !floating() {
        return key;
    }
    let height = px(t().size.xs.height);
    key_fill(key).flex().items_center().justify_center().h(height).min_w(height).py(px(0.)).border_color(gpui_kit::transparent_black())
}

/// The bar over a pane's table or section: its name and its buttons, over a line that ends short of the pane's edges.
pub fn pane_head<E: Styled + ParentElement>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    line_under(bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)))
}

/// The bar over a table that draws its own lines: the line under it is the table's first, in `line`, from corner to corner.
pub fn table_title<E: Styled>(bar: E, line: impl Into<Hsla>) -> E {
    if !floating() {
        return bar;
    }
    bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)).border_b(px(t().size.border)).border_color(line.into())
}

/// [`pane_head`] over a part of a dialog, which starts where its title does: the line as long as the part is wide.
pub fn part_head<E: Styled + ParentElement>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)).child(line_between(px(0.)).bottom_0())
}

/// A panel along the window's right edge: a card with the other cards' margin, without a line.
pub fn pane_side<E: Styled>(panel: E) -> E {
    if !floating() {
        return panel;
    }
    pane_round(panel).bg(paint(t().surface.panel)).border_color(gpui_kit::transparent_black()).mr(px(pane_margin())).shadow(shadow(|s| &s.panel))
}

/// What stands in a [`pane_side`] with a ground of its own, round where the pane is.
pub fn pane_round<E: Styled>(panel: E) -> E {
    if floating() { panel.rounded(px(t().radius.panel)) } else { panel }
}

/// The room between a [`pane_side`] and the window's edge.
pub fn pane_margin() -> f32 {
    if floating() { t().shell.side } else { 0. }
}

/// A dialog beside a [`pane_side`], as far from it as the dialogs at the left are from the list.
pub fn beside_pane<E: Styled>(dialog: E) -> E {
    if floating() { dialog.top(px(0.)).right(px(t().shell.gap)) } else { dialog }
}

/// A pane's name standing alone: no underline, as there is no other tab beside it.
pub fn page_title<E: Styled>(title: E) -> E {
    if floating() { title.border_color(gpui_kit::transparent_black()).text_color(paint(t().text.primary)) } else { title }
}

/// The name of a list that Classic sets larger than the other panels'.
pub fn centred_title(name: Div) -> Div {
    if floating() { name.text_size(px(t().font.size.title)).text_color(paint(t().text.primary)) } else { name }
}

/// A tool in the corner of a panel's title, which Classic draws as a small card by `own`.
pub fn pane_card_tool(cell: Stateful<Div>, own: impl FnOnce(Stateful<Div>) -> Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return own(cell);
    }
    let hover = paint(t().state.hover);
    cell.rounded(px(t().radius.control)).hover(move |d| d.bg(hover))
}

/// [`page_title`] of a pane that centres it in Classic: at the left like the other panes' names.
pub fn pane_name<E: Styled>(title: E) -> E {
    if floating() { page_title(title).justify_start().px(px(t().space.md)) } else { title }
}

/// The name on a tool's help card, which has a band of its own in Classic.
pub fn help_name<E: Styled>(name: E) -> E {
    if !floating() {
        return name;
    }
    let t = t();
    name.border_0().bg(gpui_kit::transparent_black()).pt(px(t.space.sm)).h_auto().text_color(paint(t.text.primary))
}

/// What a pane waits for, in a quiet box; a coloured notice in Classic.
pub fn pane_hint<E: Styled>(note: E) -> E {
    if !floating() {
        return note;
    }
    let t = t();
    note.p(px(t.space.md)).rounded(px(t.radius.control)).border_color(gpui_kit::transparent_black()).bg(paint(t.button.secondary)).text_color(paint(t.text.secondary))
}

/// How far from a card's edge its lines end, and its texts stand.
pub(crate) fn line_side() -> gpui_kit::Pixels {
    px(t().row.side + t().space.sm)
}

/// How far in the name, the fields and the texts of a panel beside the rail start; Classic's `own`.
pub fn panel_side(own: f32) -> gpui_kit::Pixels {
    if floating() { line_side() } else { px(own) }
}

pub(crate) fn card_line() -> Div {
    line_between(line_side())
}

fn line_between(side: gpui_kit::Pixels) -> Div {
    div().absolute().left(side).right(side).h(px(t().size.border)).bg(paint(t().border.subtle))
}

/// The line along a card's left side, short of its corners.
pub(crate) fn card_side() -> Div {
    div().absolute().left_0().top(line_side()).bottom(line_side()).w(px(t().size.border)).bg(paint(t().border.subtle))
}

/// The line over a row that is as wide as its card: it ends short of the card's edges, Classic's `row` has its own from edge to edge.
pub fn line_over<E: Styled + ParentElement>(row: E) -> E {
    if floating() { row.border_t(px(0.)).child(card_line().top_0()) } else { row }
}

/// The line under such a row.
pub fn line_under<E: Styled + ParentElement>(row: E) -> E {
    if floating() { row.border_b(px(0.)).child(card_line().bottom_0()) } else { row }
}

/// [`line_over`] in a dialog that draws its own rows: from its title's room to the same on the right.
pub fn dialog_line_over<E: Styled + ParentElement>(row: E) -> E {
    if floating() { row.border_t(px(0.)).child(line_between(px(t().modal.left)).top_0()) } else { row }
}

/// The line under such a row.
pub fn dialog_line_under<E: Styled + ParentElement>(row: E) -> E {
    if floating() { row.border_b(px(0.)).child(line_between(px(t().modal.left)).bottom_0()) } else { row }
}

/// The bar of buttons at a pane's bottom.
pub fn page_foot<E: Styled + ParentElement>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    line_over(bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)))
}

/// A button behind a panel's field, that keeps its corner beside the panel's: as high as the field and as wide.
pub fn field_tool<E: Styled>(button: E, own: f32) -> E {
    if !floating() {
        return button.size(px(own));
    }
    let step = &t().size.md;
    button.flex().items_center().justify_center().size(px(step.height)).rounded(px(step.radius))
}

/// The room under a dialog's last field, on a body that has a menu's room already.
pub fn last_room(own: f32) -> Pixels {
    px(if floating() { t().form.pad - t().space.xs } else { own })
}

/// A dialog's last row, all of it to click: an item beside the dialog's lower corners.
pub fn foot_item<E: Styled + InteractiveElement>(row: E) -> E {
    if !floating() {
        return row;
    }
    let t = t();
    let (room, hover) = (px(t.form.pad), paint(t.state.hover));
    let row = row.h(px(t.size.md.height)).m(room).px(room).border(px(0.)).rounded(px(t.size.md.radius));
    row.hover(move |d| d.bg(hover))
}

/// The tables of a side panel, `left` px from its edge already: with the panel's margin on both sides. Classic's reach
/// its edges.
pub fn pane_tables<E: Styled>(tables: E, left: f32) -> E {
    let pad = t().form.pad;
    if floating() { tables.pl(px(pad - left)).pr(px(pad)) } else { tables }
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

/// The field a name in a list or on a tab turns into while it is renamed.
pub fn rename_box<E: Styled>(field: E) -> E {
    if floating() { field.rounded(px(t().radius.small)).border_color(paint(t().border.focus)) } else { field }
}

/// A short word or number set off beside a name, such as a part's state.
pub fn tag<E: Styled>(word: E) -> E {
    if !floating() {
        return word;
    }
    let t = t();
    word.px(px(t.space.xs + 2.)).rounded(px(t.radius.small)).bg(paint(t.button.secondary)).text_color(paint(t.text.secondary))
}

/// The cell of a table while its value is typed: its outline says enough.
pub fn cell_edit<E: Styled>(cell: E) -> E {
    if floating() { cell.shadow(Vec::new()).border_color(paint(t().border.focus)) } else { cell }
}

/// A value shown beside the pointer.
pub fn pointer_note<E: Styled>(note: E) -> E {
    if floating() { page_card(note).rounded(px(t().radius.small)).px(px(t().space.sm)) } else { note }
}

/// Where a dragged thing can be let go.
pub fn drop_zone<E: Styled>(zone: E) -> E {
    if floating() { zone.rounded(px(t().radius.control)) } else { zone }
}

/// A picture of a choice in a form.
pub fn preview_tile<E: Styled>(tile: E) -> E {
    if floating() { tile.rounded(px(t().radius.control)).border_color(paint(t().border.subtle)) } else { tile }
}
