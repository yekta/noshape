use crate::{floating, paint, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId,
    ParentElement, Pixels, SharedString, StyleRefinement, Styled, Window, div, px,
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
    ListDropLine { after, refused: false, out: ROW_GAP / 2., under_pointer: false, child: None }
}

pub struct ListDropLine {
    after: bool,
    refused: bool,
    out: f32,
    under_pointer: bool,
    child: Option<AnyElement>,
}

impl ListDropLine {
    /// Red: the item can't take the dragged one.
    pub fn refused(mut self, refused: bool) -> Self {
        self.refused = refused;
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
        let mut child = div().absolute().inset_0().child(line(color, self.after, self.out)).into_any_element();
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

/// A row of the drag group `group` where a dragged `T` lands above it. Classic draws `classic` on the row instead.
pub fn drops_above<T: 'static, E: Styled + InteractiveElement + ParentElement>(
    row: E,
    group: impl Into<SharedString>,
    classic: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
) -> E {
    drops_at::<T, E>(row, group.into(), |color| line(color, false, ROW_GAP / 2.), classic)
}

/// [`drops_above`] of an item in a line of items `gap` px apart: the dragged one lands left of it.
pub fn drops_before<T: 'static, E: Styled + InteractiveElement + ParentElement>(
    item: E,
    group: impl Into<SharedString>,
    gap: f32,
    classic: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
) -> E {
    let mark = move |color| div().absolute().top_0().bottom_0().left(px(-gap / 2. - 1.)).w(px(2.)).rounded_full().bg(color);
    drops_at::<T, E>(item, group.into(), mark, classic)
}

fn drops_at<T: 'static, E: Styled + InteractiveElement + ParentElement>(
    item: E,
    group: SharedString,
    mark: impl FnOnce(gpui_kit::Hsla) -> Div,
    classic: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
) -> E {
    if !floating() {
        return item.drag_over::<T>(move |s, _, _, _| classic(s));
    }
    let mark = mark(paint(t().border.focus)).invisible().group_drag_over::<T>(group.clone(), |s| s.visible());
    item.relative().group(group).child(mark)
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
