//! UI keystroke tests of sketch mode on GPUI's test platform (docs/TESTS.md
//! "UI keystroke tests"): the real Part Studio view in a test window, the GPU
//! a no-op stand-in, clicks as the viewport's tool events, keys through GPUI.

use super::super::PartStudioView;
use crate::doc_model::DocModel;
use crate::gpu::Gpu;
use crate::sketch_mode::{ConstraintTool, Tool};
use crate::viewport::ViewportEvent;
use glam::DVec2;
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Focusable as _, IntoElement, Keystroke, Modifiers, InteractiveElement as _, ParentElement as _, Point, Render, Styled as _, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size};
use noshape_model::reference::{DatumPlane, Reference};

/// The app's workspace as far as keys go: the "Workspace" key context the
/// default bindings (Esc → Cancel, …) need above the view.
struct Workspace(Entity<PartStudioView>);

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        // The document's Undo and Redo, as the app's workspace runs them.
        div()
            .key_context("Workspace")
            .size_full()
            .on_action(cx.listener(|this, _: &crate::actions::Undo, _, cx| this.0.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx))))
            .on_action(cx.listener(|this, _: &crate::actions::Redo, _, cx| this.0.read(cx).doc.clone().update(cx, |d, cx| d.redo(cx))))
            .child(self.0.clone())
    }
}

thread_local! {
    /// The next test window's viewport draws real frames (`Gpu::headless_rendering`).
    static RENDERING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A fresh document's Part Studio in a test window, drawn once.
fn part_studio(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    part_studio_from(cx, name, None)
}

struct KeysBound;
impl gpui_kit::Global for KeysBound {}

/// A Part Studio built from a ui-parity start (tests/ui-parity/starts.json's form), or a fresh one.
fn part_studio_from(cx: &mut TestAppContext, name: &str, start: Option<serde_json::Value>) -> (AnyWindowHandle, Entity<PartStudioView>) {
    part_studio_with(cx, name, |path| match start {
        Some(start) => {
            noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), path, &start).unwrap();
            crate::session::Session::open(path).unwrap()
        }
        None => crate::session::Session::create(path, crate::user_units::new_document()).unwrap(),
    })
}

/// A Part Studio of the document `make` writes and opens at the path it is given (a scratch file of the test's own).
fn part_studio_with(cx: &mut TestAppContext, name: &str, make: impl FnOnce(&std::path::Path) -> crate::session::Session) -> (AnyWindowHandle, Entity<PartStudioView>) {
    // Once per App, as the app does: bound again, a key's action ran once per window opened (a matrix's Enter in a
    // field applied, then accepted).
    cx.update(|cx| {
        if cx.has_global::<KeysBound>() {
            return;
        }
        cx.set_global(KeysBound);
        gpui_kit::init(cx);
        // The app's default key bindings (Esc → Cancel, tool keys), without the user's customizations.
        cx.bind_keys(crate::actions::default_key_bindings());
        // The value box's own keys (the app binds them once per process).
        cx.bind_keys(super::entry_key_bindings());
    });
    crate::part_studio_hooks::register_for_tests();
    // A file of its own each time (docs/TESTS.md): on Windows an earlier window's session still holds the last one
    // open, so it can't be removed and the start would refuse to build over it.
    static OPENED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = OPENED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("noshape-ui-{name}-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    let session = make(&path);
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap().id;
    let gpu = if RENDERING.get() { Gpu::headless_rendering().unwrap() } else { Gpu::headless().unwrap() };
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        // As every app window: its menus (a list row's right-click) draw in it.
        let (w, _) = crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| test_view(doc, tab, gpu, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    (window, view)
}

/// The Part Studio of a test window: its presses quick and its blame uncapped, as the test's events and waits mean them
/// however loaded the runner (Windows CI par-test: 4 test processes on 4 cores, a software GPU).
fn test_view(doc: Entity<DocModel>, tab: noshape_model::document::TabId, gpu: Gpu, window: &mut Window, cx: &mut gpui_kit::Context<PartStudioView>) -> PartStudioView {
    let mut v = PartStudioView::new(doc, tab, gpu, window, cx);
    v.viewport.update(cx, |vp, _| vp.quick_presses = true);
    v.ui.blame_cap = std::time::Duration::from_secs(3600);
    v
}

/// A fresh document's Part Studio in a test window, sketching on Top with `tool`.
fn sketch_with(cx: &mut TestAppContext, name: &str, tool: Tool) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = part_studio(cx, name);
    sketch_in(cx, window, view, tool)
}

/// A new sketch on Top in the test window's Part Studio, with `tool`.
fn sketch_in(cx: &mut TestAppContext, window: AnyWindowHandle, view: Entity<PartStudioView>, tool: Tool) -> (AnyWindowHandle, Entity<PartStudioView>) {
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Plane(DatumPlane::Top)];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    // The window active, as the user's is (focus events need it); the
    // sketch editor comes up with the next frame.
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    sketch_in_tool(cx, window, view, tool)
}

/// `tool` in the open sketch, the canvas focused.
fn sketch_in_tool(cx: &mut TestAppContext, window: AnyWindowHandle, view: Entity<PartStudioView>, tool: Tool) -> (AnyWindowHandle, Entity<PartStudioView>) {
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| v.activate_tool(tool, w, cx));
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    draw(cx, window);
    (window, view)
}

/// How long a test waits for what it waits on (a pick, a frame, a regeneration) before it fails: only for a hang. The
/// waits stop on their condition, never on the machine's speed (Windows release CI v0.4.81 and main 12-02 06:43: loaded
/// runners' software GPUs took longer than the 15 s these waits had).
const HUNG: std::time::Duration = std::time::Duration::from_secs(300);

/// Whether a wait begun at `t` goes on: one past [`HUNG`] is a hang, and the test fails where it waited (12-11: seven
/// tests waited the whole 300 s for what never came, holding the GPU lock, and passed). NOSHAPE_TEST_HUNG_SECS shortens
/// the limit to find such waits.
#[track_caller]
fn waiting(t: std::time::Instant) -> bool {
    static LIMIT: std::sync::OnceLock<std::time::Duration> = std::sync::OnceLock::new();
    let limit = *LIMIT.get_or_init(|| std::env::var("NOSHAPE_TEST_HUNG_SECS").ok().and_then(|s| s.parse().ok()).map_or(HUNG, std::time::Duration::from_secs));
    assert!(t.elapsed() < limit, "waited {limit:?} for what never came: a hang, or a wait for what shouldn't happen");
    true
}

/// A frame (layout, paint: a focused input registers its text handler).
fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

/// Closes every open window, so a test that opens one per case frees each case's GPU targets as it goes.
fn close_windows(cx: &mut TestAppContext) {
    for window in cx.update(|cx| cx.windows()) {
        cx.update_window(window, |_, w, _| w.remove_window()).ok();
    }
    cx.run_until_parked();
}

/// Draws until `done` holds (a regeneration on the background threads), at most 30 s (a loaded land server takes
/// seconds; it returns as soon as `done` holds).
#[track_caller]
fn wait_until(cx: &mut TestAppContext, window: AnyWindowHandle, done: impl Fn(&gpui_kit::App) -> bool) {
    let t = std::time::Instant::now();
    while !cx.update(|cx| done(cx)) && waiting(t) {
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
    }
}

/// A click of the tool at viewport pixel `at` (what the viewport sends for a
/// press and release without a drag).
fn click(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, at: (f64, f64)) {
    let at = DVec2::new(at.0, at.1);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            for ev in [
                ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() },
                ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 },
                ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() },
            ] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        });
    })
    .unwrap();
    draw(cx, window);
}

/// Keys as the user types them (a character key carries its text), a frame
/// after each.
fn keys(cx: &mut TestAppContext, window: AnyWindowHandle, keys: &[&str]) {
    for k in keys {
        let mut ks = Keystroke::parse(k).unwrap();
        if k.chars().count() == 1 {
            ks.key_char = Some(k.to_string());
        } else if *k == "space" {
            ks.key_char = Some(" ".into());
        }
        cx.update_window(window, |_, w, cx| {
            w.dispatch_keystroke(ks, cx);
        })
        .unwrap();
        draw(cx, window);
    }
}

/// The sketch's dimension values (metres), sorted.
fn dimensions(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<f64> {
    cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).expect("sketching");
        let mut v: Vec<f64> = data.sketch.constraints().filter(|c| c.driving).filter_map(|c| c.value()).collect();
        v.sort_by(f64::total_cmp);
        v
    })
}

fn near(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

/// OTF-FIRST-KEY: Line, click, click, `5` `0` Enter: the value box takes the
/// typed digits from the first key, and Enter makes a 50 mm dimension (the
/// first digit used to come up selected, so `0` replaced it).
#[gpui::test]
fn line_value_box_takes_the_first_key(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "line", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["5", "0", "enter"]);
    assert!(near(&dimensions(cx, &view), &[0.05]), "{:?}", dimensions(cx, &view));
}

/// Live ta466-line-dragback: a press on the live Line chain's end dragged away and released places nothing; the next
/// click draws a straight line, no tangent arc.
#[gpui::test]
fn a_drag_from_the_live_chain_end_then_a_click_draws_a_line(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "line-dragback", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (580., 400.));
    drag(cx, window, &view, (580., 400.), (620., 360.), 20);
    click(cx, window, &view, (660., 360.));
    let kinds = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        [noshape_sketch::EntityKind::Line, noshape_sketch::EntityKind::Arc].map(|k| d.sketch.entities().filter(|e| e.kind() == k && !e.construction).count())
    });
    assert_eq!(kinds, [2, 0], "lines, arcs");
}

/// ui-parity ta466-line-dragback s17-s25 with real events, as the runner sends them: the pointer rests on the chain end,
/// a press there, 20 moves with the button down, a hold, the release apart, then a click further on: live draws a line.
#[gpui::test]
fn a_held_drag_from_the_chain_end_then_a_click_draws_a_line_with_real_events(cx: &mut TestAppContext) {
    let Some(_gpu) = feel::gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "line-dragback-real", Tool::Line);
    let pointer = feel::Pointer::new(cx, window, &view);
    let (a, b, c, d) = (DVec2::new(500., 400.), DVec2::new(580., 400.), DVec2::new(620., 360.), DVec2::new(660., 360.));
    for p in [a, b] {
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
    }
    pointer.move_to(cx, &view, b);
    let button = gpui_kit::MouseButton::Left;
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(pointer.window_point(cx, b), button, Modifiers::default());
    for k in 1..=20 {
        let at = b + (c - b) * (k as f64 / 20.0);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(pointer.window_point(cx, at), Some(button), Modifiers::default());
        pointer.frames(cx, &view);
    }
    pointer.settle(cx, &view);
    let held = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.tangent_mode, ed.tool)));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(pointer.window_point(cx, c), button, Modifiers::default());
    pointer.settle(cx, &view);
    let released = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.tangent_mode, ed.tool)));
    pointer.move_to(cx, &view, d);
    let moved = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.tangent_mode, ed.tool)));
    pointer.click(cx, &view, d);
    let kinds = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        [noshape_sketch::EntityKind::Line, noshape_sketch::EntityKind::Arc].map(|k| d.sketch.entities().filter(|e| e.kind() == k && !e.construction).count())
    });
    assert_eq!(kinds, [2, 0], "lines, arcs (tangent, tool: held {held:?}, released {released:?}, moved {moved:?})");
}

/// Live2 11-17 value-box: mid-chain a digit opens the value box on the last finished segment (never the rubber band);
/// Enter dimensions it and the chain goes on from its moved end; a digit after that, or Tab with no box, opens
/// nothing; Esc in the box closes it with no dimension, the tool on; a canvas click drops the value and places the next
/// point; "1abc" Enter keeps the box open; a circle's box only once the circle is finished.
#[gpui::test]
fn value_boxes_mid_chain_as_lives(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "value-box-chain", Tool::Line);
    let open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_ref().is_some_and(|u| u.otf_input.is_some()));
    let lines = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let mut v: Vec<(noshape_sketch::EntityId, f64)> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| Some((e.id, d.sketch.curve(e.id)?.length()))).collect();
        v.sort_by_key(|x| x.0);
        v
    });
    let lengths = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.constraints().filter_map(|c| match c.kind { noshape_sketch::ConstraintKind::Length { curve, value } => Some((curve, value)), _ => None }).collect::<Vec<_>>()
    });
    let pointer = |cx: &mut TestAppContext, at: (f64, f64)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: DVec2::new(at.0, at.1), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    click(cx, window, &view, (400., 400.));
    click(cx, window, &view, (520., 400.));
    click(cx, window, &view, (520., 320.));
    pointer(cx, (560., 300.));
    keys(cx, window, &["tab"]);
    assert!(!open(cx), "Tab with no box: nothing");
    keys(cx, window, &["2", "5"]);
    assert!(open(cx), "a digit opens the box");
    keys(cx, window, &["enter"]);
    let segs = lines(cx);
    assert_eq!(segs.len(), 2, "two segments, the rubber band none: {segs:?}");
    let dims = lengths(cx);
    assert!(dims.len() == 1 && dims[0].0 == segs[1].0 && (dims[0].1 - 0.025).abs() < 1e-9, "LENGTH 25 mm on the last finished segment: {dims:?} {segs:?}");
    assert!((segs[1].1 - 0.025).abs() < 1e-9, "the segment resized: {segs:?}");
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Line)), "the tool on");
    keys(cx, window, &["3"]);
    assert!(!open(cx), "a digit after Enter opens nothing");
    // Esc in an open box, then a canvas click with one open (one Esc ends Line: the tool armed again).
    let line_tool = |cx: &mut TestAppContext| {
        keys(cx, window, &["escape"]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
        draw(cx, window);
    };
    line_tool(cx);
    click(cx, window, &view, (400., 500.));
    click(cx, window, &view, (520., 500.));
    keys(cx, window, &["7"]);
    assert!(open(cx), "a new segment's box opens");
    keys(cx, window, &["escape"]);
    assert!(!open(cx) && lengths(cx).len() == 1, "Esc: box gone, no dimension");
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Line)), "Esc in the box keeps the tool");
    line_tool(cx);
    click(cx, window, &view, (400., 560.));
    click(cx, window, &view, (520., 560.));
    let n = lines(cx).len();
    keys(cx, window, &["7"]);
    click(cx, window, &view, (520., 620.));
    assert_eq!((open(cx), lengths(cx).len(), lines(cx).len()), (false, 1, n + 1), "a canvas click drops the value and places the next point (box, lengths, lines)");
    keys(cx, window, &["8"]);
    keys(cx, window, &["a", "b", "c", "enter"]);
    let tip = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_ref().and_then(|u| u.otf_error.clone()));
    let quiet = cx.update(|cx| view.read(cx).message.is_none());
    assert!(open(cx) && lengths(cx).len() == 1 && quiet, "\"8abc\" Enter: the box stays, no dimension, no message");
    assert!(tip(cx).is_some(), "drawn invalid");
    // Live value-box-look-1123: all selected again after the Enter (the keys replace it); typing leaves it invalid, only
    // the next Enter decides again; the hover says why.
    keys(cx, window, &["a", "b", "c", "enter"]);
    assert_eq!(tip(cx).as_deref(), Some("Enter a valid expression."), "\"abc\" Enter");
    keys(cx, window, &["5", "+"]);
    assert_eq!(tip(cx).as_deref(), Some("Enter a valid expression."), "still invalid while typing");
    keys(cx, window, &["enter"]);
    assert_eq!(tip(cx).as_deref(), Some("Syntax error in expression."), "\"5+\" Enter");
    keys(cx, window, &["-", "3", "enter"]);
    assert_eq!(tip(cx).as_deref(), Some("Enter a value between 0 and 1000000. Current value is -3."), "\"-3\" Enter: the line length box refuses");
}

/// SKETCH-UNDO-REDO-STATE (live 11-02, qa's t-skundo): the sketch toolbar's
/// Undo and Redo follow the sketch's own history: both off on entering it;
/// after a line Undo on, Redo off; after undoing it Undo off, Redo on; after
/// redoing it Undo on, Redo off.
#[gpui::test]
fn sketch_undo_and_redo_follow_its_history(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-undo", Tool::Line);
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).draft_history_state());
    assert_eq!(state(cx), (false, false));
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx), (true, false));
    let step = |cx: &mut TestAppContext, redo: bool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(redo, w, cx))).unwrap();
        draw(cx, window);
    };
    step(cx, false);
    assert_eq!(state(cx), (false, true));
    step(cx, true);
    assert_eq!(state(cx), (true, false));
}

/// Live psui/everyday-1125 undo scope: after ✓ one Ctrl+Z takes the whole sketch and a second does nothing (its own steps
/// aren't on the stack), Ctrl+Y brings it back once; a re-entered sketch starts with nothing to undo, and that whole edit
/// is one step.
#[gpui::test]
fn a_finished_sketch_is_one_undo_step_and_a_reentered_one_starts_empty(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-undo-scope", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let curves = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.sketches.iter().map(|s| s.curves.len()).sum::<usize>());
    let features = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map_or(0, |s| s.features.len()));
    let (n, lines) = (features(cx), curves(cx));
    assert_eq!(lines, 1);
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let settle = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    };
    let history = |cx: &mut TestAppContext| doc.read_with(cx, |d, _| d.session.store.history(d.session.branch).unwrap().iter().take(4).map(|m| m.description.clone()).collect::<Vec<_>>());
    let undo = |cx: &mut TestAppContext| {
        doc.update(cx, |d, cx| d.undo(cx));
        settle(cx);
    };
    let steps = history(cx);
    undo(cx);
    assert_eq!(features(cx), n - 1, "one undo takes the whole sketch: {steps:?}");
    undo(cx);
    assert_eq!(features(cx), n - 1, "its own steps aren't on the stack");
    doc.update(cx, |d, cx| d.redo(cx));
    settle(cx);
    assert_eq!((features(cx), curves(cx)), (n, 1));
    assert!(!cx.update(|cx| doc.read(cx).can_redo()), "a second redo has nothing");
    let sketch = cx.update(|cx| view.read(cx).display.sketches[0].feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    settle(cx);
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "a re-entered sketch has nothing to undo");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    click(cx, window, &view, (700., 400.));
    click(cx, window, &view, (760., 330.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    settle(cx);
    assert_eq!(curves(cx), 2);
    undo(cx);
    assert_eq!((features(cx), curves(cx)), (n, 1), "the whole edit is one step");
}

/// Live sketch-drag-1125 (qa SKETCH-DRAG): a re-edited sketch's rectangle corner pressed and moved 2 px stays put; past
/// 3 px it follows the pointer, the region fills hidden until the release; no constraint added; in the sketch one
/// Ctrl+Z takes one drag back and Ctrl+Y redoes it; after ✓ one Ctrl+Z reverts the whole edit (both drags).
#[gpui::test]
fn sketch_drags_hide_the_fills_and_undo_one_at_a_time_as_live(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-drag-undo", Tool::CornerRect);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (600., 340.));
    keys(cx, window, &["escape"]);
    let finish = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    };
    finish(cx);
    let sketch = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    // (the points, rounded to µm, and the constraint count of the open sketch, or of the stored one once closed)
    let summary = |sk: &noshape_sketch::Sketch| {
        let mut pts: Vec<[i64; 2]> = sk.entities().filter_map(|e| sk.point(e.id)).map(|p| [(p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64]).collect();
        pts.sort();
        (pts, sk.constraints().count())
    };
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        if let Some(d) = v.sketch_data(cx) {
            return Some(summary(&d.sketch));
        }
        match v.studio(cx)?.features.iter().find(|f| f.id == sketch)?.params.get("sketch") {
            Some(noshape_model::ParamValue::Sketch(d)) => Some(summary(&d.sketch)),
            _ => None,
        }
    });
    let start = state(cx).expect("the sketch");
    drag(cx, window, &view, (600., 340.), (602., 340.), 2);
    assert_eq!(state(cx), Some(start.clone()), "2 px: nothing moves");
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    let fills_hidden = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).opts.sketch_dragging);
    event(cx, ViewportEvent::PointerMove { position: DVec2::new(600., 340.), modifiers: Modifiers::default() });
    // (Lit under the pointer, as the GPU's pick in the app.)
    let lit = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let line = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        Reference::SketchEntity { sketch: v.sketch.as_ref().unwrap().feature, entity: line.0 }
    });
    cx.update(|cx| view.update(cx, |v, _| v.hover = Some(lit)));
    assert!(!cx.update(|cx| view.read(cx).highlighted_hover(cx).is_empty()), "lit before the press");
    event(cx, ViewportEvent::ToolDown { position: DVec2::new(600., 340.), modifiers: Modifiers::default(), click_count: 1 });
    event(cx, ViewportEvent::ToolDrag { position: DVec2::new(610., 335.) });
    event(cx, ViewportEvent::ToolDrag { position: DVec2::new(620., 330.) });
    assert!(fills_hidden(cx), "the fills hidden while the corner is dragged");
    assert!(cx.update(|cx| view.read(cx).highlighted_hover(cx).is_empty()), "no hover orange while dragging");
    event(cx, ViewportEvent::ToolUp { position: DVec2::new(620., 330.), modifiers: Modifiers::default() });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(!fills_hidden(cx), "back on release");
    let one = state(cx).expect("the sketch");
    assert!(one.0 != start.0 && one.1 == start.1, "the corner moved, no constraint added");
    drag(cx, window, &view, (500., 400.), (480., 420.), 4);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let two = state(cx).expect("the sketch");
    assert!(two.0 != one.0 && two.1 == start.1, "the second drag");
    let step = |cx: &mut TestAppContext, redo: bool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(redo, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    step(cx, false);
    assert_eq!(state(cx), Some(one.clone()), "Ctrl+Z takes one drag back");
    step(cx, true);
    assert_eq!(state(cx), Some(two.clone()), "Ctrl+Y redoes it");
    finish(cx);
    assert_eq!(state(cx), Some(two), "both drags kept");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(state(cx), Some(start), "after ✓ one Ctrl+Z reverts the whole edit");
}

/// Live te151-split-arc-plain: a split arc's two pieces list the shared end and the arcs' COINCIDENT, not the centre
/// they share in our model.
#[gpui::test]
fn a_split_arc_lists_two_coincidents(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-split-arc", Tool::Select);
    cx.update(|cx| view.update(cx, |v, cx| {
        let dialog = v.edit.as_ref().unwrap().dialog.clone();
        dialog.update(cx, |d, _| {
            let sk = &mut d.sketch_data_mut().unwrap().sketch;
            let arc = sk.add_arc_angles(DVec2::new(0.01, -0.005), 0.011, 0.5, 2.6);
            sk.split(arc, DVec2::new(0.003, 0.004)).unwrap();
        });
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let constraints: Vec<&str> = st["sketch"]["constraints"].as_array().map(|c| c.iter().filter_map(|c| c.as_str()).collect()).unwrap_or_default();
    assert_eq!(constraints, vec!["COINCIDENT", "COINCIDENT"], "{}", st["sketch"]);
}

/// Live sk34-drag-corner-defined s60: a re-edited sketch's defined corner (here every corner fixed), dragged and let go,
/// is no step: Undo stays off.
#[gpui::test]
fn a_held_corner_dragged_and_let_go_leaves_undo_off(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-drag-held", Tool::CornerRect);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (600., 340.));
    keys(cx, window, &["escape"]);
    cx.update(|cx| view.update(cx, |v, cx| {
        let dialog = v.edit.as_ref().unwrap().dialog.clone();
        dialog.update(cx, |d, _| {
            let data = d.sketch_data_mut().unwrap();
            let corners: Vec<_> = data.sketch.entities().filter(|e| data.sketch.point(e.id).is_some()).map(|e| e.id).collect();
            for c in corners {
                data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: c }).unwrap();
            }
        });
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    let sketch = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    assert!(!cx.update(|cx| view.read(cx).draft_history_state().0), "Undo off as the sketch opens");
    drag(cx, window, &view, (600., 340.), (640., 300.), 6);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(!cx.update(|cx| view.read(cx).draft_history_state().0), "the held corner's drag is no step");
}

/// Live sk34-origin-distance-then-width s25: in a re-edited sketch the Dimension tool's picks, the Origin and then a
/// rectangle's corner, are no step: Undo stays off until the dimension is placed.
#[gpui::test]
fn a_dimensions_picks_of_the_origin_and_a_corner_leave_undo_off(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-dim-origin-undo", Tool::CornerRect);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, 0.01, 0.02), at(cx, 0.04, 0.03));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    let sketch = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    // (what changed in the draft since the last step: its sketch's keys that differ)
    let changed = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let e = v.edit.as_ref().unwrap();
        let (x, y) = (serde_json::to_value(&e.history.undo.last().unwrap_or(&e.history.last).params).unwrap(), serde_json::to_value(&e.dialog.read(cx).feature.params).unwrap());
        let (x, y) = (x.to_string(), y.to_string());
        let n = x.chars().zip(y.chars()).take_while(|(a, b)| a == b).count();
        (v.draft_history_state().0, y.chars().skip(n.saturating_sub(80)).take(200).collect::<String>())
    });
    let origin = at(cx, 0.0, 0.0);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (vp, at) = (v.viewport.clone(), DVec2::new(origin.0, origin.1));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
            v.hover = Some(Reference::Origin);
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let one = changed(cx);
    assert!(!one.0, "Undo on after the Origin's pick: {}", one.1);
    click(cx, window, &view, a);
    let two = changed(cx);
    assert!(!two.0, "Undo on after the corner's pick: {}", two.1);
}

/// Live sketch-gaps2 / 3: a linear pattern's "3x" and spacing labels are 16 px text on opaque boxes about 30 × 28 and
/// 30 × 26 px; as a dimension's label (live 11-04), a click picks one (orange, no box), a double-click opens its box.
#[gpui::test]
fn pattern_labels_pick_on_a_click_and_open_on_a_double_click_as_live(cx: &mut TestAppContext) {
    use crate::sketch_mode::PatternHandle as H;
    let (window, view) = sketch_with(cx, "sk-pattern-labels", Tool::Circle);
    click(cx, window, &view, (600., 400.));
    click(cx, window, &view, (615., 400.));
    keys(cx, window, &["escape"]);
    let circle = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).expect("the sketch");
        d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle).map(|e| e.id).expect("the circle")
    });
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![circle]));
    sketch_in_tool(cx, window, view.clone(), Tool::LinearPattern);
    let bounds = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel).unwrap_or_else(|| panic!("{sel}"));
    let (count, spacing) = (bounds(cx, "sk-count-LinearCount"), bounds(cx, "sk-spacing-LinearStep"));
    let size = |b: Bounds<gpui_kit::Pixels>| (f32::from(b.size.width), f32::from(b.size.height));
    let ((cw, ch), (sw, sh)) = (size(count), size(spacing));
    assert!(ch == 28. && (26. ..=34.).contains(&cw), "3x box {cw} × {ch} (live 30-31 × 28-29)");
    assert!(sh == 26. && (26. ..=34.).contains(&sw), "spacing box {sw} × {sh} (live ~30 × 26)");
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_ref().map(|u| (u.pattern_label_picked, u.count_edit.as_ref().map(|e| e.0))));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(count.center(), Modifiers::default());
    draw(cx, window);
    assert_eq!(state(cx), Some((Some(H::LinearCount), None)), "a click picks the label, no box");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: count.center(), modifiers: Modifiers::default(), click_count: 2, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: count.center(), modifiers: Modifiers::default(), click_count: 2 });
    draw(cx, window);
    assert_eq!(state(cx), Some((None, Some(H::LinearCount))), "a double-click opens its box");
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().map(|e| e.tool)), Some(Tool::LinearPattern), "the pattern still open");
    // Live sk38-linear-count-typed s29-s34: no selection while the box is open, the seed again after Enter.
    let selected = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["selection"]["count"].clone()).unwrap();
    let related = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["features"]["rows"][0]["related"].clone()).unwrap();
    assert_eq!(selected(cx), serde_json::json!(0), "none while the box is open");
    assert_eq!(related(cx), serde_json::json!(false), "the sketch's row unlit while the box is open");
    let measured = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"]["readout"][0]["name"].clone()).unwrap();
    assert_eq!(measured(cx), serde_json::Value::Null, "no readout while the box is open (live sk38-linear-count-typed s28-s32)");
    keys(cx, window, &["4", "enter"]);
    assert_eq!(selected(cx), serde_json::json!(1), "the seed after Enter");
    assert_eq!(related(cx), serde_json::json!(true), "the row lit again");
    assert_eq!(measured(cx), serde_json::json!("Diameter"), "the seed's Diameter again after Enter (s33)");
}

/// Live sk39-polygon-count-label-6 s32-s37: a finished polygon shows its "44x" label with no tool on; a double-click
/// opens its box with "44", and 6 entered makes it a hexagon (ours: polygons had no count label).
#[gpui::test]
fn a_finished_polygons_count_label_retypes_its_sides(cx: &mut TestAppContext) {
    use crate::sketch_mode::PatternHandle as H;
    let (window, view) = sketch_with(cx, "sk-polygon-count-label", Tool::Polygon);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().polygon_sides = 44));
    click(cx, window, &view, (600., 400.));
    click(cx, window, &view, (680., 400.));
    keys(cx, window, &["enter", "escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let sides = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.construction).count()));
    assert_eq!(sides(cx), 44);
    let label = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("sk-pattern-1-CircularCount").expect("the 44x label with no tool on");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: label.center(), modifiers: Modifiers::default(), click_count: 2, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: label.center(), modifiers: Modifiers::default(), click_count: 2 });
    draw(cx, window);
    let open = cx.update(|cx| view.read(cx).ui_ref().and_then(|u| Some((u.count_edit.as_ref()?.0, u.finished_edit, u.count_edit.as_ref()?.1.read(cx).value().to_string()))));
    assert_eq!(open, Some((H::CircularCount, Some(1), "44".to_string())), "a double-click opens the count's box");
    keys(cx, window, &["secondary-a", "6", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(sides(cx), 6, "a hexagon");
    let ed = cx.update(|cx| view.read(cx).sketch.as_ref().map(|e| (e.tool, e.selection.len(), e.polygon_sides)));
    assert_eq!(ed, Some((Tool::Select, 0, 44)), "no tool on, nothing selected, the tool's count kept");
}

/// Live sk38-linear-count-edit-later s43-s48: a finished pattern keeps its "3x" label with no tool on; a double-click
/// opens its box with "3" in it, and 5 entered patterns it again: five circles, no tool, nothing selected.
#[gpui::test]
fn a_finished_patterns_count_label_retypes_its_count(cx: &mut TestAppContext) {
    use crate::sketch_mode::PatternHandle as H;
    let (window, view) = sketch_with(cx, "sk-pattern-edit-later", Tool::Circle);
    click(cx, window, &view, (600., 400.));
    click(cx, window, &view, (615., 400.));
    keys(cx, window, &["escape"]);
    let circles = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Circle).count()));
    let circle = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).expect("the sketch");
        d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle).map(|e| e.id).expect("the circle")
    });
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![circle]));
    sketch_in_tool(cx, window, view.clone(), Tool::LinearPattern);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let out = v.with_sketch(cx, |ed, d| ed.apply_pattern(d)).expect("the editor");
            v.apply_outcome(out, w, cx);
            let ed = v.sketch.as_mut().unwrap();
            ed.selection.clear();
            ed.set_tool(Tool::Select);
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(circles(cx), 3);
    let label = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("sk-pattern-1-LinearCount").expect("the 3x label with no tool on");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: label.center(), modifiers: Modifiers::default(), click_count: 2, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: label.center(), modifiers: Modifiers::default(), click_count: 2 });
    draw(cx, window);
    let open = cx.update(|cx| view.read(cx).ui_ref().and_then(|u| Some((u.count_edit.as_ref()?.0, u.finished_edit, u.count_edit.as_ref()?.1.read(cx).value().to_string()))));
    assert_eq!(open, Some((H::LinearCount, Some(1), "3".to_string())), "a double-click opens the count's box");
    keys(cx, window, &["5", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(circles(cx), 5, "patterned again with 5");
    let ed = cx.update(|cx| view.read(cx).sketch.as_ref().map(|e| (e.tool, e.selection.len())));
    assert_eq!(ed, Some((Tool::Select, 0)), "no tool on, nothing selected");
    // Live sk38-linear-spacing-edit-later s43-s48: the spacing's box lists "mm", "max(", "min(" for "10 mm"; Enter
    // takes the typed text.
    draw(cx, window);
    let label = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("sk-pattern-1-LinearStep").expect("the spacing label");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: label.center(), modifiers: Modifiers::default(), click_count: 2, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: label.center(), modifiers: Modifiers::default(), click_count: 2 });
    draw(cx, window);
    keys(cx, window, &["secondary-a", "1", "0", "space", "m", "m"]);
    let list = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["list"].clone()).unwrap();
    assert_eq!(list(cx)["rows"], serde_json::json!(["mm", "max(", "min("]), "the autofill list");
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(list(cx), serde_json::Value::Null, "the list closed");
    let spacing = cx.update(|cx| view.read(cx).sketch_data(cx).and_then(|d| d.patterns.first().map(|p| p.distance)));
    assert!(spacing.is_some_and(|d| (d - 0.01).abs() < 1e-12), "{spacing:?}");
}

/// Live everyday-1125: a circle copied in Sketch 1 (Top) and pasted with Ctrl+V in Sketch 2 (Front) lands centred on
/// the pointer in Sketch 2's plane with its radius, no constraint added; Ctrl+V outside a sketch does nothing.
#[gpui::test]
fn a_circle_pastes_into_another_sketch_under_the_pointer(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-paste-across", Tool::Circle);
    click(cx, window, &view, (600., 400.));
    click(cx, window, &view, (640., 400.));
    keys(cx, window, &["escape"]);
    // (the newest circle's centre and radius, the sketch's constraints)
    let circle = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx)?;
        let c = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Circle).max_by_key(|e| e.id.0)?;
        let centre = d.sketch.point(d.sketch.entity(c.id)?.center()?)?;
        Some((c.id, centre, d.sketch.curve(c.id)?.length() / std::f64::consts::TAU, d.sketch.constraints().count()))
    });
    let (id, _, r, _) = circle(cx).expect("the circle");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![id]));
    keys(cx, window, &["secondary-c"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    let features = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.len());
    let before = features(cx);
    keys(cx, window, &["secondary-v"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(features(cx), before, "Ctrl+V outside a sketch does nothing");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Plane(DatumPlane::Front)];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let c = clock.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || c.get())));
    sketch_in_tool(cx, window, view.clone(), Tool::Select);
    keys(cx, window, &["n"]);
    for _ in 0..20 {
        clock.set(clock.get() + std::time::Duration::from_millis(100));
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        draw(cx, window);
    }
    let at = DVec2::new(650., 420.);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    keys(cx, window, &["secondary-v"]);
    let pointer = cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.cursor)).expect("the pointer on Front");
    let (_, centre, radius, constraints) = circle(cx).expect("the circle pasted in Sketch 2");
    assert!(centre.distance(pointer) < 1e-9 && (radius - r).abs() < 1e-9, "centred on the pointer {pointer:?}: {centre:?}, r {radius} (copied {r})");
    assert_eq!(constraints, 0, "no constraint added");
}

/// Live sh419-edit-plane-top-face s11: in the sketch, its plane field clicked, then another plane picked: the field
/// takes it and lets go (defocusFilledSketchPlaneQLV), after the sketch moves to the new plane too.
#[gpui::test]
fn a_plane_picked_into_the_shown_sketch_plane_field_lets_it_go(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "sk-plane-repick-go");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Plane(DatumPlane::Top)];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Sketch dialog").dialog.clone());
    // The field clicked: its list has the keyboard.
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("sketchPlane");
        d.plane_shows_focus = true;
        w.focus(&d.tab_stop_handle("q:sketchPlane").expect("the plane field's Tab stop"), cx);
    }))
    .unwrap();
    draw(cx, window);
    let field = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| {
        let st = dialog.read(cx).ui_state(w, cx);
        st["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Sketch plane").map(|f| (f["items"].clone(), f["active"].clone())).unwrap()
    }).unwrap();
    assert_eq!(field(cx), (serde_json::json!(["Top plane"]), serde_json::json!(true)));
    cx.update(|cx| dialog.update(cx, |d, cx| d.add_pick(Reference::Plane(DatumPlane::Front), cx)));
    assert_eq!(field(cx), (serde_json::json!(["Front plane"]), serde_json::json!(false)), "at the pick");
    draw(cx, window);
    assert_eq!(field(cx), (serde_json::json!(["Front plane"]), serde_json::json!(false)), "drawn, its list no longer focused");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(field(cx), (serde_json::json!(["Front plane"]), serde_json::json!(false)), "once the sketch is on Front");
}

/// Live cp465-paste-constraints s60: Ctrl+V with the pointer over the feature list pastes the copy centred where the
/// pointer last was over the graphics (its runner's second of three moves there), not where it projects on the plane.
#[gpui::test]
fn a_paste_with_the_pointer_over_the_feature_list_lands_where_it_last_was_over_the_graphics(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-paste-list", Tool::Circle);
    click(cx, window, &view, (600., 400.));
    click(cx, window, &view, (640., 400.));
    keys(cx, window, &["escape"]);
    let newest = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx)?;
        let c = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Circle).max_by_key(|e| e.id.0)?;
        Some((c.id, d.sketch.point(d.sketch.entity(c.id)?.center()?)?))
    });
    let (id, centre) = newest(cx).expect("the circle");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![id]));
    keys(cx, window, &["secondary-c"]);
    let list = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("feature-list").expect("the feature list");
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let (from, to) = (gpui_kit::point(origin.x + px(640.), origin.y + px(300.)), gpui_kit::point(list.origin.x + px(40.), list.center().y));
    let last = from + (to - from) * (2. / 3.);
    assert!(last.x > origin.x, "the second move is over the graphics");
    for p in [from, last, to] {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
    }
    draw(cx, window);
    keys(cx, window, &["secondary-v"]);
    let (pasted, at) = newest(cx).expect("the pasted circle");
    assert_ne!(pasted, id, "a copy pasted");
    // The second move's place, on the plane.
    let (last, px_mm) = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        let q = DVec2::new(f64::from(f32::from(last.x - vp.origin().x)), f64::from(f32::from(last.y - vp.origin().y)));
        let ed = view.read(cx).sketch.as_ref().unwrap();
        let on = |q: DVec2| { let (o, d) = vp.ray(q); ed.plane_point(o, d).unwrap() };
        (on(q), (on(q + DVec2::X) - on(q)).length())
    });
    assert!((at - last).length() <= 2.0 * px_mm && (at - centre).length() > 1e-6, "where the pointer last was over the graphics {last:?}: {at:?}");
}

/// Live 1853: a sketch started with no plane, Top then picked: picking the
/// plane is an undo step (Undo on), and Undo past the line un-picks it (the
/// plane field empty again, out of the sketch editor).
#[gpui::test]
fn picking_the_sketch_plane_is_an_undo_step(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "sk-undo-plane");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection.clear();
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).draft_history_state());
    assert_eq!(state(cx), (false, false));
    let focus = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let d = view.read(cx).edit.as_ref().unwrap().dialog.read(cx);
            (d.focused_control(w, cx), d.ui_focus(w, cx).and_then(|f| f["label"].as_str().map(str::to_string)))
        })
        .unwrap()
    };
    // Just opened, the plane field shows no focus (live ce438-sketch-plane-repick s1).
    assert_eq!(focus(cx).1, None, "focus label of a new Sketch");
    cx.update_window(window, |_, _, cx| {
        let dialog = view.read(cx).edit.as_ref().unwrap().dialog.clone();
        dialog.update(cx, |d, cx| d.add_pick(Reference::Plane(DatumPlane::Top), cx));
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    assert_eq!(state(cx), (true, false));
    // The plane field clicked: its plane is the selection until a pick (live sh419-edit-plane-front s4).
    let selection = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["selection"].clone()).unwrap();
    let was_active = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.read(cx).active_query.clone());
    let set_shown = |cx: &mut TestAppContext, on: bool| {
        cx.update_window(window, |_, _, cx| {
            let dialog = view.read(cx).edit.as_ref().unwrap().dialog.clone();
            dialog.update(cx, |d, _| {
                d.active_query = if on { Some("sketchPlane".into()) } else { was_active.clone() };
                d.plane_shows_focus = on;
            });
        })
        .unwrap();
    };
    set_shown(cx, true);
    let s = selection(cx);
    assert_eq!((s["count"].clone(), s["items"][0]["kind"].clone()), (serde_json::json!(1), serde_json::json!("PLANE")), "{s}");
    set_shown(cx, false);
    assert_eq!(selection(cx)["count"], 0, "the sketch's own selection otherwise");
    // (A click's pick may leave no field active: the undo below makes the emptied one active again.)
    cx.update_window(window, |_, _, cx| view.read(cx).edit.as_ref().unwrap().dialog.clone().update(cx, |d, _| d.active_query = None)).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx), (true, false));
    let undo = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(false, w, cx))).unwrap();
        draw(cx, window);
    };
    undo(cx);
    assert_eq!(state(cx), (true, true));
    undo(cx);
    assert_eq!(state(cx), (false, true));
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none());
    assert!(cx.update(|cx| view.read(cx).sketch.is_none()), "the plane is un-picked");
    // The emptied plane field has the keyboard (live ud365-undo-in-sketch-after-ok-feature s30).
    assert_eq!(focus(cx), (Some("q:sketchPlane".to_string()), Some("Sketch plane".to_string())), "(keyboard, focus label)");
    // The sketch's model was reached: its state lists an empty sketch, not the unreached one's nulls (live s30).
    let sketch = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["sketch"].clone();
    assert_eq!(sketch["entities"], serde_json::json!([]), "{sketch}");
}

/// Live 1853 (c): a plane selected before Sketch isn't an undo step.
#[gpui::test]
fn a_preselected_sketch_plane_is_not_an_undo_step(cx: &mut TestAppContext) {
    let (_window, view) = sketch_with(cx, "sk-undo-presel", Tool::Line);
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false));
}

/// Live (sketch-open feel, interaction-feel "Top selected then Shift+S"): a face selected before Sketch opens it on
/// that face, its Sketch plane field "Face of Extrude 1".
#[gpui::test]
fn a_preselected_face_names_the_sketch_plane_field_by_its_feature(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "sk-plane-face", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![v.display.bodies[0].face_refs[0].clone()];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    let items = cx.update_window(window, |_, w, cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).ui_state(w, cx)["fields"][0]["items"].clone())).unwrap();
    assert_eq!(items, Some(serde_json::json!(["Face of Extrude 1"])));
}

/// Live (sketch-entry-1118, interaction-feel "Drawing on a face"): a rectangle drawn on a face is there, solved, in the
/// closing click's frame (live shows a light-blue preview for 0.58 s while its server solves), a corner under that
/// click (the first may snap to the face's edge).
#[gpui::test]
fn a_rectangle_drawn_on_a_face_is_solved_in_the_closing_clicks_frame(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "sk-face-rect", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![v.display.bodies[0].face_refs[0].clone()];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    let (window, view) = sketch_in_tool(cx, window, view, Tool::CornerRect);
    let frame = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().frame);
    assert!(frame.origin.z.abs() > 1e-6 || frame.normal.z.abs() < 0.5, "the sketch is on the face, not Top: {frame:?}");
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    let corners = cx.update(|cx| {
        let v = view.read(cx);
        let (vp, data) = (v.viewport.read(cx), v.sketch_data(cx).unwrap());
        let lines = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count();
        let points: Vec<DVec2> = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).filter_map(|e| data.sketch.point(e.id)).map(|q| vp.project(frame.to_world(q)).unwrap()).collect();
        (lines, points, v.pending.is_none())
    });
    assert_eq!(corners.0, 4, "four lines");
    assert!(corners.2, "nothing waits on a regeneration");
    let at = DVec2::new(650., 400.);
    assert!(corners.1.iter().any(|p| p.distance(at) < 1.0), "a corner under the closing click: {:?}", corners.1);
}

/// Live (sketch-open feel, interaction-feel "A new sketch changes nothing on screen"): a new sketch on Top beside the
/// block hides, greys and isolates nothing, and the view stays where it was.
#[gpui::test]
fn a_new_sketch_changes_nothing_on_screen(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "sk-open-still", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    draw(cx, window);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        (v.viewport.read(cx).camera, v.display.bodies.iter().map(|b| (b.hidden, b.color)).collect::<Vec<_>>(), v.ui.isolate.is_some())
    });
    let before = shown(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Plane(DatumPlane::Top)];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    draw(cx, window);
    assert_eq!(shown(cx), before);
}

/// The Origin's hidden stand-in (made when a line's first click snaps to the
/// origin) isn't an undo step: live's Undo stays off after that click and an
/// Escape; a drawn line still is a step.
#[gpui::test]
fn the_origins_hidden_point_is_not_an_undo_step(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (_window, view) = sketch_with(cx, "sk-undo-origin", Tool::Line);
    let f = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.read(cx).feature.clone());
    let mut history = super::super::DraftHistory::new(&f);
    let with = |f: &noshape_model::Feature, edit: &dyn Fn(&mut noshape_model::sketch_feature::SketchData)| {
        let mut g = f.clone();
        if let Some(ParamValue::Sketch(d)) = g.params.get("sketch").cloned() {
            let mut d = d;
            edit(std::sync::Arc::make_mut(&mut d));
            g.params.set("sketch", ParamValue::Sketch(d));
        }
        g
    };
    let hidden = with(&f, &|d| {
        crate::sketch_mode::origin_point(&mut d.sketch);
    });
    assert!(!history.checkpoint(&hidden));
    assert_eq!(history.can(), (false, false));
    let line = with(&hidden, &|d| {
        d.sketch.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.03, 0.0));
    });
    assert!(history.checkpoint(&line));
    assert_eq!(history.can(), (true, false));
}

/// `=#len` in a Line's value box (a Variable `len` = 42 mm before the
/// sketch): Enter makes a 42 mm dimension driven by the variable.
#[gpui::test]
fn line_value_box_takes_a_variable(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "line-var");
    cx.update(|cx| {
        let (doc, tab) = { let v = view.read(cx); (v.doc.clone(), v.tab) };
        doc.update(cx, |d, cx| {
            let units = d.session.doc.settings.units;
            d.edit_studio(tab, "Variable", cx, |ps| {
                let mut f = ps.new_feature("assignVariable", &units).unwrap();
                f.params.set("name", noshape_model::ParamValue::Text("len".into()));
                f.params.set("variableType", noshape_model::ParamValue::Enum("LENGTH".into()));
                f.params.set("lengthValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("42 mm")));
                ps.features.push(f);
            });
        });
    });
    draw(cx, window);
    sketch_in(cx, window, view.clone(), Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["=", "#", "l", "e", "n", "enter"]);
    assert!(near(&dimensions(cx, &view), &[0.042]), "{:?}", dimensions(cx, &view));
}

/// OTF-FIRST-KEY: corner rectangle, `30` Enter `20` Enter: 30 × 20 (the
/// width's first key used to be lost, and `20` went to the width).
#[gpui::test]
fn rectangle_value_boxes_take_width_then_height(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "rect", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    keys(cx, window, &["3", "0", "enter"]);
    let focus = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"]["kind"].clone()).unwrap();
    assert_eq!(focus, "none", "the height box waits on the canvas until typed into (live)");
    keys(cx, window, &["2", "0", "enter"]);
    assert!(near(&dimensions(cx, &view), &[0.02, 0.03]), "{:?}", dimensions(cx, &view));
}

/// SKETCH-F-FIT (live request 1583): F in a sketch frames what is shown
/// (planes, origin, the sketch) as after ✓, over the whole canvas: the Sketch
/// dialog keeps no inset.
#[gpui::test]
fn zoom_fit_in_a_sketch_frames_as_outside(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "fit", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    keys(cx, window, &["3", "0", "enter", "2", "0", "enter"]);
    let (lo, hi) = cx.update(|cx| view.read(cx).zoom_fit_bounds()).unwrap();
    assert!(hi.x - lo.x > 0.1 && lo.x <= 0.0 && hi.x >= 0.0, "planes and origin in: {lo} {hi}");
    assert_eq!(cx.update(|cx| view.read(cx).fit_inset_left()), 0.0);
}

/// Tab in a rectangle's value box (live, behaviours "skasm (2026-10-28)
/// sketch value boxes: Tab"): inside the typed width it applies nothing and
/// stays, the value selected with its unit, so 30 Tab 20 Enter makes the
/// width 20 and no height; with nothing typed it makes the height box the
/// active one.
#[gpui::test]
fn rectangle_value_boxes_tab_as_live(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "rect-tab", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    keys(cx, window, &["3", "0", "tab", "2", "0", "enter"]);
    assert_eq!(dimension_kinds(cx, &view), vec![(true, 0.02)], "the width 20, no height");
    let (window, view) = sketch_with(cx, "rect-tab2", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    keys(cx, window, &["tab", "2", "0", "enter"]);
    assert_eq!(dimension_kinds(cx, &view), vec![(false, 0.02)], "the height 20");
}

/// SKETCH-ENTER-NO-PLANE (live request 1532): a new sketch with no plane
/// yet ignores Enter and Esc (it was committed red / cancelled); only ✕ or a
/// plane and ✓ leave it.
#[gpui::test]
fn enter_and_esc_leave_a_planeless_sketch_open(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "noplane");
    let features = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map(|s| s.features.len()));
    let before = features(cx);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection.clear();
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "Enter keeps the dialog open");
    assert_eq!(features(cx), before, "nothing committed");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "Esc too");
}

/// The driving dimensions as (a width: a horizontal line's length or the
/// distance between vertical lines; value).
fn dimension_kinds(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<(bool, f64)> {
    cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).expect("sketching");
        let sk = &data.sketch;
        let dir = |e: noshape_sketch::EntityId| match sk.curve(e) {
            Some(noshape_sketch::Curve2::Line { a, b }) => Some(b - a),
            _ => None,
        };
        let width = |es: &[noshape_sketch::EntityId]| match es {
            [e] => dir(*e).is_some_and(|d| d.y.abs() < 1e-9),
            _ => es.iter().all(|e| dir(*e).is_some_and(|d| d.x.abs() < 1e-9)),
        };
        sk.constraints()
            .filter(|c| c.driving)
            .filter_map(|c| Some((width(&c.kind.entities()), (c.value()? * 1e6).round() / 1e6)))
            .collect()
    })
}

/// A press, a drag in `steps` and a release of the tool, viewport pixels.
fn drag(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, from: (f64, f64), to: (f64, f64), steps: usize) {
    let p = |t: f64| DVec2::new(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
    let mut evs = vec![ViewportEvent::PointerMove { position: p(0.0), modifiers: Modifiers::default() }, ViewportEvent::ToolDown { position: p(0.0), modifiers: Modifiers::default(), click_count: 1 }];
    evs.extend((1..=steps).map(|k| ViewportEvent::ToolDrag { position: p(k as f64 / steps as f64) }));
    evs.push(ViewportEvent::ToolUp { position: p(1.0), modifiers: Modifiers::default() });
    for ev in evs {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ev, w, cx);
            });
        })
        .unwrap();
        draw(cx, window);
    }
}

/// Conflicting dimensions in one part of a sketch don't stop a drag in
/// another: a point placed beside a line with two different lengths drags
/// with the pointer.
#[gpui::test]
fn a_point_drags_beside_conflicting_dimensions(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "conflict-drag", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Point, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, (800., 300.));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.with_sketch(cx, |_, data| {
                let line = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
                data.sketch.add_constraint(noshape_sketch::ConstraintKind::Length { curve: line, value: 0.01 }).unwrap();
                data.sketch.add_constraint_ext(noshape_sketch::ConstraintKind::Length { curve: line, value: 0.02 }, true).unwrap();
                data.sketch.solve();
            });
            v.activate_tool(Tool::Select, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let point = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let data = view.read(cx).sketch_data(cx).unwrap();
            let p = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).max().unwrap();
            data.sketch.point(p).unwrap()
        })
    };
    let before = point(cx);
    drag(cx, window, &view, (800., 300.), (860., 330.), 6);
    let moved = point(cx) - before;
    assert!(moved.length() > 1e-4, "the point stayed: {moved:?}");
}

/// DIM-AC-ENTER / EXPR-PARSE-JUNK: in a dimension's value box, `1 in` opens
/// the unit list, and one Enter commits 1 in (25.4 mm) and closes the box, as
/// live; the `26` typed next goes nowhere near it (two Enters were needed, and
/// the `26` landed in the box: 126 in).
#[gpui::test]
fn dimension_box_enter_commits_with_the_unit_list_open(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-ac", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["5", "0", "enter", "escape", "escape"]);
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.value().is_some()).unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["1", "space", "i", "n"]);
    assert!(cx.update(|cx| view.read(cx).ui_ref().is_some_and(|u| u.dim_completion.is_some())), "the unit list is open");
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "one Enter closes the box");
    keys(cx, window, &["2", "6"]);
    assert!(near(&dimensions(cx, &view), &[0.0254]), "{:?}", dimensions(cx, &view));
}

/// A Part Studio with Variable `wall_thickness` = 4 mm (the user's VAR-AUTOCOMPLETE-ENTER).
fn studio_with_wall_thickness(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = part_studio(cx, name);
    cx.update(|cx| {
        let (doc, tab) = { let v = view.read(cx); (v.doc.clone(), v.tab) };
        doc.update(cx, |d, cx| {
            let units = d.session.doc.settings.units;
            d.edit_studio(tab, "Variable", cx, |ps| {
                let mut f = ps.new_feature("assignVariable", &units).unwrap();
                f.params.set("name", noshape_model::ParamValue::Text("wall_thickness".into()));
                f.params.set("variableType", noshape_model::ParamValue::Enum("LENGTH".into()));
                f.params.set("lengthValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("4 mm")));
                ps.features.push(f);
            });
        });
    });
    draw(cx, window);
    (window, view)
}

/// A Part Studio with length Variables `name` = `value` (in feature order).
fn studio_with_variables(cx: &mut TestAppContext, name: &str, vars: &[(&str, &str)]) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = part_studio(cx, name);
    cx.update(|cx| {
        let (doc, tab) = { let v = view.read(cx); (v.doc.clone(), v.tab) };
        doc.update(cx, |d, cx| {
            let units = d.session.doc.settings.units;
            d.edit_studio(tab, "Variable", cx, |ps| {
                for (n, v) in vars {
                    let mut f = ps.new_feature("assignVariable", &units).unwrap();
                    f.params.set("name", noshape_model::ParamValue::Text((*n).into()));
                    f.params.set("variableType", noshape_model::ParamValue::Enum("LENGTH".into()));
                    f.params.set("lengthValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(*v)));
                    ps.features.push(f);
                }
            });
        });
    });
    draw(cx, window);
    (window, view)
}

const FAN_VARS: [(&str, &str); 4] = [("fan_control_board_depth", "2.4 mm"), ("fan_control_board_wall_length", "12 mm"), ("fan_clearance", "1 mm"), ("width", "30 mm")];

/// The user's hat15 report (11-13): "fancontrol" typed in a sketch dimension's box lists #fan_control_board_depth
/// and #fan_control_board_wall_length (live behaviours "Variable autocomplete in expression fields": word prefixes,
/// `#` optional); Enter inserts the highlighted one, the next Enter commits it.
#[gpui::test]
fn dimension_box_lists_variables_by_their_word_prefixes(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "dim-fan", &FAN_VARS);
    sketch_in(cx, window, view.clone(), Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["5", "0", "enter", "escape", "escape"]);
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.value().is_some()).unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["f", "a", "n", "c", "o", "n", "t", "r", "o", "l"]);
    let rows = cx.update(|cx| view.read(cx).ui_ref().and_then(|u| u.dim_completion.as_ref()).map(|c| c.ui_state(None)["rows"].clone()));
    assert_eq!(rows, Some(serde_json::json!(["#fan_control_board_depth", "#fan_control_board_wall_length"])));
    // Live wf37 step 25: the list hangs from the 100 px value field, right edges lined up, so it reaches left of it.
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let (f, l) = (vcx.debug_bounds("sk-dim-field").expect("the value field"), vcx.debug_bounds("var-complete").expect("the list"));
    assert_eq!((l.top() - f.bottom(), l.right() - f.right(), l.left() < f.left()), (px(0.), px(0.), true), "(list top − field bottom, right − right, starts left of the field): field {f:?}, list {l:?}");
    keys(cx, window, &["down", "down", "up", "enter"]);
    let box_text = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|d| d.1.read(cx).value().to_string()));
    assert_eq!(box_text.as_deref(), Some("#fan_control_board_depth"), "↑ / ↓ don't wrap; the typed word replaced");
    keys(cx, window, &["enter"]);
    assert!(near(&dimensions(cx, &view), &[0.0024]), "{:?}", dimensions(cx, &view));
}

/// The same list in a feature dialog's number field: "fcb" in Extrude's Depth, Tab inserts, closes the list and keeps the
/// keyboard in the field.
#[gpui::test]
fn dialog_field_lists_variables_by_their_word_prefixes(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "dlg-fan", &FAN_VARS);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    wait_until(cx, window, |cx| view.read(cx).display.variables.contains_key("fan_control_board_depth"));
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["f", "c", "b"]);
    let rows = cx.update(|cx| dialog.read(cx).ui_list().map(|l| l["rows"].clone()));
    assert_eq!(rows, Some(serde_json::json!(["#fan_control_board_depth", "#fan_control_board_wall_length"])));
    keys(cx, window, &["down", "tab"]);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("#fan_control_board_wall_length"));
    // Live (green e503ca2f, fields): Tab closes the list and the keyboard stays in the field.
    assert!(cx.update(|cx| dialog.read(cx).ui_list().is_none()), "the list closed");
    keys(cx, window, &["*", "2"]);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("#fan_control_board_wall_length*2"), "typed on in the field");
}

/// VAR-AUTOCOMPLETE-ENTER (live 11-02): `#wall` + Enter in a dimension's value box inserts the highlighted
/// `#wall_thickness` and the box stays; the next Enter commits it.
#[gpui::test]
fn dimension_box_enter_inserts_the_highlighted_variable(cx: &mut TestAppContext) {
    let (window, view) = studio_with_wall_thickness(cx, "dim-wall");
    sketch_in(cx, window, view.clone(), Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["5", "0", "enter", "escape", "escape"]);
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.value().is_some()).unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["#", "w", "a", "l", "l", "enter"]);
    let box_text = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|d| d.1.read(cx).value().to_string()));
    assert_eq!(box_text.as_deref(), Some("#wall_thickness"), "inserted, the box open");
    assert!(near(&dimensions(cx, &view), &[0.05]), "not committed yet: {:?}", dimensions(cx, &view));
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "the second Enter commits");
    assert!(near(&dimensions(cx, &view), &[0.004]), "{:?}", dimensions(cx, &view));
}

/// VAR-AUTOCOMPLETE-ENTER (live 11-02): `#wall` + Enter in Extrude's Depth inserts `#wall_thickness`, the cursor
/// after it (not selected), the dialog open; the next Enter accepts it.
#[gpui::test]
fn dialog_field_enter_inserts_the_highlighted_variable(cx: &mut TestAppContext) {
    let (window, view) = studio_with_wall_thickness(cx, "dlg-wall");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    // Opened before the regeneration defining the variable finished: the dialog's variables follow it.
    wait_until(cx, window, |cx| view.read(cx).display.variables.contains_key("wall_thickness"));
    assert!(dialog.read_with(cx, |d, _| d.variables.contains_key("wall_thickness")), "the dialog sees the variable");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["#", "w", "a", "l", "l", "enter"]);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("#wall_thickness"));
    assert_eq!(dialog.update(cx, |d, cx| d.field_selection("depth", cx)), Some(15..15), "the cursor after the insertion");
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the dialog stays");
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "inserted, not applied (live ui-parity extrude-depth-variable-enter-twice)");
    assert!(cx.update(|cx| dialog.read(cx).ui_list().is_none()), "no list for the inserted text");
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the next Enter applies it, the dialog stays");
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (true, false));
    assert_eq!(dialog.update(cx, |d, cx| d.field_selection("depth", cx)), Some(0..15), "selected");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // (A person's next Enter: not in the same instant, which is dropped.)
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "the third accepts");
}

/// The parity suite's state (tests/ui-parity/README.md) reads the open dialog, its focused field, the autofill
/// list and the feature list as shown.
#[gpui::test]
fn the_parity_state_reads_dialog_list_and_features(cx: &mut TestAppContext) {
    let (window, view) = studio_with_wall_thickness(cx, "uip-state");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).display.variables.contains_key("wall_thickness"));
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["#", "w", "a"]);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["focus"]["label"], "Depth", "{}", state["focus"]);
    assert_eq!(state["focus"]["text"], "#wa");
    assert_eq!(state["focus"]["selection"], serde_json::json!([3, 3]));
    assert_eq!(state["list"]["rows"], serde_json::json!(["#wall_thickness", "New variable…"]));
    assert_eq!(state["list"]["highlighted"], 0);
    assert_eq!(state["dialog"]["title"], "Extrude 1");
    let tabs: Vec<&str> = state["dialog"]["tabs"].as_array().unwrap().iter().map(|t| t["label"].as_str().unwrap()).collect();
    assert_eq!(&tabs[..3], ["Solid", "Surface", "Thin"]);
    let depth = state["dialog"]["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Depth").expect("Depth listed").clone();
    assert_eq!((depth["kind"].as_str(), depth["text"].as_str(), depth["focused"].as_bool()), (Some("number"), Some("#wa"), Some(true)));
    let rows: Vec<&str> = state["features"]["rows"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap()).collect();
    // The new Extrude's row while its dialog is open, above the bar (live).
    assert_eq!(rows, ["#wall_thickness = 4 mm", "Extrude 1"]);
    assert_eq!(state["features"]["rollbackAfter"], "Extrude 1");
}

/// Live (ui-parity feature-menu-edit-expression): Dynamic suppression's "Unsuppressed if" box lists what a number
/// field does: "tr" gives the row "true"; Enter inserts it, the next Enter applies it; Esc with the list open
/// closes only the list.
#[gpui::test]
fn dynamic_suppression_box_completes_true(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "dyn-complete", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_dynamic_suppression(id, w, cx))).unwrap();
    draw(cx, window);
    let rows = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.cell_completion.as_ref().map(|c| c.entries.iter().map(|e| e.insertion().0).collect::<Vec<_>>()));
    keys(cx, window, &["t", "r"]);
    assert_eq!(rows(cx), Some(vec!["true".to_string()]), "the constant listed");
    keys(cx, window, &["escape"]);
    assert_eq!(rows(cx), None, "Esc closes the list");
    assert!(cx.update(|cx| view.read(cx).ui.dyn_suppression.is_some()), "…and leaves the box open");
    keys(cx, window, &["u"]);
    keys(cx, window, &["enter"]);
    let text = cx.update(|cx| view.read(cx).ui.dyn_suppression.as_ref().map(|d| d.1.read(cx).value().to_string()));
    assert_eq!(text.as_deref(), Some("true"), "Enter inserted the row");
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let expr = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.id == id).unwrap().suppression_expr.clone());
    assert_eq!(expr.as_deref(), Some("true"), "the next Enter applies it");
}

/// Live sketch-entry-1118: editing a sketch leaves a hidden later sketch hidden (nothing comes back while editing).
#[gpui::test]
fn a_hidden_later_sketch_stays_hidden_while_editing(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Front", "shapes": [{ "corner_rectangle": [[0, 0], [10, 10]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "hidden-later-sketch", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).unwrap().id);
    let (s1, s2) = (id(cx, "Sketch 1"), id(cx, "Sketch 2"));
    assert_eq!(cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.feature == s2).map(|s| s.hidden)), Some(false), "Sketch 2 shown first");
    cx.update(|cx| view.update(cx, |v, cx| v.set_visibility(&[Reference::Feature(s2)], true, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let hidden = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.feature == s2).is_none_or(|s| s.hidden));
    assert!(hidden(cx), "Sketch 2 hidden");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(s1, w, cx))).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    assert!(hidden(cx), "Sketch 2 still hidden while Sketch 1 is edited");
}

/// Live used22-break-open s68: Unsuppress from a row's menu keeps the selected sketch entity; the selected rows go.
#[gpui::test]
fn unsuppress_keeps_the_selected_geometry(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "unsuppress-keeps-selection", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (sketch, extrude) = cx.update(|cx| {
        let f = &view.read(cx).studio(cx).unwrap().features;
        (f.iter().find(|f| f.name == "Sketch 1").unwrap().id, f.iter().find(|f| f.name == "Extrude 1").unwrap().id)
    });
    cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![extrude], true, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let line = Reference::SketchEntity { sketch, entity: 0 };
    view.update(cx, |v, _| {
        v.selection = vec![line.clone()];
        v.selected_features = vec![extrude];
    });
    cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![extrude], false, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let got = cx.update(|cx| (view.read(cx).selection.clone(), view.read(cx).selected_features.len()));
    assert_eq!(got, (vec![line], 0), "(the selection, rows selected) after Unsuppress");
}

/// Live list-1119 (p6-failed-menu.png): a feature failing because one it uses is suppressed reads red on its own icon,
/// no ⚠ for the selections it lost (Fillet 1 with Extrude 1 suppressed).
#[gpui::test]
fn a_feature_failing_under_a_suppressed_one_has_no_warning_badge(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "failed-under-suppressed", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).unwrap().id);
    let (extrude, fillet) = (id(cx, "Extrude 1"), id(cx, "Fillet 1"));
    cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![extrude], true, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.feature_state(fillet).is_some_and(|s| s.status != noshape_model::display::FeatureStatus::Ok));
    let (status, missing, badge) = cx.update(|cx| {
        let v = view.read(cx);
        let f = v.studio(cx).unwrap().feature(fillet).unwrap().clone();
        let st = v.display.feature_state(fillet);
        (st.map(|s| s.status), st.map_or(0, |s| s.missing), v.missing_selections(&f, st, cx))
    });
    assert_eq!((status, missing > 0, badge), (Some(noshape_model::display::FeatureStatus::Error), true, 0), "(Fillet 1, it lost its edge, the selections its ⚠ counts)");
}

/// Live (ui-parity extrude-enter-commits): `20` Enter applies "20 mm" and keeps the dialog; the next Enter accepts it.
#[gpui::test]
fn enter_applies_then_the_next_enter_accepts(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "enter-enter", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["2", "0", "enter"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the first Enter applies");
    // Live2 feature-dialogs-1119: an Enter in the same instant is dropped; from a 150 ms gap it commits.
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "a second Enter at once is dropped");
    keys(cx, window, &["2", "5", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "the next Enter 200 ms on accepts");
}

/// Live errors-1123 (Hole depth 0, a flange length 0, a fillet radius 0): Enter on a value out of range commits
/// nothing, however often; the title keeps the last valid value and reads "…properly:  A parameter value is not
/// valid.", the row's tip while the dialog is open too.
#[gpui::test]
fn enter_on_a_value_out_of_range_commits_nothing(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "enter-out-of-range", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Fillet 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Fillet dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("radius", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["0", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    for _ in 0..2 {
        cx.executor().advance_clock(std::time::Duration::from_millis(200));
        keys(cx, window, &["enter"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        assert!(cx.update(|cx| view.read(cx).edit.is_some()), "Enter on radius 0 keeps the dialog open");
    }
    let (radius, status) = cx.update(|cx| {
        let d = dialog.read(cx);
        (d.row_feature().params.expr("radius").map(|e| e.text.clone()), d.title_status())
    });
    assert_eq!(radius.as_deref(), Some("2 mm"), "the title keeps the last valid radius");
    let tips = cx.update(|cx| (dialog.read(cx).range_message("radius", "0 mm"), dialog.read(cx).range_message("radius", "1000000 m")));
    assert_eq!(tips.0, "Enter a value between 0.0100 and 500000.  Current value is 0.", "the field's tip");
    assert!(tips.1.ends_with("Current value is 1000000000."), "the value whole: {}", tips.1);
    assert!(status.as_ref().is_some_and(|s| s.0 == noshape_model::display::FeatureStatus::Error && s.1.ends_with(" A parameter value is not valid.")), "{status:?}");
    // ✓ greyed and the state's title red (live errors-1123 shell-zero-n-dlg).
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((state["ok"].as_str(), state["titleState"].as_str()), (Some("disabled"), Some("error")), "✓ and title with radius 0");
    // The row's tip while open: one space after "properly:" (live errors-1123 lp-count0).
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("feature:Fillet 1").expect("the Fillet 1 row");
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(row.origin.x + px(40.), row.center().y), None, Modifiers::default());
    for _ in 0..50 {
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Fillet 1 did not regenerate properly: A parameter value is not valid."), "the open row's tip");
    // The field's range tip 2 px right of the field, top-aligned, not under the pointer (live err-tip-placement-1123:
    // a box's tip 2 px right of it; errors-1123 fillet 0 at x 412, the field 56 px short of the dialog's edge).
    let (field, dlg) = {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        (vcx.debug_bounds("numf-radius").expect("the radius field"), vcx.debug_bounds("feature-dialog").expect("the dialog"))
    };
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(field.origin.x + px(10.), field.center().y), None, Modifiers::default());
    for _ in 0..50 {
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    let tip = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("placed-tooltip").expect("the range tip, placed");
    assert!((tip.origin.x - field.right() - px(2.)).abs() <= px(1.) && (tip.origin.y - field.origin.y).abs() <= px(2.), "tip {tip:?}, field {field:?}, dialog right {:?}", dlg.right());
    keys(cx, window, &["escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let depth = cx.update(|cx| view.read(cx).studio(cx).unwrap().feature(id).unwrap().params.expr("radius").map(|e| e.text.clone()));
    assert_eq!(depth.as_deref(), Some("2 mm"), "nothing committed");
}

/// Live (ui-parity extrude-ok-button, behaviours request 1849): a click on ✓ while Depth holds typed text only
/// applies it ("20 mm"); the dialog stays and the next ✓ accepts.
#[gpui::test]
fn a_check_click_with_typed_text_only_applies_it(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "ok-applies", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["2", "0"]);
    let ok = |cx: &mut TestAppContext| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = vcx.debug_bounds("dialog-ok").expect("the ✓");
        vcx.simulate_click(b.center(), Modifiers::default());
        draw(cx, window);
    };
    ok(cx);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the dialog stays");
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("20 mm"));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    ok(cx);
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "the second ✓ accepts");
}

/// Live 2213: ⊞ opens Add custom features on Other documents (its filters); Escape closes it (live 2361,
/// custom-features-menu-empty), and so does its ✕.
#[gpui::test]
fn add_custom_features_closes_on_escape_and_its_close_button(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "add-custom-features");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_add_custom_features(w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.add_features.is_some()), "the panel opened");
    let filters = cx.update(|cx| view.read(cx).ui.add_features.as_ref().map(|a| a.panel.read(cx).shows_document_filters()));
    assert_eq!(filters, Some(true), "on Other documents, its filters");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).ui.add_features.is_none()), "Escape closes it");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_add_custom_features(w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("sel-close").expect("its ✕");
    vcx.simulate_click(b.center(), Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.add_features.is_none()), "✕ closes it");
}

/// Live loft-surface-edges-ok (runtime since 11-21; loft-surface-thin-tabs on 11-14 left nothing focused): Loft's
/// Surface tab swaps Profiles for its same-named twin (the wire profiles'), which keeps the keyboard.
#[gpui::test]
fn the_surface_tab_hands_the_keyboard_to_the_twin_field(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "zz-loft");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("loft", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("Loft").dialog.clone());
    draw(cx, window);
    let f0 = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"].clone()).unwrap();
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| { let fh = gpui::Focusable::focus_handle(d, cx); w.focus(&fh, cx); d.set_value("bodyType", noshape_model::ParamValue::Enum("SURFACE".into()), cx); })).unwrap();
    draw(cx, window);
    let f1 = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"].clone()).unwrap();
    assert_eq!((f0["kind"].as_str(), f0["label"].as_str()), (Some("field"), Some("Profiles")));
    assert_eq!((f1["kind"].as_str(), f1["label"].as_str()), (Some("field"), Some("Profiles")), "{f1}");
}

/// Live sweep-thin-edge-no-trim-ok s3 (core, uipdep3): Sweep's Thin tab swaps its profiles for the thin wall's
/// same-named field, which keeps the keyboard.
#[gpui::test]
fn the_sweep_thin_tab_keeps_the_keyboard_on_its_profiles_field(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "zz-sweep-thin");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sweep", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("Sweep").dialog.clone());
    draw(cx, window);
    let f0 = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"].clone()).unwrap();
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| { let fh = gpui::Focusable::focus_handle(d, cx); w.focus(&fh, cx); d.set_value("bodyType", noshape_model::ParamValue::Enum("THIN".into()), cx); })).unwrap();
    draw(cx, window);
    let f1 = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"].clone()).unwrap();
    let profiles = (Some("field"), Some("Faces and sketch regions to sweep"));
    assert_eq!((f0["kind"].as_str(), f0["label"].as_str()), profiles, "{f0}");
    assert_eq!((f1["kind"].as_str(), f1["label"].as_str()), profiles, "{f1}");
}

/// Live sw93-thin s24: a block's front top edge swept Thin along its top right edge, Trim ends on: the warning the dialog
/// shows stays on the committed row (Failed to find planes to trim to).
#[gpui::test]
fn a_thin_sweep_of_a_part_edge_keeps_its_trim_warning_once_committed(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "zz-sweep-thin-warning");
    let (wall, path, part) = cx.update(|cx| {
        let v = view.read(cx);
        let b = &v.context.as_ref().expect("the part").bodies[0];
        let bb = b.shape.bounding_box(true).unwrap();
        let edges: Vec<_> = b.shape.edges().iter().map(|e| e.edge_info().unwrap()).collect();
        let top = |i: &&noshape_kernel::EdgeInfo| (i.start.z - bb.max.z).abs() < 1e-6 && (i.end.z - bb.max.z).abs() < 1e-6;
        let front = edges.iter().position(|i| top(&i) && (i.start.y - bb.min.y).abs() < 1e-6 && (i.end.y - bb.min.y).abs() < 1e-6).expect("the front top edge");
        let right = edges.iter().position(|i| top(&i) && (i.start.x - bb.max.x).abs() < 1e-6 && (i.end.x - bb.max.x).abs() < 1e-6).expect("the right top edge");
        (Reference::Edge((*b.edges[front]).clone()), Reference::Edge((*b.edges[right]).clone()), Reference::Body(b.id.clone()))
    });
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sweep", w, cx))).unwrap();
    let d = view.update(cx, |v, _| v.edit.as_ref().expect("Sweep").dialog.clone());
    let fid = cx.update(|cx| d.read(cx).feature.id);
    cx.update(|cx| d.update(cx, |d, cx| {
        d.set_value("bodyType", noshape_model::ParamValue::Enum("THIN".into()), cx);
        d.set_value("wallShape", noshape_model::ParamValue::Query(vec![wall]), cx);
        d.set_value("path", noshape_model::ParamValue::Query(vec![path]), cx);
        d.set_value("operationType", noshape_model::ParamValue::Enum("ADD".into()), cx);
        d.set_value("defaultScope", noshape_model::ParamValue::Bool(false), cx);
        d.set_value("booleanScope", noshape_model::ParamValue::Query(vec![part]), cx);
    }));
    let status = |cx: &gpui_kit::App| view.read(cx).display.feature_state(fid).map(|s| (s.status, s.message.clone()));
    wait_until(cx, window, |cx| status(cx).is_some_and(|(k, _)| k == noshape_model::display::FeatureStatus::Warning));
    let warned = cx.update(|cx| status(cx));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_none());
    draw(cx, window);
    let committed = cx.update(|cx| status(cx));
    assert_eq!(committed, warned, "the preview's warning on the committed row");
    let row = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["features"]["rows"].as_array().unwrap().last().unwrap().clone()).unwrap();
    assert_eq!(row["state"].as_str(), Some("error"), "live's row class: {row}");
}

/// Live analysis-zebra / -reflection / -connection: a preselected face stays selected while the tool is open; Esc
/// leaves it selected after Zebra stripes and Reflection, clears it after Connection.
#[gpui::test]
fn closing_zebra_keeps_the_selection_closing_connection_clears_it(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let (window, view, top, _) = block_part(cx, "analysis-close-selection");
    for (kind, kept) in [(ToolKind::Zebra, true), (ToolKind::Reflection, true), (ToolKind::Connection, false)] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { v.selection = vec![top.clone()]; v.toggle_analysis_tool(kind, w, cx); })).unwrap();
        draw(cx, window);
        assert_eq!(cx.update(|cx| view.read(cx).selection.len()), 1, "{kind:?} open");
        view.update(cx, |v, cx| { v.close_analysis_tool(cx); });
        draw(cx, window);
        assert_eq!(cx.update(|cx| view.read(cx).selection.len()), usize::from(kept), "{kind:?} closed");
    }
}

/// Live analysis-curve-surface (live2 11-15): Curve/surface analysis from the toolbar with a face selected opens with
/// its field empty and nothing selected; from a context menu it takes the right-clicked entity, which stays selected.
#[gpui::test]
fn curve_analysis_from_the_toolbar_drops_the_preselection(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let (window, view, top, _) = block_part(cx, "curve-toolbar");
    let open = |cx: &mut TestAppContext, menu: bool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.close_analysis_tool(cx);
            v.selection = vec![top.clone()];
            v.ui.analysis_menu_target = menu;
            v.toggle_analysis_tool(ToolKind::CurveSurface, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        cx.update(|cx| { let v = view.read(cx); (v.selection.len(), v.ui.analysis_tool.as_ref().map(|t| t.selection.len())) })
    };
    assert_eq!(open(cx, false), (0, Some(0)), "toolbar: (selected, in the field)");
    assert_eq!(open(cx, true), (1, Some(1)), "context menu");
}

/// Live edge-menu-curve-analysis: the open Curve/surface analysis panel is recorded as live's recorder reads it (its
/// field, then each option in order, the U / V counts after their checkboxes, "Comb size" last).
#[gpui::test]
fn the_curve_analysis_panel_is_recorded(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "curve-panel-state");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { v.selection = vec![top.clone()]; v.ui.analysis_menu_target = true; v.toggle_analysis_tool(crate::part_studio::analysis_tools::ToolKind::CurveSurface, w, cx); })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let d = &st["dialog"];
    assert_eq!(d["title"].as_str(), Some("Curve/surface analysis"), "{d}");
    let text: Vec<&str> = d["text"].as_array().unwrap().iter().filter_map(|t| t.as_str()).collect();
    assert_eq!((text.first().copied(), text.last().copied()), (Some("Edges and faces to analyze"), Some("Comb size")), "{text:?}");
    assert!(text.windows(2).any(|w| w == ["U curves", "8"]), "{text:?}");
}

/// Live 3096: the Create selection panel opened from a field's button sits 4 px right of the dialog, its top 64 px
/// under the button's (Mirror › Face mirror: button top 141, panel 205).
#[gpui::test]
fn the_create_selection_panel_opens_under_its_button(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "cs-panel-place");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Mirror dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("patternType", noshape_model::ParamValue::Enum("FACE".into()), cx)));
    draw(cx, window);
    wait_until(cx, window, |cx| dialog.read(cx).cs_buttons.borrow().contains_key("faces"));
    cx.update(|cx| dialog.update(cx, |_, cx| cx.emit(crate::feature_dialog::DialogEvent::CreateSelection("faces".into()))));
    draw(cx, window);
    let (button_top, panel_top, origin_y) = cx.update(|cx| {
        let v = view.read(cx);
        let b = dialog.read(cx).cs_buttons.borrow().get("faces").copied().expect("the button drawn");
        (f32::from(b.top()), f32::from(v.ui.create_selection.as_ref().expect("the panel").pos.y), f32::from(v.viewport.read(cx).origin().y))
    });
    assert_eq!(panel_top + origin_y - button_top, 64.0, "64 px under the button");
}

/// Live revolve-add-tab: the empty field a new feature's error blames stops reading red at its first pick, before the
/// preview regenerates (the state recorded straight after a pick had it red under load).
#[gpui::test]
fn a_blamed_empty_field_is_not_red_once_picked(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "picked-not-red");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("revolve", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Revolve dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && dialog.read(cx).field_error("entities").is_some());
    assert!(cx.update(|cx| dialog.read(cx).field_error("entities").is_some()), "empty: red");
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(top.clone(), cx); }));
    assert!(cx.update(|cx| dialog.read(cx).field_error("entities").is_none()), "picked: not red, before any regeneration");
}

/// Live2 feature-dialogs-1119 (rv.png): Revolve with its face picked and no axis yet fails asking for the axis, and the
/// face stays drawn as picked, not in the failing red.
/// qa ERR-SM-BAD-SELECTION-RED (live errors-1123 sheet-metal fl-joint2): a Flange on a joint edge of Flange 1's bend
/// fails "Cannot create flange on an edge that is a joint…"; with its dialog open the joint edge is drawn red.
#[gpui::test]
fn a_flange_on_a_joint_edge_draws_the_edge_red(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] },
        { "type": "sheetMetalStart", "name": "Sheet metal model 1", "params": { "process": "THICKEN", "regions": ["Sketch 1 region 0"], "thickness": "2 mm", "radius": "2 mm" } },
        { "type": "sheetMetalFlange", "name": "Flange 1", "params": { "edges": ["edge through [20, 0, 2]"] } },
        { "type": "sheetMetalFlange", "name": "Flange 2", "params": { "edges": ["edge through [60, 25, 2]"] } },
        { "type": "sheetMetalFlange", "name": "Flange 3", "params": { "edges": ["edge through [29, 2, 2]"] } },
    ] });
    let (window, view) = part_studio_from(cx, "sm-flange-joint-red", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let flange = cx.update(|cx| view.read(cx).studio(cx).and_then(|st| st.features.iter().find(|f| f.name == "Flange 3").map(|f| f.id))).expect("Flange 3");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(flange, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).status.is_some()));
    draw(cx, window);
    let (status, missing, invalid, edges, red) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.edit.as_ref().expect("the Flange dialog").dialog.read(cx);
        let edges: Vec<Reference> = d.feature.params.query("edges").to_vec();
        let states = &v.viewport.read(cx).scene().states;
        let red = edges.iter().all(|r| v.built.as_ref().is_some_and(|b| { let ids = b.picks.ids_for(r); !ids.is_empty() && ids.iter().all(|&id| states.get(id as usize).is_some_and(|s| s & noshape_render::scene::state::ERROR != 0)) }));
        (d.status.clone(), d.only_missing_input(), d.invalid_input, edges.len(), red)
    });
    assert!(status.as_ref().is_some_and(|(s, m)| *s == noshape_model::display::FeatureStatus::Error && m.contains("is a joint")), "{status:?}");
    assert!(edges == 1 && red, "the joint edge red: edges {edges}, red {red}, only missing {missing}, invalid input {invalid}");
}

#[gpui::test]
fn a_dialog_only_missing_an_input_draws_its_picks_unred(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "missing-input-not-red");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("revolve", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Revolve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(top.clone(), cx); }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_regen(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && dialog.read(cx).status.is_some());
    draw(cx, window);
    let (missing, red) = cx.update(|cx| {
        let v = view.read(cx);
        let states = &v.viewport.read(cx).scene().states;
        let red = v.built.as_ref().is_some_and(|b| b.picks.ids_for(&top).iter().any(|&id| states.get(id as usize).is_some_and(|s| s & noshape_render::scene::state::ERROR != 0)));
        (dialog.read(cx).only_missing_input(), red)
    });
    assert_eq!((missing, red), (true, false), "(the error only asks for the axis, the face drawn red)");
}

/// Live (live2 11-15, boundary-surface-new-edit-reedit): Boundary surface's U profiles take two picks (bsurf.fs
/// "MaxNumberOfPicks" : 2); the second makes V profiles the active field.
#[gpui::test]
fn boundary_surface_u_profiles_full_pass_the_selection_on(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "bsurf-advance");
    let edges = cx.update(|cx| {
        let v = view.read(cx);
        let b = &v.context.as_ref().expect("the part").bodies[0];
        let top = b.shape.bounding_box(false).map(|bb| bb.max.z).unwrap_or(0.0);
        let on_top: Vec<usize> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.edge_info().is_ok_and(|i| (i.start.z - top).abs() < 1e-7 && (i.end.z - top).abs() < 1e-7)).map(|(i, _)| i).collect();
        on_top.iter().map(|&i| Reference::Edge((*b.edges[i]).clone())).collect::<Vec<_>>()
    });
    assert!(edges.len() >= 2, "the block's top edges");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("boundarySurface", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Boundary surface dialog").dialog.clone());
    let active = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).active_query.clone());
    assert_eq!(active(cx).as_deref(), Some("uProfilesArray"));
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(edges[0].clone(), cx); }));
    assert_eq!(active(cx).as_deref(), Some("uProfilesArray"), "one pick: U stays active");
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(edges[2.min(edges.len() - 1)].clone(), cx); }));
    assert_eq!(active(cx).as_deref(), Some("vProfilesArray"), "two picks: V profiles active");
}

/// Live (ui-parity mirror-face-create-selection): a face picked in the open Create selection panel lights up the
/// feature that made it in the list.
#[gpui::test]
fn a_create_selection_pick_lights_up_its_feature(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "cs-related");
    let maker = top.depends_on().expect("the face's feature");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Mirror dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("patternType", noshape_model::ParamValue::Enum("FACE".into()), cx)));
    draw(cx, window);
    cx.update(|cx| dialog.update(cx, |_, cx| cx.emit(crate::feature_dialog::DialogEvent::CreateSelection("faces".into()))));
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.create_selection.is_some()), "the panel open");
    assert!(!cx.update(|cx| view.read(cx).related_features(cx).contains(&maker)));
    view.update(cx, |v, cx| v.cs_pick(&top, noshape_scene::builder::PickKind::Face, cx));
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).related_features(cx).contains(&maker)), "the picked face's feature lit");
    // Add selection: the panel's Selection field takes the keyboard (live mirror-face-create-selection).
    let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("cs-add").expect("Add selection drawn").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add, Modifiers::default());
    draw(cx, window);
    let focused = cx.update_window(window, |_, w, cx| view.read(cx).ui.create_selection.as_ref().is_some_and(|c| c.focus.is_focused(w))).unwrap();
    assert!(focused, "the Selection field has the keyboard");
    // Another field of the dialog activated: the panel closes, the field takes the next pick.
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("mirrorPlane");
        cx.emit(crate::feature_dialog::DialogEvent::QueryFocused);
    }));
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.create_selection.is_none()), "the panel closed");
}

/// Live rv565-set-block s21: an Add Extrude off a block's top merges its sides into the block's; a merged side face
/// lights the block's Extrude and the one that merged into it.
#[gpui::test]
fn a_merged_face_lights_the_feature_that_merged_into_it(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "merged-face-history");
    let block = top.depends_on().expect("the face's feature");
    view.update(cx, |v, _| v.selection = vec![top.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).can_submit() && e.dialog.read(cx).feature.params.enum_("operationType") == "ADD"));
    let boss = view.update(cx, |v, cx| v.edit.as_ref().expect("the Extrude dialog").dialog.read(cx).feature.id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && view.read(cx).display.feature_state(boss).is_some() && !view.read(cx).ui_busy());
    let merged = cx.update(|cx| view.read(cx).display.merged_faces.clone());
    let side = merged.iter().find(|(n, f)| *f == boss && n.creator() == Some(block)).map(|(n, _)| Reference::Face(n.clone()));
    let side = side.unwrap_or_else(|| panic!("a side of the block merged with the boss's: {merged:?}"));
    view.update(cx, |v, _| v.selection = vec![side]);
    let lit = cx.update(|cx| view.read(cx).related_features(cx));
    assert!(lit.contains(&block) && lit.contains(&boss), "{lit:?}");
    // The top face, made by the boss alone, lights only it.
    let boss_top = cx.update(|cx| view.read(cx).display.bodies.iter().flat_map(|b| b.face_refs.clone()).find(|r| r.depends_on() == Some(boss) && !merged.iter().any(|(n, _)| matches!(r, Reference::Face(m) if m == n))));
    view.update(cx, |v, _| v.selection = boss_top.into_iter().collect());
    let lit = cx.update(|cx| view.read(cx).related_features(cx));
    assert!(lit.contains(&boss) && !lit.contains(&block), "{lit:?}");
}

/// Live (ui-parity extrude-remove-tab): Extrude opened on a part's face takes Add by itself, and that isn't an undo
/// step (Undo off); a change after it is, and undoing it keeps Add.
#[gpui::test]
fn what_the_dialog_fills_in_on_opening_is_no_undo_step(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "open-no-undo");
    view.update(cx, |v, _| v.selection = vec![top.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    let op = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).feature.params.enum_("operationType").to_string());
    wait_until(cx, window, |cx| dialog.read(cx).feature.params.enum_("operationType") == "ADD" && !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "nothing to undo on opening");
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("symmetric", noshape_model::ParamValue::Bool(true), cx)));
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (true, false), "a change is a step");
    keys(cx, window, &["secondary-z"]);
    assert_eq!(op(cx), "ADD", "undo goes back to the opened dialog");
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, true));
}

/// Live mistake-var-unit-angle-in-depth s6: a depth of the wrong type ("10 deg") leaves Undo off; a good one after it
/// is a step.
#[gpui::test]
fn a_value_of_the_wrong_type_is_no_undo_step(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "wrong-type-no-undo");
    view.update(cx, |v, _| v.selection = vec![top.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let depth = |cx: &mut TestAppContext, t: &str| {
        cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(t)), cx)));
        draw(cx, window);
        cx.update(|cx| view.read(cx).draft_history_state())
    };
    assert_eq!(depth(cx, "10 deg"), (false, false), "a wrong type");
    assert_eq!(depth(cx, "12 mm"), (true, false), "a good value");
}

/// Live vs418-angle-in-length-field s23-27: an angle (#ang) typed into Depth and entered, then Esc reverting it, leave Undo
/// off: the field is back where it was.
#[gpui::test]
fn esc_reverting_an_entered_bad_value_is_no_undo_step(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "esc-bad-no-undo");
    view.update(cx, |v, _| v.selection = vec![top.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let before = cx.update(|cx| dialog.read(cx).feature.params.expr("depth").map(|e| e.text.clone()));
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("10 deg");
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "the bad value entered");
    keys(cx, window, &["escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let open = cx.update(|cx| view.read(cx).edit.is_some());
    assert_eq!(cx.update(|cx| dialog.read(cx).feature.params.expr("depth").map(|e| e.text.clone())), before, "Esc reverts Depth (dialog open {open})");
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "Esc's revert");
}

/// Live 1990 (1.13): with the keyboard on a dialog control (a checkbox just clicked), Ctrl+Z does nothing; with it
/// elsewhere, it steps the dialog's last edit.
#[gpui::test]
fn undo_does_nothing_while_a_dialog_control_has_the_keyboard(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "undo-on-control");
    view.update(cx, |v, _| v.selection = vec![top.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("symmetric", noshape_model::ParamValue::Bool(true), cx)));
    draw(cx, window);
    let symmetric = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).feature.params.bool("symmetric"));
    cx.update_window(window, |_, w, cx| {
        let h = dialog.read(cx).tab_stop_handle("cb:symmetric").expect("the Symmetric checkbox");
        w.focus(&h, cx);
    }).unwrap();
    keys(cx, window, &["secondary-z"]);
    assert!(symmetric(cx), "the checkbox has the keyboard: nothing undone");
    cx.update_window(window, |_, w, cx| {
        let h = dialog.read(cx).focus_handle(cx);
        w.focus(&h, cx);
    }).unwrap();
    keys(cx, window, &["secondary-z"]);
    assert!(!symmetric(cx), "the keyboard elsewhere: the dialog's edit undone");
}

/// A feature row click redraws only the rows whose state changed (the clicked one): the others, and the parts list's
/// rows, keep their cached views (speed: the lists' re-render was ~18 ms of a click's frame on a big studio).
#[gpui::test]
fn a_row_click_redraws_only_the_rows_that_change(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "cPlane", "name": "Plane 1", "params": { "entities": ["plane:top"], "offset": "5 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "row-cache", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let rows = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).row_cache.iter().map(|(id, (_, e))| (*id, e.entity_id())).collect::<std::collections::HashMap<_, _>>());
    let before = rows(cx);
    let parts = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).part_row_cache.values().map(|(_, e)| e.entity_id()).collect::<Vec<_>>());
    let parts_before = parts(cx);
    assert_eq!(parts_before.len(), 1, "the part's row is cached");
    let id = |name: &str, cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).unwrap().id);
    let (plane, extrude) = (id("Plane 1", cx), id("Extrude 1", cx));
    assert!(before.contains_key(&plane) && before.contains_key(&extrude), "rows cached: {before:?}");
    view.update(cx, |v, cx| v.click_feature(plane, false, cx));
    draw(cx, window);
    let after = rows(cx);
    assert_ne!(after[&plane], before[&plane], "the clicked row is drawn again");
    assert_eq!(after[&extrude], before[&extrude], "an unchanged row keeps its cached view");
    assert_eq!(parts(cx), parts_before, "the part (not made by Plane 1) keeps its row");
    assert!(cx.update(|cx| view.read(cx).selected_features == vec![plane]));
}

/// Cached feature rows keep their height in a list taller than its panel (they shrank to nothing and were drawn over
/// each other in cf-straight-spline's 63 features), and stay in place and cached when a dialog opens and previews.
#[gpui::test]
fn cached_rows_stack_in_a_long_list(cx: &mut TestAppContext) {
    let planes: Vec<serde_json::Value> = (1..=120).map(|i| serde_json::json!({ "type": "cPlane", "name": format!("Plane {i}"), "params": { "entities": ["plane:top"], "offset": format!("{i} mm") } })).collect();
    let (window, view) = part_studio_from(cx, "row-stack", Some(serde_json::json!({ "units": "mm", "features": planes })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let ids: Vec<_> = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().map(|f| f.id).collect());
    let tops = |cx: &mut TestAppContext| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        ids.iter().filter_map(|id| vcx.debug_bounds(Box::leak(format!("feature-row-{id:?}").into_boxed_str())).map(|b| (*id, f32::from(b.origin.y)))).collect::<Vec<_>>()
    };
    let shown = tops(cx);
    assert!(shown.len() >= 5, "the rows in view are cached: {shown:?}");
    for w in shown.windows(2) {
        assert!((w[1].1 - w[0].1 - crate::ui::ROW_H).abs() < 0.5, "one row below the other: {shown:?}");
    }
    let cached = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).row_cache.iter().map(|(id, (_, e))| (*id, e.entity_id())).collect::<std::collections::HashMap<_, _>>());
    let before = cached(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ids[119], w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let after = cached(cx);
    let kept = before.iter().filter(|(id, e)| after.get(id) == Some(e)).count();
    assert!(kept + 1 >= before.len(), "the other rows keep their cached views through the dialog's preview: {kept} of {}", before.len());
    let now = tops(cx);
    assert!(now.len() >= 5, "{now:?}");
    for (id, y) in &now {
        assert_eq!(shown.iter().find(|(i, _)| i == id).map(|r| r.1), Some(*y), "the other rows stay put: {now:?}");
    }
}

/// Live (behaviours request 1839): Enter on a selected feature row opens nothing, and ↑ after the row click doesn't
/// move the rollback bar; once the bar is clicked ↑ steps it.
#[gpui::test]
fn row_keys_leave_the_feature_and_the_bar(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "row-keys", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.click_feature(id, false, cx);
        w.focus(&v.ui.list_focus, cx);
    }))
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["enter", "up"]);
    let rollback = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().rollback);
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "no dialog");
    assert_eq!(rollback(cx), None, "the bar stays at the end");
    // A click on the bar (its on_click).
    view.update(cx, |v, _| v.ui.rollback_keyboard = Some(v.selected_features.clone()));
    keys(cx, window, &["up"]);
    assert_eq!(rollback(cx), Some(1), "above Extrude 1");
    // The sketch the bar now sits under shows, though it is hidden (live: behaviours request 1844).
    let sketch = cx.update(|cx| view.read(cx).studio(cx).unwrap().features[0].clone());
    // (Its auto-hide counts only consumers above the bar: live rollback-menus 11-21, its row's menu has Hide.)
    assert!(!sketch.hidden, "the extruded sketch shown with its Extrude rolled back");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.iter().any(|s| s.feature == sketch.id));
    assert!(cx.update(|cx| view.read(cx).display.sketches.iter().all(|s| !s.hidden)), "drawn");
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["features"]["rows"][0]["hidden"], false, "{}", state["features"]);
}

/// Live (ui-parity new-extrude-then-other-tool, new-variable-enter-then-dblclick-other): another tool, or a double
/// click on another feature, while a new feature's dialog is open keeps that feature as ✓ would.
#[gpui::test]
fn another_tool_keeps_the_open_feature(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "other-tool", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let names = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().map(|f| f.name.clone()).collect::<Vec<_>>());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("assignVariable", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Variable dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("name", noshape_model::ParamValue::Text("v1".into()), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let extrude = cx.update(|cx| view.read(cx).studio(cx).unwrap().features[1].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(extrude, w, cx))).unwrap();
    assert_eq!(names(cx).len(), 3, "the variable kept: {:?}", names(cx));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("cPlane", w, cx))).unwrap();
    assert_eq!(cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.type_id.clone())).as_deref(), Some("cPlane"));
    assert_eq!(names(cx).len(), 3, "the unchanged Extrude 1 as it was: {:?}", names(cx));
}

/// Live skasm variables-1125 (1): renaming an edited Variable shows "Update all references" under its name, ticked:
/// the references follow; unticked they keep the old name.
#[gpui::test]
fn renaming_a_variable_updates_its_references_unless_unticked(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "var-rename-refs", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("assignVariable", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Variable dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("name", noshape_model::ParamValue::Text("a".into()), cx);
        d.set_value("lengthValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("10 mm")), cx);
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let tab = view.read_with(cx, |v, _| v.tab);
    let doc = view.read_with(cx, |v, _| v.doc.clone());
    cx.update(|cx| doc.update(cx, |doc, cx| doc.edit_studio(tab, "Edit Extrude 1", cx, |ps| {
        let e = ps.features.iter_mut().find(|f| f.name == "Extrude 1").unwrap();
        e.params.set("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("#a")));
    })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let depth = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().params.expr("depth").unwrap().text.clone());
    let rename = |cx: &mut TestAppContext, to: &str, untick: bool| {
        let var = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.type_id == "assignVariable").unwrap().id);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(var, w, cx))).unwrap();
        let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Variable dialog").dialog.clone());
        let before = cx.update(|cx| dialog.read(cx).var_rename.clone());
        cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("name", noshape_model::ParamValue::Text(to.into()), cx)));
        draw(cx, window);
        if untick {
            // Live vd469-rename-used-noupdate s19: the box clicked off takes the keyboard (read with Name's label, no text).
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("name", w, cx))).unwrap();
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("var-update-refs").expect("the box").center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            let focus = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
            assert_eq!((focus["kind"].as_str(), focus["label"].as_str(), focus["text"].as_str()), (Some("field"), Some("Name"), None), "the box has the keyboard");
            assert_eq!(cx.update(|cx| dialog.read(cx).var_rename.clone()).map(|r| r.1), Some(false), "unticked");
        }
        // Live var-rename-used-variable s16: the parity state reads the box under Name.
        let fields = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)["fields"].clone()).unwrap();
        let shown: Vec<(String, serde_json::Value)> = fields.as_array().unwrap().iter().take(3).map(|f| (f["label"].as_str().unwrap_or_default().to_string(), f["checked"].clone())).collect();
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        (before, shown)
    };
    let (before, shown) = rename(cx, "b", false);
    assert_eq!((before, depth(cx)), (Some(("a".to_string(), true)), "#b".to_string()), "(the box as the dialog opened, Extrude 1's depth) after a → b ticked");
    assert_eq!(shown[1], ("Update all references".to_string(), serde_json::json!(true)), "{shown:?}");
    rename(cx, "c", true);
    assert_eq!(depth(cx), "#b", "b → c unticked: the reference keeps b");
}

/// Live (ui-parity shortcut-plane-shift-enter): Shift+Enter in Depth with "20" typed applies it and keeps the
/// dialog; the next Shift+Enter accepts and opens the next one.
#[gpui::test]
fn shift_enter_with_typed_text_applies_it_first(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "shift-enter", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["2", "0", "shift-enter"]);
    assert_eq!(cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.id)), Some(id), "the dialog stays");
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("20 mm"));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    keys(cx, window, &["shift-enter"]);
    assert!(cx.update(|cx| view.read(cx).edit.as_ref().is_some_and(|e| e.is_new)), "accepted, a new Extrude open");
}

/// Live (ui-parity variable-edit-focus): an edited Variable opens with the keyboard in Value, its text selected.
#[gpui::test]
fn an_edited_variable_opens_in_its_value(cx: &mut TestAppContext) {
    let (window, view) = studio_with_wall_thickness(cx, "var-edit-focus");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.type_id == "assignVariable").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((state["focus"]["label"].as_str(), state["focus"]["all"].as_bool()), (Some("Value"), Some(true)), "{}", state["focus"]);
}

/// Live 11-03 (ui-parity feature-row-copy-paste; psui's probe in its own tab: Onshape handles neither key on a
/// feature row and has no feature paste): Ctrl+C on a selected feature row, then Ctrl+V, adds nothing.
#[gpui::test]
fn ctrl_c_ctrl_v_on_a_feature_row_add_nothing(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "row-copy", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features[1].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.click_feature(id, false, cx);
        w.focus(&v.ui.list_focus, cx);
    }))
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["ctrl-c", "ctrl-v"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).studio(cx).unwrap().features.len()), 2, "nothing pasted");
}

/// Live (behaviours: "Closing a sketch with OK and no change still enables undo"; tm460-sketch-edit s7): a sketch
/// opened and closed with ✓ and no change is an undo step.
#[gpui::test]
fn a_sketch_closed_with_no_change_is_an_undo_step(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "sketch-no-change", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let can_undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).can_undo());
    assert!(!can_undo(cx));
    let sketch = cx.update(|cx| view.read(cx).display.sketches[0].feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(can_undo(cx), "Undo after ✓ on an unchanged sketch");
}

/// Live 1863 (ui-parity shortcut-shift-p-planes): Shift+P hides the origin, planes and sketches as an undo step; a
/// second press isn't a toggle; Ctrl+Z brings back exactly what was hidden (a sketch hidden before stays hidden).
/// (Live records the second press as an empty step of its own; our store keeps no step that changes nothing.)
#[gpui::test]
fn shift_p_hides_construction_one_undo_step_a_press(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "shift-p", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let shown = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.planes.iter().filter(|p| !p.hidden).count());
    let can_undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).can_undo());
    assert_eq!((shown(cx), can_undo(cx)), (3, false));
    let shift_p = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.hide_construction(w, cx))).unwrap();
    shift_p(cx);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!((shown(cx), can_undo(cx)), (0, true), "hidden, a step");
    shift_p(cx);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(shown(cx), 0, "not a toggle");
    let undo = |cx: &mut TestAppContext| {
        cx.update(|cx| view.read(cx).doc.clone()).update(cx, |d, cx| d.undo(cx));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    undo(cx);
    assert_eq!(shown(cx), 3, "the planes back");
    assert!(cx.update(|cx| view.read(cx).studio(cx).unwrap().features[0].hidden), "the extruded sketch stays hidden");
}

/// Live (ui-parity extrude-depth-variable-escape, 11-03): Esc with the autofill list open closes the list only;
/// `#wall` and the focus stay in Depth (ours reverted the field and left it).
#[gpui::test]
fn escape_closes_only_the_autofill_list(cx: &mut TestAppContext) {
    let (window, view) = studio_with_wall_thickness(cx, "esc-list");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| view.read(cx).display.variables.contains_key("wall_thickness"));
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["#", "w", "a", "l", "l"]);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert!(state["list"].is_object(), "the list is open");
    keys(cx, window, &["escape"]);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert!(state["list"].is_null(), "{}", state["list"]);
    assert_eq!((state["focus"]["label"].as_str(), state["focus"]["text"].as_str()), (Some("Depth"), Some("#wall")), "{}", state["focus"]);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the dialog stays");
}

/// Live (ui-parity number-field-bare-number, 11-03): `15` + Enter in Depth commits "15 mm", selected, and no
/// autofill list opens for its unit.
#[gpui::test]
fn a_committed_number_opens_no_list(cx: &mut TestAppContext) {
    let (window, view) = studio_with_wall_thickness(cx, "commit-no-list");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["1", "5", "enter"]);
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["focus"]["text"], "15 mm", "{}", state["focus"]);
    assert_eq!(state["focus"]["all"], true);
    assert!(state["list"].is_null(), "{}", state["list"]);
}

/// VAR-AUTOCOMPLETE-ENTER (live behaviours "Focus, click and selection"): the first click into a dialog's number
/// field selects all its text, so typing replaces it; the second click puts the caret.
#[gpui::test]
fn a_first_click_into_a_number_field_selects_all(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "click-select");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    // The window active, as the user's is (focus events need it).
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("numf-depth").expect("the Depth field");
    let at = gpui_kit::point(b.origin.x + b.size.width - gpui_kit::px(30.), b.center().y);
    vcx.simulate_click(at, Modifiers::default());
    draw(cx, window);
    let text = dialog.update(cx, |d, cx| d.field_text("depth", cx)).unwrap();
    assert_eq!(dialog.update(cx, |d, cx| d.field_selection("depth", cx)), Some(0..text.len()), "the first click selects {text:?}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_click(at, Modifiers::default());
    draw(cx, window);
    let sel = dialog.update(cx, |d, cx| d.field_selection("depth", cx)).unwrap();
    assert!(sel.is_empty(), "the second click puts the caret: {sel:?}");
}

/// A line drawn and its value box dismissed (Esc), then the Dimension tool.
fn line_then_dimension_tool(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = sketch_with(cx, name, Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    (window, view)
}

/// Live session-1118 2d (retaken 3 of 3): in the iso view a rectangle's bottom line picked with the Dimension tool and a
/// placement click 8 mm under it places the dimension and opens its box.
#[gpui::test]
fn a_dimension_placed_under_a_line_in_iso_opens_its_box(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-iso-place", Tool::CornerRect);
    let slant = cx.update(|cx| { let v = view.read(cx); v.viewport.read(cx).camera.forward().dot(v.sketch.as_ref().unwrap().frame.normal).abs() });
    assert!(slant < 0.9, "the view is iso, not normal to Top: {slant}");
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, 0.01, 0.008), at(cx, 0.09, 0.058));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    let (line, place) = (at(cx, 0.05, 0.008), at(cx, 0.05, 0.0));
    click(cx, window, &view, line);
    click(cx, window, &view, place);
    let dims = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().filter(|c| c.kind.is_dimension()).count());
    let text = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|(_, st, _)| st.read(cx).value().to_string()));
    assert_eq!((dims, text.as_deref()), (1, Some("80 mm")), "placed, its box open with the width");
}

/// Live sketch-key-l-twice s11-12: in a sketch the Origin picked alone reads "Point" with its axes; with the Front
/// plane, "Min dist" 0.
#[gpui::test]
fn model_picks_in_a_sketch_read_as_outside_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-model-readout", Tool::Select);
    let names = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.run_until_parked();
        draw(cx, window);
        cx.update(|cx| view.read(cx).ui.measure_readout.iter().map(|r| format!("{} {}", r["name"].as_str().unwrap_or(""), r["value"].as_str().unwrap_or(""))).collect::<Vec<_>>())
    };
    cx.update(|cx| view.update(cx, |v, cx| { v.selection = vec![Reference::Origin]; cx.notify(); }));
    let r = names(cx);
    assert_eq!(r.first().map(String::as_str), Some("Point "), "{r:?}");
    cx.update(|cx| view.update(cx, |v, cx| { v.selection = vec![Reference::Origin, Reference::Plane(DatumPlane::Front)]; cx.notify(); }));
    let r = names(cx);
    assert_eq!(r.first().map(String::as_str), Some("Min dist 0.000"), "{r:?}");
}

/// Live esc-sketch-click-empty s19-22: a line on Top selected reads "Length"; with the Front plane beside it (the
/// empty click adds it), the two measure together: "Parallel dist" 0.
#[gpui::test]
fn a_sketch_line_with_a_model_plane_reads_their_distance(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-mixed-readout", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, 0.0, 0.0), at(cx, 0.03, 0.0));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape", "escape"]);
    let mid = at(cx, 0.015, 0.0);
    click(cx, window, &view, mid);
    let readout = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.run_until_parked();
        draw(cx, window);
        let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        state["measure"]["readout"].as_array().map(|r| r.iter().map(|r| format!("{} {}", r["name"].as_str().unwrap_or(""), r["value"].as_str().unwrap_or(""))).collect::<Vec<_>>()).unwrap_or_default()
    };
    let r = readout(cx);
    assert!(r.len() == 1 && r[0].starts_with("Length "), "{r:?}");
    // (A model pick in a sketch joins its `model_selection`, as the click does.)
    cx.update(|cx| view.update(cx, |v, cx| { v.sketch.as_mut().unwrap().model_selection = vec![Reference::Plane(DatumPlane::Front)]; cx.notify(); }));
    let r = readout(cx);
    assert_eq!(r, ["Parallel dist 0.000"], "{r:?}");
}

/// Live drag16-sk-line-end-free: while a line's end is held mid-drag the sketch's geometry still reads as before the
/// press (the drag preview is only drawn); the release moves it. Undo stays as before the press until the release (live
/// sk37-fillet-free-rect-then-drag s49, in a re-entered sketch).
#[gpui::test]
fn a_held_drag_reads_the_sketch_as_pressed_until_the_release(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-held-drag", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| on_screen(cx, &view, DVec2::new(x, y));
    let (a, b) = (at(cx, 0.01, 0.01), at(cx, 0.04, 0.025));
    click(cx, window, &view, (a.x, a.y));
    click(cx, window, &view, (b.x, b.y));
    keys(cx, window, &["escape", "escape"]);
    let geometry = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["sketch"]["geometry"].clone()).unwrap();
    let before = geometry(cx);
    assert_eq!(before.as_array().map(Vec::len), Some(1), "{before}");
    let to = at(cx, 0.05, 0.04);
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { let vp = v.viewport.clone(); v.on_viewport_event(&vp, &ev, w, cx); })).unwrap();
        draw(cx, window);
    };
    view.update(cx, |v, _| {
        let h = &mut v.edit.as_mut().unwrap().history;
        h.undo.clear();
        h.redo.clear();
    });
    send(cx, ViewportEvent::PointerMove { position: b, modifiers: Modifiers::default() });
    send(cx, ViewportEvent::ToolDown { position: b, modifiers: Modifiers::default(), click_count: 1 });
    for k in 1..=4 {
        send(cx, ViewportEvent::ToolDrag { position: b + (to - b) * (k as f64 / 4.0) });
    }
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().geometry_dragging()), "the end is dragged");
    assert_eq!(geometry(cx), before, "held: the sketch as pressed");
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "held: Undo still off");
    send(cx, ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() });
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (true, false), "released: Undo on");
    let after = geometry(cx);
    assert_ne!(after, before, "released: the end moved");
    assert_eq!(after[0]["points"][0], before[0]["points"][0], "the other end stays");
}

/// Live sk28-transform-shaft-drag s16-s19, sk28-transform-dimensioned s30: a Transform arrow's box opens focused
/// while the arrow is held, follows the drag, and stays open after Enter.
#[gpui::test]
fn a_transform_arrows_box_opens_while_held_and_stays_after_enter(cx: &mut TestAppContext) {
    use crate::sketch_mode::PatternHandle as H;
    let (window, view) = sketch_with(cx, "sketch-xf-arrow-box", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| on_screen(cx, &view, DVec2::new(x, y));
    let (a, b) = (at(cx, 0.005, 0.005), at(cx, 0.035, 0.005));
    click(cx, window, &view, (a.x, a.y));
    click(cx, window, &view, (b.x, b.y));
    keys(cx, window, &["escape", "escape"]);
    let line = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap());
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![line]));
    sketch_in_tool(cx, window, view.clone(), Tool::Transform);
    draw(cx, window);
    let arrow = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        v.sketch.as_ref().unwrap().pattern_handles(&d.sketch).into_iter().find(|(h, _)| *h == H::MoveY).map(|(_, q)| q).expect("the Y arrow")
    });
    let from = on_screen(cx, &view, arrow);
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { let vp = v.viewport.clone(); v.on_viewport_event(&vp, &ev, w, cx); })).unwrap();
        draw(cx, window);
    };
    // (the arrow box's focus and text)
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| {
        let v = view.read(cx);
        v.ui_ref().and_then(|u| u.count_edit.as_ref()).map(|e| (e.1.read(cx).focus_handle(cx).is_focused(w), e.1.read(cx).value().to_string()))
    }).unwrap();
    let open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_ref().and_then(|u| u.count_edit.as_ref().map(|e| e.0)));
    send(cx, ViewportEvent::PointerMove { position: from, modifiers: Modifiers::default() });
    send(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
    let to = from - DVec2::new(0., 50.);
    for k in 1..=2 {
        send(cx, ViewportEvent::ToolDrag { position: from + (to - from) * (k as f64 / 4.0) });
    }
    let half = focus(cx);
    assert_eq!(open(cx), Some(H::MoveY), "held: the arrow's box is open");
    assert!(half.as_ref().is_some_and(|f| f.0), "held: the box has the focus: {half:?}");
    for k in 3..=4 {
        send(cx, ViewportEvent::ToolDrag { position: from + (to - from) * (k as f64 / 4.0) });
    }
    let held = focus(cx);
    assert_ne!(held, half, "the box follows the drag: {half:?} / {held:?}");
    send(cx, ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() });
    assert_eq!(focus(cx), held, "released: the same box and value");
    keys(cx, window, &["enter"]);
    let after = focus(cx);
    assert_eq!(open(cx), Some(H::MoveY), "Enter leaves the box open");
    assert_eq!(after, held, "Enter: the value kept and focused");
}

/// Live qa1210-tr171-yarrow-drag-log (tr171-default-yarrow-empty): a line picked by a click, Transform, its Y arrow
/// dragged and released, then an empty click: Transform stays on with the move pending (the sketch as it was), and ✓
/// applies it (y 10.4612 -> 20.0612 for 10 mm of travel).
#[gpui::test]
fn a_transform_arrow_drag_stays_pending_through_an_empty_click_and_applies_on_the_check(cx: &mut TestAppContext) {
    yarrow_drag_then_check(cx, None);
}

/// As above, pressed on the Y arrow's shaft 18 px from the triad's centre (the take's (15, 16) mm in its zoomed-out view).
#[gpui::test]
fn a_transform_arrow_shaft_drag_applies_on_the_check(cx: &mut TestAppContext) {
    yarrow_drag_then_check(cx, Some(18.0));
}

fn yarrow_drag_then_check(cx: &mut TestAppContext, shaft_px: Option<f64>) {
    use crate::sketch_mode::PatternHandle as H;
    let (window, view) = sketch_with(cx, "sketch-xf-yarrow-check", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| on_screen(cx, &view, DVec2::new(x, y));
    let (a, b) = (at(cx, 0.005, 0.010), at(cx, 0.035, 0.010));
    click(cx, window, &view, (a.x, a.y));
    click(cx, window, &view, (b.x, b.y));
    keys(cx, window, &["escape", "escape", "escape"]);
    let mid = at(cx, 0.015, 0.010);
    click(cx, window, &view, (mid.x, mid.y));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.len()), 1, "the line picked");
    sketch_in_tool(cx, window, view.clone(), Tool::Transform);
    draw(cx, window);
    let ys = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().find_map(|e| match d.sketch.curve(e.id) { Some(noshape_sketch::geom::Curve2::Line { a, .. }) => Some(a.y), _ => None }).unwrap()
    });
    let arrow = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        let hs = ed.pattern_handles(&d.sketch);
        let at = |k: H| hs.iter().find(|(h, _)| *h == k).map(|(_, q)| *q).expect("the triad");
        let (c, head) = (at(H::Center), at(H::MoveY));
        shaft_px.map_or(head, |px| c + (head - c).normalize() * px * ed.world_per_px)
    });
    let from = on_screen(cx, &view, arrow);
    let to = at(cx, arrow.x, arrow.y + 0.010);
    let y0 = ys(cx);
    let m = Modifiers::default();
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { let vp = v.viewport.clone(); v.on_viewport_event(&vp, &ev, w, cx); })).unwrap();
        draw(cx, window);
    };
    send(cx, ViewportEvent::PointerMove { position: from, modifiers: m });
    send(cx, ViewportEvent::ToolDown { position: from, modifiers: m, click_count: 1 });
    for k in 1..=25 {
        send(cx, ViewportEvent::ToolDrag { position: from + (to - from) * (k as f64 / 25.0) });
    }
    send(cx, ViewportEvent::ToolUp { position: to, modifiers: m });
    let empty = at(cx, -0.04, -0.03);
    click(cx, window, &view, (empty.x, empty.y));
    let (tool, offset) = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.tool, ed.xf_offset)).unwrap());
    assert_eq!(tool, Tool::Transform, "the empty click leaves Transform on");
    let y = ys(cx);
    assert!((offset.y - 0.010).abs() < 1e-3 && (y - y0).abs() < 1e-12, "the move pending, the sketch as it was: {offset} {y}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let stored: Vec<f32> = cx.update(|cx| view.read(cx).display.sketches.iter().flat_map(|s| s.curves.iter().flat_map(|c| c.points.iter().map(|p| p[1]))).collect());
    assert!(!stored.is_empty() && stored.iter().all(|y| (f64::from(*y) - y0 - offset.y).abs() < 1e-6), "✓ applies the move: {stored:?}");
}

/// Live tr165-circle-x s36: an empty canvas click after a Transform arrow's drag leaves its box open, focused and
/// selected; live tf203-scale-circle s31, tr170-scale-type s37: the scale box opens focused while held, and a typed 2
/// entered stays in it as "2".
#[gpui::test]
fn transform_boxes_keep_the_focus_through_an_empty_click_and_enter(cx: &mut TestAppContext) {
    use crate::sketch_mode::PatternHandle as H;
    let (window, view) = sketch_with(cx, "sketch-xf-box-focus", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| on_screen(cx, &view, DVec2::new(x, y));
    let (a, b) = (at(cx, 0.005, 0.005), at(cx, 0.035, 0.005));
    click(cx, window, &view, (a.x, a.y));
    click(cx, window, &view, (b.x, b.y));
    keys(cx, window, &["escape", "escape"]);
    let line = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap());
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![line]));
    sketch_in_tool(cx, window, view.clone(), Tool::Transform);
    draw(cx, window);
    let handle = |cx: &mut TestAppContext, h: H| {
        let q = cx.update(|cx| {
            let v = view.read(cx);
            let d = v.sketch_data(cx).unwrap();
            v.sketch.as_ref().unwrap().pattern_handles(&d.sketch).into_iter().find(|x| x.0 == h).map(|x| x.1).expect("the handle")
        });
        on_screen(cx, &view, q)
    };
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { let vp = v.viewport.clone(); v.on_viewport_event(&vp, &ev, w, cx); })).unwrap();
        draw(cx, window);
    };
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| {
        let v = view.read(cx);
        v.ui_ref().and_then(|u| u.count_edit.as_ref()).map(|e| (e.0, e.1.read(cx).focus_handle(cx).is_focused(w), e.1.read(cx).value().to_string()))
    }).unwrap();
    let m = Modifiers::default();
    let drag = |cx: &mut TestAppContext, from: DVec2, to: DVec2| {
        send(cx, ViewportEvent::PointerMove { position: from, modifiers: m });
        send(cx, ViewportEvent::ToolDown { position: from, modifiers: m, click_count: 1 });
        for k in 1..=4 {
            send(cx, ViewportEvent::ToolDrag { position: from + (to - from) * (k as f64 / 4.0) });
        }
    };
    let from = handle(cx, H::MoveY);
    drag(cx, from, from - DVec2::new(0., 50.));
    send(cx, ViewportEvent::ToolUp { position: from - DVec2::new(0., 50.), modifiers: m });
    let held = focus(cx);
    assert!(held.as_ref().is_some_and(|f| f.0 == H::MoveY && f.1), "released: the arrow's box focused: {held:?}");
    // The canvas takes the focus on the press, as the viewport's own mouse-down does.
    let empty = at(cx, -0.04, -0.03);
    cx.update_window(window, |_, w, cx| { let f = view.read(cx).focus.clone(); w.focus(&f, cx); }).unwrap();
    draw(cx, window);
    send(cx, ViewportEvent::PointerMove { position: empty, modifiers: m });
    send(cx, ViewportEvent::ToolDown { position: empty, modifiers: m, click_count: 1 });
    send(cx, ViewportEvent::ToolUp { position: empty, modifiers: m });
    assert_eq!(focus(cx), held, "the empty click: the same box, focused, its value kept");
    keys(cx, window, &["escape"]);
    let from = handle(cx, H::Scale);
    drag(cx, from, from + DVec2::new(8., -8.));
    let scaling = focus(cx);
    assert!(scaling.as_ref().is_some_and(|f| f.0 == H::Scale && f.1 && f.2.starts_with("1.")), "held: the scale box focused: {scaling:?}");
    send(cx, ViewportEvent::ToolUp { position: from + DVec2::new(8., -8.), modifiers: m });
    keys(cx, window, &["secondary-a"]);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("2");
    keys(cx, window, &["enter"]);
    draw(cx, window);
    let typed = focus(cx);
    assert_eq!(typed.map(|f| (f.0, f.1, f.2)), Some((H::Scale, true, "2".to_string())), "Enter: the scale box keeps the typed 2, focused");
}

/// Live sketch-hover-used-states s34: in a sketch, a part's face picked (there by the Dimension tool) marks the row of
/// the feature that made it related, as outside a sketch; the Origin picked alone reads "Point" (sketch-key-l-twice
/// s12) through the same model picks.
#[gpui::test]
fn a_model_face_picked_in_a_sketch_lights_its_feature(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "sketch-face-related");
    let maker = top.depends_on().expect("the face's feature");
    view.update(cx, |v, _| v.selection.clear());
    let (window, view) = sketch_in(cx, window, view, Tool::Select);
    assert!(!cx.update(|cx| view.read(cx).related_features(cx).contains(&maker)));
    cx.update(|cx| view.update(cx, |v, cx| { v.sketch.as_mut().unwrap().model_selection = vec![top.clone()]; cx.notify(); }));
    assert!(cx.update(|cx| view.read(cx).related_features(cx).contains(&maker)), "the picked face's feature lit");
    cx.update(|cx| view.update(cx, |v, cx| { v.sketch.as_mut().unwrap().model_selection = vec![Reference::Origin]; cx.notify(); }));
    draw(cx, window);
    cx.run_until_parked();
    draw(cx, window);
    let r = cx.update(|cx| view.read(cx).ui.measure_readout.iter().map(|r| r["name"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>());
    assert_eq!(r.first().map(String::as_str), Some("Point"), "{r:?}");
}

/// Live sk36-use-edge-dim-line-then-resize s26: a part's top edge taken into a sketch on Top (by a tool, as reference
/// geometry) and a line beside it measure as the edge itself, above the sketch: "Parallel dist" 18.117 for a line
/// 15.107 off an edge 10 up (the dimension between them is 15.107).
#[gpui::test]
fn a_model_edge_taken_into_a_sketch_measures_as_itself(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "sketch-edge-3d-readout");
    let (edge, (x0, x1), y0, h) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        // The part's face away from the sketch plane, and its edge along x farthest out in y.
        let top = b.mesh.edges.iter().flat_map(|e| e.iter().map(|p| p[2])).max_by(|a, b| a.abs().total_cmp(&b.abs())).expect("edges");
        let along_x = |e: &&Vec<[f32; 3]>| e.len() > 1 && e.iter().all(|p| (p[2] - top).abs() < 1e-7 && (p[1] - e[0][1]).abs() < 1e-7);
        let (i, e) = b.mesh.edges.iter().enumerate().filter(|(_, e)| along_x(e)).max_by(|a, b| a.1[0][1].total_cmp(&b.1[0][1])).expect("a top edge along x");
        let xs = e.iter().map(|p| p[0] as f64).fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        (b.edge_refs[i].clone(), xs, e[0][1] as f64, top as f64)
    });
    view.update(cx, |v, _| v.selection.clear());
    let (window, view) = sketch_in(cx, window, view, Tool::Line);
    let (len, y) = (x1 - x0, y0 + 0.3 * (x1 - x0));
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, x0 + 0.2 * len, y), at(cx, x0 + 0.8 * len, y));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape", "escape"]);
    let (line, y1) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).expect("the sketch");
        let (id, a) = d.sketch.entities().find_map(|e| match d.sketch.curve(e.id) { Some(noshape_sketch::Curve2::Line { a, .. }) => Some((e.id, a)), _ => None }).expect("the line");
        (id, view.read(cx).sketch.as_ref().unwrap().frame.to_world(a).y)
    });
    let taken = cx.update(|cx| view.update(cx, |v, cx| v.external_entity(&edge, false, true, cx))).expect("the edge taken in");
    cx.update(|cx| view.update(cx, |v, cx| { v.sketch.as_mut().unwrap().selection = vec![taken, line]; cx.notify(); }));
    draw(cx, window);
    cx.run_until_parked();
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let r = state["measure"]["readout"].as_array().cloned().unwrap_or_default();
    let first = |k: &str| r.first().and_then(|x| x[k].as_str()).unwrap_or("").to_string();
    assert_eq!(first("name"), "Parallel dist", "{r:?}");
    let want = ((y1 - y0).powi(2) + h * h).sqrt() * 1e3;
    let got: f64 = first("value").parse().unwrap_or(f64::NAN);
    assert!((got - want).abs() < 2e-3 && h.abs() > 1e-3, "{got} mm, want {want} (the edge {h} m off the sketch)");
}

/// Live sketch-delete-key-dimensioned s16: a line dimensioned (Enter, Esc, Esc), then clicked at its middle, is selected.
#[gpui::test]
fn a_dimensioned_line_clicked_after_the_tool_is_selected(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-then-select", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, 0.0, 0.0), at(cx, 0.03, 0.0));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape", "escape", "d"]);
    let (mid, place) = (at(cx, 0.015, 0.0), at(cx, 0.015, -0.008));
    click(cx, window, &view, mid);
    click(cx, window, &view, place);
    keys(cx, window, &["enter", "escape", "escape"]);
    let mid = at(cx, 0.015, 0.0);
    click(cx, window, &view, mid);
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let (s, data) = (v.sketch.as_ref().unwrap(), v.sketch_data(cx).unwrap());
        (s.tool, s.selection.iter().map(|e| data.sketch.entity(*e).map(|e| e.kind())).collect::<Vec<_>>(), s.selected_constraints.len())
    });
    assert_eq!(got, (Tool::Select, vec![Some(noshape_sketch::EntityKind::Line)], 0), "the line selected, not its dimension");
}

/// Live (ui-parity sketch-dimension-variable, qa SKETCH-DIM-PLACE-CLICK-SELECTS): on Top a rectangle's bottom line lies
/// in the Front plane; with it picked, a placement click 8 mm under it, over the Front plane, places its dimension (the
/// box open for "#width"), not a second pick of the plane the line lies in, which doesn't light while placing. The pick
/// alone reads its Length, as live's.
#[gpui::test]
fn a_dimension_placed_over_the_plane_its_line_lies_in_opens_its_box(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-place-own-trace", Tool::CornerRect);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, 0.06, 0.0), at(cx, 0.09, 0.02));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    let (line, place) = (at(cx, 0.075, 0.0), at(cx, 0.075, -0.008));
    click(cx, window, &view, line);
    let units = cx.update(|cx| view.read(cx).doc.read(cx).session.doc.settings.units);
    let readout = cx.update(|cx| { let v = view.read(cx); v.sketch.as_ref().unwrap().selection_readout(&v.sketch_data(cx).unwrap(), &units) });
    assert_eq!(readout.iter().map(|(l, t)| (l.as_str(), t.as_str())).collect::<Vec<_>>(), [("Length", "30.000 mm")], "the picked line's readout, as live's");
    // The Front plane under the pointer, as the GPU's pick gives it there.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (vp, at) = (v.viewport.clone(), DVec2::new(place.0, place.1));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
            v.hover = Some(Reference::Plane(DatumPlane::Front));
            // Placing over it, the plane doesn't light (live qa walk 1 w3-placing, qa FEEL-PLANE-LIT-WHILE-DIMENSIONING).
            assert!(v.highlighted_hover(cx).is_empty(), "the Front plane lit while the dimension is placed over it");
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let dims = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().filter(|c| c.kind.is_dimension()).count());
    let text = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|(_, st, _)| st.read(cx).value().to_string()));
    assert_eq!((dims, text.as_deref()), (1, Some("30 mm")), "placed, its box open with the width, the plane not picked");
}

/// qa P0 FEEL-DIM-PICK-READOUT (live cov2-dim-orient, R3): the Dimension tool's picks fill the bottom-right readout,
/// "Point" after the first, "Min dist" after the second, kept while the pointer goes to place it; gone once placed.
#[gpui::test]
fn the_dimension_tools_picks_fill_the_readout(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "dim-readout");
    let readout = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let (data, units) = (v.sketch_data(cx).unwrap(), v.doc.read(cx).session.doc.settings.units);
            v.sketch.as_ref().unwrap().selection_readout(&data, &units).into_iter().map(|(label, _)| label).collect::<Vec<_>>()
        })
    };
    let mut seen = Vec::new();
    click(cx, window, &view, (500., 400.));
    seen.push(readout(cx));
    click(cx, window, &view, (640., 360.));
    seen.push(readout(cx));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: DVec2::new(560., 300.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    seen.push(readout(cx));
    click(cx, window, &view, (560., 300.));
    seen.push(readout(cx));
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(seen, vec![s(&["Point"]), s(&["Min dist"]), s(&["Min dist"]), Vec::new()], "the readout after the first pick, the second, moving to place it, placed");
}

/// Live feel round 2 R3 (qa FEEL-DIM-TWO-POINTS-ZERO): a line from the origin to (30, 20); the Dimension tool's quick
/// clicks on its two ends, the hover still the line from where the pointer was, take the ends, and the dimension placed
/// above-left reads their horizontal distance (was the line and its own end: "0 mm").
#[gpui::test]
fn a_dimension_between_a_lines_ends_clicked_quickly_reads_their_distance(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-two-points", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b, place) = (at(cx, 0.0, 0.0), at(cx, 0.03, 0.02), at(cx, 0.005, 0.025));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    let line = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let e = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        Reference::SketchEntity { sketch: v.sketch.as_ref().unwrap().feature, entity: e.0 }
    });
    for p in [a, b] {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let (vp, at) = (v.viewport.clone(), DVec2::new(p.0, p.1));
                v.hover = Some(line.clone());
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
            });
        })
        .unwrap();
        draw(cx, window);
    }
    let picks = cx.update(|cx| { let v = view.read(cx); let d = v.sketch_data(cx).unwrap(); v.sketch.as_ref().unwrap().tool_picks().iter().map(|e| d.sketch.kind(*e)).collect::<Vec<_>>() });
    assert_eq!(picks, [Some(noshape_sketch::EntityKind::Point); 2], "both ends picked, not the line");
    let origin = cx.update(|cx| { let v = view.read(cx); let d = v.sketch_data(cx).unwrap(); v.sketch.as_ref().unwrap().tool_picks().iter().any(|e| crate::sketch_mode::is_origin(&d.sketch, *e)) });
    assert!(!origin, "the line's start, not the Origin under it (live sk-1 dim-hv-two-points)");
    // (The ends where the clicks' pixels put them, about 30 mm apart across: live's 29.548 mm.)
    let across = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let (a, b) = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).and_then(|e| d.sketch.endpoints(e.id)).unwrap();
        (d.sketch.point(b).unwrap().x - d.sketch.point(a).unwrap().x).abs() * 1e3
    });
    click(cx, window, &view, place);
    let text = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|(_, st, _)| st.read(cx).value().to_string()));
    let value: f64 = text.as_deref().and_then(|t| t.strip_suffix(" mm")).and_then(|t| t.parse().ok()).unwrap_or(0.0);
    assert!((value - across).abs() < 1e-3 && (across - 30.0).abs() < 1.0, "the ends' horizontal distance {across} mm: {text:?}");
}

/// Live2 11-17 sketch-dim-sel: with the Dimension tool a pick previews the dimension at once (the line kept selected);
/// the placement click creates it and opens its box, the measured value with its unit pre-selected; Esc in the box
/// keeps the dimension, the tool on; "1abc" Enter keeps the box (invalid), the first Esc empties it with the box open,
/// the second closes it and ends the tool; Esc after a pick drops it and ends the tool; Delete on a rectangle side
/// takes the line and every constraint on it, the rest staying.
#[gpui::test]
fn the_dimension_tool_flow_as_lives(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-flow", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (650., 420.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    let dims = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().filter(|c| c.kind.is_dimension()).count());
    let tool = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.tool));
    let pointer = |cx: &mut TestAppContext, at: (f64, f64)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: DVec2::new(at.0, at.1), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    // The sides' middles on screen: top, left, bottom, right.
    let mids: Vec<(f64, f64)> = {
        let m = cx.update(|cx| {
            let d = view.read(cx).sketch_data(cx).unwrap();
            let ms: Vec<DVec2> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| { let (a, b) = d.sketch.endpoints(e.id)?; Some((d.sketch.point(a)? + d.sketch.point(b)?) * 0.5) }).collect();
            let by = |f: &dyn Fn(&DVec2) -> f64| *ms.iter().max_by(|a, b| f(a).total_cmp(&f(b))).unwrap();
            [by(&|p| p.y), by(&|p| -p.x), by(&|p| -p.y), by(&|p| p.x)]
        });
        m.iter().map(|q| { let p = on_screen(cx, &view, *q); (p.x, p.y) }).collect()
    };
    let off = |p: (f64, f64), dx: f64, dy: f64| (p.0 + dx, p.1 + dy);
    let input = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).dim_input.as_ref().map(|(_, st, _)| { let s = st.read(cx); (s.value().to_string(), s.selected_range()) }));
    // A pick, the preview following the pointer, the placement.
    click(cx, window, &view, mids[0]);
    pointer(cx, off(mids[0], 0., -40.));
    let preview = cx.update(|cx| { let v = view.read(cx); v.sketch.as_ref().unwrap().dimension_preview(&v.sketch_data(cx).unwrap()).is_some() });
    let state = cx.update(|cx| { let v = view.read(cx); let ed = v.sketch.as_ref().unwrap(); (ed.tool, ed.tool_picks(), ed.selection.clone(), v.sketch_data(cx).unwrap().sketch.entities().count()) });
    assert!(preview && dims(cx) == 0, "the pick previews (nothing added yet): {state:?}");
    click(cx, window, &view, off(mids[0], 0., -40.));
    let (text, sel) = input(cx).expect("the placed dimension's box");
    assert!(dims(cx) == 1 && text.ends_with(" mm") && sel == (0..text.len()), "created at once, its box the measured value pre-selected: {text:?} {sel:?}");
    keys(cx, window, &["escape"]);
    assert!(input(cx).is_none() && dims(cx) == 1 && tool(cx) == Some(Tool::Dimension), "Esc in the box: the dimension kept, the tool on");
    // "1abc" Enter, Esc, Esc.
    click(cx, window, &view, mids[1]);
    pointer(cx, off(mids[1], -40., 0.));
    click(cx, window, &view, off(mids[1], -40., 0.));
    input(cx).expect("the second box");
    keys(cx, window, &["1", "a", "b", "c", "enter"]);
    let got = (input(cx), cx.update(|cx| view.read(cx).ui.dim_invalid), cx.update(|cx| view.read(cx).message.clone()));
    assert!(got.0.as_ref().is_some_and(|t| t.0 == "1abc") && got.1, "\"1abc\" Enter: the box stays, invalid: {got:?}");
    keys(cx, window, &["escape"]);
    assert_eq!(input(cx).map(|t| t.0).as_deref(), Some("0 mm"), "the first Esc empties the box to 0 mm, the box open (live dimbox-esc-1125)");
    keys(cx, window, &["escape"]);
    // (Live sketch-dim-typed-text: the second Esc ends the tool too.)
    assert!(input(cx).is_none() && dims(cx) == 2 && tool(cx) == Some(Tool::Select), "the second Esc closes it, the dimension kept");
    // Esc after a pick: dropped, the tool off.
    keys(cx, window, &["d"]);
    click(cx, window, &view, mids[2]);
    keys(cx, window, &["escape"]);
    assert!(dims(cx) == 2 && tool(cx) == Some(Tool::Select), "Esc before placing: nothing added, the tool off: {:?}", tool(cx));
    // Delete on the right side: it and every constraint on it go.
    let (right, before, on_it) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let right = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).max_by(|a, b| {
            let mx = |e: &noshape_sketch::Entity| d.sketch.curve(e.id).map_or(0.0, |c| c.point(0.5).x);
            mx(a).total_cmp(&mx(b))
        }).unwrap().id;
        let (pa, pb) = d.sketch.endpoints(right).unwrap();
        // (The corners stay with the other sides, and so do the constraints on them.)
        let _ = (pa, pb);
        let on = d.sketch.constraints().filter(|c| c.kind.entities().contains(&right)).count();
        (right, d.sketch.constraints().count(), on)
    });
    click(cx, window, &view, mids[3]);
    keys(cx, window, &["delete"]);
    let (gone, after) = cx.update(|cx| { let d = view.read(cx).sketch_data(cx).unwrap(); (d.sketch.entity(right).is_none(), d.sketch.constraints().count()) });
    assert!(gone && after == before - on_it, "Delete: the line and its {on_it} constraints go, the rest stays ({before} -> {after})");
}

/// Live B373 hs373-sk-sel-line-dim-tool, -sk-dim-tool-first: d with a line selected clears the selection and takes no
/// first pick (no preview follows); after a line picked, empty space previews its length and the other line hovered
/// previews the angle between them, empty space the length again.
#[gpui::test]
fn the_dimension_tool_previews_what_its_second_pick_would_make(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim373", Tool::Line);
    let sk = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y) * 1e-3); (p.x, p.y) };
    let line2 = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let mut second = None;
                v.with_sketch(cx, |_, data| {
                    data.sketch.add_line(DVec2::new(5., 10.) * 1e-3, DVec2::new(25., 10.) * 1e-3);
                    second = Some(data.sketch.add_line(DVec2::new(5., 20.) * 1e-3, DVec2::new(25., 25.) * 1e-3));
                });
                v.activate_tool(Tool::Select, w, cx);
                second.unwrap()
            })
        })
        .unwrap();
    draw(cx, window);
    let pointer = |cx: &mut TestAppContext, at: (f64, f64)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: DVec2::new(at.0, at.1), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let preview = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.sketch.as_ref().unwrap().dimension_preview(&v.sketch_data(cx).unwrap()).map(|(k, _, _)| format!("{k:?}").split(['(', ' ', '{']).next().unwrap().to_string())
    });
    let (first, second, empty) = (sk(cx, 15., 10.), sk(cx, 15., 22.5), sk(cx, 15., 40.));
    pointer(cx, first);
    click(cx, window, &view, first);
    let selected = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.len());
    assert_eq!(selected, 1, "the line selected");
    keys(cx, window, &["d"]);
    pointer(cx, empty);
    let got = cx.update(|cx| { let ed = view.read(cx).sketch.as_ref().unwrap(); (ed.tool, ed.selection.len(), ed.tool_picks().len()) });
    assert_eq!((got, preview(cx)), ((Tool::Dimension, 0, 0), None), "d with the line selected: (tool, selection, picks), preview");
    pointer(cx, first);
    click(cx, window, &view, first);
    let mut seen = Vec::new();
    for (at, hover) in [(empty, None), (second, Some(line2)), (empty, None)] {
        pointer(cx, at);
        cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().hover = hover));
        seen.push(preview(cx).unwrap_or_default());
    }
    let length = seen[0].clone();
    assert!(!length.is_empty() && !length.contains("Angle"), "the first line's length follows the pointer: {seen:?}");
    assert!(seen[1].contains("Angle") && seen[2] == length, "the other line hovered previews the angle, empty space the length again: {seen:?}");
}

/// qa 11-17 SKSNAP-REACH (live 11-17 sketch-snap-1117 row 1): another sketch's point takes a line's end from 6–7 px
/// along x (its 15 px square), with no hover of it (the GPU's point pick reaches 5 px).
#[gpui::test]
fn another_sketchs_point_snaps_from_its_square(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "other-sketch-point", Tool::Point);
    click(cx, window, &view, (700., 250.));
    keys(cx, window, &["escape"]);
    let q = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).filter_map(|e| d.sketch.point(e.id)).last().unwrap()
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    sketch_in(cx, window, view.clone(), Tool::Line);
    click(cx, window, &view, (450., 400.));
    let wpp = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    let at = |cx: &mut TestAppContext, dx: f64| {
        let p = on_screen(cx, &view, q + DVec2::new(dx * wpp, 0.0));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().inference.as_ref().is_some_and(|i| (i.position - q).length() < 1e-7))
    };
    assert!(!at(cx, 12.0), "12 px off: free");
    // Live 6-7 px (qa 11-18 SKSNAP-REACH): 7 px lights coming from outside.
    assert!(at(cx, 7.0), "7 px along x: on the point");
    assert!(!at(cx, 12.0), "12 px off: free again");
    assert!(at(cx, 6.5), "6.5 px along x: on the point");
    // Live 11-18 use-glyph: the click makes one Coincident to the point and uses nothing: no use glyph, the point not
    // drawn in this sketch.
    let p = on_screen(cx, &view, q + DVec2::new(6.5 * wpp, 0.0));
    click(cx, window, &view, (p.x, p.y));
    let (coincident, used, uses) = cx.update(|cx| {
        let v = view.read(cx);
        let (d, ed) = (v.sketch_data(cx).unwrap(), v.sketch.as_ref().unwrap());
        let ext = |e: noshape_sketch::EntityId| d.sketch.entity(e).is_some_and(|x| x.external);
        let coincident = d.sketch.constraints().filter(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a, b } if ext(a) || ext(b))).count();
        let used = d.sketch.entities().filter(|e| e.external && !e.reference_only && e.kind() == noshape_sketch::EntityKind::Point).count();
        (coincident, used, ed.constraint_glyphs(&d).iter().filter(|g| g.icon == "use").count())
    });
    assert_eq!((coincident, used, uses), (1, 0, 0), "(a Coincident to the point, used points, use glyphs)");
}

/// lead 11-18 (the user's hat15b, Sketch 1: its used point stored 1.07 mm off the vertex it names): a model vertex on the
/// sketch plane snaps to the vertex's own point, not the display mesh's f32 copy of it (34.749999642 for 34.75 mm), and
/// the point the click stores is that point.
#[gpui::test]
fn a_model_vertex_snaps_to_its_exact_point(cx: &mut TestAppContext) {
    let (window, view, _top, _bottom) = block_part(cx, "model-vertex-exact");
    let (_window, view) = sketch_in(cx, window, view, Tool::Line);
    // A corner of the block on the sketch plane, its exact point and its name.
    let (r, exact) = cx.update(|cx| {
        let v = view.read(cx);
        let frame = v.sketch.as_ref().unwrap().frame;
        let c = v.context.as_ref().unwrap();
        let b = c.bodies.iter().find(|b| b.vertices.len() == 8).expect("the block");
        b.vertices
            .iter()
            .enumerate()
            .filter_map(|(i, n)| Some((Reference::Vertex((**n).clone()), b.shape.sub_shape(noshape_kernel::ShapeType::Vertex, i).ok()?.vertex_point().ok()?)))
            .find(|(_, w)| (frame.to_world(frame.to_local(*w)) - *w).length() < 1e-9)
            .map(|(r, w)| (r, frame.to_local(w)))
            .expect("a corner on the plane")
    });
    let snap = cx.update(|cx| {
        let v = view.read(cx);
        let wpp = v.sketch.as_ref().unwrap().world_per_px;
        v.model_snap_of(&r, exact + DVec2::new(3.0 * wpp, 2.0 * wpp), v.viewport.read(cx))
    });
    let Some(crate::sketch_mode::ExternalSnap::Vertex { position, .. }) = snap else { panic!("a vertex snap: {snap:?}") };
    assert!((position - exact).length() < 1e-12, "the vertex's own point: {position} vs {exact}");
}

/// qa 11-17 SKSNAP-MODEL-EDGE (live 11-17 sketch-snap-1117 rows 1, 3): in a new sketch on Top under a block, the
/// block's edge on the plane takes a line's end 2 px off it (COINCIDENT with the edge used) and offers its midpoint at
/// its middle, with no hover of it (in a normal view the block's top edge is drawn over it and is the one lit).
#[gpui::test]
fn a_model_edge_on_the_sketch_plane_snaps_unhovered(cx: &mut TestAppContext) {
    let (window, view, _top, _bottom) = block_part(cx, "model-edge-snap");
    sketch_in(cx, window, view.clone(), Tool::Line);
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        super::model_straight_edges(&v.display, &ed.frame).into_iter().max_by(|a, b| ((a.1 + a.2).x).total_cmp(&(b.1 + b.2).x)).map(|(_, a, z)| (a, z)).expect("an edge on the plane")
    });
    let (a, z) = edge;
    let pointer = |cx: &mut TestAppContext, q: DVec2| {
        let at = on_screen(cx, &view, q);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        at
    };
    let inference = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().inference.as_ref().map(|i| (i.kind, i.position)));
    let wpp = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    // (Clear of the level's 7 px band at the middle, as live's start: a level crossing the edge there is taken instead.)
    let start = on_screen(cx, &view, (a + z) * 0.5 + DVec2::new(0.02, 20.0 * wpp));
    click(cx, window, &view, (start.x, start.y));
    let mid = (a + z) * 0.5;
    pointer(cx, mid + DVec2::new(3.0 * wpp, 0.0));
    let at_mid = inference(cx);
    assert!(at_mid.is_some_and(|(k, q)| k == noshape_sketch::InferenceKind::Midpoint && (q - mid).length() < 1e-9), "the edge's middle: its midpoint, {at_mid:?}");
    let off = a + (z - a) * 0.3 + DVec2::new(2.0 * wpp, 0.0);
    let at = pointer(cx, off);
    let on = inference(cx);
    assert!(on.is_some_and(|(_, q)| (q.x - a.x).abs() < 1e-7), "2 px off the edge: on it, {on:?}");
    click(cx, window, &view, (at.x, at.y));
    let (end, coincident) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let line = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external).map(|e| e.id).unwrap();
        let (_, b) = d.sketch.endpoints(line).unwrap();
        let used: Vec<noshape_sketch::EntityId> = d.sketch.entities().filter(|e| e.external).map(|e| e.id).collect();
        (d.sketch.point(b).unwrap(), d.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a: p, b: q } if (p == b && used.contains(&q)) || (q == b && used.contains(&p)))))
    });
    // (Within the edge's f32 mesh precision.)
    assert!((end.x - a.x).abs() < 1e-7 && coincident, "the end on the edge (x {}), coincident with it: {end:?}, {coincident}", a.x);
}

/// Live sketch-undo-in-line-tool s7: Ctrl+Z in the middle of a line chain takes the last line off and ends the tool.
#[gpui::test]
fn undo_in_a_line_chain_ends_the_tool(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-undo-ends-tool", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    for (x, y) in [(0., 0.), (0.02, 0.), (0.02, 0.015)] {
        let q = at(cx, x, y);
        click(cx, window, &view, q);
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(false, w, cx))).unwrap();
    draw(cx, window);
    let (tool, lines) = cx.update(|cx| {
        let v = view.read(cx);
        (v.sketch.as_ref().unwrap().tool, v.sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count())
    });
    assert_eq!((tool, lines), (Tool::Select, 1), "one line left, no tool");
}

/// Live sketch-key-t-after-line s9-10: Tangent's click on a line's end picks the line (the selection counts it); a click
/// off the sketch drops the pick.
#[gpui::test]
fn tangent_on_a_line_end_picks_the_line(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-tangent-end", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    for (x, y) in [(0., 0.), (0.02, 0.)] {
        let q = at(cx, x, y);
        click(cx, window, &view, q);
    }
    keys(cx, window, &["escape", "escape", "t"]);
    let end = at(cx, 0.02, 0.);
    click(cx, window, &view, end);
    let picks = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        (ed.tool, ed.tool_picks().iter().map(|e| d.sketch.kind(*e)).collect::<Vec<_>>())
    });
    assert_eq!(picks(cx), (Tool::Constraint(crate::sketch_mode::ConstraintTool::Tangent), vec![Some(noshape_sketch::EntityKind::Line)]), "the line picked");
    let off = at(cx, 0.03, 0.01);
    click(cx, window, &view, off);
    assert_eq!(picks(cx).1, vec![], "the pick dropped");
}

/// Live sketch-delete-key-dimensioned s16-17: with the line dimensioned (placed 8 mm under it), a click on the line
/// selects it and Delete takes it off with its dimension.
#[gpui::test]
fn a_dimensioned_line_clicked_is_selected_and_deleted(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-dim-line-delete", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    for (x, y) in [(0., 0.), (0.03, 0.)] {
        let q = at(cx, x, y);
        click(cx, window, &view, q);
    }
    keys(cx, window, &["escape", "escape", "d"]);
    let (line, place) = (at(cx, 0.015, 0.), at(cx, 0.015, -0.008));
    click(cx, window, &view, line);
    click(cx, window, &view, place);
    keys(cx, window, &["enter", "escape", "escape"]);
    click(cx, window, &view, line);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        let lines = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count();
        (ed.selection.iter().map(|e| d.sketch.kind(*e)).collect::<Vec<_>>(), ed.selected_constraints.len(), lines, d.sketch.constraints().filter(|c| c.kind.is_dimension()).count())
    });
    assert_eq!(state(cx), (vec![Some(noshape_sketch::EntityKind::Line)], 0, 1, 1), "the line selected (hover {:?})", cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover, ed.hover_constraint))));
    keys(cx, window, &["delete"]);
    assert_eq!(state(cx), (vec![], 0, 0, 0), "the line and its dimension deleted");
}

/// SKETCH-START-ON-AXIS-EXTRA-VERTICAL (live ps-undo-redo-keys s5): a line started 2 px off the block's corner on the
/// sketch plane, under the block's top in a normal view (not hovered), starts at the corner, COINCIDENT with it, and
/// gets no alignment (ours took the edge beside it and a VERTICAL to the Origin).
#[gpui::test]
fn a_model_vertex_on_the_sketch_plane_snaps_unhovered(cx: &mut TestAppContext) {
    let (window, view, _top, _bottom) = block_part(cx, "model-vertex-snap");
    sketch_in(cx, window, view.clone(), Tool::Line);
    let (corner, wpp) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let corner = super::model_plane_vertices(&v.display, &ed.frame).into_iter().map(|(_, q)| q).max_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y))).expect("a vertex on the plane");
        (corner, ed.world_per_px)
    });
    let start = on_screen(cx, &view, corner + DVec2::new(2.0 * wpp, 2.0 * wpp));
    click(cx, window, &view, (start.x, start.y));
    let end = on_screen(cx, &view, corner + DVec2::new(40.0 * wpp, 60.0 * wpp));
    click(cx, window, &view, (end.x, end.y));
    let (a, coincident, aligned) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let line = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external).map(|e| e.id).unwrap();
        let (a, _) = d.sketch.endpoints(line).unwrap();
        let used: Vec<noshape_sketch::EntityId> = d.sketch.entities().filter(|e| e.external).map(|e| e.id).collect();
        let coincident = d.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a: p, b: q } if (p == a && used.contains(&q)) || (q == a && used.contains(&p))));
        let aligned = d.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Vertical { a: p, b: Some(q) } | noshape_sketch::ConstraintKind::Horizontal { a: p, b: Some(q) } if p == a || q == a));
        (d.sketch.point(a).unwrap(), coincident, aligned)
    });
    // (Within the vertex's f32 mesh precision.)
    assert!((a - corner).length() < 1e-7 && coincident && !aligned, "the start at the corner {corner:?}, coincident with it, no alignment: {a:?}, {coincident}, {aligned}");
}

/// User P0 11-12 (hat15b, 5th report): a line's end over a point, hovered, then clicked: the end is the point.
/// Live (behaviours "sketch snapping and hover"): a point takes the end from 8–9 px (a line from 7); here 7.8 px.
fn a_line_ends_on_the_hovered_point(cx: &mut TestAppContext, scale: f32) {
    let (window, view) = sketch_with(cx, &format!("hover-snap-{scale}"), Tool::Point);
    cx.update_window(window, |_, w, _| w.set_scale_factor(scale)).unwrap();
    draw(cx, window);
    // (Off the origin's horizontal and vertical, which it would snap to.)
    click(cx, window, &view, (700., 250.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    let found = |cx: &gpui_kit::App| {
        let v = view.read(cx);
        let data = v.sketch_data(cx)?;
        // (The placed point: the first is the origin's hidden one.)
        let point = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).last()?.id;
        let r = Reference::SketchEntity { sketch: v.sketch.as_ref()?.feature, entity: point.0 };
        Some((point, v.built.as_ref()?.picks.ids_for(&r).first().copied()?))
    };
    wait_until(cx, window, |cx| found(cx).is_some());
    let (point, pick) = cx.update(|cx| found(cx)).expect("the point is pickable");
    click(cx, window, &view, (450., 170.));
    let at = DVec2::new(706., 255.);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            for ev in [
                ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() },
                // The GPU's hover pick, after the move.
                ViewportEvent::Hover(Some(pick)),
                ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 },
                ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() },
            ] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        });
    })
    .unwrap();
    draw(cx, window);
    let (ends, at_point, coincident) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let ends = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| e.endpoints()).collect::<Vec<_>>();
        let end = ends.first().map(|e| e.1);
        let at_point = end.and_then(|e| Some((data.sketch.point(e)? - data.sketch.point(point)?).length()));
        let coincident = end.is_some_and(|e| e == point || data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a, b } if (a, b) == (e, point) || (a, b) == (point, e))));
        (ends, at_point, coincident)
    });
    assert_eq!(ends.len(), 1, "one line: {ends:?}");
    assert!(coincident && at_point.is_some_and(|d| d < 1e-12), "the line ends on the hovered point (scale {scale}): {at_point:?} off, coincident {coincident}");
}

#[gpui::test]
fn a_line_ends_on_the_hovered_point_at_scale_1(cx: &mut TestAppContext) {
    a_line_ends_on_the_hovered_point(cx, 1.0);
}

#[gpui::test]
fn a_line_ends_on_the_hovered_point_at_scale_2(cx: &mut TestAppContext) {
    a_line_ends_on_the_hovered_point(cx, 2.0);
}

/// Live (behaviours "sketch snapping and hover", 11-12): a point dragged to 7 px off a line lands on it, coincident;
/// at 9 px it stays where it is dropped.
#[gpui::test]
fn a_dragged_point_lands_on_a_line_within_7_px(cx: &mut TestAppContext) {
    for (off, lands) in [(7.0, true), (9.0, false)] {
        let (window, view) = sketch_with(cx, &format!("drag-onto-line-{off}"), Tool::Line);
        click(cx, window, &view, (450., 150.));
        click(cx, window, &view, (750., 150.));
        keys(cx, window, &["escape", "escape"]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Point, w, cx))).unwrap();
        draw(cx, window);
        click(cx, window, &view, (620., 250.));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
        draw(cx, window);
        drag(cx, window, &view, (620., 250.), (620., 150. + off), 8);
        let (on_line, coincident, dbg) = cx.update(|cx| {
            let data = view.read(cx).sketch_data(cx).unwrap();
            let line = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
            let point = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).max().unwrap();
            let q = data.sketch.point(point).unwrap();
            let on_line = data.sketch.curve(line).unwrap().closest(q).2 < 1e-12;
            let coincident = data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a, b } if (a, b) == (point, line) || (a, b) == (line, point)));
            (on_line, coincident, format!("{q:?} {:?} {:?}", data.sketch.curve(line), view.read(cx).sketch.as_ref().map(|e| e.world_per_px)))
        });
        assert_eq!((on_line, coincident), (lands, lands), "a point dropped {off} px off the line: {dbg}");
    }
}

/// Live2 "feel (sketch)" (3): in a sketch with no tool, Ctrl+click on an entity opens the sketch's context menu (as a
/// right-click) and doesn't toggle the selection.
#[gpui::test]
fn ctrl_click_in_a_sketch_opens_its_context_menu(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "ctrl-click-menu", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (700., 400.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let at = DVec2::new(600., 400.);
    let ctrl = Modifiers { control: true, ..Default::default() };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: ctrl }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: ctrl, click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: ctrl }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).context_menu.is_some()), "the sketch's context menu opened");
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.is_empty()), "the selection didn't toggle");
}

/// ui-parity sketch-offset under load (vibe6 11-13): the GPU's pick of a line is narrower than live's sketch reach,
/// so with the pointer near a line but nothing of the sketch in the GPU's pick, nothing lit and a quick click took the
/// line while a later one didn't. What a click there takes (the line, within reach) lights, and the click selects it.
#[gpui::test]
fn a_line_in_reach_lights_and_is_clicked_when_the_gpu_pick_misses_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "reach-not-gpu", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (700., 400.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let (line, at) = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        let line = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        let Some(noshape_sketch::Curve2::Line { a, b }) = data.sketch.curve(line) else { panic!("a line") };
        let vp = v.viewport.read(cx);
        let (sa, sb) = (vp.project(ed.frame.to_world(a)).unwrap(), vp.project(ed.frame.to_world(b)).unwrap());
        // (Within live's 5 px pick square round the pointer's pixel.)
        (line, (sa + sb) * 0.5 + (sb - sa).perp().normalize() * 4.0)
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(None), w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(line), "the line in reach lights");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone()), vec![line], "the click selects it");
}

/// The user's recording (11-17, lead-scratch/vid/hover): in a sketch on Top, the pointer coming onto the sketch's line
/// in front of the Front plane lit the plane, and the light went stale. The GPU's pick stayed the plane, so no new
/// hover came and what is in reach under the pointer wasn't asked again. Each move asks again: the line lights, and
/// the plane once the pointer is off the line.
#[gpui::test]
fn a_line_lights_over_the_plane_the_gpu_pick_keeps(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "line-over-plane", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (700., 400.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let (line, on, off, plane) = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        let line = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        let Some(noshape_sketch::Curve2::Line { a, b }) = data.sketch.curve(line) else { panic!("a line") };
        let vp = v.viewport.read(cx);
        let (sa, sb) = (vp.project(ed.frame.to_world(a)).unwrap(), vp.project(ed.frame.to_world(b)).unwrap());
        let n = (sb - sa).perp().normalize();
        let plane = v.built.as_ref().unwrap().picks.ids_for(&Reference::Plane(DatumPlane::Front)).first().copied().expect("the Front plane's pick");
        (line, (sa + sb) * 0.5 + n * 3.0, (sa + sb) * 0.5 + n * 60.0, plane)
    });
    let (end, by_end, line_pick) = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        let Some(noshape_sketch::Curve2::Line { b, .. }) = data.sketch.curve(line) else { panic!("a line") };
        let end = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Point && data.sketch.point(e.id).is_some_and(|q| (q - b).length() < 1e-9)).unwrap().id;
        let vp = v.viewport.read(cx);
        let at = vp.project(ed.frame.to_world(data.sketch.point(end).unwrap())).unwrap();
        let picks = &v.built.as_ref().unwrap().picks;
        (end, at + DVec2::new(-2.0, 4.0), picks.ids_for(&Reference::SketchEntity { sketch: ed.feature, entity: line.0 }).first().copied().unwrap())
    });
    let move_to = |cx: &mut TestAppContext, at: DVec2, gpu: Option<Option<u32>>| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                vp.update(cx, |vp, _| vp.place_pointer(at));
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
                if let Some(id) = gpu {
                    v.on_viewport_event(&vp, &ViewportEvent::Hover(id), w, cx);
                }
            });
        })
        .unwrap();
        draw(cx, window);
    };
    let lit = |cx: &mut TestAppContext| cx.update(|cx| (view.read(cx).sketch.as_ref().unwrap().hover, view.read(cx).hover.clone()));
    move_to(cx, off, Some(Some(plane)));
    assert_eq!(lit(cx), (None, Some(Reference::Plane(DatumPlane::Front))), "off the line: the plane");
    move_to(cx, on, None);
    assert_eq!(lit(cx).0, Some(line), "onto the line, the GPU's pick still the plane: the line lights");
    move_to(cx, off, None);
    assert_eq!(lit(cx), (None, Some(Reference::Plane(DatumPlane::Front))), "off it again: the plane, not a stale line");
    // Beside the line's end, the GPU's pick the line: the end point in its reach wins (live: a point beats its lines).
    move_to(cx, by_end, Some(Some(line_pick)));
    assert_eq!(lit(cx).0, Some(end), "by the end: the point");
}

/// Live (live2 11-17 tools-planes): with a drawing tool active, before the first click and mid-line, no plane
/// pre-highlights (ours lit the Front plane orange under a line being drawn).
#[gpui::test]
fn no_plane_lights_while_a_line_is_drawn(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "no-plane-mid-line", Tool::Line);
    draw(cx, window);
    let plane = cx.update(|cx| view.read(cx).built.as_ref().unwrap().picks.ids_for(&Reference::Plane(DatumPlane::Front)).first().copied().expect("the Front plane's pick"));
    let hover = |cx: &mut TestAppContext, at: (f64, f64)| {
        let at = DVec2::new(at.0, at.1);
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                vp.update(cx, |vp, _| vp.place_pointer(at));
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(plane)), w, cx);
            });
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).hover.clone())
    };
    assert_eq!(hover(cx, (800., 300.)), None, "before the first click");
    click(cx, window, &view, (500., 400.));
    assert_eq!(hover(cx, (800., 300.)), None, "mid-line");
}

/// ui-parity sketch-constraint-refusals step 58 (qa 11-12): a click on a small circle's rim, its centre 11 px away. Our
/// pick pass reaches a point from about 12 px and points win, so the GPU's hover was the centre; held to live's reach
/// (a point 10 px) the circle under the pointer is what lights and what the click selects, as live.
#[gpui::test]
fn a_circles_rim_lights_and_selects_the_circle_not_its_centre_beyond_reach(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "rim-not-centre", Tool::Circle);
    click(cx, window, &view, (600., 400.));
    click(cx, window, &view, (611., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let ids = |cx: &gpui_kit::App| {
        let v = view.read(cx);
        let data = v.sketch_data(cx)?;
        let feature = v.sketch.as_ref()?.feature;
        let circle = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle)?.id;
        let centre = data.sketch.entity(circle)?.center()?;
        let pick = v.built.as_ref()?.picks.ids_for(&Reference::SketchEntity { sketch: feature, entity: centre.0 }).first().copied()?;
        Some((circle, pick))
    };
    // The circle's picks come with a build on the background threads (a loaded land server takes seconds).
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && ids(cx).is_some());
    let (circle, centre_pick) = cx.update(|cx| ids(cx)).expect("the circle and its centre's pick");
    // The rim point farthest from the centre on screen (the view is isometric): beyond a point's 10 px reach.
    let (at, off) = cx.update(|cx| {
        let v = view.read(cx);
        let (vp, frame) = (v.viewport.read(cx), v.sketch.as_ref().unwrap().frame);
        let Some(noshape_sketch::Curve2::Circle { center, radius }) = v.sketch_data(cx).unwrap().sketch.curve(circle) else { panic!("a circle") };
        // (A pointer pixel stands for its centre: the point under it is half a pixel on.)
        let screen = |q: DVec2| vp.project(frame.to_world(q)).unwrap() - DVec2::new(0.5, -0.5);
        let c = screen(center);
        (0..72).map(|k| screen(center + DVec2::from_angle(k as f64 * 5f64.to_radians()) * radius)).map(|s| (s, (s - c).length())).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
    });
    assert!(off > 10.5, "the rim {off} px from the centre");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(centre_pick)), w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(circle), "the circle lights, not its centre");
    // A second after the viewport opened (a loaded land server, 11-25): a click sent without a press is no long press.
    let later = std::time::Instant::now() + std::time::Duration::from_secs(1);
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || later)));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone()), vec![circle], "the click selects the circle");
}


/// User 11-12 (hat15b, 6th report): an open sketch that is under defined shows the feature list's under-defined
/// badge on its row, as once it is closed.
#[gpui::test]
fn an_open_under_defined_sketch_has_the_rows_badge(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "open-underdefined");
    // The sketch's edits superseded entering it's background run: nothing stays pending (it kept the working
    // overlay up until the sketch closed).
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).pending.is_none()), "nothing pending in the open sketch");
    let under = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let id = v.sketch.as_ref().unwrap().feature;
        v.display.feature_state(id).map(|s| (s.status, s.underdefined))
    });
    assert_eq!(under(cx), Some((noshape_model::display::FeatureStatus::Ok, true)), "the open sketch's state");
    // Its line's end dragged (the user's flow): still under defined, open and once closed.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    drag(cx, window, &view, (640., 360.), (660., 330.), 6);
    assert_eq!(under(cx), Some((noshape_model::display::FeatureStatus::Ok, true)), "after a drag");
    let id = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && view.read(cx).display.feature_state(id).is_some_and(|s| s.status != noshape_model::display::FeatureStatus::RolledBack));
    assert_eq!(cx.update(|cx| view.read(cx).display.feature_state(id).map(|s| s.underdefined)), Some(true), "closed");
}

/// Live cn163-sym-lines s44 (hover-pick-1120: a line's end takes over 8 px before it, the line back at 9): a click on a
/// line 9.4 px from its start takes the line; 7 px from its end, the end. A level line: the end's pick square is 8 px
/// per axis (tarc581), so on a slanted line 9.4 px is still inside it.
#[gpui::test]
fn a_click_on_a_line_past_its_ends_reach_takes_the_line(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "line-past-end-reach", Tool::Line);
    let (a, b) = (glam::DVec2::new(500., 300.), glam::DVec2::new(650., 300.));
    click(cx, window, &view, (a.x, a.y));
    click(cx, window, &view, (b.x, b.y));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let (line, end) = cx.update(|cx| {
        let sk = view.read(cx).sketch_data(cx).unwrap().sketch.clone();
        let l = sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap();
        (l, sk.endpoints(l).unwrap().1)
    });
    let dir = (b - a).normalize();
    for (q, want) in [(a + dir * 9.4, line), (b - dir * 7.0, end)] {
        cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection.clear()));
        click(cx, window, &view, (q.x, q.y));
        let sel = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone());
        assert_eq!(sel, vec![want], "at {q}");
    }
}

/// qa session-1118 (live): with no tool, a rectangle's corner selected, then a click on the sketch's Origin: both
/// selected, and i makes the corner coincident with it (ours: the Origin click cleared the selection). The Origin
/// clicked in the graphics measures with the corner (live sp202-arc-centre-origin: "Min dist").
#[gpui::test]
fn a_corner_and_the_origin_selected_take_a_coincident(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "origin-coincident", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let corner = cx.update(|cx| {
        let sk = view.read(cx).sketch_data(cx).unwrap().sketch.clone();
        let l = sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap();
        sk.endpoints(l).unwrap().0
    });
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::ZERO).unwrap());
    cx.update_window(window, |_, _, cx| view.update(cx, |v, _| {
        v.sketch.as_mut().unwrap().selection = vec![corner];
        // (The GPU's pick under the pointer there.)
        v.hover = Some(Reference::Origin);
    }))
    .unwrap();
    click(cx, window, &view, (origin.x, origin.y));
    let (sel, model) = cx.update(|cx| {
        let ed = view.read(cx).sketch.as_ref().unwrap();
        (ed.selection.clone(), ed.model_selection.clone())
    });
    assert_eq!((sel, model), (vec![corner], vec![Reference::Origin]), "both selected");
    draw(cx, window);
    cx.run_until_parked();
    draw(cx, window);
    let r = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"]["readout"][0]["name"].clone()).unwrap();
    assert_eq!(r, "Min dist");
    keys(cx, window, &["i"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.point(corner).unwrap());
    assert!(at.length() < 1e-9, "the corner on the Origin: {at}");
}

/// Live2 sketch-state (11-17): a free line's sketch is under defined (the row's badge, the line and its ends blue);
/// Fix on the line holds the line (black) but not its ends (blue, free along it), the badge stays; a HORIZONTAL on
/// that slanted line can't be solved: the row red ("Sketch could not be solved."), no badge, the bubble, the line
/// where it was; deleting it goes back to the fixed state, deleting the Fix to the free one; all with the sketch open.
#[gpui::test]
fn an_open_sketchs_state_follows_its_constraints(cx: &mut TestAppContext) {
    use noshape_model::display::FeatureStatus;
    use noshape_sketch::ConstraintState::{FullyConstrained as Full, UnderConstrained as Under};
    let (window, view) = line_then_dimension_tool(cx, "open-states");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let (line, ends, at) = cx.update(|cx| {
        let sk = view.read(cx).sketch_data(cx).unwrap().sketch.clone();
        let l = sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap();
        let (s, e) = sk.endpoints(l).unwrap();
        (l, [s, e], sk.curve(l))
    });
    let row = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let id = v.sketch.as_ref().unwrap().feature;
        v.display.feature_state(id).map(|s| (s.status, s.underdefined, s.message.clone())).unwrap()
    });
    let states = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let id = v.sketch.as_ref().unwrap().feature;
        let r = v.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == id)).map(|s| s.report.clone()).unwrap();
        (r.state(line), ends.map(|e| r.state(e)))
    });
    let settle = |cx: &mut TestAppContext| {
        draw(cx, window);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    let constrain = |cx: &mut TestAppContext, c: ConstraintTool| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.sketch.as_mut().unwrap().selection = vec![line];
                v.constraint(c, w, cx);
            })
        })
        .unwrap();
        settle(cx);
    };
    let delete = |cx: &mut TestAppContext, horizontal: bool| {
        let cid = cx.update(|cx| {
            view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Horizontal { .. }) == horizontal).map(|c| c.id).unwrap()
        });
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let ed = v.sketch.as_mut().unwrap();
                ed.selection.clear();
                ed.selected_constraints = vec![cid];
                v.sketch_delete(w, cx);
            })
        })
        .unwrap();
        settle(cx);
    };
    let free = |cx: &mut TestAppContext, what: &str| {
        assert_eq!((row(cx).0, row(cx).1), (FeatureStatus::Ok, true), "{what}: the badge");
        assert_eq!(states(cx), (Some(Under), [Some(Under); 2]), "{what}: all blue");
    };
    let fixed = |cx: &mut TestAppContext, what: &str| {
        assert_eq!((row(cx).0, row(cx).1), (FeatureStatus::Ok, true), "{what}: the badge stays");
        assert_eq!(states(cx), (Some(Full), [Some(Under); 2]), "{what}: the line black, its ends blue");
    };
    free(cx, "free");
    constrain(cx, ConstraintTool::Fix);
    fixed(cx, "fixed");
    constrain(cx, ConstraintTool::Horizontal);
    let r = row(cx);
    assert!(r.0 == FeatureStatus::Error && !r.1 && r.2.as_deref() == Some("Sketch could not be solved."), "conflict: {r:?}");
    let bubble = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).message.as_ref().map(|m| m.1.clone()));
    assert_eq!(bubble(cx).as_deref(), Some("Sketch could not be solved."), "the bubble");
    let now = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.curve(line));
    assert_eq!(now, at, "the line stays where it was");
    // A constraint added that leaves it unsolved keeps the bubble (live sketch-hover-over-d s38: Fix in an over-defined
    // sketch); mod+Z takes it away again.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.sketch.as_mut().unwrap().selection = vec![ends[0]];
            v.constraint(ConstraintTool::Fix, w, cx);
        })
    })
    .unwrap();
    settle(cx);
    assert_eq!(bubble(cx).as_deref(), Some("Sketch could not be solved."), "the bubble after a Fix that doesn't solve it");
    keys(cx, window, &["secondary-z"]);
    settle(cx);
    // Q takes it away though the sketch still doesn't solve (live sketch-hover-over-b s59, over-d s92); a constraint
    // added brings it back (over-b s70).
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.sketch.as_mut().unwrap().selection = vec![line];
            v.toggle_construction(w, cx);
        })
    })
    .unwrap();
    settle(cx);
    assert_eq!((bubble(cx), row(cx).0), (None, FeatureStatus::Error), "after Q: no bubble, still not solved");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.sketch.as_mut().unwrap().selection = vec![ends[1]];
            v.constraint(ConstraintTool::Fix, w, cx);
        })
    })
    .unwrap();
    settle(cx);
    assert_eq!(bubble(cx).as_deref(), Some("Sketch could not be solved."), "a constraint added after Q");
    keys(cx, window, &["secondary-z"]);
    settle(cx);
    keys(cx, window, &["secondary-z"]);
    settle(cx);
    // Accepted and opened again: the bubble shows as it opens (live errors-1118's Sketch HV), over later regenerations.
    let id = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    assert_eq!(bubble(cx), None, "it goes with the sketch");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    settle(cx);
    assert_eq!(bubble(cx).as_deref(), Some("Sketch could not be solved."), "the bubble as it opens");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    settle(cx);
    delete(cx, true);
    fixed(cx, "the conflict deleted");
    assert_eq!(bubble(cx), None, "the bubble goes");
    delete(cx, false);
    free(cx, "the Fix deleted");
}

/// Live skdim18-rect-overdefine-third: a rectangle from the Origin, its width 30 and height 20 typed; a third length on
/// its top edge opens its box with "30 mm", the dimension without a value (driven); 30 Enter can't be solved: "Sketch
/// could not be solved.", the feature red, the box closed; mod+Z clears it (redo on), the third length kept without a
/// value.
#[gpui::test]
fn a_redundant_third_length_can_not_be_solved_and_undo_clears_it(cx: &mut TestAppContext) {
    use noshape_model::display::FeatureStatus;
    let (window, view) = sketch_with(cx, "dim-overdefine", Tool::CornerRect);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x * 1e-3, y * 1e-3)); (p.x, p.y) };
    let (o, c) = (at(cx, 0.0, 0.0), at(cx, 30.15, 20.14));
    click(cx, window, &view, o);
    click(cx, window, &view, c);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    let input = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).dim_input.as_ref().map(|(_, st, _)| st.read(cx).value().to_string()));
    let dims = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let mut v: Vec<(bool, i64)> = d.sketch.constraints().filter(|c| c.kind.is_dimension()).map(|c| (c.driving, (c.kind.value().unwrap_or(0.0) * 1e6).round() as i64)).collect();
        v.sort();
        v
    });
    let settle = |cx: &mut TestAppContext| { draw(cx, window); wait_until(cx, window, |cx| !view.read(cx).ui_busy()); };
    let place = |cx: &mut TestAppContext, pick: (f64, f64), spot: (f64, f64)| {
        let (p, q) = (at(cx, pick.0, pick.1), at(cx, spot.0, spot.1));
        click(cx, window, &view, p);
        click(cx, window, &view, q);
    };
    place(cx, (15.0, 0.0), (15.0, -8.0));
    keys(cx, window, &["3", "0", "enter"]);
    settle(cx);
    place(cx, (30.0, 10.0), (38.0, 10.0));
    keys(cx, window, &["2", "0", "enter"]);
    settle(cx);
    assert_eq!(dims(cx), [(true, 20_000), (true, 30_000)], "width and height");
    place(cx, (15.0, 20.0), (15.0, 28.0));
    assert_eq!(input(cx).as_deref(), Some("30 mm"), "the third length's box");
    assert!(dims(cx).iter().filter(|d| !d.0).count() == 1, "the third without a value: {:?}", dims(cx));
    keys(cx, window, &["3", "0", "enter"]);
    settle(cx);
    let row = |cx: &mut TestAppContext| cx.update(|cx| { let v = view.read(cx); v.display.feature_state(v.sketch.as_ref().unwrap().feature).map(|s| s.status) });
    let bubble = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).message.as_ref().map(|m| m.1.clone()));
    assert_eq!((bubble(cx).as_deref(), row(cx), input(cx)), (Some("Sketch could not be solved."), Some(FeatureStatus::Error), None), "over-defined");
    assert!(dims(cx).iter().all(|d| d.0), "the 30 taken: {:?}", dims(cx));
    keys(cx, window, &["secondary-z"]);
    settle(cx);
    let redo = cx.update(|cx| view.read(cx).draft_history_state().1);
    assert_eq!((bubble(cx), row(cx), redo), (None, Some(FeatureStatus::Ok), true), "mod+Z clears the error, redo on");
    assert_eq!(dims(cx).iter().filter(|d| !d.0).count(), 1, "the third kept without a value: {:?}", dims(cx));
    assert_eq!(dims(cx).len(), 3);
}

/// Parity sketch.md 7.3: the Dimension tool's pick and placement clicks open
/// the value box, which takes the typed value from the first key; Enter
/// applies it.
#[gpui::test]
fn dimension_tool_click_click_type_enter(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "dim-tool");
    assert!(dimensions(cx, &view).is_empty());
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 330.));
    assert!(cx.update(|cx| view.read(cx).dim_input.is_some()), "placement opens the value box");
    keys(cx, window, &["2", "5", "enter"]);
    assert!(near(&dimensions(cx, &view), &[0.025]), "{:?}", dimensions(cx, &view));
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()));
}

/// Live skdim18-typed-divide-zero / -typed-angle-unit-on-length: "30/0" or "30 deg" Enter in a new length's box is
/// refused: the box stays with the text, all of it selected, invalid (pink), no message; the value stays measured.
#[gpui::test]
fn a_division_by_zero_or_an_angle_on_a_length_is_refused_in_the_box(cx: &mut TestAppContext) {
    for (i, typed) in [["3", "0", "/", "0"], ["3", "0", "space", "d"]].iter().enumerate() {
        let (window, view) = line_then_dimension_tool(cx, &format!("dim-refused-{i}"));
        click(cx, window, &view, (570., 380.));
        click(cx, window, &view, (570., 330.));
        let measured = dimensions(cx, &view);
        let mut ks: Vec<&str> = typed.to_vec();
        if i == 1 {
            ks.extend(["e", "g"]);
        }
        ks.push("enter");
        keys(cx, window, &ks);
        let got = cx.update(|cx| {
            let v = view.read(cx);
            (v.dim_input.as_ref().map(|(_, st, _)| { let s = st.read(cx); (s.value().to_string(), s.selected_range()) }), v.ui.dim_invalid, v.message.clone())
        });
        let text = if i == 0 { "30/0" } else { "30 deg" };
        assert_eq!(got, (Some((text.to_string(), 0..text.len())), true, None), "{text}: refused, the box open");
        assert_eq!(dimensions(cx, &view), measured, "{text}: the value stays");
        close_windows(cx);
    }
}

/// Live dim-click-away-1129: a click away from a dimension box leaves it open, blurred, and the sketch takes the typed
/// value. The Dimension tool's new box keeps it through the Esc that ends the tool (case 6); a label's box reopened
/// by a double-click (the Select tool) gets its old value back on Esc (cases 1-5).
#[gpui::test]
fn a_click_away_applies_a_dimension_box_and_esc_restores_only_a_reopened_one(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "dim-click-away");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 330.));
    keys(cx, window, &["4", "1"]);
    click(cx, window, &view, (300., 200.));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).dim_input.is_some()) && near(&dimensions(cx, &view), &[0.041]), "a new box: open, 41 applied: {:?}", dimensions(cx, &view));
    keys(cx, window, &["escape"]);
    draw(cx, window);
    let tool = cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.tool));
    assert_eq!((tool, cx.update(|cx| view.read(cx).dim_input.is_none())), (Some(Tool::Select), true), "one Esc ends the tool and the box");
    assert!(near(&dimensions(cx, &view), &[0.041]), "41 kept: {:?}", dimensions(cx, &view));
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.value().is_some()).unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["4", "5"]);
    click(cx, window, &view, (300., 200.));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).dim_input.is_some()) && near(&dimensions(cx, &view), &[0.045]), "reopened: open, 45 shown: {:?}", dimensions(cx, &view));
    keys(cx, window, &["escape"]);
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "the box closed");
    assert!(near(&dimensions(cx, &view), &[0.041]), "41 back: {:?}", dimensions(cx, &view));
}

/// Live skdim18-angle-text-drag-quadrant / -diameter-text-drag-around: a dimension's text dragged (an angle's behind
/// its vertex, a diameter's round to the lower left) keeps its value and type and moves no geometry; held and
/// released read the same.
#[gpui::test]
fn a_dimensions_text_dragged_keeps_its_value_type_and_geometry(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-text-drag", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x * 1e-3, y * 1e-3)); (p.x, p.y) };
    let settle = |cx: &mut TestAppContext| { draw(cx, window); wait_until(cx, window, |cx| !view.read(cx).ui_busy()); };
    for (a, b) in [((0.0, 0.0), (30.0, 0.0)), ((0.0, 0.0), (20.0, 20.0))] {
        if cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|s| s.tool != Tool::Line)) {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
        }
        let (p, q) = (at(cx, a.0, a.1), at(cx, b.0, b.1));
        click(cx, window, &view, p);
        click(cx, window, &view, q);
        keys(cx, window, &["escape"]);
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Circle, w, cx))).unwrap();
    let (c, r) = (at(cx, 60.0, 10.0), at(cx, 68.0, 10.0));
    click(cx, window, &view, c);
    click(cx, window, &view, r);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    for (picks, typed) in [(vec![(20.0, 0.0), (14.0, 14.0), (15.0, 6.0)], ["4", "0"]), (vec![(60.0, 18.0), (75.0, 25.0)], ["1", "6"])] {
        for (x, y) in picks {
            let p = at(cx, x, y);
            click(cx, window, &view, p);
        }
        keys(cx, window, &[typed[0], typed[1], "enter"]);
        settle(cx);
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    settle(cx);
    let state = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| {
        let s = view.read(cx).ui_state(w, cx);
        (s["sketch"]["dimensions"].clone(), s["sketch"]["geometry"].clone())
    }).unwrap();
    let before = state(cx);
    let kinds: Vec<String> = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().filter(|c| c.kind.is_dimension()).map(|c| format!("{:?}", c.kind).split(' ').next().unwrap_or("").to_string()).collect());
    assert_eq!(kinds, ["Angle", "Diameter"], "{before:?}");
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { let vp = v.viewport.clone(); v.on_viewport_event(&vp, &ev, w, cx); })).unwrap();
        draw(cx, window);
    };
    for (text, to) in [("40°", (-12.0, -8.0)), ("Ø16", (45.0, -5.0))] {
        let label = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).dimension_label_at(text, cx)).map(|(x, y)| DVec2::new(f64::from(x), f64::from(y)));
        let from = label(cx).expect("the label shown");
        let to = { let p = at(cx, to.0, to.1); DVec2::new(p.0, p.1) };
        send(cx, ViewportEvent::PointerMove { position: from, modifiers: Modifiers::default() });
        send(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
        for k in 1..=6 {
            send(cx, ViewportEvent::ToolDrag { position: from + (to - from) * (k as f64 / 6.0) });
        }
        assert_eq!(state(cx), before, "{text} held: value, type and geometry kept");
        send(cx, ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() });
        settle(cx);
        assert_eq!(state(cx), before, "{text} released: as held");
        let moved = label(cx).expect("the label still shown");
        assert!((moved - from).length() > 30.0, "{text}'s label moved: {from:?} -> {moved:?} (to {to:?})");
    }
}

/// Live skdim18-delete-horizontal-glyph: with Show constraints ticked, Delete on a line's Horizontal glyph removes only
/// that constraint (the line stays), and its end then drags freely to (45, 20).
#[gpui::test]
fn delete_on_a_horizontal_glyph_removes_only_the_constraint(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-delete", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x * 1e-3, y * 1e-3)); (p.x, p.y) };
    let (a, b) = (at(cx, 10.0, 10.0), at(cx, 40.0, 10.0));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape", "escape"]);
    let horizontal = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Horizontal { .. })).map(|c| c.id));
    let cid = horizontal(cx).expect("Horizontal inferred");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    let glyph = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|g| g.0 == cid).map(|g| (f64::from(g.2) + 10.0, f64::from(g.3) + 10.0))).expect("the Horizontal glyph shown");
    // The glyph tile takes the press itself: window events (as a person's pointer).
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let position = gpui_kit::point(origin.x + px(glyph.0 as f32), origin.y + px(glyph.1 as f32));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(position, None, Modifiers::default());
    draw(cx, window);
    let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
    cx.update_window(window, |_, w, cx| {
        w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
        w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selected_constraints.clone()), [cid], "the glyph selected");
    keys(cx, window, &["delete"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(horizontal(cx), None, "the Horizontal deleted");
    let lines = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count());
    assert_eq!(lines, 1, "the line stays");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(false)));
    let ends = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().find_map(|e| match d.sketch.curve(e.id) { Some(noshape_sketch::Curve2::Line { a, b }) => Some((a, b)), _ => None }).unwrap()
    });
    let before = ends(cx);
    // (A click lands on the pixel nearest its point: the line's start is where (10, 10)'s pixel put it.)
    let off = before.0 - DVec2::new(0.01, 0.01);
    let to = at(cx, 45.0, 20.0);
    drag(cx, window, &view, b, to, 6);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let end = ends(cx);
    assert!((end.0 - before.0).length() < 1e-6, "the start stays: {end:?}");
    assert!((end.1 - off - DVec2::new(0.045, 0.02)).length() < 2e-4, "the end at (45, 20): {end:?}");
}

/// Live skdim18-point-line-order s31-37: a new dimension's box left open and blurred by a click away takes no keys
/// (typed digits and Enter do nothing); the next Esc ends the Dimension tool, the box going with it, the dimension kept
/// at its measured value.
#[gpui::test]
fn esc_after_a_click_away_from_a_new_box_ends_the_dimension_tool(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "dim-blurred-esc");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 330.));
    let measured = dimensions(cx, &view);
    click(cx, window, &view, (300., 200.));
    keys(cx, window, &["1", "4", "enter"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_some()) && near(&dimensions(cx, &view), &measured), "blurred: nothing typed or applied");
    keys(cx, window, &["escape"]);
    let tool = cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.tool));
    assert_eq!(tool, Some(Tool::Select), "one Esc ends the tool");
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()) && near(&dimensions(cx, &view), &measured), "the box gone, the dimension kept: {:?}", dimensions(cx, &view));
}

/// Parity sketch.md 7.16a: Esc on an untouched new box closes it at once and the dimension keeps its measured value.
/// Live dimbox-esc-1125: reopened and changed (or refused), the first Esc empties the box to an unfocused "0 mm"
/// (no pink, nothing committed), the second closes it; with the unit list open the first Esc only closes the list.
#[gpui::test]
fn dimension_box_escape_as_live(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "dim-esc");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 330.));
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "an untouched box closes at once");
    // Live (feel round 2 R10): the box's Esc keeps the Dimension tool, the next one leaves it.
    let tool = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.tool));
    assert_eq!(tool(cx), Some(Tool::Dimension));
    keys(cx, window, &["escape"]);
    assert_eq!(tool(cx), Some(Tool::Select));
    let measured = dimensions(cx, &view);
    assert_eq!(measured.len(), 1, "the dimension stays");
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.value().is_some()).unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    let state = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let v = view.read(cx);
            v.dim_input.as_ref().map(|d| (d.1.read(cx).value().to_string(), d.1.read(cx).focus_handle(cx).is_focused(w), v.ui.dim_invalid))
        })
        .unwrap()
    };
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
        draw(cx, window);
    };
    keys(cx, window, &["7"]);
    assert_eq!(state(cx), Some(("7".into(), true, false)), "typing replaces the value");
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx), Some(("0 mm".into(), false, false)), "the first Esc empties the box to 0 mm, unfocused");
    assert!(near(&dimensions(cx, &view), &measured), "nothing committed: {:?}", dimensions(cx, &view));
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "the second Esc closes it");
    assert!(near(&dimensions(cx, &view), &measured), "{:?}", dimensions(cx, &view));
    // Refused (pink): the first Esc clears the pink too.
    open(cx);
    keys(cx, window, &["5", "space", "d", "e", "g", "enter"]);
    assert_eq!(state(cx).map(|s| s.2), Some(true), "5 deg refused on a length");
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx), Some(("0 mm".into(), false, false)), "pink cleared, 0 mm, unfocused");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()));
    // The unit list open: three Esc presses.
    open(cx);
    keys(cx, window, &["7", "space", "m"]);
    assert!(cx.update(|cx| view.read(cx).ui_ref().is_some_and(|u| u.dim_completion.is_some())), "the unit list is open");
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx), Some(("7 m".into(), true, false)), "the first Esc only closes the list");
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx), Some(("0 mm".into(), false, false)));
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()));
    assert!(near(&dimensions(cx, &view), &measured), "{:?}", dimensions(cx, &view));
}

/// Live sketch-dim-typed-text: "abc" + Enter in a new dimension's box keeps the text, all of it selected; Esc empties
/// the box, the next Esc leaves the Dimension tool with it.
#[gpui::test]
fn a_refused_new_dimension_selects_its_text_and_two_escapes_leave_the_tool(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "dim-abc");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 330.));
    keys(cx, window, &["a", "b", "c", "enter"]);
    let boxed = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|d| (d.1.read(cx).value().to_string(), d.1.read(cx).selected_range())));
    assert_eq!(boxed, Some(("abc".into(), 0..3)), "refused: the text kept, all selected");
    let tool = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.tool));
    keys(cx, window, &["escape"]);
    assert_eq!(tool(cx), Some(Tool::Dimension));
    keys(cx, window, &["escape"]);
    assert_eq!(tool(cx), Some(Tool::Select), "the second Esc leaves Dimension");
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()));
    assert_eq!(dimensions(cx, &view).len(), 1, "the new dimension stays");
}

/// Live sketch-edit-feel-1122 S1: a click on empty canvas keeps the dimension box open, unfocused, its text formatted
/// ("41" → "41 mm"), the sketch following it (live dim-click-away-1129); Tab formats it, keeps it focused and applies
/// nothing; Enter applies it.
#[gpui::test]
fn dimension_box_click_away_shows_tab_formats_enter_applies(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "dim-enter-only");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 330.));
    keys(cx, window, &["escape"]);
    let measured = dimensions(cx, &view);
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.value().is_some()).unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    let state = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.read(cx).dim_input.as_ref().map(|d| (d.1.read(cx).value().to_string(), d.1.read(cx).focus_handle(cx).is_focused(w)))).unwrap()
    };
    keys(cx, window, &["4", "1"]);
    click(cx, window, &view, (200., 150.));
    assert_eq!(state(cx), Some(("41 mm".into(), false)), "a click outside: open, unfocused, formatted");
    assert!(near(&dimensions(cx, &view), &[0.041]), "the sketch follows (live dim-click-away-1129): {:?}", dimensions(cx, &view));
    assert!(!near(&measured, &[0.041]));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| if let Some((_, st, _)) = &v.dim_input { st.update(cx, |s, cx| s.focus(w, cx)) })).unwrap();
    draw(cx, window);
    keys(cx, window, &["secondary-a", "4", "2", "tab"]);
    assert_eq!(state(cx), Some(("42 mm".into(), true)), "Tab: formatted, still focused");
    assert!(near(&dimensions(cx, &view), &[0.041]), "Tab applies nothing: {:?}", dimensions(cx, &view));
    keys(cx, window, &["enter"]);
    assert!(near(&dimensions(cx, &view), &[0.042]), "Enter applies it: {:?}", dimensions(cx, &view));
}

/// The number of sides typed before the polygon's rim click (live: digits set
/// the side count while the polygon tool waits for its circumference); the
/// click after the rim's commits it.
#[gpui::test]
fn polygon_sides_typed_before_the_rim_click(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "polygon", Tool::Polygon);
    click(cx, window, &view, (600., 400.));
    keys(cx, window, &["8"]);
    click(cx, window, &view, (680., 400.));
    click(cx, window, &view, (680., 400.));
    let lines = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.construction).count());
    assert_eq!(lines, 8);
}

/// Enter in a Line chain (live): the last segment's boxed length becomes a
/// driving dimension at its measured value.
#[gpui::test]
fn enter_in_a_line_chain_dimensions_the_last_segment(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "line-chain", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    click(cx, window, &view, (700., 450.));
    let last = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).max().and_then(|l| d.sketch.curve(l)).map(|c| c.length()).unwrap()
    });
    keys(cx, window, &["enter"]);
    assert!(near(&dimensions(cx, &view), &[last]), "{:?} vs {last}", dimensions(cx, &view));
}

/// BOX-DIALOG-PANIC: a box selection with a feature dialog open went into the
/// dialog's field while reading the dialog inside its own update (a panic).
#[gpui::test]
fn box_select_with_a_dialog_open(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "box-dialog");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, window);
    // Every pick id the drawn scene can have (the default planes, the origin).
    let ids: Vec<u32> = (1..64).collect();
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            assert!(v.edit.is_some(), "the Fillet dialog is open");
            v.box_select(&ids, false, cx);
            v.box_select(&ids, true, cx);
        })
    })
    .unwrap();
    draw(cx, window);
}

/// Live gd457-extrude-drag s11: a box that takes nothing leaves a new Extrude's ✓ disabled.
#[gpui::test]
fn an_empty_box_leaves_the_check_disabled(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "box-empty-ok");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    assert!(!cx.update(|cx| dialog.read(cx).can_submit()), "a new Extrude opens with ✓ disabled");
    view.update(cx, |v, cx| v.box_select(&[], false, cx));
    draw(cx, window);
    assert!(!cx.update(|cx| dialog.read(cx).can_submit()), "the empty box edits nothing");
}

/// Live cp227-drag-past-zero s28-s31: a box over the part with Circular pattern's Axis of pattern active leaves the
/// axis's edge.
#[gpui::test]
fn a_box_leaves_a_one_pick_fields_pick(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "box-axis", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("circularPattern", w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Circular pattern dialog").dialog.clone());
    let edges: Vec<(u32, Reference)> = cx.update(|cx| {
        let built = view.read(cx).built.as_ref().expect("a built scene");
        (1..20_000).filter_map(|i| built.picks.get(i).filter(|t| t.kind == noshape_scene::builder::PickKind::Edge).map(|t| (i, t.reference.clone()))).collect()
    });
    assert!(edges.len() >= 12, "the block's edges: {}", edges.len());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.active_query = Some("axis".into());
        d.add_picks([edges[0].1.clone()], cx);
        d.active_query = Some("axis".into());
    }));
    let ids: Vec<u32> = edges.iter().map(|e| e.0).collect();
    view.update(cx, |v, cx| v.box_select(&ids, false, cx));
    draw(cx, window);
    assert_eq!(cx.update(|cx| dialog.read(cx).selected_refs()), vec![edges[0].1.clone()], "Axis of pattern keeps its edge");
}

/// A number an editing logic sets shows in its field (std's Tab logic set
/// Subtraction offset 0.02 mm and the field still read "0 mm").
#[gpui::test]
fn a_value_set_by_editing_logic_shows_in_its_field(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view) = part_studio(cx, "logic-text");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    assert!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).is_some(), "the Depth field is drawn");
    dialog.update(cx, |d, cx| d.set_value_logic("depth", ParamValue::Expr(noshape_units::ExprValue::new("0.02 mm")), cx));
    draw(cx, window);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("0.02 mm"));
}

/// SECTION-DIALOG-STACK: starting a feature with the Section view dialog open
/// closes that dialog as with ✓ and keeps the section (live 10-27).
#[gpui::test]
fn a_feature_started_over_the_section_dialog_accepts_it(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "section-stack");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.section_through(Reference::Plane(DatumPlane::Front), w, cx);
            assert!(v.ui.section_dialog.is_some());
            v.start_feature("extrude", w, cx);
            assert!(v.ui.section_dialog.is_none(), "the Section view dialog closed");
            assert!(!v.ui.section.is_empty(), "the section stays on");
            assert!(v.edit.is_some(), "the Extrude dialog is open");
        })
    })
    .unwrap();
}

/// Live section-view-exclude-part s1-3: Section view asks for a plane; the prompt stays after Front's pick and goes at
/// the next click in the dialog (the Items field), or by itself as an info bubble (live chk21-section-exclude).
#[gpui::test]
fn the_section_plane_prompt_stays_until_the_next_click(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "section-prompt");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let prompt = |v: &PartStudioView| v.message.as_ref().map(|(_, m)| m.clone());
            v.selection.clear();
            v.open_section_dialog(w, cx);
            let ask = Some("Select a plane, planar face, cylinder, cone, or mate connector.".to_string());
            assert_eq!(prompt(v), ask, "asked at open");
            assert!(v.section_pick(&Reference::Plane(DatumPlane::Front), w, cx));
            assert_eq!(prompt(v), ask, "kept after the plane's pick");
            v.on_section_action(crate::section_dialog::Action::ItemsActive(true), w, cx);
            assert_eq!(prompt(v), None, "gone at the next click");
            v.close_section_dialog(false, w, cx);
            v.ui.section.clear();
            v.ui.section_last.clear();
            v.open_section_dialog(w, cx);
            assert_eq!(prompt(v), ask, "asked again");
        })
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_secs(5));
    cx.run_until_parked();
    cx.update(|cx| assert_eq!(view.read(cx).message, None, "gone by itself"));
}

/// Live mistake-section-view-pick-edge: Section planes asking, a click exactly on the block's front top edge takes the top
/// face beside it ("Section plane 1 (Top)"), not the front face below the edge.
#[gpui::test]
fn a_section_pick_on_an_edge_takes_the_face_above_it(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "section-edge-pick", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection.clear();
        v.open_section_dialog(w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let (pick, front, at, origin) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.first().unwrap();
        let (r, _) = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| pl.iter().all(|q| q[1].abs() < 1e-6 && (q[2] - 0.01).abs() < 1e-6)).expect("the edge at y 0, z 10");
        let picks = &v.built.as_ref().unwrap().picks;
        let pick = picks.ids_for(r).first().copied().expect("the edge's pick");
        let front = b.face_refs.iter().find(|f| v.frame_of_ref(f).is_some_and(|fr| fr.normal.y.abs() > 0.99 && fr.origin.y.abs() < 1e-6)).expect("the front face");
        let vp = v.viewport.read(cx);
        (pick, picks.ids_for(front).first().copied().expect("the front face's pick"), vp.project(glam::DVec3::new(0.02, 0.0, 0.01)).expect("the edge on screen"), vp.origin())
    });
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(origin.x + px(at.x as f32), origin.y + px(at.y as f32)), None, Modifiers::default());
    // The pick buffer's own answer there (half a pixel below): the front face; on the edge the field still takes the top.
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.section_field_pick(Some(front), cx)?;
        v.frame_of_ref(&v.built.as_ref()?.picks.get(id)?.reference).map(|f| f.normal.z.abs().round())
    });
    assert_eq!(top, Some(1.0), "the front face's pick on the edge takes the top face");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(pick), position: at, modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    let normals = cx.update(|cx| view.read(cx).ui.section.iter().map(|p| p.normal.z.abs().round()).collect::<Vec<_>>());
    assert_eq!(normals, [1.0], "one section plane, the top face's");
}

/// Live rf92-with-edge: in Replace face's Faces to replace with (faces, no edges), a click on Part 2's top right edge
/// (50, 15, 15) takes its top face, not the side face below the edge the pick buffer has there.
#[gpui::test]
fn a_faces_field_click_on_an_edge_takes_the_face_above_it(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "faces-field-edge-pick", Some(starts["overlap"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("replaceFace", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Replace face dialog").dialog.clone());
    // Part 1's top face (10, 15, 10) in Faces to replace, then the side face's pick at Part 2's top right edge in Faces
    // to replace with.
    let click = |cx: &mut TestAppContext, part2: bool, face: &dyn Fn(&noshape_model::display::PlaneFrame) -> bool, at: glam::DVec3| {
        let (pick, at) = cx.update(|cx| {
            let v = view.read(cx);
            let b = v.display.bodies.iter().find(|b| b.mesh.positions.iter().any(|p| (p[0] - 0.05).abs() < 1e-6) == part2).expect("the part");
            let f = b.face_refs.iter().find(|f| v.frame_of_ref(f).is_some_and(|fr| face(&fr))).expect("the face");
            (v.built.as_ref().unwrap().picks.ids_for(f).first().copied().expect("the face's pick"), v.viewport.read(cx).project(at).expect("on screen"))
        });
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(pick), position: at, modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    click(cx, false, &|fr| fr.normal.z.abs() > 0.99 && (fr.origin.z - 0.01).abs() < 1e-6, glam::DVec3::new(0.01, 0.015, 0.01));
    cx.update(|cx| dialog.update(cx, |d, _| d.user_focus_query("templateFace")));
    draw(cx, window);
    click(cx, true, &|fr| fr.normal.x.abs() > 0.99 && (fr.origin.x - 0.05).abs() < 1e-6, glam::DVec3::new(0.05, 0.015, 0.015));
    let normals = cx.update(|cx| {
        let v = view.read(cx);
        dialog.read(cx).feature.params.query("templateFace").iter().filter_map(|r| v.frame_of_ref(r).map(|f| f.normal.z.abs().round())).collect::<Vec<_>>()
    });
    assert_eq!(normals, [1.0], "one face, Part 2's top");
}

/// Live 11-02: a section plane keeps its number when another is removed ("Section plane 2 (Front)" alone), a new one
/// takes the lowest number free.
#[gpui::test]
fn section_planes_keep_their_numbers(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "section-numbers");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let numbers = |v: &PartStudioView| v.ui.section.iter().map(|p| p.number).collect::<Vec<_>>();
            v.section_through(Reference::Plane(DatumPlane::Top), w, cx);
            assert!(v.section_pick(&Reference::Plane(DatumPlane::Front), w, cx));
            assert_eq!(numbers(v), [1, 2]);
            assert!(v.section_pick(&Reference::Plane(DatumPlane::Top), w, cx), "Top again removes it");
            assert_eq!(numbers(v), [2]);
            assert!(v.section_pick(&Reference::Plane(DatumPlane::Top), w, cx));
            assert!(v.section_pick(&Reference::Plane(DatumPlane::Right), w, cx));
            assert_eq!(numbers(v), [2, 1, 3]);
        })
    })
    .unwrap();
}

/// Live2 sketch-entry-1118: with "Orient normal to sketch on edit" on, editing Sketch 1 from iso turns the view to its
/// normal; ✗ leaves the view there (it doesn't go back to iso).
#[gpui::test]
fn orient_on_edit_turns_to_the_sketch_and_exit_keeps_the_view(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "orient-on-edit", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The viewport's animation clock, moved with the test's (a new view change is ignored while one runs, live).
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let c = clock.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || c.get())));
    let settle = |cx: &mut TestAppContext| {
        for _ in 0..20 {
            clock.set(clock.get() + std::time::Duration::from_millis(100));
            cx.executor().advance_clock(std::time::Duration::from_millis(100));
            draw(cx, window);
        }
    };
    view.update(cx, |v, cx| {
        v.view(noshape_render::StandardView::Isometric, cx);
        v.ui.orient_on_edit = true;
    });
    settle(cx);
    // Where the view is going (the viewport animates on its own clock): the animation's end, else the camera.
    let forward = |cx: &mut TestAppContext| cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        vp.animation().map_or(vp.camera, |(to, _)| to).forward()
    });
    let iso = forward(cx);
    let sketch = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    settle(cx);
    let editing = forward(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    settle(cx);
    let after = forward(cx);
    assert!(iso.distance(glam::DVec3::NEG_Z) > 0.5, "iso to start: {iso:?}");
    assert!(editing.distance(glam::DVec3::NEG_Z) < 1e-6, "normal to Top while editing: {editing:?}");
    assert!(after.distance(glam::DVec3::NEG_Z) < 1e-6, "still normal after ✗: {after:?}");
}

/// Live2 view-tools-1118: a section turned off comes back with the next Shift+X, its plane and offset as they were.
#[gpui::test]
fn shift_x_after_turning_off_restores_the_last_section(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "section-restore");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection.clear();
            v.section_through(Reference::Plane(DatumPlane::Front), w, cx);
            v.ui.section[0].offset = 0.0123;
            v.end_section_dialog(true, w, cx);
            v.turn_off_section(w, cx);
            assert!(v.ui.section.is_empty(), "turned off");
            v.toggle_section(w, cx);
            let back: Vec<(String, f64)> = v.ui.section.iter().map(|p| (p.label.clone(), p.offset)).collect();
            assert_eq!(back.len(), 1, "the plane back: {back:?}");
            assert!((back[0].1 - 0.0123).abs() < 1e-12 && v.ui.section_dialog.is_some(), "its offset, the dialog open: {back:?}");
        })
    })
    .unwrap();
}

/// Live cap-plane-1119: the cap is tan (drawn selected) only while its plane has just been picked in the open dialog;
/// after ✓ and when the section is reopened for edit it is the part colour; a plane picked then turns tan again.
#[gpui::test]
fn a_section_cap_is_tan_only_while_its_plane_is_just_picked(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "section-cap-tan");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection.clear();
            v.section_through(Reference::Plane(DatumPlane::Front), w, cx);
            let picked = v.opts.section_selected;
            v.end_section_dialog(true, w, cx);
            let after_ok = v.opts.section_selected;
            v.edit_section(w, cx);
            let reopened = v.opts.section_selected;
            assert!(v.section_pick(&Reference::Plane(DatumPlane::Right), w, cx));
            let right = v.opts.section_selected;
            assert_eq!((picked, after_ok, reopened, right), (Some(0), None, None, Some(1)), "(Front picked, after ✓, reopened, Right picked)");
        })
    })
    .unwrap();
}

/// Live 11-02: every section plane's manipulator is shown while the dialog is open, and dragging another plane's
/// arrow moves that plane.
#[gpui::test]
fn another_section_planes_arrow_drags_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "section-others", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.finish_sketch(w, cx);
            v.section_through(Reference::Plane(DatumPlane::Top), w, cx);
            assert!(v.section_pick(&Reference::Plane(DatumPlane::Right), w, cx));
        })
    })
    .unwrap();
    draw(cx, window);
    let (from, to) = view.update(cx, |v, cx| {
        assert_eq!(v.ui.section_dialog.as_ref().map(|d| d.active), Some(1), "Right is the active plane");
        let others = v.section_other_manips();
        assert_eq!(others.len(), 1, "Top's manipulator is shown too");
        let a = others[0].1.arrow;
        let vp = v.viewport.read(cx);
        let tip = a.base + a.dir * a.length;
        let (p0, p1) = (vp.project(tip).unwrap(), vp.project(tip + vp.camera.right() * 1e-3).unwrap());
        let wpp = 1e-3 / (p1 - p0).length();
        let (from, to) = (vp.project(tip + a.dir * 45.0 * wpp).unwrap(), vp.project(tip + a.dir * 75.0 * wpp).unwrap());
        ((from.x, from.y), (to.x, to.y))
    });
    let p = |t: f64| DVec2::new(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
    let mut evs = vec![ViewportEvent::PointerMove { position: p(0.0), modifiers: Modifiers::default() }, ViewportEvent::ToolDown { position: p(0.0), modifiers: Modifiers::default(), click_count: 1 }];
    evs.extend((1..=4).map(|k| ViewportEvent::ToolDrag { position: p(k as f64 / 4.0) }));
    for ev in evs.into_iter().chain([ViewportEvent::ToolUp { position: p(1.0), modifiers: Modifiers::default() }]) {
        if matches!(ev, ViewportEvent::ToolUp { .. }) {
            // Live section-1118 sv-drag: mid-drag the shaft's core is #2c61a3, the dragged arrow's one solid blue.
            assert!(view.read_with(cx, |v, _| v.manip_drag.is_some() && !v.ui.section_base_drag && v.ui.section_dialog.as_ref().is_some_and(|d| d.active == 0)), "mid-drag the arrow is the active plane's, drawn as dragged");
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ev, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    }
    view.update(cx, |v, _| {
        assert_eq!(v.ui.section_dialog.as_ref().map(|d| d.active), Some(0), "Top is now the active plane");
        assert!(v.ui.section[0].offset > 0.0, "Top moved up: {}", v.ui.section[0].offset);
        assert_eq!(v.ui.section[1].offset, 0.0, "Right stayed");
    });
    // Live view-tools-1118: a value box at the arrow while dragging, in 0.1 mm steps from the drag's start; typing in
    // it moves the plane.
    let (moved, boxed) = cx.update(|cx| {
        let v = view.read(cx);
        let moved = v.ui.section[0].offset - v.ui.section_drag0.unwrap_or(0.0);
        (moved, v.ui.section_offset_edit.as_ref().map(|(i, _)| i.read(cx).value().to_string()))
    });
    assert!(((moved / 1e-4) - (moved / 1e-4).round()).abs() < 1e-6, "0.1 mm steps: moved {moved}");
    let units = cx.update(|cx| view.read(cx).doc.read(cx).session.doc.settings.units);
    let shown = boxed.as_deref().and_then(|t| noshape_units::evaluate_as(t, noshape_units::Dim::LENGTH, &units, &noshape_units::EmptyScope).ok()).map(|q| q.value);
    assert!(shown.is_some_and(|d| (d - moved).abs() < 1e-9), "the value box {boxed:?} for {moved}");
    keys(cx, window, &["5", "enter"]);
    let typed = cx.update(|cx| {
        let v = view.read(cx);
        v.ui.section[0].offset - v.ui.section_drag0.unwrap_or(0.0)
    });
    assert!((typed - 0.005).abs() < 1e-9, "\"5\" + Enter: 5 mm from the drag's start, was {moved}, now {typed}");
}

/// Interaction 6.2 (live qa4-r5-s9-5b / 5f): each rotate handle of the Section view manipulator lights alone along
/// its axis line, and the glyph's exact centre, where the two cross, is on no handle.
#[gpui::test]
fn section_rotate_handles_and_their_dead_centre(cx: &mut TestAppContext) {
    use super::super::section_manip::SectionHandle;
    // A rectangle sketch gives the model its bounds (the manipulator stands on them).
    let (window, view) = sketch_with(cx, "section-glyph", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.finish_sketch(w, cx);
            v.section_through(Reference::Plane(DatumPlane::Top), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    view.update(cx, |v, cx| {
        let s = v.section_manip().expect("the section manipulator");
        let vp = v.viewport.read(cx);
        let tip = s.arrow.base + s.arrow.dir * s.arrow.length;
        let (p0, p1) = (vp.project(tip).unwrap(), vp.project(tip + vp.camera.right() * 1e-3).unwrap());
        let wpp = 1e-3 / (p1 - p0).length();
        let centre = s.ring_center(wpp);
        let at = |p: glam::DVec3| vp.project(p).unwrap();
        assert_eq!(v.section_handle_at(&s, at(centre), cx), None, "the centre is on no handle");
        for k in 0..2 {
            assert_eq!(v.section_handle_at(&s, at(centre + s.axes[k] * 16.0 * wpp), cx), Some(SectionHandle::Ring(k)), "along axis {k}");
        }
    });
}

/// qa FEEL-SECTION-ARROW-FOOT (live manip 10-28, side-on): the Section view's arrow is longer than Extrude's: its
/// shaft runs from the base ring to the head's base 66 px from the plane, the apex ~98 px out, the rings past it.
/// Its base, under the shaft, is a handle of its own.
#[gpui::test]
fn the_section_arrow_reaches_about_100_px_from_its_plane(cx: &mut TestAppContext) {
    use super::super::section_manip::SectionHandle;
    let (window, view) = sketch_with(cx, "section-arrow-len", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.finish_sketch(w, cx);
            v.section_through(Reference::Plane(DatumPlane::Top), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    view.update(cx, |v, cx| {
        let s = v.section_manip().expect("the section manipulator");
        let vp = v.viewport.read(cx);
        let tip = s.arrow.base + s.arrow.dir * s.arrow.length;
        let (p0, p1) = (vp.project(tip).unwrap(), vp.project(tip + vp.camera.right() * 1e-3).unwrap());
        let wpp = 1e-3 / (p1 - p0).length();
        let at = |px: f64| vp.project(tip + s.arrow.dir * px * wpp).unwrap();
        for px in [30.0, 60.0, 90.0] {
            assert_eq!(v.section_handle_at(&s, at(px), cx), Some(SectionHandle::Arrow), "{px} px up the arrow");
        }
        // Live sec456-arrow-base-click: a click at the base, under the arrow's foot, doesn't flip the plane.
        assert_eq!(v.section_handle_at(&s, at(0.0), cx), Some(SectionHandle::Base), "the base's centre");
        let rings = (s.ring_center(wpp) - tip).length() / wpp;
        assert!((100.0..=112.0).contains(&rings), "the rings' centre {rings:.1} px from the plane (live ~109)");
    });
}

/// MC-SELECT-NO-READOUT: a mate connector selected alone reads "Point:" at its
/// origin (live "psui (2026-10-27, P2) interaction 3.4"); with something else
/// selected too the readout measures the selection as before.
#[gpui::test]
fn a_selected_mate_connector_reads_its_origin(cx: &mut TestAppContext) {
    use noshape_model::display::ConnectorDisplay;
    use noshape_model::reference::FeatureId;
    let (window, view) = part_studio(cx, "mc-readout");
    let mc = Reference::MateConnector { feature: FeatureId(7), index: 0 };
    let origin = glam::DVec3::new(0.02, 0.01, 0.01);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, _| {
            std::sync::Arc::make_mut(&mut v.display).connectors.push(ConnectorDisplay {
                reference: mc.clone(),
                name: "Mate connector 1".into(),
                origin,
                x: glam::DVec3::X,
                z: glam::DVec3::Z,
            });
            assert_eq!(v.readout_connector_origin(), None, "nothing selected");
            v.selection = vec![mc.clone()];
            assert_eq!(v.readout_connector_origin(), Some(origin));
            v.selection.push(Reference::Plane(DatumPlane::Top));
            assert_eq!(v.readout_connector_origin(), None, "a connector with a plane is a measurement of both");
        })
    })
    .unwrap();
}

/// HOLE-TABLE-BUTTON (live "qa (2026-10-28, P3) Part Studio Hole table panel with no holes"): with no hole the
/// Hole table panel doesn't exist (an open one closes), and a suppressed Hole lists as "Hole".
#[gpui::test]
fn no_hole_table_without_a_hole(cx: &mut TestAppContext) {
    use super::super::config_panel::RightPanel;
    let (window, view) = part_studio(cx, "hole-table");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, _| {
            assert!(!v.has_holes());
            v.right_panel = Some(RightPanel::HoleTable);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            assert_eq!(v.right_panel, None, "the Hole table closed: no hole");
            let units = noshape_units::UnitPrefs::default();
            let mut f = v.studio(cx).unwrap().new_feature("hole", &units).unwrap();
            assert_ne!(v.shown_feature_name(&f, cx), "Hole", "an unsuppressed Hole is named by its callout");
            f.suppressed = true;
            assert_eq!(v.shown_feature_name(&f, cx), "Hole");
        })
    })
    .unwrap();
}

/// PREFS-SELECT-LIST-DETACH: an open `<select>` list closes when the wheel turns outside it (Chrome); inside, it
/// stays.
#[gpui::test]
fn a_select_list_closes_on_a_wheel_outside_it(cx: &mut TestAppContext) {
    use crate::os_menu::{OsMenu, OsMenuItem};
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }
    cx.update(gpui_kit::init);
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Point::default(), size: size(px(1000.), px(800.)) })), ..Default::default() };
    let (window, _) = cx.update(|cx| crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Page))).unwrap();
    cx.update_window(window, |_, w, cx| {
        // Options from a list (not menu labels of the app: the ops menu coverage scans literal ones).
        let options = ["one", "two"].map(String::from);
        let menu = OsMenu::build(w, cx, |m, _, _| options.into_iter().fold(m.native_select(170.), |m, o| m.item(OsMenuItem::new(o))));
        crate::os_menu::open_anchored(gpui_kit::point(px(100.), px(100.)), gpui_kit::Anchor::TopLeft, menu, w, cx);
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let wheel = |x: f32, y: f32| gpui_kit::ScrollWheelEvent { position: gpui_kit::point(px(x), px(y)), delta: gpui_kit::ScrollDelta::Lines(gpui_kit::point(0., -3.)), ..Default::default() };
    vcx.simulate_event(wheel(150., 110.));
    assert!(vcx.update(|_, cx| crate::os_menu::is_open(cx)), "a wheel over the list keeps it");
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(wheel(600., 500.));
    assert!(!vcx.update(|_, cx| crate::os_menu::is_open(cx)), "a wheel outside closes it");
}

/// core-workflow 8.1.4 / 8.2.4: a closed sketch's Show dimensions draws each dimension's value in the sketch plane
/// (its glyph outlines among the viewport's in-plane fills), not only its lines and arrows.
#[gpui::test]
fn shown_dimensions_draw_their_values(cx: &mut TestAppContext) {
    let (window, view) = line_then_dimension_tool(cx, "shown-dims");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 330.));
    keys(cx, window, &["2", "5", "enter"]);
    assert!(near(&dimensions(cx, &view), &[0.025]), "{:?}", dimensions(cx, &view));
    let sketch = cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.feature)).expect("sketching");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.finish_sketch(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.show_dimensions(sketch, None, w, cx))).unwrap();
    draw(cx, window);
    let (labels, fills) = cx.update(|cx| {
        let v = view.read(cx);
        (v.shown_dims_geometry(cx).map(|(l, _)| l.into_iter().map(|l| l.text).collect::<Vec<_>>()), v.shown_dims_fills(cx))
    });
    assert_eq!(labels, Some(vec!["25".to_string()]), "the dimension's label");
    assert!(fills.iter().any(|f| f.contours.len() >= 2), "the label's digits as glyph outlines: {:?}", fills.iter().map(|f| f.contours.len()).collect::<Vec<_>>());
    // Live2 showdims-esc-1210: Escape keeps them, a click in empty space hides them.
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    keys(cx, window, &["escape"]);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.shown_dims.is_some());
    assert!(shown(cx), "shown after Escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: DVec2::new(20., 20.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    assert!(!shown(cx), "hidden after an empty click");
}

/// core-workflow 8.4.1: Top › Rename, Esc, then the focus elsewhere (a context menu taking it) records nothing: the
/// field's late blur used to rename the plane to its own name (an undo step and a regeneration under the open menu,
/// whose click it ate).
#[gpui::test]
fn an_escaped_plane_rename_records_nothing(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "plane-rename");
    let top = Reference::Plane(DatumPlane::Top);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_default_rename(top.clone(), w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    draw(cx, window);
    let (names, undo) = cx.update(|cx| {
        let v = view.read(cx);
        (v.studio(cx).map(|s| s.default_names.clone()).unwrap_or_default(), v.doc.read(cx).session.can_undo())
    });
    assert!(names.is_empty(), "no new name: {names:?}");
    assert!(!undo, "nothing to undo in the fresh document");
}

/// core-workflow 8.5.2: the same for a folder's Rename (Esc, then the focus elsewhere): nothing recorded.
#[gpui::test]
fn an_escaped_folder_rename_records_nothing(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "folder-rename");
    let folder = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Add folder", cx, |ps| {
                    noshape_ops::studio::add_folder(ps, &[], "F1");
                })
            });
            v.studio(cx).and_then(|s| s.folders.first().map(|f| f.id)).expect("a folder")
        })
    });
    let undo_before = cx.update(|cx| view.read(cx).doc.read(cx).session.last_redone().map(str::to_string));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_folder_rename(folder, w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    draw(cx, window);
    let (name, undo) = cx.update(|cx| {
        let v = view.read(cx);
        (v.studio(cx).and_then(|s| s.folder(folder).map(|f| f.name.clone())), v.doc.read(cx).session.last_redone().map(str::to_string))
    });
    assert_eq!(name.as_deref(), Some("F1"));
    assert_eq!(undo, undo_before, "no rename recorded");
}

/// Live 11-02 (qa4's "Plane z10"): p hides every plane, a Plane feature's with the default ones, then shows them all.
#[gpui::test]
fn p_toggles_every_plane(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "p-every-plane");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Add plane", cx, |ps| {
                    let mut f = ps.new_feature("cPlane", &noshape_units::UnitPrefs::default()).expect("Plane");
                    f.params.set("entities", noshape_model::ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
                    f.params.set("offset", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("10 mm")));
                    ps.features.push(f);
                })
            });
        })
    });
    wait_until(cx, window, |cx| view.read(cx).display.planes.len() == 4);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.planes.iter().filter(|p| !p.hidden).count());
    assert_eq!(shown(cx), 4, "the default planes and Plane z10");
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_default_planes(cx)));
    wait_until(cx, window, |cx| view.read(cx).display.planes.iter().all(|p| p.hidden));
    assert_eq!(shown(cx), 0, "p hid every plane");
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_default_planes(cx)));
    wait_until(cx, window, |cx| view.read(cx).display.planes.iter().all(|p| !p.hidden));
    assert_eq!(shown(cx), 4, "p again showed them all");
}

/// core-workflow 8.1.15 / 8.6.4: one Esc cancels the appearance editor, its hex field focused (a part's; live request
/// 1663 (a)).
#[gpui::test]
fn escape_cancels_the_appearance_editor(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "appearance-esc");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Parts(vec![]), w, cx))).unwrap();
    draw(cx, window);
    let hex_focused = cx.update_window(window, |_, w, cx| view.read(cx).ui.appearance_edit.as_ref().is_some_and(|e| e.hex.read(cx).focus_handle(cx).is_focused(w))).unwrap();
    assert!(hex_focused, "the editor opens with its hex field focused");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).ui.appearance_edit.is_none()), "Esc closed the editor");
}

/// Live (behaviours "Appearance editor R / G / B / A / hex"): Tab goes A → # → R → G → B, a field emptied shows its
/// value again when left, Enter accepts and closes the editor.
#[gpui::test]
fn the_appearance_editors_fields_tab_and_enter_as_live(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "appearance-tab");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Parts(vec![]), w, cx))).unwrap();
    draw(cx, window);
    let focused = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let e = view.read(cx).ui.appearance_edit.as_ref().unwrap();
            [&e.alpha, &e.hex, &e.channels[0], &e.channels[1], &e.channels[2]].iter().position(|f| f.read(cx).focus_handle(cx).is_focused(w))
        })
        .unwrap()
    };
    assert_eq!(focused(cx), Some(1), "the hex field first");
    keys(cx, window, &["tab"]);
    assert_eq!(focused(cx), Some(2), "Tab: R");
    keys(cx, window, &["1", "2", "tab"]);
    assert_eq!(focused(cx), Some(3), "Tab: G");
    keys(cx, window, &["tab", "tab"]);
    // Live appearance-part-rgb-escape: after B, Tessellation quality's select (no colour field).
    assert_eq!(focused(cx), None, "after B, the select");
    keys(cx, window, &["shift-tab", "shift-tab", "shift-tab"]);
    assert_eq!(focused(cx), Some(2), "Shift+Tab back to R");
    keys(cx, window, &["backspace", "backspace", "tab"]);
    let r = cx.update(|cx| {
        let e = view.read(cx).ui.appearance_edit.as_ref().unwrap();
        (e.rgb[0], e.channels[0].read(cx).value().to_string())
    });
    assert_eq!(r, (12, "12".to_string()), "R emptied keeps 12");
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).ui.appearance_edit.is_none()), "Enter closed the editor");
}

/// Live fa143-r-abc, -r-neg, -hex-invalid: a key a colour field refuses changes nothing, the text before it staying
/// selected ("abc" over a selected 157: 157; "-5": 5; "GGGGGG" over the hex: it stays); a paste keeps its hex digits.
#[gpui::test]
fn a_colour_field_refuses_a_key_it_cannot_take(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "appearance-refuse");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Parts(vec![]), w, cx))).unwrap();
    draw(cx, window);
    let field = |cx: &mut TestAppContext, i: usize| {
        cx.update(|cx| {
            let e = view.read(cx).ui.appearance_edit.as_ref().unwrap();
            let f = [&e.hex, &e.channels[0]][i].read(cx);
            (f.value().to_string(), f.selected_range())
        })
    };
    let hex = field(cx, 0).0;
    keys(cx, window, &["secondary-a", "g", "g"]);
    assert_eq!(field(cx, 0), (hex.clone(), 0..6), "G refused: the hex stays, selected");
    keys(cx, window, &["tab"]);
    let r = field(cx, 1).0;
    keys(cx, window, &["secondary-a", "a", "b", "c"]);
    assert_eq!(field(cx, 1), (r.clone(), 0..r.len()), "letters refused: R stays, selected");
    keys(cx, window, &["-", "5"]);
    assert_eq!(field(cx, 1).0, "5", "- refused, 5 typed over the selection");
    keys(cx, window, &["shift-tab"]);
    cx.update_window(window, |_, w, cx| {
        let e = view.read(cx).ui.appearance_edit.as_ref().unwrap().hex.clone();
        e.update(cx, |s, cx| {
            s.set_value("#0000ff", w, cx);
            cx.emit(gpui_kit::component::input::InputEvent::Change);
        });
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(field(cx, 0).0, "0000FF", "a pasted # dropped, the hex digits kept");
}

/// Live workflow 28 (qa APPEARANCE-RGB-FIELD-SCROLL): R selected whole, 200 typed, Tab: the left field shows its
/// start, "200", not the end it scrolled to while typing ("00").
#[gpui::test]
fn a_left_colour_field_shows_the_start_of_its_value(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "appearance-r-scroll");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Parts(vec![]), w, cx))).unwrap();
    draw(cx, window);
    let r_scroll = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.appearance_edit.as_ref().unwrap().channels[0].read(cx).scroll_offset().x);
    keys(cx, window, &["tab", "secondary-a", "2", "0", "0"]);
    draw(cx, window);
    let typing = r_scroll(cx);
    keys(cx, window, &["tab"]);
    draw(cx, window);
    let left = r_scroll(cx);
    let r = cx.update(|cx| view.read(cx).ui.appearance_edit.as_ref().unwrap().rgb[0]);
    assert_eq!((r, typing < gpui::px(0.), left), (200, true, gpui::px(0.)), "(R, scrolled while typing, offset when left)");
}

/// Live2 mass-appear-1118, the Mixer tab: a press alone in the saturation / value square changes nothing; a drag sets
/// the colour (the hex follows); a click on the hue strip takes its hue and keeps saturation and value.
#[gpui::test]
fn the_appearance_mixer_changes_on_a_drag_not_a_press(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "appearance-mixer");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Parts(vec![]), w, cx))).unwrap();
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.appearance_edit.as_mut().unwrap().mixer = true;
        cx.notify();
    }));
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = view.read(cx).ui.appearance_edit.as_ref().unwrap();
        (e.rgb, e.hex.read(cx).value().to_string(), e.mix.s, e.mix.v)
    });
    let bounds = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel).expect(sel);
    let sq = bounds(cx, "mixer-square");
    let at = |b: gpui_kit::Bounds<gpui_kit::Pixels>, fx: f32, fy: f32| gpui_kit::point(b.left() + b.size.width * fx, b.top() + b.size.height * fy);
    let start = state(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at(sq, 0.5, 0.5), modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    draw(cx, window);
    let pressed = state(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at(sq, 0.75, 0.25), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at(sq, 0.75, 0.25), modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    let dragged = state(cx);
    let strip = bounds(cx, "mixer-strip");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at(strip, 0.5, 1.0 / 3.0), Modifiers::default());
    draw(cx, window);
    let hued = state(cx);
    let hex = |rgb: [u8; 3]| format!("{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
    assert_eq!(pressed.0, start.0, "a press alone changes nothing");
    assert!(dragged.0 != start.0 && dragged.1.to_lowercase().contains(&hex(dragged.0)), "the drag sets the colour and the hex: {dragged:?}");
    assert!(hued.0 != dragged.0 && (hued.2, hued.3) == (dragged.2, dragged.3), "a hue click keeps saturation and value: {dragged:?} -> {hued:?}");
}

/// Live (ui-parity appearance-face-row-remove): the appearance editor commits as you type, so Undo turns on with the
/// first change; ✓ makes the session one undo step, and ✕ puts the appearances back with no step.
#[gpui::test]
fn the_appearance_editor_commits_as_you_type(cx: &mut TestAppContext) {
    use super::super::appearance::EditTarget;
    use noshape_model::reference::FeatureId;
    let (window, view) = part_studio(cx, "appearance-live");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Add features", cx, |ps| {
                    ps.features.push(noshape_model::partstudio::Feature { id: FeatureId(9002), type_id: "extrude".into(), name: "Extrude 1".into(), suppressed: false, params: Default::default(), folder: None, custom_name: false, hidden: false, suppression_expr: None, sub_features: Vec::new() });
                })
            });
        })
    });
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let d = v.doc.read(cx);
            let colors: Vec<[f32; 4]> = v.studio(cx).map(|s| s.appearances.iter().map(|a| a.color).collect()).unwrap_or_default();
            (colors.len(), colors.first().map(|c| c[0]), d.session.undo_len(), d.can_undo())
        })
    };
    let open = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(EditTarget::Feature(FeatureId(9002), None), w, cx))).unwrap();
    let set = |cx: &mut TestAppContext, rgb: [u8; 3]| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_edit_color(rgb, w, cx))).unwrap();
    let (_, _, steps, _) = state(cx);
    open(cx);
    set(cx, [200, 0, 0]);
    let (n, r, now, undo) = state(cx);
    assert_eq!((n, now, undo), (1, steps, true), "the first change is in the document at once, Undo on, no step yet");
    assert!(r.is_some_and(|r| (r - super::super::appearance::srgb_to_lin(200)).abs() < 1e-6), "{r:?}");
    set(cx, [10, 0, 0]);
    cx.update(|cx| view.update(cx, |v, cx| v.accept_appearance(cx)));
    let (n, _, after, _) = state(cx);
    assert_eq!((n, after), (1, steps + 1), "✓: one undo step for the session");
    open(cx);
    set(cx, [90, 0, 0]);
    cx.update(|cx| view.update(cx, |v, cx| v.cancel_appearance(cx)));
    let (n, r, after_cancel, _) = state(cx);
    assert_eq!((n, after_cancel), (1, steps + 1), "✕: no new step");
    assert!(r.is_some_and(|r| (r - super::super::appearance::srgb_to_lin(10)).abs() < 1e-6), "✕ put the colour back: {r:?}");
}

/// core-workflow 8.2.11: Extrude 1 › Add appearance to feature… opens "Face appearance 1" with "Extrude 1" in its
/// Faces or features field, black, the focus on the body; Sketch 1's editor is "Appearance" at #999 (live 1663).
#[gpui::test]
fn a_features_appearance_opens_as_live(cx: &mut TestAppContext) {
    use super::super::appearance::EditTarget;
    use noshape_model::reference::FeatureId;
    let (window, view) = part_studio(cx, "appearance-feature");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Add features", cx, |ps| {
                    for (id, ty, name) in [(9001, "sketch", "Sketch 1"), (9002, "extrude", "Extrude 1")] {
                        ps.features.push(noshape_model::partstudio::Feature { id: FeatureId(id), type_id: ty.into(), name: name.into(), suppressed: false, params: Default::default(), folder: None, custom_name: false, hidden: false, suppression_expr: None, sub_features: Vec::new() });
                    }
                })
            });
        })
    });
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    let open = |cx: &mut TestAppContext, target: EditTarget| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(target, w, cx))).unwrap();
        draw(cx, window);
        cx.update_window(window, |_, w, cx| {
            let v = view.read(cx);
            let e = v.ui.appearance_edit.as_ref().expect("the editor");
            let (title, faces) = v.appearance_heading(&e.target, cx);
            (title.to_string(), faces, e.rgb, e.hex.read(cx).focus_handle(cx).is_focused(w))
        })
        .unwrap()
    };
    assert_eq!(open(cx, EditTarget::Feature(FeatureId(9002), None)), ("Face appearance 1".into(), Some("Extrude 1".into()), [0, 0, 0], false));
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).ui.appearance_edit.is_none()), "Esc cancelled the face appearance");
    assert_eq!(open(cx, EditTarget::Feature(FeatureId(9001), None)), ("Appearance".into(), None, [0x99, 0x99, 0x99], true));
    keys(cx, window, &["escape"]);
    // The panel's Add face appearance on no faces: black, ✓ off (live appearance-1123 q1-panel-add-face-appearance-click).
    let (rgb, ok) = (open(cx, EditTarget::Faces(Vec::new(), None)).2, cx.update(|cx| view.read(cx).ui.appearance_edit.as_ref().map(|e| e.acceptable())));
    assert_eq!((rgb, ok), ([0, 0, 0], Some(false)), "(colour, ✓ on) with no faces");
    keys(cx, window, &["escape"]);
    // A feature's face appearance edited from its panel row selects the feature's row (live ap467-feature-edit s23).
    open(cx, EditTarget::Faces(vec![Reference::Feature(FeatureId(9002))], Some(0)));
    let (selection, features) = cx.update(|cx| (view.read(cx).selection.len(), view.read(cx).selected_features.clone()));
    assert_eq!((selection, features), (0, vec![FeatureId(9002)]), "(selection, selected rows)");
}

/// workflow-keyboard-mouse "p" (live request 1673): p sets the default planes' own visibility: with Top shown and
/// Front / Right hidden it hides Top too, then shows all three.
#[gpui::test]
fn p_hides_the_default_planes_then_shows_them(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "p-planes");
    let planes = [DatumPlane::Top, DatumPlane::Front, DatumPlane::Right].map(Reference::Plane);
    cx.update(|cx| view.update(cx, |v, cx| v.set_visibility(&planes[1..], true, cx)));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    let hidden = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map(|s| planes.iter().filter(|p| s.hidden_defaults.contains(p)).count()).unwrap_or(0));
    assert_eq!(hidden(cx), 2);
    keys(cx, window, &["p"]);
    assert_eq!(hidden(cx), 3, "a shown plane: p hides all three");
    keys(cx, window, &["p"]);
    assert_eq!(hidden(cx), 0, "all hidden: p shows all three");
}

/// User P1 (10-31): Esc on a dialog whose preview is still regenerating shows the document as it was before the edit
/// at once (the same display, no dialog, no spinner, in the same update), and the cancelled run's late result never
/// replaces it.
#[gpui::test]
fn cancel_shows_the_document_before_the_edit_at_once(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "cancel-at-once");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let before = cx.update(|cx| view.read(cx).display.clone());
    assert!(cx.update(|cx| view.read(cx).pending.is_none()), "settled before the edit");
    // The dialog opens and its preview regeneration starts; the executor doesn't run it before the Esc (a slow one).
    let after_esc = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| v.start_feature("extrude", w, cx));
            assert!(view.read(cx).edit.is_some() && view.read(cx).pending.is_some(), "the preview regenerating");
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
            let v = view.read(cx);
            (v.edit.is_some(), v.pending.is_some(), std::sync::Arc::ptr_eq(&v.display, &before))
        })
        .unwrap();
    assert_eq!(after_esc, (false, false, true), "(dialog open, spinner, other display) right after Esc");
    // Whatever the cancelled run still delivers is dropped.
    draw(cx, window);
    let settled = cx.update(|cx| {
        let v = view.read(cx);
        (v.pending.is_some(), std::sync::Arc::ptr_eq(&v.display, &before))
    });
    assert_eq!(settled, (false, true), "no late result, no spinner");
}

/// User P1 (11-01): a dialog opened while an earlier edit still regenerates cancels at once too: Esc shows the last
/// finished result (no dialog, the new feature not drawn) in the same update; neither run's late result is shown, and
/// the earlier edit's document then regenerates afresh (its new variable drawn, the cancelled extrude never).
#[gpui::test]
fn cancel_during_an_earlier_regeneration_shows_the_last_result(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "cancel-earlier");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let before = cx.update(|cx| view.read(cx).display.clone());
    let after_esc = cx
        .update_window(window, |_, w, cx| {
            // A committed edit (a Variable) starts regenerating; before it finishes, a dialog opens and is cancelled.
            let var = view.update(cx, |v, cx| {
                let (tab, units) = (v.tab, v.doc.read(cx).session.doc.settings.units);
                let var = v.doc.update(cx, |doc, cx| {
                    let mut id = None;
                    doc.edit_studio(tab, "Create variable", cx, |ps| id = noshape_model::variable_table::create(ps, "w", "LENGTH", "1 mm", "", None, &units).ok());
                    id.expect("a variable")
                });
                v.start_feature("extrude", w, cx);
                var
            });
            let extrude = view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.id).expect("the dialog");
            assert!(view.read(cx).pending.is_some(), "both regenerating");
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
            let v = view.read(cx);
            ((v.edit.is_some(), std::sync::Arc::ptr_eq(&v.display, &before)), var, extrude)
        })
        .unwrap();
    let (state, var, extrude) = after_esc;
    assert_eq!(state, (false, true), "(dialog open, other display) right after Esc");
    // (The fresh run coalesces with the burst of requests: its 12 ms wait.)
    cx.executor().advance_clock(std::time::Duration::from_millis(50));
    draw(cx, window);
    let settled = cx.update(|cx| {
        let v = view.read(cx);
        (v.pending.is_some(), v.display.feature_state(var).is_some(), v.display.feature_state(extrude).is_some())
    });
    assert_eq!(settled, (false, true, false), "(spinner, variable drawn, cancelled extrude drawn) once settled");
}

/// A feature dialog of `type_id` (its defaults, `set` applied) in the test window's app, with no field active yet.
fn dialog_of(cx: &mut TestAppContext, view: &Entity<PartStudioView>, type_id: &str, set: impl FnOnce(&mut noshape_model::params::ParamValues)) -> Entity<crate::feature_dialog::FeatureDialog> {
    cx.update(|cx| {
        let v = view.read(cx);
        let units = v.doc.read(cx).session.doc.settings.units;
        let mut f = v.studio(cx).expect("studio").new_feature(type_id, &units).expect("feature type");
        set(&mut f.params);
        let labeler: crate::feature_dialog::RefLabeler = std::sync::Arc::new(|r: &Reference| format!("{r:?}"));
        cx.new(|cx| crate::feature_dialog::FeatureDialog::new(f, units, labeler, cx))
    })
}

fn pick(cx: &mut TestAppContext, d: &Entity<crate::feature_dialog::FeatureDialog>, r: Reference) {
    cx.update(|cx| d.update(cx, |d, cx| d.add_pick(r, cx)));
}

fn active(cx: &mut TestAppContext, d: &Entity<crate::feature_dialog::FeatureDialog>) -> Option<String> {
    cx.update(|cx| d.read(cx).active_query.clone())
}

fn focus(cx: &mut TestAppContext, d: &Entity<crate::feature_dialog::FeatureDialog>, field: &str) {
    cx.update(|cx| d.update(cx, |d, _| d.user_focus_query(field)));
}

fn picks(cx: &mut TestAppContext, d: &Entity<crate::feature_dialog::FeatureDialog>, field: &str) -> Vec<Reference> {
    cx.update(|cx| d.read(cx).feature.params.query(field).to_vec())
}

const P: [Reference; 3] = [Reference::Plane(DatumPlane::Top), Reference::Plane(DatumPlane::Front), Reference::Plane(DatumPlane::Right)];

/// Live sw405-thin-mid: New clicked while New is selected sets nothing, so Mid plane later still turns the Sweep Add;
/// Add clicked is the user's.
#[gpui::test]
fn a_click_on_the_selected_tab_leaves_it_to_the_heuristics(cx: &mut TestAppContext) {
    let (_, view) = part_studio(cx, "tab-reclick");
    let d = dialog_of(cx, &view, "sweep", |_| {});
    let set = |cx: &mut TestAppContext, op: &str| {
        cx.update(|cx| d.update(cx, |d, cx| d.set_value("operationType", noshape_model::params::ParamValue::Enum(op.into()), cx)));
        cx.update(|cx| d.read(cx).user_set.contains("operationType"))
    };
    assert_eq!((set(cx, "NEW"), set(cx, "ADD")), (false, true));
}

/// Auto-advance (user 10-31; live behaviours "psui (2026-10-31, PRIORITY) selection-field auto-advance", request
/// 1650): Mate connector's Origin entity (≤1) passes the focus over Realign, Move and Owner entity to Select owner
/// entity, filled already (rule 3); that one, full, replaces and moves on to Attach to; the last field keeps the
/// focus and replaces (rule 5).
#[gpui::test]
fn mate_connector_fields_advance_over_their_checkboxes(cx: &mut TestAppContext) {
    let (_, view) = part_studio(cx, "advance-mc");
    let d = dialog_of(cx, &view, "mateConnector", |p| {
        p.set("attachmentOption", noshape_model::params::ParamValue::Enum("TO_SELECTION".into()));
        p.set("ownerPart", noshape_model::params::ParamValue::Query(vec![P[2].clone()]));
    });
    focus(cx, &d, "originQuery");
    pick(cx, &d, P[0].clone());
    assert_eq!(active(cx, &d).as_deref(), Some("ownerPart"), "Origin entity full: on to the (filled) owner");
    pick(cx, &d, P[1].clone());
    assert_eq!(picks(cx, &d, "ownerPart"), vec![P[1].clone()], "a full one-pick field replaces");
    assert_eq!(active(cx, &d).as_deref(), Some("attachTo"));
    pick(cx, &d, P[0].clone());
    pick(cx, &d, P[2].clone());
    assert_eq!(active(cx, &d).as_deref(), Some("attachTo"), "the last field keeps the focus");
    assert_eq!(picks(cx, &d, "attachTo"), vec![P[2].clone()]);
}

/// Sheet metal Bend: Bend line (≤1) ⇒ Sheet metal face to bend (≤1) over Hold opposite side; back in the full
/// Bend line (a click), a new pick replaces and moves on again (rule 4).
#[gpui::test]
fn bend_line_advances_and_a_full_one_replaces_and_advances_again(cx: &mut TestAppContext) {
    let (_, view) = part_studio(cx, "advance-bend");
    let d = dialog_of(cx, &view, "sheetMetalBend", |_| {});
    focus(cx, &d, "bendReference");
    pick(cx, &d, P[0].clone());
    assert_eq!(active(cx, &d).as_deref(), Some("face"));
    focus(cx, &d, "bendReference");
    pick(cx, &d, P[1].clone());
    assert_eq!(picks(cx, &d, "bendReference"), vec![P[1].clone()]);
    assert_eq!(active(cx, &d).as_deref(), Some("face"), "refilled: on again");
}

/// The printable knurl (the user's custom feature, tests/fs/knurl_b94.fs): Start and end edges (MaxNumberOfPicks
/// 2) keeps the focus after one edge and jumps over its six controls to Targets after the second. A chip's × gives
/// the field the focus (rule 6) and refilling it to two advances again (live feat19-followup-1129). A third edge into
/// the full field drops the oldest (rule 4).
#[gpui::test]
fn knurl_edges_take_two_then_targets_and_rearm_after_a_removal(cx: &mut TestAppContext) {
    let (_, view) = part_studio(cx, "advance-knurl");
    let mut doc = noshape_model::Document::new();
    let fs = doc.add_tab("Feature Studio 1", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(include_str!("../../../model/tests/fs/knurl_b94.fs"))));
    let _ = noshape_model::custom::DocumentScripts::from_document(&doc);
    let d = dialog_of(cx, &view, &noshape_model::custom::type_id(fs, "myFeature"), |_| {});
    focus(cx, &d, "edges");
    pick(cx, &d, P[0].clone());
    assert_eq!(active(cx, &d).as_deref(), Some("edges"), "one of two");
    pick(cx, &d, P[1].clone());
    assert_eq!(active(cx, &d).as_deref(), Some("targets"), "two: on to Targets");
    // A third edge into the full field: the oldest goes, and it moves on.
    focus(cx, &d, "edges");
    pick(cx, &d, P[2].clone());
    assert_eq!(picks(cx, &d, "edges"), vec![P[1].clone(), P[2].clone()]);
    assert_eq!(active(cx, &d).as_deref(), Some("targets"));
    // × on the first chip (Targets active): Start and end edges takes the focus; refilled, it advances.
    cx.update(|cx| d.update(cx, |d, _| d.remove_picks("edges", &[0])));
    assert_eq!(active(cx, &d).as_deref(), Some("edges"));
    pick(cx, &d, P[0].clone());
    assert_eq!(active(cx, &d).as_deref(), Some("targets"), "after a chip's × the refill advances");
}

/// Revolve's angle handle snaps as live (psb 10-24 rev, 1 px steps: 45 → 47.5365 → 50 → 52.2405 → 52.8758 → 55 →
/// 57.3507 → 57.9137 → 60 → 62.1854 → 62.5070 → 62.9932 → 65): to a multiple of 5° within 2° of it.
/// A Revolve of a part's face has its angle handle (live feat19-revolve-angle-drag: the block's front face about its
/// corner edge, the handle at the face's middle swept by the angle: 30 deg at (17.32, -10, 5) mm); ours had one only for a
/// sketch region, so the drag grabbed nothing.
#[gpui::test]
fn a_revolved_faces_angle_handle_sits_at_the_faces_middle(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "revolve", "name": "Revolve 1", "params": { "entities": ["face through [20, 0, 5]"], "axis": ["edge through [0, 0, 3]"], "fullRevolve": false, "angle": "30 deg", "operationType": "ADD" } }
    ] });
    let (window, view) = part_studio_from(cx, "revolve-face-handle", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).and_then(|st| st.features.iter().find(|f| f.name == "Revolve 1").map(|f| f.id))).expect("Revolve 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.before_context.is_some());
    let end = cx.update(|cx| match view.read(cx).current_manip(cx) {
        Some(crate::part_studio::manipulators::Manip::Handles(hs)) => hs.iter().flatten().find_map(|h| match h {
            crate::part_studio::manipulators::Handle::Arc(a) => Some(a.origin + glam::DQuat::from_axis_angle(a.axis, a.angle) * a.radial),
            _ => None,
        }),
        _ => None,
    });
    let end = end.expect("Revolve's angle handle") * 1e3;
    assert!((end.x - 17.32).abs() < 0.1 && (end.y + 10.0).abs() < 0.1 && (end.z - 5.0).abs() < 0.1, "the handle at {end:?} mm, live (17.32, -10, 5)");
}

#[test]
fn revolve_angles_snap_to_five_degrees_as_live() {
    use super::super::manipulators::snap_degrees;
    for (dragged, shown) in [(47.5365, 47.5365), (48.1, 50.0), (52.2405, 52.2405), (52.8758, 52.8758), (53.2, 55.0), (62.9932, 62.9932), (63.5, 65.0), (359.0, 360.0), (365.0, 360.0)] {
        assert!((snap_degrees(dragged, 200.) - shown).abs() < 1e-9, "{dragged} → {}", snap_degrees(dragged, 200.));
    }
}

/// Extrude's Second end position (std addExtrudeManipulator, live psb 10-24 ex2): a second arrow at the second cap,
/// hit as the second handle; dragging it sets only the second end's Depth (the first stays). Through all's direction
/// arrow flips on a click (live 11-01). Shell and Chamfer show no manipulator (std adds none; live psb 10-24).
#[gpui::test]
fn extrude_second_end_has_its_own_arrow(cx: &mut TestAppContext) {
    use super::super::manipulators::{Handle, Manip};
    let (window, view) = sketch_with(cx, "second-end", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.finish_sketch(w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let sk = v.display.sketches.first().expect("the sketch");
            v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().expect("a region").key.clone() }];
            v.start_feature("extrude", w, cx);
            let d = v.edit.as_ref().expect("the dialog").dialog.clone();
            d.update(cx, |d, _| {
                d.feature.params.set("hasSecondDirection", noshape_model::ParamValue::Bool(true));
                d.feature.params.set("secondDirectionBound", noshape_model::ParamValue::Enum("BLIND".into()));
                d.feature.params.set("secondDirectionDepth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("10 mm")));
            });
        })
    })
    .unwrap();
    draw(cx, window);
    let (at, to) = view.update(cx, |v, cx| {
        v.sync_manipulator(cx);
        let Some(Manip::Handles([Some(Handle::Arrow(a)), Some(Handle::Arrow(b)), ..])) = v.current_manip(cx) else { panic!("two arrows") };
        assert!(b.secondary && a.dir.dot(b.dir) < 0.0, "the second end's double chevron, the other way");
        let vp = v.viewport.read(cx);
        let tip = b.base + b.dir * b.length;
        let (p0, p1) = (vp.project(tip).unwrap(), vp.project(tip + b.dir * 1e-3).unwrap());
        let along = (p1 - p0).normalize();
        let at = p0 + along * 20.0;
        assert_eq!(vp.manipulator_index_at(at), Some(1), "the second arrow's glyph");
        let to = at + along * 40.0;
        ((at.x, at.y), (to.x, to.y))
    });
    let depths = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let p = &v.edit.as_ref().expect("still editing").dialog.read(cx).feature.params;
            (p.expr("depth").map(|x| x.text.clone()), p.expr("secondDirectionDepth").map(|x| x.text.clone()))
        })
    };
    let (first, _) = depths(cx);
    drag(cx, window, &view, at, to, 4);
    let (depth, second) = depths(cx);
    assert_eq!(depth, first, "the first depth unchanged");
    let second = second.expect("second depth");
    assert!(second != "10 mm" && second.ends_with("mm"), "the second depth dragged: {second}");
    // Through all: a direction arrow on the region; a click on it flips the direction (live 11-01).
    let flipped = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().expect("editing").dialog.read(cx).feature.params.bool("oppositeDirection"));
    cx.update(|cx| {
        let d = view.read(cx).edit.as_ref().expect("editing").dialog.clone();
        d.update(cx, |d, _| d.feature.params.set("endBound", noshape_model::ParamValue::Enum("THROUGH_ALL".into())));
    });
    draw(cx, window);
    let before = flipped(cx);
    let at = view.update(cx, |v, cx| {
        v.sync_manipulator(cx);
        let Some(Manip::Handles([Some(Handle::Arrow(a)), ..])) = v.current_manip(cx) else { panic!("the direction arrow") };
        assert!(a.param.is_empty(), "nothing to drag");
        let vp = v.viewport.read(cx);
        let (p0, p1) = (vp.project(a.base).unwrap(), vp.project(a.base + a.dir * 1e-3).unwrap());
        let at = p0 + (p1 - p0).normalize() * 30.0;
        (at.x, at.y)
    });
    click(cx, window, &view, at);
    assert_eq!(flipped(cx), !before, "a click flips it");
    for ty in ["shell", "chamfer"] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.cancel_edit(w, cx);
            v.start_feature(ty, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        assert!(cx.update(|cx| view.read(cx).current_manip(cx).is_none()), "{ty} has no manipulator");
    }
}

/// A part from a corner rectangle extruded (the dialog's preview and the commit waited for), its top and bottom faces.
fn block_part(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Reference, Reference) {
    let (window, view) = sketch_with(cx, name, Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.finish_sketch(w, cx);
    }))
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let sk = v.display.sketches.first().expect("the sketch");
            v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().expect("a region").key.clone() }];
            v.start_feature("extrude", w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    // ✓ once the preview has regenerated (a regeneration without an error makes the dialog dirty).
    wait_until(cx, window, |cx| view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).can_submit()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    // The commit's regeneration (it waits out a burst's 12 ms first): the preview's context already has the part, so
    // wait for the consumed sketch to hide too (a loaded land server's box test still saw it).
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        v.context.as_ref().is_some_and(|c| !c.bodies.is_empty()) && v.display.sketches.iter().all(|s| s.hidden) && v.display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid)
    });
    // The part's flat faces at its top and bottom.
    let (top, bottom) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let flat_at = |want_top: bool| {
            let zs: Vec<(Reference, f32, f32)> = b
                .face_refs
                .iter()
                .enumerate()
                .filter_map(|(i, r)| {
                    let &(first, count) = b.mesh.face_ranges.get(i)?;
                    let z: Vec<f32> = b.mesh.indices[first as usize..(first + count) as usize].iter().map(|&k| b.mesh.positions[k as usize][2]).collect();
                    let (lo, hi) = z.iter().fold((f32::MAX, f32::MIN), |(a, c), x| (a.min(*x), c.max(*x)));
                    ((hi - lo).abs() < 1e-7).then(|| (r.clone(), lo, hi))
                })
                .collect();
            zs.into_iter().max_by(|a, b| if want_top { a.1.total_cmp(&b.1) } else { b.1.total_cmp(&a.1) }).expect("a flat face").0
        };
        (flat_at(true), flat_at(false))
    });
    (window, view, top, bottom)
}

/// Preview audit (live 11-01): a Shell's removed face shows as it was before the feature, not on the rim the shell
/// leaves (which keeps the face's name): the open Shell dialog counts the picked top face as changed, a face it
/// leaves alone (the bottom) as not.
#[gpui::test]
fn a_shelled_face_is_highlighted_as_before(cx: &mut TestAppContext) {
    let (window, view, top, bottom) = block_part(cx, "shell-pick");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_feature("shell", w, cx);
            let d = v.edit.as_ref().expect("the Shell dialog").dialog.clone();
            d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(vec![top.clone()]), cx));
        })
    })
    .unwrap();
    // The preview over the model before it.
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        v.ui.preview_before.is_some() && v.edit.as_ref().and_then(|e| v.display.feature_state(e.dialog.read(cx).feature.id)).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Ok)
    });
    let state = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.edit.as_ref().map(|e| e.dialog.read(cx).feature.id);
        (v.ui.preview_before.is_some(), id.and_then(|id| v.display.feature_state(id)).map(|s| (s.status, s.message.clone())), v.edit.as_ref().map(|e| e.dialog.read(cx).feature.params.query("entities").to_vec()))
    });
    assert!(state.0 && matches!(state.1, Some((noshape_model::display::FeatureStatus::Ok, _))), "the shell previewed over the model before it: {state:?}");
    let changed = cx.update(|cx| view.read(cx).changed_picks(&[top.clone(), bottom.clone()]));
    assert_eq!(changed, vec![top], "the removed top face, not the bottom");
    // Live 11-01: the removed face filled khaki at half (the opening and the rim) under its outline.
    let drawn = cx.update(|cx| view.read(cx).ui.consumed_lines.as_ref().map(|c| c.5.iter().map(|i| (matches!(i.drawable, noshape_render::Drawable::Mesh(_)), i.color[3])).collect::<Vec<_>>()));
    // (The outline twice: as drawn, and its hidden-only clone, so the face's edges show whole: qa FEEL-BEND-FACE-PICKED-LOOK.)
    assert_eq!(drawn, Some(vec![(true, 0.47), (false, 1.0), (false, 1.0)]), "the removed face's fill, then its outline");
}

/// Live2 feature-dialogs-1119 (Lo-extrude-open.png): a shown sketch's closed rectangle is filled light grey at rest, as
/// while editing it (ours drew its outline only).
#[gpui::test]
fn a_shown_sketchs_closed_loop_is_filled_at_rest(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-fill-at-rest", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    draw(cx, window);
    let fills = cx.update(|cx| {
        let v = view.read(cx);
        v.viewport.read(cx).scene().instances.iter().filter(|i| matches!(i.drawable, noshape_render::Drawable::Mesh(_)) && !i.pickable && (i.color[3] - 0.33).abs() < 1e-6).count()
    });
    assert_eq!(fills, 1, "the rectangle's fill at rest");
}

/// Live behaviours "psui exited sketch dots and fill" (c-1, qa SKETCH-ON-FACE-EXITED-LOOK): a rectangle sketched on a
/// part's face is not filled at rest, its lines over the face's own colour (on a plane it is, above).
#[gpui::test]
fn a_shown_sketchs_closed_loop_on_a_face_is_not_filled_at_rest(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "sk-face-rest-fill", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![v.display.bodies[0].face_refs[0].clone()];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    let (window, view) = sketch_in_tool(cx, window, view, Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    draw(cx, window);
    let (on_face, fills) = cx.update(|cx| {
        let v = view.read(cx);
        let on_face = v.display.sketches.iter().filter(|s| !s.hidden).map(|s| s.on_face).collect::<Vec<_>>();
        (on_face, v.viewport.read(cx).scene().instances.iter().filter(|i| matches!(i.drawable, noshape_render::Drawable::Mesh(_)) && !i.pickable && (i.color[3] - 0.33).abs() < 1e-6).count())
    });
    assert_eq!((on_face, fills), (vec![true], 0), "(the shown sketches on a face, rest fills)");
}

/// Live2 feature-dialogs-1119 (rcmp2.png): Extrude's picked top face under its preview takes a warm tint, filled at
/// half under its orange outline (ours had the outline only, the face blue).
#[gpui::test]
fn an_extrudes_picked_face_is_tinted_under_its_preview(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "extrude-face-tint");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_feature("extrude", w, cx);
            let d = v.edit.as_ref().expect("the Extrude dialog").dialog.clone();
            d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(vec![top.clone()]), cx));
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        v.ui.preview_before.is_some() && v.edit.as_ref().and_then(|e| v.display.feature_state(e.dialog.read(cx).feature.id)).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Ok)
    });
    draw(cx, window);
    let drawn = cx.update(|cx| view.read(cx).ui.consumed_lines.as_ref().map(|c| c.5.iter().map(|i| (matches!(i.drawable, noshape_render::Drawable::Mesh(_)), i.color[3])).collect::<Vec<_>>()));
    // (The outline as drawn and its hidden-only clone, as a Bend's filled face: qa FEEL-BEND-FACE-PICKED-LOOK.)
    assert_eq!(drawn, Some(vec![(true, 0.5), (false, 1.0), (false, 1.0)]), "the picked face's tint, then its outline");
}

/// Live manip-feel-1118 m6, 1122 transform-x-drag: a Transform that moves a part leaves its old place light grey and
/// see-through with no edges, and shows the moved part as it is, opaque in its colour (qa FEEL-TRANSFORM-TRIAD-LOOK).
#[gpui::test]
fn a_transforms_old_place_is_a_light_grey_ghost(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "transform-ghost");
    let body = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").id.clone());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_feature("transform", w, cx);
            let d = v.edit.as_ref().expect("the Transform dialog").dialog.clone();
            d.update(cx, |d, cx| {
                d.set_value("entities", noshape_model::ParamValue::Query(vec![Reference::Body(body.clone())]), cx);
                d.set_value("transformType", noshape_model::ParamValue::Enum("TRANSLATION_3D".into()), cx);
                d.set_value("dx", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("30 mm")), cx);
            });
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui.transform_ghost.is_empty());
    let shown = cx.update(|cx| view.read(cx).display_for_scene_inner());
    let lin = crate::theme::lin;
    let near = |c: [f32; 4], want: [f32; 4], a: f32| (0..3).all(|i| (c[i] - want[i]).abs() < 1e-4) && (c[3] - a).abs() < 1e-4;
    let ghost = shown.bodies.iter().find(|b| b.id.index & (1 << 31) != 0).expect("the old place's ghost");
    assert!(near(ghost.color, lin(0xc9ced2), 0.6) && ghost.mesh.edges.is_empty(), "the ghost light grey at 0.6 with no edges: {:?}", ghost.color);
    let moved = shown.bodies.iter().find(|b| b.id == body).expect("the moved part");
    let own = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.id == body).map(|b| b.color)).expect("the part");
    assert!(moved.color == own && moved.color[3] == 1.0 && !moved.mesh.edges.is_empty(), "the moved part in its own colour, opaque, with its edges: {:?} (its own {own:?})", moved.color);
}

/// Live manip-feel-1122 (qa TRANSFORM-ROTATE-EDGE-SENSE): a Rotate about one of the moved part's own edges keeps that
/// axis edge lit orange; the old place shows no other edge.
#[gpui::test]
fn a_transforms_axis_edge_on_the_moved_part_stays_lit(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "transform-axis-lit");
    let (body, axis) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").clone();
        let vertical = |pl: &Vec<[f32; 3]>| pl.len() >= 2 && (pl[0][0] - pl[pl.len() - 1][0]).abs() < 1e-6 && (pl[0][1] - pl[pl.len() - 1][1]).abs() < 1e-6;
        let e = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| vertical(pl)).map(|(r, _)| r.clone()).expect("a vertical edge");
        (b.id.clone(), e)
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_feature("transform", w, cx);
            let d = v.edit.as_ref().expect("the Transform dialog").dialog.clone();
            d.update(cx, |d, cx| {
                d.set_value("entities", noshape_model::ParamValue::Query(vec![Reference::Body(body.clone())]), cx);
                d.set_value("transformType", noshape_model::ParamValue::Enum("ROTATION".into()), cx);
                d.set_value("transformAxis", noshape_model::ParamValue::Query(vec![axis.clone()]), cx);
            });
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui.transform_ghost.is_empty() && !view.read(cx).ui_busy());
    draw(cx, window);
    let shown = cx.update(|cx| view.read(cx).display_for_scene_inner());
    let ghost = shown.bodies.iter().find(|b| b.id.index & (1 << 31) != 0).expect("the old place's ghost");
    let lit = cx.update(|cx| {
        let v = view.read(cx);
        let scene = v.viewport.read(cx).scene();
        v.built.as_ref().map(|b| b.picks.ids_for(&axis).iter().any(|&id| scene.states.get(id as usize).is_some_and(|st| st & noshape_render::state::SELECTED != 0)))
    });
    assert_eq!((ghost.edge_refs.clone(), ghost.mesh.edges.len(), lit), (vec![axis.clone()], 1, Some(true)), "(the ghost's edges, drawn, the axis edge selected)");
}

/// Live shortcuts-ps-1118: Shift+T (Make transparent) with Part 1 selected makes it transparent and clears the
/// selection, as Isolate does.
#[gpui::test]
fn make_transparent_clears_the_selection(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "transparent-clears");
    let body = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").id.clone());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Body(body.clone())];
            v.isolate(crate::part_studio::behaviors::IsolateMode::Transparent, w, cx);
        })
    })
    .unwrap();
    let (selection, transparent) = cx.update(|cx| {
        let v = view.read(cx);
        (v.selection.clone(), v.ui.isolate.as_ref().map(|i| i.bodies.clone()))
    });
    assert_eq!((selection, transparent), (Vec::new(), Some(vec![body])), "(the selection, the parts made transparent)");
}

/// Live2 ps-feel2-1118: Shift+I with Part 1 selected isolates it and clears the selection; Esc closes the dialog and
/// ends isolate.
#[gpui::test]
fn shift_i_isolates_the_selected_part_and_esc_ends_it(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "shift-i");
    let body = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").id.clone());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, _| v.selection = vec![Reference::Body(body.clone())]);
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["shift-i"]);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        (v.ui.isolate.as_ref().map(|i| (i.mode == crate::part_studio::behaviors::IsolateMode::Isolate, i.bodies.clone())), v.selection.len())
    });
    assert_eq!(state(cx), (Some((true, vec![body.clone()])), 0), "(isolating Part 1, selected after)");
    // Live (248, 79): the graphics area's top left, 3 px down, as the feature dialogs; 220 × 231 with Show internal
    // geometry (live asm/isolate-1122 ps-panel).
    draw(cx, window);
    let panel = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ps-isolate").expect("the Isolate dialog");
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let f = |p: gpui_kit::Pixels| f32::from(p).round();
    assert_eq!((f(panel.origin.x - origin.x), f(panel.origin.y - origin.y), f(panel.size.width), f(panel.size.height)), (0., 3., 220., 231.), "(x, y) in the graphics, its size");
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx).0, None, "Esc ends isolate");
}

/// Live keys-1118: Make transparent's slider reopens where it was left; Isolate's is its own (live asm/isolate-1122: 30 %
/// in a new account).
#[gpui::test]
fn the_transparency_slider_is_remembered_per_dialog(cx: &mut TestAppContext) {
    use crate::part_studio::behaviors::IsolateMode;
    let (window, view, _, _) = block_part(cx, "transparency-kept");
    let body = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").id.clone());
    let open = |cx: &mut TestAppContext, mode: IsolateMode, set: Option<f32>| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.selection = vec![Reference::Body(body.clone())];
                v.isolate(mode, w, cx);
                let shown = v.ui.isolate.as_ref().map(|i| i.opacity);
                if let (Some(f), Some(iso)) = (set, v.ui.isolate.as_mut()) {
                    iso.opacity = f;
                }
                v.exit_isolate(w, cx);
                shown
            })
        })
        .unwrap()
    };
    assert_eq!(open(cx, IsolateMode::Transparent, Some(0.3)), Some(0.0), "first open");
    assert_eq!(open(cx, IsolateMode::Transparent, None), Some(0.3), "Make transparent again");
    assert_eq!(open(cx, IsolateMode::Isolate, None), Some(crate::isolate_ui::KNOB_START), "Isolate");
}

/// Live workflow 02 step 29 (qa FEEL-EXTRUDE-ARROW-HOVER-LOOK): a 50 × 25 rectangle's depth arrow stands at its centre
/// (25, 12.5), where live's pointer finds it.
#[gpui::test]
fn an_extrudes_arrow_stands_at_its_regions_centre(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [50, 25]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "arrow-centre", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.first().is_some_and(|s| !s.regions.is_empty()));
    let region = cx.update(|cx| {
        let sk = &view.read(cx).display.sketches[0];
        Reference::SketchRegion { sketch: sk.feature, key: sk.regions[0].key.clone() }
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(vec![region]), cx)));
    let base = cx.update(|cx| view.read(cx).current_arrow(cx).map(|a| a.base * 1e3));
    assert!(base.is_some_and(|b| b.distance(glam::DVec3::new(25.0, 12.5, 0.0)) < 0.01), "the arrow's base (mm): {base:?}");
}

/// Live workflow 15 (qa EXTRUDE-ARROW-GONE-WITH-VARIABLE): Depth "#depth", a Variable Studio's 25 mm, keeps the depth
/// arrow, 25 mm long.
#[gpui::test]
fn an_extrude_depth_from_a_variable_studio_keeps_its_arrow(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "depth-variable-arrow");
    cx.update(|cx| {
        let doc = view.read(cx).doc.clone();
        doc.update(cx, |d, _| {
            let depth = noshape_model::variables::VariableDef { name: "depth".into(), expr: noshape_units::ExprValue::new("25 mm"), kind: Some(noshape_model::variables::VarKind::Length), description: String::new(), description_expr: false, import: None, other_values: Default::default() };
            let vs = noshape_model::variables::VariableStudio { variables: vec![depth], insert_into_all: true, ..Default::default() };
            d.session.doc.add_tab("Variable Studio 1", noshape_model::document::TabContent::VariableStudio(vs));
        })
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(vec![top]), cx)));
    let arrow = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).current_arrow(cx).map(|a| (a.param, a.length)));
    assert!(arrow(cx).is_some_and(|(p, _)| p == "depth"), "the face's depth arrow: {:?}", arrow(cx));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("#depth")), cx)));
    let a = arrow(cx);
    assert!(a.is_some_and(|(p, l)| p == "depth" && (l - 0.025).abs() < 1e-9), "#depth: {a:?}");
}

/// Fillet's drag arrow as std edgeBlendCommon.fs addFilletControlManipulator: on a block's top edge (a 90° convex edge)
/// its tip where the round crosses the faces' bisector (offset radius × (1/cos 45° − 1)), into the material; Width
/// drives the width (offset × |n₀ − n₁| = √2 per width), a conic section its own radius from Radius's place; none for a
/// variable radius.
#[gpui::test]
fn fillet_arrow_as_std(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "fillet-arrow");
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let b = &v.context.as_ref().expect("the part").bodies[0];
        let top = b.shape.bounding_box(false).map(|bb| bb.max.z).unwrap_or(0.0);
        let i = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| (i.start.z - top).abs() < 1e-7 && (i.end.z - top).abs() < 1e-7)).expect("a top edge");
        Reference::Edge((*b.edges[i]).clone())
    });
    let arrow = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).param_arrow(cx).map(|a| (a.param, a.scale, a.dir, a.length)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let set = |cx: &mut TestAppContext, k: &str, v: noshape_model::ParamValue| cx.update(|cx| d.update(cx, |d, cx| d.set_value(k, v, cx)));
    set(cx, "entities", noshape_model::ParamValue::Query(vec![edge]));
    let ratio = std::f64::consts::SQRT_2 - 1.0;
    let a = arrow(cx).expect("the radius arrow");
    assert!(a.0 == "radius" && (a.1 - ratio).abs() < 1e-9 && a.2.z < -0.5, "{a:?}");
    // Live ma459-fillet-esc-held s10: a press on the edge point grabs the arrow by its shaft.
    draw(cx, window);
    view.update(cx, |v, cx| v.sync_manipulator(cx));
    let grab = cx.update(|cx| {
        let v = view.read(cx);
        let base = v.param_arrow(cx)?.base;
        let vp = v.viewport.read(cx);
        vp.project(base).map(|p| vp.manipulator_index_at(p))
    });
    assert_eq!(grab, Some(Some(0)), "the press on the edge grabs the arrow");
    set(cx, "radius", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("2 mm")));
    set(cx, "nonCircularRadius", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("5 mm")));
    set(cx, "crossSection", noshape_model::ParamValue::Enum("CONIC".into()));
    // Placed by Radius still (std's offset is radius × ratio), though the drag sets the conic's own radius (live
    // fl221-conic-drag: Radius 2 mm, the conic's 5 mm; the drag from the edge grabs it).
    let radius = 0.002;
    assert!(arrow(cx).is_some_and(|a| a.0 == "nonCircularRadius" && (a.1 - ratio).abs() < 1e-9 && (a.3 - radius * ratio).abs() < 1e-9), "conic: {:?}", arrow(cx));
    set(cx, "crossSection", noshape_model::ParamValue::Enum("CIRCULAR".into()));
    set(cx, "blendControlType", noshape_model::ParamValue::Enum("WIDTH".into()));
    assert!(arrow(cx).is_some_and(|a| a.0 == "width" && (a.1 - ratio / std::f64::consts::SQRT_2).abs() < 1e-9), "width: {:?}", arrow(cx));
    set(cx, "blendControlType", noshape_model::ParamValue::Enum("RADIUS".into()));
    set(cx, "isVariable", noshape_model::ParamValue::Bool(true));
    assert!(arrow(cx).is_none(), "a variable radius: no arrow");
}

/// Live pc61-ctf-miss s15: Curve to face that misses its targets says so in a bubble while the dialog is open ("No
/// projections found with current selections."): here a top edge along Y projected along X onto the bottom face.
#[gpui::test]
fn a_projected_curve_missing_its_targets_says_so(cx: &mut TestAppContext) {
    let (window, view, _, bottom) = block_part(cx, "proj-miss");
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let b = &v.context.as_ref().expect("the part").bodies[0];
        let top = b.shape.bounding_box(false).map(|bb| bb.max.z).unwrap_or(0.0);
        let i = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| (i.start.z - top).abs() < 1e-7 && (i.end.z - top).abs() < 1e-7 && (i.start.x - i.end.x).abs() < 1e-9)).expect("a top edge along Y");
        Reference::Edge((*b.edges[i]).clone())
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("projectCurves", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    // Each pick once std's editing logic has answered the one before (its first run fills Edges from the preselection).
    wait_until(cx, window, |cx| view.read(cx).ui.std_edit_old.is_some() && view.read(cx).ui.std_edit_task.is_none());
    let set = |cx: &mut TestAppContext, k: &str, v: noshape_model::ParamValue| {
        cx.update(|cx| d.update(cx, |d, cx| d.set_value(k, v, cx)));
        wait_until(cx, window, |cx| view.read(cx).ui.std_edit_task.is_none());
    };
    set(cx, "curveProjectionType", noshape_model::ParamValue::Enum("CURVE_TO_FACE".into()));
    set(cx, "dropTools", noshape_model::ParamValue::Query(vec![edge]));
    set(cx, "projectionType", noshape_model::ParamValue::Enum("DIRECTION".into()));
    set(cx, "directionQuery", noshape_model::ParamValue::Query(vec![P[2].clone()]));
    set(cx, "targets", noshape_model::ParamValue::Query(vec![bottom]));
    const MISS: &str = "No projections found with current selections.";
    wait_until(cx, window, |cx| view.read(cx).message.as_ref().is_some_and(|(_, m)| m == MISS));
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["message"].as_str(), Some(MISS), "{}", state["dialog"]);
}

/// Projected curve's direction flip (audit-part-studio M11; projectCurves.fs addDropCurveManipulator): Curve to face
/// with a Direction, the Top plane: a flip arrow at its origin along +Z, along −Z with Opposite direction; none for
/// Normal to target.
#[gpui::test]
fn projected_curve_direction_flip_as_std(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "proj-flip");
    let arrow = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).param_arrow(cx).map(|a| (a.base, a.dir, a.flip)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("projectCurves", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let set = |cx: &mut TestAppContext, k: &str, v: noshape_model::ParamValue| cx.update(|cx| d.update(cx, |d, cx| d.set_value(k, v, cx)));
    set(cx, "curveProjectionType", noshape_model::ParamValue::Enum("CURVE_TO_FACE".into()));
    set(cx, "projectionType", noshape_model::ParamValue::Enum("DIRECTION".into()));
    set(cx, "directionQuery", noshape_model::ParamValue::Query(vec![P[0].clone()]));
    let a = arrow(cx).expect("a flip arrow");
    assert!(a.0.length() < 1e-12 && a.1.z > 0.999 && a.2 == Some("oppositeDirection"), "{a:?}");
    set(cx, "oppositeDirection", noshape_model::ParamValue::Bool(true));
    assert!(arrow(cx).is_some_and(|a| a.1.z < -0.999), "flipped");
    set(cx, "projectionType", noshape_model::ParamValue::Enum("NORMAL_TO_TARGET".into()));
    assert!(arrow(cx).is_none());
}

/// Body draft's pull direction flip (audit-part-studio M11; bodyDraft.fs createManipulators), pulled along Top's
/// normal: with the Top plane as the parting object, at its origin along +Z (−Z flipped); with the block's top face,
/// at the face's middle; Draft on self on the top face, at its point nearest the Top plane (z of the face).
#[gpui::test]
fn body_draft_flip_as_std(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "body-draft-flip");
    let arrow = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).param_arrow(cx).map(|a| (a.base, a.dir, a.flip)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("bodyDraft", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let set = |cx: &mut TestAppContext, k: &str, v: noshape_model::ParamValue| cx.update(|cx| d.update(cx, |d, cx| d.set_value(k, v, cx)));
    set(cx, "pullDirection", noshape_model::ParamValue::Query(vec![P[0].clone()]));
    set(cx, "partingObject", noshape_model::ParamValue::Query(vec![P[0].clone()]));
    let a = arrow(cx).expect("a flip arrow");
    assert!(a.0.length() < 1e-12 && a.1.z > 0.999 && a.2 == Some("flipPullDirection"), "{a:?}");
    set(cx, "flipPullDirection", noshape_model::ParamValue::Bool(true));
    assert!(arrow(cx).is_some_and(|a| a.1.z < -0.999), "flipped");
    // The top face's middle: the middle of its box.
    let (lo, hi) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let fi = b.face_refs.iter().position(|r| *r == top).expect("the top face");
        let &(first, count) = &b.mesh.face_ranges[fi];
        b.mesh.indices[first as usize..(first + count) as usize].iter().map(|&k| glam::DVec3::from(b.mesh.positions[k as usize].map(|x| x as f64))).fold((glam::DVec3::MAX, glam::DVec3::MIN), |(l, h), q| (l.min(q), h.max(q)))
    });
    set(cx, "partingObject", noshape_model::ParamValue::Query(vec![top.clone()]));
    let a = arrow(cx).expect("a flip arrow");
    assert!((a.0 - (lo + hi) * 0.5).length() < 1e-6, "{a:?} against {:?}", (lo + hi) * 0.5);
    set(cx, "draftOnSelf", noshape_model::ParamValue::Bool(true));
    set(cx, "selectionType", noshape_model::ParamValue::Enum("FACES".into()));
    set(cx, "faces", noshape_model::ParamValue::Query(vec![top]));
    let a = arrow(cx).expect("a flip arrow");
    assert!((a.0.z - hi.z).abs() < 1e-6, "{a:?}");
}

/// A Part Studio with rib variables in its Variable table (the user's 11-02 table): rib_diameter 1.2 mm,
/// rib_empty_space 0.4 mm, rib_count 3, depth = (#rib_diameter + #rib_empty_space) * #rib_count; the panel open.
fn rib_variables(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Vec<noshape_model::FeatureId>) {
    let (window, view) = part_studio(cx, name);
    let ids = cx
        .update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| {
                let units = v.doc.read(cx).session.doc.settings.units;
                let mut ids = Vec::new();
                v.edit_config("Add variable", cx, |ps| {
                    for (n, k, val) in [("rib_diameter", "LENGTH", "1.2 mm"), ("rib_empty_space", "LENGTH", "0.4 mm"), ("rib_count", "NUMBER", "3"), ("depth", "LENGTH", "(#rib_diameter + #rib_empty_space) * #rib_count")] {
                        ids.push(noshape_model::variable_table::create(ps, n, k, val, "", None, &units).unwrap());
                    }
                });
                v.config_dirty(cx);
                v.right_panel = Some(super::super::config_panel::RightPanel::Variables);
                cx.notify();
                ids
            })
        })
        .unwrap();
    wait_until(cx, window, |cx| view.read(cx).display.variables.len() == 4);
    draw(cx, window);
    (window, view, ids)
}

fn var_values(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<(String, String)> {
    cx.update(|cx| view.read(cx).studio(cx).map(noshape_model::variable_table::rows).unwrap_or_default().into_iter().map(|r| (r.name, r.value)).collect())
}

/// Live 11-02: a Value holding an expression shows its result while not edited ("4.8 mm" for depth), the
/// expression while edited (a click on the cell).
#[gpui::test]
fn a_variable_expression_shows_its_result_until_edited(cx: &mut TestAppContext) {
    let (window, view, _) = rib_variables(cx, "vt-result");
    let depth = cx.update(|cx| view.read(cx).display.variables.get("depth").copied()).expect("depth evaluated");
    let units = noshape_units::UnitPrefs::default();
    assert_eq!(super::super::config_panel::shown_value(depth, &units), "4.8 mm");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("pvar-result-3").expect("depth's result over its cell");
    assert!(vcx.debug_bounds("pvar-result-0").is_none(), "a plain value shows as typed");
    // Read as shown (live vt469-value-expression s17: "20 mm" once committed).
    let row = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["variables"]["tables"][0]["rows"][3].clone();
    assert_eq!(row["value"], serde_json::json!("4.8 mm"), "{row}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_click(b.center(), Modifiers::default());
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("pvar-result-3").is_some(), "selected: still the result (live vt469-value-expression s19)");
    double_click_at(cx, window, b.center());
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("pvar-result-3").is_none(), "editing: the expression");
}

fn double_click_at(cx: &mut TestAppContext, window: AnyWindowHandle, at: Point<gpui_kit::Pixels>) {
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for n in 1..=2 {
        vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n, first_mouse: false });
        vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n });
    }
    draw(cx, window);
}

/// Live vt469-value-commit-keys: a click selects a Variable table cell (the keyboard on a div: "other", no text);
/// typing edits it from the typed key; Esc changes nothing; Tab commits it and leaves it selected.
#[gpui::test]
fn a_variable_cell_selects_then_types_and_tab_commits(cx: &mut TestAppContext) {
    let (window, view, ids) = rib_variables(cx, "vt-cell-model");
    let focus = |cx: &mut TestAppContext| {
        let f = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
        (f["kind"].as_str().unwrap_or_default().to_string(), f["text"].as_str().map(str::to_string))
    };
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("pvar-cell:pvar-value-{}", ids[0]).leak()).expect("rib_diameter's value").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    assert_eq!(focus(cx), ("other".to_string(), None), "a click selects the cell");
    keys(cx, window, &["2"]);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input(" mm");
    draw(cx, window);
    assert_eq!(focus(cx), ("other".to_string(), Some("2 mm".to_string())), "typing edits from the typed key");
    // Its row reads as typed, before any commit (live s18: "35 mm" while the cell is edited).
    let row = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["variables"]["tables"][0]["rows"][0].clone();
    assert_eq!((row["name"].clone(), row["value"].clone()), (serde_json::json!("rib_diameter"), serde_json::json!("2 mm")), "the row as typed");
    assert_eq!(var_values(cx, &view)[0].1, "1.2 mm", "not committed yet");
    keys(cx, window, &["escape"]);
    assert_eq!(focus(cx), ("other".to_string(), Some("2 mm".to_string())), "Esc keeps the edit");
    assert!(cx.update(|cx| view.read(cx).right_panel.is_some()), "the table stays open");
    keys(cx, window, &["tab"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!((focus(cx), var_values(cx, &view)[0].1.clone()), (("other".to_string(), None), "2 mm".to_string()), "Tab commits, the cell selected");
    // Live vt469-rename-used s13: the selected cell's variable lit in the list; a header press unselects it (s13 of
    // vt469-open-close-sort: nothing lit, focus none).
    assert!(cx.update(|cx| view.read(cx).related_features(cx).contains(&ids[0])), "rib_diameter lit");
    let head = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("pvar-head-0").expect("the Name header").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(head, Modifiers::default());
    draw(cx, window);
    assert_eq!(focus(cx), ("none".to_string(), None), "a header press leaves the table");
    assert!(!cx.update(|cx| view.read(cx).related_features(cx).contains(&ids[0])), "nothing lit after the header press");
}

/// Live vt469-value-commit-keys s21-s28: after Esc kept an edit, the cell clicked again, Select all, a new value and Tab
/// commit it with the cell still selected: its variable and its users stay lit.
#[gpui::test]
fn a_cell_reselected_after_esc_commits_on_tab_and_stays_lit(cx: &mut TestAppContext) {
    let (window, view, ids) = rib_variables(cx, "vt-cell-again");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("pvar-cell:pvar-value-{}", ids[0]).leak()).expect("rib_diameter's value").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["2"]);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input(" mm");
    keys(cx, window, &["escape"]);
    draw(cx, window);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).related_features(cx).contains(&ids[0]));
    assert!(lit(cx), "lit while edited");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    assert!(lit(cx), "lit after the click on the edited cell");
    keys(cx, window, &["secondary-a"]);
    draw(cx, window);
    assert!(lit(cx), "lit after Select all");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("3 mm");
    draw(cx, window);
    // s27: "mm" is listed under the cell when Tab is pressed.
    assert!(cx.update(|cx| view.read(cx).ui.cell_completion.is_some()), "the unit completion open");
    keys(cx, window, &["tab"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(var_values(cx, &view)[0].1, "3 mm", "Tab commits");
    assert!(lit(cx), "lit after Tab");
}

/// Live vt469-value-commit-keys s35, vt469-rename-used s20: a selected cell's variable and its users stay lit until a
/// press in the graphics or a feature's edit leaves the table.
#[gpui::test]
fn a_graphics_press_or_an_edit_leaves_a_variable_cell(cx: &mut TestAppContext) {
    let (window, view, ids) = rib_variables(cx, "vt-cell-leave");
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).related_features(cx).contains(&ids[0]));
    let select = |cx: &mut TestAppContext| {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("pvar-cell:pvar-value-{}", ids[0]).leak()).expect("rib_diameter's value").center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
    };
    select(cx);
    assert!(lit(cx), "selected: rib_diameter lit");
    // The pointer off the table (its hovered row lights too), over the graphics.
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(px(300.), px(300.)), None, Modifiers::default());
    draw(cx, window);
    assert!(lit(cx), "still selected: rib_diameter lit");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    assert!(!lit(cx), "a press in the graphics: nothing lit");
    select(cx);
    assert!(lit(cx), "selected again");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(px(300.), px(300.)), None, Modifiers::default());
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ids[1], w, cx))).unwrap();
    draw(cx, window);
    assert!(!lit(cx), "another feature's edit: rib_diameter no longer lit");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Being edited (vt469-value-commit-keys s32-s35): the press commits the typed value and leaves the table too.
    select(cx);
    keys(cx, window, &["3"]);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input(" mm");
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(var_values(cx, &view)[0].1, "3 mm", "the press commits the edit");
    assert!(!lit(cx), "a press in the graphics while editing: nothing lit");
}

/// Live vt469-type-select s13: a Variable type cell's open list is Onshape's select, read as a dropdown with the
/// current type highlighted until the pointer moves over a row.
#[gpui::test]
fn a_variable_type_list_reads_as_a_select_with_its_type_highlighted(cx: &mut TestAppContext) {
    let (window, _view, _) = rib_variables(cx, "vt-type-list");
    cx.update_window(window, |_, w, cx| {
        let menu = crate::os_menu::OsMenu::build(w, cx, |m, _, _| {
            ["Length", "Angle", "Number"].iter().enumerate().fold(m.select_list(120.).onshape_select(), |m, (k, n)| m.item(crate::os_menu::OsMenuItem::new(n.to_string()).checked(k == 1)))
        });
        crate::os_menu::open_anchored(gpui_kit::point(px(300.), px(200.)), gpui_kit::Anchor::TopLeft, menu, w, cx);
    })
    .unwrap();
    draw(cx, window);
    let list = cx.update(|cx| crate::os_menu::ui_state(cx)).expect("the open list");
    assert_eq!((list["kind"].clone(), list["highlighted"].clone()), (serde_json::json!("dropdown"), serde_json::json!(1)), "{list}");
}

/// Live fv-1121 dark: an edited Value cell greys its column's header (#d7d7d7 light, #333333 dark) and shows its
/// value in a chip over the row above, as a Variable Studio's.
#[gpui::test]
fn an_edited_value_greys_its_header_and_shows_its_value_above(cx: &mut TestAppContext) {
    let (window, view, _) = rib_variables(cx, "vt-focus-head");
    let column = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).focused_var_column(w, cx)).unwrap();
    assert_eq!(column(cx), None);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("pvar-old-value").is_none(), "no chip at rest");
    let cell = vcx.debug_bounds("pvar-result-3").expect("depth's result over its cell");
    double_click_at(cx, window, cell.center());
    assert_eq!(column(cx), Some(2), "the Value column");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let chip = vcx.debug_bounds("pvar-old-value").expect("the value's chip");
    assert!(chip.bottom() <= cell.top() && chip.top() >= cell.top() - px(34.), "over the row above: {chip:?} {cell:?}");
    assert_eq!(crate::theme::p().table_header_focus, gpui_kit::rgb(0xd7d7d7));
}

/// The user's 11-02: `#ri` in a Value cell lists the variables above it that match, with their values; ↓ and Enter
/// insert one and commit the cell (live 11-02); Esc closes the list.
#[gpui::test]
fn a_value_cell_completes_a_variable(cx: &mut TestAppContext) {
    let (window, view, ids) = rib_variables(cx, "vt-complete");
    let key = format!("pvar-value-{}", ids[3]);
    let st = cx.update(|cx| view.read(cx).panel_inputs.get(&key).map(|e| e.0.clone())).expect("depth's value input");
    cx.update_window(window, |_, w, cx| {
        st.update(cx, |s, cx| {
            s.focus(w, cx);
            s.set_value("", w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["#", "r", "i"]);
    let entries = cx.update(|cx| view.read(cx).ui.cell_completion.as_ref().map(|c| c.entries.iter().map(|e| e.insertion().0).collect::<Vec<_>>()));
    let entries = entries.expect("the list");
    assert_eq!(entries.len(), 3, "the three rib variables: {entries:?}");
    assert!(entries.iter().all(|e| e.starts_with("#rib_")), "{entries:?}");
    let k = entries.iter().position(|e| e == "#rib_diameter").expect("rib_diameter listed");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).ui.cell_completion.is_none()), "Esc closes it");
    keys(cx, window, &["backspace", "i"]);
    for _ in 0..k {
        keys(cx, window, &["down"]);
    }
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).ui.cell_completion.is_none()));
    assert_eq!(var_values(cx, &view)[3], ("depth".to_string(), "#rib_diameter".to_string()), "inserted and committed");
}

/// Live 11-02: a header's right edge drags its column's width (all tables'), at least 40 px.
#[gpui::test]
fn variable_table_columns_resize(cx: &mut TestAppContext) {
    let (window, _view, _) = rib_variables(cx, "vt-resize");
    let before = crate::ui::var_col_widths();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let h = vcx.debug_bounds("pvar-col-2").expect("the Value header's handle");
    let drag = |vcx: &mut gpui_kit::VisualTestContext, from: Point<gpui_kit::Pixels>, dx: f32| {
        vcx.simulate_mouse_down(from, gpui_kit::MouseButton::Left, Modifiers::default());
        for k in 1..=4 {
            vcx.simulate_mouse_move(gpui_kit::point(from.x + px(dx * k as f32 / 4.), from.y), gpui_kit::MouseButton::Left, Modifiers::default());
        }
        vcx.simulate_mouse_up(gpui_kit::point(from.x + px(dx), from.y), gpui_kit::MouseButton::Left, Modifiers::default());
    };
    drag(&mut vcx, h.center(), 60.);
    draw(cx, window);
    let after = crate::ui::var_col_widths();
    assert!((after[2] - before[2] - 60.).abs() <= 3., "{before:?} -> {after:?}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let h = vcx.debug_bounds("pvar-col-0").expect("the Name header's handle");
    drag(&mut vcx, h.center(), -300.);
    draw(cx, window);
    assert_eq!(crate::ui::var_col_widths()[0], crate::ui::VAR_COL_MIN, "no narrower than 40 px");
}

/// Live 11-02: a row dragged by its Name cell moves its Variable feature (depth dropped over rib_diameter's
/// upper half goes first, and fails: its variables come after it).
#[gpui::test]
fn a_variable_row_drags_to_reorder(cx: &mut TestAppContext) {
    let (window, view, ids) = rib_variables(cx, "vt-drag");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let from = vcx.debug_bounds("pvar-name-drag-3").expect("depth's name").center();
    let to = vcx.debug_bounds("pvar-name-drag-0").expect("rib_diameter's name");
    let to = gpui_kit::point(to.center().x, to.top() + px(5.));
    vcx.simulate_mouse_down(from, gpui_kit::MouseButton::Left, Modifiers::default());
    for k in 1..=6 {
        let t = k as f32 / 6.;
        vcx.simulate_mouse_move(gpui_kit::point(from.x, from.y + (to.y - from.y) * t), gpui_kit::MouseButton::Left, Modifiers::default());
    }
    vcx.simulate_mouse_up(to, gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let names: Vec<String> = var_values(cx, &view).into_iter().map(|v| v.0).collect();
    assert_eq!(names, ["depth", "rib_diameter", "rib_empty_space", "rib_count"]);
    // The press that started the drag left no name focused with its text selected.
    let key = format!("pvar-name-{}", ids[3]);
    let focused = cx.update_window(window, |_, w, cx| view.read(cx).panel_inputs.get(&key).is_some_and(|e| e.0.read(cx).focus_handle(cx).is_focused(w))).unwrap();
    assert!(!focused, "the dragged row's name isn't left focused");
    wait_until(cx, window, |cx| view.read(cx).display.feature_state(ids[3]).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Error));
}

/// Frame trim (Face)'s keep-side flip (audit-part-studio M11; frameTrim.fs addKeepSideManipulator): with the Top
/// plane as the tool and the block (standing on it) to trim, at the plane's point nearest the part (z 0) along +Z,
/// along −Z with Opposite side.
#[gpui::test]
fn frame_trim_flip_as_std(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "frame-trim-flip");
    let part = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone()))).expect("the part");
    let arrow = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).param_arrow(cx).map(|a| (a.base, a.dir, a.flip)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("frameTrim", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let set = |cx: &mut TestAppContext, k: &str, v: noshape_model::ParamValue| cx.update(|cx| d.update(cx, |d, cx| d.set_value(k, v, cx)));
    set(cx, "trimType", noshape_model::ParamValue::Enum("FACE".into()));
    set(cx, "targets", noshape_model::ParamValue::Query(vec![part]));
    set(cx, "tool", noshape_model::ParamValue::Query(vec![P[0].clone()]));
    let a = arrow(cx).expect("a flip arrow");
    assert!(a.0.z.abs() < 1e-9 && a.1.z > 0.999 && a.2 == Some("flipTrim"), "{a:?}");
    set(cx, "flipTrim", noshape_model::ParamValue::Bool(true));
    assert!(arrow(cx).is_some_and(|a| a.1.z < -0.999), "flipped");
}

/// Live tc114-extend-100 s25: a curve feature's end vertex reads "Vertex of Composite curve 1", as a chip and in the
/// selection.
#[gpui::test]
fn a_curve_features_vertex_reads_its_feature(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "curve-vertex-name", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    draw(cx, window);
    let line = cx.update(|cx| {
        let sk = view.read(cx).display.sketches.first().expect("the sketch").clone();
        Reference::SketchEntity { sketch: sk.feature, entity: sk.curves.first().expect("the line").entity }
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_feature("compositeCurve", w, cx);
            let d = v.edit.as_ref().expect("the dialog").dialog.clone();
            d.update(cx, |d, cx| d.set_value("edges", noshape_model::ParamValue::Query(vec![line.clone()]), cx));
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).can_submit()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Wire && !b.vertex_refs.is_empty()));
    let names = cx.update(|cx| {
        let v = view.read(cx);
        let label = v.labeler(cx);
        v.display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.vertex_refs.iter().map(|r| label(r))).collect::<Vec<_>>()
    });
    assert_eq!(names, ["Vertex of Composite curve 1", "Vertex of Composite curve 1"]);
    // Live tc66-preselect s15: its edge preselected, Trim curve's Curves to adjust takes the curve.
    let (edge, wire) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Wire).expect("the curve").clone();
        (b.edge_refs.first().expect("its edge").clone(), Reference::Body(b.id.clone()))
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![edge];
            v.start_feature("trimCurve", w, cx);
        })
    })
    .unwrap();
    let wires = cx.update(|cx| view.read(cx).edit.as_ref().expect("Trim curve").dialog.read(cx).feature.params.query("wires").to_vec());
    assert_eq!(wires, [wire]);
}

/// Live 1714 (dom/psui-audit-rmb-graphics-curve.txt): a curve's graphics menu: Edit Composite curve 1… · Edit
/// Sketch 1… · Show dimensions · Show dependencies… | Hide Curve 1 · Isolate… · Make transparent… | Create Drawing
/// of Curve 1… | Select ▸ · Select other… | Zoom to fit | Delete Composite curve 1 (no Fillet / Chamfer, analysis,
/// Copy, Export, Zoom to selection, appearance or material).
#[gpui::test]
fn a_curves_graphics_menu_as_live(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "curve-menu", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    draw(cx, window);
    let line = cx.update(|cx| {
        let sk = view.read(cx).display.sketches.first().expect("the sketch").clone();
        Reference::SketchEntity { sketch: sk.feature, entity: sk.curves.first().expect("the line").entity }
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.start_feature("compositeCurve", w, cx);
            let d = v.edit.as_ref().expect("the dialog").dialog.clone();
            d.update(cx, |d, cx| d.set_value("edges", noshape_model::ParamValue::Query(vec![line.clone()]), cx));
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).can_submit()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Wire));
    let edge = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Wire).and_then(|b| b.edge_refs.first().cloned())).expect("the curve's edge");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| v.open_context_menu(Some(noshape_scene::builder::PickTarget { reference: edge.clone(), kind: noshape_scene::builder::PickKind::Edge, anchor: None }), gpui_kit::point(px(600.), px(400.)), w, cx))
    })
    .unwrap();
    draw(cx, window);
    let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
    let want = [
        "Edit Composite curve 1…", "Edit Sketch 1…", "Show dimensions", "Show dependencies of Composite curve 1…", "———",
        "Hide Curve 1", "Isolate…", "Make transparent…", "———", "Create Drawing of Curve 1…", "———",
        "Select", "Select other…", "———", "Zoom to fit", "———", "Delete Composite curve 1",
    ];
    assert_eq!(labels, want);
}

/// Live (ui-parity fillet-asymmetric-toggle): an edge clicked at its midpoint (an implicit point on it) lights up the
/// feature that made the edge, as the edge itself does.
#[gpui::test]
fn an_edge_midpoint_lights_up_its_feature(cx: &mut TestAppContext) {
    let (_window, view, _top, _) = block_part(cx, "edge-mid-related");
    let (edge, maker) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let e = b.edge_refs.first().expect("an edge").clone();
        let Reference::Edge(n) = &e else { panic!("an edge: {e:?}") };
        (e.clone(), noshape_ops::studio::edge_creator(n, v.studio(cx).expect("the studio")).expect("its feature"))
    });
    view.update(cx, |v, _| v.selection = vec![Reference::Implicit { on: Box::new(edge), inference: noshape_model::reference::Inference::Midpoint }]);
    assert!(cx.update(|cx| view.read(cx).related_features(cx).contains(&maker)));
}

/// A part edge's midpoint hovered (live hover-matrix-1121 mid-paths, user 11-21 shots hover-point*): only the point
/// lights (never the edge), as the hovered point marker (an 11 px disc, a darker ring, a light centre; solid orange
/// #ffb32e on a selected edge), on the edge or off it on the face beside it.
#[gpui::test]
fn a_hovered_edge_midpoint_lights_only_the_point(cx: &mut TestAppContext) {
    let (_window, view, top, _) = block_part(cx, "edge-mid-rest");
    let (edge, on_edge, on_face) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let e = b.edge_refs.iter().find(|e| v.edge_midpoint(e).is_some()).expect("an edge with ends").clone();
        let picks = &v.built.as_ref().expect("built").picks;
        let target = |r: &Reference| picks.ids_for(r).first().and_then(|id| picks.get(*id).cloned()).expect("its pick");
        (e.clone(), target(&e), target(&top))
    });
    let look = |cx: &mut TestAppContext, pick: &crate::scene_builder::PickTarget, selected: bool| {
        view.update(cx, |v, cx| {
            v.selection = if selected { vec![edge.clone()] } else { Vec::new() };
            v.ui.hover_pick = Some(pick.clone());
            v.hover = Some(Reference::Implicit { on: Box::new(edge.clone()), inference: noshape_model::reference::Inference::Midpoint });
            let lit = v.highlighted_hover(cx);
            let marker: Vec<(u32, f32, bool)> = v.midpoint_sprites(cx).iter().map(|p| (u32::from_be_bytes([0, p.color[0], p.color[1], p.color[2]]), p.size, p.style & noshape_render::PointSprite::RING != 0)).collect();
            (lit, marker)
        })
    };
    let [disc, ring, centre] = crate::theme::viewport::POINT_HOVER;
    for (pick, at) in [(&on_edge, "on the edge"), (&on_face, "on the face beside it")] {
        let (lit, marker) = look(cx, pick, false);
        assert!(!lit.contains(&edge), "{at}: the edge stays dark ({lit:?})");
        assert_eq!(marker, vec![(disc, 11.0, false), (ring, 8.0, true), (centre, 5.0, false)], "{at}: the hovered point marker");
    }
    let (lit, marker) = look(cx, &on_edge, true);
    assert!(!lit.contains(&edge), "on a selected edge: not lit by the hover ({lit:?})");
    assert_eq!(marker.last(), Some(&(0xffb32e, 5.0, false)), "on a selected edge: a solid orange centre ({marker:?})");
}

/// A new Extrude on a part's face previews as Add from the first preview: it waits for std's editing logic (which
/// turns New into Add) instead of showing the New result, a separate part, until then (ui-parity extrude-remove-tab).
#[gpui::test]
fn a_new_extrude_on_a_face_never_previews_as_new(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "no-new-flash");
    view.update(cx, |v, _| v.selection = vec![top.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    let mut most = 0;
    let t = std::time::Instant::now();
    while waiting(t) {
        most = most.max(cx.update(|cx| view.read(cx).display.bodies.len()));
        if cx.update(|cx| dialog.read(cx).feature.params.enum_("operationType") == "ADD" && !view.read(cx).ui_busy()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
    }
    assert_eq!(cx.update(|cx| (dialog.read(cx).feature.params.enum_("operationType").to_string(), view.read(cx).display.bodies.len())), ("ADD".to_string(), 1));
    assert_eq!(most, 1, "no New preview with a second part on the way");
}

/// A selected face's boundary: its four edges outlined (found from its pick id, scene builder `face_at`), no other
/// edge of the part.
#[gpui::test]
fn a_selected_faces_edges_are_outlined(cx: &mut TestAppContext) {
    let (_window, view, top, _) = block_part(cx, "face-outline");
    let (outlined, expected) = cx.update(|cx| {
        let v = view.read(cx);
        let built = v.built.as_ref().expect("a scene");
        let scene = crate::scene_builder::with_highlights(built, &v.display, std::slice::from_ref(&top), None, &[], Vec::new(), Default::default(), v.gpu.uploader());
        let edges: Vec<u32> = (1..scene.states.len() as u32).filter(|&id| built.picks.get(id).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Edge)).collect();
        let outlined: Vec<u32> = edges.iter().copied().filter(|&id| scene.states[id as usize] & noshape_render::scene::state::OUTLINE != 0).collect();
        let expected: Vec<u32> = crate::scene_builder::face_edges(&v.display, &top).iter().flat_map(|e| built.picks.ids_for(e).to_vec()).collect();
        (outlined, expected)
    });
    let mut expected = expected;
    expected.sort_unstable();
    assert_eq!(outlined.len(), 4, "the top face's four edges: {outlined:?}");
    assert_eq!(outlined, expected);
}

/// A plane picked in an open dialog's field takes a light amber (live feel/mirror 33: 20 % of the selection colour
/// over its own fill), a plane selected without a dialog the solid amber (live selection/01).
#[gpui::test]
fn a_plane_picked_in_a_dialog_is_lighter_than_a_selected_plane(cx: &mut TestAppContext) {
    let (_window, view, _, _) = block_part(cx, "plane-picked-fill");
    let fills = cx.update(|cx| {
        let v = view.read(cx);
        let built = v.built.as_ref().expect("a scene");
        let right = v.display.planes.iter().find(|p| p.name == "Right").expect("the Right plane").reference.clone();
        [false, true].map(|dialog| {
            let scene = crate::scene_builder::with_highlights(built, &v.display, std::slice::from_ref(&right), None, &[], Vec::new(), crate::scene_builder::Highlighting { dialog, ..Default::default() }, v.gpu.uploader());
            scene.instances.iter().map(|i| i.color[3]).filter(|a| [crate::theme::viewport::PLANE_SELECTED_ALPHA, crate::theme::viewport::PLANE_PICKED_ALPHA].contains(a)).collect::<Vec<f32>>()
        })
    });
    assert_eq!(fills, [vec![crate::theme::viewport::PLANE_SELECTED_ALPHA], vec![crate::theme::viewport::PLANE_PICKED_ALPHA]]);
}

/// Live 1993 (b): Edit healthy moment on a broken chip (the Fillet moved above its Extrude) opens the Repair panel at
/// the last moment the pick held, the one before the move.
#[gpui::test]
fn edit_healthy_moment_opens_the_moment_before_the_break(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "healthy-moment", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let tab = cx.update(|cx| view.read(cx).tab);
    let (fillet, edge) = cx.update(|cx| {
        let f = view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Fillet 1").unwrap().clone();
        (f.id, f.params.query("entities")[0].clone())
    });
    view.update(cx, |v, cx| {
        v.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Move Fillet 1", cx, |ps| {
                let f = ps.features.remove(2);
                ps.features.insert(1, f);
                Some(())
            })
        });
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    view.update(cx, |v, cx| v.edit_healthy_moment(fillet, edge, cx));
    wait_until(cx, window, |cx| crate::repair_mode::is_open(&view.read(cx).doc, cx));
    assert!(cx.update(|cx| crate::repair_mode::is_open(&view.read(cx).doc, cx)), "the Repair panel at the moment before the move");
}

/// Live 1993 (c): the Extrude a Fillet's edge came from deleted, its chip reads "Missing Edge", in the error state.
#[gpui::test]
fn a_chip_whose_creator_is_deleted_reads_missing_edge(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "deleted-creator-chip", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let tab = cx.update(|cx| view.read(cx).tab);
    view.update(cx, |v, cx| {
        v.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Delete Extrude 1", cx, |ps| {
                ps.features.retain(|f| f.name != "Extrude 1");
                Some(())
            })
        });
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let fillet = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Fillet 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(fillet, w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Fillet dialog").dialog.clone());
    let field = cx.update_window(window, |_, w, cx| {
        let state = dialog.read(cx).ui_state(w, cx);
        state["fields"].as_array().unwrap().iter().find(|f| f["kind"] == "query").cloned().unwrap()
    }).unwrap();
    assert_eq!((field["items"].clone(), field["state"].clone()), (serde_json::json!(["Missing Edge"]), serde_json::json!("error")));
}

/// Live 1990 (5.15): a Fillet moved above the Extrude whose edge it takes: its chip is that edge made by a later
/// feature (grey italic, not missing).
#[gpui::test]
fn a_chip_made_by_a_later_feature(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "later-chip", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let fillet = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Fillet 1").unwrap().id);
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(fillet, w, cx))).unwrap();
        let d = view.update(cx, |v, _| v.edit.as_ref().expect("the Fillet dialog").dialog.clone());
        cx.update(|cx| {
            let d = d.read(cx);
            let edge = d.feature.params.query("entities")[0].clone();
            ((d.later)(&edge), d.ref_missing(&edge))
        })
    };
    assert_eq!(open(cx), (false, false), "in place, its edge is an earlier feature's");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    let tab = cx.update(|cx| view.read(cx).tab);
    view.update(cx, |v, cx| {
        v.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Move Fillet 1", cx, |ps| {
                let f = ps.features.remove(2);
                ps.features.insert(1, f);
                Some(())
            })
        });
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(open(cx), (true, false), "above the Extrude: made by a later feature, not missing");
}

/// Live (ui-parity measure-fillet-face): an edge between an Extrude face and a Fillet face is Fillet 1's (the edge
/// exists since the later of its faces): selected, it lights up Fillet 1, not Extrude 1.
#[gpui::test]
fn a_fillets_tangent_edge_lights_up_the_fillet(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "fillet-tangent-edge", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (edge, extrude, fillet) = cx.update(|cx| {
        let v = view.read(cx);
        let id = |name: &str| v.studio(cx).unwrap().features.iter().find(|f| f.name == name).unwrap().id;
        let (extrude, fillet) = (id("Extrude 1"), id("Fillet 1"));
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let edge = b
            .edge_refs
            .iter()
            .find(|e| match e {
                Reference::Edge(noshape_model::reference::TopoName::Edge { faces, .. }) => {
                    let made: Vec<_> = faces.iter().filter_map(|f| f.creator()).collect();
                    made.contains(&extrude) && made.contains(&fillet)
                }
                _ => false,
            })
            .expect("a tangent edge of the fillet")
            .clone();
        (edge, extrude, fillet)
    });
    view.update(cx, |v, _| v.selection = vec![edge]);
    let related = cx.update(|cx| view.read(cx).related_features(cx));
    assert!(related.contains(&fillet) && !related.contains(&extrude), "{related:?}");
}

/// Live (ui-parity draft-on-side-face): a face picked in the graphics fills Draft's Neutral plane and the next field,
/// Entities to draft, becomes active with the keyboard (the press in the graphics had taken it from the dialog).
#[gpui::test]
fn a_pick_that_moves_on_gives_the_next_field_the_keyboard(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "pick-advance-focus");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("draft", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Draft dialog").dialog.clone());
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"].clone()).unwrap();
    assert_eq!(focus(cx)["label"], "Neutral plane");
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.keyboard_left = true;
        d.add_pick(top, cx);
    }));
    draw(cx, window);
    assert_eq!((focus(cx)["kind"].clone(), focus(cx)["label"].clone()), ("field".into(), "Entities to draft".into()));
}

/// Live 1954: the menu of an edge's midpoint point (the pointer rested on it) is a corner's without Delete part,
/// material and appearance; the edge itself still has Fillet… and Chamfer….
#[gpui::test]
fn an_edge_midpoint_has_the_points_menu(cx: &mut TestAppContext) {
    let (window, view, _top, _) = block_part(cx, "midpoint-menu");
    let edge = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).and_then(|b| b.edge_refs.first().cloned())).expect("an edge");
    let menu = |cx: &mut TestAppContext, r: Reference, kind| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(Some(noshape_scene::builder::PickTarget { reference: r, kind, anchor: None }), gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default())
    };
    let of_edge = menu(cx, edge.clone(), noshape_scene::builder::PickKind::Edge);
    assert!(of_edge.iter().any(|l| l == "Fillet…") && of_edge.iter().any(|l| l == "Delete Part 1…"), "{of_edge:?}");
    let point = Reference::Implicit { on: Box::new(edge), inference: noshape_model::reference::Inference::Midpoint };
    let of_point = menu(cx, point, noshape_scene::builder::PickKind::Vertex);
    for gone in ["Fillet…", "Chamfer…", "Zoom to selection", "Delete Part 1…", "Assign material for Part 1…", "Edit appearance for Part 1…"] {
        assert!(!of_point.iter().any(|l| l == gone), "{gone} in {of_point:?}");
    }
    assert!(of_point.iter().any(|l| l == "Delete Extrude 1") && of_point.iter().any(|l| l == "Edit Extrude 1…"), "{of_point:?}");
}

/// Live multi-part-menu-1122 (qa FEEL-PS-MULTI-PART-MENU): the tops of two parts selected, the menu on either top is the
/// two parts' (live's 26 rows less the cloud's Add comment and its separator), none greyed; on Part 1's unselected front
/// face only the face count grows.
#[gpui::test]
fn two_parts_faces_give_the_two_parts_menu(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [80, 20]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "two-parts-menu", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2);
    // A part's face whose every vertex has `axis` at `value`.
    let face = |cx: &mut TestAppContext, part: usize, axis: usize, value: f32| {
        cx.update(|cx| {
            let v = view.read(cx);
            let b = v.display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).nth(part).expect("the part");
            b.face_refs
                .iter()
                .enumerate()
                .find(|(fi, _)| b.mesh.face_ranges.get(*fi).is_some_and(|&(first, count)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][axis] - value).abs() < 1e-6)))
                .map(|(_, r)| r.clone())
                .expect("the face")
        })
    };
    let (top1, top2, front1) = (face(cx, 0, 2, 0.02), face(cx, 1, 2, 0.01), face(cx, 0, 1, 0.0));
    view.update(cx, |v, cx| {
        v.selection = vec![top1.clone(), top2.clone()];
        v.refresh_scene(false, cx);
    });
    let menu = |cx: &mut TestAppContext, r: Reference| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(Some(noshape_scene::builder::PickTarget { reference: r, kind: noshape_scene::builder::PickKind::Face, anchor: None }), gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        view.update(cx, |v, cx| v.close_context_menu(cx));
        labels
    };
    let live = |faces: usize| {
        let s = "Hide 2 parts|Isolate…|Make transparent…|Section view…|Check interference…|———|Copy 2 items|———|Export…|———|Clear selection|Select|Select other…|———|Zoom to fit|Zoom to selection|View normal to|———|Delete 2 parts…|Delete 2 features|———|Assign material for 2 parts…|Edit appearance for 2 parts…";
        let mut rows: Vec<String> = s.split('|').map(String::from).collect();
        rows.push(format!("Add appearance to {faces} faces…"));
        rows
    };
    assert_eq!(menu(cx, top1.clone()), live(2), "on Part 1's selected top");
    assert_eq!(menu(cx, top2.clone()), live(2), "on Part 2's selected top");
    assert_eq!(menu(cx, front1), live(3), "on Part 1's unselected front");
    assert_eq!(cx.update(|cx| view.read(cx).selection.len()), 2, "the selection stays at the two tops");
    // Part 1's row and Part 2's top (live appearance-1123 q3-part-plus-face-menu): the two parts' menu too.
    let part1 = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.face_refs.contains(&top1)).map(|b| b.id.clone()).expect("Part 1"));
    view.update(cx, |v, cx| {
        v.selection = vec![Reference::Body(part1), top2.clone()];
        v.refresh_scene(false, cx);
    });
    let rows = menu(cx, top2);
    let wanted = ["Hide 2 parts", "Copy 2 items", "Delete 2 parts…", "Edit appearance for 2 parts…"];
    assert!(wanted.iter().all(|w| rows.iter().any(|r| r == w)), "a part row and a face: {rows:?}");
}

/// Live appearance-1123 (qa FEEL-APPEAR-PANEL-FA-ROWS): each face appearance sits under its part in the Appearances
/// panel, a feature's named "Face appearance N" too, with its "N selections" count.
#[gpui::test]
fn face_appearances_sit_under_their_parts(cx: &mut TestAppContext) {
    use noshape_model::partstudio::{AppearanceTarget, FaceAppearance};
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [80, 20]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "fa-rows", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2);
    let (face1, extrude2) = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.studio(cx).unwrap();
        let e1 = s.features.iter().find(|f| f.name == "Extrude 1").unwrap().id;
        let face = v.display.bodies.iter().flat_map(|b| b.face_refs.iter()).find(|r| r.depends_on() == Some(e1)).cloned().unwrap();
        (face, s.features.iter().find(|f| f.name == "Extrude 2").unwrap().id)
    });
    view.update(cx, |v, cx| {
        let tab = v.tab;
        v.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Add appearances", cx, |ps| {
                // Part 2's first, so the panel's order isn't the list's.
                ps.appearances.push(FaceAppearance::new(AppearanceTarget::Feature(extrude2), [0.0, 1.0, 0.0, 1.0]));
                ps.appearances.push(FaceAppearance::new(AppearanceTarget::Faces(vec![face1]), [0.0, 0.0, 1.0, 1.0]));
            })
        });
        v.right_panel = Some(super::super::config_panel::RightPanel::Appearance);
        cx.notify();
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let top = |cx: &mut TestAppContext, label: &str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("ap-row:{label}").into_boxed_str())).map(|b| f32::from(b.top()));
    let order: Vec<Option<f32>> = ["Part 1", "Face appearance 2", "Part 2", "Face appearance 1"].iter().map(|l| top(cx, l)).collect();
    assert!(order.iter().all(Option::is_some) && order.windows(2).all(|w| w[0] < w[1]), "Part 1, its face appearance, Part 2, Extrude 2's: {order:?}");
}

/// Live sketch-used-* (qa EXTRUDE-PRESELECTED-SKETCH-FILLS-HOLE): a plate's sketch with a Ø12 hole selected as its row
/// preselects one region, the plate: the disc in its hole is left out (Onshape's filterInnerLoops), so Extrude cuts
/// the hole.
#[gpui::test]
fn a_sketch_row_preselects_its_regions_but_not_those_in_holes(cx: &mut TestAppContext) {
    use noshape_model::params::QueryFilter;
    // The Ø12 disc in the plate's hole; then joined to the plate's edge by a line from its centre (live asm-isaac-ball
    // a04711's Extrude 1: no hole, yet an inner loop).
    let line = serde_json::json!({ "line": [[20, 20], [40, 20]] });
    for (name, extra) in [("row-inner-loops", None), ("row-inner-joined", Some(line))] {
        let mut shapes = vec![serde_json::json!({ "corner_rectangle": [[0, 0], [40, 40]] }), serde_json::json!({ "circle": [[20, 20], [26, 20]] })];
        shapes.extend(extra);
        let start = serde_json::json!({ "units": "mm", "features": [{ "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": shapes }] });
        let (window, view) = part_studio_from(cx, name, Some(start));
        wait_until(cx, window, |cx| view.read(cx).display.sketches.first().is_some_and(|s| s.regions.len() == 2));
        let (inner, picked) = cx.update(|cx| {
            view.update(cx, |v, _| {
                v.selected_features = vec![v.display.sketches[0].feature];
                let sk = &v.display.sketches[0];
                let inner: Vec<f64> = sk.regions.iter().filter(|r| r.inner).map(|r| (r.area * 1e6).round()).collect();
                (inner, v.feature_preselection(&[QueryFilter::SKETCH_REGION]).len())
            })
        });
        assert_eq!((inner, picked), (vec![113.0], 1), "{name}: the Ø12 disc is inner; the row preselects the plate alone");
    }
}

/// Live depth batch 9 (ui-parity README "part_data", "The Appearance editor", the Appearances panel): a ui-parity state
/// reads each part's data from the document, the Appearances panel's rows and the colour editor's fields.
#[gpui::test]
fn the_state_reads_part_data_the_appearances_panel_and_the_colour_editor(cx: &mut TestAppContext) {
    use super::super::appearance::EditTarget;
    use noshape_model::partstudio::{AppearanceTarget, FaceAppearance};
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "part-data", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).display.bodies.is_empty());
    let (body, face) = cx.update(|cx| {
        let b = &view.read(cx).display.bodies[0];
        (b.id.clone(), b.face_refs[0].clone())
    });
    view.update(cx, |v, cx| {
        let (tab, b) = (v.tab, body.clone());
        v.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Part data", cx, |ps| {
                let p = ps.part_properties.entry(b).or_default();
                (p.part_number, p.material) = (Some("P-100".into()), Some("ABS".into()));
                p.appearance = Some(noshape_model::partstudio::Appearance { color: [1.0, 0.0, 0.0, 0.5] });
                ps.appearances.push(FaceAppearance::new(AppearanceTarget::Faces(vec![face]), [0.0, 0.0, 1.0, 1.0]));
            })
        });
        v.right_panel = Some(super::super::config_panel::RightPanel::Appearance);
        cx.notify();
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let s = state(cx);
    let part = serde_json::json!({ "name": "Part 1", "part_number": "P-100", "description": null, "material": "ABS", "appearance": { "hex": "FF0000", "opacity": 127, "default": false }, "hidden": false });
    assert_eq!(s["part_data"], serde_json::json!([part]));
    assert_eq!(s["panels"][0]["rows"], serde_json::json!(["Part 1", "Face appearance 1", "1 selection"]));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(EditTarget::Parts(vec![body.clone()]), w, cx))).unwrap();
    draw(cx, window);
    let d = state(cx)["dialog"].clone();
    let fields: Vec<String> = d["fields"].as_array().unwrap().iter().map(|f| format!("{} {}", f["label"].as_str().unwrap(), f.get("text").or(f.get("value")).and_then(|t| t.as_str()).unwrap_or("?"))).collect();
    assert_eq!((d["kind"].as_str(), d["title"].as_str(), d["ok"].is_null()), (Some("appearance"), Some("Appearance"), true));
    assert_eq!(fields, ["A 0.50", "# FF0000", "R 255", "G 0", "B 0", "Tessellation quality Auto"]);
    assert_eq!(d["tabs"], serde_json::json!([{ "label": "Palette", "selected": true }, { "label": "Mixer", "selected": false }]));
}

/// Live core/appear-subtract-1124: a Subtract uses up the tool body whose Extrude has a feature appearance; the panel
/// lists only Part 1, no row for the appearance (its faces are gone; the cut faces are the Boolean's).
#[gpui::test]
fn a_used_up_tools_feature_appearance_has_no_row(cx: &mut TestAppContext) {
    use noshape_model::partstudio::{AppearanceTarget, FaceAppearance};
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[30, 10], [60, 30]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "booleanBodies", "name": "Boolean 1", "params": { "operationType": "SUBTRACTION", "targets": ["part 0"], "tools": ["part 1"] } }
    ] });
    let (window, view) = part_studio_from(cx, "fa-used-up", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 1);
    let extrude2 = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").unwrap().id);
    view.update(cx, |v, cx| {
        let tab = v.tab;
        v.doc.update(cx, |doc, cx| {
            doc.edit_studio(tab, "Add appearance", cx, |ps| ps.appearances.push(FaceAppearance::new(AppearanceTarget::Feature(extrude2), [0.37, 0.65, 0.24, 1.0])))
        });
        v.right_panel = Some(super::super::config_panel::RightPanel::Appearance);
        cx.notify();
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let row = |cx: &mut TestAppContext, label: &str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("ap-row:{label}").into_boxed_str())).is_some();
    assert_eq!((row(cx, "Part 1"), row(cx, "Face appearance 1")), (true, false));
}

/// Live dx/face-appearance-1125: an imported STEP's face colour is a row of its own under its part, "Face of Import 1",
/// 1 selection and its swatch; a click selects the face, a double click opens no editor, and its menu is only "Disable
/// imported appearances", which takes the colour and the row away.
#[gpui::test]
fn an_imported_face_colour_has_its_row_and_only_disable_in_its_menu(cx: &mut TestAppContext) {
    let (window, view) = part_studio_with(cx, "import-face-row", |path| {
        let mut ctx = noshape_ops::Ctx::new();
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../kernel/tests/data/step/face-colour.step");
        for (tool, args) in [("document_create", serde_json::json!({ "path": path })), ("import_files", serde_json::json!({ "files": [file] }))] {
            noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap();
        }
        drop(ctx);
        let mut s = crate::session::Session::open(path).unwrap();
        s.doc.tabs.retain(|t| t.name != "Part Studio 1");
        s
    });
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| !b.face_colors.is_empty()));
    view.update(cx, |v, cx| {
        v.right_panel = Some(super::super::config_panel::RightPanel::Appearance);
        cx.notify();
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let bounds = |cx: &mut TestAppContext, sel: &str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(sel.to_string().into_boxed_str()));
    let row = bounds(cx, "ap-row:Face of Import 1").expect("the imported face's row");
    let red = cx.update(|cx| view.read(cx).display.bodies.iter().flat_map(|b| b.face_refs.iter().zip(&b.face_colors)).filter(|(_, c)| c.is_some()).map(|(r, _)| r.clone()).collect::<Vec<_>>());
    assert_eq!(red.len(), 1);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row.center(), Modifiers::default());
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), red, "a click selects the face");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: row.center(), modifiers: Modifiers::default(), click_count: 2, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: row.center(), modifiers: Modifiers::default(), click_count: 2 });
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).appearance_dialog_state(cx)).is_none(), "a double click opens no editor");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Right, position: row.center(), modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Right, position: row.center(), modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    assert_eq!(cx.update(|cx| crate::os_menu::open_labels(cx)), vec!["Disable imported appearances".to_string()]);
    let item = bounds(cx, "menu:Disable imported appearances").expect("the menu item");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(item.center(), Modifiers::default());
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().all(|b| b.face_colors.is_empty()));
    draw(cx, window);
    assert!(bounds(cx, "ap-row:Face of Import 1").is_none(), "the row goes with the colour");
}

/// Live2 nav-feel-1119: "Where used for Part 1…" carries its icon (a part with a ?) in the face, edge and vertex menus.
#[gpui::test]
fn where_used_has_its_icon(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "where-used-icon");
    let (edge, vertex) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).cloned().expect("the part");
        (b.edge_refs[0].clone(), b.vertex_refs[0].clone())
    });
    let mut icons = Vec::new();
    for (r, kind) in [(top, noshape_scene::builder::PickKind::Face), (edge, noshape_scene::builder::PickKind::Edge), (vertex, noshape_scene::builder::PickKind::Vertex)] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(Some(noshape_scene::builder::PickTarget { reference: r, kind, anchor: None }), gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        icons.push(cx.update(|cx| view.read(cx).context_menu.as_ref().and_then(|(_, m, _)| m.read(cx).named_icon("Where used for Part 1…")).map(|n| n.to_string())));
        view.update(cx, |v, cx| v.close_context_menu(cx));
    }
    assert_eq!(icons, vec![Some("menu-where-used".to_string()); 3], "face, edge, vertex");
}

/// Live2 nav-feel-1119 L3-line: a shown sketch's line right-clicked a quarter along has Copy sketch entities, Curve/surface
/// analysis…, Zoom to selection and Align view; on its midpoint (within 4 px) none of those; both have Select ▸ with
/// Select other… (live msr391-sketch-line-fresh s17) and Create Drawing, and no hide rows, the sketch being the only one.
#[gpui::test]
fn a_sketch_lines_menu_and_its_midpoints(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "line-midpoint-menu", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.finish_sketch(w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let (sketch, entity, a, b) = cx.update(|cx| {
        let s = view.read(cx).display.sketches.first().cloned().expect("the sketch");
        let c = s.curves.iter().find(|c| c.points.len() == 2).cloned().expect("a line");
        (s.feature, c.entity, c.points[0], c.points[1])
    });
    let menu = |cx: &mut TestAppContext, t: f64| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let at = v.viewport.read(cx).project(glam::DVec3::new(f64::from(a[0]), f64::from(a[1]), f64::from(a[2])).lerp(glam::DVec3::new(f64::from(b[0]), f64::from(b[1]), f64::from(b[2])), t)).expect("on screen");
            v.viewport.update(cx, |vp, _| vp.place_pointer(at));
            let target = noshape_scene::builder::PickTarget { reference: Reference::SketchEntity { sketch, entity }, kind: noshape_scene::builder::PickKind::SketchCurve, anchor: None };
            v.open_context_menu(Some(target), gpui_kit::point(px(at.x as f32), px(at.y as f32)), w, cx);
        }))
        .unwrap();
        draw(cx, window);
        let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        view.update(cx, |v, cx| v.close_context_menu(cx));
        labels
    };
    let has = |rows: &[String], l: &str| rows.iter().any(|r| r.starts_with(l));
    let marks = |rows: &[String]| ["Copy sketch entities", "Curve/surface analysis…", "Zoom to selection", "Align view", "Select other…", "Create Drawing", "Hide all sketches"].map(|l| has(rows, l)).to_vec();
    let line = menu(cx, 0.25);
    let mid = menu(cx, 0.5);
    let select = |rows: &[String]| rows.iter().any(|r| r == "Select");
    assert_eq!((marks(&line), select(&line)), (vec![true, true, true, true, true, true, false], true), "a quarter along: {line:?}");
    assert_eq!((marks(&mid), select(&mid)), (vec![false, false, false, false, true, true, false], true), "the midpoint: {mid:?}");
}

/// Live fa113-reopen-menus s18: a face already in a face appearance reads "Edit face appearance…" in its menu, and
/// that row edits the appearance it is in; another face still reads "Add appearance to face…".
#[gpui::test]
fn a_face_with_an_appearance_offers_to_edit_it(cx: &mut TestAppContext) {
    use noshape_model::partstudio::{AppearanceTarget, FaceAppearance};
    let (window, view, top, bottom) = block_part(cx, "menu-face-appearance");
    view.update(cx, |v, cx| {
        let (tab, face) = (v.tab, top.clone());
        v.doc.update(cx, |doc, cx| doc.edit_studio(tab, "Face appearance", cx, |ps| ps.appearances.push(FaceAppearance::new(AppearanceTarget::Faces(vec![face]), [1.0, 0.5, 0.0, 1.0]))));
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let menu = |cx: &mut TestAppContext, at: Reference| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(Some(noshape_scene::builder::PickTarget { reference: at, kind: noshape_scene::builder::PickKind::Face, anchor: None }), gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default())
    };
    let rows = menu(cx, top.clone());
    let appearance_rows = |rows: &[String]| rows.iter().filter(|r| r.contains("ppearance to") || r.contains("face appearance")).cloned().collect::<Vec<_>>();
    assert_eq!(appearance_rows(&rows), ["Edit face appearance…"], "{rows:?}");
    view.update(cx, |v, cx| v.close_context_menu(cx));
    let target = cx.update(|cx| view.read(cx).face_appearance_of(&top, cx));
    assert_eq!(target, Some(super::super::appearance::EditTarget::Faces(vec![top.clone()], Some(0))));
    let rows = menu(cx, bottom.clone());
    assert_eq!(appearance_rows(&rows), ["Add appearance to face…"], "{rows:?}");
}

/// Live fa113-alpha-half s4-s22: with the Appearance dialog open Undo is off, whatever came before, until a value
/// changes; closed, the document's Undo again.
#[gpui::test]
fn undo_in_the_appearance_dialog_follows_its_own_change(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "appearance-undo");
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).undo_redo_state(cx));
    assert_eq!(state(cx), (true, false), "the block to undo");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Faces(vec![top.clone()], None), w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(state(cx), (false, false), "opened");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_edit_color([255, 128, 0], w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(state(cx), (true, false), "a colour typed");
    keys(cx, window, &["escape"]);
    assert_eq!((cx.update(|cx| view.read(cx).ui.appearance_edit.is_none()), state(cx)), (true, (true, false)), "(closed, undo/redo)");
}

/// Live fa113-mixer s8 and fa113-face-toggled s8: the Appearance dialog's "Faces or features" field has the keyboard
/// (also after a feature row click) till a click on the Mixer tab (the tab has it) or a press in the graphics (nothing has it).
#[gpui::test]
fn the_appearance_faces_field_gives_the_keyboard_to_a_tab_or_the_graphics(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "appearance-faces-focus");
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Faces(vec![top.clone()], None), w, cx))).unwrap();
        draw(cx, window);
    };
    let focus = |cx: &mut TestAppContext| {
        let f = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
        (f["kind"].as_str().unwrap_or_default().to_string(), f["label"].as_str().map(str::to_string))
    };
    open(cx);
    assert_eq!(focus(cx), ("field".into(), Some("Faces or features".into())), "opened");
    // Live ap467-feature-colour s6: a feature row clicked (the list takes the press) leaves the field the keyboard.
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("feature:Extrude 1").expect("Extrude 1's row").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row, Modifiers::default());
    draw(cx, window);
    assert_eq!(focus(cx), ("field".into(), Some("Faces or features".into())), "Extrude 1's row clicked");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ap-tab-mixer").expect("the Mixer tab").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    assert_eq!(focus(cx), ("field".into(), None), "the Mixer tab clicked");
    keys(cx, window, &["escape"]);
    open(cx);
    click(cx, window, &view, (575., 350.));
    assert_eq!(focus(cx), ("none".into(), None), "a face clicked");
}

/// Live ap467-feature-colour s5 (doc-pin-block): the block's top face › Add appearance to face…, then the pin's Extrude 2
/// row clicked: the Faces or features field keeps the keyboard.
#[gpui::test]
fn the_pins_row_clicked_keeps_the_appearance_faces_field(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "appearance-pin-row", Some(starts["doc-pin-block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let top = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).and_then(|b| b.face_refs.first().cloned())).expect("a face of the block");
    cx.update_window(window, |_, _, cx| view.update(cx, |v, _| v.selection = vec![top.clone()])).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Faces(vec![top.clone()], None), w, cx))).unwrap();
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| {
        let f = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
        (f["kind"].as_str().unwrap_or_default().to_string(), f["label"].as_str().map(str::to_string))
    };
    assert_eq!(focus(cx), ("field".into(), Some("Faces or features".into())), "opened");
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("feature:Extrude 2").expect("Extrude 2's row").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(row, None, Modifiers::default());
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row, Modifiers::default());
    draw(cx, window);
    let faces_left = cx.update(|cx| view.read(cx).ui.appearance_edit.as_ref().map(|e| format!("{:?}", e.faces_left)));
    assert_eq!(focus(cx), ("field".into(), Some("Faces or features".into())), "Extrude 2's row clicked (faces_left {faces_left:?})");
    // Live ap467-feature-colour s6: the feature goes in after the face and Undo turns on.
    let target = cx.update(|cx| view.read(cx).ui.appearance_edit.as_ref().map(|e| e.target.clone()));
    let extrude2 = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 2").map(|f| f.id))).expect("Extrude 2");
    assert!(matches!(&target, Some(super::super::appearance::EditTarget::Faces(f, _)) if *f == vec![top.clone(), Reference::Feature(extrude2)]), "the field holds the face and Extrude 2: {target:?}");
    let undo = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["undo"]["undo"].clone();
    assert_eq!(undo, serde_json::json!(true), "Undo on");
}

/// Live fa113-face-toggled, -two-faces s8: with the face Appearance dialog open a face clicked in the graphics goes in or
/// out of its "Faces or features" field, and the toolbar's Undo turns on.
#[gpui::test]
fn a_face_clicked_with_the_appearance_dialog_open_changes_its_faces(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "appearance-face-pick");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(super::super::appearance::EditTarget::Faces(vec![top.clone()], None), w, cx))).unwrap();
    draw(cx, window);
    let faces = |cx: &mut TestAppContext| cx.update(|cx| match view.read(cx).ui.appearance_edit.as_ref().map(|e| e.target.clone()) {
        Some(super::super::appearance::EditTarget::Faces(f, _)) => f,
        _ => Vec::new(),
    });
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).undo_redo_state(cx));
    assert_eq!((faces(cx), state(cx)), (vec![top.clone()], (false, false)), "opened");
    // The face clicked again: out of the selection and the field (live fa113-face-toggled s8).
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let pick = v.built.as_ref().and_then(|bt| bt.picks.ids_for(&top).first().copied());
        assert!(pick.is_some(), "the top face is pickable");
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    assert_eq!((faces(cx), state(cx)), (Vec::new(), (true, false)), "(the field's faces, undo/redo) after the click");
}

/// Live ctx-menus-1117 (face-selected, two-faces, face-and-edge; Add comment left out, cloud): with the face clicked
/// selected the menu gains Clear selection above Select; two faces count in "Add appearance to 2 faces…" and drop the
/// one planar face's sketch / plane / Extrude / Revolve rows and Export as DXF/DWG; a face and an edge drop View normal
/// to, Delete Part 1… and the part's material / appearance rows.
#[gpui::test]
fn graphics_menus_over_a_selection_as_live(cx: &mut TestAppContext) {
    let (window, view, top, bottom) = block_part(cx, "menus-selected");
    let edge = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).and_then(|b| b.edge_refs.first().cloned())).expect("an edge");
    let menu = |cx: &mut TestAppContext, sel: Vec<Reference>, at: Reference, kind| {
        view.update(cx, |v, _| v.selection = sel);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(Some(noshape_scene::builder::PickTarget { reference: at, kind, anchor: None }), gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        view.update(cx, |v, cx| v.close_context_menu(cx));
        labels.into_iter().filter(|l| l != "———").collect::<Vec<_>>()
    };
    let live = |rows: &str| rows.split(" · ").map(str::to_string).collect::<Vec<_>>();
    let tail = "Copy Part 1 · Create Drawing of Part 1… · Export… · Where used for Part 1… · Clear selection · Select · Select other… · Zoom to fit · Zoom to selection";
    let face = menu(cx, vec![top.clone()], top.clone(), noshape_scene::builder::PickKind::Face);
    assert_eq!(face, live("Edit Extrude 1… · Edit Sketch 1… · Show dimensions · Show dependencies of Extrude 1… · New sketch… · Offset plane… · Extrude… · Revolve… · Hide Part 1 · Isolate… · Make transparent… · Section view… · Copy Part 1 · Create Drawing of Part 1… · Export as DXF/DWG… · Export… · Where used for Part 1… · Clear selection · Select · Select other… · Zoom to fit · Zoom to selection · View normal to · Delete Part 1… · Delete Extrude 1 · Assign material for Part 1… · Edit appearance for Part 1… · Add appearance to face…"), "the face, selected");
    let two = menu(cx, vec![top.clone(), bottom.clone()], bottom.clone(), noshape_scene::builder::PickKind::Face);
    assert_eq!(two, live(&format!("Edit Extrude 1… · Edit Sketch 1… · Show dimensions · Show dependencies of Extrude 1… · Hide Part 1 · Isolate… · Make transparent… · Section view… · {tail} · View normal to · Delete Part 1… · Delete Extrude 1 · Assign material for Part 1… · Edit appearance for Part 1… · Add appearance to 2 faces…")), "two faces");
    let mixed = menu(cx, vec![top.clone(), edge.clone()], edge, noshape_scene::builder::PickKind::Edge);
    assert_eq!(mixed, live(&format!("Edit Extrude 1… · Edit Sketch 1… · Show dimensions · Show dependencies of Extrude 1… · Hide Part 1 · Isolate… · Make transparent… · Section view… · {tail} · Delete Extrude 1 · Add appearance to face…")), "a face and an edge");
    // part-selected-graphics: Part 1's row selected, its top face right-clicked: no creation tools, no DXF.
    let body = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone()))).expect("the part");
    let part = menu(cx, vec![body], top.clone(), noshape_scene::builder::PickKind::Face);
    assert_eq!(part, live(&format!("Edit Extrude 1… · Edit Sketch 1… · Show dimensions · Show dependencies of Extrude 1… · Hide Part 1 · Isolate… · Make transparent… · Section view… · {tail} · View normal to · Delete Part 1… · Delete Extrude 1 · Assign material for Part 1… · Edit appearance for Part 1… · Add appearance to face…")), "a face with the part selected");
    // vertex: nothing selected.
    let vertex = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).and_then(|b| b.vertex_refs.first().cloned())).expect("a vertex");
    let corner = menu(cx, vec![], vertex, noshape_scene::builder::PickKind::Vertex);
    assert_eq!(corner, live("Edit Extrude 1… · Edit Sketch 1… · Show dimensions · Show dependencies of Extrude 1… · Hide Part 1 · Isolate… · Make transparent… · Copy Part 1 · Create Drawing of Part 1… · Export… · Where used for Part 1… · Select · Select other… · Zoom to fit · Delete Part 1… · Delete Extrude 1 · Assign material for Part 1… · Edit appearance for Part 1…"), "a vertex");
}

/// Live tg216-form-mc s16: a field taking only mate connectors (Tag's Form origin mate connector) makes one inside the
/// feature from a picked face, edge or vertex: chip "Mate connector", the Tag fine.
#[gpui::test]
fn a_mate_connector_field_makes_one_from_a_pick(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "tag-form-mc");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Tag dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("tagPurpose", noshape_model::ParamValue::Enum("FORM".into()), cx);
        d.active_query = Some("cSysMateConnector".into());
    }));
    assert!(cx.update(|cx| dialog.read(cx).takes_inference()), "the field takes inference points");
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(top, cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (subs, chips) = cx.update_window(window, |_, w, cx| {
        let d = dialog.read(cx);
        let state = d.ui_state(w, cx);
        let chips = state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Form origin mate connector").map(|f| f["items"].clone()).unwrap_or_default();
        (d.feature.sub_features.len(), chips)
    }).unwrap();
    assert_eq!((subs, chips), (1, serde_json::json!(["Mate connector"])));
}

/// IN-FEATURE-MATE-CONNECTOR (live 1851): with "Sketch points to place holes"' mate connector button on, a face
/// picked makes a mate connector inside the Hole: chip "Mate connector", the hole at it, no Mate connector feature.
#[gpui::test]
fn a_hole_placed_on_an_in_feature_mate_connector(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "hole-in-feature-mc");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Hole dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.mc_mode = Some("locations".into());
        d.active_query = Some("locations".into());
        d.add_pick(top, cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (subs, chips) = cx.update_window(window, |_, w, cx| {
        let d = dialog.read(cx);
        let state = d.ui_state(w, cx);
        let chips = state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Sketch points to place holes").map(|f| f["items"].clone()).unwrap_or_default();
        (d.feature.sub_features.len(), chips)
    }).unwrap();
    assert_eq!((subs, chips), (1, serde_json::json!(["Mate connector"])));
    // Its chip's icon opens its editor; a change there is the Hole's sub-feature's.
    let sub = cx.update(|cx| dialog.read(cx).feature.sub_features[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_sub_editor(sub, w, cx))).unwrap();
    let nested = cx.update(|cx| view.read(cx).ui.sub_dialog.as_ref().map(|s| s.0.clone()).expect("the Mate connector editor"));
    cx.update(|cx| nested.update(cx, |d, cx| d.set_value("realign", noshape_model::ParamValue::Bool(true), cx)));
    draw(cx, window);
    assert!(cx.update(|cx| dialog.read(cx).feature.sub_features[0].params.bool("realign")));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (features, hole_ok) = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.studio(cx).unwrap();
        let hole = s.features.iter().find(|f| f.type_id == "hole").expect("the Hole");
        (s.features.iter().map(|f| f.type_id.clone()).collect::<Vec<_>>(), v.display.feature_state(hole.id).is_some_and(|st| st.status == noshape_model::display::FeatureStatus::Ok) && hole.sub_features.len() == 1)
    });
    assert!(hole_ok && !features.iter().any(|t| t == "mateConnector"), "{features:?}");
}

/// qa SKETCH-ON-IN-FEATURE-MC (c2-sheet-metal-forms' Sketch 3): the Sketch plane field's mate connector button on, a
/// face picked makes a mate connector inside the sketch, and the sketch opens on it (the face's centroid, its normal);
/// no Mate connector feature is added.
#[gpui::test]
fn a_sketch_on_its_own_in_feature_mate_connector(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "sketch-in-feature-mc");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sketch", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Sketch dialog").dialog.clone());
    assert!(cx.update(|cx| dialog.update(cx, |d, cx| {
        d.active_query = Some("sketchPlane".into());
        d.toggle_mc_mode(cx)
    })), "the Sketch plane field takes mate connectors (ctrl+m)");
    cx.update(|cx| dialog.update(cx, |d, cx| d.add_pick(top.clone(), cx)));
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let (subs, chips) = cx.update_window(window, |_, w, cx| {
        let d = dialog.read(cx);
        let state = d.ui_state(w, cx);
        let chips = state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Sketch plane").map(|f| f["items"].clone()).unwrap_or_default();
        (d.feature.sub_features.len(), chips)
    }).unwrap();
    assert_eq!((subs, chips), (1, serde_json::json!(["Mate connector"])));
    // The top face's centre and normal (the block's top at z = its highest mesh point).
    let (frame, z_top) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        (v.sketch.as_ref().map(|s| s.frame), b.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max))
    });
    let frame = frame.expect("the sketch editor");
    assert!((frame.origin.z - f64::from(z_top)).abs() < 1e-6 && (frame.normal.z - 1.0).abs() < 1e-9, "{frame:?} on z {z_top}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let (types, ok) = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.studio(cx).unwrap();
        let sk = s.features.iter().rfind(|f| f.type_id == "sketch").expect("the new sketch");
        (s.features.iter().map(|f| f.type_id.clone()).collect::<Vec<_>>(), sk.sub_features.len() == 1 && v.display.feature_state(sk.id).is_some_and(|st| st.status == noshape_model::display::FeatureStatus::Ok))
    });
    assert!(ok && !types.iter().any(|t| t == "mateConnector"), "{types:?}");
}

/// Live (feel/3d.json "double_click_face", 3d/dblclick-face.png): a part face double-clicked shows its feature's
/// sketch (consumed, so hidden) until the selection changes; the two clicks select then deselect.
#[gpui::test]
fn a_face_double_clicked_shows_its_features_sketch(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "dblclick-face");
    let at = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let clock = at.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |v, _| v.set_clock(move || clock.get())));
    let pick = cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.ids_for(&top).first().copied()));
    let shown = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display_for_scene().sketches.iter().filter(|s| !s.hidden).count());
    let click_at = |cx: &mut TestAppContext, pick: Option<u32>| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let before = shown(cx);
    click_at(cx, pick);
    at.set(at.get() + std::time::Duration::from_millis(200));
    click_at(cx, pick);
    let (after, selected) = (shown(cx), cx.update(|cx| view.read(cx).selection.len()));
    // (Drawn: the scene has its curves, qa 11-18 SELFEEL-DBLCLICK-FACE-SKETCH on green: related but not drawn.)
    let drawn = cx.update(|cx| view.read(cx).built.as_ref().is_some_and(|b| (1..20_000).filter_map(|i| b.picks.get(i)).any(|t| matches!(t.reference, Reference::SketchEntity { .. }))));
    assert!(drawn, "the double-clicked face's sketch in the scene");
    let related = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).related_features(cx).len());
    let lit = related(cx);
    at.set(at.get() + std::time::Duration::from_millis(800));
    click_at(cx, pick);
    assert_eq!((before, after, selected, lit, shown(cx)), (0, 1, 0, 2, 0), "sketches shown before, after the double-click (selection, related rows), after the next click");
    // Live2 11-17 sel-feel 2: after the double-click an empty click clears the related rows and the sketch.
    at.set(at.get() + std::time::Duration::from_millis(200));
    click_at(cx, pick);
    // (Its first click selects the face, the second takes it out: live2 double-click-1209.)
    assert_eq!((shown(cx), related(cx), cx.update(|cx| view.read(cx).selection.len())), (1, 2, 0), "double-clicked again: sketch, related rows, selection");
    // Live2 edge-dbl-1211: an edge double-clicked off its midpoint (select, deselect) lights its rows as a face.
    let edge = cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| (1..20_000).find(|i| b.picks.get(*i).is_some_and(|t| matches!(t.reference, Reference::Edge(_))))));
    at.set(at.get() + std::time::Duration::from_millis(800));
    click_at(cx, edge);
    at.set(at.get() + std::time::Duration::from_millis(200));
    click_at(cx, edge);
    assert_eq!((related(cx), cx.update(|cx| view.read(cx).selection.len())), (2, 0), "after an edge's double-click: related rows, selection");
    at.set(at.get() + std::time::Duration::from_millis(800));
    click_at(cx, None);
    assert_eq!((shown(cx), related(cx), cx.update(|cx| view.read(cx).selection.len())), (0, 0, 0), "after an empty click: no sketch, no related row");
    // The edge's second click reads a frame drawn while the sketch still showed: its line isn't taken (live
    // ed465-dblclick-graphics s12: nothing selected).
    at.set(at.get() + std::time::Duration::from_millis(800));
    click_at(cx, pick);
    at.set(at.get() + std::time::Duration::from_millis(200));
    click_at(cx, pick);
    let line = cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| (1..20_000).find(|i| b.picks.get(*i).is_some_and(|t| matches!(t.reference, Reference::SketchEntity { .. })))));
    assert!(line.is_some(), "the sketch shown after the face's double-click");
    at.set(at.get() + std::time::Duration::from_millis(800));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: edge, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: line, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    let sketch_picked = cx.update(|cx| view.read(cx).selection.iter().any(|r| matches!(r, Reference::SketchEntity { .. })));
    assert!(!sketch_picked, "the hidden sketch's line taken from a stale frame");
    // Live dc574 (b): the shown sketch's line then picked keeps Sketch 1 lit, not Extrude 1.
    let again = |cx: &mut TestAppContext, target: Option<u32>| {
        at.set(at.get() + std::time::Duration::from_millis(800));
        click_at(cx, None);
        at.set(at.get() + std::time::Duration::from_millis(800));
        click_at(cx, target);
        at.set(at.get() + std::time::Duration::from_millis(200));
        click_at(cx, target);
    };
    again(cx, pick);
    at.set(at.get() + std::time::Duration::from_millis(800));
    click_at(cx, line);
    let picked = cx.update(|cx| view.read(cx).selection.iter().all(|r| matches!(r, Reference::SketchEntity { .. })));
    assert_eq!((picked, related(cx)), (true, 1), "the line picked: only its sketch lit");
    // Live dc577 (a): a vertex double-clicked ends unselected with both rows lit.
    let vertex = cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| (1..20_000).find(|i| b.picks.get(*i).is_some_and(|t| matches!(t.reference, Reference::Vertex(_))))));
    again(cx, vertex);
    assert_eq!((related(cx), cx.update(|cx| view.read(cx).selection.len())), (2, 0), "after a vertex's double-click: related rows, selection");
}


/// Live sel27-dbl-face-fillet-sides: a fillet face double-clicked lights no row (Fillet 1 has no sketch to show) and
/// ends unselected.
#[gpui::test]
fn a_fillet_face_double_clicked_lights_no_row(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dblclick-fillet-face", Some(starts["maker-plate"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).built.is_some());
    let at = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let clock = at.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |v, _| v.set_clock(move || clock.get())));
    let pick = cx.update(|cx| {
        let v = view.read(cx);
        let fillet = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Fillet 1").map(|f| f.id)).expect("Fillet 1");
        let b = v.built.as_ref().expect("the scene");
        (1..20_000).find(|i| b.picks.get(*i).is_some_and(|t| matches!(t.reference, Reference::Face(_)) && v.creating_feature(&t.reference, cx) == Some(fillet)))
    });
    assert!(pick.is_some(), "a face of Fillet 1 in the scene");
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        at.set(at.get() + std::time::Duration::from_millis(200));
    }
    assert_eq!(cx.update(|cx| (view.read(cx).related_features(cx).len(), view.read(cx).selection.len())), (0, 0), "(related rows, selected)");
}

/// Live2 edge-dbl-1211 (block): an edge double-clicked ends unselected with Sketch 1 and Extrude 1 lit, as a face; on
/// its midpoint it lights nothing and puts out the rows a face lit (dblclick-toggle-1211 (d), dc574 s21); its selection
/// is two clicks' (live2 double-click-1209).
#[gpui::test]
fn an_edge_double_clicked_lights_its_rows_but_on_its_midpoint_none(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dblclick-edge", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).built.is_some());
    let at = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let clock = at.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |v, _| v.set_clock(move || clock.get())));
    let (pick, lit) = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.studio(cx).expect("the studio");
        let id = |n: &str| s.features.iter().find(|f| f.name == n).map(|f| f.id).expect(n);
        let (extrude, sketch) = (id("Extrude 1"), id("Sketch 1"));
        let b = v.built.as_ref().expect("the scene");
        let edge = (1..20_000).find(|i| b.picks.get(*i).is_some_and(|t| t.kind == noshape_scene::builder::PickKind::Edge && v.creating_feature(&t.reference, cx) == Some(extrude)));
        (edge, std::collections::HashSet::from([extrude, sketch]))
    });
    assert!(pick.is_some(), "an edge of Extrude 1 in the scene");
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let r = v.built.as_ref().and_then(|b| b.picks.get(pick?)).map(|t| t.reference.clone())?;
        v.viewport.read(cx).project(v.edge_midpoint(&r)?)
    });
    let mid = mid.expect("the edge's midpoint on screen");
    let position = std::cell::Cell::new(mid + DVec2::new(40., 40.));
    let click = |cx: &mut TestAppContext, pick: Option<u32>| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: position.get(), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        at.set(at.get() + std::time::Duration::from_millis(200));
    };
    let double = |cx: &mut TestAppContext, second: Option<u32>| {
        at.set(at.get() + std::time::Duration::from_secs(2));
        click(cx, pick);
        click(cx, second);
    };
    let related = |cx: &mut TestAppContext| cx.update(|cx| (view.read(cx).related_features(cx), view.read(cx).selection.len()));
    double(cx, pick);
    assert_eq!(related(cx), (lit.clone(), 0), "(related rows, selected) after the edge off its midpoint");
    click(cx, None);
    position.set(mid + DVec2::new(3., -2.));
    double(cx, pick);
    assert_eq!(related(cx), (Default::default(), 0), "(related rows, selected) after the edge's midpoint");
    // Live2 double-click-1209: two clicks. A face selected first stays, the edge on then off; the selected edge off then on;
    // a second press on another edge selects that one too.
    let (face, other) = cx.update(|cx| {
        let b = view.read(cx).built.as_ref().expect("the scene");
        let kind = |k| (1..20_000).find(|i| b.picks.get(*i).is_some_and(|t| t.kind == k) && Some(*i) != pick);
        (kind(noshape_scene::builder::PickKind::Face), kind(noshape_scene::builder::PickKind::Edge))
    });
    let reference = |cx: &mut TestAppContext, id: Option<u32>| cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.get(id?)).map(|t| t.reference.clone()).expect("a pick"));
    at.set(at.get() + std::time::Duration::from_secs(2));
    click(cx, face);
    click(cx, face);
    assert_eq!(related(cx), (lit.clone(), 0), "(related rows, selected) after the face");
    double(cx, pick);
    assert_eq!(related(cx), (Default::default(), 0), "(related rows, selected) after the face, then the edge's midpoint");
    let (e, f, o) = (reference(cx, pick), reference(cx, face), reference(cx, other));
    let select = |cx: &mut TestAppContext, refs: Vec<Reference>| cx.update(|cx| view.update(cx, |v, _| v.selection = refs));
    select(cx, vec![f.clone()]);
    double(cx, pick);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![f.clone()], "a selected face kept, the edge not added");
    select(cx, vec![e.clone()]);
    double(cx, pick);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![e.clone()], "the selected edge off, then on");
    select(cx, vec![]);
    double(cx, other);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![e.clone(), o], "each press selects what is under it");
    // Its midpoint hovered (the marker shown): two clicks, on then off or a selected one off then on, and what a face's
    // double click lit goes out (live dc574 (c) s21, (d) s30).
    let m = Reference::Implicit { on: Box::new(e), inference: noshape_model::reference::Inference::Midpoint };
    let on_mid = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, _| v.hover = Some(m.clone())));
    for selected in [false, true] {
        select(cx, vec![]);
        cx.update(|cx| view.update(cx, |v, _| v.hover = None));
        at.set(at.get() + std::time::Duration::from_secs(2));
        click(cx, face);
        click(cx, face);
        assert_eq!(related(cx), (lit.clone(), 0), "(related rows, selected) after the face");
        if selected {
            select(cx, vec![m.clone()]);
        }
        at.set(at.get() + std::time::Duration::from_secs(2));
        on_mid(cx);
        click(cx, pick);
        on_mid(cx);
        click(cx, pick);
        let sketch_lit = cx.update(|cx| view.read(cx).related_features(cx).iter().any(|f| lit.contains(f) && view.read(cx).studio(cx).and_then(|s| s.feature(*f)).is_some_and(|g| g.name == "Sketch 1")));
        let want = if selected { vec![m.clone()] } else { Vec::new() };
        assert_eq!((cx.update(|cx| view.read(cx).selection.clone()), sketch_lit), (want, false), "(selection, Sketch 1 lit) after the midpoint double-clicked, selected first: {selected}");
    }
}

/// Live ed465-dblclick-graphics s6-s12 (block-fillet): the top face double-clicked draws Sketch 1 over the part; a double
/// click on its line there (the top right edge's pixels) selects and deselects it: nothing selected, Sketch 1 and
/// Extrude 1 still lit.
#[gpui::test]
fn a_double_click_on_a_shown_sketchs_line_ends_with_nothing_selected(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dblclick-shown-sketch", Some(starts["block-fillet"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).built.is_some());
    let at = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let clock = at.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |v, _| v.set_clock(move || clock.get())));
    let (extrude, sketch) = cx.update(|cx| {
        let s = view.read(cx).studio(cx).expect("the studio").clone();
        let id = |n: &str| s.features.iter().find(|f| f.name == n).map(|f| f.id).expect(n);
        (id("Extrude 1"), id("Sketch 1"))
    });
    let find = |cx: &mut TestAppContext, want: &dyn Fn(&Reference, &PartStudioView, &gpui_kit::App) -> bool| {
        cx.update(|cx| {
            let v = view.read(cx);
            let b = v.built.as_ref().expect("the scene");
            (1..20_000).find(|i| b.picks.get(*i).is_some_and(|t| want(&t.reference, v, cx)))
        })
    };
    let double = |cx: &mut TestAppContext, pick: Option<u32>, second: Option<u32>| {
        for pick in [pick, second] {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
            }))
            .unwrap();
            draw(cx, window);
            at.set(at.get() + std::time::Duration::from_millis(200));
        }
        at.set(at.get() + std::time::Duration::from_millis(1000));
    };
    let face = find(cx, &|r, v, cx| matches!(r, Reference::Face(_)) && v.creating_feature(r, cx) == Some(extrude));
    double(cx, face, face);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let line = find(cx, &|r, _, _| matches!(r, Reference::SketchEntity { sketch: s, .. } if s == &sketch));
    assert!(line.is_some(), "Sketch 1 drawn after the face's double click");
    double(cx, line, line);
    let lit = std::collections::HashSet::from([extrude, sketch]);
    assert_eq!(cx.update(|cx| (view.read(cx).related_features(cx), view.read(cx).selection.len())), (lit.clone(), 0), "(related rows, selected)");
    // The line picked, it is drawn in place: the second press reads the edge it lies under, and takes the line again
    // (live ed465-dblclick-graphics s12).
    let edge = find(cx, &|r, v, cx| matches!(r, Reference::Edge(_)) && v.creating_feature(r, cx) == Some(extrude));
    double(cx, line, edge);
    assert_eq!(cx.update(|cx| (view.read(cx).related_features(cx), view.read(cx).selection.len())), (lit, 0), "(related rows, selected) with the edge under the second press");
}

/// Live (analysis-deviation; behaviours "psui (Deviation analysis panel, in full)"): a face preselected opens Deviation
/// analysis on its Surface tab, the face as the Source, read-only Max / Min, "Max and min location" on, "Absolute
/// values" off, then Scale; reopened over an edge it opens on Curve with both chains empty.
#[gpui::test]
fn deviation_opens_on_surface_with_a_face_preselected(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "deviation-face");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![top.clone()];
        v.toggle_analysis_tool(crate::part_studio::analysis_tools::ToolKind::Deviation, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let panel = cx.update(|cx| view.read(cx).analysis_panel_state(cx)).expect("the Deviation panel");
    let text: Vec<String> = panel["text"].as_array().unwrap().iter().filter_map(|t| t.as_str().map(str::to_string)).collect();
    let want = ["Curve", "Surface", "Source", "Face of Extrude 1", "×", "To measure", "Max", "Min", "[x] Max and min location", "Max and min location", "[ ] Absolute values", "Absolute values", "Scale"];
    assert_eq!(text, want.map(String::from).to_vec());
    // Closed, then opened again over an edge: Curve (the tab isn't remembered), the edge not taken.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.toggle_analysis_tool(crate::part_studio::analysis_tools::ToolKind::Deviation, w, cx);
        v.selection = v.display.bodies[0].edge_refs.iter().take(1).cloned().collect();
        v.toggle_analysis_tool(crate::part_studio::analysis_tools::ToolKind::Deviation, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let panel = cx.update(|cx| view.read(cx).analysis_panel_state(cx)).expect("the Deviation panel");
    let text: Vec<String> = panel["text"].as_array().unwrap().iter().filter_map(|t| t.as_str().map(str::to_string)).collect();
    assert_eq!(text, ["Curve", "Surface", "Chain 1", "Chain 2", "Max", "Min", "Scale"].map(String::from).to_vec());
}

/// Live (behaviours "psui (Deviation analysis panel, in full)", the overlap start): Part 1's top as the Source and Part
/// 2's as To measure read Max 11.18 mm (Part 2's far corners from Part 1's edge), Min 5 mm.
#[gpui::test]
fn surface_deviation_measures_to_measure_against_the_source(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "deviation-overlap", Some(starts["overlap"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    // The top face of each part (all its triangles at the part's top height).
    let top = |cx: &mut TestAppContext, body: usize, z: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            v.display.bodies[body].face_refs.iter().find(|f| {
                let t = v.face_triangles(f);
                !t.is_empty() && t.iter().flatten().all(|p| (p.z - z).abs() < 1e-7)
            })
            .cloned()
        })
        .expect("the top face")
    };
    let (source, measured) = (top(cx, 0, 0.010), top(cx, 1, 0.015));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![source.clone()];
        v.toggle_analysis_tool(crate::part_studio::analysis_tools::ToolKind::Deviation, w, cx);
        if let Some(t) = &mut v.ui.analysis_tool {
            t.selection2 = vec![measured.clone()];
        }
        v.recompute_analysis_tool(cx);
    }))
    .unwrap();
    draw(cx, window);
    let panel = cx.update(|cx| view.read(cx).analysis_panel_state(cx)).expect("the Deviation panel");
    let value = |label: &str| panel["fields"].as_array().unwrap().iter().find(|f| f["label"] == label).and_then(|f| f["value"].as_str().map(str::to_string));
    assert_eq!((value("Max"), value("Min")), (Some("11.18 mm".to_string()), Some("5 mm".to_string())));
    // The colour map on To measure (Viridis): its vertices over Part 1 at the low end, the far corners at the top.
    let (low, high) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let colors = v.vertex_colors(cx).expect("vertex colours");
            let b = &v.display.bodies[1];
            let c = colors.get(&b.id).expect("Part 2's colours").clone();
            let at = |x: f32, y: f32| (0..b.mesh.positions.len()).find(|&i| (b.mesh.positions[i][0] - x).abs() < 1e-6 && (b.mesh.positions[i][1] - y).abs() < 1e-6 && (b.mesh.positions[i][2] - 0.015).abs() < 1e-6 && c[i][3] == 255).map(|i| c[i]);
            (at(0.030, 0.010), at(0.050, 0.020))
        })
    });
    assert_eq!((low, high), (Some([0x44, 0x01, 0x54, 255]), Some([0xfd, 0xe7, 0x25, 255])), "Viridis' ends at 5 and 11.18 mm");
    // Swapped, Part 1's top lies under Part 2's: signed, it reads negative (Max -5 mm); Absolute values drops the sign.
    let swapped = |cx: &mut TestAppContext, absolute: bool| {
        cx.update(|cx| view.update(cx, |v, cx| {
            if let Some(t) = &mut v.ui.analysis_tool {
                t.selection = vec![measured.clone()];
                t.selection2 = vec![source.clone()];
                t.options.absolute = absolute;
            }
            v.recompute_analysis_tool(cx);
        }));
        draw(cx, window);
        let panel = cx.update(|cx| view.read(cx).analysis_panel_state(cx)).expect("the Deviation panel");
        let value = |label: &str| panel["fields"].as_array().unwrap().iter().find(|f| f["label"] == label).and_then(|f| f["value"].as_str().map(str::to_string));
        (value("Max"), value("Min").is_some_and(|m| m.starts_with('-')))
    };
    assert_eq!((swapped(cx, false), swapped(cx, true).1), ((Some("-5 mm".to_string()), true), false), "signed, then absolute");
}

/// Live2 (11-14, feel/hidden-part-selection.png; hl-pixels-1118): a part selected whole has its outline drawn through
/// the parts in front (the renderer's band over its image's mask, depth ignored: `Scene::body_outline`); nothing
/// selected, none.
#[gpui::test]
fn a_selected_part_outlines_through_parts_in_front(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "outline-through");
    let through = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).scene().body_outline);
    let before = through(cx);
    cx.update(|cx| view.update(cx, |v, cx| {
        let body = v.display.bodies[0].id.clone();
        v.selection = vec![Reference::Body(body)];
        v.refresh_scene(false, cx);
    }));
    draw(cx, window);
    assert_eq!((before, through(cx)), (false, true), "outline through: nothing selected, the part selected");
}

/// Live workflow 11 (qa SKETCH-LINE-ON-FACE-HIDDEN): a shown sketch's line under a plate's top face is drawn dashed
/// where the plate hides it (one dashed copy of its curves, drawn only behind the parts); the consumed sketch, hidden,
/// has none.
#[gpui::test]
fn a_shown_sketch_behind_a_part_is_dashed(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "2 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "line": [[30, -10], [30, 50]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "sketch-dashed-behind", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.iter().any(|s| !s.hidden));
    draw(cx, window);
    let dashed = cx.update(|cx| view.read(cx).viewport.read(cx).scene().instances.iter().filter(|i| i.hidden_only && matches!(i.drawable, noshape_render::Drawable::Lines(_))).count());
    assert_eq!(dashed, 1, "Sketch 2's dashed copy only");
}

/// Live workflow 19 (qa FEEL-QUERY-PART-PICK-FILL): a part picked into a dialog's field (Mirror's Entities) keeps its own
/// colour, only its outline drawn (through the parts in front); selected outside a dialog it takes the part amber.
#[gpui::test]
fn a_part_in_a_dialog_field_is_outlined_not_tinted(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "part-pick-outline");
    let look = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let body = &v.display.bodies[0];
            let id = v.built.as_ref().and_then(|b| b.picks.ids_for(&body.face_refs[0]).first().copied()).expect("a face's pick");
            let s = v.viewport.read(cx).scene();
            let st = s.states.get(id as usize).copied().unwrap_or(0);
            (st & noshape_render::state::BODY != 0, s.body_outline)
        })
    };
    let body = cx.update(|cx| view.read(cx).display.bodies[0].id.clone());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = vec![Reference::Body(body.clone())];
        v.refresh_scene(false, cx);
    }));
    draw(cx, window);
    let selected = look(cx);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection.clear();
        v.refresh_scene(false, cx);
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(vec![Reference::Body(body.clone())]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!((selected, look(cx)), ((true, true), (false, true)), "((tinted, outlined) selected, in Mirror's Entities)");
}

/// Live workflows 2, 11, 12 and 21 (qa FEEL-HELIX-FACE-PICKED-LOOK): a face in a dialog's field keeps its shading under
/// a light tint (TINT), its boundary orange; selected outside a dialog it takes the amber (no TINT).
#[gpui::test]
fn a_face_in_a_dialog_field_is_lightly_tinted(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "face-pick-tint");
    let look = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let id = v.built.as_ref().and_then(|b| b.picks.ids_for(&top).first().copied()).expect("the top face's pick");
            let st = v.viewport.read(cx).scene().states.get(id as usize).copied().unwrap_or(0);
            (st & noshape_render::state::SELECTED != 0, st & noshape_render::state::TINT != 0)
        })
    };
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = vec![top.clone()];
        v.refresh_scene(false, cx);
    }));
    draw(cx, window);
    let selected = look(cx);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection.clear();
        v.refresh_scene(false, cx);
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("cPlane", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(vec![top.clone()]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!((selected, look(cx)), ((true, false), (true, true)), "((selected, tinted) outside a dialog, in Plane's Entities)");
}

/// Live workflow 38 step 5 (qa FEEL-QUERY-PART-PICK-FILL): both overlapping parts in Boolean's Tools, the union
/// previewed: no face takes the part amber, the parts outlined.
#[gpui::test]
fn parts_in_booleans_tools_stay_untinted_under_the_preview(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "bool-tools-untinted", Some(starts["overlap"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    let bodies: Vec<Reference> = cx.update(|cx| view.read(cx).display.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("booleanBodies", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tools", noshape_model::ParamValue::Query(bodies), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let (amber, outlined) = cx.update(|cx| {
        let v = view.read(cx);
        let built = v.built.as_ref().expect("the scene");
        let s = v.viewport.read(cx).scene();
        let amber = v.display.bodies.iter().flat_map(|b| b.face_refs.iter()).flat_map(|f| built.picks.ids_for(f).iter().copied()).filter(|&id| s.states.get(id as usize).is_some_and(|st| st & noshape_render::state::BODY != 0)).count();
        (amber, s.body_outline)
    });
    assert_eq!((amber, outlined), (0, true), "(faces in the part amber, outlined)");
}

/// Live workflow 38 (qa SPLIT-KEEP-TOOLS-AUTO): std's splitEditLogic: one face picked as Split's tool ticks Keep tools
/// (else "Faces selected as split tools must be kept.").
#[gpui::test]
fn a_face_as_splits_tool_ticks_keep_tools(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "split-keep-tools");
    let body = cx.update(|cx| Reference::Body(view.read(cx).display.bodies[0].id.clone()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("splitPart", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("targets", noshape_model::ParamValue::Query(vec![body]), cx)));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tool", noshape_model::ParamValue::Query(vec![top]), cx)));
    let keep = |cx: &mut TestAppContext| cx.update(|cx| d.read(cx).feature.params.bool("keepTools"));
    for _ in 0..500 {
        if keep(cx) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
    }
    assert!(keep(cx), "Keep tools ticked by the face");
}

/// Live 1990 (3.18): a double-click on a shown sketch's line in the graphics doesn't open the sketch; the first click
/// selects the line, the second deselects it.
#[gpui::test]
fn a_double_click_on_a_sketch_line_does_not_open_the_sketch(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dblclick-sketch-line", Tool::Line);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 300.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && view.read(cx).display.sketches.first().is_some_and(|s| !s.curves.is_empty()));
    let pick = cx.update(|cx| {
        let v = view.read(cx);
        let sk = v.display.sketches.first().unwrap();
        let line = Reference::SketchEntity { sketch: sk.feature, entity: sk.curves[0].entity };
        v.built.as_ref().and_then(|b| b.picks.ids_for(&line).first().copied())
    });
    assert!(pick.is_some(), "the line is pickable");
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: DVec2::new(575., 300.), modifiers: Modifiers::default() }, w, cx);
        })).unwrap();
        draw(cx, window);
    }
    assert!(cx.update(|cx| view.read(cx).edit.is_none() && view.read(cx).selection.is_empty()));
}

/// MC-INFERENCE-HOVER (live behaviours 1327, psui/hole-mc-1851/4): in a Mate connector's Origin entity, the hovered
/// top face offers its inference points; with the pointer at a corner a click picks that corner, stored as live does
/// (the face, POINT, the vertex), so the connector sits at the corner with its Z the face normal.
#[gpui::test]
fn a_mate_connector_picked_at_a_hovered_faces_corner(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "mc-inference-corner");
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let corner = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let i = b.face_refs.iter().position(|r| *r == top).expect("the top face");
        let (first, count) = b.mesh.face_ranges[i];
        let p = b.mesh.indices[first as usize..(first + count) as usize].iter().map(|&k| b.mesh.positions[k as usize]).max_by(|a, c| (a[0] + a[1]).total_cmp(&(c[0] + c[1]))).unwrap();
        glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
    });
    // (Moved on the face: a pointer still where it came onto it takes the centroid.)
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.ui.hover_pick = Some(noshape_scene::builder::PickTarget { reference: top.clone(), kind: noshape_scene::builder::PickKind::Face, anchor: None });
        let at = v.viewport.read(cx).project(corner);
        for p in [at.map(|a| a - glam::DVec2::new(1.0, 1.0)), at] {
            v.ui.pointer = p;
            v.update_inference(false, w, cx);
        }
    }))
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).inference_choice().is_some());
    let chosen = cx.update(|cx| view.read(cx).inference_choice().map(|p| p.frame.origin)).unwrap();
    assert!(chosen.distance(corner) < 1e-6, "{chosen} for the corner {corner}");
    view.update(cx, |v, cx| v.pick(noshape_scene::builder::PickTarget { reference: top.clone(), kind: noshape_scene::builder::PickKind::Face, anchor: None }, cx));
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Mate connector dialog").dialog.clone());
    let (origin, inference, secondary) = cx.update(|cx| {
        let p = &dialog.read(cx).feature.params;
        (p.query("originQuery").to_vec(), p.enum_("entityInferenceType").to_string(), p.query("secondaryOriginQuery").to_vec())
    });
    assert_eq!((origin, inference.as_str()), (vec![top.clone()], "POINT"));
    assert!(matches!(secondary.as_slice(), [Reference::Vertex(_)]), "{secondary:?}");
    // Live fc-1120 (7): the chip names the vertex, the connector attached to its owner.
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !dialog.read(cx).feature.params.query("ownerPart").is_empty());
    let (chips, attach) = cx.update(|cx| {
        let d = dialog.read(cx);
        (d.chip_labels("originQuery"), d.feature.params.enum_("attachmentOption").to_string())
    });
    assert_eq!((chips, attach.as_str()), (vec!["Vertex of Extrude 1".to_string()], "TO_OWNER"), "(the origin's chip, Attachment)");
    // Live mc-infer-1122: after its one pick the feature infers no more (the face hovered again shows no points), and
    // the owner part is what the dialog shows lit (its #ffc04c outline).
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.ui.hover_pick = Some(noshape_scene::builder::PickTarget { reference: top.clone(), kind: noshape_scene::builder::PickKind::Face, anchor: None });
        v.update_inference(false, w, cx);
    }))
    .unwrap();
    let (applies, marks, active) = cx.update(|cx| {
        let v = view.read(cx);
        (v.inference_applies(cx), v.inference_marks().is_some(), dialog.read(cx).active_refs())
    });
    assert!(!applies && !marks, "inference after the pick: applies {applies}, marks {marks}");
    assert!(matches!(active.as_slice(), [Reference::Body(_)]), "the lit picks after the pick: {active:?} (live: the owner part)");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).display.connectors.is_empty());
    let (o, z) = cx.update(|cx| view.read(cx).display.connectors.first().map(|c| (c.origin, c.z))).unwrap();
    assert!(o.distance(corner) < 1e-6 && z.distance(glam::DVec3::Z) < 1e-9, "{o} {z}");
}

/// Live fc-1120 (8) (and psui 10-28 2.23): a part see-through by its appearance is hovered and clicked as any other;
/// with Alt the pick goes through it to the part behind.
#[gpui::test]
fn alt_picks_through_a_see_through_part(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-100, -100], [100, 100]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [20, 20]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "30 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_with(cx, "alt-through", |path| {
        let mut ctx = noshape_ops::Ctx::new();
        noshape_ops::ui_parity::build_start(&mut ctx, path, &start).unwrap();
        let op = noshape_ops::registry::by_tool_name("part_set_appearance").expect("part_set_appearance");
        noshape_ops::registry::run(&mut ctx, op, &serde_json::json!({ "parts": ["Part 2"], "color": "#e51919", "transparency": 0.5 })).unwrap();
        crate::session::Session::open(path).unwrap()
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2);
    // The tall part's top face and where its middle is on screen.
    let (tall, top, at) = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        v.display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).find_map(|b| {
            b.face_refs.iter().zip(&b.mesh.face_ranges).find_map(|(r, &(first, count))| {
                let idx = &b.mesh.indices[first as usize..(first + count) as usize];
                let c = idx.iter().map(|&k| { let q = b.mesh.positions[k as usize]; glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64) }).sum::<glam::DVec3>() / idx.len() as f64;
                ((c.z - 0.030).abs() < 1e-6).then(|| Some((b.id.clone(), r.clone(), vp.project(c)?))).flatten()
            })
        })
    }).expect("the tall part's top face on screen");
    assert!(cx.update(|cx| view.read(cx).display.body(&tall).is_some_and(|b| b.color[3] < 0.99)), "Part 2 see-through");
    let t = noshape_scene::builder::PickTarget { reference: top.clone(), kind: noshape_scene::builder::PickKind::Face, anchor: None };
    let through = |alt: bool, cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            v.pick_through_transparent(t.clone(), at, alt, cx).map(|p| (v.body_of(&p.reference) == Some(tall.clone()), p.kind))
        })
    };
    let hovered = |alt: bool, cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.ui.alt_held = alt;
            v.ui.pointer = Some(at);
            v.ui.hover_raw = Some(t.clone());
            v.rehover(cx);
            v.ui.hover_pick.as_ref().map(|p| v.body_of(&p.reference) == Some(tall.clone()))
        }))
    };
    use noshape_scene::builder::PickKind::Face;
    let got = (through(false, cx), hovered(false, cx), through(true, cx), hovered(true, cx));
    assert_eq!(got, (Some((true, Face)), Some(true), Some((false, Face)), Some(false)), "(click, hover; with Alt: click, hover) on the see-through part, true while it takes the pick");
}

/// Live fc-1120 (5): a new Fillet, Tangent propagation on, one edge of a tangent chain clicked: only that edge is picked
/// and listed; the chain shows in the preview alone (more faces than that edge's fillet), which Tangent propagation off
/// shrinks to the edge.
#[gpui::test]
fn a_fillet_lists_only_the_clicked_edge_of_a_tangent_chain(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 20]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [40, 20, 5]"], "radius": "5 mm" } },
    ] });
    let mut doc = None;
    let (window, view) = part_studio_with(cx, "fillet-chain", |path| {
        doc = Some(path.to_path_buf());
        noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), path, &start).unwrap();
        crate::session::Session::open(path).unwrap()
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let op = noshape_ops::registry::by_tool_name("query_entities").expect("query_entities");
    let got = noshape_ops::registry::run(&mut noshape_ops::Ctx::new(), op, &serde_json::json!({ "doc": doc.unwrap().to_str(), "kind": "edges", "at": [[20, 20, 10]] })).unwrap().value;
    let edge = got["edges"][0]["id"].as_str().and_then(noshape_ops::refs::parse_str).expect("the top edge along y = 20");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    view.update(cx, |v, cx| v.pick(noshape_scene::builder::PickTarget { reference: edge.clone(), kind: noshape_scene::builder::PickKind::Edge, anchor: None }, cx));
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Fillet dialog").dialog.clone());
    let faces = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.preview_before.is_some());
        cx.update(|cx| view.read(cx).display.bodies.iter().map(|b| b.face_refs.len()).sum::<usize>())
    };
    let chain = faces(cx);
    let listed = cx.update(|cx| (dialog.read(cx).feature.params.query("entities").to_vec(), dialog.read(cx).chip_labels("entities")));
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("tangentPropagation", noshape_model::params::ParamValue::Bool(false), cx)));
    let one = faces(cx);
    assert_eq!(listed, (vec![edge], vec!["Edge of Extrude 1".to_string()]), "(the picks, their chips)");
    assert!(chain > one, "the chain's fillet in the preview ({chain} faces), the edge's alone with Tangent propagation off ({one})");
}

/// Live 1987: a committed Hole's remembered values open the next new Hole; its Units / Style tabs (no units) in every
/// document, its diameter only in documents of the same length unit.
#[gpui::test]
fn remembered_hole_values_follow_the_document_units(cx: &mut TestAppContext) {
    let (_window, view, _top, _) = block_part(cx, "remembered-hole");
    let (mm, inch) = {
        let mm = noshape_units::UnitPrefs::default();
        let mut inch = mm;
        inch.length = noshape_units::LengthUnit::Inch;
        (mm, inch)
    };
    let mut hole = cx.update(|cx| view.read(cx).studio(cx).unwrap().new_feature("hole", &mm).unwrap());
    hole.params.set("styleV2", noshape_model::ParamValue::Enum("C_BORE".into()));
    hole.params.set("holeDiameterV3", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("7 mm")));
    view.update(cx, |v, _| v.remember_values(&hole, &mm));
    let reopened = |units: &noshape_units::UnitPrefs, cx: &mut TestAppContext| {
        let mut f = cx.update(|cx| view.read(cx).studio(cx).unwrap().new_feature("hole", units).unwrap());
        cx.update(|cx| view.read(cx).apply_remembered(&mut f, units));
        (f.params.enum_("styleV2").to_string(), f.params.expr("holeDiameterV3").map(|e| e.text.clone()).unwrap_or_default())
    };
    assert_eq!(reopened(&mm, cx), ("C_BORE".to_string(), "7 mm".to_string()));
    let (style, dia) = reopened(&inch, cx);
    assert_eq!(style, "C_BORE");
    assert_ne!(dia, "7 mm", "the mm diameter isn't an inch document's");
}

/// User P0 11-17 (live's answer, behaviours "feature dialogs remembering the previous value"): a value with a #variable
/// is never remembered, the earlier memory stays ("9 mm + #wall_thickness" opened red in a new document); plain values
/// and variable-free expressions are kept as typed; metric documents share one memory, inch ones another.
#[gpui::test]
fn a_remembered_value_never_carries_a_variable(cx: &mut TestAppContext) {
    let (_window, view) = part_studio(cx, "remembered-expression");
    let mm = noshape_units::UnitPrefs::default();
    let cm = noshape_units::UnitPrefs { length: noshape_units::LengthUnit::Centimeter, ..mm };
    let inch = noshape_units::UnitPrefs { length: noshape_units::LengthUnit::Inch, ..mm };
    let new_fillet = |units: &noshape_units::UnitPrefs, cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().new_feature("fillet", units).unwrap());
    let commit = |radius: &str, cx: &mut TestAppContext| {
        let mut f = new_fillet(&mm, cx);
        f.params.set("radius", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(radius)));
        view.update(cx, |v, _| v.remember_values(&f, &mm));
    };
    let opens = |units: &noshape_units::UnitPrefs, cx: &mut TestAppContext| {
        let mut g = new_fillet(units, cx);
        cx.update(|cx| view.read(cx).apply_remembered(&mut g, units));
        g.params.expr("radius").map(|e| e.text.clone()).unwrap()
    };
    let default = opens(&mm, cx);
    // A store an older build wrote (lengths per unit, "length:Millimeter"): a #variable in it reads as nothing, the
    // default opens; a plain value is the metric memory (in a cm document too), not the inch one.
    let older = |radius: &str, cx: &mut TestAppContext| {
        view.update(cx, |v, _| {
            let old: noshape_model::params::ParamValues = noshape_model::params::ParamValues([("radius".to_string(), noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(radius)))].into_iter().collect());
            v.ui.remembered.insert("fillet".into(), [("length:Millimeter".to_string(), old.0.into_iter().collect())].into_iter().collect());
        })
    };
    older("9 mm + #wall_thickness", cx);
    assert_eq!(opens(&mm, cx), default, "a stored value with a variable is ignored");
    older("3 mm", cx);
    assert_eq!((opens(&mm, cx), opens(&cm, cx)), ("3 mm".to_string(), "3 mm".to_string()), "an older store's mm memory is the metric one");
    assert_ne!(opens(&inch, cx), "3 mm", "not the inch one");
    view.update(cx, |v, _| v.ui.remembered.clear());
    commit("9 mm + #wall_thickness", cx);
    assert_eq!(opens(&mm, cx), default, "nothing with a variable is remembered");
    commit("1 mm + 1 mm", cx);
    assert_eq!(opens(&mm, cx), "1 mm + 1 mm", "a variable-free expression as typed");
    commit("2 mm + #v", cx);
    assert_eq!(opens(&mm, cx), "1 mm + 1 mm", "the earlier memory stays");
    assert_eq!(opens(&cm, cx), "1 mm + 1 mm", "one memory for metric documents");
    assert_ne!(opens(&inch, cx), "1 mm + 1 mm", "inch documents keep their own");
}

/// User P0 11-17 (live, "feature dialogs remembering the previous value"): a Fillet carries its Radius and Measurement to
/// the next one, not Tangent propagation or Asymmetric; an Extrude's Depth is never remembered (25 mm again); a
/// cancelled dialog leaves the memory as it was (only ✓ writes it).
#[gpui::test]
fn only_radius_and_measurement_carry_and_a_cancel_remembers_nothing(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "remembered-which");
    let mm = noshape_units::UnitPrefs::default();
    let new = |ty: &str, cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().new_feature(ty, &mm).unwrap());
    let opens = |ty: &str, cx: &mut TestAppContext| {
        let mut f = new(ty, cx);
        cx.update(|cx| view.read(cx).apply_remembered(&mut f, &mm));
        f
    };
    view.update(cx, |v, _| v.ui.remembered.clear());
    let defaults = (opens("fillet", cx), opens("extrude", cx));
    let mut f = new("fillet", cx);
    f.params.set("radius", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("3.5 mm")));
    f.params.set("blendControlType", noshape_model::ParamValue::Enum("WIDTH".into()));
    f.params.set("tangentPropagation", noshape_model::ParamValue::Bool(false));
    f.params.set("isAsymmetric", noshape_model::ParamValue::Bool(true));
    let mut e = new("extrude", cx);
    e.params.set("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("7 mm")));
    view.update(cx, |v, _| {
        v.remember_values(&f, &mm);
        v.remember_values(&e, &mm);
    });
    let fillet = opens("fillet", cx);
    let carried = (fillet.params.expr("radius").map(|x| x.text.clone()), fillet.params.enum_("blendControlType").to_string(), fillet.params.bool("tangentPropagation"), fillet.params.bool("isAsymmetric"));
    let default_tangent = defaults.0.params.bool("tangentPropagation");
    assert_eq!(carried, (Some("3.5 mm".to_string()), "WIDTH".to_string(), default_tangent, false), "(Radius, Measurement, Tangent propagation, Asymmetric) on the next Fillet");
    let depth = |f: &noshape_model::partstudio::Feature| f.params.expr("depth").map(|x| x.text.clone());
    assert_eq!(depth(&opens("extrude", cx)), depth(&defaults.1), "an Extrude's Depth isn't remembered");
    // A Fillet opened, its Radius typed, then cancelled: the next one opens with the committed 3.5 mm.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Fillet dialog");
    dialog.update(cx, |d, _| d.feature.params.set("radius", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("4 mm"))));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    assert_eq!(opens("fillet", cx).params.expr("radius").map(|x| x.text.clone()), Some("3.5 mm".to_string()), "a cancelled dialog isn't remembered");
    // A Fillet committed with nothing to fillet (it fails): its 6 mm is remembered all the same.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Fillet dialog");
    dialog.update(cx, |d, cx| d.set_value("radius", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("6 mm")), cx));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let failed = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().any(|f| f.type_id == "fillet"));
    assert!(failed, "the failing Fillet committed");
    assert_eq!(opens("fillet", cx).params.expr("radius").map(|x| x.text.clone()), Some("6 mm".to_string()), "a committed Fillet that fails is remembered");
}

/// Commits a new `ty` dialog with `id` set to `text` (nothing selected, so the feature fails) and returns what the next
/// one opens with.
fn commit_then_reopen(cx: &mut TestAppContext, name: &str, ty: &str, id: &str, text: &str) -> Option<String> {
    let set = [(id, noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(text)))];
    commit_then_reopen_with(cx, name, ty, &set).expr(id).map(|x| x.text.clone())
}

/// A new `ty` committed with ✓ after `set`, then the next new `ty`'s values as its dialog opens them.
fn commit_then_reopen_with(cx: &mut TestAppContext, name: &str, ty: &str, set: &[(&str, noshape_model::ParamValue)]) -> noshape_model::params::ParamValues {
    let (window, view) = part_studio(cx, name);
    let mm = noshape_units::UnitPrefs::default();
    view.update(cx, |v, _| v.ui.remembered.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(ty, w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the dialog");
    for (id, v) in set {
        dialog.update(cx, |d, cx| d.set_value(id, v.clone(), cx));
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert!(cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().any(|f| f.type_id == ty)), "the failing {ty} committed");
    let mut f = cx.update(|cx| view.read(cx).studio(cx).unwrap().new_feature(ty, &mm).unwrap());
    cx.update(|cx| view.read(cx).apply_remembered(&mut f, &mm));
    f.params
}

/// Live (live2 field-defaults-1209, B561): Chamfer opens with the Distance last committed with ✓ (kept per user).
#[gpui::test]
fn a_chamfer_opens_with_the_last_committed_distance(cx: &mut TestAppContext) {
    assert_eq!(commit_then_reopen(cx, "remembered-chamfer", "chamfer", "width", "1 mm"), Some("1 mm".to_string()));
}

/// Live (live2 field-defaults-1209, B561): Draft opens with the Draft angle last committed with ✓, an errored Draft's too.
#[gpui::test]
fn a_draft_opens_with_the_last_committed_angle_even_an_errored_one(cx: &mut TestAppContext) {
    assert_eq!(commit_then_reopen(cx, "remembered-draft", "draft", "angle", "6 deg"), Some("6 deg".to_string()));
}

/// Live B565 (live2 remembered-values survey 12-09): Offset surface opens with the Offset last committed.
#[gpui::test]
fn an_offset_surface_opens_with_the_last_committed_offset(cx: &mut TestAppContext) {
    assert_eq!(commit_then_reopen(cx, "remembered-offset", "offsetSurface", "offset", "1.7 mm"), Some("1.7 mm".to_string()));
}

/// Live B565: Face blend opens with the Radius last committed.
#[gpui::test]
fn a_face_blend_opens_with_the_last_committed_radius(cx: &mut TestAppContext) {
    assert_eq!(commit_then_reopen(cx, "remembered-face-blend", "faceBlend", "radius", "2.6 mm"), Some("2.6 mm".to_string()));
}

/// Live B565: Hole opens with the last committed standard and style (Inch, Counterbore).
#[gpui::test]
fn a_hole_opens_with_the_last_committed_standard_and_style(cx: &mut TestAppContext) {
    use noshape_model::ParamValue::Enum;
    let got = commit_then_reopen_with(cx, "remembered-hole", "hole", &[("unitsSystem", Enum("INCH".into())), ("styleV2", Enum("C_BORE".into()))]);
    assert!(got.is("unitsSystem", "INCH") && got.is("styleV2", "C_BORE"), "{got:?}");
}

/// Live B565: Sweep opens with the last committed Creation type and Profile control, even an errored Sweep's.
#[gpui::test]
fn a_sweep_opens_with_the_last_committed_type_and_profile_control(cx: &mut TestAppContext) {
    use noshape_model::ParamValue::Enum;
    let got = commit_then_reopen_with(cx, "remembered-sweep", "sweep", &[("bodyType", Enum("SURFACE".into())), ("profileControl", Enum("KEEP_ORIENTATION".into()))]);
    assert!(got.is("bodyType", "SURFACE") && got.is("profileControl", "KEEP_ORIENTATION"), "{got:?}");
}

/// Live B565: Boolean opens with Keep tools as last committed.
#[gpui::test]
fn a_boolean_opens_with_the_last_committed_keep_tools(cx: &mut TestAppContext) {
    let got = commit_then_reopen_with(cx, "remembered-boolean", "booleanBodies", &[("keepTools", noshape_model::ParamValue::Bool(true))]);
    assert!(got.bool("keepTools"));
}

/// Live B565: Extrude's depth and Shell's thickness are not remembered (each opens with its default again); nor are Revolve,
/// Thicken, the patterns, Plane, Move face, Rib or Helix (no std REMEMBER_PREVIOUS_VALUE hint on their fields).
#[gpui::test]
fn extrude_depth_and_shell_thickness_open_with_their_defaults(cx: &mut TestAppContext) {
    assert_ne!(commit_then_reopen(cx, "remembered-extrude", "extrude", "depth", "17 mm"), Some("17 mm".to_string()));
    assert_ne!(commit_then_reopen(cx, "remembered-shell", "shell", "thickness", "3.3 mm"), Some("3.3 mm".to_string()));
}

/// A view with a cached slice holding a nested cached row, and a focusable element outside both: counts their renders.
struct CacheHost {
    renders: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<&'static str, usize>>>,
    list: Option<Entity<crate::cached_slice::Slice<CacheHost>>>,
    row: Option<Entity<crate::cached_slice::Slice<CacheHost>>>,
    /// What the list shows ([`crate::cached_slice::Slice::keyed`]).
    version: u64,
    other: gpui_kit::FocusHandle,
}

impl Render for CacheHost {
    fn render(&mut self, _: &mut Window, cx: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        use crate::cached_slice::Slice;
        let me = cx.entity();
        let bump = |r: &std::rc::Rc<std::cell::RefCell<std::collections::HashMap<&'static str, usize>>>, k| *r.borrow_mut().entry(k).or_default() += 1;
        bump(&self.renders, "host");
        if self.row.is_none() {
            self.row = Some(Slice::unobserved(&me, move |this: &mut Self, _, _| {
                bump(&this.renders, "row");
                div().size_full().debug_selector(|| "cached-row".into()).child("row").into_any_element()
            }, cx));
            self.list = Some(Slice::new(&me, move |this: &mut Self, _, _| {
                bump(&this.renders, "list");
                let row = this.row.clone().unwrap().cached(gpui_kit::StyleRefinement::default().w_full().h(px(20.)).flex_none());
                div().size_full().flex().flex_col().child(div().h(px(30.)).flex_none()).child(row).into_any_element()
            }, cx));
            Slice::keyed(self.list.as_ref().unwrap(), |this: &Self, _| this.version, cx);
        }
        // Read, so the window keeps tracking them (the app's slices are made inside a cached view's render).
        for e in [&self.list, &self.row].into_iter().flatten() {
            e.read(cx);
        }
        let style = || gpui_kit::StyleRefinement::default().w_full().h(px(100.)).flex_none();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.list.clone().unwrap().cached(style()))
            .child(div().id("other").track_focus(&self.other).size(px(10.)))
    }
}

/// GPUI's view cache (vendor gpui-pre NOSHAPE PATCHes, agent psui): a cached row nested in a cached list stays cached
/// when the list is redrawn the frame after one that reused the list whole, and a focus change elsewhere redraws
/// neither (upstream refreshed the whole window: a Part Studio's ~70 cached rows drawn again on every dialog open
/// and close). The reused row is painted where it was.
#[gpui::test]
fn cached_views_survive_a_reused_parent_and_a_focus_change(cx: &mut TestAppContext) {
    let renders: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<&'static str, usize>>> = Default::default();
    let r2 = renders.clone();
    let window = cx.add_window(move |_, cx| CacheHost { renders: r2, list: None, row: None, version: 0, other: cx.focus_handle() });
    let any: AnyWindowHandle = window.into();
    let count = |k: &str| renders.borrow().get(k).copied().unwrap_or(0);
    // Settle: the first frames, and the list's key read on its first parent notify.
    draw(cx, any);
    window.update(cx, |_, _, cx| cx.notify()).unwrap();
    draw(cx, any);
    let row_at = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(any, cx).debug_bounds("cached-row");
    let first = row_at(cx).expect("the row is painted");
    let (list0, row0) = (count("list"), count("row"));
    // The host redraws, reusing the list (and the row in it) whole.
    window.update(cx, |_, _, cx| cx.notify()).unwrap();
    draw(cx, any);
    assert_eq!((count("list") - list0, count("row") - row0), (0, 0), "the list is reused");
    // What the list shows changes: it is drawn again, the row (not dirty) reused.
    window.update(cx, |h, _, cx| {
        h.version += 1;
        cx.notify();
    })
    .unwrap();
    draw(cx, any);
    assert_eq!((count("list") - list0, count("row") - row0), (1, 0), "the row stays cached under its redrawn list");
    assert_eq!(row_at(cx), Some(first), "and is painted in place");
    // Focus moves to an element outside the slices.
    window.update(cx, |h, w, cx| w.focus(&h.other.clone(), cx)).unwrap();
    draw(cx, any);
    assert_eq!((count("list") - list0, count("row") - row0), (1, 0), "a focus change elsewhere redraws no cached view");
    assert_eq!(row_at(cx), Some(first));
}

/// A dialog's preview builds its scene off the UI thread (`apply_display_async`): it lands once built, and never
/// over a display applied after it.
#[gpui::test]
fn a_background_scene_build_never_lands_over_a_newer_display(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "scene-async");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let full = cx.update(|cx| view.read(cx).display.clone());
    let empty = std::sync::Arc::new(noshape_model::display::StudioDisplay::defaults());
    let top_picks = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).built.as_ref().map_or(0, |b| b.picks.ids_for(&top).len()));
    assert_eq!(top_picks(cx), 1);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.apply_display_async(empty.clone(), w, cx);
            v.apply_display(full.clone(), w, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(top_picks(cx), 1, "the older build was dropped");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.apply_display_async(empty.clone(), w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(top_picks(cx), 0, "a build alone lands");
}

/// Opening a select changes nothing outside its list (live: the Configurations box's Size select keeps its field at
/// [74,112,161,26] and the panel unmoved while open; the field shows the empty search input): the box, its title and
/// buttons, the field and the feature list keep their bounds.
#[gpui::test]
fn opening_the_configuration_select_moves_nothing(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "cfg-select", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    view.update(cx, |v, cx| v.add_config_input("List", cx));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let (input, select) = cx.update(|cx| {
        let v = view.read(cx);
        let (id, (s, _)) = v.ui.cfg_selects.iter().next().expect("the List input's select");
        (id.clone(), s.clone())
    });
    let names = ["cfg-box", "cfgbox-title", "cfgbox-split", "feature-list"];
    let field = format!("os-select:cfgsel-{input}");
    let bounds = |cx: &mut TestAppContext| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let mut all: Vec<(String, Option<Bounds<gpui_kit::Pixels>>)> = names.iter().map(|n| (n.to_string(), vcx.debug_bounds(n))).collect();
        all.push((field.clone(), vcx.debug_bounds(Box::leak(field.clone().into_boxed_str()))));
        all
    };
    let closed = bounds(cx);
    assert!(closed.iter().all(|(_, b)| b.is_some()), "{closed:?}");
    let at = closed.last().unwrap().1.unwrap().center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| select.read(cx).is_open()), "the list opened");
    let open = bounds(cx);
    for ((name, a), (_, b)) in closed.iter().zip(&open) {
        assert_eq!(a, b, "{name} moved when the select opened");
    }
}

/// Live2 ps-feel2-1118 (cfg): the feature list's configuration box takes Down + Return: the next row becomes the
/// configuration, the box closes, the feature list stays as it was.
#[gpui::test]
fn the_configuration_box_switches_by_down_and_return(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "cfg-switch-keys", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
            });
            input
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let rows: Vec<String> = cx.update(|cx| match view.read(cx).studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input)).map(|i| i.kind.clone()) {
        Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
        _ => Vec::new(),
    });
    let features = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map(|s| s.features.iter().map(|f| f.name.clone()).collect::<Vec<_>>()));
    let before = features(cx);
    let select = cx.update(|cx| view.read(cx).ui.cfg_selects.get(&input).map(|(s, _)| s.clone()).expect("the box"));
    let field = format!("os-select:cfgsel-{input}");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(field.into_boxed_str())).expect("the box drawn").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| select.read(cx).is_open()), "the list opened");
    keys(cx, window, &["down", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let now = cx.update(|cx| view.read(cx).config_values.0.get(&input).cloned());
    assert_eq!((now.as_deref(), cx.update(|cx| select.read(cx).is_open())), (rows.get(1).map(String::as_str), false), "(the configuration, the box open)");
    assert_eq!(features(cx), before, "the feature list as it was");
}

/// Live cf137-switch-dialog-open s26: a configuration picked with Extrude 1's dialog open keeps the keyboard on the
/// box's list (its empty focusser, "other"), not the dialog's selection field.
#[gpui::test]
fn a_configuration_pick_keeps_the_keyboard_with_a_dialog_open(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "cfg-switch-dialog", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
            });
            input
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let extrude = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1"));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(extrude, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"]["kind"].clone()).unwrap();
    assert_eq!(focus(cx), "field", "the dialog's selection field on opening");
    let field = format!("os-select:cfgsel-{input}");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(field.into_boxed_str())).expect("the box drawn").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["down", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(focus(cx), "other", "the box's list keeps the keyboard");
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the dialog stays open");
}

/// Live config-undo-1129 (CONFIG-SWITCH-UNDO-STEP): a configuration switch is an undo step but no document change.
/// Undo and Redo keys right after the pick do nothing (the select keeps the keyboard); once the focus is elsewhere
/// Undo shows the previous configuration and Redo this one again, and two switches take two Undos.
#[gpui::test]
fn a_configuration_switch_is_an_undo_step_once_the_select_lets_go(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "cfg-switch-undo", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
            });
            input
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let rows: Vec<String> = cx.update(|cx| match view.read(cx).studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input)).map(|i| i.kind.clone()) {
        Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
        _ => Vec::new(),
    });
    let (first, second) = (rows[0].clone(), rows[1].clone());
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let history = |cx: &mut TestAppContext| cx.update(|cx| doc.read(cx).session.undo_tops());
    let at_start = history(cx);
    // (the configuration shown, Undo, Redo)
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| (view.read(cx).config_values.0.get(&input).cloned().unwrap_or_else(|| first.clone()), doc.read(cx).can_undo(), doc.read(cx).can_redo()))
    };
    let select = cx.update(|cx| view.read(cx).ui.cfg_selects.get(&input).map(|(s, _)| s.clone()).expect("the box"));
    let field = format!("os-select:cfgsel-{input}");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(field.into_boxed_str())).expect("the box drawn").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["down", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update_window(window, |_, w, cx| select.read(cx).has_focus(w)).unwrap(), "the select keeps the keyboard after the pick");
    assert_eq!(state(cx), (second.clone(), true, false), "switched: Undo on");
    keys(cx, window, &["secondary-z"]);
    keys(cx, window, &["ctrl-y"]);
    assert_eq!(state(cx), (second.clone(), true, false), "Undo and Redo keys on the select change nothing");
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(state(cx).0, first, "Undo shows the previous configuration");
    assert!(state(cx).2, "Redo on after the Undo");
    keys(cx, window, &["ctrl-y"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(state(cx), (second.clone(), true, false), "Redo shows the switch again");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_config_value(&input, first.clone(), w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    keys(cx, window, &["secondary-z"]);
    assert_eq!(state(cx), (second.clone(), true, true), "the second switch's Undo: back to the first switch");
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(state(cx).0, first, "the first switch's Undo: back to the start");
    assert_eq!(history(cx), at_start, "no document change: the history's top is the start's");
}

/// Cached list rows span the list (the hover highlight from edge to edge), with the eye at the row's right end
/// (live): a part row was sized to its content, the eye right after the name.
#[gpui::test]
fn list_rows_span_the_list_with_the_eye_at_the_right(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "row-width", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let (part, sketch) = cx.update(|cx| {
        let v = view.read(cx);
        (v.display.bodies[0].id.clone(), v.studio(cx).unwrap().features.iter().find(|f| f.type_id == "sketch").unwrap().id)
    });
    assert!(cx.update(|cx| view.read(cx).part_row_cache.contains_key(&part)), "the part row is cached");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut at = |s: String| vcx.debug_bounds(Box::leak(s.into_boxed_str())).unwrap_or_else(|| panic!("no bounds"));
    let list = at("feature-list".into());
    let (part_row, part_eye) = (at(format!("part-row-{part}")), at(format!("part-eye-{part}")));
    let (sketch_row, sketch_eye) = (at(format!("feature-row-{sketch:?}")), at(format!("feat-eye-{sketch:?}")));
    for (name, row, eye) in [("part", part_row, part_eye), ("sketch", sketch_row, sketch_eye)] {
        assert!((row.left() - list.left()).abs() < px(1.) && (row.right() - list.right()).abs() < px(20.), "{name} row {row:?} spans the list {list:?}");
        assert!(row.right() - eye.right() < px(20.), "{name} eye {eye:?} at the right of {row:?}");
    }
}

/// The Export dialog of a test window: `open` it, `press` an element by id, `pick` a list's option as the user does
/// (open the list, click the option).
struct ExportDialog {
    window: AnyWindowHandle,
    exported: std::rc::Rc<std::cell::RefCell<Vec<noshape_ops::export::ExportSettings>>>,
}

/// The export options a test remembers, in its own scratch file: one run's test binaries share the settings directory
/// (a parallel test's export or an agent API export would change them under it).
struct OwnExportPrefs(std::path::PathBuf);

impl OwnExportPrefs {
    fn new(test: &str) -> Self {
        let p = std::env::temp_dir().join(format!("psui-export-prefs-{test}-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&p);
        noshape_ops::export::SolidExportPrefs::use_file(Some(p.clone()));
        Self(p)
    }
}

impl Drop for OwnExportPrefs {
    fn drop(&mut self) {
        noshape_ops::export::SolidExportPrefs::use_file(None);
        let _ = std::fs::remove_file(&self.0);
    }
}

impl ExportDialog {
    fn open(&self, cx: &mut TestAppContext, assembly: bool) {
        let exported = self.exported.clone();
        let run: super::super::export::RunExport = std::rc::Rc::new(move |s, _, _, _| exported.borrow_mut().push(s));
        cx.update_window(self.window, |_, w, cx| super::super::export::open_export_modal("Part Studio 1".into(), assembly, run, w, cx)).unwrap();
        draw(cx, self.window);
    }

    fn bounds(&self, cx: &mut TestAppContext, id: &'static str) -> Option<Bounds<gpui_kit::Pixels>> {
        gpui_kit::VisualTestContext::from_window(self.window, cx).debug_bounds(id)
    }

    fn press(&self, cx: &mut TestAppContext, id: &'static str) {
        let mut vcx = gpui_kit::VisualTestContext::from_window(self.window, cx);
        let b = vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
        vcx.simulate_click(b.center(), Modifiers::default());
        draw(cx, self.window);
    }

    fn pick(&self, cx: &mut TestAppContext, id: &'static str, label: &str) {
        self.press(cx, id);
        let rows = cx.update(|cx| crate::os_menu::open_labels(cx));
        assert!(rows.iter().any(|r| r == label), "{label} in {id}'s {rows:?}");
        self.press(cx, Box::leak(format!("menu:{label}").into_boxed_str()));
        assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "{label} picked");
    }

    /// Export with what the dialog shows: the settings it exported with.
    fn export(&self, cx: &mut TestAppContext) -> noshape_ops::export::ExportSettings {
        self.press(cx, "modal-ok");
        self.exported.borrow_mut().pop().expect("Export ran")
    }
}

/// Live dx/maker-io-1125 (EXPORT-MULTI-ROW-INDIVIDUAL): one part row's Export has no "Export unique parts as
/// individual files"; two rows' has it, as the tab's.
#[gpui::test]
fn two_part_rows_export_offers_individual_files(cx: &mut TestAppContext) {
    let _prefs = OwnExportPrefs::new("multi-row");
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [20, 10]] }, { "corner_rectangle": [[30, 0], [50, 10]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0", "Sketch 1 region 1"], "depth": "5 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "export-multi-row", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() >= 2 && !view.read(cx).ui_busy());
    let bodies: Vec<noshape_model::BodyId> = cx.update(|cx| view.read(cx).display.bodies.iter().map(|b| b.id.clone()).collect());
    let mut shown = Vec::new();
    for n in [1, 2] {
        let some = bodies[..n].to_vec();
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_part_export(some, w, cx))).unwrap();
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        shown.push(vcx.debug_bounds("ex-individual").is_some());
        let cancel = vcx.debug_bounds("modal-cancel").expect("Cancel");
        vcx.simulate_click(cancel.center(), Modifiers::default());
        draw(cx, window);
    }
    assert_eq!(shown, [false, true], "the box with one row, with two");
}

/// Live (the client's saveExportOptions / getExportSolidOptions, user setting exportSolidOptions): Export opens on the
/// last export's format and options, each format keeping its own (STEP's version stays across a switch to Parasolid
/// and back, Parasolid's is still the latest); Cancel keeps nothing.
#[gpui::test]
fn export_dialog_opens_with_the_last_exports_choices(cx: &mut TestAppContext) {
    use noshape_ops::export::PartFormat;
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }
    cx.update(gpui_kit::init);
    crate::part_studio_hooks::register_for_tests();
    // The app's window layers: dialogs and the lists opened from them.
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) })), ..Default::default() };
    let (window, _) = cx.update(|cx| crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Page))).unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let _prefs = OwnExportPrefs::new("last-choices");
    let d = ExportDialog { window, exported: Default::default() };
    d.open(cx, false);
    let first = d.export(cx);
    // (The units held are STEP's, unseen until its custom units are ticked: Centimeter, live qexport.)
    assert_eq!((first.format, first.latest, first.resolution, first.units), (PartFormat::Parasolid, true, 1, 0), "live's first Export: Parasolid, latest version");

    d.open(cx, false);
    d.pick(cx, "ex-format", "STEP");
    let tops: Vec<f32> = ["ex-latest", "ex-custom-units", "ex-tol", "ex-mbd", "ex-individual", "ex-hidden"].into_iter().map(|id| f32::from(d.bounds(cx, id).unwrap_or_else(|| panic!("no {id}")).origin.y)).collect();
    let gaps: Vec<f32> = [(0, 1), (1, 2), (2, 3), (4, 5)].into_iter().map(|(a, b)| tops[b] - tops[a]).collect();
    assert_eq!(gaps, vec![31., 31., 31., 39.], "STEP's checkboxes under Version 31 px apart, under Options 39 (live wf39)");
    d.press(cx, "ex-tol");
    d.press(cx, "ex-latest");
    d.pick(cx, "ex-version", "AP214");
    assert!(d.bounds(cx, "ex-tol").is_none(), "AP242 only (live 2035)");
    d.press(cx, "ex-yup");
    d.pick(cx, "ex-format", "PARASOLID");
    d.pick(cx, "ex-format", "STEP");
    let step = d.export(cx);
    assert_eq!((step.format, step.version, step.latest, step.derived_tolerances, step.y_up), (PartFormat::Step, 1, false, true, true), "STEP's own choices kept across the switch");

    d.open(cx, false);
    let again = d.export(cx);
    assert_eq!((again.format, again.version, again.latest, again.derived_tolerances, again.y_up), (PartFormat::Step, 1, false, true, true), "reopened on STEP AP214 with its options");
    d.open(cx, false);
    d.press(cx, "ex-latest");
    d.press(cx, "ex-latest");
    let unticked = d.export(cx);
    assert_eq!((unticked.version, unticked.latest), (0, false), "ticking Use latest version shows AP242, unticking keeps it (live exp44-step-part-latest s10, export-step-version-ap214 s4)");

    d.open(cx, false);
    d.pick(cx, "ex-format", "PARASOLID");
    let parasolid = d.export(cx);
    assert!(parasolid.latest && parasolid.y_up, "Parasolid keeps its own version, Y up is shared");

    d.open(cx, false);
    d.pick(cx, "ex-format", "STL");
    d.press(cx, "ex-yup");
    d.press(cx, "modal-cancel");
    assert!(d.exported.borrow().is_empty(), "Cancel exports nothing");
    d.open(cx, false);
    let after_cancel = d.export(cx);
    assert_eq!((after_cancel.format, after_cancel.y_up), (PartFormat::Parasolid, true), "Cancel saved nothing");

    // The Assembly Export shares them: Parasolid, Y up.
    d.open(cx, true);
    let asm = d.export(cx);
    assert_eq!((asm.format, asm.y_up), (PartFormat::Parasolid, true));
}

/// qa EXPORT-ASM-STEP-MBD-FIELDS (behaviours "Part Studio / Assembly › Export…": "(Part Studio only)", live
/// hobbyist-1125 Hinge 68): an Assembly's STEP export has no derived tolerances or MBD text height boxes.
#[gpui::test]
fn an_assembly_step_export_has_no_mbd_fields(cx: &mut TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }
    cx.update(gpui_kit::init);
    crate::part_studio_hooks::register_for_tests();
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) })), ..Default::default() };
    let (window, _) = cx.update(|cx| crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Page))).unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let _prefs = OwnExportPrefs::new("asm-step-mbd");
    let d = ExportDialog { window, exported: Default::default() };
    for assembly in [false, true] {
        d.open(cx, assembly);
        d.pick(cx, "ex-format", "STEP");
        assert!(d.bounds(cx, "ex-latest").is_some(), "STEP's version rows");
        for id in ["ex-tol", "ex-mbd"] {
            assert_eq!(d.bounds(cx, id).is_some(), !assembly, "{id} in a Part Studio's STEP only (assembly: {assembly})");
        }
        d.export(cx);
    }
}

/// Live import-export-1118: the Export dialog opens with the focus on the dialog, not in File name (a key typed
/// changes no name); Esc closes it and exports nothing; Enter in File name exports at once, with the name typed.
#[gpui::test]
fn export_dialog_keys_as_live(cx: &mut TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }
    cx.update(gpui_kit::init);
    crate::part_studio_hooks::register_for_tests();
    let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) })), ..Default::default() };
    let (window, _) = cx.update(|cx| crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Page))).unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    let _prefs = OwnExportPrefs::new("keys");
    let names = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let open = |cx: &mut TestAppContext| {
        let names = names.clone();
        let run: super::super::export::RunExport = std::rc::Rc::new(move |_, name, _, _| names.borrow_mut().push(name));
        cx.update_window(window, |_, w, cx| super::super::export::open_export_modal("Part Studio 1".into(), false, run, w, cx)).unwrap();
        draw(cx, window);
    };
    let shown = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::has_active_dialog(w, cx)).unwrap();
    open(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("x");
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let ok = vcx.debug_bounds("modal-ok").expect("Export");
    vcx.simulate_click(ok.center(), Modifiers::default());
    draw(cx, window);
    cx.run_until_parked();
    assert_eq!(names.borrow_mut().drain(..).collect::<Vec<_>>(), ["Part Studio 1".to_string()], "the key typed on opening went to no field");
    open(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert!(!shown(cx) && names.borrow().is_empty(), "Esc closed the dialog, nothing exported");
    open(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let field = vcx.debug_bounds("ex-file").expect("File name");
    vcx.simulate_click(field.center(), Modifiers::default());
    vcx.simulate_keystrokes("end 2 enter");
    draw(cx, window);
    assert!(!shown(cx), "Enter in File name closed the dialog");
    cx.run_until_parked();
    assert_eq!(names.borrow().as_slice(), ["Part Studio 12".to_string()], "exported at once, with the name typed");
    // Live mistake-export-file-name-blank s8: the click that focuses File name leaves the caret where it lands (past
    // the text's end), so a key goes after the name.
    open(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let field = vcx.debug_bounds("ex-file").expect("File name");
    vcx.simulate_click(field.center(), Modifiers::default());
    vcx.simulate_keystrokes("3 enter");
    draw(cx, window);
    cx.run_until_parked();
    assert_eq!(names.borrow().last().map(String::as_str), Some("Part Studio 13"), "the click placed the caret");
}

/// Opening a feature's dialog redraws only its toolbar button (now active); the other tools keep their cached views
/// (the whole toolbar was drawn again: ~6-10 ms of the open's frame on a big studio).
#[gpui::test]
fn opening_a_dialog_redraws_only_its_toolbar_button(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "tool-cache");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let buttons = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).tool_cache.iter().map(|(id, (k, e))| (*id, (*k, e.entity_id()))).collect::<std::collections::HashMap<_, _>>());
    let before = buttons(cx);
    assert!(before.contains_key("extrude") && before.contains_key("revolve"), "{:?}", before.keys());
    assert_eq!(before["extrude"].0, (false, false));
    view.update(cx, |v, _| v.selection = vec![top.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let after = buttons(cx);
    assert_eq!(after["extrude"].0, (true, false), "the open tool shows active");
    assert_ne!(after["extrude"].1, before["extrude"].1, "and is drawn again");
    assert_eq!(after["revolve"], before["revolve"], "another tool keeps its cached view");
}

/// User P1 (11-05): the public Displacement map (a custom feature with editing logic; its preview a sheet beside the
/// part, "Surfaces (1)") on a cylinder, its preview listed, a value changed and Esc before the new preview and the
/// editing logic are in: the model before the dialog at once (no sheet listed, no spinner), and so it stays once the
/// cancelled work's results arrive.
#[gpui::test]
fn cancel_a_displacement_map_after_its_preview_is_listed(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "cancel-displacement");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    let cylinder = r#"FeatureScript 3044;
import(path : "onshape/std/common.fs", version : "3044.0");
annotation { "Feature Type Name" : "Test cylinder" }
export const testCylinder = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCylinder(context, id + "c", { "bottomCenter" : vector(0, 0, 0) * meter, "topCenter" : vector(0, 0, 60) * millimeter, "radius" : 25 * millimeter });
    });
"#;
    let csv: String = (0..24).map(|i| (0..24).map(|j| format!("{}", ((((i + 2 * j) as f64) * 0.7).sin() * 127.5 + 127.5).round() as i32)).collect::<Vec<_>>().join(",") + "\n").collect();
    let (disp, table) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            let units = v.doc.read(cx).session.doc.settings.units;
            let mut ids = None;
            v.doc.update(cx, |doc, cx| {
                doc.edit_document("Add tabs", cx, |d| {
                    let disp = d.add_tab("Displacement map", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(include_str!("../../../model/tests/fs/displacement_map.fs"))));
                    let cyl = d.add_tab("Cylinder", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(cylinder)));
                    let table = d.add_tab("leather.csv", noshape_model::TabContent::File(noshape_model::file_tab::FileTab::new("leather.csv", csv.as_bytes(), 0)));
                    ids = Some((disp, cyl, table));
                });
                let (_, cyl, _) = ids.expect("the tabs");
                // The Feature Studios compiled: their feature types known.
                let _ = doc.custom_features();
                doc.edit_studio(tab, "Add cylinder", cx, |ps| {
                    let f = ps.new_feature(&noshape_model::custom::type_id(cyl, "testCylinder"), &units).expect("the cylinder feature");
                    ps.features.push(f);
                });
            });
            let (disp, _, table) = ids.expect("the tabs");
            (disp, table)
        })
    });
    wait_until(cx, window, |cx| view.read(cx).pending.is_none() && view.read(cx).display.bodies.len() == 1);
    let before = cx.update(|cx| view.read(cx).display.clone());
    assert_eq!(before.bodies.len(), 1, "the cylinder");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let ctx = v.context.clone().expect("the cylinder's context");
            let b = &ctx.bodies[0];
            let side = (0..b.faces.len())
                .find(|&i| matches!(b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).and_then(|f| f.face_surface()), Ok(noshape_kernel::Surface::Cylinder { .. })))
                .expect("the side face");
            let face = (*b.faces[side]).clone();
            v.start_feature(&noshape_model::custom::type_id(disp, "displacementMap"), w, cx);
            let d = v.edit.as_ref().expect("the dialog").dialog.clone();
            d.update(cx, |d, _| {
                let p = &mut d.feature.params;
                p.set("imageTable", noshape_model::ParamValue::Text(table.to_string()));
                p.set("face", noshape_model::ParamValue::Query(vec![Reference::Face(face)]));
                p.set("degree", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("5")));
                p.set("blackValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("0 mm")));
                p.set("whiteValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("1 mm")));
            });
            v.schedule_regen(w, cx);
        })
    })
    .unwrap();
    let listed = |v: &PartStudioView| v.display.bodies.iter().map(|b| super::super::part_section(b)).collect::<Vec<_>>();
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2);
    assert_eq!(cx.update(|cx| listed(view.read(cx))), ["parts", "surfaces"], "the preview's sheet listed");
    // A value changed (std's editing logic and a new preview start), then Esc before either is in.
    cx.update(|cx| {
        let d = view.read(cx).edit.as_ref().expect("the dialog").dialog.clone();
        d.update(cx, |d, cx| d.set_value("degree", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("4")), cx));
    });
    let after_esc = cx
        .update_window(window, |_, w, cx| {
            assert!(view.read(cx).pending.is_some() && view.read(cx).ui.std_edit_task.is_some(), "the editing logic and the new preview running");
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
            let v = view.read(cx);
            (v.edit.is_some(), v.pending.is_some(), listed(v), std::sync::Arc::ptr_eq(&v.display, &before))
        })
        .unwrap();
    assert_eq!(after_esc, (false, false, vec!["parts"], true), "(dialog open, spinner, listed, other model) right after Esc");
    for _ in 0..100 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let settled = cx.update(|cx| {
        let v = view.read(cx);
        (v.pending.is_some(), listed(v), std::sync::Arc::ptr_eq(&v.display, &before))
    });
    assert_eq!(settled, (false, vec!["parts"], true), "(spinner, listed, other model) once the late results are in");
}

/// A Part Studio with one committed part (a 150 × 100 px rectangle on Top, extruded), settled.
fn one_part(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = sketch_with(cx, name, Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).pending.is_none() && !view.read(cx).display.sketches.is_empty());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let sk = v.display.sketches.first().expect("the sketch").clone();
            v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().expect("a region").key.clone() }];
            v.start_feature("extrude", w, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_open_dialog(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).pending.is_none() && view.read(cx).edit.is_none() && view.read(cx).display.bodies.len() == 1);
    assert_eq!(cx.update(|cx| view.read(cx).display.bodies.len()), 1, "Part 1");
    (window, view)
}

/// The Regenerator held on another thread (a cancelled preview in a kernel step that doesn't stop) until the
/// returned sender is dropped.
fn hold_regenerator(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> std::sync::mpsc::Sender<()> {
    let regen = cx.update(|cx| view.read(cx).regen.clone());
    let (held_tx, held_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        let _held = regen.lock();
        let _ = held_tx.send(());
        let _ = release_rx.recv();
    });
    held_rx.recv().unwrap();
    release_tx
}

/// Frames for `ms` of real time (background work runs meanwhile).
fn frames_for(cx: &mut TestAppContext, window: AnyWindowHandle, ms: u64) {
    let t = std::time::Instant::now();
    while t.elapsed() < std::time::Duration::from_millis(ms) {
        std::thread::sleep(std::time::Duration::from_millis(20));
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
    }
}

/// TICKETS P0 HEAVY-ASM-SOFTWARE-FRAME (1): a window redraw that changes nothing in the 3D view asks for no GPU frame (on
/// a software renderer a big assembly's frame took ~47 s): the studio re-rendered, the pointer resting on a list button
/// for its tooltip, then over the feature list's empty end.
#[gpui::test]
fn ui_only_redraws_submit_no_3d_frame(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "ui-only-frames");
    frames_for(cx, window, 300);
    let submitted = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).frames_requested());
    let before = submitted(cx);
    let mut after = Vec::new();
    for _ in 0..5 {
        view.update(cx, |_, cx| cx.notify());
        draw(cx, window);
    }
    after.push(submitted(cx));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let button = vcx.debug_bounds("button:New folder").expect("the New folder button").center();
    let list = vcx.debug_bounds("feature-list").expect("the feature list");
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: button, pressed_button: None, modifiers: Modifiers::default() });
    frames_for(cx, window, 600);
    after.push(submitted(cx));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: gpui_kit::point(list.center().x, list.bottom() - px(4.)), pressed_button: None, modifiers: Modifiers::default() });
    frames_for(cx, window, 300);
    after.push(submitted(cx));
    // A real change still asks: the top face selected.
    view.update(cx, |v, cx| {
        v.selection = vec![top];
        v.refresh_scene(false, cx);
    });
    after.push(submitted(cx));
    assert_eq!((&after[..3], after[3] > before), (&vec![before; 3][..], true), "frames asked for after: 5 re-renders, the button's tooltip, the list's empty end; a face selected (before: {before})");
}

/// User P1 (11-05): a new part's dialog whose preview is slow (its regeneration not in when Esc comes, then held in a
/// kernel step that doesn't stop), cancelled: the parts list shows the model before the dialog and the spinner is off
/// at once and while the cancelled work still runs, and both stay so once it ends.
#[gpui::test]
fn cancel_a_slow_preview_shows_the_model_before_it_at_once_and_after(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "cancel-slow-preview");
    let before = cx.update(|cx| view.read(cx).display.clone());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let sk = v.display.sketches.first().expect("the sketch").clone();
            v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().expect("a region").key.clone() }];
            v.start_feature("extrude", w, cx);
            let d = v.edit.as_ref().expect("the dialog").dialog.clone();
            d.update(cx, |d, _| d.feature.params.set("operationType", noshape_model::ParamValue::Enum("NEW".into())));
            v.schedule_regen(w, cx);
        })
    })
    .unwrap();
    let release = hold_regenerator(cx, &view);
    let state = |v: &PartStudioView| (v.edit.is_some(), v.pending.is_some(), v.display.bodies.len(), std::sync::Arc::ptr_eq(&v.display, &before));
    let after_esc = cx
        .update_window(window, |_, w, cx| {
            assert!(view.read(cx).pending.is_some(), "the preview regenerating");
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
            state(view.read(cx))
        })
        .unwrap();
    assert_eq!(after_esc, (false, false, 1, true), "(dialog open, spinner, parts, other model) right after Esc");
    frames_for(cx, window, 1500);
    assert_eq!(cx.update(|cx| state(view.read(cx))), (false, false, 1, true), "while the cancelled work still runs");
    drop(release);
    frames_for(cx, window, 1000);
    assert_eq!(cx.update(|cx| state(view.read(cx))), (false, false, 1, true), "once it has ended");
}

/// Live (spinner, live's client code 11-18): one working spinner, shown 900 ms after a regeneration starts and none if it
/// ends sooner; a 50 × 50 box centred 40 px above the graphics' bottom.
#[gpui::test]
fn the_working_spinner_shows_900_ms_into_a_regeneration_centred_low(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "pending-spinner");
    let spinner = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("pending-spinner");
    let start = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let sk = v.display.sketches.first().expect("the sketch").clone();
                v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().expect("a region").key.clone() }];
                v.start_feature("extrude", w, cx);
            })
        })
        .unwrap();
        (std::time::Instant::now(), cx.executor().now())
    };
    // The spinner's delay runs on the executor's clock: frames_for advances it with the wall clock, the slow case below
    // by itself (a slow runner's frames can't put it past 900 ms).
    let sim = |cx: &mut TestAppContext, since: std::time::Instant| cx.executor().now().saturating_duration_since(since);
    // A quick preview: no spinner at any frame (when the host ran it within the 900 ms).
    let (t, t_sim) = start(cx);
    let mut seen = false;
    while cx.update(|cx| view.read(cx).pending.is_some()) && waiting(t) {
        frames_for(cx, window, 20);
        seen |= spinner(cx).is_some();
    }
    if sim(cx, t_sim) < super::super::pending::OVERLAY_DELAY {
        assert!(!seen, "a spinner for a regeneration done in {:?}", sim(cx, t_sim));
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).pending.is_none() && view.read(cx).edit.is_none());
    // A slow one (a regeneration not ending; a held Regenerator would stall the test executor): nothing until 900 ms,
    // then the spinner until it ends.
    let seq = u64::MAX;
    let t = cx.executor().now();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.begin_pending(seq, w, cx))).unwrap();
    while sim(cx, t) < std::time::Duration::from_millis(880) {
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
        assert!(spinner(cx).is_none(), "a spinner at {:?}", sim(cx, t));
    }
    cx.executor().advance_clock(std::time::Duration::from_millis(40));
    draw(cx, window);
    let b = spinner(cx).expect("the spinner past 900 ms");
    let area = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("viewport-area").expect("the graphics");
    let f = |p: gpui_kit::Pixels| f32::from(p);
    assert_eq!((f(b.size.width), f(b.size.height)), (50., 50.), "the box");
    assert!((f(b.center().x) - f(area.center().x)).abs() < 1., "centred: {b:?} in {area:?}");
    assert!((f(area.bottom()) - f(b.bottom()) - 40.).abs() < 1., "40 px above the bottom: {b:?} in {area:?}");
    view.update(cx, |v, cx| v.end_pending(seq, cx));
    draw(cx, window);
    assert!(spinner(cx).is_none(), "the spinner gone with the result");
}

/// Live cfg-1118: switching configurations greys nothing (no row, the old model drawn as it is) and the working
/// spinner (the_working_spinner_…) comes only past 900 ms.
#[gpui::test]
fn switching_configurations_greys_nothing_and_spins_only_past_900_ms(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "cfg-switch-spinner");
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "extrude")).map(|f| f.id).expect("Extrude 1");
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                let b = noshape_ops::config::add_option(ps, &input, "B".into()).expect("row B");
                noshape_ops::config::configure_parameter(ps, id, "depth", &input);
                noshape_ops::config::set_configured_text(ps, 0, &b, "40 mm".into());
            });
            input
        })
    });
    wait_until(cx, window, |cx| view.read(cx).pending.is_none());
    let spinner = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("pending-spinner").is_some();
    let greyed = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.studio(cx).map_or(0, |s| s.features.len().saturating_sub(v.row_ctx.rollback))
    });
    let before = cx.update(|cx| view.read(cx).display.clone());
    let (t, t_sim) = (std::time::Instant::now(), cx.executor().now());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_config_value(&input, "B".into(), w, cx))).unwrap();
    let same = |cx: &mut TestAppContext| cx.update(|cx| std::sync::Arc::ptr_eq(&view.read(cx).display, &before));
    assert_eq!((cx.update(|cx| view.read(cx).pending.is_some()), greyed(cx), same(cx)), (true, 0, true), "(regenerating, grey rows, the old model) at once");
    while cx.update(|cx| view.read(cx).pending.is_some()) && waiting(t) {
        frames_for(cx, window, 20);
        assert_eq!(greyed(cx), 0, "grey rows at {:?}", t.elapsed());
        // The spinner's delay runs on the executor's clock (frames_for advances it with the wall clock).
        let at = cx.executor().now().saturating_duration_since(t_sim);
        if at < super::super::pending::OVERLAY_DELAY {
            assert!(!spinner(cx), "a spinner at {at:?}");
        }
    }
    draw(cx, window);
    let changed = !same(cx);
    assert_eq!((spinner(cx), greyed(cx), changed), (false, 0, true), "(spinner, grey rows, B drawn) once regenerated");
}

/// Live cf137-switch-dialog-open: a configuration picked with the feature's dialog open shows its configured value there
/// (Depth 25 mm -> B's 40 mm).
#[gpui::test]
fn a_configuration_picked_with_a_dialog_open_shows_its_value(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "cfg-switch-dialog");
    let (input, id) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "extrude")).map(|f| f.id).expect("Extrude 1");
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                let b = noshape_ops::config::add_option(ps, &input, "B".into()).expect("row B");
                noshape_ops::config::configure_parameter(ps, id, "depth", &input);
                noshape_ops::config::set_configured_text(ps, 0, &b, "40 mm".into());
            });
            (input, id)
        })
    });
    wait_until(cx, window, |cx| view.read(cx).pending.is_none());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let depth = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().and_then(|e| e.dialog.read(cx).shown_text("depth", cx)));
    let before = depth(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_config_value(&input, "B".into(), w, cx))).unwrap();
    draw(cx, window);
    assert_eq!((before.is_some(), depth(cx).as_deref()), (true, Some("40 mm")), "Depth before ({before:?}) and after B");
}

/// Live cf469-configure-from-dialog s31: Enter in a configured Depth writes the active row of the Configuration table
/// while the dialog stays open; the stored configuration changes only with ✓.
#[gpui::test]
fn enter_in_a_configured_field_writes_the_table_before_ok(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "cfg-enter-dialog");
    let (input, id) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "extrude")).map(|f| f.id).expect("Extrude 1");
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::configure_parameter(ps, id, "depth", &input);
            });
            (input, id)
        })
    });
    wait_until(cx, window, |cx| view.read(cx).pending.is_none());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("37 mm");
    keys(cx, window, &["enter"]);
    draw(cx, window);
    let cell = |cx: &mut TestAppContext, shown: bool| {
        cx.update(|cx| {
            let v = view.read(cx);
            let cfg = if shown { v.shown_configuration(cx)? } else { v.studio(cx)?.configuration.clone() };
            let key = cfg.value_of(&v.config_values, &input)?;
            match cfg.configured.first()?.values.get(&key) {
                Some(noshape_model::ParamValue::Expr(e)) => Some(e.text.clone()),
                _ => None,
            }
        })
    };
    assert!(view.read_with(cx, |v, _| v.edit.is_some()), "the dialog stays open");
    assert_eq!(cell(cx, true).as_deref(), Some("37 mm"), "the table's active row");
    assert_ne!(cell(cx, false).as_deref(), Some("37 mm"), "stored before ✓");
}

/// Live der46-derived-edit-source s10: the Part Studio picked in Derived's Select Part Studio panel previews at once,
/// the new row OK while the panel is still open.
#[gpui::test]
fn a_derived_source_picked_in_the_panel_previews_before_the_check(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_with(cx, "dlg-derived-preview", |path| {
        noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), path, &starts["doc-pin-block"]).unwrap();
        let mut s = crate::session::Session::open(path).unwrap();
        s.doc.add_tab("Part Studio 2", noshape_model::TabContent::PartStudio(noshape_model::PartStudio::new()));
        // The new, empty studio is the one the window shows.
        s.doc.tabs.rotate_right(1);
        s
    });
    let source = cx.update(|cx| view.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Part Studio 1").map(|t| t.id.to_string())).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("importDerived", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).edit_title_red(cx)), "no source yet: the row in error");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Derived dialog");
    let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ref-partStudio").expect("the Part Studio field");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(field.center(), Modifiers::default());
    draw(cx, window);
    let panel = cx.update(|cx| dialog.read(cx).ref_picker.as_ref().map(|r| r.panel.clone())).expect("the Select Part Studio panel");
    cx.update(|cx| panel.update(cx, |_, cx| cx.emit(crate::select_item::SelectItemEvent::Picked(source.clone()))));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).edit_title_red(cx));
    let (red, status, open) = cx.update(|cx| (view.read(cx).edit_title_red(cx), dialog.read(cx).title_status(), dialog.read(cx).ref_picker.is_some()));
    assert!(open, "the panel stays open to pick parts");
    let why = cx.update(|cx| (dialog.read(cx).feature.params.text("partStudio").to_string(), source.clone(), dialog.read(cx).derived_sources.iter().map(|s| s.tab.clone()).collect::<Vec<_>>()));
    assert!(!red, "the picked studio previews: {status:?} (field, source, sources) {why:?}");
}


/// Live2 ours-1118 prefs: with "Display parts list properties" on, each part's row carries its state pill ("In progress"
/// while none is set); off, none.
#[gpui::test]
fn parts_list_properties_put_the_state_pill_on_each_part(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "parts-props");
    let part = cx.update(|cx| view.read(cx).display.bodies.first().expect("Part 1").id.clone());
    let pill = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("part-state-{part}").into_boxed_str())).is_some();
    let state = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.part_properties.get(&part)).and_then(|p| p.meta.state.clone()));
    assert_eq!((pill(cx), state), (false, None), "(pill, state) with the preference off");
    view.update(cx, |v, cx| {
        v.ui.show_part_props = true;
        cx.notify();
    });
    draw(cx, window);
    assert!(pill(cx), "the state pill (\"In progress\") with the preference on");
}

/// Live2 ours-1118 view: Perspective on / off and a render mode (Translucent, Shaded) change the picture in one step,
/// with no camera animation; the perspective's field of view is 45°.
#[gpui::test]
fn perspective_and_render_modes_switch_in_one_step(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "view-switch");
    let state = |v: &PartStudioView, cx: &gpui_kit::App| {
        let vp = v.viewport.read(cx);
        (vp.camera.projection, vp.animating(), vp.scene().no_occlusion)
    };
    let fov = cx.update(|cx| view.read(cx).viewport.read(cx).camera.fov_y.to_degrees());
    assert!((fov - 45.0).abs() < 1e-9, "the field of view {fov}°");
    cx.update_window(window, |_, w, cx| {
        w.activate_window();
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    draw(cx, window);
    // Window::dispatch_action is deferred to the end of the update: the state read in the next one, no frame between.
    let toggle = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::ToggleProjection), cx)).unwrap();
        cx.update(|cx| state(view.read(cx), cx))
    };
    assert_eq!(toggle(cx), (noshape_render::Projection::Perspective, false, false), "(projection, animating, see-through) right after Perspective");
    let translucent = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| v.set_display_mode(crate::scene_builder::DisplayMode::Translucent, w, cx));
            state(view.read(cx), cx)
        })
        .unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_display_mode(crate::scene_builder::DisplayMode::ShadedWithEdges, w, cx))).unwrap();
    let modes = (translucent, toggle(cx));
    assert_eq!(
        modes,
        ((noshape_render::Projection::Perspective, false, true), (noshape_render::Projection::Orthographic, false, false)),
        "(projection, animating, see-through) right after Translucent, then Shaded with edges and Perspective off"
    );
}

/// User P1 (11-05), the user's sequence: the part deleted (its regeneration not shown yet), a new dialog opened at
/// once, its preview slow (held in a kernel step), cancelled. The model before the dialog shows at once, then the
/// document as it is (no part) while the cancelled step still runs: no spinner waiting for it, and its late result
/// changes nothing.
#[gpui::test]
fn cancel_a_slow_preview_opened_before_the_last_edit_was_shown(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "cancel-slow-after-edit");
    let release = hold_regenerator(cx, &view);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            let extrude = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "extrude").map(|f| f.id)).expect("Extrude 1");
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Delete Extrude 1", cx, |ps| ps.features.retain(|f| f.id != extrude));
            });
        })
    })
    .unwrap();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            assert_eq!(v.display.bodies.len(), 1, "the deletion not shown yet");
            let sk = v.display.sketches.first().expect("the sketch").clone();
            v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().expect("a region").key.clone() }];
            v.start_feature("extrude", w, cx);
        })
    })
    .unwrap();
    let after_esc = cx
        .update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
            let v = view.read(cx);
            (v.edit.is_some(), v.pending.is_some(), v.display.bodies.len())
        })
        .unwrap();
    assert_eq!(after_esc, (false, false, 1), "(dialog open, spinner, parts) right after Esc: the model before the dialog");
    wait_until(cx, window, |cx| view.read(cx).pending.is_none() && view.read(cx).display.bodies.is_empty());
    let state = |v: &PartStudioView| (v.pending.is_some(), v.display.bodies.len());
    assert_eq!(cx.update(|cx| state(view.read(cx))), (false, 0), "the document as it is while the cancelled step still runs");
    drop(release);
    frames_for(cx, window, 1000);
    assert_eq!(cx.update(|cx| state(view.read(cx))), (false, 0), "once its late result is in");
}

/// Live (ui-parity sketch-empty-rclick-menu): in a sketch on Top, a right-click where the Front plane is under the
/// pointer gives the plane's rows; the sketch's own plane gives its own (live qa walk 5 b-rclick-75-40).
#[gpui::test]
fn a_plane_behind_the_sketch_gets_its_menu(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-plane-menu", Tool::Select);
    let labels_over = |cx: &mut TestAppContext, plane: DatumPlane| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.hover = Some(Reference::Plane(plane));
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        cx.update(|cx| view.update(cx, |v, cx| v.close_context_menu(cx)));
        labels
    };
    let want = [
        "Confirm Sketch 1", "———", "Hide Front plane", "Hide other planes", "Hide all planes", "Section view…", "———",
        "Clear selection", "Select", "Select other…", "———", "Zoom to fit", "Zoom to selection", "View normal to",
        "View normal to sketch plane",
    ];
    assert_eq!(labels_over(cx, DatumPlane::Front), want);
    let own = labels_over(cx, DatumPlane::Top);
    assert_eq!(own[2], "Hide Top plane", "{own:?}");
    // With Dimension on the own plane has no Hide row (live hd468-line-rclick: Escape dimension, Confirm Sketch 1,
    // Hide other planes, ...).
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.set_tool(Tool::Dimension, cx))).unwrap();
    let own = labels_over(cx, DatumPlane::Top);
    assert!(own.iter().any(|l| l == "Hide other planes") && !own.iter().any(|l| l == "Hide Top plane"), "{own:?}");
}

/// Live2 sketch-used-line-menu-rows: a line right-clicked unselected stays unselected after Zoom to fit, Zoom to
/// selection or Select other…; Transform sketch entities takes it.
#[gpui::test]
fn a_right_clicked_line_joins_the_selection_only_for_rows_acting_on_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-rclick-view-rows", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 400.));
    cx.update(|cx| view.update(cx, |v, cx| v.set_tool(Tool::Select, cx)));
    let line = cx.update(|cx| view.read(cx).sketch_data(cx).and_then(|d| d.sketch.entities().find(|e| d.sketch.curve(e.id).is_some()).map(|e| e.id))).expect("the line");
    let run = |cx: &mut TestAppContext, row: &'static str| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let sketch = v.sketch.as_ref().unwrap().feature;
                v.sketch.as_mut().unwrap().selection.clear();
                v.hover = Some(Reference::SketchEntity { sketch, entity: line.0 });
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(row).unwrap_or_else(|| panic!("{row}")).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
        cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone())
    };
    for row in ["menu:Zoom to fit", "menu:Zoom to selection"] {
        let after = run(cx, row);
        assert!(after.is_empty(), "after {row}: {after:?}");
    }
    // Live sketch-used-line-menu-rows s35-s38: Curve/surface analysis… opens its panel on the line; Esc closes it and
    // clears the selection.
    assert_eq!(run(cx, "menu:Curve/surface analysis…"), vec![line]);
    let panel = cx.update(|cx| view.read(cx).ui.analysis_tool.as_ref().map(|t| (t.kind, t.selection.len())));
    assert_eq!(panel, Some((crate::part_studio::analysis_tools::ToolKind::CurveSurface, 1)));
    keys(cx, window, &["escape"]);
    let after = cx.update(|cx| { let v = view.read(cx); (v.ui.analysis_tool.is_some(), v.sketch.as_ref().unwrap().selection.clone(), v.selection.clone()) });
    assert_eq!(after, (false, vec![], vec![]), "after Esc: the panel closed, nothing selected");
    assert_eq!(run(cx, "menu:Transform sketch entities"), vec![line]);
    cx.update(|cx| view.update(cx, |v, cx| v.set_tool(Tool::Select, cx)));
    let after = run(cx, "menu:Select other…");
    assert!(after.is_empty(), "after Select other…: {after:?}");
}

/// The menu's View normal to sketch plane: in an empty sketch on a face it turns about the right-clicked point (live2
/// sketch-face-edge-menu-rows: the edge's (10, 0, 10) keeps its place on screen); with lines it centres on their box
/// (live2 sketch-background-menu-normal-confirm: x 22.511, y 7.71, turned to the back when already normal).
#[gpui::test]
fn view_normal_from_the_menu_keeps_the_right_clicked_point_or_centres_the_outline(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-menu-normal", Tool::Select);
    let iso = |cx: &mut TestAppContext| {
        cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, _| {
            vp.camera.rotation = noshape_render::Camera::look_rotation(glam::DVec3::new(-0.433013, 0.75, -0.5), glam::DVec3::new(-0.25, 0.433013, 0.866025));
        })
    };
    let normal_from_menu = |cx: &mut TestAppContext, at: DVec2| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.hover = None;
                v.sketch.as_mut().unwrap().cursor = Some(at);
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("menu:View normal to sketch plane").expect("the row").center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row, Modifiers::default());
        cx.update(|cx| view.read(cx).viewport.read(cx).animation().map(|a| a.0)).expect("the turn")
    };
    let world = |cx: &mut TestAppContext, p: DVec2| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().frame.to_world(p));
    iso(cx);
    let p = world(cx, DVec2::new(0.01, 0.0));
    let before = cx.update(|cx| view.read(cx).viewport.read(cx).camera);
    let to = normal_from_menu(cx, DVec2::new(0.01, 0.0));
    let offset = |c: &noshape_render::Camera| DVec2::new((p - c.target).dot(c.right()), (p - c.target).dot(c.up()));
    assert!((offset(&to) - offset(&before)).length() < 1e-9, "{:?} -> {:?}", offset(&before), offset(&to));
    assert!(to.forward().dot(glam::DVec3::NEG_Z) > 0.999);
    frames_for(cx, window, 1000);
    cx.update(|cx| view.update(cx, |v, cx| v.set_tool(Tool::Line, cx)));
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    cx.update(|cx| view.update(cx, |v, cx| v.set_tool(Tool::Select, cx)));
    iso(cx);
    draw(cx, window);
    let middle = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.sketch_data(cx).unwrap().sketch.bbox();
        v.sketch.as_ref().unwrap().frame.to_world((b.min + b.max) * 0.5)
    });
    let to = normal_from_menu(cx, DVec2::new(-0.02, 0.0));
    assert!((to.target - middle).truncate().length() < 1e-9, "{:?} vs {middle:?}", to.target);
}

/// Live2 sketch-used-edge-menu-hide-revolve s12: Hide all sketches hides the edited sketch too, and its row reads hidden;
/// s19: closed, it stays hidden.
#[gpui::test]
fn hide_all_sketches_hides_the_edited_sketch(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-menu-hide-all", Tool::Select);
    let edited_row = |cx: &mut TestAppContext| {
        let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        s["features"]["rows"].as_array().unwrap().iter().find(|r| r["editing"] == true).expect("the edited row")["hidden"].clone()
    };
    assert_eq!(edited_row(cx), false);
    cx.update(|cx| view.update(cx, |v, cx| v.hide_sketches(None, cx)));
    assert_eq!(edited_row(cx), true);
    // Closed (Revolve… from its menu finishes it, live s19), it stays hidden.
    let id = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { v.finish_sketch(w, cx); })).unwrap();
    draw(cx, window);
    let hidden = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.feature(id)).map(|f| f.hidden));
    assert_eq!(hidden, Some(true), "the sketch stays hidden after it closes");
}

/// Live2 sketch-face-edge-menu-rows s34-s37: Make transparent… from a sketch's menu reads as the dialog over the
/// sketch's; the first Esc closes it and leaves the sketch open.
#[gpui::test]
fn make_transparent_in_a_sketch_reads_over_it_and_esc_closes_it_first(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "transparent-in-sketch", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies[0].id.clone()));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Plane(DatumPlane::Top)];
            v.start_feature("sketch", w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![part];
            v.isolate(crate::part_studio::behaviors::IsolateMode::Transparent, w, cx);
            assert!(v.ui.isolate.is_some(), "made transparent");
        })
    })
    .unwrap();
    draw(cx, window);
    let st = cx.update(|cx| (view.read(cx).ui.isolate.is_some(), view.read(cx).sketch.is_some()));
    assert_eq!(st, (true, true), "isolate, sketch after a frame");
    let titles = |cx: &mut TestAppContext| {
        let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        (s["dialog"]["title"].clone(), s["dialogs"].as_array().map_or(0, |d| d.len()))
    };
    assert_eq!(titles(cx), (serde_json::json!("Make transparent"), 2));
    keys(cx, window, &["escape"]);
    let st = cx.update(|cx| (view.read(cx).ui.isolate.is_none(), view.read(cx).sketch.is_some()));
    assert_eq!(st, (true, true), "Esc closes Make transparent only");
    assert_eq!(titles(cx).1, 1);
}

/// Live sketch-used-select-submenu-arc s83 (live/skasm/used-arc-select-1203: its "used arc" is the arc's midpoint used
/// as a point): Select ▸ on a point alone has only "Create selection…"; with a line selected too, all four rows (live
/// sketch-used-select-submenu-box).
#[gpui::test]
fn a_points_select_submenu_has_only_create_selection(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-point-select-submenu", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    let (line, end) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let l = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        (l, d.sketch.endpoints(l).unwrap().1)
    });
    let rows = |cx: &mut TestAppContext, selected: Vec<noshape_sketch::EntityId>| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.activate_tool(Tool::Select, w, cx);
                v.sketch.as_mut().unwrap().selection = selected.clone();
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let menu = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.clone())).expect("the menu");
        let height = cx.update(|cx| menu.read(cx).content_height());
        let mut got = Vec::new();
        let mut y = 0.0;
        while y < height && got.is_empty() {
            cx.update(|cx| menu.update(cx, |m, _| m.hover_at(px(y))));
            let state = cx.update(|cx| crate::os_menu::menu_state(&menu, cx)).unwrap_or_default();
            let labels: Vec<String> = state["rows"].as_array().into_iter().flatten().filter_map(|r| r.as_str().map(String::from)).collect();
            if labels.iter().any(|l| l == "Create selection…") {
                got = labels;
            }
            y += 4.0;
        }
        cx.update(|cx| view.update(cx, |v, cx| v.close_context_menu(cx)));
        got
    };
    assert_eq!(rows(cx, vec![end]), ["Create selection…"], "a point");
    assert_eq!(rows(cx, vec![end, line]), ["Tangent connected edges", "Equal length/radius edges", "Parallel edges", "Create selection…"], "a point and a line");
}

/// Live 11-17 ctx-menus-1117 (menus-sk.json): the sketch's right-click menus on a line, on its end, on a line and its
/// end selected, with Line drawing (Add comment, a cloud item, left out). The Part Studio's only sketch: no Hide other / all
/// sketches (live behaviours "qa4 r5 s6b" (5); with another sketch, hover_matrix's sk_a_lines_menu_hides_other_sketches).
#[gpui::test]
fn sketch_entity_menus_as_lives(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-entity-menus", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    let (feature, line, end) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let l = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        (v.sketch.as_ref().unwrap().feature, l, d.sketch.endpoints(l).unwrap().1)
    });
    let menu = |cx: &mut TestAppContext, over: noshape_sketch::EntityId, selected: Vec<noshape_sketch::EntityId>, tool: Tool| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.activate_tool(tool, w, cx);
                if let Some(ed) = &mut v.sketch {
                    ed.selection = selected.clone();
                }
                v.hover = Some(Reference::SketchEntity { sketch: feature, entity: over.0 });
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let labels: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        cx.update(|cx| view.update(cx, |v, cx| v.close_context_menu(cx)));
        labels.into_iter().filter(|l| l != "———").collect::<Vec<_>>()
    };
    let line_menu = ["Confirm Sketch 1", "Copy sketch entities", "Transform sketch entities", "Construction", "Extrude…", "Revolve…", "Curve/surface analysis…", "Clear selection", "Select", "Select other…", "Zoom to fit", "Zoom to selection", "View normal to sketch plane", "Align view with vertical axis", "Delete sketch entity"];
    let mut wrong = Vec::new();
    for (what, got, want) in [
        ("a line", menu(cx, line, vec![], Tool::Select), line_menu.to_vec()),
        ("a selected line", menu(cx, line, vec![line], Tool::Select), line_menu.to_vec()),
        ("a line's end", menu(cx, end, vec![], Tool::Select), vec!["Confirm Sketch 1", "Clear selection", "Select", "Select other…", "Zoom to fit", "View normal to sketch plane", "Delete sketch entity"]),
        ("a line and its end", menu(cx, line, vec![line, end], Tool::Select), vec!["Confirm Sketch 1", "Copy sketch entities", "Transform sketch entities", "Curve/surface analysis…", "Clear selection", "Select", "Select other…", "Zoom to fit", "Zoom to selection", "View normal to sketch plane", "Delete 2 sketch entities"]),
    ] {
        if got != want.iter().map(|s| s.to_string()).collect::<Vec<_>>() {
            wrong.push(format!("{what}: ours {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live skasm spline-image-1125 (3), (9): a selected spline's menu starts with Insert spline points (a used one's
/// doesn't); an image's edge,
/// or the picture with nothing hit, has Edit image and Switch to <its file tab> after Confirm (no plane items); Edit
/// image's pick replaces the picture in its box.
#[gpui::test]
fn spline_and_image_menus_as_lives(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-spline-image-menus", Tool::Select);
    let png = |w: u32, h: u32| noshape_scene::png::encode_png(vec![255; (w * h * 4) as usize], w, h, w, h).unwrap();
    let (feature, spline, edge, img) = cx
        .update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| {
                let bytes = png(4, 2);
                v.doc.update(cx, |d, cx| {
                    d.edit_document("Import pic.png", cx, |d| {
                        noshape_ops::import::add_file_tab(d, noshape_model::file_tab::FileTab::new("pic.png", &bytes, 0), None, None);
                    })
                });
                let (spline, img) = v
                    .with_sketch(cx, |_, data| {
                        let s = data.sketch.add_fit_spline_with_handles(&[DVec2::new(-0.04, 0.0), DVec2::new(-0.03, 0.01), DVec2::new(-0.02, 0.0)]).unwrap();
                        let img = data.add_image("pic.png", &bytes, DVec2::new(0.01, 0.01), 0.02, 2.0).unwrap();
                        data.sketch.solve();
                        (s, img)
                    })
                    .unwrap();
                let d = v.sketch_data(cx).unwrap();
                let edge = noshape_sketch::EntityId(d.images[0].box_lines[0]);
                (v.sketch.as_ref().unwrap().feature, spline, edge, img)
            })
        })
        .unwrap();
    let menu = |cx: &mut TestAppContext, over: Option<noshape_sketch::EntityId>, selected: Vec<noshape_sketch::EntityId>, at: DVec2| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                if let Some(ed) = &mut v.sketch {
                    ed.selection = selected.clone();
                    ed.cursor = Some(at);
                }
                v.hover = over.map(|e| Reference::SketchEntity { sketch: feature, entity: e.0 });
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let labels: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        cx.update(|cx| view.update(cx, |v, cx| v.close_context_menu(cx)));
        labels.into_iter().filter(|l| l != "———").collect::<Vec<_>>()
    };
    let got = menu(cx, Some(spline), vec![spline], DVec2::new(-0.03, 0.01));
    assert_eq!(got[..2], ["Insert spline points", "Confirm Sketch 1"], "{got:?}");
    // A used spline isn't the sketch's to edit (live sketch-used-rclick-menu-spline s81: no Insert spline points).
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| data.sketch.set_external(spline, true).unwrap()))).unwrap();
    let got = menu(cx, Some(spline), vec![spline], DVec2::new(-0.03, 0.01));
    assert_eq!(got.first().map(String::as_str), Some("Confirm Sketch 1"), "a used spline's menu: {got:?}");
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| data.sketch.set_external(spline, false).unwrap()))).unwrap();
    let got = menu(cx, Some(edge), vec![edge], DVec2::new(0.03, 0.01));
    assert_eq!(got[..3], ["Confirm Sketch 1", "Edit image", "Switch to pic.png"], "{got:?}");
    let got = menu(cx, None, vec![], DVec2::new(0.03, 0.02));
    assert_eq!(got[..4], ["Confirm Sketch 1", "Edit image", "Switch to pic.png", "Copy sketch"], "{got:?}");
    assert!(!got.iter().any(|l| l == "Hide Top plane"), "{got:?}");
    let got = menu(cx, None, vec![], DVec2::new(-0.01, -0.03));
    assert!(!got.iter().any(|l| l == "Edit image"), "{got:?}");
    // Edit image: the picker, on Current document; its file replaces the picture in the same box, at its aspect.
    cx.update(|cx| view.update(cx, |v, cx| v.edit_image(img, cx)));
    draw(cx, window);
    let on_libraries = cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.insert_dialog_open());
        v.ui_ref().and_then(|u| u.insert_panel.as_ref()).map(|(p, _)| (p.read(cx).in_libraries(), p.read(cx).value.clone()))
    });
    // No row picked, not even the image's own file (live sketch-image-edit s17).
    assert_eq!(on_libraries, Some((false, String::new())));
    let (name, aspect, tool) = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.load_image_bytes("tall.png".into(), png(2, 4), w, cx);
                let d = v.sketch_data(cx).unwrap();
                let pts: Vec<DVec2> = d.images[0].box_points.iter().map(|p| d.sketch.point(noshape_sketch::EntityId(*p)).unwrap()).collect();
                let size = pts[2] - pts[0];
                (d.images[0].name.clone(), size.x / size.y, v.sketch.as_ref().unwrap().tool)
            })
        })
        .unwrap();
    assert_eq!((name.as_str(), tool), ("tall.png", Tool::Select));
    assert!((aspect - 0.5).abs() < 1e-6, "{aspect}");
}

/// Live psui 2160 (sketch-dim-rclick-menu): a right-click on a dimension's label gives Change to driven dimension, then
/// the sketch's rows (Confirm, Copy sketch, Show all, analysis, Select, Select other…, Zoom to fit, View normal) and
/// Delete dimension last (Add comment, a cloud item, left out).
#[gpui::test]
fn a_dimensions_menu_as_lives(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-dim-menu", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.activate_tool(Tool::Select, w, cx);
            let cid = v
                .with_sketch(cx, |_, data| {
                    let l = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
                    crate::sketch_mode::add_dimension(data, noshape_sketch::ConstraintKind::Length { curve: l, value: 0.0 }, Some(DVec2::new(0.0, 0.01)), None)
                })
                .flatten()
                .expect("a dimension");
            v.hover = None;
            v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), Some(cid), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
    let got: Vec<String> = labels.into_iter().filter(|l| l != "———").collect();
    let want = ["Change to driven dimension", "Confirm Sketch 1", "Copy sketch", "Show all", "Curve/surface analysis…", "Select", "Select other…", "Zoom to fit", "View normal to sketch plane", "Delete dimension"];
    assert_eq!(got, want.map(String::from).to_vec());
}

/// Lead 11-06, the display cache: a regenerated display comes back from the cache as it was; shown in its place the
/// view is view-only (a dialog asked for waits, the user told at once, "Regenerating…" in the list), and the real
/// regeneration replaces it with the same meshes and opens the dialog.
#[gpui::test]
fn a_cached_display_stands_in_until_the_identical_real_one_lands(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "display-cache");
    // The block's regeneration done, its refined display too (it would end the stand-in below).
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(!cx.update(|cx| view.read(cx).ui_busy()), "the block's regeneration finished");
    let real = cx.update(|cx| view.read(cx).display.clone());
    type Meshes = Vec<(String, Vec<[f32; 3]>, Vec<u32>, Vec<(u32, u32)>, usize)>;
    let meshes = |d: &noshape_model::display::StudioDisplay| -> Meshes {
        d.bodies.iter().map(|b| (b.name.clone(), b.mesh.positions.clone(), b.mesh.indices.clone(), b.mesh.face_ranges.clone(), b.mesh.edges.len())).collect()
    };
    assert!(!real.bodies.is_empty(), "the block's part");
    let dir = std::env::temp_dir().join(format!("noshape-display-cache-ui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    super::super::display_cache::store(&super::super::display_cache::Shelf::dir(&dir), "k", &real).unwrap();
    let cached = super::super::display_cache::load(&super::super::display_cache::Shelf::dir(&dir), "k").expect("the cached display");
    assert_eq!(meshes(&cached), meshes(&real), "cached as it was");
    assert_eq!((cached.planes.len(), cached.sketches.len()), (real.planes.len(), real.sketches.len()));
    let _ = std::fs::remove_dir_all(&dir);
    // Reopened: the cached display stands in.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.real_display_in = false;
            v.show_cached_display("k".into(), cached, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.cached_view && view.read(cx).render_regenerating_row().is_some()), "view-only, Regenerating… shown");
    // Lead 11-21 (fast open step 4): a click on the part selects its face at once, with no waiting.
    cx.update(|cx| view.update(cx, |v, _| {
        v.selection.clear();
        v.message = None;
    }));
    let lit = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let id = v.built.as_ref().and_then(|b| b.picks.ids_for(&top).first().copied()).expect("the top face's pick");
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(id)), w, cx);
                let lit = v.hover.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(id), position: DVec2::new(575., 350.), modifiers: Modifiers::default() }, w, cx);
                lit
            })
        })
        .unwrap();
    draw(cx, window);
    let (picked, said) = cx.update(|cx| (view.read(cx).selection.clone(), view.read(cx).message.clone()));
    assert_eq!(lit, Some(top.clone()), "the top face lit under the pointer");
    assert_eq!(picked, vec![top.clone()], "the top face selected on the cached model ({said:?})");
    assert!(said.is_none(), "no waiting for a click");
    cx.update(|cx| view.update(cx, |v, _| v.selection.clear()));
    // A dialog waits, with feedback at once.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, window);
    let (opened, said) = cx.update(|cx| (view.read(cx).edit.is_some(), view.read(cx).message.as_ref().map(|(_, m)| m.clone())));
    assert!(!opened, "no dialog on the cached model");
    assert_eq!(said.as_deref(), Some(crate::display_cache::WAITING));
    // The real regeneration lands: the same meshes, the dialog opens.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_regen(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some());
    let after = cx.update(|cx| view.read(cx).display.clone());
    assert!(!cx.update(|cx| view.read(cx).ui.cached_view), "the model's own again");
    assert_eq!(meshes(&after), meshes(&real), "the regenerated display is the cached one");
}

/// Lead 11-07, the display cache frame by frame (T1: no GPU, the scenes the frames are drawn from): from the first
/// scene that draws the cached display, every scene the viewport is given draws the model's own frame (scene, camera,
/// full detail), through the real regeneration's arrival and after it: no blank frame, no flash.
#[gpui::test]
fn the_swap_from_the_cached_display_to_the_real_one_changes_no_scene(cx: &mut TestAppContext) {
    // Uploads hash what they hold from the start, the real display's too.
    noshape_render::scene::keep_content_keys(true);
    let (window, view, _top, _) = block_part(cx, "display-cache-scenes");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(!cx.update(|cx| view.read(cx).ui_busy()), "the block's regeneration finished");
    let real = cx.update(|cx| view.read(cx).display.clone());
    let dir = std::env::temp_dir().join(format!("noshape-display-cache-scenes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    super::super::display_cache::store(&super::super::display_cache::Shelf::dir(&dir), "k", &real).unwrap();
    let cached = super::super::display_cache::load(&super::super::display_cache::Shelf::dir(&dir), "k").expect("the cached display");
    let _ = std::fs::remove_dir_all(&dir);
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    let model = cx.update(|cx| vp.read(cx).frame_signature());
    cx.update(|cx| vp.update(cx, |v, _| v.record_scenes(true)));
    // Reopened: nothing drawn yet.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.real_display_in = false;
            v.apply_display(std::sync::Arc::new(noshape_model::display::StudioDisplay::default()), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let blank = cx.update(|cx| vp.read(cx).frame_signature());
    assert_ne!(blank, model, "the empty view differs from the model");
    // The cached display (its scene built off the UI thread), then the real regeneration.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.show_cached_display("k".into(), cached, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.cached_view);
    assert_eq!(cx.update(|cx| vp.read(cx).frame_signature()), model, "the cached display draws the model's frame");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_regen(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui.cached_view && !view.read(cx).ui_busy());
    assert!(cx.update(|cx| !view.read(cx).ui.cached_view && !view.read(cx).ui_busy()), "the real display landed");
    let scenes = cx.update(|cx| vp.read(cx).recorded_scenes());
    let first = scenes.iter().position(|s| *s != blank).expect("a scene of the cached model");
    for (i, s) in scenes.iter().enumerate().skip(first) {
        assert_eq!(*s, model, "scene {i} of {} isn't the model's frame", scenes.len());
    }
    assert_eq!(cx.update(|cx| vp.read(cx).frame_signature()), model, "the regenerated display draws the model's frame");
}

/// Lead 11-07, the display cache frame by frame: from the first frame that draws the cached display, every presented
/// frame is the model's own picture, through the real regeneration's arrival and after it (no blank frame, no flash).
#[gpui::test]
#[ignore = "T2: GPU pixels (macOS CI's readback came out white, run 42333748082); T1: ..._changes_no_scene"]
fn the_swap_from_the_cached_display_to_the_real_one_changes_no_frame(cx: &mut TestAppContext) {
    let _gpu = noshape_ops::doc::gpu_lock();
    // Rendering needs a GPU adapter; CI's Linux runner has none.
    if let Err(e) = Gpu::headless_rendering() {
        return eprintln!("frames skipped: {e}");
    }
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "display-cache-frames");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(!cx.update(|cx| view.read(cx).ui_busy()), "the block's regeneration finished");
    let real = cx.update(|cx| view.read(cx).display.clone());
    let dir = std::env::temp_dir().join(format!("noshape-display-cache-frames-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    super::super::display_cache::store(&super::super::display_cache::Shelf::dir(&dir), "k", &real).unwrap();
    let cached = super::super::display_cache::load(&super::super::display_cache::Shelf::dir(&dir), "k").expect("the cached display");
    let _ = std::fs::remove_dir_all(&dir);
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    let pixels = |i: &std::sync::Arc<gpui_kit::RenderImage>| i.as_bytes(0).map(|b| b.to_vec()).unwrap_or_default();
    // The picture of the regenerated model, settled.
    let settled = |cx: &mut TestAppContext| {
        cx.update(|cx| vp.update(cx, |v, _| v.record_frames(true)));
        // A software GPU's first frames compile their pipelines: up to seconds.
        let t = std::time::Instant::now();
        // Two full-detail frames (not navigation's reduced ones: the sketch's camera move ends first).
        while (cx.update(|cx| vp.read(cx).recorded_frames().len()) < 2 || cx.update(|cx| vp.read(cx).interactive())) && waiting(t) {
            if cx.update(|cx| vp.read(cx).interactive()) {
                cx.update(|cx| vp.update(cx, |v, _| v.record_frames(true)));
            }
            cx.update(|cx| vp.update(cx, |v, cx| v.request_frame(cx)));
            cx.update(|cx| view.read(cx).gpu.deliver_frames());
            draw(cx, window);
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        cx.update(|cx| vp.read(cx).recorded_frames()).last().map(pixels).expect("a presented frame")
    };
    let model = settled(cx);
    // Reopened: nothing drawn yet.
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.real_display_in = false;
            v.apply_display(std::sync::Arc::new(noshape_model::display::StudioDisplay::default()), w, cx);
        })
    })
    .unwrap();
    let blank = settled(cx);
    assert_ne!(blank, model, "the empty view differs from the model");
    // The cached display, then the real regeneration, every presented frame recorded.
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(true)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.show_cached_display("k".into(), cached, w, cx))).unwrap();
    // Frames drawn and handed over until `done` (at most 15 s).
    let pump = |cx: &mut TestAppContext, done: &dyn Fn(&gpui_kit::App) -> bool| {
        let t = std::time::Instant::now();
        while !cx.update(|cx| done(cx)) && waiting(t) {
            cx.update(|cx| vp.update(cx, |v, cx| v.request_frame(cx)));
            cx.update(|cx| view.read(cx).gpu.deliver_frames());
            draw(cx, window);
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    pump(cx, &|cx| vp.read(cx).recorded_frames().iter().any(|f| pixels(f) != blank));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_regen(w, cx))).unwrap();
    pump(cx, &|cx| !view.read(cx).ui.cached_view);
    let at_swap = cx.update(|cx| vp.read(cx).recorded_frames().len());
    // Later frames (each asked for, as the pointer or a highlight does).
    let t = std::time::Instant::now();
    while waiting(t) {
        if cx.update(|cx| vp.read(cx).recorded_frames().len()) >= at_swap + 3 {
            break;
        }
        cx.update(|cx| vp.update(cx, |v, cx| v.request_frame(cx)));
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let frames: Vec<Vec<u8>> = cx.update(|cx| vp.read(cx).recorded_frames()).iter().map(pixels).collect();
    let first = frames.iter().position(|f| *f != blank).expect("a frame of the cached model");
    for (i, f) in frames.iter().enumerate().skip(first) {
        assert!(*f == model, "frame {i} of {} (the swap after frame {at_swap}) isn't the model's picture", frames.len());
    }
    assert!(frames.len() >= at_swap + 3, "frames after the real display landed");
}


/// User P0 11-08: a spline saved before handle arms (the 11-06 entities) is given them on entering its sketch, in the
/// dialog's copy only; the shown display, regenerated without them, drew none and the overlay left them to the scene:
/// no arm lines until another regeneration. The overlay draws the arms the shown display doesn't, the entry
/// regenerates so the scene has them, and giving them isn't an undo step.
#[gpui::test]
fn a_spline_from_before_handle_arms_shows_its_arms_on_entering_its_sketch(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "spline-arms", Some(block));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Its spline as saved before arms: the tips, no arm lines.
    let id = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            let id = v.studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Spline", cx, |ps| {
                    let f = ps.features.iter_mut().find(|f| f.id == id).unwrap();
                    let Some(noshape_model::params::ParamValue::Sketch(mut arc)) = f.params.get("sketch").cloned() else { panic!("a sketch") };
                    let d = std::sync::Arc::make_mut(&mut arc);
                    let s = d.sketch.add_fit_spline_with_handles(&[glam::DVec2::new(0.0, 0.05), glam::DVec2::new(0.02, 0.07), glam::DVec2::new(0.04, 0.05)]).unwrap();
                    // (Arms go only with their spline: the saved form without them.)
                    let mut json = serde_json::to_value(&d.sketch).unwrap();
                    if let Some(serde_json::Value::Object(es)) = json.get_mut("entities") {
                        es.retain(|_, e| e.get("handle_of").is_none_or(serde_json::Value::is_null));
                    }
                    d.sketch = serde_json::from_value(json).unwrap();
                    assert!(d.sketch.handle_arms(s).iter().all(Option::is_none));
                    f.params.set("sketch", noshape_model::params::ParamValue::Sketch(arc));
                })
            });
            id
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    // Every arm the dialog's sketch has is drawn: by the scene (the shown display has it) or by the overlay.
    let drawn = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().expect("the sketch editor");
            let data = v.sketch_data(cx).expect("its data");
            let arms: Vec<_> = data.sketch.entities().filter(|e| e.handle_of.is_some()).map(|e| e.id).collect();
            let in_display: Vec<_> = v.display.sketches.iter().filter(|s| s.feature == id).flat_map(|s| s.curves.iter().filter(|c| c.handle).map(|c| noshape_sketch::EntityId(c.entity))).collect();
            let scene = ed.scene_arms.clone().expect("the scene's arms");
            assert!(scene.iter().all(|a| in_display.contains(a)), "the scene draws only the display's arms");
            (arms.len(), arms.iter().filter(|a| in_display.contains(a)).count())
        })
    };
    let (arms, _) = drawn(cx);
    assert_eq!(arms, 2, "given on entry");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(drawn(cx), (2, 2), "regenerated: the scene draws both");
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "not an undo step");
}

/// psui / skasm 11-18 (the user's hat15b, Sketch 1): a sketch whose stored geometry its regeneration solves elsewhere (an
/// upstream change moved it 1.1 mm) is edited where it is shown: the dialog's draft takes the solve on entering, so
/// hover, snaps and drags act on the drawn lines (its line lit with the pointer 30 px beside it, a click on it took the
/// region). Not an undo step.
#[gpui::test]
fn an_opened_sketch_is_edited_where_its_solve_shows_it(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[0, 0], [40, 10]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "solved-draft", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Stored as drawn, with a Horizontal its line doesn't hold yet (as a sketch whose upstream moved).
    let (id, line) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            let id = v.studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id;
            let mut line = None;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Horizontal", cx, |ps| {
                    let f = ps.features.iter_mut().find(|f| f.id == id).unwrap();
                    let Some(noshape_model::params::ParamValue::Sketch(mut arc)) = f.params.get("sketch").cloned() else { panic!("a sketch") };
                    let d = std::sync::Arc::make_mut(&mut arc);
                    let l = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
                    d.sketch.add_constraint(noshape_sketch::ConstraintKind::Horizontal { a: l, b: None }).unwrap();
                    line = Some(l);
                    f.params.set("sketch", noshape_model::params::ParamValue::Sketch(arc));
                })
            });
            (id, line.unwrap())
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let ends = |sk: &noshape_sketch::Sketch| match sk.curve(line) {
        Some(noshape_sketch::Curve2::Line { a, b }) => (a, b),
        _ => panic!("the line"),
    };
    let stored = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.studio(cx).unwrap().features.iter().find(|f| f.id == id).and_then(|f| match f.params.get("sketch") {
            Some(noshape_model::params::ParamValue::Sketch(d)) => Some(ends(&d.sketch)),
            _ => None,
        });
        d.unwrap()
    });
    assert!((stored.1.y - stored.0.y).abs() > 1e-3, "stored slanted: {stored:?}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.as_ref().is_some_and(|ed| ed.draft_solved));
    let (draft, solved) = cx.update(|cx| {
        let v = view.read(cx);
        let solved = v.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == id)).map(|s| ends(&s.sketch)).unwrap();
        (ends(&v.sketch_data(cx).unwrap().sketch), solved)
    });
    assert!((solved.1.y - solved.0.y).abs() < 1e-9, "the solve levels it: {solved:?}");
    assert!(draft.0.distance(solved.0) < 1e-12 && draft.1.distance(solved.1) < 1e-12, "the draft is the solve: {draft:?} vs {solved:?}");
    assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "not an undo step");
}

/// User P0 (lead 11-09, help "Custom features"): a feature clicked in Add custom features joins the toolbar with
/// live's toast and shows as added; clicked again it comes off (no second entry); a Feature Studio's row adds all its
/// features; the list is alphabetical and every open Part Studio follows it (an account setting).
#[gpui::test]
fn add_custom_features_toggles_adds_all_and_sorts(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "custom-toggle");
    let source = r#"FeatureScript 3044;
import(path : "onshape/std/common.fs", version : "3044.0");
annotation { "Feature Type Name" : "Zeta probe" }
export const zetaProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
    });
annotation { "Feature Type Name" : "alpha probe" }
export const alphaProbe = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
    });
"#;
    let (zeta, alpha) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut fs = None;
            v.doc.update(cx, |doc, cx| {
                doc.edit_document("Add a Feature Studio", cx, |d| fs = Some(d.add_tab("Probes", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(source)))));
                let _ = doc.custom_features();
            });
            let fs = fs.expect("the studio");
            (noshape_model::custom::type_id(fs, "zetaProbe"), noshape_model::custom::type_id(fs, "alphaProbe"))
        })
    });
    let mine = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.toolbar.custom_features.iter().map(|f| f.name.clone()).collect::<Vec<_>>());
    cx.update(|cx| view.update(cx, |v, _| v.ui.toolbar.custom_features.clear()));
    // A click adds it, with live's toast (fs-ps-acf-click-adds).
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_my_feature(&zeta, Some("version V1".into()), cx)));
    assert_eq!(mine(cx), ["Zeta probe"]);
    let toast = cx.update(|cx| view.read(cx).message.clone().map(|(_, m)| m));
    assert_eq!(toast.as_deref(), Some("Custom feature \"Zeta probe\" was added to your toolbar from version V1."));
    // Again: off the toolbar, its toast gone; not a second entry.
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_my_feature(&zeta, Some("version V1".into()), cx)));
    assert!(mine(cx).is_empty(), "the second click takes it off");
    assert!(cx.update(|cx| view.read(cx).message.is_none()));
    // The studio's row: both, alphabetical (help: "Onshape automatically lists custom features alphabetically").
    cx.update(|cx| view.update(cx, |v, cx| v.add_all_my_features(&[zeta.clone(), alpha.clone()], None, cx)));
    assert_eq!(mine(cx), ["alpha probe", "Zeta probe"]);
    // All on: the row takes them all off.
    cx.update(|cx| view.update(cx, |v, cx| v.add_all_my_features(&[zeta.clone(), alpha.clone()], None, cx)));
    assert!(mine(cx).is_empty());
    // Account-wide: another Part Studio view reloads the saved list when it draws.
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_my_feature(&alpha, None, cx)));
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.my_custom_rev = 0;
        v.ui.toolbar.custom_features.clear();
        v.reload_my_features_if_changed(cx);
    }));
    assert_eq!(mine(cx), ["alpha probe"], "the saved list, reloaded");
    // The panel shows it as added.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_add_custom_features(w, cx))).unwrap();
    let added = cx.update(|cx| view.read(cx).ui.add_features.as_ref().map(|a| a.panel.read(cx).added().contains(&alpha)));
    assert_eq!(added, Some(true));
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_my_feature(&alpha, None, cx)));
}

/// Help "Custom features": a custom feature in the Feature list that isn't on the user's toolbar (removed, or a
/// shared document's) is offered by "Linked custom features in this Part Studio" ▾; on the toolbar, it isn't.
#[gpui::test]
fn linked_custom_features_offer_a_used_feature_not_on_the_toolbar(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "custom-linked");
    noshape_model::custom::set_external_tab_loader(noshape_ops::derived::external_tab);
    // Another document with the feature, at its V1.
    let dir = std::env::temp_dir().join(format!("noshape-ui-custom-linked-src-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src_path = dir.join("probes.noshape");
    let _ = std::fs::remove_file(&src_path);
    let source = "FeatureScript 3044;\nimport(path : \"onshape/std/common.fs\", version : \"3044.0\");\nannotation { \"Feature Type Name\" : \"Linked probe\" }\nexport const linkedProbe = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {\n    }\n    {\n    });\n";
    let mut doc = noshape_model::Document::new();
    let fs = doc.add_tab("Probes", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(source)));
    let mut session = noshape_ops::session::Session::create(&src_path, doc).unwrap();
    let mv = session.head().unwrap();
    session.create_version("V1", "").unwrap();
    drop(session);
    let key = noshape_ops::derived::ExternalRef { path: src_path.canonicalize().unwrap(), microversion: mv, tab: fs.to_string() }.key();
    assert!(noshape_model::custom::external_studio(&key).is_some(), "the other document's studio compiles");
    let type_id = noshape_model::custom::studio_type_id(&key, "linkedProbe");
    // Used in this Part Studio, not on the toolbar.
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.ui.toolbar.custom_features.clear();
            let (tab, units) = (v.tab, v.doc.read(cx).session.doc.settings.units);
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Insert the linked probe", cx, |ps| {
                    let f = ps.new_feature(&type_id, &units).expect("the linked feature's type");
                    ps.features.push(f);
                });
            });
        })
    });
    draw(cx, window);
    let linked = cx.update(|cx| view.update(cx, |v, cx| v.linked_custom_tools(cx).is_some()));
    assert!(linked, "offered while not on the toolbar");
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_my_feature(&type_id, None, cx)));
    let linked = cx.update(|cx| view.update(cx, |v, cx| v.linked_custom_tools(cx).is_some()));
    assert!(!linked, "on the toolbar: not linked any more");
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_my_feature(&type_id, None, cx)));
}

/// Delete part's preview outlines the part it removes (live 10-27), computed off the UI thread and kept: a refresh
/// (a hover) reuses it instead of computing it again (20-28 ms each on c2-bottle-split's Split 1).
#[gpui::test]
fn a_removed_parts_outline_is_computed_once_off_the_ui_thread(cx: &mut TestAppContext) {
    let (window, view, _top, _) = block_part(cx, "removed-outline");
    let body = cx.update(|cx| view.read(cx).display.bodies.first().map(|b| b.id.clone()).expect("the block"));
    view.update(cx, |v, _| v.selection = vec![Reference::Body(body.clone())]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("deleteBodies", w, cx))).unwrap();
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        v.pending.is_none() && v.ui.preview_before.is_some() && v.display.body(&body).is_none()
    });
    wait_until(cx, window, |cx| view.read(cx).ui.removed_outline.as_ref().is_some_and(|(_, o)| o.is_some()));
    let key = cx.update(|cx| view.read(cx).ui.removed_outline.as_ref().map(|(k, _)| k.clone()));
    // A refresh keeps it: no second computation (the slot doesn't go back to computing).
    cx.update(|cx| view.update(cx, |v, cx| v.refresh_scene(false, cx)));
    let after = cx.update(|cx| view.read(cx).ui.removed_outline.as_ref().map(|(k, o)| (k.clone(), o.is_some())));
    assert_eq!(after, key.map(|k| (k, true)));
}

/// User P0 (lead 11-10): selecting two big imported parts froze the app for 51 s while the readout measured them on
/// the UI thread. Whole parts aren't measured (live 2463), and the rest is a background task keyed by the selection:
/// the frame that shows the selection draws without it (no readout yet), and the readout, the Measure panel and its
/// lines take it when it arrives. Two many-faced prisms stand in for the user's parts.
#[gpui::test]
fn a_selections_measurement_doesnt_hold_up_the_frame(cx: &mut TestAppContext) {
    // A 96-sided star prism and a copy 50 mm along X: many faces each.
    let star = |cx0: f64| -> Vec<serde_json::Value> {
        let pts: Vec<[f64; 2]> = (0..96).map(|i| {
            let a = i as f64 * std::f64::consts::TAU / 96.0;
            let r = if i % 2 == 0 { 25.0 } else { 21.0 };
            [cx0 + r * a.cos(), r * a.sin()]
        }).collect();
        (0..96).map(|i| serde_json::json!({ "line": [pts[i], pts[(i + 1) % 96]] })).collect()
    };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": star(0.0) },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "30 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": star(50.0) },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "30 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "measure-off-thread", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2);
    let bodies: Vec<Reference> = cx.update(|cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone())).collect());
    assert_eq!(bodies.len(), 2, "the two prisms");
    // Two whole parts: nothing to measure, no task (live 2463).
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = bodies.clone();
        cx.notify();
    }));
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).measure_cache.is_none(), "whole parts aren't measured"));
    // A face of each: measured off the UI thread.
    let parts: Vec<Reference> = cx.update(|cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.face_refs[0].clone()).collect());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = parts.clone();
        cx.notify();
    }));
    // One frame, the background threads held: it draws with the measurement pending, not computed in it.
    cx.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.update(|cx| {
        let c = view.read(cx).measure_cache.as_ref().expect("the measurement started by the frame");
        assert!(c.selection == parts && c.results.is_none(), "measured on the UI thread");
    });
    // The task runs; the readout takes its result.
    draw(cx, window);
    cx.update(|cx| {
        let c = view.read(cx).measure_cache.as_ref().unwrap();
        let r = c.results.as_ref().expect("the measurement arrived");
        assert!(r.iter().any(|(l, _)| l == "Min dist"), "two parts' distance rows: {:?}", r.iter().map(|(l, _)| l).collect::<Vec<_>>());
    });
    // Another selection drops the old one's result; its own comes on.
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = vec![parts[0].clone()];
        cx.notify();
    }));
    cx.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.update(|cx| assert!(view.read(cx).measure_cache.as_ref().is_some_and(|c| c.selection.len() == 1 && c.results.is_none())));
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).measure_cache.as_ref().is_some_and(|c| c.selection.len() == 1 && c.results.is_some())));
    // The face deselected beside its part: no readout stays (live tm460-list-highlight s30).
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = vec![parts[0].clone(), bodies[0].clone()];
        cx.notify();
    }));
    draw(cx, window);
    cx.update(|cx| assert!(!view.read(cx).ui.measure_readout.is_empty(), "the face's readout"));
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = vec![bodies[0].clone()];
        cx.notify();
    }));
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).ui.measure_readout.is_empty(), "a part alone has no readout: {:?}", view.read(cx).ui.measure_readout));
}

/// Mass properties (lead 11-10, after the measure P0): the parts' mass properties are worked out off the UI thread,
/// once per parts and model, not in every frame of the dialog: the frame that opens it draws with them pending.
#[gpui::test]
fn mass_properties_dont_hold_up_the_frame(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "mass-off-thread");
    let part = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone()))).expect("the part");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selection = vec![part.clone()];
        v.show_mass = true;
        cx.notify();
    }));
    cx.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.update(|cx| assert!(view.read(cx).ui.mass_job.as_ref().is_some_and(|j| j.value.is_none()), "worked out in the frame"));
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let mp = v.ui.mass_job.as_ref().and_then(|j| j.value.clone()).and_then(|(mp, _)| mp).expect("the mass properties arrived");
        assert!(mp.volume > 0.0, "{mp:?}");
    });
    // Another frame doesn't start it again.
    let before = cx.update(|cx| view.read(cx).ui.mass_job.as_ref().map(|j| j.key.clone()));
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).ui.mass_job.as_ref().is_some_and(|j| Some(j.key.clone()) == before && j.value.is_some())));
}

/// Show center of mass (lead 11-10, the synchronous calls list): worked out off the UI thread, the marker comes when it
/// is known; a second click while it is under way takes it back.
#[gpui::test]
fn center_of_mass_is_worked_out_off_the_click(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "com-off-thread");
    let body = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.id.clone())).expect("the part");
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_center_of_mass(&body, cx)));
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.com.is_none() && v.ui.com_task.is_some(), "worked out on the click");
    });
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).ui.com.as_ref().is_some_and(|(b, _)| *b == body), "the marker"));
    cx.update(|cx| view.update(cx, |v, cx| v.toggle_center_of_mass(&body, cx)));
    cx.update(|cx| assert!(view.read(cx).ui.com.is_none() && view.read(cx).ui.com_task.is_none(), "hidden"));
    // Shown and hidden again before it arrives: nothing shows.
    cx.update(|cx| view.update(cx, |v, cx| {
        v.toggle_center_of_mass(&body, cx);
        v.toggle_center_of_mass(&body, cx);
    }));
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).ui.com.is_none(), "taken back"));
}

/// The curvature map (lead 11-10): its colours over every mesh are worked out off the UI thread; the plain shading
/// shows until they arrive, then the scene takes them.
#[gpui::test]
fn the_curvature_map_is_worked_out_off_the_frame(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "curvature-off-thread");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_analysis(crate::part_studio::analysis::Analysis::Curvature, w, cx))).unwrap();
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.curvature_job.is_some() && v.opts.vertex_colors.is_none(), "plain shading while it is worked out");
    });
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.ui.curvature_job.is_none() && v.opts.vertex_colors.is_some(), "the curvature colours in the scene");
    });
}

/// Live 2468: New sketch… on a face of the flat sketches inside the flat view: the flat view shows the sketch (not
/// the parts), takes the tool's clicks, and the sketch ends on the flat (shown only there).
#[gpui::test]
fn a_sketch_on_the_flat_is_drawn_in_the_flat_view(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    cx.update(|cx| cx.bind_keys(super::entry_key_bindings()));
    crate::part_studio_hooks::register_for_tests();
    let dir = std::env::temp_dir().join(format!("noshape-ui-flat-sketch-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let r = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[0, 0], [60, 40]] }));
        call(&mut ctx, "feature_add", json!({ "type": "sheetMetalStart", "params": { "process": "THICKEN", "regions": [r["regions"][0]["id"]], "thickness": "2 mm", "radius": "2 mm" } }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap().id;
    let gpu = Gpu::headless().unwrap();
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        // As every app window: its menus (a list row's right-click) draw in it.
        let (w, _) = crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| test_view(doc, tab, gpu, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    wait_until(cx, window, |cx| view.read(cx).context.as_ref().is_some_and(|c| !c.sheet_metal.is_empty()));
    // The Sheet metal table and flat view, its flat built.
    cx.update(|cx| view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::SheetMetal);
        cx.notify();
    }));
    wait_until(cx, window, |cx| view.read(cx).flat_view.is_some() && view.read(cx).flat_cache.as_ref().is_some_and(|c| c.parts.iter().any(|p| p.1.is_ok())));
    // The flat's top face (its largest face facing +Z).
    let (part, top) = cx.update(|cx| {
        let v = view.read(cx);
        let ctx = v.context.as_ref().unwrap();
        let part = ctx.bodies.iter().find(|b| ctx.sheet_metal.contains_key(&b.id)).unwrap().id.clone();
        let solid = noshape_model::sheetmetal::flat_pattern_for(ctx, &part).unwrap().flat_view_solid().unwrap();
        let top = solid.faces().iter().enumerate().filter(|(_, f)| f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().z > 0.999)).max_by(|a, b| a.1.area().unwrap_or(0.0).total_cmp(&b.1.area().unwrap_or(0.0))).unwrap().0;
        // It shows the plate's top face, as seen from Top (Flip direction up off: the model's up is +Z; qa
        // session-sm-1119, live's flat view): the face the main view lights for it.
        let shown = noshape_model::sheetmetal::flat_face_counterpart(ctx, &noshape_model::sheetmetal::flat_face_name(&part, top)).expect("the part's face");
        let Reference::Face(n) = &shown else { panic!("{shown:?}") };
        let body = ctx.body(&part).unwrap();
        let fi = *body.find_faces(n).first().expect("on the part");
        let pl = body.shape.faces()[fi].face_plane().unwrap().unwrap();
        assert!(pl.unit_normal().z > 0.999 && (pl.origin.z - 2e-3).abs() < 1e-9, "{pl:?}");
        (part, top)
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Face(noshape_model::sheetmetal::flat_face_name(&part, top))];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    let fvp = cx.update(|cx| view.read(cx).flat_sketch_vp(cx)).expect("sketching in the flat view");
    assert!(cx.update(|cx| view.read(cx).flat_view.as_ref().unwrap().read(cx).sketching()), "the flat view shows the sketch");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    // Two clicks in the flat view at the flat's (10, 10) and (40, 30) mm: a line there.
    let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| fvp.read(cx).project(glam::DVec3::new(x * 1e-3, y * 1e-3, 0.0))).expect("on screen");
    for (x, y) in [(10.0, 10.0), (40.0, 30.0)] {
        let p = at(cx, x, y);
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.active_vp = Some(fvp.clone());
                for ev in [
                    ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() },
                    ViewportEvent::ToolDown { position: p, modifiers: Modifiers::default(), click_count: 1 },
                    ViewportEvent::ToolUp { position: p, modifiers: Modifiers::default() },
                ] {
                    v.on_viewport_event(&fvp, &ev, w, cx);
                }
                v.active_vp = None;
            });
        })
        .unwrap();
        draw(cx, window);
    }
    let data = cx.update(|cx| view.read(cx).sketch_data(cx)).expect("the sketch");
    let line = data.sketch.entities().filter_map(|e| match data.sketch.curve(e.id) {
        Some(noshape_sketch::Curve2::Line { a, b }) => Some((a, b)),
        _ => None,
    }).next().expect("a line");
    let near = |p: DVec2, q: (f64, f64)| (p - DVec2::new(q.0 * 1e-3, q.1 * 1e-3)).length() < 0.5e-3;
    let frame = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().frame);
    let w = |p: DVec2| { let q = frame.to_world(p); DVec2::new(q.x, q.y) };
    assert!(near(w(line.0), (10.0, 10.0)) && near(w(line.1), (40.0, 30.0)), "{:?} {:?}", w(line.0), w(line.1));
}

/// A flat sketch's region preselected, Extrude opens as the flat's (live q-flat-ops-1119): "Extrude 1" with only
/// Add | Remove and the region (no depth, end type or creation type).
#[gpui::test]
fn extrude_on_a_flat_region_opens_the_flat_form(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::part_studio_hooks::register_for_tests();
    let dir = std::env::temp_dir().join(format!("noshape-ui-flat-extrude-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ui.noshape");
    let _ = std::fs::remove_file(&path);
    {
        use serde_json::json;
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let r = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[0, 0], [60, 40]] }));
        call(&mut ctx, "feature_add", json!({ "type": "sheetMetalStart", "params": { "process": "THICKEN", "regions": [r["regions"][0]["id"]], "thickness": "2 mm", "radius": "2 mm" } }));
        let faces = call(&mut ctx, "sheetmetal_table", json!({}))["flat_faces"].as_array().unwrap().clone();
        let num = |v: &serde_json::Value| v.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| v.as_f64()).unwrap_or(f64::NAN);
        let top = faces.iter().filter(|f| num(&f["normal"][2]) > 0.999).max_by(|a, b| num(&a["area"]).total_cmp(&num(&b["area"]))).unwrap().clone();
        let s2 = call(&mut ctx, "sketch_create", json!({ "plane": top["id"] }))["sketch"].clone();
        call(&mut ctx, "sketch_draw", json!({ "sketch": s2, "tool": "corner_rectangle", "points": [[-5, -5], [5, 5]] }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap().id;
    let gpu = Gpu::headless().unwrap();
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        let (w, _) = crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| test_view(doc, tab, gpu, window, cx));
            view = Some(v.clone());
            cx.new(|_| Workspace(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    wait_until(cx, window, |cx| view.read(cx).context.as_ref().is_some_and(|c| !c.flat_sketches.is_empty()));
    let region = cx.update(|cx| {
        let v = view.read(cx);
        let sketch = *v.context.as_ref().unwrap().flat_sketches.keys().next().unwrap();
        let sk = v.display.sketches.iter().find(|s| s.feature == sketch).expect("the flat sketch shown");
        Reference::SketchRegion { sketch, key: sk.regions[0].key.clone() }
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![region.clone()];
            v.start_feature("extrude", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some());
    let (domain, shown) = cx.update(|cx| {
        let d = view.read(cx).edit.as_ref().unwrap().dialog.read(cx);
        let p = &d.feature.params;
        (p.enum_("domain").to_string(), d.ty.params.iter().filter(|s| s.is_visible(p)).map(|s| s.id).collect::<Vec<_>>())
    });
    assert_eq!((domain.as_str(), shown), ("FLAT", vec!["flatOperationType", "entities"]));
}

/// Every kind of plane right-clicked in the graphics, unselected and selected: Top, Front and Right and a Plane
/// feature's. The menu is built while the view is being updated: the default planes' read the view for their selection
/// there and crashed the app (v0.4.46, 2347771e). Selected, it adds Clear selection (live PLANE-MENU-SELECTED). A default
/// plane's is the viewport's, not its row's (live ctx-menus-1117 plane-top-graphics, qa MENU-PLANE-GRAPHICS).
#[gpui::test]
fn every_kind_of_plane_right_clicked_in_the_graphics_opens_its_menu(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "plane-graphics-menu");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Add plane", cx, |ps| {
                    let mut f = ps.new_feature("cPlane", &noshape_units::UnitPrefs::default()).expect("Plane");
                    f.params.set("entities", noshape_model::ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
                    f.params.set("offset", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("10 mm")));
                    ps.features.push(f);
                })
            });
        })
    });
    wait_until(cx, window, |cx| view.read(cx).display.planes.len() == 4);
    let feature_plane = cx.update(|cx| view.read(cx).display.planes.iter().map(|p| p.reference.clone()).find(|r| matches!(r, Reference::FeaturePlane(_)))).expect("Plane 1");
    let menu = |cx: &mut TestAppContext, r: &Reference| {
        let t = noshape_scene::builder::PickTarget { reference: r.clone(), kind: noshape_scene::builder::PickKind::Plane, anchor: None };
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(Some(t), gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default())
    };
    let planes = [Reference::Plane(DatumPlane::Top), Reference::Plane(DatumPlane::Front), Reference::Plane(DatumPlane::Right), feature_plane];
    for r in &planes {
        for selected in [false, true] {
            cx.update_window(window, |_, _, cx| view.update(cx, |v, _| v.selection = if selected { vec![r.clone()] } else { Vec::new() })).unwrap();
            let rows = menu(cx, r);
            assert!(rows.iter().any(|l| l == "New sketch…") && rows.iter().any(|l| l == "Offset plane…"), "{r:?} selected {selected}: {rows:?}");
            if let Reference::Plane(p) = r {
                assert_eq!(rows.iter().any(|l| l == "Clear selection"), selected, "{r:?} selected {selected}: {rows:?}");
                let name = format!("{p:?}");
                let mut want = vec!["New sketch…", "Offset plane…", "Size to Part Studio", "———", "Hide {name} plane", "Hide other planes", "Hide all planes", "Section view…", "———"];
                if selected {
                    want.push("Clear selection");
                }
                want.extend(["Select", "Select other…", "———", "Zoom to fit", "Zoom to selection", "View normal to"]);
                let want: Vec<String> = want.iter().map(|l| l.replace("{name}", &name)).collect();
                assert_eq!(rows, want, "{r:?} selected {selected}");
            }
        }
    }
}

/// Select other's rows with the pointer `off` px from `at_mm`, at live's zoom (0.275365 mm/px, its sel27 takes).
fn select_other_rows_at_live_zoom(cx: &mut TestAppContext, start: &str, at_mm: [f64; 3], offs: &[f64]) -> Vec<Vec<String>> {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, &format!("so-reach-{start}"), Some(starts[start].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    offs.iter()
        .map(|&dy| {
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    v.viewport.update(cx, |vp, _| {
                        let h = vp.size().y;
                        let per = vp.camera.world_per_pixel(h) / vp.camera.distance;
                        vp.camera.distance = 0.000_275_365 / per;
                    });
                    let at = v.viewport.read(cx).project(glam::DVec3::from_array(at_mm) * 0.001).expect("on screen") + DVec2::new(0.0, dy);
                    v.ui.pointer = Some(at);
                    v.ui.select_other = None;
                    v.select_other_from_menu(cx);
                    v.ui_state(w, cx)["list"]["rows"].as_array().into_iter().flatten().filter_map(|r| r.as_str().map(String::from)).collect()
                })
            })
            .unwrap()
        })
        .collect()
}

/// Live sel27-other-keeps-pick: ` with the pointer by the block's top front edge lists a face first, then the edge
/// among the rest (live: "Face of Extrude 1", "Front plane", "Part 1", "Edge of Extrude 1", …); either side of it.
#[gpui::test]
fn select_other_by_a_near_edge_lists_a_face_first(cx: &mut TestAppContext) {
    let live = ["Face of Extrude 1", "Front plane", "Part 1", "Edge of Extrude 1", "Face of Extrude 1", "Top plane", "Face of Extrude 1", "Right plane"];
    let mut want: Vec<&str> = live.to_vec();
    want.sort();
    for rows in select_other_rows_at_live_zoom(cx, "block", [20.0, 0.0, 10.0], &[-1.0, 1.0]) {
        let mut got: Vec<&str> = rows.iter().map(String::as_str).collect();
        assert_eq!(got.first(), Some(&"Face of Extrude 1"), "{rows:?}");
        got.sort();
        assert_eq!(got, want, "{rows:?}");
    }
}

/// Live sel27-other-rclick-overlap: Select other… on Part 2's top reaches its two top edges 10.1 px away (and their
/// side face) but not Part 1's edge 11.9 px away.
#[gpui::test]
fn select_other_reaches_edges_ten_px_away(cx: &mut TestAppContext) {
    let live = ["Front plane", "Edge of Extrude 2", "Face of Extrude 2", "Face of Extrude 2", "Face of Extrude 2", "Part 2", "Edge of Extrude 2", "Face of Extrude 1", "Part 1", "Face of Extrude 1", "Top plane"];
    let mut want: Vec<&str> = live.to_vec();
    want.sort();
    for rows in select_other_rows_at_live_zoom(cx, "overlap", [40.0, 15.0, 15.0], &[-0.5, 0.0, 0.5]) {
        let mut got: Vec<&str> = rows.iter().map(String::as_str).collect();
        assert_eq!(got.first(), Some(&"Front plane"), "{rows:?}");
        got.sort();
        assert_eq!(got, want, "{rows:?}");
    }
}

/// Live2 sketch-face-edge-menu-rows s27: Select other… on the block's top front edge from an empty sketch on the top
/// face, seen from the top: the face the sketch sits on ("Face of Sketch 2") first, the edge-on Front plane, the
/// three faces and two edges along the ray; no "Part 1" and no Top plane (parallel to the sketch).
#[gpui::test]
fn select_other_in_a_sketch_on_a_face(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "so-sketch-face", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let top = cx.update(|cx| {
        let b = &view.read(cx).display.bodies[0];
        let m = &b.mesh;
        let flat = |&(first, count): &(u32, u32)| m.indices[first as usize..(first + count) as usize].iter().all(|&i| (m.positions[i as usize][2] - 0.01).abs() < 1e-6);
        m.face_ranges.iter().position(flat).map(|i| b.face_refs[i].clone()).expect("the top face")
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![top];
            v.start_feature("sketch", w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let rows = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.viewport.update(cx, |vp, _| {
                    vp.camera.rotation = noshape_render::Camera::look_rotation(glam::DVec3::NEG_Z, glam::DVec3::Y);
                    let per = vp.camera.world_per_pixel(vp.size().y) / vp.camera.distance;
                    vp.camera.distance = 0.000_028_153 / per;
                });
                v.ui.pointer = Some(v.viewport.read(cx).project(glam::DVec3::new(0.01, 0.0, 0.01)).expect("on screen"));
                v.ui.select_other = None;
                v.select_other_from_menu(cx);
                v.ui_state(w, cx)["list"]["rows"].as_array().into_iter().flatten().filter_map(|r| r.as_str().map(String::from)).collect::<Vec<_>>()
            })
        })
        .unwrap();
    let live = ["Face of Sketch 2", "Front plane", "Face of Extrude 1", "Face of Extrude 1", "Edge of Extrude 1", "Face of Extrude 1", "Edge of Extrude 1"];
    assert_eq!(rows.first().map(String::as_str), Some(live[0]), "{rows:?}");
    let mut got: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut want = live.to_vec();
    got.sort();
    want.sort();
    assert_eq!(got, want, "{rows:?}");
}

#[path = "feel_tests.rs"]
mod feel;
#[path = "bspline_pick_tests.rs"]
mod bspline;
#[path = "hover_matrix_tests.rs"]
mod hover_matrix;
#[path = "snap_matrix_tests.rs"]
mod snaps;
#[path = "list_feel_tests.rs"]
mod list;
#[path = "measure_feel_tests.rs"]
mod measure;
#[path = "measure_matrix_tests.rs"]
mod measure_matrix;
#[path = "nav_feel_tests.rs"]
mod nav;
#[path = "chrome_feel_tests.rs"]
mod chrome;
#[path = "toolbar_highlight_tests.rs"]
mod toolbar_highlight;
#[path = "sm_feel_tests.rs"]
mod sm;
#[path = "sketchtools_feel_tests.rs"]
mod sketchtools;
#[path = "editing_feel_tests.rs"]
mod editing;
#[path = "history_tests.rs"]
mod history;
#[path = "dialogs_feel_tests.rs"]
mod dialogs;
#[path = "latency_tests.rs"]
mod latency;
#[path = "fields_feel_tests.rs"]
mod fields;
#[path = "feedback_feel_tests.rs"]
mod feedback;
#[path = "sketch_hover_feel_tests.rs"]
mod sketch_hover;
#[path = "sketch_label_feel_tests.rs"]
mod sketch_label;
#[path = "sketch_glyph_feel_tests.rs"]
mod sketch_glyph;
#[path = "sketch_box_feel_tests.rs"]
mod sketch_box;
#[path = "sketch_gesture_feel_tests.rs"]
mod sketch_gesture;
#[path = "export_feel_tests.rs"]
mod export_feel;
#[path = "ps_audit_feel_tests.rs"]
mod audit;
#[path = "shortcut_matrix_tests.rs"]
mod shortcut_matrix;

/// Qa SKT-USE-HOVER (live sketch-tools-1123 use-convert, sk23 use-0-hover-vertex): seen from above, the Use tool on a
/// top corner of the block offers an edge of the top face running across the screen, never the upright edge seen end on
/// (it projects to a point: nothing lit).
#[gpui::test]
fn use_on_a_corner_from_above_offers_an_edge_across_the_screen(cx: &mut TestAppContext) {
    let (window, view, _, _, a, _) = sketch_on_top_face(cx, "use-corner-edge", Tool::Use);
    cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    })));
    draw(cx, window);
    let (edge, span) = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        let corner = vp.project(v.sketch.as_ref().unwrap().frame.to_world(a)).expect("the corner on screen");
        let edge = v.model_edge_at(corner, cx).expect("an edge offered at the corner");
        let body = v.display.bodies.iter().find(|b| b.edge_refs.contains(&edge)).unwrap();
        let pl = &body.mesh.edges[body.edge_refs.iter().position(|e| *e == edge).unwrap()];
        let ends = [pl[0], *pl.last().unwrap()].map(|p| vp.project(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).unwrap());
        (edge, (ends[1] - ends[0]).abs())
    });
    assert!(span.max_element() > 20.0 && span.x >= span.y, "{edge:?}: on screen {span:?}, an edge running across it (live: the edge along x)");
}

/// qa FLOW-USE-OWN-FACE-REFUSED (live behaviours "Use (u) on the face projected only its 4 outer edges"): in a sketch
/// on the block's top face, Use with the pointer inside that face uses its outer loop.
#[gpui::test]
fn use_inside_the_sketchs_own_face_uses_its_outline(cx: &mut TestAppContext) {
    let (window, view, _, _, _, _) = sketch_on_top_face(cx, "use-own-face", Tool::Use);
    let c = block_centre(cx, &view);
    let p = on_screen(cx, &view, c);
    // The face the sketch is on, as the GPU picks it under the pointer.
    let face_pick = cx.update(|cx| {
        let v = view.read(cx);
        let frame = v.sketch.as_ref().unwrap().frame;
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let top = body.face_refs.iter().find(|r| v.frame_of_ref(r).is_some_and(|f| (f.origin - frame.origin).dot(frame.normal).abs() < 1e-9 && f.normal.dot(frame.normal).abs() > 0.999)).expect("the top face").clone();
        v.built.as_ref().unwrap().picks.ids_for(&top).first().copied().expect("the top face is pickable")
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(p));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(face_pick)), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let hovered = cx.update(|cx| {
        let v = view.read(cx);
        let gpu = v.ui.sketch_gpu_hover;
        let refs = gpu.map(|(g, r)| [g, r].map(|i| i.and_then(|i| v.built.as_ref()?.picks.get(i).map(|t| t.reference.clone()))));
        format!("hover {:?}, gpu {gpu:?} -> {refs:?}", v.hover)
    });
    click(cx, window, &view, (p.x, p.y));
    let (lines, message) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let lines = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && e.external).count();
        (lines, v.sketch.as_ref().unwrap().message.clone())
    });
    assert_eq!((lines, message), (4, None), "{hovered}");
}

/// Live2 hover-gaps-1211 (sketch on the block's top, `l`): with the Line tool the face being sketched on lights under
/// the pointer (#FFC685), as with no tool.
#[gpui::test]
fn the_line_tool_lights_the_face_being_sketched_on(cx: &mut TestAppContext) {
    let Some(_gpu) = feel::gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _, _, _) = sketch_on_top_face(cx, "line-own-face", Tool::Line);
    let c = block_centre(cx, &view);
    let p = on_screen(cx, &view, c);
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let frame = v.sketch.as_ref().unwrap().frame;
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        body.face_refs.iter().find(|r| v.frame_of_ref(r).is_some_and(|f| (f.origin - frame.origin).dot(frame.normal).abs() < 1e-9 && f.normal.dot(frame.normal).abs() > 0.999)).expect("the top face").clone()
    });
    let pointer = feel::Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, p + DVec2::new(0.0, 6.0));
    pointer.move_to(cx, &view, p);
    pointer.frames(cx, &view);
    let (hover, raw) = cx.update(|cx| {
        let v = view.read(cx);
        let gpu = v.ui.sketch_gpu_hover;
        let refs = gpu.map(|(g, r)| [g, r].map(|i| i.and_then(|i| v.built.as_ref()?.picks.get(i).map(|t| t.reference.clone()))));
        (v.hover.clone(), format!("{refs:?}"))
    });
    assert_eq!(hover, Some(top), "the face under the pointer lit with the Line tool (picked {raw})");
}

/// Live of468-use-face: in a sketch on the block's top, a click inside the face selects it (the sketch's face, its
/// imprinted piece: "FACE" of the Sketch); Use (u) then takes its 4 edges.
#[gpui::test]
fn a_click_inside_the_own_face_selects_it_and_use_takes_its_edges(cx: &mut TestAppContext) {
    let (window, view, _, _, _, _) = sketch_on_top_face(cx, "select-own-face", Tool::Select);
    let c = block_centre(cx, &view);
    let p = on_screen(cx, &view, c);
    let piece = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let shown = v.display.sketches.iter().find(|s| s.feature == ed.feature).expect("the sketch shown");
        let r = shown.regions.iter().find(|r| r.imprinted).expect("the face's imprinted piece");
        v.built.as_ref().unwrap().picks.ids_for(&Reference::SketchRegion { sketch: ed.feature, key: r.key.clone() }).first().copied().expect("the piece is pickable")
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(p));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(piece)), w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: p, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: p, modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selected_regions.len());
    assert_eq!(picked, 1, "the face selected");
    let items = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["selection"]["items"].clone()).unwrap();
    assert_eq!((items[0]["kind"].as_str(), items[0]["owner"].as_str().map(|o| o.starts_with("Sketch"))), (Some("FACE"), Some(true)), "{items}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Use, w, cx))).unwrap();
    let lines = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && e.external).count());
    assert_eq!(lines, 4, "Use takes the face's edges");
}

/// Live of468-offset-face s14: Offset clicked inside the sketch's own face offsets its loop, and the selection is the
/// face (one FACE of the part), not its edges.
#[gpui::test]
fn offset_inside_the_own_face_reads_as_the_face(cx: &mut TestAppContext) {
    let (window, view, _, _, _, _) = sketch_on_top_face(cx, "offset-own-face", Tool::Offset);
    let c = block_centre(cx, &view);
    let p = on_screen(cx, &view, c);
    let piece = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let shown = v.display.sketches.iter().find(|s| s.feature == ed.feature).expect("the sketch shown");
        let r = shown.regions.iter().find(|r| r.imprinted).expect("the face's imprinted piece");
        v.built.as_ref().unwrap().picks.ids_for(&Reference::SketchRegion { sketch: ed.feature, key: r.key.clone() }).first().copied().expect("the piece is pickable")
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(p));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(piece)), w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: p, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: p, modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let pending = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().offset_pending.as_ref().map_or(0, |v| v.len()));
    assert_eq!(pending, 4, "the face's loop is offset");
    let items = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["selection"]["items"].clone()).unwrap();
    assert_eq!(items.as_array().map(|a| a.iter().map(|i| i["kind"].as_str().unwrap_or("")).collect::<Vec<_>>()), Some(vec!["FACE"]), "{items}");
    // The face's area reads bottom right (live s14: "Area 1200.000 mm2").
    let measure = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"].clone()).unwrap();
    assert_eq!(measure["readout"][0]["name"], "Area", "{measure}");
}

/// Live sk547-offset-tool-hover: a line's offset pending, a click 5 mm off it on the face the sketch is on places the
/// offset and opens its distance box (the face isn't offset, no "one chain" toast).
#[gpui::test]
fn a_click_on_the_own_face_places_a_pending_offset(cx: &mut TestAppContext) {
    let (window, view, _, _, _, _) = sketch_on_top_face(cx, "offset-pending-face", Tool::Offset);
    let c = block_centre(cx, &view);
    // The click 5 mm off the line on the side away from the preview (live: previewed below, clicked above).
    let at = cx
        .update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| {
                v.with_sketch(cx, |ed, data| {
                    let l = data.sketch.add_line(c + DVec2::new(-0.005, 0.0), c + DVec2::new(0.005, 0.0));
                    ed.offset_pending = Some(vec![l]);
                    let copy = ed.offset_arrow(&data.sketch).expect("the preview's arrow").0;
                    c - (copy - c).normalize() * 0.005
                })
            })
        })
        .unwrap()
        .expect("the sketch edited");
    draw(cx, window);
    let p = on_screen(cx, &view, at);
    let piece = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let shown = v.display.sketches.iter().find(|s| s.feature == ed.feature).expect("the sketch shown");
        let r = shown.regions.iter().find(|r| r.imprinted).expect("the face's imprinted piece");
        v.built.as_ref().unwrap().picks.ids_for(&Reference::SketchRegion { sketch: ed.feature, key: r.key.clone() }).first().copied().expect("the piece is pickable")
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(p));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(piece)), w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: p, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: p, modifiers: Modifiers::default() }, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let (lines, boxed, toast) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let own = v.sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external).count();
        (own, ed.dim_edit.is_some(), ed.toast.clone())
    });
    assert_eq!((lines, boxed, toast), (2, true, None), "placed, its distance box open");
}

/// ui-parity maker-use-face-outline: a quick Use click inside the sketch's own face, before the GPU hover arrives,
/// uses its outline too.
#[gpui::test]
fn a_quick_use_click_inside_the_own_face_uses_its_outline(cx: &mut TestAppContext) {
    let (window, view, _, _, _, _) = sketch_on_top_face(cx, "use-own-face-quick", Tool::Use);
    let c = block_centre(cx, &view);
    let p = on_screen(cx, &view, c);
    click(cx, window, &view, (p.x, p.y));
    let (lines, message, turns) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let used: Vec<_> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && e.external).map(|e| e.id).collect();
        // Each line's turn about the outline's middle (live maker-*: counterclockwise along the loop, the top one leftwards).
        let mid = used.iter().filter_map(|l| d.sketch.curve(*l)).map(|c| (c.start_point() + c.end_point()) * 0.5).sum::<glam::DVec2>() / used.len() as f64;
        let turns: Vec<bool> = used.iter().filter_map(|l| d.sketch.curve(*l)).map(|c| (c.start_point() - mid).perp_dot(c.end_point() - mid) > 0.0).collect();
        (used.len(), v.sketch.as_ref().unwrap().message.clone(), turns)
    });
    assert_eq!((lines, message), (4, None));
    assert_eq!(turns, [true; 4], "every used line runs counterclockwise along the outline");
}

/// ui-parity maker-select-used-click-shift (live sketch-used-click-line s81, -shift-multiselect): a click on a used
/// line selects that sketch entity, not the model edge under it nor nothing; a quick click and one with the edge lit.
#[gpui::test]
fn a_click_on_a_used_line_selects_the_used_curve(cx: &mut TestAppContext) {
    let (window, view, _, edge_pick, a, b) = sketch_on_top_face(cx, "use-then-select", Tool::Use);
    let c = block_centre(cx, &view);
    let p = on_screen(cx, &view, c);
    click(cx, window, &view, (p.x, p.y));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let m = on_screen(cx, &view, (a + b) * 0.5);
    let picked = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let sel = v.sketch.as_ref().unwrap().selection.clone();
        (sel.iter().filter(|e| d.sketch.entity(**e).is_some_and(|x| x.external && x.kind() == noshape_sketch::EntityKind::Line)).count(), sel.len(), v.selection.clone())
    });
    click(cx, window, &view, (m.x, m.y));
    assert_eq!(picked(cx), (1, 1, vec![]), "quick click: (used lines selected, sketch selection, model selection)");
    click(cx, window, &view, (p.x + 400.0, p.y + 300.0));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        vp.update(cx, |vp, _| vp.place_pointer(m));
        v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: m, modifiers: Modifiers::default() }, w, cx);
        v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(edge_pick)), w, cx);
    }))
    .unwrap();
    draw(cx, window);
    click(cx, window, &view, (m.x, m.y));
    assert_eq!(picked(cx), (1, 1, vec![]), "the model edge lit under it");
}

/// qa FLOW-USE-OWN-FACE-REFUSED (flow 58-encl-lip): in a sketch on a filleted, shelled box's rim, Use on the rim uses its
/// outer loop (4 lines, 4 arcs).
#[gpui::test]
fn use_on_a_shelled_boxs_rim_uses_its_outer_loop(cx: &mut TestAppContext) {
    let (window, view, rim) = sketch_on_shelled_rim(cx, "use-shelled-rim");
    let (used, message, hovered) = use_at(cx, window, &view, glam::DVec3::new(0.001, 0.02, 0.03), &rim);
    assert_eq!((used, message), (8, None), "{hovered}");
}

/// Live skasm use-mid-1128 (qa FLOW-USE-OWN-FACE-REFUSED: a click on the 7 px rim took its outer edge's midpoint, 3.6
/// px off): a Use click within ~11.5 px of a model edge's midpoint makes a point there, though only the edge lights (a
/// line 11.4 px off: the point, 11.7 px: the line); farther along it uses the edge.
#[gpui::test]
fn use_near_a_model_edges_midpoint_makes_a_point_there(cx: &mut TestAppContext) {
    let (window, view, _) = sketch_on_shelled_rim(cx, "use-edge-midpoint");
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let (r, _) = body.edge_refs.iter().zip(&body.mesh.edges).find(|(_, pl)| pl.iter().all(|p| p[0].abs() < 1e-7 && (p[2] - 0.03).abs() < 1e-7)).expect("the rim's outer edge at x = 0");
        r.clone()
    });
    let mid = glam::DVec3::new(0.0, 0.02, 0.03);
    let px_per_m = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        vp.project(mid + glam::DVec3::Y * 0.001).unwrap().distance(vp.project(mid).unwrap()) / 0.001
    });
    let along = |px: f64| mid + glam::DVec3::Y * (px / px_per_m);
    assert!(along(20.0).y < 0.034, "20 px along stays on the edge ({px_per_m} px/m)");
    let used = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let n = |k| d.sketch.entities().filter(|e| e.external && e.kind() == k).count();
        (n(noshape_sketch::EntityKind::Point), n(noshape_sketch::EntityKind::Line))
    });
    let (_, message, hovered) = use_at(cx, window, &view, along(8.0), &edge);
    assert!(hovered.starts_with("hover Some(Edge"), "only the edge lights: {hovered}");
    assert_eq!((used(cx), message), ((1, 0), None), "8 px from the midpoint: (points, lines) used");
    let point = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().find(|e| e.external && e.kind() == noshape_sketch::EntityKind::Point).and_then(|e| d.sketch.point(e.id)).unwrap()
    });
    let frame = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().frame);
    assert!(frame.to_world(point).distance(mid) < 1e-9, "the point sits on the midpoint: {point}");
    let (lines, message, _) = use_at(cx, window, &view, along(20.0), &edge);
    assert_eq!((lines, message, used(cx)), (1, None, (3, 1)), "20 px from the midpoint: the edge (and its ends)");
}

/// A sketch on the rim of qa's enclosure (60 x 40 x 30 box, vertical edges R5, shelled 2 mm with its top removed), in
/// the Use tool; and the rim's reference.
fn sketch_on_shelled_rim(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Reference) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "30 mm", "operationType": "NEW" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [0, 0, 15]", "edge through [60, 0, 15]", "edge through [60, 40, 15]", "edge through [0, 40, 15]"], "radius": "5 mm" } },
        { "type": "shell", "name": "Shell 1", "params": { "entities": ["face through [30, 20, 30]"], "thickness": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, name, Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid));
    let rim = cx.update(|cx| {
        let v = view.read(cx);
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        body.face_refs.iter().find(|r| v.frame_of_ref(r).is_some_and(|f| (f.origin.z - 0.03).abs() < 1e-9 && f.normal.z > 0.999)).expect("the rim").clone()
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![rim.clone()];
        v.start_feature("sketch", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Use, w, cx))).unwrap();
    draw(cx, window);
    (window, view, rim)
}

/// Use clicked at model point `at` with `target` hovered there (tests get no GPU picks): the used lines and arcs, the
/// sketch's message, and what was hovered.
fn use_at(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, at: glam::DVec3, target: &Reference) -> (usize, Option<String>, String) {
    let (p, pick) = cx.update(|cx| {
        let v = view.read(cx);
        let p = v.viewport.read(cx).project(at).unwrap();
        (p, v.built.as_ref().unwrap().picks.ids_for(target).first().copied().expect("the target is pickable"))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        vp.update(cx, |vp, _| vp.place_pointer(p));
        v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: p, modifiers: Modifiers::default() }, w, cx);
        v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(pick)), w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let hovered = cx.update(|cx| format!("hover {:?} (target {target:?})", view.read(cx).hover));
    click(cx, window, view, (p.x, p.y));
    let (used, message) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let used = d.sketch.entities().filter(|e| e.external && matches!(e.kind(), noshape_sketch::EntityKind::Line | noshape_sketch::EntityKind::Arc)).count();
        (used, v.sketch.as_ref().unwrap().message.clone())
    });
    (used, message, hovered)
}

/// Live sketch-tools-1123 use-convert (qa SKT-USE-HOVER use-3-hover-used-edge): hovering an already-used edge's middle
/// lights its use glyph (light orange 11 x 11), not the edge; a click there uses the edge again (a second, coincident
/// use).
#[gpui::test]
fn use_over_a_used_edges_glyph_lights_the_glyph_not_the_edge(cx: &mut TestAppContext) {
    let (window, view, _edge, pick, a, b) = sketch_on_top_face(cx, "use-used-edge-glyph", Tool::Use);
    cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    })));
    draw(cx, window);
    let centre = block_centre(cx, &view);
    let (mid, away) = (on_screen(cx, &view, (a + b) * 0.5), on_screen(cx, &view, centre));
    // (Away from the midpoint: within its reach Use makes a point there, live skasm use-mid-1128.)
    let along = on_screen(cx, &view, a * 0.2 + b * 0.8);
    assert!(along.distance(mid) > 20.0, "{along} is clear of the midpoint {mid}");
    let hover = |cx: &mut TestAppContext, at: DVec2, id: Option<u32>| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(id), w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let press = |cx: &mut TestAppContext, at: DVec2| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let used = |cx: &mut TestAppContext| view.read_with(cx, |v, cx| v.sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.external && e.kind() == noshape_sketch::EntityKind::Line).count()));
    hover(cx, along, Some(pick));
    press(cx, along);
    let first = used(cx);
    hover(cx, away, None);
    hover(cx, mid, Some(pick));
    let lit = view.read_with(cx, |v, _| {
        let ed = v.sketch.as_ref().unwrap();
        (ed.hover_constraint.and_then(crate::sketch_mode::use_glyph_entity).is_some(), v.hover.is_some())
    });
    press(cx, mid);
    assert_eq!((first, lit, used(cx)), (1, (true, false), 2), "(lines used by the first click, (its glyph lit, the edge lit) back on its middle, after a second click)");
}

/// Lead P0 SKETCH-USED-CURVES-NOT-SELECTABLE (qa sketch-used-*, live s80: SKETCH_ENTITY): in a sketch on the block's top
/// face, the edge used (Use) and the tool off, a click on the used line selects it, also where the GPU picks the model
/// edge under it; a box round the face selects the used line, not the Part's edges.
#[gpui::test]
fn a_used_edges_line_is_clicked_and_boxed_in_its_sketch(cx: &mut TestAppContext) {
    let (window, view, edge, pick, a, b) = sketch_on_top_face(cx, "used-line-select", Tool::Use);
    cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    })));
    draw(cx, window);
    let mid = on_screen(cx, &view, (a + b) * 0.5);
    // (The Use click away from the midpoint: within its reach Use makes a point there, live skasm use-mid-1128.)
    let along = on_screen(cx, &view, a * 0.2 + b * 0.8);
    let event = |cx: &mut TestAppContext, evs: Vec<ViewportEvent>| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            for ev in &evs {
                if let ViewportEvent::PointerMove { position, .. } = ev {
                    vp.update(cx, |vp, _| vp.place_pointer(*position));
                }
                v.on_viewport_event(&vp, ev, w, cx);
            }
        }))
        .unwrap();
        draw(cx, window);
    };
    let m = Modifiers::default();
    let click_at = |at: DVec2, hover: Option<u32>| vec![
        ViewportEvent::PointerMove { position: at, modifiers: m },
        ViewportEvent::Hover(hover),
        ViewportEvent::ToolDown { position: at, modifiers: m, click_count: 1 },
        ViewportEvent::ToolUp { position: at, modifiers: m },
    ];
    let click = |hover: Option<u32>| click_at(mid, hover);
    event(cx, click_at(along, Some(pick)));
    let used = cx.update(|cx| {
        let v = view.read(cx);
        v.sketch_data(cx).and_then(|d| d.sketch.entities().find(|e| e.external && e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id))
    });
    let used = used.expect("the edge used");
    keys(cx, window, &["escape"]);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.tool)), Some(Tool::Select), "the tool off");
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.selection.clone(), ed.model_selection.iter().chain(&v.selection).cloned().collect::<Vec<_>>())
    });
    // A click takes it, a second click drops it (live toggles).
    for hover in [Some(pick), None] {
        event(cx, click(hover));
        let (sel, model) = state(cx);
        assert!(sel == vec![used] && !model.contains(&edge), "GPU pick {hover:?}: the used line selected, not the edge: {sel:?} {model:?}");
        event(cx, click(hover));
        let (sel, model) = state(cx);
        assert!(sel.is_empty() && model.is_empty(), "GPU pick {hover:?}: a second click drops it: {sel:?} {model:?}");
    }
    // A window box round the used line (left to right), 20 px clear of its ends.
    let (sa, sb) = (on_screen(cx, &view, a), on_screen(cx, &view, b));
    let (lo, hi) = (sa.min(sb) - DVec2::splat(20.0), sa.max(sb) + DVec2::splat(20.0));
    drag(cx, window, &view, (lo.x, lo.y), (hi.x, hi.y), 6);
    let (sel, model) = state(cx);
    assert!(sel.contains(&used) && !model.iter().any(|r| matches!(r, Reference::Edge(_))), "the window box takes the used line, no Part edge: {sel:?} {model:?}");
    // It reads as the sketch's own entity, not the Part's edge (live sketch-used-box-select-window: SKETCH_ENTITY).
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let kinds: Vec<String> = state["selection"]["items"].as_array().unwrap().iter().map(|i| i["kind"].as_str().unwrap_or_default().to_string()).collect();
    assert!(!kinds.is_empty() && kinds.iter().all(|k| k == "SKETCH_ENTITY"), "the selection reads SKETCH_ENTITY: {kinds:?}");
}

/// Live sketch-used-ctrl-multiselect s80: the menu over a used line takes the line (a sketch entity's menu), also where
/// the hover is the model edge under it: "Delete sketch entity" and Construction, none of the part's rows (Hide Part 1).
#[gpui::test]
fn the_menu_over_a_used_line_takes_the_line_not_the_edge_under_it(cx: &mut TestAppContext) {
    let (window, view, edge, pick, a, b) = sketch_on_top_face(cx, "used-line-menu", Tool::Use);
    // Off the midpoint: a Use there makes a point (live use-mid-1128).
    let along = on_screen(cx, &view, a * 0.2 + b * 0.8);
    let m = Modifiers::default();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        for ev in [ViewportEvent::PointerMove { position: along, modifiers: m }, ViewportEvent::Hover(Some(pick)), ViewportEvent::ToolDown { position: along, modifiers: m, click_count: 1 }, ViewportEvent::ToolUp { position: along, modifiers: m }] {
            if let ViewportEvent::PointerMove { position, .. } = ev {
                vp.update(cx, |vp, _| vp.place_pointer(position));
            }
            v.on_viewport_event(&vp, &ev, w, cx);
        }
    }))
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["escape"]);
    let labels = cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                if let Some(ed) = &mut v.sketch {
                    ed.selection.clear();
                    ed.cursor = Some((a + b) * 0.5);
                }
                v.hover = Some(edge.clone());
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
                v.context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default()
            })
        })
        .unwrap();
    assert!(labels.iter().any(|l| l == "Delete sketch entity") && labels.iter().any(|l| l == "Construction") && !labels.iter().any(|l| l.starts_with("Hide Part")), "{labels:?}");
}

/// Live sketch-used-ctrl-multiselect s84: Extrude… with sketch curves selected opens on the Surface tab with those
/// curves; with nothing selected it takes the sketch's regions on the Solid tab. Revolve… too (live
/// sketch-used-edge-menu-hide-revolve s19: "Edges and sketch curves to revolve", Edge of Sketch 2).
#[gpui::test]
fn extrude_from_a_sketch_with_curves_selected_extrudes_them_as_a_surface(cx: &mut TestAppContext) {
    for (feature, curves) in [("extrude", true), ("extrude", false), ("revolve", true), ("revolve", false)] {
        let (window, view) = sketch_with(cx, &format!("{feature}-curves-{curves}"), Tool::Line);
        click(cx, window, &view, (500., 400.));
        click(cx, window, &view, (640., 360.));
        keys(cx, window, &["escape", "escape"]);
        let line = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            if let Some(ed) = &mut v.sketch {
                ed.selection = if curves { vec![line] } else { Vec::new() };
            }
            v.start_feature(feature, w, cx);
        }))
        .unwrap();
        let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the feature's dialog").dialog.clone());
        let (body, picked) = cx.update(|cx| {
            let p = &dialog.read(cx).feature.params;
            (p.enum_("bodyType").to_string(), p.query("surfaceEntities").len())
        });
        assert_eq!((body.as_str(), picked), if curves { ("SURFACE", 1) } else { ("SOLID", 0) }, "{feature}");
    }
}

/// Live sh419-construction-region s27: a closed sketch's curve still selected after ✓ opens Extrude on the Surface tab.
#[gpui::test]
fn extrude_with_a_closed_sketchs_curve_selected_opens_as_a_surface(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "extrude-closed-curve", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape", "escape"]);
    let line = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id);
    let sketch = view.update(cx, |v, _| v.sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.finish_sketch(w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![Reference::SketchEntity { sketch, entity: line.0 }];
        v.start_feature("extrude", w, cx);
    }))
    .unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    assert_eq!(cx.update(|cx| dialog.read(cx).feature.params.enum_("bodyType").to_string()), "SURFACE");
}

/// A sketch on the block's top face, with `tool`; and one of that face's edges: its reference, its pick id and its two
/// ends in the sketch plane.
fn sketch_on_top_face(cx: &mut TestAppContext, name: &str, tool: Tool) -> (AnyWindowHandle, Entity<PartStudioView>, Reference, u32, DVec2, DVec2) {
    let (window, view, top, _) = block_part(cx, name);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![top.clone()];
            v.start_feature("sketch", w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
    draw(cx, window);
    let (edge, pick, a, b) = cx.update(|cx| {
        let v = view.read(cx);
        let frame = v.sketch.as_ref().unwrap().frame;
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let top_z = body.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        let (r, pl) = body.edge_refs.iter().zip(&body.mesh.edges).filter(|(_, pl)| pl.iter().all(|p| (p[2] - top_z).abs() < 1e-7)).max_by(|x, y| {
            let len = |pl: &Vec<[f32; 3]>| (glam::Vec3::from(pl[0]) - glam::Vec3::from(*pl.last().unwrap())).length();
            len(x.1).total_cmp(&len(y.1))
        }).unwrap();
        let local = |p: &[f32; 3]| frame.to_local(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
        let pick = v.built.as_ref().unwrap().picks.ids_for(r).first().copied().expect("the edge is pickable");
        (r.clone(), pick, local(&pl[0]), local(pl.last().unwrap()))
    });
    (window, view, edge, pick, a, b)
}

/// The block's centre on the sketch plane (its first corner sits on the origin, so the origin can't tell an edge's inside).
fn block_centre(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> DVec2 {
    cx.update(|cx| {
        let v = view.read(cx);
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let sum = body.mesh.positions.iter().fold(glam::DVec3::ZERO, |s, p| s + glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
        v.sketch.as_ref().unwrap().frame.to_local(sum / body.mesh.positions.len() as f64)
    })
}

/// A sketch-plane point on screen (viewport-local).
fn on_screen(cx: &mut TestAppContext, view: &Entity<PartStudioView>, q: DVec2) -> DVec2 {
    cx.update(|cx| {
        let v = view.read(cx);
        v.viewport.read(cx).project(v.sketch.as_ref().unwrap().frame.to_world(q)).unwrap()
    })
}

/// User P0 11-13 (hat15, Sketch 1 on a face): a line from the end of a short segment toward the face's model edge, the
/// edge lit and the perpendicular glyph shown: the click left the end short of the edge (the perpendicular beat the
/// edge). The end lands on the edge, coincident with it (its used curve), and keeps the direction inferred (live2: a
/// direction and on-a-line both).
#[gpui::test]
fn a_line_ending_on_a_lit_model_edge_lands_on_it(cx: &mut TestAppContext) {
    let (window, view, _edge, pick, a, b) = sketch_on_top_face(cx, "line-onto-model-edge", Tool::Line);
    let along = (b - a).normalize();
    let inward = {
        let centre = block_centre(cx, &view);
        let n = along.perp();
        if (centre - a).dot(n) > 0.0 { n } else { -n }
    };
    let wpp = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    // (30 px along from the edge's midpoint, which would take the end as a point.)
    let mid = (a + b) * 0.5 + along * 30.0 * wpp;
    // A short segment parallel to the edge, 40 px inside it.
    let (s1, s0) = (mid + inward * 40.0 * wpp - along * 30.0 * wpp, mid + inward * 40.0 * wpp);
    let (p1, p0) = (on_screen(cx, &view, s1), on_screen(cx, &view, s0));
    click(cx, window, &view, (p1.x, p1.y));
    click(cx, window, &view, (p0.x, p0.y));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    // From its end straight toward the edge, the pointer 2 px past it on the edge's far side and 2 px along it.
    let target = on_screen(cx, &view, s0 - inward * 42.0 * wpp + along * 2.0 * wpp);
    click(cx, window, &view, (p0.x, p0.y));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(target));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: target, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(pick)), w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: target, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: target, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let (off, on_edge, perpendicular) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let line = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external && !e.construction).map(|e| e.id).max().unwrap();
        let (_, end) = data.sketch.endpoints(line).unwrap();
        let q = data.sketch.point(end).unwrap();
        let off = (q - a).perp_dot(along).abs();
        let on_edge = data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a: x, b: y } if (x == end && data.sketch.entity(y).is_some_and(|e| e.external)) || (y == end && data.sketch.entity(x).is_some_and(|e| e.external))));
        // (The block's edges lie along the sketch's axes: the direction inferred there is Horizontal / Vertical.)
        let perpendicular = data.sketch.constraints().any(|c| match c.kind {
            noshape_sketch::ConstraintKind::Perpendicular { a: x, b: y } => x == line || y == line,
            noshape_sketch::ConstraintKind::Horizontal { a: x, b: None } | noshape_sketch::ConstraintKind::Vertical { a: x, b: None } => x == line,
            _ => false,
        });
        (off, on_edge, perpendicular)
    });
    // (Against the display mesh's f32 edge.)
    assert!(off < 1e-6, "the end is on the edge: {off} m off");
    assert!(on_edge, "coincident with the edge's used curve");
    assert!(perpendicular, "the direction inferred kept");
}

/// Live sk31-busy-edge-hv s65: a line drawn by press-drag-release, released 2 px past the face's model edge with the
/// edge lit, ends on the edge, COINCIDENT with its used curve (ours dropped the edge at the release).
#[gpui::test]
fn a_press_dragged_line_released_on_a_model_edge_lands_on_it(cx: &mut TestAppContext) {
    let (window, view, _edge, pick, a, b) = sketch_on_top_face(cx, "press-line-onto-model-edge", Tool::Line);
    let along = (b - a).normalize();
    let inward = {
        let n = along.perp();
        if (block_centre(cx, &view) - a).dot(n) > 0.0 { n } else { -n }
    };
    let wpp = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    // (30 px along from the edge's midpoint, which would take the end as a point.)
    let mid = (a + b) * 0.5 + along * 30.0 * wpp;
    let start = on_screen(cx, &view, mid + inward * 40.0 * wpp + along * 20.0 * wpp);
    let target = on_screen(cx, &view, mid - inward * 2.0 * wpp);
    let m = Modifiers::default();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(start));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: start, modifiers: m }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: start, modifiers: m, click_count: 1 }, w, cx);
            for k in 1..=6 {
                let at = start + (target - start) * (k as f64 / 6.0);
                vp.update(cx, |vp, _| vp.place_pointer(at));
                v.on_viewport_event(&vp, &ViewportEvent::ToolDrag { position: at }, w, cx);
            }
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(pick)), w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: target, modifiers: m }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let (lines, off, on_edge) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let drawn: Vec<_> = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external && !e.construction).map(|e| e.id).collect();
        let (_, end) = data.sketch.endpoints(drawn[0]).unwrap();
        let q = data.sketch.point(end).unwrap();
        let off = (q - a).perp_dot(along).abs();
        let on_edge = data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a: x, b: y } if (x == end && data.sketch.entity(y).is_some_and(|e| e.external)) || (y == end && data.sketch.entity(x).is_some_and(|e| e.external))));
        (drawn.len(), off, on_edge)
    });
    assert_eq!(lines, 1, "one line drawn");
    // (Against the display mesh's f32 edge.)
    assert!(off < 1e-6, "the end is on the edge: {off} m off");
    assert!(on_edge, "coincident with the edge's used curve");
}

/// Live workflow 05 step 11 and lenbox-1122 E (behaviours "skasm length box side"): a line drawn level toward a lit
/// model edge, the pointer on the edge's midpoint 2 px off the level: live shows horizontal and vertical (no diamond) and
/// ends the line on the level straight across from the midpoint, HORIZONTAL and VERTICAL to the edge's midpoint, not
/// at the midpoint.
#[gpui::test]
fn a_level_line_onto_a_model_edges_midpoint_ends_where_the_level_meets_it(cx: &mut TestAppContext) {
    let (window, view, _edge, pick, a, b) = sketch_on_top_face(cx, "level-onto-edge-midpoint", Tool::Line);
    let along = (b - a).normalize();
    let inward = {
        let centre = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().frame.to_local(glam::DVec3::ZERO));
        let n = along.perp();
        if (centre - a).dot(n) > 0.0 { n } else { -n }
    };
    let wpp = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    let mid = (a + b) * 0.5;
    let s0 = mid + inward * 60.0 * wpp + along * 2.0 * wpp;
    let (p0, target) = (on_screen(cx, &view, s0), on_screen(cx, &view, mid));
    click(cx, window, &view, (p0.x, p0.y));
    let icons = cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(target));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: target, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(pick)), w, cx);
            v.sketch.as_ref().unwrap().snap_icons()
        })
    })
    .unwrap();
    assert!(icons.len() == 2 && icons.contains(&"horizontal") && icons.contains(&"vertical"), "the level and the midpoint's alignment: {icons:?}");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: target, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: target, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let (start, end, midpoint, aligned) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let line = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external && !e.construction).map(|e| e.id).max().unwrap();
        let (start, end) = data.sketch.endpoints(line).unwrap();
        let midpoint = data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Midpoint { point, .. } if point == end));
        let mids: Vec<_> = data.sketch.constraints().filter_map(|c| match c.kind { noshape_sketch::ConstraintKind::Midpoint { point, curve } if data.sketch.entity(curve).is_some_and(|e| e.external) => Some(point), _ => None }).collect();
        let aligned = data.sketch.constraints().any(|c| match c.kind {
            noshape_sketch::ConstraintKind::Vertical { a, b: Some(b) } | noshape_sketch::ConstraintKind::Horizontal { a, b: Some(b) } => (a == end && mids.contains(&b)) || (b == end && mids.contains(&a)),
            _ => false,
        });
        (data.sketch.point(start).unwrap(), data.sketch.point(end).unwrap(), midpoint, aligned)
    });
    // (Against the display mesh's f32 edge; the start where its click landed.)
    assert!((end - a).perp_dot(along).abs() < 1e-6 && (end - start).dot(along).abs() < 1e-9, "where the level meets the edge: {start:?} -> {end:?}");
    assert!(!midpoint && (end - mid).length() > wpp, "not the edge's midpoint: {end:?}, midpoint {mid:?}");
    assert!(aligned, "aligned with a point at the edge's midpoint");
}

/// User P0 11-14 (hat15, a chain on a face): the next segment square to the previous one, ending where that square
/// crosses the lit model edge, takes both (Perpendicular to the previous segment, coincident with the edge's used
/// curve) and shows both glyphs by the pointer, the direction's first (live: a compound shows each glyph). The
/// previous segment at 30 deg to the edge, so no horizontal or vertical competes.
#[gpui::test]
fn a_square_to_the_last_segment_crossing_a_lit_model_edge_takes_and_shows_both(cx: &mut TestAppContext) {
    let (window, view, _edge, pick, a, b) = sketch_on_top_face(cx, "square-onto-model-edge", Tool::Line);
    let along = (b - a).normalize();
    let inward = {
        let centre = block_centre(cx, &view);
        let n = along.perp();
        if (centre - a).dot(n) > 0.0 { n } else { -n }
    };
    let wpp = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    let (c30, s30) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let u = along * c30 + inward * s30;
    let s0 = (a + b) * 0.5 + along * 40.0 * wpp + inward * 50.0 * wpp;
    let s1 = s0 - u * 60.0 * wpp;
    // Square to it, toward the edge, from its end: where it crosses the edge.
    let sq = if u.perp().dot(inward) < 0.0 { u.perp() } else { -u.perp() };
    let crossing = s0 + sq * ((a - s0).dot(inward) / sq.dot(inward));
    let (p1, p0) = (on_screen(cx, &view, s1), on_screen(cx, &view, s0));
    click(cx, window, &view, (p1.x, p1.y));
    click(cx, window, &view, (p0.x, p0.y));
    // 2 px past the crossing along the edge and 2 px beyond it.
    let target = on_screen(cx, &view, crossing + along * 2.0 * wpp - inward * 2.0 * wpp);
    let first = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external && !e.construction).map(|e| e.id).max().unwrap()
    });
    let icons = cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(target));
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: target, modifiers: Modifiers::default() }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(pick)), w, cx);
            v.sketch.as_ref().unwrap().snap_icons()
        })
    })
    .unwrap();
    assert_eq!(icons, vec!["perpendicular", "on-curve"], "both glyphs by the pointer");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: target, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
            v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: target, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let (off, on_edge, square) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let line = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.external && !e.construction).map(|e| e.id).max().unwrap();
        let (_, end) = data.sketch.endpoints(line).unwrap();
        let q = data.sketch.point(end).unwrap();
        let on_edge = data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a: x, b: y } if (x == end && data.sketch.entity(y).is_some_and(|e| e.external)) || (y == end && data.sketch.entity(x).is_some_and(|e| e.external))));
        let square = data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Perpendicular { a: x, b: y } if (x == line && y == first) || (x == first && y == line)));
        ((q - a).perp_dot(along).abs(), on_edge, square)
    });
    // (Against the display mesh's f32 edge; the solver may nudge the free previous segment to keep both.)
    assert!(off < 1e-6, "the end is on the edge: {off} m off");
    assert!(on_edge, "coincident with the edge's used curve");
    assert!(square, "perpendicular to the previous segment");
}

/// The same user P0: an existing point dragged onto a model edge of the sketch's face, released 3 px off it, lands
/// on it, coincident with its used curve (live2 "feel (sketch)" (2): onto a line from 7 px).
#[gpui::test]
fn a_point_dragged_onto_a_model_edge_lands_on_it(cx: &mut TestAppContext) {
    let (window, view, _edge, _pick, a, b) = sketch_on_top_face(cx, "drag-onto-model-edge", Tool::Point);
    let along = (b - a).normalize();
    let inward = {
        let centre = block_centre(cx, &view);
        let n = along.perp();
        if (centre - a).dot(n) > 0.0 { n } else { -n }
    };
    let wpp = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    // (30 px along from the edge's midpoint.)
    let start = (a + b) * 0.5 + along * 30.0 * wpp + inward * 40.0 * wpp;
    let s = on_screen(cx, &view, start);
    click(cx, window, &view, (s.x, s.y));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let to = on_screen(cx, &view, start - inward * 37.0 * wpp);
    drag(cx, window, &view, (s.x, s.y), (to.x, to.y), 8);
    let (off, on_edge) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let pt = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point && !e.external).map(|e| e.id).max().unwrap();
        let q = data.sketch.point(pt).unwrap();
        let on_edge = data.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a: x, b: y } if (x == pt && data.sketch.entity(y).is_some_and(|e| e.external)) || (y == pt && data.sketch.entity(x).is_some_and(|e| e.external))));
        ((q - a).perp_dot(along).abs(), on_edge)
    });
    assert!(on_edge, "coincident with the edge's used curve");
    assert!(off < 1e-6, "on the edge: {off} m off");
}

/// Live config-depth-configure (retake 11-29): Depth › Configure, then ✓: the info toast "Extrude 1 Depth added to
/// Configuration" stays after the dialog closes.
#[gpui::test]
fn the_configured_toast_stays_after_the_dialog_is_accepted(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-ok", &[("width", "30 mm")]);
    view.update(cx, |v, cx| v.add_config_input("List", cx));
    let id = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id)).expect("the variable");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    view.update(cx, |v, cx| v.configure_dialog_param("lengthValue", true, cx));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_open_dialog(w, cx))).unwrap();
    draw(cx, window);
    let toast = cx.update(|cx| view.read(cx).message.clone().map(|(s, t)| (s == noshape_model::display::FeatureStatus::Info, t)));
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "the dialog closed");
    assert!(toast.as_ref().is_some_and(|(info, t)| *info && t.ends_with(" added to Configuration")), "the toast after ✓: {toast:?}");
}

/// Live2 config.json (configureParameter): a field configured in an open dialog (right-click › Configure) adds its
/// column, but the dialog must be committed: Esc takes the configured column away again (a Variable's value here).
#[gpui::test]
fn escape_on_a_dialog_takes_its_configured_field_away(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-esc", &[("width", "30 mm")]);
    view.update(cx, |v, cx| v.add_config_input("List", cx));
    let id = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id)).expect("the variable");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let configured = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map(|s| s.configuration.configured.len()).unwrap_or(0));
    view.update(cx, |v, cx| v.configure_dialog_param("lengthValue", true, cx));
    assert_eq!(configured(cx), 1, "Configure adds the column at once");
    let toast = cx.update(|cx| view.read(cx).message.clone().map(|(s, t)| (s == noshape_model::display::FeatureStatus::Info, t)));
    assert!(toast.as_ref().is_some_and(|(info, t)| *info && t.ends_with(" added to Configuration")), "the toast \"<feature> <parameter> added to <input>\" (the first List is \"Configuration\"): {toast:?}");
    // Its × closes it, nothing else changed.
    draw(cx, window);
    let x = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("bubble-x").expect("the toast's ×");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(x.center(), Modifiers::default());
    draw(cx, window);
    assert_eq!((cx.update(|cx| view.read(cx).message.is_some()), configured(cx)), (false, 1), "(the toast shown, configured) after its ×");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(configured(cx), 0, "Esc takes it away");
    assert!(cx.update(|cx| view.read(cx).studio(cx).is_some_and(|s| s.configuration.inputs.len() == 1)), "the input made before the dialog stays");
    // In Configure features mode (its dialog has only ✕) a click configures for good: Esc keeps it.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    view.update(cx, |v, cx| {
        let dialog = v.edit.as_ref().expect("the dialog").dialog.clone();
        dialog.update(cx, |d, _| d.configure_mode = true);
        v.configure_dialog_param("lengthValue", true, cx);
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(configured(cx), 1, "kept in Configure features mode");
}

/// Live cfg46-pin-switch s2-s17: a List alone and unconfigured shows "No features are configured" with the hint under it;
/// a Checkbox input added beside it, each shows the heading alone, read "<note> / <note>".
#[gpui::test]
fn each_unconfigured_input_shows_its_note_and_the_hint_only_alone(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-notes", &[("width", "30 mm")]);
    let message = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["message"].as_str().map(str::to_string)
    };
    view.update(cx, |v, cx| {
        v.edit_config("Configure", cx, |ps| {
            noshape_ops::config::add_input(ps, "List");
        });
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
        cx.notify();
    });
    assert_eq!(message(cx).as_deref(), Some(crate::part_studio::config_panel::NO_FEATURES_CONFIGURED_HINT), "the List alone");
    view.update(cx, |v, cx| {
        v.edit_config("Configure", cx, |ps| {
            noshape_ops::config::add_input(ps, "Checkbox");
        });
    });
    assert_eq!(message(cx).as_deref(), Some("No features are configured / No features are configured"), "a Checkbox beside it");
}

/// Qa CONFIG-FILTER-HELP-STILL-POINTER (live workflows-1123 06 s2-s4): the pointer resting on the Configurations panel's
/// filter box shows "Filter inputs" beside it, then the supported filters 400 px wide, centred 3 px under it.
#[gpui::test]
fn the_config_filter_box_shows_its_help_under_a_still_pointer(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-filter-help", &[("width", "30 mm")]);
    view.update(cx, |v, cx| {
        v.edit_config("Configure", cx, |ps| {
            noshape_ops::config::add_input(ps, "List");
        });
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
        cx.notify();
    });
    draw(cx, window);
    let at = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel);
    let step = |cx: &mut TestAppContext, ms: u64| {
        for _ in 0..ms / 10 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, window);
        }
    };
    let b = at(cx, "cfg-filter-box").expect("the filter box");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(px(20.), px(300.)), None, gpui_kit::Modifiers::default());
    step(cx, 1000);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(b.center(), None, gpui_kit::Modifiers::default());
    step(cx, 700);
    let short = at(cx, "rich-tooltip").expect("the Filter inputs tooltip");
    step(cx, 2000);
    let long = at(cx, "rich-tooltip").expect("the supported filters");
    let win = cx.update_window(window, |_, w, _| f32::from(w.viewport_size().width)).unwrap();
    let near = |x: gpui_kit::Pixels, want: f32| (f32::from(x) - want).abs() < 1.;
    let left = (f32::from(b.center().x) - 200.).min(win - 402.).max(2.);
    let row = (
        near(short.left(), f32::from(b.right()) + 3.),
        near(short.center().y, f32::from(b.center().y)),
        near(long.size.width, 400.),
        near(long.left(), left),
        near(long.top(), f32::from(b.bottom()) + 3.),
        f32::from(long.size.height) > 150.,
    );
    assert_eq!(row, (true, true, true, true, true, true), "(short beside the box, centred on it; long 400 px, centred, 3 px under, tall) box {b:?}, short {short:?}, long {long:?}");
}

/// Qa CONFIG-FILTER-HELP-STILL-POINTER (live workflows-1123 06 s2-s4): Configure Part Studio clicked, the pointer left
/// where it was (now on the filter box): the supported filters show and stay while the new input's name is typed and
/// Enter pressed.
#[gpui::test]
fn the_config_filter_help_stays_while_the_new_inputs_name_is_typed(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-filter-help-typing", &[("width", "30 mm")]);
    view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
        cx.notify();
    });
    draw(cx, window);
    let at = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel);
    let step = |cx: &mut TestAppContext, ms: u64| {
        for _ in 0..ms / 10 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, window);
        }
    };
    let button = at(cx, "cfg-configure").expect("Configure Part Studio").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(button, None, gpui_kit::Modifiers::default());
    step(cx, 300);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(button, gpui_kit::Modifiers::default());
    step(cx, 2700);
    let shown = |cx: &mut TestAppContext| at(cx, "rich-tooltip").map(|b| f32::from(b.size.width));
    let after_click = shown(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("Large");
    step(cx, 500);
    let typed = shown(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("enter");
    step(cx, 500);
    let entered = shown(cx);
    assert_eq!((after_click, typed, entered), (Some(400.), Some(400.), Some(400.)), "the supported filters after the click, while typing, after Enter");
}

/// Live asm config-filter-help-1123: the box's "Filter inputs" shows as the pointer arrives and expands under the box
/// 1.97 s later. Workflow 06 (qa CONFIG-FILTER-HELP): Configure clicked with no pause before it puts the box under the
/// pointer; the name typed 1.1 s later; the supported filters shown by 2.1 s.
#[gpui::test]
fn the_config_filter_help_expands_two_seconds_after_the_box_comes_under_the_pointer(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-filter-help-timing", &[("width", "30 mm")]);
    view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
        cx.notify();
    });
    draw(cx, window);
    let at = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel);
    let step = |cx: &mut TestAppContext, ms: u64| {
        for _ in 0..ms / 10 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, window);
        }
    };
    let button = at(cx, "cfg-configure").expect("Configure Part Studio").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(button, gpui_kit::Modifiers::default());
    let shown = |cx: &mut TestAppContext| at(cx, "rich-tooltip").map(|b| f32::from(b.size.width));
    step(cx, 300);
    let short = shown(cx).is_some_and(|w| w < 200.);
    step(cx, 800);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("Large");
    step(cx, 400);
    let before = shown(cx).is_some_and(|w| w < 200.);
    step(cx, 600);
    let after = shown(cx);
    assert_eq!((short, before, after), (true, true, Some(400.)), "(the short tip at 0.3 s, still short at 1.5 s, the supported filters at 2.1 s)");
}

/// Live2 config.json (tableKeys): in the Configurations table, Enter on an edited value commits it and moves the
/// selection down one row (the cell below framed).
#[gpui::test]
fn enter_in_a_configured_value_moves_down_a_row(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-enter", &[("width", "30 mm")]);
    let (rows, input) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
                noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            let rows: Vec<String> = match v.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input)).map(|i| &i.kind) {
                Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
                _ => Vec::new(),
            };
            (rows, input)
        })
    });
    assert_eq!(rows.len(), 2, "Default and A in {input}");
    draw(cx, window);
    view.update(cx, |v, cx| {
        v.ui.cfg_editing = Some(format!("cp-0-{}", rows[0]));
        v.ui.cfg_editing_focus = true;
        cx.notify();
    });
    draw(cx, window);
    keys(cx, window, &["4", "0", "enter"]);
    let (value, framed) = cx.update(|cx| {
        let v = view.read(cx);
        let value = v.studio(cx).and_then(|s| s.configuration.configured.first()).and_then(|c| c.values.get(&rows[0]).cloned());
        (value, v.ui.cfg_framed.as_ref().map(|(k, _)| k.clone()))
    });
    assert!(value.map(|p| format!("{p:?}")).is_some_and(|t| t.contains("40 mm")), "committed as 40 mm");
    assert_eq!(framed, Some(format!("cp-0-{}", rows[1])), "the cell below framed");
}

/// Live config-list-edit-active-row-value s24-s27: a value typed on a framed cell edited before replaces it whole,
/// the first key too ("30", not "0").
#[gpui::test]
fn typing_on_a_framed_cell_edited_before_keeps_the_first_key(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-retype", &[("width", "30 mm")]);
    let rows = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            v.edit_config("Configure", cx, |ps| {
                let input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
                noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            match v.studio(cx).and_then(|s| s.configuration.inputs.first()).map(|i| &i.kind) {
                Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect::<Vec<_>>(),
                _ => Vec::new(),
            }
        })
    });
    let cell = format!("cp-0-{}", rows[1]);
    let frame = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let f = cx.focus_handle();
                w.focus(&f, cx);
                v.ui.cfg_framed = Some((cell.clone(), f));
                cx.notify();
            })
        })
        .unwrap();
        draw(cx, window);
    };
    let value = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.configuration.configured.first()).and_then(|c| c.values.get(&rows[1]).cloned()).map(|p| format!("{p:?}")).unwrap_or_default());
    draw(cx, window);
    frame(cx);
    keys(cx, window, &["secondary-a", "2", "0", "enter"]);
    let first = value(cx);
    frame(cx);
    keys(cx, window, &["secondary-a", "3", "0", "enter"]);
    let second = value(cx);
    assert_eq!((first.contains("\"20 mm\""), second.contains("\"30 mm\"")), (true, true), "({first}, {second})");
}

/// Live cf137-row-name-empty s20: Backspace on a framed row name opens its editor, empty and with the keyboard.
#[gpui::test]
fn backspace_on_a_framed_row_name_opens_it_empty(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-name-backspace", &[("width", "30 mm")]);
    let cell = cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.edit_config("Configure", cx, |ps| {
                let input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "Large".into());
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            let input = v.studio(cx).and_then(|s| s.configuration.inputs.first()).expect("the list");
            match &input.kind {
                noshape_model::configuration::ConfigInputKind::List { options, .. } => format!("opt-{}-{}", input.id, options[1].id),
                _ => String::new(),
            }
        })
    });
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let f = cx.focus_handle();
            w.focus(&f, cx);
            v.ui.cfg_framed = Some((cell.clone(), f));
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["backspace"]);
    let (editing, text, focused) = cx
        .update_window(window, |_, w, cx| {
            let v = view.read(cx);
            let input = v.panel_inputs.get(&cell).map(|(st, _)| st.read(cx));
            (v.ui.cfg_editing.clone(), input.map(|s| s.value().to_string()), input.is_some_and(|s| s.focus_handle(cx).is_focused(w)))
        })
        .unwrap();
    assert_eq!((editing.as_deref(), text.as_deref(), focused), (Some(cell.as_str()), Some(""), true));
}

/// Live cfg45-list-checkbox s17: "40 mm" typed on a framed length cell lists mm, max(, min( as a field does; Enter
/// takes "mm" and commits 40 mm.
#[gpui::test]
fn a_configured_length_cell_lists_units_and_functions_while_typed(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-autofill", &[("width", "30 mm")]);
    let rows = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            v.edit_config("Configure", cx, |ps| {
                let input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
                noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            match v.studio(cx).and_then(|s| s.configuration.inputs.first()).map(|i| &i.kind) {
                Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect::<Vec<_>>(),
                _ => Vec::new(),
            }
        })
    });
    let cell = format!("cp-0-{}", rows[1]);
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let f = cx.focus_handle();
            w.focus(&f, cx);
            v.ui.cfg_framed = Some((cell.clone(), f));
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["secondary-a", "4", "0", "space", "m", "m"]);
    draw(cx, window);
    let list = cx.update(|cx| view.read(cx).ui.cell_completion.as_ref().filter(|c| c.key == cell).map(|c| c.ui_state(None)["rows"].clone()));
    keys(cx, window, &["enter"]);
    let (value, open) = cx.update(|cx| {
        let v = view.read(cx);
        let value = v.studio(cx).and_then(|s| s.configuration.configured.first()).and_then(|c| c.values.get(&rows[1]).cloned()).map(|p| format!("{p:?}")).unwrap_or_default();
        (value, v.ui.cell_completion.is_some())
    });
    assert_eq!(list, Some(serde_json::json!(["mm", "max(", "min("])), "the list while typed");
    assert!(value.contains("\"40 mm\"") && !open, "Enter commits 40 mm and closes the list ({value}, open {open})");
}

/// Live workflow 14 (qa CONFIG-NAME-FOCUS-BOX): the add row's Name input taking the keys has the blue focus box, and
/// after a name + Enter the next empty Name row has it.
#[gpui::test]
fn the_configuration_add_rows_name_has_the_focus_box(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-name-focus", &[("width", "30 mm")]);
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| input = noshape_ops::config::add_input(ps, "List"));
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            input
        })
    });
    let selector: &'static str = Box::leak(format!("cfg-new-focus-{input}").into_boxed_str());
    let boxed = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).is_some();
    draw(cx, window);
    let before = boxed(cx);
    view.update(cx, |v, cx| {
        v.ui.cfg_focus_new_row = Some(input.clone());
        cx.notify();
    });
    draw(cx, window);
    let focused = boxed(cx);
    keys(cx, window, &["l", "a", "r", "g", "e", "enter"]);
    draw(cx, window);
    draw(cx, window);
    assert_eq!((before, focused, boxed(cx)), (false, true, true), "(the box: at rest, the add row focused, after a name + Enter)");
}

/// Live2 ps-feel2-1118: a List's rows by keys. A name + Tab in the add row adds the row and frames the first row's
/// name; typing on a framed name replaces it and Return commits and frames the row below; Up / Down move the frame;
/// Down from the last row gives the add row the keyboard.
#[gpui::test]
fn configuration_names_take_spreadsheet_keys(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-names", &[("width", "30 mm")]);
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            input
        })
    });
    let rows = |cx: &mut TestAppContext| -> Vec<(String, String)> {
        cx.update(|cx| match view.read(cx).studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input)).map(|i| &i.kind) {
            Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| (o.id.clone(), o.name.clone())).collect(),
            _ => Vec::new(),
        })
    };
    let framed = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.cfg_framed.as_ref().map(|(k, _)| k.clone()));
    let name_key = |rk: &str| format!("opt-{input}-{rk}");
    draw(cx, window);
    view.update(cx, |v, cx| {
        v.ui.cfg_focus_new_row = Some(input.clone());
        cx.notify();
    });
    draw(cx, window);
    keys(cx, window, &["b", "tab"]);
    draw(cx, window);
    let after_tab = (rows(cx).iter().map(|r| r.1.clone()).collect::<Vec<_>>(), framed(cx));
    let first = rows(cx)[0].0.clone();
    keys(cx, window, &["c", "enter"]);
    draw(cx, window);
    let r = rows(cx);
    let after_return = (r[0].1.clone(), framed(cx));
    keys(cx, window, &["down"]);
    draw(cx, window);
    let after_down = framed(cx);
    keys(cx, window, &["up"]);
    draw(cx, window);
    let after_up = framed(cx);
    keys(cx, window, &["down", "down"]);
    draw(cx, window);
    let past_last = framed(cx);
    assert_eq!(
        (after_tab, after_return, after_down, after_up, past_last),
        (
            (vec!["Default".to_string(), "A".into(), "b".into()], Some(name_key(&first))),
            ("c".to_string(), Some(name_key(&r[1].0))),
            Some(name_key(&r[2].0)),
            Some(name_key(&r[1].0)),
            None,
        ),
        "(rows and frame after name + Tab, first name and frame after typing + Return, the frame after Down, Up, Down twice)"
    );
}

/// Live2 cfg-1118: a second configuration named like the first is accepted (option id "A0", name "A"); a value it can't
/// take ("abc") is kept with nothing failing while another configuration is active, and fails its feature once it is
/// switched to.
#[gpui::test]
fn a_duplicate_configuration_name_and_a_bad_value_wait_for_their_row(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-dup-bad", &[("width", "30 mm")]);
    let (input, second) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            let (mut input, mut second) = (String::new(), None);
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
                second = noshape_ops::config::add_option(ps, &input, "A".into());
                noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
            });
            (input, second.expect("a second A"))
        })
    });
    assert_eq!(second, "A0", "the duplicate's option id");
    cx.update(|cx| view.update(cx, |v, cx| v.edit_config("Configure", cx, |ps| noshape_ops::config::set_configured_text(ps, 0, &second, "abc".into()))));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let status = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).unwrap();
        v.display.feature_state(id).map(|s| s.status)
    });
    assert_ne!(status(cx), Some(noshape_model::display::FeatureStatus::Error), "abc kept for A0, Default active: nothing fails");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_config_value(&input, second.clone(), w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.feature_state(view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).unwrap()).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Error));
    assert_eq!(status(cx), Some(noshape_model::display::FeatureStatus::Error), "switched to A0: the variable fails");
}

/// Live2 cfg-1118 (qa CFGFEEL-BAD-CELL-PINK): a value that fails is silent until its row is active, then its cell is
/// pink.
#[gpui::test]
fn a_bad_configured_value_is_pink_only_on_the_active_row(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-bad", &[("width", "30 mm")]);
    let (rows, input) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            let mut input = String::new();
            let mut a = None;
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                a = noshape_ops::config::add_option(ps, &input, "A".into());
                noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
                noshape_ops::config::set_configured_text(ps, 0, a.as_deref().unwrap_or_default(), "abc".into());
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            (a.into_iter().collect::<Vec<_>>(), input)
        })
    });
    draw(cx, window);
    let bad = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("cfg-bad cp-0-{}", rows[0]).into_boxed_str())).is_some();
    assert!(!bad(cx), "silent while the row isn't active");
    view.update(cx, |v, cx| {
        v.config_values.0.insert(input.clone(), rows[0].clone());
        cx.notify();
    });
    draw(cx, window);
    assert!(bad(cx), "pink once its row is active");
}

/// A new Remove extrude of a circle on Top over a block below Top (psui's start hole-sketch): Remove turns the arrow
/// into the block (std canSetBooleanFlip), also when the next pick comes before the logic's run for Remove is back,
/// and the hole goes through. `settle`: wait for the dialog between the picks.
fn remove_extrude_faces(cx: &mut TestAppContext, name: &str, settle: bool, picks: &[(&str, noshape_model::params::ParamValue)]) -> (bool, usize) {
    let (flipped, faces, _) = remove_extrude_result(cx, name, settle, picks);
    (flipped, faces)
}

/// [`remove_extrude_faces`] and the new extrude's status and message.
fn remove_extrude_result(cx: &mut TestAppContext, name: &str, settle: bool, picks: &[(&str, noshape_model::params::ParamValue)]) -> (bool, usize, Option<(noshape_model::display::FeatureStatus, Option<String>)>) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm", "oppositeDirection": true } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20, 15], [23, 15]] }] }
    ] });
    let (window, view) = part_studio_from(cx, name, Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let sk = v.display.sketches.iter().find(|s| s.regions.len() == 1 && v.studio(cx).unwrap().feature(s.feature).is_some_and(|f| f.name == "Sketch 2")).expect("Sketch 2");
            v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions[0].key.clone() }];
            v.start_feature("extrude", w, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    for (k, v) in picks {
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("editing").dialog.clone());
        dialog.update(cx, |d, cx| d.set_value(k, v.clone(), cx));
        if settle {
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        }
    }
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).can_submit()));
    let flipped = cx.update(|cx| view.read(cx).edit.as_ref().expect("editing").dialog.read(cx).feature.params.bool("oppositeDirection"));
    let failed = cx.update(|cx| view.read(cx).tool_failed());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    draw(cx, window);
    let faces = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the block").face_refs.len());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let faces = faces(cx);
    let state = cx.update(|cx| {
        let v = view.read(cx);
        let last = v.studio(cx).unwrap().features.last().map(|f| f.id)?;
        v.display.feature_state(last).map(|s| (s.status, s.message.clone()))
    });
    let missed = matches!(state, Some((noshape_model::display::FeatureStatus::Info | noshape_model::display::FeatureStatus::Error, _)));
    assert_eq!(failed, missed, "the preview draws its regions by their outline alone exactly when the tool fails: {state:?}");
    (flipped, faces, state)
}

#[gpui::test]
fn a_remove_extrude_on_top_cuts_the_block_below(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let remove = ("operationType", ParamValue::Enum("REMOVE".into()));
    let through = ("endBound", ParamValue::Enum("THROUGH_ALL".into()));
    assert_eq!(remove_extrude_faces(cx, "rm-through", true, &[remove.clone(), through.clone()]), (true, 7), "Remove, then Through all");
}

#[gpui::test]
fn a_remove_extrude_picked_fast_still_cuts_the_block_below(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let remove = ("operationType", ParamValue::Enum("REMOVE".into()));
    let through = ("endBound", ParamValue::Enum("THROUGH_ALL".into()));
    assert_eq!(remove_extrude_faces(cx, "rm-through-fast", false, &[remove, through]), (true, 7), "Through all picked before Remove's logic is back");
}

#[gpui::test]
fn a_flipped_remove_extrude_points_away_from_the_block(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let remove = ("operationType", ParamValue::Enum("REMOVE".into()));
    let flip = ("oppositeDirection", ParamValue::Bool(false));
    assert!(!remove_extrude_faces(cx, "rm-flip", true, &[remove, flip]).0, "the user's flip after Remove's");
}

/// Live (feat19-followup-1129 remove-miss; REQUESTS 2979): Remove, Through all or Blind 10 mm, then one flip: the tool
/// stands above the block and cuts nothing; ✓ commits it at once, the note "Selected tools and targets do not
/// intersect." gone with the dialog.
#[gpui::test]
fn a_flipped_remove_extrude_missing_the_block_commits_on_ok(cx: &mut TestAppContext) {
    use noshape_model::display::FeatureStatus;
    use noshape_model::params::ParamValue;
    let remove = ("operationType", ParamValue::Enum("REMOVE".into()));
    let flip = ("oppositeDirection", ParamValue::Bool(false));
    let info = Some((FeatureStatus::Info, Some("Selected tools and targets do not intersect.".to_string())));
    for (name, bound) in [("rm-flip-through", ("endBound", ParamValue::Enum("THROUGH_ALL".into()))), ("rm-flip-blind", ("depth", ParamValue::Expr(noshape_units::ExprValue::new("10 mm"))))] {
        let (flipped, faces, state) = remove_extrude_result(cx, name, true, &[remove.clone(), bound, flip.clone()]);
        assert_eq!((flipped, faces, state), (false, 6, info.clone()), "{name}: (flipped, the block's faces, the feature's info)");
    }
}

/// Live errors-1123 extrude remove-miss: a Remove beside the block shows the blue "do not intersect" bubble with Merge
/// with all on, and with an empty merge scope only its error ("No merge scope selected."), no bubble.
#[gpui::test]
fn a_remove_missing_with_no_merge_scope_shows_only_its_error(cx: &mut TestAppContext) {
    use noshape_model::display::FeatureStatus;
    use noshape_model::params::ParamValue;
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm", "oppositeDirection": true } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[80, 15], [83, 15]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "rm-miss-noscope", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let sk = v.display.sketches.iter().find(|s| s.regions.len() == 1 && v.studio(cx).unwrap().feature(s.feature).is_some_and(|f| f.name == "Sketch 2")).expect("Sketch 2");
            v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions[0].key.clone() }];
            v.start_feature("extrude", w, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("editing").dialog.clone());
    let bubble = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).message.as_ref().map(|(_, m)| m.clone()));
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let fid = v.edit.as_ref()?.dialog.read(cx).feature.id;
            v.display.feature_state(fid).map(|s| (s.status, s.message.clone().unwrap_or_default()))
        })
    };
    dialog.update(cx, |d, cx| d.set_value("operationType", ParamValue::Enum("REMOVE".into()), cx));
    dialog.update(cx, |d, cx| d.set_value("defaultScope", ParamValue::Bool(true), cx));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).message.is_some());
    assert_eq!(bubble(cx).as_deref(), Some("Selected tools and targets do not intersect."), "Merge with all on: the info bubble");
    dialog.update(cx, |d, cx| d.set_value("defaultScope", ParamValue::Bool(false), cx));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).message.is_none());
    assert_eq!(state(cx), Some((FeatureStatus::Error, "No merge scope selected.".to_string())));
    assert_eq!(bubble(cx), None, "an empty merge scope: the error only");
}

/// The overlap start (Part 1 a 40 x 30 x 10 block at the origin, Part 2 20 x 10 x 15 at x 30..50, y 10..20) with
/// Extrude on Part 2's top face, Remove, Merge with all off and Merge scope active: the view and the dialog.
fn remove_scoped_to_part_2(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Entity<crate::feature_dialog::FeatureDialog>) {
    use noshape_model::params::ParamValue;
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, name, Some(starts["overlap"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![part_face(v, true, 0.015)];
        v.start_feature("extrude", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    let part_2 = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.name == "Part 2").expect("Part 2").id.clone());
    for (k, v) in [("operationType", ParamValue::Enum("REMOVE".into())), ("defaultScope", ParamValue::Bool(false)), ("booleanScope", ParamValue::Query(vec![Reference::Body(part_2)]))] {
        dialog.update(cx, |d, cx| d.set_value(k, v, cx));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    assert_eq!(merge_scope(cx, &view, &dialog), ["Part 2"], "Part 2 in the scope");
    // (Clicked into once std's logic has run: the scope it fills gives the focus back to Faces.)
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.std_edit_task.is_none());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.click_query("booleanScope", w, cx))).unwrap();
    draw(cx, window);
    let p = cx.update(|cx| dialog.read(cx).feature.params.clone());
    assert_eq!((p.get("operationType"), p.bool("defaultScope")), (Some(&ParamValue::Enum("REMOVE".into())), false), "Remove, Merge with all off");
    assert_eq!(cx.update(|cx| dialog.read(cx).active_filter().map(|x| x.0)).as_deref(), Some("booleanScope"), "Merge scope active");
    (window, view, dialog)
}

/// The overlap start's top face at height `z` of Part 2 (`part2`) or Part 1.
fn part_face(v: &PartStudioView, part2: bool, z: f64) -> Reference {
    let b = v.display.bodies.iter().find(|b| b.mesh.positions.iter().any(|p| (p[0] - 0.05).abs() < 1e-6) == part2).expect("the part");
    b.face_refs.iter().find(|f| v.frame_of_ref(f).is_some_and(|fr| fr.normal.z.abs() > 0.99 && (fr.origin.z - z).abs() < 1e-6)).expect("the top face").clone()
}

fn merge_scope(cx: &mut TestAppContext, view: &Entity<PartStudioView>, dialog: &Entity<crate::feature_dialog::FeatureDialog>) -> Vec<String> {
    cx.update(|cx| {
        // (Named in the model before the Remove, whose preview cuts Part 2 away.)
        let v = view.read(cx);
        let before = v.ui.preview_before.as_deref().unwrap_or(&v.display);
        dialog.read(cx).feature.params.query("booleanScope").iter().filter_map(|r| noshape_ops::studio::body_of(before, r).and_then(|b| before.body(&b)).map(|b| b.name.clone())).collect()
    })
}

/// A click of pick `pick` at world point `at` (m), as the viewport sends it.
fn click_pick(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, pick: impl Fn(&PartStudioView) -> u32, at: glam::DVec3) {
    let (pick, at) = cx.update(|cx| (pick(view.read(cx)), view.read(cx).viewport.read(cx).project(at).expect("on screen")));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(pick), position: at, modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
}

/// Live ms463-extrude-remove-scope s33: with Merge scope active, a click where Part 2 covers Part 1 (in the model
/// before the Remove, whose preview cuts Part 2 away) takes Part 2 out of the scope, not Part 1.
#[gpui::test]
fn a_merge_scope_click_takes_the_part_the_model_before_shows(cx: &mut TestAppContext) {
    let (window, view, dialog) = remove_scoped_to_part_2(cx, "scope-under-preview");
    // Part 1's top face at (34, 18, 10), under Part 2 before the Remove, drawn where the preview cut Part 2 away.
    let top = |v: &PartStudioView| v.built.as_ref().unwrap().picks.ids_for(&part_face(v, false, 0.01)).first().copied().expect("Part 1's top face's pick");
    click_pick(cx, window, &view, top, glam::DVec3::new(0.034, 0.018, 0.01));
    assert_eq!(merge_scope(cx, &view, &dialog), Vec::<String>::new(), "the click takes Part 2 out");
    assert_eq!(cx.update(|cx| dialog.read(cx).feature.params.query("entities").len()), 1, "the Faces field keeps Part 2's top");
}

/// Live ex552-remove-scope-click-off: Remove scoped to Part 2, Faces active: a click on Part 1's front face goes into
/// Faces, a second click takes it out again; Merge scope stays Part 2.
#[gpui::test]
fn a_remove_time_part_click_goes_to_the_faces_field_not_the_scope(cx: &mut TestAppContext) {
    let (window, view, dialog) = remove_scoped_to_part_2(cx, "scope-click-off");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.click_query("entities", w, cx))).unwrap();
    draw(cx, window);
    let front = |v: &PartStudioView| {
        let b = v.display.bodies.iter().find(|b| b.name == "Part 1").expect("Part 1");
        let f = b.face_refs.iter().find(|f| v.frame_of_ref(f).is_some_and(|fr| fr.normal.y < -0.99)).expect("Part 1's front face");
        v.built.as_ref().unwrap().picks.ids_for(f).first().copied().expect("its pick")
    };
    let mut got = Vec::new();
    for _ in 0..2 {
        click_pick(cx, window, &view, front, glam::DVec3::new(0.01, 0.0, 0.005));
        got.push((cx.update(|cx| dialog.read(cx).feature.params.query("entities").len()), merge_scope(cx, &view, &dialog)));
    }
    assert_eq!(got, [(2, vec!["Part 2".to_string()]), (1, vec!["Part 2".to_string()])], "(Faces entries, Merge scope) after each click");
}

/// Live ex552-up-to-face-own-face / -up-to-vertex-hover: Extrude from Part 1's top face; Up to face takes that same
/// face (the feature then fails, the title red); Up to vertex takes Part 2's corner but not its top face.
#[gpui::test]
fn up_to_face_takes_the_start_face_and_up_to_vertex_no_face(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "up-to-bounds", Some(starts["overlap"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![part_face(v, false, 0.01)];
        v.start_feature("extrude", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    let pick_of = |v: &PartStudioView, r: &Reference| v.built.as_ref().unwrap().picks.ids_for(r).first().copied().expect("a pick");
    let bound = |cx: &mut TestAppContext, end: &str, field: &str| {
        dialog.update(cx, |d, cx| d.set_value("endBound", ParamValue::Enum(end.into()), cx));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.click_query(field, w, cx))).unwrap();
        draw(cx, window);
    };

    bound(cx, "UP_TO_SURFACE", "endBoundEntityFace");
    click_pick(cx, window, &view, |v| pick_of(v, &part_face(v, false, 0.01)), glam::DVec3::new(0.01, 0.01, 0.01));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let start = cx.update(|cx| part_face(view.read(cx), false, 0.01));
    let own = cx.update(|cx| (dialog.read(cx).feature.params.query("endBoundEntityFace").to_vec(), dialog.read(cx).title_red()));
    assert_eq!(own, (vec![start], true), "(Up to face, title red) after the start face is clicked");

    bound(cx, "UP_TO_VERTEX", "endBoundEntityVertex");
    click_pick(cx, window, &view, |v| pick_of(v, &part_face(v, true, 0.015)), glam::DVec3::new(0.04, 0.015, 0.015));
    let after_face = cx.update(|cx| dialog.read(cx).feature.params.query("endBoundEntityVertex").len());
    let corner = |v: &PartStudioView| {
        let picks = &v.built.as_ref().unwrap().picks;
        (0..picks.len() as u32)
            .find(|&i| picks.get(i).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Vertex && t.anchor.is_some_and(|a| (a - glam::DVec3::new(0.05, 0.02, 0.015)).length() < 1e-9)))
            .expect("Part 2's top corner")
    };
    click_pick(cx, window, &view, corner, glam::DVec3::new(0.05, 0.02, 0.015));
    let after_corner = cx.update(|cx| dialog.read(cx).feature.params.query("endBoundEntityVertex").len());
    assert_eq!((after_face, after_corner), (0, 1), "Up to vertex entries after Part 2's top face, then its corner");
}

/// Live ex556-up-to-face-offset-3/-8, ex555-up-to-face-offset-hover (overlap; Extrude from Part 1's top, z 10, up to
/// Part 2's top, z 15): Offset distance opens at 25 mm, measured back toward the start face, so 25 mm and 8 mm fail
/// (z -10, z 7: behind the start) and 3 mm (z 12) is ok; unticking it gives the plain Up to face, ok.
#[gpui::test]
fn up_to_face_offset_opens_at_25_mm_measured_back_toward_the_start(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "up-to-offset", Some(starts["overlap"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![part_face(v, false, 0.01)];
        v.start_feature("extrude", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    let top = cx.update(|cx| part_face(view.read(cx), true, 0.015));
    let set = |cx: &mut TestAppContext, k: &str, v: ParamValue| {
        dialog.update(cx, |d, cx| d.set_value(k, v, cx));
        for _ in 0..2 {
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        }
        cx.update(|cx| dialog.read(cx).title_red())
    };
    set(cx, "endBound", ParamValue::Enum("UP_TO_SURFACE".into()));
    let plain = set(cx, "endBoundEntityFace", ParamValue::Query(vec![top]));
    let ticked = set(cx, "hasOffset", ParamValue::Bool(true));
    // Typed as live: the field focused with its text selected, the number, Tab.
    let typed = |cx: &mut TestAppContext, n: &str| {
        cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("offsetDistance", w, cx))).unwrap();
        draw(cx, window);
        keys(cx, window, &[n, "tab"]);
        for _ in 0..2 {
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        }
        cx.update(|cx| dialog.read(cx).title_red())
    };
    let three = typed(cx, "3");
    let eight = typed(cx, "8");
    let unticked = set(cx, "hasOffset", ParamValue::Bool(false));
    assert_eq!((plain, ticked, three, eight, unticked), (false, true, false, true, false), "title red: up to the top, offset 25, 3, 8 mm, unticked");
}

/// Live ex555-remove-scope-chip-x, ex556-remove-scope-x: in a Remove with Merge scope 'Part 2', a click on the chip
/// itself keeps it and makes Merge scope the active field, so a part click then goes into it ('Part 2', 'Part 1');
/// the chip's x empties the field and the title turns red.
#[gpui::test]
fn a_merge_scope_chip_click_activates_the_field_and_its_x_empties_it(cx: &mut TestAppContext) {
    let (window, view, dialog) = remove_scoped_to_part_2(cx, "scope-chip");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.click_query("entities", w, cx))).unwrap();
    draw(cx, window);
    let chip = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("chip-booleanScope-0").expect("the Part 2 chip");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(chip.origin + gpui_kit::point(px(20.), chip.size.height / 2.), Modifiers::default());
    draw(cx, window);
    let active = cx.update(|cx| dialog.read(cx).active_filter().map(|x| x.0));
    assert_eq!((active.as_deref(), merge_scope(cx, &view, &dialog)), (Some("booleanScope"), vec!["Part 2".to_string()]), "a chip click: Merge scope active, Part 2 kept");
    let front = |v: &PartStudioView| {
        let b = v.display.bodies.iter().find(|b| b.name == "Part 1").expect("Part 1");
        let f = b.face_refs.iter().find(|f| v.frame_of_ref(f).is_some_and(|fr| fr.normal.y < -0.99)).expect("Part 1's front face");
        v.built.as_ref().unwrap().picks.ids_for(f).first().copied().expect("its pick")
    };
    click_pick(cx, window, &view, front, glam::DVec3::new(0.01, 0.0, 0.005));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(merge_scope(cx, &view, &dialog), ["Part 2", "Part 1"], "the part click goes into Merge scope");
    for _ in 0..2 {
        let x = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("chipx-booleanScope-0").expect("the chip's x");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(x.center(), Modifiers::default());
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    }
    let after = cx.update(|cx| (dialog.read(cx).feature.params.query("booleanScope").len(), dialog.read(cx).title_red()));
    assert_eq!(after, (0, true), "(Merge scope entries, title red) after both x clicks");
}

/// Live ut460-vertex s32 (and cs105-front-face s9: "Vertex of Origin"): in a dialog the click on a part's corner at
/// the origin is the Origin's, which Merge scope doesn't take: Part 1 stays out.
#[gpui::test]
fn a_part_corner_at_the_origin_clicked_into_merge_scope_is_the_origins(cx: &mut TestAppContext) {
    let (window, view, dialog) = remove_scoped_to_part_2(cx, "scope-origin-corner");
    let corner = |v: &PartStudioView| {
        let picks = &v.built.as_ref().unwrap().picks;
        (0..picks.len() as u32).find(|&i| picks.get(i).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Vertex && t.anchor.is_some_and(|a| a.length() < 1e-9))).expect("Part 1's corner at the origin")
    };
    click_pick(cx, window, &view, corner, glam::DVec3::ZERO);
    assert_eq!(merge_scope(cx, &view, &dialog), ["Part 2"], "nothing taken");
    // The corner's own pick is under the Origin's glyph: there the pick gives one of the part's edges, still the
    // Origin's; the edge clicked away from it gives its part.
    let edge = |v: &PartStudioView| {
        let picks = &v.built.as_ref().unwrap().picks;
        let at = |kind| (0..picks.len() as u32).find(|&i| picks.get(i).is_some_and(|t| t.kind == kind && (kind != crate::scene_builder::PickKind::Vertex || t.anchor.is_some_and(|a| a.length() < 1e-9))));
        let body = at(crate::scene_builder::PickKind::Vertex).and_then(|i| v.body_of(&picks.get(i)?.reference)).expect("the corner's part");
        (0..picks.len() as u32).find(|&i| picks.get(i).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Edge && v.body_of(&t.reference) == Some(body.clone()))).expect("an edge of that part")
    };
    click_pick(cx, window, &view, edge, glam::DVec3::ZERO);
    assert_eq!(merge_scope(cx, &view, &dialog), ["Part 2"], "an edge under the Origin: nothing taken");
    click_pick(cx, window, &view, edge, glam::DVec3::new(0.01, 0.0, 0.0));
    assert_eq!(merge_scope(cx, &view, &dialog).len(), 2, "the edge away from the Origin takes its part");
}

/// Live mf109-sp-spline-r1 (qa MODIFY-FILLET-SPLINE-RADIUS): Fillet 2's R2 rolling-ball face along the spline picked in
/// Modify fillet fills Fillet radius with 2 mm, as through the agent API.
#[gpui::test]
fn modify_fillet_takes_a_spline_fillets_radius_in_the_dialog(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "mf-spline-radius", Some(starts["spline-fillet-asm"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).context.is_some());
    let face = cx.update(|cx| {
        let p = glam::DVec3::new(0.050586, 0.015, 0.019414);
        let ctx = view.read(cx).context.clone().expect("regenerated");
        let near = ctx.bodies.iter().flat_map(|b| b.shape.faces().iter().enumerate().filter_map(|(i, f)| Some((f.project_point(p).ok()?.distance, Reference::Face((*b.faces[i]).clone())))).collect::<Vec<_>>());
        let (d, face) = near.min_by(|a, b| a.0.total_cmp(&b.0)).expect("faces");
        // (Live's click point, 0.47 mm off the round in ours: the nearest face, the R2 round.)
        assert!(d < 1e-3, "Fillet 2's face near the point: nearest {d}");
        face
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("modifyFillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).ui.std_edit_old.is_some() && view.read(cx).ui.std_edit_task.is_none() && !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Modify fillet dialog").dialog.clone());
    dialog.update(cx, |d, cx| {
        d.add_pick(face, cx);
    });
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).ui.std_edit_task.is_none() && !view.read(cx).ui_busy());
    let radius = cx.update(|cx| format!("{:?}", dialog.read(cx).feature.params.get("radius")));
    assert!(radius.contains("\"2 mm\""), "{radius}");
}

/// Live2 feedback.json (documentLoad): an opening studio shows "Loading studio data…" until a result is in and
/// "Loading graphics…" while its scene builds; nothing in the first moment of a quick open, nor once it is drawn.
#[gpui::test]
fn an_opening_studio_says_what_it_is_loading(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "loading");
    wait_until(cx, window, |cx| view.read(cx).ui.loaded);
    assert_eq!(cx.update(|cx| view.read(cx).loading_message()), None, "drawn: nothing");
    view.update(cx, |v, _| {
        v.ui.loaded = false;
        v.ui.opened_at = std::time::Instant::now();
    });
    assert_eq!(cx.update(|cx| view.read(cx).loading_message()), None, "a quick open shows nothing at first");
    view.update(cx, |v, _| v.ui.opened_at = std::time::Instant::now() - std::time::Duration::from_secs(1));
    assert_eq!(cx.update(|cx| view.read(cx).loading_message()), Some("Loading studio data…"));
}

/// live ctx-menus-1117: on every graphics menu that names a part (here a part edge's), "Where used for Part 1…" sits
/// in its own group right after the Create Drawing / Export… group.
#[gpui::test]
fn where_used_for_the_part_has_its_own_group_after_export(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "where-used-menu", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let edge = v.display.bodies.first().and_then(|b| b.edge_refs.first().cloned()).expect("an edge");
            let target = v.built.as_ref().and_then(|b| b.picks.ids_for(&edge).first().and_then(|id| b.picks.get(*id)).cloned());
            v.open_context_menu(target, gpui_kit::point(px(600.), px(400.)), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let rows = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels())).expect("the menu");
    let at = rows.iter().position(|r| r == "Where used for Part 1…").expect("Where used for Part 1…");
    assert_eq!((rows[at - 2].as_str(), rows[at - 1].as_str(), rows.get(at + 1).map(String::as_str)), ("Export…", "———", Some("———")), "{rows:?}");
}

/// Live cfg-1118: Configurations docks at the right, 712 px with its 6 px gutter, and the graphics shrink by it (live's
/// 1920 px window).
#[gpui::test]
fn the_configurations_panel_docks_712_px_and_the_graphics_shrink(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "cfg-panel-width");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1920.), px(1080.)));
    draw(cx, window);
    let graphics = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).size().x);
    let before = graphics(cx);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
        cx.notify();
    }));
    draw(cx, window);
    draw(cx, window);
    let panel = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("right-panel").expect("the panel drawn");
    let after = graphics(cx);
    let w = f64::from(f32::from(panel.size.width));
    assert!((w - 718.0).abs() < 1.0, "the panel 712 px and its gutter: {w}");
    assert!((before - after - w).abs() < 2.0, "the graphics shrink by the panel: {before} -> {after}, the panel {w}");
}

/// Live2 cfg-1118 (qa CFGFEEL-ROW-CLICK-SWITCHES): a plain click on a configuration row doesn't switch to it; only the
/// row menu's Switch to and the feature list's box do.
#[gpui::test]
fn a_click_on_a_configuration_row_doesnt_switch_to_it(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-row-click", &[("width", "30 mm")]);
    let (rows, input) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            let rows: Vec<String> = match v.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input)).map(|i| &i.kind) {
                Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
                _ => Vec::new(),
            };
            (rows, input)
        })
    });
    draw(cx, window);
    let before = cx.update(|cx| view.read(cx).config_values.0.get(&input).cloned());
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds(Box::leak(format!("cfg-row {input} {}", rows[1]).into_boxed_str())).expect("row A drawn");
    vcx.simulate_click(b.center(), Modifiers::default());
    draw(cx, window);
    let after = cx.update(|cx| view.read(cx).config_values.0.get(&input).cloned());
    assert_ne!(after.as_deref(), Some(rows[1].as_str()), "the click didn't switch to A");
    assert_eq!(after, before);
}

/// Live2 ps-feel2-1118: a configuration row's menu: the current row has no Switch to and no Delete row, the default row
/// no Set as default, the first no Move up, the last no Move down.
#[gpui::test]
fn a_configuration_rows_menu_offers_what_live_offers(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-row-menu", &[("width", "30 mm")]);
    let (rows, input) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
                noshape_ops::config::add_option(ps, &input, "B".into());
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            let rows: Vec<String> = match v.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input)).map(|i| &i.kind) {
                Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
                _ => Vec::new(),
            };
            (rows, input)
        })
    });
    assert_eq!(rows.len(), 3, "Default, A, B");
    draw(cx, window);
    let mut menus = Vec::new();
    for r in &rows {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = vcx.debug_bounds(Box::leak(format!("cfg-row {input} {r}").into_boxed_str())).expect("the row drawn");
        vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Right, position: b.center(), modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
        vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Right, position: b.center(), modifiers: Modifiers::default(), click_count: 1 });
        draw(cx, window);
        menus.push(cx.update(|cx| crate::os_menu::open_labels(cx)).into_iter().filter(|s| s != "———").collect::<Vec<_>>());
        keys(cx, window, &["escape"]);
    }
    let want: Vec<Vec<String>> = [
        vec!["Duplicate row", "Move down"],
        vec!["Switch to \"A\"", "Set as default", "Duplicate row", "Move up", "Move down", "Delete row"],
        vec!["Switch to \"B\"", "Set as default", "Duplicate row", "Move up", "Delete row"],
    ]
    .iter()
    .map(|m| m.iter().map(|s| s.to_string()).collect())
    .collect();
    assert_eq!(menus, want, "the menus of Default (current, default, first), A and B (last)");
}

const PROBE_FS: &str = r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");

export enum ProbeMode
{
    annotation { "Name" : "First mode" }
    FIRST,
    annotation { "Name" : "Second mode" }
    SECOND
}

export enum ProbeSide
{
    annotation { "Name" : "Left" }
    LEFT,
    annotation { "Name" : "Right" }
    RIGHT
}

const probeTable = {
        "name" : "size", "displayName" : "Size",
        "entries" : {
            "Small" : { "name" : "grade", "displayName" : "Grade", "entries" : { "A" : 1, "B" : 2 } },
            "Large" : { "name" : "grade", "displayName" : "Grade", "entries" : { "A" : 3, "B" : 4 } }
        }
    };

annotation { "Feature Type Name" : "Probe all", "Feature Type Description" : "live2 probe" }
export const probeAll = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Faces", "Filter" : EntityType.FACE, "MaxNumberOfPicks" : 2 }
        definition.faces is Query;
        annotation { "Name" : "Mode" }
        definition.mode is ProbeMode;
        annotation { "Name" : "Side", "UIHint" : UIHint.HORIZONTAL_ENUM }
        definition.side is ProbeSide;
        annotation { "Name" : "Length" }
        isLength(definition.len, LENGTH_BOUNDS);
        annotation { "Name" : "Angle" }
        isAngle(definition.ang, ANGLE_360_BOUNDS);
        annotation { "Name" : "Count" }
        isInteger(definition.count, POSITIVE_COUNT_BOUNDS);
        annotation { "Name" : "Ratio" }
        isReal(definition.ratio, POSITIVE_REAL_BOUNDS);
        annotation { "Name" : "Label" }
        definition.label is string;
        annotation { "Name" : "Flip", "UIHint" : UIHint.OPPOSITE_DIRECTION }
        definition.flip is boolean;
        annotation { "Name" : "Fail on purpose" }
        definition.fail is boolean;
        annotation { "Name" : "More options" }
        definition.more is boolean;
        if (definition.more)
        {
            annotation { "Name" : "Extra length", "UIHint" : UIHint.REMEMBER_PREVIOUS_VALUE }
            isLength(definition.extra, LENGTH_BOUNDS);
        }
        annotation { "Name" : "Size", "Lookup Table" : probeTable }
        definition.size is LookupTablePath;
    }
    {
        if (definition.fail)
            throw regenError("Probe failure on purpose", ["len"]);
    });
"#;

/// A Part Studio with Feature Studio "Probe" (`PROBE_FS`) and the dialog of its "Probe all" open.
fn probe_dialog(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = part_studio(cx, name);
    let fs = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut id = None;
            v.doc.update(cx, |doc, cx| {
                doc.edit_document("Add tabs", cx, |d| id = Some(d.add_tab("Probe", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(PROBE_FS)))));
                let _ = doc.custom_features();
            });
            id.expect("the tab")
        })
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(&noshape_model::custom::type_id(fs, "probeAll"), w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    (window, view)
}

/// Live2 custom-feature-1118 (b1, b3, b4): a custom feature's generated dialog: a plain enum is a select without a
/// label, HORIZONTAL_ENUM tabs, defaults from the bounds, the OPPOSITE_DIRECTION boolean a flip, a lookup table one
/// select per level; ticked, the conditional field shows under its checkbox; a regenError naming `len` turns the title
/// red and Length pink, its message only in the title's tooltip.
#[gpui::test]
fn a_custom_features_dialog_is_generated_and_fails_as_live(cx: &mut TestAppContext) {
    let (window, view) = probe_dialog(cx, "cf-probe");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let state = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let fields = |s: &serde_json::Value| -> Vec<(String, String, String)> {
        s["fields"].as_array().into_iter().flatten().map(|f| (f["label"].as_str().unwrap_or("-").to_string(), f["text"].as_str().unwrap_or_default().to_string(), f["state"].as_str().unwrap_or_default().to_string())).collect()
    };
    let s = state(cx);
    assert_eq!(s["tabs"].as_array().map(|t| t.iter().map(|t| t["label"].as_str().unwrap_or_default().to_string()).collect::<Vec<_>>()), Some(vec!["Left".to_string(), "Right".to_string()]));
    let labels: Vec<String> = fields(&s).into_iter().map(|f| format!("{} {}", f.0, f.1).trim().to_string()).collect();
    assert_eq!(labels, ["Faces", "- First mode", "Length 25 mm", "Angle 30 deg", "Count 2", "Ratio 1", "Label", "toggle", "Fail on purpose", "More options", "Size Small", "Grade A"]);
    dialog.update(cx, |d, cx| {
        d.set_value("more", noshape_model::ParamValue::Bool(true), cx);
        d.set_value("fail", noshape_model::ParamValue::Bool(true), cx);
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_regen(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && dialog.read(cx).status.is_some());
    draw(cx, window);
    let s = state(cx);
    let f = fields(&s);
    assert_eq!(s["titleState"], "error", "the title red");
    assert!(f.iter().any(|f| f.0 == "Length" && f.2 == "error"), "Length pink: {f:?}");
    let more = f.iter().position(|f| f.0 == "More options").expect("More options");
    assert_eq!(f.get(more + 1).map(|f| f.0.as_str()), Some("Extra length"), "under its checkbox");
    let title = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dialog-title").expect("the title");
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(title.origin.x + px(20.), title.center().y), None, Modifiers::default());
    for _ in 0..50 {
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Probe all 1 did not regenerate properly: Probe failure on purpose A parameter value is not valid."));
}

/// Live workflow 13 step 10 (qa CUSTOM-FEATURE-DIALOG-HELP): a custom feature's dialog has no "?" help; a built-in's has.
/// Live errors-1123 lp-feat-off: an error naming a checkbox (Reapply features off: "Could not create all instances…")
/// reads as it is; one naming a value field appends " A parameter value is not valid.".
#[gpui::test]
fn an_error_naming_a_checkbox_adds_no_value_suffix(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "checkbox-error");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("linearPattern", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Linear pattern dialog").dialog.clone());
    let msg = "Could not create all instances, some instances failed to regenerate.";
    let title = |cx: &mut TestAppContext, field: &str| {
        dialog.update(cx, |d, cx| {
            d.set_status(Some((noshape_model::display::FeatureStatus::Error, msg.to_string())), cx);
            d.set_faulty(vec![field.to_string()], false, Vec::new(), cx);
            d.title_status().map(|s| s.1)
        })
    };
    assert_eq!(title(cx, "fullFeaturePattern").as_deref(), Some(msg), "a checkbox: the message alone");
    assert_eq!(title(cx, "distance"), Some(format!("{msg} A parameter value is not valid.")), "a value field: the suffix");
}

/// Live errors-1123 loft empty: an error naming a list of selections (Loft's Profiles) reads as it is.
#[gpui::test]
fn an_error_naming_a_list_of_selections_adds_no_value_suffix(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "array-error");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("loft", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Loft dialog").dialog.clone());
    let msg = "Select profiles in order from start to finish.";
    let title = dialog.update(cx, |d, cx| {
        d.set_status(Some((noshape_model::display::FeatureStatus::Error, msg.to_string())), cx);
        d.set_faulty(vec!["sheetProfilesArray".to_string()], false, Vec::new(), cx);
        d.title_status().map(|s| s.1)
    });
    assert_eq!(title.as_deref(), Some(msg));
}

/// Live errors-1123 loft guides-empty: a guide entry without its pick reads "No selections".
#[gpui::test]
fn an_empty_guide_entry_reads_no_selections(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "empty-guide");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("loft", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Loft dialog").dialog.clone());
    dialog.update(cx, |d, _| {
        d.feature.params.set("addGuides", noshape_model::ParamValue::Bool(true));
        d.feature.params.set("guidesArray", noshape_model::ParamValue::Array(vec![Default::default()]));
    });
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap().to_string();
    assert!(state.contains("Guides No selections"), "{state}");
}

/// Live errors-1123: an error that blames none of the inputs (draft face-parallel, a fillet too big on a picked face)
/// leaves every entry dark; one that blames an input (a chamfer or fillet too big's edge) draws that entry red.
#[gpui::test]
fn only_the_inputs_an_error_blames_draw_their_entries_red(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "blamed-entry", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let fillet = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Fillet 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(fillet, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Fillet dialog").dialog.clone());
    let red = |cx: &mut TestAppContext, blame: bool| {
        dialog.update(cx, |d, cx| {
            d.set_status(Some((noshape_model::display::FeatureStatus::Error, "Failed to fillet selections.".to_string())), cx);
            let edge = d.feature.params.query("entities")[0].clone();
            d.set_faulty(Vec::new(), false, if blame { vec![edge.clone()] } else { Vec::new() }, cx);
            d.entry_failing("entities", &edge)
        })
    };
    assert_eq!((red(cx, false), red(cx, true)), (false, true), "(blaming nothing, blaming the edge)");
}

/// Live errors-1123 fl-joint2: an error naming a selection field draws its entry red ("Edge of Flange 1"); one naming
/// another field leaves it dark.
#[gpui::test]
fn an_error_naming_a_selection_field_draws_its_entry_red(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "faulty-entry", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let fillet = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Fillet 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(fillet, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Fillet dialog").dialog.clone());
    let red = |cx: &mut TestAppContext, field: &str| {
        dialog.update(cx, |d, cx| {
            d.set_status(Some((noshape_model::display::FeatureStatus::Error, "Failed to fillet.".to_string())), cx);
            d.set_faulty(vec![field.to_string()], false, Vec::new(), cx);
            let edge = d.feature.params.query("entities")[0].clone();
            d.entry_failing("entities", &edge)
        })
    };
    assert_eq!((red(cx, "entities"), red(cx, "radius")), (true, false), "(the error names the edges, the radius)");
}

#[gpui::test]
fn a_custom_features_dialog_has_no_help(cx: &mut TestAppContext) {
    let (window, _view) = probe_dialog(cx, "cf-probe-help");
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dlg-help").is_none(), "no help in a custom feature's dialog");
    let (window, view) = part_studio(cx, "builtin-help");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dlg-help").is_some(), "Extrude's dialog has its help");
}

/// Live2 custom-feature-1118 (Feature Studio edits): a committed edit is picked up by the document at once (the next
/// dialog and regeneration use it), but an open dialog keeps its labels: a renamed parameter isn't shown in it.
#[gpui::test]
fn an_open_custom_feature_dialog_keeps_its_labels_after_a_commit(cx: &mut TestAppContext) {
    let (window, view) = probe_dialog(cx, "cf-probe-commit");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let labels = |cx: &mut TestAppContext| -> Vec<String> {
        let s = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
        s["fields"].as_array().into_iter().flatten().filter_map(|f| f["label"].as_str().map(str::to_string)).collect()
    };
    assert!(labels(cx).iter().any(|l| l == "Length"), "{:?}", labels(cx));
    let fs = cx.update(|cx| view.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| t.name == "Probe").map(|t| t.id)).expect("the Probe tab");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.doc.update(cx, |doc, cx| {
                doc.edit_tab(fs, "Commit Feature Studio", cx, |c| {
                    if let noshape_model::TabContent::FeatureStudio(f) = c {
                        f.save(PROBE_FS.replace("\"Name\" : \"Length\"", "\"Name\" : \"Length renamed\""));
                        f.commit();
                    }
                });
                let _ = doc.custom_features();
            });
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let ty = noshape_model::features::get(&noshape_model::custom::type_id(fs, "probeAll")).expect("the committed type");
    assert!(ty.params.iter().any(|p| p.label == "Length renamed"), "the document has the edit");
    let shown = labels(cx);
    assert!(shown.iter().any(|l| l == "Length") && !shown.iter().any(|l| l == "Length renamed"), "the open dialog unchanged: {shown:?}");
}

/// Live2 custom-feature-1118 (e2, e4): a custom feature from another document's V1 once that document has a V2: the
/// row's blue update indicator ("Change version of linked document") and, in its menu, Update linked document… and
/// Open linked document.
#[gpui::test]
fn a_linked_feature_behind_a_newer_version_shows_the_update_indicator(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("noshape-ui-linked-lib-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let lib = dir.join("lib.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", lib.display()));
    }
    let lib_s = lib.to_str().unwrap().to_string();
    let mut ctx = noshape_ops::Ctx::new();
    let mut call = |tool: &str, args: serde_json::Value| noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
    call("document_create", serde_json::json!({ "path": lib_s }));
    call("tab_create", serde_json::json!({ "kind": "featurestudio", "name": "Probe" }));
    call("featurestudio_edit", serde_json::json!({ "tab": "Probe", "source": PROBE_FS }));
    call("featurestudio_commit", serde_json::json!({ "tab": "Probe" }));
    call("history_create_version", serde_json::json!({ "name": "V1" }));
    let types = call("feature_types", serde_json::json!({ "document": lib_s, "version": "V1" }));
    let ty = types["feature_studios"][0]["features"][0]["type"].as_str().expect("Probe all").to_string();
    call("featurestudio_edit", serde_json::json!({ "tab": "Probe", "source": PROBE_FS.replace("live2 probe", "probe, edited") }));
    call("featurestudio_commit", serde_json::json!({ "tab": "Probe" }));
    call("history_create_version", serde_json::json!({ "name": "V2" }));
    let (window, view) = part_studio_with(cx, "linked-update", |path| {
        let session = crate::session::Session::create(path, crate::user_units::new_document()).unwrap();
        drop(session);
        let mut ctx = noshape_ops::Ctx::new();
        let mut call = |tool: &str, args: serde_json::Value| noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call("document_open", serde_json::json!({ "path": path.to_str().unwrap() }));
        call("feature_add", serde_json::json!({ "tab": "Part Studio 1", "type": ty }));
        drop(ctx);
        crate::session::Session::open(path).unwrap()
    });
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui.outdated_linked.is_empty());
    draw(cx, window);
    let id = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.last().map(|f| f.id))).expect("Probe all 1");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds(Box::leak(format!("feat-update-{id:?}").into_boxed_str())).is_some(), "the update indicator");
    let row = vcx.debug_bounds(Box::leak(format!("feature-row-{id:?}").into_boxed_str())).expect("the row");
    let at = gpui_kit::point(row.origin.x + px(40.), row.center().y);
    vcx.simulate_mouse_down(at, gpui_kit::MouseButton::Right, Modifiers::default());
    vcx.simulate_mouse_up(at, gpui_kit::MouseButton::Right, Modifiers::default());
    draw(cx, window);
    let labels = cx.update(|cx| crate::os_menu::open_labels(cx));
    assert!(labels.iter().any(|l| l == "Update linked document…") && labels.iter().any(|l| l == "Open linked document"), "{labels:?}");
}


/// Live errors-1118 (Configurations): a Variable input's value out of range ("500" for 1–100 mm) or not a value ("abc")
/// stays in the box, the unit added, pink with a red underline and no message, and the model keeps the last good value;
/// a good one applies.
#[gpui::test]
fn the_configurations_box_refuses_a_value_out_of_range_or_not_a_value(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-refused", &[("width", "30 mm")]);
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| input = noshape_ops::config::add_variable_input(ps, "Len", "LENGTH", "10 mm", Some(("1 mm".into(), "100 mm".into()))));
            input
        })
    });
    draw(cx, window);
    let key = format!("cfgbox-val-{input}");
    let enter = |cx: &mut TestAppContext, text: &str| {
        cx.update_window(window, |_, w, cx| {
            let st = view.read(cx).panel_inputs.get(&key).map(|(st, _)| st.clone()).expect("the box's Len field");
            st.update(cx, |s, cx| {
                s.focus(w, cx);
                s.set_value(text.to_string(), w, cx);
            });
        })
        .unwrap();
        draw(cx, window);
        keys(cx, window, &["enter"]);
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            let shown = v.panel_inputs.get(&key).map(|(st, _)| st.read(cx).value().to_string()).unwrap_or_default();
            (shown, v.config_values.0.get(&input).cloned())
        })
    };
    assert_eq!(enter(cx, "500"), ("500 mm".to_string(), None), "out of range: kept with its unit, not applied");
    assert_eq!(enter(cx, "abc"), ("abc".to_string(), None), "not a value: kept, not applied");
    assert_eq!(enter(cx, "20").1.as_deref(), Some("20 mm"), "a good value applies");
}

/// Live errors-1118 (panel.png, panel-len-only.png): the Configurations box stands as tall with two inputs as with one,
/// the second row cut off (it scrolls).
#[gpui::test]
fn the_configurations_box_stays_one_input_tall_with_two(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-box-two", &[("width", "30 mm")]);
    let box_h = |cx: &mut TestAppContext| {
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.debug_bounds("cfg-box").expect("the box drawn").size.height
    };
    cx.update(|cx| view.update(cx, |v, cx| v.edit_config("Configure", cx, |ps| {
        noshape_ops::config::add_variable_input(ps, "Len", "LENGTH", "10 mm", None);
    })));
    let one = box_h(cx);
    let mut list = String::new();
    cx.update(|cx| view.update(cx, |v, cx| v.edit_config("Configure", cx, |ps| {
        list = noshape_ops::config::add_input(ps, "List");
    })));
    let two = box_h(cx);
    assert!((one - two).abs() < px(0.5), "one input {one:?}, two {two:?}");
    // Live cfglabel-1120: a 45 px pane under the title; its rows 2 px in and 25 px short of the box's right edge
    // (Chrome's scrollbar, 5 px each side of it; qa psui5: rows 42..220, the border at 245), the split button 10 px.
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let pane = vcx.debug_bounds("cfg-box").expect("the box drawn");
    let label = vcx.debug_bounds(Box::leak(format!("cfgbox-label-{list}").into_boxed_str())).expect("the List's label");
    let field = vcx.debug_bounds(Box::leak(format!("cfgbox-field-{list}").into_boxed_str())).expect("the List's field");
    assert!((label.left() - pane.left() - px(2.)).abs() < px(0.5), "rows 2 px in: {:?} in {:?}", label, pane);
    assert!((pane.right() - field.right() - px(25.)).abs() < px(0.5), "rows 25 px short (the scrollbar): {:?} in {:?}", field, pane);
    let split = vcx.debug_bounds("cfgbox-split").expect("the split button");
    assert!((pane.right() - split.right() - px(10.)).abs() < px(0.5), "the split button 10 px from the border: {:?} in {:?}", split, pane);
    assert!(cx.update(|cx| view.read(cx).ui.cfg_box_overflow.get()), "the second input scrolls");
}

/// Live cfglabel-1120: the Configurations box has no label column: a label is its text + 5 px each side, the field takes
/// the rest of the row; a Variable's field keeps 100 px, its long label cut to what is left.
#[gpui::test]
fn the_configurations_box_labels_take_their_texts_width(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-labels", &[("width", "30 mm")]);
    let (size, long) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let (mut size, mut long) = (String::new(), String::new());
            v.edit_config("Configure", cx, |ps| {
                size = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::rename_input(ps, &size, "Size".into());
                long = noshape_ops::config::add_variable_input(ps, "A much longer input name", "LENGTH", "25 mm", None);
            });
            v.ui.cfg_box_h = Some(200.);
            (size, long)
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut b = |k: &str| vcx.debug_bounds(Box::leak(k.to_string().into_boxed_str())).unwrap_or_else(|| panic!("{k} drawn"));
    let (sl, sf) = (b(&format!("cfgbox-label-{size}")), b(&format!("cfgbox-field-{size}")));
    let (ll, lf) = (b(&format!("cfgbox-label-{long}")), b(&format!("cfgbox-field-{long}")));
    let w = |r: Bounds<gpui_kit::Pixels>| f32::from(r.size.width);
    assert!((20.0..50.0).contains(&w(sl)), "Size's label {:.1} px: its text + 10 (live 31.9), no 80 px column", w(sl));
    assert!((sf.left() - sl.right()).abs() < px(0.5), "Size's field starts at its label's end");
    assert!((w(lf) - 100.).abs() < 0.5, "the Variable's field keeps 100 px: {:.1}", w(lf));
    assert!((lf.left() - ll.right()).abs() < px(0.5) && (w(ll) + w(lf) - (w(sl) + w(sf))).abs() < 0.5, "the long label takes the rest of the row");
}

/// Live's sketch keys (interaction-feel shortcuts-sk-1118): Ctrl+M does nothing; ` with nothing under the pointer
/// opens Select other "(No selections found)"; Shift+X opens Section view over the sketch, its Esc leaving the sketch
/// open; Shift+N makes the sketch dialog's name an edit box, Enter naming the sketch; Shift+V closes the sketch (as
/// ✓) and opens Named views.
#[gpui::test]
fn sketch_keys_as_lives(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-keys", Tool::Select);
    let open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.is_some());
    keys(cx, window, &["ctrl-m"]);
    assert!(open(cx), "Ctrl+M leaves the sketch open");
    assert_eq!(cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.type_id.clone())), Some("sketch".to_string()), "no Mate connector");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: DVec2::new(900.0, 150.0), modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["`"]);
    assert_eq!(cx.update(|cx| view.read(cx).ui.select_other.as_ref().map(|s| s.hits.len())), Some(0), "the empty Select other box");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).ui.select_other.is_none()) && open(cx), "Esc closes the box, the sketch stays");
    keys(cx, window, &["shift-x"]);
    assert!(cx.update(|cx| view.read(cx).ui.section_dialog.is_some()) && open(cx), "Section view over the sketch");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).ui.section_dialog.is_none()) && open(cx), "its Esc leaves the sketch open");
    keys(cx, window, &["shift-n"]);
    assert!(cx.update(|cx| view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).title_editing())), "the name is an edit box");
    keys(cx, window, &["B", "o", "x", "enter"]);
    assert_eq!(cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.name.clone())), Some("Box".to_string()));
    assert!(open(cx), "Enter in the name leaves the sketch open");
    keys(cx, window, &["shift-v"]);
    assert!(!open(cx) && cx.update(|cx| view.read(cx).named_views.is_some()), "Shift+V: the sketch closed, Named views open");
    let names: Vec<String> = cx.update(|cx| view.read(cx).studio(cx).map(|s| s.features.iter().map(|f| f.name.clone()).collect()).unwrap_or_default());
    assert!(names.iter().any(|n| n == "Box"), "the sketch kept as Box: {names:?}");
}

/// Live walk7 7-saved (qa FEEL-NAMED-VIEW-AFTER-SAVE): a view saved with Enter in Named views is then the picked one
/// (the select reads it, ⊗ on), the name field empty for the next.
#[gpui::test]
fn a_saved_named_view_is_the_picked_one(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "named-view-saved", None);
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_named_views(w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).named_views.is_some()), "Named views open");
    keys(cx, window, &["w", "7", "enter"]);
    let (picked, typed) = cx.update(|cx| {
        let v = view.read(cx);
        (v.named_view_picked.clone(), v.named_views.as_ref().map(|(st, _)| st.read(cx).value().to_string()))
    });
    assert_eq!((picked.as_deref(), typed.as_deref()), (Some("w7"), Some("")), "the select reads w7, the field empty");
}

/// Live display-modes-1125: Named views again (Shift+V) leaves it open; Enter on a blank name saves nothing, on a used one
/// shows "Name is already in use. New view not saved." and keeps the text until the field is cleared; new views go
/// last (not sorted).
#[gpui::test]
fn named_views_refuse_blank_and_used_names(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "named-view-names", None);
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    // (Shift+V's action, twice.)
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_named_views(w, cx))).unwrap();
        draw(cx, window);
    }
    assert!(cx.update(|cx| view.read(cx).named_views.is_some()), "Shift+V twice: still open");
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let names: Vec<String> = v.studio(cx).map(|s| s.named_views.iter().map(|n| n.name.clone()).collect()).unwrap_or_default();
            (names.join(","), v.named_view_taken, v.named_views.as_ref().map(|(st, _)| st.read(cx).value().to_string()).unwrap_or_default())
        })
    };
    keys(cx, window, &["space", "enter"]);
    assert_eq!(state(cx), (String::new(), false, " ".into()), "a blank name saves nothing");
    keys(cx, window, &["backspace", "z", "enter", "a", "enter"]);
    assert_eq!(state(cx), ("z,a".into(), false, String::new()), "in the order saved");
    keys(cx, window, &["z", "enter"]);
    assert_eq!(state(cx), ("z,a".into(), true, "z".into()), "a used name: the alert, the text kept");
    keys(cx, window, &["backspace"]);
    assert_eq!(state(cx), ("z,a".into(), false, String::new()), "the alert goes with the text");
}

/// Live shortcuts-sk-1118 / sketch-readout-1119: Shift+C in a sketch with no tool on selects the analysed line in the
/// sketch (orange) and the bottom right reads its Length.
#[gpui::test]
fn curve_analysis_in_a_sketch_selects_the_analysed_line(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let (window, view) = sketch_with(cx, "curve-in-sketch", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        if let Some(ed) = &mut v.sketch {
            ed.selection.clear();
        }
        v.toggle_analysis_tool(ToolKind::CurveSurface, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let (field, readout) = cx.update(|cx| {
        let v = view.read(cx);
        let units = v.doc.read(cx).session.doc.settings.units;
        let readout = v.sketch_data(cx).zip(v.sketch.as_ref()).map(|(data, ed)| ed.selection_readout(&data, &units)).unwrap_or_default();
        (v.ui.analysis_tool.as_ref().map(|t| t.selection.len()), readout)
    });
    assert_eq!(field, Some(1), "the line in the field");
    assert_eq!(readout.first().map(|r| r.0.as_str()), Some("Length"), "{readout:?}");
}

/// Live tools-1119 sc-2 / sc-3: in a rectangle's sketch with one line selected, Shift+C analyses that line only: one
/// curve in the field, only it selected, the Length readout kept.
#[gpui::test]
fn curve_analysis_in_a_sketch_takes_the_selected_line_only(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let (window, view) = sketch_with(cx, "curve-in-sketch-one", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    keys(cx, window, &["escape", "escape"]);
    let line = cx.update(|cx| {
        let v = view.read(cx);
        let sk = v.sketch.as_ref().map(|s| s.feature).expect("editing");
        let sd = v.display.sketches.iter().find(|s| s.feature == sk).expect("its display");
        assert_eq!(sd.curves.len(), 4, "the rectangle's lines");
        noshape_sketch::EntityId(sd.curves[0].entity)
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        if let Some(ed) = &mut v.sketch {
            ed.selection = vec![line];
        }
        v.toggle_analysis_tool(ToolKind::CurveSurface, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let (field, selected, readout) = cx.update(|cx| {
        let v = view.read(cx);
        let units = v.doc.read(cx).session.doc.settings.units;
        let readout = v.sketch_data(cx).zip(v.sketch.as_ref()).map(|(data, ed)| ed.selection_readout(&data, &units)).unwrap_or_default();
        (v.ui.analysis_tool.as_ref().map(|t| t.selection.len()), v.sketch.as_ref().map(|s| s.selection.clone()), readout)
    });
    assert_eq!((field, selected), (Some(1), Some(vec![line])), "(curves in the field, the sketch's selection)");
    assert_eq!(readout.first().map(|r| r.0.as_str()), Some("Length"), "{readout:?}");
}

/// Live2 session-studio-1119 (shot 31): Add configuration input › Checkbox opens the "Checkbox input" dialog (Name,
/// Default ticked; ✓ off until named) instead of adding "Checkbox 2" at once; "Rounded" + Enter adds "Rounded
/// (Default: true)".
#[gpui::test]
fn add_configuration_input_checkbox_opens_its_dialog(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-checkbox-dialog", &[("width", "30 mm")]);
    let inputs = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map(|s| s.configuration.inputs.clone()).unwrap_or_default());
    let before = inputs(cx).len();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_checkbox_input(w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(inputs(cx).len(), before, "nothing added yet");
    cx.update(|cx| {
        let v = view.read(cx);
        let d = v.ui.var_input.as_ref().expect("the dialog");
        assert_eq!(d.checkbox, Some(true), "Default ticked");
    });
    cx.update_window(window, |_, w, cx| {
        let st = view.read(cx).ui.var_input.as_ref().map(|d| d.name.clone()).expect("its Name");
        st.update(cx, |s, cx| s.set_value("Rounded".to_string(), w, cx));
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["enter"]);
    draw(cx, window);
    let all = inputs(cx);
    let added = all.last().expect("an input");
    assert_eq!(all.len(), before + 1);
    assert_eq!(added.name, "Rounded");
    assert!(matches!(added.kind, noshape_model::configuration::ConfigInputKind::Checkbox { default: true }), "{:?}", added.kind);
    assert!(cx.update(|cx| view.read(cx).ui.var_input.is_none()), "closed");
}

/// Live (ui-parity sketch-vertical-key, live2's camera retake): in the isometric view a line from the origin turns
/// vertical only while the pointer is within 7.5 px on screen of the plumb line through its start: 9 px off (the
/// recording's (0, 0) to (3, 30) on Top) adds Coincident alone, 6 px off makes it Vertical; the pointer coming there
/// in 8 moves through the reach (live's recorder) doesn't hold it.
#[gpui::test]
fn a_lines_vertical_reach_is_measured_on_the_screen_in_the_app(cx: &mut TestAppContext) {
    for (off, vertical, moves) in [(9.0, false, 0), (6.0, true, 0), (9.0, false, 8)] {
        let (window, view) = sketch_with(cx, "vertical-reach", Tool::Line);
        let (o, ex, ey) = cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.screen_map)).expect("a screen map");
        let to_px = |p: DVec2| glam::DMat2::from_cols(ex, ey).inverse() * (p - o);
        let start = to_px(DVec2::ZERO);
        let up = (to_px(DVec2::new(0.0, 0.03)) - start).normalize();
        let end = start + up * 120.0 + up.perp() * off;
        click(cx, window, &view, (start.x, start.y));
        for k in 1..moves {
            let at = start + (end - start) * (k as f64 / moves as f64);
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
                });
            })
            .unwrap();
            draw(cx, window);
        }
        click(cx, window, &view, (end.x, end.y));
        let got = cx.update(|cx| view.read(cx).sketch_data(cx).expect("sketching").sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Vertical { .. })));
        assert_eq!(got, vertical, "{off} px off plumb on screen, {moves} moves");
        cx.update_window(window, |_, w, _| w.remove_window()).unwrap();
    }
}

/// Psui SKETCH-ISO-ORIGIN-ALIGN (live mistake-sketch-drag-fixed-line s4): on Top in the isometric view a Line's first
/// click 25 px right of the origin and 3.5 px above it on screen is 10.3 px off the origin's horizontal (the sketch's x
/// axis, slanted on screen), out of its 7.5 px reach: live infers nothing there, nor does ours.
#[gpui::test]
fn a_lines_start_off_the_origins_slanted_horizontal_stays_put(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "iso-origin-align", Tool::Line);
    let (o, ex, ey) = cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.screen_map)).expect("a screen map");
    let to_px = |p: DVec2| glam::DMat2::from_cols(ex, ey).inverse() * (p - o);
    let origin = to_px(DVec2::ZERO);
    let x_axis = (to_px(DVec2::new(0.03, 0.0)) - origin).normalize();
    assert!((x_axis - DVec2::new(0.961, 0.277)).length() < 0.01, "live's isometric view: the x axis on screen {x_axis:?}");
    let start = origin + DVec2::new(25.0, -3.5);
    let seen = x_axis.perp_dot(start - origin).abs();
    click(cx, window, &view, (start.x, start.y));
    let end = start + DVec2::new(122.0, 3.0);
    click(cx, window, &view, (end.x, end.y));
    cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).expect("sketching");
        let kinds: Vec<&str> = d.sketch.constraints().map(|c| c.kind.name()).collect();
        let line = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).expect("the line");
        let (a, _) = d.sketch.endpoints(line.id).unwrap();
        let p = d.sketch.point(a).unwrap();
        assert!(kinds.is_empty() && (to_px(p) - start).length() < 1.0, "{seen:.1} px off: the start {:?} where clicked {start:?}, {kinds:?}", to_px(p));
    });
}

/// qa STALE-SKETCH-HOVER (b): a line's end lit by its reach (no GPU pick there) goes dark with the one move that takes
/// the pointer away into empty space, not a move later.
#[gpui::test]
fn a_reach_lit_end_goes_dark_with_the_move_away(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "stale-end-hover", Tool::Line);
    click(cx, window, &view, (300.0, 200.0));
    click(cx, window, &view, (400.0, 200.0));
    keys(cx, window, &["escape"]);
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let real_move = |cx: &mut TestAppContext, x: f32, y: f32| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(origin + gpui_kit::point(px(x), px(y)), None, Modifiers::default());
        draw(cx, window);
    };
    real_move(cx, 403.0, 202.0);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Hover(None), w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.hover));
    assert!(lit(cx).is_some(), "the end lit within its reach");
    real_move(cx, 600.0, 350.0);
    assert_eq!(lit(cx), None, "dark after the one move away");
}

/// Live rb-followup 11-18 (feel rows "The bar is #b8b8b8 away from the pointer, #c8d9e2 hovered"): the rollback bar is
/// grey, light blue-grey while the pointer is on it and grey again once it leaves.
#[gpui::test]
fn the_rollback_bar_is_grey_and_light_blue_grey_while_hovered(cx: &mut TestAppContext) {
    let (window, view) = one_part(cx, "rb-hover");
    draw(cx, window);
    let grey = crate::theme::p().rollback;
    assert_eq!(grey, gpui_kit::rgb(0xb8b8b8), "the bar's grey");
    let lit = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        crate::part_studio::rollback_bar_colour(false, v.ui.rollback_hovered.is_some(), grey)
    });
    let to = |cx: &mut TestAppContext, at: Point<gpui_kit::Pixels>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
        draw(cx, window);
    };
    let bar = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("rollback").expect("the rollback bar");
    to(cx, gpui_kit::point(px(900.), px(600.)));
    let away = lit(cx);
    to(cx, bar.center());
    let on = lit(cx);
    to(cx, bar.center() + gpui_kit::point(px(0.), px(120.)));
    assert_eq!((away, on, lit(cx)), (grey, gpui_kit::rgb(0xc8d9e2), grey), "the bar away, under the pointer, after it left");
}

/// Live (ps-list-1119 "a hole edge hovered in the graphics"): a hovered edge lights in the graphics and tints no row of
/// the feature list or the Parts list.
#[gpui::test]
fn a_hovered_edge_tints_no_list_row(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "edge-hover-rows");
    view.update(cx, |v, _| v.selection.clear());
    let edge = cx
        .update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.ids_where(|t| t.kind == noshape_scene::builder::PickKind::Edge).next()))
        .expect("an edge pick");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(edge)), w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let state = cx.update(|cx| {
        let v = view.read(cx);
        let rows = v.display.bodies.iter().map(|b| v.part_row_flags(b, cx)).filter(|f| *f != (false, false)).count();
        (v.highlighted_hover(cx).is_empty(), v.related_features(cx).len(), v.selected_features.len(), v.ui.list_hover, rows)
    });
    assert_eq!(state, (false, 0, 0, None, 0), "(nothing lit, related rows, selected rows, list hover, tinted part rows)");
}

/// Live workflow 10 (qa FEEL-ROW-HOVER-IN-OWN-DIALOG): Extrude 1 double-clicked to edit, the pointer still on its row,
/// lights only the region its dialog picked: the row of the feature being edited pre-highlights nothing (ours outlined
/// the whole extrude); another row hovered still does.
#[gpui::test]
fn the_edited_features_own_row_hovered_lights_nothing(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "own-row-hover");
    let (sketch, extrude) = cx.update(|cx| {
        let st = view.read(cx).studio(cx).expect("the studio");
        let id = |ty: &str| st.features.iter().find(|f| f.type_id == ty).map(|f| f.id).expect(ty);
        (id("sketch"), id("extrude"))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(extrude, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    let lit = |cx: &mut TestAppContext, row: noshape_model::reference::FeatureId| {
        view.update(cx, |v, _| v.ui.list_hover = Some(row));
        draw(cx, window);
        cx.update(|cx| view.read(cx).highlighted_hover(cx).len())
    };
    let (own, other) = (lit(cx, extrude), lit(cx, sketch));
    assert!(own == 0 && other > 0, "{own} entities lit by Extrude 1's own row, {other} by Sketch 1's");
}

/// Live 1.223 (rn-1222-1223 st4.json, sticky-h-*.png; TABLES-STICKY-HEADER-HSCROLL): the Cut list is live's table
/// ("Frame" members' Item | Qty | Standard | Description | Length | Angle 1 | Angle 2); scrolling the panel, the 34 px
/// column header stops at the panel's top while the rows pass under it, and is back under the title once scrolled back.
#[gpui::test]
fn a_cut_list_header_sticks_to_the_panel_top(cx: &mut TestAppContext) {
    // 24 unconnected members of different lengths: as many rows, taller than the panel.
    let shapes: Vec<serde_json::Value> = (0..24).map(|i| serde_json::json!({ "line": [[0, 40 * i], [20 + 5 * i, 40 * i]] })).collect();
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": shapes },
        { "type": "frame", "name": "Frame 1", "params": { "selections": ["Sketch 1 edges"] } }
    ] });
    let (window, view) = part_studio_from(cx, "cut-list-sticky", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).has_frames());
    view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::CutList);
        cx.notify();
    });
    draw(cx, window);
    let head = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("table-head:Cut list").map(|b| f32::from(b.top()));
    let panel_top = |cx: &mut TestAppContext| cx.update(|cx| f32::from(view.read(cx).ui.ct.panel_scroll.bounds().top()));
    let scroll = |cx: &mut TestAppContext, y: f32| {
        // A frame clamps the offset to the content (as a wheel scroll does at once), the next renders from it.
        cx.update(|cx| view.read(cx).ui.ct.panel_scroll.set_offset(gpui::point(px(0.), px(-y))));
        draw(cx, window);
        draw(cx, window);
    };
    let rows = cx.update(|cx| view.read(cx).context.as_ref().map(|c| noshape_model::regen::features::frames::cut_list(c, None).len()));
    let at_rest = head(cx).expect("the cut list's column header");
    let top = panel_top(cx);
    scroll(cx, 300.);
    let scrolled = head(cx).expect("the header while scrolled");
    let (offset, max) = cx.update(|cx| {
        let s = &view.read(cx).ui.ct.panel_scroll;
        (f32::from(s.offset().y), f32::from(s.max_offset().y))
    });
    let bar = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("table-hscroll:Cut list");
    let panel = cx.update(|cx| view.read(cx).ui.ct.panel_scroll.bounds());
    let laid = cx.update(|cx| view.read(cx).ui.ct.grid_tops.borrow().clone());
    scroll(cx, 0.);
    let back = head(cx).expect("the header scrolled back");
    let near = |a: f32, b: f32| (a - b).abs() < 1.5;
    // Narrower than the table: the sideways bar sits on the panel's bottom while the table's own bottom is out of
    // view, and right under the table once scrolled to its end.
    let wide = crate::ui::right_panel_w();
    crate::ui::set_right_panel_w(300.);
    scroll(cx, 0.);
    let bar_at = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("table-hscroll:Cut list").map(|b| f32::from(b.bottom()));
    let grid_bottom = |cx: &mut TestAppContext| {
        let (offset, laid) = cx.update(|cx| (f32::from(view.read(cx).ui.ct.panel_scroll.offset().y), view.read(cx).ui.ct.grid_tops.borrow().get("Cut list").copied()));
        laid.map(|(t, h)| t + offset + h)
    };
    let pinned = bar_at(cx);
    let panel_bottom = cx.update(|cx| f32::from(view.read(cx).ui.ct.panel_scroll.bounds().bottom()));
    scroll(cx, 10_000.);
    let (under, end) = (bar_at(cx), grid_bottom(cx));
    crate::ui::set_right_panel_w(wide);
    assert_eq!(
        (pinned.map(|b| near(b, panel_bottom)), under.zip(end).map(|(b, e)| near(b, e + 16.))),
        (Some(true), Some(true)),
        "(the bar on the panel's bottom, then under the table): {pinned:?} vs {panel_bottom}, {under:?} vs {end:?} + 16"
    );
    assert_eq!(
        (rows, at_rest > top + 30., near(scrolled, top), near(back, at_rest)),
        (Some(24), true, true, true),
        "(cut list rows, header under the title at rest, at the panel's top scrolled 300 px, back in place): at rest {at_rest}, scrolled {scrolled}, back {back}, panel top {top}; scrolled to {offset} of {max}, panel {panel:?}, sideways bar {bar:?}, grids {laid:?}"
    );
}

/// Live cutlist-wheel (qa CUTLIST-WHEEL-SIDEWAYS, 24 rows, the table wider than the Tables panel): a plain wheel over
/// the rows or the header scrolls the panel down, never the table sideways; a sideways wheel (Shift+wheel on every OS)
/// scrolls the table and the panel stays put; a wheel over the footer strip below scrolls nothing.
#[gpui::test]
fn a_cut_list_wheel_scrolls_the_panel_and_a_sideways_wheel_the_table(cx: &mut TestAppContext) {
    let shapes: Vec<serde_json::Value> = (0..24).map(|i| serde_json::json!({ "line": [[0, 40 * i], [20 + 5 * i, 40 * i]] })).collect();
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": shapes },
        { "type": "frame", "name": "Frame 1", "params": { "selections": ["Sketch 1 edges"] } }
    ] });
    let (window, view) = part_studio_from(cx, "cut-list-wheel", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).has_frames());
    let wide = crate::ui::right_panel_w();
    crate::ui::set_right_panel_w(300.);
    view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::CutList);
        cx.notify();
    });
    draw(cx, window);
    draw(cx, window);
    let offsets = |cx: &mut TestAppContext| cx.update(|cx| {
        let ct = &view.read(cx).ui.ct;
        let table = ct.grid_scrolls.borrow().get("Cut list").map_or(0., |s| f32::from(s.offset().x));
        (f32::from(ct.panel_scroll.offset().y) < 0., table < 0.)
    });
    let reset = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let ct = &view.read(cx).ui.ct;
            ct.panel_scroll.set_offset(gpui::point(px(0.), px(0.)));
            if let Some(s) = ct.grid_scrolls.borrow().get("Cut list") {
                s.set_offset(gpui::point(px(0.), px(0.)));
            }
        });
        draw(cx, window);
    };
    let wheel = |cx: &mut TestAppContext, at: gpui::Point<gpui::Pixels>, x: f32, y: f32| {
        // (The wheel goes to what the last frame's hit test put under the pointer.)
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::ScrollWheelEvent { position: at, delta: gpui_kit::ScrollDelta::Lines(gpui_kit::point(x, y)), ..Default::default() });
        draw(cx, window);
        offsets(cx)
    };
    let head = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("table-head:Cut list").expect("the column header");
    // The header runs past the panel's right edge: aim inside the panel.
    let head_at = gpui::point(head.left() + px(100.), head.center().y);
    let row = head_at + gpui::point(px(0.), px(60.));
    let footer = cx.update(|cx| {
        let b = view.read(cx).ui.ct.panel_scroll.bounds();
        gpui::point(b.center().x, b.bottom() + px(20.))
    });
    let scrolls = cx.update(|cx| view.read(cx).ui.ct.grid_scrolls.borrow().get("Cut list").map(|s| f32::from(s.max_offset().x)));
    let mut got = Vec::new();
    for (at, x, y) in [(row, 0., -3.), (head_at, 0., -3.), (row, -3., 0.), (footer, 0., -3.), (footer, -3., 0.)] {
        reset(cx);
        got.push(wheel(cx, at, x, y));
    }
    crate::ui::set_right_panel_w(wide);
    assert!(scrolls.is_some_and(|m| m > 50.), "the table wider than the panel: sideways range {scrolls:?}");
    assert_eq!(
        got,
        vec![(true, false), (true, false), (false, true), (false, false), (false, false)],
        "(panel scrolled, table scrolled sideways) after a wheel over a row, the header, a sideways wheel over a row, a wheel and a sideways wheel over the footer"
    );
}

/// The S toolbar in a sketch (live behaviours "S key", sketch/38; qa S-TOOLBAR-BORDER): 175 × 62 with its 1 px border,
/// left at the pointer + 10, top at the pointer − 30.
#[gpui::test]
fn the_s_toolbar_is_175_by_62_at_the_pointer(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "s-toolbar", Tool::Select);
    view.update(cx, |v, cx| {
        v.ui.pointer = Some(DVec2::new(300.0, 200.0));
        v.toggle_mini_toolbar(cx);
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("mini-toolbar").expect("the S toolbar");
    let vp = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let (x, y) = (f32::from(b.origin.x - vp.x), f32::from(b.origin.y - vp.y));
    assert!((w - 175.0).abs() < 0.6 && (h - 62.0).abs() < 0.6 && (x - 310.0).abs() < 0.6 && (y - 170.0).abs() < 0.6, "{w} × {h} at ({x}, {y}) in the viewport");
}

/// Qa 11-22 (SKETCH-USE-VERTEX-OTHER-SKETCH, live workflows-1122 12 s9–12): in a sketch on Right, Select on another
/// sketch's line end, then u: live projects it at once into a point (ours only switched the Use tool on, no point).
#[gpui::test]
fn u_on_another_sketchs_vertex_projects_it(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "line": [[-10, -20], [10, -20]] }] },
    ] });
    let (window, view) = part_studio_from(cx, "use-other-vertex", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.sketches.is_empty());
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Plane(DatumPlane::Right)];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Select);
    let end = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(-0.010, -0.020, 0.0))).expect("the line end on screen");
    click(cx, window, &view, (end.x, end.y));
    keys(cx, window, &["u"]);
    let points = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).count());
    assert_eq!(points, 1, "the line end projected into a point");
}

/// Live's workflow scenarios (qa UIS-WORLD-TARGET): `{"world": [x, y, z]}` is a model point in mm, on empty space or a
/// manipulator, placed as a vertex's.
#[gpui::test]
fn a_ui_script_world_target_is_a_model_point(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "uis-world");
    draw(cx, window);
    let at = |cx: &mut TestAppContext, t: serde_json::Value| cx.update(|cx| view.read(cx).ui_target_point(&t, cx));
    let world = at(cx, serde_json::json!({ "world": [10, 0, 0] }));
    let vertex = at(cx, serde_json::json!({ "vertex": [10, 0, 0] }));
    assert!(world.is_ok() && world == vertex, "world {world:?}, vertex {vertex:?}");
}

/// Live plane-menu-new-sketch-top (live2's re-take on the plane in the graphics): in the block start's view the runner
/// right-clicks the Top plane where it shows, clear of the part and the other planes, not its feature-list row.
#[gpui::test]
fn a_ui_script_plane_target_is_in_the_graphics_where_it_shows(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "uis-plane", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    // The replay's window (1920 × 1080) and the take's scale (0.275365 mm a pixel, the origin in the middle).
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1920.), px(1080.)));
    draw(cx, window);
    cx.update(|cx| {
        let vp = view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            let size = vp.size();
            let mpp = vp.ui_camera_state()["mmPerPixel"].as_f64().unwrap();
            let mid = vp.project(glam::DVec3::ZERO).unwrap();
            vp.camera.zoom_at(0.275365 / mpp, mid, size);
            vp.request_frame(cx);
        })
    });
    draw(cx, window);
    for plane in ["Top", "Front", "Right"] {
        let (at, vp) = cx.update(|cx| {
            let v = view.read(cx);
            let vp = v.viewport.read(cx);
            (v.ui_target_point(&serde_json::json!({ "plane": plane }), cx), (vp.origin(), vp.size()))
        });
        let at = at.unwrap();
        let local = DVec2::new(f64::from(f32::from(at.x - vp.0.x)), f64::from(f32::from(at.y - vp.0.y)));
        assert!(local.x > 0.0 && local.y > 0.0 && local.x < vp.1.x && local.y < vp.1.y, "{plane}: the target {local:?} in the graphics {:?}", vp.1);
    }
}

/// UIS-STATE-GEOMETRY: the parity state lists each sketch entity's points in sketch mm and a fit spline's end
/// derivatives, so a step that moves a point or a handle compares as a difference, not as the same kinds.
#[gpui::test]
fn the_parity_state_lists_sketch_geometry(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "uip-geometry", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            let id = v.studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Spline", cx, |ps| {
                    let f = ps.features.iter_mut().find(|f| f.id == id).unwrap();
                    let Some(noshape_model::params::ParamValue::Sketch(mut arc)) = f.params.get("sketch").cloned() else { panic!("a sketch") };
                    let d = std::sync::Arc::make_mut(&mut arc);
                    d.sketch.add_fit_spline_with_handles(&[glam::DVec2::new(0.0, 0.05), glam::DVec2::new(0.02, 0.07), glam::DVec2::new(0.04, 0.05)]).unwrap();
                    f.params.set("sketch", noshape_model::params::ParamValue::Sketch(arc));
                })
            });
            id
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let geometry = state["sketch"]["geometry"].as_array().cloned().unwrap_or_default();
    let ends = |g: &serde_json::Value| {
        let mut p: Vec<(i64, i64)> = g["points"].as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap().round() as i64, p[1].as_f64().unwrap().round() as i64)).collect();
        p.sort();
        p
    };
    let mut lines: Vec<Vec<(i64, i64)>> = geometry.iter().filter(|g| g["kind"] == "line").map(ends).collect();
    lines.sort();
    assert_eq!(lines, [vec![(0, 0), (0, 30)], vec![(0, 0), (40, 0)], vec![(0, 30), (40, 30)], vec![(40, 0), (40, 30)]], "{geometry:?}");
    let spline = geometry.iter().find(|g| g["kind"] == "spline").expect("the spline listed");
    assert_eq!(spline["points"], serde_json::json!([[0.0, 50.0], [20.0, 70.0], [40.0, 50.0]]));
    let d = spline["derivatives"].as_array().expect("its end derivatives");
    assert!(d.len() == 2 && d.iter().all(|v| v.as_array().is_some_and(|v| v.len() == 2)), "{spline}");
    // Live's derivatives per unit of the 0–1 parameter (sketch-spline-point-drag: a natural cubic's (60, 60.5),
    // (59.6, -60.6)), not the handles' offsets: (40, 60) and (40, -60) here.
    let near = |v: &serde_json::Value, x: f64, y: f64| (v[0].as_f64().unwrap() - x).abs() < 1e-3 && (v[1].as_f64().unwrap() - y).abs() < 1e-3;
    assert!(near(&d[0], 40.0, 60.0) && near(&d[1], 40.0, -60.0), "{spline}");
    // Its curve to 1 µm too (live records an offset spline's control points, ours its fit points: compared as curves).
    let curve = spline["curve"].as_array().expect("its curve");
    assert!(curve.len() > 20 && near(&curve[0], 0.0, 50.0) && near(&curve[curve.len() - 1], 40.0, 50.0), "{spline}");
    let off = |v: &serde_json::Value| (v[0].as_f64().unwrap() - 20.0).hypot(v[1].as_f64().unwrap() - 70.0);
    assert!(curve.iter().any(|v| off(v) < 0.2), "through its middle fit point: {spline}");
    assert!(!geometry.iter().any(|g| g["kind"] == "construction line"), "its handle arms go with the spline: {geometry:?}");
}

/// User 11-23 (v0.4.67): the Offset tool's value box drew no background (the typed text floated over the sketch
/// with only its blue line) and a Tab typed into it showed as a black missing-glyph box. Live: a white box with its
/// border; letters turn it red; Tab types nothing. Checked on the painted quads: an opaque white fill under the
/// whole box, a 1 px caret.
#[gpui::test]
fn the_offset_value_box_is_an_opaque_white_box_with_a_thin_caret(cx: &mut TestAppContext) {
    use gpui_kit::EntityInputHandler as _;
    let (window, view) = sketch_with(cx, "offset-box", Tool::Line);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Offset);
    click(cx, window, &view, (450., 300.));
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.offset_pending.is_some())), "the offset preview");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_offset_input(w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["a", "s", "d", "f"]);
    assert!(cx.update(|cx| view.read(cx).ui_ref().is_some_and(|u| u.offset_invalid)), "letters: the box red");
    let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("sk-offset-field").expect("the offset box drawn");
    let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
    let (l, t, r, b) = (f32::from(field.left()) * scale, f32::from(field.top()) * scale, f32::from(field.right()) * scale, f32::from(field.bottom()) * scale);
    let inside = |q: &gpui_kit::Quad| q.bounds.origin.x.0 >= l - 0.5 && q.bounds.origin.y.0 >= t - 0.5 && q.bounds.origin.x.0 + q.bounds.size.width.0 <= r + 0.5 && q.bounds.origin.y.0 + q.bounds.size.height.0 <= b + 0.5;
    let fill = quads.iter().filter(|q| inside(q)).filter(|q| q.bounds.size.width.0 >= (r - l) * 0.9 && q.bounds.size.height.0 >= (b - t) * 0.9).filter_map(|q| q.background.as_solid()).find(|c| c.a >= 0.999);
    assert!(fill.is_some_and(|c| c.l >= 0.9), "an opaque light fill under the whole box: {fill:?}");
    let tall = |q: &&gpui_kit::Quad| q.bounds.size.height.0 >= 8.0 * scale && q.bounds.size.width.0 < (r - l) * 0.5;
    let marks: Vec<f32> = quads.iter().filter(|q| inside(q)).filter(tall).filter(|q| q.background.as_solid().is_some_and(|c| c.a > 0.5)).map(|q| q.bounds.size.width.0 / scale).collect();
    let all: Vec<String> = quads.iter().filter(|q| inside(q)).map(|q| format!("{:.1}x{:.1}@{:.1},{:.1} {:?}", q.bounds.size.width.0, q.bounds.size.height.0, q.bounds.origin.x.0, q.bounds.origin.y.0, q.background.as_solid())).collect();
    assert!(!marks.is_empty() && marks.iter().all(|w| *w <= 1.01), "only a thin caret inside the box, no block: widths {marks:?}; box {l},{t}-{r},{b} x{scale}: {all:?}");
    let mut tab = Keystroke::parse("tab").unwrap();
    tab.key_char = Some("\t".into());
    cx.update_window(window, |_, w, cx| w.dispatch_keystroke(tab, cx)).unwrap();
    draw(cx, window);
    // (macOS inserts a key's text itself when no binding takes it.)
    let st = cx.update(|cx| view.read(cx).ui_ref().and_then(|u| u.offset_input.as_ref().map(|(st, _)| st.clone()))).expect("the offset box open");
    cx.update_window(window, |_, w, cx| st.update(cx, |s, cx| s.replace_text_in_range(None, "\t", w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| st.read(cx).value().to_string()), "asdf", "Tab types nothing");
}

/// qa UIS-DIM-LABEL-TARGET: `{"dimension": …}` is a sketch dimension's label, by its shown text or its value, so a
/// session can double-click it to edit.
#[gpui::test]
fn a_ui_script_dimension_target_is_its_label(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "uis-dim", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["5", "0", "enter", "escape", "escape"]);
    draw(cx, window);
    let at = |cx: &mut TestAppContext, t: serde_json::Value| cx.update(|cx| view.read(cx).ui_target_point(&t, cx));
    let by_text = at(cx, serde_json::json!({ "dimension": "50 mm" }));
    let by_value = at(cx, serde_json::json!({ "dimension": "50" }));
    assert!(by_text.is_ok() && by_text == by_value, "text {by_text:?}, value {by_value:?}");
    let label = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let cid = data.sketch.constraints().find(|c| c.value().is_some()).unwrap().id;
        let (_, pos, ..) = v.sketch.as_ref().unwrap().dimension_labels(&data, &v.doc.read(cx).session.doc.settings.units).into_iter().find(|l| l.0 == cid).unwrap();
        let vp = v.viewport.read(cx);
        let s = vp.project(v.sketch.as_ref().unwrap().frame.to_world(pos)).unwrap();
        vp.origin() + gpui::point(gpui::px(s.x as f32), gpui::px(s.y as f32))
    });
    assert_eq!(by_text.unwrap(), label);
    assert!(at(cx, serde_json::json!({ "dimension": "51" })).is_err(), "no 51 shown");
}

/// Live click-empty-plane-1123 (qa FEEL-CLICK-EMPTY-SELECTS-PLANE): in a sketch, a click on empty space inside the
/// sketch's own plane selects nothing: the selected point is cleared and the plane is not selected.
#[gpui::test]
fn a_click_on_empty_sketch_space_selects_nothing(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "click-empty-plane", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["escape", "escape"]);
    let end = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let l = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        d.sketch.endpoints(l).unwrap().1
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.activate_tool(Tool::Select, w, cx);
            if let Some(ed) = &mut v.sketch {
                ed.selection = vec![end];
            }
            // The own plane under the pointer, as a GPU hover pick would give it.
            v.hover = Some(Reference::Plane(DatumPlane::Top));
        })
    })
    .unwrap();
    click(cx, window, &view, (300., 250.));
    let after = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.selection.clone(), ed.model_selection.clone())
    });
    assert_eq!(after, (vec![], vec![]), "(sketch selection, model selection) after the click");
}

/// Live shortcuts-1123: F1 in a sketch opens help on the tool that is on, or the last one used (Concentric right after
/// Shift+O), and on the sketch tools before any.
#[gpui::test]
fn f1_in_a_sketch_opens_help_on_the_current_or_last_tool(cx: &mut TestAppContext) {
    static OPENED: parking_lot::Mutex<Vec<String>> = parking_lot::Mutex::new(Vec::new());
    noshape_app_core::help::set_opener(|section, _| OPENED.lock().push(section.to_string()));
    let (window, _view) = sketch_with(cx, "f1-help", Tool::Select);
    keys(cx, window, &["f1", "l", "f1", "escape", "f1", "shift-o", "escape", "f1"]);
    assert_eq!(*OPENED.lock(), ["Sketch tools", "Line", "Line", "Concentric"]);
}

/// Live sketch-hover-text-states s12: a sketch text reads in the state as one entity ("other") with one geometry entry,
/// "other" with no points (its box's lines and points not listed).
#[gpui::test]
fn a_sketch_text_reads_as_one_other_geometry(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "text-geometry", Tool::Select);
    cx.update(|cx| view.update(cx, |v, cx| {
        let dialog = v.edit.as_ref().unwrap().dialog.clone();
        dialog.update(cx, |d, _| d.sketch_data_mut().unwrap().add_text("Noshape", "Roboto", false, false, DVec2::ZERO, 0.005).unwrap());
    }));
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let geometry = state["sketch"]["geometry"].as_array().cloned().unwrap_or_default();
    assert_eq!(geometry, [serde_json::json!({ "kind": "other", "points": [] })], "{geometry:?}");
    assert_eq!(state["sketch"]["entities"], serde_json::json!(["other"]));
}

/// Live dom/dialog-sketch-text (sketch/132): the Text dialog 404 × 249 px: the 218 × 26 font select, B / I / the flips
/// 6 px apart from 254 px, the 47 px grey preview, the 93 px edit box, "12/250 characters" in a 23 px row 2 px under
/// it (offsets from the dialog's corner).
#[gpui::test]
fn the_text_dialog_is_laid_out_as_live(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "text-layout", Tool::Text);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 340.));
    let bounds = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel).unwrap_or_else(|| panic!("{sel}"));
    let dialog = bounds(cx, "sk-text-dialog");
    let rect = |b: Bounds<gpui_kit::Pixels>| {
        let r = |v: gpui_kit::Pixels| f32::from(v).round() as i32;
        (r(b.origin.x - dialog.origin.x), r(b.origin.y - dialog.origin.y), r(b.size.width), r(b.size.height))
    };
    assert_eq!((f32::from(dialog.size.width), f32::from(dialog.size.height)), (404., 249.), "the dialog");
    for (sel, live) in [
        ("sk-text-font", (4, 40, 218, 26)),
        ("sk-text-bold", (254, 38, 33, 30)),
        ("sk-text-italic", (293, 38, 30, 30)),
        ("sk-text-fliph", (329, 38, 30, 30)),
        ("sk-text-flipv", (365, 38, 30, 30)),
        ("sk-text-preview", (3, 74, 398, 47)),
        ("sk-text-edit", (3, 128, 398, 93)),
        ("sk-text-count", (3, 223, 398, 23)),
    ] {
        assert_eq!(rect(bounds(cx, sel)), live, "{sel}");
    }
    let count = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.text_string.chars().count()));
    assert_eq!(count, Some(12), "\"Default text\": 12/250 characters");
}

/// Live text23-font-orbitron: Italic on, then Orbitron (no italic face) drops it; Open Sans after it keeps it off (s33).
#[gpui::test]
fn a_font_without_italic_drops_it_for_good(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "text-orbitron", Tool::Text);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 340.));
    let italic = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.text_italic));
    view.update(cx, |v, cx| v.set_text_style(super::TextStyle::Italic, cx));
    assert_eq!(italic(cx), Some(true));
    view.update(cx, |v, cx| v.set_text_style(super::TextStyle::Font("Orbitron"), cx));
    assert_eq!(italic(cx), Some(false), "Orbitron has no italic");
    view.update(cx, |v, cx| v.set_text_style(super::TextStyle::Font("Open Sans"), cx));
    assert_eq!(italic(cx), Some(false), "not back with Open Sans");
}

/// Live sketch-tools-1123 text.md: with a new text's dialog open a canvas click starts and commits nothing (the
/// dialog stays, its field focused again); Enter types a new line; one Esc closes the dialog, the tool off, nothing
/// kept.
#[gpui::test]
fn the_text_dialog_closes_with_one_esc_and_survives_a_canvas_click(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "text-keys", Tool::Text);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 340.));
    let state = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.text_dialog_open(), ed.tool)));
    assert_eq!(state(cx), Some((true, Tool::Text)), "the dialog open");
    click(cx, window, &view, (300., 200.));
    assert_eq!(state(cx), Some((true, Tool::Text)), "a canvas click keeps it");
    let focused = cx.update_window(window, |_, w, cx| view.read(cx).ui_ref().and_then(|u| u.text_area.as_ref().map(|t| t.0.clone())).is_some_and(|st| st.read(cx).focus_handle(cx).is_focused(w))).unwrap();
    assert!(focused, "the field focused again");
    keys(cx, window, &["a", "b", "enter", "c"]);
    assert_eq!(state(cx), Some((true, Tool::Text)), "Enter doesn't commit");
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.text_string.clone())).as_deref(), Some("ab\nc"), "Enter types a new line");
    keys(cx, window, &["escape"]);
    assert_eq!(state(cx), Some((false, Tool::Select)), "one Esc: closed, the tool off");
    assert!(cx.update(|cx| view.read(cx).sketch_data(cx).is_some_and(|d| d.texts.is_empty())), "nothing kept");
}

/// Live text23-char-limit: typing stops at 250 characters.
#[gpui::test]
fn the_text_dialog_stops_typing_at_250_characters(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "text-limit", Tool::Text);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 340.));
    keys(cx, window, &["a"; 252]);
    let text = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.text_string.clone())).unwrap_or_default();
    assert_eq!(text.chars().count(), 250);
    let field = cx.update(|cx| view.read(cx).ui_ref().and_then(|u| u.text_area.as_ref().map(|t| t.0.read(cx).value().chars().count())));
    assert_eq!(field, Some(250), "the field holds 250 too");
    // Typing on at the end keeps the caret there: 245 + 5 of the next 8 (live s19: 245 A, 15 B → …ABBBBB).
    keys(cx, window, &["backspace"; 5]);
    keys(cx, window, &["b"; 8]);
    let text = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.text_string.clone())).unwrap_or_default();
    assert_eq!(text, format!("{}{}", "a".repeat(245), "b".repeat(5)));
    let caret = cx.update(|cx| view.read(cx).ui_ref().and_then(|u| u.text_area.as_ref().map(|t| t.0.read(cx).selected_range())));
    assert_eq!(caret, Some(250..250), "the caret stays at the end");
    assert_eq!(super::cap_insert("ab", "aXYZb", 4), Some(("aXYb".to_string(), 3)), "a paste in the middle keeps what fits");
}

/// Live text23-empty s19: ✓ on an emptied text keeps the dialog open, its text box no longer focused.
#[gpui::test]
fn an_empty_text_on_ok_keeps_the_dialog_with_its_box_unfocused(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "text-empty-ok", Tool::Text);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 340.));
    keys(cx, window, &["secondary-a", "backspace"]);
    let focused = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_ref().and_then(|u| u.text_area.as_ref().map(|t| t.0.read(cx).focus_handle(cx).is_focused(w)))).unwrap();
    assert_eq!(focused(cx), Some(true), "the emptied box has the keys");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_sketch_text(w, cx))).unwrap();
    cx.run_until_parked();
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|e| e.text_dialog_open())), "the dialog stays");
    assert_eq!(focused(cx), Some(false), "its box loses focus");
}

/// Live sk28-fillet-four-corners s21 (DOM: the box's container is 229 x 57, 10 px past the box left, right and below):
/// a click there only leaves the box (nothing selected).
#[gpui::test]
fn a_click_on_the_dimension_boxs_margin_only_leaves_the_box(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-box-margin", Tool::Line);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (400., 300.));
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Fillet);
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["enter"]);
    draw(cx, window);
    let focused = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).dim_input.as_ref().map(|d| d.1.read(cx).focus_handle(cx).is_focused(w))).unwrap();
    assert_eq!(focused(cx), Some(true), "the radius box has the keys");
    let bounds = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel).unwrap_or_else(|| panic!("{sel}"));
    let (m, b) = (bounds(cx, "dim-box-margin"), bounds(cx, "dim-box"));
    let edges = |r: Bounds<gpui_kit::Pixels>| [r.left(), r.top(), r.right(), r.bottom()].map(f32::from);
    let (m, b) = (edges(m), edges(b));
    assert_eq!([m[0] - b[0], m[1] - b[1], m[2] - b[2], m[3] - b[3]], [-10., 0., 10., 10.], "the margin past the box: {m:?} around {b:?}");
    // A click past the box's lower right, in the margin.
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(Point::new(px(m[2] - 4.), px(m[3] - 4.)), Modifiers::default());
    draw(cx, window);
    assert_eq!(focused(cx), Some(false), "the box leaves the keys, still open");
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().map_or(0, |s| s.selection.len())), 0, "nothing selected");
}

/// Live sketch-tools-1123 chamfer.md (qa SKT-CHAMFER-BOX-B): Enter on the first distance's box opens the second,
/// focused, so the next keys type its value (4, then 6).
#[gpui::test]
fn a_chamfers_second_box_takes_the_keys_after_the_first(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "chamfer-box-b", Tool::Line);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (500., 400.));
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Chamfer);
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["enter", "4", "enter"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_some()), "the second distance's box open");
    keys(cx, window, &["6", "enter"]);
    let mut values: Vec<i64> = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.constraints().filter(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Length { curve, .. } if d.sketch.entity(curve).is_some_and(|e| e.construction))).filter_map(|c| c.kind.value()).map(|x| (x * 1e6).round() as i64).collect()
    });
    values.sort();
    assert_eq!(values, vec![4000, 6000], "the chamfer's distances (µm)");
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "the second Enter closes the box");
}

/// Live sk28-fillet-crossing-lines s18-24: an arm of a line, then an arm of the line crossing it at their middles: both
/// picked; Enter fillets that quadrant.
#[gpui::test]
fn the_arms_of_two_crossing_lines_fillet_in_the_app(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "fillet-crossing", Tool::Line);
    click(cx, window, &view, (300., 300.));
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Line);
    click(cx, window, &view, (400., 375.));
    click(cx, window, &view, (400., 225.));
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Fillet);
    let picked = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| (s.selection.len(), s.message.clone())));
    click(cx, window, &view, (475., 300.));
    assert_eq!(picked(cx), Some((1, None)), "the first arm");
    click(cx, window, &view, (400., 350.));
    assert_eq!(picked(cx), Some((2, None)), "both arms");
    keys(cx, window, &["enter"]);
    let arcs = cx.update(|cx| view.read(cx).sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Arc).count()));
    assert_eq!(arcs, 1, "Enter fillets them");
}

/// Live sk28-fillet-four-corners s15-30: a corner filleted, a click on the next corner only closes its box, Enter;
/// a third corner clicked is picked, filleted Equal; with its box open, a fourth corner clicked is picked.
#[gpui::test]
fn a_corner_after_a_fillets_box_closed_is_picked(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "fillet-four", Tool::Line);
    for at in [(300., 300.), (500., 300.), (500., 450.), (300., 450.), (300., 300.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Fillet);
    let picked = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map_or(0, |s| s.selection.len()));
    click(cx, window, &view, (300., 450.));
    assert_eq!(picked(cx), 1, "the first corner");
    keys(cx, window, &["4", "enter"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_some()), "the fillet's box");
    click(cx, window, &view, (500., 450.));
    assert_eq!(picked(cx), 0, "a click with the box open picks nothing");
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "the click closes the box");
    keys(cx, window, &["enter"]);
    click(cx, window, &view, (500., 300.));
    assert_eq!(picked(cx), 1, "the third corner");
    keys(cx, window, &["enter"]);
    assert!(cx.update(|cx| view.read(cx).dim_input.is_some()), "the Equal fillet reopens the box");
    click(cx, window, &view, (300., 300.));
    assert_eq!(picked(cx), 1, "with that box open, the fourth corner is picked (s30)");
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "and the box closes");
}

/// A square of lines with its top right corner filleted (Enter, Enter, Esc, Esc), Select on: the arc's middle (px).
fn filleted_square(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, DVec2) {
    let (window, view) = sketch_with(cx, name, Tool::Line);
    for at in [(300., 300.), (500., 300.), (500., 450.), (300., 450.), (300., 300.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Fillet);
    // R12, about 40 px here, as live's R5 at its zoom: the arc's middle clear of the R label on its upper end.
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().fillet_radius = 0.012));
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["enter", "enter", "escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Select);
    let r_px = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let arc = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Arc).expect("the fillet");
        let noshape_sketch::Geometry::Arc { center, start, .. } = arc.geometry else { unreachable!() };
        d.sketch.point(center).unwrap().distance(d.sketch.point(start).unwrap()) / v.sketch.as_ref().unwrap().world_per_px
    });
    let k = 1.0 - std::f64::consts::FRAC_1_SQRT_2;
    (window, view, DVec2::new(500.0 - r_px * k, 300.0 + r_px * k))
}

/// Live sf468-label-dblclick s43: a double click on a finished fillet's arc with no tool selects it, then the second
/// click takes it out (nothing selected, no box).
#[gpui::test]
fn a_double_click_on_a_fillet_arc_leaves_nothing_selected(cx: &mut TestAppContext) {
    let (window, view, at) = filleted_square(cx, "fillet-dbl");
    let selected = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map_or(0, |s| s.selection.len()));
    click(cx, window, &view, (at.x, at.y));
    assert_eq!(selected(cx), 1, "a click on the arc selects it");
    click(cx, window, &view, (at.x, at.y));
    assert_eq!(selected(cx), 0, "a second click takes it out");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            for n in 1..=2 {
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: n }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
            }
        });
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(selected(cx), 0, "a double click selects and takes it out");
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "no box");
}

/// The same with real window events, the pointer just come to the arc, the presses with no frame between (a quick
/// double click; sf468-fillet-status s42 on the tangent point too).
#[gpui::test]
fn a_double_click_on_a_fillet_arc_leaves_nothing_selected_with_real_events(cx: &mut TestAppContext) {
    let Some(_gpu) = feel::gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, at) = filleted_square(cx, "fillet-dbl-real");
    // (The takes turn Show constraints on first: the tangents' glyphs sit by both places.)
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(true)));
    let r_px = (500.0 - at.x) / (1.0 - std::f64::consts::FRAC_1_SQRT_2);
    let pointer = feel::Pointer::new(cx, window, &view);
    // The arc's middle (sf468-label-dblclick s43), then the top line's end on it (sf468-fillet-status s42).
    for (what, at) in [("the arc", at), ("the tangent point", DVec2::new(500.0 - r_px, 300.0))] {
        pointer.move_to(cx, &view, at);
        let position = pointer.window_point(cx, at);
        let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
        // Each press in its own update, as the OS delivers them.
        for click_count in 1..=2 {
            cx.update_window(window, |_, w, cx| {
                w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count, first_mouse: false }), cx);
                w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count }), cx);
            })
            .unwrap();
        }
        pointer.settle(cx, &view);
        // (The tangent point's shared glyph lies over it: its click picks the glyph, which live's selection doesn't list.)
        let got = cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.selection.clone()));
        assert_eq!(got, Some(Vec::new()), "{what}: no entity selected");
        assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "{what}: no box");
    }
}

/// Live sc183-chamfer-delete: with the tool ended and Show constraints off, a click at a chamfer's middle selects it.
#[gpui::test]
fn a_click_at_a_chamfers_middle_selects_it_in_the_app(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "chamfer-mid-click", Tool::CornerRect);
    click(cx, window, &view, (300., 400.));
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Chamfer);
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["enter", "2", "0", "enter", "2", "0", "enter", "escape", "escape", "escape"]);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(false)));
    draw(cx, window);
    let (mid, chamfer, tool) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let lines: Vec<_> = d.sketch.entities().filter(|e| !e.construction).filter_map(|e| match d.sketch.curve(e.id) { Some(noshape_sketch::Curve2::Line { a, b }) => Some((e.id, a, b)), _ => None }).collect();
        let shared = |q: DVec2, own: noshape_sketch::EntityId| lines.iter().any(|l| l.0 != own && ((l.1 - q).length() < 1e-9 || (l.2 - q).length() < 1e-9));
        let chamfer = lines.iter().find(|l| shared(l.1, l.0) && shared(l.2, l.0)).copied().expect("the chamfer line");
        let ed = v.sketch.as_ref().unwrap();
        let mid = v.viewport.read(cx).project(ed.frame.to_world((chamfer.1 + chamfer.2) * 0.5)).expect("on screen");
        (mid, chamfer.0, ed.tool)
    });
    assert_eq!(tool, Tool::Select, "the tool ended");
    // Hovered first (sc183p: 400 ms on its middle before the click), its glyphs showing.
    for _ in 0..3 {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                let feature = v.sketch.as_ref().unwrap().feature;
                let id = v.built.as_ref().and_then(|b| b.picks.ids_for(&Reference::SketchEntity { sketch: feature, entity: chamfer.0 }).first().copied());
                vp.update(cx, |vp, _| vp.place_pointer(mid));
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: mid, modifiers: Modifiers::default() }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::Hover(id), w, cx);
            });
        })
        .unwrap();
        frames_for(cx, window, 200);
    }
    let lit = cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| (s.hover, s.hover_constraint)));
    assert_eq!(lit, Some((Some(chamfer), None)), "the chamfer lights, not a glyph, at {mid:?}");
    click(cx, window, &view, (mid.x, mid.y));
    let sel = cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.selection.clone()));
    assert_eq!(sel, Some(vec![chamfer]), "the click at {mid:?} selects the chamfer");
}

/// Live sk28-chamfer-corner-typed-drag s23-24: Escape on a new chamfer's first distance box goes on to the second's,
/// focused; the next Escape leaves it. The chamfer stays.
#[gpui::test]
fn escape_on_a_chamfers_first_box_goes_on_to_the_second(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "chamfer-box-esc", Tool::Line);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (500., 400.));
    keys(cx, window, &["escape", "escape"]);
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Chamfer);
    click(cx, window, &view, (500., 300.));
    keys(cx, window, &["enter"]);
    let open = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).dim_input.as_ref().map(|d| (d.0, d.1.read(cx).focus_handle(cx).is_focused(w)))).unwrap();
    let first = open(cx).expect("the first distance's box");
    assert!(first.1, "the first box has the keys");
    keys(cx, window, &["escape"]);
    let second = open(cx).expect("the second distance's box");
    assert!(second.0 != first.0 && second.1, "the second box, focused: {first:?} then {second:?}");
    keys(cx, window, &["escape"]);
    assert_ne!(open(cx).map(|d| d.1), Some(true), "the second Escape leaves the box");
    let lines = cx.update(|cx| view.read(cx).sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line && !e.construction).count()));
    assert_eq!(lines, 3, "the chamfer's line stays");
}

/// Live errors-1123 loft empty: a new Loft with no profiles hovers its title to "Loft 1 did not regenerate properly:
/// Select profiles in order from start to finish." (the same while creating as when edited).
#[gpui::test]
fn an_empty_lofts_title_tooltip_names_its_error(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "empty-loft-tip");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("loft", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Loft dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_regen(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && dialog.read(cx).status.is_some());
    let title = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dialog-title").expect("the title");
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(title.origin.x + px(20.), title.center().y), None, Modifiers::default());
    for _ in 0..50 {
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Loft 1 did not regenerate properly: Select profiles in order from start to finish."));
}

/// Live errors-1123 loft empty, edited: a failing Loft with no profiles reopened hovers its title to its error too.
#[gpui::test]
fn an_edited_empty_lofts_title_tooltip_names_its_error(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [{ "type": "loft", "name": "Loft 1", "params": {} }] });
    let (window, view) = part_studio_from(cx, "edited-empty-loft-tip", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| view.read(cx).studio(cx).expect("the studio").features.iter().find(|f| f.name == "Loft 1").map(|f| f.id)).expect("Loft 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Loft dialog").dialog.clone());
    for _ in 0..50 {
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
    }
    assert!(cx.update(|cx| dialog.read(cx).title_status()).is_some(), "the title red");
    let title = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dialog-title").expect("the title");
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(title.origin.x + px(20.), title.center().y), None, Modifiers::default());
    for _ in 0..50 {
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Loft 1 did not regenerate properly: Select profiles in order from start to finish."));
}

/// Live 1571 (qa sketch Use with a preselection): an edge of the model selected in the sketch, then u: it is projected
/// at once (a line), the selection clears and the Use tool doesn't stay on.
#[gpui::test]
fn use_with_a_preselected_edge_projects_it_at_once(cx: &mut TestAppContext) {
    let (window, view, edge, _, _, _) = sketch_on_top_face(cx, "use-presel", Tool::Select);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection = vec![edge.clone()]));
    keys(cx, window, &["u"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (lines, selected, tool) = cx.update(|cx| {
        let v = view.read(cx);
        let n = v.sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count());
        let ed = v.sketch.as_ref().unwrap();
        (n, ed.model_selection.len(), ed.tool)
    });
    assert_eq!((lines, selected, tool), (1, 0, Tool::Select), "(lines, model selection, tool) after u");
}

/// Live used22-break-suppress: Sketch 3 uses an edge of Extrude 2; suppressing Extrude 2 turns Sketch 3's row red (live's
/// error class) with the tooltip "Sketch 3 did not regenerate properly: Some external references are missing.";
/// Unsuppress brings it back to ok.
#[gpui::test]
fn a_sketch_whose_used_edge_is_suppressed_reads_as_an_error_row(cx: &mut TestAppContext) {
    let block = |n: u32, x: f64, depth: &str| [
        serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0], [x + 20.0, 20]] }] }),
        serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": depth, "operationType": "NEW" } }),
    ];
    let features = [block(1, 0.0, "10 mm"), block(2, 40.0, "5 mm")].concat();
    let start = serde_json::json!({ "units": "mm", "features": features });
    let (window, view) = part_studio_from(cx, "used-broken", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (window, view) = sketch_in(cx, window, view, Tool::Select);
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let body = v.display.bodies.iter().find(|b| b.mesh.positions.iter().any(|p| p[0] > 0.05)).expect("Extrude 2's part");
        let top = body.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        body.edge_refs.iter().zip(&body.mesh.edges).find(|(_, pl)| pl.iter().all(|p| (p[2] - top).abs() < 1e-7)).expect("a top edge").0.clone()
    });
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection = vec![edge]));
    keys(cx, window, &["u"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let row = |cx: &mut TestAppContext| {
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        st["features"]["rows"].as_array().and_then(|r| r.iter().find(|r| r["name"] == "Sketch 3")).and_then(|r| r["state"].as_str()).map(str::to_string)
    };
    assert_eq!(row(cx).as_deref(), Some("ok"), "Sketch 3 before");
    let extrude = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").unwrap().id);
    for (suppressed, state, tip) in [(true, "error", Some("Sketch 3 did not regenerate properly: Some external references are missing.")), (false, "ok", None)] {
        cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![extrude], suppressed, cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        let got_tip = feedback::row_tooltip(cx, window, "Sketch 3");
        let got_tip = got_tip.filter(|t| t != "Sketch 3");
        assert_eq!((row(cx).as_deref(), got_tip.as_deref()), (Some(state), tip), "(Sketch 3's row, its tooltip), Extrude 2 suppressed {suppressed}");
    }
}

/// Live used22-delete-failed: Sketch 3 uses Extrude 2's top face; with Extrude 2 suppressed one of its failed lines is
/// deleted; after Unsuppress Sketch 3 stays in error with "A constraint has missing references.".
#[gpui::test]
fn a_used_line_deleted_while_failed_leaves_the_sketch_in_error(cx: &mut TestAppContext) {
    let block = |n: u32, x: f64, depth: &str| [
        serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0], [x + 20.0, 20]] }] }),
        serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": depth, "operationType": "NEW" } }),
    ];
    let features = [block(1, 0.0, "10 mm"), block(2, 40.0, "5 mm")].concat();
    let start = serde_json::json!({ "units": "mm", "features": features });
    let (window, view) = part_studio_from(cx, "used-delete-failed", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (window, view) = sketch_in(cx, window, view, Tool::Select);
    let face = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.mesh.positions.iter().any(|p| p[0] > 0.05)).expect("Extrude 2's part");
        let top = b.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        let flat_top = |i: usize| b.mesh.face_ranges.get(i).is_some_and(|&(first, count)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - top).abs() < 1e-7));
        b.face_refs.iter().enumerate().find(|(i, _)| flat_top(*i)).expect("the top face").1.clone()
    });
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection = vec![face]));
    keys(cx, window, &["u"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let sketch = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let extrude = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").unwrap().id);
    let suppress = |cx: &mut TestAppContext, on: bool| {
        cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![extrude], on, cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    };
    let row = |cx: &mut TestAppContext| {
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        let state = st["features"]["rows"].as_array().and_then(|r| r.iter().find(|r| r["name"] == "Sketch 3")).and_then(|r| r["state"].as_str()).map(str::to_string);
        (state, feedback::row_tooltip(cx, window, "Sketch 3"))
    };
    suppress(cx, true);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let lines = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().filter(|e| e.external && e.kind() == noshape_sketch::EntityKind::Line).count());
    assert_eq!(lines, 4, "the face's 4 used lines");
    cx.update(|cx| view.update(cx, |v, cx| {
        let line = v.sketch_data(cx).unwrap().sketch.entities().find(|e| e.external && e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        v.sketch.as_mut().unwrap().selection = vec![line];
    }));
    keys(cx, window, &["delete"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    draw(cx, window);
    let missing = "Sketch 3 did not regenerate properly: Some external references are missing.";
    assert_eq!(row(cx), (Some("error".into()), Some(missing.into())), "(row, tooltip) still suppressed");
    suppress(cx, false);
    let constraint = "Sketch 3 did not regenerate properly: A constraint has missing references.";
    assert_eq!(row(cx), (Some("error".into()), Some(constraint.into())), "(row, tooltip) after Unsuppress");
}

/// Live used22-box-failed s54: Sketch 3's 4 used lines failed (Extrude 2 suppressed), selected in it and kept with ✓,
/// measure as their last geometry ("Length", 4 x 20 mm).
#[gpui::test]
fn failed_used_lines_kept_selected_after_closing_measure_and_unsuppress(cx: &mut TestAppContext) {
    let block = |n: u32, x: f64, depth: &str| [
        serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0], [x + 20.0, 20]] }] }),
        serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": depth, "operationType": "NEW" } }),
    ];
    let features = [block(1, 0.0, "10 mm"), block(2, 40.0, "5 mm")].concat();
    let start = serde_json::json!({ "units": "mm", "features": features });
    let (window, view) = part_studio_from(cx, "used-box-failed-measure", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (window, view) = sketch_in(cx, window, view, Tool::Select);
    let face = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.mesh.positions.iter().any(|p| p[0] > 0.05)).expect("Extrude 2's part");
        let top = b.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        let flat_top = |i: usize| b.mesh.face_ranges.get(i).is_some_and(|&(first, count)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - top).abs() < 1e-7));
        b.face_refs.iter().enumerate().find(|(i, _)| flat_top(*i)).expect("the top face").1.clone()
    });
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection = vec![face]));
    keys(cx, window, &["u"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let sketch = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let extrude = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").unwrap().id);
    cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![extrude], true, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    cx.update(|cx| view.update(cx, |v, cx| {
        let lines: Vec<_> = v.sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).collect();
        assert_eq!(lines.len(), 4, "the face's 4 lines");
        v.sketch.as_mut().unwrap().selection = lines;
    }));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let readout = |cx: &mut TestAppContext| {
        draw(cx, window);
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        (st["selection"]["count"].clone(), st["measure"]["readout"].clone())
    };
    let _ = readout(cx);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (count, r) = readout(cx);
    assert_eq!(count, 4, "{r}");
    assert_eq!(r[0]["name"].as_str(), Some("Length"), "{r}");
    assert!(r[0]["value"].as_str().and_then(|v| v.parse::<f64>().ok()).is_some_and(|v| (v - 80.0).abs() < 1e-3), "4 x 20 mm: {r}");
    // Extrude 2 unsuppressed: the lines stay selected (live s59).
    cx.update(|cx| view.update(cx, |v, cx| v.set_suppressed(vec![extrude], false, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (count, r) = readout(cx);
    assert_eq!(count, 4, "{r}");
}

/// Live used22-use-twice: an edge used twice makes a second line on the first, its ends COINCIDENT with the first's,
/// and the sketch stays fine (its title not red).
#[gpui::test]
fn an_edge_used_twice_lies_on_its_first_copy_and_the_sketch_stays_fine(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "used-twice", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (window, view) = sketch_in(cx, window, view, Tool::Select);
    let edge = cx.update(|cx| {
        let body = &view.read(cx).display.bodies[0];
        body.edge_refs.iter().zip(&body.mesh.edges).find(|(_, pl)| pl.iter().all(|p| p[1].abs() < 1e-7 && (p[2] - 0.01).abs() < 1e-7)).expect("the top front edge").0.clone()
    });
    // The second time the pick is the sketch's own used line, lying on the edge.
    for again in [false, true] {
        let pick = cx.update(|cx| {
            let v = view.read(cx);
            let used = v.sketch_data(cx).and_then(|d| d.sketch.entities().find(|e| e.external && e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id.0));
            match used.filter(|_| again) {
                Some(entity) => Reference::SketchEntity { sketch: v.sketch.as_ref().unwrap().feature, entity },
                None => edge.clone(),
            }
        });
        cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection = vec![pick]));
        keys(cx, window, &["u"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let constraints: Vec<&str> = st["sketch"]["constraints"].as_array().map(|c| c.iter().filter_map(|c| c.as_str()).collect()).unwrap_or_default();
    let got = (st["dialog"]["titleState"].as_str(), st["message"].as_str(), constraints);
    assert_eq!(got, (Some("ok"), None, vec!["COINCIDENT", "COINCIDENT", "PROJECTED", "PROJECTED", "PROJECTED", "PROJECTED"]), "(title, message, constraints): {}", st["sketch"]);
}

/// Live used22-line-from-used-end: a line from a used edge's end along the block's next top edge ends on that edge,
/// COINCIDENT with it as with the used end (no VERTICAL / HORIZONTAL, no PROJECTED for the edge).
#[gpui::test]
fn a_line_from_a_used_end_along_a_model_edge_ends_on_it(cx: &mut TestAppContext) {
    let (window, view, edge, _, a, b) = sketch_on_top_face(cx, "line-from-used-end", Tool::Select);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection = vec![edge]));
    keys(cx, window, &["u"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let along = (b - a).normalize();
    let inward = {
        let n = along.perp();
        if (block_centre(cx, &view) - b).dot(n) > 0.0 { n } else { -n }
    };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    let side = (block_centre(cx, &view) - b).dot(inward) * 2.0;
    for p in [b, b + inward * side * 0.66] {
        let at = on_screen(cx, &view, p);
        click(cx, window, &view, (at.x, at.y));
    }
    keys(cx, window, &["escape", "escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let constraints: Vec<&str> = st["sketch"]["constraints"].as_array().map(|c| c.iter().filter_map(|c| c.as_str()).collect()).unwrap_or_default();
    assert_eq!(constraints, vec!["COINCIDENT", "COINCIDENT", "PROJECTED", "PROJECTED", "PROJECTED"], "{}", st["sketch"]);
}

/// Live ue470 s93-s102: a chain from a used edge inward, along it, and back onto it 3 px off the level: the first line
/// PERPENDICULAR to the edge, the next two level, both ends COINCIDENT with the used line.
#[gpui::test]
fn a_chain_closing_onto_a_used_edge_off_the_level_is_level_in_the_app(cx: &mut TestAppContext) {
    let (window, view, edge, _, a, b) = sketch_on_top_face(cx, "chain-onto-used-edge", Tool::Select);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection = vec![edge]));
    keys(cx, window, &["u"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let along = (b - a).normalize();
    let len = (b - a).length();
    let inward = {
        let n = along.perp();
        if (block_centre(cx, &view) - b).dot(n) > 0.0 { n } else { -n }
    };
    let side = (block_centre(cx, &view) - b).dot(inward);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    let p0 = a + along * len * 0.3;
    let p1 = p0 + inward * side * 0.5;
    let p2 = p1 + along * len * 0.3;
    for p in [p0, p1, p2] {
        let at = on_screen(cx, &view, p);
        click(cx, window, &view, (at.x, at.y));
    }
    let level = on_screen(cx, &view, p0 + along * len * 0.3);
    let off = (on_screen(cx, &view, p0) - level).normalize() * 3.0;
    click(cx, window, &view, (level.x + off.x, level.y + off.y));
    keys(cx, window, &["escape", "escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let constraints: Vec<&str> = st["sketch"]["constraints"].as_array().map(|c| c.iter().filter_map(|c| c.as_str()).collect()).unwrap_or_default();
    let drawn: Vec<&str> = constraints.into_iter().filter(|c| *c != "PROJECTED").collect();
    assert_eq!(drawn, vec!["COINCIDENT", "COINCIDENT", "COINCIDENT", "COINCIDENT", "HORIZONTAL", "PERPENDICULAR", "VERTICAL"], "{}", st["sketch"]);
}

/// Live ue470 s91-s102 as the take moves: a chain from the model's edge (not used first: the click projects it)
/// inward, along it and back onto it, three moves to each click and 400 ms on it: the first line PERPENDICULAR to the
/// projected edge, the last HORIZONTAL (live batch601: refs).
#[gpui::test]
fn a_chain_from_a_model_edge_back_onto_it_is_level_in_the_app(cx: &mut TestAppContext) {
    for off_px in [0.0, 3.0] {
        let (window, view, _, _, a, b) = sketch_on_top_face(cx, "chain-onto-used-edge-hovered", Tool::Select);
        let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
        let c = clock.clone();
        cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || c.get())));
        let along = (b - a).normalize();
        let len = (b - a).length();
        let inward = {
            let n = along.perp();
            if (block_centre(cx, &view) - b).dot(n) > 0.0 { n } else { -n }
        };
        let side = (block_centre(cx, &view) - b).dot(inward);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
        draw(cx, window);
        let p0 = a + along * len * 0.3;
        let p1 = p0 + inward * side * 0.5;
        let p2 = p1 + along * len * 0.3;
        let level = on_screen(cx, &view, p0 + along * len * 0.3);
        let end = level + (on_screen(cx, &view, p0) - level).normalize() * off_px;
        let mut from = on_screen(cx, &view, p0) + DVec2::new(40.0, 40.0);
        for at in [on_screen(cx, &view, p0), on_screen(cx, &view, p1), on_screen(cx, &view, p2), end] {
            for k in 1..=3 {
                let q = from + (at - from) * (k as f64 / 3.0);
                cx.update_window(window, |_, w, cx| {
                    view.update(cx, |v, cx| {
                        let vp = v.viewport.clone();
                        v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: q, modifiers: Modifiers::default() }, w, cx);
                    });
                })
                .unwrap();
                clock.set(clock.get() + std::time::Duration::from_millis(20));
                cx.executor().advance_clock(std::time::Duration::from_millis(20));
                draw(cx, window);
            }
            for _ in 0..4 {
                clock.set(clock.get() + std::time::Duration::from_millis(100));
                cx.executor().advance_clock(std::time::Duration::from_millis(100));
                draw(cx, window);
            }
            click(cx, window, &view, (at.x, at.y));
            from = at;
        }
        keys(cx, window, &["escape", "escape"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        let constraints: Vec<&str> = st["sketch"]["constraints"].as_array().map(|c| c.iter().filter_map(|c| c.as_str()).collect()).unwrap_or_default();
        let drawn: Vec<&str> = constraints.into_iter().filter(|c| *c != "PROJECTED").collect();
        assert_eq!(drawn, vec!["COINCIDENT", "COINCIDENT", "COINCIDENT", "COINCIDENT", "HORIZONTAL", "PERPENDICULAR", "VERTICAL"], "{off_px} px: {}", st["sketch"]);
        close_windows(cx);
    }
}

/// Live used22-box-window / -crossing / hover-select-held: sketch entities selected when the sketch closes with ✓ stay
/// selected, as the sketch's entities.
#[gpui::test]
fn selected_sketch_entities_stay_selected_after_closing_the_sketch(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "close-keeps-selection", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (600., 400.));
    let (sketch, line) = cx.update(|cx| {
        let v = view.read(cx);
        let line = v.sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        (v.sketch.as_ref().unwrap().feature, line)
    });
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![line]));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![Reference::SketchEntity { sketch, entity: line.0 }]);
}

/// Live qa5 sketch refs (4): a new one-region sketch closed with ✓ leaves nothing selected, so Extrude straight after
/// opens with its regions field empty (and red), its ✓ disabled.
#[gpui::test]
fn extrude_after_closing_a_sketch_starts_empty(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "extrude-after-close", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (600., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).selection.is_empty()), "nothing selected after ✓");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Extrude dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| dialog.read(cx).field_error("entities").is_some() && !dialog.read(cx).can_submit()), "the regions field empty, ✓ disabled");
}

/// Live sketch mode (sketch/68): ✕ on a new sketch drops it and says "Sketch 1 has been canceled." with Restore;
/// Restore reopens it with what was drawn.
#[gpui::test]
fn a_canceled_new_sketch_says_so_and_restore_reopens_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-cancel-restore", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (600., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let (features, message) = cx.update(|cx| {
        let v = view.read(cx);
        (v.studio(cx).map_or(0, |s| s.features.len()), v.message.as_ref().map(|(_, t)| t.clone()))
    });
    assert_eq!(message.as_deref(), Some("Sketch 1 has been canceled."));
    // Live vw395-orient-normal s19: opening Camera and render options keeps the toast.
    draw(cx, window);
    let menu = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("camera-menu").expect("the camera menu button");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(menu.center(), Modifiers::default());
    draw(cx, window);
    // Past the 5 s of other info toasts (live vw395-orient-normal: Restore still offered 25 s on).
    cx.executor().advance_clock(std::time::Duration::from_secs(8));
    draw(cx, window);
    let kept = cx.update(|cx| view.read(cx).message.as_ref().map(|(_, t)| t.clone()));
    assert_eq!(kept.as_deref(), Some("Sketch 1 has been canceled."), "kept with the camera menu open, 8 s on");
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.restore_canceled_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let (lines, after) = cx.update(|cx| {
        let v = view.read(cx);
        (v.sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count()), v.message.clone())
    });
    assert_eq!((lines, after.is_none()), (4, true), "Restore reopens the rectangle, the toast gone ({features} features while canceled)");
}

/// Live sketch/200-233: a tool's shortcut while that tool is on turns it off (L, L, L: Line, none, Line); with a line
/// selected, L clears the selection.
#[gpui::test]
fn a_tools_shortcut_again_turns_it_off_and_clears_the_selection(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "tool-toggle", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (600., 400.));
    let tool = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool);
    keys(cx, window, &["escape"]);
    assert_eq!(tool(cx), Tool::Select);
    let line = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![line]));
    keys(cx, window, &["l"]);
    let selected = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.len());
    assert_eq!((tool(cx), selected), (Tool::Line, 0), "L with a line selected: Line on, nothing selected");
    keys(cx, window, &["l"]);
    assert_eq!(tool(cx), Tool::Select, "L again turns Line off");
    keys(cx, window, &["l"]);
    assert_eq!(tool(cx), Tool::Line, "and on");
    keys(cx, window, &["enter"]);
    assert_eq!(tool(cx), Tool::Line, "Enter with no pending segment does nothing");
    keys(cx, window, &["escape"]);
    assert_eq!(tool(cx), Tool::Select, "Esc exits the tool");
}

/// Live sketch mode (sketch/44, 45): a new sketch on Top from iso leaves the view where it was; N turns it normal to the
/// sketch plane.
#[gpui::test]
fn a_new_sketch_keeps_the_view_and_n_turns_it_normal(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "sketch-keeps-view");
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let c = clock.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || c.get())));
    let settle = |cx: &mut TestAppContext| {
        for _ in 0..20 {
            clock.set(clock.get() + std::time::Duration::from_millis(100));
            cx.executor().advance_clock(std::time::Duration::from_millis(100));
            draw(cx, window);
        }
    };
    view.update(cx, |v, cx| v.view(noshape_render::StandardView::Isometric, cx));
    settle(cx);
    let forward = |cx: &mut TestAppContext| cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        vp.animation().map_or(vp.camera, |(to, _)| to).forward()
    });
    let iso = forward(cx);
    sketch_in(cx, window, view.clone(), Tool::Line);
    settle(cx);
    let sketching = forward(cx);
    assert!(sketching.distance(iso) < 1e-9, "the view stays iso: {iso:?} → {sketching:?}");
    keys(cx, window, &["n"]);
    settle(cx);
    let normal = forward(cx);
    assert!(normal.distance(glam::DVec3::NEG_Z) < 1e-6, "N: normal to Top: {normal:?}");
}

/// Live dim-iso-1125: normal to the sketch a dimension's value is the 16 px screen label; in iso it lies in the sketch
/// plane at the same size (its baseline along the projected sketch x, its height foreshortened: 12 -> 6-7 px), the screen
/// box left only to hover and press; zooming keeps its screen size; after ✓ no dimension is drawn.
#[gpui::test]
fn sketch_dimension_text_lies_in_the_plane_in_iso(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dim-iso", Tool::Line);
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let c = clock.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || c.get())));
    let settle = |cx: &mut TestAppContext| {
        for _ in 0..20 {
            clock.set(clock.get() + std::time::Duration::from_millis(100));
            cx.executor().advance_clock(std::time::Duration::from_millis(100));
            draw(cx, window);
        }
    };
    keys(cx, window, &["n"]);
    settle(cx);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (640., 360.));
    keys(cx, window, &["5", "0", "enter", "escape", "escape"]);
    settle(cx);
    // (in the plane; the screen labels' hit ids; the in-plane fills' screen box (w, h); their largest distance off the plane).
    // (The test text system rasterizes no masks to look at.)
    let state = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let v = view.read(cx);
            let labels: Vec<(bool, bool)> = v.sketch_dimension_overlay(w, cx).iter().map(|l| (v.sketch_dims_in_plane(cx), l.hit.is_some())).collect();
            let fills = v.sketch_dimension_fills(cx);
            let vp = v.viewport.read(cx);
            let frame = v.sketch.as_ref().map(|ed| ed.frame);
            let pts: Vec<glam::DVec3> = fills.iter().flat_map(|f| f.contours.iter().flatten().copied()).collect();
            let off = frame.map_or(0.0, |fr| pts.iter().map(|p| (*p - fr.origin).dot(fr.normal).abs()).fold(0.0, f64::max));
            let screen: Vec<glam::DVec2> = pts.iter().filter_map(|p| vp.project(*p)).collect();
            let lo = screen.iter().fold(glam::DVec2::INFINITY, |m, p| m.min(*p));
            let hi = screen.iter().fold(glam::DVec2::NEG_INFINITY, |m, p| m.max(*p));
            (labels, (!screen.is_empty()).then(|| hi - lo), off)
        })
        .unwrap()
    };
    let (labels, fills, _) = state(cx);
    assert_eq!((labels, fills), (vec![(false, true)], None), "normal to Top: the screen label");
    view.update(cx, |v, cx| v.view(noshape_render::StandardView::Isometric, cx));
    settle(cx);
    let (labels, iso, off) = state(cx);
    assert_eq!(labels, vec![(true, true)], "iso: the screen box only hit tests");
    let iso = iso.expect("iso: the value in the plane");
    assert!(off < 1e-9, "in the sketch plane: {off}");
    // "50" is about 18 x 12 px upright; in the plane its run slants down along the sketch x and the digits flatten (live's
    // "40": 17 x 10 px together, each glyph 6-7 px high).
    assert!(iso.x > 15.0 && iso.x < 24.0 && iso.y > 8.0 && iso.y < 15.0, "iso box {iso:?}");
    let wpp = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().world_per_px);
    let before = wpp(cx);
    for _ in 0..2 {
        let wheel = gpui_kit::ScrollWheelEvent { position: gpui_kit::point(px(700.), px(450.)), delta: gpui_kit::ScrollDelta::Lines(gpui_kit::point(0., -3.)), ..Default::default() };
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(wheel);
        settle(cx);
    }
    assert!((wpp(cx) / before - 1.0).abs() > 0.05, "zoomed: {before} -> {}", wpp(cx));
    let (_, zoomed, _) = state(cx);
    let zoomed = zoomed.unwrap();
    assert!((zoomed - iso).abs().max_element() < 1.5, "constant screen size: {iso:?} -> {zoomed:?}");
    // Offset's distance in the plane too (live offset-iso-1124: the "5").
    let fills = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_dimension_fills(cx).len());
    let before = fills(cx);
    sketch_in_tool(cx, window, view.clone(), Tool::Offset);
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let ends: Vec<DVec2> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).filter_map(|e| d.sketch.point(e.id)).collect();
        let m = ends.iter().fold(DVec2::ZERO, |a, p| a + *p) / ends.len() as f64;
        v.viewport.read(cx).project(v.sketch.as_ref().unwrap().frame.to_world(m)).unwrap()
    });
    click(cx, window, &view, (mid.x, mid.y));
    view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().unwrap();
        ed.offset_distance = 10.0 * ed.world_per_px;
        cx.notify();
    });
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.offset_pending.is_some())), "the offset preview");
    assert!(fills(cx) > before, "the offset's value in the plane: {before} -> {}", fills(cx));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    settle(cx);
    let (labels, fills, _) = state(cx);
    assert_eq!((labels, fills), (vec![], None), "after ✓ no dimension is drawn");
}

/// Live dxf485-insert-fix s9: Insert DXF or DWG's picker (untitled, unlike Insert an image's) is the dialog replays read.
#[gpui::test]
fn insert_dxf_picker_reads_as_the_open_dialog(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dxf-picker", Tool::InsertDxf);
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).insert_picker_open()), "the picker is the open dialog");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().tool = Tool::Select;
        cx.notify();
    }));
    draw(cx, window);
    assert!(!cx.update(|cx| view.read(cx).insert_picker_open()), "gone with the tool");
}

/// Live (dxf-insert-1125): ✓ on a drawing inserts its curves at once, unconstrained, with nothing selected and no
/// message; its POINT and TEXT are dropped with a warning bubble; one Ctrl+Z removes the whole insert.
#[gpui::test]
fn insert_dxf_drops_points_and_texts_and_undoes_in_one_step(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "dxf-insert", Tool::Select);
    let dxf = "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n10\n21\n0\n0\nLINE\n8\n0\n10\n10\n20\n0\n11\n10\n21\n5\n0\nCIRCLE\n8\n0\n10\n5\n20\n5\n40\n2\n0\nPOINT\n8\n0\n10\n1\n20\n2\n0\nTEXT\n8\n0\n10\n0\n20\n0\n40\n2\n1\nHI\n0\nENDSEC\n0\nEOF\n";
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let kinds: Vec<noshape_sketch::EntityKind> = d.sketch.entities().filter(|e| e.kind() != noshape_sketch::EntityKind::Point).map(|e| e.kind()).collect();
        (kinds.len(), d.sketch.constraint_count())
    });
    let constraints = state(cx).1;
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.insert_dxf_bytes(dxf.as_bytes(), w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(state(cx), (3, constraints), "2 lines and a circle, no constraints");
    cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        assert!(ed.selection.is_empty() && ed.message.is_none(), "nothing selected, no message");
        assert_eq!(v.message, Some((noshape_model::display::FeatureStatus::Warning, crate::sketch_mode::DXF_UNRECOGNIZED.to_string())));
    });
    keys(cx, window, &["secondary-z"]);
    assert_eq!(state(cx).0, 0, "one undo removes the whole insert");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.insert_dxf_bytes(b"not a drawing", w, cx))).unwrap();
    assert_eq!(cx.update(|cx| view.read(cx).message.clone()), Some((noshape_model::display::FeatureStatus::Warning, crate::sketch_mode::DXF_UNREADABLE.to_string())));
}

/// An everyday bracket drawn as a person does, each step checked against live's recorded tools (behaviours "spec: skasm
/// sketch tools: exact entities and constraints on commit", "spec: skasm sketch Dimension tool", "skb sketch trim
/// constraints"): a line chain from the Origin, a tangent arc, lines back to the Origin, a hole at the arc's centre,
/// three dimensions typed in their boxes, a mirror about the left edge, and that edge trimmed away.
#[gpui::test]
fn a_bracket_drawn_step_by_step_as_live(cx: &mut TestAppContext) {
    use noshape_sketch::{EntityId, EntityKind};
    use std::collections::BTreeMap;
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    // (Clicks land within a pixel of their points in the iso view: positions are found within 1 mm.)
    let (window, view) = sketch_with(cx, "bracket", Tool::Line);
    let at = |cx: &mut TestAppContext, q: DVec2| { let p = on_screen(cx, &view, q); (p.x, p.y) };
    let kinds = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let mut m: BTreeMap<&'static str, usize> = BTreeMap::new();
        for c in d.sketch.constraints() {
            *m.entry(c.kind.name()).or_default() += 1;
        }
        // Ours shares a joint's point where live stores a COINCIDENT (drawn with its glyph).
        for e in d.sketch.entities().filter(|e| e.kind() == EntityKind::Point) {
            let users = d.sketch.users_of_point(e.id).len() + usize::from(e.external);
            if users > 1 {
                *m.entry("Coincident").or_default() += users - 1;
            }
        }
        m
    });
    let added = |before: &BTreeMap<&'static str, usize>, now: &BTreeMap<&'static str, usize>| -> BTreeMap<&'static str, usize> {
        now.iter().map(|(k, n)| (*k, n.saturating_sub(before.get(k).copied().unwrap_or(0)))).filter(|(_, d)| *d > 0).collect()
    };
    let curve_at = |cx: &mut TestAppContext, q: DVec2| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().filter(|e| e.kind() != EntityKind::Point && !e.external).find(|e| d.sketch.curve(e.id).is_some_and(|c| c.distance(q) < 1e-3)).map(|e| e.id)
    });
    let along = |cx: &mut TestAppContext, id: EntityId, t: f64| cx.update(|cx| {
        let c = view.read(cx).sketch_data(cx).unwrap().sketch.curve(id).unwrap();
        let (a, b) = c.domain();
        c.point(a + (b - a) * t)
    });
    let mid = |cx: &mut TestAppContext, id: EntityId| along(cx, id, 0.4);
    // Where a click takes curve `id`: 40 % along it; on a circle the rim point farthest on screen from its centre (the
    // view is iso, at 2.8 px/mm the centre point is in reach elsewhere).
    let pick_on = |cx: &mut TestAppContext, id: EntityId| {
        let mut p = mid(cx, id);
        let circle = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.kind(id) == Some(EntityKind::Circle));
        if circle {
            let c = along(cx, id, 0.0).lerp(along(cx, id, 0.5), 0.5);
            let far = |cx: &mut TestAppContext, q: DVec2| { let (a, b) = (at(cx, q), at(cx, c)); (a.0 - b.0).hypot(a.1 - b.1) };
            for k in 0..24 {
                let q = along(cx, id, k as f64 / 24.0);
                if far(cx, q) > far(cx, p) {
                    p = q;
                }
            }
        }
        p
    };
    let solved = |cx: &mut TestAppContext| cx.update(|cx| {
        let mut sk = view.read(cx).sketch_data(cx).unwrap().sketch.clone();
        let r = sk.solve();
        (r.is_solved(), sk.regions().len())
    });
    let tool = |cx: &mut TestAppContext, t: Tool| {
        keys(cx, window, &["escape", "escape"]);
        sketch_in_tool(cx, window, view.clone(), t);
    };
    let clicks = |cx: &mut TestAppContext, pts: &[DVec2]| {
        for q in pts {
            let p = at(cx, *q);
            click(cx, window, &view, p);
        }
    };
    let none = BTreeMap::new();
    // 1. Line from the Origin, right, then up: each segment levelled / plumbed, joined, the start on the Origin.
    clicks(cx, &[mm(0., 0.), mm(40., 0.), mm(40., 20.)]);
    let k1 = kinds(cx);
    assert_eq!(added(&none, &k1), BTreeMap::from([("Coincident", 2), ("Horizontal", 1), ("Vertical", 1)]), "line chain");
    // 2. Tangent arc from the chain's end over to (20, 20): COINCIDENT + TANGENT, the end level with its start
    // (live sk35-tangent-arc-drag-* s23: a semicircle's end VERTICAL with its start).
    tool(cx, Tool::TangentArc);
    clicks(cx, &[mm(40., 20.), mm(20., 20.)]);
    let k2 = kinds(cx);
    assert_eq!(added(&k1, &k2), BTreeMap::from([("Coincident", 1), ("Horizontal", 1), ("Tangent", 1)]), "tangent arc");
    let (arc, top) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let arc = d.sketch.entities().find(|e| e.kind() == EntityKind::Arc).map(|e| e.id).expect("the arc");
        let c = d.sketch.curve(arc).unwrap();
        let (a, b) = c.domain();
        (arc, [c.point(a), c.point((a + b) / 2.0), c.point(b)])
    });
    assert!(top.iter().zip([mm(40., 20.), mm(30., 30.), mm(20., 20.)]).all(|(p, q)| p.distance(q) < 1e-3) || top.iter().rev().zip([mm(40., 20.), mm(30., 30.), mm(20., 20.)]).all(|(p, q)| p.distance(q) < 1e-3), "on up from the line, over (30, 30): {top:?}");
    // 3. Lines back to the Origin: one closed region.
    tool(cx, Tool::Line);
    clicks(cx, &[mm(20., 20.), mm(0., 20.), mm(0., 0.)]);
    let k3 = kinds(cx);
    assert_eq!(added(&k2, &k3), BTreeMap::from([("Coincident", 3), ("Horizontal", 1), ("Vertical", 1)]), "lines back to the Origin");
    assert_eq!(solved(cx), (true, 1), "closed profile");
    // 4. A hole on the arc's centre.
    tool(cx, Tool::Circle);
    clicks(cx, &[mm(30., 20.), mm(34., 20.)]);
    let k4 = kinds(cx);
    let hole = curve_at(cx, mm(34., 20.)).expect("the hole");
    let tied = added(&k3, &k4);
    assert_eq!(tied, BTreeMap::from([("Coincident", 1)]), "the hole's centre on the arc's (live circle-trim-cons-1125: never Concentric)");
    assert_eq!(solved(cx), (true, 2), "profile and hole");
    // 5. Dimensions typed in their boxes: the bottom LENGTH 50 (the first dimension scales the sketch onto it, live
    // 1785), the hole DIAMETER 8 (picked on its rim across from the centre: the view is iso, at 2.8 px/mm the centre
    // point is in reach elsewhere), the arc RADIUS 12.
    tool(cx, Tool::Dimension);
    let bottom = curve_at(cx, mm(20., 0.)).expect("the bottom");
    for (id, off, typed) in [(bottom, mm(0., -8.), ["5", "0"]), (hole, mm(-2., -9.), ["8", "enter"]), (arc, mm(4., 14.), ["1", "2"])] {
        let p = pick_on(cx, id);
        // (The hole's placed in the open below its centre: a click on another curve would be a second pick.)
        let place = if id == hole { along(cx, id, 0.0).lerp(along(cx, id, 0.5), 0.5) + off } else { p + off };
        clicks(cx, &[p, place]);
        keys(cx, window, &typed);
        if typed[1] != "enter" {
            keys(cx, window, &["enter"]);
        }
    }
    let dims = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let mut v: Vec<(&'static str, i64)> = d.sketch.constraints().filter(|c| c.driving && c.kind.is_dimension()).map(|c| (c.kind.name(), (c.kind.value().unwrap() * 1e6).round() as i64)).collect();
        v.sort();
        v
    });
    assert_eq!(dims, vec![("Diameter", 8000), ("Length", 50000), ("Radius", 12000)], "typed dimensions");
    let len = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.curve(bottom).unwrap().length());
    assert!((len - 0.05).abs() < 1e-9, "the bottom is 50 mm: {len}");
    assert_eq!(solved(cx), (true, 2), "dimensioned");
    // 6. Mirror about the left edge: the profile and the hole copied across.
    let left = curve_at(cx, mm(0., 10.)).expect("the left edge");
    let rest: Vec<EntityId> = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().filter(|e| e.kind() != EntityKind::Point && !e.external && e.id != left).map(|e| e.id).collect()
    });
    tool(cx, Tool::Mirror);
    let axis = mid(cx, left);
    clicks(cx, &[axis]);
    for id in &rest {
        let p = pick_on(cx, *id);
        clicks(cx, &[p]);
    }
    let (curves, mirrored_hole) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let curves = d.sketch.entities().filter(|e| e.kind() != EntityKind::Point && !e.external).count();
        let centre = |id: EntityId| d.sketch.entity(id).and_then(|e| e.center()).and_then(|c| d.sketch.point(c));
        let c = centre(hole).unwrap();
        let twin = d.sketch.entities().filter(|e| e.kind() == EntityKind::Circle && e.id != hole).find_map(|e| centre(e.id)).unwrap();
        (curves, (twin - DVec2::new(-c.x, c.y)).length())
    });
    assert_eq!(curves, 2 * rest.len() + 1, "each picked curve mirrored once");
    assert!(mirrored_hole < 1e-9, "the hole's twin across the left edge: {mirrored_hole}");
    assert_eq!(solved(cx), (true, 4), "both halves, sharing the middle edge, and their holes");
    // 7. Trim the middle edge away (no crossing inside it): one outline around two holes.
    tool(cx, Tool::Trim);
    let p = pick_on(cx, left);
    clicks(cx, &[p]);
    assert!(cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entity(left).is_none()), "the middle edge trimmed away");
    assert_eq!(solved(cx), (true, 3), "outline with two holes, and the holes");
}

/// Live sketch-slot-on-spline s12: a slot on a spline reads 9 COINCIDENT (the spline's 3, the caps' 6); its offset
/// sides end on the caps' points, no end points of their own.
#[gpui::test]
fn a_slot_on_a_spline_reads_lives_coincidents(cx: &mut TestAppContext) {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let (window, view) = sketch_with(cx, "slot-on-spline", Tool::Spline);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| on_screen(cx, &view, mm(x, y));
    for (x, y) in [(0.0, 0.0), (30.0, 20.0), (60.0, 0.0)] {
        let p = at(cx, x, y);
        click(cx, window, &view, (p.x, p.y));
    }
    keys(cx, window, &["enter", "escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Slot, w, cx))).unwrap();
    for (x, y) in [(30.0, 20.0), (30.0, 24.0)] {
        let p = at(cx, x, y);
        click(cx, window, &view, (p.x, p.y));
    }
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let constraints: Vec<String> = state["sketch"]["constraints"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_string)).collect();
    let count = |k: &str| constraints.iter().filter(|c| *c == k).count();
    assert_eq!((count("COINCIDENT"), count("TANGENT"), count("OFFSET")), (9, 4, 3), "{constraints:?}");
}

/// Live 2187: a spline's end handle arm is one entity: a click on it selects the arm alone (not the spline) and the
/// status bar reads its length ("Length: 14.229 mm" there).
#[gpui::test]
fn a_spline_arm_clicked_reads_its_length_as_live(cx: &mut TestAppContext) {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let (window, view) = sketch_with(cx, "spline-arm", Tool::Spline);
    for q in [mm(0.0, 0.0), mm(30.0, 20.0), mm(60.0, 0.0)] {
        let p = on_screen(cx, &view, q);
        click(cx, window, &view, (p.x, p.y));
    }
    keys(cx, window, &["escape", "escape"]);
    draw(cx, window);
    let arm = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let arm = d.sketch.entities().find(|e| e.handle_of.is_some() && d.sketch.endpoints(e.id).and_then(|(s, _)| d.sketch.point(s)).is_some_and(|s| s.length() < 1e-3)).map(|e| e.id).expect("the start arm");
        let (s, e) = d.sketch.endpoints(arm).unwrap();
        let (s, e) = (d.sketch.point(s).unwrap(), d.sketch.point(e).unwrap());
        (arm, s.lerp(e, 0.75), (e - s).length())
    });
    let p = on_screen(cx, &view, arm.1);
    click(cx, window, &view, (p.x, p.y));
    let selected = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone());
    assert_eq!(selected, vec![arm.0], "the arm alone");
    let units = cx.update(|cx| view.read(cx).doc.read(cx).session.doc.settings.units);
    let readout = cx.update(|cx| { let v = view.read(cx); v.sketch.as_ref().unwrap().selection_readout(&v.sketch_data(cx).unwrap(), &units) });
    assert_eq!(readout, vec![("Length".to_string(), format!("{:.3} mm", arm.2 * 1e3))], "the arm's readout, as live's");
}

/// qa FLOW-HOLE-ON-FACE-SKETCH-NO-SCOPE (live hole-1125): a Hole at a point sketched on the part's top face fills
/// Merge scope with the part at the first pick, as one on the Top plane does.
#[gpui::test]
fn a_hole_at_a_point_sketched_on_a_face_merges_into_its_part(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "hole-face-sketch");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![top.clone()];
        v.start_feature("sketch", w, cx);
    }))
    .unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    sketch_in_tool(cx, window, view.clone(), Tool::Point);
    // The middle of the top face, in the sketch's plane (it sits on the face, its axes the Top plane's).
    let middle = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let (lo, hi) = b.mesh.positions.iter().fold((DVec2::MAX, DVec2::MIN), |(lo, hi), p| (lo.min(DVec2::new(p[0] as f64, p[1] as f64)), hi.max(DVec2::new(p[0] as f64, p[1] as f64))));
        (lo + hi) / 2.0
    });
    let at = on_screen(cx, &view, middle);
    click(cx, window, &view, (at.x, at.y));
    keys(cx, window, &["escape"]);
    let (sketch, point) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        (v.sketch.as_ref().unwrap().feature, d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).last().expect("the point").id)
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Hole dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.active_query = Some("locations".into());
        d.add_pick(Reference::SketchEntity { sketch, entity: point.0 }, cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let scope = cx.update(|cx| dialog.read(cx).feature.params.get("scope").cloned());
    assert!(matches!(&scope, Some(noshape_model::ParamValue::Query(q)) if !q.is_empty()), "Merge scope: {scope:?}");
}

/// Live qa/mistakes-1125 batch 2: a rectangle dimensioned 40 x 20, then its top edge dimensioned too. Accepted with
/// Enter, the new dimension is driven and the sketch stays solved; 45 typed into its box instead keeps it driving, the
/// bubble says "Sketch could not be solved.", ✓ leaves the row red with that tooltip, and one Ctrl+Z takes the whole
/// dimension away (40 / 20 only, solved again).
#[gpui::test]
fn a_dimension_on_an_edge_the_sketch_already_fixes_as_live(cx: &mut TestAppContext) {
    use noshape_model::display::FeatureStatus;
    for typed in [None, Some(["4", "5", "enter"])] {
        let (window, view) = sketch_with(cx, if typed.is_none() { "dim-fixed-enter" } else { "dim-fixed-45" }, Tool::CornerRect);
        let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
        let (a, b) = (at(cx, 0.01, 0.01), at(cx, 0.05, 0.03));
        click(cx, window, &view, a);
        click(cx, window, &view, b);
        keys(cx, window, &["escape"]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
        draw(cx, window);
        let dimension = |cx: &mut TestAppContext, line: (f64, f64), place: (f64, f64), keys_in: &[&str]| {
            let (l, p) = (at(cx, line.0, line.1), at(cx, place.0, place.1));
            click(cx, window, &view, l);
            click(cx, window, &view, p);
            assert!(cx.update(|cx| view.read(cx).dim_input.is_some()), "the box opens");
            keys(cx, window, keys_in);
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        };
        dimension(cx, (0.03, 0.01), (0.03, 0.002), &["enter"]);
        dimension(cx, (0.01, 0.02), (0.002, 0.02), &["enter"]);
        let dims = |cx: &mut TestAppContext| cx.update(|cx| {
            let data = view.read(cx).sketch_data(cx).unwrap();
            let mut v: Vec<(i64, bool)> = data.sketch.constraints().filter(|c| c.kind.is_dimension()).filter_map(|c| Some(((c.value()? * 1e4).round() as i64, c.driving))).collect();
            v.sort();
            v
        });
        assert_eq!(dims(cx), vec![(200, true), (400, true)], "40 x 20");
        let id = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
        // Committed as 40 x 20, then opened again for the third dimension (live's order).
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
        draw(cx, window);
        let row = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.feature_state(id).map(|s| (s.status, s.message.clone())));
        let bubble = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).message.as_ref().map(|m| m.1.clone()));
        dimension(cx, (0.03, 0.03), (0.03, 0.038), typed.as_ref().map_or(&["enter"][..], |t| &t[..]));
        let Some(_) = typed else {
            assert_eq!(dims(cx), vec![(200, true), (400, false), (400, true)], "Enter: the top's 40 driven");
            assert_eq!((row(cx).map(|r| r.0), bubble(cx)), (Some(FeatureStatus::Ok), None), "Enter: solved, no bubble");
            continue;
        };
        assert_eq!(dims(cx).iter().filter(|d| d.1).count(), 3, "45: driving, {:?}", dims(cx));
        assert_eq!(bubble(cx).as_deref(), Some("Sketch could not be solved."), "45: the bubble");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
        assert_eq!(row(cx), Some((FeatureStatus::Error, Some("Sketch could not be solved.".to_string()))), "✓: the row red");
        let doc = cx.update(|cx| view.read(cx).doc.clone());
        cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let stored = cx.update(|cx| {
            let Some(f) = view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.id == id).cloned()) else { return vec![-1] };
            let Some(noshape_model::ParamValue::Sketch(data)) = f.params.get("sketch") else { return vec![] };
            let mut v: Vec<i64> = data.sketch.constraints().filter(|c| c.kind.is_dimension()).filter_map(|c| c.value()).map(|x| (x * 1e4).round() as i64).collect();
            v.sort();
            v
        });
        assert_eq!((stored, row(cx).map(|r| r.0)), (vec![200, 400], Some(FeatureStatus::Ok)), "Ctrl+Z: the dimension gone, solved");
    }
}

/// qa UI-DUMP-SKETCH-MEASURE-PANEL: a sketch keeps the Measure panel, its picks' rows read with the sketch's readout.
#[gpui::test]
fn a_sketchs_measure_panel_reads_its_rows(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "measure-panel", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (650., 420.));
    keys(cx, window, &["escape"]);
    draw(cx, window);
    let bottom = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let mids: Vec<DVec2> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| { let (a, b) = d.sketch.endpoints(e.id)?; Some((d.sketch.point(a)? + d.sketch.point(b)?) / 2.0) }).collect();
        *mids.iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap()
    });
    let on = on_screen(cx, &view, bottom);
    click(cx, window, &view, (on.x, on.y));
    draw(cx, window);
    view.update(cx, |v, cx| { v.ui.measure_pinned = true; cx.notify(); });
    draw(cx, window);
    let m = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"].clone()).unwrap();
    assert_eq!(m["readout"][0]["name"], serde_json::json!("Length"), "the sketch's readout: {m}");
    // Live measure-matrix s-line: the panel holds the one Length row.
    assert_eq!(m["panel"]["items"], serde_json::json!([m["readout"][0]]), "the panel's rows: {m}");
    // Live measure-matrix s-region: a picked region reads its Area.
    view.update(cx, |v, cx| {
        let f = v.sketch.as_ref().unwrap().feature;
        let key = noshape_model::regen::eval::encode_region_key(&v.context.as_ref().unwrap().sketch(f).unwrap().regions[0].id);
        let ed = v.sketch.as_mut().unwrap();
        ed.selection.clear();
        ed.selected_regions = vec![key];
        v.refresh_scene(false, cx);
        cx.notify();
    });
    draw(cx, window);
    let regions = cx.update(|cx| view.read(cx).sketch.as_ref().map(|e| e.selected_regions.len()));
    let m = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"].clone()).unwrap();
    let area = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let ls: Vec<f64> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| d.sketch.curve(e.id)).map(|c| c.length()).collect();
        format!("{:.3}", ls.iter().copied().fold(f64::MIN, f64::max) * ls.iter().copied().fold(f64::MAX, f64::min) * 1e6)
    });
    assert_eq!((regions, &m["panel"]["items"]), (Some(1), &serde_json::json!([{ "name": "Area", "value": area, "units": "mm2" }])), "the region's rows: {m}");
}

/// Live offset-tab-focus-1130: with a side picked for Offset and a 3 typed (it goes nowhere), Tab focuses the Measure
/// button; Enter there commits the offset at its default 5 mm, ends the tool and opens the Measure panel.
#[gpui::test]
fn tab_in_an_offset_focuses_measure_and_enter_commits_it_and_opens_measure(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "offset-tab", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (650., 420.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Offset, w, cx))).unwrap();
    draw(cx, window);
    let bottom = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let mids: Vec<DVec2> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| { let (a, b) = d.sketch.endpoints(e.id)?; Some((d.sketch.point(a)? + d.sketch.point(b)?) / 2.0) }).collect();
        *mids.iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap()
    });
    let on = on_screen(cx, &view, bottom);
    click(cx, window, &view, (on.x, on.y));
    draw(cx, window);
    keys(cx, window, &["3"]);
    let typed = cx.update(|cx| view.read(cx).ui_ref().is_some_and(|u| u.offset_input.is_some()));
    keys(cx, window, &["tab"]);
    let measure = cx.update_window(window, |_, w, cx| view.read(cx).ui.eval_stops.first().is_some_and(|h| h.is_focused(w))).unwrap();
    keys(cx, window, &["enter"]);
    // GPUI clicks a focused element on the key's release.
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::KeyUpEvent { keystroke: Keystroke::parse("enter").unwrap() });
    draw(cx, window);
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let dims: Vec<f64> = v.sketch_data(cx).unwrap().sketch.constraints().filter_map(|c| c.kind.value()).map(|x| (x * 1e4).round() / 10.0).collect();
        (ed.offset_pending.is_some(), ed.tool, dims, v.ui.measure_pinned)
    });
    assert_eq!((typed, measure), (false, true), "(the 3 opened a box, Tab focused Measure)");
    assert_eq!(got, (false, Tool::Select, vec![5.0], true), "(offset pending, tool, dimensions in mm, Measure open)");
}

/// Live skasm/hm-sk-1122 c3b and sk-hover-combined-1201 6: the selection cursor's digit counts a selected region like a
/// selected line, while a selected glyph (the sketch's own selection) leaves the cursor at default.
#[gpui::test]
fn the_selection_cursor_counts_a_sketch_region_but_not_a_glyph(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "cursor-count", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (650., 420.));
    keys(cx, window, &["escape"]);
    draw(cx, window);
    let count = |cx: &mut TestAppContext, set: &dyn Fn(&mut crate::sketch_mode::SketchEditor, &noshape_sketch::Sketch)| {
        view.update(cx, |v, cx| {
            let sketch = v.sketch_data(cx).unwrap().sketch.clone();
            let ed = v.sketch.as_mut().unwrap();
            ed.selection.clear();
            ed.selected_regions.clear();
            ed.selected_constraints.clear();
            set(ed, &sketch);
            v.refresh_scene(false, cx);
        });
        draw(cx, window);
        cx.update(|cx| view.read(cx).selection_cursor_count(cx))
    };
    let glyph = count(cx, &|ed, sk| ed.selected_constraints = sk.constraints().map(|c| c.id).take(1).collect());
    let region = count(cx, &|ed, _| ed.selected_regions = vec![vec![0]]);
    let both = count(cx, &|ed, sk| {
        ed.selected_regions = vec![vec![0]];
        ed.selection = sk.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).take(1).collect();
    });
    assert_eq!((glyph, region, both), (0, 1, 2), "(the cursor's count with a glyph, a region, a region and a line selected)");
}

/// Live ui-parity sketch-offset (11-25 retake): a rectangle's bottom side picked with Offset, a click 7 px outside it
/// lands on the picked side and drops it: nothing previewed, nothing selected, no distance box, nothing made.
#[gpui::test]
fn offset_a_click_beside_the_picked_side_drops_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "offset-reclick", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (650., 420.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Offset, w, cx))).unwrap();
    draw(cx, window);
    let (bottom, curves) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let mids: Vec<DVec2> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).filter_map(|e| { let (a, b) = d.sketch.endpoints(e.id)?; Some((d.sketch.point(a)? + d.sketch.point(b)?) * 0.5) }).collect();
        (*mids.iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap(), d.sketch.entities().filter(|e| e.kind() != noshape_sketch::EntityKind::Point).count())
    });
    let on = on_screen(cx, &view, bottom);
    click(cx, window, &view, (on.x, on.y));
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.offset_pending.is_some())), "the pick previews");
    // 7 px outside the side, on screen.
    let below = on_screen(cx, &view, bottom - DVec2::Y * 1e-3);
    let at = on + (below - on).normalize() * 7.0;
    let label = cx.update(|cx| { let v = view.read(cx); let d = v.sketch_data(cx).unwrap(); v.sketch.as_ref().unwrap().offset_value_label(&d.sketch).map(|(p, _)| on_screen_in(v, p, cx)) });
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(gpui_kit::point(origin.x + px(at.x as f32), origin.y + px(at.y as f32)), Modifiers::default());
    draw(cx, window);
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.offset_pending.is_some(), ed.selection.len(), v.ui_ref().is_some_and(|u| u.offset_input.is_some()), v.sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() != noshape_sketch::EntityKind::Point).count())
    });
    assert_eq!(got, (false, 0, false, curves), "(previewing, selected, box, curves) after the click at {at:?}; the value label at {label:?}, the side at {on:?}");
}

fn on_screen_in(v: &PartStudioView, q: DVec2, cx: &gpui_kit::App) -> Option<DVec2> {
    v.viewport.read(cx).project(v.sketch.as_ref()?.frame.to_world(q))
}

/// Live2 label-over-curve-1211: inside a dimension's label the label takes the press, over a line's end point too (the
/// corner under the width's label never drags).
#[gpui::test]
fn a_press_on_a_dimension_label_over_a_point_takes_the_label(cx: &mut TestAppContext) {
    let RectWithWidth { window, view, width: cid, corner, at, press } = rect_with_width(cx, "pt-under-label");
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update(|cx| view.update(cx, |v, _| v.hover = Some(Reference::SketchEntity { sketch: feature, entity: corner.0 })));
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(press));
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    event(cx, ViewportEvent::LabelDown { id: super::dim_label_hit(cid), button: gpui_kit::MouseButton::Left, click_count: 1, modifiers: Modifiers::default() });
    event(cx, ViewportEvent::ToolDown { position: press, modifiers: Modifiers::default(), click_count: 1 });
    event(cx, ViewportEvent::ToolDrag { position: press + DVec2::new(10., 10.) });
    event(cx, ViewportEvent::ToolDrag { position: press + DVec2::new(20., 20.) });
    let (dragging, label) = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.geometry_dragging(), ed.label_dragging()))).unwrap();
    event(cx, ViewportEvent::ToolUp { position: press + DVec2::new(20., 20.), modifiers: Modifiers::default() });
    let moved = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.point(corner)).unwrap();
    assert!(!dragging && label, "the label pressed, not the corner: dragging {dragging}, label pressed {label}");
    assert!(moved.distance(at) < 1e-9, "the corner stayed: {at} -> {moved}");
}

/// Live2 label-over-curve-1211: a click inside a dimension's label right on a line under it selects the label, never
/// the line (0/12).
#[gpui::test]
fn a_click_in_a_dimension_labels_box_on_a_line_selects_the_label(cx: &mut TestAppContext) {
    let RectWithWidth { window, view, width: cid, .. } = rect_with_width(cx, "line-under-label");
    let press = on_screen(cx, &view, DVec2::new(0.03, 0.008));
    cx.update(|cx| view.update(cx, |v, _| v.hover = None));
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(press));
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    event(cx, ViewportEvent::LabelDown { id: super::dim_label_hit(cid), button: gpui_kit::MouseButton::Left, click_count: 1, modifiers: Modifiers::default() });
    event(cx, ViewportEvent::ToolDown { position: press, modifiers: Modifiers::default(), click_count: 1 });
    event(cx, ViewportEvent::ToolUp { position: press, modifiers: Modifiers::default() });
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.selection.clone(), ed.selected_constraints.clone())).unwrap());
    assert_eq!(picked, (vec![], vec![cid]), "the label selected, not the bottom edge");
}

struct RectWithWidth {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
    width: noshape_sketch::ConstraintId,
    corner: noshape_sketch::EntityId,
    at: DVec2,
    press: DVec2,
}

/// A corner rectangle (10, 8)-(90, 58) mm with its width dimensioned below it; its corner (90, 58), where it is and
/// where it is on screen.
fn rect_with_width(cx: &mut TestAppContext, name: &str) -> RectWithWidth {
    let (window, view) = sketch_with(cx, name, Tool::CornerRect);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, 0.01, 0.008), at(cx, 0.09, 0.058));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    let (line, place) = (at(cx, 0.05, 0.008), at(cx, 0.05, 0.0));
    click(cx, window, &view, line);
    click(cx, window, &view, place);
    keys(cx, window, &["enter", "escape", "escape"]);
    let press = DVec2::new(b.0, b.1);
    let width = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.kind.is_dimension()).map(|c| c.id)).expect("the width");
    let points: Vec<(noshape_sketch::EntityId, DVec2)> = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().filter_map(|e| Some((e.id, d.sketch.point(e.id)?))).collect()
    });
    let mut near = Vec::new();
    for (e, q) in points {
        near.push((on_screen(cx, &view, q).distance(press), e, q));
    }
    let (_, corner, at) = near.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    RectWithWidth { window, view, width, corner, at, press }
}

/// Live2 label-over-curve-1211: the pointer comes onto the corner inside the width's label: the label keeps the hover,
/// the corner never lights; a dimension's extension line lit on the move still gives way to the corner.
#[gpui::test]
fn a_hovered_label_keeps_the_hover_over_a_point_under_it(cx: &mut TestAppContext) {
    let RectWithWidth { window, view, width, corner, press, .. } = rect_with_width(cx, "pt-under-hovered-label");
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let pick = cx.update(|cx| view.read(cx).built.as_ref().unwrap().picks.ids_for(&Reference::SketchEntity { sketch: feature, entity: corner.0 }).first().copied()).expect("the corner's pick");
    let event = |cx: &mut TestAppContext, at: DVec2, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover, ed.hover_constraint)).unwrap());
    let off = press + DVec2::new(-40., 0.);
    event(cx, off, ViewportEvent::LabelHover(Some(super::dim_label_hit(width))));
    assert_eq!(lit(cx), (None, Some(width)), "the label lit");
    event(cx, press, ViewportEvent::Hover(Some(pick)));
    assert_eq!(lit(cx), (None, Some(width)), "the label kept over the corner");
    event(cx, off, ViewportEvent::Hover(None));
    assert_eq!(lit(cx), (None, Some(width)), "off the point, still on the label: the label");
    // The width's extension line (it ends on the corner) lit on the move, before the pick came: the corner takes it.
    event(cx, off, ViewportEvent::LabelHover(None));
    cx.update(|cx| view.update(cx, |v, _| {
        v.ui_mut().unwrap().dim_line_hover = Some(width);
        v.sketch.as_mut().unwrap().hover_constraint = Some(width);
    }));
    event(cx, press, ViewportEvent::Hover(Some(pick)));
    assert_eq!(lit(cx), (Some(corner), None), "the corner, not the dimension's line");
    // The pick came first and the label's hover after it: the label takes it.
    event(cx, press, ViewportEvent::LabelHover(Some(super::dim_label_hit(width))));
    assert_eq!(lit(cx), (None, Some(width)), "the label, hovered after the pick");
}

/// Qa SKETCH-TANGENT-ARC-START-SELECTS-LINE (live sketch-key-t-after-line s10): after a line, `t` (the Tangent
/// constraint) and a click on its end: the line is Tangent's first pick and the sketch's row lights as related.
#[gpui::test]
fn a_constraint_tools_first_pick_lights_the_sketch(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "tangent-pick-lights", Tool::Line);
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for q in [mm(0., 0.), mm(20., 0.)] {
        let p = on_screen(cx, &view, q);
        click(cx, window, &view, (p.x, p.y));
    }
    keys(cx, window, &["escape", "escape", "t"]);
    let p = on_screen(cx, &view, mm(19., 0.));
    click(cx, window, &view, (p.x, p.y));
    let (tool, picks, lit) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.tool, ed.tool_picks().len(), v.related_features(cx).contains(&ed.feature))
    });
    assert_eq!((tool, picks, lit), (Tool::Constraint(ConstraintTool::Tangent), 1, true), "Tangent's pick, the sketch lit");
}

/// Live2 label-over-curve-1211 (om190: the 5's label over its line selected, Delete removes the 5): a line under a
/// dimension's label never lights or takes the click; the label does.
#[gpui::test]
fn a_dimension_label_keeps_the_hover_and_the_click_over_its_line(cx: &mut TestAppContext) {
    let RectWithWidth { window, view, width, .. } = rect_with_width(cx, "line-under-label");
    let (feature, line) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let ends = |e: &noshape_sketch::Entity| e.endpoints().and_then(|(a, b)| Some((d.sketch.point(a)?, d.sketch.point(b)?)));
        let bottom = d.sketch.entities().filter_map(|e| Some((e.id, ends(e)?))).filter(|(_, (a, b))| (a.y - b.y).abs() < 1e-9).min_by(|x, y| x.1.0.y.total_cmp(&y.1.0.y));
        (v.sketch.as_ref().unwrap().feature, bottom.map(|(id, _)| id).expect("the bottom line"))
    });
    let pick = cx.update(|cx| view.read(cx).built.as_ref().unwrap().picks.ids_for(&Reference::SketchEntity { sketch: feature, entity: line.0 }).first().copied()).expect("the line's pick");
    let at = on_screen(cx, &view, DVec2::new(0.03, 0.008));
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover, ed.hover_constraint)).unwrap());
    event(cx, ViewportEvent::LabelHover(Some(super::dim_label_hit(width))));
    assert_eq!(lit(cx), (None, Some(width)), "the label lit");
    event(cx, ViewportEvent::Hover(Some(pick)));
    assert_eq!(lit(cx), (None, Some(width)), "the label kept over the line");
    event(cx, ViewportEvent::LabelDown { id: super::dim_label_hit(width), button: gpui_kit::MouseButton::Left, click_count: 1, modifiers: Modifiers::default() });
    event(cx, ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 });
    event(cx, ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() });
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.selection.clone(), ed.selected_constraints.clone())).unwrap());
    assert_eq!(picked, (vec![], vec![width]), "the label selected, not the line {line:?}");
}

/// Live sk553-dim-hover-line-tool: with the Line tool active a dimension's label doesn't light on hover, and a click on
/// it starts a line there; nothing is selected.
#[gpui::test]
fn a_drawing_tools_click_on_a_dimension_label_draws(cx: &mut TestAppContext) {
    let RectWithWidth { window, view, width, .. } = rect_with_width(cx, "line-tool-label");
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.set_tool(Tool::Line, cx))).unwrap();
    let at = on_screen(cx, &view, DVec2::new(0.03, 0.008));
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    event(cx, ViewportEvent::LabelHover(Some(super::dim_label_hit(width))));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint), None, "the label unlit");
    event(cx, ViewportEvent::LabelDown { id: super::dim_label_hit(width), button: gpui_kit::MouseButton::Left, click_count: 1, modifiers: Modifiers::default() });
    event(cx, ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 });
    event(cx, ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() });
    let (selected, started) = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.selected_constraints.clone(), !ed.clicks_empty())).unwrap());
    assert!(selected.is_empty() && started, "a line started, nothing selected: {selected:?}");
}

/// Live sk38-angle-on-horizontal s52: a double-click on an angle's label 6 px from the line it turned opens the value
/// box; the line lit within its reach doesn't take the label's press (ours: the line selected and unselected, no box).
#[gpui::test]
fn a_line_6px_off_under_a_dimension_label_leaves_it_the_double_click(cx: &mut TestAppContext) {
    let RectWithWidth { window, view, width, .. } = rect_with_width(cx, "line-near-label");
    let (feature, line) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let ends = |e: &noshape_sketch::Entity| e.endpoints().and_then(|(a, b)| Some((d.sketch.point(a)?, d.sketch.point(b)?)));
        let bottom = d.sketch.entities().filter_map(|e| Some((e.id, ends(e)?))).filter(|(_, (a, b))| (a.y - b.y).abs() < 1e-9).min_by(|x, y| x.1.0.y.total_cmp(&y.1.0.y));
        (v.sketch.as_ref().unwrap().feature, bottom.map(|(id, _)| id).expect("the bottom line"))
    });
    let pick = cx.update(|cx| view.read(cx).built.as_ref().unwrap().picks.ids_for(&Reference::SketchEntity { sketch: feature, entity: line.0 }).first().copied()).expect("the line's pick");
    let on_line = on_screen(cx, &view, DVec2::new(0.03, 0.008));
    let event = |cx: &mut TestAppContext, at: DVec2, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover, ed.hover_constraint)).unwrap());
    let near = on_line + DVec2::new(0., 6.);
    event(cx, near, ViewportEvent::LabelHover(Some(super::dim_label_hit(width))));
    event(cx, near, ViewportEvent::Hover(Some(pick)));
    assert_eq!(lit(cx), (None, Some(width)), "6 px off the line: the label lit");
    for n in [1, 2] {
        event(cx, near, ViewportEvent::LabelDown { id: super::dim_label_hit(width), button: gpui_kit::MouseButton::Left, click_count: n, modifiers: Modifiers::default() });
        event(cx, near, ViewportEvent::ToolDown { position: near, modifiers: Modifiers::default(), click_count: n });
        event(cx, near, ViewportEvent::ToolUp { position: near, modifiers: Modifiers::default() });
    }
    let (open, selected) = cx.update(|cx| { let v = view.read(cx); (v.dim_input.as_ref().map(|d| d.0), v.sketch.as_ref().unwrap().selection.clone()) });
    assert_eq!((open, selected.contains(&line)), (Some(width), false), "the width's box open, the line not selected");
    cx.update(|cx| view.update(cx, |v, _| v.dim_input = None));
    event(cx, on_line + DVec2::new(0., 2.), ViewportEvent::Hover(Some(pick)));
    assert_eq!(lit(cx), (None, Some(width)), "2 px off: the label kept (live2 label-over-curve-1211)");
}

/// Qa SKETCH-MIRROR-PRESELECTED-CLICK (live mistake-sketch-mirror-no-line s11-s13): a circle selected, the sketch Mirror,
/// a click on the circle itself: live's pick passes over it (no mirror line) to the Front plane behind, and mirrors the
/// circle about the horizontal axis at once, nothing left selected. Ours took the circle and did nothing. (The GPU's
/// pick past the circle stands in as the Front plane's hover.)
#[gpui::test]
fn mirror_with_a_selected_circle_takes_the_plane_behind_it_as_the_line(cx: &mut TestAppContext) {
    use noshape_sketch::EntityKind;
    let (window, view) = sketch_with(cx, "mirror-plane-behind", Tool::Circle);
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for q in [mm(20., 10.), mm(25., 10.)] {
        let p = on_screen(cx, &view, q);
        click(cx, window, &view, (p.x, p.y));
    }
    let circle = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == EntityKind::Circle).map(|e| e.id)).expect("the circle");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.activate_tool(Tool::Select, w, cx);
            v.sketch.as_mut().unwrap().selection = vec![circle];
            v.activate_tool(Tool::Mirror, w, cx);
        })
    })
    .unwrap();
    let front = cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.ids_for(&Reference::Plane(DatumPlane::Front)).first().copied())).expect("the Front plane's pick");
    // (Elsewhere on its rim: the hover is held where the circle was finished until the pointer moves.)
    let at = on_screen(cx, &view, mm(20., 15.));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            let m = Modifiers::default();
            for ev in [ViewportEvent::PointerMove { position: at, modifiers: m }, ViewportEvent::Hover(Some(front))] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        })
    })
    .unwrap();
    assert_eq!(cx.update(|cx| view.read(cx).hover.clone()), Some(Reference::Plane(DatumPlane::Front)), "the Front plane lit");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            let m = Modifiers::default();
            for ev in [ViewportEvent::ToolDown { position: at, modifiers: m, click_count: 1 }, ViewportEvent::ToolUp { position: at, modifiers: m }] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let d = v.sketch_data(cx).unwrap();
        let centres: Vec<DVec2> = d.sketch.entities().filter(|e| e.kind() == EntityKind::Circle).filter_map(|e| e.center().and_then(|c| d.sketch.point(c))).collect();
        assert_eq!(centres.len(), 2, "mirrored at once: {centres:?}");
        assert!((centres[1] - DVec2::new(centres[0].x, -centres[0].y)).length() < 1e-9, "about the horizontal axis: {centres:?}");
        assert!(d.sketch.constraints().any(|c| c.kind.name() == "Symmetric"), "the copy symmetric with it");
        assert!(ed.selection.is_empty(), "nothing left selected");
    });
}

/// Live mistake-sketch-mirror-no-line s11 (the real app's pick, ours-1126 20:3x): on the selected circle's rim the GPU's
/// pick past the circle found the circle's own region inside it, which lit and took the click (no mirror). The region is
/// no mirror line either: the pick passes over it to what lies behind (live: the Front plane).
#[gpui::test]
fn mirror_before_its_line_passes_over_the_sketch_region(cx: &mut TestAppContext) {
    use noshape_sketch::EntityKind;
    let (window, view) = sketch_with(cx, "mirror-region-behind", Tool::Circle);
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for q in [mm(20., 10.), mm(25., 10.)] {
        let p = on_screen(cx, &view, q);
        click(cx, window, &view, (p.x, p.y));
    }
    let circle = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == EntityKind::Circle).map(|e| e.id)).expect("the circle");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.activate_tool(Tool::Select, w, cx);
            v.sketch.as_mut().unwrap().selection = vec![circle];
            v.activate_tool(Tool::Mirror, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let region = cx.update(|cx| {
        let v = view.read(cx);
        let feature = v.sketch.as_ref().unwrap().feature;
        let shown = v.display.sketches.iter().find(|s| s.feature == feature).expect("the open sketch shown");
        let r = Reference::SketchRegion { sketch: feature, key: shown.regions.first().expect("the circle's region").key.clone() };
        v.built.as_ref().and_then(|b| b.picks.ids_for(&r).first().copied()).map(|id| (r, id))
    });
    let (region, id) = region.expect("the region's pick");
    let at = on_screen(cx, &view, mm(25., 10.));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            let m = Modifiers::default();
            for ev in [ViewportEvent::PointerMove { position: at, modifiers: m }, ViewportEvent::Hover(Some(id))] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        })
    })
    .unwrap();
    let hover = cx.update(|cx| view.read(cx).hover.clone());
    assert_ne!(hover, Some(region), "the circle's region is no mirror line");
    assert!(!matches!(hover, Some(Reference::SketchEntity { .. })), "nor the circle: {hover:?}");
}

/// Live sketch-mirror-about-point-refused s12: Mirror with nothing selected, a click on a point lying on the Origin: the
/// point and the Origin are no mirror line, the pick passes over them to what lies behind (live: the Front plane).
#[gpui::test]
fn mirror_before_its_line_passes_over_the_origin(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "mirror-origin-behind", Tool::Point);
    let at = on_screen(cx, &view, DVec2::ZERO);
    click(cx, window, &view, (at.x, at.y));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Mirror, w, cx))).unwrap();
    draw(cx, window);
    let origin = cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.ids_for(&Reference::Origin).first().copied())).expect("the Origin's pick");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            let m = Modifiers::default();
            for ev in [ViewportEvent::PointerMove { position: at, modifiers: m }, ViewportEvent::Hover(Some(origin))] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        })
    })
    .unwrap();
    let hover = cx.update(|cx| view.read(cx).hover.clone());
    assert!(!matches!(hover, Some(Reference::Origin | Reference::SketchEntity { .. })), "neither the Origin nor the point: {hover:?}");
}

/// Live (ui-parity maker-*, sketch-used-*): N in a sketch on a face turns normal to it and pans the view's centre to the
/// middle of the face's box, the zoom kept (the plate's 60 x 40 top face: the target over (30, 20)).
#[gpui::test]
fn n_in_a_sketch_on_a_face_centres_the_view_on_the_face(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "n-face-centre", Some(starts["maker-plate"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let at = v.vp().read(cx).project(glam::DVec3::new(0.03, 0.02, 0.01)).unwrap();
        v.model_face_at(at, cx).unwrap()
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![top];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    let before = cx.update(|cx| view.read(cx).viewport.read(cx).camera);
    view.update(cx, |v, cx| v.view_normal(cx));
    let to = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        vp.animation().map_or(vp.camera, |(to, _)| to)
    });
    assert!(to.forward().distance(glam::DVec3::NEG_Z) < 1e-9, "normal to the face: {:?}", to.forward());
    assert!((to.target.x - 0.03).abs() < 1e-6 && (to.target.y - 0.02).abs() < 1e-6, "centred on the face: {:?}", to.target);
    assert!((to.target - before.target).dot(to.forward()).abs() < 1e-9, "only panned: {:?} -> {:?}", before.target, to.target);
}

/// Live ue470 s81: in a sketch on the block's top face, turned normal, a click over the Origin takes the Origin, not the
/// centre point of the hidden Sketch 1 under the face (hidden sketches give no points).
#[gpui::test]
fn a_hidden_sketchs_point_under_the_click_is_not_taken(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "center_rectangle": [[0, 0], [30, 20]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "15 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "hidden-sketch-point", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let at = v.vp().read(cx).project(glam::DVec3::new(0.01, 0.005, 0.015)).unwrap();
        v.model_face_at(at, cx).unwrap()
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![top];
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    view.update(cx, |v, cx| v.view_normal(cx));
    wait_until(cx, window, |cx| view.read(cx).viewport.read(cx).animation().is_none());
    let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.0, 0.0, 0.015)).unwrap());
    // The Origin lit under the pointer (what live's hover shows there).
    let origin = cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.ids_for(&Reference::Origin).first().copied())).expect("the Origin's pick");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            for ev in [ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, ViewportEvent::Hover(Some(origin))] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        })
    })
    .unwrap();
    click(cx, window, &view, (at.x, at.y));
    draw(cx, window);
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().model_selection.clone());
    assert_eq!(picked, vec![Reference::Origin], "the Origin, not Sketch 1's centre point");
}

/// Live text23-edit-rclick, text23-delete: inside a letter the text is what a click takes; its menu has Edit text after
/// Confirm, which reopens the Text dialog with the text.
#[gpui::test]
fn a_text_right_clicked_inside_a_letter_has_edit_text(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-text-rclick", Tool::Select);
    let (feature, key) = cx
        .update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| {
                let id = v.with_sketch(cx, |_, data| { let id = data.add_text("NOSHAPE", "Open Sans", false, false, DVec2::new(0.005, 0.01), 0.01).unwrap(); data.sketch.solve(); id }).unwrap();
                (v.sketch.as_ref().unwrap().feature, vec![0, ((noshape_sketch::text::glyph_id_base(id)) << 1) | 1])
            })
        })
        .unwrap();
    cx
        .update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                if let Some(ed) = &mut v.sketch {
                    ed.cursor = Some(DVec2::new(0.02, 0.015));
                    // (Live 0.275 mm/px: the O's hole there is 8.9 px from its outline.)
                    ed.world_per_px = 0.000275;
                }
                v.hover = Some(Reference::SketchRegion { sketch: feature, key: key.clone() });
                assert!(v.hovered_sketch_entity(cx).is_some(), "the letter stands for its text");
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
    draw(cx, window);
    let got: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default()).into_iter().filter(|l| l != "———").collect();
    assert_eq!(got[..4], ["Confirm Sketch 1", "Edit text", "Extrude…", "Revolve…"], "{got:?}");
    assert_eq!(got.last().map(String::as_str), Some("Delete sketch entity"), "{got:?}");
    // (Live s22: no Copy / Transform, Construction or analysis; Section view… and View normal to through its plane.)
    for gone in ["Copy sketch entities", "Transform sketch entities", "Construction", "Curve/surface analysis…", "Align view with vertical axis"] {
        assert!(!got.iter().any(|l| l == gone), "{gone}: {got:?}");
    }
    let at = |l: &str| got.iter().position(|g| g == l);
    assert!(at("Section view…").is_some_and(|s| at("Clear selection").is_some_and(|c| s < c)), "{got:?}");
    assert_eq!(at("View normal to").map(|i| i + 1), at("View normal to sketch plane"), "{got:?}");
    // The text reads as one selected entity (live text23-delete s22).
    cx.update(|cx| view.update(cx, |v, cx| {
        let d = v.sketch_data(cx).unwrap();
        let ids: Vec<_> = d.sketch.entities().map(|e| e.id).filter(|e| d.text_of_entity(*e).is_some()).collect();
        assert!(ids.len() > 1, "{ids:?}");
        v.sketch.as_mut().unwrap().selection = ids;
    }));
    let count = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["selection"]["count"].clone()).unwrap();
    assert_eq!(count, 1, "one text");
    // Copied and pasted, the copy reads as its box's 5 lines (live tx161-copy-paste s36).
    let ids = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone());
    keys(cx, window, &["secondary-c", "secondary-v"]);
    let (count, texts) = cx.update_window(window, |_, w, cx| (view.read(cx).ui_state(w, cx)["selection"]["count"].clone(), view.read(cx).sketch_data(cx).unwrap().texts.len())).unwrap();
    assert_eq!((count, texts), (5.into(), 2), "the pasted text's lines");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = ids));
    // Measured as its letters' area (live text23-hover-select s24: "Area 46.430 mm2").
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.regen_sync(w, cx))).unwrap();
    cx.run_until_parked();
    let readout = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"]["readout"].clone()).unwrap();
    assert_eq!(readout[0]["name"], "Area", "{readout}");
    let area = readout[0]["value"].as_str().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let box_mm2 = cx.update(|cx| view.update(cx, |v, cx| {
        let d = v.sketch_data(cx).unwrap();
        let pts: Vec<_> = d.texts[0].box_points.iter().filter_map(|q| d.sketch.point(noshape_sketch::EntityId(*q))).collect();
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
        (hi - lo).x * (hi - lo).y * 1e6
    }));
    assert!(area > 1.0 && area < box_mm2 / 2.0, "the letters, not the box's frame: {readout} in a {box_mm2} mm² box");
    // Its box corner alone reads as a point (live text23-dim-corner s24).
    cx.update(|cx| view.update(cx, |v, cx| {
        let corner = noshape_sketch::EntityId(v.sketch_data(cx).unwrap().texts[0].box_points[0]);
        v.sketch.as_mut().unwrap().selection = vec![corner];
    }));
    let readout = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"]["readout"].clone()).unwrap();
    assert_eq!(readout[0]["name"], "Point", "{readout}");
    // Hovered inside a letter, the text's strokes light, not the letter's region (live text23-hover-select s21).
    cx.update(|cx| view.update(cx, |v, cx| {
        let region = Reference::SketchRegion { sketch: feature, key: key.clone() };
        assert!(matches!(v.letter_as_text(region.clone()), Reference::SketchEntity { .. }));
        v.hover = Some(region);
        assert!(v.hovered_text_glyphs(&[], cx).len() > 1, "the text's strokes");
    }));
    cx.update(|cx| view.update(cx, |v, cx| {
        v.close_context_menu(cx);
        let id = v.sketch_data(cx).unwrap().texts[0].id;
        v.edit_text_from_menu(id, cx);
        let ed = v.sketch.as_ref().unwrap();
        assert!(ed.text_dialog_open() && ed.text_string == "NOSHAPE", "{:?}", ed.text_string);
    }));
}

/// Live tx186-edit-bold s45, tx186-new-italic s31: a text right-clicked within reach of a letter's outline (the O's
/// hole 2.5 px off it) has the curve's Curve/surface analysis… instead of Section view… and View normal to through its
/// plane; 8.9 px off (regular), the hole's region gives those (text23-edit-rclick s22).
#[gpui::test]
fn a_text_right_clicked_on_a_letters_outline_has_curve_analysis(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-text-rclick-outline", Tool::Select);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.with_sketch(cx, |_, data| {
                data.add_text("NOSHAPE", "Open Sans", true, false, DVec2::new(0.005, 0.01), 0.01).unwrap();
                data.sketch.solve();
            });
            v.regen_sync(w, cx);
        })
    })
    .unwrap();
    cx.run_until_parked();
    let menu = |cx: &mut TestAppContext, at: DVec2, glyph: u32| -> Vec<String> {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.close_context_menu(cx);
                let ed = v.sketch.as_mut().unwrap();
                ed.cursor = Some(at);
                ed.world_per_px = 0.000275;
                let f = ed.feature;
                v.hover = Some(Reference::SketchEntity { sketch: f, entity: glyph });
                v.open_sketch_context_menu(gpui_kit::point(px(600.), px(400.)), None, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default()).into_iter().filter(|l| l != "———").collect()
    };
    // A curved outline's middle (the O's), and a straight one's (the N's stroke).
    let pick = |cx: &mut TestAppContext, straight: bool| cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let local = |q: &[f32; 3]| ed.frame.to_local(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
        let c = v.display.sketches.iter().find(|s| s.feature == ed.feature).unwrap().curves.iter()
            .filter(|c| noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(c.entity)).is_some())
            .find(|c| {
                let (a, b) = (local(&c.points[0]), local(c.points.last().unwrap()));
                let bent = c.points.iter().any(|q| (local(q) - a).perp_dot((b - a).normalize()).abs() > 1e-5);
                (b - a).length() > 1e-3 && bent != straight
            })
            .expect("a glyph outline shown");
        (local(&c.points[c.points.len() / 2]), c.entity)
    });
    let (outline, glyph) = pick(cx, false);
    let live = [
        "Confirm Sketch 1", "Edit text", "Extrude…", "Revolve…", "Curve/surface analysis…", "Clear selection", "Select", "Select other…", "Add comment",
        "Zoom to fit", "Zoom to selection", "View normal to sketch plane", "Delete sketch entity",
    ];
    // (Add comment is collaboration, cloud.)
    assert_eq!(menu(cx, outline + DVec2::new(0.0002, 0.0), glyph), live.iter().filter(|l| **l != "Add comment").map(|l| l.to_string()).collect::<Vec<_>>());
    // A straight stroke: a line's Align view with vertical axis too (live tx466-rightclick-edit s26, the A's stroke).
    let (stroke, glyph2) = pick(cx, true);
    let got = menu(cx, stroke + DVec2::new(0.0, 0.0001), glyph2);
    assert_eq!(got.iter().rev().nth(1).map(String::as_str), Some("Align view with vertical axis"), "{got:?}");
    // Far from every outline (below the text, inside its box's reach of nothing): its plane's items.
    let far = menu(cx, DVec2::new(0.02, 0.003), glyph);
    assert!(far.iter().any(|l| l == "Section view…") && far.iter().any(|l| l == "View normal to") && !far.iter().any(|l| l == "Curve/surface analysis…"), "{far:?}");
}

/// Live text23-move-drag s22: a drag from inside the O (20, 15) of NOSHAPE's box at (5.155, 10.044) holds the text still
/// with "Drag sketch text by its text box." and moves it on release; a drag from the box's bottom line moves it as it goes.
#[gpui::test]
fn a_drag_from_a_texts_letters_holds_it_with_a_message(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-text-letters-drag", Tool::Select);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, data| { data.add_text("NOSHAPE", "Open Sans", false, false, DVec2::new(0.005155, 0.010044), 0.010133).unwrap(); data.sketch.solve(); });
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.regen_sync(w, cx))).unwrap();
    cx.run_until_parked();
    draw(cx, window);
    let corner = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, cx| {
        let d = v.sketch_data(cx).unwrap();
        d.sketch.point(noshape_sketch::EntityId(d.texts[0].box_points[0])).unwrap()
    }));
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { let vp = v.viewport.clone(); v.on_viewport_event(&vp, &ev, w, cx); })).unwrap();
        draw(cx, window);
    };
    let message = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["message"].clone()).unwrap();
    // (from, to, held still with the message)
    for (from, to, letters) in [((0.020, 0.015), (0.020, 0.022), true), ((0.020, 0.017044), (0.020, 0.010044), false)] {
        let before = corner(cx);
        let (a, b) = (on_screen(cx, &view, DVec2::new(from.0, from.1)), on_screen(cx, &view, DVec2::new(to.0, to.1)));
        send(cx, ViewportEvent::PointerMove { position: a, modifiers: Modifiers::default() });
        send(cx, ViewportEvent::ToolDown { position: a, modifiers: Modifiers::default(), click_count: 1 });
        for k in 1..=5 {
            send(cx, ViewportEvent::ToolDrag { position: a + (b - a) * (k as f64 / 5.0) });
        }
        let held = (corner(cx) - before).length() < 1e-9;
        let msg = message(cx);
        assert_eq!(held, letters, "from {from:?}: held {held}");
        assert_eq!(msg.as_str().is_some_and(|m| m.starts_with("Drag sketch text by its text box.")), letters, "from {from:?}: {msg}");
        send(cx, ViewportEvent::ToolUp { position: b, modifiers: Modifiers::default() });
        let moved = corner(cx) - before;
        assert!((moved - DVec2::new(to.0 - from.0, to.1 - from.1)).length() < 1e-6, "from {from:?}: moved by {moved:?}");
        cx.update(|cx| view.update(cx, |v, _| v.message = None));
    }
}

/// Live tx161-fix-drag s40: with Fix on two of its box's sides, a drag from the letters still holds the text with the
/// message.
#[gpui::test]
fn a_drag_from_a_fixed_texts_letters_still_shows_the_message(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-text-fixed-drag", Tool::Select);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, data| {
            data.add_text("NOSHAPE", "Open Sans", false, false, DVec2::new(0.005155, 0.010044), 0.010133).unwrap();
            let lines = data.texts[0].box_lines.clone();
            for l in [lines[3], lines[4]] {
                data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: noshape_sketch::EntityId(l) }).unwrap();
            }
            data.sketch.solve();
        });
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.regen_sync(w, cx))).unwrap();
    cx.run_until_parked();
    draw(cx, window);
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| { let vp = v.viewport.clone(); v.on_viewport_event(&vp, &ev, w, cx); })).unwrap();
        draw(cx, window);
    };
    let (a, b) = (on_screen(cx, &view, DVec2::new(0.020, 0.015)), on_screen(cx, &view, DVec2::new(0.030, 0.025)));
    send(cx, ViewportEvent::PointerMove { position: a, modifiers: Modifiers::default() });
    send(cx, ViewportEvent::ToolDown { position: a, modifiers: Modifiers::default(), click_count: 1 });
    for k in 1..=5 {
        send(cx, ViewportEvent::ToolDrag { position: a + (b - a) * (k as f64 / 5.0) });
    }
    let msg = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["message"].clone()).unwrap();
    assert!(msg.as_str().is_some_and(|m| m.starts_with("Drag sketch text by its text box.")), "{msg}");
    send(cx, ViewportEvent::ToolUp { position: b, modifiers: Modifiers::default() });
}

/// Live tx161-horizontal-mixed s43 (live2 tx161-majority-1211: JFB is the frame's bottom): a line drawn along a text's
/// baseline, Shift+clicked there with the box's left side and middle line selected, adds the box's bottom line under it.
#[gpui::test]
fn a_shift_click_on_a_line_along_a_texts_baseline_adds_the_box_line(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-text-baseline-line", Tool::Select);
    let (line, [bottom, left, middle]) = cx.update(|cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, data| {
            let id = data.add_text("NOSHAPE", "Open Sans", false, false, DVec2::ZERO, 0.01).unwrap();
            let line = data.sketch.add_line(DVec2::new(0.04, 0.0), DVec2::new(0.06, 0.0));
            data.sketch.solve();
            let t = data.texts.iter().find(|t| t.id == id).unwrap();
            (line, [0, 3, 4].map(|i| noshape_sketch::EntityId(t.box_lines[i])))
        })
        .unwrap()
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.regen_sync(w, cx))).unwrap();
    cx.run_until_parked();
    draw(cx, window);
    let pick = |cx: &gpui_kit::App, e: noshape_sketch::EntityId| {
        let v = view.read(cx);
        let r = Reference::SketchEntity { sketch: v.sketch.as_ref()?.feature, entity: e.0 };
        v.built.as_ref()?.picks.ids_for(&r).first().copied()
    };
    wait_until(cx, window, |cx| pick(cx, bottom).is_some() && pick(cx, line).is_some());
    // The GPU's hover pick under the pointer: the line drawn over the text's bottom line (as in the replay), or that line.
    for under in [line, bottom] {
        let gpu = cx.update(|cx| pick(cx, under));
        cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![left, middle]));
        let at = on_screen(cx, &view, DVec2::new(0.05, 0.0));
        let shift = Modifiers { shift: true, ..Default::default() };
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                vp.update(cx, |vp, _| vp.place_pointer(at));
                for ev in [
                    ViewportEvent::PointerMove { position: at, modifiers: shift },
                    ViewportEvent::Hover(gpu),
                    ViewportEvent::ToolDown { position: at, modifiers: shift, click_count: 1 },
                    ViewportEvent::ToolUp { position: at, modifiers: shift },
                ] {
                    v.on_viewport_event(&vp, &ev, w, cx);
                }
            });
        })
        .unwrap();
        draw(cx, window);
        let mut got = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone());
        got.sort();
        let mut want = vec![left, middle, bottom];
        want.sort();
        assert_eq!(got, want, "GPU pick {under:?}: the box's bottom line added, not the line {line:?}");
    }
}

/// Live text23-delete s22 / text23-box-select s22 (NOSHAPE's 64.95 x 10.133 mm box at (5.155, 10.044)): the text picked
/// by a press inside the O measures as the O's counter, "Area 46.430 mm2"; its left side and middle line as lines,
/// "Parallel dist 32.475 mm".
#[gpui::test]
fn a_text_picked_inside_its_o_measures_the_counter(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-text-counter", Tool::Select);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, data| { data.add_text("NOSHAPE", "Open Sans", false, false, DVec2::new(0.005155, 0.010044), 0.010133).unwrap(); data.sketch.solve(); });
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.regen_sync(w, cx))).unwrap();
    cx.run_until_parked();
    let readout = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["measure"]["readout"][0].clone()).unwrap();
    let mm = |r: &serde_json::Value| r["value"].as_str().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let lines = cx.update(|cx| view.update(cx, |v, cx| {
        let d = v.sketch_data(cx).unwrap();
        let lines: Vec<_> = d.texts[0].box_lines.iter().map(|l| noshape_sketch::EntityId(*l)).collect();
        let sk = v.display.sketches.iter().find(|s| s.feature == v.sketch.as_ref().unwrap().feature).unwrap();
        let counter = sk.regions.iter().filter(|r| super::text_letter_glyph(&r.key).is_some()).map(|r| r.key.clone()).find(|k| {
            let r = sk.regions.iter().find(|r| r.key == *k).unwrap();
            (r.area.abs() * 1e6 - 46.43).abs() < 1.0
        });
        let ed = v.sketch.as_mut().unwrap();
        ed.pressed_region = Some(counter.expect("the O's counter is one of its regions"));
        ed.selection = lines.clone();
        lines
    }));
    let r = readout(cx);
    assert!(r["name"] == "Area" && (mm(&r) - 46.430).abs() < 0.05, "{r}");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().pressed_region = None));
    let r = readout(cx);
    assert!(r["name"] == "Area" && mm(&r) > 150.0, "pressed outside its regions: the letters' area, {r}");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![lines[3], lines[4]]));
    let r = readout(cx);
    assert!(r["name"] == "Parallel dist" && (mm(&r) - 32.475).abs() < 0.05, "{r}");
    // Live batch-1210b / text23-box-select s28: the bottom line alone "Length 64.949" (ours 64.884: the font's advance
    // widths), with the left line "Perp lines angle 90.000"; the crossing box's bottom, top, left and middle lines
    // nothing (not their total length).
    let readout_of = |cx: &mut TestAppContext, pick: &[usize]| {
        let sel: Vec<_> = pick.iter().map(|i| lines[*i]).collect();
        cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = sel));
        readout(cx)
    };
    let r = readout_of(cx, &[0]);
    assert!(r["name"] == "Length" && (mm(&r) - 64.949).abs() < 0.1, "{r}");
    let r = readout_of(cx, &[0, 3]);
    assert!(r["name"] == "Perp lines angle" && (mm(&r) - 90.0).abs() < 1e-6, "{r}");
    let r = readout_of(cx, &[0, 2, 3, 4]);
    assert!(r.is_null(), "{r}");
    // Pressed inside the O with the hover settled on its strokes (live text23-hover-select s24): still the counter.
    let pressed = cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let sk = v.display.sketches.iter().find(|s| s.feature == v.sketch.as_ref().unwrap().feature).unwrap();
        let counter = sk.regions.iter().find(|r| super::text_letter_glyph(&r.key).is_some() && (r.area.abs() * 1e6 - 46.43).abs() < 1.0).unwrap();
        let mid = counter.positions.iter().fold(glam::DVec3::ZERO, |s, p| s + glam::DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))) / counter.positions.len() as f64;
        let (key, stroke, feature) = (counter.key.clone(), super::text_letter_glyph(&counter.key).unwrap(), sk.feature);
        let at = v.viewport.read(cx).project(mid).expect("on screen");
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
        v.hover = Some(Reference::SketchEntity { sketch: feature, entity: stroke.0 });
        v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
        (v.sketch.as_ref().unwrap().pressed_region.clone(), key)
    }))
    .unwrap();
    assert_eq!(pressed.0, Some(pressed.1), "the O's counter pressed in");
}

/// Live cfg29-sml-depth-switch s7: the shown row being renamed in the Configuration panel reads as typed ("Small" before
/// Enter), as its row does.
#[gpui::test]
fn a_shown_row_being_renamed_reads_as_typed(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "cfg-rename-shown", &[("width", "30 mm")]);
    let key = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut input = String::new();
            v.edit_config("Add configuration input", cx, |ps| input = noshape_ops::config::add_input(ps, "List"));
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            match v.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == input)).map(|i| &i.kind) {
                Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => format!("opt-{input}-{}", options[0].id),
                _ => String::new(),
            }
        })
    });
    view.update(cx, |v, cx| {
        v.ui.cfg_editing = Some(key.clone());
        cx.notify();
    });
    draw(cx, window);
    let st = cx.update(|cx| view.read(cx).panel_inputs.get(&key).map(|e| e.0.clone())).expect("the row's Name input");
    cx.update_window(window, |_, w, cx| {
        st.update(cx, |s, cx| s.set_value("Small", w, cx));
    })
    .unwrap();
    let cfg = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["variables"]["configuration"][0].clone()).unwrap();
    assert_eq!((cfg["shown"].as_str(), cfg["default"].as_str()), (Some("Small"), Some("Default")), "{cfg}");
}

/// Live cfg29-sml-variable-per-row s32: a right-click on #width's Value, focused with its text all selected, opens
/// Configure and leaves the text all selected.
/// A configured variable's column reads "#width › Value", not its feature name (live cfg29-sml-variable-per-row s34).
#[gpui::test]
fn a_configured_variable_column_reads_its_name(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "var-config-column", &[("width", "30 mm")]);
    view.update(cx, |v, cx| {
        let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
        v.edit_config("configure", cx, |ps| {
            let input = noshape_ops::config::add_input(ps, "List");
            noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
        });
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
    });
    draw(cx, window);
    let columns = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["variables"]["configuration"][0]["columns"].clone()).unwrap();
    assert_eq!(columns, serde_json::json!(["#width › Value"]));
}

#[gpui::test]
fn a_right_click_on_a_selected_value_keeps_its_selection(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "var-rclick-selected", &[("width", "30 mm")]);
    view.update(cx, |v, cx| v.edit_config("Add configuration input", cx, |ps| { noshape_ops::config::add_input(ps, "List"); }));
    let id = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id)).expect("the variable");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the variable's dialog");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("lengthValue", w, cx))).unwrap();
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"].clone()).unwrap();
    assert_eq!(focus(cx)["selection"], serde_json::json!([0, 5]), "{}", focus(cx));
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("numf-lengthValue").expect("the Value field").center();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::none() });
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Right, position: at, modifiers: Modifiers::none(), click_count: 1, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Right, position: at, modifiers: Modifiers::none(), click_count: 1 });
    draw(cx, window);
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "Configure's menu");
    let text = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("lengthValue", cx));
    assert_eq!(text(cx), Some(("30 mm".to_string(), "30 mm".to_string())), "(text, selected) under the menu");
    keys(cx, window, &["escape"]);
    assert_eq!(text(cx), Some(("30 mm".to_string(), "30 mm".to_string())), "(text, selected) after it");
}

/// Live var29-variable-table-edit s34: with #width's dialog open and 20 mm applied (Enter), the Variable table already
/// shows 20 mm; the committed variable is still 30 mm.
#[gpui::test]
fn the_variable_table_follows_an_open_variable_dialog(cx: &mut TestAppContext) {
    let (window, view) = studio_with_variables(cx, "var-table-draft", &[("width", "30 mm")]);
    let id = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id)).expect("the variable");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Variables);
        v.edit_feature(id, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the variable's dialog");
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("lengthValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("20 mm")), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let shown = cx.update(|cx| view.read(cx).variable_rows(cx).into_iter().map(|r| r.value).collect::<Vec<_>>());
    assert_eq!(shown, ["20 mm"], "the table");
    assert_eq!(var_values(cx, &view), [("width".to_string(), "30 mm".to_string())], "committed");
    // Typed, not yet applied: the table keeps 20 mm (s33); Enter shows it.
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("lengthValue", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["2", "5"]);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).variable_rows(cx).into_iter().map(|r| r.value).collect::<Vec<_>>());
    assert_eq!(shown(cx), ["20 mm"], "typed");
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(shown(cx), ["25 mm"], "applied");
}

/// Live pi160-int-preselect s42, pi175-pierce-face s54: with no tool, a click on a part's face in a sketch selects the
/// face; a shift-click adds it to a selected sketch point.
#[gpui::test]
fn a_face_clicked_in_a_sketch_is_selected(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "sketch-face-select");
    let (window, view) = sketch_in(cx, window, view, Tool::Point);
    click(cx, window, &view, (300., 520.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    draw(cx, window);
    let point = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Point && !e.external).map(|e| e.id).expect("the point"));
    let face_click = |cx: &mut TestAppContext, shift: bool| {
        let at = DVec2::new(575., 350.);
        let modifiers = Modifiers { shift, ..Modifiers::default() };
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers }, w, cx);
                // (The GPU's pick under the pointer there.)
                v.hover = Some(top.clone());
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers, click_count: 1 }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers }, w, cx);
            });
        })
        .unwrap();
        draw(cx, window);
    };
    let selected = |cx: &mut TestAppContext| cx.update(|cx| {
        let ed = view.read(cx).sketch.as_ref().unwrap();
        (ed.selection.clone(), ed.model_selection.clone())
    });
    face_click(cx, false);
    assert_eq!(selected(cx), (vec![], vec![top.clone()]), "the face selected");
    cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().unwrap();
        ed.model_selection.clear();
        ed.selection = vec![point];
        cx.notify();
    }));
    face_click(cx, true);
    assert_eq!(selected(cx), (vec![point], vec![top]), "the point and the face selected");
}

/// Live tf203-origin-coincident: a line moved with the Transform triad and the sketch closed with its ✓ (the move still
/// pending) is stored moved.
#[gpui::test]
fn the_sketch_check_applies_a_pending_transform(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-xf-pending", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (600., 400.));
    keys(cx, window, &["escape"]);
    let ends = |cx: &mut TestAppContext| cx.update(|cx| {
        let first = |sk: &noshape_sketch::Sketch| sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).and_then(|l| Some((l.id, sk.point(l.point_refs()[0])?)));
        let v = view.read(cx);
        if let Some(d) = v.sketch_data(cx) {
            return first(&d.sketch);
        }
        match v.studio(cx)?.features.iter().find(|f| f.type_id == "sketch")?.params.get("sketch") {
            Some(noshape_model::ParamValue::Sketch(d)) => first(&d.sketch),
            _ => None,
        }
    });
    let (line, start) = ends(cx).expect("the line");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![line]));
    sketch_in_tool(cx, window, view.clone(), Tool::Transform);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().xf_offset = DVec2::new(0.0099, 0.005)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    let (_, moved) = ends(cx).expect("the stored line");
    assert!((moved - start - DVec2::new(0.0099, 0.005)).length() < 1e-9, "stored at {moved:?}, from {start:?}");
}

/// Live tf203-ring-type s37-s40: the Transform ring's box typed "90" and entered stays open, "90 deg" selected; the
/// turn waits for the check.
#[gpui::test]
fn the_transform_rings_box_stays_after_enter(cx: &mut TestAppContext) {
    use crate::sketch_mode::PatternHandle as H;
    let (window, view) = sketch_with(cx, "sk-xf-ring-box", Tool::Line);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (600., 400.));
    keys(cx, window, &["escape"]);
    let line = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap());
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![line]));
    sketch_in_tool(cx, window, view.clone(), Tool::Transform);
    // (The ring dragged a little first, as the take: the box is drawn while there is a turn.)
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().xf_angle = 5f64.to_radians()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.show_xf_value(H::Rotate, w, cx))).unwrap();
    draw(cx, window);
    let focused = cx.update_window(window, |_, w, cx| view.read(cx).ui_ref().and_then(|u| u.count_edit.as_ref()).map(|e| e.1.read(cx).focus_handle(cx).is_focused(w))).unwrap();
    assert_eq!(focused, Some(true), "the ring's box, focused");
    keys(cx, window, &["secondary-a", "9", "0", "enter"]);
    let (angle, msg) = cx.update(|cx| (view.read(cx).sketch.as_ref().unwrap().xf_angle, view.read(cx).message.clone()));
    assert!((angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12, "{angle} {msg:?}");
    let open = cx.update(|cx| view.read(cx).ui_ref().and_then(|u| u.count_edit.as_ref().map(|e| (e.0, e.1.read(cx).value().to_string()))));
    assert_eq!(open, Some((H::Rotate, "90 deg".to_string())), "Enter leaves the box open, the value retyped");
}

/// Live cc206-concentric-fixed-second s46 (Show constraints on): the free circle clicked, then the Fixed one
/// Shift-clicked on its rim at (48, 20): both selected (its Fix glyph sits left of it, not over the rim).
#[gpui::test]
fn a_fixed_circle_shift_clicked_on_its_rim_joins_the_selection(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sk-fixed-circle-shift", Tool::Select);
    let (free, fixed) = cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, d| {
            let free = d.sketch.add_circle(DVec2::new(0.0151451, 0.0150074), 0.0049566);
            let fixed = d.sketch.add_circle(DVec2::new(0.0402033, 0.0202393), 0.0079856);
            d.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: fixed }).unwrap();
            (free, fixed)
        }).unwrap()
    })).unwrap();
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        // Live's camera: Top, centred on the Origin, 0.275365 mm per px.
        v.viewport.update(cx, |vp, cx| {
            vp.camera.rotation = noshape_render::Camera::look_rotation(glam::DVec3::NEG_Z, glam::DVec3::Y);
            vp.camera.target = glam::DVec3::ZERO;
            vp.camera.projection = noshape_render::Projection::Orthographic;
            vp.camera.distance = 0.275365e-3 * vp.size().y / (2.0 * (vp.camera.fov_y * 0.5).tan());
            vp.request_frame(cx);
        });
        cx.notify();
    }));
    draw(cx, window);
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    for (x, y, shift) in [(20.0, 15.0, false), (48.0, 20.0, true)] {
        let p = on_screen(cx, &view, DVec2::new(x * 1e-3, y * 1e-3));
        let position = gpui_kit::point(origin.x + px(p.x as f32), origin.y + px(p.y as f32));
        let modifiers = Modifiers { shift, ..Default::default() };
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(position, None, modifiers);
        draw(cx, window);
        let button = gpui_kit::MouseButton::Left;
        cx.update_window(window, |_, w, cx| {
            w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
            w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
        })
        .unwrap();
        draw(cx, window);
    }
    let glyphs = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().map(|g| (f64::from(g.2), f64::from(g.3))).collect::<Vec<_>>());
    let rim = on_screen(cx, &view, DVec2::new(0.048, 0.020));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone()), vec![free, fixed], "glyphs {glyphs:?}, the rim at {rim:?}");
}

/// Live vw388-zoom-window: Zoom to window's "Drag to create zoom bounding box." stays while the mode is armed (past
/// info messages' 5 s) and goes with it.
#[gpui::test]
fn zoom_window_prompt_stays_while_armed(cx: &mut TestAppContext) {
    let (w, v) = part_studio_from(cx, "zoom-window-prompt", None);
    let prompt = |cx: &mut TestAppContext| v.read_with(cx, |v, _| v.message.as_ref().map(|m| m.1.clone()));
    v.update(cx, |v, cx| v.toggle_zoom_window(cx));
    for _ in 0..70 {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        draw(cx, w);
    }
    assert_eq!(prompt(cx).as_deref(), Some(super::super::behaviors::ZOOM_WINDOW_PROMPT), "7 s armed");
    v.update(cx, |v, cx| v.toggle_zoom_window(cx));
    draw(cx, w);
    assert_eq!(prompt(cx), None, "disarmed");
}

/// Live vt469-value-expression s16: a selected Variable table cell takes a typed `#name * 10` whole after Ctrl+A,
/// its `#` and first letter included.
#[gpui::test]
fn a_selected_variable_cell_takes_a_typed_expression_whole(cx: &mut TestAppContext) {
    let (window, view, ids) = rib_variables(cx, "vt-cell-expr");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("pvar-cell:pvar-value-{}", ids[3]).leak()).expect("depth's value").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["secondary-a"]);
    for ch in "#rib_count * 10".chars() {
        let k = if ch == ' ' { "space".to_string() } else { ch.to_string() };
        keys(cx, window, &[k.as_str()]);
        draw(cx, window);
    }
    let f = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
    assert_eq!(f["text"].as_str(), Some("#rib_count * 10"), "focus {f}");
}

/// Live rv565-set-sketch s44-58: over Sketch 1 (the replay's own, its corner filleted 3.3 mm, the sharp corner's point
/// kept), Sketch 2's corner rectangle drawn from the Origin to that point, then Sketch fillet on that corner: the corner
/// is picked (its preview pending), no "Cannot add sketch fillet.".
#[gpui::test]
fn a_fillet_on_a_corner_drawn_onto_another_sketchs_point_is_picked(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "fillet-over-sketch1");
    let sketch1: noshape_model::Feature = serde_json::from_str(include_str!("fixtures/rv565-sketch1.json")).unwrap();
    cx.update(|cx| {
        let (doc, tab) = { let v = view.read(cx); (v.doc.clone(), v.tab) };
        doc.update(cx, |d, cx| d.edit_studio(tab, "Sketch 1", cx, |ps| ps.features.push(sketch1)));
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let (window, view) = sketch_in(cx, window, view, Tool::CornerRect);
    let corner = DVec2::new(0.028300845443427577, 0.02018267444472599);
    let (a, b) = (on_screen(cx, &view, DVec2::ZERO), on_screen(cx, &view, corner));
    click(cx, window, &view, (a.x, a.y));
    click(cx, window, &view, (b.x, b.y));
    keys(cx, window, &["escape", "escape"]);
    let entities = cx.update(|cx| {
        let v = view.read(cx);
        v.sketch_data(cx).map(|d| d.sketch.entities().map(|e| format!("{}{:?}{}{:?}", e.id.0, e.kind(), if e.reference_only { "(ref)" } else { "" }, d.sketch.point(e.id).map(|p| (p * 1e4).round()))).collect::<Vec<_>>()).unwrap_or_default()
    });
    let (window, view) = sketch_in_tool(cx, window, view, Tool::Fillet);
    // (The session's last fillet, 3.3 mm.)
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().fillet_radius = 0.0033));
    click(cx, window, &view, (b.x, b.y));
    let (picked, message, radius) = cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| (s.selection.clone(), s.message.clone(), s.fillet_radius)).unwrap());
    assert_eq!((picked.len(), message), (1, None), "the corner picked (radius {radius}, picked {picked:?}); Sketch 2: {entities:?}");
}
