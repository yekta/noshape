//! The workspace with the mouse and keys (live2 manual-4): the Ctrl+Space quick tab switcher (Ctrl held, a hovered
//! thumbnail is selected, a mouse-up on a thumbnail switches to it, a mouse-up off the card closes it without
//! switching); shortcuts with the focus on the top bar.

use crate::doc_model::DocModel;
use crate::workspace::Workspace;
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Modifiers, MouseButton, Point, TestAppContext, VisualTestContext, WindowBounds, WindowOptions, px, size};
use noshape_model::document::TabId;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

pub(crate) fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value
}

/// A window of its own for a dialog (the app's windows carry the dialogs' root; the test workspace's doesn't).
fn dialog_window(cx: &mut TestAppContext) -> AnyWindowHandle {
    struct Blank;
    impl gpui_kit::Render for Blank {
        fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
            gpui_kit::div()
        }
    }
    let bounds = Bounds { origin: Point::default(), size: size(px(900.), px(700.)) };
    cx.update(|cx| gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |_, cx| cx.new(|_| Blank)).unwrap().0)
}

/// The app's hooks, keys and a headless GPU, as main sets them up.
fn app(cx: &mut TestAppContext) -> crate::gpu::Gpu {
    cx.update(gpui_kit::init);
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    static HOOKS: std::sync::Once = std::sync::Once::new();
    HOOKS.call_once(|| {
        crate::register_part_studio_hooks();
        crate::register_assembly_hooks();
        crate::register_variable_hooks();
        crate::register_preferences_hooks();
        crate::register_drawing_hooks();
    });
    let gpu = crate::gpu::Gpu::headless().unwrap();
    cx.update(|cx| cx.set_global(crate::gpu::GpuGlobal(gpu.clone())));
    gpu
}

/// A new document (its Part Studio 1 with a block) and Variable Studios A, B and C in a workspace, opened in that order (C active,
/// B the previous one).
fn workspace(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<Workspace>, [TabId; 4]) {
    workspace_with(cx, name, |_| {})
}

/// The same, with more done to the document before it is opened.
pub(crate) fn workspace_with(cx: &mut TestAppContext, name: &str, more: impl FnOnce(&mut Ctx)) -> (AnyWindowHandle, Entity<Workspace>, [TabId; 4]) {
    let gpu = app(cx);
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-workspace-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tabs.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        // A block in Part Studio 1 (its tab card has a picture to render).
        call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }));
        call(&mut ctx, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }));
        let region = call(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 1" }))["regions"][0]["id"].as_str().unwrap().to_string();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "5 mm" } }));
        for name in ["A", "B", "C"] {
            call(&mut ctx, "tab_create", json!({ "kind": "variablestudio", "name": name }));
        }
        more(&mut ctx);
    }
    let session = crate::session::Session::open(&path).unwrap();
    let doc = cx.new(|_| DocModel::new(session));
    let ids = doc.read_with(cx, |d, _| {
        let tabs = d.session.doc.ordered_tabs();
        let named = |n: &str| tabs.iter().find(|t| t.name == n).map(|t| t.id).unwrap_or_else(|| panic!("no tab {n}"));
        [tabs[0].id, named("A"), named("B"), named("C")]
    });
    let bounds = Bounds { origin: Point::default(), size: size(px(1400.), px(900.)) };
    let mut ws = None;
    let w: AnyWindowHandle = cx
        .update(|cx| {
            cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, |window, cx| {
                let e = cx.new(|cx| Workspace::new(doc, gpu, window, cx));
                ws = Some(e.clone());
                e
            })
        })
        .unwrap()
        .into();
    let ws = ws.unwrap();
    for t in ids {
        cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(t, window, cx))).unwrap();
        draw(cx, w);
    }
    (w, ws, ids)
}

pub(crate) fn draw(cx: &mut TestAppContext, w: AnyWindowHandle) {
    cx.update_window(w, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
    cx.run_until_parked();
}

#[gpui::test]
fn the_tab_switcher_takes_a_hovered_thumbnail_and_closes_on_a_mouse_up_off_it(cx: &mut TestAppContext) {
    let (w, ws, [_, a, b, c]) = workspace(cx, "switcher");
    let ctrl = Modifiers { control: true, ..Default::default() };
    let open = |cx: &mut TestAppContext| {
        ws.update(cx, |ws, cx| ws.switcher_step(cx));
        draw(cx, w);
    };
    open(cx);
    let list = ws.read_with(cx, |ws, _| ws.switcher.clone()).expect("open");
    assert_eq!((list.0[list.1], ws.read_with(cx, |ws, _| ws.active)), (b, Some(c)), "the previous tab selected");
    let far = list.0.iter().position(|t| *t == a).expect("A listed");
    let mut vcx = VisualTestContext::from_window(w, cx);
    let thumb = vcx.debug_bounds(Box::leak(format!("tab-switch-{far}").into_boxed_str())).expect("A's thumbnail").center();
    vcx.simulate_mouse_move(thumb, None, ctrl);
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| ws.switcher.as_ref().map(|s| s.0[s.1])), Some(a), "hovered with Ctrl held: selected");
    // A mouse-up off the card: closed, no switch.
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_down(Point::new(px(700.), px(200.)), MouseButton::Left, ctrl);
    vcx.simulate_mouse_up(Point::new(px(700.), px(200.)), MouseButton::Left, ctrl);
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| (ws.switcher.is_some(), ws.active)), (false, Some(c)), "closed, still on C");
    // A mouse-up on a thumbnail: that tab, at once.
    open(cx);
    let mut vcx = VisualTestContext::from_window(w, cx);
    let thumb = vcx.debug_bounds(Box::leak(format!("tab-switch-{far}").into_boxed_str())).expect("A's thumbnail").center();
    vcx.simulate_mouse_move(thumb, None, ctrl);
    vcx.simulate_mouse_down(thumb, MouseButton::Left, ctrl);
    vcx.simulate_mouse_up(thumb, MouseButton::Left, ctrl);
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| (ws.switcher.is_some(), ws.active)), (false, Some(a)), "switched to A");
}

/// Live2 manual-4: with the focus on a top bar control (Tab past a dialog), a shortcut still works: Shift+E opens
/// Extrude.
#[gpui::test]
fn a_shortcut_works_with_the_focus_on_the_top_bar(cx: &mut TestAppContext) {
    let (w, ws, [studio, ..]) = workspace(cx, "top-bar-keys");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(studio, window, cx))).unwrap();
    let ps = cx.update(|cx| ws.read(cx).active_studio()).expect("the Part Studio");
    let settle = |cx: &mut TestAppContext, done: &dyn Fn(&mut TestAppContext) -> bool| {
        for _ in 0..1500 {
            if done(cx) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            draw(cx, w);
        }
    };
    settle(cx, &|cx| !cx.update(|cx| ps.read(cx).ui_busy()));
    cx.update_window(w, |_, window, cx| {
        let logo = ws.read(cx).logo_focus.clone();
        window.focus(&logo, cx);
    })
    .unwrap();
    draw(cx, w);
    let focused = cx.update_window(w, |_, window, cx| ws.read(cx).logo_focus.is_focused(window)).unwrap();
    assert!(focused, "the logo has the keyboard");
    cx.update_window(w, |_, window, cx| window.dispatch_keystroke(gpui_kit::Keystroke::parse("shift-e").unwrap(), cx)).unwrap();
    let dialog = |cx: &mut TestAppContext| cx.update_window(w, |_, window, cx| ps.read(cx).ui_state(window, cx)["dialog"].clone()).unwrap();
    settle(cx, &|cx| !dialog(cx).is_null());
    let d = dialog(cx);
    assert!(d["title"].as_str().is_some_and(|t| t.starts_with("Extrude")), "Extrude's dialog: {d}");
}

/// qa DOCK-TAB-SWITCH-TRAILING-FRAMES (since 0.4.54): the pointer rests on an inactive Part Studio tab until its hover
/// card shows (which starts the tab's picture), then clicks it. The card goes with the click, but the picture finishing
/// ~0.5 s later redrew the window: frames until ~700 ms after every return to an open tab; and its render, already on
/// the GPU, held the clicked tab's first frame back (~0.6 s on a software GPU). The render now waits `PICTURE_WAIT`
/// and a click on the tab in that time drops it; a card left showing still gets its picture drawn.
#[gpui::test]
fn a_clicked_tabs_card_picture_redraws_nothing(cx: &mut TestAppContext) {
    let (w, ws, [studio, ..]) = workspace(cx, "tab-card");
    // The picture's frame comes back (handed over on this thread).
    let _lock = noshape_ops::doc::gpu_lock();
    let Some(gpu) = noshape_render::gpu_or_skip(crate::gpu::Gpu::headless_rendering()) else { return };
    cx.update(|cx| cx.set_global(crate::gpu::GpuGlobal(gpu.clone())));
    let thumbs = ws.read_with(cx, |ws, _| ws.tab_thumbs.clone());
    let notified = std::rc::Rc::new(std::cell::Cell::new(0));
    let n = notified.clone();
    let _watch = cx.update(|cx| cx.observe(&thumbs, move |_, _| n.set(n.get() + 1)));
    let state = |cx: &mut TestAppContext| thumbs.read_with(cx, |t, _| t.state());
    // What the card asks for when it shows; made on the GPU's own thread.
    let ask = |cx: &mut TestAppContext| {
        thumbs.update(cx, |t, cx| {
            t.forget();
            t.request(studio, cx);
        });
        state(cx).0
    };
    let made = |cx: &mut TestAppContext| {
        let t = std::time::Instant::now();
        while state(cx).0 && t.elapsed() < std::time::Duration::from_secs(60) {
            std::thread::sleep(std::time::Duration::from_millis(10));
            gpu.deliver_frames();
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            draw(cx, w);
        }
        draw(cx, w);
    };
    // A card left showing: its picture goes to the GPU and redraws (asked again until the studio's part is there).
    let t = std::time::Instant::now();
    let mut asked = false;
    while state(cx).2 == 0 && t.elapsed() < std::time::Duration::from_secs(60) {
        asked = ask(cx);
        made(cx);
    }
    let shown = (asked, notified.replace(0) > 0, state(cx).1, state(cx).2);
    // The tab clicked (activated) while its picture is made: no redraw, and its render never goes to the GPU (the
    // clicked tab's own frame waited ~0.6 s behind it on a software GPU, qa's dock).
    let asked = ask(cx);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(studio, window, cx))).unwrap();
    made(cx);
    let clicked = (asked, notified.get() > 0, state(cx).1, state(cx).2);
    assert_eq!((shown, clicked), ((true, true, 1, 1), (true, false, 0, 1)), "((asked, redrawn, kept, GPU renders) for a card left showing, the same for one whose tab was clicked)");
}

