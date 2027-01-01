//! Pieces of a studio's side panes that a screen lays out itself: laid over its own look, they leave Classic as it is.

use crate::split::{Whole, held, whole};
use crate::{Button, apart_across, apart_down, button_scale, floating, form_edge, group_box, side_button, key_fill, medium, menu_frame, modal, paint, shadow, spaced, t, text_line};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{BoxShadow, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, Stateful, Styled, div, hsla, point, px, relative, rgb};
use noshape_theme::{FieldStyle, TabStyle};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The row a pane's tabs stand in: Current document | Other documents.
pub fn page_tabs<E: Styled + InteractiveElement>(row: E) -> E {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return row;
    }
    let line = px(t.space.xxs);
    row.joined().w_auto().mx(px(t.space.sm)).my(px(t.space.xs)).py(line).px(line - crate::apart(0.)).gap_0().border_0().rounded(px(t.radius.control)).bg(paint(t.segment.track))
}

/// [`page_tabs`] whose names take two lines, `own` high in Classic, between the kinds a dialog lists, under its
/// [`document_row_over_line`]. What follows brings its own room above it ([`line_room`]).
pub fn kind_tabs<E: Styled + InteractiveElement>(row: E, own: f32) -> E {
    let row = page_tabs(row.h(crate::lg(own)));
    if floating() { row.rounded(px(t().size.lg.radius)).mx(px(crate::side_room(0.))).mt(line_room(0.)).mb(px(0.)) } else { row }
}

/// [`kind_tabs`] that take the height of their names in Classic, in a dialog whose settings start `side` from its rows' ends.
pub fn kind_tabs_at<E: Styled + InteractiveElement>(row: E, side: f32) -> E {
    if floating() { kind_tabs(row, 0.).mx(px(side)) } else { row }
}

/// One of [`kind_tabs`], a [`pane_tab`] already: names of two lines share the row evenly.
pub fn tall_tab<E: Styled>(tab: E) -> E {
    if floating() { tab.flex_1().rounded(px(t().size.lg.radius - t().space.xxs)) } else { tab }
}

/// A [`pane_tab`] whose name may take a second line: as wide as the ones beside it.
pub fn even_tab<E: Styled>(tab: E) -> E {
    if floating() { tab.flex_1() } else { tab }
}

/// The top of a pane, `own` high in Classic: it grows with the [`page_tabs`] in it, so what follows keeps off them.
pub fn pane_top<E: Styled>(top: E, own: f32) -> E {
    if floating() { top.min_h(px(own)) } else { top.h(px(own)) }
}

/// [`page_tabs`] of a side panel, `left` px from its edge already: as far from both edges as its tables.
pub fn side_tabs<E: Styled + InteractiveElement>(row: E, left: f32) -> E {
    let row = page_tabs(row);
    if floating() { row.ml(px(t().form.pad - left)) } else { row }
}

/// [`page_tabs`] in a dialog whose settings start `side` from its rows' ends.
pub fn tabs_at<E: Styled + InteractiveElement>(row: E, side: f32) -> E {
    let row = page_tabs(row);
    if floating() { row.mx(px(side)) } else { row }
}

/// [`tabs_at`] right under a dialog's title, in a body that keeps `above` there already.
pub fn first_tabs<E: Styled + InteractiveElement>(row: E, side: f32, above: Pixels) -> E {
    let row = tabs_at(row, side);
    if floating() { row.mt(line_room(0.) - above) } else { row }
}

/// [`page_tabs`] right under a side panel's name, in a body that keeps its sides and `above` already.
pub fn panel_tabs<E: Styled + InteractiveElement>(row: E, above: Pixels) -> E {
    let row = page_tabs(row);
    if floating() { row.mx_0().mt(line_room(0.) - above) } else { row }
}

/// [`tabs_at`] between the documents a dialog picks from: Current document | Other documents. What follows brings its own
/// room above it ([`line_room`]).
pub fn source_tabs<E: Styled + InteractiveElement>(row: E, side: f32) -> E {
    let row = tabs_at(row, side);
    if floating() { row.mt(line_room(0.)).mb(px(0.)).debug_selector(|| "source-tabs".into()) } else { row }
}

/// [`source_tabs`] as the first of a modal's settings, whose body keeps their room above it, inside the modal's line.
pub fn modal_source_tabs<E: Styled + InteractiveElement>(row: E) -> E {
    let row = source_tabs(row, 0.);
    if floating() { row.mt(px(-t().modal.top - t().size.border)) } else { row }
}

