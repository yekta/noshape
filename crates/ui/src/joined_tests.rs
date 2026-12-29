//! No dead space between neighbours (docs/DESIGN.md "Components"): the pointer walks over each group pixel by pixel, in
//! every theme, and exactly one item is under it everywhere; a click there takes that item. What the items draw stays
//! `item-gap` apart all the same ("Hover shapes never touch").

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Background, Bounds, Context, Modifiers, Pixels, Render, SharedString, Stateful, VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

const NAMES: [&str; 3] = ["a", "b", "c"];

#[derive(Clone, Default)]
struct Log {
    hovered: Rc<RefCell<BTreeSet<usize>>>,
    clicked: Rc<RefCell<Vec<usize>>>,
    bare: Rc<RefCell<BTreeSet<usize>>>,
}

impl Log {
    fn hover(&self, i: usize) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
        let hovered = self.hovered.clone();
        move |on, _, _| {
            if *on { hovered.borrow_mut().insert(i) } else { hovered.borrow_mut().remove(&i) };
        }
    }

    fn click(&self, i: usize) {
        self.clicked.borrow_mut().push(i);
    }

    fn cell(&self, i: usize) -> Stateful<Div> {
        self.watch(i, div().id(NAMES[i]))
    }

    /// A part of a field: it draws no shape of its own.
    fn bare(&self, i: usize) -> Stateful<Div> {
        self.bare.borrow_mut().insert(i);
        self.cell(i)
    }

    fn watch(&self, i: usize, item: Stateful<Div>) -> Stateful<Div> {
        let log = self.clone();
        item.on_hover(self.hover(i)).on_click(move |_, _, _| log.click(i))
    }

    fn button(&self, i: usize, button: Button) -> AnyElement {
        let log = self.clone();
        button.on_hover(self.hover(i)).on_click(move |_, _, _| log.click(i)).into_any_element()
    }
}

struct Stage(Rc<dyn Fn() -> AnyElement>);

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().items_start().p(px(20.)).child(div().flex().debug_selector(|| "group".into()).child((self.0)()))
    }
}

