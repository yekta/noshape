//! The button that hides or shows a tab's list (features, instances, sheets): the rail's first button in the New look, on
//! the view's left edge in Classic.

use crate::view_under_bar_tests::{a_document_of_views, places, show, wait_until_loaded};
use crate::workspace::Workspace;
use crate::workspace_tests::draw;
use gpui_kit::{AnyWindowHandle, AppContext as _, AtlasTile, Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px};
use noshape_model::document::TabId;

/// Classic's, in a Part Studio, an assembly and a drawing.
const SPLIT_BUTTONS: [&str; 3] = ["list-toggle", "asm-list-toggle", "dr-sheets-toggle"];

fn at(cx: &mut TestAppContext, w: AnyWindowHandle, name: &'static str) -> Option<Bounds<Pixels>> {
    VisualTestContext::from_window(w, cx).debug_bounds(name)
}

fn click(cx: &mut TestAppContext, w: AnyWindowHandle, name: &'static str) {
    let place = at(cx, w, name).unwrap_or_else(|| panic!("{name} not drawn"));
    VisualTestContext::from_window(w, cx).simulate_click(place.center(), Modifiers::default());
    draw(cx, w);
    draw(cx, w);
}

/// The one picture drawn on the button `name`.
fn picture(cx: &mut TestAppContext, w: AnyWindowHandle, name: &'static str) -> AtlasTile {
    let button = at(cx, w, name).unwrap_or_else(|| panic!("{name} not drawn"));
    let drawn = cx.update_window(w, |_, window, _| (window.painted_pictures(), window.scale_factor())).unwrap();
    let on_it: Vec<_> = drawn.0.into_iter().filter(|(place, _)| button.scale(drawn.1).contains(&place.center())).collect();
    assert_eq!(on_it.len(), 1, "{name}: one picture on it: {on_it:?}");
    on_it[0].1
}

/// Shows `tab` once its model is in: the loading state lies over the view and its buttons.
fn open(cx: &mut TestAppContext, w: AnyWindowHandle, ws: &Entity<Workspace>, tab: TabId, name: &str) {
    show(cx, w, ws, tab);
    wait_until_loaded(cx, ws, name);
    draw(cx, w);
}

/// Where the view starts, and whether the Sheets panel, which lies over a drawing, is there.
fn room(cx: &mut TestAppContext, w: AnyWindowHandle, ws: &Entity<Workspace>) -> (Pixels, bool) {
    (places(cx, ws).0.left(), at(cx, w, "dr-sheets").is_some())
}

/// `button` hides the shown list and shows it again; `hidden` looks at the window in between.
fn hides_and_shows(cx: &mut TestAppContext, w: AnyWindowHandle, ws: &Entity<Workspace>, button: &'static str, hidden: impl FnOnce(&mut TestAppContext)) {
    let list_shown = |cx: &mut TestAppContext| ws.read_with(cx, |ws, cx| ws.tab_list(cx).expect("a tab with a list").0);
    // A drawing opens with its sheets hidden.
    if !list_shown(cx) {
        click(cx, w, button);
    }
    assert!(list_shown(cx), "{button}: the list is shown");
    let with_list = room(cx, w, ws);
    click(cx, w, button);
    assert!(!list_shown(cx), "{button}: a click hides the list");
    let without = room(cx, w, ws);
    assert!(without.0 + px(100.) < with_list.0 || (with_list.1 && !without.1), "{button}: the view has the list's room: {with_list:?} -> {without:?}");
    hidden(cx);
    click(cx, w, button);
    assert_eq!((list_shown(cx), room(cx, w, ws)), (true, with_list), "{button}: the next click shows it as it was");
}

#[gpui::test]
fn in_the_new_look_the_rails_first_button_hides_and_shows_the_list(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_rails_first_button_hides_and_shows_the_list", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, tabs) = a_document_of_views(cx, "list-button");
    for (tab, name) in tabs.into_iter().zip(["a Part Studio", "an assembly", "a drawing"]) {
        open(cx, w, &ws, tab, name);
        let (button, history) = (at(cx, w, "rail-list").unwrap_or_else(|| panic!("{name}: no list button")), at(cx, w, "rail-history").expect("History"));
        assert_eq!((button.size, button.left()), (history.size, history.left()), "{name}: as large as History, in its column");
        assert!(button.bottom() <= history.top(), "{name}: above History: {button:?} {history:?}");
        for split in SPLIT_BUTTONS {
            assert_eq!(at(cx, w, split), None, "{name}: {split} on the view");
        }
        hides_and_shows(cx, w, &ws, "rail-list", |cx| {
            assert_eq!((at(cx, w, "rail-list"), at(cx, w, "rail-history")), (Some(button), Some(history)), "{name}, hidden: the rail stays");
            assert!(room(cx, w, &ws).0 >= button.right(), "{name}, hidden: the view starts right of the rail");
        });
        assert_eq!(at(cx, w, "rail-list"), Some(button), "{name}: the button hasn't moved");
    }
}

#[gpui::test]
fn in_the_new_look_the_list_buttons_icon_is_the_same_with_the_list_open_and_closed(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_list_buttons_icon_is_the_same_with_the_list_open_and_closed", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, tabs) = a_document_of_views(cx, "list-button-icon");
    for (tab, name) in tabs.into_iter().zip(["a Part Studio", "an assembly", "a drawing"]) {
        open(cx, w, &ws, tab, name);
        let mut hidden = None;
        hides_and_shows(cx, w, &ws, "rail-list", |cx| hidden = Some((picture(cx, w, "rail-list"), picture(cx, w, "rail-history"))));
        let (closed, history) = hidden.expect("looked at with the list closed");
        assert_eq!(picture(cx, w, "rail-list"), closed, "{name}: the same icon with the list open and closed");
        assert_ne!(closed, history, "{name}: History has its own");
    }
}

#[gpui::test]
fn in_the_new_look_a_hidden_list_stays_hidden_over_a_tab_without_one(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_hidden_list_stays_hidden_over_a_tab_without_one", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, [studio, ..]) = a_document_of_views(cx, "list-stays-hidden");
    let variables = ws.read_with(cx, |ws, cx| ws.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "A").expect("Variable Studio A").id);
    open(cx, w, &ws, studio, "the Part Studio");
    hides_and_shows(cx, w, &ws, "rail-list", |cx| {
        let hidden = room(cx, w, &ws);
        show(cx, w, &ws, variables);
        assert_eq!(at(cx, w, "rail-list"), None, "no list button where there is no list");
        show(cx, w, &ws, studio);
        assert_eq!(room(cx, w, &ws), hidden, "still hidden");
    });
}

/// Live: the split button at the view's left edge; a drawing's moves to the open Sheets panel's edge (live drawing/703).
#[gpui::test]
fn in_classic_the_button_on_the_views_edge_hides_and_shows_the_list(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "in_classic_the_button_on_the_views_edge_hides_and_shows_the_list", crate::theme::set_dark) {
        return;
    }
    let (w, ws, tabs) = a_document_of_views(cx, "list-button-classic");
    for (tab, split) in tabs.into_iter().zip(SPLIT_BUTTONS) {
        open(cx, w, &ws, tab, split);
        assert_eq!(at(cx, w, "rail-list"), None, "{split}: none on the rail");
        hides_and_shows(cx, w, &ws, split, |_| {});
        let (list, button) = (at(cx, w, "dr-sheets"), at(cx, w, split).expect("the button"));
        assert!(list.is_none_or(|list| (button.left() - list.right()).abs() <= px(2.)), "{split}: on the open panel's edge: {button:?} {list:?}");
    }
}