/// [`source_tabs`] under a line that stands above them already: a card's own, or one between two parts of a dialog.
pub fn source_tabs_under_line<E: Styled + InteractiveElement>(row: E, side: f32) -> E {
    let row = source_tabs(row, side);
    if floating() { row.mt(line_room(0.) - px(t().size.border)) } else { row }
}

/// The room a dialog's row keeps from a line, or from the [`source_tabs`] above it; Classic's `own`.
pub fn line_room(own: f32) -> gpui_kit::Pixels {
    if floating() { px(t().space.sm) } else { crate::spaced(own) }
}

/// A picker's search field under its [`source_tabs`]: in Classic a row `own` high with `under` below the field.
pub fn library_search(row: Div, own: f32, under: f32) -> Div {
    let space = &t().space;
    let row = row.flex_none().px(crate::spaced(6.));
    if floating() { row.pt(line_room(0.)).pb(px(space.xs)) } else { row.h(px(own)).pt(px(space.xs)).pb(px(under)) }
}

/// Where the list of what a [`search_row`]'s field found starts in the row's column.
pub fn search_list_top(own: f32) -> gpui_kit::Pixels {
    let t = t();
    if floating() { line_room(0.) + px(t.size.control + t.space.xs) } else { px(own) }
}

/// A dialog's row that names the open document, under its [`source_tabs`].
pub fn document_row(row: Div) -> Div {
    if floating() { row.h_auto().pt(line_room(0.)).pb(px(0.)) } else { row }
}

/// [`document_row`] over a line as wide as the fields, which start `side` from the row's ends.
pub fn document_row_over_line(row: Div, side: f32, own: impl Into<Hsla>) -> Div {
    if !floating() {
        return crate::line_below(row, own);
    }
    document_row(row).pb(line_room(0.)).child(line_between(px(side)).bottom_0())
}

/// [`document_row`] under such a line.
pub fn document_row_under_line(row: Div, side: f32, own: impl Into<Hsla>) -> Div {
    if !floating() {
        return crate::line_above(row, own);
    }
    document_row(row).px(px(side)).mt(line_room(0.)).child(line_between(px(side)).top_0())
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

/// The name in a panel's tab, cut with "…" where the panel is too narrow for it: a tab that `keeps` its width isn't.
pub fn tab_label(tab: Stateful<Div>, label: &'static str, keeps: bool) -> Stateful<Div> {
    tab.min_w_0().when(keeps, |d| d.flex_shrink_0()).child(cut_label(label))
}

/// The name in a button that gives up its room (`min_w_0`) in a narrow panel: cut with "…".
pub fn cut_label(label: &'static str) -> Div {
    div().min_w_0().truncate().child(label)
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
        .flex_auto()
        .min_w_0()
        .h_full()
        .min_h(px(t.size.control_small))
        .items_center()
        .justify_center()
        .py_0()
        .px(px(t.space.sm) + crate::apart(0.))
        .border_0()
        .rounded(px(t.radius.control - t.space.xxs))
        .line_height(relative(t.font.line.normal))
        .font_weight(medium())
        .text_color(paint(if on { t.text.primary } else { t.text.secondary }))
        .when(on, |d| d.bg(paint(t.segment.thumb)).shadow(shadow(|s| &s.control)))
        .when(!on, |d| d.hover(move |d| d.bg(hover)))
}

/// A [`pane_tab`] as wide as its `name`, on one line, where the names beside it differ in length.
pub fn named_tab(tab: Stateful<Div>, on: bool, name: &'static str) -> Stateful<Div> {
    let tab = pane_tab(tab, on);
    if !floating() {
        return tab.child(name);
    }
    tab.text_size(px(t().font.size.label)).child(div().min_w_0().truncate().child(name))
}

/// The width of a dialog with three [`named_tab`]s in its [`source_tabs`], `own` at least, `left` px from the start of an
/// area `area` px wide: it stays inside. Classic's `own`.
pub fn sources_width(own: Pixels, left: Pixels, area: Pixels) -> Pixels {
    if floating() { crate::length::form().min(area - left - px(t().shell.gap)).max(own) } else { own }
}

/// A filter or switch of a pane, `on` while it holds.
pub fn page_toggle(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return cell;
    }
    button_scale(cell.rounded(px(t.radius.control))).shadow(Vec::new()).border_color(gpui_kit::transparent_black()).when(on, |d| d.bg(paint(t.shell.rail_on)))
}

