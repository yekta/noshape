//! Assembly interaction feel through the real pointer and the GPU's own pick (docs/parity/interaction-feel.md, live2
//! asm-feel 11-17): what lights and what a click or a box takes. They run under the GPU lock, and skip (saying so)
//! where there is no adapter or its pick doesn't come back.

use super::{AfterTriadDrag, AsmPickTarget, AssemblyView, MenuRow, OverlayPick, PickKind, SidePanel};
use crate::doc_model::DocModel;
use crate::gpu::Gpu;
use glam::{DVec2, DVec3};
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Modifiers, MouseButton, Point, TestAppContext, WindowBounds, WindowOptions, px, size};
use noshape_model::assembly::InstanceId;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value
}

/// The GPU lock, once a GPU's pick is known to come back (psui's part-studio feel tests' check).
pub(super) fn gpu_pointer() -> Option<parking_lot::MutexGuard<'static, ()>> {
    let lock = noshape_ops::doc::gpu_lock();
    // Its picks and state are what these tests read; a picture checked is drawn in full (`Viewport::record_frames`).
    noshape_render::worker::full_frames_only(false);
    noshape_render::worker::moving_frames_only(true);
    // (Once a process: its renderer took longer than some of the tests on a software GPU.)
    static COMES_BACK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let ok = *COMES_BACK.get_or_init(pick_comes_back);
    noshape_render::gpu_or_skip(ok.then_some(lock).ok_or("this GPU's pick doesn't come back"))
}

/// A point drawn at the frame's centre picks there.
fn pick_comes_back() -> bool {
    if noshape_render::gpu_or_skip(Gpu::headless_rendering()).is_none() {
        return false;
    }
    use noshape_render::{Camera, Drawable, Instance, PointData, PointSprite, RenderParams, Renderer, Scene, StandardView, Style};
    let Some(mut r) = noshape_render::gpu_or_skip(Renderer::new()) else { return false };
    let points = PointData { points: vec![PointSprite { position: [0.0; 3], color: [0, 0, 255, 255], pick_id: 7, size: 6.0, style: 2, _pad: 0 }] };
    let scene = Scene { instances: vec![Instance::new(Drawable::Points(r.upload_points(&points))).per_primitive_color()], ..Default::default() };
    let mut cam = Camera::default();
    cam.set_view(StandardView::Top);
    cam.fit_sphere(glam::DVec3::ZERO, 0.03, 1.0);
    r.render(RenderParams { scene: &scene, camera: &cam, width: 64, height: 64, device_pixel_ratio: 1.0, style: &Style::default(), pick: true })
        .ok()
        .and_then(|f| f.pick)
        .is_some_and(|p| p.pick(32, 32, 3, |id| if id == 7 { 1 } else { 0 }) == Some(7))
}

/// A fresh document at a unique scratch path, built by `make` through the agent API.
fn document(cx: &mut TestAppContext, name: &str, make: impl FnOnce(&mut Ctx)) -> std::path::PathBuf {
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-asm-feel-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
    let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }, { "tool": "corner_rectangle", "points": [[100, 0], [160, 20]] }] }));
    let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
    call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
    make(&mut ctx);
    path
}

/// Assembly 1 of the document at `path` in a test window with a real renderer, evaluated with `occurrences`
/// occurrences, seen from the top with its parts filling the middle of the graphics.
fn open_from_top(cx: &mut TestAppContext, path: &std::path::Path, occurrences: usize) -> (AnyWindowHandle, Entity<AssemblyView>) {
    open_from_top_when(cx, path, move |v| v.result.occurrences.len() == occurrences && v.result.mates.iter().all(|m| m.frame_b.is_some()))
}

/// [`open_from_top`] once the assembly is built and `ready` holds.
fn open_from_top_when(cx: &mut TestAppContext, path: &std::path::Path, ready: impl Fn(&AssemblyView) -> bool) -> (AnyWindowHandle, Entity<AssemblyView>) {
    open_from_top_on(cx, path, false, ready)
}

/// [`open_from_top_when`], with the front layer (the left dialogs and the mate toolbar) drawn over the view when `front`.
fn open_from_top_on(cx: &mut TestAppContext, path: &std::path::Path, front: bool, ready: impl Fn(&AssemblyView) -> bool) -> (AnyWindowHandle, Entity<AssemblyView>) {
    open_tab_from_top(cx, path, "Assembly 1", front, ready)
}

/// Assembly tab `tab_name` of the document at `path` in a test window, seen as it opens.
fn open_tab(cx: &mut TestAppContext, path: &std::path::Path, tab_name: &str, front: bool, ready: impl Fn(&AssemblyView) -> bool) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let session = crate::session::Session::open(path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| t.name == tab_name).unwrap().id;
    let gpu = Gpu::headless_rendering().unwrap();
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        let (w, _) = crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| super::ui_tests::test_view(doc, tab, gpu, window, cx));
            view = Some(v.clone());
            let front: gpui_kit::AnyView = if front { v.update(cx, |v, cx| v.front_host(cx).0) } else { cx.new(|_| gpui_kit::EmptyView).into() };
            cx.new(|_| super::ui_tests::FrontHost { view: v, front })
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    // (The evaluation itself, not an opening cache's result: a loaded host's drags raycast a result replaced later.)
    wait_until(cx, window, &view, |v, _| v.built.is_some() && v.ui.real_result_in && ready(v));
    (window, view)
}

/// [`open_from_top_on`] for assembly tab `tab_name`.
fn open_tab_from_top(cx: &mut TestAppContext, path: &std::path::Path, tab_name: &str, front: bool, ready: impl Fn(&AssemblyView) -> bool) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let (window, view) = open_tab(cx, path, tab_name, front, ready);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Top);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    frames(cx, window, &view);
    (window, view)
}

/// A 40 × 20 × 10 block (Part 1 <1>) and a 60 × 20 × 10 one (Part 2 <1>) side by side, Part 2 fastened by its top
/// face's centre to Part 1's (so its top face carries Fastened 1's glyph, shown), seen from the top.
fn mated_blocks(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>) {
    mated_blocks_fixed(cx, name, false)
}

/// Two blocks fastened 70 mm apart, the mate shown; `both_fixed`: both instances fixed (the mate fails "Mate is between
/// fixed instances.").
fn mated_blocks_fixed(cx: &mut TestAppContext, name: &str, both_fixed: bool) -> (AnyWindowHandle, Entity<AssemblyView>) {
    mated_blocks_fixed_on(cx, name, both_fixed, false)
}

/// [`mated_blocks_fixed`], with the front layer drawn when `front`.
fn mated_blocks_fixed_on(cx: &mut TestAppContext, name: &str, both_fixed: bool, front: bool) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let path = document(cx, name, |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b }, "offset": { "x": "70 mm" } }));
        if both_fixed {
            call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": true }));
        }
    });
    let (window, view) = open_from_top_on(cx, &path, front, |v| v.result.occurrences.len() == 2 && v.result.mates.iter().all(|m| m.frame_b.is_some()));
    // A new mate is hidden (live): Show mates on it.
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let id = v.result.mates[0].id;
            v.set_mates_hidden(vec![id], false, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, &view, |v, _| !v.ui.overlay_mates.is_empty());
    (window, view)
}

/// How long a test waits for what it waits on (a pick, a frame, an evaluation) before it fails: only for a hang. The
/// waits stop on their condition, never on the machine's speed (Windows CI 12-02: loaded runners' software GPUs took
/// longer than the 15 s psui's waits had).
pub(super) const HUNG: std::time::Duration = std::time::Duration::from_secs(300);

/// Whether a wait begun at `t` goes on: one past [`HUNG`] is a hang, and the test fails where it waited (12-11: seven
/// tests waited the whole 300 s for what never came, holding the GPU lock, and passed). NOSHAPE_TEST_HUNG_SECS shortens
/// the limit to find such waits.
#[track_caller]
pub(super) fn waiting(t: std::time::Instant) -> bool {
    static LIMIT: std::sync::OnceLock<std::time::Duration> = std::sync::OnceLock::new();
    let limit = *LIMIT.get_or_init(|| std::env::var("NOSHAPE_TEST_HUNG_SECS").ok().and_then(|s| s.parse().ok()).map_or(HUNG, std::time::Duration::from_secs));
    assert!(t.elapsed() < limit, "waited {limit:?} for what never came: a hang, or a wait for what shouldn't happen");
    true
}

pub(super) fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.run_until_parked();
}

/// Five frames of the window, the viewport's finished ones delivered (it asks for its own, as in the app: one asked for
/// here each time drew the same picture over and over).
pub(super) fn frames(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) {
    for _ in 0..5 {
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[track_caller]
pub(super) fn wait_until(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, done: impl Fn(&AssemblyView, &gpui_kit::App) -> bool) {
    let t = std::time::Instant::now();
    while !cx.update(|cx| done(view.read(cx), cx)) && waiting(t) {
        frames(cx, window, view);
    }
}

/// Lets the pointer's picks come back and the scene show them.
#[track_caller]
pub(super) fn settle(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) {
    let t = std::time::Instant::now();
    frames(cx, window, view);
    while cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        vp.pick_pending() || vp.hover_pending() || !vp.hover_settled()
    }) && waiting(t)
    {
        frames(cx, window, view);
    }
    frames(cx, window, view);
}

/// A viewport-local point in window coordinates.
pub(super) fn at_window(cx: &mut TestAppContext, view: &Entity<AssemblyView>, at: DVec2) -> Point<gpui_kit::Pixels> {
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    gpui_kit::point(origin.x + px(at.x as f32), origin.y + px(at.y as f32))
}

pub(super) fn move_to(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, at: DVec2) {
    let w = at_window(cx, view, at);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(w, None, Modifiers::default());
    settle(cx, window, view);
}

/// A press at `from`, a drag through to `to` in steps and the release there.
fn drag(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, from: DVec2, to: DVec2) {
    drag_with(cx, window, view, from, to, Modifiers::default(), |_| {});
}

/// [`drag`] with keys held, `before_release` run with the pointer at `to` still pressed.
fn drag_with(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, from: DVec2, to: DVec2, keys: Modifiers, before_release: impl FnOnce(&mut TestAppContext)) {
    move_to(cx, window, view, from);
    let w = at_window(cx, view, from);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(w, MouseButton::Left, keys);
    for k in 1..=8 {
        let p = at_window(cx, view, from + (to - from) * (f64::from(k) / 8.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), keys);
        frames(cx, window, view);
    }
    before_release(cx);
    let w = at_window(cx, view, to);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(w, MouseButton::Left, keys);
    settle(cx, window, view);
}

/// An instance's box on screen.
fn screen_box(cx: &mut TestAppContext, view: &Entity<AssemblyView>, name: &str) -> (DVec2, DVec2) {
    cx.update(|cx| {
        let v = view.read(cx);
        let id = v.assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == name)).unwrap().id;
        let vp = v.viewport.read(cx);
        let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
        for o in v.result.occurrences.iter().filter(|o| o.top() == id) {
            for p in &o.mesh.positions {
                let s = vp.project(o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))).unwrap();
                (lo, hi) = (lo.min(s), hi.max(s));
            }
        }
        (lo, hi)
    })
}

/// live2 asm-feel2 (b), asm-feel (4): a mate glyph (~26 px across face-on) takes the hover from the face behind it up
/// to ~20 px from its centre (the glyph plus 6–7 px), the face past that; a click on it selects the mate (its
/// instances' rows related), not an instance.
#[gpui::test]
fn a_mate_glyph_wins_the_hover_within_its_reach_and_its_click_selects_the_mate(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "glyph-reach");
    let centre = cx.update(|cx| {
        let v = view.read(cx);
        let f = v.result.mates[0].frame_b.unwrap();
        v.viewport.read(cx).project(f.origin).unwrap()
    });
    assert_eq!(cx.update(|cx| view.read(cx).ui.overlay_mates.len()), 1, "Fastened 1's glyph shown");
    for d in [0.0, 10.0, 19.0] {
        move_to(cx, window, &view, centre + DVec2::new(d, 0.0));
        let (ov, hover) = cx.update(|cx| (view.read(cx).hover_overlay, view.read(cx).hover.as_ref().map(|t| t.kind)));
        assert_eq!((ov, hover), (Some(OverlayPick::Mate(0)), None), "{d} px from the glyph's centre: the glyph");
    }
    move_to(cx, window, &view, centre + DVec2::new(24.0, 0.0));
    let (ov, hover) = cx.update(|cx| (view.read(cx).hover_overlay, view.read(cx).hover.as_ref().map(|t| t.kind)));
    assert_eq!((ov, hover), (None, Some(crate::scene_builder::PickKind::Face)), "24 px from the glyph's centre: the face");

    move_to(cx, window, &view, centre + DVec2::new(3.0, 0.0));
    // The press goes to what is hovered: wait for the glyph's hover pick to come back (on a loaded host the face's
    // from 24 px can still be the hover, and the press takes its instance).
    wait_until(cx, window, &view, |v, _| v.hover_overlay == Some(OverlayPick::Mate(0)));
    let w = at_window(cx, &view, centre + DVec2::new(3.0, 0.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    // The click's pick comes back on its own time (a loaded host): wait for its result, not for what is pending
    // right after the click (nothing yet, before its pick starts).
    wait_until(cx, window, &view, |v, _| v.selected_mate.is_some() || !v.selected.is_empty());
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.selected_mate, Some(v.result.mates[0].id), "the glyph's click selects its mate");
        assert!(v.selected.is_empty(), "and no instance");
        assert_eq!(v.related_instances(cx).len(), 2, "both mated instances' rows related");
    });
}

/// Live hm0101-asm-mateunder: while a new mate waits for a pick, a shown mate's glyph under the pointer lights its mate (both
/// parts outlined) and the pick goes to the face straight under it, also with an edge nearer than an edge's reach.
#[gpui::test]
fn a_shown_mates_glyph_lights_and_lets_a_new_mates_pick_through_to_the_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "glyph-under-pick");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            // So small that the top face's edge is 10 px from its centre: within the glyph.
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| {
                let px = |vp: &crate::viewport::Viewport| vp.project(DVec3::Y * 0.01).unwrap().distance(vp.project(DVec3::ZERO).unwrap());
                let k = px(vp) / 10.0;
                vp.camera.distance *= k;
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let (shown, centre, near_edge) = cx.update(|cx| {
        let v = view.read(cx);
        let (m, vp) = (&v.result.mates[0], v.viewport.read(cx));
        let at = m.frame_b.unwrap().origin;
        (m.id, vp.project(at).unwrap(), vp.project(at + DVec3::Y * 0.008).unwrap())
    });
    assert!((7.0..9.0).contains(&centre.distance(near_edge)), "2 px from the edge: {centre} {near_edge}");
    let now = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
            let lit = |i: InstanceId| built.picks.faces_of(i).iter().any(|f| scene.states[*f as usize] & noshape_render::state::OUTLINE != 0);
            let parts: Vec<String> = v.assembly(cx).unwrap().instances.iter().filter(|i| lit(i.id)).map(|i| i.name.clone()).collect();
            (v.ui.mate_picked_through, v.hover.as_ref().map(|t| (t.path.clone(), t.kind)), v.infer_choice.is_some(), parts)
        })
    };
    let part_2 = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 2 <1>").unwrap().id);
    let both = vec!["Part 1 <1>".to_string(), "Part 2 <1>".to_string()];
    for at in [centre, near_edge] {
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, _| v.ui.mate_picked_through.is_some());
        let face = Some((vec![part_2], crate::scene_builder::PickKind::Face));
        assert_eq!(now(cx), (Some(shown), face, true, both.clone()), "the mate lit, the face under it offered");
        assert_eq!(cx.update(|cx| view.read(cx).ui.lit_glyphs.clone()), [shown], "its glyph lit");
    }
    // (Resting 2 px from the edge, past the face's first move: its edge's middle is the nearest point it offers.)
    let offered = cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.update_inference(cx);
            let ((_, on), _, points) = v.infer.as_ref().unwrap();
            assert!(matches!(on, noshape_model::reference::Reference::Face(_)), "the face's points, not the edge's: {on:?}");
            v.infer_choice.map(|i| points[i].reference.clone())
        })
    });
    let w = at_window(cx, &view, near_edge);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, cx| v.new_mate(cx).is_some_and(|d| d.slots()[0].is_some()));
    cx.update(|cx| {
        let v = view.read(cx);
        let c = v.new_mate(cx).unwrap().slots()[0].clone().expect("the click picks");
        assert_eq!(c.instance, part_2, "the part under the glyph");
        assert_eq!(Some(&c.reference), offered.as_ref(), "the point its face offered, not the edge 2 px away");
        assert_eq!(v.selected_mate, None, "never the mate");
    });
    move_to(cx, window, &view, centre + DVec2::new(0.0, 200.0));
    wait_until(cx, window, &view, |v, _| v.ui.mate_picked_through.is_none());
    assert_eq!(now(cx).0, None, "off it: dark");
    wait_until(cx, window, &view, |v, _| v.ui.lit_glyphs.is_empty());
}

/// live2 asm-feel (5): a box takes whole instances, never faces: left to right (a window) over half a part takes
/// nothing and around it the instance; right to left (crossing) over half a part takes the whole instance.
#[gpui::test]
fn a_box_takes_whole_instances_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "box");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let (above, below) = (lo.y - 30.0, hi.y + 30.0);
    let mid = (lo.x + hi.x) * 0.5;
    let selected = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let a = v.assembly(cx).unwrap();
        v.selected.iter().map(|id| a.instances.iter().find(|i| i.id == *id).unwrap().name.clone()).collect::<Vec<_>>()
    });
    // (As the app clears it: the scene and what a press does follow, with no hover in between.)
    let clear = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, cx| {
        v.clear_selection();
        v.refresh_scene(false, cx);
    }));

    drag(cx, window, &view, DVec2::new(lo.x - 30.0, above), DVec2::new(mid, below));
    assert!(selected(cx).is_empty(), "a window over half a part takes nothing");
    drag(cx, window, &view, DVec2::new(lo.x - 30.0, above), DVec2::new(hi.x + 20.0, below));
    assert_eq!(selected(cx), vec!["Part 1 <1>".to_string()], "a window around the part takes the instance");
    clear(cx);
    // Live hm1224-asm-box: nothing lights while a crossing box is dragged, the release selects.
    drag_with(cx, window, &view, DVec2::new(mid, below), DVec2::new(lo.x - 30.0, above), Modifiers::default(), |cx| {
        cx.run_until_parked();
        let (hover, outlined) = cx.update(|cx| {
            let v = view.read(cx);
            (v.hover.is_some(), v.viewport.read(cx).scene().hover_outline)
        });
        assert!(!hover && !outlined, "the touched instance stays as at rest while the crossing box is dragged");
        assert!(selected(cx).is_empty(), "nothing selected before the release");
    });
    assert_eq!(selected(cx), vec!["Part 1 <1>".to_string()], "a crossing box over half a part takes the whole instance");
    let faces = cx.update(|cx| view.read(cx).hover.is_some() || view.read(cx).selected_mate.is_some());
    assert!(!faces, "no face or mate taken by a box");

    // Live sel-gestures-1122: Ctrl + a window over the selection removes it (a box, not the selection's drag).
    let before = screen_box(cx, &view, "Part 1 <1>");
    let ctrl = Modifiers { control: true, ..Default::default() };
    drag_with(cx, window, &view, DVec2::new(lo.x - 30.0, above), DVec2::new(hi.x + 20.0, below), ctrl, |_| {});
    assert!(selected(cx).is_empty(), "Ctrl + window over the selected instance removes it");
    assert_eq!(screen_box(cx, &view, "Part 1 <1>"), before, "and doesn't move it");
}

/// Live hm1224-asm-box3 (s113-122, two takes): with a face selected, a Ctrl box round both parts, either way round,
/// changes nothing: the face stays (a selected part it takes off, sel-gestures-1122), and nothing is added.
#[gpui::test]
fn a_ctrl_box_takes_off_parts_only(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "ctrl-box-face");
    let boxes = ["Part 1 <1>", "Part 2 <1>"].map(|n| screen_box(cx, &view, n));
    let lo = boxes[0].0.min(boxes[1].0) - DVec2::splat(20.0);
    let hi = boxes[0].1.max(boxes[1].1) + DVec2::splat(20.0);
    let on = (boxes[0].0 + boxes[0].1) * 0.5;
    move_to(cx, window, &view, on);
    wait_until(cx, window, &view, |v, _| v.hover.as_ref().is_some_and(|t| t.kind == crate::scene_builder::PickKind::Face));
    let w = at_window(cx, &view, on);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.ui.entity_sel.is_empty());
    settle(cx, window, &view);
    let selection = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        (v.selected.clone(), v.ui.entity_sel.clone())
    });
    let picked = selection(cx);
    assert_eq!((picked.0.len(), picked.1.len()), (1, 1), "the face selected, its instance with it");
    let ctrl = Modifiers { control: true, ..Default::default() };
    for (what, a, b) in [("to the right", lo, hi), ("to the left", hi, lo)] {
        drag_with(cx, window, &view, a, b, ctrl, |cx| {
            assert!(cx.update(|cx| view.read(cx).viewport.read(cx).box_drag()), "{what}: a box while held");
        });
        settle(cx, window, &view);
        assert_eq!(selection(cx), picked, "a Ctrl box {what} changes nothing");
    }
    // A selected edge and a selected mate stay too, whatever the box takes; a selected part comes off once it is taken
    // (hm1224-asm-ctrlbox, -ctrlbox2).
    let part = picked.0[0];
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let occ = v.result.occurrences.iter().find(|o| o.top() == part).unwrap();
        (occ.path.clone(), occ.edge_refs[0].clone())
    });
    let mate = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates[0].id);
    let ctrl_box = |cx: &mut TestAppContext, a: DVec2, b: DVec2| {
        drag_with(cx, window, &view, a, b, ctrl, |_| {});
        settle(cx, window, &view);
    };
    let empty = (lo - DVec2::splat(15.0), lo - DVec2::splat(2.0));
    for (a, b) in [(lo, hi), (hi, lo), empty] {
        cx.update(|cx| view.update(cx, |v, _| v.ui.entity_sel = vec![edge.clone()]));
        ctrl_box(cx, a, b);
        assert_eq!(selection(cx), (vec![part], vec![edge.clone()]), "the edge stays");
    }
    for (a, b) in [(lo, hi), (hi, lo), empty] {
        cx.update(|cx| view.update(cx, |v, _| {
            v.clear_selection();
            v.selected_mate = Some(mate);
        }));
        ctrl_box(cx, a, b);
        assert_eq!((cx.update(|cx| view.read(cx).selected_mate), selection(cx)), (Some(mate), Default::default()), "the mate stays, nothing added");
    }
    for ((a, b), left) in [(empty, 1), ((lo, hi), 0), ((hi, lo), 0)] {
        cx.update(|cx| view.update(cx, |v, _| {
            v.clear_selection();
            v.selected = vec![part];
        }));
        ctrl_box(cx, a, b);
        assert_eq!(selection(cx).0.len(), left, "the part");
    }
}

/// Live hm1224-asm-box3 (s140-146, two takes): Escape while a box round both parts is held takes the box away, and the
/// release selects nothing.
#[gpui::test]
fn escape_while_a_box_is_held_selects_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "box-escape");
    let boxes = ["Part 1 <1>", "Part 2 <1>"].map(|n| screen_box(cx, &view, n));
    let (lo, hi) = (boxes[0].0.min(boxes[1].0) - DVec2::splat(20.0), boxes[0].1.max(boxes[1].1) + DVec2::splat(20.0));
    for escape in [false, true] {
        drag_with(cx, window, &view, lo, hi, Modifiers::default(), |cx| {
            if escape {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
            }
            assert_eq!(cx.update(|cx| view.read(cx).viewport.read(cx).box_drag()), !escape);
        });
        settle(cx, window, &view);
        let picked = cx.update(|cx| view.update(cx, |v, _| std::mem::take(&mut v.selected).len()));
        assert_eq!(picked, if escape { 0 } else { 2 }, "Escape {escape}");
    }
}

/// Live sel-gestures-1122 (assembly): a click on a selected face keeps it selected, a Shift+click too (no toggle).
#[gpui::test]
fn a_click_on_a_selected_face_keeps_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "no-toggle");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let on = (lo + hi) * 0.5;
    move_to(cx, window, &view, on);
    wait_until(cx, window, &view, |v, _| v.hover.as_ref().is_some_and(|t| t.kind == crate::scene_builder::PickKind::Face));
    let w = at_window(cx, &view, on);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.ui.entity_sel.is_empty());
    let picked = cx.update(|cx| view.read(cx).ui.entity_sel.clone());
    assert_eq!(picked.len(), 1, "the face selected");
    // (Apart: two clicks within 500 ms are a double click, which clears.)
    for (keys, what) in [(Modifiers::default(), "a click"), (Modifiers { shift: true, ..Default::default() }, "a Shift+click")] {
        cx.update(|cx| view.update(cx, |v, _| v.ui.last_click = None));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, keys);
        settle(cx, window, &view);
        assert_eq!(cx.update(|cx| view.read(cx).ui.entity_sel.clone()), picked, "{what} on the selected face keeps it");
    }
}

/// Live feel cov-1120 A1 (qa FEEL-ASM-DRAG-DEAD-ZONE): a free instance pressed and dragged through the pointer's real
/// moves follows the whole move from the press, no dead zone (ours lost 2 px: 148 of 150).
#[gpui::test]
fn a_dragged_free_instance_takes_the_whole_move_from_the_press(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "drag-delta", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let centre = |cx: &mut TestAppContext| {
        let (lo, hi) = screen_box(cx, &view, "Part 2 <1>");
        (lo + hi) * 0.5
    };
    let from = centre(cx);
    drag(cx, window, &view, from, from + DVec2::new(100.0, 0.0));
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    let moved = centre(cx) - from;
    assert!((moved - DVec2::new(100.0, 0.0)).length() < 0.5, "a 100 px drag moves the part 100 px: {moved:?}");
}

/// Live hm1224-asm-ctrlbox2 s23 (two takes alike): a part with a Parallel mate to a fixed one goes with the pointer, not turned.
#[gpui::test]
fn a_dragged_part_with_a_parallel_mate_goes_with_the_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "drag-parallel", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 2 <1>"), top(ctx, "Part 1 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "parallel", "a": { "instance": "Part 2 <1>", "entity": a }, "b": { "instance": "Part 1 <1>", "entity": b } }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let centre = |cx: &mut TestAppContext| {
        let (lo, hi) = screen_box(cx, &view, "Part 2 <1>");
        (lo + hi) * 0.5
    };
    let from = centre(cx);
    let press = from + DVec2::new(12.0, 9.0);
    drag(cx, window, &view, press, press + DVec2::new(100.0, 20.0));
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    let moved = centre(cx) - from;
    assert!((moved - DVec2::new(100.0, 20.0)).length() < 1.0, "the part moves with the pointer: {moved:?}");
}

/// Live asm42-pattern-mated-seed s40: a pattern's copy dragged turns its seed about the seed's Revolute mate, and the copy
/// with it, the pattern's distance away.
#[gpui::test]
fn a_patterns_copy_dragged_turns_its_mated_seed_along(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "drag-copy", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        let face = |ctx: &mut Ctx, i: &str, n: [i32; 3]| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": n }))["faces"][0]["id"].clone();
        let (a, b, x) = (face(ctx, "Part 2 <1>", [0, 0, 1]), face(ctx, "Part 1 <1>", [0, 0, 1]), face(ctx, "Part 1 <1>", [1, 0, 0]));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 2 <1>", "entity": a }, "b": { "instance": "Part 1 <1>", "entity": b } }));
        call(ctx, "assembly_pattern", json!({ "kind": "linear", "seeds": ["Part 2 <1>"], "direction": { "instance": "Part 1 <1>", "entity": x }, "distance": "70 mm", "count": 2 }));
    });
    let (window, view) = open_from_top(cx, &path, 3);
    let placed = |cx: &mut TestAppContext, name: &str| {
        cx.update(|cx| {
            let v = view.read(cx);
            let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id;
            v.result.occurrences.iter().find(|o| o.top() == id).unwrap().transform
        })
    };
    let centre = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        ((lo + hi) * 0.5, hi - lo)
    };
    let (seed, copy) = (placed(cx, "Part 2 <1>"), placed(cx, "Part 2 <2>"));
    let step = copy.w_axis - seed.w_axis;
    assert!((step.truncate() - glam::DVec3::new(0.07, 0.0, 0.0)).length() < 1e-9, "the copy stands 70 mm to the right: {step:?}");
    let ((at, size), (seed_at, _)) = (centre(cx, "Part 2 <2>"), centre(cx, "Part 2 <1>"));
    let arm = size.x * 0.4;
    drag(cx, window, &view, at + DVec2::new(arm, 0.0), at + DVec2::new(0.0, -arm));
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    settle(cx, window, &view);
    let (turned, followed) = (placed(cx, "Part 2 <1>"), placed(cx, "Part 2 <2>"));
    let angle = |m: glam::DMat4| m.x_axis.y.atan2(m.x_axis.x).to_degrees();
    assert!((angle(followed) - angle(copy) - 90.0).abs() < 2.0, "a quarter turn with the pointer: {} to {}", angle(copy), angle(followed));
    assert!((followed.x_axis - turned.x_axis).length() < 1e-6 && (followed.w_axis - turned.w_axis - step).length() < 1e-9, "seed and copy turn alike, 70 mm apart: {turned:?} {followed:?}");
    assert!((centre(cx, "Part 2 <2>").0 - at).length() < 1.0 && (centre(cx, "Part 2 <1>").0 - seed_at).length() < 1.0, "each about its own middle");
}

/// Live hm1224-asm-multidrag: a free part dragged takes the other selected parts along by the same move, itself selected
/// or not (s36, s53), in one undo step; a selected fixed one stays (s9).
#[gpui::test]
fn a_dragged_part_takes_the_other_selected_parts_along(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "drag-several", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let centre = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        (lo + hi) * 0.5
    };
    let id = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id);
    let (one, two) = (id(cx, "Part 1 <1>"), id(cx, "Part 2 <1>"));
    let by = DVec2::new(90.0, -20.0);
    let moves = |cx: &mut TestAppContext, selected: Vec<InstanceId>, dragged: InstanceId| {
        cx.update(|cx| view.update(cx, |v, _| v.selected = selected.clone()));
        let (a, b) = (centre(cx, "Part 1 <1>"), centre(cx, "Part 2 <1>"));
        let from = if dragged == one { a } else { b };
        drag(cx, window, &view, from, from + by);
        wait_until(cx, window, &view, |v, _| v.drag.is_none());
        settle(cx, window, &view);
        assert_eq!(cx.update(|cx| view.read(cx).selected.clone()), selected, "the selection stays");
        (centre(cx, "Part 1 <1>") - a, centre(cx, "Part 2 <1>") - b)
    };
    let near = |m: DVec2, to: DVec2| (m - to).length() < 0.5;
    for (selected, dragged) in [(vec![one], two), (vec![one, two], two), (vec![one, two], one)] {
        let (a0, b0) = (centre(cx, "Part 1 <1>"), centre(cx, "Part 2 <1>"));
        let (a, b) = moves(cx, selected.clone(), dragged);
        assert!(near(a, by) && near(b, by), "{selected:?}: Part 1 by {a:?}, Part 2 by {b:?}");
        cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
        settle(cx, window, &view);
        assert!(near(centre(cx, "Part 1 <1>"), a0) && near(centre(cx, "Part 2 <1>"), b0), "one undo puts both back");
    }
    cx.update(|cx| view.update(cx, |v, cx| v.edit("Fix", cx, |a| a.instances.iter_mut().filter(|i| i.id == one).for_each(|i| i.fixed = true))));
    settle(cx, window, &view);
    for (selected, dragged) in [(vec![one], two), (vec![one, two], two), (vec![one, two], one), (vec![two], one)] {
        let (a, b) = moves(cx, selected.clone(), dragged);
        assert!(near(a, DVec2::ZERO) && near(b, by), "{selected:?}, {dragged:?} dragged: the fixed part stays: {a:?}, {b:?}");
        cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
        settle(cx, window, &view);
    }
    let (a, b) = moves(cx, vec![one], one);
    assert!(near(a, DVec2::ZERO) && near(b, DVec2::ZERO), "a fixed part dragged alone moves nothing: {a:?}, {b:?}");
}

