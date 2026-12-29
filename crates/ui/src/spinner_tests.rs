//! The loading spinner over the 3D view.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, VisualTestContext, Window, div, px, size};

struct Stage;

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().items_center().child(view_spinner())
    }
}

#[gpui::test]
fn the_spinners_disc_stands_six_px_round_its_ring(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for (theme, disc) in [("light", 36.), ("dark", 36.), ("classic-light", 50.), ("classic-dark", 50.)] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let window = cx.update(|cx| cx.open_window(Default::default(), |_, cx| cx.new(|_| Stage)).unwrap());
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            assert_eq!(cx.debug_bounds("view-spinner").expect("a spinner").size, size(px(disc), px(disc)), "{theme}");
        });
    }
}
