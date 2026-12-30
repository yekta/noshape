use crate::{brand, floating, paint, t};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, InteractiveElement as _, IntoElement, ParentElement as _, Point, Stateful, Styled, WindowOptions, div, point, px, transparent_black};

/// The height of the Mac's close, minimise and zoom buttons.
const MAC_BUTTON: f32 = 14.;

/// The bar at a window's top: the new look's is the same in every window and stands on the window's ground; `classic` styles Classic's.
pub fn title_bar(classic: impl FnOnce(TitleBar) -> TitleBar) -> TitleBar {
    if !floating() {
        return classic(TitleBar::new());
    }
    TitleBar::new().h(px(t().shell.navbar)).bg(transparent_black()).border_b(px(0.))
}

/// The mark and the name at the start of a [`title_bar`]. `mark` draws the mark in the size given.
pub fn logo<M: IntoElement>(id: &'static str, mark: impl FnOnce(f32) -> M) -> Stateful<Div> {
    let t = t();
    let (ring, hover) = (t.size.focus_ring, paint(t.state.hover));
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(t.shell.brand_gap))
        .map(|d| {
            if !floating() {
                return d.pl(px(t.space.sm));
            }
            d.h(px(t.size.control))
                .px(px(t.space.sm - ring))
                .rounded(px(t.radius.control))
                .border(px(ring))
                .border_color(transparent_black())
                .focus_visible(|s| s.border_color(paint(t.border.focus)))
                .hover(move |s| s.bg(hover))
        })
        .child(mark(t.shell.brand_mark))
        .child(brand().child("Noshape"))
}

/// A button on a [`title_bar`], as high as a control; Classic's keeps its own look.
pub fn title_bar_button<E: Styled>(button: E) -> E {
    let t = t();
    if floating() { button.h(px(t.size.control)).rounded(px(t.radius.control)) } else { button }
}

/// A [`title_bar_button`] with an arrow or a name beside its icon.
pub fn title_bar_menu<E: Styled>(button: E) -> E {
    if floating() { title_bar_button(button).px(px(t().space.sm)) } else { button }
}

/// The options of a window with a [`title_bar`]: the Mac's window buttons on its middle line.
pub fn window_options() -> WindowOptions {
    let mut options = TitleBar::window_options();
    if floating() && let Some(bar) = options.titlebar.as_mut() {
        bar.traffic_light_position = Some(mac_buttons());
    }
    options
}

fn mac_buttons() -> Point<gpui_kit::Pixels> {
    let t = t();
    point(px(t.shell.side), px((t.shell.navbar - MAC_BUTTON) / 2.))
}
