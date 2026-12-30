//! A shadow is never cut (docs/DESIGN.md): what is painted after a card, but belongs under all of them, stays under its shadow.
use crate::{behind, ground, ground_fill, t, toolbar_card, view_marks};
use gpui::TestAppContext;
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, VisualTestContext, Window, WindowOptions, black, div, px, white};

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

/// A view between a toolbar's card and the tabs with marks that run up and down out of it, as a dimension of a sketch does.
struct Marked;

impl Render for Marked {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mark = div().absolute().top(px(-30.)).left(px(100.)).w(px(20.)).h(px(60.)).bg(white());
        let low = div().absolute().bottom(px(-90.)).left(px(100.)).w(px(24.)).h(px(100.)).bg(white());
        let view = div().relative().flex_1().w_full().child(view_marks(div().absolute().inset_0().child(mark).child(low)));
        div().size_full().pb(px(crate::page_end())).flex().flex_col().child(div().h(px(t().shell.toolbar)).child(toolbar_card())).child(view)
    }
}

#[gpui::test]
fn a_mark_over_the_view_runs_on_to_the_toolbars_card_and_to_the_panels_end(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| gpui_kit::AppContext::new(cx, |_| Marked)).unwrap());
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let card = cx.debug_bounds("toolbar-card").expect("the toolbar");
            let (quads, scale) = cx.update(|window, _| (window.painted_quads(), window.scale_factor()));
            let mark = quads.iter().find(|q| q.background == white().into() && q.bounds.size.width == px(20.).scale(scale)).expect("the mark is painted");
            assert_eq!(mark.bounds.origin.y, px(t().shell.toolbar - 30.).scale(scale), "{theme}: the mark stands where the view puts it");
            assert_eq!(mark.content_mask.bounds.top(), card.bottom().scale(scale), "{theme}: it shows up to the card");
            let low = quads.iter().find(|q| q.background == white().into() && q.bounds.size.width == px(24.).scale(scale)).expect("the low mark is painted");
            let end = cx.update(|window, _| window.viewport_size().height) - px(crate::page_end());
            assert_eq!(low.content_mask.bounds.bottom(), end.scale(scale), "{theme}: it shows down to where the panels end");
        });
    }
}
