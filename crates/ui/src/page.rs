use crate::{badge, floating, list_item, paint, room, select_box, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, App, Bounds, Div, FontWeight, InteractiveElement, IntoElement, ParentElement as _, PathBuilder, Pixels, Stateful, Styled, Window, canvas, div, point, px};
use noshape_theme::Color;

// A page of settings ("My account"): Classic gets each part back as it was.

/// The window behind the page.
pub fn page_ground<E: Styled>(page: E) -> E {
    if floating() { page.bg(paint(t().start.bar)) } else { page }
}

/// The line over the page that says where one is.
pub fn page_bar<E: Styled>(bar: E) -> E {
    if !floating() {
        return bar;
    }
    let s = &t().start;
    bar.h(px(s.nav.height + t().space.lg)).pl(px(s.nav.side + s.nav.inset)).gap(px(t().space.xs)).border_b(px(0.)).text_size(px(s.title))
}

/// The places at the page's left.
pub fn page_side<E: Styled>(side: E) -> E {
    if floating() { side.pt(px(0.)).gap(px(t().space.xxs)).border_r(px(0.)) } else { side }
}

/// The sheet the settings stand on.
pub fn page_sheet<E: Styled>(sheet: E) -> E {
    if !floating() {
        return sheet;
    }
    let s = &t().start;
    sheet.pt(px(t().space.lg)).bg(paint(s.page)).rounded(px(s.page_radius)).border(px(t().size.border)).border_color(paint(s.page_line)).shadow(shadow(|s| &s.panel))
}

/// The room between the sheet and the window's edge.
pub fn page_room<E: Styled>(around: E) -> E {
    if floating() { around.pr(px(t().shell.side)).pb(px(t().shell.side)) } else { around }
}

/// The [`page_sheet`] of a window without places at its left: as far from the window's edge on all three sides.
pub fn page_alone<E: Styled>(sheet: E) -> E {
    if !floating() {
        return sheet;
    }
    let gap = px(t().shell.side);
    page_sheet(sheet).pt(px(0.)).mx(gap).mb(gap).overflow_hidden()
}

/// The line of a section's name.
pub fn page_section<E: Styled + InteractiveElement>(line: E) -> E {
    let line = line.row_break();
    if floating() { line.border_b(px(0.)) } else { line }
}

/// A section's name.
pub fn page_section_name<E: Styled>(name: E) -> E {
    if !floating() {
        return name;
    }
    bare_text(name).text_size(px(t().start.title)).font_weight(FontWeight(t().start.title_weight)).text_color(paint(t().text.primary))
}

/// The room above or below a section's name, `own` in Classic.
pub fn section_gap(own: f32) -> Pixels {
    px(if floating() { t().space.xl + t().space.lg } else { own })
}

/// The room above the button that ends a section, `own` in Classic.
pub fn section_foot(own: f32) -> Pixels {
    px(if floating() { t().space.xl } else { own })
}

/// [`room`] behind a cell's own line, which the rows under it don't have.
pub fn after_line(own: f32) -> Pixels {
    room(own) - px(if floating() { t().size.border } else { 0. })
}

/// The mark in the corner of a changed field; the new look's follows the field's round corner. `own` in Classic.
pub fn field_mark(own: impl IntoElement) -> AnyElement {
    if !floating() {
        return own.into_any_element();
    }
    corner_mark(t().warning.fill, t().size.border)
}

/// The [`field_mark`] over the corner of a whole field, row or switch row, clear of its text. `own` in Classic.
pub fn edited_mark(own: impl IntoElement) -> AnyElement {
    if floating() { corner_mark(t().warning.fill, 0.) } else { own.into_any_element() }
}

/// The [`field_mark`] in the corner of an item's picture: `new`, or there with another item.
pub fn picture_mark(new: bool) -> AnyElement {
    corner_mark(if new { t().warning.fill } else { t().border.related }, 0.)
}

fn corner_mark(color: Color, line: f32) -> AnyElement {
    let (color, round, line) = (paint(color), px(t().radius.control), px(line));
    let side = round + px(t().space.xs);
    let draw = move |bounds: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
        let at = |x: Pixels, y: Pixels| bounds.origin + point(x, y);
        let mut mark = PathBuilder::fill();
        mark.move_to(at(px(0.), side));
        mark.line_to(at(px(0.), round));
        mark.arc_to(point(round, round), px(0.), false, true, at(round, px(0.)));
        mark.line_to(at(side, px(0.)));
        mark.close();
        if let Ok(mark) = mark.build() {
            window.paint_path(mark, color);
        }
    };
    canvas(|_, _, _| (), draw).absolute().top(-line).left(-line).size(side).into_any_element()
}

