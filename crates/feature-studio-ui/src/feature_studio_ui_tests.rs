//! UI keystroke tests of the Feature Studio on GPUI's test platform (docs/TESTS.md "UI keystroke tests"): the real
//! view in a test window, keys through the window.

use super::{FeatureStudioView, text_of};
use crate::doc_model::DocModel;
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, IntoElement, Keystroke, ParentElement as _, Point, Render, Styled as _, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size};
use std::time::Duration;

struct Workspace(Entity<FeatureStudioView>);

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn type_key(cx: &mut TestAppContext, window: AnyWindowHandle, key: &str) {
    cx.update_window(window, |_, w, cx| {
        w.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn pause(cx: &mut TestAppContext, window: AnyWindowHandle, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    draw(cx, window);
}

/// Live 2480: the Feature Studio's undo steps are its saves; a run of typing up to a pause is one, and at a key a
/// second each key is one.
#[gpui::test]
fn a_typed_run_undoes_in_one_step(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-undo");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view, doc) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let d = doc.clone();
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(d, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap(), doc)
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    let start = cx.update(|cx| text_of(&doc, tab, cx)).unwrap();
    pause(cx, window, 2000);
    for k in ["a", "b", "c"] {
        type_key(cx, window, k);
    }
    pause(cx, window, 2000);
    let text = |cx: &mut TestAppContext| cx.update(|cx| text_of(&doc, tab, cx)).unwrap();
    assert_eq!(text(cx), format!("{start}abc"));
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    draw(cx, window);
    assert_eq!(text(cx), start, "the whole run is one step");
    // Ctrl+Z before the pause: the run is saved first, then undone whole.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    for k in ["p", "q"] {
        type_key(cx, window, k);
    }
    type_key(cx, window, "secondary-z");
    pause(cx, window, 2000);
    assert_eq!(text(cx), start, "Ctrl+Z right after typing");
    // A key a second: each its own step.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    for k in ["x", "y"] {
        type_key(cx, window, k);
        pause(cx, window, 1000);
    }
    assert_eq!(text(cx), format!("{start}xy"));
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    draw(cx, window);
    assert_eq!(text(cx), format!("{start}x"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live tools-1119: a new error's squiggle and gutter marker show ~900 ms after the last key (858–946), never while
/// typing; the key fixing it clears it ~600 ms after (fv-1121 recheck: the underline 582–757 ms, the gutter 658–783).
#[gpui::test]
fn a_new_error_shows_800_ms_after_the_last_key_and_its_fix_clears_at_580_ms(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-check");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view, doc) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let d = doc.clone();
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(d, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap(), doc)
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    pause(cx, window, 2000);
    // Drawn (squiggle, gutter) and counted (live's recorder reads the count right after the typing).
    let error = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).shown.iter().any(|n| n.error));
    let counted = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).notices.iter().any(|n| n.error));
    let squiggles = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).editor.read(cx).diagnostics().map_or(0, |d| d.len()));
    assert!(!error(cx), "the new studio has no error");
    let clean = squiggles(cx);
    for k in 0..3 {
        if k > 0 {
            pause(cx, window, 500);
        }
        type_key(cx, window, "x");
    }
    assert!(!error(cx), "no error while typing, a key every 500 ms");
    for _ in 0..75 {
        pause(cx, window, 10);
    }
    assert!(!error(cx), "none 750 ms after the last key");
    assert!(counted(cx), "but counted");
    assert!(cx.update(|cx| view.read(cx).ui_busy()), "the ui-parity driver waits for it");
    assert_eq!(squiggles(cx), clean, "no squiggle 750 ms after the last key");
    pause(cx, window, 100);
    assert!(error(cx), "the error shows by 850 ms");
    assert!(!cx.update(|cx| view.read(cx).ui_busy()), "and the driver reads it");
    assert!(squiggles(cx) > clean, "with its squiggle");
    for k in ["backspace", "backspace", "backspace"] {
        type_key(cx, window, k);
    }
    for _ in 0..55 {
        pause(cx, window, 10);
    }
    assert!(error(cx), "still showing 550 ms after the fix");
    pause(cx, window, 50);
    assert!(!error(cx), "gone 600 ms after the fix");
    assert_eq!(squiggles(cx), clean, "the squiggle too");
    let _ = (doc, tab);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live2 studios.json featureStudioEditor (Ace's keys, fs0.json): Ctrl+/ comments the line with `// ` and takes it
/// away again, Alt+↑ moves the line up, Ctrl+Shift+D duplicates it, Ctrl+D removes it; each one undo step.
#[gpui::test]
fn ace_line_keys_comment_move_duplicate_and_remove(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::bind_keys(cx);
    });
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-lines");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view, doc) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let d = doc.clone();
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(d, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap(), doc)
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    let start = cx.update(|cx| text_of(&doc, tab, cx)).unwrap();
    let lines = |cx: &mut TestAppContext| {
        pause(cx, window, 2000);
        let t = cx.update(|cx| text_of(&doc, tab, cx)).unwrap();
        t.strip_prefix(start.as_str()).map(str::to_string).unwrap_or(t)
    };
    for k in ["\n", "a", "\n", "b"] {
        type_key(cx, window, if k == "\n" { "enter" } else { k });
    }
    assert_eq!(lines(cx), "\na\nb");
    type_key(cx, window, "secondary-/");
    assert_eq!(lines(cx), "\na\n// b");
    type_key(cx, window, "secondary-/");
    assert_eq!(lines(cx), "\na\nb");
    type_key(cx, window, "alt-up");
    assert_eq!(lines(cx), "\nb\na");
    type_key(cx, window, "secondary-shift-d");
    assert_eq!(lines(cx), "\nb\nb\na");
    type_key(cx, window, "secondary-d");
    assert_eq!(lines(cx), "\nb\na");
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    assert_eq!(lines(cx), "\nb\nb\na", "Ctrl+D is one undo step");
    // Ctrl+\ from after a ')' to after its '(' (the caret at the text's end).
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    for k in ["f", "(", "x", ")"] {
        type_key(cx, window, k);
    }
    type_key(cx, window, "secondary-\\");
    type_key(cx, window, "y");
    assert!(lines(cx).ends_with("f(yx)"), "{}", lines(cx));
    // Ctrl+Shift+↑ (a Mac: Option+Shift+↑) nudges the number at the caret; Alt+Shift+X (Ctrl+T) transposes.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    for k in [" ", "4", "1"] {
        type_key(cx, window, k);
    }
    type_key(cx, window, if cfg!(target_os = "macos") { "alt-shift-up" } else { "ctrl-shift-up" });
    assert!(lines(cx).ends_with(" 42"), "{}", lines(cx));
    type_key(cx, window, if cfg!(target_os = "macos") { "ctrl-t" } else { "alt-shift-x" });
    assert!(lines(cx).ends_with(" 24"), "{}", lines(cx));
    // ui-script's ace_word (live's recorder, qa UIS-EMPTY-NON-PS): a whole word of the code, at its middle.
    draw(cx, window);
    let at = |cx: &mut TestAppContext, t: serde_json::Value| cx.update(|cx| view.read(cx).ui_target_point(&t, cx));
    let import = at(cx, serde_json::json!({ "ace_word": "import" }));
    assert!(matches!(import, Some(Ok(p)) if p.x > px(0.) && p.y > px(0.)), "{import:?}");
    assert!(matches!(at(cx, serde_json::json!({ "ace_word": "mport" })), Some(Err(_))), "only whole words");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live2 (REQUESTS 11-14 00:43) and live fsvs-feel-1118: Ace's list shows 232 ms (median) after a letter with matches, not on the keystroke.