/// Live hm1224-asm-emptydrag2: with a free part selected, by a face or its row, a drag from empty canvas moves it, plain
/// or with Shift, in one undo step (s14, s26), also with the fixed part selected too (s95); Escape while held changes
/// nothing (s47). Ctrl draws a box instead (s38). A fixed part alone selected (s79): no box, nothing moves.
#[gpui::test]
fn a_drag_from_empty_canvas_moves_the_selected_free_part(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "empty-drag", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let centre = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        (lo + hi) * 0.5
    };
    let id = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id);
    let (fixed, free) = (id(cx, "Part 1 <1>"), id(cx, "Part 2 <1>"));
    let on_free = centre(cx, "Part 2 <1>");
    move_to(cx, window, &view, on_free);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    let w = at_window(cx, &view, on_free);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.ui.entity_sel.is_empty());
    settle(cx, window, &view);
    let (empty, by) = (DVec2::new(30.0, 30.0), DVec2::new(60.0, 40.0));
    let (shift, ctrl) = (Modifiers { shift: true, ..Default::default() }, Modifiers { control: true, ..Default::default() });
    let cases = [
        ("its face", None, Modifiers::default(), false, by),
        ("its face, Shift", None, shift, false, by),
        ("its face, Escape", None, Modifiers::default(), true, by),
        ("its face, Ctrl", None, ctrl, false, DVec2::ZERO),
        ("its row", Some(vec![free]), Modifiers::default(), false, by),
        ("both", Some(vec![fixed, free]), Modifiers::default(), false, by),
        ("the fixed one", Some(vec![fixed]), Modifiers::default(), false, DVec2::ZERO),
        ("the fixed one, Shift", Some(vec![fixed]), shift, false, DVec2::ZERO),
    ];
    for (what, select, keys, escape, moved) in cases {
        if let Some(ids) = select {
            cx.update(|cx| view.update(cx, |v, _| {
                v.selected = ids;
                v.ui.entity_sel.clear();
            }));
        }
        let state = |cx: &mut TestAppContext| cx.update(|cx| {
            let v = view.read(cx);
            (v.selected.clone(), v.ui.entity_sel.len(), v.doc.read(cx).session.undo_len())
        });
        let before = (centre(cx, "Part 1 <1>"), centre(cx, "Part 2 <1>"), state(cx));
        drag_with(cx, window, &view, empty, empty + by, keys, |cx| {
            if escape {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
                frames(cx, window, &view);
            }
            let boxed = cx.update(|cx| view.read(cx).viewport.read(cx).box_drag());
            assert_eq!(boxed, keys.control, "{what}: a box while held");
        });
        wait_until(cx, window, &view, |v, _| v.drag.is_none());
        settle(cx, window, &view);
        let after = (centre(cx, "Part 1 <1>"), centre(cx, "Part 2 <1>"), state(cx));
        assert!((after.0 - before.0).length() < 0.5, "{what}: the fixed part stays");
        assert!((after.1 - before.1 - moved).length() < 0.5, "{what}: the free part by {:?}, not {moved:?}", after.1 - before.1);
        assert_eq!((&after.2.0, after.2.1), (&before.2.0, before.2.1), "{what}: the selection stays");
        let steps = usize::from(moved != DVec2::ZERO);
        assert_eq!(after.2.2, before.2.2 + steps, "{what}: undo steps");
        if steps == 1 {
            cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
            settle(cx, window, &view);
            assert!((centre(cx, "Part 2 <1>") - before.1).length() < 0.5, "{what}: one undo puts it back");
        }
    }
}

/// Live behaviours "feel (3D): assembly" (qa FEEL-ASM-DRAG-LIT, feel/3d-asm/free-during-drag.png): a free part dragged by
/// its face shows no hover look for the whole drag; after the release the face under the pointer lights again.
#[gpui::test]
fn a_dragged_part_shows_no_hover_until_released(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "drag-unlit", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let (lo, hi) = screen_box(cx, &view, "Part 2 <1>");
    let from = (lo + hi) * 0.5;
    let lit = |cx: &mut TestAppContext| cx.update(|cx| {
        let scene = view.read(cx).viewport.read(cx).scene();
        scene.hover_outline
    });
    // Two steps, one undone: Undo and Redo both on.
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            for k in 3..5 {
                v.edit("Rename", cx, |a| a.instances[1].name = format!("Part {k}"));
            }
        });
        view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx));
        assert_eq!(view.read(cx).history_state(cx), (true, true));
    });
    settle(cx, window, &view);
    move_to(cx, window, &view, from);
    assert!(lit(cx), "the face under the pointer lit before the press");
    let w = at_window(cx, &view, from);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(w, MouseButton::Left, Modifiers::default());
    for k in 1..=6 {
        let p = at_window(cx, &view, from + DVec2::new(10.0 * f64::from(k), 0.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::default());
        frames(cx, window, &view);
    }
    assert!(cx.update(|cx| view.read(cx).drag.as_ref().is_some_and(|d| d.started)), "dragging");
    assert!(!lit(cx), "nothing lit while the part is dragged");
    assert_eq!(cx.update(|cx| view.read(cx).history_state(cx)), (false, false), "greyed while dragging (live asm/drag-feel-1122, hm1224-asm-multidrag s53)");
    let w = at_window(cx, &view, from + DVec2::new(60.0, 0.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(w, MouseButton::Left, Modifiers::default());
    settle(cx, window, &view);
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    settle(cx, window, &view);
    assert!(lit(cx), "released: the face under the pointer lights again");
    assert!(cx.update(|cx| view.read(cx).history_state(cx).0), "Undo back on the release (the move's step)");
}

/// Live asm/drag-feel-1122 (BaseR): a fixed part dragged never moves; a ground glyph lies on its face where the drag
/// started, facing the viewer, along the face's x, and stays there while the pointer goes on; it goes with the release.
#[gpui::test]
fn a_dragged_fixed_part_shows_the_ground_glyph_where_the_drag_started(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "drag-fixed", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    // Isometric, where the face's x and the screen's differ: the glyph follows the face.
    let from = cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
                vp.project(glam::DVec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, hi.z)).unwrap()
            })
        })
    })
    .unwrap();
    frames(cx, window, &view);
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    move_to(cx, window, &view, from);
    let w = at_window(cx, &view, from);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(w, MouseButton::Left, Modifiers::default());
    let mut first = None;
    for k in 1..=6 {
        let p = at_window(cx, &view, from + DVec2::new(10.0 * f64::from(k), 0.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::default());
        frames(cx, window, &view);
        if first.is_none() {
            first = cx.update(|cx| view.read(cx).ui.ground);
        }
    }
    let first = first.expect("the ground glyph shown");
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.ui.ground, Some(first), "it stays where the drag started");
        assert!(first.z().dot(glam::DVec3::Z) > 0.999, "lying on the top face, facing the viewer: {:?}", first.z());
        assert!(first.x().dot(glam::DVec3::X) > 0.999, "its long side along the face's own x, not the screen's: {:?}", first.x());
        let at = v.viewport.read(cx).project(first.origin).unwrap();
        assert!((at.y - from.y).abs() <= 1.0 && at.x > from.x && at.x <= from.x + 60.0, "on the face under the pointer: {at:?} for {from:?}");
    });
    // Its edges smooth as live's (qa FEEL-ASM-FIXED-GLYPH-AA): where the dark hatch strokes meet the white box, the
    // pixels take many shares of the two (in linear light), not multisampling's few steps.
    let (px, _) = frame_pixels(cx, window, &view);
    let lin = |v: u8| {
        let c = f64::from(v) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let (white, dark) = (1.0, lin(0x33));
    let mut levels = std::collections::BTreeMap::<i64, usize>::new();
    for c in px.as_chunks::<4>().0 {
        let l: Vec<f64> = c[..3].iter().map(|&v| lin(v)).collect();
        let t = (white - l[1]) / (white - dark);
        if t > 0.03 && t < 0.97 && l.iter().all(|&v| (v - (white - t * (white - dark))).abs() <= 0.01) {
            *levels.entry((t * 32.0).round() as i64).or_default() += 1;
        }
    }
    let many = levels.values().filter(|&&n| n >= 5).count();
    assert!(many >= 20, "{many} shares of white and dark at the glyph's edges (multisampling alone gives a few) (31 levels; without, 6): {levels:?}");
    let w = at_window(cx, &view, from + DVec2::new(60.0, 0.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(w, MouseButton::Left, Modifiers::default());
    settle(cx, window, &view);
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    assert_eq!(cx.update(|cx| view.read(cx).ui.ground), None, "gone with the release");
    let (lo2, hi2) = screen_box(cx, &view, "Part 1 <1>");
    assert!(((lo2 + hi2) * 0.5 - (lo + hi) * 0.5).length() < 0.5, "the fixed part never moves");
}

/// live2 asm-feel (3b): in a subassembly, hovering one part outlines only that part (the pre-selection is its face with
/// a two-level path) and a click selects that part's face inside the sub, the collapsed sub's row grey (related).
#[gpui::test]
fn a_part_inside_a_subassembly_hovers_and_is_taken_alone(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "a_part_inside_a_subassembly_hovers_and_is_taken_alone", crate::theme::set_dark) {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "sub-part", |ctx| {
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": "Sub" }));
        call(ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Sub" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    // Part 1's top face, in the middle of its image.
    let (centre, sub, part1) = cx.update(|cx| {
        let v = view.read(cx);
        let o = v.result.occurrences.iter().min_by(|a, b| {
            let x = |o: &noshape_model::assembly::eval::PartOccurrence| o.mesh.positions.iter().map(|p| o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).x).fold(f64::MAX, f64::min);
            x(a).total_cmp(&x(b))
        }).unwrap();
        let (mut lo, mut hi) = (glam::DVec3::splat(f64::MAX), glam::DVec3::splat(f64::MIN));
        for p in &o.mesh.positions {
            let w = o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
            (lo, hi) = (lo.min(w), hi.max(w));
        }
        let c = v.viewport.read(cx).project(glam::DVec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, hi.z)).unwrap();
        (c, o.top(), o.path.clone())
    });
    assert_eq!(part1.len(), 2, "a part inside the sub: a two-level path");
    move_to(cx, window, &view, centre);
    cx.update(|cx| {
        let v = view.read(cx);
        let h = v.hover.as_ref().expect("the face under the pointer");
        assert_eq!((h.kind, &h.path), (crate::scene_builder::PickKind::Face, &part1), "the pre-selection: that part's face, its two-level path");
        // asm-feel2 (c): the face's edges in the hover colour and that part's silhouette in #FFC20E, nothing filled.
        let scene = v.viewport.read(cx).scene();
        assert!(scene.hover_outline && scene.hover_outline_rgb == Some([0xff, 0xc2, 0x0e]), "the part's silhouette band, #FFC20E");
        let built = v.built.as_ref().unwrap();
        let outlined: Vec<u32> = (1..scene.states.len() as u32).filter(|id| scene.states[*id as usize] & noshape_render::state::OUTLINE != 0).collect();
        assert!(!outlined.is_empty() && outlined.iter().all(|id| built.picks.get(*id).is_some_and(|t| t.path == part1)), "only that part outlined");
    });
    let w = at_window(cx, &view, centre);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.ui.entity_sel.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>(), vec![part1.clone()], "the click takes that part's face alone");
        assert_eq!(v.selected, vec![sub], "its sub in the selection");
        assert!(v.picked_inside(sub) && v.related_instances(cx).contains(&sub), "the sub's row related (grey), not selected");
    });
}

/// Dispatches `action` to the focused assembly view, as its key does.
fn press(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, action: impl gpui_kit::Action) {
    let action: Box<dyn gpui_kit::Action> = Box::new(action);
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
        w.dispatch_action(action, cx);
    })
    .unwrap();
    frames(cx, window, view);
}

/// live everyday-1125: a part copied in a Part Studio ("Copy Part 1") and Ctrl+V in an assembly inserts it at once,
/// no dialog, unfixed, under the pointer; one undo removes it.
#[gpui::test]
fn a_copied_part_pastes_under_the_pointer(cx: &mut TestAppContext) {
    use crate::actions::*;
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "paste-part-1125");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let names: Vec<String> = cx.update(|cx| view.read(cx).assembly(cx).map(|a| a.instances.iter().map(|i| i.name.clone()).collect()).unwrap_or_default());
    let left = names.iter().map(|n| screen_box(cx, &view, n).0.x).fold(lo.x, f64::min);
    let at = DVec2::new((left - 120.0).max(40.0), (lo.y + hi.y) * 0.5);
    move_to(cx, window, &view, at);
    let clip = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.catalog.studios.iter().find(|s| !s.parts.is_empty()).expect("a Part Studio with parts");
        serde_json::json!({ "noshape_part": { "tab": s.tab.to_string(), "body": s.parts[0].0 } }).to_string()
    });
    cx.update(|cx| cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(clip)));
    let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).map_or(0, |a| a.instances.len()));
    let before = count(cx);
    press(cx, window, &view, Paste);
    assert_eq!(count(cx), before + 1, "the part is in");
    let (name, fixed) = cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.placing.is_none(), "dropped at once");
        let i = v.assembly(cx).and_then(|a| a.instances.last()).unwrap();
        (i.name.clone(), i.fixed)
    });
    assert!(!fixed, "not fixed");
    let (clo, chi) = screen_box(cx, &view, &name);
    assert!(clo.x <= at.x && at.x <= chi.x && clo.y <= at.y && at.y <= chi.y, "under the pointer: {clo:?}..{chi:?} around {at:?}");
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    frames(cx, window, &view);
    assert_eq!(count(cx), before, "one undo removes it");
}

/// live2 shortcuts-1118 (keys pressed in live and ours): Shift+R's bar, W's prompt (Esc ends both mode and prompt),
/// N normal to the selected face, Shift+P hides the origin (and keeps it hidden), Ctrl+C without a toast, Ctrl+V's copy
/// at the pointer, unselected and staying there (live2 paste-1119; one undo removes it), Shift+S keeps the selection with
/// no banner, Shift+I takes the selection away.
#[gpui::test]
fn the_assembly_keys_act_as_live(cx: &mut TestAppContext) {
    use crate::actions::*;
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "keys-1118");
    press(cx, window, &view, ViewHighQuality);
    assert!(cx.update(|cx| view.read(cx).ui.high_quality), "Shift+R: viewing in high quality (its bar)");
    press(cx, window, &view, ViewHighQuality);
    press(cx, window, &view, ZoomWindow);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.viewport.read(cx).zoom_window, "W arms the zoom window");
        assert_eq!(v.message.as_ref().map(|(e, m)| (*e, m.as_str())), Some((false, "Drag to create zoom bounding box.")), "W's blue prompt");
    });
    press(cx, window, &view, Cancel);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(!v.viewport.read(cx).zoom_window && v.message.is_none(), "Esc ends the mode and its prompt");
    });
    // N: the view turns normal to Part 1's -Y face, selected.
    let found = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let o = v.result.occurrences.iter().find(|o| v.assembly(cx).and_then(|a| a.instance(o.top())).is_some_and(|i| i.name == "Part 1 <1>")).unwrap();
            let (path, faces) = (o.path.clone(), o.face_refs.clone());
            faces.into_iter().any(|r| {
                v.ui.entity_sel = vec![(path.clone(), r)];
                v.selected_face_normal(cx).is_some_and(|(f, _)| f.y > 0.99)
            })
        })
    });
    assert!(found, "Part 1's -Y face");
    press(cx, window, &view, ViewNormal);
    for _ in 0..40 {
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        frames(cx, window, &view);
    }
    let fwd = cx.update(|cx| view.read(cx).viewport.read(cx).camera.forward());
    assert!(fwd.y > 0.999, "N: normal to the face (forward {fwd:?})");
    // Shift+P hides the origin; a second press keeps it hidden.
    press(cx, window, &view, HideConstruction);
    press(cx, window, &view, HideConstruction);
    assert!(cx.update(|cx| view.read(cx).ui.origin_hidden), "Shift+P hides the origin");
    // Ctrl+C: no toast; Ctrl+V: the copy at the pointer, not selected, dropped there at once.
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    move_to(cx, window, &view, (lo + hi) * 0.5);
    let part1 = cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 1 <1>")).unwrap().id);
    cx.update(|cx| view.update(cx, |v, _| v.selected = vec![part1]));
    press(cx, window, &view, Copy);
    assert!(cx.update(|cx| view.read(cx).message.is_none()), "Ctrl+C shows no toast");
    let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).map_or(0, |a| a.instances.len()));
    let before = count(cx);
    press(cx, window, &view, Paste);
    assert_eq!(count(cx), before + 1, "the copy is in");
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.placing.is_none(), "dropped at once: it doesn't follow the pointer");
        let copy = v.assembly(cx).and_then(|a| a.instances.last()).unwrap().id;
        assert!(!v.selected.contains(&copy), "the copy isn't selected");
    });
    let (clo, chi) = screen_box(cx, &view, &cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.last()).unwrap().name.clone()));
    let at = (lo + hi) * 0.5;
    assert!(clo.x <= at.x && at.x <= chi.x && clo.y <= at.y && at.y <= chi.y, "under the pointer: {clo:?}..{chi:?} around {at:?}");
    // (Undo is the workspace's: the document's.)
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    frames(cx, window, &view);
    assert_eq!(count(cx), before, "one undo removes it");
    // Shift+S: snap mode on, the selection kept, no message.
    cx.update(|cx| view.update(cx, |v, _| v.selected = vec![part1]));
    press(cx, window, &view, ToggleSnapMode);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.snap.is_some() && v.selected == vec![part1] && v.message.is_none(), "Shift+S keeps the selection, no message");
    });
    press(cx, window, &view, ToggleSnapMode);
    // Shift+I: the dialog, the selection gone.
    press(cx, window, &view, IsolateSelected);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.isolate.is_some() && v.selected.is_empty() && v.ui.entity_sel.is_empty(), "Shift+I isolates and clears the selection");
    });
}

/// live2 shortcuts-1118 (H): Show mates mode shows the hovered instance's mates' glyphs, hidden ones too.
#[gpui::test]
fn show_mates_mode_shows_the_hovered_instances_mates(cx: &mut TestAppContext) {
    use crate::actions::*;
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "keys-1118-h");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let id = v.result.mates[0].id;
            v.set_mates_hidden(vec![id], true, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, &view, |v, _| v.ui.overlay_mates.is_empty());
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    move_to(cx, window, &view, (lo + hi) * 0.5);
    assert!(cx.update(|cx| view.read(cx).ui.overlay_mates.is_empty()), "hidden: no glyph");
    press(cx, window, &view, ToggleShowMatesMode);
    wait_until(cx, window, &view, |v, _| !v.ui.overlay_mates.is_empty());
    assert!(cx.update(|cx| !view.read(cx).ui.overlay_mates.is_empty()), "H: the hovered part's mate glyph shows");
}

/// A mate row's double-click opens the mate's edit dialog; a single click only selects it (interaction-feel "Mate row
/// double-click").
#[gpui::test]
fn a_mate_rows_double_click_edits_the_mate(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "mate-dblclick");
    let id = cx.update(|cx| view.read(cx).result.mates[0].id);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let at = vcx.debug_bounds("mate-row Fastened 1").expect("Fastened 1's row").center();
    vcx.simulate_click(at, Modifiers::default());
    draw(cx, window);
    cx.update(|cx| assert!(view.read(cx).mate.is_none() && view.read(cx).selected_mate == Some(id), "a click selects it, no dialog"));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for count in [1, 2] {
        vcx.simulate_event(gpui_kit::MouseDownEvent { position: at, modifiers: Modifiers::default(), button: gpui_kit::MouseButton::Left, click_count: count, first_mouse: false });
        vcx.simulate_event(gpui_kit::MouseUpEvent { position: at, modifiers: Modifiers::default(), button: gpui_kit::MouseButton::Left, click_count: count });
    }
    draw(cx, window);
    cx.update(|cx| assert_eq!(view.read(cx).mate.as_ref().and_then(|m| m.editing), Some(id), "a double-click opens Fastened 1's dialog"));
}

/// Live asm418-two-rows-menu s9: a clicked mate row shows its flyout again by the still pointer.
#[gpui::test]
fn a_clicked_mate_row_shows_its_flyout_again(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "mate-flyout-after-click");
    draw(cx, window);
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-row Fastened 1").expect("Fastened 1's row").center();
    let wait = |cx: &mut TestAppContext| {
        for _ in 0..40 {
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            draw(cx, window);
        }
        crate::ui_script::shown_tooltip()
    };
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
    let tip = wait(cx);
    assert!(tip.is_some(), "the row's flyout by the pointer");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    crate::ui_script::clear_tooltip();
    assert_eq!(wait(cx), tip, "again after the click");
    cx.update(|cx| assert!(view.read(cx).selected_mate.is_some(), "the click selected the mate"));
}

/// A right-click menu has nothing drawn over it: the row's flyout goes as the menu opens and stays away while it's open.
#[gpui::test]
fn no_tooltip_stands_over_a_right_click_menu(cx: &mut TestAppContext) {
    let (window, _view) = mated_blocks(cx, "mate-flyout-under-menu");
    draw(cx, window);
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-row Fastened 1").expect("Fastened 1's row").center();
    let shown = |cx: &mut TestAppContext| {
        for _ in 0..40 {
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            draw(cx, window);
        }
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-flyout").is_some()
    };
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
    assert!(shown(cx), "the row's flyout by the pointer");
    let mut w = gpui_kit::VisualTestContext::from_window(window, cx);
    w.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    w.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    let over = shown(cx);
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "the row's menu open");
    assert!(!over, "no flyout over the menu");
}

/// Live hm1227-rowmenu-asm s120 and -rowmenu-asmtwo s19: Part 2's menu covers Fastened 1's row, and a right click there
/// only closes it; the next opens the mate's. Beside the menu it opens the other row's at once (s55).
#[gpui::test]
fn a_right_click_on_an_open_menu_only_closes_it(cx: &mut TestAppContext) {
    let (window, _view) = mated_blocks(cx, "right-click-on-menu");
    draw(cx, window);
    let row = |cx: &mut TestAppContext, name: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(name).unwrap_or_else(|| panic!("no {name}"));
    let press = |cx: &mut TestAppContext, at: Point<gpui_kit::Pixels>| {
        let mut w = gpui_kit::VisualTestContext::from_window(window, cx);
        w.simulate_mouse_move(at, None, Modifiers::default());
        w.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        w.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        draw(cx, window);
        cx.update(|cx| if crate::os_menu::is_open(cx) { crate::os_menu::open_labels(cx) } else { Vec::new() })
    };
    let (one, two, mate) = (row(cx, "inst-row Part 1 <1>"), row(cx, "inst-row Part 2 <1>"), row(cx, "mate-row Fastened 1"));
    let x = two.left() + px(60.);
    let part = press(cx, gpui_kit::point(x, two.center().y));
    assert!(part.iter().any(|l| l == "Zoom to selection"), "Part 2's menu: {part:?}");
    let on_menu = gpui_kit::point(x + px(19.), mate.center().y);
    assert_eq!(press(cx, on_menu), Vec::<String>::new(), "a right click on the menu closes it");
    let mates = press(cx, on_menu);
    assert!(!mates.is_empty() && mates != part, "the next one opens the mate's: {mates:?}");
    let first = press(cx, gpui_kit::point(x, one.center().y));
    assert!(first.iter().any(|l| l == "Zoom to selection"), "beside the mate's menu, Part 1's opens at once: {first:?}");
    let below = press(cx, gpui_kit::point(x, two.center().y));
    assert!(below.iter().any(|l| l == "Zoom to selection"), "the row right below, at the menu's edge, too: {below:?}");
}

/// Live hm1227-rowmenu-asm s27: the pointer resting on the Origin row shows "Origin", as an instance's row its name.
#[gpui::test]
fn the_origin_row_has_a_tooltip(cx: &mut TestAppContext) {
    let (window, _view) = mated_blocks(cx, "origin-row-tip");
    draw(cx, window);
    let mut w = gpui_kit::VisualTestContext::from_window(window, cx);
    let at = w.debug_bounds("asm-origin-row").expect("the Origin row").center();
    w.simulate_mouse_move(at, None, Modifiers::default());
    for _ in 0..40 {
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-flyout").is_some(), "its tooltip");
}

/// Live hm1226-asm-bomrows4 t1 s1: an empty assembly opens 3252.98 mm high about the origin.
#[gpui::test]
fn an_empty_assembly_opens_as_wide_as_live(cx: &mut TestAppContext) {
    let path = document(cx, "empty-view", |_| ());
    let (window, view) = open_tab(cx, &path, "Assembly 1", false, |v| v.result.occurrences.is_empty());
    draw(cx, window);
    let camera = cx.update(|cx| view.read(cx).viewport.read(cx).camera);
    let height = 2e3 * camera.distance * (camera.fov_y * 0.5).tan();
    assert!((height - 3252.98).abs() < 0.01 && camera.target.length() < 1e-9, "{height} mm high about {:?}", camera.target);
}

/// qa FEEL-GEAR-DIALOG-MATES-LOOK (live wf25 step 28): a relation dialog's mates show as a shown mate's: their parts lit
/// and their connector triads; nothing once the field is emptied.
#[gpui::test]
fn a_relation_dialogs_mates_light_their_parts(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "relation-mates");
    let id = cx.update(|cx| view.read(cx).result.mates[0].id);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let a = v.assembly(cx).unwrap();
        let mut names: Vec<String> = a.instances.iter().filter(|i| built.picks.faces_of(i.id).iter().any(|f| scene.states[*f as usize] & noshape_render::state::ACCENT != 0)).map(|i| i.name.clone()).collect();
        names.sort();
        names
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selected_mate = None;
        v.open_relation(noshape_model::assembly::RelationType::Gear, None, w, cx);
        v.pick_relation_mate(id, cx);
    }))
    .unwrap();
    draw(cx, window);
    assert_eq!(lit(cx), vec!["Part 1 <1>".to_string(), "Part 2 <1>".to_string()], "the Mates field's mate: both its parts lit");
    cx.update(|cx| view.update(cx, |v, cx| v.pick_relation_mate(id, cx)));
    draw(cx, window);
    assert!(lit(cx).is_empty(), "the field emptied: nothing lit");
}

/// Live asm42-gear-delete-mate s42: a relation dialog's mate pick is an Undo step; Undo takes it back.
#[gpui::test]
fn a_relation_dialogs_mate_pick_is_an_undo_step(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "relation-pick-undo");
    let id = cx.update(|cx| view.read(cx).result.mates[0].id);
    let undo = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["undo"]["undo"].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selected_mate = None;
        v.open_relation(noshape_model::assembly::RelationType::Gear, None, w, cx);
    }))
    .unwrap();
    assert_eq!(undo(cx), false, "a new dialog: nothing to undo");
    cx.update(|cx| view.update(cx, |v, cx| v.pick_relation_mate(id, cx)));
    assert_eq!(undo(cx), true, "the pick");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| assert!(v.relation_undo(false, w, cx)))).unwrap();
    assert_eq!(cx.update(|cx| view.read(cx).relation.as_ref().map(|r| r.a)), Some(None), "undone: the field empty again");
}

/// Live asm42-rack-typed s52: Enter in a Screw's Distance per revolution applies "20", writes it "20 mm" and selects it
/// all; the dialog stays open.
#[gpui::test]
fn enter_in_a_relations_distance_writes_its_unit_and_selects_it(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "relation-enter");
    let id = cx.update(|cx| view.read(cx).result.mates[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selected_mate = None;
        v.open_relation(noshape_model::assembly::RelationType::Screw, None, w, cx);
        v.pick_relation_mate(id, cx);
    }))
    .unwrap();
    let ratio = cx.update(|cx| view.read(cx).relation.as_ref().expect("the Screw dialog").ratio.clone());
    cx.update_window(window, |_, w, cx| ratio.update(cx, |s, cx| s.set_value("20", w, cx))).unwrap();
    cx.update(|cx| ratio.update(cx, |_, cx| cx.emit(gpui_kit::component::input::InputEvent::PressEnter { secondary: false, shift: false })));
    let got = cx.update(|cx| {
        let s = ratio.read(cx);
        (s.value().to_string(), s.selected_range(), view.read(cx).relation.as_ref().map(|r| r.ratio_applied.clone()))
    });
    assert_eq!(got, ("20 mm".to_string(), 0..5, Some("20 mm".to_string())), "(text, selection, applied)");
}

/// Live asm42-screw-typed s17: a Screw relation's dialog is complete with its one mate (title no longer red).
#[gpui::test]
fn a_screw_relations_dialog_is_complete_with_one_mate(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "screw-one-mate");
    let id = cx.update(|cx| view.read(cx).result.mates[0].id);
    let title = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["dialog"]["titleState"].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selected_mate = None;
        v.open_relation(noshape_model::assembly::RelationType::Screw, None, w, cx);
    }))
    .unwrap();
    assert_eq!(title(cx), "error", "no mate yet");
    cx.update(|cx| view.update(cx, |v, cx| v.pick_relation_mate(id, cx)));
    assert_eq!(title(cx), "ok", "its one mate");
}

/// Live asm43-gear-ratio1 s42: a Gear relation's first mate turns ✓ on; the title stays red until the second.
#[gpui::test]
fn a_gear_relations_ok_is_on_with_its_first_mate(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "gear-one-mate");
    let id = cx.update(|cx| view.read(cx).result.mates[0].id);
    let dialog = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).ui_state(cx)["dialog"].clone();
        (d["titleState"].clone(), d["ok"].clone())
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selected_mate = None;
        v.open_relation(noshape_model::assembly::RelationType::Gear, None, w, cx);
    }))
    .unwrap();
    assert_eq!(dialog(cx), ("error".into(), "disabled".into()), "no mate yet");
    cx.update(|cx| view.update(cx, |v, cx| v.pick_relation_mate(id, cx)));
    assert_eq!(dialog(cx), ("error".into(), "enabled".into()), "one of its two mates");
    let related = |cx: &mut TestAppContext| -> Vec<String> {
        cx.update(|cx| {
            let rows = view.read(cx).ui_state(cx)["features"]["rows"].as_array().cloned().unwrap_or_default();
            rows.iter().filter(|r| r["related"] == true).filter_map(|r| r["name"].as_str().map(String::from)).filter(|n| n.contains('<') || n.starts_with("Mate features")).collect()
        })
    };
    assert_eq!(related(cx), ["Part 1 <1>", "Part 2 <1>", "Mate features (2)"], "a new relation's mate relates its parts");
    // Live asm42-gear-reverse-edit s62, asm42-rack-drag-slider-reverse s67, asm42-screw-edit-reverse s37.
    cx.update(|cx| view.update(cx, |v, _| v.relation.as_mut().expect("the dialog").editing = Some(id)));
    assert_eq!(related(cx), ["Mate features (1)"], "an opened relation's mates relate no parts, and it adds no row of its own");
}

/// Interaction-feel "Mate row hover": a hovered mate row lights both its parts and shows its glyph after live's delay;
/// off the row both go after theirs (the flyout's rows: `a_mate_rows_flyout_shows_the_type_alone_until_a_parameter_is_set`).
#[gpui::test]
fn a_hovered_mate_row_lights_both_parts_and_its_glyph(cx: &mut TestAppContext) {
    hovered_mate_row(cx, "mate-row-hover", false);
}

// Live errors-1123 mates (*-fixed-vp): a failing mate's row hovered draws its glyph (red) and outlines its parts.
#[gpui::test]
fn a_hovered_failing_mate_row_draws_its_glyph(cx: &mut TestAppContext) {
    hovered_mate_row(cx, "mate-row-hover-fixed", true);
}

/// A mate row hovered: both parts outlined, not tinted (live: faces plain, edges #ffc685), and the mate's glyph.
fn hovered_mate_row(cx: &mut TestAppContext, name: &str, both_fixed: bool) {
    let (window, view) = mated_blocks_fixed(cx, name, both_fixed);
    if both_fixed {
        assert!(cx.update(|cx| !view.read(cx).result.mates[0].ok), "a mate between fixed instances fails");
    }
    cx.update(|cx| view.update(cx, |v, cx| {
        v.show_mates = false;
        v.refresh_scene(false, cx);
    }));
    draw(cx, window);
    let id = cx.update(|cx| view.read(cx).result.mates[0].id);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let a = v.assembly(cx).unwrap();
        let tinted = a.instances.iter().any(|i| built.picks.faces_of(i.id).iter().any(|f| scene.states[*f as usize] & noshape_render::state::ACCENT != 0));
        assert!(!tinted, "a mate row's parts are outlined, never tinted");
        let mut names: Vec<String> = a.instances.iter().filter(|i| built.picks.faces_of(i.id).iter().any(|f| scene.states[*f as usize] & noshape_render::state::OUTLINE != 0)).map(|i| i.name.clone()).collect();
        names.sort();
        (names, v.ui.overlay_mates.contains(&id))
    });
    assert_eq!(lit(cx), (vec![], false), "at rest, mates hidden: nothing lit, no glyph");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-row Fastened 1").expect("Fastened 1's row").center();
    // Live psui/asm-row-hover-delay-1201: the mate lights ~240 ms after the pointer arrives, goes ~200 ms after it leaves.
    let wait = |cx: &mut TestAppContext, ms: u64| {
        cx.executor().advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
        draw(cx, window);
    };
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
    wait(cx, 200);
    assert_eq!(lit(cx), (vec![], false), "200 ms on the row: not yet");
    wait(cx, 50);
    assert_eq!(lit(cx), (vec!["Part 1 <1>".to_string(), "Part 2 <1>".to_string()], true), "hovered: both parts and the glyph");
    let off = at_window(cx, &view, DVec2::new(20.0, 20.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(off, None, Modifiers::default());
    wait(cx, 150);
    assert!(lit(cx).1, "150 ms off the row: still lit");
    wait(cx, 60);
    assert_eq!(lit(cx), (vec![], false), "off the row: gone");
}

/// Interaction-feel "Esc / empty graphics" (assembly instance list): a part clicked in the graphics stays selected
/// through Esc; a click on the empty graphics clears it.
#[gpui::test]
fn esc_keeps_the_selection_and_an_empty_graphics_click_clears_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "esc-empty");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let on_part = (lo + hi) * 0.5;
    move_to(cx, window, &view, on_part);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    let w = at_window(cx, &view, on_part);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.selected.is_empty() || !v.ui.entity_sel.is_empty());
    settle(cx, window, &view);
    let taken = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).selected.len() + view.read(cx).ui.entity_sel.len());
    assert!(taken(cx) > 0, "the click took the part");
    press(cx, window, &view, crate::actions::Cancel);
    assert!(taken(cx) > 0, "Esc keeps the selection");
    let empty = DVec2::new(20.0, 20.0);
    move_to(cx, window, &view, empty);
    let w = at_window(cx, &view, empty);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| v.selected.is_empty() && v.ui.entity_sel.is_empty());
    settle(cx, window, &view);
    assert_eq!(taken(cx), 0, "an empty graphics click clears it");
}

