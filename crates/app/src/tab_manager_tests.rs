//! The Tab manager's drag and drop (lead 11-13, interaction feel): rows dropped on a folder go into it; rows dropped
//! on a tab row land before or after it, in its folder. Neither is an undo step (Onshape's tab operations, store's
//! NOT_UNDOABLE_PREFIXES).

use crate::doc_model::DocModel;
use crate::tab_manager::{TabManager, TmDrag, TmDrop, tm_zone};
use gpui_kit::{AppContext as _, Bounds, Entity, Point, TestAppContext, VisualTestContext, WeakEntity, WindowBounds, WindowOptions, px, size};
use noshape_model::document::TabId;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value
}

/// The new document's first tab, A, B, C and an empty Folder 1 at the root, in a Tab manager.
fn manager(cx: &mut TestAppContext, name: &str) -> (Entity<DocModel>, Entity<TabManager>, [TabId; 4], TabId) {
    cx.update(gpui_kit::init);
    let gpu = crate::gpu::Gpu::headless().unwrap();
    cx.update(|cx| cx.set_global(crate::gpu::GpuGlobal(gpu)));
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-tab-manager-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tabs.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        for name in ["A", "B", "C"] {
            call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": name }));
        }
    }
    let session = crate::session::Session::open(&path).unwrap();
    let doc = cx.new(|_| DocModel::new(session));
    let folder = doc.update(cx, |d, cx| {
        let mut id = None;
        d.edit_document("New folder", cx, |doc| id = Some(doc.add_folder("Folder 1", None)));
        id.unwrap()
    });
    let ids = doc.read_with(cx, |d, _| {
        let tabs = d.session.doc.ordered_tabs();
        let named = |n: &str| tabs.iter().find(|t| t.name == n).map(|t| t.id).unwrap_or_else(|| panic!("no tab {n}"));
        [tabs[0].id, named("A"), named("B"), named("C")]
    });
    let bounds = Bounds { origin: Point::default(), size: size(px(400.), px(800.)) };
    let mut tm = None;
    let d2 = doc.clone();
    cx.update(|cx| {
        cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, |window, cx| {
            let e = cx.new(|cx| TabManager::new(d2, None, WeakEntity::new_invalid(), window, cx));
            tm = Some(e.clone());
            e
        })
        .unwrap();
    });
    (doc, tm.unwrap(), ids, folder)
}

fn drag(ids: Vec<TabId>) -> TmDrag {
    TmDrag { label: format!("{} items", ids.len()), ids, offset: Point::default() }
}

/// Live2 (feel/documents.json `folderRowDropZones`, rows ~53 px): over a folder row, the top third drops above it
/// (to 12–18 px below its top), the middle into it (to 32–36 px), the rest below it; a tab row by its halves.
#[test]
fn a_folder_row_takes_drops_in_its_middle_third() {
    let h = 54.;
    assert_eq!(tm_zone(true, 11., h), TmDrop::Before);
    assert_eq!(tm_zone(true, 19., h), TmDrop::Into);
    assert_eq!(tm_zone(true, 31., h), TmDrop::Into);
    assert_eq!(tm_zone(true, 37., h), TmDrop::After);
    assert_eq!(tm_zone(false, 26., h), TmDrop::Before);
    assert_eq!(tm_zone(false, 28., h), TmDrop::After);
}

#[gpui::test]
fn rows_dropped_beside_a_folder_land_before_or_after_it(cx: &mut TestAppContext) {
    let (doc, tm, [_, a, _, _], folder) = manager(cx, "beside-folder");
    let at = |cx: &mut TestAppContext, t: TabId| doc.read_with(cx, |d, _| d.session.doc.children(None).iter().position(|x| *x == t).unwrap());
    tm.update(cx, |t, cx| {
        t.drop_at = Some((folder, TmDrop::Before));
        t.drop_by_row(&drag(vec![a]), folder, cx);
    });
    assert_eq!(at(cx, a) + 1, at(cx, folder), "A right before the folder");
    assert_eq!(doc.read_with(cx, |d, _| d.session.doc.parent_of(a)), None, "and not in it");
}