/// A toggle over a list (Search history, the tab manager). Classic's: 30x30, pressed in while `on` (live documents/118).
pub fn icon_toggle(id: &'static str, icon: impl IntoElement, on: bool) -> Stateful<Div> {
    let pressed = BoxShadow { color: hsla(0., 0., 0., 0.247), offset: point(px(0.), px(1.)), blur_radius: px(1.), spread_radius: px(0.), inset: true };
    let cell = div().id(id).size(crate::item_height(30.)).flex_none().flex().items_center().justify_center().rounded(px(t().radius.control)).cursor_pointer();
    let cell = cell.when(on, |d| d.bg(rgb(0xeaeaea)).shadow(vec![pressed]));
    page_toggle(cell, on).when(!on, |d| d.hover(|d| d.bg(rgb(0xeaeaea)))).child(icon)
}

/// A toggle of a panel's header that Classic leaves bare, `on` while it holds: like the [`icon_toggle`]s beside it.
pub fn bare_toggle(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
    if !floating() {
        return cell;
    }
    let hover = paint(t().state.hover);
    let cell = cell.size(crate::item_height(30.)).flex_none().flex().items_center().justify_center();
    page_toggle(cell, on).when(!on, |d| d.hover(move |d| d.bg(hover)))
}

/// From one [`icon_toggle`] to the next in a joined row.
pub fn toggle_gap(own: f32) -> Pixels {
    if floating() { px(t().size.item_gap) } else { crate::spaced(own) }
}

/// The letter or picture on a button that Classic draws in `own`: the colour of the text beside it.
pub fn tool_ink(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().text.primary) } else { own.into() }
}

/// One of a few pictures to choose from, `on` when chosen.
pub fn page_tile(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
    answering(still_tile(cell, on), on)
}

/// What is one click as a whole, a little stronger than its own fill under the pointer; not while it `stands` lit.
pub fn answering<E: InteractiveElement + Styled>(mut cell: E, stands: bool) -> E {
    if !floating() || stands {
        return cell;
    }
    let fill = pointed_fill(&mut cell);
    cell.hover(move |d| d.bg(fill))
}

/// [`answering`] for a part of the click target `group`, wherever in it the pointer is.
pub fn answering_with(mut cell: Stateful<Div>, group: &'static str, stands: bool) -> Stateful<Div> {
    if !floating() || stands {
        return cell;
    }
    let fill = pointed_fill(&mut cell);
    cell.hover(move |d| d.bg(fill)).group_hover(group, move |d| d.bg(fill))
}

fn pointed_fill(cell: &mut impl Styled) -> Hsla {
    let hover = paint(t().state.hover);
    let own = cell.style().background.as_ref().and_then(|fill| fill.color().and_then(|fill| fill.as_solid()));
    own.filter(|own| own.a > 0.).map_or(hover, |own| own.blend(hover))
}

/// A [`page_tile`] that can't be chosen now.
pub fn still_tile(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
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
    let button = if plain { button.bg(paint(crate::button_fill())) } else { button };
    button_scale(button).border_color(line.unwrap_or_else(gpui_kit::transparent_black))
}

/// A [`pane_button`] that stays pressed in while `on`.
pub fn pane_switch<E: Styled>(button: E, on: bool) -> E {
    let button = pane_button(button);
    if on && floating() { button.bg(paint(t().shell.rail_on)) } else { button }
}

/// A [`pane_switch`] that is a button: while it is off, it changes under the pointer.
pub fn pane_toggle(button: Stateful<Div>, on: bool) -> Stateful<Div> {
    if on { pane_switch(button, true) } else { pane_push(button, true) }
}

/// A [`pane_button`] that changes under the pointer while it `answers` (can be used); one that is on or off is a
/// [`pane_toggle`]. Classic's don't.
pub fn pane_push(button: Stateful<Div>, answers: bool) -> Stateful<Div> {
    let button = pane_button(button);
    if !floating() || !answers {
        return button;
    }
    let look = &t().button;
    let hover = paint(look.secondary_hover.over(look.secondary));
    button.hover(move |d| d.bg(hover))
}

/// [`pane_push`] of a kit button, which keeps its colours under the pointer itself.
pub fn pane_press(button: Button) -> Button {
    let button = pane_button(button);
    if !floating() {
        return button;
    }
    let look = &t().button;
    button.answer(paint(look.secondary_hover.over(look.secondary)), paint(t().state.pressed.over(look.secondary)))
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
    option.when(on, |d| crate::chosen_row(d, fill).text_color(paint(t.text.selected))).when(!on, |d| d.hover(move |d| d.bg(hover)))
}

