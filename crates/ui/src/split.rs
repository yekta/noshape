//! A split button while the menu of either half is open: both halves keep the fills they have under the pointer.

use crate::{paint, px};
use gpui_kit::{App, Bounds, Corners, Global, Hitbox, HitboxBehavior, IntoElement, Pixels, Styled, Window, WindowId, canvas, fill};
use noshape_theme::Color;
use std::cell::RefCell;
use std::rc::Rc;

/// The button whose menu is open, and its window.
#[derive(Default)]
struct Opener(Option<(WindowId, Bounds<Pixels>)>);

impl Global for Opener {}

/// `button` has its menu open in `window`.
pub fn menu_opened_by(button: Option<Bounds<Pixels>>, window: &Window, cx: &mut App) {
    cx.set_global(Opener(button.map(|b| (window.window_handle().window_id(), b))));
}

/// No menu is open any more.
pub fn menu_gone(cx: &mut App) {
    cx.set_global(Opener(None));
}

/// Whether the open menu is that of `half` or of the half that touches it.
fn holds_menu(half: Bounds<Pixels>, window: &Window, cx: &App) -> bool {
    let Some((id, button)) = cx.try_global::<Opener>().and_then(|o| o.0) else { return false };
    id == window.window_handle().window_id() && button.dilate(px(0.5)).intersects(&half)
}

/// The place under the pointer that lights both halves up by itself.
pub(crate) type Whole = Rc<RefCell<Option<Hitbox>>>;

pub(crate) fn whole(place: &Whole) -> impl IntoElement + use<> {
    let place = place.clone();
    canvas(move |bounds, window, _| *place.borrow_mut() = Some(window.insert_hitbox(bounds, HitboxBehavior::Normal)), |_, _, _, _| {}).absolute().inset_0()
}

/// The fill of a half (`first`: the left one) while the menu is open and the pointer doesn't light it up already.
pub(crate) fn held(first: bool, color: Color, radius: Pixels, place: &Whole) -> impl IntoElement + use<> {
    let place = place.clone();
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            let lit = place.borrow().as_ref().is_some_and(|h| h.is_hovered(window));
            if lit || !holds_menu(bounds, window, cx) {
                return;
            }
            let none = Pixels::ZERO;
            let (left, right) = if first { (radius, none) } else { (none, radius) };
            window.paint_quad(fill(bounds, paint(color)).corner_radii(Corners { top_left: left, bottom_left: left, top_right: right, bottom_right: right }));
        },
    )
    .absolute()
    .inset_0()
}
