//! In the New look a view's picture runs on behind the cards around it, out to the window's sides, and takes the pointer
//! where it shows between them; the view itself stays between the cards (user 12-28). Both end at the strip of tabs, which
//! stand on the window's ground (user 12-29).

use crate::workspace::Workspace;
use crate::workspace_tests::{call, draw, workspace_with};
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use noshape_app_core::display_cache::LOADING_DELAY;
use noshape_model::document::TabId;
use serde_json::json;
use std::time::{Duration, Instant};

const VIEWS: [&str; 3] = ["Part Studio 1", "Joined", "Sheets"];

pub(crate) fn a_document_of_views(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<Workspace>, [TabId; 3]) {
    let (w, ws, _) = workspace_with(cx, name, |ctx| {
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": VIEWS[1] }));
        call(ctx, "drawing_create", json!({ "source": VIEWS[0], "template": "ISO A3", "suggested_views": true, "name": VIEWS[2] }));
    });
    let tabs = cx.update(|cx| {
        let doc = &ws.read(cx).doc.read(cx).session.doc;
        VIEWS.map(|n| doc.tabs.iter().find(|t| t.name == n).unwrap_or_else(|| panic!("no tab {n}")).id)
    });
    (w, ws, tabs)
}

pub(crate) fn show(cx: &mut TestAppContext, w: AnyWindowHandle, ws: &Entity<Workspace>, tab: TabId) {
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(tab, window, cx))).unwrap();
    // Laid out, then drawn at that place.
    draw(cx, w);
    draw(cx, w);
}

/// Until the model is in: a tab that opens slowly has its loading state over the view, which takes the pointer.
pub(crate) fn wait_until_loaded(cx: &mut TestAppContext, ws: &Entity<Workspace>, name: &str) {
    wait_while(cx, &format!("{name}: its model still isn't in"), |cx| cx.update(|cx| ws.read(cx).ui_busy(cx)));
}

fn wait_while(cx: &mut TestAppContext, late: &str, waits: impl Fn(&mut TestAppContext) -> bool) {
    let t = Instant::now();
    while waits(cx) {
        assert!(t.elapsed() < Duration::from_secs(120), "{late}");
        std::thread::sleep(Duration::from_millis(5));
        cx.executor().advance_clock(Duration::from_millis(50));
    }
}

fn pointer_inside(cx: &mut TestAppContext, ws: &Entity<Workspace>) -> bool {
    cx.update(|cx| {
        let ws = ws.read(cx);
        let studio = ws.active_part_studio().map(|v| v.read(cx).viewport.read(cx).pointer_inside());
        studio.or_else(|| ws.active_assembly().map(|v| v.read(cx).viewport.read(cx).pointer_inside())).expect("a view")
    })
}

/// The view shown and what its picture is drawn over.
pub(crate) fn places(cx: &mut TestAppContext, ws: &Entity<Workspace>) -> (Bounds<Pixels>, Bounds<Pixels>) {
    cx.update(|cx| {
        let ws = ws.read(cx);
        if let Some(d) = ws.active_drawing() {
            return (d.read(cx).bounds, d.read(cx).picture_area());
        }
        let viewport = ws.active_part_studio().map(|v| v.read(cx).viewport.clone()).or_else(|| ws.active_assembly().map(|v| v.read(cx).viewport.clone()));
        let viewport = viewport.expect("a view").read(cx);
        (viewport.view_bounds(), viewport.picture_area())
    })
}

fn card(cx: &mut TestAppContext, w: AnyWindowHandle) -> Bounds<Pixels> {
    VisualTestContext::from_window(w, cx).debug_bounds("toolbar-card").expect("the toolbar")
}

#[gpui::test]
fn a_views_picture_runs_on_behind_the_cards_and_ends_at_the_tabs(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_views_picture_runs_on_behind_the_cards_and_ends_at_the_tabs", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, ws, tabs) = a_document_of_views(cx, "under-bar");
    for (tab, name) in tabs.into_iter().zip(VIEWS) {
        show(cx, w, &ws, tab);
        let (view, picture) = places(cx, &ws);
        if !noshape_ui::floating() {
            assert_eq!(picture, view, "{name}: Classic's view has nothing behind the bars");
            continue;
        }
        let bar = card(cx, w);
        assert!(view.top() > bar.bottom() && view.left() > px(0.), "{name}: the view {view:?} is between the cards, the toolbar {bar:?}");
        assert!(picture.top() <= bar.top(), "{name}: the picture {picture:?} runs on behind the toolbar {bar:?}");
        let cut = px(900. - noshape_ui::t().shell.tabs);
        assert_eq!((picture.left(), picture.right(), picture.bottom()), (px(0.), px(1400.), cut), "{name}");
        assert_eq!(view.bottom(), cut, "{name}: the view ends where its picture does");
    }
}

