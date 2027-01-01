//! The documents page's interaction feel through the real pointer and keys (docs/parity/interaction-feel.md
//! "Documents page and tabs"; live2 feel/documents.json).

use super::{DocEntry, DocPanel, Source, StartView, ViewMode};
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, WindowBounds, WindowOptions, point, px, size};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Documents opened through the app's hook.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// The app's side of the page for every test of the crate (the hooks are registered once a process).
pub(super) fn register_test_hooks() {
    crate::start_hooks::register(crate::start_hooks::Hooks {
        open_document_window: |_, _, _, _| {
            OPENED.fetch_add(1, Ordering::SeqCst);
            Ok(())
        },
        open_document_at: |_, _, _, _| Ok(()),
        versions_page: |_, name, _, cx| Ok(cx.new(|_| TestPage(name)).into()),
        build_label: String::new,
        import_dialog: |_, _, _, _| {},
        help_items: |m| m,
        rename_open_document: |path, name, _| {
            let mut store = noshape_store::Document::open(&path).expect("the test document");
            store.set_name(&name).expect("renamed");
        },
    });
}

/// The app's Versions and history page, as the tests stand it in: its document's name.
struct TestPage(String);

impl gpui_kit::Render for TestPage {
    fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        use gpui_kit::{ParentElement as _, Styled as _};
        gpui_kit::div().size_full().child(self.0.clone())
    }
}

/// The page listing documents A to E (list view), drawn.
fn page(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<StartView>) {
    page_of(cx, name, &["A", "B", "C", "D", "E"].map(String::from))
}

/// The page listing the documents `names` (list view), drawn.
fn page_of(cx: &mut TestAppContext, name: &str, names: &[String]) -> (AnyWindowHandle, Entity<StartView>) {
    cx.update(gpui_kit::init);
    // A dialog stands in its place at once. (It slides in by the real clock: a fast host measured it on its way.)
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update(|cx| cx.bind_keys(super::key_bindings()));
    register_test_hooks();
    let gpu = crate::gpu::Gpu::headless().unwrap();
    cx.update(|cx| cx.set_global(crate::gpu::GpuGlobal(gpu)));
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-start-feel-{name}"));
    let docs: Vec<DocEntry> = names
        .iter()
        .enumerate()
        .map(|(i, n)| DocEntry { path: dir.join(format!("{n}.noshape")), name: n.clone(), modified: 1_760_000_000_000 - i as i64 * 60_000, created: 0, modified_by: "me".into(), owner: "me".into(), description: String::new(), workspace: "Main".into(), thumbnail: None, thumbnail_small: None, recent_rank: None, broken: false, trashed: false })
        .collect();
    let mut view = None;
    let (window, _) = cx
        .update(|cx| {
            crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Point::default(), size: size(px(1100.), px(700.)) })), ..Default::default() }, cx, |window, cx| {
                let v = cx.new(|cx| StartView::new(window, cx));
                view = Some(v.clone());
                v
            })
        })
        .unwrap();
    let view = view.unwrap();
    // The page's own scan of the documents folder lands first (it would replace the list).
    cx.run_until_parked();
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            (v.source, v.view, v.loaded, v.docs, v.panel) = (Source::All, ViewMode::List, true, docs, None);
            // The default sort (another test's header clicks save theirs to the shared preferences).
            (v.sort, v.descending, v.sort_cleared) = (super::SortKey::Modified, true, true);
            v.refresh_body(cx);
        })
    });
    let w = window;
    // The first frame finds where the list is; the rows are built on the next.
    draw(cx, w);
    draw(cx, w);
    (w, view)
}

fn draw(cx: &mut TestAppContext, w: AnyWindowHandle) {
    cx.update_window(w, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx)
    })
    .unwrap();
    cx.run_until_parked();
}

fn bounds(cx: &mut TestAppContext, w: AnyWindowHandle, name: &str) -> Bounds<Pixels> {
    VisualTestContext::from_window(w, cx).debug_bounds(Box::leak(name.to_string().into_boxed_str())).unwrap_or_else(|| panic!("{name} not drawn"))
}

/// A row's middle, left of its name (a click there selects; one on the name opens).
fn row_at(cx: &mut TestAppContext, w: AnyWindowHandle, name: &str) -> Point<Pixels> {
    let b = bounds(cx, w, &format!("doc-row:{name}"));
    point(b.left() + px(500.), b.center().y)
}

fn click(cx: &mut TestAppContext, w: AnyWindowHandle, at: Point<Pixels>, m: Modifiers) {
    VisualTestContext::from_window(w, cx).simulate_click(at, m);
    draw(cx, w);
}

fn selected(cx: &mut TestAppContext, view: &Entity<StartView>) -> Vec<String> {
    view.read_with(cx, |v, _| v.selection_items().into_iter().map(|i| i.1).collect())
}

/// Live docs-import-feel-1118: the row under the pointer shows its Send to trash and labels icons ("Create, add or edit
/// labels") at its right end, no other row.
#[gpui::test]
fn the_hovered_row_shows_its_quick_actions(cx: &mut TestAppContext) {
    let (w, _view) = page(cx, "hover-icons");
    assert!(VisualTestContext::from_window(w, cx).debug_bounds("row-icon:Labels").is_none(), "none at rest");
    for name in ["C", "D"] {
        let at = row_at(cx, w, name);
        VisualTestContext::from_window(w, cx).simulate_mouse_move(at, None, Modifiers::none());
        draw(cx, w);
        let (row, icon) = (bounds(cx, w, &format!("doc-row:{name}")), bounds(cx, w, "row-icon:Labels"));
        assert!(row.contains(&icon.center()) && icon.left() > row.center().x, "{name}'s icons at its right end: {icon:?} {row:?}");
        assert!(row.contains(&bounds(cx, w, "row-icon:Send to trash").center()));
    }
    // Live docver-1121: with B selected and the pointer on D, only D has them; off the list, none.
    let at = row_at(cx, w, "B");
    click(cx, w, at, Modifiers::none());
    let at = row_at(cx, w, "D");
    VisualTestContext::from_window(w, cx).simulate_mouse_move(at, None, Modifiers::none());
    draw(cx, w);
    assert!(bounds(cx, w, "doc-row:D").contains(&bounds(cx, w, "row-icon:Labels").center()), "on the hovered row, not the selected one");
    VisualTestContext::from_window(w, cx).simulate_mouse_move(point(px(1090.), px(690.)), None, Modifiers::none());
    draw(cx, w);
    assert!(VisualTestContext::from_window(w, cx).debug_bounds("row-icon:Labels").is_none(), "pointer off the list: none, the selected row neither");
}

