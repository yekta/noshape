use crate::floating;
use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Styled, Window,
    WindowId, canvas, px,
};
use std::cell::{Cell, RefCell};
use std::panic::Location;
use std::rc::{Rc, Weak};

/// The window of a panel, and where the panel stands in it.
type Cover = (WindowId, Weak<Cell<Bounds<Pixels>>>);

thread_local! {
    /// The panels on the screen that may cover an [`unless_covered`] bar. The window keeps each while its panel is drawn,
    /// also from a cached view, whose panel isn't laid out again.
    static COVERS: RefCell<Vec<Cover>> = const { RefCell::new(Vec::new()) };
}

/// A child of a panel that opens over an [`unless_covered`] bar: tells the bar where the panel stands.
pub fn cover() -> impl IntoElement {
    canvas(|bounds, window, _| stands_at(bounds, window), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

fn stands_at(bounds: Bounds<Pixels>, window: &mut Window) {
    let place = window.with_global_id("cover".into(), |id, window| {
        window.with_element_state(id, |place: Option<Rc<Cell<Bounds<Pixels>>>>, _| {
            let place = place.unwrap_or_default();
            (Rc::downgrade(&place), place)
        })
    });
    if let Some(place) = place.upgrade() {
        place.set(bounds);
    }
    COVERS.with_borrow_mut(|covers| {
        covers.retain(|(_, other)| other.strong_count() > 0 && !other.ptr_eq(&place));
        covers.push((window.window_handle().window_id(), place));
    });
}

fn is_covered(bar: Bounds<Pixels>, window: &Window) -> bool {
    let here = window.window_handle().window_id();
    let over = |panel: Rc<Cell<Bounds<Pixels>>>| bar.is_contained_within(&panel.get().dilate(px(0.5)));
    COVERS.with_borrow(|covers| covers.iter().any(|(there, panel)| *there == here && panel.upgrade().is_some_and(over)))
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
        let nothing = (floating() && is_covered(bar, window)).then(|| ContentMask { bounds: Bounds::default() });
        window.with_content_mask(nothing, |window| self.0.paint(window, cx));
    }
}
