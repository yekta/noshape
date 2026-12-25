//! A shadow is never cut (docs/DESIGN.md): what is painted after a card, but belongs under all of them, stays under its shadow.
use crate::{behind, ground, ground_fill, toolbar_card};
use gpui::TestAppContext;
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, VisualTestContext, Window, WindowOptions, black, div, px};

/// A toolbar's card, and a view under it whose picture starts 8 px below the card.
struct Studio;

impl Render for Studio {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let view = div().relative().flex_1().w_full().bg(ground_fill(black())).child(behind(div().absolute().inset_0().bg(black())));
        div().size_full().flex().flex_col().children(ground()).child(div().h(px(54.)).child(toolbar_card())).child(view)
    }
}

#[gpui::test]
fn a_view_lies_under_the_shadows_of_the_cards(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| gpui_kit::AppContext::new(cx, |_| Studio)).unwrap());
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let (quads, shadows) = cx.update(|window, _| (window.painted_quads(), window.painted_shadows()));
            let view = quads.iter().find(|q| q.background == black().into()).expect("the view is painted");
            let under = quads.iter().map(|q| q.order).min().expect("the ground is painted");
            let first = shadows.iter().map(|s| s.order).min().expect("the card has a shadow");
            assert!(under < view.order && view.order < first, "{theme}: ground {under}, view {}, shadow {first}", view.order);
            assert!(quads.iter().filter(|q| q.order > first).all(|q| q.bounds.size.height < view.bounds.size.height), "{theme}: a fill lies over the shadow");
        });
    }
}
