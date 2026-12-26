use crate::{floating, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Styled, Window,
    div, px,
};
use std::panic::Location;

/// The item a drag would go into: the picked item's fill, its own line (if it has one) in the focus colour. Nothing in it
/// moves. Classic draws `classic`.
pub fn drop_into<E: Styled>(item: E, classic: impl FnOnce(E) -> E) -> E {
    if !floating() {
        return classic(item);
    }
    item.bg(paint(t().state.selected)).border_color(paint(t().border.focus))
}

/// The line between two rows where a drag would put its item, 2 px from a small open circle, its middle `out` px outside
/// the row's upper (`after`: lower) edge. Classic draws `classic`.
pub fn drop_line(after: bool, out: f32, classic: impl FnOnce() -> Div) -> Div {
    if !floating() {
        return classic();
    }
    line(paint(t().border.focus), after, out)
}

/// The new look's drop line in a list, a row's child: in the middle of the gap above the row or (`after`) below it, over the
/// row and its neighbours, cut only where the list is.
pub fn list_drop_line(after: bool) -> ListDropLine {
    ListDropLine { after, refused: false, out: ROW_GAP / 2., past: 0., under_pointer: false, child: None }
}

pub struct ListDropLine {
    after: bool,
    refused: bool,
    out: f32,
    past: f32,
    under_pointer: bool,
    child: Option<AnyElement>,
}

impl ListDropLine {
    /// Red: the item can't take the dragged one.
    pub fn refused(mut self, refused: bool) -> Self {
        self.refused = refused;
        self
    }

    /// The row ends `past` px before the list's rows do elsewhere: the line goes on.
    pub fn past(mut self, past: f32) -> Self {
        self.past = past;
        self
    }

    /// On a block of rows, whose edge is the middle of the gap already.
    pub fn at_edge(mut self) -> Self {
        self.out = 0.;
        self
    }

    /// There only while the pointer is over the row.
    pub fn under_pointer(mut self) -> Self {
        self.under_pointer = true;
        self
    }
}

impl IntoElement for ListDropLine {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for ListDropLine {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let color = paint(if self.refused { t().danger.fill } else { t().border.focus });
        let mut child = div().absolute().inset_0().child(line(color, self.after, self.out).right(px(-self.past))).into_any_element();
        let layout = child.request_layout(window, cx);
        self.child = Some(child);
        (layout, ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, row: Bounds<Pixels>, _: &mut (), window: &mut Window, _: &mut App) {
        let Some(child) = self.child.take().filter(|_| !self.under_pointer || row.contains(&window.mouse_position())) else { return };
        let (at, mask) = (window.element_offset(), window.content_mask());
        window.defer_draw(child, at, 0, Some(mask));
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), _: &mut Window, _: &mut App) {}
}

/// How far below the pointer a dragged item's name stands: under the drop line of the row the pointer is on. Classic: `own`.
pub fn pill_below(own: f32) -> Pixels {
    px(if floating() { t().size.control / 2. + RING } else { own })
}

/// The edge a row draws itself in while something is dragged over it: Classic's alone, the new look has [`list_drop_line`] there.
pub fn drop_edge<E: Styled>(row: E, classic: impl FnOnce(E) -> E) -> E {
    if floating() { row } else { classic(row) }
}

fn line(color: gpui_kit::Hsla, after: bool, out: f32) -> Div {
    let at = px(-RING / 2. - out);
    let line = div().absolute().left(px(RING - 1.)).right_0().top(px(RING / 2. - 1.)).h(px(2.)).rounded_full().bg(color);
    let ring = div().absolute().left_0().top_0().size(px(RING)).rounded_full().border_2().border_color(color).bg(paint(t().surface.panel));
    div().absolute().left_0().right_0().h(px(RING)).map(|d| if after { d.bottom(at) } else { d.top(at) }).child(line).child(ring)
}

/// The pill with a dragged item's name that follows the pointer, called last on the caller's own (the place is its); `see_through`
/// where what lies under it must show. Classic keeps the caller's.
pub fn drag_pill<E: Styled>(pill: E, see_through: bool) -> E {
    if !floating() {
        return pill;
    }
    let t = t();
    let blue = paint(t.accent.fill);
    pill.h(px(t.size.control_small))
        .px(px(t.space.sm))
        .py_0()
        .flex()
        .items_center()
        .rounded_full()
        .border_0()
        .shadow_none()
        .bg(if see_through { blue.opacity(t.opacity.muted) } else { blue })
        .font_family(t.font.ui[0].as_str())
        .text_size(px(t.font.size.body))
        .font_weight(crate::bold())
        .text_color(paint(t.text.on_accent))
}

const RING: f32 = 8.;

/// Between two rows of a list.
const ROW_GAP: f32 = 2.;
