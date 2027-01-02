use crate::{accept_box, accept_sign, cancel_box, cancel_sign, floating, layers, line, paint, t, text_width};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, InteractiveElement as _, IntoElement, ParentElement, Pixels, Stateful, Styled, div, px};

/// The box a sketch dimension is typed into; `bare` is the field alone, as a new shape shows it.
pub fn dimension_box<E: Styled>(frame: E, bare: bool) -> E {
    let look = &t().dimension;
    let frame = frame.w(px(if bare { look.bare_width } else { look.width }));
    if bare || !floating() {
        return frame;
    }
    dimension_card(frame).rounded(px(look.radius))
}

/// From the dimension's value to the box's left edge.
pub fn dimension_offset(bare: bool) -> Pixels {
    let look = &t().dimension;
    px(if bare { look.bare_left } else { look.left })
}

/// How wide the box of a typed value is: with room for the same value in Classic and between a [`field_side`]'s sides.
pub fn value_width(own: f32) -> f32 {
    let side = 3.;
    f32::from(text_width(own)) + 2. * (f32::from(crate::field_side(side)) - side)
}

/// The handle over the field that moves the box.
pub fn dimension_grip(cell: Stateful<Div>) -> Stateful<Div> {
    let look = &t().dimension;
    let cell = cell.h(px(look.grip)).flex().items_center().justify_center();
    if floating() {
        return grip(cell);
    }
    cell.bg(paint(look.fill)).border(px(t().size.border)).border_color(paint(look.line)).text_size(px(9.33)).text_color(paint(t().text.primary)).child("◻◻◻")
}

/// The handle a small toolbar over the graphics is moved by, drawn into the bar at its top.
pub fn grip<E: Styled + ParentElement>(bar: E) -> E {
    if floating() {
        return bar.border_0().child(div().debug_selector(|| "grip".into()).w(px(24.)).h(px(3.)).rounded(px(1.5)).bg(paint(t().border.control)));
    }
    bar.child("◻◻◻")
}

/// The field's row; `lead` stands before it where the look has room for it.
pub fn dimension_row(bare: bool, lead: impl FnOnce() -> Div) -> Div {
    let look = &t().dimension;
    let row = line(0.).joined().h(px(if bare { look.bare_height } else { look.height }));
    if bare {
        return row;
    }
    if floating() {
        return row.px(px(t().space.sm)).pb(px(t().space.sm));
    }
    dimension_card(row).pb(px(5.)).border_t_0().child(lead())
}

fn dimension_card<E: Styled>(card: E) -> E {
    let look = &t().dimension;
    card.bg(paint(look.fill)).border(px(t().size.border)).border_color(paint(look.line)).shadow(layers(&look.shadow))
}

/// The field itself.
pub fn dimension_field(field: Stateful<Div>, focused: bool, bare: bool) -> Stateful<Div> {
    let look = &t().dimension;
    let edge = paint(if focused { look.focus } else { look.rest });
    let field = field.w(px(value_width(100.))).border_color(edge);
    if !floating() {
        return field.h(px(look.field_height)).border_b(px(t().size.border));
    }
    field
        .h(px(look.field_height))
        .flex()
        .items_center()
        .rounded(px(t().radius.small))
        .border(px(t().size.border))
        .bg(paint(if bare { look.fill } else { t().surface.control }))
        .when(bare, |d| d.shadow(layers(&look.shadow)))
}

/// The box around the field of a shape being drawn.
pub fn drawing_field(frame: Stateful<Div>, shadow: impl FnOnce(Stateful<Div>) -> Stateful<Div>) -> Stateful<Div> {
    let look = &t().dimension;
    let frame = frame.w(px(value_width(102.))).h(px(look.drawing_height)).bg(paint(look.fill)).border(px(t().size.border)).border_color(paint(look.drawing));
    if floating() { frame.rounded(px(t().radius.small)).overflow_hidden().shadow(layers(&look.shadow)) } else { shadow(frame) }
}

/// The field of a value typed beside what it moves or turns; Classic keeps it as it came.
pub fn loose_field(field: Div) -> Div {
    let look = &t().dimension;
    if !floating() { field } else { field.bg(paint(look.fill)).border_color(paint(look.drawing)).rounded(px(t().radius.small)).shadow(layers(&look.shadow)) }
}

/// How far a [`handle_box`] on a point's level reaches above it.
pub fn handle_half() -> f32 {
    t().dimension.handle_height / 2.
}

/// How wide a [`handle_box`] is.
pub fn handle_width() -> f32 {
    value_width(75.)
}

/// The box beside a handle of the 3D view with the handle's value, drawn or typed into.
pub fn handle_box(frame: Div) -> Div {
    let look = &t().dimension;
    let frame = frame.w(px(handle_width())).h(px(look.handle_height)).bg(paint(look.fill)).border(px(t().size.border)).border_color(paint(look.drawing));
    if floating() { frame.rounded(px(t().radius.small)).shadow(layers(&look.shadow)) } else { frame }
}

/// The field of a [`handle_box`] that draws its own frame.
pub fn handle_field(field: Stateful<Div>, focused: bool, invalid: bool) -> Stateful<Div> {
    let look = &t().dimension;
    let edge = if focused { look.drawing } else { t().border.subtle };
    let field = field.h(px(look.handle_height)).border(px(t().size.border)).border_color(paint(edge));
    if !floating() {
        return field;
    }
    field.when(!invalid, |d| d.bg(paint(look.fill))).rounded(px(t().radius.small)).shadow(layers(&look.shadow))
}

/// The field of an offset typed beside the sketch's lines.
pub fn offset_field(field: Stateful<Div>) -> Stateful<Div> {
    let look = &t().dimension;
    let field = field.bg(paint(look.fill)).border(px(t().size.border));
    if !floating() {
        return field.border_color(paint(look.line));
    }
    field.border_color(paint(look.drawing)).rounded(px(t().radius.control)).shadow(layers(&look.shadow))
}

/// The small button after the field, for tolerance and precision.
pub fn dimension_tool(cell: Stateful<Div>, offered: bool) -> Stateful<Div> {
    let look = &t().dimension;
    let hover = paint(look.tool_hover);
    cell.ml(px(look.gap + 1.))
        .size(px(look.tool))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(if floating() { t().radius.control } else { 3. }))
        .opacity(look.tool_opacity)
        .when(offered, |d| d.cursor_pointer().hover(move |d| d.bg(hover)))
}

/// ✓ after the field.
pub fn dimension_accept(cell: Stateful<Div>, blocked: bool, icon: impl IntoElement) -> Stateful<Div> {
    let look = &t().dimension;
    accept_box(cell, blocked, true).size(px(look.action)).rounded(px(look.action_radius)).cursor_pointer().child(accept_sign(icon))
}

/// ✕ after it.
pub fn dimension_cancel(cell: Stateful<Div>, icon: impl IntoElement) -> Stateful<Div> {
    let look = &t().dimension;
    let cell = cancel_box(cell, true).ml(px(look.gap)).size(px(look.action)).rounded(px(look.action_radius)).cursor_pointer().child(cancel_sign(icon));
    if floating() { cell } else { cell.mr(px(6.)).bg(paint(look.fill)).border(px(t().size.border)).border_color(paint(look.cancel_line)) }
}