/// Live sel-gestures-1122 (assembly column): a press held long on a part still selects it at the release (the Part
/// Studio's selects nothing); Space clears; with a part selected, a left-drag from empty space moves that part, no box.
#[gpui::test]
fn a_long_press_selects_space_clears_and_a_drag_from_empty_space_moves_the_selection(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "gestures-1122", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let selected = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let a = v.assembly(cx).unwrap();
        v.selected.iter().map(|id| a.instances.iter().find(|i| i.id == *id).unwrap().name.clone()).collect::<Vec<_>>()
    });
    let centre = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        (lo + hi) * 0.5
    };
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| view.read(cx).viewport.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, _| vp.set_clock(move || c.get()))));

    let on = centre(cx, "Part 2 <1>");
    move_to(cx, window, &view, on);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    let w = at_window(cx, &view, on);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(w, MouseButton::Left, Modifiers::default());
    clock.set(clock.get() + std::time::Duration::from_secs(4));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(w, MouseButton::Left, Modifiers::default());
    settle(cx, window, &view);
    assert_eq!(selected(cx), vec!["Part 2 <1>".to_string()], "held 4 s: selected at the release, as a click");

    press(cx, window, &view, crate::actions::ClearSelection);
    assert!(selected(cx).is_empty() && cx.update(|cx| view.read(cx).ui.entity_sel.is_empty()), "Space clears");

    cx.update(|cx| view.update(cx, |v, _| v.ui.last_click = None));
    move_to(cx, window, &view, on);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.selected.is_empty());
    settle(cx, window, &view);
    let (part1, part2) = (centre(cx, "Part 1 <1>"), centre(cx, "Part 2 <1>"));
    let empty = DVec2::new(30.0, 30.0);
    // (This test's clock stands still: the press is held past live's 50 ms before it moves, LEFT_MOUSE_DRAG_TIME_TOLERANCE.)
    let c = clock.clone();
    cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, _| vp.set_clock(move || { c.set(c.get() + std::time::Duration::from_millis(20)); c.get() }))));
    drag(cx, window, &view, empty, empty + DVec2::new(60.0, 40.0));
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    let moved = centre(cx, "Part 2 <1>") - part2;
    assert!((moved - DVec2::new(60.0, 40.0)).length() < 3.0, "the selected part follows the drag from empty space: {moved:?}");
    assert!((centre(cx, "Part 1 <1>") - part1).length() < 0.5, "the other part stays");
    assert_eq!(selected(cx), vec!["Part 2 <1>".to_string()], "no box: the selection is unchanged");
}

/// UIS-WORLD-TARGET: live's workflow scenarios aim at a model point `{"world": [x, y, z]}` (mm, assembly
/// coordinates), on empty space or a manipulator; it shows where the same point of the model does.
#[gpui::test]
fn a_ui_script_world_target_is_a_model_point(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_window, view) = mated_blocks(cx, "world-target");
    cx.update(|cx| {
        let v = view.read(cx);
        let (lo, hi) = v.result.instance_bounds(v.result.solved.placements[0].0).unwrap();
        let c = (lo + hi) * 0.5e3;
        let world = v.ui_target_point(&json!({ "world": [c.x, c.y, c.z] }), cx).unwrap();
        assert_eq!(world, v.ui_target_point(&json!({ "vertex": [c.x, c.y, c.z] }), cx).unwrap());
        let (lo, hi) = v.result.instance_bounds(v.result.solved.placements[1].0).unwrap();
        let d = (lo + hi) * 0.5e3;
        assert_ne!(world, v.ui_target_point(&json!({ "world": [d.x, d.y, d.z] }), cx).unwrap(), "another point elsewhere");
        assert!(v.ui_target_point(&json!({ "world": [1.0] }), cx).unwrap_err().contains("world"), "a short point named");
        // (No sketch: a point of the Top plane, as live's recorder counts it in an assembly.)
        let on_top = v.ui_target_point(&json!({ "sketch_point": [c.x, c.y] }), cx);
        assert!(on_top.is_ok(), "{on_top:?}");
        assert_eq!(on_top, v.ui_target_point(&json!({ "world": [c.x, c.y, 0.0] }), cx));
        assert!(v.ui_target_point(&json!({ "sketch_point": [1.0] }), cx).unwrap_err().contains("sketch_point"));
    });
}

/// Live selother-ball-1119: Select other (`) with the pointer over the background off a part's silhouette edge lists
/// "Edge of Part 1 <1>" and the part out to 8 px, the face behind that edge and the part from 9 to 11 px, and nothing
/// from 12 px.
#[gpui::test]
fn select_other_reaches_an_edge_to_8_px_and_its_face_to_11(cx: &mut TestAppContext) {
    use crate::scene_builder::PickKind;
    use super::behaviors::SelectOtherRow;
    const SELECT_OTHER_REACH: f64 = 14.0;
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "selother-reach");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let part1 = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 1 <1>").unwrap().id);
    // (Clear of the 8 / 11 px boundaries: an edge's pick pixels lie a pixel nearer or farther on another GPU.)
    for (off, want) in [(6.5, Some(PickKind::Edge)), (10., Some(PickKind::Face)), (13.5, None)] {
        move_to(cx, window, &view, DVec2::new(lo.x - off, (lo.y + hi.y) / 2.));
        // (The pick rectangle around the pointer in, as after a pause; where nothing is in reach, the view settled.)
        match want {
            Some(_) => wait_until(cx, window, &view, |v, cx| v.viewport.read(cx).pick_at_pointer_within(SELECT_OTHER_REACH, &|_| false).is_some()),
            None => settle(cx, window, &view),
        }
        cx.update(|cx| view.update(cx, |v, cx| {
            v.ui.select_other = None;
            v.select_other(false, cx);
        }));
        cx.update(|cx| {
            let rows = &view.read(cx).ui.select_other.as_ref().unwrap().0;
            let kind = rows.iter().find_map(|r| match r {
                SelectOtherRow::Entity(t) => Some(t.kind),
                SelectOtherRow::Instance(_) => None,
            });
            assert_eq!(kind, want, "{off} px off the edge");
            let has_part = rows.iter().any(|r| matches!(r, SelectOtherRow::Instance(id) if *id == part1));
            assert_eq!(has_part, want.is_some(), "{off} px: Part 1 <1> listed with its entity");
        });
    }
}

/// Live reach-px-1119 ("start two-blocks asm", full-page shots): a part's silhouette edge over the background lights
/// from 5 px, not 6, and lets go at 6 on the way back out (no hold), as in a Part Studio.
#[gpui::test]
fn a_silhouette_edge_lights_from_5_px_with_no_hold(cx: &mut TestAppContext) {
    use crate::scene_builder::PickKind;
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "edge-reach");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let (lo2, hi2) = screen_box(cx, &view, "Part 2 <1>");
    let mid = (lo.y + hi.y) / 2.;
    // The side whose 20 px outside is clear of Part 2.
    let clear = |x: f64| !(lo2.x - 1. ..=hi2.x + 1.).contains(&x) || !(lo2.y..=hi2.y).contains(&mid);
    let (edge, out) = if clear(lo.x - 20.) && clear(lo.x - 1.) { (lo.x, -1.) } else { (hi.x, 1.) };
    let mut seen = Vec::new();
    for off in [20., 6., 4.5, 6., 20.] {
        move_to(cx, window, &view, DVec2::new(edge + out * off, mid));
        seen.push((off, cx.update(|cx| view.read(cx).hover.as_ref().map(|t| t.kind))));
    }
    let want: Vec<(f64, Option<PickKind>)> = [(20., None), (6., None), (4.5, Some(PickKind::Edge)), (6., None), (20., None)].into();
    assert_eq!(seen, want, "(px off the edge, lit) going in and back out");
}

/// Live sel-gestures-1122 asm-16 (qa FEEL-ASM-SELECT-OTHER-FACE): Select other on a selected face, its triad up, lists
/// "Face of Part 1 <1>" then the part.
#[gpui::test]
fn select_other_on_a_selected_face_lists_the_face(cx: &mut TestAppContext) {
    use crate::scene_builder::PickKind;
    use super::behaviors::SelectOtherRow;
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "selother-selected-face");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let at = (lo + hi) * 0.5 + DVec2::new((hi.x - lo.x) * 0.25, (hi.y - lo.y) * 0.25);
    move_to(cx, window, &view, at);
    settle(cx, window, &view);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at_window(cx, &view, at), Modifiers::default());
    settle(cx, window, &view);
    assert!(cx.update(|cx| !view.read(cx).ui.entity_sel.is_empty()), "the face selected");
    wait_until(cx, window, &view, |v, cx| v.viewport.read(cx).pick_at_pointer_within(1.0, &|_| false).is_some());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.select_other = None;
        v.select_other(false, cx);
    }));
    cx.update(|cx| {
        let v = view.read(cx);
        let rows = &v.ui.select_other.as_ref().unwrap().0;
        let labels: Vec<String> = rows.iter().map(|r| v.select_other_label(r, cx)).collect();
        assert!(matches!(rows.first(), Some(SelectOtherRow::Entity(t)) if t.kind == PickKind::Face), "the face first: {labels:?}");
        assert!(labels.iter().any(|l| l == "Part 1 <1>"), "then its part: {labels:?}");
        // Live's recorder lists it as "select-other" too (asm-face-menu-select-other 11-26).
        assert_eq!(v.ui_state(cx)["list"], serde_json::json!({ "kind": "select-other", "rows": labels, "highlighted": null }));
    });
}

/// Live asm-face-menu-select-other: Select other… from a face's context menu lists the face the menu was opened on, then
/// its part.
#[gpui::test]
fn select_other_from_a_faces_menu_lists_that_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks_fixed_on(cx, "selother-face-menu", false, true);
    let (lo, hi) = screen_box(cx, &view, "Part 2 <1>");
    let at = (lo + hi) * 0.5 + DVec2::new((hi.x - lo.x) * 0.25, (hi.y - lo.y) * 0.25);
    move_to(cx, window, &view, at);
    settle(cx, window, &view);
    let position = at_window(cx, &view, at);
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    v.simulate_mouse_down(position, MouseButton::Right, Modifiers::default());
    v.simulate_mouse_up(position, MouseButton::Right, Modifiers::default());
    wait_until(cx, window, &view, |v, _| v.ui.ctx_menu.is_some());
    settle(cx, window, &view);
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = v.debug_bounds("menu:Select other…").expect("Select other… drawn").center();
    v.simulate_mouse_move(row, None, Modifiers::default());
    v.simulate_click(row, Modifiers::default());
    settle(cx, window, &view);
    let list = cx.update(|cx| view.read(cx).ui_state(cx)["list"].clone());
    assert_eq!(list["kind"], "select-other", "the popup open: {list}");
    assert_eq!(list["rows"], serde_json::json!(["Face of Part 2 <1>", "Part 2 <1>"]));
}

/// A shortcut with the graphics menu open closes it and does its work in the same press (live hm1227-menubehind3: Shift+1).
#[gpui::test]
fn a_view_key_closes_the_graphics_menu_and_turns_the_view(cx: &mut TestAppContext) {
    let path = document(cx, "menu-view-key", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    });
    // (The app binds the view keys in its Workspace context.)
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("shift-1", crate::actions::ViewFront, None), gpui_kit::KeyBinding::new("shift-7", crate::actions::ViewIsometric, None)]));
    // The menu drawn in the front layer, as in the app, and not at all: the key still reaches the view.
    for front in [true, false] {
        view_keys_with_the_graphics_menu_open(cx, &path, front);
    }
}

fn view_keys_with_the_graphics_menu_open(cx: &mut TestAppContext, path: &std::path::Path, front: bool) {
    let (window, view) = open_from_top_on(cx, path, front, |v| v.result.occurrences.len() == 1);
    let mut got = Vec::new();
    for key in ["shift-7", "shift-1", "shift-7"] {
        let top = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances[0].id);
        let position = gpui_kit::point(px(700.), px(400.));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_graphics_menu(Some(top), position, w, cx))).unwrap();
        settle(cx, window, &view);
        assert!(cx.update(|cx| view.read(cx).ui.ctx_menu.is_some()), "the menu before {key}");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(key);
        wait_until(cx, window, &view, |v, cx| !v.viewport.read(cx).camera_moving());
        settle(cx, window, &view);
        let f = cx.update(|cx| view.read(cx).viewport.read(cx).camera.forward());
        got.push((cx.update(|cx| view.read(cx).ui.ctx_menu.is_some()), [f.x, f.y, f.z].map(|c| (c * 1e3).round() as i32)));
    }
    let (ahead, isometric) = ([0, 1000, 0], [-577, 577, -577]);
    assert_eq!(got, vec![(false, isometric), (false, ahead), (false, isometric)], "(menu open, the view's direction), drawn in front: {front}");
}

/// Live's right-click menus (behaviours.md, "All four menus share one widget"; workflows 06 s21, 07 s24): 250 px at most;
/// a fixed label too long for it goes on in a second line, one with a name in it ends in "…"; opened above the pointer,
/// the menu still ends at it.
#[gpui::test]
fn a_long_row_of_an_instance_menu_wraps_unless_it_holds_a_name(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    const LONG: &str = "Front housing with the wide cable opening";
    let path = document(cx, "menu-wrap", |ctx| {
        call(ctx, "part_rename", json!({ "part": "Part 2", "name": LONG }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": LONG }));
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 2);
    let (lo, hi) = screen_box(cx, &view, &format!("{LONG} <1>"));
    let position = at_window(cx, &view, (lo + hi) * 0.5);
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    v.simulate_mouse_down(position, MouseButton::Right, Modifiers::default());
    v.simulate_mouse_up(position, MouseButton::Right, Modifiers::default());
    wait_until(cx, window, &view, |v, _| v.ui.ctx_menu.is_some());
    settle(cx, window, &view);
    let counted = cx.update(|cx| view.read(cx).ui.ctx_menu.as_ref().map(|(_, m, _)| m.read(cx).context_height()).unwrap());
    let rows = cx.update(|cx| view.read(cx).ui.ctx_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap());
    let rows: Vec<String> = rows.iter().map(|r| r.split('\t').next().unwrap_or_default().to_string()).collect();
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut row = |label: &str| v.debug_bounds(Box::leak(format!("menu:{label}").into_boxed_str())).unwrap_or_else(|| panic!("{label} drawn: {rows:?}"));
    let one = row("Select other…").size.height;
    let wrapped = row("Add mate connector to instance origin…");
    // (The new look's menu grows with it: a menu item has one height, docs/DESIGN.md.)
    assert_eq!(wrapped.size.height > one, !noshape_ui::floating(), "two lines: {:?}, a row {one:?}", wrapped.size.height);
    let named: Vec<&String> = rows.iter().filter(|r| r.contains(LONG)).collect();
    assert!(named.len() > 1, "rows with the part's name: {rows:?}");
    for r in named {
        assert_eq!(row(r).size.height, one, "{r}: one line");
    }
    // What the menu is placed by is what it draws: its last row ends where the counted height says.
    let (first, last) = (row(rows.first().unwrap()), row(rows.last().unwrap()));
    let drawn = last.bottom() - first.top();
    let ends = counted - drawn;
    assert!(ends >= px(0.) && ends < one, "counted {counted:?}, its rows {drawn:?}");
}

/// Live sel-gestures-1122 asm-06 (qa FEEL-ASM-CTRL): Ctrl+click on an instance opens its context menu, selection kept.
#[gpui::test]
fn a_ctrl_click_on_a_part_opens_its_context_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "ctrl-click-menu");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let at = (lo + hi) * 0.5 + DVec2::new((hi.x - lo.x) * 0.25, (hi.y - lo.y) * 0.25);
    move_to(cx, window, &view, at);
    settle(cx, window, &view);
    let ctrl = Modifiers { control: true, ..Default::default() };
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at_window(cx, &view, at), ctrl);
    settle(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).ui.ctx_menu.is_some()), "the context menu open");
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.selected.is_empty() && v.ui.entity_sel.is_empty(), "nothing selected");
        assert!(v.drag.is_none(), "no part drag");
    });
}

/// The presented frame's pixels (BGRA, device px), its width and the window's scale.
fn frame_pixels(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) -> (Vec<u8>, usize) {
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    frames(cx, window, view);
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(true)));
    let t = std::time::Instant::now();
    // Until the current scene's frame is on screen; asked for only once the last is back.
    while (cx.update(|cx| vp.read(cx).recorded_frames().len()) < 2 || cx.update(|cx| vp.read(cx).frame_pending())) && waiting(t) {
        if !cx.update(|cx| vp.read(cx).frame_in_flight()) {
            cx.update(|cx| vp.update(cx, |v, cx| v.request_frame(cx)));
        }
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let img = cx.update(|cx| vp.read(cx).recorded_frames()).last().cloned().expect("a presented frame");
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(false)));
    let w = img.size(0).width.0 as usize;
    (img.as_bytes(0).map(|b| b.to_vec()).unwrap_or_default(), w)
}

/// The frame presented once the view has been still a while, no frame asked for (a software rasteriser's settled
/// full-sample frame, render worker.rs `Settle`).
fn settled_pixels(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) -> (Vec<u8>, usize) {
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(true)));
    let t = std::time::Instant::now();
    while t.elapsed() < std::time::Duration::from_millis(600) {
        std::thread::sleep(std::time::Duration::from_millis(30));
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
    }
    let img = cx.update(|cx| vp.read(cx).recorded_frames()).last().cloned();
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(false)));
    let Some(img) = img else { return frame_pixels(cx, window, view) };
    let w = img.size(0).width.0 as usize;
    (img.as_bytes(0).map(|b| b.to_vec()).unwrap_or_default(), w)
}

/// Live2 asm-dialogs-1119 hz: with the mate dialog open, a hovered face's corner dots are filled white (the disc lost
/// to the face's depth: hollow rings); after the first pick the connector's instance is outlined and its face selected.
#[gpui::test]
fn a_mate_dialogs_dots_are_white_and_the_first_pick_outlines_its_instance(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mate-dots", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let on_top = (lo + hi) * 0.5 - DVec2::new(0.0, (hi.y - lo.y) * 0.2);
    move_to(cx, window, &view, on_top);
    wait_until(cx, window, &view, |v, _| v.infer.is_some());
    settle(cx, window, &view);
    // The top face's corner nearest the top of the screen (+Z up in the isometric view): its dot's centre.
    let corner = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 1 <1>").unwrap().id;
        let o = v.result.occurrences.iter().find(|o| o.top() == id).unwrap();
        let vp = v.viewport.read(cx);
        o.mesh.positions.iter().map(|p| o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))).filter_map(|p| vp.project(p)).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap()
    });
    let scale = cx.update_window(window, |_, w, _| f64::from(w.scale_factor())).unwrap();
    let (px, w) = frame_pixels(cx, window, &view);
    let at = |p: DVec2| {
        let (x, y) = ((p.x * scale).round() as usize, (p.y * scale).round() as usize);
        let i = (y * w + x) * 4;
        [px[i + 2], px[i + 1], px[i]]
    };
    let c = at(corner);
    assert!(c.iter().all(|v| *v >= 235), "the corner dot filled white: rgb {c:?}");
    // The face outlined once: its edges the 2 device px outline, not each a hovered edge's 5 px band.
    cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let lit: Vec<u32> = (1..scene.states.len() as u32).filter(|id| scene.states[*id as usize] & noshape_render::state::HOVER != 0 && built.picks.get(*id).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Edge)).collect();
        let banded = lit.iter().filter(|id| scene.states[**id as usize] & noshape_render::state::OUTLINE == 0).count();
        assert!(lit.len() >= 4 && banded == 0, "the face's {} edges outlined, {banded} of them banded", lit.len());
    });
    let click = at_window(cx, &view, on_top);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(click, Modifiers::default());
    settle(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).mate.as_ref().is_some_and(|m| m.dialog.read(cx).connectors().len() == 1)), "the first connector picked");
    // (The click's rebuilt scene picks under the pointer again before the hover is back.)
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    settle(cx, window, &view);
    // Live workflows-1122 08 s06: with the pointer still on it the picked face shows plain, its part outlined.
    let state = cx.update(|cx| {
        let v = view.read(cx);
        format!("hover {:?}, click {:?}, infer {:?}", v.hover.as_ref().map(|t| (&t.path, &t.reference)), v.manip_click.map(|(at, _)| at), v.infer.as_ref().map(|i| &i.0))
    });
    assert_eq!(picked_faces(cx, &view), 0, "the pick under the pointer unfilled ({state})");
    assert!(part_banded(cx, &view, "Part 1 <1>"), "its part outlined");
    move_to(cx, window, &view, on_top + DVec2::new(400.0, 200.0));
    settle(cx, window, &view);
    assert!(part_banded(cx, &view, "Part 1 <1>"), "its part outlined");
    // Live2 recheck-1119 asm2 (2): the picked face stays filled yellow with the pointer away (its connector at 20 %).
    cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let picked = noshape_render::state::SELECTED | noshape_render::state::PICKED;
        let selected = (1..scene.states.len() as u32).filter(|id| scene.states[*id as usize] & picked == picked && built.picks.get(*id).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Face)).count();
        assert_eq!(selected, 1, "the picked face filled the picks' yellow (live feel cov-1120 A2), not a selection's amber");
    });
    // Live mc-infer-1122 picked-asm (qa FEEL-MC-ASM-PICKED-REHOVER): hovered again, it keeps its yellow under the glyph.
    move_to(cx, window, &view, on_top + DVec2::new(6.0, 3.0));
    wait_until(cx, window, &view, |v, _| v.infer.is_some());
    settle(cx, window, &view);
    assert_eq!(picked_faces(cx, &view), 1, "the re-hovered pick still filled yellow");
    // ... with no points of its own (live 2-hover-fc, qa 496a).
    let (px, w) = frame_pixels(cx, window, &view);
    let (x, y) = ((corner.x * scale).round() as usize, (corner.y * scale).round() as usize);
    let i = (y * w + x) * 4;
    let c = [px[i + 2], px[i + 1], px[i]];
    assert!(!c.iter().all(|v| *v >= 235), "no corner dot on the re-hovered pick: rgb {c:?}");
    // Back on the very pixel of its click, from empty space (qa mcinfer asm-picked step 10).
    move_to(cx, window, &view, on_top + DVec2::new(400.0, 200.0));
    settle(cx, window, &view);
    move_to(cx, window, &view, on_top);
    wait_until(cx, window, &view, |v, _| v.infer.is_some());
    settle(cx, window, &view);
    let (px, _) = frame_pixels(cx, window, &view);
    let c = [px[i + 2], px[i + 1], px[i]];
    assert!(!c.iter().all(|v| *v >= 235), "no corner dot on the pick re-hovered at its click: rgb {c:?}");
    // ... but the glyph of the point under the pointer, as live (picked-asm 10, qa FEEL-MC-ASM-PICKED-REHOVER).
    assert!(cx.update(|cx| view.read(cx).ui.inference_marks.is_some()), "the hover glyph on the re-hovered pick");
}

/// Live mc-infer-1122 reach-asm-corner (qa FEEL-MC-VERTEX-FROM-FACE-ASM): brought onto a corner across its face, the
/// pointer keeps the corner's connector glyph; straight from empty space the vertex shows no glyph.
#[gpui::test]
fn a_vertex_reached_from_its_face_keeps_the_connector_glyph(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mc-vertex-from-face", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let on_top = (lo + hi) * 0.5 - DVec2::new(0.0, (hi.y - lo.y) * 0.2);
    // The top face's corner nearest the top of the screen.
    let corner = cx.update(|cx| {
        let v = view.read(cx);
        let o = &v.result.occurrences[0];
        let vp = v.viewport.read(cx);
        o.mesh.positions.iter().map(|p| o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))).filter_map(|p| vp.project(p)).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap()
    });
    let vertex_glyph = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let on_vertex = v.infer.as_ref().is_some_and(|((_, r), _, _)| matches!(r, noshape_model::reference::Reference::Vertex(_)));
            (on_vertex, on_vertex && v.infer_vertex_glyph && v.infer_choice.is_some())
        })
    };
    for k in 0..=10 {
        move_to(cx, window, &view, on_top + (corner - on_top) * (f64::from(k) / 10.0));
    }
    settle(cx, window, &view);
    assert_eq!(vertex_glyph(cx), (true, true), "across the face: the corner's glyph kept on its vertex");
    move_to(cx, window, &view, corner + DVec2::new(0.0, -200.0));
    settle(cx, window, &view);
    move_to(cx, window, &view, corner);
    settle(cx, window, &view);
    assert_eq!(vertex_glyph(cx), (true, false), "straight from empty space: no glyph");
}

/// Live mc-infer-1122 reach-asm-corner (qa FEEL-MC-EDGE-BEFORE-VERTEX-ASM): swept from the top face toward its corner,
/// the edge lights at 10 px (the connector at its nearer end: live mc-reach-1124) and the vertex at 6, along the diagonal too (the pick
/// square's corner had the vertex 10 px off).
#[gpui::test]
fn a_corner_swept_from_its_face_lights_its_edge_before_its_vertex(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mc-edge-before-vertex", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let on_top = (lo + hi) * 0.5 - DVec2::new(0.0, (hi.y - lo.y) * 0.2);
    let corner = cx.update(|cx| {
        let v = view.read(cx);
        let o = &v.result.occurrences[0];
        let vp = v.viewport.read(cx);
        o.mesh.positions.iter().map(|p| o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))).filter_map(|p| vp.project(p)).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap()
    });
    let along = (on_top - corner).normalize();
    let mut seen = Vec::new();
    for d in [30.0, 15.0, 10.0, 8.0, 6.0, 3.0, 0.0] {
        move_to(cx, window, &view, corner + along * d);
        settle(cx, window, &view);
        let kind = cx.update(|cx| {
            let v = view.read(cx);
            match v.hover.as_ref().map(|h| &h.reference) {
                Some(noshape_model::reference::Reference::Face(_)) => "face",
                Some(noshape_model::reference::Reference::Edge(_)) => "edge",
                Some(noshape_model::reference::Reference::Vertex(_)) => "vertex",
                Some(_) => "other",
                None => "none",
            }
        });
        seen.push((d, kind));
    }
    let at = |d: f64| seen.iter().find(|s| s.0 == d).unwrap().1;
    assert_eq!((at(10.0), at(6.0), at(0.0)), ("edge", "vertex", "vertex"), "{seen:?}");
    let diagonal = DVec2::new(along.x.signum(), along.y.signum()) * (10.0 / 2f64.sqrt());
    move_to(cx, window, &view, corner + diagonal);
    settle(cx, window, &view);
    let lit = cx.update(|cx| view.read(cx).hover.as_ref().map(|h| h.reference.clone()));
    assert!(!matches!(lit, Some(noshape_model::reference::Reference::Vertex(_))), "10 px off along the diagonal: not the vertex ({lit:?})");
}

/// Live mc-infer-1122 asm-cyl10 (qa FEEL-MC-ASM-CYL-SIDE-OUTLINE): a cylinder's side hovered in the Fastened dialog is
/// outlined round its whole image, both silhouettes and the bottom rim; its top rim's front arc stays dark.
#[gpui::test]
fn a_hovered_cylinder_side_is_outlined_round_its_image(cx: &mut TestAppContext) {
    use noshape_render::state;
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mc-cyl-side", |ctx| {
        let sk = call(ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(ctx, "sketch_draw", json!({ "sketch": sk, "tool": "circle", "points": [[70, 50], [80, 50]] }));
        let regions: Vec<Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "20 mm", "operationType": "NEW" } }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 3" }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    // The side's line nearest the eye at mid height, its top rim's front point and a silhouette at mid height.
    let (side, top_front, silhouette) = cx.update(|cx| {
        let v = view.read(cx);
        let (lo, hi) = v.result.bounds().unwrap();
        let (c, r, up) = ((lo + hi) * 0.5, (hi.x - lo.x) * 0.5, glam::DVec3::Z * (hi.z - lo.z) * 0.5);
        let vp = v.viewport.read(cx);
        let e = vp.camera.eye() - c;
        let front = glam::DVec3::new(e.x, e.y, 0.0).normalize();
        let across = glam::DVec3::new(-front.y, front.x, 0.0);
        (vp.project(c + front * r).unwrap(), vp.project(c + front * r + up).unwrap(), vp.project(c + across * r).unwrap())
    });
    // The connector: the axis's middle on the first move onto the side, the nearest of its middle and ends from the next
    // (live2 12-23 MC-CYL-AXIS-ENDS); off it and on again starts over.
    let low = side + (side - top_front) * 0.8;
    let inference = |cx: &mut TestAppContext, to: DVec2| {
        move_to(cx, window, &view, to);
        wait_until(cx, window, &view, |v, _| v.infer.is_some());
        cx.update(|cx| {
            let v = view.read(cx);
            v.infer.as_ref().zip(v.infer_choice).map(|((_, _, c), i)| (c[i].frame.origin.z * 1e3).round())
        })
    };
    for round in 0..2 {
        move_to(cx, window, &view, side + (silhouette - side) * 3.0);
        assert_eq!(inference(cx, low), Some(10.0), "round {round}: the first move");
        assert_eq!(inference(cx, low + DVec2::X), Some(0.0), "round {round}: the next one");
        assert_eq!(inference(cx, low), Some(0.0), "round {round}: back where it came on");
    }
    // A busy machine: the hover's answer comes only after the last move, or after the click
    // (asm-revolute-limits-values-ok took the middle).
    let unanswered = |cx: &mut TestAppContext, moves: &[DVec2]| {
        move_to(cx, window, &view, side + (silhouette - side) * 3.0);
        cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.hold_picks()));
        for at in moves {
            let position = at_window(cx, &view, *at);
            cx.update_window(window, |_, w, cx| w.dispatch_event(gpui_kit::PlatformInput::MouseMove(gpui_kit::MouseMoveEvent { position, pressed_button: None, modifiers: Modifiers::default() }), cx)).unwrap();
            assert_eq!(cx.update(|cx| view.read(cx).viewport.read(cx).pick_under_pointer()), None, "no answer yet");
            cx.update_window(window, |_, w, _| w.refresh()).unwrap();
            draw(cx, window);
        }
    };
    let answered = |cx: &mut TestAppContext| {
        cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, cx| vp.release_picks(cx)));
        settle(cx, window, &view);
    };
    for (moves, z) in [(&[low][..], 10.0), (&[low, low + DVec2::X], 0.0)] {
        unanswered(cx, moves);
        answered(cx);
        let chosen = cx.update(|cx| {
            let v = view.read(cx);
            v.infer.as_ref().zip(v.infer_choice).map(|((_, _, c), i)| (c[i].frame.origin.z * 1e3).round())
        });
        assert_eq!(chosen, Some(z), "{} moves before the answer", moves.len());
    }
    unanswered(cx, &[low, low + DVec2::X]);
    let position = at_window(cx, &view, low + DVec2::X);
    for down in [true, false] {
        let (button, modifiers) = (MouseButton::Left, Modifiers::default());
        let e = if down {
            gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false })
        } else {
            gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 })
        };
        cx.update_window(window, |_, w, cx| w.dispatch_event(e, cx)).unwrap();
    }
    answered(cx);
    let picked = cx.update(|cx| {
        let v = view.read(cx);
        let taken = v.mate.as_ref().unwrap().dialog.read(cx).connectors().into_iter().cloned().collect::<Vec<_>>();
        let ((path, _), _, points) = v.infer.as_ref().expect("the side's points");
        let at = |c: &noshape_model::assembly::MateConnectorRef| points.iter().find(|p| p.connector(path) == *c).map(|p| (p.frame.origin.z * 1e3).round());
        taken.iter().map(at).collect::<Vec<_>>()
    });
    assert_eq!(picked, [Some(0.0)], "clicked before the answer");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    move_to(cx, window, &view, side + (silhouette - side) * 3.0);
    move_to(cx, window, &view, side);
    wait_until(cx, window, &view, |v, _| v.infer.is_some());
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(matches!(v.hover.as_ref().map(|h| &h.reference), Some(noshape_model::reference::Reference::Face(_))), "the side under the pointer");
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let rims = (1..scene.states.len() as u32).filter(|id| scene.states[*id as usize] & state::HOVER != 0 && built.picks.get(*id).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Edge)).count();
        assert!(scene.hover_outline && rims == 0, "the side's image outlined ({}), {rims} rims lit", scene.hover_outline);
    });
    let scale = cx.update_window(window, |_, w, _| f64::from(w.scale_factor())).unwrap();
    let (px, w) = frame_pixels(cx, window, &view);
    let rgb = |p: DVec2| {
        let i = ((p.y * scale).round() as usize * w + (p.x * scale).round() as usize) * 4;
        [px[i + 2], px[i + 1], px[i]]
    };
    let hover = |c: &[u8; 3]| c[0] >= 200 && (150..=215).contains(&c[1]) && i16::from(c[0]) - i16::from(c[2]) >= 50;
    let out = (silhouette - side).normalize();
    // Every device pixel across (the band is 2 of them: whole logical steps can skip it).
    let across: Vec<[u8; 3]> = (-8..=8).map(|k| rgb(silhouette + out * (f64::from(k) / scale))).collect();
    assert!(across.iter().any(hover), "the silhouette in the hover colour: {across:?}");
    let rim: Vec<[u8; 3]> = (-3..=3).map(|k| rgb(top_front + DVec2::new(0.0, f64::from(k)))).collect();
    assert!(!rim.iter().any(hover), "the top rim's front arc not lit: {rim:?}");
    let (px, w) = settled_pixels(cx, window, &view);
    let rgb = |p: DVec2| {
        let i = ((p.y * scale).round() as usize * w + (p.x * scale).round() as usize) * 4;
        [px[i + 2], px[i + 1], px[i]]
    };
    let across: Vec<[u8; 3]> = (-8..=8).map(|k| rgb(silhouette + out * (f64::from(k) / scale))).collect();
    assert!(across.iter().any(hover), "settled, the silhouette in the hover colour: {across:?}");
}

