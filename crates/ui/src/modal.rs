use crate::{floating, line, paint, semibold, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, Div, FontWeight, Hsla, InteractiveElement, ParentElement as _, Pixels, SharedString, Stateful, Styled, div, px};
use noshape_theme::FieldStyle;

/// A dialog in the middle of the window: its corners, outline and surface (the fields on it are `surface.control`).
pub fn modal<E: Styled>(dialog: E) -> E {
    let look = &t().modal;
    let dialog = if floating() { dialog.bg(paint(t().surface.panel)) } else { dialog };
    dialog.rounded(px(look.radius)).border_color(paint(look.line))
}

/// A [`modal`] whose corners are its own in Classic.
pub fn modal_frame<E: Styled>(dialog: E) -> E {
    if floating() { modal(dialog) } else { dialog }
}

/// A [`modal`] that draws its own title row, such as a release candidate.
pub fn modal_form<E: Styled>(dialog: E) -> E {
    modal(dialog).border_color(paint(t().modal.form_line))
}

/// How wide a dialog is whose body was laid out for `width`: roomier edges make it wider, not its body narrower.
pub fn modal_width(width: f32) -> Pixels {
    px(width + 2. * (t().modal.pad - 10.))
}

/// How high a dialog's scrolled part is, `own` px where the window is high enough: a low one makes it lower, so that the
/// title and the buttons, `around` px together, stay in sight.
pub fn modal_scrolled(own: Pixels, around: f32, window: &gpui_kit::Window) -> Pixels {
    if !floating() {
        return own;
    }
    own.min(window.viewport_size().height - px(around + 2. * MODAL_MARGIN)).max(px(0.))
}

/// What the library's dialogs keep free of the window above and below them.
const MODAL_MARGIN: f32 = 16.;

/// The line that takes its title, a help mark and the ✕.
pub fn modal_header() -> Div {
    let t = t();
    let look = &t.modal;
    div().row_break().joined().flex().items_center().w_full().h(px(look.header)).pt(crate::header_top()).pl(px(look.left)).pr(px(look.right)).border_b(px(t.size.border)).border_color(paint(look.rule))
}

/// Its title, cut with … before the ✕ when it is too long; `page` on the Documents page.
pub fn modal_title(page: bool) -> Div {
    let look = &t().modal;
    let (ink, heavy) = if page { (look.page_ink, look.page_weight) } else { (look.ink, look.weight) };
    let title = div().text_size(px(look.title)).text_color(paint(ink)).font_weight(FontWeight(heavy));
    if floating() { long_name(title) } else { title.whitespace_nowrap() }
}

/// A name a user gave, in the room its row leaves: cut with … when it is too long. Classic lets it run on.
pub fn long_name<E: Styled>(name: E) -> E {
    if floating() { name.min_w_0().truncate() } else { name }
}

/// The title row of a dialog that draws it itself.
pub fn modal_top(row: Div) -> Div {
    let look = &t().modal;
    let row = row.row_break().joined();
    if floating() { row.h(px(look.header) - crate::header_top()).pt(crate::header_top()).pl(px(look.left)).pr(px(look.right)) } else { row }
}

/// From the window's top edge to a wide dialog with a table, `own` in Classic.
pub fn modal_from_top(own: f32) -> Pixels {
    px(if floating() { t().modal.from_top } else { own })
}

/// Between the buttons at a dialog's foot.
pub fn foot_gap(own: f32) -> Pixels {
    if floating() { px(t().modal.foot_gap) } else { crate::spaced(own) }
}

/// The row of buttons of a dialog that draws it itself, as high as a [`modal_footer`].
pub fn modal_foot(row: Div) -> Div {
    let look = &t().modal;
    let row = row.joined();
    if floating() { row.h(px(t().size.md.height + 2. * look.foot_y)).px(px(look.foot_x)).gap(px(look.foot_gap)) } else { row }
}

/// A word of a title that has several, `lead` before the names it leads to; styled as the screen has it in Classic.
pub fn modal_word<E: Styled>(word: E, lead: bool) -> E {
    if !floating() {
        return word;
    }
    let look = &t().modal;
    let (ink, heavy) = if lead { (t().text.secondary, t().font.weight.regular) } else { (look.ink, look.weight) };
    word.text_size(px(look.title)).text_color(paint(ink)).font_weight(FontWeight(heavy))
}

/// The room at a dialog's sides, beside its fields and buttons.
pub fn modal_side(own: f32) -> Pixels {
    px(if floating() { t().modal.pad } else { own })
}

