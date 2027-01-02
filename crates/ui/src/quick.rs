//! The toolbar the S key opens at the pointer, alike in every studio: square tools, five to a row.

use crate::{apart, apart_both, around_items, floating, paint, px, role, shadow, t};
use gpui_kit::{AnyElement, Div, ElementId, InteractiveElement, ParentElement, Stateful, Styled, div};

const PER_ROW: usize = 5;

/// A tool's place: an md square and the room its fill keeps from the next one's; 30 px in Classic.
fn place() -> f32 {
    if floating() { t().size.md.height + t().size.item_gap } else { 30. }
}

/// One tool; its fill stands apart from the others', the places themselves meet.
pub fn quick_tool(id: impl Into<ElementId>) -> Stateful<Div> {
    let tool = div().id(id).size(px(place())).flex().flex_none().items_center().justify_center().cursor_pointer();
    let tool = if floating() { apart_both(tool).rounded(px(t().size.md.radius)) } else { tool.rounded(px(t().radius.control)) };
    tool.hover(|d| d.bg(crate::pointed(role::surface_band())))
}

/// The tools in rows, Classic's `across` and `down` px apart.
pub fn quick_rows(tools: Vec<AnyElement>, across: f32, down: f32) -> Div {
    let gap = |own: f32| px(if floating() { 0. } else { own });
    let mut rows = div().flex().flex_col().joined().gap(gap(down));
    let mut tools = tools.into_iter().peekable();
    while tools.peek().is_some() {
        rows = rows.child(div().flex().items_center().joined().gap(gap(across)).children(tools.by_ref().take(PER_ROW)));
    }
    rows
}

/// The box around the rows: a menu's, as every popup.
pub fn quick_bar<E: Styled>(frame: E) -> E {
    if !floating() {
        return frame;
    }
    let t = t();
    let frame = around_items(frame.border(px(t.size.border)), t.menu.inset).px(px(t.menu.inset - t.size.border) - apart(0.));
    frame.rounded(px(t.radius.popup)).bg(paint(t.surface.raised)).border_color(paint(t.border.subtle)).shadow(shadow(|s| &s.popup))
}

/// What a drawing's box holds: Classic's is 175 px wide, however few the tools are.
pub fn quick_page(inside: Div, side: f32, above: f32) -> Div {
    if floating() { inside } else { inside.w(px(175.)).px(px(side)).py(px(above)) }
}

/// How wide and high the box of `tools` tools is; `own` in Classic.
pub fn quick_size(tools: usize, own: (f32, f32)) -> (f32, f32) {
    if !floating() {
        return own;
    }
    let edge = 2. * (t().menu.inset - f32::from(apart(0.)));
    (edge + tools.min(PER_ROW) as f32 * place(), edge + tools.div_ceil(PER_ROW) as f32 * place())
}

/// The toolbar's corner: `at`, or as near to it as the whole toolbar stays inside a view of `view`.
pub fn quick_place(at: (f32, f32), size: (f32, f32), view: (f32, f32)) -> (f32, f32) {
    (at.0.min(view.0 - size.0).max(0.), at.1.min(view.1 - size.1).max(0.))
}