/// A square cell whose fill keeps off its neighbours' on both sides: wider by that much, so that the fill is the square.
fn square_shape(mut cell: Stateful<Div>) -> Stateful<Div> {
    let size = &cell.style().size;
    let square = size.width.is_some() && size.width == size.height;
    if floating() && square { cell.w(px(t().size.control) + crate::apart(0.) * 2.).h(px(t().size.control)) } else { cell }
}

/// Where a row of [`pane_tool`]s starts whose first fill stands `side` in.
pub fn tools_side(side: Pixels) -> Pixels {
    if floating() { side - crate::apart(0.) } else { side }
}

/// A tool of a bar a screen draws itself, `on` while what it opens is there; `own` is either fill in Classic.
pub fn pane_tool(cell: Stateful<Div>, on: bool, own: impl Into<Hsla>) -> Stateful<Div> {
    let own = own.into();
    let [lit, hover] = if floating() { [t().shell.rail_on, t().state.hover].map(paint) } else { [own; 2] };
    apart_across(square_shape(cell), 0.).when(on, |d| d.bg(lit)).when(!on || !floating(), |d| d.hover(move |d| d.bg(hover)))
}

/// A button that is only an icon, bare until the pointer or `on` fills it, usable while `can`: a square of the nearest step, its own
/// size with `own`'s chosen and hover fills in Classic.
pub fn icon_tool(button: Stateful<Div>, can: bool, on: bool, own: [impl Into<Hsla>; 2]) -> Stateful<Div> {
    let own = own.map(Into::into);
    let [chosen, hover] = if floating() { [t().shell.rail_on, t().state.hover].map(paint) } else { own };
    let mut button = crate::button_scale(button.flex().items_center().justify_center());
    if floating() {
        button = button.flex_none();
        let style = button.style();
        style.size.width = style.size.height;
    }
    button.when(on, |d| d.bg(chosen)).when(can, |d| d.cursor_pointer()).when(can && (!on || !floating()), |d| d.hover(move |d| d.bg(hover)))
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
    if !floating() {
        return field;
    }
    // At rest it is filled as every other field.
    let (side, end) = pick_room();
    let field = group_box(field, active, active, false).min_h(px(t().size.control)).content_center().px(px(side)).py(px(end));
    if active { field } else { field.border_color(gpui_kit::transparent_black()).bg(paint(t().surface.control)) }
}

/// Beside the lines of text of a card whose fields stand nearer to its edge: none in Classic.
pub fn beside_search() -> Pixels {
    let t = t();
    px(if floating() { t.shell.side - t.form.pad } else { 0. })
}

/// A pick listed in a [`pane_picks`].
pub fn pane_pick<E: Styled>(pick: E) -> E {
    if !floating() {
        return pick;
    }
    let t = t();
    let (side, end) = pick_room();
    let out = px(end - side);
    let pick = pick.h(px(t.size.control_small)).flex_none().ml(out).mr(out).pl(px(side - end)).pr(px(t.space.xs));
    pick.rounded(px(t.radius.small)).bg(paint(t.accent.soft)).text_size(px(t.font.size.body)).text_color(paint(t.text.selected))
}

/// [`crate::name_beside`] before a [`pane_pick`] in the same line, which reaches out to the field's sides.
pub fn name_before_pick(name: Div, gap: Pixels) -> Div {
    let (side, end) = pick_room();
    if floating() { crate::name_beside(name, gap + px(end - side)).truncate() } else { name }
}

/// The room beside the text of a [`pane_picks`], where every other field's starts, and around its picks.
fn pick_room() -> (f32, f32) {
    let t = t();
    (t.select.left, t.space.xxs - t.size.border)
}

/// What a [`pane_picks`] asks for, on a line above its picks.
pub fn picks_hint(name: Div) -> Div {
    if floating() { name.h(px(t().size.control_small)).flex().flex_none().items_center() } else { name }
}

/// The words in a [`pane_picks`] that may take several lines: as far from its edges as the words of one line.
pub fn picks_words(words: Div) -> Div {
    if !floating() {
        return words;
    }
    let (t, line) = (t(), text_line(16.));
    let room = (px(t.size.control) - line) / 2. - px(pick_room().1 + t.size.border);
    words.py(room.max(px(0.))).line_height(line)
}

/// A box that takes picks around lines and fields that bring their own room.
pub fn pane_group<E: Styled>(group: E, active: bool) -> E {
    if floating() { pane_picks(group, active).px(px(0.)).py(px(0.)) } else { group }
}

