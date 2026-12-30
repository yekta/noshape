use crate::{Glyph, field_fill, floating, glyph, inside, line, medium, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AnyElement, Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, SharedString, Stateful, Styled as _, div, px};
use noshape_theme::FieldLabel;

/// The box of a text, number or quantity field; the caller puts its input inside. `error` outlines it whether or not it
/// has the keyboard.
pub fn field(focused: bool, error: bool) -> Div {
    let t = t();
    let outline = match (error, focused) {
        (true, _) => t.danger.fill,
        (false, true) => t.border.focus,
        (false, false) => field_fill(),
    };
    line(t.space.xs)
        .w_full()
        .min_h(px(t.size.control))
        .px(inside(t.space.md))
        .rounded(px(t.radius.control))
        .border(px(t.size.border))
        .border_color(paint(outline))
        .bg(paint(if focused { t.surface.panel } else { field_fill() }))
        .text_size(px(t.font.size.body))
        .text_color(paint(t.text.primary))
}

/// What a field shows when nothing is being typed: its value, or the placeholder.
pub fn field_text(value: impl Into<SharedString>, placeholder: bool) -> Div {
    div().flex_1().min_w_0().truncate().when(placeholder, |d| d.text_color(paint(t().text.faint))).child(value.into())
}

/// The colour of a placeholder in a field a screen draws itself, `own` in Classic.
pub fn placeholder_ink(own: Hsla) -> Hsla {
    if floating() { paint(t().text.faint) } else { own }
}

/// A field that opens a list.
pub fn dropdown_field(id: impl Into<ElementId>, value: impl Into<SharedString>, open: bool, error: bool) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.state.hover.over(field_fill()));
    field(open, error).id(id).cursor_pointer().when(!open, |d| d.hover(move |d| d.bg(hover))).child(field_text(value, false)).child(glyph(Glyph::ChevronDown, t.size.icon_small, paint(t.text.secondary)))
}

/// A field that collects what is picked in the 3D view, one chip each. It asks for the next pick while `active`.
pub fn selection_field(id: impl Into<ElementId>, prompt: impl Into<SharedString>, active: bool, error: bool, chips: Vec<AnyElement>) -> Stateful<Div> {
    let t = t();
    let empty = chips.is_empty();
    field(active, error)
        .joined()
        .id(id)
        .when(!empty, |d| d.px(inside(t.space.xs)).py(inside(t.space.xs)))
        .when(empty, |d| d.child(field_text(prompt, true)))
        .child(div().flex().flex_wrap().joined().gap(px(t.space.xs)).min_w_0().children(chips))
        .when(empty, |d| d.cursor_pointer())
}

/// One picked thing in a selection field; `close` is its ✕.
pub fn chip(id: impl Into<ElementId>, name: impl Into<SharedString>, close: impl IntoElement) -> Stateful<Div> {
    let t = t();
    line(t.space.sm)
        .id(id)
        .min_w_0()
        .h(px(t.size.control_small))
        .px(px(t.space.sm))
        .rounded(px(t.radius.small))
        .bg(paint(t.accent.soft))
        .text_color(paint(t.text.selected))
        .text_size(px(t.font.size.body))
        .child(div().truncate().child(name.into()))
        .child(close)
}

/// A control with its label, above or beside it as the theme says.
pub fn labelled(label: impl Into<SharedString>, control: impl IntoElement) -> Div {
    let t = t();
    let label = div().text_size(px(t.font.size.label)).font_weight(medium()).text_color(paint(t.text.faint)).child(label.into());
    match t.field.label {
        FieldLabel::Stacked => div().flex().flex_col().gap(px(t.space.xs)).w_full().child(label).child(control),
        FieldLabel::Inline => line(t.space.sm).w_full().child(label.flex_none()).child(div().flex_1().min_w_0().child(control)),
    }
}
