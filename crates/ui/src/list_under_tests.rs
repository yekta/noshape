//! A list under its field: the field's click opens and closes it, a press elsewhere closes it.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{ClickEvent, Context, Modifiers, Render, VisualTestContext, Window, WindowOptions, div, px};

struct Choice(bool);

impl Render for Choice {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let field = div().id("field").debug_selector(|| "field".into()).w_full().h(px(28.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.0 = !this.0;
            cx.notify();
        }));
        let list = self.0.then(|| div().debug_selector(|| "list".into()).h(px(60.)).into_any_element());
        let this = cx.entity();
        let field = with_list_under(field, list, move |_, cx| {
            this.update(cx, |this, cx| {
                this.0 = false;
                cx.notify();
            })
        });
        div().size_full().p(px(20.)).child(field.w(px(100.)))
    }
}

#[gpui::test]
fn a_second_click_on_the_field_closes_its_list(cx: &mut TestAppContext) {
    let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Choice(false)))).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let draw = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    };
    noshape_ui_test_support::assert_field_toggles_its_list(&mut cx, "field", "list", draw);
    let field = cx.debug_bounds("field").expect("the field");
    cx.simulate_click(field.center(), Modifiers::default());
    draw(&mut cx);
    assert!(cx.debug_bounds("list").is_some(), "open again");
    cx.simulate_click(field.center() + gpui_kit::point(px(200.), px(0.)), Modifiers::default());
    draw(&mut cx);
    assert!(cx.debug_bounds("list").is_none(), "a press beside the field closes it");
}