#[gpui::test]
fn rows_dropped_on_a_folder_go_into_it(cx: &mut TestAppContext) {
    let (doc, tm, [_, a, b, _], folder) = manager(cx, "into-folder");
    let drag = drag(vec![a, b]);
    tm.update(cx, |t, cx| t.drop_into_folder(&drag, folder, cx));
    let parents = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| [a, b].map(|t| d.session.doc.parent_of(t)));
    assert_eq!(parents(cx), [Some(folder); 2], "both in the folder");
    doc.update(cx, |d, cx| d.undo(cx));
    assert_eq!(parents(cx), [Some(folder); 2], "not undone (a tab operation)");
}

#[gpui::test]
fn rows_dropped_on_a_tab_row_land_before_or_after_it(cx: &mut TestAppContext) {
    let (doc, tm, [first, a, b, c], _) = manager(cx, "by-row");
    let at = |cx: &mut TestAppContext, t: TabId| doc.read_with(cx, |d, _| d.session.doc.children(None).iter().position(|x| *x == t).unwrap());
    // C onto A's upper half: just before A.
    tm.update(cx, |t, cx| {
        t.drop_at = Some((a, TmDrop::Before));
        t.drop_by_row(&drag(vec![c]), a, cx);
    });
    assert_eq!(at(cx, c) + 1, at(cx, a), "C right before A");
    // The first tab onto B's lower half: just after B.
    tm.update(cx, |t, cx| {
        t.drop_at = Some((b, TmDrop::After));
        t.drop_by_row(&drag(vec![first]), b, cx);
    });
    assert_eq!(at(cx, b) + 1, at(cx, first), "the first tab right after B");
    // A row dropped on itself stays.
    let before = at(cx, a);
    tm.update(cx, |t, cx| t.drop_by_row(&drag(vec![a]), a, cx));
    assert_eq!(at(cx, a), before);
}

/// The search field is as wide as the rows' fills under it and, without the filters between, stands 8 px over the first.
#[gpui::test]
fn in_the_new_look_the_search_field_is_as_wide_as_the_rows(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_search_field_is_as_wide_as_the_rows", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (_, tm, _, _) = manager(cx, "search-field");
    let window = cx.windows()[0];
    tm.update(cx, |t, cx| {
        (t.show_search, t.show_filters) = (true, false);
        cx.notify();
    });
    let fields = noshape_ui_test_support::ruler::fields(cx, window, noshape_ui::typed_sides());
    let areas = VisualTestContext::from_window(window, cx).named_areas();
    let rows: Vec<_> = areas.iter().filter(|(n, _)| n.starts_with("tm-row-")).map(|(_, b)| *b).collect();
    let first = rows.iter().min_by(|a, b| f32::from(a.top()).total_cmp(&f32::from(b.top()))).expect("rows");
    let [field] = &fields[..] else { panic!("one field: {fields:?}") };
    let side = px(noshape_ui::row_side(0.));
    assert_eq!((field.frame.left(), field.frame.right()), (first.left() + side, first.right() - side));
    let gap = f32::from(first.top() - field.frame.bottom());
    assert!((gap - 8.).abs() <= 1., "{gap} px under the field");
}

#[gpui::test]
fn a_second_click_on_sort_tabs_closes_its_menu(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_second_click_on_sort_tabs_closes_its_menu", crate::theme::set_dark) {
        return;
    }
    manager(cx, "sort-twice");
    let window = cx.windows()[0];
    noshape_ui_test_support::assert_field_toggles_its_list(&mut VisualTestContext::from_window(window, cx), "tm-sort", "tm-sort-menu", |cx| {
        cx.update(|w, cx| w.draw(cx).clear(cx));
        cx.run_until_parked();
    });
}

/// In a low window the picture of the chosen tab gives way to the list, which shows three rows at least.
#[gpui::test]
fn in_the_new_look_the_list_keeps_three_rows_in_a_low_window(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_list_keeps_three_rows_in_a_low_window", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (_, tm, [first, ..], _) = manager(cx, "low-window");
    let window = cx.windows()[0];
    tm.update(cx, |t, cx| {
        t.selected = Some(first);
        cx.notify();
    });
    // What the smallest window leaves between its toolbar and its tabs.
    VisualTestContext::from_window(window, cx).simulate_resize(size(px(400.), px(430.)));
    let at = |cx: &mut TestAppContext, id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (rows, picture, icon) = (at(cx, "tm-rows"), at(cx, "tm-picture"), at(cx, "tm-picture-icon"));
    let areas = VisualTestContext::from_window(window, cx).named_areas();
    let row = areas.iter().find(|(n, _)| n.starts_with("tm-row-")).expect("rows").1;
    assert!(rows.size.height >= row.size.height * 3., "{rows:?} for rows of {row:?}");
    assert!(picture.top() >= rows.bottom() && picture.bottom() <= px(430.), "{picture:?} under {rows:?}");
    assert!(icon.top() >= picture.top() && icon.bottom() <= picture.bottom(), "{icon:?} in {picture:?}");
}