/// Live docs-import-feel-1118: the row's Send to trash opens its modal; Enter does nothing there, Esc closes it.
#[gpui::test]
fn enter_leaves_the_send_to_trash_modal_open(cx: &mut TestAppContext) {
    let (w, _view) = page(cx, "trash-enter");
    let at = row_at(cx, w, "C");
    VisualTestContext::from_window(w, cx).simulate_mouse_move(at, None, Modifiers::none());
    draw(cx, w);
    let icon = bounds(cx, w, "row-icon:Send to trash").center();
    click(cx, w, icon, Modifiers::none());
    let open = |cx: &mut TestAppContext| cx.update_window(w, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap();
    assert!(open(cx), "the modal");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("enter");
    draw(cx, w);
    assert!(open(cx), "Enter: still open");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    assert!(!open(cx), "Esc closes it");
}

/// Live docver-1121: Delete or Backspace on a selected row opens Send to trash; Esc closes it. Nothing selected: nothing.
#[gpui::test]
fn delete_or_backspace_sends_the_selected_rows_to_trash(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "trash-key");
    let open = |cx: &mut TestAppContext| cx.update_window(w, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap();
    VisualTestContext::from_window(w, cx).simulate_keystrokes("delete");
    draw(cx, w);
    assert!(!open(cx), "no row selected: no modal");
    let at = row_at(cx, w, "C");
    click(cx, w, at, Modifiers::none());
    assert_eq!(selected(cx, &view), ["C"]);
    for key in ["delete", "backspace"] {
        VisualTestContext::from_window(w, cx).simulate_keystrokes(key);
        draw(cx, w);
        assert!(open(cx), "{key}: Send to trash");
        VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
        draw(cx, w);
        assert!(!open(cx), "Esc closes it");
    }
}

/// Live docver-1121: a document open in another window renames inline (no dialog); the window's document takes the name
/// and its file stays where it is.
#[gpui::test]
fn an_open_document_renames_in_place(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "rename-open");
    let entry = view.read_with(cx, |v, _| v.docs.iter().find(|d| d.name == "C").cloned().unwrap());
    std::fs::create_dir_all(entry.path.parent().unwrap()).unwrap();
    let _ = std::fs::remove_file(&entry.path);
    noshape_store::Document::create(&entry.path, &[("a", b"0")]).unwrap().set_name("C").unwrap();
    cx.update(|cx| {
        cx.set_global(crate::doc_files::OpenDocs::default());
        cx.global_mut::<crate::doc_files::OpenDocs>().0.insert(crate::doc_files::canonical(&entry.path), w);
    });
    cx.update_window(w, |_, window, cx| view.update(cx, |v, cx| v.rename(entry.clone(), window, cx))).unwrap();
    draw(cx, w);
    assert!(!cx.update_window(w, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap(), "no dialog");
    VisualTestContext::from_window(w, cx).simulate_input("C3");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("enter");
    draw(cx, w);
    assert_eq!(noshape_store::Document::open(&entry.path).unwrap().meta().unwrap().name, "C3", "the stored name");
    assert!(!entry.path.with_file_name("C3.noshape").exists(), "the file keeps its name while open");
    cx.update(|cx| cx.remove_global::<crate::doc_files::OpenDocs>());
    let _ = std::fs::remove_dir_all(entry.path.parent().unwrap());
}

/// Live docs-import-feel-1118: Name's header sorts A→Z, then Z→A, then back to the default order (newest first, no
/// arrow); Modified's the same: oldest first, newest first, no sort (live docver-1121).
#[gpui::test]
fn a_header_sorts_up_down_then_back_to_the_default(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "sort-cycle");
    let state = |cx: &mut TestAppContext| view.read_with(cx, |v, _| (v.sort, v.descending, v.sort_cleared));
    let head = |cx: &mut TestAppContext, sel: &str| bounds(cx, w, sel).center();
    let at = head(cx, "doc-head-name");
    for want in [(super::SortKey::Name, false, false), (super::SortKey::Name, true, false), (super::SortKey::Modified, true, true)] {
        click(cx, w, at, Modifiers::none());
        assert_eq!(state(cx), want);
    }
    let at = head(cx, "doc-head-modified");
    click(cx, w, at, Modifiers::none());
    assert_eq!(state(cx), (super::SortKey::Modified, false, false), "oldest first");
    click(cx, w, at, Modifiers::none());
    assert_eq!(state(cx), (super::SortKey::Modified, true, false), "newest first");
    click(cx, w, at, Modifiers::none());
    assert_eq!(state(cx), (super::SortKey::Modified, true, true), "no sort");
}

/// Live docver-1121: in Recently opened no header sorts.
#[gpui::test]
fn recently_opened_headers_dont_sort(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "sort-recent");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.source = Source::Recent;
        v.refresh_body(cx);
    }));
    draw(cx, w);
    draw(cx, w);
    let state = |cx: &mut TestAppContext| view.read_with(cx, |v, _| (v.sort, v.descending, v.sort_cleared));
    for sel in ["doc-head-name", "doc-head-modified"] {
        let at = bounds(cx, w, sel).center();
        click(cx, w, at, Modifiers::none());
        assert_eq!(state(cx), (super::SortKey::Modified, true, true), "{sel}");
    }
}

/// Live2 feel/documents.json: Ctrl+A selects every row, Esc keeps the selection, a click on the list's empty space
/// clears it.
#[gpui::test]
fn ctrl_a_takes_every_row_esc_keeps_them_and_a_click_on_the_empty_list_clears(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "select-all");
    let at = row_at(cx, w, "B");
    click(cx, w, at, Modifiers::none());
    assert_eq!(selected(cx, &view), ["B"]);
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_keystrokes("secondary-a");
    draw(cx, w);
    assert_eq!(selected(cx, &view), ["A", "B", "C", "D", "E"], "Ctrl+A: every row");
    cx.update(|cx| view.update(cx, |v, cx| v.show_selection_panel(false, cx)));
    draw(cx, w);
    assert!(VisualTestContext::from_window(w, cx).debug_bounds("sel-trash").is_none(), "all rows: the panel lists none");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    assert_eq!(selected(cx, &view).len(), 5, "Esc keeps them");
    let (table, last) = (bounds(cx, w, "doc-table"), bounds(cx, w, "doc-row:E"));
    assert!(table.bottom() - last.bottom() > px(40.), "empty space under the rows: {table:?} {last:?}");
    click(cx, w, point(table.left() + px(200.), last.bottom() + px(30.)), Modifiers::none());
    assert!(selected(cx, &view).is_empty(), "a click on the empty list clears");
}

