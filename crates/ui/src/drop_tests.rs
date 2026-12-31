//! A drag's marks: the line's middle stands where the item would go, and the item under the pointer changes no size.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Context, Render, VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size};

/// A row 100 x 32 at (20, 20) with the line before or after it, `out` px outside.
struct Row(bool, f32);

impl Render for Row {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(20.)).child(div().relative().w(px(100.)).h(px(32.)).child(drop_line(self.0, self.1, div)))
    }
}

/// The middle of the one 2 px line on screen.
fn middle(theme: &str, after: bool, out: f32, cx: &mut TestAppContext) -> f32 {
    let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(300.), px(200.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
        let window = cx.update(|cx| cx.open_window(options, |_, cx| cx.new(|_| Row(after, out)))).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let lines: Vec<f32> = window
                .painted_quads()
                .iter()
                .map(|q| q.bounds.map(|v| v.0 / scale))
                .filter(|b| (b.size.height - 2.).abs() < 0.01 && b.size.width > 50.)
                .map(|b| b.origin.y + b.size.height / 2.)
                .collect();
            assert_eq!(lines.len(), 1, "{lines:?}");
            lines[0]
        })
    })
}

#[gpui::test]
fn the_drop_line_stands_between_the_rows(cx: &mut TestAppContext) {
    for theme in ["light", "dark"] {
        for (after, out, at) in [(false, 0., 20.), (true, 0., 52.), (false, 5., 15.), (true, -5., 47.)] {
            let y = middle(theme, after, out, cx);
            assert!((y - at).abs() < 0.51, "{theme}, after {after}, {out} outside: {y}, not {at}");
        }
    }
}

/// Two callers' pills: a tall one with an outline, one of padding alone.
struct Pills;

impl Render for Pills {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tall = div().h(px(48.)).px(px(18.)).border_1().rounded_full().debug_selector(|| "tall".into());
        let padded = div().py(px(5.)).px(px(10.)).rounded(px(3.)).text_size(px(20.)).debug_selector(|| "padded".into());
        div().flex().flex_col().items_start().child(drag_pill(tall, false).child("Part 1")).child(drag_pill(padded, true).child("Part 1"))
    }
}

#[gpui::test]
fn every_dragged_name_is_the_same_pill(cx: &mut TestAppContext) {
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || {
        let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Pills))).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let (tall, padded) = (cx.debug_bounds("tall").unwrap().size, cx.debug_bounds("padded").unwrap().size);
        assert_eq!((tall, tall.height), (padded, px(t().size.control_small)));
    });
}

/// A row says where a drag goes by the line alone: only Classic draws the row's own edge.
#[gpui::test]
fn a_row_dragged_over_keeps_its_edges(_: &mut TestAppContext) {
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let mut row = drop_edge(div(), |d| d.border_b_2());
            assert_eq!(row.style().border_widths.bottom, None, "{theme}");
        });
    }
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || assert!(drop_edge(div(), |d| d.border_b_2()).style().border_widths.bottom.is_some()));
}

/// Two rows of a list, the lower one filled, and the line under the upper one.
struct List;

impl Render for List {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = || div().relative().my(px(1.)).mr(px(5.)).h(px(28.)).w(px(100.));
        let filled = row().bg(paint(t().state.selected));
        div().size_full().p(px(20.)).child(row().child(list_drop_line(true))).child(filled)
    }
}

#[gpui::test]
fn the_list_line_lies_whole_in_the_gap_over_a_filled_row(cx: &mut TestAppContext) {
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| List))).unwrap();
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            cx.update(|window, _| {
                let scale = window.scale_factor();
                let quads: Vec<_> = window.painted_quads().iter().map(|q| (q.order, q.bounds.map(|v| v.0 / scale))).collect();
                let of = |w: f32, h: f32| *quads.iter().find(|(_, b)| (b.size.width - w).abs() < 0.01 && (b.size.height - h).abs() < 0.01).expect("not drawn");
                let (row, line, ring) = (of(100., 28.), of(93., 2.), of(8., 8.));
                let middle = |b: Bounds<f32>| b.origin.y + b.size.height / 2.;
                assert_eq!((middle(line.1), middle(ring.1)), (50., 50.), "{theme}: the middle of the gap from 49 to 51");
                assert_eq!((ring.1.origin.x, line.1.origin.x + line.1.size.width), (20., 120.), "{theme}: from the row's start to its end");
                assert!(line.0 > row.0 && ring.0 > row.0, "{theme}: over the row below");
            });
        });
    }
}
