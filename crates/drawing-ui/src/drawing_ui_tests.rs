//! UI tests of the Drawing editor on GPUI's test platform (docs/TESTS.md "UI keystroke tests"): the real editor in
//! a test window over a document made through the agent API, the GPU a no-op stand-in.

use crate::doc_model::DocModel;
use crate::drawing_view::{DrawingEditor, MenuEntry};
use crate::gpu::Gpu;
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Hsla, Modifiers, Pixels, Point, TestAppContext, WindowBounds, WindowOptions, px, size};
use noshape_ops::drawing_export::DrawingExportPrefs;
use noshape_ops::{Ctx, registry};
use noshape_scene::drawing_tools::view_edit::Reference;
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value
}

/// Agent API calls on a test drawing (its tab's name) before the editor opens.
type Setup = fn(&mut Ctx, &str);

thread_local! {
    /// The next test drawing gets the source's suggested views.
    static SUGGESTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The next test drawing gets a dimension on its first view's longest edge.
    static DIMENSIONED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The next test drawing's block has a Ø6 hole through it at (20, 10).
    static HOLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The next test drawing is on ANSI_A_MM.dwt (ANSI dimensions) instead of ISO A3.
    static ANSI: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The next test drawing is ui-parity's start of this name (tests/ui-parity/starts.json) instead.
    static START: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    /// The next test drawing is given more through the agent API (its tab's name) before the editor opens.
    static SETUP: std::cell::Cell<Option<Setup>> = const { std::cell::Cell::new(None) };
    /// The next test drawing's pictures are drawn ([`Gpu::headless_rendering`]; under the GPU lock).
    static RENDERING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A drawing of a block (Drawing 1) in a test window.
fn drawing(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<DrawingEditor>) {
    cx.update(gpui_kit::init);
    crate::drawing_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-drawing-ui-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("drawing.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    // A fresh compute: T1's tests share one process, and an identical fixture would reuse an earlier test's sources
    // and views.
    noshape_ops::drawing::drop_cached_views();
    if let Some(name) = START.take() {
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity/starts.json")).unwrap()).unwrap();
        noshape_ops::ui_parity::build_start(&mut Ctx::new(), &path, &starts[name]).unwrap();
        if let Some(f) = SETUP.take() {
            let mut ctx = Ctx::new();
            call(&mut ctx, "document_open", json!({ "path": path.to_str().unwrap() }));
            f(&mut ctx, "Part 1 Drawing 1");
        }
    } else {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }));
        let region = d["regions"][0]["id"].clone();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "10 mm" } }));
        if HOLED.get() {
            let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
            let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "circle", "points": [[20, 10], [23, 10]] }));
            let region = d["regions"][0]["id"].clone();
            call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "endBound": "BLIND", "symmetric": true, "depth": "40 mm", "operationType": "REMOVE" } }));
        }
        let template = if ANSI.replace(false) { "ANSI_A_MM.dwt" } else { "ISO A3" };
        let d = call(&mut ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": template, "suggested_views": SUGGESTED.get() }));
        if let Some(f) = SETUP.take() {
            f(&mut ctx, d["drawing"].as_str().unwrap_or_default());
        }
        if DIMENSIONED.get() {
            let tab = d["drawing"].clone();
            let g = call(&mut ctx, "drawing_get", json!({ "drawing": tab }));
            let num = |v: &Value| v.as_f64().unwrap();
            let len = |e: &Value| (num(&e["b"][0]) - num(&e["a"][0])).hypot(num(&e["b"][1]) - num(&e["a"][1]));
            let edges = g["views"][0]["edges"].as_array().unwrap();
            let long = edges.iter().filter(|e| e["type"] == "line").max_by(|a, b| len(a).total_cmp(&len(b))).unwrap_or_else(|| panic!("no line on the first view: {}", g["views"]));
            let mid = [(num(&long["a"][0]) + num(&long["b"][0])) / 2.0, (num(&long["a"][1]) + num(&long["b"][1])) / 2.0];
            call(&mut ctx, "drawing_dimension", json!({ "drawing": tab, "picks": [mid], "place": [mid[0], mid[1] + 20.0] }));
        }
    }
    open_drawing(cx, &path)
}

/// The first drawing of the document at `path` in a test window.
fn open_drawing(cx: &mut TestAppContext, path: &std::path::Path) -> (AnyWindowHandle, Entity<DrawingEditor>) {
    open_drawing_named(cx, path, "")
}

/// The first drawing whose name starts with `name`.
fn open_drawing_named(cx: &mut TestAppContext, path: &std::path::Path, name: &str) -> (AnyWindowHandle, Entity<DrawingEditor>) {
    let session = crate::session::Session::open(path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::Drawing(_)) && t.name.starts_with(name)).unwrap().id;
    let gpu = if RENDERING.take() { Gpu::headless_rendering() } else { Gpu::headless() }.unwrap();
    let (window, editor) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(1200.)) };
        let mut editor = None;
        // The app's window layers: dialogs and the lists opened from them.
        let (w, _) = crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let e = cx.new(|cx| DrawingEditor::new(doc, tab, gpu, window, cx));
            editor = Some(e.clone());
            e
        })
        .unwrap();
        (w, editor.unwrap())
    });
    draw(cx, window);
    (window, editor)
}

fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.run_until_parked();
}

/// A click at the element painted with debug selector `id`.
fn press(cx: &mut TestAppContext, window: AnyWindowHandle, id: &str) {
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds(Box::leak(id.to_string().into_boxed_str())).unwrap_or_else(|| panic!("no {id}"));
    vcx.simulate_click(b.center(), Modifiers::default());
    draw(cx, window);
}

/// A list's option as the user picks it: open the list, click the option.
fn pick(cx: &mut TestAppContext, window: AnyWindowHandle, id: &str, label: &str) {
    press(cx, window, id);
    press(cx, window, &format!("menu:{label}"));
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "{label} picked in {id}");
}

/// Live (the client's saveSettings / getExportDrawingOptions, user setting exportDrawingOptions): Export Drawing opens
/// on the last export's format with that format's choices; Cancel keeps nothing.
#[gpui::test]
fn export_drawing_opens_with_the_last_exports_choices(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "export-remember");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    // One run's test binaries share the settings directory (tools/tiers): the remembered options go with the test,
    // or later exports through the agent API would take them.
    struct Forget(std::path::PathBuf);
    impl Drop for Forget {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let _forget = Forget(noshape_scene::config_dir().join("export_drawing.json"));
    let _ = std::fs::remove_file(noshape_scene::config_dir().join("export_drawing.json"));
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_export_dialog(w, cx))).unwrap();
        draw(cx, window);
    };
    open(cx);
    pick(cx, window, "ex-format", "DWG");
    pick(cx, window, "ex-sheets", "Current sheet");
    pick(cx, window, "ex-text", "Explode all into polylines");
    pick(cx, window, "ex-options", "Store file in a new tab");
    press(cx, window, "modal-ok");
    let saved = DrawingExportPrefs::load().expect("saved on Export");
    assert_eq!((saved.format.as_str(), saved.options, saved.dwg.sheets, saved.dwg.text), ("DWG", 2, 1, 2), "{saved:?}");

    open(cx);
    pick(cx, window, "ex-format", "PDF");
    press(cx, window, "modal-cancel");
    assert_eq!(DrawingExportPrefs::load().as_ref(), Some(&saved), "Cancel saves nothing");

    // Reopened on DWG with its choices: exporting again keeps the same ones.
    open(cx);
    press(cx, window, "modal-ok");
    assert_eq!(DrawingExportPrefs::load().as_ref(), Some(&saved));
}

/// A press beside a dialog closes the list that is open in it; the dialog stays, also at the next press there.
#[gpui::test]
fn a_press_beside_a_dialog_closes_only_its_open_list(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "press-beside-list");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_export_dialog(w, cx))).unwrap();
    draw(cx, window);
    press(cx, window, "ex-format");
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "the list of formats is open");
    let dialog = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dialog-0").expect("the dialog");
    let beside = gpui_kit::point(dialog.left() - px(40.), dialog.center().y);
    for _ in 0..2 {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(beside, gpui_kit::Modifiers::default());
        draw(cx, window);
        assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "the list is closed");
        assert!(cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::has_active_dialog(w, cx)).unwrap(), "the dialog is open");
    }
}

/// qa DRW-EXPORT-HIDE-INSPECTION-SIZE (live drawing/1358-dk-export-default): Export Drawing's labels 75 px apart, and
/// "Hide inspection items" Chrome's 13 px box at the fields' left edge, 19 px under the Options select.
#[gpui::test]
fn export_drawing_rows_as_live(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "export_drawing_rows_as_live", crate::theme::set_dark) {
        return;
    }
    let (window, editor) = drawing(cx, "export-rows");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_export_dialog(w, cx))).unwrap();
    draw(cx, window);
    // PDF's rows (the dialog opens on the last export's format, which another test of this binary may have set).
    pick(cx, window, "ex-format", "PDF");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut at = |id: &'static str| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
    let (version, overridden, options, hide) = (at("ex-version"), at("ex-overridden"), at("ex-options"), at("ex-hide-insp"));
    assert_eq!(overridden.top() - version.top(), px(75.), "75 px from one select to the next");
    let box_top = hide.top() + (hide.size.height - px(13.)) / 2.;
    assert!((box_top - options.bottom() - px(19.)).abs() < px(1.), "the box 19 px under Options: {options:?} {hide:?}");
    assert_eq!(hide.left(), options.left(), "at the fields' left edge");
}

/// Export Drawing's settings are switches at the end of their rows, as in every other dialog, and the rows end with the fields.
#[gpui::test]
fn in_the_new_look_export_drawing_has_switches(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_export_drawing_has_switches", crate::theme::set_dark).is_some() || !noshape_ui::switches() {
        return;
    }
    let (window, editor) = drawing(cx, "export-switches");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_export_dialog(w, cx))).unwrap();
    draw(cx, window);
    pick(cx, window, "ex-format", "DWG");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for row in ["ex-splines", "ex-z", "ex-hide-insp", "ex-offsheet"] {
        let [row_at, field] = [row, "ex-options"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
        assert_eq!((row_at.left(), row_at.right()), (field.left(), field.right()), "{row}");
        noshape_ui_test_support::assert_switch_ends_its_row(&mut vcx, row, |vcx| {
            vcx.update(|w, cx| w.draw(cx).clear(cx));
            vcx.run_until_parked();
        });
    }
}

/// Lead 11-06, the display cache: a drawing's sheet comes back from the cache as it was built; while it stands in
/// (the sources regenerating) the sheet shows it, a tool asked for waits with the message at once, and the complete
/// real sheet replaces it and starts the tool.
#[gpui::test]
fn a_cached_sheet_stands_in_until_the_real_one_is_complete(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "display-cache");
    // The source's regeneration and the views' geometry run on background threads.
    for _ in 0..1500 {
        if cx.update(|cx| editor.read(cx).real_sheet_in()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let real = cx.update(|cx| editor.read(cx).built.clone()).expect("the sheet built");
    assert!(cx.update(|cx| editor.read(cx).real_sheet_in()) && real.placements.len() >= 3, "the suggested views computed");
    let dir = noshape_ui_test_support::test_dir("noshape-drawing-cache-ui");
    let _ = std::fs::remove_dir_all(&dir);
    let shelf = crate::display_cache::Shelf::dir(&dir);
    crate::drawing_open::store_sheet(&shelf, "k", &real).unwrap();
    let cached = crate::drawing_open::load_sheet(&shelf, "k").expect("the cached sheet");
    let _ = std::fs::remove_dir_all(&dir);
    let lines = |b: &noshape_model::drawing::build::BuiltSheet| b.geometry.lines.iter().map(|l| (l.points.clone(), l.pick)).collect::<Vec<_>>();
    assert_eq!(lines(&cached), lines(&real), "cached as it was");
    // Reopened, the sources not in yet: the cached sheet is shown, view-only.
    let empty = noshape_model::drawing::build::BuiltSheet { geometry: Default::default(), ..cached.clone() };
    let sheet = cx.update(|cx| editor.read(cx).sheet);
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.stand_in(sheet, cached);
        let shown = e.sheet_to_show(sheet, empty, false, cx);
        assert_eq!(lines(&shown), lines(&real), "the cached sheet stands in");
        assert!(e.cached_view() && e.render_regenerating().is_some(), "view-only, Regenerating… shown");
        e.set_tool(noshape_scene::drawing_tools::Tool::Centermark, cx);
        assert!(matches!(e.tool, noshape_scene::drawing_tools::Tool::Select), "no tool on the cached sheet");
        assert_eq!(e.toast.as_ref().map(|t| t.to_string()).as_deref(), Some(crate::display_cache::WAITING));
    }));
    // The real sheet is complete: it replaces the cached one and the tool starts.
    cx.update(|cx| editor.update(cx, |e, cx| {
        let shown = e.sheet_to_show(sheet, (*real).clone(), true, cx);
        assert_eq!(lines(&shown), lines(&real));
        assert!(!e.cached_view(), "the sheet's own again");
    }));
    draw(cx, window);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, noshape_scene::drawing_tools::Tool::Centermark)), "the tool started once the real sheet was in");
}


/// Live2 (drw-view-copy-paste-keys, drw-datum-copy-paste): a paste puts the copied items' drawn box with its lower-left
/// corner at the point (a view's frame: its geometry and a 2 mm margin), not their centre.
#[gpui::test]
fn a_paste_puts_the_copied_box_lower_left_at_the_point(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "paste-corner");
    let settle = |cx: &mut TestAppContext| {
        for _ in 0..1500 {
            if cx.update(|cx| editor.read(cx).real_sheet_in()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            draw(cx, window);
        }
    };
    settle(cx);
    let before: Vec<_> = cx.update(|cx| editor.read(cx).current_sheet().views.iter().map(|v| v.id).collect());
    let front = before[0];
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![Sel::View(front)];
        e.copy_views(None, cx);
        e.cursor = [230.0, 40.0];
        e.paste_views(cx);
    }));
    let pasted = cx.update(|cx| editor.read(cx).current_sheet().views.iter().map(|v| v.id).find(|v| !before.contains(v))).expect("a view pasted");
    let mut corner = None;
    for _ in 0..1500 {
        corner = cx.update(|cx| editor.read(cx).copy_corner(&[pasted], &[], &[]));
        if corner.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let corner = corner.expect("the pasted view drawn");
    assert!((corner[0] - 230.0).abs() < 0.5 && (corner[1] - 40.0).abs() < 0.5, "the frame's lower-left at the point: {corner:?}");
}

/// Lead 11-12 (drawing speed): a zoom's lines (pen widths are in pixels) are remade off the UI thread, the frame
/// drawing the old ones meanwhile (the parts drawing's 14-27 ms per wheel step on the UI thread).
#[gpui::test]
fn a_zoom_remakes_the_lines_off_the_ui_thread(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "zoom-lines");
    for _ in 0..1500 {
        if cx.update(|cx| editor.read(cx).real_sheet_in()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let (before, _) = cx.update(|cx| editor.read(cx).lines_state());
    assert!(before > 0.0, "the sheet's lines made");
    cx.update(|cx| editor.update(cx, |e, cx| e.zoom_by(1.5, [600.0, 600.0], cx)));
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    let (drawn, remaking) = cx.update(|cx| editor.read(cx).lines_state());
    assert!(remaking && drawn == before, "the frame drew the old lines, the new ones being made");
    cx.run_until_parked();
    let zoom = cx.update(|cx| editor.read(cx).zoom);
    let (after, remaking) = cx.update(|cx| editor.read(cx).lines_state());
    assert!(!remaking && after == zoom && zoom > before * 1.4, "the lines made for the new zoom: {before} -> {after} ({zoom})");
}

/// Live2 box-select-rule (11-16) on a block's view: left to right a box takes the view only with a whole edge of it
/// inside (part of its bottom edge or a box past its corner: nothing), right to left when it meets the view's frame
/// (~7 px out); a box adds to what was selected (F3).
#[gpui::test]
fn a_box_takes_a_view_by_a_whole_edge_or_by_crossing_its_frame(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "box-views");
    real_sheet(cx, window, &editor);
    let (pls, zoom) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.built.as_ref().map(|b| b.placements.clone()).unwrap_or_default(), e.zoom)
    });
    let (pl, other) = (pls[0], pls[1]);
    let px = |n: f64| n / zoom;
    let w = pl.max[0] - pl.min[0];
    // (a) the middle third of the bottom edge, (b) the whole right edge, (d) past the corner, 4 to 20 px off.
    let part_of_bottom = ([pl.min[0] + w / 3.0, pl.min[1] - px(8.0)], [pl.max[0] - w / 3.0, pl.min[1] + px(3.0)]);
    let right_edge = ([pl.max[0] - px(3.0), pl.min[1] - px(5.0)], [pl.max[0] + px(10.0), pl.max[1] + px(5.0)]);
    let past_corner = ([pl.max[0] + px(4.0), pl.max[1] + px(4.0)], [pl.max[0] + px(20.0), pl.max[1] + px(20.0)]);
    for (name, (lo, hi), window_takes, crossing_takes) in [("part of the bottom edge", part_of_bottom, false, true), ("the whole right edge", right_edge, true, true), ("past the corner", past_corner, false, true)] {
        for (from, to, want) in [([lo[0], lo[1]], [hi[0], hi[1]], window_takes), ([hi[0], hi[1]], [lo[0], lo[1]], crossing_takes)] {
            let taken = cx.update(|cx| editor.update(cx, |e, cx| {
                e.selection = vec![Sel::View(other.id)];
                e.select_in_box(from, to, true, cx);
                (e.selection.contains(&Sel::View(pl.id)), e.selection.contains(&Sel::View(other.id)))
            }));
            assert_eq!(taken, (want, true), "{name}, {}: the view taken {want}, the other still selected", if from[0] < to[0] { "left to right" } else { "right to left" });
        }
    }
}

/// Live fc-1121's shots, drawing-feel-1118 F and hm1224-drw-box s32: while a box select is dragged nothing it would pick
/// is lit (a crossing box past a view's corner); the release selects it.
#[gpui::test]
fn a_dragged_box_lights_nothing_before_the_release(cx: &mut TestAppContext) {
    use crate::drawing_view::Drag;
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "box-preview");
    real_sheet(cx, window, &editor);
    let (pl, zoom) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.built.as_ref().map(|b| b.placements[0]).expect("a view"), e.zoom)
    });
    let at = |cx: &mut TestAppContext, d: f64| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let l = e.sheet_to_local([pl.max[0] + d / zoom, pl.max[1] + d / zoom]);
            e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
        })
    };
    let (from, to) = (at(cx, 30.0), at(cx, 4.0));
    let buttons = Some(MouseButton::Left);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.on_mouse_move(&MouseMoveEvent { position: from, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
        assert!(e.hover.is_none(), "the box starts on the empty sheet");
        e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: from, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
        for k in 1..=4 {
            let position = from + (to - from) * (k as f32 / 4.0);
            e.on_mouse_move(&MouseMoveEvent { position, pressed_button: buttons, modifiers: Modifiers::default() }, w, cx);
        }
        assert!(matches!(e.drag, Drag::SelectBox { .. }), "a box");
        assert!(e.selection.is_empty(), "nothing selected yet");
        assert!(!e.view_frames().iter().any(|f| f.0 == pl.id), "the view it crosses has no frame yet");
        e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
        assert_eq!(e.selection, vec![Sel::View(pl.id)]);
    }))
    .unwrap();
}

/// Live2 box-select-rule (11-16): left to right a box takes a dimension holding its whole text, an arrowhead or an
/// attachment point, not an extension line's foot alone; right to left it takes it when it touches it.
#[gpui::test]
fn a_box_takes_a_dimension_by_its_text_an_arrowhead_or_an_attachment_point(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "box-dimension");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    let grow = |pts: &[[f64; 2]], m: f64| {
        let lo = pts.iter().fold([f64::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
        let hi = pts.iter().fold([f64::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
        ([lo[0] - m, lo[1] - m], [hi[0] + m, hi[1] + m])
    };
    let (text, arrow, attach, foot) = cx.update(|cx| {
        let e = editor.read(cx);
        let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(id)));
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("the dimension's text");
        let text = grow(&noshape_model::drawing::font::text_box(t), 0.5);
        let fills = b.geometry.annotation_fills.iter().find(|(a, _)| *a == id).map(|(_, r)| r.clone()).expect("its arrowheads");
        let arrow = grow(&b.geometry.fills[fills.start].points, 0.3);
        let a = e.pk().resolved_annotation(id).expect("resolved");
        let p = e.pk().attach_points(&a)[0].1;
        let attach = grow(&[p], 0.5);
        // The extension line from that attachment point: a stretch of it from 5 % to 45 % of its length.
        let ext = b.geometry.lines.iter().filter(|l| picks.contains(&l.pick) && l.points.len() == 2).min_by(|l, m| {
            let d = |l: &&noshape_model::drawing::sheet::Polyline2| (l.points[0][0] - p[0]).hypot(l.points[0][1] - p[1]).min((l.points[1][0] - p[0]).hypot(l.points[1][1] - p[1]));
            d(l).total_cmp(&d(m))
        }).expect("an extension line");
        let (near, far) = if (ext.points[0][0] - p[0]).hypot(ext.points[0][1] - p[1]) < (ext.points[1][0] - p[0]).hypot(ext.points[1][1] - p[1]) { (ext.points[0], ext.points[1]) } else { (ext.points[1], ext.points[0]) };
        let at = |t: f64| [near[0] + (far[0] - near[0]) * t, near[1] + (far[1] - near[1]) * t];
        let foot = grow(&[at(0.05), at(0.45)], 0.5);
        (text, arrow, attach, foot)
    });
    for (name, (lo, hi), window_takes) in [("its whole text", text, true), ("an arrowhead", arrow, true), ("an attachment point", attach, true), ("an extension line's foot", foot, false)] {
        for (from, to, want) in [([lo[0], lo[1]], [hi[0], hi[1]], window_takes), ([hi[0], hi[1]], [lo[0], lo[1]], true)] {
            let taken = cx.update(|cx| editor.update(cx, |e, cx| {
                e.selection.clear();
                e.select_in_box(from, to, true, cx);
                e.selection.contains(&Sel::Annotation(id))
            }));
            assert_eq!(taken, want, "{name}, {}", if from[0] < to[0] { "left to right" } else { "right to left" });
        }
    }
}

/// Waits for the drawing's real sheet (the cached stand-in replaced).
fn real_sheet(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>) {
    for _ in 0..1500 {
        if cx.update(|cx| editor.read(cx).real_sheet_in()) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
}

/// Waits until every view's source is in, the views a changed configuration moves are at their places, and the sheet
/// shows it.
fn geometry_in(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>) {
    let mut quiet = 0;
    for _ in 0..1500 {
        let done = cx.update(|cx| {
            let e = editor.read(cx);
            let s = e.current_sheet();
            let has = |v: &noshape_model::drawing::DrawingView| noshape_model::drawing::views::view_source(s, v.id).is_none_or(|(k, _)| e.sources.contains_key(&k));
            e.real_sheet_in() && e.regenerating.is_empty() && e.held.is_empty() && s.views.iter().all(|v| has(v) && e.placement(v.id).is_some())
        });
        quiet = if done { quiet + 1 } else { 0 };
        if quiet == 5 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    panic!("the sheet's geometry isn't in");
}

/// Live2 feel/drawing.json D3: a view's vertex snaps within 7 px on screen, not from 9, at any zoom (ours 8).
#[gpui::test]
fn a_views_vertex_snaps_within_8_px_on_screen(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "snap-reach");
    real_sheet(cx, window, &editor);
    for zoom_by in [1.0, 2.5] {
        let (corner, out, zoom) = cx.update(|cx| editor.update(cx, |e, cx| {
            e.zoom_by(zoom_by, [600.0, 600.0], cx);
            // A view's lower-left vertex, and the way out of the view from it.
            let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
            let g = e.geoms.get(&pl.id).cloned().expect("geometry");
            let corner = g.snaps.iter().map(|s| pl.to_sheet(s.p)).min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex");
            (corner, [-std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2], e.zoom)
        }));
        let at = |px: f64| [corner[0] + out[0] * px / zoom, corner[1] + out[1] * px / zoom];
        let snapped = |cx: &mut TestAppContext, px: f64| cx.update(|cx| editor.read(cx).snap_at(at(px)).is_some());
        assert!(snapped(cx, 7.0), "7 px off: snaps (zoom {zoom})");
        assert!(!snapped(cx, 9.0), "9 px off: free (zoom {zoom})");
    }
}

/// Live2 (drw-dimension-tolerance-symmetrical; REQUESTS 11-14 00:43): Enter in the dimension palette makes the edit
/// and leaves the palette open; a click on the empty sheet closes it, the edit kept; Esc (`cancel`) closes it too.
#[gpui::test]
fn the_dimension_palette_stays_open_on_enter_and_closes_on_a_click_away(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-open");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_input("R");
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    let (open, prefix) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.palette.is_some(), e.current_sheet().annotations.iter().find(|a| a.id == id).map(|a| a.format.prefix.clone()))
    });
    assert!(open, "Enter leaves the palette open");
    // Live2 dim-palette-halo: its left edge just right of the dimension's text, its main row (42 px down) starting at
    // the text's centre line.
    let (at, x_px, y_px) = cx.update(|cx| {
        let e = editor.read(cx);
        let (b, picks, s) = (e.built.clone().unwrap(), e.picks_of(crate::drawing_view::Sel::Annotation(id)), e.size_px());
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("the dimension's text").clone();
        (e.palette_at(id), ((t.pos[0] - e.center[0]) * e.zoom + s[0] / 2.0) as f32, ((e.center[1] - t.pos[1]) * e.zoom + s[1] / 2.0) as f32)
    });
    assert!(at[0] > x_px, "right of the text: {at:?} vs x {x_px}");
    assert!((at[1] + 42. - y_px).abs() < 12., "main row at the text: top {} vs text y {y_px}", at[1]);
    assert_eq!(prefix.as_deref(), Some("R"), "Enter made the edit");
    let empty = empty_sheet_point(cx, window, &editor);
    click_sheet(cx, window, &editor, empty);
    let (open, prefix) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.palette.is_some(), e.current_sheet().annotations.iter().find(|a| a.id == id).map(|a| a.format.prefix.clone()))
    });
    assert!(!open, "a click on the empty sheet closes it");
    assert_eq!(prefix.as_deref(), Some("R"), "the edit made with Enter stays");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    draw(cx, window);
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).palette.is_none()), "Esc closes it");
}

/// Replace…'s chooser left without a pick (its ✕, Escape on the sheet, another tool): the source picked next is Insert
/// view's, and no view of the sheet is replaced.
#[gpui::test]
fn a_replace_left_without_a_pick_replaces_nothing_later(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "replace-left");
    real_sheet(cx, window, &editor);
    let base = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing_sheet().views.iter().find_map(|v| match &v.kind {
        ViewKind::Base { source, part, .. } => Some((*source, part.clone())),
        _ => None,
    }))
    .expect("a base view");
    let (source, part) = base(cx);
    for how in ["close", "escape", "tool"] {
        cx.update(|cx| editor.update(cx, |e, cx| {
            e.set_tool(Tool::Select, cx);
            e.open_replace_chooser(Reference { tab: source, part: part.clone(), version: None }, false, false, cx);
        }));
        draw(cx, window);
        match how {
            "close" => press(cx, window, "dr-chooser-close"),
            "escape" => cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx))),
            _ => cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx))),
        }
        draw(cx, window);
        let before = cx.update(|cx| editor.read(cx).drawing_sheet().views.clone());
        cx.update(|cx| editor.update(cx, |e, cx| {
            assert!(e.insert.chooser.is_none(), "{how}: closed");
            e.set_tool(Tool::Select, cx);
            e.open_insert_panel(cx);
            e.open_insert_chooser(cx);
            e.choose_source(source, None, cx);
        }));
        let (tool, after) = cx.update(|cx| (editor.read(cx).tool.clone(), editor.read(cx).drawing_sheet().views.clone()));
        assert!(matches!(tool, Tool::InsertView { .. }), "{how}: Insert view goes on: {tool:?}");
        assert!(before == after, "{how}: the views stay");
    }
}

/// An older drawing's dimensions stay on their parts when an instance before them goes, in a view that shows the
/// assembly as it is and in one made before its last change.
#[gpui::test]
fn an_older_drawings_dimensions_keep_to_their_parts(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::drawing_hooks::register_for_tests();
    for (assembly, want) in [("Assembly 1", vec!["30", "50", "70", "20"]), ("Nested", vec!["30", "50", "70", "40", "80"])] {
        let path = std::env::temp_dir().join(format!("noshape-drawing-ui-older-{assembly}-{}.noshape", std::process::id()));
        std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ops/tests/fixtures/assembly-drawings-v0.4.128.noshape"), &path).unwrap();
        let (window, editor) = open_drawing_named(cx, &path, &format!("{assembly} Drawing"));
        let lengths = |cx: &mut TestAppContext| {
            geometry_in(cx, window, &editor);
            cx.update(|cx| {
                let e = editor.read(cx);
                let b = e.built.clone().expect("built");
                let text = |id| {
                    let picks = e.picks_of(noshape_scene::drawing_tools::Sel::Annotation(id));
                    b.geometry.texts.iter().filter(|t| picks.contains(&t.pick)).map(|t| t.text.as_str()).collect::<String>()
                };
                let of = |a: &noshape_model::drawing::Annotation| format!("{}{}", text(a.id), if b.dangling.contains(&a.id) { "!" } else { "" });
                e.current_sheet().annotations.iter().filter(|a| a.kind.is_dimension()).map(of).filter(|t| !t.contains('Ø')).collect::<Vec<_>>()
            })
        };
        assert_eq!(lengths(cx), want, "{assembly} as opened");
        assert!(cx.update(|cx| editor.update(cx, |e, _| noshape_model::drawing::occurrences::numbered_views(&mut e.drawing).is_empty())), "{assembly}: its parts have their own ids");
        cx.update(|cx| {
            let doc = editor.read(cx).doc.clone();
            doc.update(cx, |d, cx| {
                let tab = d.session.doc.tabs.iter().find(|t| t.name == assembly).unwrap().id;
                d.edit_tab(tab, "Delete", cx, |c| {
                    let noshape_model::TabContent::Assembly(a) = c else { panic!("an assembly") };
                    a.instances.remove(0);
                })
            });
            editor.update(cx, |e, cx| e.update_drawing(cx));
        });
        assert_eq!(lengths(cx), want, "{assembly} with its Pin deleted");
    }
}

/// A view of another tab placed on an out-of-date drawing updates it (H:updating_a_drawing). One whose tab is replaced shows
/// the new tab as it is now, also in the drawing opened again; the older views wait for Update.
#[gpui::test]
fn a_view_replaced_while_out_of_date_stays_as_it_was_replaced(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::{SourceKey, front_extent};
    use noshape_scene::drawing_tools::{Tool, view_edit::Reference};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, _| {
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": "Assembly 2" }));
        for tab in ["Assembly 1", "Assembly 2"] {
            call(ctx, "assembly_insert", json!({ "tab": tab, "source": "Part Studio 1" }));
        }
    }));
    let (window, editor) = drawing(cx, "placed-out-of-date");
    real_sheet(cx, window, &editor);
    let [studio, first, second] = ["Part Studio 1", "Assembly 1", "Assembly 2"].map(|name| cx.update(|cx| editor.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| t.name == name).unwrap().id));
    // The heights the drawing's views of a studio and an assembly show (mm), and whether it is out of date.
    let shown = |cx: &mut TestAppContext, editor: &Entity<DrawingEditor>, assembly| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let height = |tab| front_extent(&e.sources, &SourceKey::studio(tab), None).map(|s| s[1].round());
            (height(studio), height(assembly), e.out_of_date)
        })
    };
    let settle = |cx: &mut TestAppContext, window, editor: &Entity<DrawingEditor>| {
        for _ in 0..1500 {
            draw(cx, window);
            if cx.update(|cx| editor.read(cx).regenerating.is_empty()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
        }
    };
    let choose = |cx: &mut TestAppContext| {
        cx.update(|cx| editor.update(cx, |e, cx| {
            e.open_insert_chooser(cx);
            e.choose_source(first, None, cx);
        }));
        settle(cx, window, &editor);
    };
    let deepen = |cx: &mut TestAppContext, depth: &str| {
        cx.update(|cx| {
            let doc = editor.read(cx).doc.clone();
            doc.update(cx, |d, cx| {
                d.edit_tab(studio, "Edit : Extrude 1", cx, |c| {
                    let noshape_model::TabContent::PartStudio(ps) = c else { unreachable!() };
                    let depth = noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(depth));
                    ps.features.last_mut().unwrap().params.0.insert("depth".into(), depth);
                });
            });
        });
        settle(cx, window, &editor);
    };
    let placed = |cx: &mut TestAppContext, editor: &Entity<DrawingEditor>, tab| cx.update(|cx| noshape_model::drawing::views::referenced_sources(&editor.read(cx).drawing).iter().any(|k| k.tab == tab));
    choose(cx);
    assert_eq!(shown(cx, &editor, first), (Some(10.0), Some(10.0), false));
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    deepen(cx, "30 mm");
    choose(cx);
    assert_eq!(shown(cx, &editor, first), (Some(10.0), Some(30.0), true), "the assembly as it is now");
    click_sheet(cx, window, &editor, [330.0, 60.0]);
    settle(cx, window, &editor);
    assert!(placed(cx, &editor, first), "a view of the assembly");
    assert_eq!(shown(cx, &editor, first), (Some(30.0), Some(30.0), false), "Insert view updates the drawing");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    deepen(cx, "50 mm");
    assert_eq!(shown(cx, &editor, first), (Some(30.0), Some(30.0), true));
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.open_replace_chooser(Reference { tab: first, part: None, version: None }, false, true, cx);
        e.choose_source(second, None, cx);
    }));
    settle(cx, window, &editor);
    assert!(placed(cx, &editor, second) && !placed(cx, &editor, first), "a view of the other assembly");
    assert_eq!(shown(cx, &editor, second), (Some(30.0), Some(50.0), true));
    let reopen = |cx: &mut TestAppContext| {
        noshape_ops::drawing::drop_cached_views();
        let path = cx.update(|cx| editor.read(cx).doc.read(cx).session.path.clone());
        let (window, again) = open_drawing(cx, &path);
        settle(cx, window, &again);
        again
    };
    let again = reopen(cx);
    assert!(placed(cx, &again, second));
    assert_eq!(shown(cx, &again, second), (Some(30.0), Some(50.0), true), "opened again");
    cx.update(|cx| editor.update(cx, |e, cx| e.update_drawing(cx)));
    settle(cx, window, &editor);
    assert_eq!(shown(cx, &editor, second), (Some(50.0), Some(50.0), false), "updated");
    let again = reopen(cx);
    assert_eq!(shown(cx, &again, second), (Some(50.0), Some(50.0), false), "opened again after Update");
    cx.update(|cx| {
        let doc = editor.read(cx).doc.clone();
        doc.update(cx, |d, cx| d.undo(cx));
    });
    settle(cx, window, &editor);
    assert_eq!(shown(cx, &editor, second), (Some(30.0), Some(50.0), true), "Update undone");
}

/// Live hm1231-drw-ood-othercfg2: Change configuration… on an out-of-date drawing shows the other configuration as the
/// drawing was last updated (15 mm, not 35), also after Undo, Redo and in the drawing opened again; Update makes it new.
#[gpui::test]
fn a_configuration_changed_while_out_of_date_is_as_of_the_last_update(cx: &mut TestAppContext) {
    use noshape_model::drawing::{ViewId, ViewKind, views};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, _| {
        let studio = "Part Studio 1";
        call(ctx, "config_add_input", json!({ "tab": studio, "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": studio, "input": "Size", "name": "Large" }));
        call(ctx, "config_configure", json!({ "tab": studio, "feature": "Extrude 1", "param": "depth", "input": "Size" }));
        for (size, depth) in [("Default", "10 mm"), ("Large", "15 mm")] {
            call(ctx, "config_set_value", json!({ "tab": studio, "feature": "Extrude 1", "param": "depth", "configuration": size, "value": depth }));
        }
    }));
    let (window, editor) = drawing(cx, "config-out-of-date");
    real_sheet(cx, window, &editor);
    let (base, lone) = cx.update(|cx| editor.update(cx, |e, cx| {
        let s = e.current_sheet();
        let base = s.views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).expect("a base view").clone();
        let lone = ViewId(s.views.iter().map(|v| v.id.0).max().unwrap_or(0) + 1);
        let id = base.id;
        e.edit_sheet("Insert view", cx, |s| s.views.push(noshape_model::drawing::DrawingView { id: lone, ..base }));
        e.update_drawing(cx);
        (id, lone)
    }));
    geometry_in(cx, window, &editor);
    // The part's height in the source of each view, and whether the drawing is out of date.
    let shown = |cx: &mut TestAppContext, editor: &Entity<DrawingEditor>| cx.update(|cx| {
        let e = editor.read(cx);
        let height = |v| views::view_source(e.current_sheet(), v).and_then(|(k, _)| views::front_extent(&e.sources, &k, None)).map(|s| s[1].round());
        ([height(lone), height(base)], e.out_of_date)
    });
    let of = |lone: f64, base: f64| [Some(lone), Some(base)];
    assert_eq!(shown(cx, &editor), (of(10.0, 10.0), false));
    let doc = cx.update(|cx| editor.read(cx).doc.clone());
    cx.update(|cx| {
        let studio = doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").expect("the studio").id;
        doc.update(cx, |d, cx| d.edit_tab(studio, "Edit : Extrude 1", cx, |c| {
            let noshape_model::TabContent::PartStudio(ps) = c else { unreachable!() };
            for (v, depth) in ps.configuration.configured[0].values.values_mut().zip(["30 mm", "35 mm"]) {
                *v = noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(depth));
            }
        }));
    });
    geometry_in(cx, window, &editor);
    assert_eq!(shown(cx, &editor), (of(10.0, 10.0), true));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_change_config(lone, w, cx))).unwrap();
    draw(cx, window);
    pick(cx, window, "change-config-dd-0", "Large");
    press(cx, window, "change-config-ok");
    geometry_in(cx, window, &editor);
    assert_eq!(shown(cx, &editor), (of(15.0, 10.0), true), "Large as at the last Update");
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    geometry_in(cx, window, &editor);
    assert_eq!(shown(cx, &editor), (of(10.0, 10.0), true), "one Undo");
    cx.update(|cx| doc.update(cx, |d, cx| d.redo(cx)));
    geometry_in(cx, window, &editor);
    assert_eq!(shown(cx, &editor), (of(15.0, 10.0), true), "Redo");
    noshape_ops::drawing::drop_cached_views();
    let path = cx.update(|cx| doc.read(cx).session.path.clone());
    let (again_window, again) = open_drawing(cx, &path);
    geometry_in(cx, again_window, &again);
    assert_eq!(shown(cx, &again), (of(15.0, 10.0), true), "opened again");
    cx.update(|cx| editor.update(cx, |e, cx| e.update_drawing(cx)));
    geometry_in(cx, window, &editor);
    assert_eq!(shown(cx, &editor), (of(35.0, 30.0), false), "updated");
}

/// Live release-gaps-1118: a released configuration of another document's part is a row of its own under View released items, and the view
/// placed from it shows that configuration.
#[gpui::test]
fn a_released_configurations_view_shows_that_configuration(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    use noshape_model::release::{ItemKind, Package, PackageKind, ReleaseItem, ReleaseLog};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "released-config");
    real_sheet(cx, window, &editor);
    let dir = noshape_ui_test_support::test_dir("noshape-drawing-ui-released-config-lib");
    std::fs::create_dir_all(&dir).unwrap();
    let lib = dir.join("lib.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", lib.display()));
    }
    let mut released = noshape_model::configuration::ConfigValues::default();
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": lib.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }));
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm" } }));
        let size = call(&mut ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }))["input"].as_str().unwrap().to_string();
        let large = call(&mut ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }))["option"].as_str().unwrap().to_string();
        released.0.insert(size, large);
        call(&mut ctx, "history_create_version", json!({ "name": "R1" }));
        // (The release log as release_create writes it: that op needs the company's managed workflows, a process-wide setting.)
        let od = ctx.doc(None).unwrap();
        let version = od.session.store.list_versions().unwrap().into_iter().find(|v| v.name == "R1").expect("R1").id.to_string();
        let tab = noshape_ops::doc::find_tab(&od.session.doc, "Part Studio 1").unwrap();
        let noshape_model::TabContent::PartStudio(studio) = &od.session.doc.tab(tab).unwrap().content else { unreachable!() };
        let part = noshape_model::BodyId { feature: studio.features.last().unwrap().id, index: 0 };
        let item = ReleaseItem { tab, part: Some(part), name: "Part 1".into(), kind: ItemKind::Part, part_number: "P-L".into(), revision: "A".into(), not_revision_managed: false, reverted: false, config: released.clone(), document: None };
        let mut log = ReleaseLog::default();
        log.packages.push(Package { id: 1, kind: PackageKind::Release, name: "R1".into(), notes: String::new(), created: 0, version: Some(version), items: vec![item], re_releasable: false, approvers: Vec::new(), observers: Vec::new(), state: None, decided_by: None, comments: Vec::new() });
        noshape_ops::release::save_log(&mut od.session, &log).unwrap();
    }
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.chooser.other = true;
        e.chooser.other_doc = crate::drawing_chooser::OtherDoc::open(&lib).ok();
        e.chooser.other_released = true;
        e.insert.chooser = Some(0);
        cx.notify();
    }));
    draw(cx, window);
    press(cx, window, "dr-ch-rel-0");
    cx.run_until_parked();
    draw(cx, window);
    let empty = empty_sheet_point(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.cursor = empty;
        e.tool_click(w, cx);
    }))
    .unwrap();
    let placed = cx.update(|cx| editor.read(cx).drawing_sheet().views.last().map(|v| (v.kind.clone(), v.pinned.is_some()))).expect("a view");
    let (ViewKind::Base { config, .. }, pinned) = placed else { panic!("a base view: {placed:?}") };
    assert!(pinned, "at the released version");
    assert_eq!(config, released);

    // A reference's Replace… with the same row: every view of it goes over to the other document's version too.
    let own = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing_sheet().views.iter().find_map(|v| match &v.kind {
        ViewKind::Base { source, part, config, .. } => Some((*source, part.clone(), config.clone(), v.pinned.clone())),
        _ => None,
    }))
    .expect("a base view");
    let (source, part, _, pin) = own(cx);
    assert!(pin.is_none(), "this document's part first");
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.set_tool(noshape_scene::drawing_tools::Tool::Select, cx);
        e.insert.replace = Some(Reference { tab: source, part, version: None });
        e.insert.chooser = Some(0);
        cx.notify();
    }));
    draw(cx, window);
    press(cx, window, "dr-ch-rel-0");
    let (new, _, config, pin) = own(cx);
    assert_ne!(new, source);
    assert_eq!((config, pin.map(|p| p.id.starts_with("ext:"))), (released.clone(), Some(true)));
    assert!(cx.update(|cx| editor.read(cx).insert.pinned.is_none()), "the next view inserted is this document's");

    // The other document's configured studio has its inputs above its parts too, at the default (live hm1227-drw-replace-other2).
    let (size, large) = released.0.into_iter().next().expect("Size");
    let replace = |cx: &mut TestAppContext, pick_large: bool| {
        let (tab, part, _, pin) = own(cx);
        cx.update(|cx| editor.update(cx, |e, cx| {
            e.chooser.other_released = false;
            e.open_replace_chooser(Reference { tab, part, version: pin.map(|p| p.id) }, false, false, cx);
            assert!(!e.chooser.other, "at the current document, whatever was picked last");
            if !e.chooser.open.contains(&new) {
                e.chooser.open.push(new);
            }
        }));
        draw(cx, window);
        press(cx, window, "dr-ch-other");
        let part = format!("dr-ch-c-{new}-0");
        // (The parts of a configuration are listed once it is regenerated.)
        let listed = |cx: &mut TestAppContext| {
            for _ in 0..1500 {
                draw(cx, window);
                if gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(part.clone().into_boxed_str())).is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
                cx.executor().advance_clock(std::time::Duration::from_millis(50));
            }
        };
        listed(cx);
        if pick_large {
            pick(cx, window, &format!("dr-ch-cfg-{new}-{size}"), "Large");
            listed(cx);
        }
        press(cx, window, &part);
        cx.run_until_parked();
        let (tab, _, config, pin) = own(cx);
        assert_eq!((tab, pin.map(|p| p.id.starts_with("ext:"))), (new, Some(true)));
        config
    };
    assert!(replace(cx, false).0.is_empty(), "nothing picked: the default, not the released Large");
    assert_eq!(replace(cx, true).0.get(&size), Some(&large));
}

/// Live drw-insert-view-isometric s8: placing an isometric view ends the tool, nothing lit; Front, Top, Left and Back go on to
/// Projected view from the new view (the other drw-insert-view takes).
#[gpui::test]
fn an_isometric_view_placed_ends_the_insert_view_tool(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    use noshape_model::drawing::{ViewKind, ViewOrientation};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "insert-isometric");
    real_sheet(cx, window, &editor);
    let source = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find_map(|v| if let ViewKind::Base { source, .. } = &v.kind { Some(*source) } else { None })).expect("a base view");
    for (orientation, projects) in [(ViewOrientation::Isometric, false), (ViewOrientation::Top, true)] {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::InsertView { source, orientation, part: None }, cx)));
        draw(cx, window);
        // (The sheet's own views: the one shown has the preview too.)
        let views = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing_sheet().views.len());
        let before = views(cx);
        let empty = empty_sheet_point(cx, window, &editor);
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.cursor = empty;
            e.tool_click(w, cx);
        }))
        .unwrap();
        draw(cx, window);
        let after = views(cx);
        let (tool, lit) = cx.update(|cx| (editor.read(cx).tool.clone(), editor.read(cx).projection_parent_lit));
        assert_eq!(after, before + 1, "{orientation:?}: placed");
        assert_eq!((matches!(tool, Tool::Projected { parent: Some(_) }), lit), (projects, projects), "{orientation:?}: goes on to Projected view");
        assert!(projects || matches!(tool, Tool::Select), "{orientation:?}: no tool left");
    }
}

/// Live2 hm1225-drw-projnext: a view projected from Front leaves the tool without a parent, no preview and a click beside
/// the new view places nothing. Then (hm1222-userflow5 s218-s224) a click on Front selects it, and the next click places
/// another view projected from it.
#[gpui::test]
fn a_placed_view_clicked_is_projected_from_next(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{Sel, Tool};
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "project-from-clicked");
    real_sheet(cx, window, &editor);
    let base = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| (v.id, v.position))).expect("a base view");
    let reach = cx.update(|cx| editor.read(cx).built.as_ref().unwrap().placements.iter().find(|p| p.id == base.0).map(|p| (p.max[0] - p.min[0]).max(p.max[1] - p.min[1]))).expect("its place") + 20.0;
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Projected { parent: Some(base.0) }, cx)));
    draw(cx, window);
    let click = |cx: &mut TestAppContext, off: [f64; 2]| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.cursor = [base.1[0] + off[0], base.1[1] + off[1]];
            e.tool_click(w, cx);
        }))
        .unwrap();
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            let views = &e.drawing_sheet().views;
            let parent = views.last().and_then(|v| if let ViewKind::Projected { parent, .. } = v.kind { Some(parent) } else { None });
            (views.len(), parent == Some(base.0), e.selection == vec![Sel::View(base.0)])
        })
    };
    // (Above and left of it the sheet is free.)
    let before = cx.update(|cx| editor.read(cx).drawing_sheet().views.len());
    let (n, ..) = click(cx, [0.0, reach]);
    assert_eq!(n, before + 1, "a view above it");
    let past = [0.0, 1.8 * reach];
    assert_eq!(click(cx, past).0, n, "beside the view just placed: nothing placed");
    let (tool, preview) = cx.update(|cx| (editor.read(cx).tool.clone(), editor.read(cx).pending_view().is_some()));
    assert!(matches!(tool, Tool::Projected { parent: None }) && !preview, "the tool open without a parent, no preview: {tool:?} {preview}");
    assert_eq!(click(cx, [0.0, 0.0]), (n, true, true), "the parent clicked: selected, nothing placed");
    assert_eq!(click(cx, [-reach, 0.0]), (n + 1, true, false), "the next click: another view from it");
}

/// Live drw-dimension-text-above-below s9-s14: Enter in Text above (a textarea) adds a line break and leaves the palette
/// open; the far click keeps "REF\n" as typed. Two lines are two rows above the value, the last one next to it.
#[gpui::test]
fn enter_in_the_palettes_text_above_adds_a_line(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-text-above");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let above = editor.read(cx).palette.as_ref().unwrap().above.clone();
        above.update(cx, |s, cx| s.focus(w, cx));
    })
    .unwrap();
    draw(cx, window);
    let above = |cx: &mut TestAppContext| cx.update(|cx| (editor.read(cx).palette.is_some(), editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).map(|a| a.format.above.clone()).unwrap()));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_input("REF");
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    assert_eq!(above(cx), (true, "REF\n".to_string()), "Enter: the palette open, its line break kept");
    vcx.simulate_input("TOP");
    draw(cx, window);
    let empty = empty_sheet_point(cx, window, &editor);
    click_sheet(cx, window, &editor, empty);
    assert_eq!(above(cx), (false, "REF\nTOP".to_string()), "a click away keeps both lines");
    let rows = cx.update(|cx| {
        let e = editor.read(cx);
        let (b, picks) = (e.built.clone().unwrap(), e.picks_of(crate::drawing_view::Sel::Annotation(id)));
        let texts: Vec<(String, f64)> = b.geometry.texts.iter().filter(|t| picks.contains(&t.pick)).map(|t| (t.text.clone(), t.pos[1])).collect();
        let y = |s: &str| texts.iter().find(|t| t.0 == s).map(|t| t.1);
        let value = texts.iter().find(|t| t.0 != "REF" && t.0 != "TOP").map(|t| t.1);
        (y("REF"), y("TOP"), value)
    });
    let (Some(first), Some(last), Some(value)) = rows else { panic!("a row for each line: {rows:?}") };
    assert!(first > last && last > value, "REF over TOP over the value: {rows:?}");
}

/// Live dp142-tol-back-none s14: with a Symmetrical tolerance typed and entered, a click on the palette's Tolerance
/// button opens its list over the palette, which stays.
#[gpui::test]
fn the_tolerance_button_opens_its_list_after_a_tolerance_entered(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-tol-back");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    draw(cx, window);
    let click = |cx: &mut TestAppContext| {
        let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dp-tol-tip").expect("the Tolerance button");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), Modifiers::default());
        draw(cx, window);
    };
    cx.update(|cx| editor.update(cx, |e, cx| e.edit_palette(|d| d.tol = "Symmetrical", cx)));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let st = editor.read(cx).palette.as_ref().map(|d| d.tol_a.clone()).expect("the palette");
        st.update(cx, |s, cx| s.focus(w, cx));
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_input(".01");
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    click(cx);
    let (open, list) = cx.update(|cx| (editor.read(cx).palette.is_some(), crate::os_menu::is_open(cx)));
    assert_eq!((open, list), (true, true), "(palette, its list) after the click");
}

/// Live dp142 / dp213-value-escape: Esc closes the dimension palette and keeps what was typed without Enter.
#[gpui::test]
fn esc_closes_the_dimension_palette_keeping_what_was_typed(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-esc-keeps");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_input("2X ");
    vcx.simulate_keystrokes("escape");
    draw(cx, window);
    let (open, prefix) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.palette.is_some(), e.current_sheet().annotations.iter().find(|a| a.id == id).map(|a| a.format.prefix.clone()))
    });
    assert_eq!((open, prefix.as_deref()), (false, Some("2X ")), "(palette, prefix) after Esc");
}

/// Live dp213-tol-deviation / -tol-limits s10: a Deviation or Limits tolerance is drawn with the dimension, but live's
/// reading of the dimension is its value alone ("1.575").
#[gpui::test]
fn a_dimensions_stacked_tolerance_is_not_in_its_reading(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-tol-stacked");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    let reading = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["annotations"].as_array().and_then(|a| a.iter().find(|a| a["kind"] == "dimension")).map(|a| a["text"].as_str().unwrap_or_default().to_string())).expect("the dimension's reading");
    let plain = reading(cx);
    for tol in ["Deviation", "Limits"] {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
        draw(cx, window);
        cx.update(|cx| editor.update(cx, |e, cx| e.edit_palette(|d| d.tol = tol, cx)));
        draw(cx, window);
        let empty = empty_sheet_point(cx, window, &editor);
        click_sheet(cx, window, &editor, empty);
        let drawn = cx.update(|cx| {
            let e = editor.read(cx);
            let (b, picks) = (e.built.clone().unwrap(), e.picks_of(crate::drawing_view::Sel::Annotation(id)));
            b.geometry.texts.iter().filter(|t| picks.contains(&t.pick)).flat_map(|t| t.text.split_whitespace().map(str::to_string).collect::<Vec<_>>()).count()
        });
        assert!(drawn > 1, "{tol}: its values drawn ({drawn} words)");
        assert_eq!(reading(cx), plain, "{tol}: the value alone");
    }
}

/// Live2 drw-dimension-dblclick-precision: the palette's untyped value follows a precision picked (1.575 -> 1.6;
/// here 40,00 -> 40,0000),
/// and isn't made an override by it.
#[gpui::test]
fn the_dimension_palettes_value_follows_a_precision_picked(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-precision");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::LinearDimension { .. })).map(|a| a.id)).expect("a linear dimension");
    // (Trailing zeros shown: a whole value reads its precision.)
    cx.update(|cx| editor.update(cx, |e, _| e.drawing.props.trailing_zeros = true));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    draw(cx, window);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).palette.as_ref().map(|d| d.value.read(cx).value().to_string())).expect("the palette");
    let before = shown(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.edit_palette(|d| d.cur.format.precision = Some(4), cx)));
    draw(cx, window);
    let after = shown(cx);
    assert!(after != before && after.rsplit([',', '.']).next().map(str::len) == Some(4), "{before} at 0.0001: {after}");
    let over = cx.update(|cx| editor.read(cx).palette.as_ref().map(|d| d.cur.kind.clone()));
    assert!(matches!(over, Some(noshape_model::drawing::AnnotationKind::LinearDimension { override_text: None, .. })), "no override: {over:?}");
}

/// Live hm1222-paltol: with a MAX or MIN tolerance the word stands 7 px right of the tolerance button, and the units
/// move 35 px right; none with another tolerance. In the new look the word stands between the two as well.
#[gpui::test]
fn a_max_or_min_tolerance_shows_its_word_beside_the_button(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_max_or_min_tolerance_shows_its_word_beside_the_button", crate::theme::set_dark) {
        return;
    }
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-limit-word");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::LinearDimension { .. })).map(|a| a.id)).expect("a linear dimension");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    let mut places = |t: &'static str| {
        cx.update(|cx| editor.update(cx, |e, cx| e.edit_palette(|d| d.tol = t, cx)));
        draw(cx, window);
        let mut v = gpui::VisualTestContext::from_window(window, cx);
        let button = v.debug_bounds("dp-tol-tip").expect("the tolerance button");
        let units = v.debug_bounds("dp-units").expect("the units");
        (v.debug_bounds("dp-limit-word").map(|b| f32::from(b.left() - button.right())), f32::from(units.left() - button.right()))
    };
    let (none, max, min, basic) = (places("None"), places("MAX"), places("MIN"), places("Basic"));
    if !noshape_ui::floating() {
        assert_eq!([none, max, min, basic], [(None, 6.), (Some(2.), 41.), (Some(2.), 41.), (None, 6.)], "(its text 5 px in)");
    }
    assert!(none.0.is_none() && basic == none, "no word: {none:?} {basic:?}");
    for (word, units) in [max, min] {
        let word = word.expect("the word");
        assert!(word >= 0. && units > none.1 && word < units, "the word between the button and the units: {word} {units}");
    }
}

/// Live2 dim-palette-halo: a transparent halo (40 px left, 20 right, 30 above and below) around the dimension palette
/// closes a palette not yet clicked into, and keeps it open once it has been (a click into Prefix, a Precision pick).
#[gpui_kit::test]
fn the_dimension_palettes_halo_keeps_it_open_once_clicked_into(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-halo");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
        draw(cx, window);
    };
    let click = |cx: &mut TestAppContext, dx: f32, dy: f32| {
        let p = cx.update(|cx| {
            let e = editor.read(cx);
            let at = e.palette_at(id);
            e.bounds.origin + Point::new(px(at[0] + dx), px(at[1] + dy))
        });
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(p, Modifiers::default());
        draw(cx, window);
        cx.update(|cx| editor.read(cx).palette.is_some())
    };
    open(cx);
    assert!(!click(cx, -20., 60.), "a click in the halo closes a palette not clicked into");
    open(cx);
    // (Live2 hm1222-paltxt: tan while it is only open, the selected orange once clicked into.)
    let looks = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let scene = editor.read(cx).build_scene();
            let has = |c: u32| scene.instances.iter().any(|i| i.layer == -4 && i.color == crate::theme::lin(c));
            (has(crate::drawing_view::sheet_marks().hover.hex()), has(crate::drawing_view::sheet_marks().selected.hex()))
        })
    };
    assert_eq!(looks(cx), (true, false), "tan");
    assert!(click(cx, 40., 52.), "a click into Prefix keeps it open");
    assert_eq!(looks(cx), (false, true), "orange");
    assert!(click(cx, -20., 60.), "then a click in the halo keeps it open");
    assert!(click(cx, 200., -15.), "twice, above it too");
    assert!(!click(cx, 200., -60.), "a click past the halo closes it");
}

/// A sheet point (mm) with nothing under the pointer: no view, frame or annotation.
fn empty_sheet_point(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>) -> [f64; 2] {
    use gpui_kit::MouseMoveEvent;
    let (w, h) = cx.update(|cx| editor.read(cx).current_sheet().size.size_mm());
    let candidates = (1..20).flat_map(|i| (1..20).map(move |j| [w * f64::from(i) / 20.0, h * f64::from(j) / 20.0]));
    for at in candidates {
        let empty = cx
            .update_window(window, |_, win, cx| editor.update(cx, |e, cx| {
                let l = e.sheet_to_local(at);
                let pos = e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32));
                e.on_mouse_move(&MouseMoveEvent { position: pos, pressed_button: None, modifiers: Modifiers::default() }, win, cx);
                e.hover.is_none()
            }))
            .unwrap();
        if empty {
            return at;
        }
    }
    panic!("no empty sheet point");
}

/// A press and release of the left button at sheet point `at` (mm), the pointer moved there first.
fn click_sheet(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>, at: [f64; 2]) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    let at = cx.update(|cx| {
        let e = editor.read(cx);
        let l = e.sheet_to_local(at);
        e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
    });
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.on_mouse_move(&MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
        e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
        e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
}

/// Live drw431-dim-frame-edge, hm1227-drw-dimframe-esc, -second, -empty: with the Dimension tool the sheet frame's line
/// is a first pick; a click on empty paper draws its dimension, listed nowhere; the next click makes it where the first
/// one was and the tool stays on, Escape makes it and ends the tool. Nothing is selected.
#[gpui::test]
fn the_frame_lines_dimension_is_made_by_the_click_after_it_is_drawn_or_by_escape(cx: &mut TestAppContext) {
    use noshape_model::drawing::SheetLayer;
    use noshape_scene::drawing_tools::{DimTool, Pick, Tool};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "frame-dim");
    real_sheet(cx, window, &editor);
    let (a, b) = cx.update(|cx| {
        let e = editor.read(cx);
        let g = &e.built.as_ref().expect("built").geometry;
        g.layers.iter().filter(|s| s.layer == SheetLayer::BorderFrame).flat_map(|s| s.lines.clone()).filter_map(|i| g.lines.get(i)).flat_map(|l| l.points.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()).filter(|(a, b)| (a[0] - b[0]).abs() < 1e-9).min_by(|x, y| x.0[0].total_cmp(&y.0[0])).expect("the frame's left line")
    });
    let mid = [a[0], (a[1] + b[1]) / 2.0];
    // (Read as live's recorder does: a dimension being placed isn't one yet.)
    let count = |e: &DrawingEditor, cx: &gpui_kit::App| e.ui_drawing_state(cx)["annotations"].as_array().map_or(0, |a| a.len());
    let before = cx.update(|cx| count(editor.read(cx), cx));
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let picks = match &e.tool { Tool::Dimension { picks, .. } => picks.len(), _ => 99 };
        (picks, count(e, cx) - before, e.ui_drawing_state(cx)["selection"].clone())
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    click_sheet(cx, window, &editor, mid);
    assert_eq!(state(cx), (1, 0, json!([])), "the frame line picked, read nowhere: {}", cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["annotations"].clone()));
    assert!(cx.update(|cx| matches!(&editor.read(cx).tool, Tool::Dimension { picks, .. } if matches!(picks[0], Pick::Line { .. }))));
    click_sheet(cx, window, &editor, [mid[0], mid[1] + 5.0]);
    assert_eq!(state(cx), (1, 0, json!([])), "a second click on it neither adds nor places");
    assert!(cx.update(|cx| editor.read(cx).pending_annotation().is_none()), "no dimension follows the pointer");
    let made = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().filter(|a| a.kind.is_dimension()).map(|a| a.position).collect::<Vec<_>>());
    // (The upright dimension stands at its text's baseline, right of the pointer.)
    let near = |p: [f64; 2], q: [f64; 2]| (0.0..2.5).contains(&(p[0] - q[0])) && (p[1] - q[1]).abs() < 0.5;
    let first = [mid[0] + 25.0, mid[1] + 5.0];
    click_sheet(cx, window, &editor, first);
    assert_eq!(state(cx), (1, 0, json!([])), "drawn, listed nowhere");
    let drawn = cx.update(|cx| editor.read(cx).pending_annotation()).expect("the frame line's dimension is drawn");
    assert!(near(drawn.position, first), "{:?} for a click at {first:?}", drawn.position);
    click_sheet(cx, window, &editor, [first[0], first[1] - 60.0]);
    assert_eq!(state(cx), (0, 1, json!([])), "the next click makes it, the tool stays on");
    assert!(matches!(made(cx).as_slice(), [p] if near(*p, first)), "where the first click was: {:?}", made(cx));

    click_sheet(cx, window, &editor, mid);
    let second = [first[0] + 5.0, first[1] - 40.0];
    click_sheet(cx, window, &editor, second);
    assert_eq!(state(cx), (1, 1, json!([])), "a second one drawn");
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    assert_eq!(state(cx), (99, 2, json!([])), "Escape makes it and ends the tool");
    assert!(matches!(made(cx).as_slice(), [_, p] if near(*p, second)), "{:?}", made(cx));
}

/// Live2 drw-feel-q (a): a press on the empty sheet shows its box only past 7 px from the press: none at 7 px along
/// an axis, a box at (5, 5) px (7.07).
#[gpui::test]
fn a_box_on_the_empty_sheet_starts_past_7_px(cx: &mut TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "box-start");
    real_sheet(cx, window, &editor);
    let empty = empty_sheet_point(cx, window, &editor);
    let at = cx.update(|cx| {
        let e = editor.read(cx);
        let l = e.sheet_to_local(empty);
        e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
    });
    let boxing = |cx: &mut TestAppContext, dx: f32, dy: f32| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            let position = at + Point::new(px(dx), px(dy));
            e.on_mouse_move(&MouseMoveEvent { position, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() }, w, cx);
            matches!(e.drag, crate::drawing_view::Drag::SelectBox { .. })
        }))
        .unwrap()
    };
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
    }))
    .unwrap();
    assert!(!boxing(cx, 4.0, 4.0), "5.7 px: no box");
    assert!(!boxing(cx, 7.0, 0.0), "7 px: no box");
    assert!(boxing(cx, 5.0, 5.0), "7.07 px: a box");
}

/// Live2 drw-view-copy-paste-keys: after Ctrl+C the next click on the empty sheet keeps the selection (it marks where
/// Ctrl+V pastes); a click there after that clears it, as always.
#[gpui::test]
fn the_first_click_on_the_empty_sheet_after_a_copy_keeps_the_selection(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "copy-armed");
    real_sheet(cx, window, &editor);
    let view = cx.update(|cx| editor.read(cx).current_sheet().views.first().map(|v| v.id)).expect("a view");
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::View(view)]));
    cx.update_window(window, |_, w, cx| {
        let focus = editor.read(cx).focus.clone();
        w.focus(&focus, cx);
        w.dispatch_action(Box::new(crate::actions::Copy), cx);
    })
    .unwrap();
    draw(cx, window);
    let selected = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).selection.clone());
    let empty = empty_sheet_point(cx, window, &editor);
    click_sheet(cx, window, &editor, empty);
    assert_eq!(selected(cx), vec![Sel::View(view)], "the click after Ctrl+C keeps the view");
    click_sheet(cx, window, &editor, empty);
    assert!(selected(cx).is_empty(), "the next one clears");
}

/// Live2 feedback.json (documentLoad), the drawing as a Part Studio: no loading state in the first moment of a quick
/// open, nor once a view is drawn.
#[gpui::test]
fn an_opening_drawing_says_what_it_is_loading_until_a_view_is_drawn(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "loading");
    real_sheet(cx, window, &editor);
    assert_eq!(cx.update(|cx| editor.read(cx).loading_message()), None, "views drawn: nothing");
    cx.update(|cx| editor.update(cx, |e, _| e.opening_for_test()));
    assert_eq!(cx.update(|cx| editor.read(cx).loading_message()), Some("Loading graphics…"), "a second in, nothing drawn, sources in");
}

/// Qa REST-POINTER-AFTER-LOAD, in a drawing: the pointer came to rest on a view while the loading message covered it.
#[gpui::test]
fn a_view_under_a_resting_pointer_lights_once_the_drawing_is_loaded(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "loading-rest");
    real_sheet(cx, window, &editor);
    draw(cx, window);
    let on_view = cx.update(|cx| {
        let e = editor.read(cx);
        let l = e.sheet_to_local(e.built.as_ref().expect("built").placements[0].to_sheet([0.0, 0.0]));
        e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
    });
    let move_to = |cx: &mut TestAppContext, at| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        draw(cx, window);
    };
    let hover = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).hover);
    move_to(cx, on_view);
    let lit = hover(cx);
    assert!(lit.is_some(), "the pointer on the view lights it");
    let corner = cx.update(|cx| editor.read(cx).bounds.origin) + Point::new(px(3.0), px(3.0));
    move_to(cx, corner);
    assert_ne!(hover(cx), lit);
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.opening_for_test();
        cx.notify();
    }));
    draw(cx, window);
    move_to(cx, on_view);
    assert!(cx.update(|cx| editor.read(cx).loading_message()).is_some(), "still loading");
    assert_ne!(hover(cx), lit, "nothing lights under the loading message");
    cx.update(|cx| editor.update(cx, |e, cx| e.refresh(cx)));
    draw(cx, window);
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).loading_message()), None);
    assert_eq!(hover(cx), lit, "the view lights without a move");
}

/// Live drw-triage-1126 (3; drw-dimension-foreshorten s3, drw-dimension-radius-place-inside-*): a radius placed by a
/// click within half the radius of the hole's centre has its text halfway out at 0°; a click further out, at the click.
#[gpui::test]
fn a_radius_placed_near_the_centre_has_its_text_halfway_out(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{DimTool, Tool};
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "radius-inside");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let (center, radius) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.placements.iter().find_map(|pl| {
            let (c, r, _) = e.geoms.get(&pl.id)?.circles().into_iter().next()?;
            Some((pl.to_sheet(c), pl.len_to_sheet(r)))
        }).expect("a view showing the hole")
    });
    let at = |cx: &mut TestAppContext, d: [f64; 2]| {
        cx.update(|cx| editor.update(cx, |e, _| {
            // (Assigned: choosing Radial dimension again would end it.)
            let pick = e.circle_pick([center[0] + radius, center[1]]).expect("the hole's circle");
            e.tool = Tool::Dimension { kind: DimTool::Radius, picks: vec![pick] };
            e.cursor = [center[0] + d[0] * radius, center[1] + d[1] * radius];
            e.pending_annotation().expect("the radius preview").position
        }))
    };
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6;
    let p = at(cx, [-0.2, 0.2]);
    assert!(near(p, [center[0] + radius / 2.0, center[1]]), "0.28 r from the centre: halfway out at 0°, got {p:?}");
    let p = at(cx, [-0.4, -0.4]);
    assert!(near(p, [center[0] - 0.4 * radius, center[1] - 0.4 * radius]), "0.57 r out: at the click, got {p:?}");
}

/// Live drw-triage-1126 (drw-dimension-foreshorten s8, the 11-26 take): live's reader lists a foreshortened radius
/// as a dimension.
#[gpui::test]
fn a_foreshortened_radius_reads_as_a_dimension(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind};
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "foreshortened-read");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let dims = |cx: &mut TestAppContext| cx.update(|cx| {
        let st = editor.read(cx).ui_drawing_state(cx);
        st["annotations"].as_array().expect("annotations").iter().filter(|a| a["kind"] == "dimension").count()
    });
    let before = dims(cx);
    cx.update(|cx| editor.update(cx, |e, cx| {
        let (view, center, radius) = e.built.as_ref().expect("built").placements.iter().find_map(|pl| {
            let (c, r, _) = e.geoms.get(&pl.id)?.circles().into_iter().next()?;
            Some((pl.id, c, r))
        }).expect("a view showing the hole");
        let id = e.current_sheet().next_annotation_id();
        let kind = AnnotationKind::ForeshortenedRadial { view, center, radius, angle: 0.6, jog: [center[0] + 3.0 * radius, center[1] - 2.0 * radius] };
        e.edit_sheet("Foreshorten", cx, |s| s.annotations.push(Annotation { id, kind, ..Default::default() }));
    }));
    draw(cx, window);
    assert_eq!(dims(cx), before + 1, "the foreshortened radius listed as a dimension");
}

/// Live drw-section-hatch-edit s6, drw-detail-edit s6 (live2's recorder of 12-22 18:31): a selected view reads as the
/// view alone, its frame orange, and still does when the frame is tan under the pointer.
#[gpui::test]
fn a_selected_view_under_the_pointer_still_reads_as_the_view(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "selected-view-hovered");
    real_sheet(cx, window, &editor);
    let (name, read) = cx.update(|cx| editor.update(cx, |e, cx| {
        let (pick, view) = e.built.as_ref().expect("built").picks.iter().enumerate().find_map(|(i, p)| match p {
            PickTarget::View(v) => Some((i as u32, *v)),
            _ => None,
        }).expect("a view pick");
        e.selection = vec![Sel::View(view)];
        let read = [None, Some(pick)].map(|hover| {
            e.hover = hover;
            let tan = e.view_frames().contains(&(view, crate::drawing_view::sheet_marks().hover.hex()));
            (tan, e.ui_drawing_state(cx)["selection"].clone())
        });
        (e.ui_view_name(view), read)
    }));
    let [(tan, off), (tan_on, on)] = read;
    assert_eq!((tan, off), (false, json!([{ "kind": "VIEW", "owner": name }])), "pointer elsewhere");
    assert_eq!((tan_on, on), (true, json!([{ "kind": "VIEW", "owner": name, "light": true }])), "pointer on the view");
}

/// Live drw-note-move-to-title-block s8, drw-surface-finish-flip s6, drw-dimension-foreshorten s10: a view under the
/// pointer where a menu row was clicked reads lit within 6 px of its box's edges, outside or inside, not deeper in.
#[gpui::test]
fn a_view_under_a_clicked_menu_row_reads_lit_only_near_its_edges(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "menu-row-lit");
    real_sheet(cx, window, &editor);
    let lit = |cx: &mut TestAppContext, off: [f64; 2]| cx.update(|cx| editor.update(cx, |e, cx| {
        let b = e.built.as_ref().expect("built");
        let (h, pl) = b.picks.iter().enumerate().find_map(|(i, p)| match p {
            PickTarget::View(v) => Some((i as u32, e.placement(*v).expect("placed"))),
            _ => None,
        }).expect("a view pick");
        let px = 1.0 / e.zoom;
        let at = [pl.max[0] + off[0] * px, (pl.min[1] + pl.max[1]) / 2.0 + off[1] * px];
        e.cursor = at;
        e.menu_closed_at = Some(at);
        e.hover = Some(h);
        let st = e.ui_drawing_state(cx);
        st["selection"].as_array().expect("selection").iter().any(|s| s["kind"] == "EDGE" && s["new"] == true)
    }));
    assert!(lit(cx, [6.0, 0.0]), "6 px outside the right edge");
    assert!(!lit(cx, [7.0, 0.0]), "7 px outside");
    assert!(lit(cx, [-6.0, 0.0]), "6 px inside the right edge");
    assert!(!lit(cx, [-11.0, 0.0]), "11 px inside");
}

/// Live2 feel/drawing.json (tables_live2_1013 centerlines): with Centermark, a circle lights from 6 px outside it and
/// shows the preview cross; not from further; a circle that has a centermark gets nothing more.
#[gpui::test]
fn centermark_lights_a_circle_from_6_px_and_skips_a_marked_one(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    use noshape_scene::drawing_tools::{Pick, Tool};
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "centermark-reach");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    // The hole's circle where a view shows it face on, in sheet mm.
    let (center, radius, zoom) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.placements
            .iter()
            .find_map(|pl| {
                let g = e.geoms.get(&pl.id)?;
                let (c, r, _) = g.circles().into_iter().next()?;
                Some((pl.to_sheet(c), pl.len_to_sheet(r), e.zoom))
            })
            .expect("a view showing the hole")
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Centermark, cx)));
    draw(cx, window);
    let at = |cx: &mut TestAppContext, out_px: f64| {
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                e.cursor = [center[0] + radius + out_px / zoom, center[1]];
                e.update_hover(cx);
                (matches!(e.circle_pick(e.cursor), Some(Pick::Circle { .. })), e.pending_annotation().is_some_and(|a| matches!(a.kind, AnnotationKind::Centermark { .. })))
            })
        })
    };
    assert_eq!(at(cx, 5.5), (true, true), "5.5 px out: the circle and the preview cross");
    assert!(!at(cx, 7.5).1, "7.5 px out: no preview");
    let marks = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().filter(|a| matches!(a.kind, AnnotationKind::Centermark { .. })).count());
    at(cx, 0.0);
    let before = marks(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.centermark_click(cx)));
    assert_eq!(marks(cx), before + 1, "a centermark on the circle");
    // The tool again: the marked circle gets nothing more.
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.set_tool(Tool::Select, cx);
        e.set_tool(Tool::Centermark, cx);
    }));
    draw(cx, window);
    assert!(!at(cx, 0.0).1, "no preview on a marked circle");
    cx.update(|cx| editor.update(cx, |e, cx| e.centermark_click(cx)));
    assert_eq!(marks(cx), before + 1, "nothing added");
}

/// Live2 feel/drawing.json (tables_live2_1013 noteEditor): in a note, Tab inserts a tab.
#[gpui::test]
fn tab_in_a_note_inserts_a_tab(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "note-tab");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_panel(None, [100.0, 100.0], w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("a tab b");
    draw(cx, window);
    let text = cx.update(|cx| match &editor.read(cx).panel {
        Some(crate::drawing_view::Panel::Note { input, .. }) => Some(input.read(cx).value().to_string()),
        _ => None,
    });
    assert_eq!(text.as_deref(), Some("a\tb"));
}

/// Live 726: a double-clicked title field's Note editor shows the field's alignment (a centred one Center / Middle).
#[gpui::test]
fn a_title_field_edits_with_its_alignment(cx: &mut TestAppContext) {
    use noshape_model::drawing::{build::PickTarget, note::{NoteAlign, NoteVAlign}, sheet::Anchor};
    let (window, editor) = drawing(cx, "title-field-align");
    real_sheet(cx, window, &editor);
    let key = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.title_cells.iter().find_map(|(p, _)| match b.picks.get(*p as usize) {
            Some(PickTarget::TitleField(k)) if b.geometry.texts.iter().any(|t| t.pick == *p && t.anchor == Anchor::Center) => Some(k.clone()),
            _ => None,
        })
    });
    let key = key.expect("a centred title field");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_title_field(key.clone(), w, cx))).unwrap();
    let style = cx.update(|cx| match &editor.read(cx).panel {
        Some(crate::drawing_view::Panel::Note { style, field: Some(_), .. }) => Some((style.align, style.valign)),
        _ => None,
    });
    assert_eq!(style, Some((NoteAlign::Center, NoteVAlign::Middle)), "{key}");
    // The editor spans its cell, 1 mm in from each side (live workflow 31 s38: not a box at the cell's left end).
    let (b, cell, zoom) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.note_inplace_box(cx).expect("the editor"), e.title_cell(&key).expect("the cell").0, e.zoom)
    });
    assert!((b.width - (cell[2] - cell[0] - 2.0) * zoom).abs() < 0.5, "{key}: {} px wide in a {} mm cell", b.width, cell[2] - cell[0]);
}

/// Live's note popups (dom drawing-note-popups, nt-pop-drawprop): Insert drawing property's 22 rows in a list 206 px
/// wide and at most 341 px tall (scrolled), the symbols in one 47 px wide, not the "+" menu's 253 px.
#[gpui::test]
fn the_note_insert_lists_are_lives_size(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "note-insert-lists");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_panel(None, [100.0, 100.0], w, cx))).unwrap();
    draw(cx, window);
    for (button, list, rows, w) in [("note-dprop", "note-dprop-dd", 22, 206.0), ("note-symbol", "note-symbol-dd", 15, 47.0)] {
        press(cx, window, button);
        let (labels, b) = cx.update(|cx| (noshape_app_core::os_ui::open_dropdown_labels(list, cx), noshape_app_core::os_ui::open_dropdown_bounds(list, cx)));
        assert_eq!(labels.map(|l| l.len()), Some(rows), "{list}'s rows");
        // (The list's bounds are inside its 1 px border.)
        let b = b.expect("open");
        let (outer_w, outer_h) = (f32::from(b.size.width) + 2.0, f32::from(b.size.height) + 2.0);
        // (The new look shows all the symbols.)
        let most = if noshape_ui::floating() && list == "note-symbol-dd" { 486.5 } else { 341.5 };
        assert!(outer_h <= most, "{list}: {outer_h} px tall");
        assert!((w..w + 30.0).contains(&outer_w), "{list}: {outer_w} px wide");
        // The pointer still on the button lights no row, not one scrolled out of view over it (live
        // drw-note-panel-dropdowns s34, drw-note-insert-drawing-property s3: highlighted -1).
        draw(cx, window);
        let lit = cx.update(|cx| noshape_app_core::os_menu::ui_state(cx).map(|s| s["highlighted"].clone()));
        assert_eq!(lit, Some(serde_json::Value::Null), "{list}: no row lit under the resting pointer");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
    }
}

/// Live drawing-properties-views: Drawing properties › Views › View simplification lists None, Absolute, Ratio to studio,
/// Ratio to part, Auto (as Insert view's).
#[gpui::test]
fn the_view_simplification_list_is_in_lives_order(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "drawprops-simp-order");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.open_drawing_props(cx);
        e.drawing_props.tab = 3;
    }));
    draw(cx, window);
    press(cx, window, "dp-vsimp");
    let labels = cx.update(|cx| noshape_app_core::os_ui::open_dropdown_labels("dp-vsimp-dd", cx));
    assert_eq!(labels, Some(["None", "Absolute", "Ratio to studio", "Ratio to part", "Auto"].map(String::from).to_vec()));
}

/// Live hm1228-drw-massnone: the Note panel stands above its note while all of it fits under the toolbar, else below it.
#[gpui::test]
fn the_note_panel_never_opens_half_under_the_toolbar(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_note_panel_never_opens_half_under_the_toolbar", crate::theme::set_dark) {
        return;
    }
    let (window, editor) = drawing(cx, "note-panel-top");
    real_sheet(cx, window, &editor);
    let (top_mm, step_mm) = cx.update(|cx| {
        let e = editor.read(cx);
        let (at_zero, at_one) = (e.sheet_to_local([60.0, 0.0])[1], e.sheet_to_local([60.0, 1.0])[1]);
        let px_per_mm = at_zero - at_one;
        (at_zero / px_per_mm, 3.0 / px_per_mm)
    });
    let mut above = Vec::new();
    for y in (0..100).map(|i| top_mm - step_mm * f64::from(i)) {
        let note = cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.panel = None;
            e.open_note_panel(None, [60.0, y], w, cx);
            f32::from(e.bounds.origin.y) + e.sheet_to_local([60.0, y])[1] as f32
        }))
        .unwrap();
        draw(cx, window);
        let edge = cx.update(|cx| f32::from(editor.read(cx).bounds.origin.y));
        let panel = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dr-note-panel").expect("the Note panel");
        let (top, bottom) = (f32::from(panel.top()), f32::from(panel.bottom()));
        assert!(top >= edge - 1.5, "a note at {y} mm: the panel's top {top} is over the window's {edge}");
        if bottom <= note {
            above.push(top - edge);
        } else {
            assert!(top >= note, "a note at {y} mm ({note}): the panel is over it, {top} to {bottom}");
        }
    }
    assert!(above.len() < 100, "the notes at the window's top have it below");
    let least = above.iter().copied().reduce(f32::min).expect("a note low enough has it above");
    assert!(least < 6.0, "above as soon as it fits: {least} px were left");
}

/// Live note-opts-1119 (border/z*.png; dom drawing-titleblock-dblclick's select): a flag note's Border size lists Tight
/// fit, then 1 to 5 Characters.
#[gpui::test]
fn a_flag_notes_border_sizes_are_lives(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "note-flag-sizes");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.open_note_panel(None, [100.0, 100.0], w, cx);
        if let Some(crate::drawing_view::Panel::Note { input, style, .. }) = &mut e.panel {
            input.update(cx, |s, cx| s.set_value("A", w, cx));
            style.list = noshape_model::drawing::note::NoteList::Numbers;
            style.flags = vec![0];
        }
    }))
    .unwrap();
    draw(cx, window);
    press(cx, window, "note-flag-size");
    let labels = cx.update(|cx| noshape_app_core::os_ui::open_dropdown_labels("note-flag-size-dd", cx));
    assert_eq!(labels, Some(["Tight fit", "1 Character", "2 Characters", "3 Characters", "4 Characters", "5 Characters"].map(String::from).to_vec()));
}

/// Live2 tables_live2_1013 (dw4-resized): dragging a BOM's inner border moves that border only (the left column
/// widens, the right one narrows, the total stays); a general table's grows the column on the fixed corner's side
/// (live 1613 (b)).
#[::core::prelude::v1::test]
fn a_bom_border_drag_moves_only_that_border() {
    use crate::drawing_extra::divider_widths;
    let w = [20.0, 30.0, 40.0, 50.0];
    assert_eq!(divider_widths(&w, 3, 10.0, true, true), [20.0, 30.0, 50.0, 40.0]);
    assert_eq!(divider_widths(&w, 3, 60.0, true, true), [20.0, 30.0, 87.0, 3.0], "the right column keeps its minimum");
    assert_eq!(divider_widths(&w, 1, -30.0, true, true), [3.0, 47.0, 40.0, 50.0], "and the left one");
    assert_eq!(divider_widths(&w, 3, 10.0, true, false), [20.0, 30.0, 40.0, 40.0], "general, fixed right: the right column");
    assert_eq!(divider_widths(&w, 3, 10.0, false, false), [20.0, 30.0, 50.0, 50.0], "general, fixed left: the left column");
    assert_eq!(divider_widths(&w, 4, 10.0, true, true), [20.0, 30.0, 40.0, 60.0], "a BOM's outer border as before");
}

/// qa DRW-DIM-HIDDEN-VERTEX-SNAP (live hole-plate-drawing): a vertex hidden behind a face is no snap. The hole's seam
/// end projected onto the Right view's top edge made its middle a point, so the Dimension tool took a point there
/// where live takes the edge: no vertex snap lies along a visible edge unless a visible edge ends at it.
#[gpui::test]
fn hidden_vertices_are_no_snaps(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::SnapKind;
    START.set(Some("hole-plate-drawing"));
    let (window, editor) = drawing(cx, "hidden-vertex-snaps");
    real_sheet(cx, window, &editor);
    let (vertices, stray) = cx.update(|cx| {
        let e = editor.read(cx);
        let (mut vertices, mut stray) = (0, Vec::new());
        for (id, g) in e.geoms.iter() {
            let visible: Vec<&Vec<[f64; 2]>> = g.edges.iter().filter(|e| e.visible).map(|e| &e.points).collect();
            let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6;
            for s in g.snaps.iter().filter(|s| s.kind == SnapKind::Vertex) {
                vertices += 1;
                let ends_here = visible.iter().any(|p| p.first().is_some_and(|q| near(*q, s.p)) || p.last().is_some_and(|q| near(*q, s.p)));
                let on_one = visible.iter().any(|p| p.windows(2).any(|w| {
                    let (d, t) = ([w[1][0] - w[0][0], w[1][1] - w[0][1]], [s.p[0] - w[0][0], s.p[1] - w[0][1]]);
                    let l = d[0].hypot(d[1]);
                    l > 1e-9 && (d[0] * t[1] - d[1] * t[0]).abs() / l < 1e-6 && (0.0..=l * l).contains(&(d[0] * t[0] + d[1] * t[1]))
                }));
                if on_one && !ends_here {
                    stray.push((*id, s.p));
                }
            }
        }
        (vertices, stray)
    });
    assert!(vertices > 0, "the views have vertex snaps");
    assert!(stray.is_empty(), "vertex snaps partway along a visible edge: {stray:?}");
}

/// ui-parity drw-centermark: Centermark, then a click on the hole's circle (at 45°, through the mouse) makes a
/// centermark there.
#[gpui::test]
fn a_centermark_click_on_a_circle_marks_it(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    use noshape_scene::drawing_tools::Tool;
    START.set(Some("hole-plate-drawing"));
    let (window, editor) = drawing(cx, "centermark-click");
    real_sheet(cx, window, &editor);
    let (center, radius) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.placements.iter().find_map(|pl| {
            let g = e.geoms.get(&pl.id)?;
            let (c, r, _) = g.circles().into_iter().next()?;
            Some((pl.to_sheet(c), pl.len_to_sheet(r)))
        })
        .expect("a view showing the hole")
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Centermark, cx)));
    draw(cx, window);
    let k = std::f64::consts::FRAC_1_SQRT_2;
    let on = [center[0] + radius * k, center[1] + radius * k];
    // The pointer arrives first and a frame draws (the preview cross), then the click, as in the app.
    let at = cx.update(|cx| {
        let e = editor.read(cx);
        let l = e.sheet_to_local(on);
        e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
    });
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.on_mouse_move(&gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx))).unwrap();
    draw(cx, window);
    cx.update(|cx| editor.update(cx, |e, cx| e.update_preview(cx)));
    let previewed = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().any(|a| matches!(a.kind, AnnotationKind::Centermark { .. })));
    assert!(previewed, "the hovered circle's cross is in the displayed sheet");
    click_sheet(cx, window, &editor, on);
    let marks = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().filter(|a| matches!(a.kind, AnnotationKind::Centermark { .. })).count());
    assert_eq!(marks, 1, "a centermark on the circle");
}

/// Live drawing/289 and live2 (REQUESTS 11-14 00:48): a table's Bring to front is greyed only with no other
/// annotation-layer object on the sheet; views don't count.
#[gpui::test]
fn a_tables_bring_to_front_greys_only_without_other_annotations(cx: &mut TestAppContext) {
    let greyed = |dimensioned: bool, cx: &mut TestAppContext| {
        SUGGESTED.set(true);
        DIMENSIONED.set(dimensioned);
        let (window, editor) = drawing(cx, if dimensioned { "front-dim" } else { "front-views" });
        DIMENSIONED.set(false);
        real_sheet(cx, window, &editor);
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                e.edit_sheet("Table", cx, |s| {
                    s.tables.push(noshape_model::drawing::Table::new(id, noshape_model::drawing::TableKind::General { cells: vec![vec!["a".into()]], title: None, header: false }, [200.0, 200.0]));
                });
                e.data_table_entries(id, cx).iter().find_map(|m| match m {
                    MenuEntry::Item { label, disabled, .. } if label.as_ref() == "Bring to front" => Some(*disabled),
                    _ => None,
                })
            })
        })
    };
    assert_eq!(greyed(false, cx), Some(true), "views only: greyed");
    assert_eq!(greyed(true, cx), Some(false), "with a dimension: enabled");
}

/// Live2's drw-revision-* (dx 11-14): a revision table's whole-table menu is its own (Revision table properties…,
/// Paste as table, Move to ▸, Bring to front, Send to back | Clear selection, Zoom to fit, Delete), none of a general
/// table's cell items; a selected cell's is Size ▸, Resize…, Copy.
#[gpui::test]
fn a_revision_tables_menus_are_lives(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "revision-menus");
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().next_table_id();
            let table = noshape_scene::drawing_tools::revision_table(id, &Default::default(), [300.0, 250.0]);
            e.edit_sheet("Revision table", cx, |s| s.tables.push(table));
            id
        })
    });
    draw(cx, window);
    let labels = |entries: Vec<MenuEntry>| -> Vec<String> {
        entries
            .into_iter()
            .filter_map(|m| match m {
                MenuEntry::Item { label, .. } | MenuEntry::Submenu(label, _) => Some(label.to_string()),
                MenuEntry::Separator => None,
            })
            .collect()
    };
    let whole = cx.update(|cx| labels(editor.read(cx).revision_table_entries(id, None)));
    assert_eq!(whole, ["Revision table properties...", "Paste as table", "Move to", "Bring to front", "Send to back", "Clear selection", "Zoom to fit", "Delete"]);
    let cells = cx.update(|cx| {
        let e = editor.read(cx);
        let t = e.current_sheet().table(id).unwrap().clone();
        labels(e.revision_cell_entries(&t, crate::drawing_cells::CellSel { table: id, a: (0, 0), b: (0, 0) }))
    });
    assert_eq!(cells, ["Size", "Resize...", "Copy"]);
}

/// Live2 drw-geometric-tolerance-dialog: one Esc, the Tolerance field focused, closes the Geometric tolerance
/// panel and ends the tool.
#[gpui::test]
fn esc_closes_the_geometric_tolerance_panel_and_its_tool(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    let (window, editor) = drawing(cx, "gdt-esc");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Gdt, cx)));
    draw(cx, window);
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).gdt_dlg.is_some()), "the panel opens with the tool");
    cx.update(|cx| cx.bind_keys(noshape_app_core::actions::default_key_bindings()));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("escape");
    draw(cx, window);
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.gdt_dlg.is_none() && matches!(e.tool, Tool::Select), "one Esc closes it and ends the tool");
    });
}

/// Live 11-26 q-gdt-retake, q-gdt-edge-then-move (REQUESTS psui 12:24): with every slot of the panel empty an edge
/// lights and its click places nothing (the tool and panel stay); the next click places ONE ⌖ frame with a leader to
/// the edge, and Esc ends the tool keeping it. An edge click then Esc places nothing.
#[gpui::test]
fn an_empty_geometric_tolerance_places_one_frame_after_an_edge_click(cx: &mut TestAppContext) {
    use noshape_model::drawing::{build::PickTarget, AnnotationKind};
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "gdt-empty-leader");
    real_sheet(cx, window, &editor);
    cx.update(|cx| cx.bind_keys(noshape_app_core::actions::default_key_bindings()));
    let on = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.geometry.lines.iter().find(|l| matches!(b.picks.get(l.pick as usize), Some(PickTarget::Edge { .. })) && l.points.len() >= 2).map(|l| [(l.points[0][0] + l.points[1][0]) / 2.0, (l.points[0][1] + l.points[1][1]) / 2.0]).expect("a view edge")
    });
    let frames = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing_sheet().annotations.iter().filter_map(|a| match &a.kind {
        AnnotationKind::Gdt { frame, leaders, .. } => Some((frame.first().cloned().unwrap_or_default(), leaders.len())),
        _ => None,
    }).collect::<Vec<_>>());
    let click = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.cursor = at;
            e.update_hover(cx);
            e.tool_click(w, cx);
        })).unwrap();
        draw(cx, window);
    };
    // The state reader's lit edges (live reads the orange edge as selected).
    let lit_edges = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].as_array().map_or(0, |a| a.iter().filter(|s| s["kind"] == "EDGE").count()));
    let esc = |cx: &mut TestAppContext| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
    };
    for then_place in [true, false] {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Gdt, cx)));
        draw(cx, window);
        draw(cx, window);
        let lit = cx.update(|cx| editor.update(cx, |e, cx| {
            e.cursor = on;
            e.update_hover(cx);
            e.hover.is_some()
        }));
        assert!(lit, "the edge lights with every slot empty");
        assert_eq!(lit_edges(cx), 1, "the hovered edge reads as lit");
        let before = frames(cx).len();
        click(cx, on);
        assert_eq!(frames(cx).len(), before, "the edge click places nothing");
        assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Gdt) && editor.read(cx).gdt_dlg.is_some()), "the tool and panel stay");
        assert!(cx.update(|cx| editor.read(cx).note_leader.is_some()), "the edge click starts a leader");
        assert_eq!(lit_edges(cx), 1, "its edge stays lit while the leader waits");
        if then_place {
            // A spot off every edge (the pointer there lights nothing).
            let off = [[6.0, 8.0], [6.0, -8.0], [6.0, 20.0], [6.0, -20.0], [-30.0, 30.0]].into_iter().map(|d| [on[0] + d[0], on[1] + d[1]]).find(|&p| cx.update(|cx| editor.update(cx, |e, cx| {
                e.cursor = p;
                e.update_hover(cx);
                e.hovered_edge().is_none()
            }))).expect("a spot off the edges");
            click(cx, off);
            let got = frames(cx);
            assert_eq!(got.len(), before + 1, "the next click places one frame");
            assert_eq!(got.last().cloned(), Some((noshape_scene::drawing_tools::GDT_TYPES[0].0.to_string(), 1)), "a ⌖ frame with its leader");
            assert_eq!(lit_edges(cx), 0, "placed, the edge goes out");
        }
        esc(cx);
        assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Select)), "Esc ends the tool");
        assert_eq!(frames(cx).len(), before + usize::from(then_place), "Esc keeps what was placed, nothing more");
    }
}

/// Live2 note-ruler-1210: the note ruler's width handle is two 6 × 8 triangles 2 px apart (14 × 8), and a press
/// anywhere on it drags the box width.
#[gpui::test]
fn the_note_rulers_width_handle_is_lives_size_and_drags_from_its_middle(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    let (window, editor) = drawing(cx, "note-width-handle");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.cursor = [60.0, 40.0];
            e.tool_click(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let width = |cx: &mut TestAppContext| {
        cx.update(|cx| match &editor.read(cx).panel {
            Some(crate::drawing_view::Panel::Note { style, .. }) => style.width,
            _ => panic!("the note editor is open"),
        })
    };
    let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("note-width-handle").expect("the width handle");
    assert_eq!((f32::from(b.size.width).round(), f32::from(b.size.height).round()), (14., 8.), "live's handle is 14 × 8");
    let before = width(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(b.center(), gpui_kit::MouseButton::Left, Modifiers::default());
    vcx.simulate_mouse_move(b.center() + gpui_kit::point(px(30.), px(0.)), Some(gpui_kit::MouseButton::Left), Modifiers::default());
    vcx.simulate_mouse_up(b.center() + gpui_kit::point(px(30.), px(0.)), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let after = width(cx).expect("the drag sets a width");
    assert!(before.is_none_or(|w| after > w + 1.0), "the box widens: {before:?} -> {after}");
}

/// Live2 drw-note-editor: Esc in the note editor closes it and ends the Note tool.
#[gpui::test]
fn esc_in_the_note_editor_ends_the_note_tool(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    let (window, editor) = drawing(cx, "note-esc");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.cursor = [60.0, 40.0];
            e.tool_click(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| matches!(editor.read(cx).panel, Some(crate::drawing_view::Panel::Note { .. }))), "the note editor opens");
    // (Esc in its text goes to `discard_inplace` or `cancel_panel`, elsewhere to `cancel`.)
    for close in [crate::drawing_view::DrawingEditor::discard_inplace, crate::drawing_view::DrawingEditor::cancel_panel, crate::drawing_view::DrawingEditor::cancel] {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = [60.0, 40.0];
                e.tool_click(w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| editor.update(cx, close));
        let e = editor.read_with(cx, |e, _| (e.panel.is_none(), matches!(e.tool, Tool::Select)));
        assert_eq!(e, (true, true));
    }
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.panel.is_none() && matches!(e.tool, Tool::Select));
    });
}

/// Live hm1228-drw-notecustom: a note's Custom colors are the Appearance dialog's, one list of the user's; "+" adds to
/// it and leaves the drawing as it is, and a drawing that kept colours itself still shows them.
#[gpui::test]
fn a_notes_custom_colours_are_the_users(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_notes_custom_colours_are_the_users", crate::theme::set_dark) {
        return;
    }
    let (green, red, blue) = ([0x3a, 0x7b, 0x11], [0xcc, 0x10, 0x20], [0x10, 0x20, 0xcc]);
    let (window, editor) = drawing(cx, "note-custom-colours");
    crate::custom_colors::add(green);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.drawing.props.custom_colors = vec![green, blue];
            e.set_tool(Tool::Note, cx);
        })
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.cursor = [60.0, 40.0];
            e.tool_click(w, cx);
            e.open_note_color(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let press = |cx: &mut TestAppContext, name: &'static str, button: gpui_kit::MouseButton| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}")).center();
        vcx.simulate_mouse_move(at, None, Modifiers::default());
        vcx.simulate_mouse_down(at, button, Modifiers::default());
        vcx.simulate_mouse_up(at, button, Modifiers::default());
        draw(cx, window);
    };
    let colour = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).note_color.as_ref().map(|d| d.color));
    press(cx, "nc-custom-0", gpui_kit::MouseButton::Left);
    assert_eq!(colour(cx), Some(green), "the user's colour is there, once");
    press(cx, "nc-custom-1", gpui_kit::MouseButton::Left);
    assert_eq!(colour(cx), Some(blue), "then the drawing's own");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.pick_note_color(red, w, cx))).unwrap();
    draw(cx, window);
    press(cx, "nc-add", gpui_kit::MouseButton::Left);
    assert_eq!(crate::custom_colors::current(), vec![green, red]);
    assert_eq!(cx.update(|cx| editor.read(cx).drawing.props.custom_colors.clone()), vec![green, blue], "the drawing isn't edited");
    press(cx, "nc-custom-0", gpui_kit::MouseButton::Right);
    press(cx, "menu:Delete", gpui_kit::MouseButton::Left);
    assert_eq!(crate::custom_colors::current(), vec![red], "Delete takes the swatch away");
    assert_eq!(colour(cx), Some(red), "the colour box stays open");
}

/// Live drw-note-format-lists s14: the Note editor's colour swatch opens the colour panel with its hex field holding the
/// keyboard, "000000" selected, read as a field.
#[gpui::test]
fn the_note_colour_panel_opens_with_its_hex_selected(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    let (window, editor) = drawing(cx, "note-colour-hex");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.cursor = [60.0, 40.0];
            e.tool_click(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_color(w, cx))).unwrap();
    draw(cx, window);
    let focus = cx.update_window(window, |_, w, cx| editor.read(cx).note_color_focus(w, cx)).unwrap();
    assert_eq!(focus, Some(json!({ "kind": "field", "label": null, "text": "000000", "selection": [0, 6], "all": true })));

    // Live drw-note-swatch-twice s16: the second click lands in the open panel, the keyboard with the panel; a press on
    // the Note panel off it (Flag notes) leaves the page with it, the panel open; Esc closes the colour panel only.
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| editor.read(cx).note_color_focus(w, cx)).unwrap();
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_color(w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(focus(cx), Some(json!({ "kind": "field", "label": null })));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.note_color_press_outside(w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(focus(cx), None);
    assert!(cx.update(|cx| editor.read(cx).note_color.is_some()), "the colour panel stays open");
    // (s22: Esc then, the keyboard off the panel, closes it alone too.)
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    let (color, note) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.note_color.is_some(), matches!(e.panel, Some(crate::drawing_view::Panel::Note { .. })))
    });
    assert!(!color && note, "Esc off the panel closed the colour panel ({color}), left the Note panel ({note})");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_color(w, cx))).unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_color(w, cx))).unwrap();
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    let (color, note) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.note_color.is_some(), matches!(e.panel, Some(crate::drawing_view::Panel::Note { .. })))
    });
    assert!(!color && note, "Esc closed the colour panel ({color}) and left the Note panel ({note})");
}

/// Live2 drw-revision-table-properties and -hide-callouts-ok: Esc and ✓ close a revision table's properties and drop its
/// selection.
#[gpui::test]
fn esc_and_ok_close_revision_table_properties_and_drop_the_selection(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Sel;
    let (window, editor) = drawing(cx, "revision-props-esc");
    for ok in [false, true] {
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                let id = e.current_sheet().next_table_id();
                let table = noshape_scene::drawing_tools::revision_table(id, &Default::default(), [300.0, 250.0]);
                e.edit_sheet("Revision table", cx, |s| s.tables.push(table));
                e.selection = vec![Sel::Table(id)];
                e.open_revision_props(id, cx);
            })
        });
        draw(cx, window);
        assert!(cx.update(|cx| editor.read(cx).revision_dlg.is_some()));
        cx.update(|cx| editor.update(cx, |e, cx| if ok { e.close_revision_dlg(true, cx) } else { e.cancel(cx) }));
        cx.update(|cx| {
            let e = editor.read(cx);
            assert!(e.revision_dlg.is_none() && e.selection.is_empty(), "closed by {}", if ok { "✓" } else { "Esc" });
        });
    }
}

/// Exclude from cut: where a pin's rim lies on its hole's, a click takes the pin, whose rim is nearer the viewer (live2
/// drw-section-exclude-from-cut); the block's own edge takes the block.
#[gpui::test]
fn excluding_a_part_takes_the_upper_of_two_rims_on_one_another(cx: &mut TestAppContext) {
    START.set(Some("pin-block-asm-drawing"));
    let (window, editor) = drawing(cx, "exclude-upper-rim");
    real_sheet(cx, window, &editor);
    cx.update(|cx| {
        use noshape_model::drawing::views::EdgeGeom;
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let above = |pl: &noshape_model::drawing::build::ViewPlacement| {
            let edges = &e.geoms.get(&pl.id)?.model_edges;
            let rim = |of_hole: bool| edges.iter().find_map(|m| match m.geom {
                EdgeGeom::Circle { center, radius, face_on: true, bore, .. } if bore == of_hole => Some((m.body.clone(), center, radius)),
                _ => None,
            });
            Some((*pl, rim(false)?, rim(true)?))
        };
        let (pl, (pin, c, r), (block, ..)) = b.placements.iter().find_map(above).expect("the view from above");
        let k = std::f64::consts::FRAC_1_SQRT_2 * r;
        assert_ne!(pin, block);
        assert_eq!(e.edge_body_at(pl.to_sheet([c[0] + k, c[1] + k])), Some(pin), "the rims");
        assert_eq!(e.edge_body_at(pl.to_sheet([c[0] + 0.02, c[1] + 0.004])), Some(block), "the block's side");
    });
}

/// Live2 drw-section-view-section-depth: with Section depth on (Up to entity, nothing picked), a click off the views
/// once the cutting line is placed places the view without making it: the mode tabs go and ✓ waits; picking the
/// depth entity then makes the view there.
#[gpui::test]
fn a_section_view_waits_where_it_was_placed_for_its_depth_entity(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "section-depth-placed");
    real_sheet(cx, window, &editor);
    // The document's views (the sheet shown has the pending one too).
    let views = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing.sheets[0].views.len());
    let before = views(cx);
    let (centre, corner) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let corner = g.snaps.iter().map(|s| pl.to_sheet(s.p)).min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex");
        ([(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0], corner)
    });
    let click = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = at;
                e.update_preview(cx);
                e.tool_click(w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
    };
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Section { parent: None, p0: None, line: None, partial: false, jogs: vec![] }, cx);
            e.sync_section_dlg(w, cx);
            e.set_section_mode(1, cx);
            e.toggle_section_depth(true, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    // The first click picks the view; the cut is fixed on an inference point, the left edge at mid height (live2
    // place-1118).
    click(cx, centre);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Section { parent: Some(_), line: None, .. })), "the view picked");
    click(cx, [corner[0], centre[1]]);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Section { line: Some(_), .. })), "the cutting line is placed");
    // An empty corner of the sheet, inside its frame.
    click(cx, [30.0, 30.0]);
    assert_eq!(views(cx), before, "no view before its depth entity");
    assert_eq!(cx.update(|cx| editor.read(cx).section_dlg.as_ref().and_then(|d| d.placed)), Some([30.0, 30.0]));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("ds-horiz").is_none(), "the mode tabs are gone");
    click(cx, corner);
    assert_eq!(views(cx), before + 1, "the depth entity makes the view");
    let placed = cx.update(|cx| editor.read(cx).drawing.sheets[0].views.last().map(|v| v.position)).unwrap();
    assert!((placed[1] - 30.0).abs() < 1e-6, "the view at the placement's height: {placed:?}");
}


/// Live section-probe-1121 (behaviours "drawing matrix takes"): in the Edit section panel, Esc with the just-ticked
/// Section depth checkbox focused leaves the panel open; after a click on the panel's header Esc closes it (s29).
#[gpui::test]
fn edit_sections_esc_keeps_the_panel_while_a_ticked_checkbox_has_the_focus(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "section-edit-esc");
    real_sheet(cx, window, &editor);
    let views = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing.sheets[0].views.len());
    let before = views(cx);
    let (centre, corner) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let corner = g.snaps.iter().map(|s| pl.to_sheet(s.p)).min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex");
        ([(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0], corner)
    });
    let click = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = at;
                e.update_preview(cx);
                e.tool_click(w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
    };
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Section { parent: None, p0: None, line: None, partial: false, jogs: vec![] }, cx);
            e.sync_section_dlg(w, cx);
            e.set_section_mode(1, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    click(cx, centre);
    click(cx, [corner[0], centre[1]]);
    click(cx, [30.0, 30.0]);
    assert_eq!(views(cx), before + 1, "the section view made");
    let section = cx.update(|cx| editor.read(cx).drawing.sheets[0].views.last().map(|v| v.id)).unwrap();
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.set_tool(Tool::Select, cx);
        e.open_section_edit(section, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let open = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).section_edit.is_some());
    assert!(open(cx), "Edit section open");
    // Live workflows-1123 08 s7: its Section id field focused, the letter selected.
    let (focused, selected) = cx.update(|cx| {
        let e = editor.read(cx).section_edit.as_ref().expect("open");
        (e.label_focused, e.label.0.read(cx).selected_text().to_string())
    });
    assert_eq!((focused, selected.as_str()), (true, "A"), "the Section id focused with its letter selected");
    // Live workflows-1123 08 s7-9: the section framed orange, its cut point a filled orange dot (no ring).
    let (framed, dots, rings) = cx.update(|cx| editor.update(cx, |e, cx| {
        e.update_preview(cx);
        (e.view_frames().contains(&(section, crate::drawing_view::sheet_marks().selected.hex())), e.overlay.dots.len(), e.overlay.marks.iter().filter(|m| m.1 == crate::drawing_scene::SnapMark::Circle).count())
    }));
    assert!(framed && dots > 0 && rings == 0, "editing: framed {framed}, {dots} dots, {rings} rings");
    let letters = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let hidden = e.hidden_texts(b);
        b.geometry.texts.iter().filter(|t| hidden.contains(&t.pick)).count()
    });
    assert!(letters(cx) > 0, "editing: the cutting line's letters hidden");
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("se-depth-row").expect("the Section depth row");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(gpui_kit::point(row.origin.x + px(16.), row.center().y), Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).section_edit.as_ref().is_some_and(|e| e.depth.is_some())), "Section depth ticked");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert!(open(cx), "Esc on the just-ticked checkbox leaves the panel open");
    let panel = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dr-section-edit").expect("the panel");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(gpui_kit::point(panel.origin.x + px(30.), panel.origin.y + px(14.)), Modifiers::default());
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert!(!open(cx), "after a click on its header Esc closes it");
    assert!(cx.update(|cx| editor.read(cx).overlay.dots.is_empty()), "closed: its dots gone (qa workflows-1123 08 s11-22)");
    assert_eq!(letters(cx), 0, "closed: the letters back");
}

/// live2 asm-feel (6), section-q (2): Angular with Cut angle unticked takes three clicks. The first (a view corner)
/// starts the line, which pivots about it toward the pointer; the second (the opposite corner) fixes it through that
/// point; the third places the view, which slides only along the cut's normal before it.
#[gpui::test]
fn an_angular_section_without_a_cut_angle_takes_its_line_from_two_clicks(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "section-angular-free");
    real_sheet(cx, window, &editor);
    let views = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing.sheets[0].views.len());
    let before = views(cx);
    // The first view's lower-left and upper-right corners (sheet mm).
    let (lo, hi) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let pts: Vec<[f64; 2]> = g.snaps.iter().map(|s| pl.to_sheet(s.p)).collect();
        let lo = pts.iter().copied().min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex");
        let hi = pts.iter().copied().max_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex");
        (lo, hi)
    });
    let click = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = at;
                e.update_preview(cx);
                e.tool_click(w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
    };
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Section { parent: None, p0: None, line: None, partial: false, jogs: vec![] }, cx);
            e.sync_section_dlg(w, cx);
            e.set_section_mode(2, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    click(cx, lo);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Section { p0: Some(_), line: None, .. })), "the first click starts the line");
    click(cx, hi);
    let dir = cx.update(|cx| {
        let e = editor.read(cx);
        let Tool::Section { parent: Some(pid), line: Some((a, b)), .. } = &e.tool else { panic!("the second click fixes the line") };
        let pl = e.placement(*pid).unwrap();
        let (a, b) = (pl.to_sheet(*a), pl.to_sheet(*b));
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    });
    let want = {
        let l = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2)).sqrt();
        [(hi[0] - lo[0]) / l, (hi[1] - lo[1]) / l]
    };
    assert!((dir[0] * want[1] - dir[1] * want[0]).abs() < 1e-6, "the line runs corner to corner: {dir:?} vs {want:?}");
    // The view hangs on the pointer: a move along the cut doesn't move it.
    let pending = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = at;
                e.update_preview(cx);
            })
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| editor.read(cx).pending_view().map(|v| v.position)).expect("the view on the pointer")
    };
    let off = [hi[0] + 60.0 * want[1], hi[1] - 60.0 * want[0]];
    let p1 = pending(cx, off);
    let p2 = pending(cx, [off[0] + 20.0 * want[0], off[1] + 20.0 * want[1]]);
    assert!((p1[0] - p2[0]).abs() < 1e-6 && (p1[1] - p2[1]).abs() < 1e-6, "it slides only along the cut's normal: {p1:?} {p2:?}");
    click(cx, off);
    assert_eq!(views(cx), before + 1, "the third click places the view");
}

/// Every right-click menu of ours, one entity of each kind, as live's dumps have them (live2 11-14,
/// dom/context-menus-drawing*.txt, nothing copied: no Paste; Add comment is cloud-only). `MENUDUMP <json>` prints them
/// all ({entity: [rows]}, separators "——", a submenu's label with " ▸") for docs/parity/drawing-matrix.md.
#[gpui::test]
fn drawing_context_menus_are_lives(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    HOLED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let views = g["views"].as_array().cloned().unwrap_or_default();
        let front = views.iter().find(|v| v["orientation"] == "front").cloned().unwrap_or_else(|| views[0].clone());
        let len = |e: &Value| (num(&e["b"][0]) - num(&e["a"][0])).hypot(num(&e["b"][1]) - num(&e["a"][1]));
        let edges = front["edges"].as_array().cloned().unwrap_or_default();
        let long = edges.iter().filter(|e| e["type"] == "line").max_by(|a, b| len(a).total_cmp(&len(b))).cloned().unwrap_or_default();
        let (a, b) = ([num(&long["a"][0]), num(&long["a"][1])], [num(&long["b"][0]), num(&long["b"][1])]);
        let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let mut run = |tool: &str, args: Value| {
            if let Err(e) = registry::run(ctx, registry::by_tool_name(tool).unwrap(), &args) {
                eprintln!("MENUDUMP-SKIP {tool}: {}", e.message);
            }
        };
        run("drawing_dimension", json!({ "drawing": dw, "picks": [mid], "place": [mid[0], mid[1] + 15.0] }));
        run("drawing_inspection", json!({ "drawing": dw, "action": "automatic", "scope": "sheet" }));
        run("drawing_note", json!({ "drawing": dw, "text": "NOTE", "position": [30, 40] }));
        run("drawing_callout", json!({ "drawing": dw, "anchor": mid, "position": [mid[0] + 25.0, mid[1] + 25.0], "text": "1" }));
        run("drawing_datum", json!({ "drawing": dw, "anchor": a, "position": [a[0], a[1] - 15.0], "label": "A" }));
        run("drawing_gdt", json!({ "drawing": dw, "position": [60, 60], "rows": [{ "symbol": "position", "tolerance": "⌀0.1", "datums": ["A"] }] }));
        run("drawing_surface_finish", json!({ "drawing": dw, "position": [60, 80], "value": "Ra 1.6" }));
        run("drawing_surface_finish", json!({ "drawing": dw, "position": b, "value": "Ra 3.2" }));
        run("drawing_weld", json!({ "drawing": dw, "target": b, "position": [b[0] + 20.0, b[1] + 25.0], "spec": { "arrow": { "symbol": "fillet", "size": "5" } } }));
        run("drawing_edge_condition", json!({ "drawing": dw, "target": mid, "position": [mid[0] - 20.0, mid[1] + 20.0], "rows": [{ "sign": "+", "value": 0.3 }] }));
        run("drawing_ordinate", json!({ "drawing": dw, "origin": a, "side": [a[0], a[1] - 10.0], "points": [b] }));
        run("drawing_sketch", json!({ "drawing": dw, "tool": "line", "picks": [[20, 200], [60, 200]] }));
        run("drawing_sketch", json!({ "drawing": dw, "tool": "point", "picks": [[80, 200]] }));
        run("drawing_table", json!({ "drawing": dw, "position": [20, 280], "rows": 3, "columns": 2, "header_row": true }));
        run("drawing_revision_table", json!({ "drawing": dw, "position": [300, 290] }));
        run("drawing_sketch", json!({ "drawing": dw, "tool": "corner_rectangle", "picks": [[100, 240], [140, 270]] }));
        run("drawing_hatch_region", json!({ "drawing": dw, "points": [[120, 255]] }));
        run("drawing_centerline", json!({ "drawing": dw, "kind": "two_point", "picks": [a, [a[0], a[1] + 8.0]] }));
        // A 1×1 PNG.
        let png = noshape_ui_test_support::test_dir("noshape-menu-dump").join("noshape-menu-dump.png");
        let bytes: &[u8] = &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xfc, 0xff, 0x9f, 0xa1, 0x1e, 0, 0x07, 0x82, 0x02, 0x7f, 0x3d, 0xc8, 0x48, 0xef, 0, 0, 0, 0, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82];
        if std::fs::write(&png, bytes).is_ok() {
            run("drawing_insert_image", json!({ "drawing": dw, "path": png.to_string_lossy(), "position": [200, 230], "to": [230, 260] }));
        }
    }));
    let (window, editor) = drawing(cx, "menu-dump");
    real_sheet(cx, window, &editor);
    let entities: Vec<(String, u32, [f64; 2])> = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let sheet = e.current_sheet();
        let kind = |id: u64| sheet.annotations.iter().find(|a| a.id == id).map(|a| format!("{:?}", a.kind).split([' ', '(', '{']).next().unwrap_or("").to_string()).unwrap_or_default();
        let on_edge = |id: u64| sheet.annotations.iter().any(|a| a.id == id && matches!(&a.kind, noshape_model::drawing::AnnotationKind::SurfaceFinish { on: Some(_), leaders, .. } if leaders.is_empty()));
        let mut out: Vec<(String, u32, [f64; 2])> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (pick, t) in b.picks.iter().enumerate() {
            let name = match t {
                PickTarget::Annotation(id) => match kind(*id).as_str() {
                    "Note" => "note".to_string(),
                    "Balloon" => "callout".into(),
                    "Datum" => "datum".into(),
                    "DatumTarget" => "datum-target".into(),
                    "Gdt" => "gdt".into(),
                    "SurfaceFinish" if on_edge(*id) => "surface-finish-on-edge".into(),
                    "SurfaceFinish" => "surface-finish".into(),
                    "Weld" => "weld".into(),
                    "EdgeCondition" => "edge-condition".into(),
                    "Centermark" => "centermark".into(),
                    k if k.contains("Centerline") => "centerline".into(),
                    k if k.starts_with("Ordinate") => "ordinate".into(),
                    k if k.ends_with("Dimension") => "dimension".into(),
                    k => k.to_lowercase(),
                },
                PickTarget::Inspection(_) => "inspection-item".into(),
                PickTarget::View(_) | PickTarget::Edge { .. } => "view".into(),
                PickTarget::TitleField(_) => "title-block".into(),
                PickTarget::Table(id) => match sheet.table(*id).map(|t| format!("{:?}", t.kind).split([' ', '(', '{']).next().unwrap_or("").to_string()).as_deref() {
                    Some("Revision") => "revision-table".into(),
                    Some(k) => format!("{}-table", k.to_lowercase()),
                    None => "table".into(),
                },
                PickTarget::SketchEntity(_) => "sketch".into(),
                PickTarget::Hatch(_) => "hatch".into(),
                PickTarget::Image(_) => "image".into(),
                t if format!("{t:?}").contains("Centermark") => "centermark".into(),
                _ => continue,
            };
            if seen.contains(&name) {
                continue;
            }
            // A text's middle (a callout's, away from its leader), else a line's.
            let at = b.geometry.texts.iter().find(|x| x.pick as usize == pick).map(|x| {
                let w = noshape_model::drawing::font::text_width(&x.text, x.height);
                [x.pos[0] + w / 2.0, x.pos[1] + x.height / 2.0]
            }).or_else(|| {
                b.geometry.lines.iter().find(|l| l.pick as usize == pick && l.points.len() >= 2).map(|l| [(l.points[0][0] + l.points[1][0]) / 2.0, (l.points[0][1] + l.points[1][1]) / 2.0])
            });
            // An image: the middle of its picture.
            let at = at.or_else(|| match t {
                PickTarget::Image(id) => sheet.images.iter().find(|i| i.id == *id).map(|i| [i.pos[0] + i.size[0] / 2.0, i.pos[1] + i.size[1] / 2.0]),
                _ => None,
            });
            if let Some(at) = at {
                seen.insert(name.clone());
                out.push((name, pick as u32, at));
            }
        }
        out
    });
    let flat = |entries: &[MenuEntry]| -> Vec<String> {
        entries
            .iter()
            .map(|m| match m {
                MenuEntry::Item { label, .. } => label.to_string(),
                MenuEntry::Separator => "——".into(),
                MenuEntry::Submenu(label, _) => format!("{label} ▸"),
            })
            .collect()
    };
    // The matrix's form: a submenu with its rows ("Insert ▸ Column Left | Column Right | …").
    fn full(entries: &[MenuEntry]) -> Vec<String> {
        entries
            .iter()
            .map(|m| match m {
                MenuEntry::Item { label, .. } => label.to_string(),
                MenuEntry::Separator => "——".into(),
                MenuEntry::Submenu(label, rows) => format!("{label} ▸ {}", full(rows).into_iter().filter(|r| r != "——").collect::<Vec<_>>().join(" | ")).trim_end().to_string(),
            })
            .collect()
    }
    let mut dump = serde_json::Map::new();
    let mut dump_full = serde_json::Map::new();
    let empty = cx.update(|cx| editor.update(cx, |e, cx| {
        e.cursor = [5.0, 5.0];
        e.hover = None;
        e.selection.clear();
        e.context_menu_entries(None, cx)
    }));
    dump.insert("empty-sheet".into(), json!(flat(&empty)));
    dump_full.insert("empty-sheet".into(), json!(full(&empty)));
    for (name, pick, at) in entities {
        let rows = cx.update(|cx| editor.update(cx, |e, cx| {
            e.cursor = at;
            e.hover = Some(pick);
            e.selection.clear();
            e.context_menu_entries(Some(pick), cx)
        }));
        dump.insert(name.clone(), json!(flat(&rows)));
        dump_full.insert(name, json!(full(&rows)));
    }
    // A cell of a general table and of a hole table, selected (click the table, then the cell again).
    let hole_table = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.built.as_ref()?.placements.first()?.id;
            let id = e.current_sheet().next_table_id();
            let kind = noshape_model::drawing::TableKind::Hole { view, origin: [0.0; 2], origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() };
            e.edit_sheet("Hole table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [300.0, 200.0])));
            Some(id)
        })
    });
    draw(cx, window);
    let general = cx.update(|cx| editor.read(cx).current_sheet().tables.iter().find(|t| matches!(t.kind, noshape_model::drawing::TableKind::General { .. })).map(|t| t.id));
    for (name, id) in [("table-cell", general), ("hole-table-cell", hole_table)] {
        let Some(id) = id else { continue };
        let rows = cx.update(|cx| editor.update(cx, |e, cx| {
            e.selection = vec![crate::drawing_view::Sel::Table(id)];
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (1, 0), b: (1, 0) });
            let rows = e.table_entries(id, cx);
            e.cell_sel = None;
            e.selection.clear();
            rows
        }));
        dump_full.insert(name.into(), json!(full(&rows)));
    }
    // A BOM table of the first view: its header's and row's menu (the whole table's), and a selected cell's.
    let bom = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.built.as_ref()?.placements.first()?.id;
            let id = e.current_sheet().next_table_id();
            let kind = noshape_model::drawing::TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None };
            e.edit_sheet("BOM table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [300.0, 120.0])));
            Some(id)
        })
    });
    draw(cx, window);
    if let Some(id) = bom {
        let (whole, cell) = cx.update(|cx| editor.update(cx, |e, cx| {
            e.selection = vec![crate::drawing_view::Sel::Table(id)];
            let whole = e.table_entries(id, cx);
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (1, 0), b: (1, 0) });
            let cell = e.table_entries(id, cx);
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (1, 0), b: (2, 0) });
            let cells = e.table_entries(id, cx);
            e.cell_sel = None;
            e.selection.clear();
            (whole, (cell, cells))
        }));
        let (cell, cells) = cell;
        // Live drw-table-cell-menu s23: two cells, no Resize....
        assert_eq!(full(&cells), ["Size ▸ Columns Equally | Rows Equally", "——", "Copy"], "two cells");
        dump_full.insert("bom-table-header".into(), json!(full(&whole)));
        dump_full.insert("bom-table-row".into(), json!(full(&whole)));
        assert_eq!(full(&cell), ["Size ▸ Columns Equally | Rows Equally", "Resize...", "——", "Copy"], "live's bom-table-cell");
        dump_full.insert("bom-table-cell".into(), json!(full(&cell)));
    }
    // A revision's row of the revision table (row 1: the drawing's first revision).
    let revision_row = cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.current_sheet().tables.iter().find(|t| matches!(t.kind, noshape_model::drawing::TableKind::Revision { .. }))?.id;
        Some(full(&e.revision_table_entries(id, Some((1, 0)))))
    });
    if let Some(rows) = revision_row {
        dump_full.insert("revision-table-row".into(), json!(rows));
    }
    // The sheet tree's reference row of the first view's source.
    let reference = cx.update(|cx| {
        let e = editor.read(cx);
        let sheet = e.current_sheet();
        let (key, _) = noshape_model::drawing::views::view_source(sheet, sheet.views.first()?.id)?;
        Some(full(&e.reference_menu(key.tab, None, None, None, cx)))
    });
    if let Some(rows) = reference {
        dump_full.insert("sheet-tree-part".into(), json!(rows));
    }
    let image_rows = cx.update(|cx| {
        let e = editor.read(cx);
        e.current_sheet().images.first().map(|i| full(&e.image_entries(i.id, cx)).into_iter().filter(|r| r != "Paste").collect::<Vec<_>>())
    });
    if let Some(rows) = image_rows {
        dump_full.insert("image".into(), json!(rows));
    }
    println!("MENUDUMP {}", Value::Object(dump_full));
    let tail = ["——", "Clear selection", "Zoom to fit", "Delete"];
    let with_tail = |rows: &[&str]| -> Vec<String> { rows.iter().chain(tail.iter()).map(|r| r.to_string()).collect() };
    let live: Vec<(&str, Vec<String>)> = vec![
        ("empty-sheet", ["Paste as table", "Sheet properties...", "Drawing properties...", "——", "Zoom to fit", "Zoom to window", "Zoom to sheet"].map(String::from).to_vec()),
        ("title-block", with_tail(&["Edit note...", "Explode note", "Copy", "Paste as table", "Add leader", "Move to ▸", "Bring to front", "Send to back"])),
        ("note", with_tail(&["Edit note...", "Explode note", "Copy", "Paste as table", "Add leader", "Move to ▸", "Bring to front", "Send to back"])),
        ("dimension", with_tail(&["Edit...", "Paste as table", "Unbreak dimension"])),
        ("inspection-item", ["Edit...", "Reorder inspection items...", "Remove inspection item", "Remove all inspection items", "——", "Clear selection", "Zoom to fit"].map(String::from).to_vec()),
        ("callout", with_tail(&["Edit...", "Copy", "Paste as table", "Add leader", "Remove leaders", "Move to ▸"])),
        ("datum", with_tail(&["Edit...", "Copy", "Paste as table"])),
        ("gdt", with_tail(&["Edit...", "Copy", "Paste as table", "Add leader", "Move to ▸"])),
        ("edge-condition", with_tail(&["Edit...", "Copy", "Paste as table", "Add leader", "Remove leaders", "Move to ▸"])),
        // On a value's text: Reset ordinate too (live2 drw-ordinate-value-rclick).
        ("ordinate", with_tail(&["Add to ordinate dimension group", "Edit...", "Paste as table", "Reset ordinate", "Unbreak dimension"])),
        ("revision-table", with_tail(&["Revision table properties...", "Paste as table", "Move to ▸", "Bring to front", "Send to back"])),
        ("surface-finish", with_tail(&["Edit...", "Copy", "Paste as table", "Add leader", "Move to ▸"])),
        // On an edge, no leader (live2 drw-surface-finish-flip 11-15): Flip where the free one has Add leader.
        ("surface-finish-on-edge", with_tail(&["Edit...", "Flip", "Copy", "Paste as table", "Move to ▸"])),
        ("weld", with_tail(&["Edit...", "Flip", "Copy", "Paste as table", "Move to ▸"])),
        // Live2's second pass (11-15).
        ("general-table", with_tail(&["Table properties...", "Copy", "Paste as table", "Move to ▸", "Bring to front", "Send to back", "Move to sheet..."])),
        ("centerline", ["Clear selection", "Zoom to fit", "Delete"].map(String::from).to_vec()),
        ("centermark", ["Paste as table", "Align centermark", "——", "Clear selection", "Zoom to fit"].map(String::from).to_vec()),
        ("hatch", with_tail(&["Copy", "Paste as table", "Edit hatch region..."])),
    ];
    for (entity, rows) in live {
        assert_eq!(dump.get(entity), Some(&json!(rows)), "{entity}'s menu");
    }
    // Where the runner presses an ordinate group (live drw-ordinate-add-to-group s6): off its values, no Reset ordinate.
    let ordinate = cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::OrdinateGroup { .. }))?.id;
        let text = e.ui_annotation_text(id)?;
        let w = e.ui_target_point(&json!({"annotation": text}), cx).expect("where the runner presses");
        e.cursor = e.to_sheet(e.local(w));
        Some(flat(&e.ordinate_entries(id, cx)?))
    })).expect("an ordinate group");
    // The menus above copied an annotation, so this one has Paste too.
    let ordinate: Vec<String> = ordinate.into_iter().filter(|r| r != "Paste").collect();
    assert_eq!(ordinate, with_tail(&["Add to ordinate dimension group", "Edit...", "Paste as table", "Unbreak dimension"]));
    // An image: its Switch to <file tab> row names the tab.
    let image: Vec<String> = cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.current_sheet().images.first().map(|i| i.id).expect("an image");
        // (Nothing copied: the menu drops Paste, as `context_menu_entries` does.)
        flat(&e.image_entries(id, cx)).into_iter().filter(|r| r != "Paste").collect::<Vec<_>>()
    });
    let switch = image.iter().position(|r| r.starts_with("Switch to ")).expect("Switch to …");
    assert_eq!(&image[..switch], ["Image properties...", "Show image borders", "Copy", "Paste as table", "Move to ▸", "Bring to front", "Send to back", "——"]);
    assert_eq!(&image[switch + 1..], ["——", "Clear selection", "Zoom to fit", "Delete"]);
    // With a note copied every menu gains Paste (live2: after ctrl+c on a note): the note's after Explode note.
    let note = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).map(|a| a.id)).expect("a note");
    let (pick, at) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let pick = b.picks.iter().position(|t| matches!(t, PickTarget::Annotation(id) if *id == note)).expect("the note's pick") as u32;
        let x = b.geometry.texts.iter().find(|x| x.pick == pick).expect("its text");
        (pick, [x.pos[0] + 1.0, x.pos[1] + x.height / 2.0])
    });
    let rows = cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![noshape_scene::drawing_tools::Sel::Annotation(note)];
        e.copy_entities(cx);
        e.cursor = at;
        e.hover = Some(pick);
        e.context_menu_entries(Some(pick), cx)
    }));
    assert_eq!(&flat(&rows)[..4], ["Edit note...", "Explode note", "Paste", "Copy"]);
    // Move to ▸ lists every layer, the note's own greyed; with views behind it Send to back is never greyed (live2
    // drw-note-move-to-title-block).
    let state = |label: &str| rows.iter().find_map(|e| match e {
        MenuEntry::Item { label: l, disabled, .. } if l.as_ref() == label => Some(*disabled),
        _ => None,
    });
    assert_eq!(state("Send to back"), Some(false));
    assert!(cx.update(|cx| !editor.read(cx).current_sheet().views.is_empty()));
    let layers: Vec<(String, bool)> = rows.iter().find_map(|e| match e {
        MenuEntry::Submenu(l, items) if l.as_ref() == "Move to" => Some(items.iter().filter_map(|i| match i {
            MenuEntry::Item { label, disabled, .. } => Some((label.to_string(), *disabled)),
            _ => None,
        }).collect()),
        _ => None,
    }).expect("Move to ▸");
    assert_eq!(layers, [("Border frame".into(), false), ("Border zones".into(), false), ("Title block".into(), false), ("Drawing".into(), true)]);
    // The empty sheet with the note selected: the note's menu (live2 drw-note-copy-paste s8).
    let rows = cx.update(|cx| editor.update(cx, |e, cx| {
        e.cursor = [5.0, 5.0];
        e.hover = None;
        e.context_menu_entries(None, cx)
    }));
    assert_eq!(&flat(&rows)[..4], ["Edit note...", "Explode note", "Paste", "Copy"]);
    // A title block field right-clicked with the note selected: the field joins it, their rows (live2 rmb-probe).
    let (pick, at) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let pick = b.picks.iter().position(|t| matches!(t, PickTarget::TitleField(_))).expect("a title field") as u32;
        let x = b.geometry.texts.iter().find(|x| x.pick == pick).expect("its text");
        (pick, [x.pos[0] + 0.5, x.pos[1] + x.height / 2.0])
    });
    let rows = cx.update(|cx| editor.update(cx, |e, cx| {
        e.cursor = at;
        e.hover = Some(pick);
        e.context_menu_entries(Some(pick), cx)
    }));
    assert_eq!(flat(&rows), ["Paste", "Copy", "Paste as table", "Add leader", "Move to ▸", "——", "Clear selection", "Zoom to fit", "Delete"]);
}

/// Live drw-centermark (retake 996d6b8a): a Single centermark clicked on a hole that has an automatic mark replaces it
/// and stays after Esc.
#[gpui::test]
fn a_single_centermark_over_an_automatic_one_stays_after_escape(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "centermark-over-auto");
    real_sheet(cx, window, &editor);
    let marks = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing.sheets[0].annotations.iter().filter(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Centermark { .. })).count());
    let rim = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.placements.iter().find_map(|pl| {
            let g = e.geoms.get(&pl.id)?;
            g.model_edges.iter().find_map(|m| match m.geom {
                EdgeGeom::Circle { center, radius, face_on: true, .. } => Some(pl.to_sheet([center[0] + radius, center[1]])),
                _ => None,
            })
        })
    });
    let rim = rim.expect("a hole seen face on");
    let before = marks(cx);
    // The automatic marks' lines (a replaced one's lines pick as the Single mark).
    let autos = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let b = editor.read(cx).built.clone().expect("built");
            b.geometry.lines.iter().filter(|l| matches!(b.picks.get(l.pick as usize), Some(noshape_model::drawing::build::PickTarget::AutoCentermark { .. }))).count()
        })
    };
    let auto_before = autos(cx);
    assert!(auto_before > 0, "the hole has an automatic mark");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Centermark, cx)));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.cursor = rim;
            e.update_preview(cx);
            e.tool_click(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(marks(cx), before + 1, "the Single mark is drawn at once");
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    assert_eq!(marks(cx), before + 1, "Esc keeps it");
    assert!(autos(cx) < auto_before, "in place of the automatic mark");
}

/// ☰ › Print…: the PDF it opens, and what it wrote there.
fn printed(cx: &mut TestAppContext, name: &str) -> (String, Vec<u8>) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, name);
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.print(cx)));
    assert!(cx.update(|cx| editor.read(cx).toast.is_none()), "no banner");
    for _ in 0..500 {
        if cx.opened_url().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.run_until_parked();
    }
    let url = cx.opened_url().expect("the PDF opened");
    let path = url.strip_prefix("file://").expect("a file");
    (path.to_string(), std::fs::read(path).expect("written"))
}

/// Live2 manual-4: ☰ › Print… in a drawing opens the drawing's PDF (live, pop-ups allowed: "<drawing>.pdf" in a new
/// tab ~1 s after the click), with no export banner; the bubble live shows when the browser blocks pop-ups is the
/// browser's.
#[gpui::test]
fn print_in_a_drawing_opens_its_pdf_without_a_banner(cx: &mut TestAppContext) {
    let (path, bytes) = printed(cx, "print");
    assert!(path.ends_with("Drawing 1.pdf"), "{path}");
    assert!(bytes.starts_with(b"%PDF"), "a PDF");
}

/// A drawing's paper is light in every theme, and so is its printed page: the same file in Classic, light and dark.
#[gpui::test]
fn a_drawing_prints_the_same_in_every_theme(cx: &mut TestAppContext) {
    use std::hash::{Hash as _, Hasher as _};
    let runs = noshape_ui_test_support::run_in_each_theme(module_path!(), "a_drawing_prints_the_same_in_every_theme", crate::theme::set_dark);
    let (_, bytes) = printed(cx, "print-themes");
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    let page = format!("printed {} bytes, {:x}", bytes.len(), h.finish());
    let Some(runs) = runs else { return println!("{page}") };
    for (theme, said) in ["light", "dark"].iter().zip(&runs) {
        assert!(said.contains(&page), "{theme} prints another page than Classic's ({page}): {said}");
    }
}

/// Interaction feel (pointer reach, click, drag): its own file.
mod feel;
mod two_windows;

/// Live drw-hcallout-fit 12: a hole callout lights every hole it counts (3X: the three like holes light blue), not
/// only the one it points at.
#[gpui::test]
fn a_hole_callout_lights_the_holes_it_counts(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_model::drawing::{Annotation, AnnotationKind, AnnotationRef, PointRef};
    START.set(Some("holes-plate-drawing"));
    let (window, editor) = drawing(cx, "hcallout-holes");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            // A face-on bore with others of its radius in the same view.
            let (view, me, kin) = e.built.as_ref()?.placements.iter().find_map(|pl| {
                let g = e.geoms.get(&pl.id)?;
                let bores: Vec<_> = g.model_edges.iter().filter(|m| matches!(m.geom, EdgeGeom::Circle { face_on: true, bore: true, .. })).collect();
                let me = bores.first()?;
                let EdgeGeom::Circle { radius: r, .. } = me.geom else { return None };
                let kin = bores.iter().filter(|m| matches!(m.geom, EdgeGeom::Circle { radius, .. } if (radius - r).abs() < 1e-9)).count();
                (kin >= 3).then(|| (pl.id, (*me).clone(), kin))
            })?;
            let EdgeGeom::Circle { center, radius, .. } = me.geom else { return None };
            let id = e.current_sheet().next_annotation_id();
            let a = Annotation { id, kind: AnnotationKind::HoleCallout { view, center, radius, leaders: Vec::new() }, refs: vec![AnnotationRef { slot: 0, point: PointRef::Center { body: me.body, name: (*me.name).clone() } }], ..Default::default() };
            e.edit_sheet("Hole/thread callout", cx, |s| s.annotations.push(a));
            Some((id, kin))
        })
    });
    let (id, kin) = id.expect("a view with three like holes face on");
    draw(cx, window);
    let lit = cx.update(|cx| editor.read(cx).reference_edge_picks(id).len());
    assert!(lit >= kin, "the {kin} holes it counts light, not only its own: {lit} edges");

    // Live drw-hcallout-fit 26: Override › Tolerance › Fit starts a Clearance fit with no hole class (a dimension's
    // starts User defined).
    let fit = cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.open_hole_callout(id, w, cx);
            e.edit_palette(|d| d.cur.hole.get_or_insert_with(Default::default).override_tol = true, cx);
            e.edit_palette(|d| d.tol = "Fit", cx);
            e.palette.as_ref().map(|d| (d.cur.format.fit.fit_type, d.cur.format.tolerance.clone()))
        })
    });
    let (kind, tol) = fit.unwrap().expect("the palette");
    assert_eq!(kind, noshape_model::drawing::FitType::Clearance);
    assert!(matches!(&tol, noshape_model::drawing::Tolerance::Fit { hole, .. } if hole.is_empty()), "no hole class yet: {tol:?}");

    // The Tolerance list's picture is whole beside the list's arrow.
    cx.update(|cx| editor.update(cx, |e, cx| e.edit_palette(|d| d.tol = "None", cx)));
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (picture, list) = (at("dp-htol-text"), at("dp-htol-tip"));
    // (In the middle; "1.500" is 30.4 px wide in DM Sans, wider in the test's stand-in font.)
    let (before, after) = (picture.left() - list.left(), list.right() - noshape_ui::length::slot_sm() - picture.right());
    assert!(!noshape_ui::floating() || (before > px(0.) && (before - after).abs() < px(1.) && before + picture.size.width / 2. >= px(30.4 / 2. + 4.)), "{picture:?} in {list:?}");
}

/// Live drw-hole-table-cell-panel 13: a click in a size's merged SIZE cell outlines the whole cell (A1–A3), not the
/// row under the pointer.
#[gpui::test]
fn a_merged_hole_size_cell_is_outlined_whole(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_model::drawing::{Table, TableKind};
    START.set(Some("holes-plate-drawing"));
    let (window, editor) = drawing(cx, "hole-merged-cell");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.built.as_ref()?.placements.iter().find(|pl| {
                e.geoms.get(&pl.id).is_some_and(|g| g.model_edges.iter().filter(|m| matches!(m.geom, EdgeGeom::Circle { face_on: true, bore: true, .. })).count() >= 3)
            })?.id;
            let id = e.current_sheet().next_table_id();
            let kind = TableKind::Hole { view, origin: [0.0; 2], origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() };
            e.edit_sheet("Hole table", cx, |s| s.tables.push(Table::new(id, kind, [300.0, 250.0])));
            Some(id)
        })
    });
    let id = id.expect("a view with holes face on");
    draw(cx, window);
    cx.update(|cx| {
        editor.update(cx, |e, _| {
            let l = e.built.as_ref().and_then(|b| b.table_layout(id)).cloned().expect("laid out");
            let m = *l.merges.iter().find(|m| m.rows > 1).expect("a size over two or more rows");
            e.selection = vec![crate::drawing_view::Sel::Table(id)];
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (m.row + 1, m.col), b: (m.row + 1, m.col) });
            let t0 = l.title as usize;
            let whole = ([l.xs[m.col], l.ys[t0 + m.row + m.rows]], [l.xs[m.col + m.cols], l.ys[t0 + m.row]]);
            assert_eq!(e.cell_sel_rect(), Some(whole), "the merged cell's outline, {m:?}");
        })
    });
}

/// Live drw-hole-table-properties s7-s10: Hole table properties… lights the whole table and its origin's dot; Escape
/// leaves nothing lit.
#[gpui::test]
fn hole_table_properties_keep_the_table_and_its_origin_lit(cx: &mut TestAppContext) {
    use crate::drawing_view::Sel;
    use noshape_model::drawing::{Table, TableKind};
    START.set(Some("holes-plate-drawing"));
    let (window, editor) = drawing(cx, "hole-props-lit");
    real_sheet(cx, window, &editor);
    let (id, view) = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.built.as_ref().expect("built").placements[0].id;
            let id = e.current_sheet().next_table_id();
            let kind = TableKind::Hole { view, origin: [-0.02, -0.02], origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() };
            e.edit_sheet("Hole table", cx, |s| s.tables.push(Table::new(id, kind, [300.0, 250.0])));
            (id, view)
        })
    });
    draw(cx, window);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.selection = vec![Sel::Table(id)];
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (1, 0), b: (1, 0) });
            e.open_hole_table_props(id, cx);
            assert_eq!(e.selection, vec![Sel::Table(id)], "the table stays selected");
            assert!(e.cell_sel.is_none(), "whole, not a cell");
            let at = e.placement(view).expect("placed").to_sheet([-0.02, -0.02]);
            assert_eq!(e.hole_props_origins(), vec![(view, at)], "the origin's dot");
        })
    });
    draw(cx, window);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.close_hole_table_props(false, cx);
            assert!(e.selection.is_empty() && e.hole_props_origins().is_empty(), "closed, nothing lit");
        })
    });
}

/// Live drw-hole-table-cell-panel 13: the merged SIZE cell of A1–A3 lights those holes (their circles and centre
/// marks) and their three tags blue.
#[gpui::test]
fn a_hole_size_cell_lights_its_holes_and_tags(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_model::drawing::{Table, TableKind};
    START.set(Some("holes-plate-drawing"));
    let (window, editor) = drawing(cx, "hole-cell-lit");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.built.as_ref()?.placements.iter().find(|pl| {
                e.geoms.get(&pl.id).is_some_and(|g| g.model_edges.iter().filter(|m| matches!(m.geom, EdgeGeom::Circle { face_on: true, bore: true, .. })).count() >= 3)
            })?.id;
            let id = e.current_sheet().next_table_id();
            let kind = TableKind::Hole { view, origin: [0.0; 2], origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() };
            e.edit_sheet("Hole table", cx, |s| s.tables.push(Table::new(id, kind, [300.0, 250.0])));
            Some(id)
        })
    });
    let id = id.expect("a view with holes face on");
    draw(cx, window);
    cx.update(|cx| {
        editor.update(cx, |e, _| {
            assert_eq!(e.hole_cells_lit(), (Vec::new(), Vec::new()), "nothing selected, nothing lit");
            let l = e.built.as_ref().and_then(|b| b.table_layout(id)).cloned().expect("laid out");
            let m = *l.merges.iter().find(|m| m.rows > 1).expect("a size over two or more rows");
            e.selection = vec![crate::drawing_view::Sel::Table(id)];
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (m.row, m.col), b: (m.row, m.col) });
            let (picks, texts) = e.hole_cells_lit();
            assert_eq!(texts.len(), m.rows, "one tag per row of the size");
            assert!(picks.len() >= m.rows, "each hole's circle (and centre mark): {} picks", picks.len());
            // One row's cell (TAG) lights its own hole alone.
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (m.row, 0), b: (m.row, 0) });
            assert_eq!(e.hole_cells_lit().1.len(), 1);
        })
    });
}

/// Live behaviours "feel coverage (11-20)" D2: a dimension dragged by its text from unselected ends unselected (tan
/// hover with grips while the pointer is on it), its move one edit; a selected one stays selected and its palette
/// opens (live drwm-2 d5).
/// Live drw-triage-1126 (2): the runner grabs a note where live's recorder presses one, its insertion point (the
/// placing click), and a drag from there moves it by the drag.
#[gpui::test]
fn the_runner_grabs_a_note_at_its_insertion_point(cx: &mut TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    let (window, editor) = drawing(cx, "note-grab");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.open_note_panel(None, [60.0, 40.0], w, cx);
        if let Some(crate::drawing_view::Panel::Note { input, .. }) = &mut e.panel {
            input.update(cx, |s, cx| s.set_value("TEMP", w, cx));
        }
        e.apply_panel(cx);
    }))
    .unwrap();
    draw(cx, window);
    let to_window = |cx: &mut TestAppContext, p: [f64; 2]| cx.update(|cx| {
        let e = editor.read(cx);
        let l = e.sheet_to_local(p);
        e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
    });
    let at = cx.update(|cx| editor.read(cx).ui_target_point(&json!({"annotation": "TEMP"}), cx)).expect("where the runner presses");
    let placed = to_window(cx, [60.0, 40.0]);
    let mm = f32::from(to_window(cx, [70.0, 40.0]).x - placed.x) / 10.0;
    assert!(f32::from(at.x - placed.x).abs() < mm && f32::from(at.y - placed.y).abs() < mm, "{at:?} vs placed {placed:?} ({mm} px/mm)");
    let position = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).map(|a| a.position).expect("the note")
    });
    let before = position(cx);
    let to = at + Point::new(px(40.0 * mm), px(0.));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.on_mouse_move(&MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
        e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
        for k in 1..=4 {
            let p = at + Point::new(px(10.0 * mm * k as f32), px(0.));
            e.on_mouse_move(&MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() }, w, cx);
        }
        e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let after = position(cx);
    assert!((after[0] - before[0] - 40.0).abs() < 0.5 && (after[1] - before[1]).abs() < 0.5, "moved 40 mm right: {before:?} → {after:?}");
}

/// Live hm1224-drw-dimdrag2 (two takes alike): a dimension moves by its text, from 8 px on (6 px is a click), and by an
/// arrow; pressed on its line it doesn't, and the release leaves nothing selected; Esc while held puts it back at once
/// and the release selects it.
#[gpui::test]
fn a_dimension_moves_by_its_text_or_an_arrow_only(cx: &mut TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-drag-handles");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    // The middles of its text and of an arrow, and a point of its dimension line away from both.
    let spots = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let (b, picks) = (e.built.clone().unwrap(), e.picks_of(Sel::Annotation(id)));
            let mid = |q: &[[f64; 2]]| [q.iter().map(|p| p[0]).sum::<f64>() / q.len() as f64, q.iter().map(|p| p[1]).sum::<f64>() / q.len() as f64];
            let text = mid(&noshape_model::drawing::font::text_box(b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text")));
            let fills = b.geometry.annotation_fills.iter().find(|(a, _)| *a == id).expect("its arrows").1.clone();
            let arrow = mid(&b.geometry.fills[fills.start].points);
            let far = e.pk().tol_mm(20.0);
            let line = b.geometry.lines.iter().filter(|l| picks.contains(&l.pick))
                .flat_map(|l| l.points.windows(2).flat_map(|w| (1..10).map(|k| k as f64 / 10.0).map(|t| [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t])).collect::<Vec<_>>())
                .find(|p| !b.on_dimension_handle(id, *p, far))
                .expect("a point of its lines away from the text and the arrows");
            [text, arrow, line].map(|p| {
                let l = e.sheet_to_local(p);
                e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
            })
        })
    };
    let place = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).map(|a| format!("{:?}", a.kind))).unwrap();
    let selected = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).selection.clone());
    let drag = |cx: &mut TestAppContext, spot: usize, by: f32, escape: bool| {
        let at = spots(cx)[spot];
        let (held, back) = cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.close_palette(cx);
            e.on_mouse_move(&MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
            e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
            for k in 1..=4 {
                let p = at + Point::new(px(0.), px(-by * k as f32 / 4.));
                e.on_mouse_move(&MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() }, w, cx);
            }
            let held = e.preview.is_some();
            if escape {
                e.cancel(cx);
                e.on_mouse_move(&MouseMoveEvent { position: at + Point::new(px(0.), px(-by - 5.)), pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() }, w, cx);
            }
            let back = e.preview.is_none() && e.selection.is_empty();
            e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: at + Point::new(px(0.), px(-by)), modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            (held, back)
        }))
        .unwrap();
        draw(cx, window);
        (held, back)
    };
    let start = place(cx);
    for by in [3., 6.] {
        assert!(!drag(cx, 0, by, false).0, "{by} px off the text");
        assert_eq!((place(cx), selected(cx)), (start.clone(), vec![Sel::Annotation(id)]), "{by} px: a click");
        cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    }
    for picked in [vec![], vec![Sel::Annotation(id)]] {
        cx.update(|cx| editor.update(cx, |e, _| e.selection = picked.clone()));
        assert!(!drag(cx, 2, 40., false).0, "by its line");
        assert_eq!((place(cx), selected(cx)), (start.clone(), vec![]), "by its line, {picked:?} selected before");
    }
    assert_eq!(drag(cx, 0, 40., true), (true, true), "Esc: back at once, nothing lit");
    assert_eq!((place(cx), selected(cx)), (start.clone(), vec![Sel::Annotation(id)]), "after the release");
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    assert!(drag(cx, 0, 8., false).0, "8 px off the text");
    let moved = place(cx);
    assert_ne!(moved, start);
    assert!(drag(cx, 1, 30., false).0, "by an arrow");
    assert_ne!(place(cx), moved);
}

#[gpui::test]
fn a_dimension_dragged_from_unselected_ends_unselected(cx: &mut TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-drag-unselected");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    let text_at = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let (b, picks) = (e.built.clone().unwrap(), e.picks_of(Sel::Annotation(id)));
            let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("the dimension's text").pos;
            let l = e.sheet_to_local(t);
            e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
        })
    };
    let drag = |cx: &mut TestAppContext, dy: f32| {
        let at = text_at(cx);
        let to = at + Point::new(px(0.), px(dy));
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.on_mouse_move(&MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
            e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
            for k in 1..=4 {
                let p = at + Point::new(px(0.), px(dy * k as f32 / 4.));
                e.on_mouse_move(&MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() }, w, cx);
            }
            e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let place = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).map(|a| format!("{:?}", a.kind))).unwrap();
    let before = place(cx);
    drag(cx, -30.);
    assert_ne!(place(cx), before, "moved");
    assert!(cx.update(|cx| editor.read(cx).selection.is_empty()), "not selected after the drag");
    assert!(cx.update(|cx| editor.read(cx).palette.is_none()), "no palette after a drag from unselected");
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::Annotation(id)]));
    drag(cx, 20.);
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![Sel::Annotation(id)], "a selected one stays selected");
    assert_eq!(cx.update(|cx| editor.read(cx).palette.as_ref().map(|p| p.id)), Some(id), "live drwm-2 d5: its palette opens on release");
    // With its palette open: no flip diamonds (layer 21) nor end dots, only the attachment dots (live drwm-2 d5-d7).
    let (diamonds, covers) = cx.update(|cx| editor.update(cx, |e, _| {
        let scene = e.build_scene();
        (scene.instances.iter().any(|i| i.layer == 21), scene.instances.iter().any(|i| i.layer == 19))
    }));
    assert!(!diamonds, "no diamonds while the palette is open");
    assert!(!covers, "its arrowheads drawn (not covered for end dots)");
    // Live drwm-5: the dimension is tan while its palette is open, the pointer 25 px off it too; well away, the
    // palette closes by itself and the dimension is left unselected.
    let (origin, at) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.bounds.origin, e.palette.as_ref().and_then(|p| p.at).expect("the palette drawn"))
    });
    let hover_to = |cx: &mut TestAppContext, x: f32, y: f32| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.on_mouse_move(&MouseMoveEvent { position: origin + Point::new(px(x), px(y)), pressed_button: None, modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let looks = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let scene = editor.read(cx).build_scene();
            let has = |c: u32| scene.instances.iter().any(|i| i.layer == -4 && i.color == crate::theme::lin(c));
            (has(crate::drawing_view::sheet_marks().hover.hex()), has(crate::drawing_view::sheet_marks().selected.hex()))
        })
    };
    hover_to(cx, at[0] + 407. + 25., at[1] + 60.);
    assert!(cx.update(|cx| editor.read(cx).palette.is_some()), "25 px off the palette: still open");
    assert_eq!(looks(cx), (true, false), "the dimension tan, not orange");
    // A click on its own text keeps the palette (live drw-dimension-hover-matrix d7: a double-click there).
    let text = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let t = b.geometry.texts.iter().find(|t| b.picks.get(t.pick as usize) == Some(&noshape_model::drawing::build::PickTarget::Annotation(id))).map(|t| t.pos).expect("its text");
        let l = e.sheet_to_local(t);
        e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
    });
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.on_mouse_move(&MouseMoveEvent { position: text, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
        e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: text, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
        e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: text, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).palette.as_ref().map(|p| p.id)), Some(id), "a click on its text: the palette stays");
    // A double-click there through the window, as the ui-script sends it (drwm d7).
    let halo = cx.update(|cx| editor.read(cx).palette.as_ref().and_then(|p| p.at)).expect("drawn");
    assert!(f32::from(text.x - origin.x) > halo[0] - 40., "the text inside the palette's halo: {text:?} {halo:?} {origin:?}");
    {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        for n in 1..=2 {
            vcx.simulate_event(MouseDownEvent { button: MouseButton::Left, position: text, modifiers: Modifiers::default(), click_count: n, first_mouse: false });
            vcx.simulate_event(MouseUpEvent { button: MouseButton::Left, position: text, modifiers: Modifiers::default(), click_count: n });
        }
    }
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).palette.as_ref().map(|p| p.id)), Some(id), "a double-click on its text: the palette stays");
    let far = [8f32, 8f32];
    assert!(at[0] - far[0] > 150. || at[1] - far[1] > 150., "the far point is well away");
    hover_to(cx, far[0], far[1]);
    assert!(cx.update(|cx| editor.read(cx).palette.is_none()), "well away: the palette closed");
    assert!(cx.update(|cx| editor.read(cx).selection.is_empty()), "and the dimension unselected");
    assert_eq!(looks(cx), (false, false), "drawn black");
}

/// Live parity-open-1120 dr2 (DRW-MULTI-VIEW-MENU): two views selected, the menu is Show/hide ▸ (hidden lines, shaded
/// view, threads, faulty parts, center of mass) · Tangent edges ▸ · Adjust linestyle... · View properties... · Move to
/// sheet... · Copy · Paste as table · Clear selection · Zoom to fit · Delete.
#[gpui::test]
fn two_views_menu_as_live(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "multi-view-menu");
    real_sheet(cx, window, &editor);
    let rows = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.selection = e.current_sheet().views.iter().take(2).map(|v| Sel::View(v.id)).collect();
            assert_eq!(e.selection.len(), 2, "two views");
            e.multi_selection_entries(cx)
        })
    });
    fn labels(entries: &[MenuEntry]) -> Vec<String> {
        entries
            .iter()
            .filter_map(|m| match m {
                MenuEntry::Item { label, .. } => Some(label.to_string()),
                MenuEntry::Separator => None,
                MenuEntry::Submenu(label, rows) => Some(format!("{label} ▸ {}", labels(rows).join(" | "))),
            })
            .collect()
    }
    // (Paste is there only while views are copied: the tests share the clipboard.)
    let got: Vec<String> = labels(&rows).into_iter().filter(|l| l != "Paste").collect();
    let show = "Show/hide ▸ Show hidden lines | Show shaded view | Hide threads | Show faulty parts | Show center of mass";
    assert_eq!(got.first().map(String::as_str), Some(show));
    assert!(got[1].starts_with("Tangent edges ▸"), "{got:?}");
    assert_eq!(got[2..], ["Adjust linestyle...", "View properties...", "Move to sheet...", "Copy", "Paste as table", "Clear selection", "Zoom to fit", "Delete"]);
}

/// Live drw-view-tangent-edges-menu (gap-audit-drw-1126): the Isometric view's menu has Rotate view and no Suppress
/// alignment with parent; its Tangent edges ▸ greys the current style (Solid), checking none.
#[gpui::test]
fn the_isometric_views_menu_as_live(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "iso-view-menu");
    real_sheet(cx, window, &editor);
    let rows = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let sheet = e.current_sheet();
            let iso = sheet.views.iter().map(|v| v.id).find(|id| noshape_model::drawing::views::is_isometric(sheet, *id)).expect("an isometric view");
            e.onshape_view_entries(iso, cx)
        })
    });
    let labels: Vec<String> = rows.iter().filter_map(|m| match m {
        MenuEntry::Item { label, .. } | MenuEntry::Submenu(label, _) => Some(label.to_string()),
        MenuEntry::Separator => None,
    }).collect();
    assert!(labels.iter().any(|l| l == "Rotate view"), "{labels:?}");
    assert!(!labels.iter().any(|l| l.contains("alignment with parent")), "{labels:?}");
    let tangent = rows.iter().find_map(|m| match m {
        MenuEntry::Submenu(label, rows) if label.as_ref() == "Tangent edges" => Some(rows.clone()),
        _ => None,
    }).expect("Tangent edges");
    let got: Vec<(String, bool, bool)> = tangent.iter().filter_map(|m| match m {
        MenuEntry::Item { label, checked, disabled, .. } => Some((label.to_string(), *checked, *disabled)),
        _ => None,
    }).collect();
    let want = [("Hidden", false, false), ("Solid", false, true), ("Phantom", false, false)].map(|(l, c, d)| (l.to_string(), c, d));
    assert_eq!(got, want);
}

/// A view of another document's assembly (live hm1229-asm-linkedsub-draw3): its menu opens the linked document instead of
/// switching to a tab here, and what its menu and View properties name is that document's.
#[gpui::test]
fn a_linked_assemblys_view_opens_its_document(cx: &mut TestAppContext) {
    SETUP.set(Some(|ctx, dw| {
        let dir = noshape_ui_test_support::test_dir("noshape-drawing-ui-linked-assembly-lib");
        std::fs::create_dir_all(&dir).unwrap();
        let lib = dir.join("lib.noshape");
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", lib.display()));
        }
        let lib = lib.to_str().unwrap();
        {
            let mut ctx = Ctx::new();
            call(&mut ctx, "document_create", json!({ "path": lib }));
            let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
            let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }));
            call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm" } }));
            call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1" }));
            call(&mut ctx, "tab_rename", json!({ "tab": "Assembly 1", "name": "Gearbox" }));
            call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
        }
        call(ctx, "drawing_insert_view", json!({ "drawing": dw, "source": "Part Studio 1", "orientation": "front", "position": [100, 90] }));
        call(ctx, "drawing_insert_view", json!({ "drawing": dw, "document": lib, "version": "V1", "source": "Gearbox", "orientation": "front", "position": [250, 90] }));
    }));
    let (window, editor) = drawing(cx, "linked-assembly");
    geometry_in(cx, window, &editor);
    let views: Vec<(noshape_model::drawing::ViewId, bool)> = cx.update(|cx| editor.read(cx).current_sheet().views.iter().map(|v| (v.id, v.pinned.is_some())).collect());
    let one = |linked: bool| views.iter().find(|v| v.1 == linked).expect("a view").0;
    let menu = |cx: &mut TestAppContext, id| -> Vec<String> {
        cx.update(|cx| editor.read(cx).onshape_view_entries(id, cx))
            .iter()
            .filter_map(|m| match m {
                MenuEntry::Item { label, .. } | MenuEntry::Submenu(label, _) => Some(label.to_string()),
                MenuEntry::Separator => None,
            })
            .collect()
    };
    let own = menu(cx, one(false));
    assert!(own.iter().any(|l| l == "Switch to Part Studio 1") && !own.iter().any(|l| l == "Open linked document"), "{own:?}");
    let linked = menu(cx, one(true));
    let at = |label: &str| linked.iter().position(|l| l == label).unwrap_or_else(|| panic!("no {label}: {linked:?}"));
    assert_eq!((at("Rotate view") + 1, at("Open linked document") + 1), (at("Open linked document"), at("Move to sheet...")), "{linked:?}");
    assert!(!linked.iter().any(|l| l.starts_with("Switch to")), "{linked:?}");
    at("Insert BOM for Gearbox ...");

    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.linked_view(one(false), cx).is_none());
        let l = e.linked_view(one(true), cx).expect("another document's");
        assert_eq!((l.document.as_str(), l.version.as_str()), ("lib", "V1"));
    });
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_props(one(true), w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).view_props.is_some()), "View properties is open");
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("vp-explode").is_some(), "an assembly's Explode/Position");
}

/// Live ct-2-add (cfg-choosers-1120): the Custom table dialog's Add and Insert are 26 px, 2 px apart; the fixed corners
/// 26 px on a 52 px pitch, 15 px in.
#[gpui::test]
fn custom_table_dialog_rows_as_live(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "custom_table_dialog_rows_as_live", crate::theme::set_dark) {
        return;
    }
    use noshape_scene::drawing_tools::{TableTool, Tool};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "ct-rows");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Custom, view: None, origin: None }, cx)));
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let at = |vcx: &mut gpui_kit::VisualTestContext, id: &'static str| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
    let (dlg, add, insert) = (at(&mut vcx, "dr-custom-dlg"), at(&mut vcx, "ct-add"), at(&mut vcx, "ct-insert"));
    assert_eq!((add.size.height, insert.size.height), (px(26.), px(26.)), "Add and Insert");
    assert_eq!(insert.origin.y - add.bottom(), px(2.), "2 px apart");
    let (c0, c1) = (at(&mut vcx, "ct-corner-0"), at(&mut vcx, "ct-corner-1"));
    assert_eq!(c0.size.width, px(26.), "a corner button");
    assert_eq!((c0.origin.x - dlg.origin.x, c1.origin.x - c0.origin.x), (px(15.), px(52.)), "15 px in, 52 px apart");
}

/// Live hm1228-drw-cfgasm4, hm1227-drw-panelchain: Insert view on a sheet with views has the drawing's source chosen, its
/// Front at the pointer, and lists the drawing's own sources only; a sheet without views opens it empty.
#[gpui::test]
fn insert_view_opens_with_the_drawings_own_source(cx: &mut TestAppContext) {
    use noshape_model::drawing::{ViewKind, ViewOrientation};
    use noshape_scene::drawing_tools::Tool;
    for with_views in [false, true] {
        SUGGESTED.set(with_views);
        let (window, editor) = drawing(cx, "insert-own-source");
        if with_views {
            real_sheet(cx, window, &editor);
        }
        cx.update(|cx| editor.update(cx, |e, cx| e.open_insert_panel(cx)));
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            let shown = e.current_sheet().real_views().find_map(|v| if let ViewKind::Base { source, part, .. } = &v.kind { Some((*source, part.clone())) } else { None });
            assert_eq!(shown.is_some(), with_views);
            let Some((tab, body)) = shown else {
                assert!(e.insert.panel && matches!(e.tool, Tool::Select), "no views: empty");
                return;
            };
            let Tool::InsertView { source, orientation, part } = &e.tool else { panic!("{:?}", e.tool) };
            assert_eq!((*source, *orientation, part.clone()), (tab, ViewOrientation::Front, body));
            assert_eq!(e.insert_source_names(cx).len(), 1, "one source, no \"(all parts)\"");
        });
    }
}

/// Live hm1230-drw-firsta4: Insert's chooser opens with every studio closed, also one opened the time before.
#[gpui::test]
fn inserts_chooser_opens_with_its_studios_closed(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "chooser-closed-again");
    real_sheet(cx, window, &editor);
    let studio = cx.update(|cx| editor.read(cx).drawing_sheet().views.iter().find_map(|v| match &v.kind {
        noshape_model::drawing::ViewKind::Base { source, .. } => Some(*source),
        _ => None,
    }))
    .expect("a base view");
    cx.update(|cx| editor.update(cx, |e, cx| e.open_insert_panel(cx)));
    for time in ["first", "second"] {
        cx.update(|cx| editor.update(cx, |e, cx| e.open_insert_chooser(cx)));
        draw(cx, window);
        assert!(cx.update(|cx| editor.read(cx).chooser.open.is_empty()), "{time} time: closed");
        press(cx, window, &format!("dr-ch-ps-{studio}"));
        draw(cx, window);
        assert_eq!(cx.update(|cx| editor.read(cx).chooser.open.clone()), [studio], "{time} time: its click opens it");
        press(cx, window, "dr-chooser-close");
        draw(cx, window);
    }
}

/// Live drw-chooser-sort: Insert view, Insert, Sort: the order in use is the highlighted row; after a pick Escape closes
/// the chooser, its panel stays, and the next Escape ends Insert view.
#[gpui::test]
fn escape_after_the_choosers_sort_closes_it_then_the_tool(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "chooser-sort-esc");
    real_sheet(cx, window, &editor);
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("escape", noshape_app_core::actions::Cancel, Some("Drawing && !Input"))]));
    cx.update(|cx| editor.update(cx, |e, cx| e.open_insert_panel(cx)));
    draw(cx, window);
    cx.update(|cx| editor.update(cx, |e, cx| e.open_insert_chooser(cx)));
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        (e.insert.chooser.is_some(), e.insert.panel || matches!(e.tool, noshape_scene::drawing_tools::Tool::InsertView { .. }))
    });
    let mut seen = vec![state(cx)];
    press(cx, window, "dr-ch-sort");
    draw(cx, window);
    let row = cx.update(|cx| crate::os_ui::open_dropdown_bounds("dr-ch-sort-dd", cx)).expect("the Sort menu");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_click(gpui_kit::point(row.center().x, row.bottom() - px(14.)), Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).chooser.desc), "Name: Z → A picked");
    for _ in 0..2 {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
        seen.push(state(cx));
    }
    assert_eq!(seen, [(true, true), (false, true), (false, false)], "(chooser, panel) open: at first, after each Escape");
}

/// Live drawing/262 (dom drawing-custom-table-select-part-studio): Custom table › Add opens "Select a Part Studio",
/// the Insert view chooser's look (Current document | Other documents, the document, Part Studios only, no kinds,
/// filters or Import), 40 px right of the dialog; a pick is the table's Part Studio and closes it; Esc closes it too.
#[gpui::test]
fn custom_table_add_picks_a_part_studio_in_the_chooser(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "ct-studio-chooser");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Custom, view: None, origin: None }, cx)));
    draw(cx, window);
    press(cx, window, "ct-add");
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        (e.chooser.studio, e.insert.chooser, e.custom_tables.dlg.as_ref().map(|d| (d.studio, d.version.clone(), d.picker.is_some())))
    });
    let (studio_mode, open, _) = state(cx);
    assert!(studio_mode && open == Some(0), "the chooser in its studio mode");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for gone in ["dr-ch-ps", "dr-ch-import"] {
        assert!(vcx.debug_bounds(gone).is_none(), "no {gone}");
    }
    let (dlg, chooser) = (vcx.debug_bounds("dr-custom-dlg").expect("the dialog"), vcx.debug_bounds("dr-chooser").expect("the chooser"));
    let apart = if noshape_ui::floating() { px(8.) } else { px(40.) };
    assert!((chooser.left() - (dlg.right() + apart)).abs() < px(1.), "{apart} right of the dialog: {dlg:?} {chooser:?}");
    let studio = cx.update(|cx| editor.read(cx).doc.read(cx).session.doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).map(|t| t.id)).unwrap();
    press(cx, window, &format!("dr-ch-ps-{studio}"));
    let (studio_mode, open, dlg) = state(cx);
    assert!(!studio_mode && open.is_none(), "a pick closes it");
    assert_eq!(dlg, Some((Some(studio), None, false)), "the table's Part Studio, this workspace's");
    press(cx, window, "ct-add");
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(gpui_kit::component::input::Escape), cx)).unwrap();
    draw(cx, window);
    let (studio_mode, open, dlg) = state(cx);
    assert!(!studio_mode && open.is_none() && dlg.as_ref().is_some_and(|d| !d.2), "Esc closes it, the dialog stays: {dlg:?}");
    // Esc reaching the drawing (the app's Cancel) closes it the same, and the next one ends the tool and its dialog
    // (live drw-custom-table-add 9-10).
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("escape", noshape_app_core::actions::Cancel, Some("Drawing && !Input"))]));
    press(cx, window, "ct-add");
    cx.update_window(window, |_, w, cx| { let f = editor.read(cx).focus.clone(); w.focus(&f, cx) }).unwrap();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    let (studio_mode, open, dlg) = state(cx);
    assert!(!studio_mode && open.is_none() && dlg.as_ref().is_some_and(|d| !d.2), "the first Esc closes the chooser only: {dlg:?}");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    let (_, _, dlg) = state(cx);
    let select = cx.update(|cx| matches!(editor.read(cx).tool, Tool::Select));
    assert!(dlg.is_none() && select, "the second Esc closes Custom table: {dlg:?}");
}

/// Live iv-2 (DRW-CHOOSER-SORT): the chooser lists the studios by name, A → Z; its sort button's Name: Z → A
/// reverses them.
#[gpui::test]
fn the_chooser_sorts_studios_by_name(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, _| {
        call(ctx, "tab_create", json!({ "kind": "partstudio", "name": "Zed studio" }));
        call(ctx, "tab_create", json!({ "kind": "partstudio", "name": "a studio" }));
    }));
    let (window, editor) = drawing(cx, "chooser-sort");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Custom, view: None, origin: None }, cx)));
    draw(cx, window);
    press(cx, window, "ct-add");
    let ids: Vec<(String, noshape_model::document::TabId)> = cx.update(|cx| {
        let doc = &editor.read(cx).doc.read(cx).session.doc;
        doc.ordered_tabs().into_iter().filter(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).map(|t| (t.name.clone(), t.id)).collect()
    });
    let order = |cx: &mut TestAppContext| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let mut rows: Vec<(gpui_kit::Pixels, String)> = ids.iter().map(|(n, id)| (vcx.debug_bounds(Box::leak(format!("dr-ch-ps-{id}").into_boxed_str())).expect("a studio row").origin.y, n.clone())).collect();
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        rows.into_iter().map(|r| r.1).collect::<Vec<_>>()
    };
    assert_eq!(order(cx), ["a studio", "Part Studio 1", "Zed studio"], "A → Z");
    pick(cx, window, "dr-ch-sort", "Name: Z → A");
    assert_eq!(order(cx), ["Zed studio", "Part Studio 1", "a studio"], "Z → A");
}

/// Live cfg-choosers-1120: a configured studio's row in Select a Part Studio has a › that shows its inputs under it
/// (a list per input) and the configuration buttons; the studio picked takes the configuration set there.
#[gpui::test]
fn custom_table_add_takes_a_configured_studios_configuration(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, _| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
    }));
    let (window, editor) = drawing(cx, "ct-studio-config");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Custom, view: None, origin: None }, cx)));
    draw(cx, window);
    press(cx, window, "ct-add");
    let (studio, input, large) = cx.update(|cx| {
        let doc = &editor.read(cx).doc.read(cx).session.doc;
        let tab = doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap();
        let noshape_model::TabContent::PartStudio(ps) = &tab.content else { unreachable!() };
        let i = ps.configuration.inputs.first().expect("Size").clone();
        let noshape_model::configuration::ConfigInputKind::List { options, .. } = &i.kind else { panic!("a list") };
        (tab.id, i.id.clone(), options.iter().find(|o| o.name == "Large").expect("Large").id.clone())
    });
    let list = format!("dr-ch-cfg-{studio}-{input}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds(Box::leak(format!("dr-ch-cfg-last-{studio}").into_boxed_str())).is_some(), "its configuration buttons");
    assert!(vcx.debug_bounds(Box::leak(list.clone().into_boxed_str())).is_none(), "its inputs folded");
    press(cx, window, &format!("dr-ch-cfg-exp-{studio}"));
    assert!(cx.update(|cx| editor.read(cx).chooser.studio), "the › keeps the chooser open");
    pick(cx, window, &list, "Large");
    press(cx, window, &format!("dr-ch-ps-{studio}"));
    let config = cx.update(|cx| editor.read(cx).custom_tables.dlg.as_ref().map(|d| (d.studio, d.config.0.get(&input).cloned())));
    assert_eq!(config, Some((Some(studio), Some(large))), "the studio at Size Large");
}

/// Live drw-sheet-ref-change-config s2: hovered, a reference's row has a card beside it, level with its top: its name and
/// badge, then its configuration's lines; it stays while the row's menu is open (qa DRW-CONFIG-REFERENCE-TOOLTIP-NEWLINE:
/// the hover panicked).
#[gpui::test]
fn a_configured_references_hover_shows_its_card(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, _| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
    }));
    let (window, editor) = drawing(cx, "ref-card");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    draw(cx, window);
    draw(cx, window);
    let bounds = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id);
    let row = bounds(cx, "sheets-hover:dr-sheet-ref-0-0").expect("the reference's row");
    assert!(bounds(cx, "ref-card").is_none(), "no card before the hover");
    let hover = |cx: &mut TestAppContext, p: Point<gpui_kit::Pixels>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
        for _ in 0..20 {
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            draw(cx, window);
        }
    };
    hover(cx, row.center());
    let card = bounds(cx, "ref-card").expect("the card");
    assert_eq!(card.top(), row.top(), "level with the row");
    assert!(noshape_ui::floating() || card.size.height == px(56.), "its head 25 px and one line 31 px: {card:?}");
    let gap = if noshape_ui::floating() { px(noshape_ui::t().space.xs) } else { px(0.) };
    assert_eq!(card.left(), row.right() + gap, "beside the row");
    let label = bounds(cx, "ref-card-value-0").expect("the Size line");
    assert!(label.top() >= card.top() + px(25.) && label.bottom() <= card.bottom(), "{label:?} in {card:?}");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(row.center(), gpui_kit::MouseButton::Right, Modifiers::default());
    draw(cx, window);
    assert!(bounds(cx, "ref-card").is_some(), "kept beside the open menu");
    // Its menu open, the row shows selected, not hovered (live2 drw-sheet-ref-change-config s2).
    assert!(bounds(cx, "sheets-selected:dr-sheet-ref-0-0").is_some() && bounds(cx, "sheets-hover:dr-sheet-ref-0-0").is_none(), "selected under its menu");
    // The menu ends the row's hover while the pointer still stands there. A chosen command leaves no card over its dialog.
    hover(cx, row.center());
    let choose = |cx: &mut TestAppContext, label: &str| {
        let menu = cx.update(|cx| crate::os_menu::open_menu(cx)).expect("the row's menu");
        cx.update_window(window, |_, window, cx| menu.update(cx, |m, cx| m.choose(label, window, cx))).unwrap()
    };
    let away = gpui_kit::point(card.right() + px(300.), row.bottom() + px(200.));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(row.center() + gpui_kit::point(px(30.), px(40.)), None, Modifiers::default());
    assert!(choose(cx, "Change configuration..."), "the row's menu has it");
    draw(cx, window);
    assert!(bounds(cx, "ref-card").is_none(), "no card over the dialog");
    // Closed with Escape the pointer still points at the row; moved off, the card goes.
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    hover(cx, away);
    hover(cx, row.center());
    assert!(bounds(cx, "ref-card").is_some(), "pointed at again");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(row.center(), gpui_kit::MouseButton::Right, Modifiers::default());
    draw(cx, window);
    hover(cx, row.center());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    hover(cx, away);
    assert!(bounds(cx, "ref-card").is_none(), "gone with the pointer");
    // Nor over the small dialog that renames a row (in Classic it stays).
    hover(cx, row.center());
    assert!(bounds(cx, "ref-card").is_some(), "pointed at once more");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_row_rename(crate::drawing_extra::RowRename::Sheet(0), w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(bounds(cx, "ref-card").is_none(), noshape_ui::floating(), "the card beside Rename");
}

/// Two choices ticked before the first one's geometry is in: the model still keeps the place it had before both, and
/// each is an undo step.
#[gpui::test]
fn a_second_configuration_change_keeps_the_first_ones_place(cx: &mut TestAppContext) {
    SETUP.set(Some(|ctx, dw| {
        let a = call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }))["instance"].clone();
        let b = call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }))["instance"].clone();
        call(ctx, "assembly_transform", json!({ "instance": b, "translation": [200, 0, 0] }));
        call(ctx, "config_add_input", json!({ "tab": "Assembly 1", "kind": "list", "name": "Variant" }));
        for (name, hidden) in [("Left", b), ("Right", a)] {
            call(ctx, "config_add_option", json!({ "tab": "Assembly 1", "input": "Variant", "name": name }));
            call(ctx, "config_configure", json!({ "tab": "Assembly 1", "instance": hidden, "param": "suppressed", "input": "Variant" }));
            call(ctx, "config_set_value", json!({ "tab": "Assembly 1", "instance": hidden, "param": "suppressed", "configuration": name, "value": true }));
        }
        call(ctx, "drawing_insert_view", json!({ "drawing": dw, "source": "Assembly 1", "orientation": "front", "scale": 0.25, "position": [150, 90] }));
    }));
    let (window, editor) = drawing(cx, "config-twice");
    geometry_in(cx, window, &editor);
    let assembly = cx.update(|cx| editor.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Assembly 1").unwrap().id);
    let view = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let s = editor.read(cx).current_sheet();
            let of = |v: &noshape_model::drawing::DrawingView| Some((noshape_model::drawing::views::view_source(s, v.id)?.0, v.position.map(f64::round)));
            s.views.iter().filter_map(of).find(|(k, _)| k.tab == assembly).map(|(k, at)| (k.config, at)).unwrap()
        })
    };
    let start = view(cx);
    assert_eq!(start.1, [150.0, 90.0]);
    let options: Vec<(String, String)> = cx.update(|cx| {
        let d = editor.read(cx).doc.read(cx);
        let inputs = noshape_model::assembly::config::inputs_of(&d.session.doc.tab(assembly).unwrap().content);
        let noshape_model::configuration::ConfigInputKind::List { options, .. } = &inputs.inputs[0].kind else { panic!("a list") };
        ["Left", "Right"].map(|n| (inputs.inputs[0].id.clone(), options.iter().find(|o| o.name == n).unwrap().id.clone())).into()
    });
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        for (input, option) in options.clone() {
            e.open_change_config(assembly, None, None, w, cx);
            e.change_config.as_mut().unwrap().values.0.insert(input, option);
            e.close_change_config(true, cx);
        }
    }))
    .unwrap();
    geometry_in(cx, window, &editor);
    let right = view(cx);
    assert_eq!((right.0.0.get(&options[1].0), right.1), (Some(&options[1].1), [175.0, 90.0]), "the right block where it was");
    let undo = |cx: &mut TestAppContext| {
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        cx.run_until_parked();
        geometry_in(cx, window, &editor);
        view(cx)
    };
    assert_eq!(undo(cx).0.0.get(&options[0].0), Some(&options[0].1), "the first choice again");
    assert_eq!(undo(cx), start);
}

/// Live2 hm1228-drw-varviews: a configuration that hides one of two blocks leaves the other where it is on the sheet, so
/// the views' centres go to it, each linked view's; one Undo takes back the choice and the places, Redo brings both.
#[gpui::test]
fn a_changed_configuration_keeps_the_model_in_place_in_one_undo_step(cx: &mut TestAppContext) {
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }));
        let b = call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }))["instance"].clone();
        call(ctx, "assembly_transform", json!({ "instance": b, "translation": [200, 0, 0] }));
        call(ctx, "config_add_input", json!({ "tab": "Assembly 1", "kind": "list", "name": "Variant" }));
        call(ctx, "config_add_option", json!({ "tab": "Assembly 1", "input": "Variant", "name": "Lite" }));
        call(ctx, "config_configure", json!({ "tab": "Assembly 1", "instance": b, "param": "suppressed", "input": "Variant" }));
        call(ctx, "config_set_value", json!({ "tab": "Assembly 1", "instance": b, "param": "suppressed", "configuration": "Lite", "value": true }));
        let front = call(ctx, "drawing_insert_view", json!({ "drawing": dw, "source": "Assembly 1", "orientation": "front", "scale": 0.25, "position": [150, 90] }))["view"].clone();
        call(ctx, "drawing_projected_view", json!({ "drawing": dw, "parent": front, "position": [150, 150] }));
        call(ctx, "drawing_projected_view", json!({ "drawing": dw, "parent": front, "position": [230, 90] }));
    }));
    let (window, editor) = drawing(cx, "config-held");
    geometry_in(cx, window, &editor);
    let assembly = cx.update(|cx| editor.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Assembly 1").unwrap().id);
    let views = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let s = e.current_sheet();
            let shown = s.views.iter().filter_map(|v| Some((v, noshape_model::drawing::views::view_source(s, v.id)?.0))).filter(|(_, k)| k.tab == assembly);
            shown.map(|(v, k)| (k.config, v.position.map(|p| (p * 1000.0).round() / 1000.0), e.placement(v.id).map(|p| (p.min[0] * 100.0).round()))).collect::<Vec<_>>()
        })
    };
    let start = views(cx);
    assert_eq!(start.iter().map(|v| v.1).collect::<Vec<_>>(), [[150.0, 90.0], [150.0, 150.0], [230.0, 90.0]]);
    let step = |cx: &mut TestAppContext, back: bool| {
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| if back { d.undo(cx) } else { d.redo(cx) })));
        cx.run_until_parked();
        geometry_in(cx, window, &editor);
    };
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_change_config(assembly, None, None, w, cx))).unwrap();
    draw(cx, window);
    pick(cx, window, "change-config-dd-0", "Lite");
    press(cx, window, "change-config-ok");
    geometry_in(cx, window, &editor);
    let lite = views(cx);
    assert_eq!(lite.iter().map(|v| v.1).collect::<Vec<_>>(), [[125.0, 90.0], [125.0, 150.0], [230.0, 90.0]]);
    assert_eq!(lite.iter().map(|v| v.2).collect::<Vec<_>>(), start.iter().map(|v| v.2).collect::<Vec<_>>(), "the block's left edge stays");
    step(cx, true);
    assert_eq!(views(cx), start, "one Undo");
    step(cx, false);
    assert_eq!(views(cx), lite, "Redo");
}

/// Live2 hm1228-drw-cfgasm2: the reference row of a configured assembly has Change configuration..., its panel the
/// document, its workspace, the assembly and its inputs; ✓ shows the choice in the reference's views. A part of another
/// document's version has it too, with that document's inputs.
#[gpui::test]
fn an_assemblys_and_another_documents_reference_change_their_configuration(cx: &mut TestAppContext) {
    SETUP.set(Some(|ctx, dw| {
        let variant = |ctx: &mut Ctx, tab: &str, name: &str| {
            call(ctx, "config_add_input", json!({ "tab": tab, "kind": "list", "name": name }));
            call(ctx, "config_add_option", json!({ "tab": tab, "input": name, "name": "Large" }));
        };
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }));
        variant(ctx, "Assembly 1", "Variant");
        call(ctx, "drawing_insert_view", json!({ "drawing": dw, "source": "Assembly 1", "position": [150, 90] }));
        let here = call(ctx, "document_info", json!({}))["path"].as_str().unwrap().to_string();
        let path = std::path::Path::new(&here).with_file_name("shelf.noshape");
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
        let lib = &mut Ctx::new();
        call(lib, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(lib, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(lib, "sketch_draw", json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }));
        call(lib, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"]], "depth": "10 mm" } }));
        variant(lib, "Part Studio 1", "Size");
        call(lib, "history_create_version", json!({ "name": "V1" }));
        call(ctx, "drawing_insert_view", json!({ "drawing": dw, "document": path.to_str().unwrap(), "version": "V1", "source": "Part Studio 1", "position": [250, 90] }));
    }));
    let (window, editor) = drawing(cx, "asm-config");
    real_sheet(cx, window, &editor);
    let views = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let s = editor.read(cx).current_sheet().clone();
            let of = |v: &noshape_model::drawing::DrawingView| noshape_model::drawing::views::view_source(&s, v.id).map(|(k, part)| (k, part, v.pinned.clone()));
            s.views.iter().filter(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Base { .. })).filter_map(of).collect::<Vec<_>>()
        })
    };
    let start = views(cx);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).change_config.as_ref().map(|d| editor.read(cx).config_summary(d.tab, d.version.as_deref(), &d.values, cx)));
    let assembly = start.iter().position(|(k, _, _)| cx.update(|cx| matches!(editor.read(cx).doc.read(cx).session.doc.tab(k.tab).map(|t| &t.content), Some(noshape_model::TabContent::Assembly(_))) && k.version.is_none()));
    let other = start.iter().position(|(k, _, _)| k.version.is_some());
    for (i, input) in [(assembly.expect("the assembly's view"), "Variant"), (other.expect("the other document's view"), "Size")] {
        let (key, part, pin) = start[i].clone();
        let entries = cx.update(|cx| editor.read(cx).reference_menu(key.tab, part.clone(), pin.as_ref(), None, cx));
        let labels: Vec<String> = entries.iter().filter_map(|e| if let MenuEntry::Item { label, .. } = e { Some(label.to_string()) } else { None }).collect();
        assert!(labels.iter().any(|l| l == "Change configuration..."), "{input}: {labels:?}");
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_change_config(key.tab, part, key.version.clone(), w, cx))).unwrap();
        draw(cx, window);
        assert_eq!(shown(cx), Some(format!("{input}: Default")), "opens on the views' configuration");
        let before = views(cx);
        pick(cx, window, "change-config-dd-0", "Large");
        assert_eq!(shown(cx), Some(format!("{input}: Large")));
        assert_eq!(views(cx), before, "nothing changes before the tick");
        press(cx, window, "change-config-ok");
        let after = views(cx);
        for (j, (a, b)) in before.iter().zip(&after).enumerate() {
            assert_eq!(a.0.config != b.0.config, j == i, "only {input}'s view changes: {a:?} / {b:?}");
        }
        let row = cx.update(|cx| editor.read(cx).config_selection(after[i].0.tab, after[i].0.version.as_deref(), &after[i].0.config, cx));
        assert_eq!(row, [(input.to_string(), "Large".to_string())]);
    }
}

/// Live hm1228-drw-tworefs and -tworefsb: the Sheets panel's newest reference is on top. One whose configuration changes
/// goes there too, and stays when that is undone.
#[gpui::test]
fn the_reference_changed_last_is_on_top_in_the_sheets_panel(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }));
        call(ctx, "drawing_insert_view", json!({ "drawing": dw, "source": "Assembly 1", "position": [150, 90] }));
    }));
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "refs-order");
    real_sheet(cx, window, &editor);
    let (base, studio, part) = cx.update(|cx| {
        let e = editor.read(cx);
        let assembly = e.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Assembly 1").unwrap().id;
        let bases: Vec<_> = e.current_sheet().views.iter().filter_map(|v| match &v.kind {
            ViewKind::Base { source, part, .. } => Some((v.id, *source, part.clone())),
            _ => None,
        })
        .collect();
        let of = |asm: bool| bases.iter().find(|b| (b.1 == assembly) == asm).expect("a view of each").clone();
        ((of(false).0, of(true).0), of(false).1, of(false).2)
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    let part_on_top = |cx: &mut TestAppContext| {
        draw(cx, window);
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let mut y = |v: noshape_model::drawing::ViewId| vcx.debug_bounds(Box::leak(format!("sheets-hover:dr-view-0-{}", v.0).into_boxed_str())).expect("the view's row").top();
        y(base.0) < y(base.1)
    };
    let part_first = cx.update(|cx| editor.read(cx).current_sheet().views.iter().position(|v| v.id == base.0) < editor.read(cx).current_sheet().views.iter().position(|v| v.id == base.1));
    assert!(part_first, "the assembly's view came in later");
    assert!(!part_on_top(cx), "the newest reference is on top");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_change_config(studio, part, None, w, cx))).unwrap();
    draw(cx, window);
    pick(cx, window, "change-config-dd-0", "Large");
    press(cx, window, "change-config-ok");
    assert!(part_on_top(cx), "the changed one goes to the top");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    cx.run_until_parked();
    let config = cx.update(|cx| editor.read(cx).current_sheet().view(base.0).map(|v| matches!(&v.kind, ViewKind::Base { config, .. } if config.0.is_empty())));
    assert_eq!(config, Some(true), "undone");
    assert!(part_on_top(cx), "and stays there when it's undone");
}

/// Live hm1230-drw-rowsecdet2: in the Sheets panel a section or detail stands right after the view it comes from,
/// before that one's later neighbours; the section's row reads "Section A - A".
#[gpui::test]
fn a_views_own_rows_follow_it_in_the_sheets_panel(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "view-rows");
    real_sheet(cx, window, &editor);
    let (before, second, section, detail) = cx.update(|cx| editor.update(cx, |e, cx| {
        let s = e.current_sheet();
        let base = s.real_views().find(|v| matches!(v.kind, ViewKind::Base { .. })).expect("a base view").clone();
        let own: Vec<_> = s.real_views().filter(|v| s.parent_of(v.id) == Some(base.id)).cloned().collect();
        assert!(own.len() >= 2, "two views of the base at least");
        let mut section = own[0].clone();
        section.id = s.next_view_id();
        section.name = None;
        section.kind = ViewKind::Section { parent: own[0].id, line: vec![[-0.01, 0.], [0.01, 0.]], label: "A".into(), cuts: vec![] };
        let mut detail = section.clone();
        detail.id.0 += 1;
        detail.kind = ViewKind::Detail { parent: base.id, center: [0.; 2], radius: 0.005, label: "B".into() };
        let ids = (own[0].id, own[1].id, section.id, detail.id);
        e.edit_sheet("Insert view", cx, |s| s.views.extend([section, detail]));
        ids
    }));
    cx.update(|cx| {
        let e = editor.read(cx);
        let s = e.current_sheet();
        let rows: Vec<_> = e.sheet_references(s, cx).into_iter().flat_map(|(_, vs)| vs).map(|v| v.id).collect();
        let at = |id| rows.iter().position(|r| *r == id).expect("its row");
        assert_eq!(at(section), at(before) + 1, "the section right after its view: {rows:?}");
        assert_eq!(at(second), at(section) + 1, "then the next view");
        assert_eq!(at(detail), rows.len() - 1, "the base's detail last");
        assert_eq!(e.view_row_label(s, s.view(section).expect("the section")).0, "Section A - A");
        assert_eq!(e.view_row_label(s, s.view(detail).expect("the detail")).0, "Detail B");
    });
}

/// Live hm1228-drw-cfgasm3, -cfgasm4: a view of a configured source has Change configuration... in its menu, just before
/// Switch to; from a projected view its base and that one's other views change with it, a base view of its own doesn't;
/// one Undo.
#[gpui::test]
fn a_views_change_configuration_goes_to_its_family(cx: &mut TestAppContext) {
    use noshape_model::document::TabId;
    use noshape_model::drawing::{ViewId, ViewKind, views};
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, _| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Huge" }));
        call(ctx, "tab_create", json!({ "kind": "partstudio", "name": "Other studio" }));
    }));
    let (window, editor) = drawing(cx, "view-config");
    real_sheet(cx, window, &editor);
    let (projected, base, lone) = cx.update(|cx| editor.update(cx, |e, cx| {
        let s = e.current_sheet();
        let projected = s.views.iter().find(|v| matches!(v.kind, ViewKind::Projected { .. })).expect("a projected view").id;
        let base = views::root_view(s, projected).expect("its base");
        let mut v = s.view(base).expect("the base").clone();
        v.id = ViewId(s.views.iter().map(|v| v.id.0).max().unwrap_or(0) + 1);
        let lone = v.id;
        e.edit_sheet("Insert view", cx, |s| s.views.push(v));
        (projected, base, lone)
    }));
    draw(cx, window);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        [projected, base, lone].map(|v| views::view_source(e.current_sheet(), v).map(|(k, _)| e.config_summary(k.tab, None, &k.config, cx)).unwrap_or_default())
    });
    let (small, large) = ("Size: Default", "Size: Large");
    assert_eq!(shown(cx), [small; 3]);
    let change = |cx: &mut TestAppContext, view: ViewId| {
        let rows = cx.update(|cx| editor.update(cx, |e, cx| e.onshape_view_entries(view, cx)));
        let labels: Vec<String> = rows.iter().filter_map(|m| if let MenuEntry::Item { label, .. } = m { Some(label.to_string()) } else { None }).collect();
        let at = labels.iter().position(|l| l == "Change configuration...").unwrap_or_else(|| panic!("{labels:?}"));
        assert!(labels[at + 1].starts_with("Switch to "), "{labels:?}");
        // Live hm1230-drw-replview: the right click selects the view, the dialog clears it, OK leaves nothing selected.
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.selection = vec![Sel::View(view)];
            e.open_view_change_config(view, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), [], "the dialog is open");
        pick(cx, window, "change-config-dd-0", "Large");
        press(cx, window, "change-config-ok");
        assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), [], "after OK");
    };
    change(cx, projected);
    assert_eq!(shown(cx), [large, large, small], "from the projected view");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!(shown(cx), [small; 3], "one Undo");
    change(cx, lone);
    assert_eq!(shown(cx), [small, small, large], "from the view of its own");

    // Live hm1228-drw-cfgasm5: the Sheets panel has a row for each configuration, its Change configuration... opens
    // there; with the same value they are one row, the changed views last; one Undo brings both back.
    let rows = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        e.sheet_references(e.current_sheet(), cx).into_iter().map(|(_, vs)| vs.into_iter().map(|v| v.id).collect::<Vec<_>>()).collect::<Vec<_>>()
    });
    let family = cx.update(|cx| {
        let s = editor.read(cx).current_sheet();
        s.real_views().map(|v| v.id).filter(|v| views::root_view(s, *v) == Some(base)).collect::<Vec<_>>()
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    assert_eq!(rows(cx), [vec![lone], family.clone()], "the changed one on top");
    let from_row = |cx: &mut TestAppContext, row: usize, opens: &str, to: &str| {
        draw(cx, window);
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            let first = e.sheet_references(e.current_sheet(), cx)[row].1[0].id;
            let (key, part) = views::view_source(e.current_sheet(), first).expect("its source");
            let entries = e.reference_menu(key.tab, part, None, Some(&key.config), cx);
            let act = entries.into_iter().find_map(|m| match m {
                MenuEntry::Item { label, act, .. } if label == "Change configuration..." => Some(act),
                _ => None,
            });
            act.expect("the row's Change configuration...")(e, w, cx);
            let d = e.change_config.as_ref().expect("its panel");
            assert_eq!(e.config_summary(key.tab, None, &d.values, cx), opens, "row {row} opens at its own value");
        }))
        .unwrap();
        draw(cx, window);
        pick(cx, window, "change-config-dd-0", to);
        press(cx, window, "change-config-ok");
    };
    from_row(cx, 0, large, "Default");
    assert_eq!(shown(cx), [small; 3]);
    assert_eq!(rows(cx), [[family.clone(), vec![lone]].concat()], "one row, the changed view last");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!(rows(cx), [vec![lone], family.clone()], "one Undo brings both back, the undone one on top");
    from_row(cx, 1, small, "Large");
    assert_eq!(shown(cx), [large; 3]);
    assert_eq!(rows(cx), [[vec![lone], family.clone()].concat()], "one row, the changed views last");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!(rows(cx), [family.clone(), vec![lone]], "the undone one on top again");

    // Live hm1230-drw-cfgasm6: a row that goes to a third value leaves the other row's views at theirs.
    let huge = "Size: Huge";
    from_row(cx, 1, large, "Huge");
    assert_eq!(shown(cx), [small, small, huge], "the view of its own");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!((shown(cx), rows(cx)), ([small, small, large].map(String::from), vec![vec![lone], family]), "one Undo");
    from_row(cx, 1, small, "Huge");
    assert_eq!(shown(cx), [huge, huge, large], "the base and what hangs from it");

    // Replace... of a row too (live hm1230-drw-replrow), and of a view: the other row's views keep the studio.
    let sources = |cx: &mut TestAppContext| cx.update(|cx| {
        let s = editor.read(cx).current_sheet();
        [projected, base, lone].map(|v| views::view_source(s, v).expect("its source").0.tab)
    });
    let studio = sources(cx)[0];
    let other = cx.update(|cx| editor.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Other studio").expect("the other studio").id);
    let replace = |cx: &mut TestAppContext, view: ViewId, from_view: bool| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            let (key, part) = views::view_source(e.current_sheet(), view).expect("its source");
            let entries = e.reference_menu(key.tab, part, None, Some(&key.config), cx);
            let act = entries.into_iter().find_map(|m| match m {
                MenuEntry::Item { label, act, .. } if label == "Replace..." => Some(act),
                _ => None,
            });
            match from_view {
                true => e.open_view_replace_chooser(view, cx),
                false => act.expect("Replace...")(e, w, cx),
            }
            e.choose_source(other, None, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let each = |cx: &mut TestAppContext, from_view: bool, cases: [(ViewId, [TabId; 3]); 2]| {
        let before = shown(cx);
        for (view, after) in cases {
            replace(cx, view, from_view);
            assert_eq!(sources(cx), after, "from the view: {from_view}");
            cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
            draw(cx, window);
            assert_eq!((sources(cx), shown(cx)), ([studio; 3], before.clone()), "one Undo");
        }
    };
    let own = [(lone, [studio, studio, other]), (base, [other, other, studio])];
    each(cx, false, own);
    each(cx, true, own);
    // Both at one configuration: one row for both, but a base view's own Replace... is still its own (live
    // hm1230-drw-replsame), and a projected view has none.
    let its_row = rows(cx).iter().position(|r| *r == [lone]).expect("a row of its own");
    from_row(cx, its_row, large, "Huge");
    assert_eq!((shown(cx), rows(cx).len()), ([huge; 3].map(String::from), 1));
    each(cx, true, own);
    // The replaced views have a row on top; undone they are the last of the one row (live hm1230-drw-replfront2).
    let others = rows(cx)[0].iter().copied().filter(|v| *v != lone).collect::<Vec<_>>();
    for (view, changed, kept) in [(lone, vec![lone], others.clone()), (base, others, vec![lone])] {
        replace(cx, view, true);
        assert_eq!(rows(cx), [changed.clone(), kept.clone()], "replaced");
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        draw(cx, window);
        assert_eq!(rows(cx), [[kept, changed].concat()], "undone");
    }
    each(cx, false, [(lone, [other; 3]), (base, [other; 3])]);
    let offers = |cx: &mut TestAppContext, view: ViewId| cx.update(|cx| {
        editor.read(cx).view_row_menu(view).iter().filter_map(|m| if let MenuEntry::Item { label, .. } = m { Some(label.to_string()) } else { None }).collect::<Vec<_>>()
    });
    assert_eq!(offers(cx, base), ["Properties...", "Replace...", "Delete"]);
    assert_eq!(offers(cx, projected), ["Properties...", "Delete"]);

    // Live hm1230-drw-rowmulti: a right-click adds its row to the selected ones, whose menu has no Replace...; Delete
    // takes them all, one Undo brings them back in their order with none selected, and Escape clears them.
    let click = |cx: &mut TestAppContext, view: ViewId, button: gpui_kit::MouseButton, keys: Modifiers| {
        draw(cx, window);
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let row = vcx.debug_bounds(Box::leak(format!("sheets-hover:dr-view-0-{}", view.0).into_boxed_str())).expect("the view's row");
        vcx.simulate_mouse_down(row.center(), button, keys);
        vcx.simulate_mouse_up(row.center(), button, keys);
        draw(cx, window);
    };
    let selected = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).selection.clone());
    let before = rows(cx);
    let all = [Sel::View(base), Sel::View(lone), Sel::View(projected)];
    let select_all = |cx: &mut TestAppContext| {
        click(cx, base, gpui_kit::MouseButton::Left, Modifiers::default());
        click(cx, lone, gpui_kit::MouseButton::Left, Modifiers::secondary_key());
        assert_eq!(selected(cx), all[..2]);
        click(cx, projected, gpui_kit::MouseButton::Right, Modifiers::default());
        assert_eq!(selected(cx), all, "the right-clicked row joins them");
    };
    select_all(cx);
    for view in [base, lone, projected] {
        assert_eq!(offers(cx, view), ["Properties...", "Delete"]);
    }
    let menu = cx.update(|cx| crate::os_menu::open_menu(cx)).expect("the row's menu");
    assert!(cx.update_window(window, |_, window, cx| menu.update(cx, |m, cx| m.choose("Delete", window, cx))).unwrap());
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).current_sheet().view(base).or(editor.read(cx).current_sheet().view(lone)).or(editor.read(cx).current_sheet().view(projected)).is_none()), "all deleted");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!((rows(cx), selected(cx)), (before, vec![]), "one Undo");
    select_all(cx);
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("escape", noshape_app_core::actions::Cancel, Some("Drawing && !Input"))]));
    let escape = |cx: &mut TestAppContext| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
        selected(cx).len()
    };
    assert_eq!([escape(cx), escape(cx)], [3, 0], "the first closes the menu");
}

/// A tooltip's text with line breaks measures as its widest line (a one-line measure panicked on them).
#[gpui::test]
fn a_text_of_several_lines_is_as_wide_as_its_widest(cx: &mut TestAppContext) {
    let (window, _) = drawing(cx, "lines-width");
    let w = |cx: &mut TestAppContext, t: &str| cx.update_window(window, |_, w, _| crate::ui::text_width(w, t, 12.)).unwrap();
    assert_eq!(w(cx, "Part 1\nSize  Extra large\n"), w(cx, "Size  Extra large"));
}

/// Live cfgtbl-1121: a configured studio's custom table has Change configuration... between Split custom table below
/// and Copy; its panel opens on the table's value, and Reset to default + ✓ stores the default's value (kept when the
/// default changes later, (c)).
/// Live drw-table-cell-menu, drw-custom-table-cell and -split (fresh takes, REQUESTS studios 17:02 (f)): a placed custom
/// table is listed under the drawing's annotations as a table.
#[gpui::test]
fn a_placed_custom_table_is_listed_with_the_annotations(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "ct-listed");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| {
        let tab = e.doc.read(cx).session.doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).map(|t| t.id).unwrap();
        let kind = noshape_scene::drawing_tools::custom_table_kind(tab, None, tab, "t".into(), None, false, Default::default());
        let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        e.edit_sheet("Table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [200.0, 150.0])));
    }));
    draw(cx, window);
    let anns = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["annotations"].clone());
    assert!(anns.as_array().is_some_and(|a| a.iter().any(|x| x["kind"] == "table")), "{anns}");
}

/// A custom table with a row for each part's height ("H10"); its Part Studio's block is 10 mm high, 15 with Size: Large.
fn heights_table(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<DrawingEditor>) {
    const FS: &str = r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");
annotation { "Table Type Name" : "Part heights" }
export const partHeights = defineTable(function(context is Context, definition is map) returns Table
    precondition
    {
    }
    {
        const columns = [tableColumnDefinition("height", "Height")];
        var rows = [];
        for (var body in evaluateQuery(context, qAllModifiableSolidBodies()))
        {
            const bounds = evBox3d(context, { "topology" : body, "tight" : true });
            rows = append(rows, tableRow({ "height" : "H" ~ round((bounds.maxCorner[2] - bounds.minCorner[2]) / millimeter) }));
        }
        return table("Heights", columns, rows);
    });
"#;
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, drawing| {
        let studio = "Part Studio 1";
        call(ctx, "config_add_input", json!({ "tab": studio, "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": studio, "input": "Size", "name": "Large" }));
        call(ctx, "config_configure", json!({ "tab": studio, "feature": "Extrude 1", "param": "depth", "input": "Size" }));
        for (size, depth) in [("Default", "10 mm"), ("Large", "15 mm")] {
            call(ctx, "config_set_value", json!({ "tab": studio, "feature": "Extrude 1", "param": "depth", "configuration": size, "value": depth }));
        }
        call(ctx, "tab_create", json!({ "kind": "featurestudio" }));
        call(ctx, "featurestudio_edit", json!({ "source": FS }));
        call(ctx, "featurestudio_commit", json!({}));
        call(ctx, "drawing_custom_table", json!({ "drawing": drawing, "table": "Part heights", "position": [250, 200] }));
    }));
    let (window, editor) = drawing(cx, name);
    real_sheet(cx, window, &editor);
    (window, editor)
}

/// What the first custom table's cell reads: `want` as soon as it does, else what it reads after 8 s.
fn height_read(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>, want: &str) -> String {
    let mut cell = String::new();
    for _ in 0..1500 {
        geometry_in(cx, window, editor);
        cell = cx.update(|cx| {
            let e = editor.read(cx);
            let key = noshape_model::drawing::tables::custom_table_keys(&e.drawing).into_iter().next()?;
            let read = e.info.custom_tables.get(&key)?;
            Some(read.as_ref().as_ref().ok()?.first()?.rows.first()?.text("height").to_string())
        }).unwrap_or_default();
        if cell == want {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    cell
}

/// Undo of a custom table's deletion, or of its other configuration, brings its cells back too: they were computed
/// before and not again.
#[gpui::test]
fn undo_brings_a_custom_tables_cells_back(cx: &mut TestAppContext) {
    let (window, editor) = heights_table(cx, "table-cells-undo");
    let doc = cx.update(|cx| editor.read(cx).doc.clone());
    assert_eq!(height_read(cx, window, &editor, "H10"), "H10");
    let table = cx.update(|cx| editor.read(cx).current_sheet().tables[0].id);
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![crate::drawing_view::Sel::Table(table)];
        e.delete_selection(cx);
    }));
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).current_sheet().tables.is_empty()), "deleted");
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    assert_eq!(height_read(cx, window, &editor, "H10"), "H10", "the deletion undone");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_table_change_config(table, w, cx))).unwrap();
    draw(cx, window);
    pick(cx, window, "change-config-dd-0", "Large");
    press(cx, window, "change-config-ok");
    assert_eq!(height_read(cx, window, &editor, "H15"), "H15", "Large");
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    assert_eq!(height_read(cx, window, &editor, "H10"), "H10", "the other configuration undone");
}

#[gpui::test]
fn a_custom_tables_change_configuration_stores_the_values(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Table, TableKind};
    SETUP.set(Some(|ctx, _| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
    }));
    let (window, editor) = drawing(cx, "ct-change-config");
    real_sheet(cx, window, &editor);
    let (input, small, large) = cx.update(|cx| editor.update(cx, |e, cx| {
        let doc = &e.doc.read(cx).session.doc;
        let tab = doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap();
        let noshape_model::TabContent::PartStudio(ps) = &tab.content else { unreachable!() };
        let i = ps.configuration.inputs.first().expect("Size").clone();
        let noshape_model::configuration::ConfigInputKind::List { options, default } = &i.kind else { panic!("a list") };
        let large = options.iter().find(|o| o.name == "Large").expect("Large").id.clone();
        let mut config = noshape_model::configuration::ConfigValues::default();
        config.0.insert(i.id.clone(), large.clone());
        let kind = noshape_scene::drawing_tools::custom_table_kind(tab.id, None, tab.id, "t".into(), None, false, config);
        let sheet = e.sheet;
        e.drawing.sheets[sheet].tables.push(Table::new(9101, kind, [200.0, 150.0]));
        (i.id.clone(), default.clone(), large)
    }));
    draw(cx, window);
    let labels: Vec<String> = cx.update(|cx| editor.read(cx).table_entries(9101, cx).into_iter().filter_map(|m| match m {
        MenuEntry::Item { label, .. } => Some(label.to_string()),
        _ => None,
    }).collect());
    let at = |l: &str| labels.iter().position(|x| x == l).unwrap_or_else(|| panic!("{l} in {labels:?}"));
    // (No cells evaluated here, so no Split custom table below row above it.)
    assert_eq!(at("Copy") - at("Change configuration..."), 1, "{labels:?}");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_table_change_config(9101, w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).change_config.as_ref().and_then(|d| d.values.0.get(&input).cloned())), Some(large), "opens on the table's");
    pick(cx, window, "change-config-menu", "Reset to default");
    press(cx, window, "change-config-ok");
    let stored = cx.update(|cx| match &editor.read(cx).current_sheet().table(9101).map(|t| &t.kind) {
        Some(TableKind::Custom { config, .. }) => config.0.get(&input).cloned(),
        _ => None,
    });
    assert_eq!(stored, Some(small), "the default's value, stored");
}

/// Live cfg-choosers-1120 (iv-*): in Insert view's chooser a configured studio's row is 31 px with the configuration
/// buttons; opening it shows its inputs above its parts, and a part picked there still goes in (the inline value is
/// only browsed: live's view says "Size: Small").
#[gpui::test]
fn insert_view_lists_a_configured_studios_inputs_above_its_parts(cx: &mut TestAppContext) {
    SETUP.set(Some(|ctx, _| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
    }));
    let (window, editor) = drawing(cx, "iv-studio-config");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.open_insert_chooser(cx)));
    draw(cx, window);
    let (studio, input) = cx.update(|cx| {
        let doc = &editor.read(cx).doc.read(cx).session.doc;
        let tab = doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap();
        let noshape_model::TabContent::PartStudio(ps) = &tab.content else { unreachable!() };
        (tab.id, ps.configuration.inputs.first().expect("Size").id.clone())
    });
    let list = format!("dr-ch-cfg-{studio}-{input}");
    let row = format!("dr-ch-ps-{studio}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let r = vcx.debug_bounds(Box::leak(row.clone().into_boxed_str())).expect("the studio's row");
    assert_eq!(r.size.height, noshape_ui::md(31.), "a configured studio's row");
    assert!(vcx.debug_bounds(Box::leak(format!("dr-ch-cfg-last-{studio}").into_boxed_str())).is_some(), "its configuration buttons");
    assert!(vcx.debug_bounds(Box::leak(list.clone().into_boxed_str())).is_none(), "its inputs folded");
    // A press in the list takes the focus from the search box (live drw-insert-view-top-1to1 s2).
    let search = cx.update(|cx| editor.read(cx).chooser.search.clone()).expect("the search box");
    cx.update_window(window, |_, w, cx| { let f = gpui_kit::Focusable::focus_handle(search.read(cx), cx); w.focus(&f, cx) }).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).chooser.search_focused), "focused: live's blue border");
    press(cx, window, &row);
    assert!(!cx.update_window(window, |_, w, cx| gpui_kit::Focusable::focus_handle(search.read(cx), cx).is_focused(w)).unwrap(), "the search box left");
    draw(cx, window);
    assert!(!cx.update(|cx| editor.read(cx).chooser.search_focused), "its border grey again");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let l = vcx.debug_bounds(Box::leak(list.clone().into_boxed_str())).expect("its Size list once open");
    assert!(cx.update(|cx| editor.read(cx).insert.chooser.is_some()), "the name only opens it");
    pick(cx, window, &list, "Large");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let part = vcx.debug_bounds(Box::leak(format!("dr-ch-c-{studio}-0").into_boxed_str())).expect("its first part row");
    assert!(part.origin.y > l.origin.y, "the inputs above the parts");
    press(cx, window, &format!("dr-ch-c-{studio}-0"));
    assert!(cx.update(|cx| editor.read(cx).insert.chooser.is_none()), "a part picked closes the chooser");
}

/// Live hm1227-drw-replace-cfg, hm1228-drw-replace-cfg3: Replace… takes its studio as set in the chooser's own rows,
/// which start at the default whatever the replaced views show.
#[gpui::test]
fn replace_takes_the_configuration_set_in_the_chooser(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SETUP.set(Some(|ctx, _| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
    }));
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "replace-config");
    real_sheet(cx, window, &editor);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing_sheet().views.iter().find_map(|v| match &v.kind {
        ViewKind::Base { source, part, config, .. } => Some((*source, part.clone(), config.clone())),
        _ => None,
    }))
    .expect("a base view");
    let studio = shown(cx).0;
    let input = cx.update(|cx| match &editor.read(cx).doc.read(cx).session.doc.tab(studio).unwrap().content {
        noshape_model::TabContent::PartStudio(ps) => ps.configuration.inputs[0].id.clone(),
        _ => unreachable!(),
    });
    let replace = |cx: &mut TestAppContext, size: Option<&str>| {
        let part = shown(cx).1;
        cx.update(|cx| editor.update(cx, |e, cx| e.open_replace_chooser(Reference { tab: studio, part, version: None }, false, false, cx)));
        draw(cx, window);
        assert!(cx.update(|cx| editor.read(cx).chooser.open.is_empty()), "the studios closed again (live hm1228-drw-tworefs)");
        press(cx, window, &format!("dr-ch-ps-{studio}"));
        draw(cx, window);
        if let Some(size) = size {
            pick(cx, window, &format!("dr-ch-cfg-{studio}-{input}"), size);
        }
        press(cx, window, &format!("dr-ch-c-{studio}-0"));
        cx.run_until_parked();
        assert!(cx.update(|cx| editor.read(cx).insert.chooser.is_none()), "the pick replaces at once");
        shown(cx).2
    };
    let large = replace(cx, Some("Large"));
    assert!(large.0.contains_key(&input), "Large as set in the row: {large:?}");
    let untouched = replace(cx, None);
    assert!(untouched.0.is_empty(), "the default, not the old views' Large: {untouched:?}");
}

/// Live hm1228-drw-choosercfg: a Part Studio's configuration changed in the chooser leaves its rows for 0.7 s, then a
/// spinner stands for them till the configuration's own parts are there.
#[gpui::test]
fn a_chooser_keeps_a_studios_rows_while_its_configuration_loads(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::SourceKey;
    SETUP.set(Some(|ctx, dw| {
        let sk = call(ctx, "sketch_create", json!({ "tab": "Part Studio 1", "plane": "plane:top" }))["sketch"].clone();
        let d = call(ctx, "sketch_draw", json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[100, 0], [120, 20]] }));
        let entities = json!([d["regions"][0]["id"]]);
        let pin = call(ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": entities, "depth": "10 mm", "operationType": "NEW" } }))["feature"].clone();
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
        call(ctx, "config_configure", json!({ "tab": "Part Studio 1", "feature": pin, "param": "suppressed", "input": "Size" }));
        call(ctx, "config_set_value", json!({ "tab": "Part Studio 1", "feature": pin, "param": "suppressed", "configuration": "Large", "value": true }));
        call(ctx, "drawing_update", json!({ "drawing": dw }));
    }));
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "chooser-config-wait");
    real_sheet(cx, window, &editor);
    let (studio, input, large) = cx.update(|cx| {
        let doc = &editor.read(cx).doc.read(cx).session.doc;
        let tab = doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap();
        let noshape_model::TabContent::PartStudio(ps) = &tab.content else { unreachable!() };
        let i = ps.configuration.inputs.first().expect("Size").clone();
        let noshape_model::configuration::ConfigInputKind::List { options, .. } = &i.kind else { panic!("a list") };
        (tab.id, i.id.clone(), options.iter().find(|o| o.name == "Large").expect("Large").id.clone())
    });
    let mut key = SourceKey::studio(studio);
    key.config.0.insert(input.clone(), large);
    cx.update(|cx| editor.update(cx, |e, cx| e.open_replace_chooser(Reference { tab: studio, part: None, version: None }, false, false, cx)));
    draw(cx, window);
    press(cx, window, &format!("dr-ch-ps-{studio}"));
    let there = |cx: &mut TestAppContext, id: String| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(id.into_boxed_str())).is_some();
    let rows = |cx: &mut TestAppContext| (0..4).filter(|i| there(cx, format!("dr-ch-c-{studio}-{i}"))).count();
    let before = rows(cx);
    let bodies = cx.update(|cx| editor.read(cx).sources.iter().map(|(k, s)| (k.config.0.len(), s.context.bodies.iter().map(|b| b.name.clone()).collect::<Vec<_>>())).collect::<Vec<_>>());
    assert_eq!(before, 2, "both parts listed: {bodies:?}");
    // Large is still loading.
    cx.update(|cx| editor.update(cx, |e, _| e.regenerating.insert(key.clone())));
    pick(cx, window, &format!("dr-ch-cfg-{studio}-{input}"), "Large");
    assert_eq!(rows(cx), before, "the rows stay");
    assert!(!there(cx, format!("dr-ch-wait-{studio}")), "no spinner yet");
    cx.executor().advance_clock(std::time::Duration::from_millis(750));
    draw(cx, window);
    assert_eq!(rows(cx), 0, "the rows go");
    assert!(there(cx, format!("dr-ch-wait-{studio}")), "a spinner for them");
    assert!(there(cx, format!("dr-ch-ps-{studio}")), "the studio's own row stays");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.regenerating.remove(&key);
            e.ensure_sources(false, cx);
        })
    });
    cx.run_until_parked();
    draw(cx, window);
    assert!(!there(cx, format!("dr-ch-wait-{studio}")), "the spinner goes");
    assert_eq!(rows(cx), before - 1, "Large hasn't the second part");
}

/// Live hm1228-drw-varlite: a configured assembly's row in Insert view's chooser has the configuration buttons; the left
/// one shows its inputs under the row, and the name puts the assembly in at what they are set to, scaled by its size there.
#[gpui::test]
fn insert_view_takes_an_assembly_at_the_configuration_set_in_its_row(cx: &mut TestAppContext) {
    SUGGESTED.set(false);
    SETUP.set(Some(|ctx, _| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }));
        let b = call(ctx, "assembly_insert", json!({ "source": "Part Studio 1" }))["instance"].clone();
        call(ctx, "assembly_transform", json!({ "instance": b, "translation": [200, 0, 0] }));
        call(ctx, "config_add_input", json!({ "tab": "Assembly 1", "kind": "list", "name": "Variant" }));
        call(ctx, "config_add_option", json!({ "tab": "Assembly 1", "input": "Variant", "name": "Lite" }));
        call(ctx, "config_configure", json!({ "tab": "Assembly 1", "instance": b, "param": "suppressed", "input": "Variant" }));
        call(ctx, "config_set_value", json!({ "tab": "Assembly 1", "instance": b, "param": "suppressed", "configuration": "Lite", "value": true }));
    }));
    let (window, editor) = drawing(cx, "iv-assembly-config");
    let (assembly, input, lite) = cx.update(|cx| {
        let doc = &editor.read(cx).doc.read(cx).session.doc;
        let tab = doc.tabs.iter().find(|t| t.name == "Assembly 1").unwrap();
        let input = &noshape_model::assembly::config::inputs_of(&tab.content).inputs[0];
        let noshape_model::configuration::ConfigInputKind::List { options, .. } = &input.kind else { panic!("{input:?}") };
        (tab.id, input.id.clone(), options.iter().find(|o| o.name == "Lite").unwrap().id.clone())
    });
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.open_insert_chooser(cx);
        e.insert.chooser = Some(1);
    }));
    draw(cx, window);
    let list = format!("dr-ch-cfg-{assembly}-{input}");
    let shown = |cx: &mut TestAppContext, id: &str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(id.to_string().into_boxed_str())).is_some();
    assert!(!shown(cx, &list), "its inputs folded");
    press(cx, window, &format!("dr-ch-cfg-last-{assembly}"));
    draw(cx, window);
    assert!(shown(cx, &list), "the button shows them");
    pick(cx, window, &list, "Lite");
    press(cx, window, &format!("dr-ch-asm-{assembly}"));
    assert!(cx.update(|cx| editor.read(cx).insert.chooser.is_none()), "the name picks it");
    let key = |config: &noshape_model::configuration::ConfigValues| noshape_model::drawing::views::SourceKey { config: config.clone(), ..noshape_model::drawing::views::SourceKey::studio(assembly) };
    let config = cx.update(|cx| editor.read(cx).insert.config.clone());
    assert_eq!(config.0.get(&input), Some(&lite), "at Lite");
    for _ in 0..1500 {
        if cx.update(|cx| editor.read(cx).insert.scale.is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    click_sheet(cx, window, &editor, [150.0, 110.0]);
    cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.first().expect("placed");
        assert!(matches!(&v.kind, noshape_model::drawing::ViewKind::Base { config: c, .. } if *c == config), "{:?}", v.kind);
        let fits = noshape_model::drawing::views::front_extent(&e.sources, &key(&config), None).expect("its size at Lite");
        assert!(fits[0] < 100.0, "one block: {fits:?}");
        // (The sheet takes its first view's scale.)
        let scale = noshape_model::drawing::views::view_scale(e.current_sheet(), v.id);
        assert_eq!(scale, noshape_model::drawing::create::first_view_scale(e.current_sheet().size, fits), "scaled by that");
    });
}

/// Live drw-datum-target-hide-dim s4–s5: a placed target's Origin field is active; picking a point keeps it active
/// (another point replaces it), and a click in space then starts the next target.
#[gpui::test]
fn a_datum_targets_origin_field_stays_active_once_picked(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "dt-origin");
    real_sheet(cx, window, &editor);
    let (a, b) = cx.update(|cx| {
        let e = editor.read(cx);
        let bt = e.built.as_ref().expect("built");
        let l = bt.geometry.lines.iter().find(|l| l.points.len() >= 2 && matches!(bt.picks.get(l.pick as usize), Some(PickTarget::Edge { .. }))).expect("a view edge");
        (l.points[0], l.points[l.points.len() - 1])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::DatumTarget { anchor: None }, cx)));
    draw(cx, window);
    let click = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.cursor = at;
            e.extra_tool_click(w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    click(cx, a);
    click(cx, [a[0] + 15.0, a[1] + 15.0]);
    let picking = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).datum_dlg.as_ref().and_then(|d| d.picking_origin));
    assert_eq!(picking(cx), Some(0), "the placed target's Origin field is active");
    click(cx, b);
    let origin = cx.update(|cx| editor.read(cx).datum_dlg.as_ref().and_then(|d| d.rows.first()).and_then(|r| r.ann.target.as_ref()).and_then(|t| t.origin));
    assert!(origin.is_some(), "the origin picked");
    assert_eq!(picking(cx), Some(0), "the Origin field stays active once picked");
    click(cx, [5.0, 5.0]);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::DatumTarget { anchor: Some(_) })), "a click in space starts the next target");
}

/// Live dsel3 / drw-styles-radial s10: a selected dimension's text stays black on an orange (#cc925c) box, not
/// tinted with the selection colour; under the pointer it takes the tan hover look.
#[gpui::test]
fn a_selected_dimension_keeps_its_text_black_on_an_orange_box(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_render::scene::state;
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-sel-look");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let (states, text_picks, boxed) = cx.update(|cx| {
        editor.update(cx, |e, _| {
            let id = e.current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id).expect("a dimension");
            e.selection = vec![Sel::Annotation(id)];
            e.hover = None;
            let b = e.built.as_ref().expect("built");
            let texts: Vec<u32> = b.geometry.texts.iter().filter(|t| b.picks.get(t.pick as usize) == Some(&PickTarget::Annotation(id))).map(|t| t.pick).collect();
            let scene = e.build_scene();
            let orange = crate::theme::lin(crate::drawing_view::sheet_marks().selected.hex());
            (scene.states.clone(), texts, scene.instances.iter().any(|i| i.color == orange))
        })
    });
    assert!(!text_picks.is_empty(), "the dimension has text");
    assert!(text_picks.iter().all(|p| states.get(*p as usize).is_none_or(|s| s & state::SELECTED == 0)), "its text isn't tinted");
    assert!(boxed, "an orange box behind it");
    // The pointer on it: the hover look wins, a tan box and no orange one (live drwm-2 d3, drw-styles-radial shot 11).
    let (tan, orange) = cx.update(|cx| {
        editor.update(cx, |e, _| {
            let id = e.current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id).expect("a dimension");
            e.hover = e.picks_of(Sel::Annotation(id)).first().copied();
            let scene = e.build_scene();
            // (The label box: layer -4; the flip diamonds are orange in both looks.)
            let has = |c: u32| scene.instances.iter().any(|i| i.layer == -4 && i.color == crate::theme::lin(c));
            (has(crate::drawing_view::sheet_marks().hover.hex()), has(crate::drawing_view::sheet_marks().selected.hex()))
        })
    });
    assert_eq!((tan, orange), (true, false), "hovered while selected: tan");
}

/// Live drw-styles-radial s12-s13 (read again 12-22: the 11-18 recorder had the sheet misplaced beside Styles): R.197
/// clicked, then Styles opened with the pointer on the panel: still drawn selected and read so.
#[gpui::test]
fn with_styles_open_a_selected_dimension_reads_selected(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-sel-styles");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let read = |cx: &mut TestAppContext, styles: bool, hovered: bool| {
        cx.update(|cx| editor.update(cx, |e, cx| {
            let sheet = e.current_sheet();
            let b = e.built.as_ref().expect("built");
            // A dimension whose selection reads in some view's box.
            let lit = sheet.annotations.iter().filter(|a| a.kind.is_dimension()).find_map(|a| {
                let pick = b.geometry.texts.iter().find(|t| b.picks.get(t.pick as usize) == Some(&PickTarget::Annotation(a.id)))?.pick;
                Some((a.id, pick))
            });
            let (id, pick) = lit.expect("a dimension with text");
            e.selection = vec![Sel::Annotation(id)];
            e.hover = hovered.then_some(pick);
            e.right_panel = styles.then_some(crate::drawing_panels::RightPanel::Styles);
            e.ui_drawing_state(cx)["selection"].clone()
        }))
    };
    let closed = read(cx, false, false);
    assert_ne!(closed, json!([]), "the selected dimension reads in its view's box");
    assert_eq!(read(cx, true, false), closed, "Styles open, the pointer on the panel");
    assert_ne!(read(cx, true, true), json!([]), "Styles open, the pointer on it");
}

/// Live drw-dimension-text-above-below s9: a dimension's palette clicked into draws it selected, read in the view's box
/// its text reaches into; one only open (tan) reads nothing.
#[gpui::test]
fn a_dimension_whose_palette_was_clicked_into_reads_selected(cx: &mut TestAppContext) {
    use noshape_model::drawing::{build::PickTarget, AnnotationKind};
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-palette-reads");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    // The dimension just under the view's geometry, its value in the frame round it.
    let id = cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id).expect("a dimension");
        e.edit_sheet("Move annotation", cx, |s| {
            let a = s.annotations.iter_mut().find(|a| a.id == id).unwrap();
            a.format.prefix = "REFERENCE 1234 ".into();
            let AnnotationKind::LinearDimension { offset, .. } = &mut a.kind else { panic!("a linear dimension") };
            *offset = -3.0;
        });
        let pl = e.placement(e.current_sheet().views[0].id).expect("its view");
        let lo = noshape_scene::drawing_tools::view_frame_box(pl.min, pl.max).0;
        let b = e.built.as_ref().expect("built");
        let at = b.geometry.texts.iter().find(|t| b.picks.get(t.pick as usize) == Some(&PickTarget::Annotation(id))).expect("its text").pos;
        assert!(at[1] > lo[1] && at[1] < pl.min[1], "its text at {at:?} between the view's corner {:?} and its frame's {lo:?}", pl.min);
        id
    }));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
    draw(cx, window);
    // Selected too, as the double-click that opens the palette leaves it.
    for selection in [Vec::new(), vec![Sel::Annotation(id)]] {
        let read = |cx: &mut TestAppContext, touched: bool| cx.update(|cx| editor.update(cx, |e, cx| {
            (e.selection, e.hover) = (selection.clone(), None);
            e.palette.as_mut().expect("the palette").touched = touched;
            e.ui_drawing_state(cx)["selection"].clone()
        }));
        assert_eq!(read(cx, false), json!([]), "only open, {selection:?}");
        assert_ne!(read(cx, true), json!([]), "clicked into, {selection:?}");
    }
}

/// Live drw-styles-radial s14: with Styles open, a dimension clicked where the runner clicks (its position) is selected
/// and, under the resting pointer, reads.
#[gpui::test]
fn with_styles_open_a_clicked_dimension_reads(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-click-styles");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let text = cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id).expect("a dimension");
        e.selection.clear();
        e.right_panel = Some(crate::drawing_panels::RightPanel::Styles);
        e.redraw(cx);
        e.ui_annotation_text(id).expect("its text")
    }));
    draw(cx, window);
    let w = cx.update(|cx| editor.read(cx).ui_target_point(&json!({"annotation": text}), cx)).expect("where the runner clicks");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(w, None, Modifiers::default());
    vcx.simulate_click(w, Modifiers::default());
    draw(cx, window);
    let (sel, hover, read) = cx.update(|cx| editor.update(cx, |e, cx| (e.selection.clone(), e.hover, e.ui_drawing_state(cx)["selection"].clone())));
    assert_ne!(read, json!([]), "selection {sel:?}, hover {hover:?}");
}

/// Live drw-dimension-prefix-suffix, -text-above-below, dp142-prefix-blur: a dimension reads as its value alone, without
/// its Prefix, Suffix or Text above / below.
#[gpui::test]
fn a_dimensions_own_texts_are_not_in_its_reading(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-own-texts");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let read = |cx: &mut TestAppContext, own: [&'static str; 4]| cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id).expect("a dimension");
        e.edit_sheet("Dimension text", cx, |s| {
            let f = &mut s.annotations.iter_mut().find(|a| a.id == id).expect("the dimension").format;
            [f.above, f.prefix, f.suffix, f.below] = own.map(String::from);
        });
        e.redraw(cx);
        e.ui_annotation_text(id).expect("its text")
    }));
    let plain = read(cx, [""; 4]);
    assert_eq!(read(cx, ["TOP", "2X ", " TYP", "BOTTOM"]), plain, "with its own texts");
}

/// Live drw-triage-1126 (1; drw-dimension-pick-esc-thrice, drw-dimension-esc-then-pick): one Esc ends a dimension tool,
/// a pick pending or not, and Ordinate, Datum and Surface finish alike (their panels close); nothing gets selected.
#[gpui::test]
fn one_esc_ends_a_dimension_tool(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{DimTool, Tool};
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-esc-hover");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    for tool in [
        Tool::Dimension { kind: DimTool::Diameter, picks: Vec::new() },
        Tool::Dimension { kind: DimTool::Radius, picks: Vec::new() },
        Tool::Ordinate { origin: None, horizontal: None, group: None },
        Tool::Datum { anchor: None },
        Tool::SurfaceFinish,
    ] {
        let name = tool.name();
        cx.update(|cx| editor.update(cx, |e, cx| {
            e.set_tool(tool, cx);
            e.cancel(cx);
            assert!(matches!(e.tool, Tool::Select), "{name}: ended by one Esc ({:?})", e.tool);
            assert!(e.panel.is_none(), "{name}: its panel closed");
            assert!(e.selection.is_empty(), "{name}: nothing selected: {:?}", e.selection);
        }));
    }
}

/// Live drw-centerline-2-point-cylinder-axis s5: Esc after a 2 point centerline reads its view lit (11-14.1 recorders
/// on); drw-dimension-line-to-line s5: Esc after a line to line dimension, the pointer resting on it, reads nothing.
#[gpui::test]
fn esc_after_a_2_point_centerline_reads_it_lit_but_not_a_line_to_line_dimension(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_model::drawing::{Annotation, AnnotationKind};
    use noshape_scene::drawing_tools::{DimTool, Tool};
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "centerline-esc");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let read = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    let dim = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let b = e.built.as_ref().expect("built");
            let (id, on) = e.current_sheet().annotations.iter().filter(|a| a.kind.is_dimension()).find_map(|a| {
                let l = b.geometry.lines.iter().find(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::Annotation(a.id)) && l.points.len() >= 2)?;
                Some((a.id, [(l.points[0][0] + l.points[1][0]) / 2.0, (l.points[0][1] + l.points[1][1]) / 2.0]))
            }).expect("a dimension with a line");
            e.tool_start = (0, id - 1);
            e.tool = Tool::Dimension { kind: DimTool::LineLine, picks: Vec::new() };
            e.cursor = on;
            e.cancel(cx);
            id
        })
    });
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().any(|a| a.id == dim)));
    assert_eq!(read(cx), json!([]), "a line to line dimension isn't kept");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.current_sheet().views[0].id;
            let id = e.current_sheet().next_annotation_id();
            e.tool_start = (0, id - 1);
            let a = Annotation { id, kind: AnnotationKind::Centerline { view, a: [0.0, 0.0], b: [0.0, 0.04], tips: [0.0; 2] }, ..Default::default() };
            e.edit_sheet("Centerline", cx, |s| s.annotations.push(a));
            e.tool = Tool::Centerline { first: None };
            e.cancel(cx);
        })
    });
    draw(cx, window);
    let sel = read(cx);
    assert_eq!(sel.as_array().map(|s| s.len()), Some(1), "{sel}");
    assert_eq!(sel[0]["kind"], "EDGE");
    assert_eq!(sel[0]["since"], "2026-11-14.1");
}

/// Live drw-styles-radial s16: Esc deselecting a clicked dimension under the pointer leaves it lit for live's reader;
/// drw-hcallout-palette-dual s24: with the pointer off it, nothing is left.
#[gpui::test]
fn esc_deselecting_a_dimension_keeps_it_lit_only_under_the_pointer(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-esc-deselect");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let (id, on) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        e.current_sheet().annotations.iter().filter(|a| a.kind.is_dimension()).find_map(|a| {
            let l = b.geometry.lines.iter().find(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::Annotation(a.id)) && l.points.len() >= 2)?;
            Some((a.id, [(l.points[0][0] + l.points[1][0]) / 2.0, (l.points[0][1] + l.points[1][1]) / 2.0]))
        }).expect("a dimension with a line")
    });
    for (at, kept) in [([-1.0e4, -1.0e4], false), (on, true)] {
        let got = cx.update(|cx| {
            editor.update(cx, |e, cx| {
                e.esc_kept.clear();
                e.selection = vec![Sel::Annotation(id)];
                e.cursor = at;
                e.update_hover(cx);
                e.cancel(cx);
                (e.selection.is_empty(), e.esc_kept.contains(&Sel::Annotation(id)))
            })
        });
        assert_eq!(got, (true, kept), "pointer at {at:?}");
    }
    // Right-click it, Edit… opens the palette, a palette change rebuilds the sheet with the pointer on the palette: the
    // dimension under the last sheet position isn't hovered, and Esc then leaves nothing lit (drw-hcallout-palette-dual
    // s24).
    let got = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.esc_kept.clear();
            e.selection = vec![Sel::Annotation(id)];
            e.cursor = on;
            e.update_hover(cx);
            e.pointer_off = true;
            e.hover = None;
            e.update_hover(cx);
            let hovered = e.hover.is_some();
            e.cancel(cx);
            (hovered, e.selection.is_empty(), e.esc_kept.contains(&Sel::Annotation(id)))
        })
    });
    assert_eq!(got, (false, true, false));
}

/// Live drw-custom-table-cell s15: Esc with a custom table's cell picked drops the cell and keeps the table selected.
#[gpui::test]
fn esc_with_a_custom_tables_cell_picked_keeps_the_table(cx: &mut TestAppContext) {
    use noshape_model::document::TabId;
    use noshape_model::drawing::{Table, TableKind};
    use noshape_scene::drawing_tools::Sel;
    let (window, editor) = drawing(cx, "custom-cell-esc");
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().next_table_id();
            let kind = TableKind::Custom { studio: TabId(1), version: None, fs: TabId(2), name: "partFaces".into(), fs_version: None, bottom_to_top: false, config: Default::default() };
            e.edit_sheet("Custom table", cx, |s| s.tables.push(Table::new(id, kind, [300.0, 200.0])));
            e.selection = vec![Sel::Table(id)];
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (1, 0), b: (1, 0) });
            e.cancel(cx);
            id
        })
    });
    draw(cx, window);
    let (cells, sel) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.cell_sel.is_some(), e.selection.clone())
    });
    assert!(!cells, "the cell dropped");
    assert_eq!(sel, vec![Sel::Table(id)]);
}

/// Live cell139-bold-undo s9: Ctrl+Z with a cell's format panel open changes nothing (its Bold stays); with the panel
/// closed it goes on to the document's Undo.
#[gpui::test]
fn ctrl_z_with_a_cells_panel_open_changes_nothing(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Table, TableKind};
    let (window, editor) = drawing(cx, "cell-panel-undo");
    let undone = std::rc::Rc::new(std::cell::Cell::new(false));
    let u = undone.clone();
    cx.update(|cx| {
        cx.on_action(move |_: &crate::actions::Undo, _| u.set(true));
    });
    let undo = |cx: &mut TestAppContext| {
        undone.set(false);
        cx.update_window(window, |_, w, cx| {
            let focus = editor.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_action(Box::new(crate::actions::Undo), cx);
        })
        .unwrap();
        undone.get()
    };
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().next_table_id();
            e.edit_sheet("Table", cx, |s| s.tables.push(Table::new(id, TableKind::General { cells: vec![vec!["a".into()]], title: None, header: false }, [200.0, 200.0])));
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (0, 0), b: (0, 0) });
        })
    })
    .unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).cell_panel_sel().is_some()), "the cell's format panel is open");
    assert!(!undo(cx), "Ctrl+Z with the panel open: nothing undone");
    cx.update(|cx| editor.update(cx, |e, _| e.cell_sel = None));
    assert!(undo(cx), "Ctrl+Z with the panel closed: the document's Undo");
}

/// Live cell217-height-expr s13-s16: Enter in the Cell panel's Text height applies it and gives the keyboard back to the
/// sheet, so Escape then closes the panel.
#[gpui::test]
fn enter_in_a_cells_text_height_gives_the_keyboard_back_to_the_sheet(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Table, TableKind};
    let (window, editor) = drawing(cx, "cell-height-enter");
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().next_table_id();
            e.edit_sheet("Table", cx, |s| s.tables.push(Table::new(id, TableKind::General { cells: vec![vec!["a".into()]], title: None, header: false }, [200.0, 200.0])));
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (0, 0), b: (0, 0) });
        })
    })
    .unwrap();
    draw(cx, window);
    let height = cx.update(|cx| editor.read(cx).cell_panel.as_ref().map(|p| p.height.clone())).expect("the cell's format panel");
    cx.update_window(window, |_, w, cx| height.update(cx, |s, cx| s.focus(w, cx))).unwrap();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("enter");
    draw(cx, window);
    let on_sheet = cx.update_window(window, |_, w, cx| editor.read(cx).focus.is_focused(w)).unwrap();
    assert!(on_sheet, "Enter: the keyboard back on the sheet");
}

/// Live drw-update-deleted-feature s9: Ø.394 placed and Esc, a Part Studio tab and back: nothing lit (Esc left it
/// hovered, not selected); drw-dim-tab-switch3: Ø.394 clicked, the same round trip keeps it selected.
#[gpui::test]
fn leaving_the_tab_drops_what_esc_left_lit_but_not_a_clicked_selection(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "dim-tab-left");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let left = |cx: &mut TestAppContext, esc: bool| {
        cx.update(|cx| editor.update(cx, |e, cx| {
            let id = e.current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id).expect("a dimension");
            e.selection = vec![Sel::Annotation(id)];
            e.esc_kept = if esc { e.selection.clone() } else { Vec::new() };
            e.tab_left(cx);
            e.selection.len()
        }))
    };
    assert_eq!(left(cx, true), 0, "what Esc left lit goes");
    assert_eq!(left(cx, false), 1, "a clicked one stays");
}

/// Live dr441-view-delete-parent: deleting Front (Delete key or its menu's Delete) asks nothing and keeps Top, Right and
/// the Isometric as base views where they were; one undo gives the projected views back.
#[gpui::test]
fn deleting_a_parent_view_frees_its_projected_views(cx: &mut TestAppContext) {
    use noshape_model::drawing::{ViewKind, ViewOrientation};
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "delete-parent");
    real_sheet(cx, window, &editor);
    let views = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().views.clone());
    let before = views(cx);
    let front = before[0].id;
    let children: Vec<_> = before.iter().filter(|v| matches!(v.kind, ViewKind::Projected { parent, .. } if parent == front)).map(|v| v.id).collect();
    assert_eq!(children.len(), 3, "Top, Right and the Isometric hang off Front");
    let check = |cx: &mut TestAppContext| {
        let after = views(cx);
        assert_eq!(after.len(), before.len() - 1, "only Front goes");
        for id in &children {
            let (v, old) = (after.iter().find(|v| v.id == *id).expect("the child stays"), before.iter().find(|v| v.id == *id).unwrap());
            assert!(matches!(v.kind, ViewKind::Base { .. }), "{id:?} is a base view now: {:?}", v.kind);
            assert_eq!(v.position, old.position, "{id:?} stays where it was");
        }
        assert!(after.iter().any(|v| matches!(v.kind, ViewKind::Base { orientation: ViewOrientation::Isometric, .. })), "the isometric one is an Isometric base");
    };
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![Sel::View(front)];
        e.delete_selection(cx);
    }));
    check(cx);
    let undo = |cx: &mut TestAppContext| cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    undo(cx);
    assert_eq!(views(cx).iter().map(|v| &v.kind).collect::<Vec<_>>(), before.iter().map(|v| &v.kind).collect::<Vec<_>>(), "one undo");
    cx.update(|cx| editor.update(cx, |e, cx| e.delete_view(front, cx)));
    check(cx);
}

/// Live drw-datum-empty-field s7-8: Backspace on the Datum tab's Label leaves the field without a tooltip and puts
/// "This field cannot be empty" on the header; s22-23: an emptied Instance count is one instance, no error anywhere.
#[gpui::test]
fn an_emptied_datum_label_errs_on_the_header_and_an_emptied_count_is_one(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "dt-empty");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Datum { anchor: None }, cx)));
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("backspace");
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).datum_dlg.as_ref().map(|d| d.label_text.clone())).as_deref(), Some(""), "the label emptied");
    let tip_over = |cx: &mut TestAppContext, id: &'static str| {
        crate::ui_script::clear_tooltip();
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
        vcx.simulate_mouse_move(gpui_kit::point(b.left() + px(20.), b.center().y), None, Modifiers::default());
        for _ in 0..4 {
            vcx.executor().advance_clock(std::time::Duration::from_millis(300));
            draw(cx, window);
        }
        crate::ui_script::shown_tooltip()
    };
    assert_eq!(tip_over(cx, "dt-label"), None, "the field: no tooltip");
    assert_eq!(tip_over(cx, "dt-title").as_deref(), Some("This field cannot be empty"), "the header's");
    // Datum target › Angle: Instance count emptied (the tab as its click sets it).
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.set_tool(Tool::DatumTarget { anchor: None }, cx);
        if let Some(d) = &mut e.datum_dlg {
            d.tab = 1;
        }
    }));
    draw(cx, window);
    let (a, b) = cx.update(|cx| {
        let e = editor.read(cx);
        let bt = e.built.as_ref().expect("built");
        let l = bt.geometry.lines.iter().find(|l| l.points.len() >= 2 && matches!(bt.picks.get(l.pick as usize), Some(PickTarget::Edge { .. }))).expect("a view edge");
        (l.points[0], l.points[l.points.len() - 1])
    });
    let click = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.cursor = at;
            e.extra_tool_click(w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    click(cx, a);
    click(cx, [a[0] + 15.0, a[1] + 15.0]);
    cx.update(|cx| editor.update(cx, |e, _| {
        if let Some(r) = e.datum_dlg.as_mut().and_then(|d| d.rows.first_mut()) {
            r.ann.target.get_or_insert_with(Default::default).angular = true;
        }
    }));
    draw(cx, window);
    // The origin enables the count.
    click(cx, b);
    // (Its row can lie under the list's lower end.)
    cx.update(|cx| editor.read(cx).datum_dlg.as_ref().expect("the dialog").scroll.scroll_to_bottom());
    draw(cx, window);
    press(cx, window, "dt-count-0");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("end backspace");
    draw(cx, window);
    let count = cx.update(|cx| editor.read(cx).datum_dlg.as_ref().and_then(|d| d.rows.first()).map(|r| r.count.read(cx).value().to_string()));
    assert_eq!(count.as_deref(), Some(""), "the count emptied");
    let instances = cx.update(|cx| editor.read(cx).datum_dlg.as_ref().and_then(|d| d.rows.first()).and_then(|r| r.ann.target.as_ref().map(|t| t.instances)));
    assert_eq!(instances, Some(1), "an emptied count is one instance");
    assert_eq!(tip_over(cx, "dt-count-0"), None, "the count: no tooltip");
    assert_eq!(tip_over(cx, "dt-title"), None, "the header: no error");
}

/// Live drw-datum-target-panel-lists s22-24: in Angle mode with no origin the Diameter distance is empty and its
/// Precision ▾ opens no list; once the origin fills it, the ▾ lists the precisions.
#[gpui::test]
fn an_empty_target_distances_precision_opens_no_list(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "dt-prec-empty");
    real_sheet(cx, window, &editor);
    let (a, b) = cx.update(|cx| {
        let e = editor.read(cx);
        let bt = e.built.as_ref().expect("built");
        let l = bt.geometry.lines.iter().find(|l| l.points.len() >= 2 && matches!(bt.picks.get(l.pick as usize), Some(PickTarget::Edge { .. }))).expect("a view edge");
        (l.points[0], l.points[l.points.len() - 1])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::DatumTarget { anchor: None }, cx)));
    draw(cx, window);
    let click = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.cursor = at;
            e.extra_tool_click(w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    click(cx, a);
    click(cx, [a[0] + 15.0, a[1] + 15.0]);
    cx.update(|cx| editor.update(cx, |e, _| {
        if let Some(r) = e.datum_dlg.as_mut().and_then(|d| d.rows.first_mut()) {
            r.ann.target.get_or_insert_with(Default::default).angular = true;
        }
    }));
    draw(cx, window);
    press(cx, window, "dt-prec-0-0");
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "an empty Diameter distance's ▾ opens no list");
    click(cx, b);
    press(cx, window, "dt-prec-0-0");
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "a filled one lists the precisions");
}

/// Live walk6 22:54 (P0 DRW-BORDER-DRAG): the frame's left line drags 50 mm and stays selected.
#[gpui::test]
fn the_sheet_border_line_drags(cx: &mut TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    use noshape_scene::drawing_tools::Sel;
    let (window, editor) = drawing(cx, "border-drag");
    cx.update_window(window, |_, _, cx| editor.update(cx, |e, cx| e.edit("Formats", cx, |d| d.props.formats_locked = false))).unwrap();
    real_sheet(cx, window, &editor);
    let [fx0, fy0, _, fy1] = cx.update(|cx| editor.read(cx).current_sheet().size.frame_rect());
    let key = noshape_model::drawing::format_line_key([fx0, fy0], [fx0, fy1]);
    let screen = |cx: &mut TestAppContext, p: [f64; 2]| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let l = e.sheet_to_local(p);
            e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
        })
    };
    // Off the zone ticks (one sits at the middle).
    let y = (fy0 + fy1) / 2.0 + 10.0;
    let (from, to) = (screen(cx, [fx0, y]), screen(cx, [fx0 + 50.0, y]));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.on_mouse_move(&MouseMoveEvent { position: from, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
        e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: from, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }, w, cx);
        for k in 1..=5 {
            let position = from + (to - from) * (k as f32 / 5.0);
            e.on_mouse_move(&MouseMoveEvent { position, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() }, w, cx);
        }
        e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
        assert_eq!(e.selection, vec![Sel::FormatLine(key)]);
        let off = e.current_sheet().format_edit(key).and_then(|f| f.offset).expect("moved");
        assert!((off[0] - 50.0).abs() < 0.5 && off[1].abs() < 0.5, "{off:?}");
    }))
    .unwrap();
}

/// qa DRW-CALLOUT-MENU-REMOVE-LEADERS (live workflows-1123 10 s22): two callouts selected, the menu has Remove leaders
/// after Add leader, and it frees both.
#[gpui::test]
fn two_callouts_menu_removes_both_leaders(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    use noshape_scene::drawing_tools::Sel;
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let edges: Vec<Value> = g["views"][0]["edges"].as_array().cloned().unwrap_or_default().into_iter().filter(|e| e["type"] == "line").take(2).collect();
        for (k, e) in edges.iter().enumerate() {
            let mid = [(num(&e["a"][0]) + num(&e["b"][0])) / 2.0, (num(&e["a"][1]) + num(&e["b"][1])) / 2.0];
            call(ctx, "drawing_callout", json!({ "drawing": dw, "anchor": mid, "position": [mid[0] + 25.0, mid[1] + 25.0 + 12.0 * k as f64], "text": (k + 1).to_string() }));
        }
    }));
    let (window, editor) = drawing(cx, "two-callouts-remove-leaders");
    real_sheet(cx, window, &editor);
    let callouts = |cx: &mut TestAppContext| cx.update(|cx| {
        editor.read(cx).current_sheet().annotations.iter().filter_map(|a| match &a.kind {
            AnnotationKind::Balloon { callout, .. } => Some((a.id, callout.free, callout.leaders.len())),
            _ => None,
        }).collect::<Vec<_>>()
    });
    let before = callouts(cx);
    assert_eq!(before.len(), 2, "two callouts: {before:?}");
    assert!(before.iter().all(|(_, free, _)| !free), "both on an edge: {before:?}");
    let rows = cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = before.iter().map(|(id, ..)| Sel::Annotation(*id)).collect();
        e.multi_selection_entries(cx)
    }));
    let labels: Vec<String> = rows.iter().filter_map(|m| if let MenuEntry::Item { label, .. } = m { Some(label.to_string()) } else { None }).collect();
    let add = labels.iter().position(|l| l == "Add leader").expect("Add leader");
    assert_eq!(labels.get(add + 1).map(String::as_str), Some("Remove leaders"), "{labels:?}");
    let act = rows.iter().find_map(|m| match m {
        MenuEntry::Item { label, act, .. } if label.as_ref() == "Remove leaders" => Some(act.clone()),
        _ => None,
    }).expect("Remove leaders");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| act(e, w, cx))).unwrap();
    let after = callouts(cx);
    assert!(after.iter().all(|(_, free, n)| *free && *n == 0), "both stand free: {after:?}");
}

/// Live cell217-delete-key s12: Delete with a table's cell selected keeps the table (the Cell panel stays open).
#[gpui::test]
fn delete_with_a_cell_selected_keeps_the_table(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Table, TableKind};
    use noshape_scene::drawing_tools::Sel;
    let (window, editor) = drawing(cx, "cell-delete-key");
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().next_table_id();
            e.edit_sheet("Table", cx, |s| s.tables.push(Table::new(id, TableKind::General { cells: vec![vec!["".into()]], title: None, header: false }, [200.0, 200.0])));
            e.selection = vec![Sel::Table(id)];
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (0, 0), b: (0, 0) });
            e.delete_selection(cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let (tables, panel) = cx.update(|cx| (editor.read(cx).current_sheet().tables.len(), editor.read(cx).cell_panel_sel().is_some()));
    assert_eq!((tables, panel), (1, true), "(tables, the Cell panel open) after Delete");
}

/// Live dr443-centermark-delete-undo: Delete with a view's edge selected deletes nothing, keeps the edge selected and
/// makes no undo step.
#[gpui::test]
fn delete_with_a_view_edge_selected_does_nothing(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewId;
    use noshape_scene::drawing_tools::Sel;
    let (window, editor) = drawing(cx, "edge-delete-key");
    let sel = vec![Sel::Edge(ViewId(1), 3)];
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, cx| {
            e.selection = sel.clone();
            e.delete_selection(cx);
        })
    })
    .unwrap();
    let (kept, undo) = cx.update(|cx| (editor.read(cx).selection.clone(), editor.read(cx).doc.read(cx).can_undo()));
    assert_eq!((kept, undo), (sel, false));
}

/// At Drawing properties' foot the "?" stands under the middle of the template's button.
#[gpui::test]
fn in_the_new_look_drawing_properties_help_is_under_the_middle_of_the_button(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_drawing_properties_help_is_under_the_middle_of_the_button", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, editor) = drawing(cx, "drawprops-foot");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.open_drawing_props(cx)));
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn")).center().x;
    assert_eq!(at("dp-help"), at("dp-dwt-box"));
}

/// A dialog's title too long for one line beside its buttons goes on in a second one, in every language.
#[gpui::test]
fn in_the_new_look_the_dialogs_long_titles_are_whole_in_every_language(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_dialogs_long_titles_are_whole_in_every_language", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "long-titles");
    real_sheet(cx, window, &editor);
    let view = cx.update(|cx| editor.read(cx).current_sheet().views[0].id);
    type Open = fn(&mut DrawingEditor, noshape_model::drawing::ViewId, &mut gpui_kit::Context<DrawingEditor>);
    let dialogs: [(&str, Open); 2] = [("Show/hide parts", |e, view, cx| e.open_hide_parts(view, cx)), ("Show/hide sketches", |e, view, cx| e.open_view_sketches(view, cx))];
    for (title, open) in dialogs {
        cx.update(|cx| editor.update(cx, |e, cx| ((e.hide_parts, e.view_sketches) = (None, None), open(e, view, cx))));
        draw(cx, window);
        noshape_ui_test_support::assert_title_whole(&mut gpui_kit::VisualTestContext::from_window(window, cx), title, &crate::i18n::LANGUAGES, |vcx, code| {
            crate::i18n::set_current(code);
            vcx.update(|w, cx| (w.refresh(), w.draw(cx).clear(cx)));
            vcx.run_until_parked();
        });
        crate::i18n::set_current("en");
    }
}

/// Drawing properties' longest switch name goes on in a second line, and the switches below it move down.
#[gpui::test]
fn in_the_new_look_a_long_switch_name_takes_a_second_line(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_long_switch_name_takes_a_second_line", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, editor) = drawing(cx, "drawprops-long-name");
    real_sheet(cx, window, &editor);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.open_drawing_props(cx);
            e.drawing_props.tab = 1;
        })
    });
    draw(cx, window);
    let height = |id: &'static str| f32::from(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn")).size.height);
    let (one, two) = (height("dp-dunder"), height("dp-djog45"));
    let size = &noshape_ui::t().size;
    assert_eq!((one, two), (size.row + size.item_gap, size.lg.height + size.item_gap), "each lights up a gap lower than it is");
}

/// Drawing properties' arrowhead and text height.
#[gpui::test]
fn a_second_click_on_a_drawing_propertys_field_closes_its_list(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_second_click_on_a_drawing_propertys_field_closes_its_list", crate::theme::set_dark) {
        return;
    }
    let (window, editor) = drawing(cx, "drawprops-twice");
    real_sheet(cx, window, &editor);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.open_drawing_props(cx);
            e.drawing_props.tab = 1;
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let height = (0..40).find(|i| vcx.debug_bounds(format!("dp-wt-dd-{i}").leak()).is_some()).expect("a height with a list");
    for (field, list) in [("dp-darrow".to_string(), "dp-darrow-menu".to_string()), (format!("dp-wt-dd-{height}"), format!("dp-wt-list-{height}"))] {
        noshape_ui_test_support::assert_field_toggles_its_list(&mut vcx, field.leak(), list.leak(), |cx| draw(cx, window));
    }
}

/// Note: Flag notes' switch has a row of its own, so its name never runs under the two fields, which end where it does.
#[gpui::test]
fn in_the_new_look_flag_notes_stands_above_its_fields(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_flag_notes_stands_above_its_fields", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "note-flag-rows");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_panel(None, [100.0, 100.0], w, cx))).unwrap();
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (flag, shape, size) = (at("note-flag"), at("note-flag-shape"), at("note-flag-size"));
    assert!(flag.bottom() <= shape.top(), "{flag:?} {shape:?}");
    assert_eq!((shape.left(), size.right()), (flag.left(), flag.right()));
    assert!(shape.right() < size.left(), "{shape:?} {size:?}");
    // No line has a flag yet: the switch's name is greyed once, and the size leaves room before its arrow.
    let inks = inks_now(cx, window);
    let ink = |text: &str| inks.iter().find(|i| i.0 == text).unwrap_or_else(|| panic!("{text} not drawn"));
    assert!(ink("Flag notes").2.a >= noshape_ui::t().opacity.disabled - 0.01, "{:?}", ink("Flag notes"));
    let arrow = px(8. + noshape_ui::t().space.sm);
    assert!(ink("2 Characters").1.right() + px(4.) <= size.right() - arrow, "{:?} in {size:?}", ink("2 Characters"));
}

/// Cell: its two rows of tools stand apart, and its tools are as flat as a note's.
#[gpui::test]
fn in_the_new_look_a_cells_tools_are_as_a_notes(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Table, TableKind};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_cells_tools_are_as_a_notes", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "cell-tools");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().next_table_id();
            let cells = vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into()]];
            e.edit_sheet("Table", cx, |s| s.tables.push(Table::new(id, TableKind::General { cells, title: None, header: false }, [200.0, 200.0])));
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (0, 0), b: (0, 0) });
        })
    })
    .unwrap();
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (table, text) = (at("cp-row-table"), at("cp-row-text"));
    assert!(text.top() - table.bottom() >= px(noshape_ui::t().form.gap), "{table:?} {text:?}");
    let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
    let tools = table.scale(scale);
    let lit: Vec<_> = quads.iter().filter(|q| q.background.as_solid().is_some_and(|fill| fill.a > 0.) && tools.contains(&q.bounds.center()) && q.bounds.size.width < tools.size.width / 4.).map(|q| q.bounds).collect();
    assert!(lit.is_empty(), "{lit:?}");
}

/// Note: the font and the height stand over the flag's shape and size, in line with them, and the colour is a button as wide
/// as Bold beside it.
#[gpui::test]
fn in_the_new_look_a_notes_fields_end_in_line(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_notes_fields_end_in_line", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "note-in-line");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_panel(None, [100.0, 100.0], w, cx))).unwrap();
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (panel, font, height, shape, size) = (at("dr-note-panel"), at("note-font"), at("note-height"), at("note-flag-shape"), at("note-flag-size"));
    assert_eq!((font.left(), height.left(), height.right()), (shape.left(), size.left(), size.right()));
    let pad = px(noshape_ui::t().form.pad);
    assert!((font.left() - panel.left() - pad).abs() <= px(1.), "{font:?} in {panel:?}");
    assert!((panel.right() - height.right() - pad).abs() <= px(1.), "{height:?} in {panel:?}");
}

/// Every text with its place and colour, drawn anew: a view kept from the last frame notes none.
fn inks_now(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<(String, Bounds<Pixels>, Hsla)> {
    cx.update_window(window, |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        w.painted_inks()
    })
    .unwrap()
}

/// Note: a font, a height and a shape that are set have the text's own colour, as only a placeholder is grey.
#[gpui::test]
fn in_the_new_look_a_notes_values_are_not_grey(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_notes_values_are_not_grey", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "note-values");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_panel(None, [100.0, 100.0], w, cx))).unwrap();
    draw(cx, window);
    let inks = inks_now(cx, window);
    for id in ["note-font", "note-height", "note-flag-shape"] {
        let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
        let (text, _, color) = inks.iter().find(|(text, at, _)| !text.trim().is_empty() && field.contains(&at.center())).unwrap_or_else(|| panic!("{id}: no value"));
        assert_eq!(*color, noshape_ui::role::text_primary().into(), "{id}: {text:?}");
    }
}

/// Surface finish stands on the same ground as the other dialogs, and its type starts where a dropdown's value does.
#[gpui::test]
fn in_the_new_look_surface_finish_is_a_dialog_as_the_others(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_surface_finish_is_a_dialog_as_the_others", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "sf-ground");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_surface_finish_panel(None, [100.0, 100.0], "3.2", &Default::default(), w, cx))).unwrap();
    draw(cx, window);
    let inks = inks_now(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (panel, kind) = (at("dr-panel"), at("dr-sf-type"));
    let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
    let grounds: Vec<_> = quads.iter().filter(|q| q.bounds == panel.scale(scale)).filter_map(|q| q.background.as_solid()).filter(|fill| fill.a > 0.).collect();
    assert_eq!(grounds, [noshape_ui::form_fill()]);
    let name = inks.iter().find(|(text, at, _)| !text.is_empty() && kind.contains(&at.center())).expect("the type's name").1;
    assert!((name.left() - kind.left() - px(noshape_ui::t().select.left)).abs() <= px(1.), "{name:?} in {kind:?}");
}

/// Table: Rows and Columns end the dialog's own room before its edge.
#[gpui::test]
fn in_the_new_look_the_table_tools_fields_reach_its_side(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_table_tools_fields_reach_its_side", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "table-fields-side");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::General, view: None, origin: None }, cx)));
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (panel, rows, columns) = (at("dr-table-tool"), at("tt-field-Rows"), at("tt-field-Columns"));
    assert_eq!((rows.left(), rows.right()), (columns.left(), columns.right()));
    assert!((panel.right() - rows.right() - px(noshape_ui::t().form.pad)).abs() <= px(1.), "{rows:?} in {panel:?}");
}

/// Create Drawing: "Options" starts under the title.
#[gpui::test]
fn in_the_new_look_create_drawings_words_start_in_line(cx: &mut TestAppContext) {
    use crate::drawing_create::{CreateDrawingDialog, CreateRequest};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_create_drawings_words_start_in_line", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (_, editor) = drawing(cx, "create-in-line");
    drop(editor);
    let (window, dialog) = cx.update(|cx| {
        let bounds = Bounds { origin: Point::default(), size: size(px(1400.), px(1000.)) };
        crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let request = CreateRequest { source: None, name: Some("Plate".into()), external: None };
            cx.new(|cx| CreateDrawingDialog::new(request, "Plate".into(), Vec::new(), window, cx))
        })
        .unwrap()
    });
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    assert_eq!(at("cd-title").left(), at("cd-options").left());
    // The heading, the list's empty line and the switch under the list; then a template's own row.
    let left = |cx: &mut TestAppContext, text: &str| inks_now(cx, window).into_iter().find(|i| i.0 == text).unwrap_or_else(|| panic!("{text} not drawn")).1.left();
    cx.update(|cx| dialog.update(cx, |d, cx| d.show_recent(Vec::new(), cx)));
    let heading = left(cx, "Template");
    assert_eq!((left(cx, "No templates for this standard."), left(cx, "Show Noshape drawing templates")), (heading, heading));
    let first = cx.update(|cx| dialog.update(cx, |d, cx| d.show_recent(vec![0], cx))).expect("a template");
    assert_eq!(left(cx, first), heading);
}

/// Inserting a table: the whole name of its order is read, in both dialogs.
#[gpui::test]
fn in_the_new_look_an_inserted_tables_order_is_not_cut(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_an_inserted_tables_order_is_not_cut", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "insert-table-order");
    real_sheet(cx, window, &editor);
    for kind in [TableTool::CutList, TableTool::Custom] {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind, view: None, origin: None }, cx)));
        draw(cx, window);
        draw(cx, window);
        let text = "Top to bottom";
        let room = inks_now(cx, window).into_iter().find(|i| i.0 == text).unwrap_or_else(|| panic!("{kind:?}: {text} not drawn whole")).1.size.width;
        let needed = cx.update_window(window, |_, w, _| w.text_system().shape_line(text.into(), noshape_ui::text_step(13.33), &[w.text_style().to_run(text.len())], None).width()).unwrap();
        assert!(needed > px(0.) && needed <= room, "{kind:?}: {text} takes {needed:?} and has {room:?}");
    }
}

/// Custom table: its rows stand as far apart as in every other form.
#[gpui::test]
fn in_the_new_look_a_custom_tables_rows_stand_evenly(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_custom_tables_rows_stand_evenly", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "custom-table-rows");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Custom, view: None, origin: None }, cx)));
    draw(cx, window);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let rows = ["ct-add", "ct-insert", "ct-order"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn")));
    let gap = px(noshape_ui::t().form.gap);
    assert_eq!([rows[1].top() - rows[0].bottom(), rows[2].top() - rows[1].bottom()], [gap, gap]);
}

/// Select a custom table: the open list lies over the button under it; a second click on the field closes it.
#[gpui::test]
fn in_the_new_look_the_list_of_custom_tables_lies_over_the_dialog(cx: &mut TestAppContext) {
    use crate::drawing_custom_table::Picker;
    use noshape_scene::drawing_tools::{TableTool, Tool};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_list_of_custom_tables_lies_over_the_dialog", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = heights_table(cx, "custom-table-list");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Table { kind: TableTool::Custom, view: None, origin: None }, cx);
        })
    });
    draw(cx, window);
    draw(cx, window);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.custom_tables.dlg.as_mut().expect("the dialog").picker = Some(Picker::Table { pending: None, list_open: false });
            cx.notify();
        })
    });
    draw(cx, window);
    draw(cx, window);
    let at = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id);
    let (field, done) = (at(cx, "ct-pick-table").expect("the field"), at(cx, "ct-pick-done").expect("Done"));
    press(cx, window, "ct-pick-table");
    let list = at(cx, "ct-pick-list").expect("the list");
    assert_eq!((list.left(), list.right()), (field.left(), field.right()), "as wide as its field");
    assert_eq!(at(cx, "ct-pick-done"), Some(done), "Done stays");
    noshape_ui_test_support::assert_lies_over(&mut gpui_kit::VisualTestContext::from_window(window, cx), "ct-pick-list", "Done");
    press(cx, window, "ct-pick-table");
    assert_eq!(at(cx, "ct-pick-list"), None, "a second click closes it");
}

/// Callout: "2 Characters" leaves room before its list's arrow.
#[gpui::test]
fn in_the_new_look_a_callouts_size_keeps_off_its_arrow(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_callouts_size_keeps_off_its_arrow", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "callout-size-arrow");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Balloon { anchor: None }, cx)));
    draw(cx, window);
    draw(cx, window);
    let name = inks_now(cx, window).into_iter().find(|i| i.0 == "2 Characters").expect("the size's name").1;
    let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("callout-size").expect("the size's list");
    let arrow = px(8. + noshape_ui::t().space.sm);
    let whole = noshape_ui_test_support::ruler::width_as_drawn("2 Characters", noshape_ui::typed_size(0.));
    assert!(name.left() + whole + px(4.) <= field.right() - arrow, "{whole:?} wide from {name:?} in {field:?}");
}

/// Note and Cell: the text height stands in its field whole, before the list's arrow.
#[gpui::test]
fn in_the_new_look_a_text_height_is_not_cut(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_text_height_is_not_cut", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "text-height-whole");
    real_sheet(cx, window, &editor);
    let whole = |cx: &mut TestAppContext, panel: &str, height: String| {
        draw(cx, window);
        let (room, needed) = cx
            .update_window(window, |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
                let room = w.painted_inks().into_iter().find(|(text, ..)| *text == height).unwrap_or_else(|| panic!("{panel}: {height:?} not drawn")).1;
                let style = w.text_style();
                let run = style.to_run(height.len());
                (room.size.width, w.text_system().shape_line(height.clone().into(), noshape_ui::text_step(13.33), &[run], None).width())
            })
            .unwrap();
        assert!(needed > px(0.) && needed <= room, "{panel}: {height:?} takes {needed:?} and has {room:?}");
    };
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_note_panel(None, [100.0, 100.0], w, cx))).unwrap();
    let height = cx.update(|cx| match &editor.read(cx).panel {
        Some(crate::drawing_view::Panel::Note { height, .. }) => height.read(cx).value().to_string(),
        _ => panic!("the Note panel isn't open"),
    });
    whole(cx, "Note", height);
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, cx| {
            e.panel = None;
            let id = e.current_sheet().next_table_id();
            e.edit_sheet("Table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, noshape_model::drawing::TableKind::General { cells: vec![vec!["a".into()]], title: None, header: false }, [200.0, 200.0])));
            e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (0, 0), b: (0, 0) });
        })
    })
    .unwrap();
    draw(cx, window);
    let height = cx.update(|cx| editor.read(cx).cell_panel.as_ref().map(|p| p.height.read(cx).value().to_string())).expect("the Cell panel");
    whole(cx, "Cell", height);
}

/// The value typed on a sketch's dimension stands in the middle of its box.
#[gpui::test]
fn in_the_new_look_a_sketch_dimensions_value_stands_in_the_middle_of_its_box(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_sketch_dimensions_value_stands_in_the_middle_of_its_box", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "sketch-dimension-middle");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            let mut placed = None;
            e.edit_sheet("Dimension", cx, |s| {
                let line = s.sketch.sketch.add_line(glam::DVec2::new(40.0, 40.0), glam::DVec2::new(80.0, 40.0));
                placed = s.add_sketch_dimension(line.0, [60.0, 60.0]);
            });
            e.open_sketch_dim_box(placed.expect("a dimension"), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let value = cx.update(|cx| editor.read(cx).sketch_dim_edit.as_ref().and_then(|edit| edit.input.read(cx).text_bounds())).expect("the value drawn");
    let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("sketch-dim-box").expect("the box drawn");
    assert_eq!(value.center().y, field.center().y, "{value:?} in {field:?}");
    noshape_ui_test_support::assert_keeps_the_pointer(&mut gpui_kit::VisualTestContext::from_window(window, cx), "sk-dim-tol");
}

/// Weld symbol: the leader's arrow ends above the switches under it.
#[gpui::test]
fn in_the_new_look_the_weld_arrow_ends_above_its_switches(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_weld_arrow_ends_above_its_switches", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "weld-arrow-room");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(crate::drawing_view::Tool::Weld, cx)));
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (arrow, all, reference, symmetric) = (at("weld-arrow"), at("weld-all"), at("weld-ref"), at("weld-sym"));
    assert!(arrow.bottom() <= all.top(), "{arrow:?} {all:?}");
    assert_eq!((all.top(), all.right()), (reference.top(), symmetric.right()));
}

/// The names of Insert view's and Image properties' rows stand in line with the title.
#[gpui::test]
fn in_the_new_look_a_panels_names_stand_in_line_with_its_title(cx: &mut TestAppContext) {
    use noshape_model::drawing::{ViewKind, ViewOrientation};
    use noshape_scene::drawing_tools::Tool;
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_panels_names_stand_in_line_with_its_title", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "names-in-line");
    real_sheet(cx, window, &editor);
    let in_line = |cx: &mut TestAppContext, names: &[&'static str]| {
        draw(cx, window);
        let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn")).left();
        let title = at("dr-title");
        for name in names {
            assert_eq!(at(name), title, "{name}");
        }
    };
    let source = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find_map(|v| if let ViewKind::Base { source, .. } = &v.kind { Some(*source) } else { None })).expect("a base view");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::InsertView { source, orientation: ViewOrientation::Front, part: None }, cx)));
    in_line(cx, &["dr-name-View orientation", "dr-name-View scale", "dr-name-View simplification"]);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Select, cx);
            e.panel = Some(crate::drawing_view::Panel::ImageProps { rows: vec![("Document", "Plate".into()), ("Reference", "photo.png  In progress".into())], tab: None });
            cx.notify();
        })
    });
    in_line(cx, &["dr-name-Document", "dr-name-Reference"]);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.panel = None;
            e.set_tool(Tool::Table { kind: noshape_scene::drawing_tools::TableTool::General, view: None, origin: None }, cx);
        })
    });
    draw(cx, window);
    in_line(cx, &["tt-name-Rows", "tt-name-Columns", "tt-corner-title"]);
}

/// Aligned section view's three boxes and Custom table's fields end in line, whatever stands beside them.
#[gpui::test]
fn in_the_new_look_a_panels_fields_end_in_line(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_panels_fields_end_in_line", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "fields-in-line");
    real_sheet(cx, window, &editor);
    let at = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let view = cx.update(|cx| editor.read(cx).current_sheet().views[0].id);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::AlignedSection { parent: Some(view), center: None, a: None, b: None }, cx)));
    draw(cx, window);
    draw(cx, window);
    let (center, viewing, revolved, flip) = (at(cx, "da-center"), at(cx, "da-viewing"), at(cx, "da-revolved"), at(cx, "da-flip"));
    assert_eq!((center.left(), revolved.left()), (viewing.left(), viewing.left()));
    assert_eq!((center.right(), revolved.right()), (flip.right(), flip.right()), "Flip ends where the boxes do");
    assert!(viewing.right() < flip.left() && viewing.center().y == flip.center().y, "{viewing:?} {flip:?}");

    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Custom, view: None, origin: None }, cx)));
    draw(cx, window);
    draw(cx, window);
    let (dialog, add, studio, insert) = (at(cx, "dr-custom-dlg"), at(cx, "ct-add"), at(cx, "ct-studio"), at(cx, "ct-insert"));
    assert_eq!((add.left(), insert.left()), (dialog.left() + px(noshape_ui::side_room(0.)), add.left()));
    assert_eq!((studio.right(), insert.right()), (dialog.right() - px(noshape_ui::side_room(0.)), studio.right()));
    assert_eq!(add.size.height, noshape_ui::md(26.), "as high as the lists beside them");
}

/// Hole table in every language: a long name takes its room from the list beside it, then wraps, and the list ends inside the panel
/// (HOLE-TABLE-PRECISION-GERMAN).
#[gpui::test]
fn in_the_new_look_the_hole_tables_lists_end_in_line_in_every_language(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{TableTool, Tool};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_hole_tables_lists_end_in_line_in_every_language", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "hole-table-languages");
    real_sheet(cx, window, &editor);
    let view = cx.update(|cx| editor.read(cx).current_sheet().views.first().map(|v| v.id));
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Hole, view, origin: None }, cx)));
    for (code, language) in crate::i18n::LANGUAGES {
        crate::i18n::set_current(code);
        cx.update(|cx| editor.update(cx, |_, cx| cx.notify()));
        draw(cx, window);
        draw(cx, window);
        let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
        let (dialog, precision, order) = (at("dr-hole-table-dlg"), at("hole-table-precision"), at("hole-table-order"));
        println!("{language}: {precision:?} in {dialog:?}");
        assert_eq!(precision.right(), order.right(), "{language}: in line");
        assert_eq!(precision.right(), dialog.right() - px(noshape_ui::side_room(0.)), "{language}: inside the panel");
        for (list, name) in [(precision, at("hole-table-name:Location precision")), (order, at("hole-table-name:Order"))] {
            assert!(list.size.width >= noshape_ui::length::field_md(), "{language}: {list:?}");
            assert!(list.left() - name.right() >= noshape_ui::name_gap(), "{language}: {name:?} before {list:?}");
            assert!(name.size.height <= px(noshape_ui::line_row(28.)), "{language}: {name:?} in its row");
        }
        // (Tests draw every letter equally wide, wider than the app: only a short name leaves the lists their whole width.)
        if code == "zh-TW" {
            assert_eq!((precision.size.width, order.size.width), (px(132.), px(148.)), "beside a short name");
        }
    }
    crate::i18n::set_current("en");
}

/// The Hole table's Origin takes clicks as the fields under it do: a set one is dropped and picked again, one not set
/// takes the focus back from X direction; the same for a further view's.
#[gpui::test]
fn the_hole_tables_origins_take_clicks(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{PickedPoint, TableTool, Tool};
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_hole_tables_origins_take_clicks", crate::theme::set_dark) {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "hole-table-origins");
    real_sheet(cx, window, &editor);
    let (first, second) = cx.update(|cx| editor.update(cx, |e, cx| {
        let view = e.current_sheet().views.first().expect("a view").clone();
        let (first, second) = (view.id, e.current_sheet().next_view_id());
        e.edit_sheet("Insert view", cx, |s| s.views.push(noshape_model::drawing::DrawingView { id: second, ..view }));
        (first, second)
    }));
    draw(cx, window);
    let point = |view| Some(PickedPoint { view, p: [0., 0.], r: None });
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.set_tool(Tool::Table { kind: TableTool::Hole, view: Some(first), origin: point(first) }, cx);
        e.sync_hole_table_dlg();
        e.hole_dlg.as_mut().expect("its panel").more.push((second, point(second)));
        cx.notify();
    }));
    draw(cx, window);
    let origins = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let set = matches!(e.tool, Tool::Table { origin: Some(_), .. });
        (set, e.hole_dlg.as_ref().is_some_and(|d| d.more[0].1.is_some()), e.hole_origins_done())
    });
    assert_eq!(origins(cx), (true, true, true));
    press(cx, window, "hole-table-more-origin-0");
    assert_eq!(origins(cx), (true, false, false), "the further view's is dropped");
    press(cx, window, "hole-table-origin");
    assert_eq!(origins(cx), (false, false, false), "the first view's is dropped");
    for origin in ["hole-table-origin", "hole-table-more-origin-0"] {
        press(cx, window, "hole-table-x-dir");
        let picks_direction = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).hole_dlg.as_ref().is_some_and(|d| d.x_picking));
        assert!(picks_direction(cx));
        press(cx, window, origin);
        assert!(!picks_direction(cx), "{origin} takes the next click");
    }
}

/// Tables: "2 Characters" fits before its arrow, and the shape beside it gives up the room.
#[gpui::test]
fn in_the_new_look_the_revision_callouts_size_has_room_for_its_longest_choice(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_revision_callouts_size_has_room_for_its_longest_choice", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, editor) = drawing(cx, "drawprops-callout-size");
    real_sheet(cx, window, &editor);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.open_drawing_props(cx);
            e.drawing_props.tab = 6;
        })
    });
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (shape, size, font) = (at("dp-rcshape"), at("dp-rcfit"), at("dp-rcfont"));
    assert_eq!((shape.left(), size.right()), (font.left(), font.right()), "both end where the font below them does");
    assert!(size.size.width >= px(114.) && size.left() > shape.right(), "{shape:?} {size:?}");
}

/// In the smallest window Hatch ends above the tabs with its settings scrolling, and nothing in it is squeezed.
#[gpui::test]
fn in_the_new_look_hatch_fits_the_smallest_window(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_hatch_fits_the_smallest_window", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "hatch-small-window");
    real_sheet(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_hatch_dialog(None, w, cx))).unwrap();
    // The app's tabs take the window's foot.
    let mut smallest = noshape_ui_test_support::ruler::SMALLEST;
    smallest.height -= px(noshape_ui::page_end());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(smallest);
    draw(cx, window);
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (color, preview, settings) = (at("hd-color").size, at("hd-preview").size, at("hatch-settings"));
    assert_eq!(color.width, color.height, "the colour is a square");
    assert_eq!(preview, gpui_kit::size(noshape_ui::text_width(150.), noshape_ui::text_line(100.)), "the preview keeps its size");
    assert!(settings.bottom() <= smallest.height, "{settings:?} ends above the tabs");
    assert!(settings.size.height >= px(200.), "{settings:?} shows several settings at once");
}

/// The hint of Adjust linestyle's empty field stays inside the field, however long it is.
#[gpui::test]
fn in_the_new_look_adjust_linestyles_hint_stays_in_its_field(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_adjust_linestyles_hint_stays_in_its_field", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "linestyle-hint");
    let view = cx.update(|cx| editor.read(cx).drawing.sheets[0].views[0].id);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_linestyle(view, w, cx))).unwrap();
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (field, hint) = (at("ls-edges"), at("ls-edges-hint"));
    let side = px(noshape_ui::field_room(0.));
    assert!(hint.left() >= field.left() + side && hint.right() <= field.right() - side, "{hint:?} runs over {field:?}");
    assert!(hint.top() >= field.top() && hint.bottom() <= field.bottom(), "{hint:?} is higher than {field:?}");
}

/// The Format painter's prompt takes several lines and is as far from its box as the words of a field of one line.
#[gpui::test]
fn in_the_new_look_the_format_painters_prompt_has_room_in_its_box(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_format_painters_prompt_has_room_in_its_box", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "painter-prompt");
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_format_painter(cx)));
    draw(cx, window);
    let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fp-box").expect("the prompt's box");
    let lines: Vec<_> = cx
        .update_window(window, |_, w, _| w.painted_in_order())
        .unwrap()
        .into_iter()
        .filter_map(|item| match item {
            gpui::PaintedItem::Text { bounds, .. } if field.contains(&bounds.center()) => Some(bounds),
            _ => None,
        })
        .collect();
    let top = lines.iter().map(|b| f32::from(b.top())).fold(f32::MAX, f32::min);
    let bottom = lines.iter().map(|b| f32::from(b.bottom())).fold(f32::MIN, f32::max);
    let line = f32::from(noshape_ui::text_line(16.));
    assert!(bottom - top > 1.5 * line, "takes several lines: {lines:?}");
    let room = (noshape_ui::t().size.control - line) / 2.;
    for side in [top - f32::from(field.top()), f32::from(field.bottom()) - bottom] {
        assert!((side - room).abs() < 0.6, "{side} px between the words and the box, not {room}");
    }
}

/// "Move to sheet": its field keeps the card's room under it, and its name stands on the title's line, level with the field.
#[gpui::test]
fn in_the_new_look_move_to_sheets_field_has_room_under_it(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_move_to_sheets_field_has_room_under_it", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "move-sheet-room");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.built.as_ref().expect("built").placements.first().expect("a view").id;
            e.open_move_sheet(crate::drawing_move_sheet::MoveTarget::View(view), cx);
        })
    });
    draw(cx, window);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let [card, title, name, field] = ["dr-move-sheet", "dr-title", "ms-name", "ms-sheet"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    let t = noshape_ui::t();
    let under = f32::from(card.bottom() - field.bottom());
    assert!((under - t.form.pad).abs() < 0.6, "{under} px under {field:?} in {card:?}");
    assert!((name.left() - title.left()).abs() < px(0.6), "{name:?} under {title:?}");
    assert!((name.center().y - field.center().y).abs() < px(1.), "{name:?} beside {field:?}");
}

/// "Stacked callouts": its title is whole, the anchor stands on the title's line, and its list's name is level in its box.
#[gpui::test]
fn in_the_new_look_the_stacked_callouts_texts_line_up(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_stacked_callouts_texts_line_up", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    use noshape_model::drawing::{Annotation, AnnotationKind};
    let (window, editor) = drawing(cx, "stacked-callouts-room");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.built.as_ref().expect("built").placements.first().expect("a view").id;
            e.edit_sheet("Callout", cx, |s| s.annotations.push(Annotation { id: 900, kind: AnnotationKind::balloon(view, [0., 0.], "1"), position: [80., 60.], ..Default::default() }));
            e.open_stack_dlg(900, cx);
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let [card, title, anchor, list, hint] = ["dr-stack-dlg", "dr-title", "stack-anchor", "stack-list", "stack-hint"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    let words: Vec<_> = cx
        .update_window(window, |_, w, _| w.painted_in_order())
        .unwrap()
        .into_iter()
        .filter_map(|item| match item {
            gpui::PaintedItem::Text { text, bounds, .. } if title.contains(&bounds.center()) => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(words.last().map(String::as_str), Some("Stacked callouts"), "the title in {title:?} of {card:?}, over what the sheet shows there");
    let cut = cx.update_window(window, |_, w, _| w.cut_texts()).unwrap();
    assert!(cut.iter().all(|(text, _)| text != "Stacked callouts"), "cut short in {card:?}: {cut:?}");
    assert!((anchor.left() - title.left()).abs() < px(0.6), "{anchor:?} under {title:?}");
    assert!((hint.center().y - list.center().y).abs() < px(0.6), "{hint:?} in {list:?}");
}

/// "Table properties" shows its whole title.
#[gpui::test]
fn in_the_new_look_table_properties_shows_its_whole_title(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Table, TableKind};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_table_properties_shows_its_whole_title", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "table-properties-title");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().next_table_id();
            e.edit_sheet("Table", cx, |s| s.tables.push(Table::new(id, TableKind::General { cells: vec![vec!["a".into()]], title: None, header: false }, [200.0, 200.0])));
            e.open_table_props_corner(id, cx);
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let [card, title] = ["dr-table-props", "dr-title"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    let words: Vec<_> = cx
        .update_window(window, |_, w, _| w.painted_in_order())
        .unwrap()
        .into_iter()
        .filter_map(|item| match item {
            gpui::PaintedItem::Text { text, bounds, .. } if title.contains(&bounds.center()) => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(words.last().map(String::as_str), Some("Table properties"), "the title in {title:?} of {card:?}, over what the sheet shows there");
    let cut = cx.update_window(window, |_, w, _| w.cut_texts()).unwrap();
    assert!(cut.iter().all(|(text, _)| text != "Table properties"), "cut short in {card:?}: {cut:?}");
}

/// The colour's numbers in Note color and in Drawing properties' Color have Appearance's fields, which show all of
/// "000000" and "255", and stand inside their dialog; a colour to pick is large enough to click.
#[gpui::test]
fn in_the_new_look_a_colours_numbers_have_room(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::Tool;
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_colours_numbers_have_room", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "colour-number-room");
    let fields = |cx: &mut TestAppContext, dialog: &'static str| {
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let card = vcx.debug_bounds(dialog).unwrap_or_else(|| panic!("no {dialog}"));
        let boxes = ["colour-#", "colour-R", "colour-G", "colour-B"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id} in {dialog}")));
        let [code, channel] = [noshape_ui::appearance_code_width(0.), noshape_ui::appearance_channel_width(0.)].map(gpui_kit::px);
        assert_eq!(boxes.map(|b| b.size.width), [code, channel, channel, channel], "{dialog}");
        let side = gpui_kit::px(noshape_ui::t().form.pad);
        assert!(boxes[0].left() >= card.left() + side && boxes[3].right() <= card.right() - side, "{dialog}: {boxes:?} in {card:?}");
        for pair in boxes.windows(2) {
            assert!(pair[1].left() - pair[0].right() >= gpui_kit::px(noshape_ui::t().space.xs), "{dialog}: {pair:?}");
        }
    };
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_color_dialog(None, std::rc::Rc::new(|_, _| ()), w, cx))).unwrap();
    fields(cx, "dr-color");
    let texts: Vec<String> = cx.update_window(window, |_, w, _| w.painted_inks()).unwrap().into_iter().map(|(text, ..)| text).collect();
    assert!(texts.iter().any(|t| t == "000000") && !texts.iter().any(|t| t == "#000000"), "the sign stands before the code, not in it too");
    cx.update(|cx| editor.update(cx, |e, _| e.color_dlg = None));
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.cursor = [60.0, 40.0];
            e.tool_click(w, cx);
            e.open_note_color(w, cx);
        })
    })
    .unwrap();
    fields(cx, "dr-note-color");
    let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("nc-add").expect("the + of Custom colors");
    assert!(add.size.width >= gpui_kit::px(noshape_ui::t().size.xs.height), "{add:?}");
}

/// A note low on the sheet: its colours would run out of the window under it.
#[gpui::test]
fn a_notes_colours_stay_inside_the_window(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_notes_colours_stay_inside_the_window", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, editor) = drawing(cx, "note-colour-room");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut open_at = |height: f32, at: [f64; 2]| {
        vcx.simulate_resize(gpui_kit::size(gpui_kit::px(1600.), gpui_kit::px(height)));
        vcx.update(|w, _| w.refresh());
        draw(&mut vcx, window);
        vcx.update(|w, cx| editor.update(cx, |e, cx| {
            (e.note_color, e.panel) = (None, None);
            e.open_note_panel(None, e.to_sheet(at), w, cx);
            e.open_note_color(w, cx);
        }));
        draw(&mut vcx, window);
        ["dr-note-panel", "dr-note-color"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")))
    };
    let (high, low) = (1000., 620.);
    let [panel, colours] = open_at(high, [500., 300.]);
    let under = colours.top() - panel.top();
    assert!(colours.bottom() <= gpui_kit::px(high) - noshape_ui::window_room(), "there is room: {colours:?}");
    let [panel, colours] = open_at(low, [500., 560.]);
    assert!(panel.top() + under + colours.size.height > gpui_kit::px(low), "else this checks nothing: {panel:?} {colours:?}");
    let left = gpui_kit::px(low) - noshape_ui::window_room() - colours.bottom();
    assert!((0. ..=1.).contains(&f32::from(left)), "it moved up just as far as it must: {left:?} left under {colours:?}");
    assert!(colours.left() >= panel.right(), "over the Note panel's buttons: {panel:?} {colours:?}");
    let [panel, colours] = open_at(low, [1500., 560.]);
    assert!(panel.right() + colours.size.width > gpui_kit::px(1600.), "there is room to the right: {panel:?} {colours:?}");
    assert!(colours.right() <= panel.left(), "over the Note panel's buttons: {panel:?} {colours:?}");
}

/// A drawing over its tabs, as the workspace shows it.
struct OverTabs(Entity<DrawingEditor>);

impl gpui_kit::Render for OverTabs {
    fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        use gpui_kit::{ParentElement as _, Styled as _, div};
        div().size_full().flex().flex_col().child(div().w_full().flex_1().min_h_0().child(self.0.clone())).child(div().w_full().h(px(44.)).flex_none())
    }
}

/// In the new look a note's colours end over the tabs and beside an open panel. In the smallest window, where they fit on
/// neither side of the Note panel, they leave its ✓ and ✕ free; no look cuts them off.
#[gpui::test]
fn a_notes_colours_leave_the_tabs_and_the_note_panels_signs_free(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_notes_colours_leave_the_tabs_and_the_note_panels_signs_free", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, editor) = drawing(cx, "note-colour-tabs");
    cx.update_window(window, |_, w, cx| {
        let page = cx.new(|_| OverTabs(editor.clone()));
        w.replace_root(cx, |w, cx| gpui_kit::base::Root::new(page, w, cx));
    })
    .unwrap();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let least = noshape_ui::length::least_window();
    let mut tight = 0;
    for (size, at, props) in [
        (gpui_kit::size(px(1600.), px(700.)), [500., 620.], false),
        (gpui_kit::size(px(1600.), px(700.)), [1500., 620.], false),
        (gpui_kit::size(px(1600.), px(700.)), [1200., 620.], true),
        (least, [260., 480.], false),
        (least, [260., 250.], false),
        (least, [20., 480.], false),
        (least, [800., 480.], false),
    ] {
        vcx.simulate_resize(size);
        vcx.update(|w, _| w.refresh());
        draw(&mut vcx, window);
        vcx.update(|w, cx| editor.update(cx, |e, cx| {
            (e.note_color, e.panel, e.drawing_props.open) = (None, None, props);
            e.open_note_panel(None, e.to_sheet(at), w, cx);
            e.open_note_color(w, cx);
        }));
        draw(&mut vcx, window);
        let [panel, colours, ok, cancel] = ["dr-note-panel", "dr-note-color", "note-ok", "note-cancel"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
        let what = format!("{size:?} {at:?}: {panel:?} {colours:?} {ok:?}");
        let floating = noshape_ui::floating();
        // (The margin over the tabs belongs to the page, which here ends at them.)
        let under = if floating { px(44.) } else { px(0.) };
        assert!(colours.top() >= px(0.) && colours.bottom() <= size.height - under, "cut off or over the tabs: {what}");
        let side = if props && floating { px(crate::drawing_panels::panel_w()) } else { px(0.) };
        assert!(colours.left() >= px(0.) && colours.right() <= size.width - side, "cut off or over the open panel: {what}");
        assert!(!colours.intersects(&ok) && !colours.intersects(&cancel), "over the Note panel's buttons: {what}");
        tight += usize::from(panel.left() < colours.size.width && size.width - panel.right() < colours.size.width);
    }
    assert!(tight > 0, "there is room beside the Note panel everywhere");
}

/// A title block field's tooltip is whole where the sheet area ends, at the bottom and on the right.
#[gpui::test]
fn a_title_fields_tooltip_is_whole_at_the_edge_of_the_sheet_area(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_title_fields_tooltip_is_whole_at_the_edge_of_the_sheet_area", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, editor) = drawing(cx, "field-tip-room");
    real_sheet(cx, window, &editor);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for from_corner in [[400., 300.], [400., 6.], [6., 6.]] {
        vcx.update(|w, cx| editor.update(cx, |e, _| {
            let b = e.built.clone().expect("built");
            let revision = |t: &PickTarget| matches!(t, PickTarget::TitleField(k) if k == "Revision");
            e.hover = Some(b.picks.iter().position(revision).expect("the revision field") as u32);
            let [width, height] = e.size_px();
            e.cursor = e.to_sheet([width - from_corner[0], height - from_corner[1]]);
            w.refresh();
        }));
        draw(&mut vcx, window);
        let tip = vcx.debug_bounds("dr-field-tip").expect("the tooltip");
        let (items, size) = vcx.update(|w, _| (w.painted_in_order(), w.viewport_size()));
        let seen = items.iter().find_map(|i| match i {
            gpui::PaintedItem::Text { text, seen, .. } if text == "Drawing revision" => Some(*seen),
            _ => None,
        });
        let (seen, room) = (seen.expect("its text").intersect(&tip), noshape_ui::window_room());
        assert_eq!(seen, tip, "cut off, {from_corner:?} px from the corner");
        assert!(tip.right() <= size.width - room && tip.bottom() <= size.height - room, "{tip:?} in {size:?}");
    }
}

/// The list at the top of Inspection table and of MBD status stands clear of its name, and of the line under it.
#[gpui::test]
fn in_the_new_look_a_panels_list_stands_clear_of_its_name(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_panels_list_stands_clear_of_its_name", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "panel-list-room");
    for panel in [crate::drawing_panels::RightPanel::InspectionTable, crate::drawing_panels::RightPanel::MbdStatus] {
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                e.right_panel = Some(panel);
                cx.notify();
            })
        });
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let [name, list] = ["panel-list-name", "panel-list"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id} in {panel:?}")));
        assert_eq!(list.left() - name.right(), noshape_ui::name_gap(), "{panel:?}");
        if panel == crate::drawing_panels::RightPanel::InspectionTable {
            let under = vcx.debug_bounds("it-scroll").expect("the table");
            assert_eq!(under.top() - list.bottom(), gpui_kit::px(noshape_ui::t().form.gap));
        }
    }
}

/// The texts of Inspection table stand clear of the lines beside them, and those of MBD status under their columns' names.
#[gpui::test]
fn in_the_new_look_a_panel_tables_texts_stand_in_their_columns(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_panel_tables_texts_stand_in_their_columns", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    SUGGESTED.set(true);
    HOLED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let hole = call(ctx, "query_entities", json!({ "kind": "faces", "surface": "cylinder", "tab": "Part Studio 1" }))["faces"][0]["id"].clone();
        call(ctx, "part_annotation", json!({ "tab": "Part Studio 1", "action": "add_dimension", "entities": [hole], "plane": "top", "position": [0, 10, 20] }));
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "NOTE", "position": [30, 40] }));
    }));
    let (window, editor) = drawing(cx, "panel-table-columns");
    let mut texts_of = |panel: crate::drawing_panels::RightPanel, scope: &'static str, scrolled: bool| {
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                e.right_panel = Some(panel);
                cx.notify();
            })
        });
        draw(cx, window);
        let scope = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(scope).unwrap_or_else(|| panic!("no {scope} in {panel:?}"));
        if scrolled {
            let delta = gpui_kit::ScrollDelta::Pixels(gpui_kit::point(gpui_kit::px(-2000.), gpui_kit::px(0.)));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::ScrollWheelEvent { position: scope.center(), delta, ..Default::default() });
            draw(cx, window);
        }
        let items = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
        let texts = items.into_iter().filter_map(|item| match item {
            gpui::PaintedItem::Text { text, bounds, .. } if scope.contains(&bounds.origin) => Some((text, bounds)),
            _ => None,
        });
        (scope, texts.collect::<Vec<_>>())
    };
    let side = noshape_ui::field_side(3.);
    let (table, texts) = texts_of(crate::drawing_panels::RightPanel::InspectionTable, "it-scroll", false);
    let item = texts.iter().find(|t| t.0 == "Item").unwrap_or_else(|| panic!("no Item: {texts:?}")).1;
    assert!(item.left() - table.left() >= side, "{item:?} in {table:?}");
    let mut left = vec!["Type", "Nominal Value", "Tolerance", "Upper Limit", "Lower Limit"];
    for scrolled in [false, true] {
        let (table, texts) = texts_of(crate::drawing_panels::RightPanel::MbdStatus, "mbd-chars", scrolled);
        let (names, rows): (Vec<_>, Vec<_>) = texts.iter().partition(|t| t.1.top() < table.top() + gpui_kit::px(20.));
        assert!(!rows.is_empty(), "a dimension's row: {texts:?}");
        for (text, at) in rows {
            assert!(names.iter().any(|n| (n.1.left() - at.left()).abs() <= gpui_kit::px(0.5)), "{text} stands under no column's name: {texts:?}");
        }
        left.retain(|name| !names.iter().any(|n| n.0 == *name && n.1.right() < table.right()));
    }
    assert!(left.is_empty(), "{left:?} can't be scrolled into the panel");
}

/// The lists of Inspection item fill their fields, so that their arrows stand at the fields' ends.
#[gpui::test]
fn in_the_new_look_inspection_items_lists_fill_their_fields(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_inspection_items_lists_fill_their_fields", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "inspection-lists");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_inspection(w, cx))).unwrap();
    draw(cx, window);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    for [list, field] in [["insp-shape", "insp-shape-box"], ["insp-chars", "insp-chars-box"]] {
        let [list, field] = [list, field].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
        let sides = [list.left() - field.left(), field.right() - list.right()];
        assert!((sides[0] - sides[1]).abs() < px(0.6), "{sides:?} beside {list:?} in {field:?}");
    }
    let off = gpui_kit::point(px(1.), px(1.));
    noshape_ui_test_support::assert_answers_the_pointer(&mut cx, &["insp-shape-box", "insp-chars-box"], off, |cx| draw(cx, window));
}

/// The small dialog that renames a row keeps a dialog's room around its field.
#[gpui::test]
fn in_the_new_look_a_rows_rename_field_has_room_around_it(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_rows_rename_field_has_room_around_it", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, editor) = drawing(cx, "row-rename-room");
    cx.update(|cx| editor.update(cx, |e, _| e.sheets_open = true));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_row_rename(crate::drawing_extra::RowRename::Sheet(0), w, cx))).unwrap();
    draw(cx, window);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let [card, field] = ["dr-row-rename", "row-rename-field"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    let pad = noshape_ui::t().form.pad;
    for side in [field.left() - card.left(), card.right() - field.right(), card.bottom() - field.bottom()] {
        assert!((f32::from(side) - pad).abs() < 1.1, "{side:?} beside {field:?} in {card:?}");
    }
}

/// A BOM's long source ends before the arrow of its field, and most of the field is the name's.
#[gpui::test]
fn a_bom_tables_long_source_ends_before_its_arrow(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_bom_tables_long_source_ends_before_its_arrow", crate::theme::set_dark).is_some() {
        return;
    }
    use noshape_scene::drawing_tools::{TableTool, Tool};
    START.set(Some("pin-block-asm-drawing"));
    let (window, editor) = drawing(cx, "bom-long-source");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let doc = e.doc.clone();
            let assemblies: Vec<_> = doc.read(cx).session.doc.ordered_tabs().into_iter().filter(|t| matches!(t.content, noshape_model::document::TabContent::Assembly(_))).map(|t| t.id).collect();
            doc.update(cx, |d, cx| {
                d.edit_document("Rename", cx, |doc| {
                    for id in assemblies {
                        doc.tab_mut(id).expect("the assembly").name = "Gearbox housing with its bearings and every fastener".into();
                    }
                })
            });
            e.tool = Tool::Table { kind: TableTool::Bom, view: None, origin: None };
            e.sync_table_dlg();
        })
    });
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (field, name) = (at("table-dlg-source"), at("table-dlg-source-name"));
    // The new look's arrow is 16 wide, as far from the field's right edge as in every other field; Classic's keeps at least 20 clear.
    let arrow = field.right() - if noshape_ui::floating() { px(noshape_ui::t().select.right + 16.) } else { px(20.) };
    assert!(name.right() <= arrow, "{name:?} runs into the arrow of {field:?}");
    assert!(name.size.width >= field.size.width * 0.6, "{name:?} has little of {field:?}");
}

/// The composite part a cut list takes its rows from stands in a field like the other ones of its dialog.
#[gpui::test]
fn in_the_new_look_a_cut_lists_source_starts_where_the_other_fields_values_do(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_cut_lists_source_starts_where_the_other_fields_values_do", crate::theme::set_dark).is_some() {
        return;
    }
    use noshape_scene::drawing_tools::{TableTool, Tool};
    let (window, editor) = drawing(cx, "cut-list-source");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.tool = Tool::Table { kind: TableTool::CutList, view: None, origin: None };
            e.sync_table_dlg();
            let source = noshape_model::drawing::CompositeSource { tab: e.tab, version: None, part: noshape_model::reference::BodyId { feature: noshape_model::reference::FeatureId(1), index: 0 }, label: "Frame".into() };
            e.table_dlg.as_mut().expect("the dialog").cut_source = Some(source);
            cx.notify();
        })
    });
    draw(cx, window);
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (field, name) = (at("table-dlg-composite-source"), at("table-dlg-composite-source-name"));
    if !noshape_ui::floating() {
        assert_eq!(name.left() - field.left(), px(4.), "Classic's own");
        return;
    }
    let (other, value) = (at("table-dlg-order"), at("table-dlg-order-name"));
    let inset = name.left() - field.left();
    assert!((inset - (value.left() - other.left())).abs() <= px(1.), "{name:?} in {field:?}, {value:?} in {other:?}");
    assert!(inset >= px(noshape_ui::t().select.left), "{name:?} starts at the edge of {field:?}");
    assert_eq!(field.size.height, other.size.height, "as high");
    assert!(((name.center().y - field.center().y) - (value.center().y - other.center().y)).abs() <= px(1.), "{name:?} in {field:?}, {value:?} in {other:?}");
}

/// In the new look a field that shows a pick starts its words where the other fields start theirs.
fn assert_words_start_in_field(window: AnyWindowHandle, cx: &TestAppContext, field: &'static str, words: &'static str, classic: f32) {
    let at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (field, words) = (at(field), at(words));
    let inset = words.left() - field.left() - px(1.);
    let wanted = if noshape_ui::floating() { px(noshape_ui::t().select.left) } else { px(classic) };
    assert!((inset - wanted).abs() < px(0.5), "{words:?} in {field:?}: {inset:?}, not {wanted:?}");
}

#[gpui::test]
fn in_the_new_look_replicate_regions_field_starts_its_words_as_other_fields_do(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_replicate_regions_field_starts_its_words_as_other_fields_do", crate::theme::set_dark).is_some() {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "replicate-field");
    real_sheet(cx, window, &editor);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.current_sheet().views.first().expect("a view").id;
            e.replicate_dlg = Some(crate::drawing_replicate::ReplicateDlg::Create { view, center: None, rect: None, select: false });
            cx.notify();
        })
    });
    draw(cx, window);
    assert_words_start_in_field(window, cx, "rr-field", "rr-field-words", 6.);
}

#[gpui::test]
fn in_the_new_look_a_datum_targets_fields_start_their_words_as_other_fields_do(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_datum_targets_fields_start_their_words_as_other_fields_do", crate::theme::set_dark).is_some() {
        return;
    }
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::Tool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "datum-fields");
    real_sheet(cx, window, &editor);
    let edge = cx.update(|cx| {
        let built = editor.read(cx).built.as_ref().expect("built");
        built.geometry.lines.iter().find(|l| l.points.len() >= 2 && matches!(built.picks.get(l.pick as usize), Some(PickTarget::Edge { .. }))).expect("a view edge").points[0]
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::DatumTarget { anchor: None }, cx)));
    draw(cx, window);
    for at in [edge, [edge[0] + 15.0, edge[1] + 15.0]] {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.cursor = at;
            e.extra_tool_click(w, cx);
        }))
        .unwrap();
        draw(cx, window);
    }
    assert_words_start_in_field(window, cx, "dt-origin-0", "dt-origin-0-words", 6.);
    assert_words_start_in_field(window, cx, "dt-loc-0", "dt-loc-0-words", 6.);
}

/// A panel over the rounded Measure button would show the button's edge and shadow round its own corner.
#[gpui::test]
fn in_the_new_look_the_measure_button_stands_beside_an_open_right_panel(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_measure_button_stands_beside_an_open_right_panel", crate::theme::set_dark).is_some() {
        return;
    }
    let (window, editor) = drawing(cx, "measure-beside-panel");
    real_sheet(cx, window, &editor);
    let at = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id);
    draw(cx, window);
    let alone = at(cx, "dr-measure").expect("the Measure button");
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.right_panel = Some(crate::drawing_panels::RightPanel::Styles);
        cx.notify();
    }));
    draw(cx, window);
    let (button, panel) = (at(cx, "dr-measure").expect("the Measure button"), at(cx, "dr-right-panel").expect("the panel"));
    let (gap, edge) = (px(noshape_ui::t().shell.side), cx.update_window(window, |_, w, _| w.viewport_size().width).unwrap());
    assert_eq!((panel.left() - button.right(), button.bottom()), (gap, alone.bottom()), "{button:?} beside {panel:?}");
    assert_eq!(edge - panel.right(), edge - alone.right(), "the panel ends where the button did");
    press(cx, window, "dr-measure");
    assert!(cx.update(|cx| editor.read(cx).measure.is_some()), "it still takes a click");
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.right_panel = None;
        cx.notify();
    }));
    draw(cx, window);
    assert_eq!(at(cx, "dr-measure"), Some(alone), "back in the corner once the panel is closed");
}

/// The texts painted from here on, in a process of its own: each is looked up as in another language and stays English.
fn note_painted_texts() {
    gpui_kit::set_text_translator(Some(|_| None));
    gpui_kit::set_translated_text_log(Some(|text, _, looked_up| {
        if looked_up {
            PAINTED.lock().unwrap().insert(text.to_string());
        }
    }));
}

static PAINTED: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Each painted text with a word in it is translated in every language. (The tables leave out a text that is spelled
/// alike in a language, as "Standard" in German; that can't be in the four that have their own letters.)
fn assert_painted_texts_are_translated() {
    const OWN_LETTERS: [&str; 4] = ["ja", "ko", "zh-CN", "zh-TW"];
    const PROPER_NAMES: [&str; 3] = ["ANSI", "ISO", "Noto Sans"];
    let words = |text: &str| text.split_whitespace().filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() > 2).count();
    let painted = PAINTED.lock().unwrap();
    // (Classic draws fewer: only its gaps are measured, nothing is hovered.)
    let least = if noshape_ui::floating() { 100 } else { 80 };
    assert!(painted.len() > least, "{} texts painted", painted.len());
    let english: Vec<String> = painted.iter().filter(|text| words(text) > 0 && !PROPER_NAMES.contains(&text.as_str())).filter_map(|text| {
        let missing = crate::i18n::missing(text);
        missing.iter().any(|code| OWN_LETTERS.contains(code)).then(|| format!("{text:?}: {}", missing.join(" ")))
    }).collect();
    assert!(english.is_empty(), "no translation:\n{}", english.join("\n"));
}

/// Every item of the drawing's window, and of what its tools open, has one of the five sizes (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_the_drawing_stands_on_the_scale(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_the_drawing_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    note_painted_texts();
    let (window, editor) = drawing(cx, "new-look-scale");
    // The app gives the library's menus our look at its start.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    draw(cx, window);
    ruler.measure_hovered(cx, window, "the window", draw);
    ruler.measure_tools_alone(cx, window, draw, |cx| {
        cx.update(|cx| editor.update(cx, |e, cx| (e.cancel_hatch(cx), e.cancel_inspection(cx))));
    });
    // The bar of the test's window has no room for Hatch region's button.
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_hatch_dialog(None, w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).hatch_dlg.is_some()), "Hatch region is open");
    ruler.measure_hovered(cx, window, "Hatch region", draw);
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel_hatch(cx)));
    // The rows with a menu are the sheet list's: its sheet, view and reference.
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    draw(cx, window);
    ruler.measure_menus(cx, window, draw);
    cx.update(|cx| editor.update(cx, |e, cx| e.open_studio_chooser(cx)));
    draw(cx, window);
    ruler.measure_sources(cx, window, "the Part Studio picker", draw);
    ruler.assert_on_scale();
    assert_painted_texts_are_translated();
}

/// DRW-VERSION-EDITS-SHOWN: a version is view only, so an edit there leaves the sheet as it was; back in the
/// workspace the same edit is taken.
#[gpui::test]
fn an_edit_in_a_version_leaves_the_sheet_as_it_was(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "version-edit");
    draw(cx, window);
    let view = |cx: &mut TestAppContext, version: bool| {
        cx.update(|cx| {
            let doc = editor.read(cx).doc.clone();
            doc.update(cx, |d, cx| {
                let head = version.then(|| d.session.head().unwrap());
                d.session.view_microversion(head).unwrap();
                d.reloaded(cx);
            })
        });
        draw(cx, window);
    };
    let shift = |cx: &mut TestAppContext| {
        cx.update(|cx| editor.update(cx, |e, cx| e.edit_sheet("Move view", cx, |s| s.views[0].position[0] += 20.0)));
        draw(cx, window);
        cx.update(|cx| editor.read(cx).current_sheet().views[0].position[0])
    };
    let x = cx.update(|cx| editor.read(cx).current_sheet().views[0].position[0]);
    view(cx, true);
    assert_eq!(shift(cx), x, "nothing moves in a version");
    view(cx, false);
    assert_eq!(shift(cx), x + 20.0, "the workspace takes it");
}

/// The dialogs filled in on a sheet with views: every item has one of the five sizes too.
#[gpui::test]
fn every_box_of_the_drawings_filled_dialogs_stands_on_the_scale(cx: &mut TestAppContext) {
    use crate::drawing_view::{TableTool, Tool};
    use noshape_model::drawing::weld::WeldJoint;
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_the_drawings_filled_dialogs_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    SUGGESTED.set(true);
    note_painted_texts();
    let (window, editor) = drawing(cx, "new-look-filled");
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    draw(cx, window);
    real_sheet(cx, window, &editor);
    let view = cx.update(|cx| editor.read(cx).current_sheet().views.first().map(|v| v.id));
    assert!(view.is_some(), "a sheet with views");
    let tools = [
        ("Hole table", Tool::Table { kind: TableTool::Hole, view, origin: None }),
        ("Detail view", Tool::Detail { parent: view, center: None, radius: None }),
        ("Aligned section view", Tool::AlignedSection { parent: view, center: None, a: None, b: None }),
        ("Datum", Tool::Datum { anchor: None }),
        ("Datum target", Tool::DatumTarget { anchor: None }),
        ("Break view", Tool::Break { parent: view, first: None, vertical: true }),
        ("Revision table", Tool::Table { kind: TableTool::Revision, view: None, origin: None }),
        ("BOM table", Tool::Table { kind: TableTool::Bom, view, origin: None }),
        ("Cut list table", Tool::Table { kind: TableTool::CutList, view, origin: None }),
        ("Section view", Tool::Section { parent: view, p0: None, line: None, partial: false, jogs: vec![] }),
        ("Auxiliary view", Tool::Auxiliary { parent: None }),
        ("Crop view", Tool::Crop { parent: view, first: None, circle: false }),
        ("Centermark", Tool::Centermark),
        ("Callout", Tool::Balloon { anchor: None }),
        ("Geometric tolerance", Tool::Gdt),
        ("Surface finish", Tool::SurfaceFinish),
        ("Edge condition symbol", Tool::EdgeCondition),
        ("Weld symbol", Tool::Weld),
    ];
    for (name, tool) in tools {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(tool, cx)));
        draw(cx, window);
        let open = cx.update(|cx| {
            let e = editor.read(cx);
            let views = [e.detail_dlg.is_some(), e.aligned_dlg.is_some(), e.break_dlg.is_some(), e.section_dlg.is_some(), e.aux_dlg.is_some(), e.crop_dlg.is_some()];
            let marks = [e.datum_dlg.is_some(), e.centermark_dlg.is_some(), e.callout_dlg.is_some(), e.gdt_dlg.is_some(), e.panel.is_some(), e.edge_condition_dlg.is_some(), e.weld_dlg.is_some()];
            views.contains(&true) || marks.contains(&true) || [e.hole_dlg.is_some(), e.revision_dlg.is_some(), e.table_dlg.is_some()].contains(&true)
        });
        assert!(open, "{name}'s dialog is open");
        ruler.measure_hovered(cx, window, name, draw);
        if name == "Weld symbol" {
            cx.update(|cx| {
                editor.update(cx, |e, cx| {
                    let spec = &mut e.weld_dlg.as_mut().unwrap().spec;
                    (spec.arrow.joint, spec.other.joint, spec.stagger) = (WeldJoint::Fillet, WeldJoint::Fillet, true);
                    cx.notify();
                })
            });
            draw(cx, window);
            ruler.measure_hovered(cx, window, "Weld symbol, a joint on both sides", draw);
        }
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                e.set_tool(Tool::Select, cx);
                e.panel = None;
            })
        });
        draw(cx, window);
    }
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_sheet_props(0, w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).sheet_props.is_some()), "Sheet properties is open");
    ruler.measure_hovered(cx, window, "Sheet properties", draw);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let sheet = &mut e.drawing.sheets[0];
            let (width_mm, height_mm) = sheet.size.size_mm();
            sheet.size = noshape_model::drawing::SheetSize::Custom { width_mm, height_mm };
            sheet.format.border = true;
            cx.notify();
        })
    });
    draw(cx, window);
    ruler.measure(cx, window, "Sheet properties, a custom size");
    cx.update(|cx| editor.update(cx, |e, _| e.sheet_props = None));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_props(view.unwrap(), w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).view_props.is_some()), "View properties is open");
    ruler.measure_hovered(cx, window, "View properties", draw);
    if noshape_ui::floating() {
        let left = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).left();
        assert_eq!(left("vp-badge"), left("vp-reference"), "the badge stands under the reference it is of");
    }
    cx.update(|cx| editor.update(cx, |e, _| e.view_props = None));
    type Open = fn(&mut DrawingEditor, noshape_model::drawing::ViewId, &mut gpui_kit::Window, &mut gpui_kit::Context<DrawingEditor>);
    let of_a_view: [(&str, Open); 3] = [
        ("Reference manager", |e, _, _, cx| e.open_ref_manager(cx)),
        ("Show/hide edges", |e, view, _, cx| e.open_hide_edges(view, cx)),
        ("Line style", |e, view, w, cx| e.open_linestyle(view, w, cx)),
    ];
    for (name, open) in of_a_view {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| open(e, view.unwrap(), w, cx))).unwrap();
        draw(cx, window);
        assert!(cx.update(|cx| editor.read(cx).ref_manager.is_some() || editor.read(cx).hide_edges.is_some() || editor.read(cx).linestyle.is_some()), "{name} is open");
        ruler.measure_hovered(cx, window, name, draw);
        cx.update(|cx| editor.update(cx, |e, _| (e.ref_manager, e.hide_edges, e.linestyle) = (None, None, None)));
    }
    cx.update(|cx| editor.update(cx, |e, cx| e.open_drawing_props(cx)));
    draw(cx, window);
    ruler.measure_hovered(cx, window, "Drawing properties", draw);
    for tab in 0..8 {
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                e.drawing_props.tab = tab;
                cx.notify();
            })
        });
        draw(cx, window);
        ruler.measure(cx, window, &format!("Drawing properties, tab {tab}"));
    }
    // The rows that stand there with some choices only: Dashes of the ANSI threads, the fractions of an inch.
    for (tab, choice) in [(3, "ANSI threads"), (0, "fractions of an inch")] {
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                e.drawing_props.tab = tab;
                e.drawing.props.view_tab.thread_style = Some(noshape_model::drawing::ThreadStyle::Ansi);
                e.drawing.props.units = Some(noshape_model::drawing::DimUnits::InchFraction);
                cx.notify();
            })
        });
        draw(cx, window);
        ruler.measure(cx, window, &format!("Drawing properties, {choice}"));
    }
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.drawing_props.open = false;
            cx.notify();
        })
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::BrokenOut { parent: None, points: vec![], done: false }, cx)));
    draw(cx, window);
    ruler.measure_hovered(cx, window, "Broken-out section before its profile", draw);
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Select, cx);
            let hole = serde_json::from_value(json!({ "profile": [[0., 0.], [0.01, 0.], [0.01, 0.01]], "depth": 0.01, "offset": 0.001 })).unwrap();
            let sheet = e.sheet;
            e.drawing.sheets[sheet].views[0].broken_out.push(hole);
            e.open_broken_out_panel(view.unwrap(), 0, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).panel.is_some()), "Broken-out section is open");
    ruler.measure_hovered(cx, window, "Broken-out section", draw);
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, _| {
            e.panel = None;
            let (sheet, parent) = (e.sheet, view.unwrap());
            let mut section = e.drawing.sheets[sheet].views[0].clone();
            section.id = noshape_model::drawing::ViewId(9000);
            section.broken_out.clear();
            section.kind = noshape_model::drawing::ViewKind::Section { parent, line: vec![[-0.01, 0.], [0.01, 0.]], label: "A".into(), cuts: vec![] };
            e.drawing.sheets[sheet].views.push(section);
        })
    })
    .unwrap();
    for (name, depth, up_to) in [("Edit section", None, false), ("Edit section, blind", Some(0.01), false), ("Edit section, up to entity", Some(0.01), true)] {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                let sheet = e.sheet;
                e.drawing.sheets[sheet].views.last_mut().unwrap().section_depth = depth;
                e.open_section_edit(noshape_model::drawing::ViewId(9000), w, cx);
                e.section_edit.as_mut().unwrap().up_to = up_to;
            })
        })
        .unwrap();
        draw(cx, window);
        ruler.measure_hovered(cx, window, name, draw);
        cx.update(|cx| editor.update(cx, |e, cx| e.close_section_edit(false, cx)));
    }
    ruler.assert_on_scale();
    assert_painted_texts_are_translated();
}

/// Ink beside the paper is drawn light only where the ground round it is dark: in the new look's dark theme.
#[test]
fn ink_beside_the_paper_is_light_on_a_dark_desk_only() {
    for (theme, dark) in [("light", false), ("dark", true), ("classic-light", false), ("classic-dark", false)] {
        noshape_ui::scoped(noshape_ui::shipped(theme).unwrap(), || {
            assert_eq!(super::drawing_view::dark_desk([297.0, 210.0]).is_some_and(|d| d.ink > 0.5), dark, "{theme}");
        });
    }
}

/// The drawing itself says how its export ended (ruling EXPORT-DONE-BANNER): where the file is, or why there is none.
#[gpui::test]
fn a_drawings_export_says_how_it_ended(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "export-banner");
    draw(cx, window);
    let dir = noshape_ui_test_support::test_dir("noshape-drawing-export-banner-files");
    std::fs::create_dir_all(&dir).unwrap();
    let export = |cx: &mut TestAppContext, path: std::path::PathBuf| {
        cx.update(|cx| editor.update(cx, |e, cx| e.write_export_with(Default::default(), vec![0], "Plate Drawing 1".into(), Some(path), cx)));
        cx.run_until_parked();
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            e.notice.clone().map(|(error, msg)| (error, crate::doc_model::notice_text(&e.doc, msg, cx)))
        })
    };
    let good = dir.join("Plate Drawing 1.pdf");
    let done = format!("Plate Drawing 1.pdf was exported successfully. {}", crate::file_dialogs::show_in_folder_label());
    assert_eq!(export(cx, good.clone()), Some((false, done)));
    assert!(good.exists());
    let (error, text) = export(cx, dir.join("no such folder").join("Plate Drawing 1.pdf")).expect("a banner");
    assert!(error && text.starts_with("Plate Drawing 1.pdf could not be exported: "), "{text}");
    cx.executor().advance_clock(std::time::Duration::from_secs(60));
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).notice.is_some()), "stays until it is closed");
}

/// The strip of buttons ends at the open panel's edge in every window, and each button opens its panel and closes it
/// again.
#[gpui::test]
fn the_strip_stands_at_the_edge_of_the_open_panel(cx: &mut TestAppContext) {
    const TEST: &str = "the_strip_stands_at_the_edge_of_the_open_panel";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let (window, editor) = drawing(cx, "strip-at-panel");
    real_sheet(cx, window, &editor);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let gap = if noshape_ui::floating() { noshape_ui::t().shell.side } else { 0. };
    for room in [gpui_kit::size(px(1600.), px(900.)), noshape_ui::length::least_window()] {
        cx.simulate_resize(room);
        draw(&mut cx, window);
        for (id, panel) in [("drp-insp", "dr-right-panel"), ("drp-styles", "dr-right-panel"), ("drp-props", "dr-drawing-props"), ("drp-mbd", "dr-right-panel")] {
            for open in [true, false] {
                let button = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id}"));
                cx.simulate_click(button.center(), gpui_kit::Modifiers::default());
                draw(&mut cx, window);
                assert_eq!(cx.update(|_, cx| editor.read(cx).right_panel_width() > 0.), open, "{id} in {room:?}");
                let strip = cx.debug_bounds("dr-panel-strip").expect("the strip");
                let edge = if open { cx.debug_bounds(panel).unwrap_or_else(|| panic!("{id}: its panel")).left() - px(gap) } else { room.width - px(gap) };
                assert!((f32::from(strip.right() - edge)).abs() <= 1.5 && strip.left() > px(0.), "{id} in {room:?}, open {open}: {strip:?} at {edge}");
            }
        }
    }
}

/// A sheet in a window of another size keeps its proportions from the first moment on, before its next picture is in.
#[gpui::test]
fn a_sheet_is_never_stretched_into_another_size(cx: &mut TestAppContext) {
    use gpui_kit::{px, size};
    let _lock = noshape_ops::doc::gpu_lock();
    if noshape_render::gpu_or_skip(Gpu::headless_rendering()).is_none() {
        return;
    }
    RENDERING.set(true);
    let (window, editor) = drawing(cx, "sheet-unstretched");
    real_sheet(cx, window, &editor);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    // The sheet's picture, the one picture shown that large: how much wider and higher than its own size it is painted.
    let stretch = |cx: &mut gpui_kit::VisualTestContext| {
        let all = cx.update(|w, _| w.pictures_with_masks());
        let large: Vec<_> = all.iter().filter(|p| p.2.width.0 > 400 && p.2.height.0 > 400).collect();
        assert_eq!(large.len(), 1, "the sheet's picture: {all:?}");
        let (at, own) = (large[0].0.size, large[0].2);
        [at.width.0 / own.width.0 as f32, at.height.0 / own.height.0 as f32]
    };
    for (i, (w, h)) in [(1700., 900.), (1100., 900.), (1100., 700.), (1700., 900.)].into_iter().enumerate() {
        cx.simulate_resize(size(px(w), px(h)));
        draw(&mut cx, window);
        if i > 0 {
            assert!(!cx.read(|cx| editor.read(cx).picture_current()), "{w} x {h}: no new picture yet");
            let [x, y] = stretch(&mut cx);
            assert!((x / y - 1.).abs() < 0.01, "{w} x {h}: painted {x} wider and {y} higher");
        }
        for _ in 0..1500 {
            if cx.read(|cx| editor.read(cx).picture_current()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            cx.update(|_, cx| editor.read(cx).gpu.deliver_frames());
            draw(&mut cx, window);
        }
        draw(&mut cx, window);
        let [x, y] = stretch(&mut cx);
        assert!((x - 1.).abs() < 0.01 && (y - 1.).abs() < 0.01, "{w} x {h}: its own picture, {x} by {y}");
    }
}

/// A drawing's right panel is dragged between its opening width and 0.8 x (the drawing's width - 40 px), one width for every
/// panel, kept closed and in every window (live hm1230-panelw-drw); the strip follows its edge.
#[gpui::test]
fn a_drawings_right_panel_is_dragged_wider(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, point, size};
    const TEST: &str = "a_drawings_right_panel_is_dragged_wider";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    const PANELS: [(&str, &str); 4] = [("drp-insp", "dr-right-panel"), ("drp-styles", "dr-right-panel"), ("drp-props", "dr-drawing-props"), ("drp-mbd", "dr-right-panel")];
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "panel-dragged");
    real_sheet(cx, window, &editor);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let gap = if noshape_ui::floating() { noshape_ui::t().shell.side } else { 0. };
    let near = |a: f32, b: f32| (a - b).abs() <= 1.5;
    let beside = |cx: &mut gpui_kit::VisualTestContext, panel: &'static str, at: &str| {
        draw(cx, window);
        let [panel, strip] = [panel, "dr-panel-strip"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{at}: {id}")));
        let edge = cx.update(|w, _| w.viewport_size().width);
        assert!(near(f32::from(panel.left() - strip.right()), gap) && strip.left() > px(0.), "{at}: {strip:?} at {panel:?}");
        assert!(near(f32::from(edge - panel.right()), gap), "{at}: {panel:?} in a window {edge} wide");
        f32::from(panel.size.width)
    };
    let press = |cx: &mut gpui_kit::VisualTestContext, id: &'static str| {
        let button = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id}")).center();
        cx.simulate_click(button, Modifiers::default());
        draw(cx, window);
    };
    cx.simulate_resize(size(px(1919.), px(900.)));
    draw(&mut cx, window);
    let narrowest = if noshape_ui::floating() { 384. } else { 370. };
    let widest_in = |window: f32| 0.8 * (noshape_ui::studio_room(window) - gap - 40.);
    let widest = widest_in(1919.);
    for (id, panel) in PANELS {
        press(&mut cx, id);
        for (grab, x, width) in [(-2., 1000., 1919. - gap - 1000.), (2., 3., widest), (2., 1900., narrowest)] {
            let at = format!("{id} to {x}");
            let from = cx.debug_bounds(panel).expect("the panel");
            let (grip, y) = (f32::from(from.left()) + grab, f32::from(from.top()) + 60.);
            cx.simulate_mouse_move(point(px(grip), px(y)), None, Modifiers::default());
            cx.simulate_mouse_down(point(px(grip), px(y)), MouseButton::Left, Modifiers::default());
            let mut last = 0.;
            for step in 0..=4 {
                let to = point(px(grip + 4. + (x - grip - 4.) * step as f32 / 4.), px(y));
                cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
                last = beside(&mut cx, panel, &at);
            }
            cx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
            assert!(near(last, width), "{at}: {last} px wide, not {width}");
            press(&mut cx, id);
            assert!(cx.debug_bounds(panel).is_none(), "{at}: closed");
            for (id, panel) in PANELS {
                press(&mut cx, id);
                assert!(near(beside(&mut cx, panel, &at), width), "{at}: {id} opened again");
                press(&mut cx, id);
            }
            press(&mut cx, id);
        }
        press(&mut cx, id);
    }
    crate::ui::RightPane::Drawing.set_width(471.);
    press(&mut cx, "drp-insp");
    for room in [size(px(1200.), px(800.)), noshape_ui::length::least_window(), size(px(1919.), px(900.))] {
        cx.simulate_resize(room);
        assert!(near(beside(&mut cx, "dr-right-panel", &format!("{room:?}")), 471.), "{room:?} takes from the sheet");
    }
    // The pointer runs ahead of the edge, over a view: nothing lights up under it.
    cx.update(|_, cx| editor.update(cx, |e, cx| e.zoom_to_fit(cx)));
    draw(&mut cx, window);
    let over: Vec<_> = cx.read(|cx| {
        let e = editor.read(cx);
        let view = e.built.as_ref().expect("a sheet").placements[0];
        let at = |k: u32, i: usize| view.min[i] + (view.max[i] - view.min[i]) * f64::from(k) / 6.;
        let points = (1..6).flat_map(|kx| (1..6).map(move |ky| [kx, ky])).map(|[kx, ky]| e.sheet_to_local([at(kx, 0), at(ky, 1)]));
        points.map(|[x, y]| e.bounds.origin + point(px(x as f32), px(y as f32))).collect()
    });
    let lit = |cx: &mut gpui_kit::VisualTestContext| cx.read(|cx| editor.read(cx).hover.is_some());
    let view = *over
        .iter()
        .find(|at| {
            cx.simulate_mouse_move(**at, None, Modifiers::default());
            lit(&mut cx)
        })
        .unwrap_or_else(|| panic!("a view lights up under the pointer alone: {over:?}"));
    let grip = point(cx.debug_bounds("dr-right-panel").expect("the panel").left() + px(1.), view.y);
    cx.simulate_mouse_move(grip, None, Modifiers::default());
    assert!(!lit(&mut cx), "on the panel's edge, straight from the view");
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::default());
    for (step, to) in [point(grip.x - px(5.), view.y), view, grip, view].into_iter().enumerate() {
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
        assert!(!lit(&mut cx), "step {step} of the drag");
        draw(&mut cx, window);
    }
    cx.simulate_mouse_up(view, MouseButton::Left, Modifiers::default());
    assert!(!lit(&mut cx), "after the drag");
    crate::ui::RightPane::Drawing.set_width(1400.);
    for w in [1200., 900.] {
        cx.simulate_resize(size(px(w), px(800.)));
        let (is, most) = (beside(&mut cx, "dr-right-panel", &format!("wide at {w}")), widest_in(w));
        assert!(near(is, most), "in a window {w} wide the widest is {most}, not {is}");
    }
}

/// The dimension palette follows its handle, stays whole on the sheet's view, also when the launcher opened it, and
/// opens beside its dimension again.
#[gpui_kit::test]
fn the_dimension_palette_is_moved_by_its_handle(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_dimension_palette_is_moved_by_its_handle", crate::theme::set_dark) {
        return;
    }
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "palette-handle");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    let open = |cx: &mut TestAppContext, launcher: bool| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.open_dim_palette(id, w, cx);
            e.launcher.opened = launcher;
        })).unwrap();
        draw(cx, window);
    };
    let at = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dr-dim-palette").expect("the palette");
    let drag = |cx: &mut TestAppContext, by: Point<Pixels>| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let from = vcx.debug_bounds("dr-dim-handle").expect("its handle").center();
        vcx.simulate_mouse_move(from, None, Modifiers::default());
        vcx.simulate_mouse_down(from, gpui_kit::MouseButton::Left, Modifiers::default());
        for k in 1..=10 {
            vcx.simulate_mouse_move(from + by * (k as f32 / 10.), Some(gpui_kit::MouseButton::Left), Modifiers::default());
        }
        vcx.simulate_mouse_up(from + by, gpui_kit::MouseButton::Left, Modifiers::default());
        draw(cx, window);
    };
    for launcher in [false, true] {
        open(cx, launcher);
        let placed = at(cx);
        let by = Point::new(px(60.), px(-40.));
        drag(cx, by);
        let moved = at(cx);
        let off = moved.origin - placed.origin - by;
        assert!(off.x.abs() < px(0.51) && off.y.abs() < px(0.51) && moved.size == placed.size, "moved with its handle: {placed:?} to {moved:?}");
        let view = cx.update(|cx| editor.read(cx).bounds);
        for far in [3000., -3000.] {
            drag(cx, Point::new(px(far), px(far)));
            let b = at(cx);
            assert!(b.left() >= view.left() && b.top() >= view.top() && b.right() <= view.right() && b.bottom() <= view.bottom(), "dragged by {far}: {b:?} in {view:?}");
            assert_ne!(b.origin, moved.origin);
        }
        cx.update(|cx| editor.update(cx, |e, cx| e.close_palette(cx)));
        draw(cx, window);
        open(cx, false);
        assert_eq!(at(cx), placed, "opens at its own place");
        cx.update(|cx| editor.update(cx, |e, cx| e.close_palette(cx)));
        draw(cx, window);
    }
}

/// The Sheets panel's Rename box lies over the rows under its own.
#[gpui::test]
fn a_sheets_rename_box_keeps_the_pointer(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_sheets_rename_box_keeps_the_pointer", crate::theme::set_dark) {
        return;
    }
    let (window, editor) = drawing(cx, "rename-over-rows");
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.toggle_sheets_panel(cx);
            e.open_row_rename(crate::drawing_extra::RowRename::Sheet(0), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    noshape_ui_test_support::assert_keeps_the_pointer(&mut gpui_kit::VisualTestContext::from_window(window, cx), "dr-row-rename");
}

/// S pressed in the lower right corner of the sheet: all its tools are on the screen.
#[gpui::test]
fn the_s_toolbar_stays_whole_in_the_corner(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_s_toolbar_stays_whole_in_the_corner", crate::theme::set_dark) {
        return;
    }
    let (window, editor) = drawing(cx, "s-toolbar-corner");
    draw(cx, window);
    let view = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let [width, height] = e.page_px();
            e.cursor = e.to_sheet([width - 20., height - 20.]);
            e.toggle_shortcut_toolbar(cx);
            Bounds { origin: e.bounds.origin, size: gpui_kit::size(gpui_kit::px(width as f32), gpui_kit::px(height as f32)) }
        })
    });
    draw(cx, window);
    noshape_ui_test_support::assert_stands_inside(&mut gpui_kit::VisualTestContext::from_window(window, cx), "dr-shortcut-toolbar", view);
}

/// The wheel over an open dialog leaves the sheet as it stands; over the sheet it zooms.
#[gpui::test]
fn the_wheel_over_a_drawing_dialog_leaves_the_sheet_alone(cx: &mut TestAppContext) {
    use crate::drawing_view::{TableTool, Tool};
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_wheel_over_a_drawing_dialog_leaves_the_sheet_alone", crate::theme::set_dark) {
        return;
    }
    let (window, editor) = drawing(cx, "wheel-over-dialog");
    draw(cx, window);
    let view = cx.update(|cx| editor.read(cx).current_sheet().views.first().map(|v| v.id));
    let wheel = |cx: &mut TestAppContext, position| {
        let delta = gpui_kit::ScrollDelta::Pixels(gpui_kit::point(gpui_kit::px(0.), gpui_kit::px(-60.)));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::ScrollWheelEvent { position, delta, ..Default::default() });
        draw(cx, window);
        cx.update(|cx| editor.read(cx).zoom)
    };
    for (card, kind) in [("dr-hole-table-dlg", TableTool::Hole), ("dr-table-dlg", TableTool::Bom)] {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind, view, origin: None }, cx)));
        draw(cx, window);
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(card).unwrap_or_else(|| panic!("{card} drawn"));
        let before = cx.update(|cx| editor.read(cx).zoom);
        for spot in [gpui_kit::point(at.center().x, at.top() + gpui_kit::px(10.)), at.center()] {
            assert_eq!(wheel(cx, spot), before, "the sheet behind {card}, the wheel at {spot:?}");
        }
        let beside = cx.update(|cx| {
            let e = editor.read(cx);
            let [width, height] = e.page_px();
            e.bounds.origin + gpui_kit::point(gpui_kit::px(width as f32 * 0.7), gpui_kit::px(height as f32 * 0.9))
        });
        assert!(!at.contains(&beside), "{card} {at:?} leaves the sheet free at {beside:?}");
        assert_ne!(wheel(cx, beside), before, "the wheel zooms the sheet beside {card}");
    }
}
