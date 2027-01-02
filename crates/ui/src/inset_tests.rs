//! Bare text stands `form.text-inset` further in than the buttons and fields around it, and a setting that is on or off
//! lights up as wide as it can be clicked (docs/DESIGN.md "Text and shapes").

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, ClickEvent, Context, Div, Modifiers, Pixels, Render, SharedString, Stateful, VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size};

const ROWS: [&str; 4] = ["switch", "next-switch", "group", "page-check"];

#[derive(Default)]
struct Dialog {
    clicked: Vec<&'static str>,
}

fn label(text: &'static str) -> Div {
    div().child(div().debug_selector(move || format!("{text}-text")).child(text))
}

impl Dialog {
    fn row(name: &'static str) -> Stateful<Div> {
        match name {
            "group" => fold_row(div().id(name).flex().items_center().child(label(name))),
            "page-check" => page_check(div().id(name).flex().items_center().child(label(name))),
            _ => toggle(name, label(name), false, false, State::Idle),
        }
    }
}

impl Render for Dialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = t().form.gap;
        let rows = ROWS.into_iter().enumerate().map(|(i, name)| {
            let clicked = cx.listener(move |this: &mut Self, _: &ClickEvent, _, _| this.clicked.push(name));
            let row = Self::row(name).debug_selector(move || name.into()).on_click(clicked);
            form_item(row.into_any_element(), gap, i > 0, i + 1 < ROWS.len())
        });
        let names = [("form-name", form_label()), ("dialog-name", modal_name()), ("page-name", page_name(div())), ("note", page_note(div()))];
        let names = names.into_iter().map(|(id, name)| name.child(div().debug_selector(move || id.into()).child(SharedString::from(id))));
        let body = form_body("body").children(names).child(div().debug_selector(|| "field".into()).w_full().h(px(t().size.row))).children(rows);
        div().size_full().child(body.w(px(300.)))
    }
}

/// The Measure panel's parts, under each other as it stands them.
#[derive(Default)]
struct Measure;

impl Render for Measure {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let marked = |id: &'static str| div().debug_selector(move || id.into());
        let list = |id| marked(id).w_full().h(px(t().size.row)).into_any_element();
        let row = toggle("switch", label("switch"), false, false, State::Idle).debug_selector(|| "switch".into());
        let card = marked("card").w(px(300.)).flex().flex_col();
        let result = measure_row(false, false).child(marked("result-text").child("Length:"));
        div()
            .size_full()
            .child(card.child(measure_settings(vec![("Type:", list("list")), ("A longer name:", list("next-list"))])).child(measure_toggle(div(), None).child(row)).child(result).child(measure_foot(4.).child(foot_icon(marked("help"), 16.))))
    }
}

/// Draws a card's rows in the new look, light and dark.
fn in_new<V: Render + Default>(cx: &mut TestAppContext, check: impl Fn(&mut VisualTestContext, &gpui_kit::Entity<V>, &str)) {
    cx.update(gpui_kit::init);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(400.), px(500.)) };
            let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
            let window = cx.update(|cx| cx.open_window(options, |_, cx| cx.new(|_| V::default()))).unwrap();
            let view = window.root(cx).unwrap();
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            check(&mut cx, &view, theme);
        });
    }
}

fn place(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} isn't drawn"))
}

#[gpui::test]
fn names_and_rows_start_one_inset_inside_the_fields(cx: &mut TestAppContext) {
    in_new::<Dialog>(cx, |cx, _, theme| {
        let field = place(cx, "field");
        assert_eq!(field.left(), px(t().form.pad), "{theme}: a field stands at the dialog's room");
        for name in ["form-name", "dialog-name", "page-name", "note", "switch-text", "group-text", "page-check-text"] {
            assert_eq!(place(cx, name).left(), field.left() + text_inset(), "{theme}: {name}");
        }
        for name in ROWS {
            let row = place(cx, name);
            assert_eq!((row.left(), row.right()), (field.left(), field.right()), "{theme}: {name}");
        }
    });
}

#[gpui::test]
fn a_row_lights_up_where_it_can_be_clicked(cx: &mut TestAppContext) {
    in_new::<Dialog>(cx, |cx, view, theme| {
        let hover = paint(t().state.hover).into();
        for name in ROWS {
            let row = place(cx, name);
            let corners = [row.origin + point(px(1.), px(1.)), point(row.right() - px(1.), row.bottom() - px(1.))];
            for at in corners {
                cx.simulate_mouse_move(at, None, Modifiers::default());
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
                let lit: Vec<_> = cx.filled_shapes().into_iter().filter(|(_, fill)| *fill == hover).map(|(shape, _)| shape).collect();
                assert_eq!(lit.len(), 1, "{theme}: {name} lit at {at:?}");
                assert_eq!((lit[0].left(), lit[0].right()), (row.left(), row.right()), "{theme}: {name}");
                assert_eq!(lit[0].size.height, px(t().size.row), "{theme}: {name} is as high as a button");
                cx.simulate_click(at, Modifiers::default());
            }
            let clicked = view.update(cx, |view, _| std::mem::take(&mut view.clicked));
            assert_eq!(clicked, [name; 2], "{theme}: clicked at its corners");
        }
    });
}

#[gpui::test]
fn rows_under_each_other_leave_no_dead_space(cx: &mut TestAppContext) {
    in_new::<Dialog>(cx, |cx, _, theme| {
        for pair in ROWS.windows(2) {
            assert_eq!(place(cx, pair[0]).bottom(), place(cx, pair[1]).top(), "{theme}: {pair:?}");
        }
    });
}