/// Live2 feel/documents.json `contextMenuForN` / `rightPanelForN` (docs-f1-shift-range): with several rows selected a
/// right-click on one of them keeps them and lists Details, Labels…, Move selected (N) to…, Send to trash; the panel
/// lists them with Trash and Deselect all, which clears them.
#[gpui::test]
fn several_selected_rows_get_their_own_menu_and_panel(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "many");
    let at = row_at(cx, w, "B");
    click(cx, w, at, Modifiers::none());
    let at = row_at(cx, w, "D");
    click(cx, w, at, Modifiers::shift());
    assert_eq!(selected(cx, &view), ["B", "C", "D"]);
    let at = row_at(cx, w, "C");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    draw(cx, w);
    let menu = cx.read(crate::os_menu::ui_state).expect("a menu");
    assert_eq!(menu["rows"], serde_json::json!(["Details", "Labels…", "Move selected (3) to…", "Send to trash"]), "{menu}");
    assert_eq!(selected(cx, &view).len(), 3, "the right-click kept the selection");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    cx.update(|cx| view.update(cx, |v, cx| v.show_selection_panel(false, cx)));
    draw(cx, w);
    let (trash, deselect) = (bounds(cx, w, "sel-trash"), bounds(cx, w, "sel-deselect"));
    assert!(trash.right() < deselect.left(), "Trash, then Deselect all: {trash:?} {deselect:?}");
    click(cx, w, deselect.center(), Modifiers::none());
    assert!(selected(cx, &view).is_empty(), "Deselect all");
}

/// A window made taller in one go (maximised) shows the documents that came into view at once.
#[gpui::test]
fn a_taller_window_shows_the_documents_that_came_into_view(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_taller_window_shows_the_documents_that_came_into_view", crate::theme::set_dark) {
        return;
    }
    let names: Vec<String> = (0..100).map(|n| format!("D{n}")).collect();
    let (w, _view) = page_of(cx, "taller", &names);
    let rows: Vec<String> = names.iter().map(|n| format!("doc-row:{n}")).collect();
    noshape_ui_test_support::assert_a_taller_list_shows_its_rows(&mut VisualTestContext::from_window(w, cx), "doc-table", &rows, [700., 1700.].map(|h| size(px(1100.), px(h))));
}

/// The same for the panel's list of the selected documents.
#[gpui::test]
fn a_taller_window_shows_the_selected_documents_that_came_into_view(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_taller_window_shows_the_selected_documents_that_came_into_view", crate::theme::set_dark) {
        return;
    }
    let names: Vec<String> = (0..100).map(|n| format!("D{n}")).collect();
    let (w, view) = page_of(cx, "taller-selected", &names);
    let at = row_at(cx, w, "D0");
    click(cx, w, at, Modifiers::none());
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.select_all_rows(cx);
            v.select_all = false;
            v.show_selection_panel(false, cx);
        })
    });
    draw(cx, w);
    let rows: Vec<String> = names.iter().map(|n| format!("sel-row:{n}")).collect();
    noshape_ui_test_support::assert_a_taller_list_shows_its_rows(&mut VisualTestContext::from_window(w, cx), "doc-panel-body", &rows, [700., 1700.].map(|h| size(px(1100.), px(h))));
}

/// Live2 feel/documents.json `ghost`: a row moved 4 px is a click, 5 px drags it; the light-blue pill (48 px, the new look's
/// 28) sits 10 px left of and 8 px above the pointer and the dragged rows fade.
#[gpui::test]
fn a_row_drags_from_5_px_under_a_pill_up_and_left_of_the_pointer(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_row_drags_from_5_px_under_a_pill_up_and_left_of_the_pointer", crate::theme::set_dark) {
        return;
    }
    let (w, view) = page(cx, "drag");
    let at = row_at(cx, w, "C");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    vcx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(at + point(px(4.), px(0.)), Some(MouseButton::Left), Modifiers::none());
    draw(cx, w);
    assert!(!cx.update(|cx| cx.has_active_drag()), "4 px: a click");
    let to = at + point(px(5.), px(0.));
    VisualTestContext::from_window(w, cx).simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    draw(cx, w);
    assert!(cx.update(|cx| cx.has_active_drag()), "5 px: a drag");
    let pill = bounds(cx, w, "docs-drag-ghost");
    let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    assert!(near(pill.size.height, px(if noshape_ui::floating() { 28. } else { 48. })) && near(pill.left(), to.x - px(10.)) && near(pill.top(), to.y - px(8.)), "{pill:?} at {to:?}");
    assert_eq!(view.read_with(cx, |v, _| v.dragging.iter().map(|p| p.file_stem().unwrap().to_string_lossy().to_string()).collect::<Vec<_>>()), ["C"], "the row fades");
    assert_eq!(selected(cx, &view), ["C"], "the dragged row is the selection (drawn faded selected)");
    VisualTestContext::from_window(w, cx).simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    draw(cx, w);
}

/// Live docs-page-gaps-1122 c-25: Esc ends a row drag; nothing moves and the grabbed row is left selected.
#[gpui::test]
fn esc_ends_a_row_drag_and_leaves_the_row_selected(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "drag-esc");
    let at = row_at(cx, w, "C");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    vcx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(at + point(px(0.), px(30.)), Some(MouseButton::Left), Modifiers::none());
    draw(cx, w);
    assert!(cx.update(|cx| cx.has_active_drag()), "dragging");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    assert!(!cx.update(|cx| cx.has_active_drag()), "Esc ended the drag");
    assert!(view.read_with(cx, |v, _| v.dragging.is_empty()), "the row no longer fades");
    assert_eq!(selected(cx, &view), ["C"], "the grabbed row is selected");
    VisualTestContext::from_window(w, cx).simulate_mouse_up(at + point(px(0.), px(30.)), MouseButton::Left, Modifiers::none());
    draw(cx, w);
}

/// Live2 11-13: a single click on a document's name opens it; Ctrl or Shift on the name select as on the row.
#[gpui::test]
fn a_click_on_a_documents_name_opens_it(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "name-click");
    let name = bounds(cx, w, "doc-row:B");
    let before = OPENED.load(Ordering::SeqCst);
    // The name starts after the 64 px thumbnail (16 px in, a 14 px gap).
    let on_name = point(name.left() + px(16. + 64. + 14. + 4.), name.center().y);
    click(cx, w, on_name, Modifiers::secondary_key());
    assert_eq!((OPENED.load(Ordering::SeqCst) - before, selected(cx, &view)), (0, vec!["B".to_string()]), "Ctrl: selected, not opened");
    click(cx, w, on_name, Modifiers::none());
    assert_eq!(OPENED.load(Ordering::SeqCst) - before, 1, "a plain click opens it");
}

