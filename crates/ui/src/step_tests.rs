//! Every item stands on one of the five sizes (docs/DESIGN.md "Items come in five sizes"), measured as it is drawn.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Render, Stateful, VisualTestContext, Window, div, px};

struct Items;

type Item = (&'static str, f32, AnyElement);

fn cell(name: &'static str) -> Stateful<Div> {
    div().id(name)
}

fn items() -> Vec<Item> {
    let s = &t().size;
    let idle = State::Idle;
    let choices = || ["Solid", "Surface"].map(Into::into);
    vec![
        ("key", s.xs.height, key_chip(div()).child("F").into_any_element()),
        ("chip", s.sm.height, chip("chip-in", "Face of Extrude 1", "×").into_any_element()),
        ("tooltip", s.sm.height, tooltip("Extrude", "", None).into_any_element()),
        ("value box", s.sm.height, handle_box(div()).child("36 mm").into_any_element()),
        ("dimension", s.sm.height, dimension_field(cell("dimension-in"), false, true).child("36 mm").into_any_element()),
        ("measured value", s.sm.height, measure_result(div()).child("36 mm").into_any_element()),
        ("value in a row", s.md.height, param_value(div()).child("36 mm").into_any_element()),
        ("button", s.md.height, button("button-in", "Create", Kind::Primary, idle).into_any_element()),
        ("icon button", s.md.height, icon_button("icon-in", "×", Kind::Secondary, idle).into_any_element()),
        ("rail button", s.md.height, rail_button("rail-in", "×", false, idle).into_any_element()),
        ("tool", s.md.height, tool_button("tool-in", "×", None, idle).into_any_element()),
        ("field", s.md.height, field(false, false).child(field_text("12 mm", false)).into_any_element()),
        ("dropdown", s.md.height, dropdown_field("dropdown-in", "Blind", false, false).into_any_element()),
        ("empty selection", s.md.height, selection_field("picks-in", "Pick faces", false, false, vec![]).into_any_element()),
        ("choice", s.md.height, segmented("choice-in", choices(), 0, |_, _, _| {}).into_any_element()),
        ("menu item", s.md.height, menu_item("menu-in", None, "Rename", "", false, idle).into_any_element()),
        ("a screen's button", s.md.height, pane_button(div().h(px(30.)).rounded(px(3.))).child("Import").into_any_element()),
        ("a screen's split button", s.md.height, pane_split(line(0.).border_1()).child(pane_half(cell("half-in").h(md(28.)), true, paint(t().state.hover)).child("List")).into_any_element()),
        ("a screen's small button", s.sm.height, pane_button(div().h(px(22.)).rounded(px(3.))).child("Edit").into_any_element()),
        ("a screen's main button", s.md.height, page_primary(cell("primary-in").h(px(34.)), true, None).child("Create").into_any_element()),
        ("a screen's list row", s.md.height, pane_line(cell("line-in").h(px(24.)), false, true, [paint(t().text.primary); 2]).child("Top").into_any_element()),
        ("a screen's row of two lines", s.lg.height, pane_line(cell("two-in").h(px(42.)), false, true, [paint(t().text.primary); 2]).child("Top").into_any_element()),
        ("list row", s.md.height, row("row-in", 0, idle).child("Extrude 1").into_any_element()),
    ]
}

impl Render for Items {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().items_start().w(px(400.)).children(items().into_iter().map(|(name, _, item)| {
            div().flex_none().w(px(240.)).debug_selector(move || name.into()).child(item)
        }))
    }
}

#[gpui::test]
fn every_item_has_one_of_the_five_heights(cx: &mut TestAppContext) {
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            cx.update(gpui_kit::init);
            let window = cx.add_window(|_, _| Items);
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let wrong: Vec<String> = items()
                .into_iter()
                .filter_map(|(name, wanted, _)| {
                    let height = f32::from(cx.debug_bounds(name).unwrap().size.height);
                    ((height - wanted).abs() > 0.01).then(|| format!("{name}: {height} instead of {wanted}"))
                })
                .collect();
            assert!(wrong.is_empty(), "{theme}: {wrong:?}");
        });
    }
}

struct TabBar;

impl Render for TabBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let add = tab_bar_button(gpui_kit::component::button::Button::new("add"), true, cx);
        tab_bar().child(add).child(document_tab(cell("shown").w(px(90.)), true).child("Part Studio 1"))
    }
}

