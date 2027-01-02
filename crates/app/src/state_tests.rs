//! States switch at once (docs/DESIGN.md "Components"): what the component library draws between two states takes no time.

use gpui_kit::base::spring;
use gpui_kit::component::Theme;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, Window, div};
use std::{cell::Cell, rc::Rc};

/// Draws what a checkbox's tick does: a spring towards its state.
struct Tick {
    on: bool,
    shown: Rc<Cell<f32>>,
}

impl Render for Tick {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let policy = cx.global::<Theme>().motion.spring_control;
        self.shown.set(spring("tick", if self.on { 1. } else { 0. }, policy, window, cx));
        div()
    }
}

#[gpui::test]
fn a_state_shows_in_the_next_frame(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(|cx| cx.set_reduce_motion(false));
    for at_once in [false, true] {
        if at_once {
            cx.update(crate::theme::states_at_once);
        }
        let shown = Rc::new(Cell::new(-1.));
        let (tick, cx) = cx.add_window_view(|_, _| Tick { on: false, shown: shown.clone() });
        tick.update(cx, |tick, cx| {
            tick.on = true;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(shown.get() == 1., at_once, "{}", shown.get());
    }
}