/// Beside a list in a modal whose rows leave `own` themselves, so that they start where its title does.
pub fn modal_beside(own: f32) -> Pixels {
    if floating() { px(t().modal.left) - crate::room(own) } else { px(0.) }
}

/// The things of a dialog, left of the picked one's form: a box of its own that starts where the title does and ends over the
/// footer's line, its rows' fills as far from it above as beside. Classic's stands at the dialog's edge.
pub fn modal_list<E: Styled>(mut list: E) -> E {
    if !floating() {
        return list;
    }
    let t = t();
    let tall = crate::own_height(&mut list);
    let list = list.border_0().ml(px(t.modal.left)).py(px(t.space.xs)).rounded(px(t.radius.control));
    match tall {
        Some(tall) => list.h(px(tall - t.space.sm)),
        None => list,
    }
}

/// The same right under a line, which it keeps as far from as from the footer's.
pub fn modal_list_under_a_line<E: Styled>(list: E) -> E {
    let mut list = modal_list(list);
    if !floating() {
        return list;
    }
    let gap = t().space.sm;
    match crate::own_height(&mut list) {
        Some(tall) => list.mt(px(gap)).h(px(tall - gap)),
        None => list.mt(px(gap)),
    }
}

/// Its ✕.
pub fn modal_close(cell: Stateful<Div>) -> Stateful<Div> {
    let look = &t().modal;
    let (mark, fill) = (paint(look.close_mark_hover), paint(look.close_hover));
    cell.size(px(look.close)).flex().items_center().justify_center().rounded(px(look.close_radius)).cursor_pointer().text_color(paint(look.close_mark)).hover(move |d| d.text_color(mark).bg(fill))
}

/// What it holds.
pub fn modal_body() -> Div {
    let t = t();
    let look = &t.modal;
    div().shares_rows().flex().flex_col().px(px(look.pad)).pt(px(look.top)).pb(px(look.bottom)).gap(px(look.gap)).text_size(px(look.text)).text_color(paint(t.text.primary))
}

/// [`modal_body`] of a dialog that only says something: its text starts under the title.
pub fn modal_words_body() -> Div {
    modal_body().px(px(t().modal.pad + t().form.text_inset))
}

/// Its buttons, at the right end.
pub fn modal_footer() -> Div {
    let t = t();
    let look = &t.modal;
    div().joined().flex().items_center().w_full().justify_end().gap(px(look.foot_gap)).px(px(look.foot_x)).py(px(look.foot_y)).border_t(px(t.size.border)).border_color(paint(look.rule))
}

/// The name over a field of it.
pub fn modal_name() -> Div {
    let look = &t().modal;
    div().pl(crate::text_inset()).text_size(px(look.text)).font_weight(FontWeight(look.name_weight)).text_color(paint(t().text.primary))
}

/// The name over a field that must be filled: a red star, and once `missing` says what is wrong, its name red too.
pub fn needed_name(name: impl Into<SharedString>, needed: bool, missing: Option<&'static str>, own: impl FnOnce() -> Div) -> Div {
    if !floating() {
        return own();
    }
    let t = t();
    let red = paint(t.text.invalid);
    let ink = if missing.is_some() { red } else { paint(t.text.primary) };
    line(t.space.sm)
        .pl(crate::text_inset())
        .child(line(t.space.xs).text_size(px(t.font.size.body)).font_weight(semibold()).text_color(ink).child(name.into()).when(needed, |d| d.child(div().text_color(red).child("*"))))
        .when_some(missing, |d, why| d.child(div().text_size(px(t.font.size.label)).text_color(red).child(why)))
}

/// The box that lists what is picked, of a dialog that takes picks while it is `active`.
pub fn pick_list(list: Stateful<Div>, active: bool) -> Stateful<Div> {
    let t = t();
    let look = &t.modal;
    let (line, fill) = if active { (look.picks_active, t.field.picking) } else { (look.picks_line, look.picks_fill) };
    list.rounded(px(look.picks_radius)).border(px(t.size.border)).border_color(paint(line)).bg(paint(fill)).cursor_pointer()
}

/// The [`check_box`] as the UI library's checkboxes take it (`Theme::check`).
pub fn library_check() -> gpui_kit::component::theme::CheckLook {
    let t = t();
    let look = &t.modal;
    gpui_kit::component::theme::CheckLook { side: px(CHECK), mark: px(CHECK - 2.), radius: px(look.check_radius), fill: paint(look.check_fill), line: paint(look.check_line) }
}

/// A checkbox's side.
const CHECK: f32 = 13.;

