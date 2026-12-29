use crate::floating;
use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Styled, Window,
    WindowId, canvas, px,
};
use std::cell::Cell;
use std::panic::Location;

thread_local! {
    /// The panel laid out in this frame that may cover an [`unless_covered`] bar.
    static COVER: Cell<Option<(WindowId, Bounds<Pixels>)>> = const { Cell::new(None) };
}

/// A child of a panel that opens over an [`unless_covered`] bar: tells the bar where the panel stands.
pub fn cover() -> impl IntoElement {
    canvas(|bounds, window, _| COVER.set(Some((window.window_handle().window_id(), bounds))), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// `bar` under an open panel that holds a [`cover`]: in the new look nothing of it is painted while the panel lies over all
/// of it, as its own corner and shadow would show around the panel's rounder corner. It stays in the order of the Tab key.
pub fn unless_covered(bar: impl IntoElement) -> UnlessCovered {
    UnlessCovered(bar.into_any_element())
}

pub struct UnlessCovered(AnyElement);

impl IntoElement for UnlessCovered {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for UnlessCovered {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        self.0.prepaint(window, cx);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bar: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        let here = window.window_handle().window_id();
        let covered = floating() && COVER.take().is_some_and(|(there, panel)| there == here && bar.is_contained_within(&panel.dilate(px(0.5))));
        let nothing = covered.then(|| ContentMask { bounds: Bounds::default() });
        window.with_content_mask(nothing, |window| self.0.paint(window, cx));
    }
}