/// Live 11-18 (behaviours "Preferences › Units effects"): the Versions and history flyout opened in one document is open
/// on entering another; closed, the next one opens without it.
#[gpui::test]
fn the_versions_flyouts_open_state_carries_over_to_the_next_document(cx: &mut TestAppContext) {
    let (w1, ws1, _) = workspace(cx, "hist-carry-1");
    assert!(!cx.update(|cx| ws1.read(cx).history_open()), "closed at first");
    cx.update_window(w1, |_, window, cx| ws1.update(cx, |ws, cx| ws.toggle_history(window, cx))).unwrap();
    draw(cx, w1);
    let (w2, ws2, _) = workspace(cx, "hist-carry-2");
    assert!(cx.update(|cx| ws2.read(cx).history_open()), "open in the next document");
    cx.update_window(w2, |_, window, cx| ws2.update(cx, |ws, cx| ws.toggle_history(window, cx))).unwrap();
    draw(cx, w2);
    let (_, ws3, _) = workspace(cx, "hist-carry-3");
    assert!(!cx.update(|cx| ws3.read(cx).history_open()), "closed there, closed in the one after");
}

/// Import (live import-export-1118): the files are translated off the UI thread (the document unchanged until then);
/// the Part Studio goes right after the active tab, the view stays, the file is kept in CAD Imports, and the bubble
/// reads "<file> has been imported." with "Open document"; a file that doesn't translate is kept too, its bubble
/// "<file> uploaded but failed to translate." with the same link, red (live rr-import-1118: alert-danger).
#[gpui::test]
fn an_import_translates_off_the_ui_thread_and_bubbles_as_live(cx: &mut TestAppContext) {
    let (w, ws, [_, _, _, c]) = workspace(cx, "import");
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-import-files");
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("block.step");
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": dir.join("src.noshape").to_str().unwrap() }));
        call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }));
        call(&mut ctx, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }));
        let region = call(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 1" }))["regions"][0]["id"].clone();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "5 mm" } }));
        call(&mut ctx, "export_parts", json!({ "format": "STEP", "file": good.to_str().unwrap() }));
    }
    let broken = dir.join("broken.step");
    std::fs::write(&broken, "not a STEP file").unwrap();
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let tabs = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| d.session.doc.ordered_tabs().iter().map(|t| t.name.clone()).collect::<Vec<_>>());
    let before = tabs(cx);
    cx.update(|cx| crate::import_dialog::import(&doc, std::slice::from_ref(&good), Default::default(), Some(c), crate::import_dialog::FileSource::Disk, cx));
    assert_eq!(tabs(cx), before, "nothing added before the file is read");
    cx.run_until_parked();
    draw(cx, w);
    // Live import-undo-1123: the kept file in its own history entry first, the translated tab in a second.
    let newest = doc.read_with(cx, |d, _| d.session.store.history(d.session.branch).unwrap().iter().take(2).map(|m| m.description.clone()).collect::<Vec<_>>());
    assert_eq!(newest, ["Import document", "Insert tab(s) : block.step"]);
    let after = tabs(cx);
    let at = after.iter().position(|n| n == "C").unwrap();
    assert_eq!(after.get(at + 1).map(String::as_str), Some("block"), "the Part Studio right after the active tab: {after:?}");
    assert_eq!(cx.update(|cx| ws.read(cx).active), Some(c), "the view stays");
    let kept = |cx: &mut TestAppContext, name: &str| {
        doc.read_with(cx, |d, _| {
            let folder = d.session.doc.settings.folders.iter().find(|f| f.name == "CAD Imports").map(|f| f.id);
            d.session.doc.tabs.iter().any(|t| t.name == name && folder.is_some() && d.session.doc.parent_of(t.id) == folder)
        })
    };
    assert!(kept(cx, "block.step"), "the file kept in CAD Imports");
    assert!(doc.read_with(cx, |d, _| d.notice_link("block.step has been imported.").is_some_and(|l| l.label == "Open document")));
    // Live import-toast-1122: the green ✓ bubble, gone after 5 s.
    let look = doc.read_with(cx, |d, _| d.notice_link("block.step has been imported.").map(|l| (l.kind, l.stays)));
    assert_eq!(look, Some((Some(crate::os_ui::BubbleKind::Success), std::time::Duration::from_secs(5))));
    // Two files in one pick (live import-into-doc-1123): each translated and added on its own, right after the active
    // tab (the later one nearest it), each with its bubble.
    let plate = dir.join("plate.step");
    std::fs::copy(&good, &plate).unwrap();
    cx.update(|cx| crate::import_dialog::import(&doc, &[good.clone(), plate.clone()], Default::default(), Some(c), crate::import_dialog::FileSource::Disk, cx));
    cx.run_until_parked();
    let newest = doc.read_with(cx, |d, _| d.session.store.history(d.session.branch).unwrap().iter().take(3).map(|m| m.description.clone()).collect::<Vec<_>>());
    assert_eq!(newest, ["Import document", "Import document", "Insert tab(s) : block.step, plate.step"]);
    let after = tabs(cx);
    let at = after.iter().position(|n| n == "C").unwrap();
    assert_eq!(after[at + 1..at + 4], ["plate", "block (1)", "block"], "{after:?}");
    assert!(doc.read_with(cx, |d, _| d.notice_link("plate.step has been imported.").is_some()));
    // Live dx/toast-stack-1125: one toast at a time; plate's waits for block's and takes its place when it ends (its ×).
    assert_eq!(cx.update(|cx| ws.read(cx).waiting_toasts().iter().map(|m| m.to_string()).collect::<Vec<_>>()), ["plate.step has been imported."]);
    assert!(doc.read_with(cx, |d, _| d.notice_link("block.step has been imported.").is_some_and(|l| l.kind == Some(crate::os_ui::BubbleKind::Success))));
    draw(cx, w);
    let mut vcx = VisualTestContext::from_window(w, cx);
    let top = vcx.debug_bounds("toast-top").expect("block's bubble");
    assert_eq!(cx.update(|cx| ws.read(cx).shown_toast().map(str::to_string)).as_deref(), Some("block.step has been imported."));
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_click(Point { x: top.right() - px(11.), y: top.center().y }, Modifiers::default());
    draw(cx, w);
    let mut vcx = VisualTestContext::from_window(w, cx);
    let now = vcx.debug_bounds("toast-top").expect("plate's bubble in its place");
    assert_eq!((now.top(), cx.update(|cx| ws.read(cx).shown_toast().map(str::to_string)).as_deref()), (top.top(), Some("plate.step has been imported.")));
    assert!(cx.update(|cx| ws.read(cx).waiting_toasts().is_empty()));
    cx.update(|cx| crate::import_dialog::import(&doc, std::slice::from_ref(&broken), Default::default(), Some(c), crate::import_dialog::FileSource::Disk, cx));
    cx.run_until_parked();
    assert!(kept(cx, "broken.step"), "a file that didn't translate is kept too");
    assert!(doc.read_with(cx, |d, _| d.notice_link("broken.step uploaded but failed to translate.").is_some_and(|l| l.label == "Open document")));
    // It waits for plate's bubble to end (live dx/toast-stack-1125), then comes up in its place.
    assert_eq!(cx.update(|cx| ws.read(cx).waiting_toasts().iter().map(|m| m.to_string()).collect::<Vec<_>>()), ["broken.step uploaded but failed to translate."]);
    cx.executor().advance_clock(std::time::Duration::from_secs(60));
    cx.run_until_parked();
    draw(cx, w);
    let red = cx.update(|cx| ws.read(cx).toast().is_some_and(|(k, m)| *k == crate::ui::AlertKind::Error && m == "broken.step uploaded but failed to translate."));
    assert!(red, "live's red bubble (rr-import-1118), not the info one");
    let _ = std::fs::remove_dir_all(&dir);
}

/// qa SPEED-FILE-TAB-IMPORT-MENU (live's menu closes at 58 ms): a STEP file tab's Import… opens the dialog at once and
/// writes the import's temporary copy off the UI thread; Import waits for it and adds the Part Studio.
#[gpui::test]
fn a_file_tabs_import_opens_its_dialog_before_the_file_is_written(cx: &mut TestAppContext) {
    let (w, ws, _) = workspace(cx, "file-tab-import");
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-file-tab-import");
    std::fs::create_dir_all(&dir).unwrap();
    let step = dir.join("block.step");
    {
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": dir.join("src.noshape").to_str().unwrap() }));
        call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }));
        call(&mut ctx, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }));
        let region = call(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 1" }))["regions"][0]["id"].clone();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "5 mm" } }));
        call(&mut ctx, "export_parts", json!({ "format": "STEP", "file": step.to_str().unwrap() }));
    }
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let bytes = std::fs::read(&step).unwrap();
    let file = doc.update(cx, |d, _| d.session.doc.add_tab("block.step", noshape_model::TabContent::File(noshape_model::file_tab::FileTab::new("block.step", &bytes, 0))));
    let copy = noshape_ui_test_support::test_dir(&format!("noshape-translate-{file}")).join("block.step");
    let _ = std::fs::remove_file(&copy);
    let d = dialog_window(cx);
    cx.update_window(d, |_, window, cx| ws.update(cx, |ws, cx| ws.translate_file(file, window, cx))).unwrap();
    let open = |cx: &mut TestAppContext| cx.update_window(d, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap();
    assert!(open(cx), "the dialog at once");
    assert!(!copy.exists(), "the copy is written off the UI thread");
    draw(cx, d);
    VisualTestContext::from_window(d, cx).simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx, w);
    assert!(!open(cx), "Import closed the dialog");
    let tabs = doc.read_with(cx, |d, _| d.session.doc.ordered_tabs().iter().map(|t| t.name.clone()).collect::<Vec<_>>());
    assert!(tabs.iter().any(|n| n == "block"), "the Part Studio: {tabs:?}");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(copy.parent().unwrap());
}

/// Live upload-only-1118: a bare assembly file (.sldasm) gets the Import dialog's info box with ☐ Upload only; Import
/// (Enter) does nothing until Upload only is ticked, then keeps the file as it is, as a file tab right after the active
/// tab (not in CAD Imports, nothing translated), the view staying, with "probe.sldasm has been imported." and its link.
#[gpui::test]
fn a_bare_assembly_is_uploaded_only_once_upload_only_is_ticked(cx: &mut TestAppContext) {
    let (w, ws, [_, _, _, c]) = workspace(cx, "upload-only");
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-upload-only");
    std::fs::create_dir_all(&dir).unwrap();
    let probe = dir.join("probe.sldasm");
    std::fs::write(&probe, b"not translated").unwrap();
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let tabs = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| d.session.doc.ordered_tabs().iter().map(|t| t.name.clone()).collect::<Vec<_>>());
    let before = tabs(cx);
    let d = dialog_window(cx);
    let open = |cx: &mut TestAppContext| cx.update_window(d, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap();
    cx.update_window(d, |_, window, cx| crate::import_dialog::open(doc.clone(), vec![probe.clone()], Some(c), window, cx)).unwrap();
    draw(cx, d);
    VisualTestContext::from_window(d, cx).simulate_keystrokes("enter");
    draw(cx, d);
    assert!(open(cx), "Import is disabled until Upload only is ticked");
    assert_eq!(tabs(cx), before);
    let mut vcx = VisualTestContext::from_window(d, cx);
    let upload = vcx.debug_bounds("imp-upload").expect("the Upload only box").center();
    vcx.simulate_click(upload, Modifiers::default());
    draw(cx, d);
    VisualTestContext::from_window(d, cx).simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx, d);
    draw(cx, w);
    assert!(!open(cx), "Enter imports once Upload only is ticked");
    let after = tabs(cx);
    let at = after.iter().position(|n| n == "C").unwrap();
    assert_eq!(after.get(at + 1).map(String::as_str), Some("probe.sldasm"), "the file right after the active tab: {after:?}");
    assert_eq!(after.len(), before.len() + 1, "nothing else: no Part Studio, no CAD Imports copy: {after:?}");
    assert_eq!(cx.update(|cx| ws.read(cx).active), Some(c), "the view stays");
    assert!(doc.read_with(cx, |d, _| d.notice_link("probe.sldasm has been imported.").is_some_and(|l| l.label == "Open document")));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live2 doc-level-1117 / ours-1118: a tab switch takes the old element away at once and shows the new tab's list in
