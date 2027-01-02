//! The room around what lights up: beside a page's tabs, and between a number field's arrows and what is typed in it.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Modifiers, Render, VisualTestContext, Window, WindowBounds, WindowOptions, div, px, size};

const TABS: [&str; 2] = ["Sketch", "Part Studio"];

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tabs = TABS.into_iter().enumerate().map(|(i, name)| page_tab(div().id(name), i == 1).child(div().debug_selector(move || name.into()).child(name)));
        let arrows = [true, false].map(|up| {
            let name = if up { "up" } else { "down" };
            field_arrow(div().id(name).debug_selector(move || name.into()), div())
        });
        let field = div().debug_selector(|| "field".into()).relative().w(px(120.)).h(px(t().size.control)).pr(field_arrows_room()).child(field_arrows(arrows)).child(div().debug_selector(|| "typed".into()).size_full());
        div().size_full().p(px(20.)).child(div().flex().h(px(40.)).gap(px(t().space.lg)).children(tabs)).child(field)
    }
}

fn page(cx: &mut TestAppContext) -> gpui_kit::AnyWindowHandle {
    let bounds = gpui_kit::Bounds { origin: Default::default(), size: size(px(400.), px(200.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    cx.update(|cx| cx.open_window(options, |_, cx| cx.new(|_| Page))).unwrap().into()
}

#[gpui::test]
fn a_tabs_lit_box_has_room_beside_its_text_and_above_the_line(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let window = page(cx);
            let mut cx = VisualTestContext::from_window(window, cx);
            cx.run_until_parked();
            for name in TABS {
                let word = cx.debug_bounds(name).unwrap();
                cx.simulate_mouse_move(word.center(), None, Modifiers::default());
                cx.run_until_parked();
                let fill = paint(t().state.hover);
                let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
                let lit: Vec<_> = quads.iter().filter(|q| q.background.as_solid() == Some(fill)).map(|q| q.bounds.map(|v| px(v.0 / scale))).collect();
                let [lit] = lit[..] else { panic!("{theme}, {name}: {lit:?}") };
                let near = |a: gpui_kit::Pixels, b: gpui_kit::Pixels| (a - b).abs() <= px(0.6);
                assert!(near(word.left() - lit.left(), px(t().space.sm)) && near(lit.right() - word.right(), px(t().space.sm)), "{theme}, {name}: {lit:?} around {word:?}");
                assert!(lit.bottom() <= px(20. + 40. - t().space.xxs - 1.), "{theme}, {name}: {lit:?} on the line under the tabs");
            }
        });
    }
}

#[gpui::test]
fn a_number_fields_arrows_are_cells_clear_of_what_is_typed(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        let window = page(cx);
        let mut cx = VisualTestContext::from_window(window, cx);
        cx.run_until_parked();
        let [up, down, typed, field] = ["up", "down", "typed", "field"].map(|name| cx.debug_bounds(name).unwrap());
        for arrow in [up, down] {
            assert_eq!(arrow.size, size(px(t().size.xs.height), px(t().size.xs.height)));
            assert!(typed.right() <= arrow.left() && arrow.right() < field.right() && arrow.top() > field.top() && arrow.bottom() < field.bottom(), "{arrow:?} in {field:?}, typed {typed:?}");
        }
        assert!((up.left() - down.right()).abs() >= px(t().space.xxs) || (down.left() - up.right()).abs() >= px(t().space.xxs));
        assert!(!up.intersects(&down), "{up:?} on {down:?}");
    });
}