#[gpui::test]
fn the_completion_list_shows_230_ms_after_the_key(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::bind_keys(cx);
    });
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-ac");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    let open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).editor.read(cx).completion_menu_state().open);
    type_key(cx, window, "enter");
    type_key(cx, window, "o");
    assert!(!open(cx), "not on the keystroke");
    pause(cx, window, 210);
    assert!(!open(cx), "not 210 ms after");
    pause(cx, window, 40);
    assert!(open(cx), "by 250 ms (live fsvs-feel-1118: 232 ms median)");
    // Live fs-editor-feel-1122: the pointer over the open list doesn't move its highlight; the wheel there leaves it open.
    {
        use gpui_kit::{Modifiers, ScrollDelta, ScrollWheelEvent, VisualTestContext, point};
        let row = || gpui_kit::component::input::COMPLETION_SELECTED_ROW.load(std::sync::atomic::Ordering::Relaxed);
        let caret = cx.update(|cx| {
            let ed = view.read(cx).editor.read(cx);
            let c = ed.cursor();
            ed.range_to_bounds(&(c - 1..c))
        }).expect("laid out");
        let before = row();
        let over = point(caret.left() + px(40.), caret.bottom() + px(100.));
        VisualTestContext::from_window(window, cx).simulate_mouse_move(over, None, Modifiers::default());
        pause(cx, window, 100);
        assert!(open(cx), "the pointer over the list: still open");
        assert_eq!(row(), before, "the hovered row isn't highlighted");
        VisualTestContext::from_window(window, cx).simulate_event(ScrollWheelEvent { position: over, delta: ScrollDelta::Lines(point(0., -3.)), wheel_ticks: Some(point(0., -1.)), ..Default::default() });
        pause(cx, window, 100);
        assert!(open(cx), "a wheel notch over the list: still open");
        assert_eq!(row(), before, "the wheel doesn't move the highlight");
    }
    // Live vs-fs-feel-1117: Tab doesn't accept (the list closes, a tab goes in); Esc closes it and keeps the text.
    let value = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).editor.read(cx).value().to_string());
    let bare = |s: &str| s.split_whitespace().collect::<String>();
    let before = value(cx);
    type_key(cx, window, "tab");
    pause(cx, window, 300);
    let after = value(cx);
    assert!(!open(cx), "Tab closes the list");
    assert!(after.len() > before.len() && bare(&after) == bare(&before), "Tab inserts only whitespace");
    type_key(cx, window, "o");
    pause(cx, window, 250);
    assert!(open(cx));
    let before = value(cx);
    type_key(cx, window, "escape");
    pause(cx, window, 300);
    assert!(!open(cx), "Esc closes the list");
    assert_eq!(value(cx), before, "Esc keeps the typed text");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live2 manual-4: Ctrl (Cmd) over a defined identifier shows it as a link at once, in either order, and releasing
/// the key takes it away; std's gets an arrow; nothing over an import; a click on the link goes to the declaration.
#[gpui::test]
fn ctrl_over_a_defined_identifier_shows_a_link_that_goes_to_it(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, VisualTestContext};
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-ctrl-link");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    let source = "FeatureScript 2581;\nimport(path : \"onshape/std/geometry.fs\", version : \"2581.0\");\n\nconst plateLength = 10;\n\nfunction doubled(n) { return 2 * n; }\n\nexport const f = function() { var x = doubled(3) * plateLength; opExtrude; };\n";
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
        call(&mut ctx, "featurestudio_edit", json!({ "tab": "Feature Studio 1", "source": source }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    let last = source.rfind("doubled(3)").unwrap();
    let at = |cx: &mut TestAppContext, needle_at: usize, len: usize| {
        cx.update(|cx| view.read(cx).editor.read(cx).range_to_bounds(&(needle_at..needle_at + len))).expect("laid out").center()
    };
    let (use_at, std_at, import_at) = (at(cx, last, 7), at(cx, source.find("opExtrude").unwrap(), 9), at(cx, source.find("geometry").unwrap(), 8));
    let link = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ctrl_link.as_ref().map(|l| (l.name.clone(), l.std)));
    let ctrl = Modifiers::secondary_key();
    // (The code has the keyboard, as after a click in it.)
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.editor.update(cx, |e, cx| e.focus(w, cx)))).unwrap();
    let mut vcx = VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(use_at, None, Modifiers::default());
    draw(cx, window);
    assert_eq!(link(cx), None, "no Ctrl: no link");
    VisualTestContext::from_window(window, cx).simulate_modifiers_change(ctrl);
    draw(cx, window);
    assert_eq!(link(cx), Some(("doubled".into(), false)), "hover, then Ctrl: the link");
    VisualTestContext::from_window(window, cx).simulate_modifiers_change(Modifiers::default());
    draw(cx, window);
    assert_eq!(link(cx), None, "Ctrl released: gone");
    for (p, want) in [(std_at, Some(("opExtrude".to_string(), true))), (import_at, None), (use_at, Some(("doubled".to_string(), false)))] {
        VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, ctrl);
        draw(cx, window);
        assert_eq!(link(cx), want, "Ctrl, then hover");
    }
    let mut vcx = VisualTestContext::from_window(window, cx);
    let on = vcx.debug_bounds("fs-ctrl-link").expect("the link drawn").center();
    vcx.simulate_click(on, ctrl);
    draw(cx, window);
    let caret = cx.update(|cx| view.read(cx).editor.read(cx).cursor_position());
    assert_eq!((caret.line, caret.character), (5, 9), "at `doubled` in its declaration");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live behaviours "feel coverage (11-20)" F2 / F3 (Ace): a "}" typed on an indented blank line outdents to its "{"
