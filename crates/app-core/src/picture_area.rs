//! Where the picture of a view goes on past the view, in the new look: behind the toolbar and the panels out to the
//! window's edges. The view itself (its camera, fit, clicks, marks) stays the place between them, down to the strip of tabs.

use gpui_kit::{App, Bounds, Canvas, Edges, Global, Pixels, Styled as _, Window, WindowId, canvas, point, px};
use noshape_render::{Hidden, Margin};
use std::cell::RefCell;

thread_local! {
    /// The cards laid out so far in the frame, for the view that comes after them.
    static CARDS: RefCell<Vec<(WindowId, Bounds<Pixels>)>> = const { RefCell::new(Vec::new()) };
}

/// Per window, what lies between its title bar and its tabs.
#[derive(Default)]
struct PictureAreas(std::collections::HashMap<WindowId, Bounds<Pixels>>);

impl Global for PictureAreas {}

/// The views of `window` stand in `page`: they may draw on over the window's whole width, up to the page's top and down
/// to the strip of tabs under it.
pub fn set_picture_area(window: &Window, page: Bounds<Pixels>, cx: &mut App) {
    let low = point(window.viewport_size().width, page.bottom() + px(noshape_ui::t().shell.side));
    let area = Bounds::from_corners(point(px(0.), page.top()), low);
    let id = window.window_handle().window_id();
    take_cards(id);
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

/// The view at `page`, with the window's margin under it: it ends where its picture does, at the tabs, while what stands
/// over it stays in the page.
pub fn view_in(page: Bounds<Pixels>, room: Edges<Pixels>) -> (Bounds<Pixels>, Edges<Pixels>) {
    let under = room.bottom.min(px(noshape_ui::t().shell.side));
    (page.extend(Edges { bottom: under, ..Edges::default() }), Edges { bottom: room.bottom - under, ..room })
}

/// `room` in device px, even, as the renderer takes it: none when the whole picture would be larger than a texture can be.
pub fn picture_margin(room: Edges<Pixels>, scale: f32, view: (u32, u32)) -> Margin {
    const LARGEST: u32 = 8192;
    let px = |v: Pixels| ((f32::from(v) * scale).ceil().max(0.0) as u32).next_multiple_of(2);
    let margin = Margin { left: px(room.left), top: px(room.top), right: px(room.right), bottom: px(room.bottom) };
    let (w, h) = margin.picture(view.0, view.1);
    if w.max(h) > LARGEST { Margin::default() } else { margin }
}

/// Put first in a card that stands before a view in the layout: the view leaves out what lies under it. Nothing where the
/// picture ends at the card, or shows through it.
pub fn covers_view() -> Option<Canvas<()>> {
    let whole = noshape_ui::floating() && noshape_ui::t().surface.panel.a >= 1.;
    whole.then(|| canvas(|b, window, _| CARDS.with_borrow_mut(|c| c.push((window.window_handle().window_id(), b))), |_, _, _, _| {}).absolute().inset_0())
}

fn take_cards(window: WindowId) -> Vec<Bounds<Pixels>> {
    CARDS.with_borrow_mut(|cards| cards.extract_if(.., |c| c.0 == window).map(|c| c.1).collect())
}

/// What the cards before a view cover of its picture, which lies at `place`.
pub fn picture_hidden(window: &Window, place: Bounds<Pixels>, scale: f32) -> Hidden {
    let radius = noshape_ui::t().radius.panel.max(noshape_ui::t().tool.bar_radius);
    under(&take_cards(window.window_handle().window_id()), place, scale, radius)
}

/// The whole device px of the picture at `place` under the `cards`, in from their round corners.
fn under(cards: &[Bounds<Pixels>], place: Bounds<Pixels>, scale: f32, radius: f32) -> Hidden {
    let corner = px(radius * (1. - std::f32::consts::FRAC_1_SQRT_2));
    let mut hidden = Hidden::default();
    for (part, card) in hidden.0.iter_mut().zip(cards) {
        let (from, to) = (card.origin - place.origin, card.bottom_right() - place.origin);
        let first = |v: Pixels| (f32::from(v + corner) * scale).ceil().max(0.) as u32;
        let end = |v: Pixels| (f32::from(v - corner) * scale).floor().max(0.) as u32;
        *part = [first(from.x), first(from.y), end(to.x), end(to.y)];
    }
    hidden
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
    use super::{room, under};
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

    #[test]
    fn what_lies_under_a_card_ends_inside_its_round_corners() {
        let place = Bounds::new(point(px(0.), px(40.)), size(px(1000.), px(700.)));
        let card = |x, y, w, h| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let cards = [card(12., 40., 976., 44.), card(-20., 92., 320., 600.)];
        let hidden = under(&cards, place, 1.5, 10.);
        // 10 px round: 2.93 px in from each side.
        assert_eq!(hidden.0[0], [23, 5, 1477, 61]);
        assert_eq!(hidden.0[1], [0, 83, 445, 973]);
        assert_eq!(hidden.0[2..], [[0; 4]; 4]);
        // A card beside the picture hides nothing of it.
        let [x0, _, x1, _] = under(&[card(-300., 92., 200., 600.)], place, 1.5, 10.).0[0];
        assert!(x0 >= x1);
    }
}
