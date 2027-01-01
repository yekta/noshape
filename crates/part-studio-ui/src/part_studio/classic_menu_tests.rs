//! Classic's lists of choices and of tools look as the UI library drew them up to v0.4.115, now that they are the app's
//! own menu. The library still draws the other half of each comparison. What a list does is tested in both looks.

use crate::os_menu::{OsMenu, OsMenuItem, open, open_window};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Context, Entity, IntoElement, Modifiers, Pixels, Point, Render, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size};
use std::{cell::Cell, rc::Rc};

/// Where both lists open.
const AT: Point<Pixels> = Point { x: px(60.), y: px(30.) };

struct Page(Option<Entity<PopupMenu>>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(div().absolute().left(AT.x).top(AT.y).children(self.0.clone()))
    }
}

/// A list's boxes and names as drawn, the pointer on its second row.
#[derive(PartialEq, Debug)]
struct Drawn {
    boxes: Vec<String>,
    names: Vec<(Point<Pixels>, Pixels)>,
}

fn drawn(cx: &mut VisualTestContext, names: &[&'static str]) -> Drawn {
    // (The library's list learns after its first frame that it has to scroll.)
    for _ in 0..3 {
        cx.update(|w, _| w.refresh());
        cx.run_until_parked();
    }
    let second = cx.debug_bounds(names[1]).expect("the second row").center();
    cx.simulate_mouse_move(second, None, Modifiers::none());
    cx.run_until_parked();
    let scale = cx.update(|w, _| w.scale_factor());
    let boxes = cx.update(|w, _| w.painted_quads()).into_iter().filter(|q| q.bounds.origin.x.0 >= f32::from(AT.x) * scale && !(q.background.is_transparent() && q.border_widths.left.0 == 0.));
    let mut boxes: Vec<String> = boxes.map(|q| format!("{:?} {:?} {:?} {:?} {:?}", q.bounds, q.background, q.corner_radii, q.border_widths, if q.border_widths.left.0 > 0. { Some(q.border_color) } else { None })).collect();
    boxes.sort();
    Drawn { boxes, names: names.iter().map(|n| cx.debug_bounds(n).unwrap_or_else(|| panic!("{n} is drawn"))).map(|b| (b.origin, b.size.height)).collect() }
}

fn window(cx: &mut TestAppContext, page: impl FnOnce(&mut Window, &mut App) -> Page) -> VisualTestContext {
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(0.), px(0.)), size: size(px(600.), px(400.)) })), ..Default::default() };
    let (w, _) = cx.update(|cx| open_window(options, cx, |w, cx| { let page = page(w, cx); cx.new(|_| page) })).unwrap();
    VisualTestContext::from_window(w, cx)
}

fn compare(cx: &mut TestAppContext, what: &str, names: &[&'static str], library: impl FnOnce(PopupMenu, &Window) -> PopupMenu + 'static, ours: impl FnOnce(OsMenu) -> OsMenu + 'static) {
    let mut cx1 = window(cx, |w, cx| Page(Some(PopupMenu::build(w, cx, |m, w, _| library(m, w)))));
    let was = drawn(&mut cx1, names);
    let mut cx2 = window(cx, |_, _| Page(None));
    cx2.update(|w, cx| {
        let menu = OsMenu::build(w, cx, |m, _, _| ours(m));
        open(AT, menu, w, cx);
    });
    let is = drawn(&mut cx2, names);
    assert_eq!(is.names, was.names, "{what}: the names' places");
    assert_eq!(is.boxes, was.boxes, "{what}: the boxes");
}

#[gpui::test]
fn a_list_of_choices_is_drawn_as_the_librarys(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "a_list_of_choices_is_drawn_as_the_librarys", crate::theme::set_dark) {
        return;
    }
    cx.update(gpui_kit::init);
    let names = ["name:Inch", "name:Meter", "name:Millimeter"];
    let row = move |i: usize| PopupMenuItem::element(move |_, _| div().debug_selector(move || names[i].into()).child(&names[i][5..])).checked(i == 0);
    compare(cx, "choices", &names, move |m, _| (0..3).fold(m, |m, i| m.item(row(i))), move |m| (0..3).fold(m.choice_list(), |m, i| m.item(OsMenuItem::new(&names[i][5..]).checked(i == 0))));
}

/// A row of the toolbar's menus up to v0.4.115.
fn tool_row(name: &'static str, keys: Option<&'static str>) -> PopupMenuItem {
    PopupMenuItem::element(move |_, _| {
        let name_box = div().debug_selector(move || format!("name:{name}")).flex_1().mr(px(4.)).text_size(px(14.)).text_color(noshape_ui::paint(noshape_ui::t().text.primary)).child(name);
        div().flex().items_center().gap(px(4.)).py(px(6.)).pl(px(5.)).relative().w_full().child(div().flex_none().size(px(20.))).child(name_box).when_some(keys, |d, keys| d.child(noshape_ui::shortcut(keys)))
    })
}

