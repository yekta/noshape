//! In the New look a view's picture runs on behind the cards around it, out to the window's edges, and takes the pointer
//! where it shows between them; the view itself stays between the cards (user 12-28).

use crate::workspace::Workspace;
use crate::workspace_tests::{call, draw, workspace_with};
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use noshape_model::document::TabId;
use serde_json::json;

const VIEWS: [&str; 3] = ["Part Studio 1", "Joined", "Sheets"];

fn a_document_of_views(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<Workspace>, [TabId; 3]) {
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

fn show(cx: &mut TestAppContext, w: AnyWindowHandle, ws: &Entity<Workspace>, tab: TabId) {
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(tab, window, cx))).unwrap();
    // Laid out, then drawn at that place.
    draw(cx, w);
    draw(cx, w);
}

/// The view shown and what its picture is drawn over.
fn places(cx: &mut TestAppContext, ws: &Entity<Workspace>) -> (Bounds<Pixels>, Bounds<Pixels>) {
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
fn a_views_picture_runs_on_behind_the_cards_to_the_windows_edges(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_views_picture_runs_on_behind_the_cards_to_the_windows_edges", crate::theme::set_dark).is_some() {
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
        assert_eq!((picture.left(), picture.right(), picture.bottom()), (px(0.), px(1400.), px(900.)), "{name}");
    }
}

/// The strip between the toolbar and the view is the view's: its picture shows there. The toolbar is the toolbar's.
#[gpui::test]
fn the_pointer_between_the_toolbar_and_the_view_is_over_the_view(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_pointer_between_the_toolbar_and_the_view_is_over_the_view", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, [studio, assembly, _]) = a_document_of_views(cx, "under-bar-pointer");
    for tab in [studio, assembly] {
        show(cx, w, &ws, tab);
        let ((view, _), bar) = (places(cx, &ws), card(cx, w));
        let over = |at: Point<Pixels>| {
            VisualTestContext::from_window(w, cx).simulate_mouse_move(at, None, Modifiers::default());
            cx.update(|cx| {
                let ws = ws.read(cx);
                let studio = ws.active_part_studio().map(|v| v.read(cx).viewport.read(cx).pointer_inside());
                studio.or_else(|| ws.active_assembly().map(|v| v.read(cx).viewport.read(cx).pointer_inside())).expect("a view")
            })
        };
        let x = view.center().x;
        let strip = point(x, (bar.bottom() + view.top()) / 2.);
        assert_eq!([over(view.center()), over(strip), over(point(x, bar.center().y)), over(strip)], [true, true, false, true], "view {view:?}, toolbar {bar:?}");
        assert!(!over(point(view.left() - px(40.), view.center().y)), "the list at the left is the list's");
    }
}
