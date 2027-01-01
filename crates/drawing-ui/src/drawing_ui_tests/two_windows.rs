//! What is open in one window changes nothing in another.

use super::*;
use crate::ui::{PanelMove, PanelOffsets, TipSide, panel_probe, panel_title, with_tip};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{ClickEvent, Context, DragMoveEvent, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, VisualTestContext, Window, div};

const PANEL: &str = "two-windows";

/// A button with a tooltip, a field and a movable panel.
struct Page {
    panel_left: Option<Pixels>,
    clicks: usize,
    field: Entity<InputState>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = div().absolute().top(px(200.)).w(px(100.)).h(px(60.));
        let panel = match self.panel_left {
            Some(x) => panel.left(x),
            None => panel.right_0(),
        };
        let button = div().id("button").debug_selector(|| "button".into()).absolute().left(px(300.)).top(px(100.)).size(px(30.));
        let button = button.on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
            if !crate::os_menu::click_closed_menu(e, window, cx) {
                this.clicks += 1;
            }
        }));
        div()
            .size_full()
            .relative()
            .on_drag_move(|e: &DragMoveEvent<PanelMove>, _, cx| PanelOffsets.drag(e, cx))
            .child(with_tip(button, "A tooltip", TipSide::Right))
            .child(div().w(px(100.)).child(Input::new(&self.field)))
            .child(panel.child(panel_probe(PANEL)).child(panel_title(PANEL, div().h(px(20.)).debug_selector(|| "title".into()))))
    }
}

/// Two windows with a [`Page`] each, the second's panel at its right edge.
fn two_pages(cx: &mut TestAppContext) -> [(AnyWindowHandle, Entity<Page>); 2] {
    cx.update(gpui_kit::init);
    [Some(px(300.)), None].map(|panel_left| {
        let (window, page) = cx
            .update(|cx| {
                crate::os_menu::open_window(Default::default(), cx, |window, cx| {
                    let field = cx.new(|cx| InputState::new(window, cx).default_value("12 mm"));
                    cx.new(|_| Page { panel_left, clicks: 0, field })
                })
            })
            .unwrap();
        draw(cx, window);
        (window, page)
    })
}

fn open_menu(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| {
        let menu = crate::os_menu::OsMenu::build(w, cx, |m, _, _| m.item(crate::os_menu::OsMenuItem::new("Copy")));
        crate::os_menu::open(Point::new(px(600.), px(400.)), menu, w, cx);
    })
    .unwrap();
    draw(cx, window);
}

/// A press beside the menu closes it.
fn press_beside_menu(cx: &mut TestAppContext, window: AnyWindowHandle, at: Point<Pixels>) {
    VisualTestContext::from_window(window, cx).simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "the press closed the menu");
}

fn middle(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) -> Point<Pixels> {
    VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("no {id}")).center()
}

#[gpui::test]
fn a_menu_hides_the_tooltips_of_its_own_window_only(cx: &mut TestAppContext) {
    let [(first, _), (second, _)] = two_pages(cx);
    for (window, shown) in [(second, true), (first, false)] {
        let at = middle(cx, window, "button");
        VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        cx.executor().advance_clock(crate::ui::TIP_DELAY * 2);
        draw(cx, window);
        let tip = |cx: &mut TestAppContext| VisualTestContext::from_window(window, cx).debug_bounds("placed-tooltip").is_some();
        assert!(tip(cx), "a tooltip with no menu open");
        open_menu(cx, first);
        draw(cx, window);
        assert_eq!(tip(cx), shown, "with a menu open in the first window");
        press_beside_menu(cx, first, Point::new(px(500.), px(500.)));
        draw(cx, window);
    }
}

#[gpui::test]
fn a_press_that_closed_a_menu_swallows_no_click_of_another_window(cx: &mut TestAppContext) {
    let [(first, _), (second, page)] = two_pages(cx);
    let at = middle(cx, second, "button");
    open_menu(cx, first);
    press_beside_menu(cx, first, at);
    VisualTestContext::from_window(second, cx).simulate_click(at, Modifiers::default());
    assert_eq!(cx.update(|cx| page.read(cx).clicks), 1);
}

#[gpui::test]
fn a_field_left_while_a_menu_is_open_in_another_window_keeps_no_selection(cx: &mut TestAppContext) {
    let [(first, _), (second, page)] = two_pages(cx);
    let field = cx.update(|cx| page.read(cx).field.clone());
    for (menu_in, kept) in [(first, false), (second, true)] {
        cx.update_window(second, |_, w, cx| {
            w.activate_window();
            field.update(cx, |f, cx| {
                f.focus(w, cx);
                f.select_all(w, cx);
            });
        })
        .unwrap();
        draw(cx, second);
        assert!(!cx.update(|cx| field.read(cx).selected_range().is_empty()));
        open_menu(cx, menu_in);
        cx.update_window(second, |_, w, cx| w.blur(cx)).unwrap();
        draw(cx, second);
        assert_eq!(!cx.update(|cx| field.read(cx).selected_range().is_empty()), kept);
        press_beside_menu(cx, menu_in, Point::new(px(500.), px(500.)));
        draw(cx, second);
    }
}

/// The same panel stands at the other window's right edge, where it couldn't move right.
#[gpui::test]
fn a_panel_moves_from_its_place_in_its_own_window(cx: &mut TestAppContext) {
    let [(first, _), _] = two_pages(cx);
    let from = middle(cx, first, "title");
    let before = PanelOffsets.get(PANEL);
    let mut cx = VisualTestContext::from_window(first, cx);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    for step in [20., 50.] {
        cx.simulate_mouse_move(from + Point::new(px(step), px(30.)), MouseButton::Left, Modifiers::default());
    }
    cx.simulate_mouse_up(from + Point::new(px(50.), px(30.)), MouseButton::Left, Modifiers::default());
    assert_eq!(PanelOffsets.get(PANEL) - before, Point::new(px(50.), px(30.)));
}