/// The faces a mate dialog's picks fill yellow.
fn picked_faces(cx: &mut TestAppContext, view: &Entity<AssemblyView>) -> usize {
    cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let picked = noshape_render::state::SELECTED | noshape_render::state::PICKED;
        (1..scene.states.len() as u32).filter(|id| scene.states[*id as usize] & picked == picked && built.picks.get(*id).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Face)).count()
    })
}

/// Live mc-infer-1122 asm-shift (qa FEEL-MC-SHIFT-NEAREST-ASM r4): Shift held over one part's top keeps it while the
/// pointer goes to the other part's top; released there, that top lights at once (a modifiers change, or a move with
/// Shift up at the same point). The hover reads the keyboard's Shift: a move's hover comes before its PointerMove.
#[gpui::test]
fn releasing_shift_over_another_face_lights_it_at_once(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "shift-release", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    settle(cx, window, &view);
    let centre = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        (lo + hi) * 0.5
    };
    let infer_on = |cx: &mut TestAppContext, name: &str| {
        cx.update(|cx| {
            let v = view.read(cx);
            let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id;
            v.infer.as_ref().is_some_and(|((p, _), _, _)| p[0] == id)
        })
    };
    let shift = Modifiers { shift: true, ..Default::default() };
    let (a, b) = (centre(cx, "Part 1 <1>"), centre(cx, "Part 2 <1>"));
    for release_by_move in [false, true] {
        move_to(cx, window, &view, a + DVec2::new(0.0, 400.0));
        move_to(cx, window, &view, a);
        wait_until(cx, window, &view, |v, _| v.infer.is_some());
        assert!(infer_on(cx, "Part 1 <1>"), "Part 1's top under the pointer");
        let bw = at_window(cx, &view, b);
        // (The workspace forwards a modifiers change to the view wherever the focus is: `modifiers_changed`.)
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_modifiers_change(shift);
        cx.update(|cx| view.update(cx, |v, cx| v.modifiers_changed(shift, cx)));
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(bw, None, shift);
        settle(cx, window, &view);
        assert!(infer_on(cx, "Part 1 <1>"), "Shift: Part 1's top kept over Part 2");
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        if release_by_move {
            vcx.simulate_mouse_move(bw, None, Modifiers::default());
        } else {
            vcx.simulate_modifiers_change(Modifiers::default());
            cx.update(|cx| view.update(cx, |v, cx| v.modifiers_changed(Modifiers::default(), cx)));
        }
        settle(cx, window, &view);
        assert!(infer_on(cx, "Part 2 <1>"), "released (by a move: {release_by_move}): Part 2's top at once");
        assert!(cx.update(|cx| !view.read(cx).infer_locked), "unlocked");
        // ... and drawn so: the scene shown lights Part 2's top, not Part 1's (qa r8: the state moved, the frame didn't).
        let lit = cx.update(|cx| {
            let v = view.read(cx);
            let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
            let id = |name: &str| v.assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id;
            let lit_on = |top| (1..scene.states.len() as u32).any(|i| scene.states[i as usize] & noshape_render::state::HOVER != 0 && built.picks.get(i).is_some_and(|t| t.path[0] == top));
            (lit_on(id("Part 1 <1>")), lit_on(id("Part 2 <1>")))
        });
        assert_eq!(lit, (false, true), "released (by a move: {release_by_move}): drawn lit (Part 1, Part 2)");
    }
}

/// Live asm40-slider-drag-then-limits s24: a Slider's part moved 15 mm along it goes back to the mate's zero as Limits is
/// ticked in its edit, no limit typed yet; so does one moved inside its limits as a limit's new value is entered
/// (hm1222-userflow5 t1 and t2 s168, a Revolute at 45° given a maximum of 90°; asm26-hinge-limits-edit s40; ticked:
/// asm40-revolute-drag-then-limits s24, asm41-ball s35). Not a bug: live does it on the first change after the dialog opens
/// only; the next ones leave a part inside its limits where it is (live2 mate limits r1-r4).
#[gpui::test]
fn ticking_or_changing_a_sliders_limits_puts_its_part_back_at_zero(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "slider-limits-home", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        call(ctx, "assembly_mate", json!({ "type": "slider", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (window, view) = open_from_top_when(cx, &path, |v| v.result.mates.first().is_some_and(|m| m.frame_b.is_some()));
    let z = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let a = v.assembly(cx).unwrap();
            let i = a.instances.iter().find(|i| i.name == "Part 2 <1>").unwrap();
            v.result.solved.placement(i.id).unwrap_or(i.placement).translation[2]
        })
    };
    let home = z(cx);
    let move_and_edit = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| {
            let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 2 <1>").unwrap().id;
            v.edit("Move", cx, |a| a.instances.iter_mut().filter(|i| i.id == id).for_each(|i| i.placement.translation[2] += 0.015));
        }))
        .unwrap();
        settle(cx, window, &view);
        assert!((z(cx) - home - 0.015).abs() < 1e-6, "moved along the slider: {} from {home}", z(cx));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let id = v.result.mates[0].id;
            v.edit_mate(id, w, cx);
        }))
        .unwrap();
        settle(cx, window, &view);
        assert!((z(cx) - home - 0.015).abs() < 1e-6, "kept as the edit opens");
    };
    move_and_edit(cx);
    cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.clone()).update(cx, |d, cx| d.tick_limits(cx));
    settle(cx, window, &view);
    assert!((z(cx) - home).abs() < 1e-6, "back at the mate's zero: {} from {home}", z(cx));
    let dialog = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.clone());
    let d = dialog(cx);
    cx.update_window(window, |_, w, cx| d.update(cx, |d, cx| d.type_limit("z", true, "40 mm", true, w, cx))).unwrap();
    settle(cx, window, &view);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_mate(w, cx))).unwrap();
    settle(cx, window, &view);
    move_and_edit(cx);
    let d = dialog(cx);
    cx.update_window(window, |_, w, cx| d.update(cx, |d, cx| d.type_limit("z", true, "60 mm", true, w, cx))).unwrap();
    settle(cx, window, &view);
    assert!((z(cx) - home).abs() < 1e-6, "back at the mate's zero with the new maximum: {} from {home}", z(cx));
    let type_minimum = |cx: &mut TestAppContext, text: &str| {
        cx.update_window(window, |_, w, cx| d.update(cx, |d, cx| d.type_limit("z", false, text, true, w, cx))).unwrap();
        settle(cx, window, &view);
        (z(cx) - home).abs()
    };
    let up = type_minimum(cx, "5 mm");
    assert!((up - 0.005).abs() < 1e-6, "a minimum above it takes it along: {up}");
    let still = type_minimum(cx, "2 mm");
    assert!((still - 0.005).abs() < 1e-6, "a later change leaves it where it is: {still}");
}

/// Live errors-1123 mates (suppressed): a mate whose instance is suppressed keeps a black title; its tooltip says why.
#[gpui::test]
fn a_mate_with_a_suppressed_instance_says_so_on_its_title(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mate-inactive-title", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 2 <1>"], "suppressed": true }));
    });
    let (window, view) = open_from_top_when(cx, &path, |v| v.result.mates.first().is_some_and(|m| m.inactive));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let id = v.result.mates[0].id;
        v.edit_mate(id, w, cx);
    }))
    .unwrap();
    settle(cx, window, &view);
    let tip = cx.update(|cx| view.read(cx).mate.as_ref().and_then(|m| m.dialog.read(cx).inactive_tip()));
    assert_eq!(tip.as_deref(), Some("Fastened 1 is inactive: one or more instances is suppressed."));
}

/// Live errors-1123 mates (c--m-slider-limits step 7): a failing mate's title tooltip longer than 400 px wraps onto a
/// second line within 400 px (qa ERR-LIST-TOOLTIP-CHROME: ours one 400 px line, the text cut at its right edge).
#[gpui::test]
fn a_long_mate_title_tip_wraps_within_400_px(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks_fixed_on(cx, "mate-long-title-tip", true, true);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let id = v.result.mates[0].id;
        v.edit_mate(id, w, cx);
    }))
    .unwrap();
    settle(cx, window, &view);
    cx.update(|cx| view.read(cx).mate.as_ref().expect("the mate's dialog").dialog.clone()).update(cx, |d, cx| {
        d.name = "Fastened between the two fixed blocks of the base plate".into();
        cx.notify();
    });
    settle(cx, window, &view);
    let title = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-title").expect("the mate's title");
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(title.center(), None, gpui_kit::Modifiers::default());
    for _ in 0..40 {
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
        cx.run_until_parked();
    }
    let tip = crate::ui_script::shown_tooltip().unwrap_or_default();
    assert!(tip.contains("did not regenerate properly: Mate is between fixed instances."), "the title's tip: {tip:?}");
    let text = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("tip-text").expect("the tip's text");
    let (w, h) = (f32::from(text.size.width), f32::from(text.size.height));
    assert!(w <= 386.5 && h >= 28., "the tip's text {w} x {h}: within 400 px less its sides, on two lines (live)");
}

/// Live asm/mate-edit-look-1122 a4: an edited mate's moving part takes the selected look (no preview edges), the other
/// part the picks' band.
#[gpui::test]
fn an_edited_mates_moving_part_is_amber_and_the_other_banded(cx: &mut TestAppContext) {
    use noshape_render::state;
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "mate-edit-look");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let id = v.result.mates[0].id;
        v.edit_mate(id, w, cx);
    }))
    .unwrap();
    settle(cx, window, &view);
    let (moving, other) = cx.update(|cx| {
        let v = view.read(cx);
        let moving = v.mate_preview_top(cx).unwrap();
        let other = v.assembly(cx).unwrap().instances.iter().find(|i| i.id != moving).unwrap().name.clone();
        assert!(v.scene_options(cx).preview_tops.is_empty(), "no preview edges while editing");
        (moving, other)
    });
    assert!(part_banded(cx, &view, &other), "the other part banded");
    cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let faces = built.picks.faces_of(moving);
        assert!(!faces.is_empty() && faces.iter().all(|f| scene.states[*f as usize] & state::SELECTED != 0), "the moving part amber");
    });
}

/// Whether instance `name`'s faces carry a mate pick's band (`BAND | PICKED`), and the band pass is on.
fn part_banded(cx: &mut TestAppContext, view: &Entity<AssemblyView>, name: &str) -> bool {
    use noshape_render::state;
    cx.update(|cx| {
        let v = view.read(cx);
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id;
        let faces = built.picks.faces_of(id);
        scene.body_outline && !faces.is_empty() && faces.iter().all(|f| scene.states[*f as usize] & (state::BAND | state::PICKED) == state::BAND | state::PICKED)
    })
}

/// Qa FEEL-MATE-SECOND-PICK-HOVER (live workflows-1122 08 s07 / s08): Fastened, Part 1's top then Part 2's (live picks
/// the other way round; here the narrower part moves, clear of the other's silhouette). With the pointer still on the
/// second pick its face shows plain and its part has live's 2 px (242,195,108) 85 % band over the silhouette line (no
/// black line left); with the pointer away the face fills the picks' yellow.
#[gpui::test]
fn the_second_pick_outlines_its_part_and_shows_plain_under_the_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mate-second", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let top_of = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        (lo + hi) * 0.5 - DVec2::new(0.0, (hi.y - lo.y) * 0.2)
    };
    for name in ["Part 1 <1>", "Part 2 <1>"] {
        let at = top_of(cx, name);
        move_to(cx, window, &view, at + DVec2::new(300.0, 300.0));
        settle(cx, window, &view);
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, _| v.infer.is_some());
        settle(cx, window, &view);
        let click = at_window(cx, &view, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(click, Modifiers::default());
        settle(cx, window, &view);
    }
    assert!(cx.update(|cx| view.read(cx).mate.as_ref().is_some_and(|m| m.dialog.read(cx).connectors_complete())), "both connectors picked");
    assert_eq!(picked_faces(cx, &view), 0, "Part 2's top unfilled under the pointer (live s07)");
    assert!(part_banded(cx, &view, "Part 2 <1>"), "Part 2 outlined");
    // Part 2's left silhouette edge (its leftmost corners, one above the other): the band over the line.
    let (a, b) = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 2 <1>").unwrap().id;
        let o = v.result.occurrences.iter().find(|o| o.top() == id).unwrap();
        let vp = v.viewport.read(cx);
        let mut ps: Vec<DVec2> = o.mesh.positions.iter().map(|p| o.transform.transform_point3(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))).filter_map(|p| vp.project(p)).collect();
        ps.sort_by(|a, b| a.x.total_cmp(&b.x));
        let x0 = ps[0].x;
        let side: Vec<DVec2> = ps.into_iter().filter(|p| p.x < x0 + 0.5).collect();
        (side.iter().copied().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap(), side.iter().copied().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap())
    });
    assert!(b.y - a.y > 8.0, "a vertical silhouette edge: {a:?} {b:?}");
    let scale = cx.update_window(window, |_, w, _| f64::from(w.scale_factor())).unwrap();
    let (px, w) = frame_pixels(cx, window, &view);
    let y = ((a.y + b.y) * 0.5 * scale).round() as usize;
    let x0 = (a.x * scale).round() as usize;
    let row: Vec<[u8; 3]> = (x0 - 4..=x0 + 4).map(|x| { let i = (y * w + x) * 4; [px[i + 2], px[i + 1], px[i]] }).collect();
    // Live: (244,204,130) on white, (211,171,98) over the black line, (220,180,106) over a face.
    let amber = |c: &[u8; 3]| c[0] >= 200 && (160..=215).contains(&c[1]) && (85..=140).contains(&c[2]);
    assert!(row.iter().filter(|c| amber(c)).count() >= 2, "2 px of the band across the edge: {row:?}");
    assert!(!row.iter().any(|c| c.iter().all(|&v| v < 60)), "no black line left: {row:?}");
    let away = top_of(cx, "Part 2 <1>") + DVec2::new(400.0, 200.0);
    move_to(cx, window, &view, away);
    settle(cx, window, &view);
    assert_eq!(picked_faces(cx, &view), 1, "Part 2's top filled the picks' yellow with the pointer away (live s08)");
    assert!(part_banded(cx, &view, "Part 2 <1>"), "Part 2 still outlined");
}

/// Qa FEEL-MATE-SECOND-PICK-HOVER reopened (wf08 s07, picks in live's order: Part 2 <1> first, then Part 1 <1>'s top,
/// which the moved Part 2 then covers under the pointer): with the pointer still where it picked, Part 1's top shows
/// plain; once the pointer moves away it fills the picks' yellow.
#[gpui::test]
fn the_second_pick_shows_plain_while_the_pointer_stays_on_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mate-second-still", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let mut at = DVec2::ZERO;
    for name in ["Part 2 <1>", "Part 1 <1>"] {
        let (lo, hi) = screen_box(cx, &view, name);
        at = (lo + hi) * 0.5 - DVec2::new(0.0, (hi.y - lo.y) * 0.2);
        move_to(cx, window, &view, at + DVec2::new(300.0, 300.0));
        settle(cx, window, &view);
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, _| v.infer.is_some());
        settle(cx, window, &view);
        let click = at_window(cx, &view, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(click, Modifiers::default());
        settle(cx, window, &view);
    }
    assert!(cx.update(|cx| view.read(cx).mate.as_ref().is_some_and(|m| m.dialog.read(cx).connectors_complete())), "both connectors picked");
    let filled = picked_faces(cx, &view);
    let away = at + DVec2::new(400.0, 200.0);
    move_to(cx, window, &view, away);
    settle(cx, window, &view);
    assert_eq!((filled, picked_faces(cx, &view)), (0, 1), "the second pick plain under the still pointer (live s07), filled once it moves (s08)");
}

/// Live asm-hover-combined-1126 (2), (4): once both picks are in, the second pick's face re-hovered (where the moved part
/// leaves it bare) shows plain, its boundary lit, not the picks' yellow.
#[gpui::test]
fn a_re_hovered_second_pick_shows_plain(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mate-second-rehover", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let hover_from_away = |cx: &mut TestAppContext, at: DVec2| {
        move_to(cx, window, &view, at + DVec2::new(300.0, 300.0));
        settle(cx, window, &view);
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, _| v.hover.is_some());
        settle(cx, window, &view);
    };
    // Live's order: the later inserted part first (it moves), off its centre, then Part 1's top: the moved part covers
    // one end of it.
    for mm in [[150., 10., 10.], [20., 10., 10.]] {
        let at = screen(cx, &view, mm);
        // (Its second move there: the first gives the face's middle.)
        hover_from_away(cx, at + DVec2::X);
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, _| v.infer.is_some());
        let click = at_window(cx, &view, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(click, Modifiers::default());
        settle(cx, window, &view);
    }
    assert!(cx.update(|cx| view.read(cx).mate.as_ref().is_some_and(|m| m.dialog.read(cx).connectors_complete())), "both connectors picked");
    let edge_lit = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
            (1..scene.states.len() as u32).filter(|id| scene.states[*id as usize] & (noshape_render::state::HOVER | noshape_render::state::PICKED) == noshape_render::state::HOVER && built.picks.get(*id).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Edge)).count()
        })
    };
    // A spot of Part 1's top the moved part leaves bare.
    let mut seen = Vec::new();
    for x in [34., 38., 30., 2., 6.] {
        let p = screen(cx, &view, [x, 10., 10.]);
        hover_from_away(cx, p);
        seen.push((p, hovered_face(cx, &view)));
    }
    let bare = seen.iter().find(|(_, h)| h.as_deref() == Some("Part 1 <1>")).map(|(p, _)| *p).unwrap_or_else(|| panic!("no bare spot on Part 1's top: {seen:?}"));
    move_to(cx, window, &view, bare + DVec2::new(300.0, 300.0));
    settle(cx, window, &view);
    assert_eq!(picked_faces(cx, &view), 1, "Part 1's top filled the picks' yellow, the pointer away");
    hover_from_away(cx, bare);
    assert_eq!(picked_faces(cx, &view), 0, "re-hovered, the second pick plain (live (2) d2b)");
    assert!(edge_lit(cx) >= 4, "its boundary lit ({})", edge_lit(cx));
    // Live (4) d4a: the moved part's face, beside Part 1 or coplanar with its top, changes nothing (0 px). Previewed, Part 2
    // spans x -40..20, y 10..30: it lies on Part 1's top over x 0..20, y 10..20.
    let states = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).scene().states.clone());
    for mm in [[-20., 15., 10.], [10., 15., 10.]] {
        let p = screen(cx, &view, mm);
        move_to(cx, window, &view, p + DVec2::new(300.0, 300.0));
        settle(cx, window, &view);
        let away = states(cx);
        move_to(cx, window, &view, p);
        settle(cx, window, &view);
        let on = hovered_face(cx, &view);
        assert_eq!(on.as_deref(), Some("Part 2 <1>"), "the pointer over the moved part's face at {mm:?}");
        assert_eq!(states(cx), away, "the moved part at {mm:?} ({on:?}) lights nothing");
    }
}

/// Interaction-feel "Toolbar's place" and "Toolbar's grip" (live2 REQUESTS 18:20, place-1118): the mate toolbar's top
/// left stands 12 px right of and 14 px below the second pick, near the graphics' left edge too; a drag on its grip
/// moves it with the pointer, it stays where released, and Escape twice still cancels the mate.
#[gpui::test]
fn the_mate_toolbar_stands_by_the_second_pick_and_its_grip_moves_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mate-toolbar", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 2);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            // The parts in the graphics' left third, so the second pick is near its left edge.
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.fit_sphere((lo + hi) * 0.5 + glam::DVec3::X * (hi.x - lo.x) * 1.2, (hi - lo).length() * 1.2, s.x / s.y);
                vp.request_frame(cx);
            });
            v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let pick = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        let at = (lo + hi) * 0.5;
        move_to(cx, window, &view, at);
        let w = at_window(cx, &view, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
        settle(cx, window, &view);
        at
    };
    pick(cx, "Part 2 <1>");
    let second = pick(cx, "Part 1 <1>");
    wait_until(cx, window, &view, |v, cx| v.mate.as_ref().is_some_and(|m| m.hud.is_some() && m.dialog.read(cx).connectors_complete()));
    draw(cx, window);
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    assert!(second.x + 12.0 < f64::from(f32::from(origin.x)), "the second pick {second:?} nearer the graphics' left edge than its window x {:?}", origin.x);
    let hud = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-hud").expect("the mate toolbar").origin;
    let placed = hud(cx);
    let want = at_window(cx, &view, second + DVec2::new(12.0, 14.0));
    assert!((placed.x - want.x).abs() <= px(1.) && (placed.y - want.y).abs() <= px(1.), "the toolbar at {placed:?}, 12 right of and 14 below the pick: {want:?}");
    // Its grip: dragged (+150, +100), it follows and stays.
    let grip = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-hud-drag").expect("the toolbar's grip").center();
    let by = gpui_kit::point(px(150.), px(100.));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::default());
    for k in 1..=10 {
        let t = k as f32 / 10.0;
        vcx.simulate_mouse_move(gpui_kit::point(grip.x + by.x * t, grip.y + by.y * t), Some(MouseButton::Left), Modifiers::default());
    }
    vcx.simulate_mouse_up(grip + by, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let moved = hud(cx);
    assert!((moved.x - placed.x - by.x).abs() <= px(1.) && (moved.y - placed.y - by.y).abs() <= px(1.), "the toolbar moved with the grip: {placed:?} → {moved:?}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(grip + by + gpui_kit::point(px(200.), px(0.)), None, Modifiers::default());
    draw(cx, window);
    assert_eq!(hud(cx), moved, "it stays where released");
    for _ in 0..2 {
        press(cx, window, &view, crate::actions::Cancel);
    }
    assert!(cx.update(|cx| view.read(cx).mate.is_none() && view.read(cx).result.mates.is_empty()), "Escape twice cancels the mate");
}

/// A list row whose right-click menu is open keeps its fill and what it lights in the view, wherever the pointer goes,
/// until the menu closes (live and v0.4.118): the Origin, an instance, a mate and a mate connector.
#[gpui::test]
fn an_open_row_menu_keeps_what_its_row_lights(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "menu-row-lit", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b }, "offset": { "x": "70 mm" } }));
        call(ctx, "assembly_mate_connector", json!({ "on": { "instance": "Part 1 <1>", "entity": a, "inference": "center" } }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let (mate, connector) = cx.update(|cx| {
        let asm = view.read(cx).assembly(cx).unwrap();
        (asm.mates[0].name.clone(), asm.connectors[0].name.clone())
    });
    // Hidden: its glyph shows as long as its row is lit (live hm1227-rowmenu-rev).
    let glyph = view.update(cx, |v, cx| {
        let id = v.assembly(cx).unwrap().mates[0].id;
        v.set_mates_hidden(vec![id], true, cx);
        id
    });
    let rows = ["asm-origin-row".to_string(), "inst-row Part 2 <1>".into(), format!("mate-row {mate}"), format!("amc-row {connector}")];
    // (The Origin lit, the instance lit, a mate or connector lit, any part outlined in the view.)
    let lit = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        cx.executor().advance_clock(std::time::Duration::from_millis(400));
        settle(cx, window, &view);
        cx.update(|cx| {
            let v = view.read(cx);
            (v.origin_lit(), v.lit_instance().is_some(), v.lit_mate().is_some(), v.viewport.read(cx).scene().hover_outline)
        })
    };
    // (Empty graphics, the bottom left corner.)
    let away = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        vp.origin() + gpui_kit::point(px(15.), px(vp.size().y as f32 - 15.))
    });
    let mut wrong = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        let id: &'static str = Box::leak(row.clone().into_boxed_str());
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = v.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn"));
        let at = gpui_kit::point(b.left() + px(60.), b.center().y);
        v.simulate_mouse_move(at, None, Modifiers::default());
        v.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        v.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        v.simulate_mouse_move(away, None, Modifiers::default());
        let got = lit(cx);
        assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "{row}: its menu");
        // (A connector's row lights its own triad, and outlines no second part's.)
        if (got.0, got.1, got.2) != (k == 0, k == 1, k >= 2) || ((k == 1 || k == 2) && !got.3) {
            wrong.push(format!("{row}: with its menu open {got:?}"));
        }
        let shown = cx.update(|cx| view.read(cx).ui.overlay_mates.contains(&glyph));
        if shown != (k == 2) {
            wrong.push(format!("{row}: with its menu open the hidden mate's glyph shows: {shown}"));
        }
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        if k % 2 == 0 {
            v.simulate_keystrokes("escape");
        } else {
            // (Beside the menu where it reaches the corner.)
            let menu = v.update(|_, cx| crate::os_menu::open_bounds(cx)).filter(|m| m.contains(&away));
            v.simulate_click(menu.map_or(away, |m| gpui_kit::point(m.right() + px(15.), away.y)), Modifiers::default());
        }
        let got = lit(cx);
        assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "{row}: its menu closed");
        if got != (false, false, false, false) {
            wrong.push(format!("{row}: its menu closed {got:?}"));
        }
    }
    // A second row right-clicked beside the open menu: its own menu opens, its row is filled, the view stays dark (live
    // hm1227-rowmenu-asmtwo).
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    for (first, second, is) in [(3, 2, MenuRow::Mate(glyph)), (1, 0, MenuRow::Origin)] {
        // (The menu opens to the right of the press, so the second press lies left of it.)
        for (k, x) in [(first, 60.), (second, 20.)] {
            let b = v.debug_bounds(Box::leak(rows[k].clone().into_boxed_str())).expect("the row");
            let at = gpui_kit::point(b.left() + px(x), b.center().y);
            let menu = v.update(|_, cx| crate::os_menu::open_bounds(cx));
            assert!(menu.is_none_or(|m| !m.contains(&at)), "{}: under the open menu {menu:?}", rows[k]);
            v.simulate_mouse_move(at, None, Modifiers::default());
            v.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
            v.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        }
        for at in [None, Some(away)] {
            if let Some(at) = at {
                v.simulate_mouse_move(at, None, Modifiers::default());
            }
            let got = lit(cx);
            let (open, filled) = cx.update(|cx| (crate::os_menu::is_open(cx), view.read(cx).menu_on(&is)));
            if !open || !filled || got != (false, false, false, false) {
                wrong.push(format!("{} beside an open menu: open {open}, filled {filled}, lit {got:?}", rows[second]));
            }
        }
        v.simulate_keystrokes("escape");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Escape in an instance row's menu closes the dialog open beside it too: a mate opened again stays as it was, a new one
/// isn't made, Insert leaves nothing (live hm0101-asm-mateesc), a pattern leaves nothing selected (hm0101-asm-patmenu).
/// With no dialog open only the menu closes.
#[gpui::test]
fn escape_in_a_rows_menu_closes_the_dialog_beside_it(cx: &mut TestAppContext) {
    let path = document(cx, "menu-escape-dialog", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b }, "offset": { "x": "70 mm" } }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let saved = |cx: &mut TestAppContext| cx.update(|cx| serde_json::to_value(view.read(cx).assembly(cx).unwrap()).unwrap());
    let before = saved(cx);
    let dialogs = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        (v.mate.is_some(), v.insert_open, v.pattern.is_some() || v.mc.is_some() || v.relation.is_some() || v.ui.group.is_some())
    });
    use crate::assembly_view::PatternDialogKind;
    type Open = fn(&mut AssemblyView, &mut gpui_kit::Window, &mut gpui_kit::Context<AssemblyView>);
    let cases: [(&str, Open, (bool, bool, bool)); 11] = [
        ("no dialog", |_, _, _| {}, (false, false, false)),
        ("a mate opened again", |v, w, cx| v.edit_mate(v.assembly(cx).unwrap().mates[0].id, w, cx), (true, false, false)),
        ("a new mate", |v, w, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx), (true, false, false)),
        ("Insert", |v, w, cx| v.toggle_insert(w, cx), (false, true, false)),
        ("Linear pattern", |v, w, cx| v.open_pattern(PatternDialogKind::Linear, w, cx), (false, false, true)),
        ("Circular pattern", |v, w, cx| v.open_pattern(PatternDialogKind::Circular, w, cx), (false, false, true)),
        ("Mirror", |v, w, cx| v.open_pattern(PatternDialogKind::Mirror, w, cx), (false, false, true)),
        ("Replicate", |v, w, cx| v.open_pattern(PatternDialogKind::Replicate, w, cx), (false, false, true)),
        ("Mate connector", |v, w, cx| v.open_mc(None, w, cx), (false, false, true)),
        ("Group", |v, _, cx| v.open_group(None, vec![], vec![], cx), (false, false, true)),
        ("Gear", |v, w, cx| v.open_relation(noshape_model::assembly::RelationType::Gear, None, w, cx), (false, false, true)),
    ];
    for (name, open, shown) in cases {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| open(v, w, cx))).unwrap();
        settle(cx, window, &view);
        if name == "Insert" {
            wait_until(cx, window, &view, |v, _| v.catalog.studios.iter().any(|s| s.name == "Part Studio 1" && s.parts.len() == 2));
        }
        assert_eq!(dialogs(cx), shown, "{name}: open");
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = v.debug_bounds("inst-row Part 2 <1>").expect("the instance's row");
        let at = gpui_kit::point(b.left() + px(60.), b.center().y);
        v.simulate_mouse_move(at, None, Modifiers::default());
        v.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        v.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        settle(cx, window, &view);
        assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "{name}: the row's menu");
        assert_eq!(dialogs(cx), shown, "{name}: open beside the menu");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        settle(cx, window, &view);
        assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "{name}: the menu closed");
        assert_eq!(dialogs(cx), (false, false, false), "{name}: the dialog after one Escape");
        assert_eq!(saved(cx), before, "{name}: the assembly");
        if ["Linear pattern", "Circular pattern", "Mirror", "Replicate"].contains(&name) {
            assert!(cx.update(|cx| view.read(cx).selected.is_empty()), "{name}: nothing stays selected");
        }
    }
}