/// A [`pane_group`] around `rows` made of [`pane_line`]s from side to side: as round as they are and the room around them.
pub fn pane_rows(group: Div, active: bool, rows: impl Styled + IntoElement) -> Div {
    if !floating() {
        return group.child(rows);
    }
    let t = t();
    // The rows' own room starts at the box's edge, its line included.
    let rows = rows.mx(px(-t.size.border));
    crate::form::round_list(pane_group(group, active)).child(rows)
}

/// A field of a dialog's line that holds at most one [`pane_pick`], in the look of a [`line_box`](crate::line_box) in Classic.
pub fn pick_line<E: Styled>(field: E) -> E {
    if floating() { pane_picks(field, false).h(px(t().size.control)).text_size(px(t().font.size.body)) } else { crate::line_box(field) }
}

/// The small switch beside a panel's field, such as Opposite direction.
pub fn pane_flip(button: Stateful<Div>, on: bool) -> Stateful<Div> {
    if floating() { side_button(button, on, false) } else { button }
}

/// A line of a list a screen draws itself, chosen (`on`) or under the pointer (`free` while nothing else fills it), in
/// `own`'s two fills in Classic. Rounded fills need no line between them.
pub fn pane_line(line: Stateful<Div>, on: bool, free: bool, own: [impl Into<Hsla>; 2]) -> Stateful<Div> {
    let own = own.map(Into::into);
    let [chosen, hover] = own;
    let hover = if floating() { paint(t().row.hover) } else { hover };
    let line = if floating() { line.border_color(gpui_kit::transparent_black()) } else { line };
    crate::list_item(crate::row_scale(line)).when(on && free, |d| crate::chosen_row(d, chosen)).when(on && !free, |d| d.bg(crate::chosen(chosen))).when(free && !on, |d| d.hover(move |d| d.bg(hover)))
}

/// A [`pane_line`] of a list that fills its [`pane_side`] or [`side_panel`](crate::side_panel): its fill stands as far from
/// the card's edges as in the list beside the rail.
pub fn side_line<E: Styled>(line: E) -> E {
    if floating() { line.shape_inset(px(t().shell.list_side), crate::apart(0.)) } else { line }
}

/// Where the texts of a panel with [`side_line`]s start, inside their fills and above them; Classic's `own`.
pub fn side_text(own: f32) -> gpui_kit::Pixels {
    px(if floating() { t().shell.list_side + t().space.sm } else { own })
}

/// How far in everything else of such a panel stands that is as wide as its list: fields, a switch's row; Classic's `own`.
pub fn side_edge(own: f32) -> gpui_kit::Pixels {
    px(if floating() { t().shell.list_side } else { own })
}

/// The line over a row of such a panel, as wide as the list's rows; Classic's `row` has its own from edge to edge.
pub fn side_line_over<E: Styled + ParentElement>(row: E) -> E {
    if floating() { row.border_t(px(0.)).child(line_between(side_edge(0.)).top_0()) } else { row }
}

