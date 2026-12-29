use crate::t;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Point, Style, Styled, Window,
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
    Hung { panel: panel.min_h_full().max_h_full().into_any_element(), from: From::Top(top), strip }
}

/// `panel` at the lower end of its room, over the bar there. It is as high as its content, and where it would end over
/// the `strip` or right under it, it goes up to the strip's upper end. The room is drawn `moved` from its own place.
pub(crate) fn standing<E: Styled + IntoElement>(panel: E, strip: StripPlace, moved: Point<Pixels>) -> Hung {
    Hung { panel: panel.min_h_full().max_h_full().into_any_element(), from: From::Bottom(moved), strip }
}

enum From {
    Top(Pixels),
    Bottom(Point<Pixels>),
}

pub(crate) struct Hung {
    panel: AnyElement,
    from: From,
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
        let width = AvailableSpace::Definite(room.size.width);
        let whole = self.panel.layout_as_root(size(width, AvailableSpace::MaxContent), window, cx).height;
        let (top, height) = match self.from {
            From::Top(top) => hangs(room, top, whole, over(self.strip.get(), room)),
            From::Bottom(moved) => {
                let at = Bounds::new(room.origin - moved, room.size);
                let height = stands(at, whole, over(self.strip.get(), at));
                (room.bottom() - height, height)
            }
        };
        self.panel.layout_as_root(size(width, AvailableSpace::Definite(height)), window, cx);
        self.panel.prepaint_at(point(room.left(), top), window, cx);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        self.panel.paint(window, cx);
    }
}

/// The strip where a panel in the room can lie over it.
fn over(strip: Bounds<Pixels>, room: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    (strip.left() < room.right() && room.left() < strip.right()).then_some(strip)
}

fn hangs(room: Bounds<Pixels>, top: Pixels, whole: Pixels, strip: Option<Bounds<Pixels>>) -> (Pixels, Pixels) {
    let t = t();
    let bar = px(t.size.md.height + 2. * t.space.xs);
    let first = strip.map_or(room.top() + top, |strip| strip.top()).max(room.top());
    let whole = strip.map_or(whole, |strip| whole.max(strip.size.height));
    if first + whole + px(t.shell.side) + bar <= room.bottom() {
        return (first, whole);
    }
    // A room lower than the bar: the panel starts higher.
    let height = (room.bottom() - first).max(bar);
    (room.bottom() - height, height)
}

fn stands(room: Bounds<Pixels>, whole: Pixels, strip: Option<Bounds<Pixels>>) -> Pixels {
    let top = room.bottom() - whole;
    let cut = strip.filter(|strip| strip.top() < top && top < strip.bottom() + px(t().shell.side));
    cut.map_or(whole, |strip| room.bottom() - strip.top()).min(room.size.height)
}