/// A folder's row stays filled while its right-click menu is open, wherever the pointer goes (v0.4.118; qa 12-27).
#[gpui::test]
fn an_open_folder_menu_keeps_its_row_filled(cx: &mut TestAppContext) {
    let path = document(cx, "menu-folder-lit", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let folder = view.update(cx, |v, cx| {
        let ids: Vec<InstanceId> = v.assembly(cx).unwrap().instances.iter().map(|i| i.id).collect();
        v.edit("Add selection to folder", cx, |a| a.add_folder(&ids, &[])).expect("a folder")
    });
    settle(cx, window, &view);
    let name = cx.update(|cx| view.read(cx).assembly(cx).unwrap().folders[0].name.clone());
    let id: &'static str = Box::leak(format!("folder-row {name}").into_boxed_str());
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = v.debug_bounds(id).expect("the folder's row");
    let at = gpui_kit::point(b.left() + px(60.), b.center().y);
    v.simulate_mouse_move(at, None, Modifiers::default());
    v.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    v.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    v.simulate_mouse_move(gpui_kit::point(at.x + px(500.), at.y), None, Modifiers::default());
    settle(cx, window, &view);
    let held = |cx: &mut TestAppContext| cx.update(|cx| (crate::os_menu::is_open(cx), view.read(cx).menu_on(&MenuRow::Folder(folder))));
    assert_eq!(held(cx), (true, true), "(its menu open, its row filled)");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    settle(cx, window, &view);
    assert_eq!(held(cx), (false, false), "(its menu open, its row filled) after Escape");
}

/// Live reach-1118 (feel 3D): a mate connector lights 22–23 px across and 14–15 px down from its origin on a top
/// face's centre in the isometric view, 22 across and 16–21 down on a vertex, and wins over the vertex throughout.
#[gpui::test]
fn a_mate_connector_reaches_as_live_and_wins_over_its_vertex(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "mc-reach", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        let top = call(ctx, "assembly_entities", json!({ "instance": "Part 1 <1>", "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let corner = call(ctx, "assembly_entities", json!({ "instance": "Part 1 <1>", "kind": "vertices", "at": [[40, 0, 10]] }))["vertices"][0]["id"].clone();
        call(ctx, "assembly_mate_connector", json!({ "on": { "instance": "Part 1 <1>", "entity": top, "inference": "center" } }));
        call(ctx, "assembly_mate_connector", json!({ "on": { "instance": "Part 1 <1>", "entity": corner, "inference": "vertex" } }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.8, s.x / s.y);
                vp.request_frame(cx);
            });
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    assert_eq!(cx.update(|cx| view.read(cx).overlay_connectors.len()), 2, "both connectors shown");
    let origins: Vec<DVec2> = cx.update(|cx| {
        let v = view.read(cx);
        let ids = v.overlay_connectors.clone();
        ids.iter().map(|o| {
            let super::OverlayConnector::Assembly(id) = o else { panic!("an assembly connector") };
            v.result.connectors.iter().find(|c| c.id == *id).and_then(|c| c.frame).map(|f| v.viewport.read(cx).project(f.origin).unwrap()).unwrap()
        }).collect()
    });
    // Our reach (scanned in 1 px steps): 22 right, 23 left, 15 up and down on both; live's 16–21 down on a vertex is a
    // Part Studio's hold (an assembly has none, live reach-1118).
    for (i, o) in origins.iter().enumerate() {
        let reach = [(DVec2::X, 22.0, 25.0), (-DVec2::X, 22.0, 25.0), (DVec2::Y, 14.0, 18.0), (-DVec2::Y, 14.0, 18.0)];
        for (dir, lit, past) in reach {
            for d in [0.0, 4.0, 8.0, lit] {
                move_to(cx, window, &view, *o + dir * d);
                let (ov, hover) = cx.update(|cx| (view.read(cx).hover_overlay, view.read(cx).hover.as_ref().map(|t| t.kind)));
                assert_eq!((ov, hover), (Some(OverlayPick::Connector(i)), None), "connector {i}, {d} px along {dir:?}: the connector, not what is under it");
            }
            move_to(cx, window, &view, *o + dir * past);
            assert_ne!(cx.update(|cx| view.read(cx).hover_overlay), Some(OverlayPick::Connector(i)), "connector {i}, {past} px along {dir:?}: past its reach");
        }
    }
}

/// Live asm-views2-1118: dragging a section view's arrow moves its plane in 0.1 mm steps, its value in a box at the
/// arrow and its caps the tan hatched preview on every instance while dragged; after release the box stays, focused,
/// its text selected.
#[gpui::test]
fn a_section_arrows_drag_steps_by_a_tenth_of_a_mm_and_leaves_its_value_box_focused(cx: &mut TestAppContext) {
    use gpui_kit::Focusable as _;
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "section-arrow", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let (lo, hi) = v.result.bounds().unwrap();
            v.viewport.update(cx, |vp, cx| {
                let s = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.8, s.x / s.y);
                vp.request_frame(cx);
            });
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    // Section view on Part 1's top face: the plane through its centroid, the arrow along its normal.
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    move_to(cx, window, &view, (lo + hi) * 0.5 - DVec2::new(0.0, (hi.y - lo.y) * 0.2));
    assert_eq!(cx.update(|cx| view.read(cx).hover.as_ref().map(|t| t.kind)), Some(crate::scene_builder::PickKind::Face), "Part 1's top face hovered");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_section(w, cx))).unwrap();
    settle(cx, window, &view);
    // The arrow's head (60–85 px from the base along the plane's direction) and its direction on screen.
    let (head, along) = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.ui.section.as_ref().unwrap();
        let pl = &s.planes[s.dialog.as_ref().unwrap().active];
        let vp = v.viewport.read(cx);
        let wpp = vp.camera.world_per_pixel(vp.size().y.max(1.0));
        let (b, h) = (vp.project(pl.base()).unwrap(), vp.project(pl.base() + pl.dir() * 72.0 * wpp).unwrap());
        (h, (h - b).normalize())
    });
    move_to(cx, window, &view, head);
    assert_eq!(cx.update(|cx| view.read(cx).hover_overlay), Some(OverlayPick::Section(crate::assembly_scene::SectionHandle::Arrow)), "the arrow hovered");
    let down = at_window(cx, &view, head);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
    for k in 1..=6 {
        let p = at_window(cx, &view, head - along * (5.0 * f64::from(k)));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::default());
        frames(cx, window, &view);
        cx.update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| {
                let d = v.ui.section_drag.clone().expect("dragging the arrow");
                if !d.moved {
                    return;
                }
                let tenths = d.value * 1e4;
                assert!((tenths - tenths.round()).abs() < 1e-6, "{k}: the plane moved in 0.1 mm steps: {} mm", d.value * 1e3);
                assert!(v.render_section_value(cx).is_some(), "{k}: the value box at the arrow");
                let active = v.ui.section.as_ref().unwrap().dialog.as_ref().unwrap().active;
                assert!(v.viewport.read(cx).scene().clip_selected[active], "{k}: the caps the tan hatched preview");
            })
        })
        .unwrap();
    }
    let value = cx.update(|cx| view.read(cx).ui.section_drag.as_ref().map(|d| d.value)).expect("still dragging");
    assert!(value < -1e-3, "a 30 px drag against the arrow moved the plane back: {} mm", value * 1e3);
    let up = at_window(cx, &view, head - along * 30.0);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(up, MouseButton::Left, Modifiers::default());
    settle(cx, window, &view);
    cx.update_window(window, |_, w, cx| {
        let v = view.read(cx);
        assert!(v.ui.section_drag.is_none(), "the drag ended");
        let sv = v.ui.section_value.as_ref().expect("the value box stays after release");
        let st = sv.input.read(cx).state().clone();
        let st = st.read(cx);
        let text = st.value().to_string();
        assert_eq!(text, format!("{:.1} mm", value * 1e3), "the dragged value, one decimal");
        assert!(st.focus_handle(cx).is_focused(w), "the box focused");
        assert_eq!(st.selected_range().len(), text.len(), "its text selected");
        let active = v.ui.section.as_ref().unwrap().dialog.as_ref().unwrap().active;
        assert!(v.viewport.read(cx).scene().clip_selected[active], "the caps tan while the dialog is open (live: the part's colour after ✓)");
    })
    .unwrap();
}

/// Interaction-feel "Suppressed mate" (live assembly/198; live2 fields.json mateList.suppressed): a suppressed mate
/// stays listed, grey (inactive) italic struck through, its tooltip "Fastened 1 (Suppressed)".
#[gpui::test]
fn a_suppressed_mate_row_is_grey_and_its_tooltip_says_suppressed(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "mate-suppressed");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.edit("Suppress", cx, |a| a.mates[0].suppressed = true);
    }));
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mate-row Fastened 1").is_some(), "still listed");
    cx.update(|cx| {
        let v = view.read(cx);
        let m = v.assembly(cx).unwrap().mates[0].clone();
        assert_eq!(v.mate_tooltip(&m).lines().next(), Some("Fastened 1 (Suppressed)"));
    });
    assert_eq!(super::feature_row_color(true, true, false), noshape_ui::role::text_faint(), "grey as an inactive row");
}

/// Interaction-feel "Failed mate's marks" (live2 errors-1118/1119): a Fastened mate between two fixed parts that it
/// can't hold fails; its tooltip reads "Fastened 1 has error: …" and each fixed part's icon carries the ⚠ badge
/// ("More than one part is fixed").
#[gpui::test]
fn a_failed_mate_between_fixed_parts_is_marked(cx: &mut TestAppContext) {
    let path = document(cx, "mate-failed", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": true }));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b }, "offset": { "x": "30 mm" } }));
    });
    let (window, view) = open_from_top_when(cx, &path, |v| v.result.mates.first().is_some_and(|s| !s.ok));
    cx.update(|cx| {
        let v = view.read(cx);
        let m = v.assembly(cx).unwrap().mates[0].clone();
        let tip = v.mate_tooltip(&m);
        assert!(tip.starts_with("Fastened 1 has error: "), "{tip}");
    });
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for name in ["Part 1 <1>", "Part 2 <1>"] {
        assert!(vcx.debug_bounds(format!("fixed {name}").leak()).is_some(), "{name}'s fixed icon");
        assert!(vcx.debug_bounds(format!("fixed-warning {name}").leak()).is_some(), "{name}'s ⚠");
    }
}

/// qa ERR-LIST-TOOLTIP-CHROME (live errors-1123 mates): a failing mate's row flyout lists every row of its dialog,
/// unticked, under its "has error" title, not the type alone.
#[gpui::test]
fn a_failed_mates_flyout_lists_every_row(cx: &mut TestAppContext) {
    use crate::assembly_flyout::FlyRow;
    let path = document(cx, "mate-failed-flyout", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": true }));
        call(ctx, "assembly_mate", json!({ "type": "revolute", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b } }));
    });
    let (_window, view) = open_from_top_when(cx, &path, |v| v.result.mates.first().is_some_and(|s| !s.ok));
    cx.update(|cx| {
        let v = view.read(cx);
        let m = v.assembly(cx).unwrap().mates[0].clone();
        let (head, rows) = v.mate_flyout(&m);
        assert!(head.starts_with("Revolute 1 has error: "), "{head}");
        assert_eq!(rows, vec![FlyRow::Text("Revolute".into()), FlyRow::Check("Offset".into(), false), FlyRow::Check("Limits".into(), false)]);
    });
}

/// Live errors-1123 mates: a failed mate's title too long for the flyout's 400 px goes on below, inside its sides.
#[gpui::test]
fn a_long_title_wraps_in_the_mates_flyout(cx: &mut TestAppContext) {
    // Then here, in Classic.
    noshape_ui_test_support::run_in_each_theme(module_path!(), "a_long_title_wraps_in_the_mates_flyout", crate::theme::set_dark);
    const MATE: &str = "Fastened between the two fixed blocks";
    let path = document(cx, "mate-flyout-long", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
        let (a, b) = (top(ctx, "Part 1 <1>"), top(ctx, "Part 2 <1>"));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": true }));
        call(ctx, "assembly_mate", json!({ "type": "fastened", "a": { "instance": "Part 1 <1>", "entity": a }, "b": { "instance": "Part 2 <1>", "entity": b }, "offset": { "x": "30 mm" } }));
        call(ctx, "assembly_rename", json!({ "feature": "Fastened 1", "name": MATE }));
    });
    let (window, _view) = open_from_top_when(cx, &path, |v| v.result.mates.first().is_some_and(|s| !s.ok));
    draw(cx, window);
    let mut w = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = w.debug_bounds(format!("mate-row {MATE}").leak()).expect("the mate's row");
    w.simulate_mouse_move(row.center(), None, Modifiers::default());
    for _ in 0..40 {
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let mut w = gpui_kit::VisualTestContext::from_window(window, cx);
    let (tip, title) = (w.debug_bounds("mate-flyout").expect("its flyout"), w.debug_bounds("mate-flyout-title").expect("the title"));
    let side = noshape_ui::tip_side(4.);
    assert!(tip.size.width <= px(400.), "{tip:?}");
    assert!(title.left() >= tip.left() + side && title.right() <= tip.right() - side, "{title:?} inside {tip:?}");
    assert!(title.size.height >= noshape_ui::text_line(18.) * 2., "on two lines: {title:?}");
    // Its fields' lines run its full width; Classic's stop at live's 212 px.
    let field = w.debug_bounds("mate-flyout-field").expect("the type's field");
    let width = if noshape_ui::floating() { tip.size.width - side * 2. } else { px(212.) };
    assert_eq!(field.size.width, width, "{field:?} in {tip:?}");
}

/// Interaction-feel "Graphics → list (2)": a part hovered in the graphics area lights nothing in the instance list
/// (no hovered or related row) and opens no flyout.
#[gpui::test]
fn a_part_hovered_in_the_graphics_lights_nothing_in_the_list(cx: &mut TestAppContext) {
    let (window, view) = mated_blocks(cx, "graphics-to-list");
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    crate::ui_script::clear_tooltip();
    move_to(cx, window, &view, (lo + hi) * 0.5);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.hover.is_some(), "the part is hovered");
        assert!(v.ui.list_hover.is_none() && v.related_instances(cx).is_empty(), "no row lit");
    });
    assert_eq!(crate::ui_script::shown_tooltip(), None, "no flyout");
}

/// Interaction-feel "Insert preview": an inserted instance follows the pointer, selected (the solid orange) and drawn
/// see-through for its hidden edges; a click drops it there, deselected, and the pointer moves on without it.
#[gpui::test]
fn an_inserted_instance_follows_the_pointer_and_a_click_drops_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "insert-preview", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let pin = cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 2 <1>")).unwrap().id);
    cx.update(|cx| view.update(cx, |v, cx| v.start_placing(vec![pin], cx)));
    // Its box centre on screen (it is placed with that centre on the pointer's ray over empty space).
    let centre = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let (lo, hi) = v.result.instance_bounds(pin).unwrap();
            v.viewport.read(cx).project((lo + hi) * 0.5).unwrap()
        })
    };
    let (a, b) = (DVec2::new(70.0, 70.0), DVec2::new(150.0, 100.0));
    for at in [a, b] {
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, cx| v.viewport.read(cx).project({
            let (lo, hi) = v.result.instance_bounds(pin).unwrap();
            (lo + hi) * 0.5
        }).is_some_and(|c| (c - at).length() < 1.0));
        let c = centre(cx);
        assert!((c - at).length() < 1.0, "on the pointer at {at:?}: {c:?}");
        cx.update(|cx| {
            let v = view.read(cx);
            assert_eq!(v.placing.as_deref(), Some(&[pin][..]), "still following");
            assert_eq!(v.selected, vec![pin], "selected: drawn orange");
            assert!(v.scene_options(cx).xray_tops.contains(&pin), "its hidden edges show through");
        });
    }
    let w = at_window(cx, &view, b);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| v.placing.is_none());
    settle(cx, window, &view);
    let dropped = centre(cx);
    assert!((dropped - b).length() < 1.0, "dropped where it was: {dropped:?}");
    cx.update(|cx| assert!(!view.read(cx).selected.contains(&pin), "deselected once placed"));
    move_to(cx, window, &view, a);
    let after = centre(cx);
    assert!((after - dropped).length() < 1e-6, "it stays when the pointer moves on: {after:?}");
}

/// Live hm1226-asm-bomrows4 s15-s24: a Part Studio inserted a second time and dropped with a click keeps its parts as in
/// the studio, their box's centre at the pointer; a third copy likewise.
#[gpui::test]
fn a_studio_inserted_again_is_dropped_as_one(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "insert-studio-again", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    wait_until(cx, window, &view, |v, _| v.catalog.studios.iter().any(|s| s.name == "Part Studio 1" && s.parts.len() == 2));
    for (at, copy) in [(DVec2::new(150.0, 100.0), 2), (DVec2::new(110.0, 180.0), 3)] {
        cx.update(|cx| view.update(cx, |v, cx| {
            let studio = v.catalog.studios.iter().find(|s| s.name == "Part Studio 1").unwrap().clone();
            v.insert_studio_parts(studio, cx);
        }));
        let ids = cx.update(|cx| view.read(cx).placing.clone()).expect("on the pointer");
        assert_eq!(ids.len(), 2, "both parts, copy {copy}");
        let centre = |v: &AssemblyView, cx: &gpui_kit::App| {
            let boxes = ids.iter().filter_map(|id| v.result.instance_bounds(*id)).reduce(|(a, b), (lo, hi)| (a.min(lo), b.max(hi)));
            boxes.and_then(|(lo, hi)| v.viewport.read(cx).project((lo + hi) * 0.5))
        };
        wait_until(cx, window, &view, |v, _| ids.iter().all(|id| v.result.instance_bounds(*id).is_some()));
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, cx| centre(v, cx).is_some_and(|c| (c - at).length() < 1.0));
        let w = at_window(cx, &view, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
        wait_until(cx, window, &view, |v, _| v.placing.is_none());
        settle(cx, window, &view);
        cx.update(|cx| {
            let v = view.read(cx);
            let places: Vec<DVec3> = ids.iter().map(|id| v.result.solved.placement(*id).unwrap().translation.into()).collect();
            assert!((places[0] - places[1]).length() < 1e-9, "copy {copy}: one place for both parts, {places:?}");
            assert!(places[0].length() > 1e-3, "copy {copy}: at the pointer, {places:?}");
        });
    }
}

/// Escape with two rows' parts on the pointer (live, 12-27): only the last row's part goes, the other leaves the pointer
/// and stays where it was inserted, the dialog open and nothing selected; the next Escape takes everything back.
#[gpui::test]
fn escape_drops_only_the_last_row_picked(cx: &mut TestAppContext) {
    let path = document(cx, "insert-rows-escape", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    wait_until(cx, window, &view, |v, _| v.catalog.studios.iter().any(|s| s.name == "Part Studio 1" && s.parts.len() == 2));
    let pick = |cx: &mut TestAppContext, part: usize| {
        cx.update(|cx| view.update(cx, |v, cx| {
            let s = v.catalog.studios.iter().find(|s| s.name == "Part Studio 1").unwrap().clone();
            v.insert_and_place(s.tab, Some(s.parts[part].clone()), cx);
            *v.ui.insert_inserted.last().unwrap()
        }))
    };
    let first = pick(cx, 0);
    wait_until(cx, window, &view, |v, _| v.result.instance_bounds(first).is_some());
    move_to(cx, window, &view, DVec2::new(150.0, 100.0));
    wait_until(cx, window, &view, |v, _| v.result.solved.placement(first).is_some_and(|p| DVec3::from(p.translation).length() > 1e-3));
    assert!(cx.update(|cx| DVec3::from(view.read(cx).result.solved.placement(first).unwrap().translation).length()) > 1e-3, "on the pointer");
    let last = pick(cx, 1);
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.placing.as_deref(), Some(&[first, last][..]), "both on the pointer");
        assert_eq!(v.selected, vec![last], "only the last picked selected (live hm1227-asm-insert-esc1 s7)");
    });
    let escape = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.on_cancel(&crate::actions::Cancel, w, cx))).unwrap();
    escape(cx);
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        let a = v.assembly(cx).unwrap();
        assert!(a.instance(last).is_none() && a.instance(first).is_some(), "only the last row's part is gone");
        assert!(DVec3::from(a.instance(first).unwrap().placement.translation).length() < 1e-9, "the first is where its row inserted it");
        assert!(v.insert_open && v.placing.is_none() && v.selected.is_empty(), "the dialog open, nothing on the pointer or selected");
        assert_eq!(v.inserted_count(cx), 1);
        assert!(v.history_state(cx).1, "Redo is on");
    });
    // Redo (live hm1228-asm-insert-redo): the part is back at its place, not on the pointer or selected; Redo off again.
    assert!(cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.redo_dropped_insert(w, cx))).unwrap());
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        let back = v.assembly(cx).unwrap().instance(last).expect("the part is back");
        assert!(DVec3::from(back.placement.translation).length() < 1e-9, "where its row inserted it");
        assert!(v.insert_open && v.placing.is_none() && v.selected.is_empty(), "nothing on the pointer or selected");
        assert_eq!((v.inserted_count(cx), v.history_state(cx).1), (2, false));
    });
    let third = pick(cx, 1);
    settle(cx, window, &view);
    escape(cx);
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.assembly(cx).unwrap().instance(third).is_none() && v.inserted_count(cx) == 2, "only the part on the pointer goes");
        assert!(v.history_state(cx).1);
    });
    escape(cx);
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(!v.insert_open && v.assembly(cx).unwrap().instances.len() == 1, "the next Escape takes everything back");
        assert_eq!(v.ui.cancelled.as_ref().map(|c| c.message), Some("Assembly insertion has been cancelled."));
    });
    // ✓ after an Escape: Redo is off, and the assembly keeps what stayed.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    let kept = pick(cx, 0);
    let dropped = pick(cx, 1);
    settle(cx, window, &view);
    escape(cx);
    settle(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).history_state(cx).1), "Redo is on until the dialog's ✓");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_insert(w, cx))).unwrap();
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        let a = v.assembly(cx).unwrap();
        assert!(a.instance(kept).is_some() && a.instance(dropped).is_none());
        assert!(!v.history_state(cx).1, "nothing to redo after ✓");
    });
}

/// Parts picked row by row in the Insert dialog (live hm1227-asm-insert-rows-again3 and -again4): all picked since the last
/// click follow the pointer, the last one's box centre on it, the others in their places to it. A pair picked again: the
/// part picked first in the dialog stands off by an eighth of its box for each earlier copy, the other never. ✓ without a
/// click leaves each copy its eighths off its Part Studio place, and a new dialog counts from the start.
#[gpui::test]
fn parts_picked_row_by_row_are_dropped_together(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "insert-rows-again", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    let studio_read = |cx: &mut TestAppContext| wait_until(cx, window, &view, |v, _| v.catalog.studios.iter().any(|s| s.name == "Part Studio 1" && s.parts.len() == 2));
    studio_read(cx);
    let pick = |cx: &mut TestAppContext, part: usize| {
        cx.update(|cx| view.update(cx, |v, cx| {
            let s = v.catalog.studios.iter().find(|s| s.name == "Part Studio 1").unwrap().clone();
            v.insert_and_place(s.tab, Some(s.parts[part].clone()), cx);
            *v.ui.insert_inserted.last().unwrap()
        }))
    };
    let eighth = |cx: &mut TestAppContext, part: usize| cx.update(|cx| {
        let v = view.read(cx);
        let (lo, hi) = v.catalog.studios.iter().find(|s| s.name == "Part Studio 1").unwrap().parts[part].2.unwrap();
        (hi - lo) / 8.0
    });
    let place = |cx: &mut TestAppContext, id: InstanceId| cx.update(|cx| DVec3::from(view.read(cx).result.solved.placement(id).unwrap().translation));
    let shifts = [eighth(cx, 0), eighth(cx, 1)];
    let drop_at = |cx: &mut TestAppContext, ids: &[InstanceId], at: DVec2| {
        wait_until(cx, window, &view, |v, _| ids.iter().all(|id| v.result.instance_bounds(*id).is_some()));
        let last = *ids.last().unwrap();
        let centre = move |v: &AssemblyView, cx: &gpui_kit::App| v.result.instance_bounds(last).and_then(|(lo, hi)| v.viewport.read(cx).project((lo + hi) * 0.5));
        move_to(cx, window, &view, at);
        wait_until(cx, window, &view, |v, cx| centre(v, cx).is_some_and(|c| (c - at).length() < 1.0));
        assert!(cx.update(|cx| centre(view.read(cx), cx).is_some_and(|c| (c - at).length() < 1.0)), "the last picked's centre at the pointer");
        let w = at_window(cx, &view, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
        wait_until(cx, window, &view, |v, _| v.placing.is_none());
        settle(cx, window, &view);
    };
    // Part 1 first; the pair again the same way round, then the other way round.
    for (copy, (order, at)) in [([0, 1], DVec2::new(150.0, 100.0)), ([0, 1], DVec2::new(110.0, 180.0)), ([1, 0], DVec2::new(220.0, 140.0))].into_iter().enumerate() {
        // The first already hangs on the pointer, away from its place, when the second is picked.
        let first = pick(cx, order[0]);
        wait_until(cx, window, &view, |v, _| v.result.instance_bounds(first).is_some());
        let before = place(cx, first);
        move_to(cx, window, &view, at + DVec2::new(40.0, 30.0));
        wait_until(cx, window, &view, |v, _| v.result.solved.placement(first).is_some_and(|p| (DVec3::from(p.translation) - before).length() > 1e-3));
        assert!((place(cx, first) - before).length() > 1e-3, "pair {copy}: the first follows the pointer");
        let ids = [first, pick(cx, order[1])];
        drop_at(cx, &ids, at);
        let of = |p: usize| ids[order.iter().position(|o| *o == p).unwrap()];
        let apart = place(cx, of(0)) - place(cx, of(1));
        assert!((apart - shifts[0] * copy as f64).length() < 1e-9, "pair {copy}: Part 1 off by {apart:?}, an eighth of its box is {:?}", shifts[0]);
        assert!(place(cx, of(1)).length() > 1e-3, "pair {copy}: at the pointer");
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_insert(w, cx))).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    studio_read(cx);
    let ids = [1, 1, 0, 1].map(|p| pick(cx, p));
    wait_until(cx, window, &view, |v, _| ids.iter().all(|id| v.result.instance_bounds(*id).is_some()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_insert(w, cx))).unwrap();
    settle(cx, window, &view);
    for (id, wanted) in ids.into_iter().zip([DVec3::ZERO, shifts[1], DVec3::ZERO, shifts[1] * 2.0]) {
        let at = place(cx, id);
        assert!((at - wanted).length() < 1e-9, "✓ without a click: {at:?}, wanted {wanted:?}");
    }
}

/// Interaction-feel "Short press": a press and release on a free part without moving is a click; it takes the face
/// under the pointer, and the triad stands at the click point; a drag of the triad's centre ball moves the triad, not
/// the part.
#[gpui::test]
fn a_short_press_selects_the_face_and_the_triads_ball_moves_only_the_triad(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "short-press", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let part = cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 1 <1>")).unwrap().id);
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    // Off the face's centre: the triad goes to the click point (live triad-click-1120, asm 3087's Move to origin).
    let on_part = (lo + hi) * 0.5 + DVec2::new((hi.x - lo.x) * 0.25, 0.0);
    move_to(cx, window, &view, on_part);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    let w = at_window(cx, &view, on_part);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.ui.entity_sel.is_empty());
    settle(cx, window, &view);
    let triad = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let f = v.manipulator(cx).expect("a triad");
            v.viewport.read(cx).project(f.origin).unwrap()
        })
    };
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.ui.entity_sel.len(), 1, "one entity taken");
        let (path, r) = &v.ui.entity_sel[0];
        assert_eq!(path, &vec![part], "on Part 1 <1>");
        let o = v.result.occurrences.iter().find(|o| o.top() == part).unwrap();
        assert!(o.face_refs.contains(r), "a face: {r:?}");
        assert!(v.drag.as_ref().is_none_or(|d| !d.started), "no drag");
    });
    let at = triad(cx);
    assert!((at - on_part).length() < 2.0, "the triad at the click point: {at:?} for {on_part:?}");
    let before = cx.update(|cx| view.read(cx).result.instance_bounds(part).unwrap());
    // Live triad-snap-1121: the release leaves the triad where the ball is: at the pointer, or on the inference point
    // it snapped to over a face.
    let to = at + DVec2::new(60.0, 0.0);
    // The press on the ball once its hover is in (pressed before, a slow runner's press took the part's face and dragged
    // the part, the triad on it: Windows CI 45490384199).
    move_to(cx, window, &view, at);
    wait_until(cx, window, &view, |v, _| v.manip_hover == Some(crate::assembly_scene::ManipHandle::Center));
    // Where the ball is as the button comes up (a slow runner's view may answer differently after the release).
    let ball = std::cell::Cell::new(to);
    drag_with(cx, window, &view, at, to, Modifiers::default(), |cx| {
        ball.set(cx.update(|cx| {
            let v = view.read(cx);
            v.triad_snap(to, cx).map_or(to, |s| v.viewport.read(cx).project(s.marks[s.chosen].origin).unwrap())
        }));
    });
    let (moved, ball) = (triad(cx), ball.get());
    assert!((moved - ball).length() < 2.0, "the triad followed the ball: {moved:?} for {ball:?} (pointer {to:?})");
    let after = cx.update(|cx| view.read(cx).result.instance_bounds(part).unwrap());
    assert!((after.0 - before.0).length() < 1e-9 && (after.1 - before.1).length() < 1e-9, "the part stayed");
}

/// Live triad-snap-1121: the triad's centre ball dragged over a face sits on its inference point nearest the pointer's
/// spot in 3D, however far on screen, the triad's arrows unturned; with that point under the pointer (within the ball's
/// ~8 px ring), and over the background, it follows the pointer; released snapped, the triad stays on the point.
#[gpui::test]
fn the_triads_ball_snaps_over_a_face_and_the_release_leaves_it_on_the_point(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "ball-snap", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let on_part = (lo + hi) * 0.5 + DVec2::new((hi.x - lo.x) * 0.25, 0.0);
    move_to(cx, window, &view, on_part);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at_window(cx, &view, on_part), Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.ui.entity_sel.is_empty());
    settle(cx, window, &view);
    let triad = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).manipulator(cx).expect("a triad"));
    let start = triad(cx);
    let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(start.origin).unwrap());
    // Part 2's top face: its centre, and a spot 30 % of the way from there to a corner (the centre still nearest).
    let (centre, spot) = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 2 <1>")).unwrap().id;
        let (lo, hi) = v.result.instance_bounds(id).unwrap();
        let centre = glam::DVec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, hi.z);
        let vp = v.viewport.read(cx);
        let (c, k) = (vp.project(centre).unwrap(), vp.project(glam::DVec3::new(lo.x, lo.y, hi.z)).unwrap());
        (centre, c + (k - c) * 0.3)
    });
    let centre_px = cx.update(|cx| view.read(cx).viewport.read(cx).project(centre).unwrap());
    assert!((spot - centre_px).length() > 20.0, "the spot well off the centre on screen: {spot:?} {centre_px:?}");
    // (On a loaded host the parts' inference points can come after the open: wait for them under the spot.)
    wait_until(cx, window, &view, |v, cx| v.triad_snap(spot, cx).is_some());
    assert!(cx.update(|cx| view.read(cx).triad_snap(spot, cx).is_some()), "the face's points under the spot");
    let w = at_window(cx, &view, at);
    // (The press takes the handle the GPU pick last hovered: on a loaded host that comes frames after the move.)
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(w, None, Modifiers::default());
    wait_until(cx, window, &view, |v, _| v.manip_hover == Some(crate::assembly_scene::ManipHandle::Center));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(w, MouseButton::Left, Modifiers::default());
    let go =|cx: &mut TestAppContext, from: DVec2, to: DVec2| {
        for k in 1..=8 {
            let p = at_window(cx, &view, from + (to - from) * (f64::from(k) / 8.0));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::default());
            frames(cx, window, &view);
        }
    };
    let ball = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let f = v.manipulator(cx).unwrap();
            (f, v.viewport.read(cx).project(f.origin).unwrap(), v.drag.as_ref().is_some_and(|d| d.ball_snap.is_some()))
        })
    };
    // (Each check waits for the move to be taken, the pointer resting there and stirring a pixel: a move to where the
    // pointer already is is dropped.)
    let until = |cx: &mut TestAppContext, step: &str, to: DVec2, snapped: bool| {
        let t = std::time::Instant::now();
        let mut k = 0.0;
        while !cx.update(|cx| view.read(cx).drag.as_ref().is_some_and(|d| d.ball_snap.is_some() == snapped)) {
            if t.elapsed() >= HUNG {
                // What the snap sees there now: the ray's hit, the chosen mark and its distance on screen, the meshes.
                let why = cx.update(|cx| {
                    let v = view.read(cx);
                    let hit = v.raycast_hit(to, &[], cx).map(|(h, s)| (h.path, h.reference, s));
                    let snap = v.triad_snap(to, cx).map(|s| (s.chosen, s.marks.len(), s.marks[s.chosen].origin));
                    let meshes: Vec<usize> = v.result.occurrences.iter().map(|o| o.mesh.indices.len()).collect();
                    format!("hit {hit:?}; snap {snap:?}; meshes {meshes:?}; drag {:?}", v.drag.as_ref().map(|d| (d.ball_snap.is_some(), d.started, d.ball_at)))
                });
                panic!("{step}: snapped {snapped} at {to:?}: {:?}; {why}", ball(cx).0.origin);
            }
            k = 1.0 - k;
            let p = at_window(cx, &view, to + DVec2::new(k, 0.0));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::default());
            frames(cx, window, &view);
        }
    };
    go(cx, at, spot);
    until(cx, "check 1", spot, true);
    let (f, _, snapped) = ball(cx);
    assert!(snapped && (f.origin - centre).length() < 1e-6, "on the face's centre: {:?} for {centre:?}", f.origin);
    assert!((f.rotation.dot(start.rotation)).abs() > 1.0 - 1e-9, "the triad unturned");
    go(cx, spot, centre_px);
    until(cx, "check 2", centre_px, false);
    let (_, shown, snapped) = ball(cx);
    assert!(!snapped && (shown - centre_px).length() < 2.0, "the point under the pointer: the ball follows it ({shown:?})");
    go(cx, centre_px, spot);
    until(cx, "check 3", spot, true);
    assert!(ball(cx).2, "snapped again off the ring");
    let background = DVec2::new(40.0, 40.0);
    go(cx, spot, background);
    until(cx, "check 4", background, false);
    let (_, shown, snapped) = ball(cx);
    assert!(!snapped && (shown - background).length() < 2.0, "none over the background ({shown:?})");
    go(cx, background, spot);
    until(cx, "check 5", spot, true);
    assert!(ball(cx).2);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(at_window(cx, &view, spot), MouseButton::Left, Modifiers::default());
    settle(cx, window, &view);
    let (f, _, _) = ball(cx);
    assert!((f.origin - centre).length() < 1e-6, "released snapped, the triad on the face's centre: {:?} for {centre:?}", f.origin);
    assert!((f.rotation.dot(start.rotation)).abs() > 1.0 - 1e-9, "its arrows as before the drag");
}

