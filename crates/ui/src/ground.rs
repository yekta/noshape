use crate::{floating, paint, t};
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, Styled, Window, div,
    transparent_black,
};
use std::panic::Location;

/// A fill between the cards that Classic paints in `own`: the new look has the one [`ground`] there, so shadows fade out on it.
pub fn ground_fill(own: impl Into<Hsla>) -> Hsla {
    if floating() { transparent_black() } else { own.into() }
}

/// The new look's ground, once per window, under everything.
pub fn ground() -> Option<Behind> {
    floating().then(|| behind(div().absolute().inset_0().bg(paint(t().surface.app))))
}

/// `content` (a view's picture, or its fill) under the shadows of the cards around it, in the new look.
pub fn behind(content: impl IntoElement) -> Behind {
    Behind(content.into_any_element())
}

pub struct Behind(AnyElement);

impl IntoElement for Behind {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Behind {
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

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        if floating() { window.paint_behind(|window| self.0.paint(window, cx)) } else { self.0.paint(window, cx) }
    }
}