/// the same frame (no loading state between): Part Studio 1's feature list in the first frame after it is activated,
/// gone in the first frame after a Variable Studio is.
#[gpui::test]
fn a_tab_switch_shows_the_new_tab_in_its_first_frame(cx: &mut TestAppContext) {
    let (w, ws, [studio, a, ..]) = workspace(cx, "tab-switch-frame");
    let list = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(w, cx).debug_bounds("feature-list").is_some();
    let one_frame = |cx: &mut TestAppContext, t: TabId| {
        cx.update_window(w, |_, window, cx| {
            ws.update(cx, |ws, cx| ws.activate(t, window, cx));
            window.draw(cx).clear(cx);
        })
        .unwrap();
    };
    one_frame(cx, studio);
    assert!(list(cx), "the Part Studio's feature list in the first frame");
    one_frame(cx, a);
    assert!(!list(cx), "gone in the first frame after the Variable Studio is activated");
    cx.run_until_parked();
}

/// qa session-1118: Create Drawing of a part with No views starts Insert view with the first view's scale fitted to the
/// sheet (live: a 200 mm Tray on A3 at 1:2); it was placed at the sheet's 1:1.
#[gpui::test]
fn create_drawing_with_no_views_fits_the_first_views_scale(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Projection, SheetSize, TitleBlockStyle, templates::DrawingTemplate};
    let (w, ws, [studio, ..]) = workspace(cx, "no-views-scale");
    let part = ws.read_with(cx, |ws, cx| {
        let doc = &ws.doc.read(cx).session.doc;
        let Some(noshape_model::TabContent::PartStudio(ps)) = doc.tab(studio).map(|t| &t.content) else { panic!("the Part Studio") };
        let f = ps.features.iter().find(|f| f.type_id == "extrude").expect("the extrude");
        noshape_model::BodyId { feature: f.id, index: 0 }
    });
    let template = DrawingTemplate::standard("ISO A3", SheetSize::A3, TitleBlockStyle::Iso, false, Projection::FirstAngle);
    let source = noshape_model::drawing::create::DrawingSource { tab: studio, part: Some(part), config: Default::default(), sketch: None, flat: false };
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.create_drawing_tab("Part 1 Drawing 1".into(), (template, None), (Some(source), None), false, window, cx))).unwrap();
    let mut scale = None;
    for _ in 0..600 {
        draw(cx, w);
        scale = ws.read_with(cx, |ws, cx| {
            let tab = ws.doc.read(cx).session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::Drawing(_)))?.id;
            ws.drawing_editor(tab)?.read(cx).insert.scale
        });
        if scale.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
    }
    let want = noshape_model::drawing::create::first_view_scale(SheetSize::A3, [20.0, 5.0]);
    assert_eq!(scale, Some(want), "the first view's scale fitted, not the sheet's 1:1");
}

fn tab_bounds(cx: &mut TestAppContext, w: AnyWindowHandle, t: TabId) -> Bounds<gpui_kit::Pixels> {
    VisualTestContext::from_window(w, cx).debug_bounds(Box::leak(format!("doc-tab-{t}").into_boxed_str())).unwrap_or_else(|| panic!("tab {t} not drawn"))
}

/// A panel opened from the rail stands below the toolbar: neither the rail's buttons nor the toolbar move, so a second
/// click at the same place closes it (qa NEW-LOOK-RAIL-MOVES-UNDER-POINTER).
#[gpui::test]
fn opening_a_left_panel_moves_no_rail_button(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "opening_a_left_panel_moves_no_rail_button", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, ws, [part, variables, ..]) = workspace(cx, "rail-stays");
    let panels = [("rail-history", "history"), ("rail-notes", "notes"), ("rail-where-used", "where used"), ("rail-performance", "performance"), ("rail-release-drafts", "release drafts")];
    let places = |cx: &mut TestAppContext, toolbar: bool| {
        let mut vcx = VisualTestContext::from_window(w, cx);
        let mut found = panels.map(|(id, _)| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"))).to_vec();
        found.extend(toolbar.then(|| vcx.debug_bounds("toolbar-card").expect("the toolbar")));
        found
    };
    for (tab, toolbar) in [(part, true), (variables, false)] {
        cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(tab, window, cx))).unwrap();
        draw(cx, w);
        let before = places(cx, toolbar);
        for (n, (_, name)) in panels.iter().enumerate() {
            for shown in [true, false] {
                VisualTestContext::from_window(w, cx).simulate_click(before[n].center(), Modifiers::default());
                draw(cx, w);
                assert_eq!(ws.read_with(cx, |ws, _| ws.left_panel_open()), shown, "{name}: a click opens it, the next closes it");
                assert_eq!(places(cx, toolbar), before, "{name} open: {shown}");
            }
        }
        for shown in [true, false] {
            cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.toggle_tab_manager(window, cx))).unwrap();
            draw(cx, w);
            assert_eq!(ws.read_with(cx, |ws, _| ws.left_panel_open()), shown, "the Tab manager");
            assert_eq!(places(cx, toolbar), before, "the Tab manager open: {shown}");
        }
    }
}

/// Every item of the document window has one of the five sizes, at rest and under the pointer: the bars, each panel from
/// the rail, the Tab manager and the tab bar's menus (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_the_document_window_stands_on_the_scale(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_the_document_window_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    let (w, ws, [part, _, _, active]) = workspace(cx, "on-scale");
    // The app gives the library's menus our look at its start.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).over_tabs(px(noshape_ui::page_end()));
    ruler.measure(cx, w, "a Variable Studio");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(part, window, cx))).unwrap();
    draw(cx, w);
    ruler.measure(cx, w, "a Part Studio");
    ruler.measure_hovered(cx, w, "a Part Studio, hovered", draw);
    for panel in ["rail-history", "rail-notes", "rail-where-used", "rail-performance"] {
        for shown in [true, false] {
            let at = VisualTestContext::from_window(w, cx).debug_bounds(panel).unwrap_or_else(|| panic!("{panel} not drawn"));
            VisualTestContext::from_window(w, cx).simulate_click(at.center(), Modifiers::default());
            draw(cx, w);
            if shown {
                ruler.measure(cx, w, panel);
                ruler.measure_hovered(cx, w, &format!("{panel}, hovered"), draw);
            }
        }
    }
    let tab = tab_bounds(cx, w, active).center();
    VisualTestContext::from_window(w, cx).simulate_mouse_down(tab, MouseButton::Right, Modifiers::default());
    VisualTestContext::from_window(w, cx).simulate_mouse_up(tab, MouseButton::Right, Modifiers::default());
    draw(cx, w);
    ruler.measure(cx, w, "a tab's menu");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    draw(cx, w);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.toggle_tab_manager(window, cx))).unwrap();
    draw(cx, w);
    ruler.measure(cx, w, "the Tab manager");
    ruler.measure_hovered(cx, w, "the Tab manager, hovered", draw);
    ruler.assert_on_scale();
}

/// Live doc-tab-manager-search s3: "studio 2" typed with the pointer on the Tab manager's Search tabs switch opens
/// nothing; S over the view opens the shortcut toolbar.
#[gpui::test]
fn s_over_the_tab_managers_head_opens_no_tools(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "s_over_the_tab_managers_head_opens_no_tools", crate::theme::set_dark) {
        return;
    }
    let (w, ws, [part, ..]) = workspace(cx, "s-over-tabs");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| {
        ws.activate(part, window, cx);
        ws.toggle_tab_manager(window, cx);
    }))
    .unwrap();
    draw(cx, w);
    let press_s = |cx: &mut TestAppContext, at: Point<gpui_kit::Pixels>| {
        let mut vcx = VisualTestContext::from_window(w, cx);
        vcx.simulate_mouse_move(at, None, Modifiers::default());
        vcx.simulate_keystrokes("s");
        draw(cx, w);
        VisualTestContext::from_window(w, cx).debug_bounds("mini-toolbar").is_some()
    };
    let switch = VisualTestContext::from_window(w, cx).debug_bounds("tm-search").expect("the Search tabs switch").center();
    VisualTestContext::from_window(w, cx).simulate_click(switch, Modifiers::default());
    draw(cx, w);
    assert!(!press_s(cx, switch), "S over the Search tabs switch");
    let view = VisualTestContext::from_window(w, cx).debug_bounds("viewport-area").expect("the view").center();
    assert!(press_s(cx, view), "S over the view");
}

/// In the smallest window a studio's graphics end where the tab bar begins, and a tall dialog fills them to their foot.
#[gpui::test]
fn a_tall_dialog_ends_where_the_tab_bar_begins(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_tall_dialog_ends_where_the_tab_bar_begins", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, [part, ..]) = workspace(cx, "tall-dialog");
    cx.update_window(w, |_, window, cx| {
        ws.update(cx, |ws, cx| {
            ws.activate(part, window, cx);
            let view = ws.active_part_studio().expect("the Part Studio");
            view.update(cx, |v, cx| v.start_feature("hole", window, cx));
        })
    })
    .unwrap();
    let smallest = noshape_ui_test_support::ruler::SMALLEST;
    VisualTestContext::from_window(w, cx).simulate_resize(smallest);
    for _ in 0..3 {
        draw(cx, w);
    }
    let foot = |cx: &mut TestAppContext, id: &'static str| VisualTestContext::from_window(w, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn")).bottom();
    let tabs = smallest.height - px(noshape_ui::page_end());
    assert_eq!((foot(cx, "viewport-area"), foot(cx, "feature-dialog")), (tabs, tabs));
}

/// So has every item of the Import dialog, for a file of each kind and for several.
#[gpui::test]
fn every_box_of_the_import_dialog_stands_on_the_scale(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_the_import_dialog_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    cx.update(gpui_kit::init);
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).over_tabs(px(noshape_ui::page_end()));
    for files in [&["a.step"][..], &["a.stl"], &["a.igs"], &["a.step", "b.stl"]] {
        let w = dialog_window(cx);
        let paths = files.iter().map(std::path::PathBuf::from).collect();
        cx.update_window(w, |_, window, cx| crate::import_dialog::open_for_page(paths, Box::new(|_, _, _, _| {}), window, cx)).unwrap();
        draw(cx, w);
        ruler.measure(cx, w, &files.join(", "));
        ruler.measure_hovered(cx, w, &format!("{}, hovered", files.join(", ")), draw);
    }
    ruler.assert_on_scale();
}