/// Walks along the middle of what `group` draws, `down` or across, from edge to edge. The first and last `edge` px are
/// the container's own (a card's margin).
#[track_caller]
fn walk(cx: &mut TestAppContext, down: bool, edge: f32, group: impl Fn(&Log) -> AnyElement + 'static) {
    cx.update(gpui_kit::init);
    let group = Rc::new(group);
    let mut wrong = Vec::new();
    // On this thread only: the tests run side by side.
    for (theme, _) in noshape_theme::SHIPPED {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || walk_in(theme, cx, down, edge, group.clone(), &mut wrong));
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Walks along the middle and both sides of the group; what is wrong goes to `wrong`, a line for each stretch.
fn walk_in(theme: &str, cx: &mut TestAppContext, down: bool, edge: f32, group: Rc<impl Fn(&Log) -> AnyElement + 'static>, wrong: &mut Vec<String>) {
    let log = Log::default();
    let build: Rc<dyn Fn() -> AnyElement> = Rc::new({
        let (log, group) = (log.clone(), group.clone());
        move || group(&log)
    });
    let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(600.), px(400.)) };
    let window = cx.update(|cx| cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, |_, cx| cx.new(|_| Stage(build))).unwrap());
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    let area = cx.debug_bounds("group").expect("the group is drawn");
    let (from, to) = if down { (area.top(), area.bottom()) } else { (area.left(), area.right()) };
    let idle = cx.filled_shapes();
    let mut shapes: [Option<(Pixels, Pixels)>; 3] = [None; 3];
    let mut cells: [Option<(Pixels, Pixels)>; 3] = [None; 3];
    let (near, far) = if down { (area.left(), area.right()) } else { (area.top(), area.bottom()) };
    for (line, beside) in [("middle", near + (far - near) / 2.), ("first side", near + px(edge + 0.5)), ("last side", far - px(edge + 0.5))] {
        let mut at = from + px(edge + 0.5);
        let mut seen: Vec<usize> = Vec::new();
        let mut last = String::new();
        while at < to - px(edge) {
            let p = if down { point(beside, at) } else { point(at, beside) };
            cx.simulate_mouse_move(p, None, Modifiers::default());
            let hovered: Vec<usize> = log.hovered.borrow().iter().copied().collect();
            if let ("middle", &[i]) = (line, &hovered[..]) {
                cells[i] = Some((cells[i].map_or(at, |c| c.0), at));
                let new = cx.filled_shapes().into_iter().filter(|s| !idle.contains(s));
                shapes[i] = shapes[i].or(new.map(|(b, _)| along(b, down)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))));
            }
            log.clicked.borrow_mut().clear();
            cx.simulate_click(p, Modifiers::default());
            let clicked = log.clicked.borrow().clone();
            let now = if hovered.len() == 1 && clicked == hovered { String::new() } else { format!("hovered {hovered:?}, clicked {clicked:?}") };
            if now != last && !now.is_empty() {
                wrong.push(format!("{theme}, {line}: {now} from {:?} of {:?}", at - from, to - from));
            }
            last = now;
            seen.extend(hovered);
            at += px(1.);
        }
        seen.dedup();
        if seen != [0, 1, 2] {
            wrong.push(format!("{theme}, {line}: the items in order were {seen:?}"));
        }
    }
    let gap = px(t().size.item_gap);
    if gap <= px(0.) {
        return;
    }
    // An item that looks the same under the pointer is judged by the fill it always has.
    let drawn: Vec<_> = (0..3).map(|i| shapes[i].or_else(|| standing(&idle, cells[i]?, down))).collect();
    for i in 0..2 {
        match (drawn[i], drawn[i + 1]) {
            (Some(a), Some(b)) if b.0 - a.1 >= gap - px(0.01) => {}
            // Both halves of a split tool are one shape.
            (Some(a), Some(b)) if a == b => {}
            _ if [i, i + 1].iter().any(|i| log.bare.borrow().contains(i)) => {}
            (a, b) => wrong.push(format!("{theme}: the shapes of {} and {} are {a:?} and {b:?}", NAMES[i], NAMES[i + 1])),
        }
    }
}

fn along(b: Bounds<Pixels>, down: bool) -> (Pixels, Pixels) {
    if down { (b.top(), b.bottom()) } else { (b.left(), b.right()) }
}

/// The longest fill within the stretch an item answers for.
fn standing(fills: &[(Bounds<Pixels>, Background)], cell: (Pixels, Pixels), down: bool) -> Option<(Pixels, Pixels)> {
    let inside = fills.iter().map(|(b, _)| along(*b, down)).filter(|s| s.0 >= cell.0 - px(1.) && s.1 <= cell.1 + px(1.));
    inside.max_by(|a, b| (a.1 - a.0).cmp(&(b.1 - b.0)))
}

fn sign() -> AnyElement {
    glyph(Glyph::Check, 12., paint(t().text.primary)).into_any_element()
}

#[gpui::test]
fn menu_items(cx: &mut TestAppContext) {
    walk(cx, true, 0., |log| menu().w(px(200.)).children((0..3).map(|i| log.watch(i, menu_item(NAMES[i], None, NAMES[i], "", false, State::Idle)))).into_any_element());
}

#[gpui::test]
fn dropdown_rows(cx: &mut TestAppContext) {
    walk(cx, true, 1., |log| {
        let hover = paint(t().state.hover);
        dropdown_list().w(px(200.)).children((0..3).map(|i| dropdown_row(log.cell(i), false).hover(move |d| d.bg(hover)))).into_any_element()
    });
}

#[gpui::test]
fn list_rows(cx: &mut TestAppContext) {
    walk(cx, true, 0., |log| div().flex().flex_col().joined().w(px(200.)).children((0..3).map(|i| log.watch(i, row(NAMES[i], i, State::Idle)))).into_any_element());
}

