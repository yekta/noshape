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

/// A child of a strip that a [`crate::measure_hung`] panel covers: tells the panel where the strip stands.
pub fn strip_place(place: StripPlace) -> impl IntoElement {
    canvas(move |bounds, _, _| place.set(bounds), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// `panel` in a room whose lower edge is that of the bar at the view's bottom right. It hangs from the upper end of the
/// `strip` it lies over, `top` into the room where there is none, and covers all of the strip. It ends clear of the bar or
/// lies over all of it.
pub(crate) fn hung<E: Styled + IntoElement>(panel: E, top: Pixels, strip: StripPlace) -> Hung {
    Hung { panel: panel.min_h_full().max_h_full().into_any_element(), top, strip }
}

pub(crate) struct Hung {
    panel: AnyElement,
    top: Pixels,
    strip: StripPlace,
}

impl IntoElement for Hung {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Hung {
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
        let t = t();
        let bar = px(t.size.md.height + 2. * t.space.xs);
        let strip = Some(self.strip.get()).filter(|strip| strip.left() < room.right() && room.left() < strip.right());
        let first = strip.map_or(room.top() + self.top, |strip| strip.top()).max(room.top());
        let width = AvailableSpace::Definite(room.size.width);
        let whole = self.panel.layout_as_root(size(width, AvailableSpace::MaxContent), window, cx).height;
        let whole = strip.map_or(whole, |strip| whole.max(strip.size.height));
        let clear = first + whole + px(t.shell.side) + bar <= room.bottom();
        // A room lower than the bar: the panel starts higher.
        let height = if clear { whole } else { (room.bottom() - first).max(bar) };
        let top = if clear { first } else { room.bottom() - height };
        self.panel.layout_as_root(size(width, AvailableSpace::Definite(height)), window, cx);
        self.panel.prepaint_at(point(room.left(), top), window, cx);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        self.panel.paint(window, cx);
    }
}
