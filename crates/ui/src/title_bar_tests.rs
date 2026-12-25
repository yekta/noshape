//! One title bar in every window (docs/DESIGN.md): 40 px high, and all that stands on it on its middle line.
use crate::{logo, t, title_bar, title_bar_button, window_options};
use gpui::TestAppContext;
use gpui_kit::{Bounds, Context, InteractiveElement as _, IntoElement, ParentElement, Pixels, Render, Styled, VisualTestContext, Window, div, px};

struct Bar;

impl Render for Bar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mark = |size| div().debug_selector(|| "mark".into()).size(px(size));
        let button = title_bar_button(div().w(px(32.))).debug_selector(|| "button".into());
        let row = div().size_full().flex().items_center().child(logo("logo", mark).debug_selector(|| "logo".into())).child(button);
        div().size_full().child(div().debug_selector(|| "bar".into()).child(title_bar(|bar| bar).child(row)))
    }
}

fn middle(b: Bounds<Pixels>) -> Pixels {
    b.origin.y + b.size.height / 2.
}

#[gpui::test]
fn all_on_the_title_bar_stands_on_its_middle_line(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let options = window_options();
            let mac = options.titlebar.as_ref().and_then(|bar| bar.traffic_light_position).expect("the Mac's buttons have a place");
            let window = cx.update(|cx| cx.open_window(options, |_, cx| gpui_kit::AppContext::new(cx, |_| Bar)).unwrap());
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let mut at = |name: &'static str| cx.debug_bounds(name).unwrap_or_else(|| panic!("{theme}: no {name}"));
            let (bar, logo, mark, button) = (at("bar"), at("logo"), at("mark"), at("button"));
            assert_eq!(bar.size.height, px(40.), "{theme}");
            assert_eq!([middle(logo), middle(mark), middle(button), mac.y + px(7.)], [middle(bar); 4], "{theme}");
            assert_eq!((mark.size.width, logo.size.height, button.size.height), (px(22.), px(t().size.control), px(t().size.control)), "{theme}");
        });
    }
}