/// line's indent; a triple-click selects the line with its newline (the caret at the next line's start); the caret
/// beside a bracket boxes it and its partner (1 px rgb(192, 192, 192)), none away from brackets; a wheel notch scrolls
/// 72 px (Linux: Chrome's 120 px deltaY × Ace's 0.6).
#[gpui::test]
fn ace_feel_outdent_triple_click_bracket_boxes_and_wheel(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ScrollDelta, ScrollWheelEvent, VisualTestContext, point};
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-ace-feel");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    let head = "function f()\n{\n    if (true)\n    {\n        x = g(1);\n        ";
    let source = format!("{head}\n{}", "// filler\n".repeat(120));
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
        call(&mut ctx, "featurestudio_edit", json!({ "tab": "Feature Studio 1", "source": source }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    let value = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).editor.read(cx).value().to_string());
    let select = |cx: &mut TestAppContext, at: usize| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.editor.update(cx, |e, cx| {
        e.focus(w, cx);
        e.set_selected_range(at..at, cx);
    }))).unwrap();
    let boxes = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).bracket_box.as_ref().map(|(c, _)| c.get_ranges(cx)).unwrap_or_default());
    // The "}" on the 8-space blank line goes to the inner "{" line's 4 spaces.
    select(cx, head.len());
    VisualTestContext::from_window(window, cx).simulate_input("}");
    draw(cx, window);
    assert!(value(cx).starts_with("function f()\n{\n    if (true)\n    {\n        x = g(1);\n    }\n"), "{:?}", &value(cx)[..80]);
    // The caret after it: both braces boxed (the "}" and the inner "{").
    let text = value(cx);
    let (inner_open, close) = (text.find("    {").unwrap() + 4, text.find("    }\n").unwrap() + 4);
    draw(cx, window);
    assert_eq!(boxes(cx), vec![close..close + 1, inner_open..inner_open + 1]);
    // Right after ")" and right before "(": the parentheses; on plain text: none.
    let open = text.find("g(1)").unwrap() + 1;
    select(cx, open + 3);
    draw(cx, window);
    assert_eq!(boxes(cx), vec![open + 2..open + 3, open..open + 1]);
    select(cx, open);
    draw(cx, window);
    assert_eq!(boxes(cx), vec![open..open + 1, open + 2..open + 3]);
    select(cx, 3);
    draw(cx, window);
    assert!(boxes(cx).is_empty(), "no bracket beside the caret");
    // "g" selected, the caret before "(": framed too (live fsm-1 f4, `import` double-clicked).
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.editor.update(cx, |e, cx| {
        e.focus(w, cx);
        e.set_selected_range(open - 1..open, cx);
    }))).unwrap();
    draw(cx, window);
    assert_eq!(boxes(cx), vec![open..open + 1, open + 2..open + 3], "a selection ending before a bracket");
    // Triple-click on line 3: that line and its newline, the caret on line 4.
    let line3 = text.find("    if").unwrap();
    let at = cx.update(|cx| view.read(cx).editor.read(cx).range_to_bounds(&(line3 + 4..line3 + 6))).expect("laid out").center();
    let mut vcx = VisualTestContext::from_window(window, cx);
    for n in 1..=3 {
        vcx.simulate_event(MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n, first_mouse: false });
        vcx.simulate_event(MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n });
    }
    draw(cx, window);
    let line4 = text[line3..].find('\n').unwrap() + line3 + 1;
    assert_eq!(cx.update(|cx| view.read(cx).editor.read(cx).selected_range()), line3..line4);
    // One wheel notch down.
    let before = cx.update(|cx| view.read(cx).editor.read(cx).scroll_offset().y);
    VisualTestContext::from_window(window, cx).simulate_event(ScrollWheelEvent { position: at, delta: ScrollDelta::Lines(point(0., -3.)), wheel_ticks: Some(point(0., -1.)), ..Default::default() });
    draw(cx, window);
    let moved = before - cx.update(|cx| view.read(cx).editor.read(cx).scroll_offset().y);
    let want = if cfg!(target_os = "linux") { 72. } else if cfg!(target_os = "windows") { 60. } else { f32::from(moved) };
    assert!((f32::from(moved) - want).abs() < 0.5, "one notch: {} px, want {want}", f32::from(moved));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live feel cov-1120 F1 / F2 (Ace's behaviours off): "(", "[" and '"' insert themselves alone, "(" over a selection
/// replaces it; Enter after "{" indents the new line 4 more and adds no "}".
#[gpui::test]
fn typing_pairs_nothing_and_enter_after_a_brace_indents_without_closing_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::bind_keys(cx);
    });
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-pairs");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view, doc) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let d = doc.clone();
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(d, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap(), doc)
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    let start = cx.update(|cx| text_of(&doc, tab, cx)).unwrap();
    let lines = |cx: &mut TestAppContext| {
        pause(cx, window, 2000);
        let t = cx.update(|cx| text_of(&doc, tab, cx)).unwrap();
        t.strip_prefix(start.as_str()).map(str::to_string).unwrap_or(t)
    };
    for k in ["enter", "(", "[", "\"", "backspace"] {
        type_key(cx, window, k);
    }
    assert_eq!(lines(cx), "\n([", "brackets and quotes alone; Backspace takes one character");
    for k in [" ", "a", "b", "c", "shift-left", "shift-left", "shift-left", "("] {
        type_key(cx, window, k);
    }
    assert_eq!(lines(cx), "\n([ (", "\"(\" replaces the selection");
    for k in ["secondary-a", "backspace", "{", "enter", "x", ";", "enter"] {
        type_key(cx, window, k);
    }
    // (Live's typed "}" then outdents to its "{" line: ticket FS-CLOSE-BRACE-OUTDENT.)
    assert_eq!(lines(cx), "{\n    x;\n    ", "Enter after an open brace: 4 more and no closing one; after a statement the same indent");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live feel cov-1120 F3: a double-click selects the word under it, a triple-click its line.
