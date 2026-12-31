use crate::{CellInView, CellKey, CellTyped, WideTable};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, Modifiers, MouseButton, MouseDownEvent, ParentElement as _, Render, ScrollDelta, ScrollWheelEvent, Styled as _, TestAppContext,
    VisualTestContext, Window, WindowOptions, div, point, px,
};

/// Live's narrowest panel shows 230 px of a table; its columns are 140 px wide.
#[test]
fn a_selected_cell_comes_into_view_as_in_live() {
    let (columns, view) = ([140.; 4], 230.);
    let to = |how: CellInView, col, at| how.scroll(col, &columns, view, at);
    // hm1231-ps-narrowvar: Value from the start 236; Variable type, partly there, moves nothing, nor does Name.
    assert_eq!(to(CellInView::Middle, 2, 0.), 236.);
    assert_eq!([to(CellInView::Middle, 1, 0.), to(CellInView::Middle, 3, 236.), to(CellInView::Middle, 0, 331.)], [0., 236., 331.]);
    // hm1231-ps-narrowcfg: Depth 52, Radius the far end, back on Depth and Name the start.
    assert_eq!(to(CellInView::Whole, 1, 0.), 52.);
    assert!((to(CellInView::Whole, 2, 52.) - 191.).abs() <= 1.);
    assert_eq!([to(CellInView::Whole, 1, 191.), to(CellInView::Whole, 0, 191.)], [0., 0.]);
    // hm1231-asm-narrownp2: X, Y and Z to the right, back over Y and X, and over the Name cells of three rows.
    assert_eq!([to(CellInView::Edge, 1, 0.), to(CellInView::Edge, 2, 52.)], [52., 192.]);
    assert!((to(CellInView::Edge, 3, 192.) - 331.).abs() <= 1. && (to(CellInView::Edge, 3, 199.) - 331.).abs() <= 1.);
    assert_eq!([to(CellInView::Edge, 2, 331.), to(CellInView::Edge, 1, 140.), to(CellInView::Edge, 3, 287.)], [140., 0., 280.]);
    assert_eq!([to(CellInView::Edge, 0, 331.), to(CellInView::Edge, 0, 287.), to(CellInView::Edge, 0, 20.)], [287., 243., 0.]);
    // A cell already whole beside Name stays.
    assert_eq!(CellInView::Whole.scroll(1, &columns, 400., 0.), 0.);
    assert_eq!(to(CellInView::Whole, 9, 40.), 40.);
}

/// ← and → stay in their row, ↑ and ↓ in their column, Tab and Shift+Tab go on over the row's ends, and round from the
/// empty last row to the first.
#[test]
fn a_selected_cells_keys_go_where_lives_do() {
    let to = |key: CellKey, at| key.from(at, 2, 4);
    assert_eq!([to(CellKey::Right, (0, 1)), to(CellKey::Right, (0, 3)), to(CellKey::Left, (0, 0)), to(CellKey::Left, (1, 2))], [(0, 2), (0, 0), (0, 3), (1, 1)]);
    assert_eq!([to(CellKey::Next, (0, 3)), to(CellKey::Next, (1, 3)), to(CellKey::Next, (2, 0))], [(1, 0), (2, 0), (0, 0)]);
    assert_eq!([to(CellKey::Back, (1, 0)), to(CellKey::Back, (2, 0)), to(CellKey::Back, (0, 0))], [(0, 3), (1, 3), (2, 0)]);
    assert_eq!([to(CellKey::Left, (2, 0)), to(CellKey::Right, (2, 0))], [(2, 0), (2, 0)]);
    assert_eq!([to(CellKey::Down, (0, 2)), to(CellKey::Down, (1, 0)), to(CellKey::Up, (0, 0)), to(CellKey::Up, (1, 3))], [(1, 2), (0, 0), (1, 0), (0, 3)]);
    assert_eq!([to(CellKey::Entered, (0, 1)), to(CellKey::Entered, (1, 1))], [(1, 1), (1, 1)]);
    assert_eq!([CellKey::Up, CellKey::Down, CellKey::Entered].map(|key| to(key, (2, 0))), [(2, 0); 3]);
    let closed = |key: CellKey, at| key.from_closed(at, 2, 4);
    assert_eq!((closed(CellKey::Next, (1, 3)), closed(CellKey::Back, (0, 0))), ((0, 0), (1, 3)), "no empty row between the last cell and the first");
    assert_eq!((closed(CellKey::Next, (0, 3)), closed(CellKey::Right, (0, 3)), closed(CellKey::Down, (1, 2))), ((1, 0), (0, 0), (0, 2)));
    let option = |key: CellKey, at| key.from_option(at, 2, 4);
    assert_eq!([option(CellKey::Down, (1, 0)), option(CellKey::Entered, (1, 0)), option(CellKey::Up, (0, 0))], [(2, 0), (2, 0), (0, 0)]);
    assert_eq!([option(CellKey::Down, (1, 1)), option(CellKey::Entered, (1, 1)), option(CellKey::Up, (0, 1))], [(0, 1), (1, 1), (1, 1)]);
    let of = |key: &str| CellKey::of(&gpui_kit::Keystroke::parse(key).unwrap());
    assert_eq!([of("tab"), of("shift-tab"), of("left"), of("right")], [CellKey::Next, CellKey::Back, CellKey::Left, CellKey::Right].map(Some));
    assert_eq!([of("up"), of("down")], [CellKey::Up, CellKey::Down].map(Some));
    assert_eq!([of("ctrl-tab"), of("alt-left"), of("shift-right"), of("enter")], [None; 4]);
}