/// The Features list: its rows reach the sides of the panel around them.
#[gpui::test]
fn rows_made_by_hand(cx: &mut TestAppContext) {
    walk(cx, true, 0., |log| {
        let hover = paint(t().state.hover);
        div().flex().flex_col().joined().w(px(200.)).children((0..3).map(|i| list_item(log.cell(i).h(px(28.))).hover(move |d| d.bg(hover)))).into_any_element()
    });
}

#[gpui::test]
fn sidebar_places(cx: &mut TestAppContext) {
    walk(cx, true, 12., |log| div().flex().flex_col().joined().w(px(200.)).children((0..3).map(|i| start_nav(log.cell(i), i == 1, false))).into_any_element());
}

#[gpui::test]
fn panel_rows(cx: &mut TestAppContext) {
    walk(cx, true, 1., |log| list_panel().w(px(200.)).h_auto().child(div().flex().flex_col().joined().children((0..3).map(|i| log.watch(i, row(NAMES[i], i, State::Idle))))).into_any_element());
}

#[gpui::test]
fn tools(cx: &mut TestAppContext) {
    walk(cx, false, 0., |log| toolbar_card().children((0..3).map(|i| log.button(i, tool_button(NAMES[i], sign(), None, State::Idle)))).into_any_element());
}

/// Both halves of a split tool, and the tool after it.
#[gpui::test]
fn split_tools(cx: &mut TestAppContext) {
    walk(cx, false, 0., |log| {
        let group = tool_group("split", log.button(0, split_tool_button("a", sign(), State::Idle)), log.button(1, tool_caret("b", sign(), State::Idle)));
        toolbar_card().child(group).child(log.button(2, tool_button("c", sign(), None, State::Idle))).into_any_element()
    });
}

/// The margins around the rail's and the strip's cards aren't theirs.
#[gpui::test]
fn rail_buttons(cx: &mut TestAppContext) {
    walk(cx, true, 1., |log| rail().ml_0().mb_0().children((0..3).map(|i| rail_cell(log.cell(i)).child(sign()))).into_any_element());
}

/// The arrow of a split button a screen draws itself stands in the middle between the line before it and the button's edge.
#[gpui::test]
fn a_split_buttons_arrow_is_centred(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for (theme, _) in noshape_theme::SHIPPED {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            if !floating() {
                return;
            }
            let build: Rc<dyn Fn() -> AnyElement> = Rc::new(|| {
                let arrow = div().size(px(arrow_size())).debug_selector(|| "arrow".into());
                let part = split_arrow(div().h_full().w(px(14.)).border_1()).debug_selector(|| "part".into()).child(arrow);
                split_box(div().h(px(30.)).flex().items_center().border_1()).debug_selector(|| "button".into()).child("Monitor").child(part).into_any_element()
            });
            let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Stage(build))).unwrap());
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let [arrow, part, button] = ["arrow", "part", "button"].map(|name| cx.debug_bounds(name).unwrap());
            let before = arrow.left() - part.left() - px(t().size.border);
            assert!((before - (button.right() - arrow.right())).abs() < px(0.01), "{theme}: {arrow:?} in {part:?} of {button:?}");
        });
    }
}