/// The "+" of the tab bar, its menu open: its fill is as tall as the tabs' and in line with them.
#[gpui::test]
fn a_button_beside_the_tabs_is_as_tall_as_they_are(cx: &mut TestAppContext) {
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        cx.update(gpui_kit::init);
        let window = cx.add_window(|_, _| TabBar);
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let step = t().size.md.height;
        let fills: Vec<_> = cx.filled_shapes().into_iter().map(|(b, _)| b).filter(|b| b.size.height <= px(step + 1.) && b.size.height > px(4.)).collect();
        let add = fills.iter().find(|b| b.left() < px(step)).expect("the open button's fill");
        assert_eq!((add.size.width, add.size.height), (px(step), px(step)), "{fills:?}");
        assert!(fills.iter().any(|b| b.left() > add.right() && b.top() == add.top() && b.bottom() == add.bottom()), "in line with the tab: {fills:?}");
    });
}

struct PlainTip(gpui_kit::AnyView);

impl Render for PlainTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

/// The UI library's own tooltips take our tooltip's box, and aren't drawn under an open menu.
#[gpui::test]
fn a_plain_tooltip_of_the_library_is_our_tooltip(cx: &mut TestAppContext) {
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        cx.update(gpui_kit::init);
        let shown = |cx: &mut TestAppContext, covered: fn(&Window, &gpui_kit::App) -> bool| {
            cx.update(|cx| {
                let look = gpui_kit::component::theme::TipLook { style: Box::new(plain_tip_look()), covered };
                gpui_kit::component::Theme::global_mut(cx).tip = Some(look);
            });
            let window = cx.add_window(|window, cx| PlainTip(gpui_kit::component::tooltip::Tooltip::new("Hide").build(window, cx)));
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            cx.filled_shapes().into_iter().map(|(b, _)| b.size.height).collect::<Vec<_>>()
        };
        assert_eq!(shown(cx, |_, _| false), [px(t().tooltip.height)]);
        assert!(shown(cx, |_, _| true).is_empty(), "nothing over a menu");
    });
}

struct Checks;

impl Render for Checks {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(gpui_kit::component::checkbox::Checkbox::new("library").label("Show edges").checked(true)).child(check_box(true, || div().into_any_element()))
    }
}

/// The UI library's checkboxes are as large as ours and filled alike.
#[gpui::test]
fn a_checkbox_of_the_library_is_our_checkbox(cx: &mut TestAppContext) {
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        cx.update(gpui_kit::init);
        cx.update(|cx| {
            let theme = gpui_kit::component::Theme::global_mut(cx);
            theme.check = Some(library_check());
            theme.primary = paint(t().action.fill);
        });
        let window = cx.add_window(|_, _| Checks);
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let boxes: Vec<_> = cx.filled_shapes().into_iter().filter(|(b, _)| b.size.width == b.size.height).map(|(b, _)| b.size).collect();
        assert_eq!(boxes.len(), 2, "{boxes:?}");
        assert_eq!(boxes[0], boxes[1]);
    });
}

struct Menus(gpui_kit::Entity<gpui_kit::component::menu::PopupMenu>);

impl Render for Menus {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sign = || div().size(px(14.)).into_any_element();
        let item = |name: &'static str, icon| menu_item(name, icon, name, "", false, State::Idle).into_any_element();
        let boxed = |name: &'static str, menu: AnyElement| div().flex_none().debug_selector(move || name.into()).child(menu);
        div().flex().items_start().children([
            boxed("ours", menu().children([item("Rename", Some(sign())), item("Paste", Some(div().into_any_element()))]).into_any_element()),
            boxed("without icons", menu().child(item("Hide", None)).into_any_element()),
            boxed("the library's", self.0.clone().into_any_element()),
        ])
    }
}

/// One column of icons and one of names in every menu, whichever component draws its rows.
#[gpui::test]
fn every_menu_starts_its_names_in_one_place(cx: &mut TestAppContext) {
    use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            cx.update(gpui_kit::init);
            cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(popup_menu_look()));
            let name = |name: &'static str| PopupMenuItem::element(move |_, _| div().debug_selector(move || format!("name:{name}")).child(name));
            let window = cx.add_window(|window, cx| Menus(PopupMenu::build(window, cx, |menu, _, _| menu.item(name("Inch").checked(true)).separator().item(name("Meter")))));
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let mut starts = |menu: &'static str, name: &'static str| f32::from(cx.debug_bounds(name).unwrap().left() - cx.debug_bounds(menu).unwrap().left());
            let (with, without) = (t().menu.inset + menu_columns(16., true).1, t().menu.inset + menu_columns(16., false).1);
            for (menu, name, wanted) in [
                ("ours", "name:Rename", with),
                ("ours", "name:Paste", with),
                ("without icons", "name:Hide", without),
                ("the library's", "name:Inch", with),
                ("the library's", "name:Meter", with),
            ] {
                assert_eq!(starts(menu, name), wanted, "{theme}: {name} of {menu}");
            }
        });
    }
}