/// The line under such a row.
pub fn side_line_under<E: Styled + ParentElement>(row: E) -> E {
    if floating() { row.border_b(px(0.)).child(line_between(side_edge(0.)).bottom_0()) } else { row }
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
pub fn page_swatch<E: Styled>(swatch: E, hex: u32) -> E {
    let mut swatch = swatch.bg(paint(noshape_theme::Color::rgb(hex)));
    if !floating() {
        return swatch;
    }
    let t = t();
    let line = swatch.style().border_color.filter(|line| line.s > 0.25);
    let edge = line.unwrap_or_else(|| paint(t.border.control));
    let corner = if crate::own_height(&mut swatch).is_some_and(|h| h >= t.size.control) { t.radius.control } else { t.radius.small };
    swatch.rounded(px(corner)).border(px(t.size.border)).border_color(edge)
}

/// A [`page_swatch`] that is a button: its line is stronger under the pointer.
pub fn swatch_button(swatch: Stateful<Div>, hex: u32) -> Stateful<Div> {
    let swatch = page_swatch(swatch, hex);
    let line = paint(t().text.primary);
    if floating() { swatch.hover(move |d| d.border_color(line)) } else { swatch }
}

/// A menu or list of choices with a screen's own box: its lines are [`crate::list_item`]s.
pub fn page_menu<E: Styled + InteractiveElement>(frame: E) -> E {
    if floating() { menu_frame(frame).px_0().border(px(t().size.border)) } else { frame }
}

/// Beside a [`toggle`](crate::toggle()) that is a line of a [`page_menu`].
pub fn menu_side() -> gpui_kit::Pixels {
    px(if floating() { t().menu.inset - t().size.border } else { 0. })
}

/// Beside the text of a [`menu_row`](crate::menu_row), which begins where every menu's names do.
pub fn menu_text_side(own: f32) -> gpui_kit::Pixels {
    if floating() { menu_side() + px(t().size.md.side) } else { px(own) }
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
pub fn page_dialog<E: Styled + InteractiveElement>(frame: E) -> E {
    if floating() { form_edge(frame) } else { frame.shares_rows() }
}

/// A bar over the middle of the graphics area, `width` wide in Classic; `marked` while it says something to notice.
pub fn scene_bar(bar: Stateful<Div>, width: f32, marked: bool) -> Stateful<Div> {
    if !floating() {
        return bar.w(crate::text_width(width));
    }
    let t = t();
    let fill = if marked { t.warning.soft.over(t.form.fill) } else { t.form.fill };
    form_edge(bar).bg(paint(fill)).min_w(px(width)).mt(px(t.form.top)).p(px(t.form.pad)).gap(px(t.form.gap))
}

/// The room Classic keeps at the sides of a [`scene_bar`]'s rows; the card has its own.
pub fn bar_side(own: f32) -> Pixels {
    if floating() { px(0.) } else { crate::spaced(own) }
}

/// A small card beside the feature list whose settings Classic sets flush with its edge, at a height of its own. Its last line leaves the room below.
pub fn page_flyout<E: Styled + InteractiveElement>(card: E) -> E {
    let card = form_edge(card);
    if floating() { card.h_auto() } else { card }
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

/// A name of its own for each note, so that two on a page are told apart.
fn note_name() -> String {
    static DRAWN: AtomicUsize = AtomicUsize::new(0);
    format!("note-box-{}", DRAWN.fetch_add(1, Ordering::Relaxed))
}

/// A [`page_notice`] of whole sentences in a panel, dialog or page: one room and text for all of them. Called after its own.
pub fn note_box<E: Styled + InteractiveElement>(note: E) -> E {
    if !floating() {
        return note;
    }
    let t = t();
    // One line of it is a large item's height.
    let over = ((t.size.lg.height - t.font.size.body * t.font.line.normal) / 2. - t.size.border).round();
    page_notice(note.debug_selector(note_name).px(px(t.space.md)).py(px(over))).text_size(px(t.font.size.body)).line_height(relative(t.font.line.normal))
}

/// [`note_box`] in a side panel: as far from both edges as its tables.
pub fn side_note<E: Styled + InteractiveElement>(note: E) -> E {
    if floating() { note_box(note).mx(px(t().form.pad)) } else { note }
}

/// What went wrong, in a line of a list or form.
pub fn pane_error<E: Styled>(line: E) -> E {
    if !floating() {
        return line;
    }
    let t = t();
    line.px(px(t.space.sm)).py(px(t.space.xs)).rounded(px(t.radius.control)).bg(paint(t.danger.soft)).text_size(px(t.font.size.body)).text_color(paint(t.danger.text))
}

/// A key named in a screen's text: as wide as its name, however little room its line has.
pub fn key_chip<E: Styled>(key: E) -> E {
    let key = key.flex_none();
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

/// [`table_title`] in a panel wider than its table: without a line; the table's first row draws it ([`table_top`]).
pub fn table_name<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)).px(px(0.))
}

/// The first row of a table under its [`table_name`]: as wide as its cells, with the table's top line, so every line
/// ends where the table does.
pub fn table_top<E: Styled>(row: E) -> E {
    if !floating() {
        return row;
    }
    row.flex_none().self_start().border_t(px(t().size.border))
}

/// The bar of buttons over a table that stands free in its pane: no line of its own, the table begins under it with one
/// ([`table_top`]).
pub fn table_bar<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)).mb(px(t().space.sm))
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
    pane_round(panel).bg(paint(t().surface.panel)).border_l_0().mr(px(pane_margin())).shadow(shadow(|s| &s.panel))
}

/// What stands in a [`pane_side`] with a ground of its own, round where the pane is.
pub fn pane_round<E: Styled>(panel: E) -> E {
    if floating() { panel.rounded(px(t().radius.panel)) } else { panel }
}

/// The room between a [`pane_side`] and the window's edge.
pub fn pane_margin() -> f32 {
    if floating() { t().shell.side } else { 0. }
}

/// A list of rows in a [`pane_side`]: their fills stand as far inside it as in the list beside the rail.
pub fn pane_list<E: Styled>(list: E) -> E {
    if floating() { list.px(px(t().shell.list_side)) } else { list }
}

