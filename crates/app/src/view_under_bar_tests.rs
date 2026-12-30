//! In the New look a view's picture runs on behind the cards around it, out to the window's sides, and takes the pointer
//! where it shows between them; the view itself stays between the cards (user 12-28). Both end where the panels
//! end; the ground, and the planes' fills on it, go on under the tabs down to the window's end (user 12-30).

use crate::workspace::Workspace;
use crate::workspace_tests::{call, draw, workspace_with};
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Modifiers, MouseButton, PaintedItem, Pixels, Point, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px};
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
fn a_views_picture_runs_on_behind_the_cards_and_ends_where_they_do(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_views_picture_runs_on_behind_the_cards_and_ends_where_they_do", crate::theme::set_dark).is_some() {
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
        let cut = px(900. - noshape_ui::page_end());
        assert_eq!((picture.left(), picture.right(), picture.bottom()), (px(0.), px(1400.), cut), "{name}");
        assert_eq!(view.bottom(), cut, "{name}: the view ends where its picture does");
        assert_eq!(ground(cx, w, &ws).bottom(), px(900.), "{name}: the ground goes on under the tabs");
        // Beside a panel at the right too ([`rooms`] has where the panels end).
        press(cx, w, "rail-history");
        assert_eq!((places(cx, &ws).1.bottom(), ground(cx, w, &ws).bottom()), (cut, px(900.)), "{name}, with the history open");
        press(cx, w, "rail-history");
    }
}

/// What the ground of the view shown is painted over.
fn ground(cx: &mut TestAppContext, w: AnyWindowHandle, ws: &Entity<Workspace>) -> Bounds<Pixels> {
    if ws.read_with(cx, |ws, _| ws.active_drawing().is_some()) {
        let (_, picture) = places(cx, ws);
        let shapes = VisualTestContext::from_window(w, cx).filled_shapes().into_iter().map(|(b, _)| b);
        return shapes.filter(|b| b.origin == picture.origin && b.right() == picture.right()).max_by_key(|b| b.bottom()).expect("the sheet's surround");
    }
    cx.update_window(w, |_, window, cx| {
        let ws = ws.read(cx);
        let viewport = ws.active_part_studio().map(|v| v.read(cx).viewport.clone()).or_else(|| ws.active_assembly().map(|v| v.read(cx).viewport.clone()));
        viewport.expect("a view").read(cx).picture_place(window).1
    })
    .unwrap()
}

/// The room between the toolbar and the cards under it, and between the cards and the tabs. Whatever `what` shows down there
/// ends at the line where a view's picture does, and in the strip of tabs nothing is painted but the tabs and their buttons, each as high as a tab.
fn rooms(cx: &mut TestAppContext, w: AnyWindowHandle, what: &str) -> [Pixels; 2] {
    let (shell, panel) = (&noshape_ui::t().shell, noshape_ui::paint(noshape_ui::t().surface.panel));
    let mut cx = VisualTestContext::from_window(w, cx);
    let cut = px(900. - shell.tabs);
    let shapes: Vec<_> = cx.filled_shapes().into_iter().filter(|(b, _)| b.size.height > px(4.) && b.bottom() < px(900.)).collect();
    let tabs: Vec<_> = shapes.iter().map(|(b, _)| *b).filter(|b| b.top() >= cut).collect();
    let tops = tabs.first().unwrap_or_else(|| panic!("{what}: the tab shown has a fill")).top();
    assert!(tabs.iter().all(|b| b.top() == tops && b.size.height == px(shell.tab.height)), "{what}: in the strip of tabs {tabs:?}");
    let mut cards: Vec<Bounds<Pixels>> = Vec::new();
    for (b, color) in &shapes {
        // What is painted on a card in the card's own colour (the code editor) is no card.
        let under = cards.iter().find(|c| c.left() <= b.left() && c.right() >= b.right() && c.intersects(b));
        if *color != panel.into() || b.size.width <= px(40.) || b.size.height <= px(60.) {
            continue;
        }
        let Some(card) = under else {
            cards.push(*b);
            continue;
        };
        let in_corner = b.left() == card.left() && b.right() < card.right() && b.bottom() > card.bottom() - px(noshape_ui::t().radius.panel);
        assert!(!in_corner, "{what}: a square fill {b:?} covers the round corner of the card {card:?}");
    }
    let ends: std::collections::BTreeSet<_> = cards.iter().map(|b| b.bottom()).filter(|end| *end > cut - px(40.)).map(|end| (f32::from(end) * 10.).round() as i32).collect();
    let line = ((900. - noshape_ui::page_end()) * 10.).round() as i32;
    assert_eq!(ends, [line].into(), "{what}: where the lowest cards end, in tenths; the tabs start at {tops:?}: {cards:?}");
    let end = cards.iter().map(|b| b.bottom()).max().expect("cards");
    let under = |bar: Bounds<Pixels>| cards.iter().map(|b| b.top()).filter(|top| *top >= bar.bottom()).min().map(|top| top - bar.bottom());
    let above = cx.debug_bounds("toolbar-card").and_then(under).unwrap_or(px(shell.gap));
    [above, tops - end]
}