#[gpui::test]
fn every_box_of_move_to_document_stands_on_the_scale(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_move_to_document_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    let (w, ws, [_, a, ..]) = workspace(cx, "move-to-document");
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    draw(cx, w);
    let w = dialog_window(cx);
    cx.update_window(w, |_, window, cx| crate::doc_dialogs::move_to_document(doc, vec![a], window, cx)).unwrap();
    cx.run_until_parked();
    draw(cx, w);
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).over_tabs(px(noshape_ui::page_end()));
    ruler.measure(cx, w, "Move to document");
    ruler.measure_sources(cx, w, "Move to document", draw);
    ruler.assert_on_scale();
}

/// Live2 feel/documents.json `tabBar.dragStartPx` and bm 6562: a tab pressed and moved 5 px is still a click; from
/// 6 px it drags, leaving a gap its own width in the strip and a 100 px ghost under the pointer.
#[gpui::test]
fn a_tab_drags_from_6_px_leaving_a_gap_its_width_and_a_100_px_ghost(cx: &mut TestAppContext) {
    let (w, ws, [_, a, ..]) = workspace(cx, "tab-drag");
    let tab = tab_bounds(cx, w, a);
    let at = tab.center();
    let none = Modifiers::none();
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(at, None, none);
    vcx.simulate_mouse_down(at, MouseButton::Left, none);
    vcx.simulate_mouse_move(at + gpui_kit::point(px(5.), px(0.)), Some(MouseButton::Left), none);
    draw(cx, w);
    assert!(!cx.update(|cx| cx.has_active_drag()), "5 px: still a click");
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(at + gpui_kit::point(px(6.), px(0.)), Some(MouseButton::Left), none);
    draw(cx, w);
    assert!(cx.update(|cx| cx.has_active_drag()), "6 px: a drag");
    assert_eq!(ws.read_with(cx, |ws, _| ws.tab_drag_and_rename().0), Some(a), "the strip shows A's gap");
    let mut vcx = VisualTestContext::from_window(w, cx);
    let (gap, ghost) = (vcx.debug_bounds("tab-gap").expect("the gap"), vcx.debug_bounds("tab-ghost").expect("the ghost"));
    assert!((f32::from(gap.size.width) - f32::from(tab.size.width)).abs() < 0.5, "the gap is the tab's width: {gap:?} {tab:?}");
    assert_eq!(ghost.size.width, px(100.), "a 100 px ghost");
    assert!(ghost.left() <= at.x + px(6.) && at.x + px(6.) <= ghost.right(), "under the pointer: {ghost:?}");
    vcx.simulate_mouse_up(at + gpui_kit::point(px(6.), px(0.)), MouseButton::Left, none);
    draw(cx, w);
}

/// Live document/1227 (behaviours 6586 qa5 tab management): a tab dragged over a folder tab's middle lights the
/// folder (its drop blue under a faded ghost); near the folder's end it reorders instead, nothing lit.
#[gpui::test]
fn a_tab_dragged_over_a_folders_middle_lights_it(cx: &mut TestAppContext) {
    let (w, ws, [_, a, ..]) = workspace(cx, "tab-over-folder");
    let folder = ws.update(cx, |ws, cx| {
        ws.doc.update(cx, |d, cx| {
            let mut id = None;
            d.edit_document("New folder", cx, |doc| id = Some(doc.add_folder("F", None)));
            id.expect("the folder")
        })
    });
    draw(cx, w);
    let f = tab_bounds(cx, w, folder);
    let at = tab_bounds(cx, w, a).center();
    let none = Modifiers::none();
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_mouse_move(at, None, none);
    vcx.simulate_mouse_down(at, MouseButton::Left, none);
    vcx.simulate_mouse_move(at + gpui_kit::point(px(10.), px(0.)), Some(MouseButton::Left), none);
    draw(cx, w);
    assert!(cx.update(|cx| cx.has_active_drag()), "dragging A");
    let into = |cx: &mut TestAppContext| ws.read_with(cx, |ws, _| ws.tab_drop_folder());
    VisualTestContext::from_window(w, cx).simulate_mouse_move(f.center(), Some(MouseButton::Left), none);
    draw(cx, w);
    assert_eq!(into(cx), Some(folder), "over the folder's middle: it lights");
    let end = gpui_kit::point(f.right() - px(3.), f.center().y);
    VisualTestContext::from_window(w, cx).simulate_mouse_move(end, Some(MouseButton::Left), none);
    draw(cx, w);
    assert_eq!(into(cx), None, "near its end: a reorder, the folder not lit");
    VisualTestContext::from_window(w, cx).simulate_mouse_up(end, MouseButton::Left, none);
    draw(cx, w);
}

/// Live2 11-13 and 2279 (b): a double-click on a tab activates it and does nothing more (no rename: Rename is in its
/// menu).
#[gpui::test]
fn a_double_click_on_a_tab_only_activates_it(cx: &mut TestAppContext) {
    let (w, ws, [_, a, ..]) = workspace(cx, "tab-dblclick");
    let at = tab_bounds(cx, w, a).center();
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::none(), click_count: 1, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::none(), click_count: 1 });
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::none(), click_count: 2, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::none(), click_count: 2 });
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| (ws.active, ws.tab_drag_and_rename().1)), (Some(a), None), "A active, not renaming");
}

/// Live fv-1121 (3): Tab › Rename's field; Esc closes it and keeps the name, typed over or not.
#[gpui::test]
fn esc_in_a_tab_rename_keeps_the_name(cx: &mut TestAppContext) {
    let (w, ws, [_, a, ..]) = workspace(cx, "tab-rename-esc");
    let name = |cx: &mut TestAppContext| ws.read_with(cx, |ws, cx| ws.doc.read(cx).session.doc.tab(a).map(|t| t.name.clone()));
    let before = name(cx);
    for typed in ["", "x"] {
        cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.start_tab_rename(a, window, cx))).unwrap();
        draw(cx, w);
        let mut vcx = VisualTestContext::from_window(w, cx);
        if !typed.is_empty() {
            vcx.simulate_input(typed);
        }
        vcx.simulate_keystrokes("escape");
        draw(cx, w);
        assert_eq!(ws.read_with(cx, |ws, _| ws.tab_drag_and_rename().1), None, "{typed:?}: the field closed");
        assert_eq!(name(cx), before, "{typed:?}: the name kept");
    }
}

/// Live tab378-rename-escape s21: Enter on an emptied name keeps the field open, empty, with "Tab name cannot be
/// empty."; the name is kept.
#[gpui::test]
fn enter_on_an_empty_tab_name_keeps_the_field(cx: &mut TestAppContext) {
    let (w, ws, [_, a, ..]) = workspace(cx, "tab-rename-empty");
    let name = |cx: &mut TestAppContext| ws.read_with(cx, |ws, cx| ws.doc.read(cx).session.doc.tab(a).map(|t| t.name.clone()));
    let before = name(cx);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.start_tab_rename(a, window, cx))).unwrap();
    draw(cx, w);
    let mut vcx = VisualTestContext::from_window(w, cx);
    vcx.simulate_keystrokes("backspace enter");
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| ws.tab_drag_and_rename().1), Some(a), "still renaming");
    assert_eq!(ws.read_with(cx, |ws, _| ws.toast().map(|t| t.1.clone())), Some("Tab name cannot be empty.".into()));
    assert_eq!(name(cx), before, "the name kept");
}

/// Live ws-1118 r0: ☰ › Restore deleted workspaces… lists a deleted workspace under Name | Deleted by | Deleted at, the
/// time it was deleted kept.
#[gpui::test]
fn restore_deleted_workspaces_lists_who_and_when(cx: &mut TestAppContext) {
    let (_, ws, _) = workspace(cx, "restore-ws");
    let w = dialog_window(cx);
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    let deleted = doc.update(cx, |d, _| {
        let store = &mut d.session.store;
        let main = store.list_branches().unwrap()[0].clone();
        let b = store.create_branch(main.head, "B2").unwrap();
        store.delete_branch(b).unwrap();
        store.branch(b).unwrap()
    });
    assert!(deleted.deleted_at.is_some());
    cx.update_window(w, |_, window, cx| crate::doc_dialogs::restore_deleted_workspaces(doc.clone(), window, cx)).unwrap();
    draw(cx, w);
    assert!(VisualTestContext::from_window(w, cx).debug_bounds("restore-ws-head").is_some(), "the table's header");
}

/// Live rq 2403: Ctrl+click or Shift+click on a tab opens it in a new window; this window keeps its tab.
#[gpui::test]
fn ctrl_or_shift_click_on_a_tab_opens_it_in_a_new_window(cx: &mut TestAppContext) {
    let (w, ws, [_, a, _, c]) = workspace(cx, "tab-new-window");
    let at = tab_bounds(cx, w, a).center();
    for (n, m) in [(2, Modifiers::secondary_key()), (3, Modifiers::shift())] {
        let mut vcx = VisualTestContext::from_window(w, cx);
        vcx.simulate_click(at, m);
        draw(cx, w);
        assert_eq!(cx.update(|cx| cx.windows().len()), n, "{m:?}: a new window");
        assert_eq!(ws.read_with(cx, |ws, _| ws.active), Some(c), "{m:?}: this window stays on C");
    }
}

/// A new sketch open in its tab, another tab in front: it stays open there, and the document's window closed
/// keeps it (live2 hm0102-ps-leaveopen).
#[gpui::test]
fn closing_a_document_keeps_the_sketch_open_in_a_tab_behind(cx: &mut TestAppContext) {
    let (w, ws, [studio, a, ..]) = workspace(cx, "close-sketch");
    let activate = |cx: &mut TestAppContext, t: TabId| {
        cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(t, window, cx))).unwrap();
        draw(cx, w);
    };
    activate(cx, studio);
    let ps = cx.update(|cx| ws.read(cx).active_studio()).expect("the Part Studio");
    let begun = std::time::Instant::now();
    while !ps.read_with(cx, |v, _| v.dialog_open()) {
        assert!(begun.elapsed().as_secs() < 300, "no sketch");
        cx.update_window(w, |_, window, cx| {
            ps.update(cx, |v, cx| {
                v.selection = vec![noshape_model::reference::Reference::Plane(noshape_model::reference::DatumPlane::Top)];
                v.start_feature("sketch", window, cx);
            })
        })
        .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
        draw(cx, w);
    }
    draw(cx, w);
    activate(cx, a);
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    let sketches = |d: &DocModel| match &d.session.doc.tab(studio).unwrap().content {
        noshape_model::TabContent::PartStudio(ps) => ps.features.iter().filter(|f| f.type_id == "sketch").map(|f| f.name.clone()).collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    assert!(ps.read_with(cx, |v, _| v.dialog_open()), "another tab leaves it open");
    assert_eq!(doc.read_with(cx, |d, _| sketches(d)), ["Sketch 1"], "and not accepted");
    drop((ps, ws));
    cx.update_window(w, |_, window, _| window.remove_window()).unwrap();
    cx.run_until_parked();
    assert_eq!(doc.read_with(cx, |d, _| sketches(d)), ["Sketch 1", "Sketch 2"]);
}