/// What stands on the window's ground, whatever tab is shown: the cards end the window's margin above the strip of tabs, and
/// in the strip nothing is painted but the tabs and their buttons, each as high as a tab.
#[gpui::test]
fn the_cards_end_a_margin_above_the_strip_of_tabs(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_cards_end_a_margin_above_the_strip_of_tabs", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    const STUDIOS: [&str; 2] = ["variablestudio", "featurestudio"];
    let (w, ws, _) = workspace_with(cx, "over-tabs", |ctx| {
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": VIEWS[1] }));
        for kind in STUDIOS {
            call(ctx, "tab_create", json!({ "kind": kind, "name": kind }));
        }
        call(ctx, "drawing_create", json!({ "source": VIEWS[0], "template": "ISO A3", "suggested_views": true, "name": VIEWS[2] }));
    });
    let tabs = cx.update(|cx| {
        let doc = &ws.read(cx).doc.read(cx).session.doc;
        let of = |name: &str| doc.tabs.iter().find(|t| t.name == name).unwrap_or_else(|| panic!("no tab {name}")).id;
        VIEWS.into_iter().chain(STUDIOS).map(|name| (of(name), name)).collect::<Vec<_>>()
    });
    let shell = &noshape_ui::t().shell;
    let (cut, card) = (px(900. - shell.tabs), noshape_ui::paint(noshape_ui::t().surface.panel));
    for (tab, name) in tabs {
        show(cx, w, &ws, tab);
        wait_until_loaded(cx, &ws, name);
        draw(cx, w);
        let shapes: Vec<_> = VisualTestContext::from_window(w, cx).filled_shapes().into_iter().filter(|(b, _)| b.size.height > px(4.) && b.bottom() < px(900.)).collect();
        let low = shapes.iter().filter(|(b, color)| *color == card.into() && b.top() < cut).map(|(b, _)| b.bottom()).max().expect("cards");
        assert_eq!(low, cut - px(shell.side), "{name}: the lowest card's end");
        let strip: Vec<_> = shapes.iter().filter(|(b, _)| b.bottom() > cut).collect();
        assert!(!strip.is_empty(), "{name}: the tab shown has a fill");
        for (b, color) in strip {
            assert_eq!((b.top(), b.bottom()), (cut + px(shell.tab.top), cut + px(shell.tab.top + shell.tab.height)), "{name}: {color:?} at {b:?}");
        }
    }
}

/// The strip between the toolbar and the view is the view's: its picture shows there. The toolbar is the toolbar's.
#[gpui::test]
fn the_pointer_between_the_toolbar_and_the_view_is_over_the_view(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_pointer_between_the_toolbar_and_the_view_is_over_the_view", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, [studio, assembly, _]) = a_document_of_views(cx, "under-bar-pointer");
    for (tab, name) in [studio, assembly].into_iter().zip(VIEWS) {
        show(cx, w, &ws, tab);
        wait_until_loaded(cx, &ws, name);
        let ((view, _), bar) = (places(cx, &ws), card(cx, w));
        let mut over = |at: Point<Pixels>| {
            VisualTestContext::from_window(w, cx).simulate_mouse_move(at, None, Modifiers::default());
            pointer_inside(cx, &ws)
        };
        let x = view.center().x;
        let strip = point(x, (bar.bottom() + view.top()) / 2.);
        assert_eq!([over(view.center()), over(strip), over(point(x, bar.center().y)), over(strip)], [true, true, false, true], "{name}: view {view:?}, toolbar {bar:?}");
        let cut = px(900. - noshape_ui::t().shell.tabs);
        assert_eq!([over(point(x, cut - px(1.))), over(point(x, cut + px(1.))), over(point(x, px(899.)))], [true, false, false], "{name}: down to the strip of tabs");
        assert!(!over(point(view.left() - px(40.), view.center().y)), "the list at the left is the list's");
    }
}

/// A pointer resting over a tab that is still loading is over its view once the model is in, without another move.
#[gpui::test]
fn the_pointer_resting_over_a_loading_view_is_over_it_once_loaded(cx: &mut TestAppContext) {
    let (w, ws, [_, assembly, _]) = a_document_of_views(cx, "under-bar-loading");
    show(cx, w, &ws, assembly);
    // Long enough for the loading state, which the tab's own timer then draws.
    std::thread::sleep(LOADING_DELAY + Duration::from_millis(50));
    cx.update(|cx| ws.read(cx).active_assembly().expect("the assembly").update(cx, |_, cx| cx.notify()));
    draw(cx, w);
    let center = places(cx, &ws).0.center();
    VisualTestContext::from_window(w, cx).simulate_mouse_move(center, None, Modifiers::default());
    assert!(!pointer_inside(cx, &ws), "the loading state takes the pointer");
    // (Not until the view is idle: it asks what is under the pointer at once, which this renderer never answers.)
    wait_while(cx, "the pointer still isn't over the view", |cx| !pointer_inside(cx, &ws));
}