/// A row is filled while the pointer is on it, while it is selected, and fainter while it is dragged, each in its own colour.
#[gpui::test]
fn a_rows_fill_says_hovered_selected_or_dragged(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_rows_fill_says_hovered_selected_or_dragged", crate::theme::set_dark) {
        return;
    }
    let (w, _) = page(cx, "row-fills");
    let fill = |cx: &mut TestAppContext, name: &str| {
        let row = bounds(cx, w, &format!("doc-row:{name}"));
        let shapes = VisualTestContext::from_window(w, cx).filled_shapes();
        shapes.into_iter().rfind(|(b, _)| b.contains(&row.center()) && b.size.height <= row.size.height + px(2.) && b.size.width >= row.size.width * 0.8).map(|s| s.1)
    };
    let hover = gpui_kit::Background::from(noshape_ui::paint(noshape_ui::start_cell_hover(false)));
    let on_hover = gpui_kit::Background::from(noshape_ui::paint(noshape_ui::start_cell_hover(true)));
    let on = gpui_kit::Background::from(noshape_ui::paint(noshape_ui::t().start.table.on));
    let (b, c) = (row_at(cx, w, "B"), row_at(cx, w, "C"));
    assert_eq!([fill(cx, "B"), fill(cx, "C")], [None, None], "at rest");
    let to = |cx: &mut TestAppContext, at, held| {
        VisualTestContext::from_window(w, cx).simulate_mouse_move(at, held, Modifiers::none());
        draw(cx, w);
    };
    to(cx, b, None);
    assert_eq!([fill(cx, "B"), fill(cx, "C")], [Some(hover), None], "B under the pointer");
    click(cx, w, c, Modifiers::none());
    to(cx, b, None);
    assert_eq!([fill(cx, "B"), fill(cx, "C")], [Some(hover), Some(on)], "C selected, B under the pointer");
    to(cx, c, None);
    assert_eq!(fill(cx, "C"), Some(on_hover), "a selected row under the pointer");
    assert_eq!(on_hover == on, !noshape_ui::floating(), "Classic keeps its fill, the new look answers");
    VisualTestContext::from_window(w, cx).simulate_mouse_down(c, MouseButton::Left, Modifiers::none());
    let away = c + point(px(0.), px(30.));
    to(cx, away, Some(MouseButton::Left));
    assert_eq!(fill(cx, "C"), Some(on.opacity(super::DRAGGED_ROW_OPACITY)), "C dragged");
    VisualTestContext::from_window(w, cx).simulate_mouse_up(away, MouseButton::Left, Modifiers::none());
    draw(cx, w);
}

/// bm 20: a hovered row #def1fb, a selected one #b2ddf6.
#[test]
fn rows_light_and_select_in_lives_blues() {
    if !noshape_ui_test_support::in_classic(module_path!(), "rows_light_and_select_in_lives_blues", crate::theme::set_dark) {
        return;
    }
    assert_eq!((noshape_ui::role::row_hover(), noshape_ui::role::state_selected()), (noshape_app_core::theme::rgb_const(0xdef1fb), noshape_app_core::theme::rgb_const(0xb2ddf6)));
}

/// Live docs-page-gaps-1122: a dragged row is its selected blue faded to rgb(216,238,250).
#[test]
fn a_dragged_row_fades_to_lives_light_blue() {
    if !noshape_ui_test_support::in_classic(module_path!(), "a_dragged_row_fades_to_lives_light_blue", crate::theme::set_dark) {
        return;
    }
    let blue = gpui_kit::with_light_colors(noshape_ui::role::state_selected);
    let a = super::DRAGGED_ROW_OPACITY;
    let over_white = |c: f32| (255. * (c * a + (1. - a))).round();
    let got = [over_white(blue.r), over_white(blue.g), over_white(blue.b)];
    assert!(got.iter().zip([216., 238., 250.]).all(|(g, w)| (g - w).abs() <= 1.5), "{got:?} vs rgb(216,238,250)");
}

/// Live2 feel/documents.json `trashForN`: the question and the toast for one or several rows.
#[test]
fn send_to_trash_words_count_the_rows() {
    assert_eq!(super::trash_question(1), "1 selection will be sent to the trash.");
    assert_eq!(super::trash_question(3), "3 selections will be sent to the trash.");
    assert_eq!(super::trashed_toast(3), "3 items have been sent to the trash and will be automatically deleted after 30 days.");
}

/// Live 2435: a row's Versions and history opens the document's own page in place of the list ("Versions and history
/// of <doc>", the top bar without its search), no document window; the logo goes back to the list.
#[gpui::test]
fn versions_and_history_opens_its_page_in_place_of_the_list(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "versions-page");
    let path = view.read_with(cx, |v, _| v.docs.iter().find(|d| d.name == "C").unwrap().path.clone());
    cx.update_window(w, |_, window, cx| view.update(cx, |v, cx| v.open_history(path, "C".into(), window, cx))).unwrap();
    draw(cx, w);
    let mut vcx = VisualTestContext::from_window(w, cx);
    assert!(vcx.debug_bounds("versions-page").is_some(), "the page");
    assert!(vcx.debug_bounds("doc-row:C").is_none(), "no list under it");
    let logo = bounds(cx, w, "start-logo").center();
    VisualTestContext::from_window(w, cx).simulate_click(logo, Modifiers::none());
    draw(cx, w);
    draw(cx, w);
    assert!(VisualTestContext::from_window(w, cx).debug_bounds("versions-page").is_none(), "the logo goes back");
    assert!(VisualTestContext::from_window(w, cx).debug_bounds("doc-row:C").is_some());
}

/// Live docver-1121: emptying the search box (Backspace, no Enter) keeps the results; Enter on the empty box goes back
/// to the folder.
#[gpui::test]
fn an_emptied_search_box_keeps_the_results_until_enter(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "search-empty");
    let search = view.read_with(cx, |v, _| v.search.clone());
    cx.update_window(w, |_, window, cx| search.update(cx, |s, cx| s.focus(window, cx))).unwrap();
    VisualTestContext::from_window(w, cx).simulate_input("B");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("enter");
    draw(cx, w);
    let query = |cx: &mut TestAppContext| view.read_with(cx, |v, _| v.query.clone());
    assert_eq!(query(cx), "B", "searched");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("backspace");
    draw(cx, w);
    assert_eq!(query(cx), "B", "the box emptied: still the results");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("enter");
    draw(cx, w);
    assert_eq!(query(cx), "", "Enter on the empty box: the folder again");
    // Its ⊗ empties the box, keeps the results and leaves the box (focus on the page).
    VisualTestContext::from_window(w, cx).simulate_input("B");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("enter");
    draw(cx, w);
    let at = bounds(cx, w, "input-clear").center();
    click(cx, w, at, Modifiers::none());
    assert_eq!(query(cx), "B", "⊗: still the results");
    assert_eq!(view.read_with(cx, |v, cx| v.search.read(cx).value().to_string()), "", "⊗ empties the box");
    let focused = cx.update_window(w, |_, window, cx| gpui_kit::Focusable::focus_handle(search.read(cx), cx).is_focused(window)).unwrap();
    assert!(!focused, "⊗: the box loses focus");
}