#[gpui::test]
fn a_double_click_takes_the_word_and_a_triple_click_the_line(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::bind_keys(cx);
    });
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-clicks");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view, doc) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let d = doc.clone();
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(d, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap(), doc)
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    let start = cx.update(|cx| text_of(&doc, tab, cx)).unwrap();
    for k in ["enter", "x", " ", "=", " ", "t", "r", "u", "e", ";", "enter", "y"] {
        type_key(cx, window, k);
    }
    pause(cx, window, 100);
    let word = start.len() + 5;
    let at = cx.update(|cx| view.read(cx).editor.read(cx).range_to_bounds(&(word..word + 4))).expect("laid out").center();
    let click = |cx: &mut TestAppContext, count: usize| {
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        let none = gpui_kit::Modifiers::default();
        v.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: none, click_count: count, first_mouse: false });
        v.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: none, click_count: count });
        draw(cx, window);
        cx.update(|cx| view.read(cx).editor.read(cx).selected_range())
    };
    click(cx, 1);
    assert_eq!(click(cx, 2), word..word + 4, "a double-click: \"true\"");
    // Live's triple-click takes the line's newline too (FS-TRIPLE-CLICK-NEWLINE).
    let line = start.len() + 1;
    assert_eq!(click(cx, 3), line..line + 10, "a triple-click: \"x = true;\\n\"");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live workflow 26: New feature inserts its template as Ace's snippet: "My Feature" selected, it, `myFeature` and both
/// comments boxed; typed text stays in its box, Tab takes the next, the caret leaving them all ends the boxes.
#[gpui::test]
fn new_feature_boxes_its_tab_stops(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-new-stops");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    // The workspace stars the tab on Edited ("*Feature Studio 1" from the first key, live workflow 26).
    let edited = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = edited.clone();
    cx.update(|cx| {
        cx.subscribe(&view, move |_, e: &crate::feature_studio::FeatureStudioEvent, _| {
            if matches!(e, crate::feature_studio::FeatureStudioEvent::Edited) {
                count.set(count.get() + 1);
            }
        })
        .detach()
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.insert_new_feature(w, cx))).unwrap();
    draw(cx, window);
    assert!(edited.get() > 0 && cx.update(|cx| view.read(cx).uncommitted(cx)), "uncommitted before any save: the tab starred");
    let boxed = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let text = v.editor.read(cx).value().to_string();
            v.snippet_boxes.as_ref().map(|(_, r)| r.iter().map(|r| text[r.clone()].to_string()).collect::<Vec<_>>()).unwrap_or_default()
        })
    };
    let selected = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = view.read(cx).editor.read(cx);
            e.value()[e.selected_range()].to_string()
        })
    };
    let comments = ["// Define the parameters of the feature type", "// Define the function's action"];
    assert_eq!(selected(cx), "My Feature");
    assert_eq!(boxed(cx), ["My Feature", "myFeature", comments[0], comments[1]]);
    for k in ["B", "o", "x"] {
        type_key(cx, window, k);
    }
    assert_eq!(boxed(cx), ["Box", "myFeature", comments[0], comments[1]], "typed into the first");
    type_key(cx, window, "tab");
    assert_eq!(selected(cx), "myFeature", "Tab takes the next");
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.editor.update(cx, |e, cx| e.set_selected_range(0..0, cx)))).unwrap();
    draw(cx, window);
    assert!(boxed(cx).is_empty(), "the caret left them: no boxes");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live fs-editor-feel-1122: hovering the underlined span shows its error at once under the line (22 px high: 14 px
/// text, padding 3); one character past the span, nothing.
#[gpui::test]
fn an_errors_tooltip_shows_under_its_line_only_over_the_underline(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, VisualTestContext};
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-squiggle-tip");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    let source = "FeatureScript 2581;\nimport(path : \"onshape/std/geometry.fs\", version : \"2581.0\");\n\nexport const ee = sqrt(;\n";
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
        call(&mut ctx, "featurestudio_edit", json!({ "tab": "Feature Studio 1", "source": source }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    pause(cx, window, 2500);
    let range = cx.update(|cx| view.read(cx).editor.read(cx).diagnostics().and_then(|d| d.iter().next().map(|e| e.range.clone()))).expect("the error's underline");
    let span = cx.update(|cx| view.read(cx).editor.read(cx).range_to_bounds(&range)).expect("laid out");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(span.center(), None, Modifiers::default());
    draw(cx, window);
    let mut v = VisualTestContext::from_window(window, cx);
    let tip = v.debug_bounds("fs-squiggle-tip").expect("the tooltip at once");
    assert!((tip.top() - span.bottom()).abs() <= px(2.), "under the line: {tip:?} vs {span:?}");
    let edge = if noshape_ui::floating() { px(1.) } else { px(0.) };
    assert_eq!(tip.size.height, noshape_ui::text_line(16.) + (noshape_ui::room(3.) + edge) * 2., "14 px text, padding 3");
    let past = cx.update(|cx| view.read(cx).editor.read(cx).range_to_bounds(&(range.end..range.end + 1))).expect("the next character");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(past.center(), None, Modifiers::default());
    draw(cx, window);
    let mut v = VisualTestContext::from_window(window, cx);
    assert!(v.debug_bounds("fs-squiggle-tip").is_none(), "nothing one character past the underline");
    // Live drw-matrix-1121 fsm-1: the tooltip shows over the underline while a text selection exists too.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.editor.update(cx, |e, cx| {
        e.focus(w, cx);
        e.set_selected_range(0..12, cx);
    }))).unwrap();
    draw(cx, window);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(span.center(), None, Modifiers::default());
    draw(cx, window);
    let mut v = VisualTestContext::from_window(window, cx);
    assert!(v.debug_bounds("fs-squiggle-tip").is_some(), "with a selection: the tooltip still");
    assert_eq!(cx.update(|cx| view.read(cx).editor.read(cx).selected_range()), 0..12, "the hover keeps the selection");
    // A right-click on a word inside it: the selection stays; Copy / Paste / Cut at the pointer (fsm-1).
    let word = cx.update(|cx| view.read(cx).editor.read(cx).range_to_bounds(&(2..3))).expect("laid out").center();
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Right, position: word, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    v.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Right, position: word, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).editor.read(cx).selected_range()), 0..12, "the right-click keeps the selection");
    let rows = cx.update(|cx| crate::os_menu::ui_state(cx)).map(|s| s["rows"].as_array().cloned().unwrap_or_default().iter().take(3).filter_map(|r| r.as_str().map(str::to_string)).collect::<Vec<_>>());
    assert_eq!(rows, Some(vec!["Copy".to_string(), "Paste".into(), "Cut".into()]), "Copy / Paste / Cut first");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live workflows-1123 13 s3–s6: the Commit split button's ▾ is 18 px, against the main face with no divider.