/// Import… of files that aren't CAD reads them off the UI thread: nothing changes in the pick's own frame, then each
/// becomes a file tab right after the active one with the last one's toast (live doc-plus-import-png); a file that
/// can't be read says so instead of being dropped silently.
#[gpui::test]
fn imported_plain_files_are_read_in_the_background_and_a_missing_one_says_so(cx: &mut TestAppContext) {
    let (w, ws, [_, _, _, c]) = workspace(cx, "import-plain");
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-import-plain");
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("photo.png");
    std::fs::write(&png, b"\x89PNG\r\n\x1a\n").unwrap();
    let missing = dir.join("gone.pdf");
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let tabs = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| d.session.doc.ordered_tabs().iter().map(|t| t.name.clone()).collect::<Vec<_>>());
    let before = tabs(cx);
    let errors = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = errors.clone();
    let _sub = cx.update(|cx| cx.subscribe(&doc, move |_, e: &crate::doc_model::DocEvent, _| {
        if let crate::doc_model::DocEvent::Error(m) = e {
            seen.borrow_mut().push(m.clone());
        }
    }));
    cx.update(|cx| crate::workspace::import_picked(doc.clone(), Some(c), w, vec![missing.clone(), png.clone()], cx));
    assert_eq!(tabs(cx), before, "the files are read off the UI thread");
    cx.run_until_parked();
    let after = tabs(cx);
    let at = after.iter().position(|n| n == "C").unwrap();
    assert_eq!(after.get(at + 1).map(String::as_str), Some("photo.png"), "{after:?}");
    assert_eq!(after.len(), before.len() + 1, "{after:?}");
    let toast = doc.read_with(cx, |d, _| d.notice_link("photo.png has been imported.").map(|l| (l.label.to_string(), l.kind, l.stays)));
    assert_eq!(toast, Some(("Open document".to_string(), Some(crate::os_ui::BubbleKind::Success), std::time::Duration::from_secs(5))));
    let errors = errors.borrow();
    assert!(errors.len() == 1 && errors[0].starts_with("Import failed: gone.pdf could not be read"), "{errors:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file's table and picture keep the room of every other screen to the sheet's edges; Classic has them in the corner, as live.
#[gpui::test]
fn a_file_keeps_its_room_on_the_sheet(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_file_keeps_its_room_on_the_sheet", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, ws, [_, _, _, c]) = workspace(cx, "file-room");
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-file-room");
    std::fs::create_dir_all(&dir).unwrap();
    let (table, picture) = (dir.join("sizes.csv"), dir.join("dot.png"));
    std::fs::write(&table, "name,width\nplate,40\n").unwrap();
    std::fs::write(&picture, b"\x89PNG\x0d\x0a\x1a\x0a\x00\x00\x00\x0dIHDR\x00\x00\x00\x02\x00\x00\x00\x02\x08\x02\x00\x00\x00\xfd\xd4\x9as\x00\x00\x00\x19IDATx\x01\x01\x0e\x00\xf1\xff\x00 `\xc0 `\xc0\x00 `\xc0 `\xc0 \x8e\x05\x01\x9b\xca\x1b\xf3\x00\x00\x00\x00IEND\xaeB`\x82").unwrap();
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    cx.update(|cx| crate::workspace::import_picked(doc.clone(), Some(c), w, vec![table, picture], cx));
    cx.run_until_parked();
    for (tab, sheet, held) in [("sizes.csv", "file-table", "file-grid"), ("dot.png", "file-image", "file-picture")] {
        cx.update_window(w, |_, window, cx| assert!(ws.update(cx, |ws, cx| ws.activate_named(tab, window, cx)), "{tab}")).unwrap();
        for _ in 0..3 {
            draw(cx, w);
        }
        let mut shown = VisualTestContext::from_window(w, cx);
        let (sheet, held) = (shown.debug_bounds(sheet).expect(sheet), shown.debug_bounds(held).expect(held));
        let room = noshape_ui::file_side(0.);
        assert_eq!([held.left() - sheet.left(), held.top() - sheet.top()], [room, room], "{tab}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// In the new look a table's texts keep the inset of every table's cell, and a JSON file's line numbers have the colour
/// of the code editor's.
#[gpui::test]
fn a_files_texts_keep_the_inset_and_its_line_numbers_their_colour(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_files_texts_keep_the_inset_and_its_line_numbers_their_colour", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (w, ws, [_, _, _, c]) = workspace(cx, "file-texts");
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-file-texts");
    std::fs::create_dir_all(&dir).unwrap();
    let (table, json) = (dir.join("sizes.csv"), dir.join("sizes.json"));
    std::fs::write(&table, "name,width\nplate,40\n").unwrap();
    std::fs::write(&json, "{\n  \"width\": 40\n}\n").unwrap();
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    cx.update(|cx| crate::workspace::import_picked(doc.clone(), Some(c), w, vec![table, json], cx));
    cx.run_until_parked();
    let inks = |tab: &str, cx: &mut TestAppContext| {
        cx.update_window(w, |_, window, cx| assert!(ws.update(cx, |ws, cx| ws.activate_named(tab, window, cx)), "{tab}")).unwrap();
        for _ in 0..3 {
            draw(cx, w);
        }
        cx.update_window(w, |_, window, _| window.painted_inks()).unwrap()
    };
    let shown = inks("sizes.csv", cx);
    let grid = VisualTestContext::from_window(w, cx).debug_bounds("file-grid").expect("the table");
    let at = |text: &str| shown.iter().find(|(t, b, _)| t == text && grid.contains(&b.center())).unwrap_or_else(|| panic!("{text:?} not drawn")).1;
    let (name, value) = (at("plate"), at("40"));
    // The numbers' column is 24 px wide at least, here one digit's 7.5 px and the room beside it.
    let inset = noshape_ui::text_inset();
    let column = px(7.5) + inset * 2. + px(2.);
    assert!((name.left() - grid.left() - px(1.) - column.max(px(24.)) - inset).abs() < px(1.), "plate at {name:?} in {grid:?}");
    assert!(value.left() - name.right() >= inset * 2., "40 at {value:?} beside plate at {name:?}");
    let shown = inks("sizes.json", cx);
    let number = |line: &str| shown.iter().find(|(t, ..)| t == line).unwrap_or_else(|| panic!("line {line}'s number")).clone();
    assert_eq!(number("3").2, noshape_ui::line_number(noshape_ui::role::text_primary()));
    let sheet = VisualTestContext::from_window(w, cx).debug_bounds("file-json").expect("the file");
    assert!(number("1").1.top() - sheet.top() >= noshape_ui::file_side(0.), "the first line keeps its room to the sheet's top: {:?} in {sheet:?}", number("1").1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A Feature Studio's code sheet keeps its round corners: nothing the editor paints lies over them.
#[gpui::test]
fn the_code_sheet_keeps_its_round_corners(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_code_sheet_keeps_its_round_corners", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, ws, _) = workspace_with(cx, "code-corners", |ctx| {
        call(ctx, "tab_create", json!({ "kind": "featurestudio", "name": "Code" }));
    });
    cx.update(crate::apply_kit_theme);
    cx.update_window(w, |_, window, cx| assert!(ws.update(cx, |ws, cx| ws.activate_named("Code", window, cx)))).unwrap();
    for _ in 0..3 {
        draw(cx, w);
    }
    if !noshape_ui::floating() {
        return;
    }
    let (scale, quads) = cx.update_window(w, |_, window, _| (window.scale_factor(), window.painted_quads())).unwrap();
    let code = VisualTestContext::from_window(w, cx).debug_bounds("fs-code").expect("the code").center();
    let holds = |b: &Bounds<gpui_kit::ScaledPixels>, at: Point<gpui_kit::Pixels>| b.contains(&at.scale(scale));
    let radius = noshape_ui::t().radius.panel * scale;
    let card = quads.iter().filter(|q| holds(&q.bounds, code) && !q.background.is_transparent() && (q.corner_radii.top_left.0 - radius).abs() < 0.5).max_by_key(|q| q.order).expect("the code's sheet");
    let (side, end) = (card.bounds.origin, card.bounds.bottom_right());
    let inside = gpui_kit::ScaledPixels(scale);
    for (name, x, y) in [("top left", side.x + inside, side.y + inside), ("top right", end.x - inside, side.y + inside), ("bottom left", side.x + inside, end.y - inside), ("bottom right", end.x - inside, end.y - inside)] {
        let at = Point { x, y };
        let over = quads.iter().find(|q| q.order > card.order && !q.background.is_transparent() && q.bounds.contains(&at) && q.content_mask.bounds.contains(&at) && q.corner_radii.top_left.0 < radius - 0.5);
        assert!(over.is_none(), "{name}: {:?} over the corner of {:?}", over.map(|q| q.bounds), card.bounds);
    }
}

/// qa (flow 91, ui_script.rs "not in a Part Studio…"): a document in a window of its own, as the documents page
/// opens one (an app window whose content becomes the document's workspace), takes a page scenario's graphics targets:
/// its Part Studio's origin.
#[gpui::test]
fn a_page_step_finds_the_graphics_of_a_document_the_page_opened(cx: &mut TestAppContext) {
    let gpu = app(cx);
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-page-open");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("page-open.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    call(&mut Ctx::new(), "document_create", json!({ "path": path.to_str().unwrap() }));
    let doc = cx.new(|_| DocModel::new(crate::session::Session::open(&path).unwrap()));
    let bounds = Bounds { origin: Point::default(), size: size(px(1400.), px(900.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    let w = cx.update(|cx| crate::os_menu::open_window(options, cx, |window, cx| cx.new(|cx| Workspace::new(doc, gpu, window, cx)))).unwrap().0;
    let mut acx = cx.to_async();
    let ws = crate::ui_script::doc_workspace(w, &mut acx).expect("the window's document");
    let tab = cx.update(|cx| ws.read(cx).doc.read(cx).session.doc.ordered_tabs()[0].id);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(tab, window, cx))).unwrap();
    for _ in 0..12000 {
        draw(cx, w);
        if cx.update(|cx| ws.read(cx).active_part_studio().is_some_and(|ps| !ps.read(cx).ui_busy())) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let at = crate::ui_script::page_locate(&json!({ "origin": true }), w, &mut acx);
    assert!(at.as_ref().is_ok_and(|p| p.x > px(0.) && p.y > px(0.) && p.x < bounds.size.width && p.y < bounds.size.height), "the origin in the window: {at:?}");
    cx.update_window(w, |_, window, _| window.remove_window()).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live maker-io-1125 (qa MAKER-IMPORT-UPDATE-NEW-TAB): CAD Imports › ‹file› › Update… with a new version of the file
/// updates the Part Studio imported from it in place (2 parts → 3, the same tab), no "maker-set (1)" tab.
#[gpui::test]
fn a_file_update_reimports_into_the_same_part_studio(cx: &mut TestAppContext) {
    let (w, ws, [_, _, _, c]) = workspace(cx, "file-update");
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-file-update");
    let step = |version: &str, parts: &[[f64; 4]]| {
        let d = dir.join(version);
        std::fs::create_dir_all(&d).unwrap();
        let file = d.join("maker-set.step");
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": d.join("src.noshape").to_str().unwrap() }));
        for (i, [x0, y0, x1, y1]) in parts.iter().enumerate() {
            let sketch = format!("Sketch {}", i + 1);
            call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }));
            call(&mut ctx, "sketch_draw", json!({ "sketch": sketch, "tool": "corner_rectangle", "points": [[x0, y0], [x1, y1]] }));
            let region = call(&mut ctx, "sketch_get", json!({ "sketch": sketch }))["regions"][0]["id"].clone();
            call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "5 mm", "operationType": "NEW" } }));
        }
        call(&mut ctx, "export_parts", json!({ "format": "STEP", "file": file.to_str().unwrap() }));
        file
    };
    let v1 = step("v1", &[[0.0, 0.0, 40.0, 30.0], [60.0, 0.0, 80.0, 20.0]]);
    let v2 = step("v2", &[[0.0, 0.0, 40.0, 30.0], [60.0, 0.0, 80.0, 20.0], [-40.0, 0.0, -20.0, 20.0]]);
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    cx.update(|cx| crate::import_dialog::import(&doc, std::slice::from_ref(&v1), Default::default(), Some(c), crate::import_dialog::FileSource::Disk, cx));
    cx.run_until_parked();
    draw(cx, w);
    let tabs = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| d.session.doc.ordered_tabs().iter().map(|t| (t.name.clone(), t.id)).collect::<Vec<_>>());
    let before = tabs(cx);
    let id_of = |tabs: &[(String, TabId)], n: &str| tabs.iter().find(|t| t.0 == n).map(|t| t.1);
    let (studio, file) = (id_of(&before, "maker-set").expect("the imported Part Studio"), id_of(&before, "maker-set.step").expect("the file in CAD Imports"));
    let parts = |cx: &mut TestAppContext| {
        let path = doc.read_with(cx, |d, _| d.session.path.clone());
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_open", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "query_parts", json!({ "tab": "maker-set" }))["parts"].as_array().map_or(0, Vec::len)
    };
    assert_eq!(parts(cx), 2);
    cx.update(|cx| noshape_app_core::file_tab_view::update_with(&doc, file, v2.clone(), cx));
    cx.run_until_parked();
    draw(cx, w);
    let after = tabs(cx);
    assert_eq!(after.len(), before.len(), "no new tab: {after:?}");
    assert_eq!(id_of(&after, "maker-set"), Some(studio), "the same Part Studio");
    assert_eq!(parts(cx), 3, "its parts follow the new file");
    let _ = std::fs::remove_dir_all(dir);
}