#[gpui::test]
fn the_measure_panel_keeps_its_cards_room(cx: &mut TestAppContext) {
    in_new::<Measure>(cx, |cx, _, theme| {
        let (card, room) = (place(cx, "card"), px(t().form.pad));
        let (list, next) = (place(cx, "list"), place(cx, "next-list"));
        assert_eq!((list.left(), list.right()), (next.left(), next.right()), "{theme}: the lists stand under each other");
        let row = place(cx, "switch");
        assert_eq!((row.left(), row.right()), (card.left() + room, card.right() - room), "{theme}: the lit row");
        for name in ["list", "help"] {
            assert_eq!(place(cx, name).right(), row.right(), "{theme}: {name} ends with the row");
        }
        for name in ["switch-text", "result-text"] {
            assert_eq!(place(cx, name).left(), row.left() + text_inset(), "{theme}: {name}");
        }
    });
}

/// A page's setting that is on or off, on a narrow page and on one wider than its editors.
#[derive(Default)]
struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let editor = t().prefs.editor;
        let setting = |line: &'static str, text: &'static str, mark: &'static str, width: f32| {
            let row = page_check(div().id(line).flex().items_center()).debug_selector(move || line.into());
            div().w(px(width)).child(page_setting(row, page_switch(div(), true).debug_selector(move || mark.into()), label(text)))
        };
        div().flex().flex_col().items_start().child(setting("narrow", "one", "narrow-mark", editor / 2.)).child(setting("wide", "two", "wide-mark", editor * 2.)).child(setting("long", "three", "long-mark", editor))
    }
}

#[gpui::test]
fn a_pages_switch_ends_its_line_after_the_name(cx: &mut TestAppContext) {
    in_new::<Page>(cx, |cx, _, theme| {
        let editor = t().prefs.editor;
        for (line, text, mark, width) in [("narrow", "one-text", "narrow-mark", editor / 2.), ("wide", "two-text", "wide-mark", editor)] {
            let (line, text, mark) = (place(cx, line), place(cx, text), place(cx, mark));
            assert_eq!(line.size.width, px(width), "{theme}: the line is as wide as the page's editors at most");
            assert_eq!(text.left(), line.left() + text_inset(), "{theme}: the name comes first");
            let inset = px((t().size.row - t().size.xs.height) / 2.);
            assert_eq!(line.right() - mark.right(), inset, "{theme}: the switch stands as far from the end as from the lit row's top");
        }
        let (text, mark) = (place(cx, "three-text"), place(cx, "long-mark"));
        assert_eq!(mark.left() - text.right(), crate::name_gap(), "{theme}: a long name keeps as far from its switch as in a dialog");
    });
}

/// The Configurations box at its narrowest and as wide as a panel can be dragged: names that fit and names that don't.
#[derive(Default)]
struct Settings;

const PANELS: [(&str, f32); 2] = [("narrow", 200.), ("wide", 600.)];
const NAMES: [(&str, &str); 3] = [("short", "Size"), ("mid", "Hole size"), ("long", "Distance from the front edge of the plate to the middle of the first of its many holes, along the edge")];

impl Render for Settings {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = |panel: &'static str, id: &'static str, name: &'static str| {
            let field = div().h(px(t().size.control)).debug_selector(move || format!("{panel}-{id}-field"));
            let name = div().debug_selector(move || format!("{panel}-{id}-name")).child(cut_name(name));
            config_box_row(name, None, field).debug_selector(move || format!("{panel}-{id}-row"))
        };
        let panel = |(panel, width): (&'static str, f32)| div().id(panel).w(px(width)).flex().flex_col().children(NAMES.map(|(id, name)| row(panel, id, name)));
        div().size_full().flex().flex_col().gap(px(40.)).children(PANELS.map(panel))
    }
}

#[gpui::test]
fn fields_beside_names_share_one_width_and_a_cut_name_has_a_tooltip(cx: &mut TestAppContext) {
    in_new::<Settings>(cx, |cx, _, theme| {
        for (panel, width) in PANELS {
            let first = place(cx, "narrow-short-row").left();
            for (id, _) in NAMES {
                let at = |cx: &mut VisualTestContext, part: &str| place(cx, Box::leak(format!("{panel}-{id}-{part}").into_boxed_str()));
                let (row, name, field) = (at(cx, "row"), at(cx, "name"), at(cx, "field"));
                let share = px(width * t().form.field_share);
                assert!((field.size.width - share).abs() < px(0.01), "{theme}, {panel}: {id}'s field is {share:?} wide, not {:?}", field.size.width);
                assert_eq!(field.right(), row.right(), "{theme}, {panel}: {id}'s field ends its row");
                assert!(name.right() <= field.left() - name_gap() + px(0.01), "{theme}, {panel}: {id} keeps its room to the field");
                cx.simulate_mouse_move(point(first + text_inset() + px(4.), row.center().y), None, Modifiers::default());
                cx.executor().advance_clock(std::time::Duration::from_secs(1));
                cx.run_until_parked();
                let tip = cx.debug_bounds("kit-tip").filter(|tip| tip.size.width > px(0.));
                assert_eq!(tip.is_some(), id == "long", "{theme}, {panel}: only a cut name shows itself whole ({id})");
            }
        }
    });
}