fn press(cx: &mut TestAppContext, w: AnyWindowHandle, name: &'static str) {
    let place = VisualTestContext::from_window(w, cx).debug_bounds(name).unwrap_or_else(|| panic!("{name} not drawn"));
    VisualTestContext::from_window(w, cx).simulate_click(place.center(), Modifiers::default());
    draw(cx, w);
    draw(cx, w);
}

/// The cards stand as far above the document's tabs as under the toolbar (user 12-30), in every kind of tab, with a side
/// panel, a menu of the tab bar or the Tab manager open, and at a version.
#[gpui::test]
fn the_cards_stand_as_far_above_the_tabs_as_under_the_toolbar(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_cards_stand_as_far_above_the_tabs_as_under_the_toolbar", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    const STUDIOS: [&str; 2] = ["variablestudio", "featurestudio"];
    let (w, ws, _) = workspace_with(cx, "over-tabs", |ctx| {
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": VIEWS[1] }));
        for kind in STUDIOS {
            call(ctx, "tab_create", json!({ "kind": kind, "name": kind }));
        }
        call(ctx, "drawing_create", json!({ "source": VIEWS[0], "template": "ISO A3", "suggested_views": true, "name": VIEWS[2] }));
        call(ctx, "history_create_version", json!({ "name": "V1" }));
    });
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    let file = noshape_model::TabContent::File(noshape_model::file_tab::FileTab::new("notes.txt", b"notes", 0));
    let file = doc.update(cx, |d, _| d.session.doc.add_tab("notes.txt", file));
    let mut tabs = doc.read_with(cx, |d, _| {
        let of = |name: &str| d.session.doc.tabs.iter().find(|t| t.name == name).unwrap_or_else(|| panic!("no tab {name}")).id;
        VIEWS.into_iter().chain(STUDIOS).map(|name| (of(name), name)).collect::<Vec<_>>()
    });
    tabs.push((file, "a file"));
    let mut found = Vec::new();
    let mut note = |what: String, rooms: [Pixels; 2]| found.push((what, rooms));
    for (tab, name) in tabs {
        show(cx, w, &ws, tab);
        wait_until_loaded(cx, &ws, name);
        draw(cx, w);
        // A file's page has no card of its own.
        if tab != file {
            note(name.into(), rooms(cx, w, name));
        }
        for panel in ["rail-list", "rail-history", "rail-notes"] {
            if VisualTestContext::from_window(w, cx).debug_bounds(panel).is_none() {
                continue;
            }
            press(cx, w, panel);
            let what = format!("{name}, {panel}");
            // (A list that was shown is hidden now.)
            if panel != "rail-list" || ws.read_with(cx, |ws, cx| ws.tab_list(cx).is_some_and(|list| list.0)) {
                note(what.clone(), rooms(cx, w, &what));
            }
            press(cx, w, panel);
        }
    }
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.toggle_tab_manager(window, cx))).unwrap();
    draw(cx, w);
    draw(cx, w);
    note("the Tab manager".into(), rooms(cx, w, "the Tab manager"));
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.toggle_tab_manager(window, cx))).unwrap();
    draw(cx, w);
    press(cx, w, "add-tab");
    note("the + menu".into(), rooms(cx, w, "the + menu"));
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    let shown = doc.read_with(cx, |d, _| d.session.doc.tabs.iter().find(|t| t.name == VIEWS[0]).expect("the Part Studio").id);
    let tab = VisualTestContext::from_window(w, cx).debug_bounds(Box::leak(format!("doc-tab-{shown}").into_boxed_str())).expect("its tab").center();
    VisualTestContext::from_window(w, cx).simulate_mouse_down(tab, MouseButton::Right, Modifiers::default());
    VisualTestContext::from_window(w, cx).simulate_mouse_up(tab, MouseButton::Right, Modifiers::default());
    draw(cx, w);
    draw(cx, w);
    note("a tab's menu".into(), rooms(cx, w, "a tab's menu"));
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    doc.update(cx, |d, cx| {
        let version = d.session.store.list_versions().unwrap().into_iter().find(|v| v.name == "V1").expect("V1");
        d.session.view_microversion(Some(version.microversion)).unwrap();
        cx.notify();
    });
    show(cx, w, &ws, shown);
    wait_until_loaded(cx, &ws, "at a version");
    draw(cx, w);
    note("at a version".into(), rooms(cx, w, "at a version"));
    let gap = px(noshape_ui::t().shell.gap);
    let wrong: Vec<_> = found.iter().filter(|(_, rooms)| *rooms != [gap; 2]).collect();
    assert!(wrong.is_empty(), "[under the toolbar, above the tabs], {gap:?} wanted in all {}: {wrong:#?}", found.len());
}