/// In a window too low for all of them the last whole button is the last one on show: none is cut off.
#[gpui::test]
fn a_low_rail_shows_whole_buttons_only(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for (theme, _) in noshape_theme::SHIPPED {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            if !floating() {
                return;
            }
            let low = 3. * t().shell.rail_button;
            let log = Log::default();
            let hovered = log.hovered.clone();
            let build: Rc<dyn Fn() -> AnyElement> = Rc::new(move || {
                let cell = |i: usize| rail_cell(log.cell(i)).debug_selector(move || NAMES[i].into()).child(sign());
                div().h(px(low)).flex().flex_col().child(rail().debug_selector(|| "rail".into()).children((0..3).map(cell))).into_any_element()
            });
            let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Stage(build))).unwrap());
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let rail = cx.debug_bounds("rail").unwrap();
            for name in ["a", "b"] {
                let cell = cx.debug_bounds(name).unwrap();
                assert!(cell.top() >= rail.top() && cell.bottom() <= rail.bottom(), "{theme}: {name} {cell:?} in {rail:?}");
                assert!((cell.center().x - rail.center().x).abs() < px(0.6), "{theme}: {name} {cell:?} in {rail:?}");
            }
            let hidden = cx.debug_bounds("c").unwrap();
            assert!(hidden.left() >= rail.right(), "{theme}: {hidden:?} beside {rail:?}");
            cx.simulate_mouse_move(point(rail.right() - px(0.5), hidden.center().y), None, Modifiers::default());
            assert!(!hovered.borrow().contains(&2), "{theme}: the button out of sight is under the pointer");
        });
    }
}

#[gpui::test]
fn strip_buttons(cx: &mut TestAppContext) {
    walk(cx, true, 0., |log| strip(div().flex().flex_col()).mr_0().children((0..3).map(|i| strip_cell(log.cell(i), false, false).child(sign()))).into_any_element());
}

#[gpui::test]
fn corner_buttons(cx: &mut TestAppContext) {
    walk(cx, false, 0., |log| {
        let bar = corner_tools(div().id("bar")).relative().right_0();
        bar.children((0..3).map(|i| log.button(i, icon_button(NAMES[i], sign(), Kind::Ghost, State::Idle)))).into_any_element()
    });
}

#[gpui::test]
fn search_and_its_buttons(cx: &mut TestAppContext) {
    walk(cx, false, 0., |log| {
        let field = search_box(div()).child(log.bare(0).w(px(20.)).h(px(26.))).child(log.bare(1).flex_1().h_full());
        search_line(div()).mt_0().mb_0().w(px(215.)).child(field).child(search_toggle(log.cell(2), false, sign())).into_any_element()
    });
}

#[gpui::test]
fn document_tabs(cx: &mut TestAppContext) {
    walk(cx, false, 0., |log| tab_bar().w_auto().children((0..3).map(|i| document_tab(log.cell(i).w(px(60.)), i == 1).child(NAMES[i]))).into_any_element());
}

#[gpui::test]
fn dialog_tabs(cx: &mut TestAppContext) {
    walk(cx, false, 0., |log| form_tabs((0..3).map(|i| form_tab(log.cell(i), i == 0, NAMES[i]))).w(px(240.)).into_any_element());
}

#[gpui::test]
fn chips(cx: &mut TestAppContext) {
    walk(cx, false, 1., |log| {
        let chips = (0..3).map(|i| pick_chip(log.cell(i), false, false, false).w(px(60.)).child(NAMES[i]).into_any_element()).collect();
        div().w(px(200.)).child(picks_box("box", Picking::No, chips)).into_any_element()
    });
}

/// The choices bring their own clicks, so only those are watched.
#[gpui::test]
fn segments(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let log = Log::default();
    let build: Rc<dyn Fn() -> AnyElement> = Rc::new({
        let log = log.clone();
        move || {
            let log = log.clone();
            div().w(px(200.)).child(segmented("choice", NAMES.map(SharedString::from), 0, move |i, _, _| log.click(i))).into_any_element()
        }
    });
    let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Stage(build))).unwrap());
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    let area = cx.debug_bounds("group").unwrap();
    for x in 0..200 {
        cx.simulate_click(point(area.left() + px(x as f32 + 0.5), area.center().y), Modifiers::default());
        assert_eq!(log.clicked.borrow().len(), x + 1, "a click {x} px into the choices");
    }
    let mut taken = log.clicked.borrow().clone();
    taken.dedup();
    assert_eq!(taken, [0, 1, 2]);
}