/// Live ui-parity ver-protection-enable: Enable workspace protection ticked and applied (its bubble shows), then the
/// dialog again: a click on the box unticks it, with the bubble still up, and Apply clears the protection.
#[gpui::test]
fn workspace_protection_is_ticked_then_unticked_under_its_bubble(cx: &mut TestAppContext) {
    let gpu = app(cx);
    let dir = noshape_ui_test_support::test_dir("noshape-ws-protect");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("protect.noshape");
    call(&mut Ctx::new(), "document_create", json!({ "path": path.to_str().unwrap() }));
    let doc = cx.new(|_| DocModel::new(crate::session::Session::open(&path).unwrap()));
    let bounds = Bounds { origin: Point::default(), size: size(px(1400.), px(900.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    let w = cx.update(|cx| crate::os_menu::open_window(options, cx, |window, cx| cx.new(|cx| Workspace::new(doc.clone(), gpu, window, cx)))).unwrap().0;
    let branch = doc.read_with(cx, |d, _| d.session.branch);
    let protected = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| d.session.branch_protected(branch));
    for want in [true, false] {
        cx.update_window(w, |_, window, cx| crate::workspace_protection::open_dialog(doc.clone(), branch, window, cx)).unwrap();
        draw(cx, w);
        let mut vcx = gpui_kit::VisualTestContext::from_window(w, cx);
        let b = vcx.debug_bounds("ws-protect-box").expect("the checkbox");
        vcx.simulate_click(b.center(), Modifiers::default());
        draw(cx, w);
        gpui_kit::VisualTestContext::from_window(w, cx).simulate_keystrokes("enter");
        draw(cx, w);
        assert_eq!(protected(cx), want, "ticked {want}: applied");
    }
    cx.update_window(w, |_, window, _| window.remove_window()).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live tab46-delete-active-reorder s7: Delete on the open tab opens the tab to its left (Part Studio 2 -> Assembly 1);
/// the first tab has none, so the one to its right.
#[gpui::test]
fn deleting_the_open_tab_opens_the_one_to_its_left(cx: &mut TestAppContext) {
    let (w, ws, [ps, a, b, _]) = workspace(cx, "delete-open-tab");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(b, window, cx))).unwrap();
    draw(cx, w);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.delete_tab(b, window, cx))).unwrap();
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| ws.active), Some(a), "B's left neighbour");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(ps, window, cx))).unwrap();
    draw(cx, w);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.delete_tab(ps, window, cx))).unwrap();
    draw(cx, w);
    let (active, order) = ws.read_with(cx, |ws, cx| {
        let d = &ws.doc.read(cx).session.doc;
        (ws.active, d.ordered_tabs().iter().map(|t| t.id).collect::<Vec<_>>())
    });
    assert_eq!(active, order.first().copied(), "the first tab's right neighbour");
}

/// Live vi145-tab-delete s21: the "Delete tabs" warning of a used Variable Studio stays open through a click on a
/// document tab outside it, and the tab is not deleted.
#[gpui::test]
fn a_tab_delete_warning_stays_through_a_click_outside(cx: &mut TestAppContext) {
    let (w, ws, _) = workspace(cx, "delete-tab-warning");
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    let mut vs = None;
    doc.update(cx, |d, cx| {
        d.edit_document("Insert tab", cx, |doc| {
            let studio = noshape_model::variables::VariableStudio { insert_into_all: true, ..Default::default() };
            vs = Some(doc.add_tab("Variable Studio 1", noshape_model::TabContent::VariableStudio(studio)));
        })
    });
    let vs = vs.expect("the studio");
    draw(cx, w);
    let d = dialog_window(cx);
    cx.update_window(d, |_, window, cx| ws.update(cx, |ws, cx| ws.delete_tab(vs, window, cx))).unwrap();
    draw(cx, d);
    let open = |cx: &mut TestAppContext| cx.update_window(d, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap();
    assert!(open(cx), "the warning");
    VisualTestContext::from_window(d, cx).simulate_click(Point { x: px(20.), y: px(400.) }, Modifiers::default());
    draw(cx, d);
    let kept = doc.read_with(cx, |d, _| d.session.doc.tab(vs).is_some());
    assert_eq!((open(cx), kept), (true, true), "(the warning, the studio) after a click outside");
}

/// Live hm0101-dialog-beside: a press beside or below an open dialog leaves it open with what was typed, also while it
/// still slides in; the field loses the cursor.
#[gpui::test]
fn a_press_beside_a_dialog_keeps_it_and_what_was_typed(cx: &mut TestAppContext) {
    let (w, ws, _) = workspace(cx, "press-beside-dialog");
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    draw(cx, w);
    let d = dialog_window(cx);
    cx.update_window(d, |_, window, cx| noshape_history_ui::history_panel::open_create_version(doc.clone(), window, cx)).unwrap();
    draw(cx, d);
    let open = |cx: &mut TestAppContext| cx.update_window(d, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap();
    let press = |cx: &mut TestAppContext, x: f32, y: f32| {
        let at = Point { x: px(x), y: px(y) };
        let dialog = VisualTestContext::from_window(d, cx).debug_bounds("dialog-0").expect("the dialog");
        assert!(!dialog.contains(&at), "{at:?} is on the dialog: {dialog:?}");
        VisualTestContext::from_window(d, cx).simulate_click(at, Modifiers::default());
        draw(cx, d);
        assert!(open(cx), "a press at {x}, {y} closed the dialog");
    };
    VisualTestContext::from_window(d, cx).simulate_input("Kept");
    press(cx, 450., 690.);
    VisualTestContext::from_window(d, cx).simulate_input("lost");
    cx.executor().advance_clock(std::time::Duration::from_secs(1));
    draw(cx, d);
    press(cx, 2., 690.);
    press(cx, 450., 690.);
    let ok = VisualTestContext::from_window(d, cx).debug_bounds("modal-ok").expect("Create").center();
    VisualTestContext::from_window(d, cx).simulate_click(ok, Modifiers::default());
    draw(cx, d);
    let versions = doc.read_with(cx, |d, _| d.session.store.graph().unwrap().versions.into_iter().map(|v| v.name).collect::<Vec<_>>());
    assert_eq!((open(cx), versions.last().map(String::as_str)), (false, Some("Kept")), "{versions:?}");
}

/// Live vi145-vs-insert-twice s11: Undo is off while a Variable Studio's Insert Variable Studio dialog is open, and
/// back once it closes.
#[gpui::test]
fn undo_is_held_while_insert_variable_studio_is_open(cx: &mut TestAppContext) {
    let (w, ws, _) = workspace(cx, "vs-insert-undo");
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    let mut vs = None;
    doc.update(cx, |d, cx| d.edit_document("Insert tab", cx, |doc| vs = Some(doc.add_tab("Variable Studio 1", noshape_model::TabContent::VariableStudio(Default::default())))));
    let vs = vs.expect("the studio");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(vs, window, cx))).unwrap();
    draw(cx, w);
    let undo = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| !d.undo_held);
    assert!(undo(cx), "Undo before the dialog");
    let d = dialog_window(cx);
    cx.update_window(d, |_, window, cx| noshape_variable_studio_ui::variable_insert::open(doc.clone(), noshape_variable_studio_ui::variable_insert::InsertTarget::Studio(vs), window, cx)).unwrap();
    draw(cx, d);
    assert!(!undo(cx), "Undo with the dialog open");
    VisualTestContext::from_window(d, cx).simulate_keystrokes("escape");
    draw(cx, d);
    let open = cx.update_window(d, |_, window, cx| gpui_kit::component::WindowExt::has_active_dialog(window, cx)).unwrap();
    assert_eq!((open, undo(cx)), (false, true), "(the dialog, Undo) after Esc");
}

/// Live vi214-move-down s7 (vi145-vs-insert-twice s5 too): a studio picked in the open Insert Variable Studio dialog makes
/// Undo available again.
#[gpui::test]
fn a_pick_in_insert_variable_studio_gives_undo_back(cx: &mut TestAppContext) {
    use noshape_variable_studio_ui::variable_insert::{self as vi, InsertTarget};
    let (w, ws, _) = workspace(cx, "vs-insert-pick-undo");
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    let mut tabs = Vec::new();
    doc.update(cx, |d, cx| d.edit_document("Insert tab", cx, |doc| tabs = ["Variable Studio 1", "Variable Studio 2"].map(|n| doc.add_tab(n, noshape_model::TabContent::VariableStudio(Default::default()))).to_vec()));
    let (vs1, vs2) = (tabs[0], tabs[1]);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(vs2, window, cx))).unwrap();
    draw(cx, w);
    let undo = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| !d.undo_held);
    let d = dialog_window(cx);
    cx.update_window(d, |_, window, cx| vi::open(doc.clone(), InsertTarget::Studio(vs2), window, cx)).unwrap();
    draw(cx, d);
    assert!(!undo(cx), "Undo with the dialog open, nothing picked");
    let r = noshape_model::variables::StudioRef { studio: vs1, variables: None, external: None, config: Default::default() };
    cx.update(|cx| vi::set_ref(&doc, InsertTarget::Studio(vs2), vs1, Some(r), cx));
    draw(cx, d);
    assert!(undo(cx), "Undo once Variable Studio 1 is picked");
    // Live vi214-move-down s8: the previewed table is untitled in the host's panel until ✓.
    let panel = cx.update_window(d, |_, window, cx| cx.new(|cx| noshape_variable_studio_ui::variable_studio::VariableStudioView::new_in_panel(doc.clone(), vs1, vs2, window, cx))).unwrap();
    assert_eq!(panel.read_with(cx, |p, cx| p.ui_table(cx)["title"].clone()), serde_json::json!(""), "the previewed table's title");
}