/// Part 2 <1> clicked at its top face's centre in live's view of triad-click-1120 (Trimetric at 17.0 px/mm: Part 2's
/// 20 mm along X 305 px, its 10 mm height 148 px): the part and the point clicked.
fn part_2_picked_as_live(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>, InstanceId, DVec2) {
    let path = document(cx, name, |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 2);
    let part = cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 2 <1>")).unwrap().id);
    let (lo, hi) = cx.update(|cx| view.read(cx).result.instance_bounds(part).unwrap());
    let top = glam::DVec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, hi.z);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.viewport.update(cx, |vp, cx| {
                let h = vp.size().y;
                vp.camera.set_view(noshape_render::StandardView::Trimetric);
                vp.camera.target = top;
                vp.camera.distance = h / (2.0 * 17.0e3 * (vp.camera.fov_y * 0.5).tan());
                vp.request_frame(cx);
            });
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    let c = cx.update(|cx| view.read(cx).viewport.read(cx).project(top).unwrap());
    move_to(cx, window, &view, c);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    let w = at_window(cx, &view, c);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.ui.entity_sel.is_empty());
    settle(cx, window, &view);
    (window, view, part, c)
}

/// [`part_2_picked_as_live`], its triad pressed at live's press point off its centre and dragged
/// 30 px right in steps: the handle hovered at the press, the box's texts during the drag and after it, the triad's
/// centre and the part's transform before and after.
fn triad_drag_as_live(cx: &mut TestAppContext, name: &str, press: DVec2, handle: crate::assembly_scene::ManipHandle) -> (Vec<String>, String, glam::DVec3, glam::DMat4, glam::DMat4) {
    let (window, view, part, _) = part_2_picked_as_live(cx, name);
    let pose = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.occurrences.iter().find(|o| o.top() == part).unwrap().transform);
    let before = pose(cx);
    let centre = cx.update(|cx| view.read(cx).manipulator(cx).expect("a triad").origin);
    let from = cx.update(|cx| view.read(cx).viewport.read(cx).project(centre).unwrap()) + press;
    move_to(cx, window, &view, from);
    wait_until(cx, window, &view, |v, _| v.manip_hover.is_some());
    assert_eq!(cx.update(|cx| view.read(cx).manip_hover), Some(handle), "live's press point on {handle:?}");
    let down = at_window(cx, &view, from);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
    let mut during = Vec::new();
    for k in 1..=6 {
        let p = at_window(cx, &view, from + DVec2::new(5.0 * f64::from(k), 0.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::default());
        frames(cx, window, &view);
        let text = cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.render_manip_value(cx).and(v.manip_drag_text(cx)))).unwrap();
        during.extend(text);
    }
    let up = at_window(cx, &view, from + DVec2::new(30.0, 0.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(up, MouseButton::Left, Modifiers::default());
    settle(cx, window, &view);
    let after = cx.update(|cx| {
        let v = view.read(cx);
        let st = v.manip_value.as_ref().expect("the value box stays after release").input.read(cx).state().clone();
        st.read(cx).value().to_string()
    });
    (during, after, centre, before, pose(cx))
}

/// Live triad-click-1120 (3): pressed on the X arrow 52 px off the centre and dragged 30 px right, the part moves
/// 1.9 mm along X (0.1 mm steps at this zoom), unturned, with a "1.9 mm" box during the drag and after.
#[gpui::test]
fn the_triads_x_arrow_drags_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (during, after, _, before, end) = triad_drag_as_live(cx, "triad-x", DVec2::new(50.2, 14.5), crate::assembly_scene::ManipHandle::Axis(0));
    assert!(!during.is_empty() && during.last().is_some_and(|t| t == "1.9 mm"), "the box during the drag: {during:?}");
    assert_eq!(after, "1.9 mm", "the box after release");
    let moved = end.w_axis.truncate() - before.w_axis.truncate();
    assert!((moved - glam::DVec3::new(1.9e-3, 0.0, 0.0)).length() < 1e-9, "1.9 mm along X: {moved:?}");
    assert!(end.x_axis.abs_diff_eq(before.x_axis, 1e-12) && end.z_axis.abs_diff_eq(before.z_axis, 1e-12), "unturned");
}

/// Live triad-click-1120 (3b): pressed on the ring at the Z arrow's tip (91 px above the centre) and dragged 30 px
/// right, the part turns 15.0° about world Y through the triad's centre (16.8° dragged, 5° steps), with a "15 deg" box
/// during the drag and after.
#[gpui::test]
fn the_triads_z_ring_turns_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (during, after, centre, before, end) = triad_drag_as_live(cx, "triad-ring", DVec2::new(0.0, -91.3), crate::assembly_scene::ManipHandle::Ring(2));
    assert!(!during.is_empty() && during.last().is_some_and(|t| t == "15 deg"), "the box during the drag: {during:?}");
    assert_eq!(after, "15 deg", "the box after release");
    let turn = end * before.inverse();
    let (s, c) = 15f64.to_radians().sin_cos();
    assert!(turn.transform_vector3(glam::DVec3::Z).abs_diff_eq(glam::DVec3::new(s, 0.0, c), 1e-9) && turn.transform_vector3(glam::DVec3::Y).abs_diff_eq(glam::DVec3::Y, 1e-9), "15° about world Y: {turn:?}");
    assert!(turn.transform_point3(centre).abs_diff_eq(centre, 1e-9), "about the triad's centre {centre:?}: {turn:?}");
}

/// The triad's value box: its text and whether it has the keyboard with all of it selected.
fn triad_box(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) -> Option<(String, bool)> {
    cx.update_window(window, |_, window, cx| {
        let state = view.read(cx).manip_value.as_ref()?.input.read(cx).state().clone();
        let s = state.read(cx);
        let all = s.selected_range() == (0..s.value().len());
        Some((s.value().to_string(), all && gpui_kit::Focusable::focus_handle(s, cx).is_focused(window)))
    })
    .unwrap()
}

/// Part 2's triad handle pressed `press` px off the triad's centre and dragged by `by`; what the box says while held.
fn drag_handle(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, handle: crate::assembly_scene::ManipHandle, press: DVec2, by: DVec2) -> Option<(String, bool)> {
    let from = press + cx.update(|cx| view.read(cx).viewport.read(cx).project(view.read(cx).manipulator(cx).expect("a triad").origin).unwrap());
    move_to(cx, window, view, from);
    wait_until(cx, window, view, |v, _| v.manip_hover == Some(handle));
    assert_eq!(cx.update(|cx| view.read(cx).manip_hover), Some(handle), "the handle under the press");
    let mut held = None;
    drag_with(cx, window, view, from, from + by, Modifiers::default(), |cx| held = triad_box(cx, window, view));
    held
}

fn click_at(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, at: DVec2) {
    move_to(cx, window, view, at);
    cx.update(|cx| view.update(cx, |v, _| v.ui.last_click = None));
    let w = at_window(cx, view, at);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    settle(cx, window, view);
}

/// Live hm1224-asm-triaddrag, -triad2 (two takes each), -triad3: the arrow's box has the keyboard, all selected, while
/// held and after the release; the first click on empty space changes nothing; the same arrow dragged back counts on from
/// the first drag; a number typed then is the distance from where the part was before both. Esc while held takes the box
/// away, the selection stays at the next empty click and goes at the second.
#[gpui::test]
fn the_triads_box_keeps_the_keyboard_and_counts_on(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view, part, _) = part_2_picked_as_live(cx, "triad-box");
    let (x, grab, empty) = (crate::assembly_scene::ManipHandle::Axis(0), DVec2::new(50.2, 14.5), DVec2::new(40.0, 40.0));
    let place = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.occurrences.iter().find(|o| o.top() == part).unwrap().transform.w_axis.x);
    let picked = |cx: &mut TestAppContext| cx.update(|cx| (view.read(cx).selected.len(), view.read(cx).ui.entity_sel.len()));
    let before = place(cx);
    let went = |cx: &mut TestAppContext| format!("{} mm", ((place(cx) - before) * 1e4).round() / 10.0);
    let first = Some(("1.9 mm".to_string(), true));
    assert_eq!(drag_handle(cx, window, &view, x, grab, DVec2::new(30.0, 0.0)), first, "while held");
    assert_eq!(triad_box(cx, window, &view), first, "after the release");
    let triad = cx.update(|cx| view.read(cx).manipulator(cx).unwrap().origin);
    click_at(cx, window, &view, empty);
    assert_eq!((picked(cx), triad_box(cx, window, &view)), ((1, 1), first.clone()), "an empty click changes nothing");
    // Neither does a click on the triad itself (s20).
    let ball = cx.update(|cx| view.read(cx).viewport.read(cx).project(triad).unwrap());
    click_at(cx, window, &view, ball);
    assert!(cx.update(|cx| view.read(cx).ui.manip_selected).is_some(), "the triad under the click");
    assert_eq!((picked(cx), triad_box(cx, window, &view)), ((1, 1), first.clone()), "a click on the triad changes nothing");
    let other = cx.update(|cx| {
        let v = view.read(cx);
        let (path, reference) = v.ui.entity_sel[0].clone();
        let part_1 = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 1 <1>").unwrap().id;
        AsmPickTarget { path: vec![part_1; path.len()], reference, kind: PickKind::Face, occ: 0, anchor: None }
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let selected = v.selected.clone();
        v.ui.after_triad_drag = Some((AfterTriadDrag::Settled, selected));
        v.ui.last_click = None;
        v.click_select(Some(other), empty, false, w, cx);
    }))
    .unwrap();
    settle(cx, window, &view);
    assert_eq!((picked(cx), triad_box(cx, window, &view)), ((1, 1), first), "nor does one on the other part's face (live hm1224-asm-triad4)");
    assert_eq!(cx.update(|cx| view.read(cx).manipulator(cx).unwrap().origin), triad);

    let held = drag_handle(cx, window, &view, x, grab, DVec2::new(-10.0, 0.0));
    let left = went(cx);
    assert!(place(cx) > before && left != "1.9 mm", "part of the way back: {left}");
    assert_eq!((held, triad_box(cx, window, &view)), (Some((left.clone(), true)), Some((left, true))), "the whole way, not the last drag's");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("12");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("enter");
    settle(cx, window, &view);
    assert_eq!((went(cx), triad_box(cx, window, &view)), ("12 mm".into(), Some(("12 mm".into(), true))), "typed: from where it was before both drags");

    let from = grab + cx.update(|cx| view.read(cx).viewport.read(cx).project(view.read(cx).manipulator(cx).unwrap().origin).unwrap());
    move_to(cx, window, &view, from);
    wait_until(cx, window, &view, |v, _| v.manip_hover == Some(x));
    drag_with(cx, window, &view, from, from - DVec2::new(30.0, 0.0), Modifiers::default(), |cx| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        assert!(cx.update(|cx| view.read(cx).manip_value.is_none() && view.read(cx).drag.is_some()), "Esc: the box goes, the drag doesn't");
    });
    assert_eq!((picked(cx), triad_box(cx, window, &view)), ((1, 1), None));
    click_at(cx, window, &view, empty);
    assert_eq!(picked(cx), (1, 1), "nor does an empty click after Esc");
    click_at(cx, window, &view, empty);
    assert_eq!(picked(cx), (0, 0), "the second one clears the selection");
}

/// Live hm1224-asm-triad2 s32-s39 (two takes): Esc after a drag takes the keyboard out of the box, which stays; the next empty
/// click keeps the selection and leaves the keyboard where it is.
#[gpui::test]
fn esc_in_the_triads_box_leaves_it_and_a_click_does_not_come_back(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view, _, _) = part_2_picked_as_live(cx, "triad-box-esc");
    let picked = |cx: &mut TestAppContext| cx.update(|cx| (view.read(cx).selected.len(), view.read(cx).ui.entity_sel.len()));
    drag_handle(cx, window, &view, crate::assembly_scene::ManipHandle::Axis(0), DVec2::new(50.2, 14.5), DVec2::new(30.0, 0.0));
    assert_eq!(triad_box(cx, window, &view), Some(("1.9 mm".into(), true)), "after the release");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    settle(cx, window, &view);
    assert_eq!((picked(cx), triad_box(cx, window, &view)), ((1, 1), Some(("1.9 mm".into(), false))), "after Esc");
    click_at(cx, window, &view, DVec2::new(40.0, 40.0));
    assert_eq!((picked(cx), triad_box(cx, window, &view)), ((1, 1), Some(("1.9 mm".into(), false))), "after an empty click");
}

/// Live hm1224-asm-triad3 (two takes): 7 typed while an arrow is held stays in its box, the part going on with the
/// pointer and staying where it's let go; Enter while held puts the drag's value back, the part unmoved by it.
#[gpui::test]
fn a_number_typed_while_an_arrow_is_held_is_never_applied(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view, part, _) = part_2_picked_as_live(cx, "triad-held-typing");
    let (x, grab) = (crate::assembly_scene::ManipHandle::Axis(0), DVec2::new(50.2, 14.5));
    let place = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.occurrences.iter().find(|o| o.top() == part).unwrap().transform.w_axis.x);
    for enter in [false, true] {
        let from = grab + cx.update(|cx| view.read(cx).viewport.read(cx).project(view.read(cx).manipulator(cx).unwrap().origin).unwrap());
        move_to(cx, window, &view, from);
        wait_until(cx, window, &view, |v, _| v.manip_hover == Some(x));
        let mut at_typing = f64::NAN;
        drag_with(cx, window, &view, from, from + DVec2::new(30.0, 0.0), Modifiers::default(), |cx| {
            let dragged = triad_box(cx, window, &view);
            at_typing = place(cx);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("7");
            assert_eq!(triad_box(cx, window, &view).map(|b| b.0).as_deref(), Some("7"));
            if enter {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("enter");
                frames(cx, window, &view);
                assert_eq!(triad_box(cx, window, &view), dragged, "Enter: the drag's value again");
            }
            assert_eq!(place(cx), at_typing, "typing moves nothing");
            let on = at_window(cx, &view, from + DVec2::new(40.0, 0.0));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(on, Some(MouseButton::Left), Modifiers::default());
            frames(cx, window, &view);
            assert!(place(cx) > at_typing, "the part goes on with the pointer");
            let text = triad_box(cx, window, &view).unwrap().0;
            assert_eq!(text == "7", !enter, "{text}");
        });
        assert!(place(cx) >= at_typing - 1e-9, "the part stays where it was let go");
        assert_eq!(triad_box(cx, window, &view).unwrap().0 == "7", !enter, "after the release");
    }
}

/// Live hm1224-asm-triaddrag s72, s104 (two takes), -triad5: a ring turned the negative way shows its angle without a
/// minus, turned again it counts on from the first drag's start, a typed angle keeps the side it stands on, and the turned part picked again has its triad along its own axes.
#[gpui::test]
fn a_ring_shows_no_minus_and_a_picked_parts_triad_lies_on_its_axes(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view, part, c) = part_2_picked_as_live(cx, "triad-turned");
    let turned = Some(("20 deg".to_string(), true));
    let held = drag_handle(cx, window, &view, crate::assembly_scene::ManipHandle::Ring(2), DVec2::new(0.0, -91.3), DVec2::new(-30.0, 0.0));
    assert_eq!((held, triad_box(cx, window, &view)), (turned.clone(), turned));
    let x = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.occurrences.iter().find(|o| o.top() == part).unwrap().transform.x_axis.truncate());
    let (s, k) = (-20f64).to_radians().sin_cos();
    assert!(x(cx).abs_diff_eq(glam::DVec3::new(k, 0.0, -s), 1e-9), "-20° about world Y: {:?}", x(cx));

    // The ring went with the part: held where the Z arrow's tip is now and turned part of the way back, then 30 typed.
    let turn = |cx: &mut TestAppContext| -x(cx).z.atan2(x(cx).x).to_degrees();
    let tip = cx.update(|cx| {
        let v = view.read(cx);
        let m = v.manipulator(cx).unwrap();
        let on = |z: glam::DVec3| v.viewport.read(cx).project(m.origin + z * 1e-3).unwrap() - v.viewport.read(cx).project(m.origin).unwrap();
        on(m.z()) * (91.3 / on(glam::DVec3::Z).length())
    });
    let held = drag_handle(cx, window, &view, crate::assembly_scene::ManipHandle::Ring(2), tip, DVec2::new(15.0, 0.0));
    let left = turn(cx);
    assert!(left < -2.0 && left > -18.0, "part of the way back: {left}");
    assert_eq!(held, Some((format!("{} deg", (left.abs() * 1e3).round() / 1e3), true)), "the whole turn from the start");
    for typed in [30.0, 20.0] {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_input(&typed.to_string());
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("enter");
        settle(cx, window, &view);
        assert!((turn(cx) + typed).abs() < 1e-6, "{typed} typed, on the side it stands on: {}", turn(cx));
    }
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| {
        v.clear_selection();
        v.refresh_scene(false, cx);
    }))
    .unwrap();
    settle(cx, window, &view);
    click_at(cx, window, &view, c);
    let triad = cx.update(|cx| view.read(cx).manipulator(cx).expect("a triad"));
    assert!(triad.x().abs_diff_eq(x(cx), 1e-9), "along the part's X: {:?} for {:?}", triad.x(), x(cx));
}

/// Qa EXPLODE-DRAG-NO-STEP-DIALOG / FEEL-EXPLODE-PICKED-INSTANCE-LOOK (live workflow 24 s03-s10): editing an exploded
/// view, a click on Part 2's top face selects the whole part; its hovered Z arrow keeps the hollow stroke, slate edged
/// with a (117, 152, 200) core; dragged up, the "Explode step" dialog opens (the runner sees it and its Distance) with
/// the arrow on the moved part; a committed 30 mm names it "Explode step 1".
#[gpui::test]
fn an_explode_drag_opens_its_step_dialog_with_the_arrow_on_the_moved_part(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "an_explode_drag_opens_its_step_dialog_with_the_arrow_on_the_moved_part", crate::theme::set_dark) {
        return;
    }
    use noshape_render::state;
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "explode-drag", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let part = cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 2 <1>")).unwrap().id);
    let (lo, hi) = cx.update(|cx| view.read(cx).result.instance_bounds(part).unwrap());
    let top = glam::DVec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, hi.z);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.add_exploded_view(cx);
            v.viewport.update(cx, |vp, cx| {
                let h = vp.size().y;
                vp.camera.set_view(noshape_render::StandardView::Trimetric);
                vp.camera.target = top;
                vp.camera.distance = h / (2.0 * 17.0e3 * (vp.camera.fov_y * 0.5).tan());
                vp.request_frame(cx);
            });
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    settle(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).explode_edit), "editing Explode 1");
    let c = cx.update(|cx| view.read(cx).viewport.read(cx).project(top).unwrap());
    move_to(cx, window, &view, c);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at_window(cx, &view, c), Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.selected.is_empty());
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!((v.selected.clone(), v.ui.entity_sel.len()), (vec![part], 0), "the instance taken, no face");
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let faces = built.picks.faces_of(part);
        assert!(!faces.is_empty() && faces.iter().all(|f| scene.states[*f as usize] & state::SELECTED != 0), "every face of the part lit");
    });
    // The Z arrow's shaft, hovered.
    let (f, size) = cx.update(|cx| (view.read(cx).manipulator(cx).expect("a triad"), view.read(cx).manip_size(cx)));
    let shaft = cx.update(|cx| view.read(cx).viewport.read(cx).project(f.origin + f.z() * size * 0.4).unwrap());
    move_to(cx, window, &view, shaft);
    wait_until(cx, window, &view, |v, _| v.manip_hover.is_some());
    assert_eq!(cx.update(|cx| view.read(cx).manip_hover), Some(crate::assembly_scene::ManipHandle::Axis(2)), "the Z arrow hovered");
    move_to(cx, window, &view, shaft + DVec2::new(0.0, 0.5));
    let (px, w) = frame_pixels(cx, window, &view);
    let scale = cx.update_window(window, |_, w, _| f64::from(w.scale_factor())).unwrap();
    let near = |rgb: [i32; 3]| {
        let mut n = 0;
        let (sx, sy) = ((shaft.x * scale) as i32, (shaft.y * scale) as i32);
        for y in (sy - 30)..(sy + 30) {
            for x in (sx - 30)..(sx + 30) {
                let i = (y as usize * w + x as usize) * 4;
                let p = [i32::from(px[i + 2]), i32::from(px[i + 1]), i32::from(px[i])];
                n += usize::from((0..3).all(|k| (p[k] - rgb[k]).abs() <= 8));
            }
        }
        n
    };
    assert!(near([117, 152, 200]) > 0 && near([0x3e, 0x94, 0xff]) == 0, "live's hollow hover, not a filled blue: {} / {}", near([117, 152, 200]), near([0x3e, 0x94, 0xff]));
    // Dragged 40 px up the arrow.
    let up = cx.update(|cx| view.read(cx).viewport.read(cx).project(f.origin + f.z() * size).unwrap() - shaft).normalize();
    drag(cx, window, &view, shaft, shaft + up * 40.0);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.step_edit.is_some(), "the step's dialog open");
        let dialogs = v.ui_state(cx)["dialogs"].clone();
        assert!(dialogs.as_array().is_some_and(|d| d.iter().any(|d| d["title"] == "Explode step" && d["fields"].as_array().is_some_and(|f| f.iter().any(|f| f["label"] == "Distance")))), "the runner sees it: {dialogs}");
        assert!(!v.history_state(cx).0, "Undo off until a value is committed (live ex135-negative s11)");
        let moved = glam::DVec3::from(v.assembly(cx).unwrap().exploded_views[0].steps[0].translation);
        let arrow = v.manipulator(cx).expect("the step's arrow").origin;
        assert!(moved.z > 1e-3 && (arrow - (f.origin + moved)).length() < 1e-9, "the arrow on the moved part: {arrow:?}, moved {moved:?} from {:?}", f.origin);
        assert_eq!(v.ui_state(cx)["focus"]["label"], "Instances", "the keyboard in Instances (live ex135-fixed-part s8)");
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let value = v.step_edit.as_ref().unwrap().value.clone();
            value.update(cx, |q, cx| {
                q.state().clone().update(cx, |s, cx| {
                    cx.emit(gpui_kit::component::input::InputEvent::Focus);
                    s.set_value("30", w, cx);
                });
                q.commit_now(w, cx);
            });
        })
    })
    .unwrap();
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.step_edit.is_some(), "Enter on a new value keeps the dialog");
        assert_eq!(v.step_edit_title(cx), "Explode step 1", "named once a value is in");
        let focus = v.ui_state(cx)["focus"].clone();
        assert_eq!((&focus["label"], &focus["dialog"]), (&json!("Distance"), &json!("Explode step 1")), "the keyboard in Distance (live s16)");
        assert!(v.history_state(cx).0, "Undo on again (live ex135-negative s18)");
    });
}

/// Live asm-hover-combined-1126 (7) j7b-j7f: after an explode step is made and ✓, its instance stays selected; its own face
/// hovered lights nothing, a click on the background keeps it selected, and another instance's face still lights.
#[gpui::test]
fn after_an_explode_step_its_instance_stays_selected_and_unlit_under_the_pointer(cx: &mut TestAppContext) {
    use noshape_render::state;
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "explode-stepped", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let part = instance(cx, &view, "Part 2 <1>");
    let (lo, hi) = cx.update(|cx| view.read(cx).result.instance_bounds(part).unwrap());
    let top = glam::DVec3::new((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5, hi.z);
    cx.update(|cx| view.update(cx, |v, cx| v.add_exploded_view(cx)));
    settle(cx, window, &view);
    // (Fitted once the Exploded views panel has narrowed the graphics.)
    cx.update(|cx| view.update(cx, |v, cx| {
        let (blo, bhi) = v.result.bounds().unwrap();
        v.viewport.update(cx, |vp, cx| {
            let s = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Isometric);
            vp.camera.fit_sphere((blo + bhi) * 0.5, (bhi - blo).length() * 0.9, s.x / s.y);
            vp.request_frame(cx);
        });
        v.refresh_scene(false, cx);
    }));
    settle(cx, window, &view);
    let c = cx.update(|cx| view.read(cx).viewport.read(cx).project(top).unwrap());
    move_to(cx, window, &view, c);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at_window(cx, &view, c), Modifiers::default());
    wait_until(cx, window, &view, |v, _| !v.selected.is_empty());
    settle(cx, window, &view);
    let (f, size) = cx.update(|cx| (view.read(cx).manipulator(cx).expect("a triad"), view.read(cx).manip_size(cx)));
    let shaft = cx.update(|cx| view.read(cx).viewport.read(cx).project(f.origin + f.z() * size * 0.4).unwrap());
    move_to(cx, window, &view, shaft);
    wait_until(cx, window, &view, |v, _| v.manip_hover.is_some());
    let up = cx.update(|cx| view.read(cx).viewport.read(cx).project(f.origin + f.z() * size).unwrap() - shaft).normalize();
    drag(cx, window, &view, shaft, shaft + up * 40.0);
    cx.update(|cx| view.update(cx, |v, cx| v.accept_step_edit(cx)));
    settle(cx, window, &view);
    let moved = cx.update(|cx| glam::DVec3::from(view.read(cx).assembly(cx).unwrap().exploded_views[0].steps[0].translation));
    assert!(cx.update(|cx| view.read(cx).step_edit.is_none() && view.read(cx).explode_edit), "the step made, still editing");
    assert_eq!(cx.update(|cx| view.read(cx).selected.clone()), vec![part], "the stepped instance stays selected");
    let own = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(lo.x + (hi.x - lo.x) * 0.15, top.y, top.z) + moved).unwrap());
    move_to(cx, window, &view, own + DVec2::new(300.0, 300.0));
    settle(cx, window, &view);
    move_to(cx, window, &view, own);
    settle(cx, window, &view);
    let lit = |cx: &mut TestAppContext, name: &str| {
        let id = instance(cx, &view, name);
        cx.update(|cx| {
            let v = view.read(cx);
            let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
            let edges = built.picks.edges_of(id).into_iter().filter(|e| scene.states.get(*e as usize).is_some_and(|s| s & state::HOVER != 0)).count();
            (face_states_of(scene, built, &v.result, id) & state::HOVER, edges, scene.hover_outline)
        })
    };
    let what = cx.update(|cx| format!("hover {:?}, manip {:?}", view.read(cx).hover.as_ref().map(|t| &t.reference), view.read(cx).manip_hover));
    assert_eq!(lit(cx, "Part 2 <1>"), (0, 0, false), "its own face hovered: nothing lit (live j7b: 0 px; {what})");
    let other = cx.update(|cx| {
        let v = view.read(cx);
        let (a, b) = v.result.instance_bounds(instance_of(v, cx, "Part 1 <1>")).unwrap();
        v.viewport.read(cx).project(glam::DVec3::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5, b.z)).unwrap()
    });
    move_to(cx, window, &view, other);
    settle(cx, window, &view);
    let what = cx.update(|cx| format!("hover {:?} at {other:?}", view.read(cx).hover.as_ref().map(|t| (&t.path, &t.reference))));
    let p1 = instance(cx, &view, "Part 1 <1>");
    let on_p1 = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.as_ref().is_some_and(|t| t.path.first() == Some(&p1)));
    assert!(on_p1(cx), "Part 1 under the pointer ({what})");
    assert_ne!(lit(cx, "Part 1 <1>"), (0, 0, false), "another instance lights under the pointer (live j7d)");
    let empty = cx.update(|cx| view.read(cx).viewport.read(cx).size()) * DVec2::new(0.5, 0.85);
    move_to(cx, window, &view, empty);
    settle(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).hover.is_none()), "empty background under the pointer");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at_window(cx, &view, empty), Modifiers::default());
    settle(cx, window, &view);
    assert_eq!(cx.update(|cx| view.read(cx).selected.clone()), vec![part], "a background click keeps it selected (live j7_cleared)");
    assert!(cx.update(|cx| view.read(cx).explode_edit), "still editing");
    move_to(cx, window, &view, other);
    settle(cx, window, &view);
    let what = cx.update(|cx| {
        let v = view.read(cx);
        format!("hover {:?}, drag {:?}, manip {:?}, overlay {:?}, click {:?}, placed {:?}", v.hover.as_ref().map(|t| (&t.path, t.kind)), v.drag.as_ref().map(|d| (d.started, d.handle)), v.manip_hover, v.hover_overlay, v.manip_click.map(|c| c.0), v.ui.placed_at)
    });
    assert!(on_p1(cx), "after it, Part 1 under the pointer ({what})");
    assert_ne!(lit(cx, "Part 1 <1>"), (0, 0, false), "after it, Part 1 still lights ({what})");
}

/// Lead's ruling on qa MATE-GEAR-DRAG-TURNS-NOTHING (live workflow 25): where two instances' faces lie flush in one
/// plane, the pick goes to the free, later inserted one (live's press took the flush Part 2 there), whichever is drawn.
#[gpui::test]
fn a_flush_faces_pick_goes_to_the_later_free_instance(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "flush-pick", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        // Part 2 (60 × 20 × 10) over Part 1 (40 × 20 × 10): their tops in one plane.
        call(ctx, "assembly_transform", json!({ "instance": "Part 2 <1>", "translation": ["-100 mm", 0, 0] }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let id = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == name)).unwrap().id);
    let (p1, p2) = (id(cx, "Part 1 <1>"), id(cx, "Part 2 <1>"));
    let on_both = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.02, 0.01, 0.01)).unwrap());
    cx.update(|cx| {
        let v = view.read(cx);
        let part1 = v.raycast(on_both, &[p2], cx).expect("Part 1's top under the point");
        assert_eq!(part1.path[0], p1);
        let t = v.coplanar_tie(part1, on_both, cx);
        assert_eq!((t.path[0], t.kind), (p2, crate::scene_builder::PickKind::Face), "the flush tie goes to Part 2");
    });
    move_to(cx, window, &view, on_both);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    assert_eq!(cx.update(|cx| view.read(cx).hover.as_ref().map(|h| h.path[0])), Some(p2), "hovered: Part 2");
}

/// Live hm1224-asm-ctrlbox2 s23 (two takes): the pin a Parallel mate stood flush in the fixed block's hole, a mate
/// connector on its top, is dragged by its top 21 px from the connector; the block stays.
#[gpui::test]
fn a_part_mated_flush_in_a_fixed_parts_face_is_dragged_from_there(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-feel-flush-drag");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("asm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let starts: Value = serde_json::from_str(include_str!("../../../tests/ui-parity/starts.json")).unwrap();
    let mut ctx = Ctx::new();
    noshape_ops::ui_parity::build_start(&mut ctx, &path, &starts["pin-block-apart"]).unwrap();
    let top = |ctx: &mut Ctx, i: &str| call(ctx, "assembly_entities", json!({ "instance": i, "kind": "faces", "normal": [0, 0, 1] }))["faces"][0]["id"].clone();
    let (a, b) = (top(&mut ctx, "Part 2 <1>"), top(&mut ctx, "Part 1 <1>"));
    call(&mut ctx, "assembly_mate_connector", json!({ "on": { "instance": "Part 2 <1>", "entity": a, "inference": "center" } }));
    call(&mut ctx, "assembly_mate", json!({ "type": "parallel", "a": { "instance": "Part 2 <1>", "entity": a }, "b": { "instance": "Part 1 <1>", "entity": b } }));
    drop(ctx);
    let tab = crate::session::Session::open(&path).unwrap().doc.tabs.iter().find(|t| t.name.ends_with(" asm")).expect("the start's assembly").name.clone();
    let (window, view) = open_tab_from_top(cx, &path, &tab, false, |v| v.result.occurrences.len() == 2 && v.result.mates.iter().all(|m| m.frame_b.is_some()));
    cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, _| {
        let height = vp.size().y;
        let cam = &mut vp.camera;
        let forward = glam::DVec3::new(-0.433013, 0.75, -0.5).normalize();
        let up = (glam::DVec3::Z - forward * glam::DVec3::Z.dot(forward)).normalize();
        cam.rotation = noshape_render::Camera::look_rotation(forward, up);
        cam.target = glam::DVec3::new(0.0, 0.0, 0.020);
        cam.projection = noshape_render::Projection::Orthographic;
        cam.distance = 0.06666e-3 * height / (2.0 * (cam.fov_y * 0.5).tan());
    })));
    settle(cx, window, &view);
    let place = |cx: &mut TestAppContext, name: &str| {
        cx.update(|cx| {
            let v = view.read(cx);
            let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id;
            noshape_model::assembly::eval::placement_to_frame(&v.result.solved.placement(id).unwrap()).origin
        })
    };
    let (one, two) = (place(cx, "Part 1 <1>"), place(cx, "Part 2 <1>"));
    let press = cx.update(|cx| view.read(cx).viewport.read(cx).project(two + glam::DVec3::new(0.061, 0.001, 0.030)).unwrap());
    move_to(cx, window, &view, press);
    let over = cx.update(|cx| {
        let v = view.read(cx);
        format!("over {:?}, hover {:?}", v.hover_overlay, v.hover.as_ref().map(|h| (h.path.clone(), h.kind)))
    });
    // Released where it was pressed, it is the connector's click.
    click_at(cx, window, &view, press);
    settle(cx, window, &view);
    let (picked, what) = cx.update(|cx| {
        let v = view.read(cx);
        (!v.selected_connectors(cx).is_empty() && v.selected.is_empty(), format!("mate {:?}, parts {:?}, entities {}", v.selected_mate, v.selected, v.ui.entity_sel.len()))
    });
    assert!(picked, "clicked: the connector ({what}; {over})");
    assert!((place(cx, "Part 2 <1>") - two).length() < 1e-9, "a click moves nothing");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.clear_selection();
        v.refresh_scene(false, cx);
    }));
    cx.executor().advance_clock(std::time::Duration::from_secs(1));
    move_to(cx, window, &view, press + DVec2::new(3.0, 0.0));
    move_to(cx, window, &view, press);
    drag(cx, window, &view, press, press + DVec2::new(300.0, 44.0));
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    settle(cx, window, &view);
    let (now1, now2) = (place(cx, "Part 1 <1>"), place(cx, "Part 2 <1>"));
    assert!((now2 - two).length() > 0.005, "Part 2 is dragged: {two:?} -> {now2:?}; {over}");
    let turned = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == "Part 2 <1>").unwrap().id;
        noshape_model::assembly::eval::placement_to_frame(&v.result.solved.placement(id).unwrap()).rotation.to_scaled_axis().length()
    });
    assert!(turned < 1e-6, "live moves it without a turn (hm1224-asm-ctrlbox2 s23): {turned} rad");
    assert!((now1 - one).length() < 1e-9, "the fixed Part 1 stays: {one:?} -> {now1:?}; {over}");
    // (The pin has sunk 6.6 mm: the block stands before the connector there.)
    let at = press + DVec2::new(300.0, 44.0);
    let front = cx.update(|cx| {
        let v = view.read(cx);
        let hit = v.raycast(at, &[], cx).map(|t| t.path[0]);
        v.assembly(cx).unwrap().instances.iter().find(|i| Some(i.id) == hit).map(|i| i.name.clone())
    });
    assert_eq!(front.as_deref(), Some("Part 1 <1>"), "in front of the dragged pin");
}