/// Live docs-page-gaps-1122: a document's menu is 167 px wide with no shadow; ↓ closes it and moves the list's selected
/// row down, ↑ (with a menu open again) up.
#[gpui::test]
fn arrows_close_a_documents_menu_and_move_the_selection(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "menu-arrows");
    let open_menu = |cx: &mut TestAppContext, name: &str| {
        let at = row_at(cx, w, name);
        let mut vcx = VisualTestContext::from_window(w, cx);
        vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        draw(cx, w);
    };
    let at = row_at(cx, w, "B");
    click(cx, w, at, Modifiers::none());
    open_menu(cx, "B");
    let menu = cx.read(crate::os_menu::ui_state).expect("a menu");
    assert_eq!(menu["rows"][0], "Open", "{menu}");
    let b = cx.read(crate::os_menu::open_bounds).expect("the menu's bounds");
    assert!(b.size.width >= px(167.), "167 px wide: {b:?}");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("down");
    draw(cx, w);
    assert!(cx.read(crate::os_menu::ui_state).is_none(), "↓ closed the menu");
    assert_eq!(selected(cx, &view), ["C"], "↓ moved the selection down");
    open_menu(cx, "C");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("up");
    draw(cx, w);
    assert!(cx.read(crate::os_menu::ui_state).is_none(), "↑ closed the menu");
    assert_eq!(selected(cx, &view), ["B"], "↑ moved the selection up");
}

/// Live docs-page-gaps-1122: over a document's name the tooltip "Click to open <name>." shows above it.
#[gpui::test]
fn a_documents_name_tips_click_to_open_above_it(cx: &mut TestAppContext) {
    let (w, _view) = page(cx, "name-tip");
    let name = bounds(cx, w, "doc-name:C");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(name.center(), None, Modifiers::none());
    for _ in 0..20 {
        vcx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, w);
    }
    crate::ui_script::clear_tooltip();
    draw(cx, w);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Click to open C."));
}

/// Live docs-page-gaps-1122: a hovered folder tile shows its Send to trash (in a white pill at its right end) and its
/// name tips "Click to open <name>." above it; another tile shows nothing.
#[gpui::test]
fn a_hovered_folder_tile_shows_its_trash_and_name_tip(cx: &mut TestAppContext) {
    let (w, view) = page(cx, "tile-hover");
    let dir = noshape_ui_test_support::test_dir("noshape-start-feel-tiles");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            (v.view, v.folders_open, v.outside) = (ViewMode::Grid, true, vec![dir.join("Parts"), dir.join("Tools")]);
            v.refresh_body(cx);
        })
    });
    draw(cx, w);
    draw(cx, w);
    let tile = bounds(cx, w, "folder-tile:Parts");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(tile.center(), None, Modifiers::none());
    draw(cx, w);
    let trash = bounds(cx, w, "folder-trash");
    assert!(tile.contains(&trash.center()) && trash.center().x > tile.center().x, "the pill at the tile's right end: {trash:?} in {tile:?}");
    let name = bounds(cx, w, "folder-name:Parts");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(name.center(), None, Modifiers::none());
    for _ in 0..20 {
        vcx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, w);
    }
    crate::ui_script::clear_tooltip();
    draw(cx, w);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Click to open Parts."));
    let other = bounds(cx, w, "folder-tile:Tools");
    VisualTestContext::from_window(w, cx).simulate_mouse_move(other.center(), None, Modifiers::none());
    draw(cx, w);
    let trash = bounds(cx, w, "folder-trash");
    assert!(other.contains(&trash.center()), "only the hovered tile's pill: {trash:?} in {other:?}");
}

/// Live docs-page-gaps-1122: over a row's thumbnail a 302 x 183 popover shows the thumbnail large above the icon,
/// centred on it.
#[gpui::test]
fn a_rows_thumbnail_pops_up_large_above_it(cx: &mut TestAppContext) {
    let (w, _view) = page(cx, "thumb-pop");
    let thumb = bounds(cx, w, "doc-thumb:E");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    for _ in 0..20 {
        vcx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, w);
    }
    let pop = bounds(cx, w, "thumb-popover");
    assert_eq!((pop.size.width, pop.size.height), (px(302.), px(183.)), "{pop:?}");
    assert!(pop.bottom() < thumb.top() && thumb.top() - pop.bottom() <= px(10.), "just above the icon: {pop:?} {thumb:?}");
    assert!((pop.center().x - thumb.center().x).abs() < px(1.), "centred on it: {pop:?} {thumb:?}");
}

/// A 4:3 preview shows whole in its flatter place on a row: the picture is as tall as the place, not cut off by it.
#[gpui::test]
fn a_rows_preview_is_whole(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_rows_preview_is_whole", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, view) = page(cx, "whole-preview");
    let gray_8x6 = b"\x89PNG\x0d\x0a\x1a\x0a\x00\x00\x00\x0dIHDR\x00\x00\x00\x08\x00\x00\x00\x06\x08\x00\x00\x00\x00\xdbn\x80'\x00\x00\x00\x10IDATx\xdac\x8cb\x80\x00&\x06\x12\x18\x00\x14\x1c\x00f>g?\xb3\x00\x00\x00\x00IEND\xaeB`\x82";
    let preview = crate::start_library::decode_thumbnail(gray_8x6).unwrap();
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.docs[0].thumbnail = Some(preview);
            v.refresh_body(cx);
        })
    });
    draw(cx, w);
    draw(cx, w);
    let (picture, place) = (bounds(cx, w, "doc-picture:A"), bounds(cx, w, "doc-thumb:A"));
    assert_eq!((picture.size, picture.origin), (size(px(64.), px(noshape_ui::t().size.md.height)), place.origin), "{picture:?} in {place:?}");
}

/// In the smallest window the search box gives way: the bell, help and account menus stay inside. The shortcut sheet's
/// legend stays on the sheet (narrower still here: these key chips are plain text).
#[gpui::test]
fn the_menus_stay_in_the_smallest_window(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_menus_stay_in_the_smallest_window", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, view) = page(cx, "narrow");
    let least = noshape_ui::length::least_window();
    assert_eq!(least, noshape_ui_test_support::ruler::SMALLEST);
    VisualTestContext::from_window(w, cx).simulate_resize(least);
    draw(cx, w);
    let menus = bounds(cx, w, "start-menus");
    assert!(menus.right() <= least.width, "{menus:?}");
    cx.update_window(w, |_, window, cx| view.update(cx, |v, cx| v.toggle_shortcut_sheet(window, cx))).unwrap();
    draw(cx, w);
    let legend = bounds(cx, w, "shortcut-legend");
    assert!(legend.left() >= px(19.) && legend.right() <= least.width - px(19.), "{legend:?}");
}