#[gpui::test]
fn the_commit_caret_is_18_px_and_the_right_group_ends_at_the_edge(cx: &mut TestAppContext) {
    use gpui_kit::VisualTestContext;
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-commit-caret");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let window = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1900.), px(900.)) };
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        w
    });
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let main = vcx.debug_bounds("fs-commit").expect("the Commit button");
    let caret = vcx.debug_bounds("fs-commit-menu").expect("its ▾");
    assert!(noshape_ui::floating() || caret.size.width == px(18.), "18 px: {caret:?}");
    assert_eq!(caret.left(), main.right(), "no divider");
    // Live workflows-1123 12 s9: Monitor, Module outline, back / forward and Line, Column end at the window's right edge.
    let monitor = vcx.debug_bounds("fs-monitor").expect("Monitor");
    let line_col = vcx.debug_bounds("fs-line-column").expect("Line, Column");
    assert!(line_col.right() > px(1880.), "the right group ends at the edge: {line_col:?}");
    assert!(monitor.left() > caret.right() + px(300.), "a gap before Monitor: {monitor:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Live's Feature Studio editor (Ace) draws its caret as a 2 px bar.
#[gpui::test]
fn the_editors_caret_is_2_px_wide(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-caret");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        call(&mut ctx, "tab_create", json!({ "kind": "featurestudio" }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.editor.update(cx, |e, cx| {
        e.focus(w, cx);
        e.set_selected_range(3..3, cx);
    }))).unwrap();
    draw(cx, window);
    let caret = cx.update(|cx| view.read(cx).editor.read(cx).prepaint_caret_geometry()).expect("a caret");
    assert_eq!(caret.cursor_bounds().size.width, px(2.));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The search pane where the window has it: the last in a column.
struct Under(Entity<crate::fs_search::FsSearchPane>);

impl Render for Under {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().justify_end().child(self.0.clone())
    }
}

/// The new look's switches stand beside the search field: they leave it its room, and Find and ✕ stay in the pane.
#[gpui::test]
fn the_search_panes_row_fits_its_card(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_search_panes_row_fits_its_card", crate::theme::set_dark).is_some() {
        return;
    }
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-search-row");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    noshape_ops::registry::run(&mut noshape_ops::Ctx::new(), noshape_ops::registry::by_tool_name("document_create").unwrap(), &serde_json::json!({ "path": path.to_str().unwrap() })).unwrap();
    let session = crate::session::Session::open(&path).unwrap();
    let doc = cx.update(|cx| cx.new(|_| DocModel::new(session)));
    let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(500.)) };
    let window = cx.update(|cx| cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, |window, cx| {
        let pane = cx.new(|cx| crate::fs_search::FsSearchPane::new(doc, window, cx));
        cx.new(|_| Under(pane))
    }).unwrap());
    let mut cx = gpui_kit::VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    let at = |cx: &mut gpui_kit::VisualTestContext, id: &'static str| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} isn't drawn"));
    let (text, case, regex, find, close) = (at(&mut cx, "fss-text"), at(&mut cx, "fss-case"), at(&mut cx, "fss-regex"), at(&mut cx, "fss-find"), at(&mut cx, "fss-close"));
    assert!(text.size.width > px(250.), "the field: {text:?}");
    assert!(text.right() <= case.left() && case.right() <= regex.left() && regex.right() <= find.left() && find.right() <= close.left(), "{text:?} {case:?} {regex:?} {find:?} {close:?}");
    let side = noshape_ui::t().shell.side;
    assert!(close.right() < px(1200. - side) && text.left() > px(side), "the card's margins: {text:?} {close:?}");
    if !noshape_ui::floating() {
        return;
    }
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink());
    ruler.measure(&mut cx, window.into(), "the search pane");
    ruler.assert_on_scale();
    // The ruler looks beside fields only, and these two stand beside short buttons.
    for id in ["fss-toggle", "fss-close"] {
        assert_eq!(at(&mut cx, id).size.height, find.size.height, "{id} is as high as Find");
    }
    cx.simulate_resize(size(px(900.), px(560.)));
    cx.run_until_parked();
    let (text, find, close) = (at(&mut cx, "fss-text"), at(&mut cx, "fss-find"), at(&mut cx, "fss-close"));
    assert!(text.size.width > px(180.) && find.right() <= close.left() && close.right() < px(900. - side), "in the smallest window: {text:?} {find:?} {close:?}");
}