/// A list longer than its card scrolls until its last row is seen whole.
#[gpui::test]
fn a_long_list_shows_its_last_row_above_the_tabs(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_long_list_shows_its_last_row_above_the_tabs", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, _) = workspace_with(cx, "last-row", |ctx| {
        for n in 1..=60 {
            call(ctx, "variable_create", json!({ "tab": "A", "name": format!("v{n}"), "value": "1 mm" }));
        }
        for _ in 0..60 {
            call(ctx, "sketch_create", json!({ "tab": VIEWS[0], "plane": "plane:top" }));
        }
    });
    let [studio, table] = ws.read_with(cx, |ws, cx| [VIEWS[0], "A"].map(|name| ws.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == name).expect("the tab").id));
    let end = px(900. - noshape_ui::page_end());
    for (tab, last) in [(studio, "Sketch 61"), (table, "v60")] {
        show(cx, w, &ws, tab);
        wait_until_loaded(cx, &ws, last);
        draw(cx, w);
        // Everything anew: of a view drawn from its last frame neither the boxes nor the texts can be read.
        let anew = |cx: &mut TestAppContext| {
            cx.update_window(w, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
                (window.scrolled_boxes(), window.painted_in_order())
            })
        };
        for (seen, most) in anew(cx).unwrap().0 {
            if most.y > px(0.) {
                let delta = ScrollDelta::Pixels(point(px(0.), -most.y - px(100.)));
                VisualTestContext::from_window(w, cx).simulate_event(ScrollWheelEvent { position: seen.center(), delta, ..Default::default() });
                draw(cx, w);
            }
        }
        let painted = anew(cx).unwrap().1;
        let place = painted.iter().find_map(|item| match item {
            PaintedItem::Text { text, bounds, seen } if text == last => Some((*bounds, *seen)),
            _ => None,
        });
        let (row, seen) = place.unwrap_or_else(|| {
            let texts: Vec<_> = painted.iter().filter_map(|item| if let PaintedItem::Text { text, bounds, .. } = item { Some((text, bounds.top())) } else { None }).collect();
            panic!("{last} isn't shown, only {texts:?}")
        });
        assert!(row.intersect(&seen) == row && row.bottom() < end, "{last} at {row:?} is seen in {seen:?}, its card ends at {end:?}");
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
        let cut = px(900. - noshape_ui::page_end());
        assert_eq!([over(point(x, cut - px(1.))), over(point(x, cut + px(1.))), over(point(x, px(899.)))], [true, false, false], "{name}: down to where the panels end");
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