/// While a split button's menu is open both halves are filled, the arrow darker, only the outer corners round, exactly as
/// with the pointer on it; the pointer adds nothing, and a menu of another button fills neither.
#[gpui::test]
fn an_open_split_button_is_filled_whole(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let tools: Rc<dyn Fn() -> AnyElement> = Rc::new(|| {
        let halves = (div().debug_selector(|| "first".into()).child(split_tool_button("a", div(), State::Idle)), div().debug_selector(|| "second".into()).child(tool_caret("b", div(), State::Idle)));
        tool_group("split", halves.0, halves.1).into_any_element()
    });
    let panes: Rc<dyn Fn() -> AnyElement> = Rc::new(|| {
        let half = |id: &'static str, first| pane_half(div().id(id).debug_selector(move || id.into()).w(px(40.)).h(px(32.)), first, gpui_kit::black());
        pane_split(div().flex()).child(half("first", true)).child(half("second", false)).into_any_element()
    });
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            for (kind, build) in [("tool", &tools), ("pane", &panes)] {
                let build = build.clone();
                let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Stage(build))).unwrap());
                let mut cx = VisualTestContext::from_window(window.into(), cx);
                cx.run_until_parked();
                let idle = cx.filled_shapes();
                let new = |cx: &mut VisualTestContext| cx.filled_shapes().into_iter().filter(|s| !idle.contains(s)).collect::<Vec<_>>();
                let [first, second] = ["first", "second"].map(|name| cx.debug_bounds(name).unwrap());
                let open = |cx: &mut VisualTestContext, by| {
                    cx.update(|window, cx| {
                        menu_opened_by(by, window, cx);
                        window.refresh();
                    });
                    cx.run_until_parked();
                };
                let (hover, arrow) = (Background::from(paint(t().state.hover)), Background::from(paint(t().state.pressed)));
                for by in [second, first.union(&second)] {
                    open(&mut cx, Some(by));
                    assert_eq!(new(&mut cx), [(first, hover), (second, arrow)], "{theme}, {kind}, opened by {by:?}");
                }
                if kind == "tool" {
                    for half in [first, second] {
                        cx.simulate_mouse_move(half.center(), None, Modifiers::default());
                        assert_eq!(new(&mut cx), [(first, hover), (second, arrow)], "{theme}, the pointer on it too");
                    }
                    cx.simulate_mouse_move(point(px(500.), px(300.)), None, Modifiers::default());
                }
                let beside = Bounds { origin: point(second.right() + px(2.), second.top()), size: second.size };
                for by in [Some(beside), None] {
                    open(&mut cx, by);
                    assert_eq!(new(&mut cx), [], "{theme}, {kind}, opened by {by:?}");
                }
            }
        });
    }
}

/// The S toolbar: five tools to a row whose places meet and whose fills don't, in a box as round as a tool and the room
/// around it.
#[gpui::test]
fn the_s_toolbars_tools_stand_five_to_a_row(cx: &mut TestAppContext) {
    let build: Rc<dyn Fn() -> AnyElement> = Rc::new(|| {
        let tools = (0..7).map(|i| quick_tool(("tool", i as usize)).debug_selector(move || format!("tool{i}")).into_any_element()).collect();
        div().flex().items_start().child(quick_bar(div()).debug_selector(|| "bar".into()).child(quick_rows(tools, 4., 0.))).into_any_element()
    });
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        let build = build.clone();
        let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Stage(build))).unwrap());
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let [bar, first, second, fifth, sixth] = ["bar", "tool0", "tool1", "tool4", "tool5"].map(|name| cx.debug_bounds(name).unwrap());
        assert_eq!((second.left(), sixth.top(), sixth.left()), (first.right(), first.bottom(), first.left()));
        let (width, height) = quick_size(7, (0., 0.));
        assert_eq!((bar.size.width, bar.size.height), (px(width), px(height)));
        let room = px(t().menu.inset);
        assert_eq!((first.left() - bar.left() + apart(0.), bar.right() - fifth.right() + apart(0.), first.top() - bar.top() + apart(0.)), (room, room, room));
        assert_eq!(t().radius.popup, t().size.md.radius + t().menu.inset);
    });
}
