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
        ("value in a row", s.sm.height, param_value(div()).child("36 mm").into_any_element()),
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