/// Move to document… with one tab of two: the Part Studio that stays behind and derives the moved one's part keeps it,
/// from the new document (DOC-MOVE-TAB-ALONE-LOSES-REFERENCES).
#[gpui::test]
fn a_tab_left_behind_by_move_to_document_keeps_its_reference(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-tab-manager-move-out");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("from.noshape");
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }));
    call(&mut ctx, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }));
    let region = call(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 1" }))["regions"][0]["id"].clone();
    call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "10 mm" } }));
    call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "From it" }));
    call(&mut ctx, "feature_add", json!({ "tab": "From it", "type": "importDerived", "params": { "partStudio": "Part Studio 1" } }));
    call(&mut ctx, "document_close", json!({}));

    let doc = cx.new(|_| DocModel::new(crate::session::Session::open(&path).unwrap()));
    let moved = doc.read_with(cx, |d, _| d.session.doc.ordered_tabs().iter().find(|t| t.name == "Part Studio 1").unwrap().id);
    cx.update(|cx| crate::doc_dialogs::move_out(&doc, &[moved], noshape_ops::tab_move::Destination::New("to"), cx)).unwrap();
    assert!(doc.read_with(cx, |d, _| d.session.doc.tab(moved).is_none()), "the tab is moved, not copied");
    doc.update(cx, |d, cx| {
        d.flush_pending(cx);
        d.session.store.suspend();
    });

    assert!(dir.join("to.noshape").exists());
    call(&mut ctx, "document_open", json!({ "path": path.to_str().unwrap() }));
    let features = call(&mut ctx, "feature_list", json!({ "tab": "From it" }));
    assert_eq!(features["features"][0]["status"], "Ok", "{features}");
    let parts = call(&mut ctx, "query_parts", json!({ "tab": "From it" }));
    let volume = parts["parts"][0]["volume"].as_f64().unwrap_or_else(|| panic!("{parts}"));
    assert!((volume - 8000.).abs() < 1e-6, "40 × 20 × 10: {parts}");
    call(&mut ctx, "document_close", json!({}));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The arrow keys keep the chosen tab in sight, and go from the last to the first.
#[gpui::test]
fn the_keys_scroll_the_list_to_the_chosen_tab(cx: &mut TestAppContext) {
    noshape_ui_test_support::run_in_each_theme(module_path!(), "the_keys_scroll_the_list_to_the_chosen_tab", crate::theme::set_dark);
    let (_, tm, [first, .., last], _) = manager(cx, "keys-scroll");
    let window = cx.windows()[0];
    tm.update(cx, |t, _| t.selected = Some(first));
    let shown = |cx: &mut TestAppContext, id: TabId| {
        let areas = VisualTestContext::from_window(window, cx).named_areas();
        let at = |name: &str| areas.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name} not drawn")).1;
        let (list, row) = (at("tm-rows"), at(&format!("tm-row-{id}")));
        row.top() >= list.top() && row.bottom() <= list.bottom()
    };
    // A window too low for the last row, in either look.
    let mut height = 430.;
    VisualTestContext::from_window(window, cx).simulate_resize(size(px(400.), px(height)));
    while shown(cx, last) {
        height -= 20.;
        assert!(height > 200., "the last tab shows in every window");
        VisualTestContext::from_window(window, cx).simulate_resize(size(px(400.), px(height)));
    }
    let mut steps = 0;
    while tm.read_with(cx, |t, _| t.selected) != Some(last) {
        tm.update(cx, |t, cx| t.step(1, cx));
        cx.run_until_parked();
        steps += 1;
        assert!(steps < 10, "the last tab isn't reached");
    }
    assert!(shown(cx, last));
    while tm.read_with(cx, |t, _| t.selected) != Some(first) {
        tm.update(cx, |t, cx| t.step(1, cx));
        cx.run_until_parked();
    }
    assert!(shown(cx, first));
}
