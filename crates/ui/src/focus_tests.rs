//! The keyboard's ring (docs/DESIGN.md "One focus ring"): the item's rounding plus the ring, and only after a key.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Context, FocusHandle, KeyDownEvent, Modifiers, Render, VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size};

/// An item 100 x 32 at (20, 20), with a line and its own rounding; any key takes the focus to it.
struct Item(FocusHandle, FocusHandle);

const ROUNDING: f32 = 8.;

impl Render for Item {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (item, page) = (self.0.clone(), self.1.clone());
        let to = item.clone();
        div().size_full().p(px(20.)).track_focus(&page).on_key_down(move |_: &KeyDownEvent, window, cx| window.focus(&to, cx)).child(
            div().id("item").w(px(100.)).h(px(32.)).border_1().border_color(paint(t().border.control)).rounded(px(ROUNDING)).track_focus(&item).map(|d| focus_ring(d, &item, |s| s)),
        )
    }
}

type Ring = (Bounds<f32>, f32);

/// The outlines 2 px wide on screen: where, and their rounding (gpui paints a large one as its four sides).
fn rings(cx: &mut VisualTestContext) -> Vec<Ring> {
    cx.run_until_parked();
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let two = |w: f32| (w / scale - 2.).abs() < 0.01;
        let quads = window.painted_quads();
        let mut rings: Vec<Ring> = quads.iter().filter(|q| two(q.border_widths.left.0)).map(|q| (q.bounds.map(|v| v.0 / scale), q.corner_radii.top_left.0 / scale)).collect();
        rings.dedup();
        rings
    })
}

fn around(theme: &str, cx: &mut TestAppContext) -> [Vec<Ring>; 3] {
    let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(300.), px(200.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
        let window = cx
            .update(|cx| {
                cx.open_window(options, |window, cx| {
                    let (item, page) = (cx.focus_handle(), cx.focus_handle());
                    window.focus(&page, cx);
                    cx.new(|_| Item(item, page))
                })
            })
            .unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.simulate_click(point(px(60.), px(36.)), Modifiers::default());
        let clicked = rings(&mut cx);
        cx.simulate_keystrokes("a");
        let by_key = rings(&mut cx);
        cx.simulate_mouse_move(point(px(200.), px(150.)), None, Modifiers::default());
        [clicked, by_key, rings(&mut cx)]
    })
}

#[gpui::test]
fn the_ring_is_concentric_and_only_the_keyboards(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for theme in ["light", "dark"] {
        let [clicked, by_key, after_a_move] = around(theme, cx);
        assert!(clicked.is_empty(), "{theme}: a click shows no ring: {clicked:?}");
        let ring = Bounds { origin: point(18., 18.), size: size(104., 36.) };
        assert_eq!(by_key, [(ring, ROUNDING + 2.)], "{theme}: 2 px outside the item, its rounding + 2");
        assert_eq!(after_a_move, by_key, "{theme}: it stays while the pointer moves");
    }
    for theme in ["classic-light", "classic-dark"] {
        assert!(around(theme, cx).iter().all(Vec::is_empty), "{theme} draws its own");
    }
}

/// Ten fields, 32 high, in a form 100 high; the first takes several lines.
struct Form {
    lines: gpui_kit::Entity<gpui_kit::component::input::TextareaState>,
    focus: Vec<FocusHandle>,
    scroll: FocusScroll,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::Focusable as _;
        let first = self.lines.read(cx).focus_handle(cx);
        let lines = tab_leaves(div().relative().h(px(32.)).flex_none()).child(gpui_kit::component::input::Textarea::new(&self.lines));
        div().id("form").w(px(200.)).h(px(100.)).flex().flex_col().overflow_y_scroll().track_scroll(&self.scroll.scroll).child(self.scroll.field(lines, &first)).children(
            self.focus.iter().map(|f| self.scroll.field(div().relative().h(px(32.)).flex_none(), f).track_focus(f)),
        )
    }
}

/// Tab leaves a field of several lines without typing in it, and the form shows the field the keyboard is in.
#[gpui::test]
fn a_form_shows_the_field_tab_goes_to(cx: &mut TestAppContext) {
    use gpui_kit::Focusable as _;
    cx.update(gpui_kit::init);
    let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(200.), px(100.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    let window = cx
        .update(|cx| {
            cx.open_window(options, |window, cx| {
                cx.new(|cx| Form {
                    lines: cx.new(|cx| gpui_kit::component::input::TextareaState::new(window, cx).default_value("as typed")),
                    focus: (0..9).map(|_| cx.focus_handle().tab_stop(true)).collect(),
                    scroll: FocusScroll::default(),
                })
            })
        })
        .unwrap();
    let form = window.root(cx).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.update(|window, cx| {
        let first = form.read(cx).lines.read(cx).focus_handle(cx);
        window.focus(&first, cx);
    });
    cx.run_until_parked();
    let top = |cx: &mut VisualTestContext| cx.update(|_, cx| f32::from(form.read(cx).scroll.scroll.offset().y));
    cx.simulate_keystrokes("tab");
    assert_eq!(cx.update(|_, cx| form.read(cx).lines.read(cx).value().to_string()), "as typed");
    assert!(cx.update(|window, cx| form.read(cx).focus[0].is_focused(window)), "the field after it has the keyboard");
    assert_eq!(top(&mut cx), 0., "a field in view stays where it is");
    for _ in 0..5 {
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
    }
    // The seventh field ends 224 down, and keeps its room under it.
    assert_eq!(top(&mut cx), 100. - 224. - t().space.xl);
    let form = &form;
    cx.update(|window, cx| {
        form.read(cx).scroll.scroll.set_offset(point(px(0.), px(0.)));
        window.refresh();
    });
    cx.run_until_parked();
    assert_eq!(cx.update(|_, cx| f32::from(form.read(cx).scroll.scroll.offset().y)), 0., "the wheel stays free");
}