/// The library's menus, which Linux and Windows show for a text field: their entries meet, only the space around a divider
/// is no entry's.
#[cfg(debug_assertions)]
#[gpui::test]
fn only_a_divider_parts_the_entries_of_the_librarys_menus(cx: &mut TestAppContext) {
    use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
    cx.update(gpui_kit::init);
    for theme in ["light", "classic-light"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(popup_menu_look()));
            let name = |name: &'static str| PopupMenuItem::element(move |_, _| div().child(name)).on_click(|_, _, _| {});
            let window = cx.add_window(|window, cx| Menus(PopupMenu::build(window, cx, |menu, _, _| menu.item(name("Cut")).item(name("Copy")).separator().item(name("Paste")))));
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let gaps = cx.update(|window, _| window.dead_gaps());
            assert!(gaps.is_empty(), "{theme}: {gaps:?}");
        });
    }
}

/// A switch whose own fill is grey still shows that it is on, and Classic's keeps the fill it came with.
#[test]
fn a_switch_that_is_on_looks_pressed() {
    let own: gpui_kit::Hsla = gpui_kit::rgb_static(0xeaeaea).into();
    for name in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || {
            let fill = |on: bool| pane_switch(div().bg(own), on).style().background.clone();
            assert!(fill(true).is_some() && fill(true) != fill(false), "{name}");
        });
    }
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
        for on in [false, true] {
            assert_eq!(pane_switch(div().bg(own), on).style().background, div().bg(own).style().background.clone());
        }
    });
}

/// A bare icon button is as large and as round as every other small one; Classic's keeps the size it came with.
#[test]
fn a_bare_icon_button_is_a_small_one() {
    let own = || div().id("more").size(px(25.));
    for name in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || {
            let (mut bare, mut square) = (quiet_icon(own()), icon_square(own(), 25., 25.));
            assert_eq!(bare.style().size, square.style().size, "{name}");
            assert_eq!(bare.style().corner_radii, square.style().corner_radii, "{name}");
        });
    }
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
        assert_eq!(quiet_icon(own()).style().size, own().style().size);
    });
}

/// A checkbox that can't be changed has the size and corners of the others and is faded; Classic's stays as it came.
#[test]
fn a_locked_checkbox_is_a_faded_one() {
    let own = || div().size(px(12.)).rounded(px(3.));
    for name in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || {
            for on in [false, true] {
                let (mut locked, mut free) = (check_locked(own(), on), check_frame(own(), on));
                assert_eq!(locked.style().opacity, Some(t().opacity.disabled), "{name}");
                assert_eq!(locked.style().size, free.style().size, "{name}");
                assert_eq!(locked.style().corner_radii, free.style().corner_radii, "{name}");
                assert_eq!(locked.style().background, free.style().background, "{name}");
            }
        });
    }
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
        assert!(check_locked(own(), true).style().opacity.is_none());
        assert_eq!(check_locked(own(), true).style().size, own().style().size);
    });
}

/// The mark of a table's row in use: Classic's straight, the new look's rounded and clear of the row's ends.
#[test]
fn the_row_in_use_has_one_mark() {
    let mark = || row_in_use(2., gpui_kit::red()).style().clone();
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
        assert_eq!((mark().size.width, mark().inset.top), (Some(px(2.).into()), Some(px(0.).into())));
    });
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        assert_eq!(mark().inset.top, Some(px(t().space.xs).into()));
        assert!(mark().corner_radii.top_left.is_some());
    });
}

struct Picks;

impl Render for Picks {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let height = px(t().size.sm.height);
        div().size_full().child(div().w(px(200.)).h(height).flex().items_center().child(div().flex_1()).child(take_out(div().px(px(4.)).id("out").debug_selector(|| "out".into()), px(0.))))
    }
}

/// The cross at a line's end takes the pointer over the line's whole height.
#[gpui::test]
fn the_cross_is_as_high_as_its_line(cx: &mut TestAppContext) {
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        cx.update(gpui_kit::init);
        let window = cx.add_window(|_, _| Picks);
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let out = cx.debug_bounds("out").expect("the cross");
        assert_eq!((out.size.width, out.size.height, out.right()), (px(t().size.sm.height), px(t().size.sm.height), px(200.)));
    });
}

/// A line `high` that keeps 8 px free at both ends, with the button under test at one of them.
struct Ends(fn() -> Stateful<Div>, f32, bool);

