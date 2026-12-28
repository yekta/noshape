//! Where the picture of a view goes on past the view, in the new look: behind the toolbar, the panels and the tabs, out to
//! the window's edges. The view itself (its camera, fit, clicks, marks) stays the place between them.

use gpui_kit::{App, Bounds, Edges, Global, Pixels, Window, WindowId, px};
use noshape_render::Margin;

/// Per window, what lies under its title bar.
#[derive(Default)]
struct PictureAreas(std::collections::HashMap<WindowId, Bounds<Pixels>>);

impl Global for PictureAreas {}

/// Views in `window` may draw on over `area`.
pub fn set_picture_area(window: &Window, area: Bounds<Pixels>, cx: &mut App) {
    let id = window.window_handle().window_id();
    if cx.try_global::<PictureAreas>().and_then(|a| a.0.get(&id).copied()) != Some(area) {
        cx.default_global::<PictureAreas>().0.insert(id, area);
    }
}

/// How far the picture of the view at `bounds` goes on past it at the `open` sides: nothing in Classic, and in a window
/// without an area.
pub fn picture_room(window: &Window, bounds: Bounds<Pixels>, open: Edges<bool>, cx: &App) -> Edges<Pixels> {
    if !noshape_ui::floating() {
        return Edges::default();
    }
    let area = cx.try_global::<PictureAreas>().and_then(|a| a.0.get(&window.window_handle().window_id()).copied());
    area.map(|area| room(area, bounds, open)).unwrap_or_default()
}

/// `room` in device px, even, as the renderer takes it: none when the whole picture would be larger than a texture can be.
pub fn picture_margin(room: Edges<Pixels>, scale: f32, view: (u32, u32)) -> Margin {
    const LARGEST: u32 = 8192;
    let px = |v: Pixels| ((f32::from(v) * scale).ceil().max(0.0) as u32).next_multiple_of(2);
    let margin = Margin { left: px(room.left), top: px(room.top), right: px(room.right), bottom: px(room.bottom) };
    let (w, h) = margin.picture(view.0, view.1);
    if w.max(h) > LARGEST { Margin::default() } else { margin }
}

fn room(area: Bounds<Pixels>, view: Bounds<Pixels>, open: Edges<bool>) -> Edges<Pixels> {
    let side = |open: bool, room: Pixels| if open { room.max(px(0.)) } else { px(0.) };
    Edges {
        top: side(open.top, view.top() - area.top()),
        right: side(open.right, area.right() - view.right()),
        bottom: side(open.bottom, area.bottom() - view.bottom()),
        left: side(open.left, view.left() - area.left()),
    }
}

#[cfg(test)]
mod tests {
    use super::room;
    use gpui_kit::{Bounds, Edges, point, px, size};

    #[test]
    fn a_picture_runs_to_the_areas_edges_at_its_open_sides() {
        let area = Bounds::new(point(px(0.), px(40.)), size(px(1000.), px(700.)));
        let view = Bounds::new(point(px(300.), px(94.)), size(px(600.), px(600.)));
        let at = |open| room(area, view, open);
        assert_eq!(at(Edges::all(true)), Edges { top: px(54.), right: px(100.), bottom: px(46.), left: px(300.) });
        assert_eq!(at(Edges { right: false, ..Edges::all(true) }).right, px(0.));
        // A view past the area (a window made smaller, before the next layout) has no room there.
        assert_eq!(room(view, area, Edges::all(true)), Edges::default());
    }
}