/// The smallest window (900 px): the toolbar's names at the right go, its buttons and the caret's place stay on the card.
#[gpui::test]
fn the_toolbar_fits_the_smallest_window(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_toolbar_fits_the_smallest_window", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-narrow");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let mut ctx = noshape_ops::Ctx::new();
    for (tool, args) in [("document_create", serde_json::json!({ "path": path.to_str().unwrap() })), ("tab_create", serde_json::json!({ "kind": "featurestudio" }))] {
        noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap();
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let bounds = Bounds { origin: Point::default(), size: size(px(900.), px(560.)) };
    let window: AnyWindowHandle = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, |window, cx| {
            let view = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            cx.new(|_| Workspace(view))
        }).unwrap().into()
    });
    for _ in 0..6 {
        draw(cx, window);
    }
    let mut narrow = gpui_kit::VisualTestContext::from_window(window, cx);
    let place = narrow.debug_bounds("fs-line-column").expect("the caret's place");
    assert!(place.right() <= px(900. - noshape_ui::t().shell.side), "{place:?}");
    narrow.simulate_resize(size(px(1600.), px(900.)));
    for _ in 0..6 {
        draw(cx, window);
    }
    let mut wide = gpui_kit::VisualTestContext::from_window(window, cx);
    let (monitor, place) = (wide.debug_bounds("fs-monitor").unwrap(), wide.debug_bounds("fs-line-column").unwrap());
    assert!(monitor.size.width > px(60.) && place.size.width > px(70.), "the names come back in a wide window: {monitor:?} {place:?}");
}

/// Every item of a Feature Studio and what its tools open has one of the five sizes, at rest and under the pointer (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_a_feature_studio_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_a_feature_studio_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    cx.update(gpui_kit::init);
    let gpu = crate::gpu::Gpu::headless().unwrap();
    cx.update(|cx| cx.set_global(crate::gpu::GpuGlobal(gpu)));
    let dir = noshape_ui_test_support::test_dir("noshape-ui-fs-scale");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        let mut ctx = noshape_ops::Ctx::new();
        for (tool, args) in [("document_create", serde_json::json!({ "path": path.to_str().unwrap() })), ("tab_create", serde_json::json!({ "kind": "featurestudio" }))] {
            noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}"));
        }
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::FeatureStudio(_))).unwrap().id;
    let mut view = None;
    let window = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let open = |window: &mut Window, cx: &mut gpui_kit::App| {
            let v = cx.new(|cx| FeatureStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        };
        gpui_kit::open_window(options, cx, open).unwrap().0
    });
    // The app gives the library's menus our look at its start.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let view = view.expect("the studio opened");
    draw(cx, window);
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    ruler.measure(cx, window, "the studio");
    ruler.measure_hovered(cx, window, "hovered", draw);
    ruler.measure_tools(cx, window, draw);
    // As in live, Escape leaves Import open when the keyboard is elsewhere: its own tool may have opened it above.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| if v.import_panel.is_none() { v.toggle_import(w, cx) })).unwrap();
    draw(cx, window);
    ruler.measure_sources(cx, window, "Import", draw);
    ruler.assert_on_scale();
}

/// A feature that prints and throws, a second function for the outline, and a line that is no FeatureScript.
const NOISY: &str = r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");

export function half(value)
{
    return value / 2;
}

annotation { "Feature Type Name" : "Noisy" }
export const noisy = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        println("half of four is " ~ half(4));
        throw regenError("Nothing to cut here");
    });
"#;

/// A document whose first Feature Studio's feature failed in its Part Studio and whose second doesn't compile, with the
/// tabs of the first and of the Part Studio.
fn failing_document(name: &str) -> (crate::session::Session, noshape_model::document::TabId, noshape_model::document::TabId) {
    use serde_json::json;
    let path = noshape_ui_test_support::test_dir(name).join("ui.noshape");
    let mut ctx = noshape_ops::Ctx::new();
    let mut call = |tool: &str, args: serde_json::Value| noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
    call("document_create", json!({ "path": path.to_str().unwrap() }));
    for (studio, source) in [("Feature Studio 1", NOISY), ("Feature Studio 2", "FeatureScript 3095;\nexport const wall = ;\n")] {
        call("tab_create", json!({ "kind": "featurestudio" }));
        call("featurestudio_edit", json!({ "tab": studio, "source": source }));
    }
    let types = call("featurestudio_commit", json!({ "all": true }))["feature_types"].clone();
    let noisy = types.as_array().unwrap().iter().find(|t| t["name"] == "Noisy").unwrap_or_else(|| panic!("{types}"))["type"].clone();
    call("feature_add", json!({ "tab": "Part Studio 1", "type": noisy, "params": {} }));
    let said = call("featurestudio_monitor", json!({ "part_studio": "Part Studio 1" }));
    assert!(!said["notices"].as_array().unwrap().is_empty() && said["output"].as_str().unwrap().contains("half of four is 2"), "{said}");
    call("history_create_version", json!({ "name": "V1" }));
    drop(ctx);
    let session = crate::session::Session::open(&path).unwrap();
    let tab = |name: &str| session.doc.tabs.iter().find(|t| t.name == name).unwrap().id;
    let (studio, part_studio) = (tab("Feature Studio 1"), tab("Part Studio 1"));
    (session, studio, part_studio)
}

/// The notices panel where the window has it: under the page.
struct Notices(Entity<crate::fs_notices::FsNoticesPanel>);

impl Render for Notices {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().justify_end().child(self.0.clone())
    }
}

fn notices_window(cx: &mut TestAppContext, doc: Entity<DocModel>) -> AnyWindowHandle {
    let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    let window = cx.update(|cx| {
        gpui_kit::open_window(options, cx, |window, cx| {
            let panel = cx.new(|cx| crate::fs_notices::FsNoticesPanel::new(doc, window, cx));
            cx.new(|_| Notices(panel))
        })
        .unwrap()
        .0
    });
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    draw(cx, window);
    window
}

fn scale_ruler() -> noshape_ui_test_support::ruler::Ruler {
    let t = noshape_ui::t();
    noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), t.size.item_gap, t.menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills())
}