/// A dialog beside a [`pane_side`], as far from it as the dialogs at the left are from the list.
pub fn beside_pane<E: Styled>(dialog: E) -> E {
    if floating() { dialog.top(px(0.)).right(px(t().shell.gap)) } else { dialog }
}

/// How far from a side panel's row a dialog opens beside it: clear of the panel, as [`beside_pane`]'s.
pub fn beside_row() -> Pixels {
    px(if floating() { t().form.pad + t().shell.gap } else { 0. })
}

/// A pane's name standing alone: no underline, as there is no other tab beside it.
pub fn page_title<E: Styled>(title: E) -> E {
    if floating() { panel_name(title.border_color(gpui_kit::transparent_black())) } else { title }
}

/// Every side panel's name reads as a dialog's title.
fn panel_name<E: Styled>(name: E) -> E {
    let t = t();
    name.text_size(px(t.form.header.size)).font_weight(gpui_kit::FontWeight(t.form.header.weight)).text_color(paint(t.text.primary))
}

/// The name of a list that Classic sets larger than the other panels' and in the middle: at the left as every other name.
pub fn centred_title(name: Div) -> Div {
    if !floating() {
        return name;
    }
    panel_name(name.text_left())
}

/// The bar of a [`centred_title`] that stands in its middle in Classic.
pub fn centred(bar: Div) -> Div {
    if floating() { bar.items_center().pt(px(0.)).pl(panel_side(0.)) } else { bar.justify_center() }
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

/// [`boxed_pane_name`] of a pane whose content already starts `left` px from its edge.
pub fn pane_name_in<E: Styled>(title: E, left: f32) -> E {
    if floating() { boxed_pane_name(title).pl(px(t().form.pad + t().form.text_inset - left)) } else { title }
}

/// A pane's name level with the small tool in the pane's corner ([`crate::corner_room`] from its top), in a bar that keeps
/// `above` over it already. The bar ends where one without a tool does.
pub fn name_by_tool<E: Styled>(title: E, above: f32) -> E {
    if !floating() {
        return title;
    }
    let (height, down) = (crate::sm(0.), px(crate::corner_room(0.)) - spaced(above));
    title.h(height).mt(down).mb(crate::md(0.) - height - down).border_b_0()
}

/// [`pane_name`] of a pane whose rows start with a box at its side: further in than the box, as the rows' own names.
pub fn tree_pane_name<E: Styled>(title: E) -> E {
    if floating() { pane_name(title).pl(px(t().space.md + t().form.text_inset)) } else { title }
}

/// [`pane_name`] over boxes as [`side_note`]'s: inside them as a form's texts.
pub fn boxed_pane_name<E: Styled>(title: E) -> E {
    if floating() { pane_name(title).pl(px(t().form.pad + t().form.text_inset)) } else { title }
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

/// Beside a text in a card that has `own` there in Classic: it starts where the card's lines do.
pub fn card_side_room(own: f32) -> gpui_kit::Pixels {
    if floating() { line_side() } else { px(own) }
}

/// [`card_side_room`] in a [`crate::popup_bar`], which keeps the room of its fields and buttons.
pub fn bar_text_room(own: f32) -> gpui_kit::Pixels {
    if floating() { line_side() - px(t().form.pad) } else { px(own) }
}

/// How far from a card's edge its lines end, and its texts stand.
pub(crate) fn line_side() -> gpui_kit::Pixels {
    px(t().row.side + t().space.sm)
}

/// How far in the name and the fields of a panel beside the rail start, and how far from its edge the fields end; Classic's `own`.
pub fn panel_side(own: f32) -> gpui_kit::Pixels {
    if floating() { line_side() } else { px(own) }
}

/// How far in the bare texts of such a panel start: as far as the label of a switch, further in than the row that lights up.
pub fn panel_text(own: f32) -> gpui_kit::Pixels {
    if floating() { line_side() + crate::text_inset() } else { px(own) }
}

/// How far in the fills of a list's rows start, and a search field over them; Classic's `own`.
pub fn row_side(own: f32) -> f32 {
    if floating() { t().row.side } else { own }
}

/// The room between a search field and the rows under it; Classic has none.
pub fn above_rows() -> gpui_kit::Pixels {
    px(if floating() { t().space.sm } else { 0. })
}

/// The room between a line and the rows under it, whose own half gap is part of it; Classic has none.
pub fn under_line() -> gpui_kit::Pixels {
    px(if floating() { t().space.xs - t().size.item_gap / 2. } else { 0. })
}

pub(crate) fn card_line() -> Div {
    line_between(line_side())
}

/// The header of a part that folds in a panel as wide as its card: a line above it, short of the card's edges, and its
/// arrow under the panel's name. Classic's `bar` is a band from edge to edge.
pub fn pane_fold<E: Styled + ParentElement>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    let bar = bar.relative().px(line_side()).text_size(px(t().font.size.body));
    bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)).child(line_between(line_side()).top_0())
}