/// live2 hm1229-asm-pressedge: 0.7 px inside a pin's outline the pin is lit and dragged; a pixel or more outside, over
/// the fixed block behind it, the block is lit and nothing moves. Over the background the outline still lights the pin.
#[gpui::test]
fn a_press_beside_a_parts_outline_takes_the_part_drawn_there(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-asm-feel-outline-press");
    std::fs::create_dir_all(&dir).unwrap();
    let mut starts: Value = serde_json::from_str(include_str!("../../../tests/ui-parity/starts.json")).unwrap();
    let mut wrong = Vec::new();
    for (pin_x, cases) in [(10.0, vec![(-1.2, "Part 2 <1>"), (1.2, "Part 1 <1>"), (4.0, "Part 1 <1>"), (-1.2, "Part 2 <1>")]), (60.0, vec![(-1.2, "Part 2 <1>"), (3.5, "Part 2 <1>")])] {
        let path = dir.join(format!("asm-{pin_x}.noshape"));
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
        starts["pin-block-apart"]["features"][2]["shapes"][0]["circle"] = json!([[pin_x, 0], [pin_x + 5.0, 0]]);
        noshape_ops::ui_parity::build_start(&mut Ctx::new(), &path, &starts["pin-block-apart"]).unwrap();
        let tab = crate::session::Session::open(&path).unwrap().doc.tabs.iter().find(|t| t.name.ends_with(" asm")).expect("the start's assembly").name.clone();
        let (window, view) = open_tab_from_top(cx, &path, &tab, false, |v| v.result.occurrences.len() == 2);
        settle(cx, window, &view);
        let place = |cx: &mut TestAppContext, name: &str| {
            cx.update(|cx| {
                let v = view.read(cx);
                let id = v.assembly(cx).unwrap().instances.iter().find(|i| i.name == name).unwrap().id;
                noshape_model::assembly::eval::placement_to_frame(&v.result.solved.placement(id).unwrap()).origin
            })
        };
        for (outside, expected) in cases {
            let (lo, hi) = screen_box(cx, &view, "Part 2 <1>");
            let press = DVec2::new(hi.x + outside, (lo.y + hi.y) * 0.5);
            let before = place(cx, "Part 2 <1>");
            move_to(cx, window, &view, press);
            let lit = cx.update(|cx| {
                let v = view.read(cx);
                let top = v.hover.as_ref().map(|h| h.path[0]);
                v.assembly(cx).unwrap().instances.iter().find(|i| Some(i.id) == top).map(|i| i.name.clone())
            });
            drag(cx, window, &view, press, press + DVec2::new(0.0, 60.0));
            wait_until(cx, window, &view, |v, _| v.drag.is_none());
            settle(cx, window, &view);
            let moved = (place(cx, "Part 2 <1>") - before).length() > 1e-6;
            if lit.as_deref() != Some(expected) || moved != (expected == "Part 2 <1>") {
                wrong.push(format!("pin at {pin_x} mm, {outside} px outside: lit {lit:?}, the pin moved: {moved}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live asm/hover-list-1122 a04: a click on a face shows the triad at the click, under the pointer, unlit (its ring
/// white); the ring lights once the pointer moves.
#[gpui::test]
fn a_face_clicks_triad_stays_unlit_until_the_pointer_moves(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "triad-still", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    let (lo, hi) = screen_box(cx, &view, "Part 1 <1>");
    let on = (lo + hi) * 0.5;
    move_to(cx, window, &view, on);
    wait_until(cx, window, &view, |v, _| v.hover.is_some());
    let click = at_window(cx, &view, on);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(click, Modifiers::default());
    wait_until(cx, window, &view, |v, _| v.manip_hover.is_some());
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.manipulator(cx).is_some() && v.manip_hover.is_some(), "the triad shown, its handle under the pointer");
        assert!(v.manip_click.is_some_and(|(_, f)| f != v.manipulator(cx)), "drawn unlit: the click moved it under the still pointer");
    });
    move_to(cx, window, &view, on + DVec2::new(1.0, 0.0));
    wait_until(cx, window, &view, |v, _| v.manip_click.is_none());
    assert!(cx.update(|cx| view.read(cx).manip_click.is_none() && view.read(cx).manip_hover.is_some()), "lit once the pointer moves");
}

/// Runs `go`, then frames until the view has been quiet for 900 ms (live speed-1125's "settled": the last draw before
/// 900 ms without one): the time to its last change, ms.
fn settled_ms(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, go: impl FnOnce(&mut TestAppContext)) -> f64 {
    let last = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let _watch = cx.update(|cx| {
        let last = last.clone();
        cx.observe(view, move |_, _| last.set(std::time::Instant::now()))
    });
    let t0 = std::time::Instant::now();
    last.set(t0);
    go(cx);
    while last.get().elapsed() < std::time::Duration::from_millis(900) && t0.elapsed() < std::time::Duration::from_secs(30) {
        quick_frame(cx, window, view);
    }
    (last.get() - t0).as_secs_f64() * 1000.0
}

/// One frame of real time: GPU results in, tasks run, the clock kept with the real one, the window drawn.
fn quick_frame(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) {
    let t = std::time::Instant::now();
    cx.update(|cx| view.read(cx).gpu.deliver_frames());
    cx.run_until_parked();
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(8).saturating_sub(t.elapsed()));
    cx.executor().advance_clock(t.elapsed());
}

/// An implicit connector at the centroid of instance `name`'s first planar face.
fn planar_face_connector(v: &AssemblyView, name: &str, cx: &gpui_kit::App) -> noshape_model::assembly::MateConnectorRef {
    use noshape_model::reference::{Inference, Reference};
    let id = v.assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == name)).unwrap_or_else(|| panic!("no {name}")).id;
    let occ = v.result.occurrences.iter().find(|o| o.top() == id).unwrap_or_else(|| panic!("{name} not evaluated"));
    let body = occ.context.body(&occ.body).unwrap();
    let k = body.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some()).unwrap();
    noshape_model::assembly::MateConnectorRef::on(id, Vec::new(), Reference::Implicit { on: Box::new(occ.face_refs[k].clone()), inference: Inference::Centroid })
}

/// Live's assembly rows (qa/speed-1125, software GL, medians of 5) on the scissor lift's Drive (19 instances, 19
/// mates): Bearing Mount <1> dragged 58 px (each move drawn ~280 ms later, release to settled 1305 ms), a Fastened
/// 608 <2> to the leadscrew ✓ (settled 1048 ms) and a Revolute 608 <2> to the coupler ✓ (1291 ms). The document is a
/// parity build of asm-scissor-lift (NOSHAPE_SPEED_SCISSOR, its Drive tab "Sub 6ed9b2").
#[gpui::test]
#[ignore = "T2: wall-clock timing; a release build and a parity document (NOSHAPE_SPEED_SCISSOR)"]
fn live_speed_1125_assembly_rows(cx: &mut TestAppContext) {
    use noshape_model::assembly::MateType;
    let Ok(src) = std::env::var("NOSHAPE_SPEED_SCISSOR") else { return eprintln!("NOSHAPE_SPEED_SCISSOR unset: skipped") };
    let Some(_gpu) = gpu_pointer() else { return };
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let path = noshape_ui_test_support::test_dir("noshape-speed-scissor").join("noshape-speed-scissor.noshape");
    std::fs::copy(&src, &path).unwrap();
    let (window, view) = open_tab_from_top(cx, &path, "Sub 6ed9b2", false, |v| v.result.occurrences.len() >= 19);
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| {
        let (lo, hi) = v.result.bounds().unwrap();
        v.viewport.update(cx, |vp, cx| {
            let s = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Front);
            vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
            vp.request_frame(cx);
        });
    }))
    .unwrap();
    settle(cx, window, &view);
    let id_of = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == name)).unwrap().id);
    let mount = id_of(cx, "Bearing Mount <1>");
    let placed = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.solved.placement(mount).map(|p| p.to_dmat4()));
    // A point of the mount's screen box that hovers the mount itself.
    let (lo, hi) = screen_box(cx, &view, "Bearing Mount <1>");
    let grab = (1..10).flat_map(|i| (1..10).map(move |j| lo + (hi - lo) * DVec2::new(i as f64 / 10.0, j as f64 / 10.0))).find(|p| {
        move_to(cx, window, &view, *p);
        cx.update(|cx| view.read(cx).hover.as_ref().is_some_and(|h| h.path.first() == Some(&mount)))
    });
    let grab = grab.expect("a point of Bearing Mount <1> under the pointer");
    let mut ms: [Vec<f64>; 4] = Default::default();
    let mut unmoved = 0;
    for run in 0..5 {
        let dir = if run % 2 == 0 { DVec2::new(50.0, -30.0) / 20.0 } else { DVec2::new(-50.0, 30.0) / 20.0 };
        let from = if run % 2 == 0 { grab } else { grab - dir * 20.0 };
        move_to(cx, window, &view, from);
        let p0 = placed(cx);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(at_window(cx, &view, from), MouseButton::Left, Modifiers::default());
        for k in 1..=20 {
            let before = placed(cx);
            let t0 = std::time::Instant::now();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at_window(cx, &view, from + dir * k as f64), Some(MouseButton::Left), Modifiers::default());
            while placed(cx) == before && t0.elapsed() < std::time::Duration::from_secs(3) {
                quick_frame(cx, window, &view);
            }
            if placed(cx) == before {
                unmoved += 1;
            } else {
                ms[0].push(t0.elapsed().as_secs_f64() * 1000.0);
            }
            while t0.elapsed() < std::time::Duration::from_millis(16) {
                quick_frame(cx, window, &view);
            }
        }
        let up = at_window(cx, &view, from + dir * 20.0);
        ms[1].push(settled_ms(cx, window, &view, |cx| gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(up, MouseButton::Left, Modifiers::default())));
        assert!(placed(cx) != p0, "run {run}: Bearing Mount <1> moved");
    }
    for (row, (t, other)) in [(MateType::Fastened, "T8 x 8mm Leadscrew <1>"), (MateType::Revolute, "6mm to 8mm <1>")].into_iter().enumerate() {
        for _ in 0..5 {
            let mates = cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates.len());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                v.start_mate(t, w, cx);
                let (a, b) = (planar_face_connector(v, "608 <2>", cx), planar_face_connector(v, other, cx));
                v.deliver_connector(a, w, cx);
                v.deliver_connector(b, w, cx);
            }))
            .unwrap();
            let _ = settled_ms(cx, window, &view, |_| {});
            ms[2 + row].push(settled_ms(cx, window, &view, |cx| {
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_mate(w, cx))).unwrap();
            }));
            assert_eq!(cx.update(|cx| view.read(cx).assembly(cx).unwrap().mates.len()), mates + 1, "{t:?} added");
            let doc = cx.update(|cx| view.read(cx).doc.clone());
            cx.update(|cx| doc.update(cx, |d, cx| d.undo(cx)));
            let _ = settled_ms(cx, window, &view, |_| {});
        }
    }
    let rows = [("drag: a move drawn", "~280 (286 first)"), ("drag: release, settled", "1305"), ("Fastened ✓, settled", "1048"), ("Revolute ✓, settled", "1291")];
    let mut report = vec![format!("{:<28} {:>9} {:>9}  live", "", "median", "worst")];
    for ((what, live), runs) in rows.iter().zip(&ms) {
        let mut v = runs.clone();
        v.sort_by(f64::total_cmp);
        report.push(format!("{what:<28} {:>6.1} ms {:>6.1} ms  {live}", v[v.len() / 2], v[v.len() - 1]));
    }
    report.push(format!("(moves that left the mount where it was within 3 s: {unmoved} of 100)"));
    eprintln!("{}", report.join("\n"));
    let _ = std::fs::remove_file(&path);
}

/// A face pressed with no hover before it (the ui-parity driver on a loaded host): its pick goes to the GPU, and a
/// state read until it lands sees the view busy, never the press undone.
fn press_cold(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>, name: &str, button: MouseButton) {
    let (lo, hi) = screen_box(cx, view, name);
    let w = at_window(cx, view, (lo + hi) * 0.5 - DVec2::new(0.0, (hi.y - lo.y) * 0.2));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(w, button, Modifiers::default());
    vcx.simulate_mouse_up(w, button, Modifiers::default());
}

/// Draws until the view is idle, nothing evaluating, picking or on its way to the GPU, as the UI-script driver waits
/// before a step (without asking for frames of its own).
fn idle(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) {
    let t = std::time::Instant::now();
    while cx.update(|cx| view.read(cx).ui_busy(cx) || view.read(cx).ui_frame_pending(cx)) {
        assert!(t.elapsed() < HUNG, "the view goes idle");
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Live asm-face-menu (qa run 1125-1501: ours showed no menu on a loaded host): a right-click on Part 2's face opens
/// its graphics menu once the pick is back, and until then the view reads busy.
#[gpui::test]
fn a_cold_right_click_on_a_face_reads_busy_until_its_menu_opens(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "face-menu-cold", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    idle(cx, window, &view);
    press_cold(cx, window, &view, "Part 2 <1>", MouseButton::Right);
    let open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.ctx_menu.is_some());
    assert!(cx.update(|cx| view.read(cx).ui_busy(cx)) || open(cx), "right after the press: busy or the menu open");
    wait_until(cx, window, &view, |v, cx| !v.ui_busy(cx));
    let state = cx.update(|cx| view.read(cx).ui.ctx_menu.as_ref().and_then(|(_, m, _)| crate::os_menu::menu_state(m, cx))).expect("the face menu open");
    let rows: Vec<&str> = state["rows"].as_array().map(|r| r.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    for row in ["Hide", "Select other…", "View normal to", "Delete Part 2 <1>"] {
        assert!(rows.contains(&row), "the face menu has {row}: {rows:?}");
    }
    let _ = std::fs::remove_file(&path);
}

/// Live asm-fastened-two-faces step 3 (qa run 1125-1501: ours read one connector and the dialog red): the second
/// face's click under Fastened reads busy until its connector is in, then the dialog is complete.
#[gpui::test]
fn a_cold_second_face_click_under_fastened_reads_busy_until_its_connector_is_in(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "fastened-cold", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    idle(cx, window, &view);
    let complete = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).mate.as_ref().is_some_and(|m| m.dialog.read(cx).connectors_complete()));
    press_cold(cx, window, &view, "Part 2 <1>", MouseButton::Left);
    wait_until(cx, window, &view, |v, cx| !v.ui_busy(cx));
    press_cold(cx, window, &view, "Part 1 <1>", MouseButton::Left);
    assert!(cx.update(|cx| view.read(cx).ui_busy(cx)) || complete(cx), "right after the second press: busy or both connectors in");
    wait_until(cx, window, &view, |v, cx| !v.ui_busy(cx));
    assert!(complete(cx), "both connectors in once the view is idle");
    let _ = std::fs::remove_file(&path);
}

/// Live asm-hover-combined-1126 (1) d1a: an instance selected by its row, its top face hovered: that face's boundary
/// turns from the dark amber edges to a solid #ffc368, the amber fill kept.
#[gpui::test]
fn a_selected_instances_hovered_face_lights_its_boundary(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "a_selected_instances_hovered_face_lights_its_boundary", crate::theme::set_dark) {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "selected-hover-look", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    });
    let (window, view) = open_from_top(cx, &path, 1);
    let p1 = instance(cx, &view, "Part 1 <1>");
    cx.update(|cx| view.update(cx, |v, cx| {
        let (lo, hi) = v.result.bounds().unwrap();
        v.viewport.update(cx, |vp, cx| {
            let s = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Isometric);
            vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
            vp.request_frame(cx);
        });
        v.selected = vec![p1];
        v.refresh_scene(false, cx);
    }));
    settle(cx, window, &view);
    let scale = cx.update_window(window, |_, w, _| f64::from(w.scale_factor())).unwrap();
    let centre = screen(cx, &view, [20., 10., 10.]);
    let fill_at = screen(cx, &view, [8., 15., 10.]);
    // The top face's four edges, sampled across from inside the face.
    let edges: Vec<(DVec2, DVec2)> = [[20., 0., 10.], [40., 10., 10.], [20., 20., 10.], [0., 10., 10.]].into_iter().map(|m| {
        let a = screen(cx, &view, m);
        (a, (a - centre).normalize())
    }).collect();
    let near = |c: [u8; 3], rgb: u32, tol: i16| (0..3).all(|k| (i16::from(c[k]) - ((rgb >> (16 - 8 * k)) & 0xff) as i16).abs() <= tol);
    let look = |cx: &mut TestAppContext| {
        let (px, w) = frame_pixels(cx, window, &view);
        let rgb = |p: DVec2| {
            let i = ((p.y * scale).round() as usize * w + (p.x * scale).round() as usize) * 4;
            [px[i + 2], px[i + 1], px[i]]
        };
        let across: Vec<Vec<[u8; 3]>> = edges.iter().map(|(a, d)| (-6..=6).map(|k| rgb(*a + *d * (f64::from(k) / scale))).collect()).collect();
        (across, rgb(fill_at))
    };
    let (rest, fill) = look(cx);
    assert!(near(fill, 0xf3b648, 8), "the selected fill as live's #f3b648: {fill:?}");
    assert!(rest.iter().all(|e| !e.iter().any(|c| near(*c, 0xffc368, 6))), "at rest no edge #ffc368: {rest:?}");
    let face = screen(cx, &view, [8., 5., 10.]);
    move_to(cx, window, &view, face + DVec2::new(300.0, 300.0));
    settle(cx, window, &view);
    move_to(cx, window, &view, face);
    settle(cx, window, &view);
    assert_eq!(hovered_face(cx, &view).as_deref(), Some("Part 1 <1>"), "its top under the pointer");
    let (lit, hovered_fill) = look(cx);
    for (k, e) in lit.iter().enumerate() {
        assert!(e.iter().any(|c| near(*c, 0xffc368, 6)) && !e.iter().any(|c| near(*c, 0xffc685, 3)), "edge {k} solid #ffc368 (live d1a), not the hover #ffc685: {e:?}");
    }
    assert_eq!(hovered_fill, fill, "the fill kept");
}

/// Part 1 (x 0..40, y 0..20, z 0..10) and Part 2 moved onto it (x 20..80, z 10..20), seen from the top: Part 1's top
/// shows at x 0..20, Part 2's top covers it from x 20.
fn stacked_blocks(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<AssemblyView>) {
    let path = document(cx, name, |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_transform", json!({ "instance": "Part 2 <1>", "translation": ["-80 mm", 0, "10 mm"] }));
    });
    open_from_top(cx, &path, 2)
}

fn instance(cx: &mut TestAppContext, view: &Entity<AssemblyView>, name: &str) -> noshape_model::assembly::InstanceId {
    cx.update(|cx| view.read(cx).assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == name)).unwrap().id)
}

/// An exploded view starts from where the parts stood when it was made; Reset starting position makes that their present
/// places, moving nothing by itself, and one undo takes it back (live hm1226-explode-reset, two takes).
#[gpui::test]
fn an_exploded_view_starts_from_where_the_parts_stood(cx: &mut TestAppContext) {
    let (window, view) = stacked_blocks(cx, "explode-start");
    let two = instance(cx, &view, "Part 2 <1>");
    let low = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).result.instance_bounds(two).unwrap().0 * 1e3);
    let near = |a: glam::DVec3, b: [f64; 3]| (a - glam::DVec3::from(b)).length() < 1e-3;
    let shown = |cx: &mut TestAppContext, on: Option<usize>| {
        cx.update(|cx| view.update(cx, |v, cx| v.activate_explode(on, cx)));
        settle(cx, window, &view);
        low(cx)
    };
    let made = low(cx);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.add_exploded_view(cx);
        v.push_explode_step(noshape_model::assembly::ExplodeStep::translate(vec![two], [0., 0., 0.03]), cx);
    }));
    settle(cx, window, &view);
    assert!(near(shown(cx, None), made.into()), "Done puts it back");
    cx.update(|cx| view.update(cx, |v, cx| v.edit("Move", cx, |a| a.instances.iter_mut().filter(|i| i.id == two).for_each(|i| i.placement.translation[1] += 0.04))));
    settle(cx, window, &view);
    let moved = low(cx);
    assert!(near(moved, [made.x, made.y + 40., made.z]), "moved: {moved:?}");
    let up = |p: glam::DVec3| [p.x, p.y, p.z + 30.];
    let at = shown(cx, Some(0));
    assert!(near(at, up(made)), "from where it was made: {at:?}");
    assert!(near(shown(cx, None), moved.into()), "Done: where it was moved to");
    cx.update(|cx| view.update(cx, |v, cx| v.reset_explode_start(0, cx)));
    settle(cx, window, &view);
    assert!(near(low(cx), moved.into()), "the reset moves nothing");
    let at = shown(cx, Some(0));
    assert!(near(at, up(moved)), "from its present place: {at:?}");
    shown(cx, None);
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    settle(cx, window, &view);
    let at = shown(cx, Some(0));
    assert!(near(at, up(made)), "one undo takes the reset back: {at:?}");
}

/// A model point (mm) on screen.
fn screen(cx: &mut TestAppContext, view: &Entity<AssemblyView>, mm: [f64; 3]) -> DVec2 {
    cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(mm) * 1e-3).unwrap())
}

/// The top view fitted to the instances in the graphics as they are now (a panel narrows them).
fn fit_top(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<AssemblyView>) {
    cx.update(|cx| view.update(cx, |v, cx| {
        let (lo, hi) = v.result.bounds().unwrap();
        v.viewport.update(cx, |vp, cx| {
            let s = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, s.x / s.y);
            vp.request_frame(cx);
        });
    }));
    settle(cx, window, view);
}

/// The hovered instance's name, if a face of it is hovered.
fn hovered_face(cx: &mut TestAppContext, view: &Entity<AssemblyView>) -> Option<String> {
    cx.update(|cx| {
        let v = view.read(cx);
        let t = v.hover.as_ref().filter(|t| t.kind == crate::scene_builder::PickKind::Face)?;
        let top = v.result.occurrences[t.occ].top();
        v.assembly(cx)?.instances.iter().find(|i| i.id == top).map(|i| i.name.clone())
    })
}

fn instance_of(v: &AssemblyView, cx: &gpui_kit::App, name: &str) -> noshape_model::assembly::InstanceId {
    v.assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == name)).unwrap().id
}

/// [`face_states`] from a scene.
fn face_states_of(scene: &noshape_render::Scene, built: &crate::assembly_scene::AsmBuilt, result: &noshape_model::assembly::eval::AssemblyResult, id: noshape_model::assembly::InstanceId) -> u32 {
    (1..scene.states.len() as u32)
        .filter(|i| built.picks.get(*i).is_some_and(|t| t.kind == crate::scene_builder::PickKind::Face && result.occurrences[t.occ].top() == id))
        .fold(0, |s, i| s | scene.states[i as usize])
}

/// The render states of an instance's faces, or-ed.
fn face_states(cx: &mut TestAppContext, view: &Entity<AssemblyView>, name: &str) -> u32 {
    let id = instance(cx, view, name);
    cx.update(|cx| {
        let v = view.read(cx);
        face_states_of(v.viewport.read(cx).scene(), v.built.as_ref().unwrap(), &v.result, id)
    })
}

/// Interaction-feel "Combined states in an assembly" (user P0 11-21; live REQUESTS 07:02 (1) to confirm): with Part 1
/// selected, its own face hovered takes the hover look over the selected fill; another instance's face lights alone.
#[gpui::test]
fn combined_hover_on_a_selected_instance(cx: &mut TestAppContext) {
    use noshape_render::state::{HOVER, SELECTED};
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = stacked_blocks(cx, "combined-selected");
    let p1 = instance(cx, &view, "Part 1 <1>");
    let (a, c) = (screen(cx, &view, [10., 10., 10.]), screen(cx, &view, [60., 10., 20.]));
    cx.update(|cx| view.update(cx, |v, cx| {
        v.selected = vec![p1];
        v.refresh_scene(false, cx);
    }));
    move_to(cx, window, &view, c);
    assert_eq!(hovered_face(cx, &view).as_deref(), Some("Part 2 <1>"));
    assert_eq!(face_states(cx, &view, "Part 2 <1>") & (HOVER | SELECTED), HOVER, "the other instance's face: hover only");
    assert_eq!(face_states(cx, &view, "Part 1 <1>") & (HOVER | SELECTED), SELECTED, "the selected instance unlit by it");
    move_to(cx, window, &view, a);
    assert_eq!(hovered_face(cx, &view).as_deref(), Some("Part 1 <1>"));
    assert_eq!(face_states(cx, &view, "Part 1 <1>") & (HOVER | SELECTED), HOVER | SELECTED, "its own face: hover over selected");
}

/// Live asm-hover-combined-1126 (5), (6): an isolated assembly's faded instances take no hover while "Select transparent
/// geometry" is off, Alt held or not; the instance behind one lights through it. Make transparent's part alike. A
/// hidden instance: nothing where it was.
#[gpui::test]
fn combined_hover_through_faded_and_hidden_instances(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = stacked_blocks(cx, "combined-faded");
    let (p1, p2) = (instance(cx, &view, "Part 1 <1>"), instance(cx, &view, "Part 2 <1>"));
    let (a, b, c) = (screen(cx, &view, [10., 10., 10.]), screen(cx, &view, [30., 10., 20.]), screen(cx, &view, [60., 10., 20.]));
    let at = |cx: &mut TestAppContext, p: DVec2| {
        move_to(cx, window, &view, p);
        hovered_face(cx, &view)
    };
    cx.update(|cx| view.update(cx, |v, cx| v.isolate_cmd(false, vec![p1], cx)));
    settle(cx, window, &view);
    assert_eq!(at(cx, c), None, "Isolate: the faded Part 2 takes no hover");
    assert_eq!(at(cx, b).as_deref(), Some("Part 1 <1>"), "Isolate: Part 1 lights through the faded Part 2");
    let alt = Modifiers { alt: true, ..Default::default() };
    for (p, want) in [(c, None), (b, Some("Part 1 <1>"))] {
        for k in 0..2 {
            let w = at_window(cx, &view, p + DVec2::new(f64::from(k), 0.0));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(w, None, alt);
            settle(cx, window, &view);
        }
        assert_eq!(hovered_face(cx, &view).as_deref(), want, "Isolate, Alt held: the faded Part 2 still takes no hover (live asm-hover-combined-1126 (5))");
    }
    move_to(cx, window, &view, a);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.isolate = None;
        v.isolate_cmd(true, vec![p2], cx);
    }));
    settle(cx, window, &view);
    assert_eq!(at(cx, c), None, "Make transparent: Part 2 takes no hover");
    assert_eq!(at(cx, b).as_deref(), Some("Part 1 <1>"), "Make transparent: Part 1 lights through Part 2");
    move_to(cx, window, &view, a);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.transparent = None;
        v.refresh_scene(true, cx);
        v.set_hidden(vec![p2], true, cx);
    }));
    settle(cx, window, &view);
    assert_eq!(at(cx, b).as_deref(), Some("Part 1 <1>"), "Part 2 hidden: Part 1 lights where it was");
    assert_eq!(at(cx, c), None, "Part 2 hidden: nothing where it was over nothing");
}

/// Live hm0101-asm-ysel: Y and Shift+Y take the selected instance, whatever is under the pointer; with nothing selected
/// the one whose row, or whose place in the view, is under it. Shift+Y never shows the others. One step each, nothing
/// selected after it.
#[gpui::test]
fn y_and_shift_y_take_the_selected_instance_else_the_pointed_one(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = stacked_blocks(cx, "y-selected");
    cx.update(|cx| cx.bind_keys(crate::actions::default_key_bindings()));
    let (one, two) = (instance(cx, &view, "Part 1 <1>"), instance(cx, &view, "Part 2 <1>"));
    let (on_two, empty) = (screen(cx, &view, [70., 10., 20.]), screen(cx, &view, [70., -25., 0.]));
    let hidden = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            assert!(v.selected.is_empty(), "nothing is selected after a key");
            [one, two].map(|i| v.assembly(cx).unwrap().instance(i).unwrap().hidden)
        })
    };
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let set = |cx: &mut TestAppContext, hide: [bool; 2]| {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.set_hidden(vec![one, two], false, cx);
            v.set_hidden([one, two].into_iter().zip(hide).filter_map(|(i, h)| h.then_some(i)).collect(), true, cx);
        }));
        settle(cx, window, &view);
    };
    let row_of_two = |cx: &mut TestAppContext| {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("inst-row Part 2 <1>").expect("its row").center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        settle(cx, window, &view);
        assert_eq!(cx.update(|cx| view.read(cx).ui.list_hover), Some(two));
    };
    let to = |cx: &mut TestAppContext, at: DVec2| {
        move_to(cx, window, &view, at);
        assert_eq!(cx.update(|cx| view.read(cx).ui.list_hover), None);
    };
    let press = |cx: &mut TestAppContext, chosen: Option<InstanceId>, key: &str| {
        cx.update(|cx| view.update(cx, |v, _| v.selected = chosen.into_iter().collect()));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(key);
        settle(cx, window, &view);
    };
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();

    type Point<'a> = &'a dyn Fn(&mut TestAppContext);
    let places: [(&str, Point); 3] = [("its row", &row_of_two), ("the view", &|cx| to(cx, on_two)), ("empty space", &|cx| to(cx, empty))];
    for (place, point) in places {
        set(cx, [false, false]);
        point(cx);
        let before = steps(cx);
        press(cx, Some(one), "y");
        assert_eq!((hidden(cx), steps(cx)), ([true, false], before + 1), "Y, Part 1 selected, pointer over {place}");
        set(cx, [true, true]);
        point(cx);
        let before = steps(cx);
        press(cx, Some(one), "shift-y");
        assert_eq!((hidden(cx), steps(cx)), ([false, true], before + 1), "Shift+Y, Part 1 selected, pointer over {place}");
        set(cx, [true, true]);
        point(cx);
        press(cx, None, "shift-y");
        assert_eq!(hidden(cx), [true, place == "empty space"], "Shift+Y, nothing selected, pointer over {place}");
        set(cx, [false, false]);
        point(cx);
        press(cx, None, "y");
        assert_eq!(hidden(cx), [false, place != "empty space"], "Y, nothing selected, pointer over {place}");
    }

    // Hidden already: nothing happens (live hm0101-asm-yorder); with one still shown that one goes.
    set(cx, [true, false]);
    let before = steps(cx);
    press(cx, Some(one), "y");
    assert_eq!((cx.update(|cx| view.read(cx).selected.clone()), steps(cx)), (vec![one], before), "Y, the hidden Part 1 selected");
    cx.update(|cx| view.update(cx, |v, _| v.selected = vec![one, two]));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("y");
    settle(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), ([true, true], before + 1), "Y, a hidden and a shown part selected");
}