impl Render for Ends {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let line = div().w(px(200.)).h(px(self.1)).px(px(8.)).flex().items_center().debug_selector(|| "line".into());
        let (button, rest) = ((self.0)().debug_selector(|| "button".into()), div().flex_1());
        div().size_full().child(if self.2 { line.child(button).child(rest) } else { line.child(rest).child(button) })
    }
}

/// No icon that takes a click is a small mark with nothing around it (user 12-28): a button at a line's end or start is as
/// high as the line and reaches its edge, and what the pointer lights is a square 2 px inside.
#[gpui::test]
fn a_button_at_a_lines_end_fills_it(cx: &mut TestAppContext) {
    /// A button's name, the button, what lights up in it, and whether it stands at the line's start.
    type Line = (&'static str, fn() -> Stateful<Div>, &'static str, bool);
    const LINES: [Line; 5] = [
        ("pick_x", || pick_x(cell("b"), px(8.), div()), "end-button-lit", false),
        ("take_out", || take_out(cell("b"), px(8.)), "end-button-lit", false),
        ("head_button", || head_button(cell("b"), 20., px(8.), div()), "row-end-lit", false),
        ("title_fold", || title_fold(cell("b"), px(14.), px(8.), div()), "fold-lit", true),
        ("entry_fold", || entry_fold(cell("b"), 20., px(8.), div()), "fold-lit", true),
    ];
    cx.update(gpui_kit::init);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            for (name, button, lit, start) in LINES {
                let small = matches!(name, "pick_x" | "take_out" | "entry_fold");
                let high = if small { t().size.sm.height } else { t().size.row };
                let window = cx.add_window(|_, _| Ends(button, high, start));
                let mut cx = VisualTestContext::from_window(window.into(), cx);
                cx.run_until_parked();
                let [line, cell, lit] = ["line", "button", lit].map(|name| cx.debug_bounds(name).unwrap_or_else(|| panic!("{theme} {name}")));
                assert_eq!((cell.top(), cell.bottom()), (line.top(), line.bottom()), "{theme} {name}: as high as its line");
                let edge = if start { cell.left() - line.left() } else { line.right() - cell.right() };
                assert_eq!(edge, px(0.), "{theme} {name}: up to the line's edge");
                assert_eq!(lit.size.width, lit.size.height, "{theme} {name}: a square");
                assert_eq!((lit.left() - cell.left(), cell.right() - lit.right()), (px(2.), px(2.)), "{theme} {name}: 2 px inside");
            }
        });
    }
}

/// The arrow before a row's name takes the click over the row's whole height and lights a square as wide as its column.
#[gpui::test]
fn a_rows_arrow_is_as_high_as_the_row(cx: &mut TestAppContext) {
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        cx.update(gpui_kit::init);
        let window = cx.add_window(|_, _| Ends(|| row_fold(cell("b"), div()), t().size.row, true));
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let [line, cell, lit] = ["line", "button", "fold-lit"].map(|name| cx.debug_bounds(name).expect(name));
        assert_eq!((cell.top(), cell.bottom()), (line.top(), line.bottom()));
        assert_eq!((lit.size.width, lit.size.height, lit.left()), (px(t().size.xs.height), px(t().size.xs.height), cell.left()));
    });
}

/// A tooltip stands 4 px from its bar, whatever room the bar keeps around its buttons.
#[test]
fn a_bars_tooltip_stands_clear_of_the_bar() {
    let gaps = || [TipBar::Rail, TipBar::Strip, TipBar::Toolbar].map(|bar| bar_tip_gap(bar, 3.));
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || assert_eq!(gaps(), [px(3.); 3]));
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let t = t();
            let bars = [t.shell.rail - t.shell.side, t.shell.rail_button + 2. * t.space.xs, t.size.toolbar];
            assert_eq!(gaps(), bars.map(|bar| px((bar - t.size.control) / 2. + 4.)), "{theme}");
        });
    }
}

/// A menu item lights up under the pointer in light and dark alike: its fill isn't the menu's own.
#[test]
fn a_menu_item_under_the_pointer_differs_from_its_menu() {
    let own = gpui_kit::rgb_static(0xeaeaea).into();
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || assert_eq!(menu_hover(own), own, "Classic keeps its own"));
    for name in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || {
            let t = t();
            assert_eq!(menu_hover(own), paint(t.state.hover));
            let (menu, lit) = (t.surface.raised, t.state.hover.over(t.surface.raised));
            assert!(lit.r.abs_diff(menu.r) >= 8, "{name}: {menu:?} under the pointer {lit:?}");
        });
    }
}