/// Live hm0101-dialog-beside: a press beside the Keyboard shortcuts sheet leaves it open, with the keyboard; the sheet
/// grows a little and is back within 150 ms. With less motion it stays still.
#[gpui::test]
fn a_press_beside_the_shortcut_sheet_nudges_it(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_press_beside_the_shortcut_sheet_nudges_it", crate::theme::set_dark) {
        return;
    }
    let (w, view) = page(cx, "nudge");
    cx.update(|cx| cx.set_reduce_motion(false));
    cx.update_window(w, |_, window, cx| view.update(cx, |v, cx| v.toggle_shortcut_sheet(window, cx))).unwrap();
    draw(cx, w);
    let sheet = |cx: &mut TestAppContext| bounds(cx, w, "shortcut-panel");
    let after = |cx: &mut TestAppContext, millis: u64| {
        cx.executor().advance_clock(std::time::Duration::from_millis(millis));
        draw(cx, w);
        bounds(cx, w, "shortcut-panel")
    };
    let still = sheet(cx);
    for beside in [point(px(8.), px(300.)), point(still.center().x, still.bottom() + px(40.))] {
        click(cx, w, beside, Modifiers::none());
        let most = after(cx, 75);
        let (wider, moved) = (most.size.width / still.size.width, most.center() - still.center());
        assert!((1.01..=1.021).contains(&wider), "{beside:?}: {most:?} from {still:?}");
        assert!(moved.x.abs() <= px(1.) && moved.y.abs() <= px(1.), "{beside:?}: about its middle, moved {moved:?}");
        assert_eq!(after(cx, 76), still, "{beside:?}: back after 150 ms");
    }
    cx.update(|cx| cx.set_reduce_motion(true));
    click(cx, w, point(px(8.), px(300.)), Modifiers::none());
    assert_eq!(after(cx, 75), still, "with less motion");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    assert!(view.read_with(cx, |v, _| v.shortcut_sheet.is_none()), "Escape closes it: the sheet still had the keyboard");
}

/// docs/DESIGN.md "Rounding is a scale" on an open menu: the row under the pointer is as far from the box at the side as at the corner,
/// so the box's rounding is the row's and that room.
fn a_menus_row_is_concentric(cx: &mut TestAppContext, w: AnyWindowHandle, what: &str) {
    let menu = cx.read(crate::os_menu::open_bounds).expect(what).dilate(px(noshape_ui::t().size.border));
    let first = menu.origin + point(px(60.), px(noshape_ui::t().size.md.height / 2. + 6.));
    VisualTestContext::from_window(w, cx).simulate_mouse_move(first, None, Modifiers::none());
    draw(cx, w);
    let quads = VisualTestContext::from_window(w, cx).update(|window, _| {
        let scale = window.scale_factor();
        window.painted_quads().iter().map(|q| (q.bounds.map(|v| px(v.0 / scale)), q.corner_radii.top_left.0 / scale)).collect::<Vec<_>>()
    });
    let (room, step) = (noshape_ui::t().space.xs, &noshape_ui::t().size.md);
    let row = |b: &Bounds<Pixels>| b.left() == menu.left() + px(room) && b.right() == menu.right() - px(room) && b.top() > menu.top() && b.bottom() < menu.bottom();
    let lit = quads.iter().find(|(b, _)| row(b) && b.size.height > px(20.)).unwrap_or_else(|| panic!("{what}: a lit row 4 px from the box's sides"));
    assert!((step.height - f32::from(lit.0.size.height)).abs() <= noshape_ui::t().size.item_gap, "{what}: {lit:?}");
    assert_eq!(lit.1, step.radius, "{what}");
    assert!(quads.iter().any(|(b, r)| *b == menu && *r == step.radius + room), "{what}: the box round by the row's rounding and the room");
}

/// The open menu's names stand in one column, and nothing under the menu lights up while the pointer is on its rows.
fn a_menus_names_line_up_and_nothing_shines_through(cx: &mut TestAppContext, w: AnyWindowHandle, what: &str) {
    let menu = cx.read(crate::os_menu::open_bounds).expect(what).dilate(px(noshape_ui::t().size.border));
    let mut names = Vec::new();
    for label in cx.read(crate::os_menu::open_labels).into_iter().filter(|l| l != "———") {
        let selector: &'static str = format!("name:{}", label.split('\t').next().unwrap()).leak();
        names.push(VisualTestContext::from_window(w, cx).debug_bounds(selector).unwrap_or_else(|| panic!("{what}: {label} is drawn")));
    }
    let columns = [true, false].map(|icons| menu.left() + px(noshape_ui::t().menu.inset + noshape_ui::menu_columns(16., icons).1));
    assert!(columns.iter().any(|x| names.iter().all(|n| n.left() == *x)), "{what}: names at {:?}, wanted all at one of {columns:?}", names.iter().map(|n| n.left()).collect::<Vec<_>>());
    let under = names.iter().map(|name| {
        VisualTestContext::from_window(w, cx).simulate_mouse_move(name.center(), None, Modifiers::none());
        draw(cx, w);
        let shapes = VisualTestContext::from_window(w, cx).filled_shapes();
        shapes.into_iter().filter(|(b, _)| !(menu.contains(&b.origin) && menu.contains(&(b.bottom_right() - point(px(1.), px(1.)))))).collect::<Vec<_>>()
    });
    let under = under.collect::<Vec<_>>();
    assert!(under.windows(2).all(|two| two[0] == two[1]), "{what}: something under the menu changes with the pointer");
}