/// A checkbox alone, its name standing elsewhere.
pub fn check_box(on: bool, mark: impl FnOnce() -> AnyElement) -> Div {
    let t = t();
    let look = &t.modal;
    let (line, fill) = if on { (look.check_on, look.check_on) } else { (look.check_line, look.check_fill) };
    div()
        .size(px(CHECK))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(look.check_radius))
        .border(px(t.size.border))
        .border_color(paint(line))
        .bg(paint(fill))
        .when(on, |d| d.child(mark()))
}

/// A page's own checkbox (its mark inside) in the look of [`check_box`]; Classic keeps it as it came.
pub fn check_frame<E: Styled>(cell: E, on: bool) -> E {
    if !floating() {
        return cell;
    }
    let t = t();
    let look = &t.modal;
    let (line, fill) = if on { (look.check_on, look.check_on) } else { (look.check_line, look.check_fill) };
    cell.size(px(CHECK)).rounded(px(look.check_radius)).border(px(t.size.border)).border_color(paint(line)).bg(paint(fill))
}

/// A [`check_frame`] that takes the click by itself: while it is off, its line is stronger under the pointer.
pub fn check_button(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
    answering_check(check_frame(cell, on), on)
}

/// A [`check_frame`] in the button that switches it: as a [`check_button`].
pub fn answering_check<E: InteractiveElement>(cell: E, on: bool) -> E {
    let line = paint(t().text.primary);
    if floating() && !on { cell.hover(move |d| d.border_color(line)) } else { cell }
}

/// Between a checkbox and its label, `own` in Classic.
pub fn check_gap(own: f32) -> Pixels {
    px(if floating() { t().space.sm } else { own })
}

/// The row of a checkbox whose label takes `lines` lines, each `line` high: one of a single line is as high as an item,
/// one of two as high as the largest.
pub fn check_lines<E: Styled>(row: E, line: Pixels, lines: usize) -> E {
    let row = row.items_start();
    let high = if lines > 1 { t().size.xl.height } else { t().size.md.height };
    let least = px(if lines > 2 { t().space.xs } else { 0. });
    if floating() { row.py(((px(high) - line * lines as f32) / 2.).max(least)) } else { row }
}

/// The room over a [`check_frame`] that puts it in the middle of its label's first line, `own` in Classic.
pub fn check_drop(own: Pixels, line: Pixels) -> Pixels {
    if floating() { (line - px(CHECK)) / 2. } else { own }
}

/// The last line of a [`check_lines`] label with a mark after it: the mark is higher than the line and adds nothing to it.
pub fn check_last_line<E: Styled>(row: E, line: Pixels) -> E {
    if floating() { row.items_center().h(line) } else { row.items_end() }
}

/// The square of that mark: on a line of a label of several it stays inside the row.
pub fn check_mark_square<E: Styled>(mark: E, lines: usize) -> E {
    let step = &t().size.xs;
    if floating() && lines > 1 { mark.size(px(step.height)).rounded(px(step.radius)) } else { mark }
}

/// The gap before that mark, `own` on a line of its own: the smaller square's sign stands as far from the words.
pub fn check_mark_gap(own: Pixels, lines: usize) -> Pixels {
    let size = &t().size;
    if floating() && lines > 1 { own + px((size.md.height - size.xs.height) / 2.) } else { own }
}

/// [`check_frame`] of a box that can't be changed.
pub fn check_locked<E: Styled>(cell: E, on: bool) -> E {
    if floating() { check_frame(cell, on).opacity(t().opacity.disabled) } else { cell }
}

/// The mark in a [`check_frame`] that is on.
pub fn check_ink(own: impl Into<Hsla>) -> Hsla {
    if floating() { paint(t().action.text) } else { own.into() }
}

/// [`check_frame`] of a box that only shows a value, its mark a small square inside.
pub fn check_read(cell: Div, on: bool) -> Div {
    if !floating() { cell } else { check_frame(cell, false).when(on, |d| d.p(px(2.))) }
}

/// The value of a small dialog's setting, at its row's end.
pub fn param_value(cell: Div) -> Div {
    let t = t();
    let hover = paint(t.modal.picks_active);
    if t.field.style == FieldStyle::Filled {
        let fill = paint(t.state.hover.over(t.surface.control));
        return cell.flex().flex_col().justify_center().h(px(t.size.control)).px(px(t.space.xs + t.size.border)).rounded(px(t.radius.control)).bg(paint(t.surface.control)).hover(move |d| d.bg(fill));
    }
    cell.h(px(26.)).border_b(px(t.size.border)).border_color(paint(t.modal.picks_line)).hover(move |d| d.border_color(hover))
}