/// The FeatureScript notices with a compile error, a thrown one with its stack and printed lines: every item has one of
/// the five sizes and lights up where it takes the click, its filter and Monitor menus too.
#[gpui::test]
fn every_box_of_the_notices_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_the_notices_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    cx.update(gpui_kit::init);
    let (session, _, part_studio) = failing_document("noshape-ui-fs-notices-scale");
    let doc = cx.update(|cx| cx.new(|_| DocModel::new(session)));
    let window = notices_window(cx, doc);
    let mut seen = gpui_kit::VisualTestContext::from_window(window, cx);
    for id in [format!("fsn-h-{part_studio}"), format!("fsm-{part_studio}-0-row"), format!("fsm-{part_studio}-0-0")] {
        assert!(seen.debug_bounds(id.clone().leak()).is_some(), "{id} isn't drawn");
    }
    let mut ruler = scale_ruler();
    ruler.measure(cx, window, "the notices");
    ruler.measure_hovered(cx, window, "hovered", draw);
    // (The filter's menu last: as every dropdown of a page, Escape leaves it open.)
    for id in [format!("fsn-mon-{part_studio}"), "fsn-filter".into()] {
        let mut on_it = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = on_it.debug_bounds(id.clone().leak()).unwrap_or_else(|| panic!("{id} isn't drawn")).center();
        on_it.simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx, window);
        ruler.measure(cx, window, &format!("the menu of {id}"));
        type_key(cx, window, "escape");
        draw(cx, window);
    }
    ruler.assert_on_scale();
}

/// The notices panel's own heights in Classic (live's: a 41 px title over each studio, 22 px lines), and the same rows in
/// the new look on its scale.
#[gpui::test]
fn the_notices_keep_their_heights_in_both_looks(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_notices_keep_their_heights_in_both_looks", crate::theme::set_dark) {
        return;
    }
    cx.update(gpui_kit::init);
    let (session, _, part_studio) = failing_document("noshape-ui-fs-notices-looks");
    let doc = cx.update(|cx| cx.new(|_| DocModel::new(session)));
    let window = notices_window(cx, doc);
    let mut seen = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut height = |id: String| seen.debug_bounds(id.clone().leak()).unwrap_or_else(|| panic!("{id} isn't drawn")).size.height;
    let of = [height(format!("fsn-h-{part_studio}")), height(format!("fsm-{part_studio}-0-row")), height(format!("fsm-{part_studio}-0-0")), height("fsn-filter".into())];
    let steps = noshape_ui::steps();
    let on = |step: usize| px(steps[step].0);
    let expected = if noshape_ui::floating() { [on(4), on(2), on(2)] } else { [px(41.), px(22.), px(22.)] };
    assert_eq!(of[..3], expected, "a studio's title, a notice and its stack's line");
    assert!(if noshape_ui::floating() { steps.iter().any(|s| px(s.0) == of[3]) } else { of[3] == px(30.) }, "the filter's button: {:?}", of[3]);
}

/// The studio with its profile's badge (at rest, and with its sentence under the pointer), the outline over its symbols,
/// and the bar of a version: all on the scale.
#[gpui::test]
fn every_box_of_a_profiled_studio_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_a_profiled_studio_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    cx.update(gpui_kit::init);
    let (session, tab, part_studio) = failing_document("noshape-ui-fs-profile-scale");
    let version = session.store.list_versions().unwrap().into_iter().find(|v| v.name == "V1").expect("the version").microversion;
    let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    let doc = cx.update(|cx| cx.new(|_| DocModel::new(session)));
    let mut view = None;
    let window = cx.update(|cx| {
        let open = |window: &mut Window, cx: &mut gpui_kit::App| {
            let v = cx.new(|cx| FeatureStudioView::new(doc.clone(), tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        };
        gpui_kit::open_window(options, cx, open).unwrap().0
    });
    let view = view.expect("the studio opened");
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    cx.update(|cx| crate::fs_profile::start(&doc, part_studio, cx));
    cx.run_until_parked();
    pause(cx, window, 100);
    assert!(cx.update(|cx| crate::fs_profile::result(&doc, cx)).is_some_and(|p| p.lines.contains_key(&tab)), "the studio's lines are timed");
    let badge = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fs-prof-badge").expect("the badge");
    let mut ruler = scale_ruler().above_tabs(px(noshape_ui::page_end()));
    ruler.measure(cx, window, "the profiled studio");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(badge.center(), None, gpui_kit::Modifiers::default());
    draw(cx, window);
    let wide = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fs-prof-badge").expect("the badge");
    assert!(wide.size.width > badge.size.width, "its sentence shows under the pointer: {badge:?} {wide:?}");
    ruler.measure(cx, window, "the profile's sentence");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_outline(w, cx))).unwrap();
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("sym-1").is_some(), "the outline lists both symbols");
    ruler.measure_hovered(cx, window, "the outline", draw);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_outline(w, cx))).unwrap();
    cx.update(|cx| doc.update(cx, |d, cx| {
        d.session.view_microversion(Some(version)).unwrap();
        d.reloaded(cx);
    }));
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fs-vb-help").is_some(), "the version's bar");
    ruler.measure_hovered(cx, window, "a version", draw);
    ruler.assert_on_scale();
}

#[gpui::test]
fn a_second_click_on_module_outline_closes_it(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_second_click_on_module_outline_closes_it", crate::theme::set_dark) {
        return;
    }
    cx.update(gpui_kit::init);
    let (session, tab, _) = failing_document("noshape-ui-fs-outline-twice");
    let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    let doc = cx.update(|cx| cx.new(|_| DocModel::new(session)));
    let window = cx.update(|cx| {
        let open = |window: &mut Window, cx: &mut gpui_kit::App| {
            let view = cx.new(|cx| FeatureStudioView::new(doc.clone(), tab, window, cx));
            cx.new(|_| Workspace(view))
        };
        gpui_kit::open_window(options, cx, open).unwrap().0
    });
    noshape_ui_test_support::assert_field_toggles_its_list(&mut gpui_kit::VisualTestContext::from_window(window, cx), "fs-outline-btn", "fs-outline", |cx| draw(cx, window));
}

/// The element called `id`, clicked in its middle.
fn click_on(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) {
    let mut on_it = gpui_kit::VisualTestContext::from_window(window, cx);
    let at = on_it.debug_bounds(id).unwrap_or_else(|| panic!("{id} isn't drawn")).center();
    on_it.simulate_click(at, gpui_kit::Modifiers::default());
    draw(cx, window);
}

