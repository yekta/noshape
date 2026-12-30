use crate::{floating, paint, t};
use gpui_kit::{Div, FontWeight, IntoElement, ParentElement as _, Styled, div, px, relative};
pub use noshape_theme::EmptyArt;

/// An empty page: its picture and what there is to say or do, in the middle of the place.
pub fn empty_page(art: impl IntoElement, text: impl IntoElement) -> Div {
    let look = &t().empty;
    let text = empty_text(div().max_w(px(look.width)).text_center().text_size(px(look.text)).text_color(paint(look.ink))).child(text);
    div().flex().flex_col().flex_1().w_full().items_center().justify_center().gap(px(look.gap)).child(art).child(text)
}

/// The text of an empty page or panel. Classic keeps each one's own.
pub fn empty_text<E: Styled>(text: E) -> E {
    if !floating() {
        return text;
    }
    let look = &t().empty;
    text.text_size(px(look.text)).line_height(relative(look.line)).text_color(paint(look.ink))
}

/// The line in a list or panel that has nothing to show ("No tables available."). Classic keeps each one's own.
pub fn empty_line<E: Styled>(line: E) -> E {
    if !floating() {
        return line;
    }
    empty_text(line).font_weight(FontWeight::NORMAL).not_italic()
}

/// An [`empty_line`] in a list of files or documents: where the dialog's texts start.
pub fn empty_list_line<E: Styled>(line: E) -> E {
    if !floating() {
        return line;
    }
    empty_line(line).px(px(crate::text_side(0.))).py(px(t().space.sm))
}

/// The room above the picture of an empty panel, where Classic has `classic`.
pub fn empty_top(classic: f32) -> f32 {
    if floating() { t().space.xl * 2. } else { classic }
}

/// The room under the picture of an empty panel, where Classic has `classic`.
pub fn empty_gap(classic: f32) -> f32 {
    if floating() { t().empty.gap } else { classic }
}