/// The height, side room and text of every button of the new look; Classic's buttons have their own.
pub fn button_size<E: Styled>(button: E) -> E {
    if !floating() {
        return button;
    }
    let t = t();
    button.h(px(t.button.height)).px(px(t.button.padding)).flex().items_center().rounded(px(t.radius.control)).text_size(px(t.font.size.body)).font_weight(FontWeight(t.button.weight))
}

/// The page's main button, e.g. "Save … settings".
pub fn page_button(button: Stateful<Div>, enabled: bool) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.action.hover);
    let button = button_size(button);
    if enabled {
        return button.cursor_pointer().bg(paint(t.action.fill)).text_color(paint(t.action.text)).hover(move |d| d.bg(hover));
    }
    button.bg(paint(t.button.off.over(t.surface.panel))).text_color(paint(t.button.off_text))
}

/// A small button in a row of the page ("Edit", "Remove").
pub fn page_row_button(button: Stateful<Div>) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.button.secondary_hover);
    button
        .h(px(t.size.row))
        .px(px(t.space.sm))
        .flex()
        .items_center()
        .rounded(px(t.radius.control))
        .cursor_pointer()
        .bg(paint(t.button.secondary))
        .text_size(px(t.font.size.label))
        .font_weight(FontWeight(t.button.weight))
        .text_color(paint(t.text.primary))
        .hover(move |d| d.bg(hover))
}

/// A field that opens a list. It keeps its width.
pub fn page_select(field: Stateful<Div>, width: f32, open: bool) -> Stateful<Div> {
    if !floating() {
        return field;
    }
    select_box(field, false).w(px(width)).when(open, |d| d.border_color(paint(t().select.focus)))
}

/// The frame of a text box drawn by hand, a dialog's too.
pub fn page_input<E: Styled>(frame: E, invalid: bool) -> E {
    if !floating() {
        return frame;
    }
    let t = t();
    let line = if invalid { paint(t.danger.text) } else { gpui_kit::transparent_black() };
    frame.rounded(px(t.radius.control)).bg(paint(t.surface.control)).border_color(line)
}

/// A framed list, box or table on the page.
pub fn page_box<E: Styled>(list: E) -> E {
    if floating() { list.border_color(paint(t().border.subtle)).rounded(px(t().radius.control)) } else { list }
}

/// The lines of a table on the page.
pub fn page_line<E: Styled>(row: E) -> E {
    if floating() { row.border_color(paint(t().border.subtle)) } else { row }
}

const PAGE_TAB: &str = "page-tab";

/// A tab over one of the page's lists, before its name is put in.
pub fn page_tab(tab: Stateful<Div>, on: bool) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.text.primary);
    let fill = paint(t.state.hover);
    let (line, side) = (px(t.space.xxs), px(t.space.xs));
    let lit = div().w_full().h(px(t.size.sm.height)).rounded(px(t.size.sm.radius)).group_hover(PAGE_TAB, move |d| d.bg(fill));
    // The lit box reaches past the line under the tab on both sides, over the room between two tabs.
    let tab = tab.group(PAGE_TAB).relative().child(div().absolute().top_0().left_0().right_0().bottom(line).flex().items_center().child(lit)).h_full().px(side * 2.).mx(-side).pb(line).flex().items_center().cursor_pointer().text_size(px(t.font.size.body)).font_weight(FontWeight(t.font.weight.medium));
    if on {
        let under = div().absolute().bottom_0().left(side).right(side).h(line).bg(paint(t.text.primary));
        return tab.text_color(paint(t.text.primary)).child(under);
    }
    tab.text_color(paint(t.text.secondary)).hover(move |d| d.text_color(hover))
}

/// A key's cap. `own` is one the user set, `off` one that is switched off.
pub fn page_key(cap: Div, own: bool, off: bool) -> Div {
    if !floating() {
        return cap;
    }
    let t = t();
    let side = t.size.xs.height;
    cap.h(px(side))
        .min_w(px(side))
        .px(px(t.space.xs))
        .border(px(t.size.border))
        .border_color(paint(if own { t.border.focus } else { t.border.subtle }))
        .rounded(px(t.size.xs.radius))
        .bg(paint(t.surface.control))
        .text_size(px(t.font.size.label))
        .text_color(paint(if off { t.text.faint } else { t.text.primary }))
}

/// The mark of one of several choices; Classic draws its `own`.
pub fn page_radio(on: bool, own: impl FnOnce() -> Div) -> Div {
    if !floating() {
        return own();
    }
    let look = &t().modal;
    let (line, width) = if on { (look.check_on, t().space.xs) } else { (look.check_line, t().size.border) };
    div().size(px(t().size.icon_small)).flex_none().rounded_full().bg(paint(look.check_fill)).border(px(width)).border_color(paint(line))
}