/// Live ver46-branch-tab-merge s24: switching to Main while a tab only the branch has is open opens Main's first tab
/// and says so, a notice that stays until its × (still up 6.5 s later).
#[gpui::test]
fn a_workspace_without_the_open_tab_says_so_until_closed(cx: &mut TestAppContext) {
    let (w, ws, _) = workspace(cx, "branch-tab-missing");
    let doc = ws.read_with(cx, |ws, _| ws.doc.clone());
    let main = doc.read_with(cx, |d, _| d.session.branch);
    doc.update(cx, |d, cx| {
        let head = d.session.head().unwrap();
        d.session.branch_from(head, "B1").unwrap();
        d.reloaded(cx);
    });
    draw(cx, w);
    let mut plate = None;
    doc.update(cx, |d, cx| d.edit_document("Insert tab", cx, |doc| plate = Some(doc.add_tab("Plate", noshape_model::TabContent::VariableStudio(Default::default())))));
    let plate = plate.unwrap();
    draw(cx, w);
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(plate, window, cx))).unwrap();
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| ws.shown_toast().map(str::to_string)), None, "no notice in B1");
    doc.update(cx, |d, cx| {
        d.session.switch_branch(main).unwrap();
        d.reloaded(cx);
    });
    draw(cx, w);
    let notice = Some("Can't open tab. The tab does not exist in this document workspace.".to_string());
    assert_eq!(ws.read_with(cx, |ws, _| ws.shown_toast().map(str::to_string)), notice);
    cx.executor().advance_clock(std::time::Duration::from_secs(7));
    draw(cx, w);
    assert_eq!(ws.read_with(cx, |ws, _| ws.shown_toast().map(str::to_string)), notice, "still up");
}

/// Where used… of another document's assembly (live hm1228-asm-linkedsub-used): the panel in this window, with the
/// assembly's name and this document's tabs that use it at any version; no other tab opens. Another tab brings its own.
#[gpui::test]
fn where_used_of_a_linked_assembly_lists_its_tabs_here(cx: &mut TestAppContext) {
    let dir = noshape_ui_test_support::test_dir("noshape-workspace-where-used-lib");
    let lib = dir.join("frame.noshape");
    a_document(&lib);
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": lib.to_str().unwrap() }));
    call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }));
    call(&mut ctx, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }));
    let region = call(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 1" }))["regions"][0]["id"].clone();
    call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "5 mm" } }));
    call(&mut ctx, "tab_create", json!({ "kind": "assembly", "name": "Frame" }));
    call(&mut ctx, "assembly_insert", json!({ "tab": "Frame", "source": "Part Studio 1", "part": "Part 1" }));
    for version in ["V1", "V2"] {
        call(&mut ctx, "history_create_version", json!({ "name": version }));
    }
    drop(ctx);
    let (w, ws, [ps, ..]) = workspace_with(cx, "where-used", |ctx| {
        for (tab, version) in [("Top", "V1"), ("Side", "V2"), ("Empty", "")] {
            call(ctx, "tab_create", json!({ "kind": "assembly", "name": tab }));
            if !version.is_empty() {
                call(ctx, "assembly_insert", json!({ "tab": tab, "source": "Frame", "document": lib.to_str().unwrap(), "version": version }));
            }
        }
    });
    let named = |cx: &mut TestAppContext, n: &str| ws.read_with(cx, |ws, cx| ws.doc.read(cx).session.doc.tabs.iter().find(|t| t.name == n).unwrap().id);
    let top = named(cx, "Top");
    let side = named(cx, "Side");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(top, window, cx))).unwrap();
    draw(cx, w);
    let view = ws.read_with(cx, |ws, _| ws.active_assembly()).expect("Top is open");
    let of = ws.read_with(cx, |ws, cx| {
        let noshape_model::TabContent::Assembly(a) = &ws.doc.read(cx).session.doc.tab(top).unwrap().content else { panic!("Top is an assembly") };
        crate::derived::ExternalRef::parse(a.instances[0].source.external_key().unwrap()).unwrap()
    });
    view.update(cx, |_, cx| cx.emit(crate::assembly_view::AssemblyViewEvent::WhereUsedLinked(of, "Frame".into())));
    cx.run_until_parked();
    draw(cx, w);
    let shown = |cx: &mut TestAppContext| ws.read_with(cx, |ws, cx| ws.where_used().expect("the panel is open").read(cx).users(cx));
    assert_eq!(shown(cx), ("Frame".to_string(), vec![top, side]));
    assert_eq!(ws.read_with(cx, |ws, _| (ws.active, ws.shown_toast().map(str::to_string))), (Some(top), None));
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(ps, window, cx))).unwrap();
    draw(cx, w);
    assert_eq!(shown(cx), ("Part Studio 1".to_string(), vec![]));
}

/// A document window whose Part Studio uses V1 of another document, which has a V2.
fn with_a_newer_reference(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<Workspace>, TabId) {
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-workspace-{name}-lib"));
    std::fs::create_dir_all(&dir).unwrap();
    let lib = dir.join("sizes.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", lib.display()));
    }
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": lib.to_str().unwrap() }));
    call(&mut ctx, "tab_create", json!({ "kind": "variable_studio", "name": "Sizes" }));
    for (value, version) in [("10 mm", "V1"), ("20 mm", "V2")] {
        let (tool, name) = if version == "V1" { ("variable_create", "name") } else { ("variable_set", "variable") };
        call(&mut ctx, tool, json!({ "tab": "Sizes", name: "w", "value": value }));
        call(&mut ctx, "history_create_version", json!({ "name": version }));
    }
    drop(ctx);
    let (w, ws, [ps, ..]) = workspace_with(cx, name, |ctx| {
        call(ctx, "variable_insert_studio", json!({ "tab": "Part Studio 1", "studio": "Sizes", "document": lib.to_str().unwrap(), "version": "V1" }));
    });
    (w, ws, ps)
}

/// The document's Reference manager (live 111, 294-296, hm1222-framemenu2): Update to latest with the newer document,
/// Selective update with its checkbox and Version graph (a pick ticks the row), Update selected and Update all move the
/// reference, Escape closes the panel.
#[gpui::test]
fn the_reference_manager_updates_all_or_a_picked_version(cx: &mut TestAppContext) {
    let (w, ws, ps) = with_a_newer_reference(cx, "reference-manager");
    let version = |cx: &mut TestAppContext| {
        ws.read_with(cx, |ws, cx| match &ws.doc.read(cx).session.doc.tab(ps).unwrap().content {
            noshape_model::TabContent::PartStudio(s) => s.variable_studios.inserted[0].external.as_ref().unwrap().version.clone(),
            _ => unreachable!(),
        })
    };
    let open = |cx: &mut TestAppContext| {
        cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.open_reference_manager(window, cx))).unwrap();
        cx.run_until_parked();
        draw(cx, w);
    };
    // The tab picked, the rows' names, texts and ticks, and the button.
    let shown = |cx: &mut TestAppContext| {
        let s = ws.read_with(cx, |ws, cx| ws.reference_manager.as_ref().map(|(m, _)| m.read(cx).state(cx))).expect("the panel is open");
        let rows: Vec<Value> = s["fields"].as_array().unwrap().iter().map(|f| if f["kind"] == "boolean" { json!([f["text"], f["checked"]]) } else if f["kind"] == "text" { f["label"].clone() } else { f["text"].clone() }).collect();
        (s["tabs"][1]["selected"] == true, json!(rows), s["ok"] == "enabled")
    };
    let click = |cx: &mut TestAppContext, what: &'static str| {
        let mut vcx = VisualTestContext::from_window(w, cx);
        let at = vcx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}")).center();
        vcx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
        draw(cx, w);
    };
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.activate(ps, window, cx))).unwrap();
    draw(cx, w);
    open(cx);
    assert_eq!(shown(cx), (false, json!(["Newer versions available for 1 document", "V1 ⇨ V2"]), true), "Update to latest first when something is newer");
    let tips = |cx: &mut TestAppContext| ws.read_with(cx, |ws, cx| ws.reference_manager.as_ref().map(|(m, _)| m.read(cx).tips(cx))).unwrap();
    assert_eq!(tips(cx), ["Versioned reference from other document with newer version"]);
    assert!(VisualTestContext::from_window(w, cx).debug_bounds("rm-mark-0").is_some(), "the row shows its icon");
    click(cx, "rm-tab-selective");
    assert_eq!(shown(cx), (true, json!(["Newer versions available for 1 document", ["V1 ⇨ V2", false]]), false), "nothing ticked: Update selected is off");
    // The Version graph lists Main, V2, V1, Start: Start picked.
    click(cx, "rm-graph-0");
    click(cx, "rm-picker-3");
    assert_eq!(shown(cx), (true, json!(["Newer versions available for 1 document", ["V1 ⇨ Start", true]]), true), "a pick ticks the row");
    click(cx, "rm-graph-0");
    click(cx, "rm-picker-1");
    click(cx, "rm-update");
    assert_eq!(version(cx), "V2");
    assert_eq!(shown(cx), (true, json!(["Newer versions available for 0 documents", ["V2 ⇨ V2", false]]), false), "after the update");
    assert_eq!(tips(cx), ["Versioned reference from other document"]);
    // Live hm1223-refdlg: a ticked row that changes nothing leaves Update selected off; Update to latest lists nothing.
    click(cx, "rm-check-0");
    assert_eq!(shown(cx), (true, json!(["Newer versions available for 0 documents", ["V2 ⇨ V2", true]]), false), "V2 ⇨ V2 ticked");
    click(cx, "rm-tab-latest");
    assert_eq!(shown(cx), (false, json!(["Newer versions available for 0 documents"]), false), "nothing newer");
    VisualTestContext::from_window(w, cx).simulate_keystrokes("escape");
    assert!(ws.read_with(cx, |ws, _| ws.reference_manager.is_none()), "Escape closes the panel");
    open(cx);
    assert!(shown(cx).0, "nothing newer: Selective update first");
    // Back on V1 by undo: Update all.
    click(cx, "rm-close");
    cx.update(|cx| ws.update(cx, |ws, cx| ws.doc.clone().update(cx, |d, cx| d.undo(cx))));
    cx.run_until_parked();
    assert_eq!(version(cx), "V1");
    open(cx);
    click(cx, "rm-update");
    assert_eq!(version(cx), "V2");
    assert_eq!(shown(cx), (false, json!(["Newer versions available for 0 documents"]), false), "nothing left to update");
}