#[test]
fn a_selected_cell_is_edited_as_lives_is() {
    let of = |key: &str, text: Option<&str>| {
        let mut key = gpui_kit::Keystroke::parse(key).unwrap();
        key.key_char = text.map(str::to_string);
        CellTyped::of(&key)
    };
    assert_eq!([of("enter", None), of("space", Some(" "))], [Some(CellTyped::Edit), Some(CellTyped::Edit)]);
    assert_eq!([of("backspace", None), of("4", Some("4"))], [String::new(), "4".into()].map(|t| Some(CellTyped::Text(t))));
    assert_eq!([of("escape", None), of("delete", None)], [Some(CellTyped::Nothing), Some(CellTyped::Nothing)]);
    assert_eq!([of("ctrl-a", Some("a")), of("f5", None)], [None, None]);
}

struct Table {
    selected: Option<(String, usize)>,
    pressed: Vec<&'static str>,
}

impl Render for Table {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = WideTable::new("table", window, cx);
        wide.show(self.selected.clone(), &[100., 100., 100.], CellInView::Whole);
        let cell = |name: &'static str| {
            div().debug_selector(move || name.into()).flex_none().w(px(100.)).h(px(20.)).on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, _, _| this.pressed.push(name)))
        };
        let row = div().flex().border_l_1().child(wide.held(cell("name"))).child(wide.passing(div().flex().child(cell("type")).child(cell("value")), 100.));
        div().w(px(151.)).h(px(40.)).child(wide.table(row))
    }
}

/// A table scrolled to its last column keeps the first where it was, and a press there reaches only it.
#[gpui::test]
fn the_first_column_stays_while_the_others_pass_under_it(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| gpui_kit::AppContext::new(cx, |_| Table { selected: None, pressed: Vec::new() })).unwrap());
    let view = window.root(cx).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let draw = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    };
    draw(&mut cx);
    let at = |cx: &mut VisualTestContext, name: &'static str| cx.debug_bounds(name).unwrap();
    let name = at(&mut cx, "name");
    assert_eq!(at(&mut cx, "type").left(), name.right());
    let select = |cx: &mut VisualTestContext, col: usize| {
        cx.update(|_, cx| {
            view.update(cx, |t, cx| {
                t.selected = Some((col.to_string(), col));
                cx.notify();
            })
        });
        draw(cx);
    };
    select(&mut cx, 2);
    assert_eq!(at(&mut cx, "name"), name, "Name stays in place");
    assert_eq!(at(&mut cx, "value").right(), name.left() + px(150.), "the last column ends with the table");
    // Under Name lies the column scrolled there; the press is Name's alone.
    assert!(at(&mut cx, "type").contains(&point(name.right() - px(60.), name.center().y)), "{:?}", at(&mut cx, "type"));
    for (x, hit) in [(name.right() - px(60.), "name"), (name.right() + px(20.), "value")] {
        cx.simulate_click(point(x, name.center().y), Modifiers::default());
        assert_eq!(cx.update(|_, cx| view.update(cx, |t, _| std::mem::take(&mut t.pressed))), [hit]);
    }
    // Drawn again it stays where a scroll by hand put it; another cell takes it along.
    cx.simulate_event(ScrollWheelEvent { position: name.center(), delta: ScrollDelta::Pixels(point(px(30.), px(0.))), ..Default::default() });
    draw(&mut cx);
    assert_eq!((at(&mut cx, "name"), at(&mut cx, "value").right()), (name, name.left() + px(180.)));
    select(&mut cx, 0);
    assert_eq!(at(&mut cx, "type").left(), name.right());
}
