//! A bar under a panel's rounder corner shows nothing of itself around it.
use crate::{cover, floating, unless_covered};
use gpui::TestAppContext;
use gpui_kit::{Context, InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement, Render, Styled, VisualTestContext, Window, WindowOptions, black, div, point, px, white};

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