fn is_drawn(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str) -> bool {
    gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).is_some()
}

/// The search pane with what it found in two Feature Studios: a studio's line folds its hits away, a hit goes to its
/// place, and the lines, the rename row and all three kinds of search stand on the scale.
#[gpui::test]
fn every_box_of_the_search_results_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_of_the_search_results_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    cx.update(gpui_kit::init);
    let (session, studio, _) = failing_document("noshape-ui-fs-results-scale");
    let doc = cx.update(|cx| cx.new(|_| DocModel::new(session)));
    let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
    let mut pane = None;
    let window = cx.update(|cx| {
        crate::os_menu::open_window(options, cx, |window, cx| {
            let p = cx.new(|cx| crate::fs_search::FsSearchPane::new(doc, window, cx));
            pane = Some(p.clone());
            cx.new(|_| Under(p))
        })
        .unwrap()
        .0
    });
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let pane = pane.expect("the pane opened");
    let went = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let noted = went.clone();
    cx.update(|cx| {
        cx.subscribe(&pane, move |_, event: &crate::fs_search::FsSearchEvent, _| {
            if let crate::fs_search::FsSearchEvent::Goto(tab, line, column) = event {
                noted.borrow_mut().push((*tab, *line, *column));
            }
        })
        .detach();
    });
    let find = cx.update(|cx| pane.read(cx).find_field());
    cx.update_window(window, |_, w, cx| find.update(cx, |s, cx| s.set_value("export", w, cx))).unwrap();
    draw(cx, window);
    click_on(cx, window, "fss-find");
    for id in ["fss-g0", "fss-0-0", "fss-0-1", "fss-g1", "fss-1-0"] {
        assert!(is_drawn(cx, window, id), "{id} isn't drawn");
    }
    click_on(cx, window, "fss-0-1");
    assert_eq!(*went.borrow(), [(studio, 10, 1)], "a hit goes to its place in its studio");
    click_on(cx, window, "fss-g0");
    assert!(!is_drawn(cx, window, "fss-0-0") && is_drawn(cx, window, "fss-1-0"), "only the clicked studio's hits are folded away");
    click_on(cx, window, "fss-g0");
    assert!(is_drawn(cx, window, "fss-0-0"), "and back");

    let mut ruler = scale_ruler();
    ruler.measure_hovered(cx, window, "text found", draw);
    click_on(cx, window, "fss-mode");
    ruler.measure(cx, window, "the kinds of search");
    click_on(cx, window, "menu:Search for standard library import");
    click_on(cx, window, "fss-find");
    assert!(is_drawn(cx, window, "fss-0-0") && !is_drawn(cx, window, "fss-g1"), "one studio has an import");
    ruler.measure_hovered(cx, window, "imports found", draw);
    cx.update_window(window, |_, w, cx| pane.update(cx, |p, cx| p.search_symbol("half".into(), "Feature Studio 1:4:17".into(), true, w, cx))).unwrap();
    draw(cx, window);
    assert!(is_drawn(cx, window, "fss-0-1") && !is_drawn(cx, window, "fss-0-2"), "its declaration and its call");
    ruler.measure_hovered(cx, window, "a symbol to rename", draw);
    ruler.assert_on_scale();
}

/// What opens over the code: the suggestions while one types, the places gone to before and after, and an error's sentence
/// under its line.
#[gpui::test]
fn every_box_over_the_code_stands_on_the_scale(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "every_box_over_the_code_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::bind_keys(cx);
    });
    let (session, studio, _) = failing_document("noshape-ui-fs-over-scale");
    let broken = session.doc.tabs.iter().find(|t| t.name == "Feature Studio 2").expect("the second studio").id;
    let doc = cx.update(|cx| cx.new(|_| DocModel::new(session)));
    let open = |cx: &mut TestAppContext, tab| {
        let bounds = Bounds { origin: Point::default(), size: size(px(1600.), px(900.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let mut view = None;
        let window = cx.update(|cx| {
            let build = |window: &mut Window, cx: &mut gpui_kit::App| {
                let v = cx.new(|cx| FeatureStudioView::new(doc.clone(), tab, window, cx));
                view = Some(v.clone());
                cx.new(|_| Workspace(v))
            };
            crate::os_menu::open_window(options, cx, build).unwrap().0
        });
        draw(cx, window);
        (window, view.expect("the studio opened"))
    };
    let (window, view) = open(cx, studio);
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = scale_ruler().above_tabs(px(noshape_ui::page_end()));
    for line in [4, 10, 16] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.goto_line(line, 1, w, cx))).unwrap();
        draw(cx, window);
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.navigate(-1, w, cx))).unwrap();
    draw(cx, window);
    for list in ["fs-back-list", "fs-forward-list"] {
        click_on(cx, window, list);
        assert!(cx.update(|cx| crate::os_menu::ui_state(cx)).is_some_and(|s| s["rows"].as_array().is_some_and(|r| !r.is_empty())), "{list} lists places");
        ruler.measure(cx, window, list);
        type_key(cx, window, "escape");
        draw(cx, window);
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_new(w, cx))).unwrap();
    type_key(cx, window, "enter");
    type_key(cx, window, "o");
    pause(cx, window, 250);
    assert!(cx.update(|cx| view.read(cx).editor.read(cx).completion_menu_state().open), "the suggestions");
    ruler.measure(cx, window, "the suggestions");

    let (window, view) = open(cx, broken);
    pause(cx, window, 2500);
    let range = cx.update(|cx| view.read(cx).editor.read(cx).diagnostics().and_then(|d| d.iter().next().map(|e| e.range.clone()))).expect("the error's underline");
    let span = cx.update(|cx| view.read(cx).editor.read(cx).range_to_bounds(&range)).expect("laid out");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(span.center(), None, gpui_kit::Modifiers::default());
    draw(cx, window);
    assert!(is_drawn(cx, window, "fs-squiggle-tip"), "the error's sentence");
    ruler.measure(cx, window, "an error's sentence");
    ruler.assert_on_scale();
}