/// docs/DESIGN.md "One focus ring" and "A menu stands 4 px from what opened it", on Create.
fn create_and_its_menu(theme: &str, cx: &mut TestAppContext) {
    let (w, _) = page(cx, &format!("create-{theme}"));
    let (look, create) = (noshape_ui::t(), &noshape_ui::t().start.create);
    let shapes = |cx: &mut TestAppContext| VisualTestContext::from_window(w, cx).filled_shapes();
    let is_create = |b: &Bounds<Pixels>| b.size == size(px(create.width), px(create.height));
    let rings = |cx: &mut TestAppContext| {
        VisualTestContext::from_window(w, cx).update(|window, _| {
            let (scale, line) = (window.scale_factor(), noshape_ui::paint(look.border.focus));
            let quads = window.painted_quads();
            let rings = quads.iter().filter(|q| q.border_color == line && q.border_widths.left.0 == look.size.focus_ring * scale);
            // gpui paints a large outline as its four sides.
            let mut rings = rings.map(|q| (q.bounds.map(|v| px(v.0 / scale)), q.corner_radii.top_left.0 / scale)).collect::<Vec<_>>();
            rings.dedup();
            rings
        })
    };
    let button = shapes(cx).into_iter().map(|s| s.0).find(is_create).expect("Create is drawn");
    click(cx, w, button.center(), Modifiers::none());
    let menu = cx.read(crate::os_menu::open_bounds).expect("Create's menu").dilate(px(look.size.border));
    assert_eq!((menu.left(), menu.top()), (button.left(), button.bottom() + px(4.)), "{theme}: 4 px under the button, in line with it");
    assert_eq!(rings(cx), [], "{theme}: no ring after a click");
    let pressed = gpui_kit::Background::from(noshape_ui::paint(look.action.pressed));
    assert!(shapes(cx).contains(&(button, pressed)), "{theme}: the pressed fill while the menu is open");
    a_menus_row_is_concentric(cx, w, "Create's menu");
    a_menus_names_line_up_and_nothing_shines_through(cx, w, "Create's menu");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    assert!(cx.read(crate::os_menu::open_bounds).is_none(), "Esc closes the menu");
    assert_eq!(rings(cx), [(button.dilate(px(2.)), create.radius + 2.)], "{theme}: back on Create by a key, the ring is concentric");
    let row = row_at(cx, w, "B");
    VisualTestContext::from_window(w, cx).simulate_mouse_down(row, MouseButton::Right, Modifiers::none());
    VisualTestContext::from_window(w, cx).simulate_mouse_up(row, MouseButton::Right, Modifiers::none());
    draw(cx, w);
    a_menus_row_is_concentric(cx, w, "a document's right-click menu");
    a_menus_names_line_up_and_nothing_shines_through(cx, w, "a document's right-click menu");
}

#[gpui::test]
fn create_and_its_menu_in_light(cx: &mut TestAppContext) {
    noshape_ui::scoped(noshape_ui::shipped("light").unwrap(), || create_and_its_menu("light", cx));
}

#[gpui::test]
fn create_and_its_menu_in_dark(cx: &mut TestAppContext) {
    noshape_ui::scoped(noshape_ui::shipped("dark").unwrap(), || create_and_its_menu("dark", cx));
}

/// A button with a split arrow at `top`, whose menu asks for a place of its own, as every menu's opener does.
struct Opener {
    top: Pixels,
}

impl gpui_kit::Render for Opener {
    fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        use gpui_kit::{InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div};
        let open = |e: &gpui_kit::ClickEvent, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
            let menu = crate::os_menu::OsMenu::build(window, cx, |m, _, _| m.item(crate::os_menu::OsMenuItem::new("One")).item(crate::os_menu::OsMenuItem::new("Two")));
            crate::os_menu::open_anchored(e.position(), gpui_kit::Anchor::TopLeft, menu, window, cx);
        };
        div().size_full().child(div().id("opener").absolute().left(px(40.)).top(self.top).w(px(60.)).h(px(32.)).on_click(open))
    }
}

/// docs/DESIGN.md "A menu stands 4 px from what opened it": under the button, above it where the window ends.
#[gpui::test]
fn a_menu_stands_under_its_button_or_above_it(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    noshape_ui::scoped(noshape_ui::shipped("light").unwrap(), || {
        for (top, under) in [(20., true), (260., false)] {
            let area = Bounds { origin: point(px(0.), px(0.)), size: size(px(400.), px(300.)) };
            let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(area)), ..Default::default() };
            let (w, _) = cx.update(|cx| crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Opener { top: px(top) }))).unwrap();
            draw(cx, w);
            click(cx, w, point(px(70.), px(top + 20.)), Modifiers::none());
            draw(cx, w);
            let menu = cx.read(crate::os_menu::open_bounds).expect("the menu").dilate(px(noshape_ui::t().size.border));
            assert_eq!(menu.left(), px(40.), "in line with the button, not with the pointer");
            assert_eq!(if under { menu.top() - px(top + 32.) } else { px(top) - menu.bottom() }, px(4.), "{menu:?}");
            VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
        }
    });
}

/// The tiles under "Last opened by me" and those under "Folders" are as close to their headings.
#[gpui::test]
fn in_the_new_look_both_groups_tiles_are_as_far_under_their_headings(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_both_groups_tiles_are_as_far_under_their_headings", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, view) = page(cx, "group-gaps");
    let dir = noshape_ui_test_support::test_dir("noshape-start-feel-group-gaps");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            (v.view, v.folders_open, v.recent_open, v.outside) = (ViewMode::Grid, true, true, vec![dir.join("Parts")]);
            v.docs[0].recent_rank = Some(0);
            v.refresh_body(cx);
        })
    });
    draw(cx, w);
    draw(cx, w);
    let mut gap = |heading: &str, tile: &str| bounds(cx, w, tile).top() - bounds(cx, w, heading).bottom();
    assert_eq!(gap("recent-caption", "recent-tile:0"), gap("folders-caption", "folder-tile:Parts"));
    if noshape_ui::floating() {
        assert_eq!(bounds(cx, w, "recent-chevron").center().x, bounds(cx, w, "folders-chevron").center().x, "the two arrows under each other");
        assert_eq!(bounds(cx, w, "recent-name").left(), bounds(cx, w, "folders-name").left(), "the two names under each other");
    }
}

/// The search's magnifier stands in its field, and the buttons beside the list stand on a card of their own, as in every
/// other window: a click on the magnifier types into the field.
#[gpui::test]
fn in_the_new_look_the_magnifier_is_in_the_field_and_details_on_a_card(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_magnifier_is_in_the_field_and_details_on_a_card", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, view) = page(cx, "search-sign");
    let (sign, field) = (bounds(cx, w, "search-sign"), bounds(cx, w, "search-field"));
    assert!(sign.left() > field.left() && sign.right() < field.center().x && sign.top() >= field.top() && sign.bottom() <= field.bottom(), "{sign:?} in {field:?}");
    click(cx, w, sign.center(), Modifiers::none());
    let search = view.read_with(cx, |v, _| v.search.clone());
    assert!(cx.update_window(w, |_, window, cx| gpui_kit::Focusable::focus_handle(search.read(cx), cx).is_focused(window)).unwrap());

    let t = noshape_ui::t();
    let (card, info) = (bounds(cx, w, "doc-strip"), bounds(cx, w, "doc-strip-details"));
    assert_eq!(card.right(), px(1100. - t.shell.side), "as far from the window's edge as the other cards");
    assert_eq!((info.left() - card.left(), card.right() - info.right()), (px(t.space.xs), px(t.space.xs)));
    assert_eq!(info.top() - card.top(), px(t.space.xs));
    cx.update(|cx| view.update(cx, |v, cx| {
        v.panel = Some(DocPanel::Details);
        v.refresh_body(cx);
    }));
    draw(cx, w);
    draw(cx, w);
    assert_eq!(bounds(cx, w, "doc-strip").right(), px(1100. - t.start.panel.width - t.shell.gap), "beside the open panel");
}

