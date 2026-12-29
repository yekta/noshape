//! A bar under a panel's rounder corner shows nothing of itself around it.
use crate::{cover, floating, unless_covered};
use gpui::TestAppContext;
use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement, Render, StyleRefinement, Styled, VisualTestContext, Window, WindowOptions, black, div, point, px, white,
};

/// A bar at the window's bottom right, and a panel over it that ends `up` above the bar's lower edge.
struct View {
    up: f32,
    clicks: usize,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = div().debug_selector(|| "bar".into()).absolute().right(px(12.)).bottom(px(12.)).w(px(100.)).h(px(36.)).bg(black()).shadow_md().on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, _| this.clicks += 1));
        let panel = div().absolute().right(px(12.)).bottom(px(12. + self.up)).w(px(240.)).h(px(300.)).bg(white()).occlude().child(cover());
        div().size_full().child(unless_covered(bar)).child(panel)
    }
}

#[gpui::test]
fn a_bar_is_painted_unless_a_panel_covers_all_of_it(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for theme in ["light", "dark", "classic-light"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            for up in [0., 10.] {
                let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| gpui_kit::AppContext::new(cx, |_| View { up, clicks: 0 })).unwrap());
                let mut cx = VisualTestContext::from_window(window.into(), cx);
                cx.run_until_parked();
                let (quads, shadows) = cx.update(|window, _| (window.painted_quads(), window.painted_shadows()));
                let painted = (quads.iter().any(|q| q.background == black().into()), !shadows.is_empty());
                let seen = up > 0. || !floating();
                assert_eq!(painted, (seen, seen), "{theme}: the bar and its shadow, the panel {up} px up");
                // Its lower edge, which the panel leaves free where it stands higher.
                let bar = cx.debug_bounds("bar").expect("the bar keeps its place");
                cx.simulate_click(point(bar.center().x, bar.bottom() - px(4.)), Modifiers::default());
                assert_eq!(window.read_with(&cx, |view, _| view.clicks).unwrap(), usize::from(up > 0.), "{theme}: clicks on the bar, the panel {up} px up");
            }
        });
    }
}

/// A panel over the bar in a view of its own, which is drawn again only when it changes.
struct Panel {
    up: f32,
    renders: usize,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        div().size_full().child(div().absolute().right(px(12.)).bottom(px(12. + self.up)).w(px(240.)).h(px(300.)).bg(white()).occlude().child(cover()))
    }
}

struct Layers {
    panel: Option<Entity<Panel>>,
}

impl Render for Layers {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let bar = div().absolute().right(px(12.)).bottom(px(12.)).w(px(100.)).h(px(36.)).bg(black());
        let bar = if self.panel.is_some() { unless_covered(bar).into_any_element() } else { bar.into_any_element() };
        let layer = StyleRefinement::default().absolute().top_0().left_0().size_full();
        div().size_full().child(bar).children(self.panel.clone().map(|panel| panel.cached(layer)))
    }
}

#[gpui::test]
fn a_panel_that_is_not_drawn_again_still_covers_the_bar(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        let panel = cx.new(|_| Panel { up: 0., renders: 0 });
        let layers = Layers { panel: Some(panel.clone()) };
        let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| layers)).unwrap());
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        let painted = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.painted_quads().iter().any(|q| q.background == black().into()))
        };
        assert!(!painted(&mut cx), "the panel covers the bar");
        let renders = panel.read_with(&cx, |panel, _| panel.renders);
        for _ in 0..3 {
            window.update(&mut cx, |_, _, cx| cx.notify()).unwrap();
            assert!(!painted(&mut cx), "the bar alone is drawn again");
        }
        assert_eq!(panel.read_with(&cx, |panel, _| panel.renders), renders, "the panel's layer is reused");
        for (up, seen) in [(10., true), (0., false)] {
            panel.update(&mut cx, |panel, cx| {
                panel.up = up;
                cx.notify();
            });
            window.update(&mut cx, |_, _, cx| cx.notify()).unwrap();
            assert_eq!(painted(&mut cx), seen, "the panel {up} px up");
        }
        window
            .update(&mut cx, |layers, _, cx| {
                layers.panel = None;
                cx.notify();
            })
            .unwrap();
        assert!(painted(&mut cx), "the closed panel leaves the bar");
    });
}
