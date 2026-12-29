use crate::t;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Style, Styled, Window,
    point, px, relative, size,
};
use std::panic::Location;

/// `panel` hung from the top of the room it stands in, whose lower edge is that of the bar at the view's bottom right: it
/// ends clear of the bar or lies over all of it, so the bar is never half covered.
pub(crate) fn hung<E: Styled + IntoElement>(panel: E) -> Hung {
    Hung(panel.min_h_full().max_h_full().into_any_element())
}

pub(crate) struct Hung(AnyElement);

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
        let width = AvailableSpace::Definite(room.size.width);
        let whole = self.0.layout_as_root(size(width, AvailableSpace::MaxContent), window, cx).height;
        let clear = whole + px(t.shell.side) + bar <= room.size.height;
        // A room lower than the bar: the panel starts higher.
        let height = if clear { whole } else { room.size.height.max(bar) };
        let top = if clear { room.top() } else { room.bottom() - height };
        self.0.layout_as_root(size(width, AvailableSpace::Definite(height)), window, cx);
        self.0.prepaint_at(point(room.left(), top), window, cx);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        self.0.paint(window, cx);
    }
}
