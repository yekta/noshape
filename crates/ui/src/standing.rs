use crate::t;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Style, Styled, Window,
    canvas, point, px, relative, size,
};
use std::cell::Cell;
use std::panic::Location;
use std::rc::Rc;

/// Where a strip of buttons was last drawn in its window.
pub type StripPlace = Rc<Cell<Bounds<Pixels>>>;

/// A child of a strip that a [`crate::measure_low`] panel covers: tells the panel where the strip stands.
pub fn strip_place(place: StripPlace) -> impl IntoElement {
    canvas(move |bounds, _, _| place.set(bounds), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// `panel` at the lower end of its room, over the bar there. It is as high as its content, and where it would end over
/// the `strip` beside its own place or right under it, it goes up to the strip's upper end. The room is drawn `moved`
/// down from its own place.
pub(crate) fn standing<E: Styled + IntoElement>(panel: E, strip: StripPlace, moved: Pixels) -> Standing {
    Standing { panel: panel.min_h_full().max_h_full().into_any_element(), strip, moved }
}

pub(crate) struct Standing {
    panel: AnyElement,
    strip: StripPlace,
    moved: Pixels,
}

impl IntoElement for Standing {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Standing {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let style = Style { size: size(relative(1.).into(), relative(1.).into()), ..Style::default() };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, room: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        let width = AvailableSpace::Definite(room.size.width);
        let whole = self.panel.layout_as_root(size(width, AvailableSpace::MaxContent), window, cx).height;
        let height = stands(room.bottom() - self.moved, whole, self.strip.get()).min(room.size.height);
        self.panel.layout_as_root(size(width, AvailableSpace::Definite(height)), window, cx);
        self.panel.prepaint_at(point(room.left(), room.bottom() - height), window, cx);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        self.panel.paint(window, cx);
    }
}

/// How high a panel stands on `bottom`.
fn stands(bottom: Pixels, whole: Pixels, strip: Bounds<Pixels>) -> Pixels {
    let top = bottom - whole;
    if strip.top() < top && top < strip.bottom() + px(t().shell.side) { bottom - strip.top() } else { whole }
}