/// Import's tiles fill the row: from the switches' names' edge to where the buttons under them end.
#[gpui::test]
fn in_the_new_look_imports_tiles_end_with_its_buttons(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_imports_tiles_end_with_its_buttons", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (_, ws, [_, _, _, c]) = workspace(cx, "import-tiles");
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let d = dialog_window(cx);
    let file = noshape_ui_test_support::test_dir("noshape-workspace-import-tiles").join("block.step");
    cx.update_window(d, |_, window, cx| crate::import_dialog::open(doc.clone(), vec![file], Some(c), window, cx)).unwrap();
    draw(cx, d);
    let mut vcx = VisualTestContext::from_window(d, cx);
    let mut at = |id: &'static str| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let [first, last, check, cancel] = ["imp-single", "imp-flatten", "imp-yup", "modal-cancel"].map(&mut at);
    assert_eq!((first.left(), last.right()), (check.left(), cancel.right()));
    assert_eq!(check.right(), cancel.right(), "the switches' rows end there too");
    assert_eq!((first.size.width, first.size.height), (last.size.width, last.size.height));
    let note = at("imp-flatten-note");
    assert!(last.bottom() - note.bottom() >= px(noshape_ui::t().space.md), "the small text stands clear of its card: {note:?} {last:?}");
}

/// The settings of Import and Workspace protection are switches at the end of their rows, as in every other dialog.
#[gpui::test]
fn in_the_new_look_import_and_workspace_protection_have_switches(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_import_and_workspace_protection_have_switches", crate::theme::set_dark).is_some() || !noshape_ui::switches() {
        return;
    }
    let (_, ws, [_, _, _, c]) = workspace(cx, "switch-dialogs");
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let redraw = |vcx: &mut VisualTestContext| {
        vcx.update(|window, cx| window.draw(cx).clear(cx));
        vcx.run_until_parked();
    };
    let file = noshape_ui_test_support::test_dir("noshape-workspace-switch-dialogs").join("block.sldprt");
    for (page, rows) in [(false, &["imp-app", "imp-dens", "imp-yup", "imp-comp", "imp-join"][..]), (true, &["imp-app", "imp-dens", "imp-yup", "imp-comp"])] {
        let d = dialog_window(cx);
        cx.update_window(d, |_, window, cx| match page {
            true => crate::import_dialog::open_for_page(vec![file.clone()], Box::new(|_, _, _, _| {}), window, cx),
            false => crate::import_dialog::open(doc.clone(), vec![file.clone()], Some(c), window, cx),
        })
        .unwrap();
        draw(cx, d);
        let mut vcx = VisualTestContext::from_window(d, cx);
        for row in rows {
            noshape_ui_test_support::assert_switch_ends_its_row(&mut vcx, row, redraw);
        }
    }
    let d = dialog_window(cx);
    let branch = doc.read_with(cx, |d, _| d.session.branch);
    cx.update_window(d, |_, window, cx| crate::workspace_protection::open_dialog(doc.clone(), branch, window, cx)).unwrap();
    draw(cx, d);
    noshape_ui_test_support::assert_switch_ends_its_row(&mut VisualTestContext::from_window(d, cx), "ws-protect", redraw);
}

/// The "?" of an import setting stands as far from its name after two lines as after one.
#[gpui::test]
fn in_the_new_look_an_import_settings_help_keeps_its_distance(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_an_import_settings_help_keeps_its_distance", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (_, ws, [_, _, _, c]) = workspace(cx, "import-help");
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let file = noshape_ui_test_support::test_dir("noshape-workspace-import-help").join("block.sldprt");
    let d = dialog_window(cx);
    cx.update_window(d, |_, window, cx| crate::import_dialog::open(doc, vec![file], Some(c), true, window, cx)).unwrap();
    draw(cx, d);
    let texts: Vec<_> = cx
        .update_window(d, |_, window, _| window.painted_in_order())
        .unwrap()
        .into_iter()
        .filter_map(|item| match item {
            gpui::PaintedItem::Text { bounds, .. } => Some(bounds),
            _ => None,
        })
        .collect();
    let mut vcx = VisualTestContext::from_window(d, cx);
    let mut marks = Vec::new();
    for id in ["imp-app-tip", "imp-dens-tip", "imp-yup-tip", "imp-comp-tip", "imp-join-tip"] {
        let mark = vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
        let sign = mark.center().x - px(noshape_ui::t().size.icon_small / 2.);
        let name = texts.iter().filter(|b| b.top() < mark.center().y && b.bottom() > mark.center().y && b.right() <= mark.center().x).map(|b| b.right()).max().unwrap_or_else(|| panic!("no name before {id}"));
        marks.push((id, mark.size.height, sign - name));
    }
    assert!(marks.iter().any(|m| m.1 != marks[0].1), "a name of two lines among them: {marks:?}");
    assert!(marks.iter().all(|m| (m.2 - marks[0].2).abs() <= px(1.)), "{marks:?}");
}

/// The line under what is newer is as wide as the tabs above it, and the first document stands clear of it.
#[gpui::test]
fn in_the_new_look_the_reference_managers_documents_stand_clear_of_its_line(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_reference_managers_documents_stand_clear_of_its_line", crate::theme::set_dark).is_some() {
        return;
    }
    let (w, ws, _) = with_a_newer_reference(cx, "reference-manager-room");
    cx.update_window(w, |_, window, cx| ws.update(cx, |ws, cx| ws.open_reference_manager(window, cx))).unwrap();
    cx.run_until_parked();
    draw(cx, w);
    let mut vcx = VisualTestContext::from_window(w, cx);
    let mut at = |id: &'static str| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (newer, row, first, last) = (at("rm-newer"), at("rm-row-0"), at("rm-tab-latest"), at("rm-tab-selective"));
    assert!(row.top() - newer.bottom() >= px(8.), "{newer:?} {row:?}");
    assert!((newer.left() - first.left()).abs() <= px(4.) && (newer.right() - last.right()).abs() <= px(4.), "{newer:?} {first:?} {last:?}");
    if noshape_ui::floating() {
        let (close, help) = (at("rm-close"), at("help-References"));
        assert!((close.center().x - help.center().x).abs() <= px(1.), "the ? stands under the ✕: {close:?} {help:?}");
        let (icon, title) = (at("rm-newer-icon"), at("rm-title"));
        assert!((icon.left() + px(noshape_ui::t().tool.icon_room) - title.left()).abs() <= px(1.), "the line starts with the title: {icon:?} {title:?}");
        assert!(at("form-outline").contains(&title.origin), "a line parts the manager from a page of its colour");
    }
}

/// The line under Workspace units' title is as wide as the settings under it, and a setting's name starts with the text
/// in its field, not with the field's shape.
#[gpui::test]
fn in_the_new_look_workspace_units_line_is_as_wide_as_its_settings(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_workspace_units_line_is_as_wide_as_its_settings", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (_, ws, _) = workspace(cx, "units-line");
    let doc = cx.update(|cx| ws.read(cx).doc.clone());
    let bounds = Bounds { origin: Point::default(), size: size(px(900.), px(700.)) };
    let w = cx.update(|cx| gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |_, cx| cx.new(|cx| crate::doc_dialogs::WorkspaceUnits::new(doc, cx))).unwrap().0);
    draw(cx, w);
    let mut vcx = VisualTestContext::from_window(w, cx);
    let mut at = |id: &'static str| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let [line, unit, decimals] = ["line-over-fields", "wu-Length default unit", "wu-Length display decimals"].map(&mut at);
    assert_eq!((line.left(), line.right()), (unit.left(), decimals.right()));
    assert_eq!(at("wu-name-Length default unit").left(), unit.left() + noshape_ui::text_inset());
    assert!(at("form-outline").contains(&line.origin), "a line parts the dialog from a page of its colour");
}

/// An empty document at `path`.
fn a_document(path: &std::path::Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    call(&mut Ctx::new(), "document_create", json!({ "path": path.to_str().unwrap() }));
}

/// A document that is gone (a linked one deleted or moved away) isn't made anew as an empty one.
#[gpui::test]
fn opening_a_document_that_is_gone_says_so_and_makes_no_file(cx: &mut TestAppContext) {
    let gpu = app(cx);
    let gone = noshape_ui_test_support::test_dir("noshape-open-gone").join("gone.noshape");
    let _ = std::fs::remove_file(&gone);
    let e = cx.update(|cx| crate::files::open_document_window(gone.clone(), None, gpu, cx)).unwrap_err().to_string();
    assert!(e.starts_with("gone.noshape is no longer in "), "{e}");
    cx.run_until_parked();
    assert_eq!((gone.exists(), cx.update(|cx| cx.windows().len())), (false, 0));
}

/// Move to… a folder that has a document of the same name: the document is open again where it was, with the reason.
#[gpui::test]
fn a_move_that_fails_leaves_the_document_open_with_the_reason(cx: &mut TestAppContext) {
    app(cx);
    cx.update(|cx| cx.set_global(crate::files::OpenDocs(Default::default())));
    let dir = noshape_ui_test_support::test_dir("noshape-move-fails");
    let (here, there) = (dir.join("a/same.noshape"), dir.join("b/same.noshape"));
    a_document(&here);
    a_document(&there);
    cx.update(|cx| crate::doc_dialogs::move_and_reopen(&here, there.parent().unwrap(), cx));
    for _ in 0..3 {
        cx.run_until_parked();
        cx.executor().advance_clock(std::time::Duration::from_millis(5));
    }
    cx.run_until_parked();
    let windows = cx.update(|cx| cx.windows());
    assert_eq!((here.exists(), windows.len()), (true, 1));
    let ws = cx.update_window(windows[0], |_, window, cx| crate::os_menu::content_view(window, cx)).unwrap();
    let ws = ws.and_then(|v| v.downcast::<Workspace>().ok()).expect("the document's window");
    let (path, toast) = cx.update(|cx| (ws.read(cx).doc.read(cx).session.path.clone(), ws.read(cx).shown_toast().map(str::to_string)));
    assert_eq!((path, toast.as_deref()), (here, Some("Could not move the document: A document named \"same.noshape\" already exists in this folder")));
}

/// A quit that waits for a change still being worked out says so over the workspace.
#[gpui::test]
fn a_waiting_quit_says_so(cx: &mut TestAppContext) {
    let (w, _, _) = workspace(cx, "quit-waits");
    let held = cx.update(crate::quit::coming);
    let quits = std::rc::Rc::new(std::cell::Cell::new(false));
    let q = quits.clone();
    cx.update(|cx| crate::quit::when_stored(cx, move |_| q.set(true)));
    let mut v = VisualTestContext::from_window(w, cx);
    draw(&mut v, w);
    assert!(v.debug_bounds("quit-waits").is_some() && !quits.get());
    drop(held);
    v.executor().advance_clock(std::time::Duration::from_millis(50));
    draw(&mut v, w);
    assert!(quits.get() && v.debug_bounds("quit-waits").is_none());
}