const TOOLS: [&str; 16] = ["Extrude", "Revolve", "Sweep", "Loft", "Thicken", "Enclose", "Fillet", "Face blend", "Chamfer", "Draft", "Rib", "Shell", "Hole", "External thread", "Linear pattern", "Circular pattern"];

fn compare_tools(cx: &mut TestAppContext, what: &str, count: usize) {
    cx.update(gpui_kit::init);
    let names = TOOLS[..count].iter().map(|n| &*format!("name:{n}").leak()).collect::<Vec<&'static str>>();
    let keys = |i: usize| (i == 0).then_some("shift-e");
    let library = move |m: PopupMenu, w: &Window| {
        let m = m.min_w(px(180.)).scrollable(true).native_scrollbar(true).tool_list(true).max_h(w.viewport_size().height * 0.75);
        (0..count).fold(m, |m, i| m.item(tool_row(TOOLS[i], keys(i))))
    };
    compare(cx, what, &names, library, move |m| (0..count).fold(m.tool_list(), |m, i| m.item(crate::ui::tool_item(TOOLS[i], "extrude", keys(i)))));
}

#[gpui::test]
fn a_short_list_of_tools_is_drawn_as_the_librarys(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "a_short_list_of_tools_is_drawn_as_the_librarys", crate::theme::set_dark) {
        return;
    }
    compare_tools(cx, "3 tools", 3);
}

#[gpui::test]
fn a_long_list_of_tools_scrolls_as_the_librarys(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "a_long_list_of_tools_scrolls_as_the_librarys", crate::theme::set_dark) {
        return;
    }
    compare_tools(cx, "16 tools", 16);
}

/// Whether `list` is still there after a letter is typed.
fn open_after_a_letter(cx: &mut TestAppContext, list: impl FnOnce(OsMenu) -> OsMenu + 'static) -> bool {
    let mut cx = window(cx, |_, _| Page(None));
    cx.update(|w, cx| {
        let menu = OsMenu::build(w, cx, |m, _, _| list(m).item(OsMenuItem::new("Extrude")).item(OsMenuItem::new("Revolve")));
        open(AT, menu, w, cx);
    });
    cx.run_until_parked();
    assert!(cx.update(|_, cx| crate::os_menu::is_open(cx)), "the list opens");
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    cx.update(|_, cx| crate::os_menu::is_open(cx))
}

/// cl-tool-menu-keys: a split tool's list and a button's choices keep still, as the library's did; a context menu closes
/// and hands the key on.
#[gpui::test]
fn a_letter_leaves_the_lists_of_tools_and_choices_open(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let still = [open_after_a_letter(cx, OsMenu::tool_list), open_after_a_letter(cx, OsMenu::choice_list), open_after_a_letter(cx, |m| m)];
    assert_eq!(still, [true, true, false]);
}

/// A list of tools longer than three quarters of the window scrolls under the wheel to its last row, which a click takes.
#[gpui::test]
fn a_long_list_of_tools_scrolls_to_its_last_row(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_long_list_of_tools_scrolls_to_its_last_row", crate::theme::set_dark) {
        return;
    }
    cx.update(gpui_kit::init);
    let taken = Rc::new(Cell::new(None));
    let mut cx = window(cx, |_, _| Page(None));
    cx.update(|w, cx| {
        let row = |i: usize| {
            let taken = taken.clone();
            crate::ui::tool_item(TOOLS[i], "extrude", None).on_click(move |_, _, _| taken.set(Some(TOOLS[i])))
        };
        let menu = OsMenu::build(w, cx, |m, _, _| (0..TOOLS.len()).fold(m.tool_list(), |m, i| m.item(row(i))));
        open(AT, menu, w, cx);
    });
    let last = |cx: &mut VisualTestContext| {
        cx.update(|w, _| w.refresh());
        cx.run_until_parked();
        cx.debug_bounds("name:Circular pattern").expect("the last row")
    };
    let foot = AT.y + px(300.);
    let below = last(&mut cx);
    assert!(below.top() > foot, "the last row starts below the list's foot: {below:?}");
    let first = cx.debug_bounds("name:Extrude").expect("the first row").center();
    cx.simulate_event(ScrollWheelEvent { position: first, delta: ScrollDelta::Pixels(point(px(0.), px(-2000.))), ..Default::default() });
    let shown = last(&mut cx);
    assert!(shown.top() > AT.y && shown.bottom() <= foot, "the last row after the wheel: {shown:?}, the list's foot at {foot:?}");
    cx.simulate_click(shown.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(taken.get(), Some("Circular pattern"));
}