/// The name of a setting over its field, or the text of one.
pub fn page_label<E: Styled>(name: E) -> E {
    if floating() { name.text_size(px(t().font.size.body)).text_color(paint(t().text.primary)) } else { name }
}

/// Text (or an icon) with no shape of its own: it starts where the text in the fields and buttons above and below it
/// does. Room it already has stays.
pub fn bare_text<E: Styled>(mut text: E) -> E {
    if text.style().padding.left.is_some() { text } else { text.pl(crate::text_inset()) }
}

/// [`page_label`] over a field.
pub fn page_name<E: Styled>(name: E) -> E {
    if floating() { bare_text(page_label(name)) } else { name }
}

/// A check box's line, the same height, gap and text on every page: a button as a whole, which lights up under the
/// pointer. Comes after what the line has in Classic.
pub fn page_check(line: Stateful<Div>) -> Stateful<Div> {
    crate::toggle::lit(page_check_off(line))
}

/// [`page_check`] that can't be clicked.
pub fn page_check_off<E: Styled>(line: E) -> E {
    if !floating() {
        return line;
    }
    let t = t();
    let line = page_label(line).h_auto().min_h(px(t.size.row + t.size.item_gap)).gap(px(t.space.sm)).px(crate::text_inset()).rounded(px(t.size.md.radius));
    crate::apart_down(line, 0.)
}

/// A setting that is on or off on a [`page_check`]'s line. A switch ends its line, as wide as the page's editors, after
/// the name; a check box stands before it.
pub fn page_setting(line: Stateful<Div>, mark: impl IntoElement, name: impl IntoElement) -> Stateful<Div> {
    if !crate::switches() {
        return line.child(mark).child(name);
    }
    let line = crate::ends_with_switch(line).gap(crate::name_gap()).w_full().max_w(px(t().prefs.editor));
    line.child(div().flex_1().min_w_0().child(name)).child(mark)
}

/// Where the line under a [`page_setting`]'s name starts, `own` in Classic.
pub fn under_setting(own: f32, mark: f32, gap: f32) -> Pixels {
    if crate::switches() { crate::text_inset() } else { crate::under_check(own, mark, gap) }
}

/// A line that explains a setting.
pub fn page_note<E: Styled>(note: E) -> E {
    if floating() { bare_text(note).text_size(px(t().font.size.label)).text_color(paint(t().text.secondary)) } else { note }
}

/// A word that marks a command, a setting or a part ("beta", "In progress"): a [`badge`] in the accent's pale tone.
pub fn page_badge<E: Styled>(word: E) -> E {
    if floating() { badge(word).bg(paint(t().accent.soft)).text_color(paint(t().text.link)) } else { word }
}

/// A small dialog that stands on the page.
pub fn page_popup<E: Styled>(frame: E) -> E {
    if !floating() {
        return frame;
    }
    let frame = frame.bg(paint(t().surface.raised)).rounded(px(t().modal.radius)).border_color(paint(t().modal.line));
    frame.shadow(shadow(|s| &s.popup))
}

/// A warning on the page.
pub fn page_warning<E: Styled>(card: E) -> E {
    if !floating() {
        return card;
    }
    let tone = &t().notice.warning;
    card.bg(paint(tone.fill)).border_color(paint(tone.line)).rounded(px(t().radius.control))
}

/// A link in the page's text.
pub fn page_link<E: Styled>(link: E) -> E {
    if floating() { link.text_color(paint(t().text.link)) } else { link }
}

/// A [`page_select`] that can't be opened.
pub fn page_select_off<E: Styled>(field: E) -> E {
    if !floating() {
        return field;
    }
    let s = &t().select;
    field.h(px(s.height)).pl(px(s.left)).rounded(px(s.radius)).border_color(paint(s.line)).bg(paint(s.fill)).text_size(px(s.text)).text_color(paint(t().text.faint))
}

/// The names over a table's columns, the same height, line and text on every page. Comes after what the row has in Classic; the names
/// keep no size or weight of their own.
pub fn page_head<E: Styled>(row: E) -> E {
    if !floating() {
        return row;
    }
    row.h(px(t().size.control)).flex_none().border_b(px(t().size.border)).border_color(paint(t().border.subtle)).text_size(px(t().font.size.label)).font_weight(FontWeight(t().font.weight.medium)).text_color(paint(t().text.secondary))
}

/// A line of a list one picks from.
pub fn page_pick(row: Stateful<Div>, on: bool) -> Stateful<Div> {
    let hover = paint(t().state.hover);
    let row = list_item(row).text_size(px(t().font.size.body)).text_color(paint(t().text.primary));
    row.when(on, |d| d.bg(paint(t().state.pressed))).when(!on, |d| d.hover(move |d| d.bg(hover)))
}