/// Live asm-hover-combined-1126 (6): a hidden instance's hovered list row outlines it at its place in the hover colour
/// (#f0d090), its faces not drawn and not picked.
#[gpui::test]
fn a_hidden_instances_hovered_row_outlines_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = stacked_blocks(cx, "hidden-row");
    let p2 = instance(cx, &view, "Part 2 <1>");
    cx.update(|cx| view.update(cx, |v, cx| v.set_hidden(vec![p2], true, cx)));
    settle(cx, window, &view);
    let (edge, c) = (screen(cx, &view, [80., 10., 20.]), screen(cx, &view, [60., 10., 20.]));
    let scale = cx.update_window(window, |_, w, _| f64::from(w.scale_factor())).unwrap();
    let hover = |c: &[u8; 3]| c[0] >= 200 && (150..=215).contains(&c[1]) && i16::from(c[0]) - i16::from(c[2]) >= 50;
    let look = |cx: &mut TestAppContext| {
        let (px, w) = frame_pixels(cx, window, &view);
        let rgb = |p: DVec2| {
            let i = ((p.y * scale).round() as usize * w + (p.x * scale).round() as usize) * 4;
            [px[i + 2], px[i + 1], px[i]]
        };
        let across: Vec<[u8; 3]> = (-8..=8).map(|k| rgb(edge + DVec2::new(f64::from(k) / scale, 0.0))).collect();
        (across, rgb(c))
    };
    let (across, centre) = look(cx);
    assert!(!across.iter().any(hover), "hidden, its row not hovered: no outline {across:?}");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.list_hover = Some(p2);
        v.refresh_scene(false, cx);
    }));
    settle(cx, window, &view);
    let (lit, inside) = look(cx);
    assert!(lit.iter().any(hover), "its row hovered: its right side outlined in the hover colour {lit:?}");
    assert_eq!(inside, centre, "no fill inside the outline");
    move_to(cx, window, &view, c);
    assert_eq!(hovered_face(cx, &view), None, "the outlined hidden instance takes no hover");
}

/// Live REQUESTS 07:02 (7) to confirm: while Explode 1 is edited, faces light as outside it; a clicked instance shows
/// the triad at the click, which takes the hover there, and another instance's face still lights.
#[gpui::test]
fn combined_hover_while_editing_an_exploded_view(cx: &mut TestAppContext) {
    use noshape_render::state::{HOVER, SELECTED};
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = stacked_blocks(cx, "combined-explode");
    cx.update(|cx| view.update(cx, |v, cx| v.add_exploded_view(cx)));
    settle(cx, window, &view);
    fit_top(cx, window, &view);
    let (a, c) = (screen(cx, &view, [10., 10., 10.]), screen(cx, &view, [60., 10., 20.]));
    move_to(cx, window, &view, a);
    assert_eq!(hovered_face(cx, &view).as_deref(), Some("Part 1 <1>"));
    move_to(cx, window, &view, c);
    assert_eq!(hovered_face(cx, &view).as_deref(), Some("Part 2 <1>"));
    let w = at_window(cx, &view, c);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    // (Its triad drawn before the pointer moves on to it, and its pick back, however late a loaded runner has them:
    // Windows CI par-test.)
    wait_until(cx, window, &view, |v, _| v.triad.is_some());
    settle(cx, window, &view);
    move_to(cx, window, &view, c + DVec2::new(3.0, 0.0));
    wait_until(cx, window, &view, |v, _| v.manip_hover.is_some());
    assert!(cx.update(|cx| view.read(cx).manip_hover.is_some()), "the triad at the click takes the hover");
    assert_eq!(face_states(cx, &view, "Part 2 <1>") & (HOVER | SELECTED), SELECTED);
    move_to(cx, window, &view, a);
    assert_eq!(hovered_face(cx, &view).as_deref(), Some("Part 1 <1>"), "another instance's face lights");
}

/// Live rp517-parts-pin s9: a click Replicate's scope field refuses still takes the keyboard from the field (focus none),
/// the field staying active.
#[gpui::test]
fn a_refused_pick_in_replicates_scope_takes_the_keyboard(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "replicate-refused");
    let pin = instance(cx, &view, "Part 1 <1>");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_pattern(super::panels::PatternDialogKind::Replicate, w, cx))).unwrap();
    cx.update(|cx| {
        view.update(cx, |v, _| {
            let s = v.pattern.as_mut().unwrap();
            s.seeds = vec![pin];
            s.mate = Some(noshape_model::assembly::MateId(9_000));
            s.active = Some(2);
        })
    });
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui_state(cx)["focus"].clone());
    assert_eq!(focus(cx)["kind"], "field", "{}", focus(cx));
    let (lo, _) = screen_box(cx, &view, "Part 1 <1>");
    let w = at_window(cx, &view, lo - DVec2::splat(40.));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
    settle(cx, window, &view);
    assert_eq!((focus(cx)["kind"].clone(), cx.update(|cx| view.read(cx).pattern.as_ref().and_then(|p| p.active))), (json!("none"), Some(2)));
}

/// Every pane of the strip at the right: opened over a lit part it darkens the part. Closed by its button, which then
/// lay over the graphics, it leaves nothing lit under the still pointer; the first move lights the part (as a closed
/// modal or menu; live hm1225-asm-bomclose).
#[gpui::test]
fn a_pane_of_the_strip_darkens_the_part_and_closed_lights_it_at_the_first_move(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "pane-hover", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 1);
    // So near that the part's top fills the graphics, with a pane and without one.
    cx.update(|cx| view.update(cx, |v, cx| {
        let (lo, hi) = v.result.bounds().unwrap();
        v.viewport.update(cx, |vp, cx| {
            let s = vp.size();
            vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.05, s.x / s.y);
            vp.request_frame(cx);
        });
    }));
    settle(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        (v.hover.is_some(), v.viewport.read(cx).scene().hover_outline)
    });
    let button = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).center();
    for (id, panel) in [
        ("rail-bom", SidePanel::Bom),
        ("rail-config", SidePanel::Configurations),
        ("rail-explode", SidePanel::Explode),
        ("rail-named", SidePanel::Positions),
        ("rail-variables", SidePanel::Variables),
    ] {
        let size = cx.update(|cx| view.read(cx).viewport.read(cx).size());
        move_to(cx, window, &view, DVec2::new(size.x - 120.0, size.y * 0.3));
        assert_eq!(lit(cx), (true, true), "{id}: the part lit where the pane will open");
        cx.update(|cx| view.update(cx, |v, cx| {
            v.panel = Some(panel);
            cx.notify();
        }));
        settle(cx, window, &view);
        assert_eq!(lit(cx), (false, false), "{id}: dark under the opened pane");

        let close = button(cx, id);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(close, None, Modifiers::default());
        settle(cx, window, &view);
        assert_eq!(lit(cx), (false, false), "{id}: the strip keeps the pointer from the model");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(close, Modifiers::default());
        settle(cx, window, &view);
        assert!(cx.update(|cx| view.read(cx).panel.is_none()) && button(cx, id).x > close.x, "{id}: its button closed the pane, the strip went to the edge");
        assert_eq!(lit(cx), (false, false), "{id}: nothing lit under the still pointer");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(close + gpui_kit::point(px(1.), px(0.)), None, Modifiers::default());
        settle(cx, window, &view);
        assert_eq!(lit(cx), (true, true), "{id}: the first move lights the part");
    }
}

/// A triad arrow pressed as soon as it lights, the frame it lit in still being picked: the arrow is dragged, not the part
/// (the_triads_x_arrow_drags_as_live, red on the land server 12-25).
#[gpui::test]
fn a_triad_arrow_pressed_while_its_frame_is_picked_again_drags(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view, ..) = part_2_picked_as_live(cx, "triad-press-unsettled");
    let handle = crate::assembly_scene::ManipHandle::Axis(0);
    let from = cx.update(|cx| view.read(cx).viewport.read(cx).project(view.read(cx).manipulator(cx).expect("a triad").origin).unwrap()) + DVec2::new(50.2, 14.5);
    move_to(cx, window, &view, from);
    wait_until(cx, window, &view, |v, _| v.manip_hover == Some(handle));
    let t = std::time::Instant::now();
    let asked_again = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let vp = view.read(cx).viewport.read(cx);
            !vp.hover_settled() && vp.pick_under_pointer().is_none()
        })
    };
    for turn in 0.. {
        if asked_again(cx) || !waiting(t) {
            break;
        }
        cx.update(|cx| {
            view.read(cx).gpu.deliver_frames();
            if turn % 20 == 0 {
                view.update(cx, |v, cx| v.refresh_scene(true, cx));
            }
        });
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let down = at_window(cx, &view, from);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
    assert_eq!(cx.update(|cx| view.read(cx).drag.as_ref().and_then(|d| d.handle)), Some(handle), "the arrow is held");
}

/// A triad arrow pressed the moment the pointer gets there, before anything is lit: the arrow is dragged once the pick at
/// the press is back, not the part under it, also when the pointer glides in from over the part (TRIAD-PRESS-BEFORE-LIT).
#[gpui::test]
fn a_triad_arrow_pressed_before_it_lights_drags(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let handle = crate::assembly_scene::ManipHandle::Axis(0);
    for (name, glides) in [("triad-press-before-lit", false), ("triad-press-after-glide", true)] {
        let (window, view, _, centre) = part_2_picked_as_live(cx, name);
        let from = cx.update(|cx| view.read(cx).viewport.read(cx).project(view.read(cx).manipulator(cx).expect("a triad").origin).unwrap()) + DVec2::new(50.2, 14.5);
        let start = if glides { centre + DVec2::new(-60.0, 40.0) } else { from + DVec2::new(-300.0, 200.0) };
        move_to(cx, window, &view, start);
        settle(cx, window, &view);
        assert_eq!(cx.update(|cx| view.read(cx).hover.is_some()), glides, "{name}: over the part or beside it");
        let way: Vec<DVec2> = if glides { (1..=8).map(|k| start.lerp(from, k as f64 / 8.0)).collect() } else { vec![from] };
        let [down, on] = [from, from + DVec2::new(40.0, 0.0)].map(|p| at_window(cx, &view, p));
        for p in way {
            let p = at_window(cx, &view, p);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
        }
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
        assert!(cx.update(|cx| view.read(cx).press_unsure.is_some() && view.read(cx).manip_hover.is_none()), "{name}: pressed before the arrow is lit");
        std::thread::sleep(std::time::Duration::from_millis(60));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(on, Some(MouseButton::Left), Modifiers::default());
        assert!(!cx.update(|cx| view.read(cx).drag.as_ref().is_some_and(|d| d.started)), "{name}: nothing moves before the answer");
        wait_until(cx, window, &view, |v, _| v.press_unsure.is_none());
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(on, Some(MouseButton::Left), Modifiers::default());
        assert_eq!(cx.update(|cx| view.read(cx).drag.as_ref().map(|d| (d.handle, d.started))), Some((Some(handle), true)), "{name}: the arrow is dragged");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(on, MouseButton::Left, Modifiers::default());
    }
}

/// Live2 hm1225-nohover-a and -b: a press right after a jump of the pointer takes what lies there, never what was lit
/// before: the part under it is dragged, a mate dialog's connector is the one a hovered click there picks.
#[gpui::test]
fn a_press_right_after_a_jump_takes_what_lies_there(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "press-after-a-jump", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>", "Part 2 <1>"], "fixed": false }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let centre = |cx: &mut TestAppContext, name: &str| {
        let (lo, hi) = screen_box(cx, &view, name);
        (lo + hi) * 0.5
    };
    // No frame between the move and what follows.
    let jump = |cx: &mut TestAppContext, to: DVec2| {
        let w = at_window(cx, &view, to);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(w, None, Modifiers::default());
        assert!(!cx.update(|cx| view.read(cx).viewport.read(cx).hover_settled()), "{to:?}: pressed before the hover is back");
    };
    let (one, two) = (centre(cx, "Part 1 <1>"), centre(cx, "Part 2 <1>"));
    move_to(cx, window, &view, one);
    jump(cx, two);
    let by = DVec2::new(0.0, 80.0);
    let w = at_window(cx, &view, two);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(w, MouseButton::Left, Modifiers::default());
    for k in 1..=8 {
        let p = at_window(cx, &view, two + by * (f64::from(k) / 8.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::default());
        frames(cx, window, &view);
    }
    let w = at_window(cx, &view, two + by);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(w, MouseButton::Left, Modifiers::default());
    settle(cx, window, &view);
    wait_until(cx, window, &view, |v, _| v.drag.is_none());
    let moved = [centre(cx, "Part 1 <1>") - one, centre(cx, "Part 2 <1>") - two];
    assert!(moved[0].length() < 0.5 && (moved[1] - by).length() < 0.5, "the part pressed is dragged, the one lit before stays: {moved:?}");

    let (lo, hi) = screen_box(cx, &view, "Part 2 <1>");
    let on = |x: f64, y: f64| lo + (hi - lo) * DVec2::new(x, y);
    // (Its top face, its upright left edge, its level upper edge, a corner.)
    for (what, to) in [("face", on(0.3, 0.4)), ("upright edge", on(0.0, 0.7)), ("level edge", on(0.7, 0.0)), ("corner", on(1.0, 1.0))] {
        let [hovered, jumped] = [true, false].map(|hovered| {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
            settle(cx, window, &view);
            let start = centre(cx, "Part 1 <1>") + DVec2::new(5.0, 3.0);
            move_to(cx, window, &view, start);
            if hovered { move_to(cx, window, &view, to) } else { jump(cx, to) }
            let w = at_window(cx, &view, to);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(w, Modifiers::default());
            settle(cx, window, &view);
            let took = cx.update(|cx| view.read(cx).mate.as_ref().unwrap().dialog.read(cx).field(0).cloned());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.close_mate(w, cx))).unwrap();
            settle(cx, window, &view);
            took
        });
        assert!(hovered.is_some(), "{what}: a hovered click picks a connector");
        assert_eq!(jumped, hovered, "{what}: after a jump");
    }
}

/// Add column's list (live hm1227-bom-mass s64–s73, hm1226-asm-bomrows4 s59–s65): a picked column leaves the list, which
/// stays open for the next, also on Escape; a click on Add column closes it.
#[gpui::test]
fn add_column_takes_several_columns_in_a_row(cx: &mut TestAppContext) {
    let path = document(cx, "bom-add-columns", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_bom_settings", json!({ "columns": ["Item", "Quantity", "Part number"] }));
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 1);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.panel = Some(SidePanel::Bom);
        cx.notify();
    }));
    settle(cx, window, &view);
    let click = |cx: &mut TestAppContext| {
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = v.debug_bounds("bom-add-column").expect("Add column drawn").center();
        v.simulate_mouse_move(at, None, Modifiers::default());
        v.simulate_click(at, Modifiers::default());
        settle(cx, window, &view);
    };
    let labels = |cx: &mut TestAppContext| cx.update(|cx| crate::os_menu::open_labels(cx));
    click(cx);
    let mut left = labels(cx);
    for name in ["Name", "Mass"] {
        assert!(left.iter().any(|l| l == name), "{name} on offer: {left:?}");
        let menu = cx.update(|cx| crate::os_menu::open_menu(cx)).expect("the list open");
        cx.update_window(window, |_, w, cx| assert!(menu.update(cx, |m, cx| m.choose(name, w, cx)))).unwrap();
        settle(cx, window, &view);
        left.retain(|l| l != name);
        assert_eq!(labels(cx), left, "{name} picked: the list without it");
        assert!(cx.update(|cx| view.read(cx).bom_settings(cx).columns.iter().any(|c| c.label() == name)), "{name} is a column");
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    settle(cx, window, &view);
    assert_eq!(labels(cx), left, "Escape leaves it open");
    click(cx);
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "a click on Add column closes it");
}

/// Live hm1226-asm-bomrows, -bomrows4: an Item cell's click selects its row and every part it counts beside the rows
/// selected before, Ctrl takes one out, another cell's click leaves them; a header's double-click sorts and numbers anew.
#[gpui::test]
fn a_bom_item_click_selects_its_parts_and_a_header_sorts(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "bom-items", |ctx| {
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": "Sub" }));
        for part in ["Part 1", "Part 2"] {
            call(ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": part }));
        }
        for part in ["Part 1", "Part 1", "Part 2"] {
            call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": part }));
        }
        call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Sub" }));
        call(ctx, "assembly_bom_settings", json!({ "tab": "Assembly 1", "type": "flattened", "columns": ["Item", "Quantity", "Part number", "Name"], "show_top_level": true }));
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 5);
    crate::ui::RightPane::Model.set_width(712.); // room for every column
    cx.update(|cx| view.update(cx, |v, cx| {
        v.clear_selection();
        v.panel = Some(SidePanel::Bom);
        cx.notify();
    }));
    settle(cx, window, &view);
    let press = |cx: &mut TestAppContext, id: String, right: f32, keys: Modifiers| {
        let id: &'static str = Box::leak(id.into_boxed_str());
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        let b = v.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn"));
        let at = gpui_kit::point(b.left() + px(right), b.center().y);
        v.simulate_mouse_move(at, None, Modifiers::default());
        v.simulate_click(at, keys);
        settle(cx, window, &view);
    };
    let row = |r: usize| format!("bom-row-{r}");
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let rows: Vec<String> = v.bom_lines(cx).iter().filter(|l| v.bom_row_selected(l)).map(|l| l.name.clone()).collect();
        (rows, v.selected.len(), v.bom_selected_occurrences().len(), v.ui.root_selected)
    });
    let names = |all: &[&str]| all.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let ctrl = Modifiers::secondary_key();

    press(cx, row(0), 12., Modifiers::default());
    assert_eq!(state(cx), (names(&["Part 1"]), 2, 1, false), "both of its instances and the one inside Sub");
    let sub = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.last().unwrap().id);
    assert!(cx.update(|cx| view.read(cx).related_instances(cx).contains(&sub)), "Sub's row in the list is related");
    press(cx, row(1), 12., Modifiers::default());
    assert_eq!(state(cx), (names(&["Part 1", "Part 2"]), 3, 2, false), "a plain click adds");
    press(cx, row(0), 12., ctrl);
    assert_eq!(state(cx), (names(&["Part 2"]), 1, 1, false), "Ctrl takes one out");
    press(cx, row(0), 152., Modifiers::default());
    assert_eq!(state(cx), (names(&["Part 2"]), 1, 1, false), "another cell leaves the rows");
    assert_eq!(cx.update(|cx| view.read(cx).ui.bom_selected.map(|c| c.0)), Some(0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("space");
    settle(cx, window, &view);
    assert_eq!(state(cx).0, names(&["Part 2"]), "Space after a press in the table");
    press(cx, "bom-under".into(), 12., Modifiers::default());
    assert_eq!(cx.update(|cx| view.read(cx).ui.bom_selected), None, "under the rows: no cell");
    assert_eq!(state(cx).0, names(&["Part 2"]));

    // Sorted Z to A, the numbers from the top; no undo step.
    let items = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).bom_lines(cx).into_iter().map(|l| (l.item.unwrap_or_default(), l.name)).collect::<Vec<_>>());
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let undo = steps(cx);
    let name = noshape_model::assembly::bom::BomColumn::Name;
    let pair = |i: &str, n: &str| (i.to_string(), n.to_string());
    let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
    let position = v.debug_bounds("bom-h-Name").expect("the header drawn").center();
    for click_count in [1, 2] {
        v.simulate_event(gpui_kit::MouseDownEvent { button: MouseButton::Left, position, modifiers: Modifiers::default(), click_count, first_mouse: false });
        v.simulate_event(gpui_kit::MouseUpEvent { button: MouseButton::Left, position, modifiers: Modifiers::default(), click_count });
    }
    settle(cx, window, &view);
    assert_eq!(cx.update(|cx| view.read(cx).ui.bom_sort), Some((name, false)), "sorted by the double-click");
    assert_eq!(items(cx), [pair("1", "Part 1"), pair("2", "Part 2"), pair("Assembly 1", "Assembly 1")]);
    cx.update(|cx| view.update(cx, |v, cx| v.sort_bom(name, cx)));
    assert_eq!(items(cx), [pair("1", "Part 2"), pair("2", "Part 1"), pair("Assembly 1", "Assembly 1")]);
    assert_eq!(steps(cx), undo);
    settle(cx, window, &view);

    // The top level row: the assembly itself.
    press(cx, row(2), 12., Modifiers::default());
    assert_eq!((state(cx).1, state(cx).3), (4, true));
    press(cx, row(2), 12., ctrl);
    assert_eq!(state(cx), (names(&["Part 2"]), 1, 1, false));
    cx.update(|cx| view.update(cx, |v, _| v.clear_selection()));
    assert_eq!(state(cx), (Vec::new(), 0, 0, false));

    // Part 2 only inside Sub: whatever takes the selection away takes its row's part too.
    cx.update(|cx| view.update(cx, |v, cx| v.edit("Suppress", cx, |a| a.instances[2].suppressed = true)));
    wait_until(cx, window, &view, |v, _| v.result.occurrences.len() == 4);
    settle(cx, window, &view);
    press(cx, row(0), 12., Modifiers::default());
    assert_eq!(state(cx), (names(&["Part 2"]), 0, 1, false), "the one inside Sub");
    cx.update(|cx| view.update(cx, |v, cx| v.open_interference_whole(cx)));
    assert_eq!(state(cx), (Vec::new(), 0, 0, false), "Check interference opens with nothing lit");
}

/// The BOM table's rows as live's (help "Working with the BOM table"; its row menu in the web client): each kind of
/// row's menu, the parts a hovered row lights, the row of a selected part, Suppress from this BOM and back.
#[gpui::test]
fn a_bom_rows_menu_and_its_parts_in_the_graphics(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "bom-rows", |ctx| {
        let top = ctx.current_path().expect("the document").to_path_buf();
        let src = top.with_file_name("linked.noshape");
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", src.display()));
        }
        call(ctx, "tab_create", json!({ "kind": "assembly", "name": "Sub" }));
        for part in ["Part 1", "Part 2"] {
            call(ctx, "assembly_insert", json!({ "tab": "Sub", "source": "Part Studio 1", "part": part }));
        }
        call(ctx, "document_create", json!({ "path": src.to_str().unwrap() }));
        let sk = call(ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 40], [40, 60]] }] }));
        call(ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [d["regions"][0]["id"].clone()], "depth": "10 mm", "operationType": "NEW" } }));
        call(ctx, "history_create_version", json!({ "name": "V1" }));
        call(ctx, "document_open", json!({ "path": top.to_str().unwrap() }));
        for _ in 0..2 {
            call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1" }));
        }
        call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Sub" }));
        call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Part 1", "document": src.to_str().unwrap(), "version": "V1" }));
        call(ctx, "assembly_bom_settings", json!({ "tab": "Assembly 1", "type": "structured", "show_excluded": true, "show_top_level": true }));
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 5);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.panel = Some(SidePanel::Bom);
        cx.notify();
    }));
    settle(cx, window, &view);
    use noshape_model::assembly::bom::BomSource;
    let row = |cx: &mut TestAppContext, is: fn(&BomSource) -> bool, top: bool| {
        cx.update(|cx| view.read(cx).bom_lines(cx).iter().position(|l| l.top_level == top && is(&l.source)).expect("the row"))
    };
    let part = |s: &BomSource| matches!(s, BomSource::Part { .. });
    let sub = |s: &BomSource| matches!(s, BomSource::Assembly { .. });
    let linked = |s: &BomSource| matches!(s, BomSource::External { .. });
    let bounds = |cx: &mut TestAppContext, r: usize| {
        let id: &'static str = Box::leak(format!("bom-row-{r}").into_boxed_str());
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn"))
    };
    let point_at = |cx: &mut TestAppContext, r: usize| {
        let b = bounds(cx, r);
        let at = gpui_kit::point(b.left() + px(12.), b.center().y);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        settle(cx, window, &view);
        at
    };
    let menu = |cx: &mut TestAppContext, r: usize| {
        let at = point_at(cx, r);
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        v.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        v.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        let labels = cx.update(|cx| crate::os_menu::open_labels(cx));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        settle(cx, window, &view);
        labels
    };
    let (p, s, l, t) = (row(cx, part, false), row(cx, sub, false), row(cx, linked, false), row(cx, sub, true));
    assert_eq!(menu(cx, p), ["Switch to Part Studio", "Suppress from this BOM"]);
    assert_eq!(menu(cx, s), ["Switch to Assembly", "Suppress from this BOM", "Expand Assembly"]);
    assert_eq!(menu(cx, l), ["Open linked document", "Suppress from this BOM"]);
    assert!(menu(cx, t).is_empty(), "the top level assembly's row has no menu");

    // The pointer on a row: its parts lit, all of a subassembly's; off the table: none.
    let lit = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        (v.bom_hovered_occurrences().len(), v.viewport.read(cx).scene().hover_outline)
    });
    for (r, parts, what) in [(p, 2, "a part placed twice"), (s, 2, "a subassembly"), (l, 1, "a linked part")] {
        point_at(cx, r);
        assert_eq!(lit(cx), (parts, true), "{what}");
    }
    let away = bounds(cx, t);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(away.left() + px(12.), away.bottom() + px(60.)), None, Modifiers::default());
    settle(cx, window, &view);
    assert_eq!(lit(cx), (0, false), "off the table");

    // Suppressed: its row stays, "--*", with the way back; an open subassembly's own rows can't be suppressed here.
    let press = |cx: &mut TestAppContext, r: usize, label: &str| {
        let at = point_at(cx, r);
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        v.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        v.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        settle(cx, window, &view);
        let id: &'static str = Box::leak(format!("menu:{label}").into_boxed_str());
        let mut v = gpui_kit::VisualTestContext::from_window(window, cx);
        let item = v.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).center();
        v.simulate_mouse_move(item, None, Modifiers::default());
        v.simulate_click(item, Modifiers::default());
        settle(cx, window, &view);
    };
    let items = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).bom_lines(cx).into_iter().filter(|l| !l.top_level).map(|l| (l.item.unwrap_or_default(), l.quantity)).collect::<Vec<_>>());
    press(cx, s, "Expand Assembly");
    let before = items(cx);
    let child = cx.update(|cx| view.read(cx).bom_lines(cx).iter().position(|l| l.depth == 1).expect("the subassembly's first row"));
    assert_eq!(menu(cx, child), ["Switch to Part Studio"]);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let undo = steps(cx);
    press(cx, p, "Suppress from this BOM");
    assert_eq!(steps(cx), undo, "no undo step (live hm1226-asm-bomrows2)");
    assert_eq!(items(cx)[p], ("--*".to_string(), 2), "at its own place");
    let off = row(cx, part, false).max(cx.update(|cx| view.read(cx).bom_lines(cx).iter().position(|l| l.suppressed).expect("the suppressed row")));
    assert_eq!(items(cx).iter().filter(|(i, q)| i == "--*" && *q == 2).count(), 1, "both of its instances");
    assert_eq!(menu(cx, off), ["Switch to Part Studio", "Unsuppress in this BOM"]);
    press(cx, off, "Unsuppress in this BOM");
    assert_eq!(items(cx), before);

    // A part selected elsewhere brings its row into view (live: the table scrolls to the selected row).
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1400.), px(330.)));
    settle(cx, window, &view);
    let l = row(cx, linked, false);
    let shown = |cx: &mut TestAppContext, r: usize| {
        let table = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("bom-table").expect("the table drawn");
        let row = bounds(cx, r);
        row.top() >= table.top() && row.bottom() <= table.bottom() + px(0.5)
    };
    assert!(!shown(cx, l), "the window shows the first rows only");
    cx.update(|cx| view.update(cx, |v, cx| {
        let id = v.bom_lines(cx)[l].instances[0][0];
        v.selected = vec![id];
        cx.notify();
    }));
    settle(cx, window, &view);
    settle(cx, window, &view);
    assert!(shown(cx, l), "the selected part's row");
}

/// The BOM panel lists the instances of the configuration chosen above the list, not the stored ones: an instance stored
/// suppressed has its row where the configuration shows it, and none where it doesn't.
#[gpui::test]
fn the_bom_panel_follows_the_chosen_configuration(cx: &mut TestAppContext) {
    use noshape_model::assembly::config::{ConfigTarget, param};
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "bom-configured", |ctx| {
        for part in ["Part 1", "Part 2"] {
            call(ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": part }));
        }
    });
    let (window, view) = open_from_top_on(cx, &path, true, |v| v.result.occurrences.len() == 2);
    let (input, rows) = cx.update(|cx| view.update(cx, |v, cx| {
        v.panel = Some(SidePanel::Bom);
        let second = v.assembly(cx).unwrap().instances[1].id;
        v.edit("Configure", cx, |a| {
            let input = noshape_ops::asm_config::add_input(a, "List", Some("Variant"));
            noshape_ops::asm_config::add_option(a, &input, "Lite");
            let rows = a.configuration.row_keys(&input);
            assert!(noshape_ops::asm_config::configure(a, &input, ConfigTarget::Instance(second), param::UNSUPPRESSED));
            a.configuration.configured[0].values.insert(rows[1].clone(), noshape_model::ParamValue::Bool(false));
            a.instance_mut(second).unwrap().suppressed = true;
            (input, rows)
        }).unwrap()
    }));
    for (row, names) in [(1, vec!["Part 1"]), (0, vec!["Part 1", "Part 2"]), (1, vec!["Part 1"])] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_active_config(&input, rows[row].clone(), w, cx))).unwrap();
        wait_until(cx, window, &view, |v, _| v.result.occurrences.len() == names.len());
        assert_eq!(cx.update(|cx| view.read(cx).bom_lines(cx).into_iter().filter(|l| !l.top_level).map(|l| l.name).collect::<Vec<_>>()), names);
    }
}

/// A BOM's CSV: a banner that it was written, or why not.
#[gpui::test]
fn a_failed_bom_export_says_so(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (window, view) = mated_blocks(cx, "bom-csv");
    let dir = noshape_ui_test_support::test_dir("noshape-asm-feel-bom-csv");
    let good = dir.join("bom.csv");
    cx.update(|cx| view.update(cx, |v, cx| v.write_bom_csv(&good, "Item\n", cx)));
    assert_eq!(std::fs::read_to_string(&good).unwrap(), "Item\n");
    assert_eq!(cx.update(|cx| view.read(cx).message.clone()), Some((false, "bom.csv was exported successfully.".to_string())));
    let bad = dir.join("no such folder").join("bom.csv");
    cx.update(|cx| view.update(cx, |v, cx| v.write_bom_csv(&bad, "Item\n", cx)));
    settle(cx, window, &view);
    let said = cx.update(|cx| view.read(cx).message.clone()).expect("a message");
    assert!(said.0 && said.1.starts_with("bom.csv could not be exported: "), "{said:?}");
}

/// Live asm-insert-place-twice-ok: with the Insert dialog open, the first click on the empty view drops the part of the
/// picked row; a second click at the same place drops nothing more, and ✓ keeps that one copy as one step to undo.
#[gpui::test]
fn a_second_click_after_insert_drops_nothing_more(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let path = document(cx, "insert-two-clicks", |ctx| {
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    });
    let (window, view) = open_from_top(cx, &path, 2);
    let instances = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).assembly(cx).unwrap().instances.len());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    wait_until(cx, window, &view, |v, _| v.catalog.studios.iter().any(|s| s.name == "Part Studio 1" && s.parts.len() == 2));
    let copy = cx.update(|cx| view.update(cx, |v, cx| {
        let s = v.catalog.studios.iter().find(|s| s.name == "Part Studio 1").unwrap().clone();
        v.insert_and_place(s.tab, Some(s.parts[1].clone()), cx);
        *v.ui.insert_inserted.last().unwrap()
    }));
    wait_until(cx, window, &view, |v, _| v.result.instance_bounds(copy).is_some());
    let at = DVec2::new(150.0, 100.0);
    move_to(cx, window, &view, at);
    wait_until(cx, window, &view, |v, _| v.result.solved.placement(copy).is_some_and(|p| DVec3::from(p.translation).length() > 1e-3));
    let click = at_window(cx, &view, at);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(click, Modifiers::default());
    wait_until(cx, window, &view, |v, _| v.placing.is_none());
    settle(cx, window, &view);
    let placed = cx.update(|cx| view.read(cx).assembly(cx).unwrap().instance(copy).unwrap().placement);
    assert_eq!(instances(cx), 3, "the first click drops one copy");

    // (On the copy under the pointer: a tool's press, as any part's.)
    let clicked = std::rc::Rc::new(std::cell::Cell::new(false));
    let _heard = cx.update(|cx| {
        use crate::viewport::ViewportEvent::{Click, ToolUp};
        let (clicked, viewport) = (clicked.clone(), view.read(cx).viewport.clone());
        cx.subscribe(&viewport, move |_, ev, _| clicked.set(clicked.get() || matches!(ev, Click { .. } | ToolUp { .. })))
    });
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(click, Modifiers::default());
    wait_until(cx, window, &view, |_, _| clicked.get());
    assert!(clicked.get(), "the second click reached the view");
    settle(cx, window, &view);
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.insert_open && v.placing.is_none(), "the dialog stays open, nothing on the pointer");
        assert_eq!(v.assembly(cx).unwrap().instance(copy).unwrap().placement, placed, "the copy stays where it was dropped");
    });
    assert_eq!(instances(cx), 3, "the second click drops nothing");

    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_insert(w, cx))).unwrap();
    settle(cx, window, &view);
    assert_eq!(instances(cx), 3, "kept by ✓");
    cx.update(|cx| view.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    settle(cx, window, &view);
    assert_eq!(instances(cx), 2, "one Undo takes the copy back");
}