/// A [`pane_fold`] that folds: it lights up as a whole.
pub fn pane_fold_row(bar: Stateful<Div>) -> Stateful<Div> {
    lined_row(pane_fold(bar))
}

/// A row beside a line of its card that takes the click as a whole: what lights up is as high as a list's row and stays
/// clear of the line; Classic keeps the row as it came.
pub fn lined_row(row: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    let (t, room) = (t(), px(t().space.xs));
    crate::lit(row.h(px(t.size.row) + room * 2.).rounded(px(t.size.md.radius)).shape_inset(px(t.row.side), room))
}

pub(crate) fn line_between(side: gpui_kit::Pixels) -> Div {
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

/// [`page_foot`] in a dialog of settings: its line is as wide as the fields.
pub fn settings_foot<E: Styled + ParentElement>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    let bar = bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.));
    bar.child(line_between(px(crate::form::side_room(0.))).top_0())
}

/// The row of a picker's plain main button (Select, Upload), in the new look under what scrolls.
pub fn picker_foot<E: IntoElement>(button: E) -> Div {
    let row = div().flex().items_center().debug_selector(|| "main-button of a picker".into()).flex_none().justify_center();
    if floating() { row.p(crate::spaced(8.)).child(button) } else { row.pb(crate::spaced(6.)).child(button) }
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

/// A part of a side panel that Classic draws over the room beside it, `own` px, up to the panel's edge: in the new look
/// the panel's [`pane_tables`] room is beside everything in it.
pub fn pane_flush<E: Styled>(part: E, own: f32) -> E {
    if floating() { part } else { part.mx(crate::spaced(-own)) }
}

/// [`page_foot`] of a side panel, `left` px from its edge already: its line and its buttons end where the tables do.
pub fn tables_foot<E: Styled + ParentElement>(bar: E, left: f32) -> E {
    if !floating() {
        return bar;
    }
    let line = line_between(px(t().form.pad)).left(px(t().form.pad - left)).top_0().debug_selector(|| "tables-foot-line".into());
    pane_tables(bar.bg(gpui_kit::transparent_black()).shadow(Vec::new()).border(px(0.)), left).child(line)
}

/// The first row of a table that is at least as wide as its panel.
pub fn wide_row<E: Styled>(row: E) -> E {
    if floating() { row.min_w_full() } else { row }
}

/// A cell of such a table's last column, `own` px wide, or what holds one: it takes the room the others leave.
pub fn last_cell<E: Styled>(cell: E, own: f32) -> E {
    if !floating() {
        return cell;
    }
    cell.w_full().min_w(px(own)).flex_basis(px(own)).flex_grow(1.).flex_shrink_0()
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

/// How far a feature's rename field goes over its row's right padding: to the list's edge, or in the new look to 2 px
/// before the row's end.
pub fn rename_over() -> Pixels {
    spaced(if floating() { -9. } else { -16. })
}

/// A short word or number set off beside a name, such as a part's state.
pub fn tag<E: Styled>(word: E) -> E {
    if !floating() {
        return word;
    }
    let t = t();
    word.px(px(t.space.xs + 2.)).rounded(px(t.size.xs.radius)).bg(paint(t.button.secondary)).text_color(paint(t.text.secondary))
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

/// The preview of the picked row under a panel's list: as far from the card's edge as the rows' fills, its name under theirs.
pub fn preview_box<E: Styled>(preview: E) -> E {
    let t = t();
    if floating() { preview.mt(px(t.space.xs)).mx(px(t.space.xs)).px(px(t.space.sm)).rounded(px(t.radius.control)) } else { preview }
}

/// The lines of a picture drawn by a screen; Classic's are black.
pub fn picture_ink() -> Hsla {
    if floating() { paint(t().text.primary) } else { gpui_kit::black() }
}

/// The room between a list that scrolls and the line under it, after its last row.
pub fn scroll_end() -> Option<Div> {
    floating().then(|| div().h(px(t().space.sm)).flex_none())
}

/// A picture of a choice in a form.
pub fn preview_tile<E: Styled>(tile: E) -> E {
    if floating() { tile.rounded(px(t().radius.control)).border_color(paint(t().border.subtle)) } else { tile }
}