/// Every item of the Documents page, as a list and as tiles, and of its menus has one of the five sizes, at rest and under the pointer (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_the_documents_page_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_the_documents_page_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, view) = page(cx, "on-scale");
    // The app gives the library's menus our look at its start.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills());
    for (mode, what) in [(ViewMode::List, "list"), (ViewMode::Grid, "tiles")] {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.view = mode;
            v.refresh_body(cx);
        }));
        draw(cx, window);
        draw(cx, window);
        ruler.measure(cx, window, what);
        ruler.measure_hovered(cx, window, &format!("{what}, hovered"), draw);
        ruler.measure_menus(cx, window, draw);
    }
    // The panels read the document's file.
    let file = view.read_with(cx, |v, _| v.docs.iter().find(|d| d.name == "A").map(|d| d.path.clone()).unwrap());
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let _ = std::fs::remove_file(&file);
    noshape_store::Document::create(&file, &[("a", b"0")]).unwrap().set_name("A").unwrap();
    for panel in [DocPanel::Details, DocPanel::Versions, DocPanel::Properties, DocPanel::Notes] {
        cx.update(|cx| view.update(cx, |v, cx| {
            (v.view, v.panel, v.details_labels_open) = (ViewMode::List, Some(panel), true);
            v.refresh_body(cx);
        }));
        draw(cx, window);
        // In the Name column, right of the name: the open panel stands where `row_at` points.
        let row = bounds(cx, window, "doc-row:A");
        click(cx, window, point(row.left() + px(300.), row.center().y), Modifiers::none());
        assert_eq!(selected(cx, &view), ["A"], "{panel:?}");
        // The labels' search field is as wide as the picture over it.
        if panel == DocPanel::Details {
            ruler.list(Some(bounds(cx, window, "details-picture")));
            if noshape_ui::floating() {
                let middle = bounds(cx, window, "field-sign").center().x;
                for icon in ["details-labels-arrow", "label-create-icon"] {
                    assert_eq!(bounds(cx, window, icon).center().x, middle, "{icon} under the search field's icon");
                }
            }
        } else {
            ruler.list(None);
        }
        ruler.measure(cx, window, &format!("{panel:?}"));
        ruler.measure_hovered(cx, window, &format!("{panel:?}, hovered"), draw);
    }
    let _ = std::fs::remove_file(&file);
    ruler.assert_on_scale();
}

/// Every item of Preferences' pages has one of the five sizes, at rest and under the pointer (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_preferences_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_preferences_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    use crate::preferences_window::{Page, show};
    cx.update(gpui_kit::init);
    noshape_preferences_ui::preferences_hooks::register(noshape_preferences_ui::preferences_hooks::Hooks {
        part_studio_toolbar_tools: || vec![("extrude".into(), "Extrude".into(), "icons/extrude.svg".into())],
        sketch_prefs_rows: || vec![("line".into(), "Line", "icons/line.svg".into())],
        default_sketch_shortcut_names: || vec!["Line"],
        refresh_start_window: |_| {},
        apply_kit_theme: |_| {},
    });
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).is_a_page();
    for page in [Page::Profile, Page::Preferences] {
        cx.update(|cx| show(page, cx));
        let window = *cx.windows().first().expect("its window");
        // The whole page at once.
        VisualTestContext::from_window(window, cx).simulate_resize(size(px(1280.), px(9000.)));
        draw(cx, window);
        ruler.measure(cx, window, &format!("{page:?}"));
        ruler.measure_hovered(cx, window, &format!("{page:?}, hovered"), draw);
    }
    ruler.assert_on_scale();
}

/// New document's name is selected and has the keyboard, as its line shows; the name and the labels' search begin where a dropdown's value does.
#[gpui::test]
fn in_the_new_look_new_documents_name_shows_the_keyboard(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_new_documents_name_shows_the_keyboard", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, view) = page(cx, "new-document-name");
    cx.update_window(w, |_, window, cx| view.update(cx, |v, cx| v.new_document(window, cx))).unwrap();
    draw(cx, w);
    draw(cx, w);
    let fields = noshape_ui_test_support::ruler::fields(cx, w, noshape_ui::typed_sides());
    let line = noshape_ui::paint(noshape_ui::t().border.focus);
    for (id, lit) in [("prompt-name", true), ("prompt-labels", false)] {
        let at = bounds(cx, w, id);
        let field = fields.iter().find(|f| at.contains(&f.text.center())).unwrap_or_else(|| panic!("{id}: {fields:?}"));
        let side = f32::from(field.text.left() - at.left());
        assert!((side - 12.).abs() <= 0.6, "{id}'s text {side} px in");
        assert_eq!(field.line == line, lit, "{id}: {field:?}");
    }
    // As live: the name is selected, what is typed takes its place.
    let name = |cx: &mut TestAppContext| {
        cx.update_window(w, |_, window, cx| {
            let field = gpui_kit::component::WindowExt::focused_input(window, cx).expect("a field has the keyboard");
            field.as_input().unwrap().read(cx).value().to_string()
        })
        .unwrap()
    };
    assert!(name(cx).starts_with("Untitled"), "{}", name(cx));
    VisualTestContext::from_window(w, cx).simulate_input("Gear");
    assert_eq!(name(cx), "Gear");
}

/// New document: the list of labels lies over the lines under it.
#[gpui::test]
fn new_documents_labels_lie_over_the_dialog(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "new_documents_labels_lie_over_the_dialog", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, view) = page(cx, "new-document-labels");
    cx.update_window(w, |_, window, cx| {
        view.update(cx, |v, cx| {
            v.labels.labels = ["Jigs", "Lamps"].map(String::from).to_vec();
            v.new_document(window, cx)
        })
    })
    .unwrap();
    draw(cx, w);
    let field = bounds(cx, w, "prompt-labels");
    click(cx, w, field.center(), Modifiers::none());
    draw(cx, w);
    noshape_ui_test_support::assert_lies_over(&mut VisualTestContext::from_window(w, cx), "prompt-label-list", "Document location");
}
